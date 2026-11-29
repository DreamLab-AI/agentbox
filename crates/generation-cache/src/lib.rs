//! A content-addressed cache and receipt ledger for files produced by generative models.
//!
//! # The problem
//!
//! Speech, music, image and video generators are often paid per call, not reproducible, or
//! both: the same text sent twice to a speech model can come back as two different takes.
//! Once a take has been reviewed and accepted, regenerating it costs money and can silently
//! change what was approved. This crate keys every generated file by the request that made
//! it, keeps the first complete take on disk, and records each generation call in an
//! append-only ledger. The cache therefore means "keep the take that was reviewed", not
//! "reproducible", and the misses in the ledger are the bill.
//!
//! # The key
//!
//! A [`Request`] is hashed as SHA-256 over the canonical JSON ([`canonical_json`]: object
//! keys sorted, no insignificant whitespace) of the document
//!
//! ```text
//! ["generation-request/1", provider, {"model": model, "weights": [sha256...]},
//!  params, [sha256 of each input file's bytes...], text-or-null]
//! ```
//!
//! Everything that can change the output must go into it: the provider, the model identity
//! and version, the SHA-256 of local weight files, every parameter including the seed, the
//! hash of each input file's *bytes* (not its name) in the order the generator consumes
//! them, and the text or prompt. Anything left out is a way for two different outputs to
//! share one key. The schema tag [`REQUEST_TAG`] opens the document, so a change of layout
//! changes every key.
//!
//! # On-disk layout
//!
//! [`Cache::in_root`] places the cache at `<root>/cache/generation/`. An entry lives at
//! `<root>/cache/generation/<aa>/<hash>/`, where `<aa>` is the first two hex digits of the
//! hash, and holds the output files plus `complete.json`:
//!
//! ```text
//! {"schema": "generation-complete/1", "request_sha256": "<hash>",
//!  "request": <the request document>, "outputs": {"<name>": "<sha256>", ...}}
//! ```
//!
//! # Completeness and verification
//!
//! [`Cache::store`] writes the outputs and then `complete.json` into a hidden staging
//! directory beside the entry, and renames that directory into place. A crash therefore
//! never leaves a complete-looking partial entry. [`Cache::lookup`] returns
//! [`Lookup::Hit`] only when `complete.json` parses, names this request, its stored request
//! document hashes to the key, it lists at least one output, and every listed output exists
//! with exactly the listed SHA-256. Any other entry is [`Lookup::Stale`] (with the reason),
//! which callers treat as a miss; the next `store` replaces it.
//!
//! Verification catches accidental damage: a truncated write, an edited output, a missing
//! file. It is not an integrity boundary against someone who can write to the cache, who
//! can rewrite an output and its digest together.
//!
//! # Concurrency
//!
//! The first complete take wins. When `store` finds a verified entry for the same request,
//! whether it was there before or another writer's rename landed first, it discards its own
//! outputs and returns the existing entry. Writers in one process and across processes use
//! distinct staging directories.
//!
//! What is *not* guaranteed:
//!
//! - Two concurrent misses for one request both call the generator and both pay; the cache
//!   decides which take is kept, it does not deduplicate the calls. There is no lock.
//! - The `store` command line appends a `miss` receipt line even when its own take was
//!   dropped, because the call was made; that line's `output_sha256` is the kept take's.
//! - Replacing a *stale* entry is not atomic: if two writers both find the same stale entry,
//!   the later one can remove the earlier one's fresh take and publish its own. First take
//!   wins holds when the first take lands where there was no entry or a verified one.
//!
//! # The ledger
//!
//! [`append_receipt`] adds one JSON line ([`ReceiptLine`]) per request to a JSONL file,
//! conventionally [`RECEIPT_FILE`] in the root. [`ledger_spend`] sums the recorded cloud
//! misses for a provider, and [`Tally`] counts hits and misses for a run's closing line.
//!
//! # Example
//!
//! ```
//! use generation_cache::{Cache, Lookup, Request};
//! use serde_json::json;
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let root = std::env::temp_dir().join(format!("generation-cache-doc-{}", std::process::id()));
//! std::fs::create_dir_all(&root)?;
//! let cache = Cache::in_root(&root);
//!
//! let mut request = Request::new("pocket", "pocket-tts-1", json!({"voice": "alba", "seed": 1}));
//! request.text = Some("Hello.".to_owned());
//!
//! assert_eq!(cache.lookup(&request)?, Lookup::Miss);
//! // ... call the generator once, then keep its take:
//! let stored = cache.store(&request, &[("speech.wav", b"RIFF....".as_slice())])?;
//!
//! let Lookup::Hit(entry) = cache.lookup(&request)? else { panic!("expected a hit") };
//! assert_eq!(entry, stored);
//! assert_eq!(std::fs::read(entry.path("speech.wav"))?, b"RIFF....");
//!
//! std::fs::remove_dir_all(&root)?;
//! # Ok(())
//! # }
//! ```
//!
//! # Command line
//!
//! The `generation-cache` binary wraps [`run_cli`] with `key`, `lookup` and `store`
//! subcommands; see [`USAGE`]. Its root is `--root DIR`, else `$GENERATION_ROOT`
//! ([`ROOT_ENV`]), else the current directory, and every path it reads or prints is confined
//! to that root ([`Root`]).
#![deny(missing_docs)]

mod args;
mod root;

pub use root::{ROOT_ENV, Root, resolve_root, take_root_option};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    error::Error,
    ffi::OsString,
    fs,
    io::{ErrorKind, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Schema tag that opens every request document, so a change of layout changes every key.
pub const REQUEST_TAG: &str = "generation-request/1";
/// Schema of `complete.json` inside a cache entry.
pub const COMPLETE_SCHEMA: &str = "generation-complete/1";
/// Default name of the receipt ledger inside the root.
pub const RECEIPT_FILE: &str = "generation-receipt.jsonl";

/// Lower-case hex SHA-256 of `bytes`.
///
/// ```
/// assert_eq!(
///     generation_cache::sha256_hex(b"abc"),
///     "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
/// );
/// ```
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
///
/// ```
/// use generation_cache::{is_sha256, sha256_hex};
/// assert!(is_sha256(&sha256_hex(b"x")));
/// assert!(!is_sha256("weights/model.safetensors"));
/// ```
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
/// use generation_cache::canonical_json;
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
    /// Provider id, for example `pocket`, `comfyui` or `elevenlabs`.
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

    /// The document that is hashed; see the crate documentation for its layout.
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
    /// use generation_cache::Request;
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

/// Whether a request ran on local hardware or was sent to a remote service.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    /// A local service.
    Local,
    /// A remote, usually paid, API.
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

/// The generation cache under a root directory.
#[derive(Clone, Debug)]
pub struct Cache {
    dir: PathBuf,
}

/// Distinguishes staging directories of writers in one process.
static STAGING_COUNTER: AtomicU64 = AtomicU64::new(0);

impl Cache {
    /// The cache at `<root>/cache/generation`. Nothing is created until the first store.
    #[must_use]
    pub fn in_root(root: &Path) -> Self {
        Self {
            dir: root.join("cache").join("generation"),
        }
    }

    /// Directory that holds (or would hold) the entry for `hash`.
    ///
    /// # Panics
    ///
    /// Panics when `hash` is shorter than two bytes or its first two bytes are not a
    /// character boundary. Every [`Request::hash`] is 64 hex digits.
    #[must_use]
    pub fn entry_dir(&self, hash: &str) -> PathBuf {
        self.dir.join(&hash[..2]).join(hash)
    }

    /// Look a request up, re-verifying every output hash.
    ///
    /// # Errors
    ///
    /// Never fails today: a missing or damaged entry is a [`Lookup`] value. The `Result` is
    /// kept for unexpected I/O errors.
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

    /// Store outputs for a request and return the verified entry that is now cached.
    ///
    /// The entry is built in a sibling staging directory and renamed into place after
    /// `complete.json` is written, so a crash never leaves a complete-looking partial entry.
    /// If a verified entry for the request already exists, it is kept and returned and
    /// `outputs` are discarded (first take wins); a stale entry is replaced. Output names
    /// must be plain file names of ASCII letters, digits, `.`, `_` and `-`, not starting
    /// with `.` and not `complete.json`.
    ///
    /// # Errors
    ///
    /// Fails when there are no outputs, an output name is not allowed, or the disk refuses
    /// the write.
    pub fn store(&self, request: &Request, outputs: &[(&str, &[u8])]) -> Result<Entry> {
        if outputs.is_empty() {
            return Err("a cache entry needs at least one output".into());
        }
        if let Some((name, _)) = outputs.iter().find(|(name, _)| !valid_name(name)) {
            return Err(format!("unsafe cache output name {name:?}").into());
        }
        let hash = request.hash();
        let dir = self.entry_dir(&hash);
        let parent = dir.parent().ok_or("cache entry has no parent")?;
        fs::create_dir_all(parent)?;
        let staging = parent.join(format!(
            ".{hash}.tmp-{}-{}",
            std::process::id(),
            STAGING_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let result = self.publish(request, &hash, &dir, &staging, outputs);
        let _ = fs::remove_dir_all(&staging);
        result
    }

    /// Fill `staging` and rename it to `dir`, or return the entry that beat it there.
    fn publish(
        &self,
        request: &Request,
        hash: &str,
        dir: &Path,
        staging: &Path,
        outputs: &[(&str, &[u8])],
    ) -> Result<Entry> {
        // A writer that crashed can leave a staging directory with this name behind; no live
        // writer shares the (process id, counter) pair, so it is safe to clear.
        let _ = fs::remove_dir_all(staging);
        fs::create_dir(staging)?;
        let mut digests = serde_json::Map::new();
        for (name, bytes) in outputs {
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
                return Ok(entry);
            }
            match fs::remove_dir_all(dir) {
                Err(e) if e.kind() != ErrorKind::NotFound => return Err(e.into()),
                _ => {}
            }
        }
        if let Err(error) = fs::rename(staging, dir) {
            // A concurrent writer may have finished first; accept its entry if it verifies.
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

/// One line of the receipt ledger.
///
/// Serialised as one compact JSON object, for example:
///
/// ```text
/// {"request_sha256":"9f2c…","provider":"pocket","model":"pocket-tts-1","tier":"local",
///  "cache":"miss","cost_usd":0.0,"gpu_seconds":null,"output_sha256":"41d0…","data_classes":[]}
/// ```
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
    /// Money spent in US dollars (an estimate for cloud calls, `0` for hits and local calls).
    pub cost_usd: f64,
    /// GPU seconds, when the provider reports them.
    pub gpu_seconds: Option<f64>,
    /// SHA-256 of the primary (first by name) output.
    pub output_sha256: Option<String>,
    /// Labels for the classes of data that left the machine, for example `narration_text`;
    /// empty for local requests. The vocabulary belongs to the caller.
    pub data_classes: Vec<String>,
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
/// because silently skipping it could let a spend cap be exceeded.
///
/// # Errors
///
/// Fails on an I/O error other than a missing file, or on a line that is not a receipt.
pub fn ledger_spend(path: &Path, provider: &str) -> Result<f64> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(0.0),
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
    /// use generation_cache::{CacheState, Tally};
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

// ---- generation-cache command line ---------------------------------------------------------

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
store   copies the --output files into the cache, verifies them and appends one receipt line
        (default <root>/generation-receipt.jsonl). Cloud-tier receipts are written by the tool
        that made the paid call, not by this command.

The root is --root DIR, else the tool's root environment variable, else the current
directory. Every FILE is resolved under the root; printed paths are root-relative.
";

fn build_request(args: &args::Args, root: &Root) -> Result<Request> {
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
        // Weights kept outside the root are given by their SHA-256, not by path.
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

/// Run the `generation-cache` command line on `raw` (the arguments after the program name).
///
/// `root_env` names the environment variable consulted when `--root` is absent; the
/// `generation-cache` binary passes [`ROOT_ENV`]. Output goes to standard output, and a
/// lookup miss prints `miss <hash>` to standard error.
///
/// # Errors
///
/// Fails with a one-line message on a bad argument or an I/O error. A lookup miss is reported
/// through the returned exit status, not an error: `Ok(false)` means "miss".
pub fn run_cli(raw: Vec<OsString>, root_env: &str) -> Result<bool> {
    use args::{Args, Flag, wants_help};
    if wants_help(&raw) || raw.is_empty() {
        print!("{USAGE}");
        println!("Root environment variable: {root_env}");
        return Ok(true);
    }
    let mut raw = raw;
    let root = Root::new(&take_root_option(&mut raw, root_env)?)?;
    if raw.is_empty() {
        return Err("expected a command: key, lookup or store; see --help".into());
    }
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
                "cloud" => {
                    return Err("cloud-tier receipts are written by the tool that made the paid call, not by this command".into());
                }
                other => return Err(format!("--tier must be local or cloud, not {other:?}").into()),
            };
            // Check every flag before the take is cached: a stored entry without its receipt
            // line would be a call missing from the bill.
            let cost_usd = args.number::<f64>("--cost-usd")?.unwrap_or(0.0);
            let gpu_seconds = args.number::<f64>("--gpu-seconds")?;
            let receipt = args.get("--receipt").map_or_else(
                || Ok(root.dir().join(RECEIPT_FILE)),
                |p| root.resolve(Path::new(p)),
            )?;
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
            append_receipt(
                &receipt,
                &ReceiptLine {
                    request_sha256: entry.request_sha256.clone(),
                    provider: request.provider.clone(),
                    model: request.model.clone(),
                    tier,
                    cache: CacheState::Miss,
                    cost_usd,
                    gpu_seconds,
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
pub(crate) mod tests {
    use super::*;

    /// A fresh directory under the system temporary directory, removed on drop.
    pub(crate) struct Scratch(pub(crate) PathBuf);

    impl Scratch {
        pub(crate) fn new(tag: &str) -> Self {
            static N: AtomicU64 = AtomicU64::new(0);
            let nonce = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let dir = std::env::temp_dir().join(format!(
                "{tag}-{}-{nonce}-{}",
                std::process::id(),
                N.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&dir).unwrap();
            Scratch(dir)
        }

        pub(crate) fn path(&self, name: &str) -> PathBuf {
            self.0.join(name)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const UNSET: &str = "GENERATION_CACHE_TEST_NEVER_SET";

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

    fn os(items: &[&str]) -> Vec<OsString> {
        items.iter().map(OsString::from).collect()
    }

    #[test]
    fn sha256_matches_the_fips_180_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let s = Scratch::new("gc-sha");
        fs::write(s.path("f"), b"abc").unwrap();
        assert_eq!(sha256_file(&s.path("f")).unwrap(), sha256_hex(b"abc"));
        assert!(sha256_file(&s.path("missing")).is_err());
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
        let mut provider = request();
        provider.provider = "fal".into();
        for (name, changed) in [
            ("seed", seed),
            ("input", input),
            ("weight", weight),
            ("text", text),
            ("model", model),
            ("provider", provider),
        ] {
            assert_ne!(changed.hash(), base, "{name} must change the key");
        }
    }

    #[test]
    fn store_then_lookup_hits_under_the_two_digit_fan_out() {
        let s = Scratch::new("gc-hit");
        let cache = Cache::in_root(&s.0);
        let r = request();
        assert_eq!(cache.lookup(&r).unwrap(), Lookup::Miss);
        let stored = cache.store(&r, &[("audio.wav", b"RIFFxxxx")]).unwrap();
        let Lookup::Hit(hit) = cache.lookup(&r).unwrap() else {
            panic!("expected a hit")
        };
        assert_eq!(hit, stored);
        assert_eq!(fs::read(hit.path("audio.wav")).unwrap(), b"RIFFxxxx");
        assert_eq!(hit.outputs["audio.wav"], sha256_hex(b"RIFFxxxx"));
        assert_eq!(
            stored.dir,
            s.0.join("cache/generation")
                .join(&r.hash()[..2])
                .join(r.hash())
        );
        let leftovers: Vec<_> = fs::read_dir(stored.dir.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(leftovers.len(), 1, "staging left behind: {leftovers:?}");
    }

    #[test]
    fn a_tampered_output_is_not_a_hit() {
        let s = Scratch::new("gc-tamper");
        let cache = Cache::in_root(&s.0);
        let r = request();
        let stored = cache.store(&r, &[("audio.wav", b"RIFFxxxx")]).unwrap();
        fs::write(stored.path("audio.wav"), b"tampered").unwrap();
        assert!(
            matches!(cache.lookup(&r).unwrap(), Lookup::Stale(why) if why.contains("no longer match"))
        );
        fs::remove_file(stored.path("audio.wav")).unwrap();
        assert!(matches!(cache.lookup(&r).unwrap(), Lookup::Stale(why) if why.contains("missing")));
    }

    #[test]
    fn an_edited_complete_json_is_not_a_hit() {
        let s = Scratch::new("gc-marker");
        let cache = Cache::in_root(&s.0);
        let r = request();
        let stored = cache.store(&r, &[("audio.wav", b"RIFFxxxx")]).unwrap();
        let marker = stored.path("complete.json");
        let original: Value = serde_json::from_slice(&fs::read(&marker).unwrap()).unwrap();
        type Edit = fn(&mut Value);
        let edits: [(&str, Edit); 4] = [
            ("digest", |v| {
                v["outputs"]["audio.wav"] = json!("00".repeat(32))
            }),
            ("request", |v| v["request"][1] = json!("other-provider")),
            ("schema", |v| v["schema"] = json!("generation-complete/0")),
            ("outputs", |v| v["outputs"] = json!({})),
        ];
        for (what, edit) in edits {
            let mut value = original.clone();
            edit(&mut value);
            fs::write(&marker, serde_json::to_vec(&value).unwrap()).unwrap();
            assert!(
                matches!(cache.lookup(&r).unwrap(), Lookup::Stale(_)),
                "edited {what} must not be a hit"
            );
        }
        fs::write(&marker, b"{not json").unwrap();
        assert!(matches!(cache.lookup(&r).unwrap(), Lookup::Stale(_)));
        fs::write(&marker, serde_json::to_vec(&original).unwrap()).unwrap();
        assert!(matches!(cache.lookup(&r).unwrap(), Lookup::Hit(_)));
    }

    #[test]
    fn a_leftover_staging_directory_does_not_block_a_store() {
        let s = Scratch::new("gc-leftover");
        let cache = Cache::in_root(&s.0);
        let r = request();
        let hash = r.hash();
        let parent = cache.entry_dir(&hash).parent().unwrap().to_path_buf();
        let next = STAGING_COUNTER.load(Ordering::Relaxed);
        // Plant leftovers for the next few counter values this process could use.
        for n in next..next + 64 {
            let dir = parent.join(format!(".{hash}.tmp-{}-{n}", std::process::id()));
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("take.wav"), b"crashed").unwrap();
        }
        let entry = cache.store(&r, &[("take.wav", b"fresh")]).unwrap();
        assert_eq!(fs::read(entry.path("take.wav")).unwrap(), b"fresh");
    }

    #[test]
    fn the_first_complete_take_wins() {
        let s = Scratch::new("gc-first");
        let cache = Cache::in_root(&s.0);
        let r = request();
        let first = cache.store(&r, &[("take.wav", b"first take")]).unwrap();
        let second = cache
            .store(&r, &[("take.wav", b"second take"), ("extra.txt", b"x")])
            .unwrap();
        assert_eq!(second, first);
        assert_eq!(fs::read(first.path("take.wav")).unwrap(), b"first take");
        assert!(!first.path("extra.txt").exists());
    }

    #[test]
    fn concurrent_writers_in_one_process_agree_on_one_take() {
        let s = Scratch::new("gc-race");
        let cache = Cache::in_root(&s.0);
        let r = request();
        let entries: Vec<Entry> = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..8)
                .map(|i| {
                    let (cache, r) = (&cache, &r);
                    scope.spawn(move || {
                        let bytes = format!("take {i}").into_bytes();
                        cache.store(r, &[("take.wav", &bytes)]).unwrap()
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        assert!(entries.iter().all(|e| e == &entries[0]));
        let Lookup::Hit(kept) = cache.lookup(&r).unwrap() else {
            panic!("expected a hit")
        };
        assert_eq!(kept, entries[0]);
        let leftovers = fs::read_dir(kept.dir.parent().unwrap()).unwrap().count();
        assert_eq!(leftovers, 1, "staging directories left behind");
    }

    #[test]
    fn a_partial_entry_without_complete_json_is_stale_and_can_be_replaced() {
        let s = Scratch::new("gc-partial");
        let cache = Cache::in_root(&s.0);
        let r = request();
        fs::create_dir_all(cache.entry_dir(&r.hash())).unwrap();
        fs::write(cache.entry_dir(&r.hash()).join("out.bin"), b"half").unwrap();
        assert!(matches!(cache.lookup(&r).unwrap(), Lookup::Stale(_)));
        let entry = cache.store(&r, &[("out.bin", b"1")]).unwrap();
        assert!(matches!(cache.lookup(&r).unwrap(), Lookup::Hit(_)));
        assert_eq!(fs::read(entry.path("out.bin")).unwrap(), b"1");
    }

    #[test]
    fn unsafe_output_names_and_empty_outputs_are_refused() {
        let s = Scratch::new("gc-names");
        let cache = Cache::in_root(&s.0);
        for name in ["../x", "a/b", "complete.json", ".hidden", "", "sp ace"] {
            assert!(
                cache.store(&request(), &[(name, b"x")]).is_err(),
                "{name:?}"
            );
        }
        assert!(cache.store(&request(), &[]).is_err());
        assert_eq!(cache.lookup(&request()).unwrap(), Lookup::Miss);
    }

    #[test]
    fn the_ledger_sums_cloud_misses_for_one_provider_across_appends() {
        let s = Scratch::new("gc-ledger");
        let path = s.path(RECEIPT_FILE);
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
            data_classes: vec!["narration_text".into()],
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
        let text = fs::read_to_string(&path).unwrap();
        assert_eq!(text.lines().count(), 5);
        assert!(text.lines().next().unwrap().contains(
            r#""tier":"cloud","cache":"miss","cost_usd":0.5,"gpu_seconds":null,"output_sha256":null,"data_classes":["narration_text"]"#
        ));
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
        let s = Scratch::new("gc-cli");
        fs::write(s.path("shot.png"), b"v1").unwrap();
        let args = || {
            os(&[
                "--root",
                s.0.to_str().unwrap(),
                "key",
                "--provider",
                "comfyui",
                "--input",
                "shot.png",
            ])
        };
        let parse = |raw: Vec<OsString>| {
            let mut raw = raw;
            let root = take_root_option(&mut raw, UNSET).unwrap();
            raw.remove(0);
            let a = args::Args::parse(
                raw,
                &[
                    args::Flag::Single("--provider"),
                    args::Flag::Repeated("--input"),
                ],
            )
            .unwrap();
            build_request(&a, &Root::new(&root).unwrap())
                .unwrap()
                .hash()
        };
        let before = parse(args());
        fs::write(s.path("shot.png"), b"v2").unwrap();
        assert_ne!(parse(args()), before);
        assert!(run_cli(args(), UNSET).unwrap());
    }

    #[test]
    fn a_cli_store_with_a_bad_flag_caches_nothing() {
        let s = Scratch::new("gc-cli-bad");
        fs::write(s.path("out.wav"), b"RIFF").unwrap();
        let root = s.0.to_str().unwrap();
        let cmd = |verb: &str, extra: &[&str]| {
            let mut v = os(&["--root", root, verb, "--provider", "pocket"]);
            v.extend(os(extra));
            v
        };
        for bad in [
            &["--output", "out.wav", "--cost-usd", "abc"][..],
            &["--output", "out.wav", "--gpu-seconds", "abc"][..],
            &["--output", "out.wav", "--receipt", "../r"][..],
        ] {
            assert!(run_cli(cmd("store", bad), UNSET).is_err(), "{bad:?}");
            assert!(
                !run_cli(cmd("lookup", &[]), UNSET).unwrap(),
                "{bad:?} cached a take"
            );
            assert!(!s.path(RECEIPT_FILE).exists());
        }
    }

    #[test]
    fn the_cli_lookup_misses_then_store_hits_and_writes_one_receipt() {
        let s = Scratch::new("gc-cli-store");
        fs::write(s.path("out.wav"), b"RIFF").unwrap();
        let root = s.0.to_str().unwrap();
        let request = ["--provider", "pocket", "--model", "m", "--text", "hi"];
        let cmd = |verb: &str, extra: &[&str]| {
            let mut v = os(&["--root", root, verb]);
            v.extend(os(&request));
            v.extend(os(extra));
            v
        };
        assert!(!run_cli(cmd("lookup", &[]), UNSET).unwrap());
        assert!(
            run_cli(
                cmd("store", &["--output", "out.wav", "--cost-usd", "0"]),
                UNSET
            )
            .unwrap()
        );
        assert!(run_cli(cmd("lookup", &[]), UNSET).unwrap());
        let ledger = fs::read_to_string(s.path(RECEIPT_FILE)).unwrap();
        let line: ReceiptLine = serde_json::from_str(ledger.trim_end()).unwrap();
        assert_eq!(line.cache, CacheState::Miss);
        assert_eq!(line.tier, Tier::Local);
        assert_eq!(line.output_sha256, Some(sha256_hex(b"RIFF")));
        assert!(
            run_cli(
                cmd("store", &["--output", "out.wav", "--tier", "cloud"]),
                UNSET
            )
            .is_err()
        );
        assert!(run_cli(cmd("store", &["--output", "../out.wav"]), UNSET).is_err());
        assert!(
            run_cli(
                cmd("store", &["--output", "out.wav", "--receipt", "../r"]),
                UNSET
            )
            .is_err()
        );
        assert!(run_cli(cmd("frobnicate", &[]), UNSET).is_err());
        assert!(run_cli(os(&["--root", root]), UNSET).is_err());
    }
}

/// Compiles and runs the README's Rust example as a doctest.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
