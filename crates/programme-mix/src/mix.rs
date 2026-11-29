//! `programme-mix`: one programme mix from voice segments and an optional constant bed.
//!
//! The loudness policy is deliberately plain, because a measured test showed that single-pass
//! dynamic `loudnorm` makes a music bed jump by about 5 dB at scene cuts:
//!
//! 1. Voice segments are placed at `segment start + lead` on a 48 kHz stereo timeline.
//! 2. The voice track is measured (EBU R128 integrated loudness) and given **one fixed gain**
//!    to the target, so that the bed level below means "in the finished programme".
//! 3. The optional bed is looped with 1.5 s triangular crossfades to cover the programme,
//!    measured, given **one fixed gain** to its own level (default -38 LUFS), then faded in
//!    over 0.8 s and out over 2.5 s. There is no ducking.
//! 4. The two are summed, the sum is measured, and **one fixed gain** brings it to the target
//!    (default -16 LUFS); `alimiter` then holds the peak at the ceiling (default -1.5 dBFS).
//! 5. The result is measured again and recorded. Output length must equal the programme
//!    length within 0.1 s and the final loudness must be within 1 LU of the target.
//!
//! `alimiter` is a sample-peak limiter, so the *true* peak is measured afterwards and recorded;
//! a true peak above the ceiling by more than 0.1 dB is reported as a warning.
//!
//! Every input file named by the plan or the timing file is opened by ffmpeg and ffprobe with
//! `-protocol_whitelist file`, so a crafted media file cannot make them fetch a URL.
//!
//! # Receipt
//!
//! `mix-receipt.json` is written beside the output (schema `programme-mix-receipt/1`), only
//! after the mix itself is in place. Its top-level fields are listed in [`RECEIPT_FIELDS`];
//! a caller may add more through [`Options::extra_receipt`].
use crate::{
    args::{Args, wants_help},
    hash::{sha256_file, sha256_hex},
    paths::{Root, take_root_option},
    plan::Plan,
    timing::{Timing, round_micro},
    wav::Pcm,
};
use serde_json::{Map, Value, json};
use std::{
    error::Error,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Output sample rate.
pub const SAMPLE_RATE: u32 = 48_000;
/// Crossfade between repeats of the bed, in seconds.
pub const BED_CROSSFADE: f64 = 1.5;
/// Bed fade-in, in seconds.
pub const BED_FADE_IN: f64 = 0.8;
/// Bed fade-out, in seconds.
pub const BED_FADE_OUT: f64 = 2.5;
/// Largest allowed difference between the output and programme lengths, in seconds.
pub const LENGTH_TOLERANCE: f64 = 0.1;
/// Largest allowed distance of the final loudness from the target, in LU.
pub const LOUDNESS_TOLERANCE: f64 = 1.0;
/// Segment loudness spread above which a warning is recorded, in LU.
pub const SEGMENT_SPREAD_WARNING: f64 = 3.0;
/// How far above the ceiling a measured true peak may be before it is reported, in dB.
const TRUE_PEAK_SLACK: f64 = 0.1;
/// Most copies of a short bed that will be chained.
const MAX_BED_COPIES: usize = 400;
/// ffmpeg/ffprobe input options that confine an input to the local file system.
const SAFE_INPUT: [&str; 2] = ["-protocol_whitelist", "file"];

/// The top-level fields that [`run`] writes to `mix-receipt.json`.
///
/// | Field | Meaning |
/// |---|---|
/// | `schema` | `"programme-mix-receipt/1"` |
/// | `output`, `output_sha256` | root-relative path and SHA-256 of the mix |
/// | `plan`, `timing` | root-relative paths of the inputs |
/// | `programme_seconds`, `output_seconds` | planned and measured length |
/// | `sample_rate`, `channels` | 48000 and 2 |
/// | `lead` | the timing file's lead, in seconds |
/// | `target_lufs`, `true_peak_ceiling_dbtp` | the targets used |
/// | `voice` | `measured_lufs`, `gain_db` of the voice track |
/// | `bed` | `null`, or `asset`, `asset_sha256`, `asset_seconds`, `repeats`, `crossfade_seconds`, `measured_lufs`, `target_lufs`, `gain_db`, `fade_in_seconds`, `fade_out_seconds`, `ducking` (always `false`) |
/// | `sum` | `measured_lufs`, `gain_db` of the voice-plus-bed sum |
/// | `limiter` | `filter` (`"alimiter"`), `limit_linear` |
/// | `final` | `integrated_lufs`, `true_peak_dbtp` of the written mix |
/// | `segments` | per segment: `id`, `audio`, `audio_sha256`, `voice_start`, `voice_end`, `next_boundary`, `lufs` |
/// | `warnings` | non-fatal observations |
///
/// [`Options::extra_receipt`] may not reuse any of these names.
pub const RECEIPT_FIELDS: [&str; 19] = [
    "schema",
    "output",
    "output_sha256",
    "plan",
    "timing",
    "programme_seconds",
    "output_seconds",
    "sample_rate",
    "channels",
    "lead",
    "target_lufs",
    "true_peak_ceiling_dbtp",
    "voice",
    "bed",
    "sum",
    "limiter",
    "final",
    "segments",
    "warnings",
];

/// Integrated loudness and true peak of an audio file.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loudness {
    /// EBU R128 integrated loudness in LUFS.
    pub integrated: f64,
    /// True peak in dBTP.
    pub true_peak: f64,
}

/// Parse the summary block that ffmpeg's `ebur128` filter logs at the end of a run.
///
/// # Errors
///
/// Fails when the summary is absent or the audio was too quiet to measure (`-inf`).
///
/// ```
/// use programme_mix::mix::parse_ebur128;
/// let log = "  Integrated loudness:\n    I:         -19.4 LUFS\n    Threshold: -29.5 LUFS\n\n  True peak:\n    Peak:      -18.1 dBFS\n";
/// let l = parse_ebur128(log)?;
/// assert_eq!((l.integrated, l.true_peak), (-19.4, -18.1));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn parse_ebur128(log: &str) -> Result<Loudness> {
    let value_after = |heading: &str, label: &str| -> Option<f64> {
        let at = log.rfind(heading)?;
        log[at..].lines().skip(1).find_map(|line| {
            let line = line.trim();
            let rest = line.strip_prefix(label)?;
            rest.split_whitespace().next()?.parse::<f64>().ok()
        })
    };
    let integrated = value_after("Integrated loudness:", "I:")
        .ok_or("no loudness summary in the ffmpeg output")?;
    let true_peak =
        value_after("True peak:", "Peak:").ok_or("no true-peak summary in the ffmpeg output")?;
    if !integrated.is_finite() {
        return Err("audio is silent or too short to measure loudness".into());
    }
    Ok(Loudness {
        integrated,
        true_peak,
    })
}

fn ffmpeg(args: &[OsString]) -> Result<String> {
    let out = Command::new("ffmpeg")
        .args(["-nostdin", "-hide_banner", "-nostats"])
        .args(args)
        .output()
        .map_err(|e| format!("cannot run ffmpeg: {e}"))?;
    let log = String::from_utf8_lossy(&out.stderr).into_owned();
    if !out.status.success() {
        let tail: Vec<&str> = log.lines().rev().take(6).collect();
        return Err(format!(
            "ffmpeg failed: {}",
            tail.into_iter().rev().collect::<Vec<_>>().join(" | ")
        )
        .into());
    }
    Ok(log)
}

fn arg(text: impl Into<OsString>) -> OsString {
    text.into()
}

/// Measure integrated loudness and true peak with ffmpeg's `ebur128`.
///
/// # Errors
///
/// Fails when ffmpeg cannot read the file or the audio cannot be measured.
pub fn measure(path: &Path) -> Result<Loudness> {
    let mut args = vec![arg("-v"), arg("info")];
    args.extend(SAFE_INPUT.map(arg));
    args.extend([
        arg("-i"),
        path.into(),
        arg("-af"),
        arg("ebur128=peak=true:framelog=quiet"),
        arg("-f"),
        arg("null"),
        arg("-"),
    ]);
    parse_ebur128(&ffmpeg(&args)?).map_err(|e| format!("{}: {e}", path.display()).into())
}

/// Duration of a media file in seconds, from ffprobe.
///
/// # Errors
///
/// Fails when ffprobe cannot read the file or reports no duration.
pub fn probe_seconds(path: &Path) -> Result<f64> {
    let out = Command::new("ffprobe")
        .args(["-v", "error"])
        .args(SAFE_INPUT)
        .args(["-show_entries", "format=duration", "-of", "csv=p=0"])
        .arg(path)
        .output()
        .map_err(|e| format!("cannot run ffprobe: {e}"))?;
    if !out.status.success() {
        return Err(format!("ffprobe: {}", String::from_utf8_lossy(&out.stderr).trim()).into());
    }
    String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse::<f64>()
        .map_err(|_| format!("{}: ffprobe reported no duration", path.display()).into())
}

fn db(gain: f64) -> String {
    format!("{gain:.4}dB")
}

fn samples(seconds: f64) -> u64 {
    (seconds * f64::from(SAMPLE_RATE)).round() as u64
}

/// How many copies of a bed of `bed` seconds, joined with `crossfade`-second overlaps, cover
/// `needed` seconds.
///
/// ```
/// use programme_mix::mix::bed_copies;
/// assert_eq!(bed_copies(60.0, 30.0, 1.5), 3);   // 3 * 30 - 2 * 1.5 = 87 >= 60
/// assert_eq!(bed_copies(60.0, 90.0, 1.5), 1);
/// ```
#[must_use]
pub fn bed_copies(needed: f64, bed: f64, crossfade: f64) -> usize {
    if bed >= needed {
        return 1;
    }
    ((needed - crossfade) / (bed - crossfade)).ceil().max(2.0) as usize
}

/// Settings for one mix. Build with [`Options::new`] and adjust the public fields.
///
/// ```
/// use programme_mix::mix::Options;
/// use serde_json::json;
/// let mut options = Options::new("n/plan.json".into(), "n/timing.json".into(), "n/mix.wav".into());
/// options.target_lufs = -23.0;
/// options.extra_receipt.insert("provisional".into(), json!(true));
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Options {
    /// Retimed plan, relative to the root.
    pub plan: PathBuf,
    /// `timing.json`, relative to the root.
    pub timing: PathBuf,
    /// New output WAV, relative to the root.
    pub output: PathBuf,
    /// Bed level override in LUFS; otherwise the plan's `music.bed_lufs`, else -38.
    pub bed_lufs: Option<f64>,
    /// Programme loudness target in LUFS (default -16, accepted -40 to -5).
    pub target_lufs: f64,
    /// Peak ceiling in dBFS (default -1.5, accepted -9 to 0).
    pub true_peak: f64,
    /// Extra top-level fields merged into `mix-receipt.json`, for a caller's own policy
    /// stamps. A key that is one of [`RECEIPT_FIELDS`] is refused, so that a caller cannot
    /// overwrite a measurement. Empty by default.
    pub extra_receipt: Map<String, Value>,
}

impl Options {
    /// Options with the documented defaults.
    #[must_use]
    pub fn new(plan: PathBuf, timing: PathBuf, output: PathBuf) -> Self {
        Self {
            plan,
            timing,
            output,
            bed_lufs: None,
            target_lufs: -16.0,
            true_peak: -1.5,
            extra_receipt: Map::new(),
        }
    }
}

/// The first key of `extra` that would overwrite a field written by [`run`].
fn reserved_key(extra: &Map<String, Value>) -> Option<&str> {
    extra
        .keys()
        .map(String::as_str)
        .find(|key| RECEIPT_FIELDS.contains(key))
}

struct Staging {
    dir: PathBuf,
}

impl Drop for Staging {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

/// What a mix produced.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Outcome {
    /// Root-relative path of the mix.
    pub output: String,
    /// Root-relative path of the receipt.
    pub receipt: String,
    /// Final measured loudness.
    pub loudness: Loudness,
    /// Non-fatal observations (also in the receipt).
    pub warnings: Vec<String>,
}

/// Build the programme mix.
///
/// Reads the plan and timing file under `root`, writes the mix at `options.output` and
/// `mix-receipt.json` beside it (neither may exist), and logs progress and warnings to `log`.
/// Requires `ffmpeg` and `ffprobe` on `PATH`. Scratch files go in a hidden directory beside
/// the output and are removed whether the mix succeeds or not.
///
/// ```no_run
/// use programme_mix::{mix::{Options, run}, paths::Root};
/// use std::path::Path;
/// let root = Root::new(Path::new("production"))?;
/// let options = Options::new(
///     "narration-v1/plan.json".into(),
///     "narration-v1/timing.json".into(),
///     "narration-v1/mix.wav".into(),
/// );
/// let outcome = run(&root, &options, &mut std::io::stderr())?;
/// println!("{} at {:.1} LUFS", outcome.output, outcome.loudness.integrated);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
///
/// Fails with a one-line message when a target is out of range, an extra receipt field
/// reuses a reserved name, the plan is not retimed, the timing does not match it, a
/// segment's audio no longer matches its recorded hash, a voice segment would overlap the
/// next one, the bed is unusable, ffmpeg fails, the final length is more than 0.1 s from the
/// programme length, or the final loudness is more than 1 LU from the target.
pub fn run(root: &Root, options: &Options, log: &mut dyn std::io::Write) -> Result<Outcome> {
    if !(-40.0..=-5.0).contains(&options.target_lufs) || !(-9.0..=0.0).contains(&options.true_peak)
    {
        return Err("--target-lufs must be in -40..-5 and --true-peak in -9..0".into());
    }
    if let Some(key) = reserved_key(&options.extra_receipt) {
        return Err(format!("extra receipt field {key:?} would overwrite a mix field").into());
    }
    let plan_path = root.resolve(&options.plan)?;
    let plan = Plan::load(&plan_path)?;
    let timing = Timing::from_json(&fs::read(root.resolve(&options.timing)?)?)?;
    plan.check_timing(&timing)?;
    let programme = plan.programme_seconds()?;
    if (timing.end() - programme).abs() > LENGTH_TOLERANCE {
        return Err(format!(
            "timing ends at {:.3} s but the plan's scenes total {programme:.3} s",
            timing.end()
        )
        .into());
    }
    let output = root.resolve(&options.output)?;
    let receipt_path = output.with_file_name("mix-receipt.json");
    if output.exists() || receipt_path.exists() {
        return Err("mix output or mix-receipt.json already exists; choose a new output".into());
    }
    let bed_lufs = options
        .bed_lufs
        .or_else(|| plan.music.as_ref().and_then(|m| m.bed_lufs))
        .unwrap_or(-38.0);
    if !(-70.0..=-10.0).contains(&bed_lufs) || bed_lufs >= options.target_lufs {
        return Err(format!(
            "bed level {bed_lufs} LUFS must be between -70 and -10 and below the {} LUFS target",
            options.target_lufs
        )
        .into());
    }

    // Segments: hash-verify, measure, and check the voice never runs into the next segment.
    let mut warnings: Vec<String> = Vec::new();
    let mut inputs: Vec<(PathBuf, f64)> = Vec::new();
    let mut segment_reports: Vec<Value> = Vec::new();
    let mut loudnesses: Vec<f64> = Vec::new();
    for (index, segment) in timing.segments.iter().enumerate() {
        let path = root.resolve(Path::new(&segment.audio))?;
        let bytes = fs::read(&path)
            .map_err(|e| format!("{}: cannot read {}: {e}", segment.id, segment.audio))?;
        if sha256_hex(&bytes) != segment.audio_sha256 {
            return Err(format!(
                "{}: {} no longer matches the hash in timing.json",
                segment.id, segment.audio
            )
            .into());
        }
        let seconds = Pcm::parse(&bytes)
            .map_err(|e| format!("{}: {e}", segment.id))?
            .seconds();
        let voice_start = segment.start + timing.lead;
        let voice_end = voice_start + seconds;
        let boundary = timing
            .segments
            .get(index + 1)
            .map_or(programme, |next| next.start);
        if voice_end > boundary + 1e-6 {
            return Err(format!(
                "{}: voice runs to {voice_end:.3} s but the next segment starts at {boundary:.3} s; the scene is too short for its speech",
                segment.id
            )
            .into());
        }
        let loudness = measure(&path).map_err(|e| format!("{}: {e}", segment.id))?;
        loudnesses.push(loudness.integrated);
        segment_reports.push(json!({
            "id": segment.id, "audio": segment.audio, "audio_sha256": segment.audio_sha256,
            "voice_start": round_micro(voice_start), "voice_end": round_micro(voice_end),
            "next_boundary": round_micro(boundary), "lufs": loudness.integrated,
        }));
        inputs.push((path, voice_start));
    }
    let (low, high) = loudnesses
        .iter()
        .fold((f64::MAX, f64::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
    if loudnesses.len() > 1 && high - low > SEGMENT_SPREAD_WARNING {
        let message = format!(
            "segment loudness differs by {:.1} LU ({low:.1} to {high:.1} LUFS); listen for jumps between scenes",
            high - low
        );
        writeln!(log, "warning: {message}")?;
        warnings.push(message);
    }

    let parent = output.parent().ok_or("output has no parent directory")?;
    fs::create_dir_all(parent)?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let staging = Staging {
        dir: parent.join(format!(".mix-{}-{stamp}", std::process::id())),
    };
    fs::create_dir(&staging.dir)?;
    let total_samples = samples(programme);

    // 1. Voice track at 48 kHz stereo, float, exactly the programme long.
    let voice = staging.dir.join("voice.wav");
    let mut args: Vec<OsString> = vec![arg("-v"), arg("error"), arg("-y")];
    let mut graph = String::new();
    for (i, (path, start)) in inputs.iter().enumerate() {
        args.extend(SAFE_INPUT.map(arg));
        args.extend([arg("-i"), path.into()]);
        graph.push_str(&format!(
            "[{i}:a]aresample={SAMPLE_RATE},pan=stereo|c0=c0|c1=c0,adelay={}S:all=1[v{i}];",
            samples(*start)
        ));
    }
    let labels: String = (0..inputs.len()).map(|i| format!("[v{i}]")).collect();
    graph.push_str(&format!(
        "{labels}amix=inputs={}:normalize=0:duration=longest,apad=whole_dur={programme:.6},atrim=end_sample={total_samples}[out]",
        inputs.len()
    ));
    args.extend([
        arg("-filter_complex"),
        arg(graph),
        arg("-map"),
        arg("[out]"),
        arg("-c:a"),
        arg("pcm_f32le"),
        voice.clone().into(),
    ]);
    ffmpeg(&args)?;
    let voice_loudness = measure(&voice)?;
    let voice_gain = if plan.music.as_ref().and_then(|m| m.asset.as_ref()).is_some() {
        options.target_lufs - voice_loudness.integrated
    } else {
        0.0
    };
    writeln!(
        log,
        "voice: {:.1} LUFS, gain {voice_gain:+.2} dB",
        voice_loudness.integrated
    )?;

    // 2. The bed, if any: loop, one measured gain, fades.
    let mut bed_report = Value::Null;
    let sum = staging.dir.join("sum.wav");
    if let Some(asset) = plan.music.as_ref().and_then(|m| m.asset.as_deref()) {
        if programme < BED_FADE_IN + BED_FADE_OUT {
            return Err(format!("programme is {programme:.2} s, shorter than the bed's {BED_FADE_IN} s and {BED_FADE_OUT} s fades").into());
        }
        let bed_path = root.resolve(Path::new(asset))?;
        let bed_seconds =
            probe_seconds(&bed_path).map_err(|e| format!("music bed {asset}: {e}"))?;
        let copies = bed_copies(programme, bed_seconds, BED_CROSSFADE);
        if copies > 1 && bed_seconds < 2.0 * BED_CROSSFADE + 0.5 {
            return Err(format!("music bed is {bed_seconds:.2} s; it must be longer than {:.1} s to loop with crossfades", 2.0 * BED_CROSSFADE + 0.5).into());
        }
        if copies > MAX_BED_COPIES {
            return Err(format!(
                "music bed would need {copies} repeats (limit {MAX_BED_COPIES}); use a longer bed"
            )
            .into());
        }
        let raw = staging.dir.join("bed-raw.wav");
        let mut args: Vec<OsString> = vec![arg("-v"), arg("error"), arg("-y")];
        for _ in 0..copies {
            args.extend(SAFE_INPUT.map(arg));
            args.extend([arg("-i"), bed_path.clone().into()]);
        }
        let mut graph = String::new();
        for i in 0..copies {
            graph.push_str(&format!("[{i}:a]aresample={SAMPLE_RATE},aformat=sample_fmts=fltp:channel_layouts=stereo[b{i}];"));
        }
        let mut last = "b0".to_owned();
        for i in 1..copies {
            graph.push_str(&format!(
                "[{last}][b{i}]acrossfade=d={BED_CROSSFADE}:c1=tri:c2=tri[x{i}];"
            ));
            last = format!("x{i}");
        }
        graph.push_str(&format!(
            "[{last}]apad=whole_dur={programme:.6},atrim=end_sample={total_samples}[out]"
        ));
        args.extend([
            arg("-filter_complex"),
            arg(graph),
            arg("-map"),
            arg("[out]"),
            arg("-c:a"),
            arg("pcm_f32le"),
            raw.clone().into(),
        ]);
        ffmpeg(&args)?;
        let raw_loudness = measure(&raw).map_err(|e| format!("music bed {asset}: {e}"))?;
        let bed_gain = bed_lufs - raw_loudness.integrated;
        let bed = staging.dir.join("bed.wav");
        let fade_out_start = programme - BED_FADE_OUT;
        let mut args: Vec<OsString> =
            vec![arg("-v"), arg("error"), arg("-y"), arg("-i"), raw.into()];
        args.extend([
            arg("-af"),
            arg(format!("volume={},afade=t=in:st=0:d={BED_FADE_IN},afade=t=out:st={fade_out_start:.6}:d={BED_FADE_OUT}", db(bed_gain))),
            arg("-c:a"),
            arg("pcm_f32le"),
            bed.clone().into(),
        ]);
        ffmpeg(&args)?;
        writeln!(
            log,
            "bed: {:.1} LUFS measured over {copies} repeat(s), gain {bed_gain:+.2} dB to {bed_lufs} LUFS",
            raw_loudness.integrated
        )?;
        let mut args: Vec<OsString> = vec![
            arg("-v"),
            arg("error"),
            arg("-y"),
            arg("-i"),
            voice.into(),
            arg("-i"),
            bed.into(),
        ];
        args.extend([
            arg("-filter_complex"),
            arg(format!(
                "[0:a]volume={}[v];[v][1:a]amix=inputs=2:normalize=0:duration=longest[out]",
                db(voice_gain)
            )),
            arg("-map"),
            arg("[out]"),
            arg("-c:a"),
            arg("pcm_f32le"),
            sum.clone().into(),
        ]);
        ffmpeg(&args)?;
        bed_report = json!({
            "asset": root.rel(&bed_path)?, "asset_sha256": sha256_file(&bed_path)?, "asset_seconds": round_micro(bed_seconds),
            "repeats": copies, "crossfade_seconds": BED_CROSSFADE, "measured_lufs": raw_loudness.integrated,
            "target_lufs": bed_lufs, "gain_db": bed_gain, "fade_in_seconds": BED_FADE_IN, "fade_out_seconds": BED_FADE_OUT,
            "ducking": false,
        });
    } else {
        fs::rename(&voice, &sum)?;
    }

    // 3. One fixed gain to the target, then the limiter.
    let sum_loudness = measure(&sum)?;
    let final_gain = options.target_lufs - sum_loudness.integrated;
    let limit = 10f64.powf(options.true_peak / 20.0);
    let master = staging.dir.join("mix.wav");
    let mut args: Vec<OsString> = vec![arg("-v"), arg("error"), arg("-y"), arg("-i"), sum.into()];
    args.extend([
        arg("-af"),
        arg(format!("volume={},alimiter=limit={limit:.6}:level=0:latency=1,atrim=end_sample={total_samples}", db(final_gain))),
        arg("-ar"),
        arg(SAMPLE_RATE.to_string()),
        arg("-ac"),
        arg("2"),
        arg("-c:a"),
        arg("pcm_s24le"),
        master.clone().into(),
    ]);
    ffmpeg(&args)?;

    // 4. Verify what was written, not what was intended.
    let final_loudness = measure(&master)?;
    let length = probe_seconds(&master)?;
    if (length - programme).abs() > LENGTH_TOLERANCE {
        return Err(format!("mix is {length:.3} s but the programme is {programme:.3} s").into());
    }
    if (final_loudness.integrated - options.target_lufs).abs() > LOUDNESS_TOLERANCE {
        return Err(format!(
            "final loudness {:.2} LUFS is more than {LOUDNESS_TOLERANCE} LU from the {} LUFS target (limiter pulled it down?)",
            final_loudness.integrated, options.target_lufs
        )
        .into());
    }
    if final_loudness.true_peak > options.true_peak + TRUE_PEAK_SLACK {
        let message = format!(
            "true peak {:.2} dBTP is above the {} dBTP ceiling (the limiter is a sample-peak limiter)",
            final_loudness.true_peak, options.true_peak
        );
        writeln!(log, "warning: {message}")?;
        warnings.push(message);
    }

    let mut receipt = json!({
        "schema": "programme-mix-receipt/1",
        "output": root.rel(&output)?,
        "output_sha256": sha256_file(&master)?,
        "plan": root.rel(&plan_path)?,
        "timing": root.rel(&root.resolve(&options.timing)?)?,
        "programme_seconds": round_micro(programme),
        "output_seconds": round_micro(length),
        "sample_rate": SAMPLE_RATE, "channels": 2,
        "lead": timing.lead,
        "target_lufs": options.target_lufs, "true_peak_ceiling_dbtp": options.true_peak,
        "voice": {"measured_lufs": voice_loudness.integrated, "gain_db": voice_gain},
        "bed": bed_report,
        "sum": {"measured_lufs": sum_loudness.integrated, "gain_db": final_gain},
        "limiter": {"filter": "alimiter", "limit_linear": limit},
        "final": {"integrated_lufs": final_loudness.integrated, "true_peak_dbtp": final_loudness.true_peak},
        "segments": segment_reports,
        "warnings": warnings,
    });
    if let Value::Object(fields) = &mut receipt {
        for (key, value) in &options.extra_receipt {
            if fields.contains_key(key) {
                return Err(
                    format!("extra receipt field {key:?} would overwrite a mix field").into(),
                );
            }
            fields.insert(key.clone(), value.clone());
        }
    }
    // The mix first: a receipt must never describe a file that is not there.
    fs::rename(&master, &output)?;
    fs::write(&receipt_path, serde_json::to_vec_pretty(&receipt)?)?;
    writeln!(
        log,
        "final: {:.2} LUFS, {:.2} dBTP, {length:.3} s",
        final_loudness.integrated, final_loudness.true_peak
    )?;
    Ok(Outcome {
        output: root.rel(&output)?,
        receipt: root.rel(&receipt_path)?,
        loudness: final_loudness,
        warnings,
    })
}

/// Usage text of `programme-mix`.
pub const USAGE: &str = "\
programme-mix — one programme mix: voice at segment offsets, optional constant bed

usage: programme-mix [--root DIR] --plan narration-v1/plan.json --timing narration-v1/timing.json
         --output narration-v1/mix.wav [--bed-lufs -38] [--target-lufs -16] [--true-peak -1.5]

Paths are relative to the root: --root, else $PROGRAMME_ROOT, else the current directory.
48 kHz stereo. Voice and bed each get one measured fixed gain (no dynamic loudnorm, no ducking);
the sum gets one fixed gain to the target and a limiter at the ceiling. The bed (plan
music.asset) loops with 1.5 s crossfades and fades in 0.8 s and out 2.5 s. Writes the WAV and
mix-receipt.json beside it; both must not exist. Fails when the length is more than 0.1 s from
the programme, the loudness more than 1 LU from the target, or a voice segment overlaps the next.
Needs ffmpeg and ffprobe on PATH.
";

/// Run the `programme-mix` command line on `raw` (the arguments after the program name).
///
/// `root_env` names the environment variable that supplies the production root when
/// `--root` is absent; the bundled binary passes [`ROOT_ENV`](crate::paths::ROOT_ENV).
/// `extra_receipt` becomes [`Options::extra_receipt`]; the bundled binary passes an empty
/// map. Prints [`USAGE`] for `--help`, otherwise the progress log and then the root-relative
/// output path, on standard output.
///
/// # Errors
///
/// As [`run`], plus argument errors.
pub fn run_cli(
    raw: Vec<OsString>,
    root_env: &str,
    extra_receipt: Map<String, Value>,
) -> Result<()> {
    if wants_help(&raw) {
        print!("{USAGE}");
        return Ok(());
    }
    let mut raw = raw;
    let root = Root::new(&take_root_option(&mut raw, root_env)?)?;
    let args = Args::parse(
        raw,
        &[
            "--plan",
            "--timing",
            "--output",
            "--bed-lufs",
            "--target-lufs",
            "--true-peak",
        ],
    )?;
    let mut options = Options::new(
        args.require("--plan")?.into(),
        args.require("--timing")?.into(),
        args.require("--output")?.into(),
    );
    options.bed_lufs = args.number("--bed-lufs")?;
    options.target_lufs = args.number("--target-lufs")?.unwrap_or(options.target_lufs);
    options.true_peak = args.number("--true-peak")?.unwrap_or(options.true_peak);
    options.extra_receipt = extra_receipt;
    let outcome = run(&root, &options, &mut std::io::stdout())?;
    println!("{}", outcome.output);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ebur128_summary_is_parsed_from_the_last_block() {
        let log = "[Parsed_ebur128_0 @ 0x1] Summary:\n\n  Integrated loudness:\n    I:         -19.4 LUFS\n    Threshold: -29.5 LUFS\n\n  Loudness range:\n    LRA:         7.0 LU\n\n  True peak:\n    Peak:      -18.1 dBFS\n";
        assert_eq!(
            parse_ebur128(log).unwrap(),
            Loudness {
                integrated: -19.4,
                true_peak: -18.1
            }
        );
        assert!(parse_ebur128("nothing here").is_err());
        let silent = "  Integrated loudness:\n    I:         -inf LUFS\n  True peak:\n    Peak:      -inf dBFS\n";
        assert!(
            parse_ebur128(silent)
                .unwrap_err()
                .to_string()
                .contains("silent")
        );
    }

    #[test]
    fn extra_receipt_fields_may_not_reuse_a_mix_field() {
        let mut extra = Map::new();
        extra.insert("provisional".into(), json!(true));
        assert_eq!(reserved_key(&extra), None);
        extra.insert("output_sha256".into(), json!("forged"));
        assert_eq!(reserved_key(&extra), Some("output_sha256"));
    }

    #[test]
    fn bed_copies_cover_the_programme_with_crossfades() {
        for (needed, bed) in [(60.0, 30.0), (100.0, 7.0), (29.9, 30.0), (31.0, 30.0)] {
            let n = bed_copies(needed, bed, 1.5);
            let covered = n as f64 * bed - (n as f64 - 1.0) * 1.5;
            assert!(
                covered >= needed,
                "{n} copies of {bed} s give {covered} s for {needed} s"
            );
            if n > 1 {
                let fewer = (n - 1) as f64 * bed - (n as f64 - 2.0) * 1.5;
                assert!(fewer < needed, "{n} copies are more than needed");
            }
        }
    }
}
