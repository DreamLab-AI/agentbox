//! `explainer-narrate`: per-sentence speech, the speech cache, retiming and `timing.json`.
//!
//! Every narration segment (one per non-journey scene, one per journey beat) is split into
//! sentences; each sentence is synthesised **separately** and the pieces are joined with an
//! explicit silence, because separately synthesised sentences lose their natural pause (a
//! measured finding). Sentence start and end times are exact sample counts, never estimates.
//!
//! The speech cache keeps *the take that was reviewed*: Pocket is not deterministic, so a hit
//! means "reuse the audio already approved", and a miss is a generation call that is counted in
//! the closing bill.
//!
//! Scene length is `max(lead + speech + breathing, lead + caption reading minimum)`, rounded up
//! to a whole frame. Speech is never time-stretched.
use crate::explainer::{
    args::{Args, Flag, wants_help},
    captions::{reading_minimum, split_sentences},
    cloud::{CloudGate, GateError},
    generation::{
        Cache, CacheState, Lookup, RECEIPT_FILE, ReceiptLine, Request, Tally, Tier, append_receipt,
        sha256_hex,
    },
    http::Curl,
    speech::{Pocket, SpeechProvider, synthesise},
    timing::{SCHEMA, Segment, Sentence, Timing, round_micro},
    wav::Pcm,
};
use crate::{acceptance, paths::Root};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
    path::{Component, Path, PathBuf},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Longest scene the tool will time, in seconds.
pub const MAX_SCENE_SECONDS: f64 = 300.0;
/// Endpoint of the estate's Pocket service.
pub const DEFAULT_ENDPOINT: &str = "http://pocket-tts:8000";
/// Name of the speech output inside a cache entry.
const SPEECH_FILE: &str = "speech.wav";
/// Allowance when rounding a frame count up, so that `2.0 + 0.5` at 24 fps is 60 frames, not 61.
const FRAME_EPSILON: f64 = 1e-6;

// ---- the plan, as far as audio needs it -------------------------------------------------------

#[derive(Debug, Deserialize)]
struct BeatView {
    mark: String,
    narration: Option<String>,
    spoken: Option<String>,
    duration: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct SceneView {
    id: String,
    kind: Option<String>,
    narration: Option<String>,
    spoken: Option<String>,
    duration: Option<f64>,
    #[serde(default)]
    beats: Vec<BeatView>,
}

/// The `music` block of a version 2 plan.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct MusicView {
    /// Path of the bed, relative to the production root once narrated.
    pub asset: Option<String>,
    /// Target loudness of the bed in the finished programme, in LUFS.
    pub bed_lufs: Option<f64>,
}

/// The fields of `plan.json` that the audio tools read. Everything else is ignored here and
/// carried through untouched.
#[derive(Debug, Deserialize)]
pub struct PlanView {
    schema_version: Option<u32>,
    repo_root: Option<String>,
    fps: Option<u32>,
    #[serde(default)]
    scenes: Vec<SceneView>,
    #[serde(default)]
    pronunciations: BTreeMap<String, String>,
    /// The optional music bed.
    pub music: Option<MusicView>,
}

/// One narration segment of a plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SegmentSpec {
    /// `<scene>` or `<scene>/<mark>`.
    pub id: String,
    /// The scene id.
    pub scene: String,
    /// Written narration.
    pub written: String,
    /// Text for the voice when it differs from the written narration.
    pub spoken: Option<String>,
}

impl SegmentSpec {
    /// File stem for the segment's WAV: the id with `/` replaced by `--`.
    #[must_use]
    pub fn stem(&self) -> String {
        self.id.replace('/', "--")
    }
}

fn plain_id(text: &str, extra_upper: bool) -> bool {
    !text.is_empty()
        && text.chars().all(|c| {
            c.is_ascii_lowercase()
                || c.is_ascii_digit()
                || c == '_'
                || c == '-'
                || (extra_upper && c.is_ascii_uppercase())
        })
}

impl PlanView {
    /// Read and validate a plan file.
    ///
    /// # Errors
    ///
    /// Fails when the file is not a plan the audio tools can time: a schema version other than
    /// 1 or 2, a missing `repo_root`, `fps` outside 1 to 60, no scenes, an unsafe or duplicate
    /// id, a scene without narration, or a journey scene with scene-level narration or no beats.
    pub fn load(path: &Path) -> Result<Self> {
        let bytes =
            fs::read(path).map_err(|e| format!("cannot read plan {}: {e}", path.display()))?;
        let plan: PlanView =
            serde_json::from_slice(&bytes).map_err(|e| format!("plan {}: {e}", path.display()))?;
        plan.check()?;
        Ok(plan)
    }

    fn check(&self) -> Result<()> {
        if !matches!(self.schema_version, Some(1 | 2)) {
            return Err("plan needs schema_version 1 or 2".into());
        }
        if self.repo_root.as_deref().is_none_or(str::is_empty) {
            return Err("plan needs repo_root".into());
        }
        if !self.fps.is_some_and(|f| (1..=60).contains(&f)) {
            return Err("plan needs fps between 1 and 60".into());
        }
        if self.scenes.is_empty() {
            return Err("plan needs scenes".into());
        }
        let mut ids = BTreeSet::new();
        for scene in &self.scenes {
            if !plain_id(&scene.id, false) || !ids.insert(scene.id.as_str()) {
                return Err(format!(
                    "scene IDs must be unique lowercase identifiers: {:?}",
                    scene.id
                )
                .into());
            }
            if scene.kind.as_deref() == Some("journey") {
                if scene.narration.is_some() || scene.spoken.is_some() {
                    return Err(format!(
                        "{}: a journey scene has no scene-level narration; put it on the beats",
                        scene.id
                    )
                    .into());
                }
                if scene.beats.is_empty() {
                    return Err(format!("{}: a journey scene needs beats", scene.id).into());
                }
                let mut marks = BTreeSet::new();
                for beat in &scene.beats {
                    if !plain_id(&beat.mark, true) || !marks.insert(beat.mark.as_str()) {
                        return Err(format!(
                            "{}: beat marks must be unique plain identifiers: {:?}",
                            scene.id, beat.mark
                        )
                        .into());
                    }
                    if beat
                        .narration
                        .as_deref()
                        .is_none_or(|n| n.trim().is_empty())
                    {
                        return Err(
                            format!("{}/{}: narration is required", scene.id, beat.mark).into()
                        );
                    }
                }
            } else if scene
                .narration
                .as_deref()
                .is_none_or(|n| n.trim().is_empty())
            {
                return Err(format!("{}: narration is required", scene.id).into());
            }
        }
        Ok(())
    }

    /// Frames per second.
    #[must_use]
    pub fn fps(&self) -> u32 {
        self.fps.unwrap_or(24)
    }

    /// The narration segments in programme order.
    #[must_use]
    pub fn segments(&self) -> Vec<SegmentSpec> {
        let mut out = Vec::new();
        for scene in &self.scenes {
            if scene.kind.as_deref() == Some("journey") {
                for beat in &scene.beats {
                    out.push(SegmentSpec {
                        id: format!("{}/{}", scene.id, beat.mark),
                        scene: scene.id.clone(),
                        written: beat.narration.clone().unwrap_or_default(),
                        spoken: beat.spoken.clone(),
                    });
                }
            } else {
                out.push(SegmentSpec {
                    id: scene.id.clone(),
                    scene: scene.id.clone(),
                    written: scene.narration.clone().unwrap_or_default(),
                    spoken: scene.spoken.clone(),
                });
            }
        }
        out
    }

    /// Length of the programme: the sum of the scene durations of a retimed plan.
    ///
    /// # Errors
    ///
    /// Fails when a scene (or, for a journey scene, a beat) has no `duration`: the plan was
    /// not retimed by `explainer-narrate`.
    pub fn programme_seconds(&self) -> Result<f64> {
        let mut total = 0.0;
        for scene in &self.scenes {
            if scene.kind.as_deref() == Some("journey") {
                for beat in &scene.beats {
                    total += beat.duration.ok_or_else(|| {
                        format!(
                            "{}/{}: beat has no duration; run explainer-narrate first",
                            scene.id, beat.mark
                        )
                    })?;
                }
            } else {
                total += scene.duration.ok_or_else(|| {
                    format!(
                        "{}: scene has no duration; run explainer-narrate first",
                        scene.id
                    )
                })?;
            }
        }
        Ok(total)
    }

    /// Check that a timing file covers exactly this plan's segments, in order.
    ///
    /// # Errors
    ///
    /// Fails naming the first missing, extra or misplaced segment, or a sentence count that
    /// differs from the written narration.
    pub fn check_timing(&self, timing: &Timing) -> Result<()> {
        let expected = self.segments();
        for (index, spec) in expected.iter().enumerate() {
            let Some(segment) = timing.segments.get(index) else {
                return Err(format!("timing has no segment {:?}", spec.id).into());
            };
            if segment.id != spec.id {
                return Err(format!(
                    "timing segment {index} is {:?}, the plan expects {:?}",
                    segment.id, spec.id
                )
                .into());
            }
            let written = split_sentences(&spec.written);
            if written.len() != segment.sentences.len() {
                return Err(format!(
                    "{}: timing has {} sentences, the plan's narration has {}",
                    spec.id,
                    segment.sentences.len(),
                    written.len()
                )
                .into());
            }
        }
        if timing.segments.len() > expected.len() {
            return Err(format!(
                "timing has an extra segment {:?}",
                timing.segments[expected.len()].id
            )
            .into());
        }
        Ok(())
    }
}

// ---- spoken text -----------------------------------------------------------------------------

/// If `hay` starts with `key` ignoring case, the number of bytes of `hay` it covers.
fn match_ci(hay: &str, key: &str) -> Option<usize> {
    let mut h = hay.char_indices();
    for k in key.chars() {
        let (_, c) = h.next()?;
        if !c.to_lowercase().eq(k.to_lowercase()) {
            return None;
        }
    }
    Some(h.next().map_or(hay.len(), |(i, _)| i))
}

/// Apply whole-token, case-insensitive pronunciation replacements.
///
/// A key matches only where the characters before and after it are not letters or digits, so
/// `cognitum.one` is replaced in `Visit Cognitum.one.` but not inside `xcognitum.onex`. Longer
/// keys win over shorter ones at the same position.
///
/// ```
/// use std::collections::BTreeMap;
/// use video_production_runtime::explainer::narrate::apply_pronunciations;
/// let map = BTreeMap::from([("cognitum.one".to_owned(), "cognitum dot one".to_owned())]);
/// assert_eq!(apply_pronunciations("Visit Cognitum.one.", &map), "Visit cognitum dot one.");
/// assert_eq!(apply_pronunciations("xcognitum.one", &map), "xcognitum.one");
/// ```
#[must_use]
pub fn apply_pronunciations(text: &str, map: &BTreeMap<String, String>) -> String {
    let mut keys: Vec<(&String, &String)> = map.iter().filter(|(k, _)| !k.is_empty()).collect();
    keys.sort_by_key(|(k, _)| std::cmp::Reverse(k.chars().count()));
    let mut out = String::with_capacity(text.len());
    let mut previous: Option<char> = None;
    let mut index = 0;
    while index < text.len() {
        let rest = &text[index..];
        let boundary_before = previous.is_none_or(|c| !c.is_alphanumeric());
        let hit = boundary_before
            .then(|| {
                keys.iter().find_map(|(key, value)| {
                    let len = match_ci(rest, key)?;
                    rest[len..]
                        .chars()
                        .next()
                        .is_none_or(|c| !c.is_alphanumeric())
                        .then_some((len, value))
                })
            })
            .flatten();
        if let Some((len, value)) = hit {
            out.push_str(value);
            previous = value.chars().last();
            index += len;
        } else {
            let c = rest.chars().next().expect("index is inside the text");
            out.push(c);
            previous = Some(c);
            index += c.len_utf8();
        }
    }
    out
}

/// The text sent to the voice for each written sentence of a segment.
///
/// With a `spoken` override its sentence count must equal the written one; otherwise the
/// pronunciation map is applied to each written sentence (written text is split first, so a
/// replacement can never change where sentences end).
///
/// # Errors
///
/// Fails naming the segment when the override has a different sentence count.
pub fn spoken_sentences(
    spec: &SegmentSpec,
    written: &[String],
    pronunciations: &BTreeMap<String, String>,
) -> Result<Vec<String>> {
    match &spec.spoken {
        Some(spoken) => {
            let sentences = split_sentences(spoken);
            if sentences.len() != written.len() {
                return Err(format!(
                    "{}: `spoken` has {} sentences but the written narration has {}; they must match",
                    spec.id,
                    sentences.len(),
                    written.len()
                )
                .into());
            }
            Ok(sentences)
        }
        None => Ok(written
            .iter()
            .map(|s| apply_pronunciations(s, pronunciations))
            .collect()),
    }
}

// ---- timing ----------------------------------------------------------------------------------

/// Whole frames needed for a segment: `max(lead + speech + breathing, lead + reading floor)`
/// rounded up.
#[must_use]
pub fn retime_frames(speech: f64, written: &str, fps: u32, lead: f64, breathing: f64) -> u64 {
    let seconds = (lead + speech + breathing).max(lead + reading_minimum(written));
    (seconds * f64::from(fps) - FRAME_EPSILON).ceil().max(1.0) as u64
}

/// Segment length in seconds on the frame grid. See [`retime_frames`].
///
/// ```
/// use video_production_runtime::explainer::narrate::retime;
/// // Parity with the Python `retime(2.1, 'A short line.', 24, .3)`.
/// assert_eq!(retime(2.1, "A short line.", 24, 0.0, 0.3), 58.0 / 24.0);
/// assert!(retime(0.1, &"A complex explanation takes time to read. ".repeat(10), 24, 0.0, 0.3) >= 15.0);
/// ```
#[must_use]
pub fn retime(speech: f64, written: &str, fps: u32, lead: f64, breathing: f64) -> f64 {
    retime_frames(speech, written, fps, lead, breathing) as f64 / f64::from(fps)
}

// ---- options and the run ---------------------------------------------------------------------

/// Which speech provider to use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProviderChoice {
    /// The local Pocket service (default).
    Pocket,
    /// ElevenLabs behind the authorisation gate (scaffold, unverified).
    ElevenLabs,
    /// fal behind the authorisation gate (scaffold, unverified).
    Fal,
}

impl std::str::FromStr for ProviderChoice {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, String> {
        match s {
            "pocket" => Ok(Self::Pocket),
            "elevenlabs" => Ok(Self::ElevenLabs),
            "fal" => Ok(Self::Fal),
            other => Err(format!(
                "unknown provider {other:?}; expected pocket, elevenlabs or fal"
            )),
        }
    }
}

/// Settings for one narration run.
#[derive(Clone, Debug)]
pub struct Options {
    /// Plan file, relative to the production root.
    pub plan: PathBuf,
    /// New output directory, relative to the production root.
    pub output: PathBuf,
    /// Speech provider.
    pub provider: ProviderChoice,
    /// Voice name (Pocket) or id (cloud).
    pub voice: String,
    /// Base URL override: Pocket's service, or a cloud provider's API base.
    pub endpoint: Option<String>,
    /// Playback speed; only `1.0` is accepted.
    pub speed: f64,
    /// Silence after the last sentence of a segment, in seconds.
    pub breathing: f64,
    /// Silence before the first sentence of a segment, in seconds.
    pub lead: f64,
    /// Silence between sentences, in seconds.
    pub sentence_gap: f64,
}

impl Options {
    /// Options with the documented defaults.
    #[must_use]
    pub fn new(plan: PathBuf, output: PathBuf) -> Self {
        Self {
            plan,
            output,
            provider: ProviderChoice::Pocket,
            voice: "alba".into(),
            endpoint: None,
            speed: 1.0,
            breathing: 0.3,
            lead: 0.3,
            sentence_gap: 0.25,
        }
    }

    fn validate(&self) -> Result<()> {
        if (self.speed - 1.0).abs() > f64::EPSILON {
            return Err(format!(
                "--speed {} refused: speech is never time-stretched and Pocket synthesises at speed 1.0; change the wording or the voice instead",
                self.speed
            )
            .into());
        }
        for (name, value, max) in [
            ("--breathing", self.breathing, 3.0),
            ("--lead", self.lead, 3.0),
            ("--sentence-gap", self.sentence_gap, 2.0),
        ] {
            if !(value.is_finite() && (0.0..=max).contains(&value)) {
                return Err(format!("{name} must be between 0 and {max} seconds").into());
            }
        }
        if self.voice.is_empty() {
            return Err("--voice must not be empty".into());
        }
        Ok(())
    }
}

/// What a run produced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// Root-relative path of the retimed plan.
    pub plan: String,
    /// Cache hits and misses.
    pub tally: Tally,
}

/// Lexically resolve `.` and `..` without touching the file system.
fn normalise(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// Normalise a plan path (relative to `plan_dir`, which is the production root) to a
/// root-relative one.
///
/// With `allow_outside` a path that leaves the root is kept as an absolute path instead of
/// being refused (`repo_root` and `font_file` may legitimately live elsewhere).
fn rebase(root: &Root, plan_dir: &Path, text: &str, allow_outside: bool) -> Result<String> {
    let path = Path::new(text);
    let absolute = normalise(&if path.is_absolute() {
        path.to_path_buf()
    } else {
        plan_dir.join(path)
    });
    match absolute.strip_prefix(root.dir()) {
        Ok(relative) if !relative.as_os_str().is_empty() => {
            Ok(relative.to_string_lossy().replace('\\', "/"))
        }
        Ok(_) if allow_outside => Ok(".".into()),
        _ if allow_outside => Ok(absolute.to_string_lossy().into_owned()),
        _ => Err(format!("plan path {text:?} lies outside the production root").into()),
    }
}

fn rebase_field(
    root: &Root,
    plan_dir: &Path,
    object: &mut Value,
    key: &str,
    allow_outside: bool,
) -> Result<()> {
    if let Some(text) = object.get(key).and_then(Value::as_str).map(str::to_owned) {
        object[key] = json!(rebase(root, plan_dir, &text, allow_outside)?);
    }
    Ok(())
}

/// A cloud provider's host is fixed in code, so its key cannot be sent anywhere else.
fn cloud_endpoint_is_fixed(options: &Options) -> Result<()> {
    if options.endpoint.is_some() {
        return Err("--endpoint applies to the local pocket provider only; \
                    a cloud provider's host is fixed"
            .into());
    }
    Ok(())
}

fn silence(rate: u32, seconds: f64) -> usize {
    (f64::from(rate) * seconds).round() as usize
}

/// A directory removed on drop unless disarmed, so a failed run leaves no `.narration-*`.
struct Staging {
    dir: PathBuf,
    armed: bool,
}

impl Drop for Staging {
    fn drop(&mut self) {
        if self.armed {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }
}

struct SegmentResult {
    spec: SegmentSpec,
    sentences: Vec<(String, f64, f64)>,
    speech_seconds: f64,
    wav: Vec<u8>,
    audio_sha256: String,
    hits: u32,
    misses: u32,
    take_requests: Vec<(String, CacheState)>,
}

/// Run narration. `log` receives the per-segment progress lines.
///
/// # Errors
///
/// Fails with a one-line message on invalid options or plan, an existing output directory,
/// an unreachable or misbehaving speech service, a refused or blocked cloud request, empty or
/// silent audio, a scene over 300 seconds, or any I/O error. Nothing is left behind on failure
/// except cache entries for sentences that were already generated.
pub fn run(
    root: &Root,
    options: &Options,
    curl: &Curl,
    lookup: &dyn Fn(&str) -> Option<String>,
    log: &mut dyn std::io::Write,
) -> Result<Outcome> {
    options.validate()?;
    let plan_path = root.resolve(&options.plan)?;
    let output = root.resolve(&options.output)?;
    if output.exists() {
        return Err("output already exists; choose a new narration directory".into());
    }
    let plan_text = fs::read(&plan_path)
        .map_err(|e| format!("cannot read plan {}: {e}", plan_path.display()))?;
    let plan = PlanView::load(&plan_path)?;
    let mut result: Value = serde_json::from_slice(&plan_text)?;
    // One rule in every tool: a path in a plan is relative to the production root.
    let plan_dir = root.dir().to_path_buf();
    let specs = plan.segments();
    let fps = plan.fps();
    // Each segment writes `<stem>.wav`; two ids must never share one (`a--b/c` and `a/b--c`).
    let mut stems = BTreeSet::new();
    for spec in &specs {
        if !stems.insert(spec.stem()) {
            return Err(format!(
                "segment {} would write the same audio file as another segment ({}.wav); \
                 rename the scene or the mark",
                spec.id,
                spec.stem()
            )
            .into());
        }
    }

    // Provider and gate.
    let ledger = root.dir().join(RECEIPT_FILE);
    let (provider, gate): (Box<dyn SpeechProvider>, Option<CloudGate>) = match options.provider {
        ProviderChoice::Pocket => {
            let endpoint = options
                .endpoint
                .clone()
                .unwrap_or_else(|| DEFAULT_ENDPOINT.to_owned());
            (Box::new(Pocket::probe(curl, &endpoint)?), None)
        }
        ProviderChoice::ElevenLabs => {
            cloud_endpoint_is_fixed(options)?;
            let p = crate::explainer::cloud::ElevenLabs::default();
            (
                Box::new(p),
                Some(
                    CloudGate::open(root.dir(), "elevenlabs", &ledger)
                        .map_err(|e: GateError| Box::new(e) as Box<dyn Error>)?,
                ),
            )
        }
        ProviderChoice::Fal => {
            cloud_endpoint_is_fixed(options)?;
            let p = crate::explainer::cloud::Fal::default();
            (
                Box::new(p),
                Some(
                    CloudGate::open(root.dir(), "fal", &ledger)
                        .map_err(|e: GateError| Box::new(e) as Box<dyn Error>)?,
                ),
            )
        }
    };
    let rate = provider.sample_rate();
    let cache = Cache::in_root(root.dir());

    let parent = output.parent().ok_or("output has no parent directory")?;
    fs::create_dir_all(parent)?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let mut staging = Staging {
        dir: parent.join(format!(".narration-{}-{stamp}", std::process::id())),
        armed: true,
    };
    fs::create_dir(&staging.dir)?;

    let mut tally = Tally::default();
    let mut results: Vec<SegmentResult> = Vec::new();
    for spec in &specs {
        let written = split_sentences(&spec.written);
        let spoken = spoken_sentences(spec, &written, &plan.pronunciations)?;
        let mut samples: Vec<i16> = Vec::new();
        let mut sentences = Vec::new();
        let (mut hits, mut misses) = (0, 0);
        let mut take_requests = Vec::new();
        for (index, (text, say)) in written.iter().zip(&spoken).enumerate() {
            let request = Request {
                provider: provider.name().to_owned(),
                model: provider.model().to_owned(),
                weights: Vec::new(),
                params: provider.key_params(&options.voice),
                input_sha256: Vec::new(),
                text: Some(say.clone()),
            };
            let hash = request.hash();
            let (pcm, state) = match cache.lookup(&request)? {
                Lookup::Hit(entry) => {
                    let pcm = Pcm::parse(&fs::read(entry.path(SPEECH_FILE))?)?;
                    if pcm.rate != rate {
                        return Err(format!(
                            "{}: cached take is {} Hz, expected {rate} Hz",
                            spec.id, pcm.rate
                        )
                        .into());
                    }
                    append_receipt(
                        &ledger,
                        &ReceiptLine {
                            request_sha256: hash.clone(),
                            provider: provider.name().to_owned(),
                            model: provider.model().to_owned(),
                            tier: provider.tier(),
                            cache: CacheState::Hit,
                            cost_usd: 0.0,
                            gpu_seconds: None,
                            output_sha256: entry.outputs.get(SPEECH_FILE).cloned(),
                            data_classes: Vec::new(),
                        },
                    )?;
                    (pcm, CacheState::Hit)
                }
                found => {
                    if let Lookup::Stale(why) = found {
                        writeln!(log, "{}: discarding stale cached take: {why}", spec.id)?;
                    }
                    // A cloud call is written to the ledger the moment it has been paid for, so
                    // a reply that cannot be decoded still counts against the spend cap.
                    let provider_ref = provider.as_ref();
                    let mut on_paid = |cost: f64| -> Result<()> {
                        append_receipt(
                            &ledger,
                            &ReceiptLine {
                                request_sha256: hash.clone(),
                                provider: provider_ref.name().to_owned(),
                                model: provider_ref.model().to_owned(),
                                tier: provider_ref.tier(),
                                cache: CacheState::Miss,
                                cost_usd: cost,
                                gpu_seconds: None,
                                output_sha256: None,
                                data_classes: provider_ref
                                    .data_classes()
                                    .iter()
                                    .map(ToString::to_string)
                                    .collect(),
                            },
                        )
                    };
                    let (pcm, _cost) = synthesise(
                        provider_ref,
                        curl,
                        gate.as_ref(),
                        lookup,
                        &options.voice,
                        say,
                        &mut on_paid,
                    )
                    .map_err(|e| format!("{} sentence {}: {e}", spec.id, index + 1))?;
                    let entry = cache.store(&request, &[(SPEECH_FILE, &pcm.to_wav())])?;
                    if provider.tier() == Tier::Local {
                        append_receipt(
                            &ledger,
                            &ReceiptLine {
                                request_sha256: hash.clone(),
                                provider: provider.name().to_owned(),
                                model: provider.model().to_owned(),
                                tier: Tier::Local,
                                cache: CacheState::Miss,
                                cost_usd: 0.0,
                                gpu_seconds: None,
                                output_sha256: entry.outputs.get(SPEECH_FILE).cloned(),
                                data_classes: Vec::new(),
                            },
                        )?;
                    }
                    (pcm, CacheState::Miss)
                }
            };
            match state {
                CacheState::Hit => hits += 1,
                CacheState::Miss => misses += 1,
            }
            tally.record(state);
            take_requests.push((hash, state));
            if !samples.is_empty() {
                samples.resize(samples.len() + silence(rate, options.sentence_gap), 0);
            }
            let start = samples.len() as f64 / f64::from(rate);
            samples.extend_from_slice(&pcm.samples);
            sentences.push((text.clone(), start, samples.len() as f64 / f64::from(rate)));
        }
        let joined = Pcm { rate, samples };
        let wav = joined.to_wav();
        writeln!(
            log,
            "{}: {} sentences, {hits} cache hits, {misses} misses, {:.2} s of speech",
            spec.id,
            written.len(),
            joined.seconds()
        )?;
        results.push(SegmentResult {
            spec: spec.clone(),
            sentences,
            speech_seconds: joined.seconds(),
            audio_sha256: sha256_hex(&wav),
            wav,
            hits,
            misses,
            take_requests,
        });
    }

    // Retime and lay the segments on the programme clock.
    let mut segments: Vec<Segment> = Vec::new();
    let mut durations: BTreeMap<String, f64> = BTreeMap::new();
    let mut scene_totals: BTreeMap<String, f64> = BTreeMap::new();
    let mut clock = 0.0_f64;
    for r in &results {
        let duration = retime(
            r.speech_seconds,
            &r.spec.written,
            fps,
            options.lead,
            options.breathing,
        );
        durations.insert(r.spec.id.clone(), duration);
        let total = scene_totals.entry(r.spec.scene.clone()).or_default();
        *total += duration;
        if *total > MAX_SCENE_SECONDS {
            return Err(format!(
                "{}: narration exceeds {MAX_SCENE_SECONDS} seconds; split the scene",
                r.spec.scene
            )
            .into());
        }
        let audio = root.rel(&output.join(format!("{}.wav", r.spec.stem())))?;
        segments.push(Segment {
            id: r.spec.id.clone(),
            scene: r.spec.scene.clone(),
            start: round_micro(clock),
            duration: round_micro(duration),
            audio,
            audio_sha256: r.audio_sha256.clone(),
            sentences: r
                .sentences
                .iter()
                .map(|(text, start, end)| Sentence {
                    text: text.clone(),
                    start: round_micro(clock + options.lead + start),
                    end: round_micro(clock + options.lead + end),
                })
                .collect(),
        });
        clock += duration;
    }
    let timing = Timing {
        schema: SCHEMA.into(),
        lead: options.lead,
        segments,
    };
    timing.validate()?;

    // The retimed plan: durations and audio paths in, paths made root-relative. It carries
    // the lead, so a compositor without the timing file still places speech where the mix does.
    result["audio_lead"] = json!(options.lead);
    rebase_field(root, &plan_dir, &mut result, "repo_root", true)?;
    rebase_field(root, &plan_dir, &mut result, "font_file", false)?;
    if result.get("music").is_some_and(Value::is_object) {
        rebase_field(root, &plan_dir, &mut result["music"], "asset", false)?;
        rebase_field(root, &plan_dir, &mut result["music"], "provenance", false)?;
    }
    let scenes = result["scenes"]
        .as_array_mut()
        .ok_or("plan scenes must be an array")?;
    for scene in scenes {
        rebase_field(root, &plan_dir, scene, "asset", false)?;
        rebase_field(root, &plan_dir, scene, "events", false)?;
        if scene.get("generation").is_some_and(Value::is_object) {
            rebase_field(root, &plan_dir, &mut scene["generation"], "workflow", false)?;
            rebase_field(root, &plan_dir, &mut scene["generation"], "receipt", false)?;
        }
        let id = scene["id"].as_str().unwrap_or_default().to_owned();
        if scene["kind"] == "journey" {
            let mut sum = 0.0;
            for beat in scene["beats"].as_array_mut().into_iter().flatten() {
                let key = format!("{id}/{}", beat["mark"].as_str().unwrap_or_default());
                let duration = durations[&key];
                beat["duration"] = json!(round_micro(duration));
                beat["audio"] =
                    json!(root.rel(&output.join(format!("{}.wav", key.replace('/', "--"))))?);
                sum += duration;
            }
            scene["duration"] = json!(round_micro(sum));
        } else {
            scene["duration"] = json!(round_micro(durations[&id]));
            scene["audio"] = json!(root.rel(&output.join(format!("{id}.wav")))?);
        }
    }

    // Receipt.
    let mut receipt = json!({
        "schema": "explainer-narration-receipt/1",
        "provider": provider.name(),
        "model": provider.model(),
        "endpoint": options.endpoint.clone().unwrap_or_else(|| if options.provider == ProviderChoice::Pocket { DEFAULT_ENDPOINT.to_owned() } else { "provider default".to_owned() }),
        "voice": options.voice,
        "sample_rate": rate,
        "speed": 1.0,
        "lead": options.lead,
        "breathing": options.breathing,
        "sentence_gap": options.sentence_gap,
        "fps": fps,
        "generation": {"calls": tally.misses, "cache_hits": tally.hits},
        "segments": results.iter().zip(&timing.segments).map(|(r, t)| json!({
            "id": r.spec.id,
            "speech_seconds": round_micro(r.speech_seconds),
            "segment_seconds": t.duration,
            "audio": t.audio,
            "audio_sha256": r.audio_sha256,
            "cache": match (r.hits, r.misses) { (_, 0) => "hit", (0, _) => "miss", _ => "partial" },
            "sentences": r.take_requests.iter().map(|(hash, state)| json!({"request_sha256": hash, "cache": state})).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
    });
    acceptance::stamp(&mut receipt);

    fs::write(
        staging.dir.join("plan.json"),
        serde_json::to_vec_pretty(&result)?,
    )?;
    fs::write(
        staging.dir.join("timing.json"),
        serde_json::to_vec_pretty(&timing)?,
    )?;
    fs::write(
        staging.dir.join("narration-receipt.json"),
        serde_json::to_vec_pretty(&receipt)?,
    )?;
    for r in &results {
        fs::write(staging.dir.join(format!("{}.wav", r.spec.stem())), &r.wav)?;
    }
    fs::rename(&staging.dir, &output)?;
    staging.armed = false;
    writeln!(log, "{}", tally.summary())?;
    Ok(Outcome {
        plan: root.rel(&output.join("plan.json"))?,
        tally,
    })
}

/// Usage text of `explainer-narrate`.
pub const USAGE: &str = "\
explainer-narrate — per-sentence speech, retimed plan, timing.json and receipt

usage: explainer-narrate [--root DIR] --plan PLAN.json --output NEW_DIR
         [--provider pocket|elevenlabs|fal] [--voice alba] [--endpoint URL]
         [--breathing 0.3] [--lead 0.3] [--sentence-gap 0.25] [--speed 1.0]

Each sentence is synthesised separately and joined with --sentence-gap seconds of silence.
The speech cache keeps the reviewed take (Pocket is not deterministic); the closing line is
the number of generation calls, which is the bill. --speed other than 1.0 is refused: speech
is never time-stretched. The endpoint defaults to $POCKET_TTS_URL, else http://pocket-tts:8000.
Cloud providers need cloud-authorisation.json in the root and their key in the environment
(ELEVENLABS_API_KEY, FAL_KEY); they are unverified against the live APIs.
Writes NEW_DIR/{plan.json,timing.json,narration-receipt.json,<segment>.wav}; NEW_DIR must not exist.
Set VP_CURL to use a different curl program.
";

/// Run the `explainer-narrate` command line.
///
/// # Errors
///
/// As [`run`], plus argument errors.
pub fn run_cli(raw: Vec<std::ffi::OsString>) -> Result<()> {
    use crate::paths::take_root_option;
    if wants_help(&raw) {
        print!("{USAGE}");
        return Ok(());
    }
    let mut raw = raw;
    let root = Root::new(&take_root_option(&mut raw)?)?;
    let args = Args::parse(
        raw,
        &[
            Flag::Single("--plan"),
            Flag::Single("--output"),
            Flag::Single("--provider"),
            Flag::Single("--voice"),
            Flag::Single("--endpoint"),
            Flag::Single("--breathing"),
            Flag::Single("--lead"),
            Flag::Single("--sentence-gap"),
            Flag::Single("--speed"),
        ],
    )?;
    let mut options = Options::new(
        PathBuf::from(args.require("--plan")?),
        PathBuf::from(args.require("--output")?),
    );
    if let Some(p) = args.get("--provider") {
        options.provider = p.parse()?;
    }
    if let Some(v) = args.get("--voice") {
        v.clone_into(&mut options.voice);
    }
    options.endpoint = args.get("--endpoint").map(str::to_owned).or_else(|| {
        (options.provider == ProviderChoice::Pocket)
            .then(|| std::env::var("POCKET_TTS_URL").ok())
            .flatten()
            .filter(|v| !v.is_empty())
    });
    options.breathing = args.number("--breathing")?.unwrap_or(options.breathing);
    options.lead = args.number("--lead")?.unwrap_or(options.lead);
    options.sentence_gap = args
        .number("--sentence-gap")?
        .unwrap_or(options.sentence_gap);
    options.speed = args.number("--speed")?.unwrap_or(options.speed);
    let lookup = |name: &str| std::env::var(name).ok();
    let curl = Curl::from_lookup(&lookup);
    let outcome = run(&root, &options, &curl, &lookup, &mut std::io::stdout())?;
    println!("{}", outcome.plan);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect()
    }

    #[test]
    fn retime_matches_the_python_tests_with_lead_zero() {
        assert_eq!(retime(2.1, "A short line.", 24, 0.0, 0.3), 58.0 / 24.0);
        let seconds = retime(
            0.1,
            &"A complex explanation takes time to read.".repeat(10),
            24,
            0.0,
            0.3,
        );
        assert!(seconds >= 15.0);
        assert!((seconds * 24.0 - (seconds * 24.0).round()).abs() < 1e-9);
    }

    #[test]
    fn frame_rounding_ignores_float_noise_but_never_rounds_down() {
        // 2.0 + 0.5 at 24 fps is exactly 60 frames; naive ceil of 60.00000000000001 would give 61.
        assert_eq!(retime_frames(2.0, "Hi.", 24, 0.0, 0.5), 60);
        assert_eq!(retime_frames(2.0, "Hi.", 24, 0.0, 0.52), 61);
        assert_eq!(
            retime_frames(0.0, "Hi.", 30, 0.0, 0.0),
            30,
            "the one-second caption floor applies"
        );
    }

    #[test]
    fn the_lead_counts_towards_the_segment_length() {
        let with_lead = retime(3.0, "A line.", 24, 0.3, 0.3);
        assert!((3.6..3.7).contains(&with_lead));
    }

    #[test]
    fn pronunciations_are_whole_token_and_case_insensitive() {
        let m = map(&[("cognitum.one", "cognitum dot one"), ("ui", "you eye")]);
        assert_eq!(
            apply_pronunciations("Visit Cognitum.ONE.", &m),
            "Visit cognitum dot one."
        );
        assert_eq!(
            apply_pronunciations("(cognitum.one) works", &m),
            "(cognitum dot one) works"
        );
        assert_eq!(
            apply_pronunciations("The UI is built. Quick, fluid.", &m),
            "The you eye is built. Quick, fluid."
        );
        assert_eq!(
            apply_pronunciations("xcognitum.one and cognitum.onex", &m),
            "xcognitum.one and cognitum.onex"
        );
        assert_eq!(
            apply_pronunciations("Ünïcode ok, ui!", &m),
            "Ünïcode ok, you eye!"
        );
    }

    #[test]
    fn a_longer_key_wins_and_replacements_are_not_rescanned() {
        let m = map(&[("a", "b"), ("a b", "c a")]);
        assert_eq!(apply_pronunciations("a b a", &m), "c a b");
    }

    #[test]
    fn sentences_are_split_before_pronunciations_are_applied() {
        let spec = SegmentSpec {
            id: "s".into(),
            scene: "s".into(),
            written: "Go to cognitum.one. Then stop.".into(),
            spoken: None,
        };
        let written = split_sentences(&spec.written);
        let spoken = spoken_sentences(
            &spec,
            &written,
            &map(&[("cognitum.one", "cognitum dot one")]),
        )
        .unwrap();
        assert_eq!(spoken, ["Go to cognitum dot one.", "Then stop."]);
    }

    #[test]
    fn a_spoken_override_must_have_the_same_sentence_count_and_names_the_segment() {
        let spec = SegmentSpec {
            id: "tour/ch1".into(),
            scene: "tour".into(),
            written: "One. Two.".into(),
            spoken: Some("One and two.".into()),
        };
        let e = spoken_sentences(&spec, &split_sentences(&spec.written), &BTreeMap::new())
            .unwrap_err()
            .to_string();
        assert!(
            e.contains("tour/ch1") && e.contains("1 sentences") && e.contains("has 2"),
            "{e}"
        );
        let ok = SegmentSpec {
            spoken: Some("Won. Too.".into()),
            ..spec
        };
        assert_eq!(
            spoken_sentences(&ok, &split_sentences(&ok.written), &BTreeMap::new()).unwrap(),
            ["Won.", "Too."]
        );
    }

    #[test]
    fn options_reject_speed_and_out_of_range_gaps_before_any_network_use() {
        let mut o = Options::new("p.json".into(), "out".into());
        assert!(o.validate().is_ok());
        o.speed = 1.2;
        assert!(
            o.validate()
                .unwrap_err()
                .to_string()
                .contains("never time-stretched")
        );
        o.speed = 1.0;
        o.sentence_gap = -0.1;
        assert!(o.validate().is_err());
        o.sentence_gap = 0.25;
        o.breathing = f64::NAN;
        assert!(o.validate().is_err());
    }

    #[test]
    fn provider_names_parse() {
        assert_eq!(
            "pocket".parse::<ProviderChoice>().unwrap(),
            ProviderChoice::Pocket
        );
        assert!("openai".parse::<ProviderChoice>().is_err());
    }

    fn view(json: &Value) -> Result<PlanView> {
        let plan: PlanView = serde_json::from_value(json.clone())?;
        plan.check()?;
        Ok(plan)
    }

    #[test]
    fn the_plan_view_accepts_v1_and_v2_and_enumerates_segments() {
        let plan = view(&json!({
            "schema_version": 2, "repo_root": ".", "fps": 24, "width": 1280, "unknown": [1],
            "scenes": [
                {"id": "intro", "kind": "title", "narration": "Hello."},
                {"id": "tour", "kind": "journey", "beats": [
                    {"mark": "ch1", "narration": "Opens."}, {"mark": "ch1-result", "narration": "Books."}]}
            ]
        }))
        .unwrap();
        let ids: Vec<String> = plan.segments().into_iter().map(|s| s.id).collect();
        assert_eq!(ids, ["intro", "tour/ch1", "tour/ch1-result"]);
        assert_eq!(plan.segments()[1].stem(), "tour--ch1");
    }

    #[test]
    fn the_plan_view_refuses_what_the_python_refused_and_the_new_journey_mistakes() {
        let base = |scenes: Value| json!({"schema_version": 1, "repo_root": ".", "fps": 24, "scenes": scenes});
        for scenes in [
            json!(["intro"]),
            json!([{"id": "../bad", "narration": "Hello"}]),
            json!([{"id": "a", "narration": "x"}, {"id": "a", "narration": "y"}]),
            json!([{"id": "a"}]),
            json!([{"id": "t", "kind": "journey", "narration": "no", "beats": [{"mark": "m", "narration": "x"}]}]),
            json!([{"id": "t", "kind": "journey", "beats": []}]),
            json!([{"id": "t", "kind": "journey", "beats": [{"mark": "m", "narration": "x"}, {"mark": "m", "narration": "y"}]}]),
        ] {
            assert!(view(&base(scenes.clone())).is_err(), "{scenes}");
        }
        assert!(view(&json!({"schema_version": 3, "repo_root": ".", "fps": 24, "scenes": [{"id":"a","narration":"x"}]})).is_err());
        assert!(view(&json!({"schema_version": 1, "repo_root": ".", "fps": 61, "scenes": [{"id":"a","narration":"x"}]})).is_err());
    }

    #[test]
    fn rebase_is_lexical_and_root_confined() {
        let root = Root::new(Path::new("/")).unwrap();
        let _ = root; // `/` always exists; the real checks use a scratch root below.
        let s = crate::media::testutil::Scratch::new("rebase");
        let root = Root::new(&s.0).unwrap();
        let plan_dir = root.dir().join("plans");
        assert_eq!(
            rebase(&root, &plan_dir, "../assets/a.png", false).unwrap(),
            "assets/a.png"
        );
        assert_eq!(
            rebase(&root, &plan_dir, "a.png", false).unwrap(),
            "plans/a.png"
        );
        assert!(rebase(&root, &plan_dir, "../../escape.png", false).is_err());
        assert_eq!(rebase(&root, &plan_dir, "..", true).unwrap(), ".");
        assert_eq!(
            rebase(&root, &plan_dir, "../../repo", true).unwrap(),
            root.dir().parent().unwrap().join("repo").to_string_lossy()
        );
    }
}
