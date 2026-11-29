//! End-to-end tests of the explainer audio binaries against a local fake speech endpoint.
//!
//! The "speech" served here is a synthetic sine tone whose length follows the word count; it is
//! a stand-in that exercises timing, caching and mixing, and is never claimed to be narration.
//! Tests that need ffmpeg skip when it is absent. The live smoke test is `#[ignore]`.
use serde_json::{Value, json};
use std::{
    fs,
    io::{Read, Write},
    net::TcpListener,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU32, Ordering},
    },
    thread,
};
use video_production_runtime::explainer::wav::Pcm;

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

struct Scratch(PathBuf);
impl Scratch {
    fn new(tag: &str) -> Self {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("{tag}-{}-{nonce}", std::process::id()));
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

/// A local HTTP server imitating the Pocket routes. Every call to the speech route returns a
/// *different* tone, as the real service does for repeated text.
struct FakePocket {
    url: String,
    inputs: Arc<Mutex<Vec<String>>>,
}

impl FakePocket {
    fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let inputs = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&inputs);
        let counter = Arc::new(AtomicU32::new(0));
        thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let mut buffer = Vec::new();
                let mut chunk = [0u8; 4096];
                let header_end = loop {
                    let n = stream.read(&mut chunk).unwrap_or(0);
                    if n == 0 {
                        break None;
                    }
                    buffer.extend_from_slice(&chunk[..n]);
                    if let Some(at) = buffer.windows(4).position(|w| w == b"\r\n\r\n") {
                        break Some(at + 4);
                    }
                };
                let Some(header_end) = header_end else {
                    continue;
                };
                let head = String::from_utf8_lossy(&buffer[..header_end]).to_string();
                let length: usize = head
                    .lines()
                    .find_map(|l| {
                        l.to_ascii_lowercase()
                            .strip_prefix("content-length:")
                            .map(|v| v.trim().parse().unwrap())
                    })
                    .unwrap_or(0);
                while buffer.len() < header_end + length {
                    let n = stream.read(&mut chunk).unwrap_or(0);
                    if n == 0 {
                        break;
                    }
                    buffer.extend_from_slice(&chunk[..n]);
                }
                let body = &buffer[header_end..];
                let (status, content_type, payload): (&str, &str, Vec<u8>) = if head
                    .starts_with("GET /api/build_info")
                {
                    (
                        "200 OK",
                        "application/json",
                        br#"{"status":"ok","engine":"pocket-tts","sample_rate":24000}"#.to_vec(),
                    )
                } else if head.starts_with("POST /v1/audio/speech") {
                    let request: Value = serde_json::from_slice(body).unwrap();
                    let text = request["input"].as_str().unwrap().to_owned();
                    seen.lock().unwrap().push(text.clone());
                    let call = counter.fetch_add(1, Ordering::SeqCst);
                    let words = text.split_whitespace().count() as f64;
                    let seconds = 0.45 + 0.28 * words;
                    let hz = 180.0 + f64::from(call) * 7.0;
                    let amplitude = if text.contains("SILENT") { 0.0 } else { 9000.0 };
                    let samples = (0..(24_000.0 * seconds) as usize)
                        .map(|i| {
                            ((i as f64 / 24_000.0 * hz * std::f64::consts::TAU).sin() * amplitude)
                                as i16
                        })
                        .collect();
                    (
                        "200 OK",
                        "audio/wav",
                        Pcm {
                            rate: 24_000,
                            samples,
                        }
                        .to_wav(),
                    )
                } else {
                    ("404 Not Found", "text/plain", b"no".to_vec())
                };
                let _ = write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    payload.len()
                );
                let _ = stream.write_all(&payload);
            }
        });
        Self { url, inputs }
    }

    fn requests(&self) -> Vec<String> {
        self.inputs.lock().unwrap().clone()
    }
}

fn bin(name: &str) -> Command {
    let path = match name {
        "explainer-narrate" => env!("CARGO_BIN_EXE_explainer-narrate"),
        "programme-mix" => env!("CARGO_BIN_EXE_programme-mix"),
        "explainer-captions" => env!("CARGO_BIN_EXE_explainer-captions"),
        "generation-cache" => env!("CARGO_BIN_EXE_generation-cache"),
        other => panic!("unknown binary {other}"),
    };
    let mut command = Command::new(path);
    command
        .env_remove("VP_CURL")
        .env_remove("POCKET_TTS_URL")
        .env_remove("BLENDER_SHARE");
    command
}

fn text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn write_plan(root: &Path, with_bed: bool) {
    fs::create_dir_all(root.join("repo")).unwrap();
    let mut plan = json!({
        "schema_version": 2, "repo_root": "repo", "fps": 24, "width": 1280, "height": 720,
        "pronunciations": {"cognitum.one": "cognitum dot one"},
        "scenes": [
            {"id": "intro", "kind": "title", "title": "Hello", "asset": "assets/intro.png",
             "narration": "Welcome to cognitum.one today. This tour is short."},
            {"id": "tour", "kind": "journey", "title": "Booking", "asset": "assets/tour/capture.mp4",
             "beats": [
                {"mark": "ch1", "narration": "The page opens on today's slots."},
                {"mark": "ch1-result", "narration": "One click books the slot, and the confirmation arrives by email within a minute. Nothing else is needed."}
             ]},
            {"id": "outro", "kind": "title", "narration": "That is all."}
        ]
    });
    if with_bed {
        plan["music"] = json!({"asset": "audio/bed.wav", "bed_lufs": -38});
    }
    fs::write(
        root.join("plan.json"),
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

fn narrate(root: &Path, server: &FakePocket, output: &str, extra: &[&str]) -> Output {
    bin("explainer-narrate")
        .args(["--root"])
        .arg(root)
        .args([
            "--plan",
            "plan.json",
            "--output",
            output,
            "--endpoint",
            &server.url,
        ])
        .args(extra)
        .output()
        .unwrap()
}

fn read_json(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

#[test]
fn narrate_synthesises_each_sentence_separately_retimes_and_caches_the_reviewed_take() {
    let s = Scratch::new("narrate-e2e");
    write_plan(&s.0, false);
    let server = FakePocket::start();

    let first = narrate(&s.0, &server, "narration-v1", &[]);
    assert!(first.status.success(), "{}", text(&first));
    let out = text(&first);
    // Sentences: 2 + 1 + 2 + 1 = 6 separate requests, with the pronunciation applied only to the voice.
    let requests = server.requests();
    assert_eq!(requests.len(), 6, "{requests:?}");
    assert!(
        requests.contains(&"Welcome to cognitum dot one today.".to_owned()),
        "{requests:?}"
    );
    assert!(
        out.contains("6 generation calls; that is the bill"),
        "{out}"
    );

    let plan = read_json(&s.path("narration-v1/plan.json"));
    let timing = read_json(&s.path("narration-v1/timing.json"));
    assert_eq!(timing["schema"], "explainer-timing/1");
    let ids: Vec<&str> = timing["segments"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["intro", "tour/ch1", "tour/ch1-result", "outro"]);
    // Written text, never the phonetic spelling, in timing.
    assert_eq!(
        timing["segments"][0]["sentences"][0]["text"],
        "Welcome to cognitum.one today."
    );
    assert!(
        !fs::read_to_string(s.path("narration-v1/timing.json"))
            .unwrap()
            .contains("dot one")
    );

    // Durations are whole frames; the journey scene is the sum of its beats; the clock is contiguous.
    let frames = |seconds: f64| (seconds * 24.0 - (seconds * 24.0).round()).abs() < 1e-3;
    let beats = plan["scenes"][1]["beats"].as_array().unwrap();
    let beat_sum: f64 = beats.iter().map(|b| b["duration"].as_f64().unwrap()).sum();
    assert!((plan["scenes"][1]["duration"].as_f64().unwrap() - beat_sum).abs() < 1e-5);
    let mut clock = 0.0;
    for segment in timing["segments"].as_array().unwrap() {
        assert!(frames(segment["duration"].as_f64().unwrap()), "{segment}");
        assert!(
            (segment["start"].as_f64().unwrap() - clock).abs() < 1e-5,
            "{segment}"
        );
        clock += segment["duration"].as_f64().unwrap();
        let sentences = segment["sentences"].as_array().unwrap();
        for pair in sentences.windows(2) {
            let gap = pair[1]["start"].as_f64().unwrap() - pair[0]["end"].as_f64().unwrap();
            assert!(
                (gap - 0.25).abs() < 1e-4,
                "explicit sentence gap, got {gap}"
            );
        }
        let first_start =
            sentences[0]["start"].as_f64().unwrap() - segment["start"].as_f64().unwrap();
        assert!((first_start - 0.3).abs() < 1e-4, "lead, got {first_start}");
        // The WAV on disk is the one the hash names, and its length is the last sentence's end.
        let wav = fs::read(s.path(segment["audio"].as_str().unwrap())).unwrap();
        assert_eq!(sha2_hex(&wav), segment["audio_sha256"].as_str().unwrap());
        let pcm = Pcm::parse(&wav).unwrap();
        let spoken_end = sentences.last().unwrap()["end"].as_f64().unwrap()
            - segment["start"].as_f64().unwrap()
            - 0.3;
        assert!((pcm.seconds() - spoken_end).abs() < 1e-4);
    }
    // Paths are root-relative, repo_root stays inside the root, the plan keeps unknown fields,
    // and nothing mentions the staging directory.
    assert_eq!(plan["scenes"][0]["audio"], "narration-v1/intro.wav");
    assert_eq!(
        plan["scenes"][1]["beats"][1]["audio"],
        "narration-v1/tour--ch1-result.wav"
    );
    assert_eq!(plan["scenes"][0]["asset"], "assets/intro.png");
    assert_eq!(plan["repo_root"], "repo");
    assert_eq!(plan["width"], 1280);
    for name in ["plan.json", "timing.json", "narration-receipt.json"] {
        let content = fs::read_to_string(s.path(&format!("narration-v1/{name}"))).unwrap();
        assert!(
            !content.contains(".narration-") && !content.contains(s.0.to_str().unwrap()),
            "{name} leaks a host path"
        );
    }
    assert!(fs::read_dir(&s.0).unwrap().all(|e| {
        !e.unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".narration-")
    }));

    let receipt = read_json(&s.path("narration-v1/narration-receipt.json"));
    assert_eq!(receipt["generation"], json!({"calls": 6, "cache_hits": 0}));
    assert_eq!(receipt["provisional"], true);
    assert_eq!(receipt["acceptance"], "editorial");
    assert_eq!(receipt["segments"][0]["cache"], "miss");
    let ledger = fs::read_to_string(s.path("generation-receipt.jsonl")).unwrap();
    assert_eq!(ledger.lines().count(), 6);

    // Same plan again: every sentence is a hit, no request reaches the service, audio is identical.
    let second = narrate(&s.0, &server, "narration-v2", &[]);
    assert!(second.status.success(), "{}", text(&second));
    assert!(
        text(&second).contains("0 generation calls; that is the bill (6 cache hits)"),
        "{}",
        text(&second)
    );
    assert_eq!(server.requests().len(), 6);
    let again = read_json(&s.path("narration-v2/timing.json"));
    for (a, b) in timing["segments"]
        .as_array()
        .unwrap()
        .iter()
        .zip(again["segments"].as_array().unwrap())
    {
        assert_eq!(a["audio_sha256"], b["audio_sha256"]);
    }
    assert_eq!(
        read_json(&s.path("narration-v2/narration-receipt.json"))["segments"][0]["cache"],
        "hit"
    );

    // A corrupted cached take is detected and regenerated, never reused.
    let victim = fs::read_dir(s.path("cache/generation"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let entry = fs::read_dir(victim)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    fs::write(entry.join("speech.wav"), b"tampered").unwrap();
    let third = narrate(&s.0, &server, "narration-v3", &[]);
    assert!(third.status.success(), "{}", text(&third));
    assert!(
        text(&third).contains("1 generation calls; that is the bill (5 cache hits)"),
        "{}",
        text(&third)
    );

    // The output directory must be new.
    let again = narrate(&s.0, &server, "narration-v1", &[]);
    assert!(
        !again.status.success() && text(&again).contains("already exists"),
        "{}",
        text(&again)
    );
}

#[test]
fn narrate_refuses_speed_before_any_request_and_rejects_silent_audio_without_leftovers() {
    let s = Scratch::new("narrate-refuse");
    let server = FakePocket::start();
    write_plan(&s.0, false);
    let sped = narrate(&s.0, &server, "narration-v1", &["--speed", "1.2"]);
    assert!(
        !sped.status.success() && text(&sped).contains("never time-stretched"),
        "{}",
        text(&sped)
    );
    assert!(server.requests().is_empty());
    assert!(!s.path("narration-v1").exists());

    let mut plan = read_json(&s.path("plan.json"));
    plan["scenes"][2]["narration"] = json!("SILENT speech here.");
    fs::write(s.path("plan.json"), serde_json::to_vec(&plan).unwrap()).unwrap();
    let silent = narrate(&s.0, &server, "narration-v1", &[]);
    assert!(
        !silent.status.success()
            && text(&silent).contains("silent")
            && text(&silent).contains("outro"),
        "{}",
        text(&silent)
    );
    assert!(!s.path("narration-v1").exists());
    assert!(fs::read_dir(&s.0).unwrap().all(|e| {
        !e.unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".narration-")
    }));
}

#[test]
fn a_spoken_override_with_the_wrong_sentence_count_names_the_segment() {
    let s = Scratch::new("narrate-spoken");
    let server = FakePocket::start();
    write_plan(&s.0, false);
    let mut plan = read_json(&s.path("plan.json"));
    plan["scenes"][0]["spoken"] = json!("One long sentence only.");
    fs::write(s.path("plan.json"), serde_json::to_vec(&plan).unwrap()).unwrap();
    let out = narrate(&s.0, &server, "narration-v1", &[]);
    assert!(
        !out.status.success() && text(&out).contains("intro") && text(&out).contains("sentences"),
        "{}",
        text(&out)
    );
    assert!(server.requests().is_empty());
}

#[test]
fn a_scene_over_300_seconds_fails_naming_the_scene() {
    let s = Scratch::new("narrate-long");
    let server = FakePocket::start();
    write_plan(&s.0, false);
    let mut plan = read_json(&s.path("plan.json"));
    plan["scenes"][2]["narration"] = json!(vec!["word"; 1200].join(" ") + ".");
    fs::write(s.path("plan.json"), serde_json::to_vec(&plan).unwrap()).unwrap();
    let out = narrate(&s.0, &server, "narration-v1", &[]);
    assert!(
        !out.status.success() && text(&out).contains("outro") && text(&out).contains("300"),
        "{}",
        text(&out)
    );
}

#[test]
fn captions_follow_the_sentence_times_and_use_the_written_text() {
    if !ffmpeg_available() {
        return;
    }
    let s = Scratch::new("captions-e2e");
    let server = FakePocket::start();
    write_plan(&s.0, false);
    assert!(narrate(&s.0, &server, "narration-v1", &[]).status.success());
    let run = |extra: &[&str]| {
        bin("explainer-captions")
            .arg("--root")
            .arg(&s.0)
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
    assert!(vtt.contains("cognitum.one") && !vtt.contains("dot one"));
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

#[test]
fn programme_mix_with_a_looped_bed_hits_the_target_and_the_length() {
    if !ffmpeg_available() {
        return;
    }
    let s = Scratch::new("mix-bed");
    let server = FakePocket::start();
    write_plan(&s.0, true);
    make_bed(&s.0, 9); // shorter than the programme, so it must loop with crossfades
    assert!(narrate(&s.0, &server, "narration-v1", &[]).status.success());
    let out = bin("programme-mix")
        .arg("--root")
        .arg(&s.0)
        .args([
            "--plan",
            "narration-v1/plan.json",
            "--timing",
            "narration-v1/timing.json",
            "--output",
            "narration-v1/mix.wav",
        ])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", text(&out));
    let receipt = read_json(&s.path("narration-v1/mix-receipt.json"));
    let plan = read_json(&s.path("narration-v1/plan.json"));
    let programme: f64 = plan["scenes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|sc| sc["duration"].as_f64().unwrap())
        .sum();
    let probe = ffprobe_json(&s.path("narration-v1/mix.wav"));
    assert_eq!(probe["streams"][0]["sample_rate"], "48000");
    assert_eq!(probe["streams"][0]["channels"], 2);
    assert!(
        (probe["format"]["duration"]
            .as_str()
            .unwrap()
            .parse::<f64>()
            .unwrap()
            - programme)
            .abs()
            < 0.1
    );
    let final_lufs = receipt["final"]["integrated_lufs"].as_f64().unwrap();
    assert!((final_lufs + 16.0).abs() <= 1.0, "{receipt}");
    assert!(
        receipt["bed"]["repeats"].as_u64().unwrap() >= 2,
        "{receipt}"
    );
    assert_eq!(receipt["bed"]["ducking"], false);
    assert_eq!(receipt["bed"]["target_lufs"], -38.0);
    assert_eq!(receipt["segments"].as_array().unwrap().len(), 4);
    assert_eq!(receipt["provisional"], true);
    assert!(
        receipt["final"]["true_peak_dbtp"].as_f64().unwrap() <= -1.5 + 0.1 + 1e-9
            || !receipt["warnings"].as_array().unwrap().is_empty()
    );
    assert!(
        !fs::read_to_string(s.path("narration-v1/mix-receipt.json"))
            .unwrap()
            .contains(s.0.to_str().unwrap())
    );
    // The mix is independent of the bed's own level: it is measured and re-gained, not assumed.
    assert!(
        receipt["bed"]["measured_lufs"]
            .as_f64()
            .unwrap()
            .is_finite()
    );
    // Never overwrites.
    let again = bin("programme-mix")
        .arg("--root")
        .arg(&s.0)
        .args([
            "--plan",
            "narration-v1/plan.json",
            "--timing",
            "narration-v1/timing.json",
            "--output",
            "narration-v1/mix.wav",
        ])
        .output()
        .unwrap();
    assert!(!again.status.success() && text(&again).contains("already exists"));
}

#[test]
fn programme_mix_voice_only_runs_the_same_path() {
    if !ffmpeg_available() {
        return;
    }
    let s = Scratch::new("mix-voice");
    let server = FakePocket::start();
    write_plan(&s.0, false);
    assert!(
        narrate(
            &s.0,
            &server,
            "narration-v1",
            &["--lead", "0.5", "--breathing", "0.4"]
        )
        .status
        .success()
    );
    let out = bin("programme-mix")
        .arg("--root")
        .arg(&s.0)
        .args([
            "--plan",
            "narration-v1/plan.json",
            "--timing",
            "narration-v1/timing.json",
            "--output",
            "narration-v1/mix.wav",
            "--target-lufs",
            "-20",
        ])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", text(&out));
    let receipt = read_json(&s.path("narration-v1/mix-receipt.json"));
    assert!(receipt["bed"].is_null());
    assert!((receipt["final"]["integrated_lufs"].as_f64().unwrap() + 20.0).abs() <= 1.0);
    assert_eq!(receipt["lead"], 0.5);
}

#[test]
fn programme_mix_refuses_overlap_and_a_tampered_segment() {
    if !ffmpeg_available() {
        return;
    }
    let s = Scratch::new("mix-overlap");
    let server = FakePocket::start();
    write_plan(&s.0, false);
    assert!(narrate(&s.0, &server, "narration-v1", &[]).status.success());
    let mix = |output: &str| {
        bin("programme-mix")
            .arg("--root")
            .arg(&s.0)
            .args([
                "--plan",
                "narration-v1/plan.json",
                "--timing",
                "narration-v1/timing.json",
                "--output",
                output,
            ])
            .output()
            .unwrap()
    };
    // A segment whose speech outruns its slot: make the "intro" WAV 20 s long and fix its hash.
    let long = Pcm {
        rate: 24_000,
        samples: (0..24_000 * 20)
            .map(|i| ((f64::from(i) * 0.05).sin() * 5000.0) as i16)
            .collect(),
    }
    .to_wav();
    let original = fs::read(s.path("narration-v1/intro.wav")).unwrap();
    fs::write(s.path("narration-v1/intro.wav"), &long).unwrap();
    let out = mix("narration-v1/a.wav");
    assert!(
        !out.status.success() && text(&out).contains("no longer matches"),
        "{}",
        text(&out)
    );
    let mut timing = read_json(&s.path("narration-v1/timing.json"));
    timing["segments"][0]["audio_sha256"] = json!(sha2_hex(&long));
    fs::write(
        s.path("narration-v1/timing.json"),
        serde_json::to_vec(&timing).unwrap(),
    )
    .unwrap();
    let out = mix("narration-v1/b.wav");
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

#[test]
fn generation_cache_round_trip_through_the_binary() {
    let s = Scratch::new("gencache-cli");
    fs::write(
        s.path("params.json"),
        r#"{"seed": 7, "graph": {"b": 1, "a": 2}}"#,
    )
    .unwrap();
    fs::write(s.path("shot.png"), b"screenshot v1").unwrap();
    fs::write(s.path("out.png"), b"generated image").unwrap();
    let run = |verb: &str, extra: &[&str]| {
        bin("generation-cache")
            .arg("--root")
            .arg(&s.0)
            .arg(verb)
            .args([
                "--provider",
                "comfyui",
                "--model",
                "sdxl-1.0",
                "--params",
                "params.json",
                "--input",
                "shot.png",
                "--weight",
            ])
            .arg("ab".repeat(32))
            .args(["--text", "a prompt"])
            .args(extra)
            .output()
            .unwrap()
    };
    let key = run("key", &[]);
    assert!(key.status.success());
    let hash = String::from_utf8(key.stdout).unwrap().trim().to_owned();
    assert_eq!(hash.len(), 64);
    let miss = run("lookup", &[]);
    assert_eq!(miss.status.code(), Some(1), "{}", text(&miss));
    let store = run("store", &["--output", "out.png", "--gpu-seconds", "12.5"]);
    assert!(store.status.success(), "{}", text(&store));
    let hit = run("lookup", &[]);
    assert!(hit.status.success());
    assert!(String::from_utf8_lossy(&hit.stdout).trim().ends_with(&hash));
    let line: Value = serde_json::from_str(
        fs::read_to_string(s.path("generation-receipt.jsonl"))
            .unwrap()
            .lines()
            .next()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(line["request_sha256"], hash.as_str());
    assert_eq!(line["tier"], "local");
    assert_eq!(line["cache"], "miss");
    assert_eq!(line["gpu_seconds"], 12.5);
    assert_eq!(line["provider"], "comfyui");
    // A changed screenshot under the same filename is a different request: a miss again.
    fs::write(s.path("shot.png"), b"screenshot v2").unwrap();
    assert_eq!(run("lookup", &[]).status.code(), Some(1));
    assert_ne!(
        String::from_utf8(run("key", &[]).stdout).unwrap().trim(),
        hash
    );
    // A cloud-tier store through this command is refused: only the gated provider path may record it.
    let cloud = run("store", &["--output", "out.png", "--tier", "cloud"]);
    assert!(
        !cloud.status.success() && text(&cloud).contains("authorisation gate"),
        "{}",
        text(&cloud)
    );
}

#[test]
fn a_cloud_provider_is_blocked_without_authorisation_or_key_and_never_calls_curl() {
    let s = Scratch::new("cloud-blocked");
    write_plan(&s.0, false);
    // A curl that would leave a marker if anything ever ran it.
    let curl = s.path("marker-curl");
    fs::write(
        &curl,
        format!(
            "#!/bin/sh\n[ \"$1\" = --probe ] && exit 0\ntouch {}\n",
            s.path("curl-ran").display()
        ),
    )
    .unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&curl, fs::Permissions::from_mode(0o755)).unwrap();
    }
    // Wait out ETXTBSY: another test thread may fork while the script is still open for writing.
    for _ in 0..200 {
        match Command::new(&curl).arg("--probe").output() {
            Ok(_) => break,
            Err(e) if e.raw_os_error() == Some(26) => {
                thread::sleep(std::time::Duration::from_millis(10))
            }
            Err(e) => panic!("{e}"),
        }
    }
    let _ = fs::remove_file(s.path("curl-ran"));
    let run = |env_key: Option<&str>| {
        let mut command = bin("explainer-narrate");
        command
            .env("VP_CURL", &curl)
            .env_remove("FAL_KEY")
            .arg("--root")
            .arg(&s.0)
            .args([
                "--plan",
                "plan.json",
                "--output",
                "narration-v1",
                "--provider",
                "fal",
                "--voice",
                "Rachel",
            ]);
        if let Some(key) = env_key {
            command.env("FAL_KEY", key);
        }
        command.output().unwrap()
    };
    let none = run(None);
    assert!(!s.path("curl-ran").exists());
    assert!(
        !none.status.success() && text(&none).starts_with("explainer-narrate: BLOCKED"),
        "{}",
        text(&none)
    );
    fs::write(
        s.path("cloud-authorisation.json"),
        r#"{"schema":"cloud-authorisation/1","provider":"fal","data_classes":["narration_text"],"spend_cap_usd":5.0,"authorised_by":"operator","date":"2026-11-29"}"#,
    )
    .unwrap();
    let no_key = run(None);
    assert!(
        !s.path("curl-ran").exists(),
        "curl must not run without a key"
    );
    assert!(
        !no_key.status.success() && text(&no_key).contains("FAL_KEY is not set"),
        "{}",
        text(&no_key)
    );
    let secret = "fal-SECRET-do-not-leak";
    let with_key = run(Some(secret));
    // The marker curl returns nothing, so decoding fails; the key must appear nowhere in the output.
    assert!(!with_key.status.success());
    assert!(!text(&with_key).contains(secret));
    assert!(!s.path("narration-v1").exists());
    for entry in fs::read_dir(&s.0).unwrap() {
        let path = entry.unwrap().path();
        if path.is_file() {
            assert!(
                !String::from_utf8_lossy(&fs::read(&path).unwrap()).contains(secret),
                "{}",
                path.display()
            );
        }
    }
}

#[test]
fn generation_cache_refuses_paths_outside_the_root_but_accepts_a_weight_digest() {
    let s = Scratch::new("gencache-confine");
    let root = s.path("root");
    fs::create_dir_all(&root).unwrap();
    fs::write(s.path("outside.bin"), b"secret").unwrap();
    fs::write(root.join("inside.bin"), b"weights").unwrap();
    let key = |flag: &str, value: &str| {
        bin("generation-cache")
            .arg("--root")
            .arg(&root)
            .args(["key", "--provider", "comfyui", flag, value])
            .output()
            .unwrap()
    };
    let outside = s.path("outside.bin");
    for (flag, value) in [
        ("--input", "/etc/hostname"),
        ("--input", "../outside.bin"),
        ("--input", outside.to_str().unwrap()),
        ("--weight", "../outside.bin"),
        ("--params", "../outside.bin"),
    ] {
        let out = key(flag, value);
        assert!(
            !out.status.success()
                && (text(&out).contains("outside the production root")
                    || text(&out).contains("unsafe receipt path")),
            "{flag} {value}: {}",
            text(&out)
        );
    }
    assert!(key("--weight", "inside.bin").status.success());
    assert!(key("--weight", &"cd".repeat(32)).status.success());
}

#[test]
fn a_paid_cloud_call_that_fails_afterwards_still_counts_against_the_cap() {
    let s = Scratch::new("cloud-cap");
    fs::create_dir_all(s.path("repo")).unwrap();
    let plan = json!({"schema_version": 1, "repo_root": "repo", "fps": 24,
        "scenes": [{"id": "one", "narration": "Just one sentence."}]});
    fs::write(s.path("plan.json"), plan.to_string()).unwrap();
    fs::write(
        s.path("cloud-authorisation.json"),
        r#"{"schema":"cloud-authorisation/1","provider":"fal","data_classes":["narration_text"],"spend_cap_usd":0.15,"authorised_by":"operator","date":"2026-11-29"}"#,
    )
    .unwrap();
    // A curl that counts its calls and returns a reply fal would never send.
    let curl = s.path("counting-curl");
    fs::write(
        &curl,
        format!(
            "#!/bin/sh\n[ \"$1\" = --probe ] && exit 0\ncat > /dev/null\necho call >> {}\necho '{{\"unexpected\":true}}'\n",
            s.path("calls").display()
        ),
    )
    .unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&curl, fs::Permissions::from_mode(0o755)).unwrap();
    }
    for _ in 0..200 {
        match Command::new(&curl).arg("--probe").output() {
            Ok(_) => break,
            Err(e) if e.raw_os_error() == Some(26) => {
                thread::sleep(std::time::Duration::from_millis(10))
            }
            Err(e) => panic!("{e}"),
        }
    }
    let run = |output: &str| {
        bin("explainer-narrate")
            .env("VP_CURL", &curl)
            .env("FAL_KEY", "fal-cap-test-key")
            .arg("--root")
            .arg(&s.0)
            .args([
                "--plan",
                "plan.json",
                "--output",
                output,
                "--provider",
                "fal",
                "--voice",
                "Rachel",
            ])
            .output()
            .unwrap()
    };
    let first = run("narration-v1");
    assert!(
        !first.status.success() && text(&first).contains("audio url"),
        "{}",
        text(&first)
    );
    let calls = || fs::read_to_string(s.path("calls")).unwrap().lines().count();
    assert_eq!(calls(), 1);
    let ledger = fs::read_to_string(s.path("generation-receipt.jsonl")).unwrap();
    assert_eq!(
        ledger.lines().count(),
        1,
        "the paid call is recorded though it failed: {ledger}"
    );
    let line: Value = serde_json::from_str(ledger.lines().next().unwrap()).unwrap();
    assert_eq!(
        (line["tier"].as_str(), line["cost_usd"].as_f64()),
        (Some("cloud"), Some(0.10))
    );
    // A second run would take the spend to 0.20, over the 0.15 cap: refused before any call.
    let second = run("narration-v2");
    assert!(
        !second.status.success() && text(&second).contains("exceeds"),
        "{}",
        text(&second)
    );
    assert_eq!(calls(), 1, "no second paid call may be made");
    assert!(
        !text(&first).contains("fal-cap-test-key") && !text(&second).contains("fal-cap-test-key")
    );
}

fn sha2_hex(bytes: &[u8]) -> String {
    video_production_runtime::explainer::generation::sha256_hex(bytes)
}

/// Live smoke test against the estate's Pocket service. Run with `--ignored`.
#[test]
#[ignore = "needs the live pocket-tts service on the estate network"]
fn live_pocket_smoke() {
    let s = Scratch::new("live-pocket");
    fs::create_dir_all(s.path("repo")).unwrap();
    let plan = json!({"schema_version": 1, "repo_root": "repo", "fps": 24,
        "scenes": [{"id": "smoke", "narration": "This is a short check. It has three sentences. That is all."}]});
    fs::write(s.path("plan.json"), plan.to_string()).unwrap();
    let out = bin("explainer-narrate")
        .arg("--root")
        .arg(&s.0)
        .args([
            "--plan",
            "plan.json",
            "--output",
            "narration-v1",
            "--endpoint",
            "http://pocket-tts:8000",
        ])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", text(&out));
    let timing = read_json(&s.path("narration-v1/timing.json"));
    assert_eq!(
        timing["segments"][0]["sentences"].as_array().unwrap().len(),
        3
    );
    eprintln!("{}", text(&out));
}
