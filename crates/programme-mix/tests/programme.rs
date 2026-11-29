//! End-to-end tests of the mix and the captions, through the library and both binaries.
//!
//! The narration here is a synthetic sine tone whose length follows the word count, written
//! with a timing file and a retimed plan built in Rust; it exercises placement, loudness and
//! captions, and is never claimed to be speech. Tests that need ffmpeg skip when it is absent.
use programme_mix::{
    captions::split_sentences,
    mix::{self, Options, RECEIPT_FIELDS},
    paths::Root,
    timing::{SCHEMA, Segment, Sentence, Timing, round_micro},
    wav::Pcm,
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const RATE: u32 = 24_000;
const FPS: f64 = 24.0;
const SECONDS_PER_WORD: f64 = 0.35;
const SENTENCE_GAP: f64 = 0.25;
const BREATHING: f64 = 0.3;

fn ffmpeg_available() -> bool {
    Command::new("ffmpeg")
        .arg("-version")
        .output()
        .is_ok_and(|o| o.status.success())
        && Command::new("ffprobe")
            .arg("-version")
            .output()
            .is_ok_and(|o| o.status.success())
}

/// A unique scratch directory removed on drop.
struct Scratch(PathBuf);
impl Scratch {
    fn new(tag: &str) -> Self {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("pm-{tag}-{}-{nonce}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn tone(seconds: f64) -> Vec<i16> {
    let n = (seconds * f64::from(RATE)).round() as usize;
    (0..n)
        .map(|i| {
            ((i as f64 * 2.0 * std::f64::consts::PI * 220.0 / f64::from(RATE)).sin() * 8000.0)
                as i16
        })
        .collect()
}

/// The narration of the fixture plan, as `(scene, kind, [(mark, narration)])`; an empty mark
/// is an ordinary scene.
/// `(scene id, kind, [(beat mark, written narration)])`.
type SceneSpec = (
    &'static str,
    &'static str,
    Vec<(&'static str, &'static str)>,
);

fn scenes() -> Vec<SceneSpec> {
    vec![
        (
            "intro",
            "title",
            vec![("", "Welcome to cognitum.one today. This tour is short.")],
        ),
        (
            "tour",
            "journey",
            vec![
                ("ch1", "The page opens on today's slots."),
                (
                    "ch1-result",
                    "One click books the slot, and the confirmation arrives by email within a minute. Nothing else is needed.",
                ),
            ],
        ),
        ("outro", "title", vec![("", "That is all.")]),
    ]
}

/// Write `narration-v1/{plan.json,timing.json,<segment>.wav}` under `root`, as a narration
/// tool would: every sentence a tone of `SECONDS_PER_WORD` per word, sentences joined by
/// `SENTENCE_GAP` of silence, each segment `lead + speech + BREATHING` rounded up to a frame.
fn write_production(root: &Path, lead: f64, with_bed: bool) {
    let dir = root.join("narration-v1");
    fs::create_dir_all(&dir).unwrap();
    let mut clock = 0.0;
    let mut segments = Vec::new();
    let mut plan_scenes = Vec::new();
    for (scene, kind, parts) in scenes() {
        let mut beats = Vec::new();
        let mut scene_seconds = 0.0;
        for (mark, narration) in &parts {
            let id = if mark.is_empty() {
                scene.to_owned()
            } else {
                format!("{scene}/{mark}")
            };
            let mut samples = Vec::new();
            let mut sentences = Vec::new();
            for (i, text) in split_sentences(narration).into_iter().enumerate() {
                if i > 0 {
                    samples.extend(vec![
                        0i16;
                        (SENTENCE_GAP * f64::from(RATE)).round() as usize
                    ]);
                }
                let start = samples.len() as f64 / f64::from(RATE);
                samples.extend(tone(
                    text.split_whitespace().count() as f64 * SECONDS_PER_WORD,
                ));
                let end = samples.len() as f64 / f64::from(RATE);
                sentences.push(Sentence {
                    text,
                    start: round_micro(clock + lead + start),
                    end: round_micro(clock + lead + end),
                });
            }
            let pcm = Pcm {
                rate: RATE,
                samples,
            };
            let wav = pcm.to_wav();
            let audio = format!("narration-v1/{}.wav", id.replace('/', "--"));
            fs::write(root.join(&audio), &wav).unwrap();
            let duration = ((lead + pcm.seconds() + BREATHING) * FPS - 1e-6).ceil() / FPS;
            segments.push(Segment {
                id,
                scene: scene.to_owned(),
                start: round_micro(clock),
                duration: round_micro(duration),
                audio,
                audio_sha256: sha256_hex(&wav),
                sentences,
            });
            beats.push(
                json!({"mark": mark, "narration": narration, "duration": round_micro(duration)}),
            );
            clock += duration;
            scene_seconds += duration;
        }
        if kind == "journey" {
            plan_scenes.push(json!({"id": scene, "kind": kind, "beats": beats}));
        } else {
            plan_scenes.push(json!({"id": scene, "kind": kind, "title": "T",
                "narration": parts[0].1, "duration": round_micro(scene_seconds)}));
        }
    }
    let timing = Timing {
        schema: SCHEMA.into(),
        lead,
        segments,
    };
    timing.validate().unwrap();
    fs::write(
        dir.join("timing.json"),
        serde_json::to_vec_pretty(&timing).unwrap(),
    )
    .unwrap();
    let mut plan = json!({
        "schema_version": 2, "repo_root": "repo", "fps": 24, "width": 1280, "height": 720,
        "audio_lead": lead, "scenes": plan_scenes,
    });
    if with_bed {
        plan["music"] = json!({"asset": "audio/bed.wav", "bed_lufs": -38});
    }
    fs::write(
        dir.join("plan.json"),
        serde_json::to_vec_pretty(&plan).unwrap(),
    )
    .unwrap();
}

fn make_bed(root: &Path, seconds: u32) {
    fs::create_dir_all(root.join("audio")).unwrap();
    let status = Command::new("ffmpeg")
        .args(["-nostdin", "-v", "error", "-y", "-f", "lavfi", "-i"])
        .arg(format!("sine=f=110:d={seconds}:sample_rate=44100"))
        .args(["-f", "lavfi", "-i"])
        .arg(format!("anoisesrc=d={seconds}:c=pink:r=44100:a=0.2"))
        .args([
            "-filter_complex",
            "[0][1]amix=inputs=2:normalize=0",
            "-ac",
            "2",
        ])
        .arg(root.join("audio/bed.wav"))
        .status()
        .unwrap();
    assert!(status.success());
}

fn bin(name: &str) -> Command {
    let path = match name {
        "programme-mix" => env!("CARGO_BIN_EXE_programme-mix"),
        "caption-cues" => env!("CARGO_BIN_EXE_caption-cues"),
        other => panic!("unknown binary {other}"),
    };
    let mut command = Command::new(path);
    command.env_remove("PROGRAMME_ROOT");
    command
}

fn text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn read_json(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn mix_cli(root: &Path, output: &str, extra: &[&str]) -> Output {
    bin("programme-mix")
        .arg("--root")
        .arg(root)
        .args([
            "--plan",
            "narration-v1/plan.json",
            "--timing",
            "narration-v1/timing.json",
            "--output",
            output,
        ])
        .args(extra)
        .output()
        .unwrap()
}

fn ffprobe_json(path: &Path) -> Value {
    let out = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-show_entries",
            "stream=sample_rate,channels:format=duration",
            "-of",
            "json",
        ])
        .arg(path)
        .output()
        .unwrap();
    serde_json::from_slice(&out.stdout).unwrap()
}

fn keys(value: &Value) -> BTreeSet<String> {
    value.as_object().unwrap().keys().cloned().collect()
}

#[test]
fn captions_follow_the_sentence_times_and_use_the_written_text() {
    let s = Scratch::new("captions");
    write_production(&s.0, 0.3, false);
    // The root comes from PROGRAMME_ROOT here, not --root.
    let run = |extra: &[&str]| {
        bin("caption-cues")
            .env("PROGRAMME_ROOT", &s.0)
            .args([
                "--plan",
                "narration-v1/plan.json",
                "--timing",
                "narration-v1/timing.json",
            ])
            .args(extra)
            .output()
            .unwrap()
    };
    let out = run(&["--vtt", "captions.vtt", "--srt", "captions.srt"]);
    assert!(out.status.success(), "{}", text(&out));
    let vtt = fs::read_to_string(s.path("captions.vtt")).unwrap();
    let srt = fs::read_to_string(s.path("captions.srt")).unwrap();
    assert!(vtt.starts_with("WEBVTT\n\n1\n00:00:00.300 --> "), "{vtt}");
    assert!(srt.starts_with("1\n00:00:00,300 --> "), "{srt}");
    assert!(vtt.contains("cognitum.one"));
    for block in srt.trim().split("\n\n") {
        let mut lines = block.lines();
        lines.next();
        let times = lines.next().unwrap();
        let (a, b) = times.split_once(" --> ").unwrap();
        let secs = |t: &str| {
            let (hms, ms) = t.split_once(',').unwrap();
            let p: Vec<f64> = hms.split(':').map(|x| x.parse().unwrap()).collect();
            p[0] * 3600.0 + p[1] * 60.0 + p[2] + ms.parse::<f64>().unwrap() / 1000.0
        };
        let body: Vec<&str> = lines.collect();
        assert!(
            body.len() <= 2 && body.iter().all(|l| l.chars().count() <= 42),
            "{block}"
        );
        let duration = secs(b) - secs(a);
        let chars: usize = body.join(" ").chars().count();
        assert!(
            duration >= 0.999 && chars as f64 / duration <= 25.0 + 0.1,
            "{block}"
        );
    }
    // Existing outputs are never overwritten.
    let again = run(&["--vtt", "captions.vtt", "--srt", "other.srt"]);
    assert!(!again.status.success() && text(&again).contains("already exists"));
    // A plan whose narration no longer matches the timing is refused.
    let mut plan = read_json(&s.path("narration-v1/plan.json"));
    plan["scenes"][2]["narration"] = json!("That is all. Goodbye.");
    fs::write(
        s.path("narration-v1/plan.json"),
        serde_json::to_vec(&plan).unwrap(),
    )
    .unwrap();
    let stale = run(&["--vtt", "b.vtt", "--srt", "b.srt"]);
    assert!(
        !stale.status.success() && text(&stale).contains("outro"),
        "{}",
        text(&stale)
    );
}

#[test]
fn paths_outside_the_root_are_refused_before_any_work() {
    let s = Scratch::new("confine");
    write_production(&s.0, 0.3, false);
    for output in ["../escape.wav", "/tmp/escape.wav"] {
        let out = mix_cli(&s.0, output, &[]);
        assert!(!out.status.success(), "{output}: {}", text(&out));
        assert!(
            text(&out).contains("outside the production root") || text(&out).contains("unsafe"),
            "{}",
            text(&out)
        );
    }
    let out = bin("caption-cues")
        .arg("--root")
        .arg(&s.0)
        .args([
            "--plan",
            "../plan.json",
            "--timing",
            "t",
            "--vtt",
            "a",
            "--srt",
            "b",
        ])
        .output()
        .unwrap();
    assert!(
        !out.status.success() && text(&out).contains("unsafe"),
        "{}",
        text(&out)
    );
}

#[test]
fn an_extra_receipt_field_may_not_overwrite_a_measurement() {
    let s = Scratch::new("reserved");
    write_production(&s.0, 0.3, false);
    let root = Root::new(&s.0).unwrap();
    let mut options = Options::new(
        "narration-v1/plan.json".into(),
        "narration-v1/timing.json".into(),
        "narration-v1/mix.wav".into(),
    );
    options
        .extra_receipt
        .insert("output_sha256".into(), json!("forged"));
    let e = mix::run(&root, &options, &mut Vec::new()).unwrap_err();
    assert!(e.to_string().contains("output_sha256"), "{e}");
    assert!(!s.path("narration-v1/mix.wav").exists());
}

#[test]
fn programme_mix_with_a_looped_bed_hits_the_target_and_the_length() {
    if !ffmpeg_available() {
        return;
    }
    let s = Scratch::new("mix-bed");
    write_production(&s.0, 0.3, true);
    make_bed(&s.0, 9); // shorter than the programme, so it must loop with crossfades
    let out = mix_cli(&s.0, "narration-v1/mix.wav", &[]);
    assert!(out.status.success(), "{}", text(&out));
    let receipt = read_json(&s.path("narration-v1/mix-receipt.json"));
    let timing: Timing =
        serde_json::from_slice(&fs::read(s.path("narration-v1/timing.json")).unwrap()).unwrap();
    let programme = timing.end();
    assert!(
        programme > 9.0,
        "the bed must be shorter than the programme"
    );
    let probe = ffprobe_json(&s.path("narration-v1/mix.wav"));
    assert_eq!(probe["streams"][0]["sample_rate"], "48000");
    assert_eq!(probe["streams"][0]["channels"], 2);
    let seconds: f64 = probe["format"]["duration"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    assert!(
        (seconds - programme).abs() < 0.1,
        "{seconds} vs {programme}"
    );
    let final_lufs = receipt["final"]["integrated_lufs"].as_f64().unwrap();
    assert!((final_lufs + 16.0).abs() <= 1.0, "{receipt}");
    assert!(
        receipt["bed"]["repeats"].as_u64().unwrap() >= 2,
        "{receipt}"
    );
    assert_eq!(receipt["bed"]["ducking"], false);
    assert_eq!(receipt["bed"]["target_lufs"], -38.0);
    assert_eq!(receipt["bed"]["asset"], "audio/bed.wav");
    assert_eq!(receipt["segments"].as_array().unwrap().len(), 4);
    // The binary adds no fields of its own: the receipt is exactly the documented set.
    let documented: BTreeSet<String> = RECEIPT_FIELDS.iter().map(|k| (*k).to_owned()).collect();
    assert_eq!(keys(&receipt), documented);
    assert!(
        receipt["final"]["true_peak_dbtp"].as_f64().unwrap() <= -1.5 + 0.1 + 1e-9
            || !receipt["warnings"].as_array().unwrap().is_empty()
    );
    assert!(
        !fs::read_to_string(s.path("narration-v1/mix-receipt.json"))
            .unwrap()
            .contains(s.0.to_str().unwrap())
    );
    // The bed is measured and re-gained, not assumed.
    assert!(
        receipt["bed"]["measured_lufs"]
            .as_f64()
            .unwrap()
            .is_finite()
    );
    // Never overwrites.
    let again = mix_cli(&s.0, "narration-v1/mix.wav", &[]);
    assert!(!again.status.success() && text(&again).contains("already exists"));
}

#[test]
fn programme_mix_voice_only_runs_the_same_path_and_carries_extra_fields() {
    if !ffmpeg_available() {
        return;
    }
    let s = Scratch::new("mix-voice");
    write_production(&s.0, 0.5, false);
    let root = Root::new(&s.0).unwrap();
    let mut options = Options::new(
        "narration-v1/plan.json".into(),
        "narration-v1/timing.json".into(),
        "narration-v1/mix.wav".into(),
    );
    options.target_lufs = -20.0;
    options
        .extra_receipt
        .insert("provisional".into(), json!(true));
    options
        .extra_receipt
        .insert("acceptance".into(), json!("editorial"));
    let mut log = Vec::new();
    let outcome = mix::run(&root, &options, &mut log).unwrap();
    assert_eq!(outcome.output, "narration-v1/mix.wav");
    assert_eq!(outcome.receipt, "narration-v1/mix-receipt.json");
    assert!(String::from_utf8(log).unwrap().contains("final:"));
    let receipt = read_json(&s.path("narration-v1/mix-receipt.json"));
    assert!(receipt["bed"].is_null());
    assert!((receipt["final"]["integrated_lufs"].as_f64().unwrap() + 20.0).abs() <= 1.0);
    assert_eq!(receipt["lead"], 0.5);
    assert_eq!(receipt["provisional"], true);
    assert_eq!(receipt["acceptance"], "editorial");
    assert_eq!(keys(&receipt).len(), RECEIPT_FIELDS.len() + 2);
    // The first voice starts at the lead: nothing before it but silence.
    assert_eq!(receipt["segments"][0]["voice_start"], 0.5);
}

#[test]
fn programme_mix_refuses_overlap_and_a_tampered_segment() {
    if !ffmpeg_available() {
        return;
    }
    let s = Scratch::new("mix-overlap");
    write_production(&s.0, 0.3, false);
    // A segment whose speech outruns its slot: make the "intro" WAV 20 s long.
    let long = Pcm {
        rate: RATE,
        samples: tone(20.0),
    }
    .to_wav();
    let original = fs::read(s.path("narration-v1/intro.wav")).unwrap();
    fs::write(s.path("narration-v1/intro.wav"), &long).unwrap();
    let out = mix_cli(&s.0, "narration-v1/a.wav", &[]);
    assert!(
        !out.status.success() && text(&out).contains("no longer matches"),
        "{}",
        text(&out)
    );
    let mut timing = read_json(&s.path("narration-v1/timing.json"));
    timing["segments"][0]["audio_sha256"] = json!(sha256_hex(&long));
    fs::write(
        s.path("narration-v1/timing.json"),
        serde_json::to_vec(&timing).unwrap(),
    )
    .unwrap();
    let out = mix_cli(&s.0, "narration-v1/b.wav", &[]);
    assert!(
        !out.status.success()
            && text(&out).contains("intro")
            && text(&out).contains("next segment"),
        "{}",
        text(&out)
    );
    assert!(
        !s.path("narration-v1/b.wav").exists() && !s.path("narration-v1/mix-receipt.json").exists()
    );
    fs::write(s.path("narration-v1/intro.wav"), original).unwrap();
}
