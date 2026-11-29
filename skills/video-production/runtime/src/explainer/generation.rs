//! The generation tier: request hashing, the on-disk cache and the spend receipt.
//!
//! Every generated asset (speech, a ComfyUI graph, a cloud call) is keyed by a *request hash*:
//! SHA-256 over the canonical JSON (sorted keys, no whitespace) of
//!
//! ```text
//! [schema tag, provider, {model, weights}, parameters, [sha256 of each input file], text]
//! ```
//!
//! so that changing a seed, a weight, a prompt or the bytes of an input screenshot changes the
//! key, and nothing else does. A hit is served from
//! `<root>/cache/generation/<hash[0..2]>/<hash>/`, whose `complete.json` is written last and
//! lists the SHA-256 of every output; a hit re-verifies those hashes before it is trusted, so
//! a half-written or tampered entry is a miss, never a silent reuse.
//!
//! Non-deterministic generators (Pocket speech gives different audio for the same text) make
//! the cache mean "keep the take that was reviewed" rather than "reproducible".
//!
//! [`append_receipt`] adds one line per request to `generation-receipt.jsonl`, and [`Tally`]
//! counts misses: the number of misses in a run is the number of generation calls made, which
//! is the bill.
use crate::explainer::cloud::DataClass;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    error::Error,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Schema tag that opens every request document, so a change of layout changes every key.
pub const REQUEST_TAG: &str = "generation-request/1";
/// Schema of `complete.json` inside a cache entry.
pub const COMPLETE_SCHEMA: &str = "generation-complete/1";
/// Default name of the receipt ledger inside the production root.
pub const RECEIPT_FILE: &str = "generation-receipt.jsonl";

/// Lower-case hex SHA-256 of `bytes`.
#[must_use]
pub fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// Lower-case hex SHA-256 of a file, streamed so multi-gigabyte weights are not loaded whole.
///
/// # Errors
///
/// Fails when the file cannot be read.
pub fn sha256_file(path: &Path) -> Result<String> {
    let mut file =
        fs::File::open(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 1 << 20];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

/// Whether `text` is a 64-character lower-case or upper-case hex digest.
#[must_use]
pub fn is_sha256(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Write `value` as canonical JSON: object keys sorted, no insignificant whitespace.
fn write_canonical(value: &Value, out: &mut String) {
    match value {
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            out.push('{');
            for (i, key) in keys.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&Value::String((*key).clone()).to_string());
                out.push(':');
                write_canonical(&map[*key], out);
            }
            out.push('}');
        }
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_canonical(item, out);
            }
            out.push(']');
        }
        other => out.push_str(&other.to_string()),
    }
}

/// Canonical JSON text of `value` (sorted keys, compact).
///
/// ```
/// use video_production_runtime::explainer::generation::canonical_json;
/// let a = serde_json::json!({"b": 1, "a": [true, {"d": null, "c": "x"}]});
/// assert_eq!(canonical_json(&a), r#"{"a":[true,{"c":"x","d":null}],"b":1}"#);
/// ```
#[must_use]
pub fn canonical_json(value: &Value) -> String {
    let mut out = String::new();
    write_canonical(value, &mut out);
    out
}

/// Everything that determines a generated asset.
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    /// Provider id: `pocket`, `comfyui`, `elevenlabs`, `fal`.
    pub provider: String,
    /// Model id and version.
    pub model: String,
    /// SHA-256 of each weight file, when the model is a set of local weights.
    pub weights: Vec<String>,
    /// Parameters including the seed. Anything that changes the output belongs here.
    pub params: Value,
    /// SHA-256 of every input file's bytes, in the order the generator consumes them.
    pub input_sha256: Vec<String>,
    /// The spoken text or prompt, if the request has one.
    pub text: Option<String>,
}

impl Request {
    /// A request with no weights, inputs or text.
    #[must_use]
    pub fn new(provider: &str, model: &str, params: Value) -> Self {
        Self {
            provider: provider.to_owned(),
            model: model.to_owned(),
            weights: Vec::new(),
            params,
            input_sha256: Vec::new(),
            text: None,
        }
    }

    /// The document that is hashed.
    #[must_use]
    pub fn document(&self) -> Value {
        json!([
            REQUEST_TAG,
            self.provider,
            {"model": self.model, "weights": self.weights},
            self.params,
            self.input_sha256,
            self.text,
        ])
    }

    /// The request hash: SHA-256 of the canonical document.
    ///
    /// ```
    /// use serde_json::json;
    /// use video_production_runtime::explainer::generation::Request;
    /// let a = Request::new("pocket", "pocket-tts", json!({"voice": "alba", "seed": 1}));
    /// let b = Request::new("pocket", "pocket-tts", json!({"seed": 1, "voice": "alba"}));
    /// let c = Request::new("pocket", "pocket-tts", json!({"voice": "alba", "seed": 2}));
    /// assert_eq!(a.hash(), b.hash());
    /// assert_ne!(a.hash(), c.hash());
    /// ```
    #[must_use]
    pub fn hash(&self) -> String {
        sha256_hex(canonical_json(&self.document()).as_bytes())
    }
}

/// Whether a request ran on this estate's hardware or left it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    /// Local service (Pocket, ComfyUI).
    Local,
    /// A paid cloud API behind the authorisation gate.
    Cloud,
}

/// Whether a request was served from the cache.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CacheState {
    /// Served from a verified cache entry; no generation call was made.
    Hit,
    /// A generation call was made.
    Miss,
}

/// A verified cache entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The entry directory.
    pub dir: PathBuf,
    /// The request hash the entry answers.
    pub request_sha256: String,
    /// Output file name to SHA-256, in name order.
    pub outputs: BTreeMap<String, String>,
}

impl Entry {
    /// Path of an output file.
    #[must_use]
    pub fn path(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }
}

/// The result of looking a request up.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lookup {
    /// A complete entry whose output hashes were re-verified.
    Hit(Entry),
    /// Nothing is cached.
    Miss,
    /// An entry exists but failed verification; the reason is given. Treated as a miss.
    Stale(String),
}

/// The generation cache under a production root.
#[derive(Clone, Debug)]
pub struct Cache {
    dir: PathBuf,
}

impl Cache {
    /// The cache at `<root>/cache/generation`.
    #[must_use]
    pub fn in_root(root: &Path) -> Self {
        Self {
            dir: root.join("cache").join("generation"),
        }
    }

    /// Directory that holds (or would hold) the entry for `hash`.
    #[must_use]
    pub fn entry_dir(&self, hash: &str) -> PathBuf {
        self.dir.join(&hash[..2]).join(hash)
    }

    /// Look a request up, re-verifying every output hash.
    ///
    /// # Errors
    ///
    /// Fails only on an unexpected I/O error; a missing or damaged entry is a [`Lookup`] value.
    pub fn lookup(&self, request: &Request) -> Result<Lookup> {
        let hash = request.hash();
        let dir = self.entry_dir(&hash);
        let marker = dir.join("complete.json");
        if !dir.exists() {
            return Ok(Lookup::Miss);
        }
        let Ok(bytes) = fs::read(&marker) else {
            return Ok(Lookup::Stale("incomplete entry (no complete.json)".into()));
        };
        let Ok(value) = serde_json::from_slice::<Value>(&bytes) else {
            return Ok(Lookup::Stale("complete.json is not valid JSON".into()));
        };
        if value["schema"] != COMPLETE_SCHEMA || value["request_sha256"] != hash {
            return Ok(Lookup::Stale(
                "complete.json answers a different request".into(),
            ));
        }
        if sha256_hex(canonical_json(&value["request"]).as_bytes()) != hash {
            return Ok(Lookup::Stale(
                "stored request does not hash to the key".into(),
            ));
        }
        let Some(listed) = value["outputs"].as_object().filter(|o| !o.is_empty()) else {
            return Ok(Lookup::Stale("complete.json lists no outputs".into()));
        };
        let mut outputs = BTreeMap::new();
        for (name, digest) in listed {
            let Some(digest) = digest.as_str() else {
                return Ok(Lookup::Stale(format!("{name}: digest is not a string")));
            };
            if !valid_name(name) {
                return Ok(Lookup::Stale(format!("{name}: unsafe output name")));
            }
            match sha256_file(&dir.join(name)) {
                Ok(actual) if actual == digest => {
                    outputs.insert(name.clone(), actual);
                }
                Ok(_) => {
                    return Ok(Lookup::Stale(format!(
                        "{name}: bytes no longer match their hash"
                    )));
                }
                Err(_) => return Ok(Lookup::Stale(format!("{name}: output file missing"))),
            }
        }
        Ok(Lookup::Hit(Entry {
            dir,
            request_sha256: hash,
            outputs,
        }))
    }

    /// Store outputs for a request and return the verified entry.
    ///
    /// The entry is built in a sibling temporary directory and renamed into place after
    /// `complete.json` is written, so a crash never leaves a complete-looking partial entry.
    ///
    /// # Errors
    ///
    /// Fails when there are no outputs, an output name is not a plain file name, or the disk
    /// refuses the write.
    pub fn store(&self, request: &Request, outputs: &[(&str, &[u8])]) -> Result<Entry> {
        if outputs.is_empty() {
            return Err("a cache entry needs at least one output".into());
        }
        let hash = request.hash();
        let dir = self.entry_dir(&hash);
        let parent = dir.parent().ok_or("cache entry has no parent")?;
        fs::create_dir_all(parent)?;
        let staging = parent.join(format!(".{hash}.tmp-{}", std::process::id()));
        if staging.exists() {
            fs::remove_dir_all(&staging)?;
        }
        fs::create_dir(&staging)?;
        let mut digests = serde_json::Map::new();
        for (name, bytes) in outputs {
            if !valid_name(name) {
                let _ = fs::remove_dir_all(&staging);
                return Err(format!("unsafe cache output name {name:?}").into());
            }
            fs::write(staging.join(name), bytes)?;
            digests.insert((*name).to_owned(), json!(sha256_hex(bytes)));
        }
        let complete = json!({
            "schema": COMPLETE_SCHEMA,
            "request_sha256": hash,
            "request": request.document(),
            "outputs": digests,
        });
        fs::write(
            staging.join("complete.json"),
            serde_json::to_vec_pretty(&complete)?,
        )?;
        if dir.exists() {
            // The first complete take is the one that may already have been used and
            // reviewed: a later writer of the same request keeps it and drops its own.
            if let Lookup::Hit(entry) = self.lookup(request)? {
                let _ = fs::remove_dir_all(&staging);
                return Ok(entry);
            }
            fs::remove_dir_all(&dir)?;
        }
        if let Err(error) = fs::rename(&staging, &dir) {
            // A concurrent writer may have finished first; accept its entry if it verifies.
            let _ = fs::remove_dir_all(&staging);
            return match self.lookup(request)? {
                Lookup::Hit(entry) => Ok(entry),
                _ => Err(format!("cannot publish cache entry: {error}").into()),
            };
        }
        match self.lookup(request)? {
            Lookup::Hit(entry) => Ok(entry),
            other => Err(format!("stored entry failed verification: {other:?}").into()),
        }
    }
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name != "complete.json"
        && !name.starts_with('.')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
}

/// One line of `generation-receipt.jsonl`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReceiptLine {
    /// The request hash.
    pub request_sha256: String,
    /// Provider id.
    pub provider: String,
    /// Model id.
    pub model: String,
    /// Local or cloud.
    pub tier: Tier,
    /// Hit or miss.
    pub cache: CacheState,
    /// Money spent (an estimate for cloud calls, `0` for hits and local calls).
    pub cost_usd: f64,
    /// GPU seconds, when the provider reports them.
    pub gpu_seconds: Option<f64>,
    /// SHA-256 of the primary (first by name) output.
    pub output_sha256: Option<String>,
    /// What left the machine; empty for local requests.
    pub data_classes: Vec<DataClass>,
}

/// Append one line to the receipt ledger, creating it if needed.
///
/// # Errors
///
/// Fails when the file cannot be opened or written.
pub fn append_receipt(path: &Path, line: &ReceiptLine) -> Result<()> {
    let mut text = serde_json::to_string(line)?;
    text.push('\n');
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    file.write_all(text.as_bytes())?;
    Ok(())
}

/// Cumulative spend recorded in the ledger for one cloud provider, in US dollars.
///
/// Only cloud misses count. A missing ledger is zero spend; an unreadable line is an error,
/// because silently skipping it could let the spend cap be exceeded.
///
/// # Errors
///
/// Fails on an I/O error other than a missing file, or on a line that is not a receipt.
pub fn ledger_spend(path: &Path, provider: &str) -> Result<f64> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(0.0),
        Err(e) => return Err(e.into()),
    };
    let mut total = 0.0;
    for (index, line) in text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
    {
        let receipt: ReceiptLine = serde_json::from_str(line)
            .map_err(|e| format!("{}: line {}: {e}", path.display(), index + 1))?;
        if receipt.provider == provider
            && receipt.tier == Tier::Cloud
            && receipt.cache == CacheState::Miss
        {
            total += receipt.cost_usd;
        }
    }
    Ok(total)
}

/// Counts of hits and misses in a run.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    /// Requests served from the cache.
    pub hits: u32,
    /// Requests that made a generation call.
    pub misses: u32,
}

impl Tally {
    /// Count one request.
    pub fn record(&mut self, state: CacheState) {
        match state {
            CacheState::Hit => self.hits += 1,
            CacheState::Miss => self.misses += 1,
        }
    }

    /// The closing line of a run.
    ///
    /// ```
    /// use video_production_runtime::explainer::generation::{CacheState, Tally};
    /// let mut tally = Tally::default();
    /// tally.record(CacheState::Miss);
    /// tally.record(CacheState::Hit);
    /// assert_eq!(tally.summary(), "1 generation calls; that is the bill (1 cache hits)");
    /// ```
    #[must_use]
    pub fn summary(&self) -> String {
        format!(
            "{} generation calls; that is the bill ({} cache hits)",
            self.misses, self.hits
        )
    }
}

// ---- generation-cache binary ---------------------------------------------------------------

/// Usage text of `generation-cache`.
pub const USAGE: &str = "\
generation-cache — key, look up and store generated assets by request hash

usage:
  generation-cache [--root DIR] key    --provider P [--model M] [--params FILE] [--input FILE]...
                                       [--weight FILE-OR-SHA256]... [--text TEXT]
  generation-cache [--root DIR] lookup (same request flags as key)
  generation-cache [--root DIR] store  (same request flags) --output FILE... [--tier local|cloud]
                                       [--cost-usd N] [--gpu-seconds N] [--receipt FILE]

key     prints the request hash.
lookup  prints the cache directory and exits 0 on a verified hit; exits 1 on a miss.
store   copies the --output files into the cache, verifies them and appends one receipt line.
        Cloud-tier stores need the authorisation gate and are made by the provider tools, not here.
";

fn build_request(
    args: &crate::explainer::args::Args,
    root: &crate::paths::Root,
) -> Result<Request> {
    let read = |file: &str| -> Result<PathBuf> { root.resolve(Path::new(file)) };
    let params = match args.get("--params") {
        Some(file) => serde_json::from_slice(&fs::read(read(file)?)?)
            .map_err(|e| format!("--params {file}: {e}"))?,
        None => json!({}),
    };
    let mut request = Request::new(
        args.require("--provider")?,
        args.get("--model").unwrap_or(""),
        params,
    );
    for input in args.all("--input") {
        request.input_sha256.push(sha256_file(&read(input)?)?);
    }
    for weight in args.all("--weight") {
        // Weights kept outside the production root are given by their SHA-256, not by path.
        request.weights.push(if is_sha256(weight) {
            weight.to_ascii_lowercase()
        } else {
            sha256_file(&read(weight)?).map_err(|e| {
                format!("--weight {weight}: {e} (a weight outside the root must be given as its SHA-256)")
            })?
        });
    }
    request.text = args.get("--text").map(str::to_owned);
    Ok(request)
}

/// Run the `generation-cache` command line.
///
/// # Errors
///
/// Fails with a one-line message on a bad argument or an I/O error. A lookup miss is reported
/// through the returned exit status, not an error: `Ok(false)` means "miss".
pub fn run_cli(raw: Vec<std::ffi::OsString>) -> Result<bool> {
    use crate::explainer::args::{Args, Flag, wants_help};
    use crate::paths::{Root, take_root_option};
    if wants_help(&raw) || raw.is_empty() {
        print!("{USAGE}");
        return Ok(true);
    }
    let mut raw = raw;
    let root = Root::new(&take_root_option(&mut raw)?)?;
    let verb = raw
        .remove(0)
        .into_string()
        .map_err(|_| "arguments must be UTF-8")?;
    let args = Args::parse(
        raw,
        &[
            Flag::Single("--provider"),
            Flag::Single("--model"),
            Flag::Single("--params"),
            Flag::Single("--text"),
            Flag::Single("--tier"),
            Flag::Single("--cost-usd"),
            Flag::Single("--gpu-seconds"),
            Flag::Single("--receipt"),
            Flag::Repeated("--input"),
            Flag::Repeated("--weight"),
            Flag::Repeated("--output"),
        ],
    )?;
    let request = build_request(&args, &root)?;
    let cache = Cache::in_root(root.dir());
    match verb.as_str() {
        "key" => {
            println!("{}", request.hash());
            Ok(true)
        }
        "lookup" => match cache.lookup(&request)? {
            Lookup::Hit(entry) => {
                println!("{}", root.rel(&entry.dir)?);
                Ok(true)
            }
            Lookup::Miss => {
                eprintln!("miss {}", request.hash());
                Ok(false)
            }
            Lookup::Stale(reason) => {
                eprintln!("miss {} (stale entry: {reason})", request.hash());
                Ok(false)
            }
        },
        "store" => {
            let tier = match args.get("--tier").unwrap_or("local") {
                "local" => Tier::Local,
                "cloud" => return Err("cloud-tier results are stored by the provider tools behind the authorisation gate, not by this command".into()),
                other => return Err(format!("--tier must be local or cloud, not {other:?}").into()),
            };
            let mut files = Vec::new();
            for output in args.all("--output") {
                let path = root.resolve(Path::new(output))?;
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .ok_or("output has no file name")?
                    .to_owned();
                files.push((name, fs::read(&path)?));
            }
            let borrowed: Vec<(&str, &[u8])> = files
                .iter()
                .map(|(n, b)| (n.as_str(), b.as_slice()))
                .collect();
            let entry = cache.store(&request, &borrowed)?;
            let receipt = args.get("--receipt").map_or_else(
                || Ok(root.dir().join(RECEIPT_FILE)),
                |p| root.resolve(Path::new(p)),
            )?;
            append_receipt(
                &receipt,
                &ReceiptLine {
                    request_sha256: entry.request_sha256.clone(),
                    provider: request.provider.clone(),
                    model: request.model.clone(),
                    tier,
                    cache: CacheState::Miss,
                    cost_usd: args.number::<f64>("--cost-usd")?.unwrap_or(0.0),
                    gpu_seconds: args.number::<f64>("--gpu-seconds")?,
                    output_sha256: entry.outputs.values().next().cloned(),
                    data_classes: Vec::new(),
                },
            )?;
            println!("{}", root.rel(&entry.dir)?);
            Ok(true)
        }
        other => Err(format!("unknown command {other:?}; expected key, lookup or store").into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::media::testutil::Scratch;

    fn request() -> Request {
        let mut r = Request::new(
            "comfyui",
            "sdxl-1.0",
            json!({"seed": 7, "graph": {"b": 1, "a": 2}}),
        );
        r.input_sha256.push(sha256_hex(b"screenshot-v1"));
        r.text = Some("a prompt".into());
        r
    }

    #[test]
    fn the_hash_is_pinned_so_a_layout_change_is_deliberate() {
        let r = Request::new("pocket", "pocket-tts", json!({"voice": "alba"}));
        assert_eq!(
            canonical_json(&r.document()),
            r#"["generation-request/1","pocket",{"model":"pocket-tts","weights":[]},{"voice":"alba"},[],null]"#
        );
        assert_eq!(
            r.hash(),
            sha256_hex(canonical_json(&r.document()).as_bytes())
        );
    }

    #[test]
    fn every_ingredient_changes_the_key() {
        let base = request().hash();
        let mut seed = request();
        seed.params["seed"] = json!(8);
        let mut input = request();
        input.input_sha256 = vec![sha256_hex(b"screenshot-v2")];
        let mut weight = request();
        weight.weights.push(sha256_hex(b"w"));
        let mut text = request();
        text.text = Some("another".into());
        let mut model = request();
        model.model = "sdxl-1.1".into();
        for (name, changed) in [
            ("seed", seed),
            ("input", input),
            ("weight", weight),
            ("text", text),
            ("model", model),
        ] {
            assert_ne!(changed.hash(), base, "{name} must change the key");
        }
    }

    #[test]
    fn store_then_lookup_hits_and_a_corrupted_output_is_stale() {
        let s = Scratch::new("gen-cache");
        let cache = Cache::in_root(&s.0);
        let r = request();
        assert_eq!(cache.lookup(&r).unwrap(), Lookup::Miss);
        let stored = cache.store(&r, &[("audio.wav", b"RIFFxxxx")]).unwrap();
        let Lookup::Hit(hit) = cache.lookup(&r).unwrap() else {
            panic!("expected a hit")
        };
        assert_eq!(hit, stored);
        assert_eq!(fs::read(hit.path("audio.wav")).unwrap(), b"RIFFxxxx");
        assert!(
            stored
                .dir
                .starts_with(s.0.join("cache/generation").join(&r.hash()[..2]))
        );
        fs::write(hit.path("audio.wav"), b"tampered").unwrap();
        assert!(
            matches!(cache.lookup(&r).unwrap(), Lookup::Stale(why) if why.contains("no longer match"))
        );
    }

    #[test]
    fn a_partial_entry_without_complete_json_is_stale_and_can_be_replaced() {
        let s = Scratch::new("gen-partial");
        let cache = Cache::in_root(&s.0);
        let r = request();
        fs::create_dir_all(cache.entry_dir(&r.hash())).unwrap();
        assert!(matches!(cache.lookup(&r).unwrap(), Lookup::Stale(_)));
        cache.store(&r, &[("out.bin", b"1")]).unwrap();
        assert!(matches!(cache.lookup(&r).unwrap(), Lookup::Hit(_)));
    }

    #[test]
    fn unsafe_output_names_are_refused() {
        let s = Scratch::new("gen-names");
        let cache = Cache::in_root(&s.0);
        for name in ["../x", "a/b", "complete.json", ".hidden", ""] {
            assert!(
                cache.store(&request(), &[(name, b"x")]).is_err(),
                "{name:?}"
            );
        }
    }

    #[test]
    fn the_ledger_sums_cloud_misses_for_one_provider_across_appends() {
        let s = Scratch::new("gen-ledger");
        let path = s.path("generation-receipt.jsonl");
        assert_eq!(ledger_spend(&path, "fal").unwrap(), 0.0);
        let line = |provider: &str, tier, cache, cost| ReceiptLine {
            request_sha256: "ab".repeat(32),
            provider: provider.into(),
            model: "m".into(),
            tier,
            cache,
            cost_usd: cost,
            gpu_seconds: None,
            output_sha256: None,
            data_classes: vec![DataClass::NarrationText],
        };
        append_receipt(&path, &line("fal", Tier::Cloud, CacheState::Miss, 0.5)).unwrap();
        append_receipt(&path, &line("fal", Tier::Cloud, CacheState::Hit, 0.0)).unwrap();
        append_receipt(&path, &line("fal", Tier::Cloud, CacheState::Miss, 0.25)).unwrap();
        append_receipt(
            &path,
            &line("elevenlabs", Tier::Cloud, CacheState::Miss, 9.0),
        )
        .unwrap();
        append_receipt(&path, &line("pocket", Tier::Local, CacheState::Miss, 0.0)).unwrap();
        assert_eq!(ledger_spend(&path, "fal").unwrap(), 0.75);
        assert_eq!(fs::read_to_string(&path).unwrap().lines().count(), 5);
        fs::write(&path, "not json\n").unwrap();
        assert!(
            ledger_spend(&path, "fal").is_err(),
            "a damaged ledger must not read as zero spend"
        );
    }

    #[test]
    fn tally_counts_misses_as_the_bill() {
        let mut t = Tally::default();
        for state in [CacheState::Miss, CacheState::Miss, CacheState::Hit] {
            t.record(state);
        }
        assert_eq!(t, Tally { hits: 1, misses: 2 });
        assert!(
            t.summary()
                .starts_with("2 generation calls; that is the bill")
        );
    }

    #[test]
    fn the_cli_hashes_input_bytes_not_names() {
        use std::ffi::OsString;
        let s = Scratch::new("gen-cli");
        fs::write(s.path("shot.png"), b"v1").unwrap();
        let args = |extra: &[&str]| -> Vec<OsString> {
            [
                "--root",
                s.0.to_str().unwrap(),
                "key",
                "--provider",
                "comfyui",
                "--input",
                "shot.png",
            ]
            .iter()
            .chain(extra)
            .map(OsString::from)
            .collect()
        };
        let parse = |raw: Vec<OsString>| {
            let mut raw = raw;
            let root = crate::paths::take_root_option(&mut raw).unwrap();
            raw.remove(0);
            let a = crate::explainer::args::Args::parse(
                raw,
                &[
                    crate::explainer::args::Flag::Single("--provider"),
                    crate::explainer::args::Flag::Repeated("--input"),
                ],
            )
            .unwrap();
            build_request(&a, &crate::paths::Root::new(&root).unwrap())
                .unwrap()
                .hash()
        };
        let before = parse(args(&[]));
        fs::write(s.path("shot.png"), b"v2").unwrap();
        assert_ne!(parse(args(&[])), before);
        assert!(run_cli(args(&[])).unwrap());
    }
}
