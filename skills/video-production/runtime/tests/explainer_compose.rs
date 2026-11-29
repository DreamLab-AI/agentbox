//! Integration tests for `explainer-compose` and `render-gate` against real ffmpeg.
//! They skip when ffmpeg (or, for OCR, tesseract) is absent.
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use video_production_runtime::explainer::compose::{
    self, Options, ffprobe, has_stream, probe_duration,
};

fn have(tool: &str) -> bool {
    Command::new(tool)
        .arg("-version")
        .output()
        .is_ok_and(|o| o.status.success())
}

macro_rules! need_ffmpeg {
    () => {
        if !have("ffmpeg") || !have("ffprobe") {
            eprintln!("skipped: ffmpeg is not installed");
            return;
        }
    };
}

struct Dir(PathBuf);
impl Dir {
    fn new(tag: &str) -> Dir {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let d =
            std::env::temp_dir().join(format!("vpr {tag} test's {}-{nonce}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        Dir(d)
    }
    fn p(&self, n: &str) -> PathBuf {
        self.0.join(n)
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn ff(args: &[&str]) {
    let o = Command::new("ffmpeg")
        .args(["-nostdin", "-v", "error", "-y"])
        .args(args)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
}

/// Synthetic production: a repo file, narration audio, still, clip and a 800x450 capture with
/// hand-written events.
fn production(d: &Dir) {
    fs::write(d.p("source.py"), "def hello(): return 'hello'\n").unwrap();
    fs::write(d.p("workflow.json"), "{\"nodes\": []}").unwrap();
    fs::write(d.p("comfy-receipt.json"), "{\"prompt_id\": \"fixture\"}").unwrap();
    ff(&[
        "-f",
        "lavfi",
        "-i",
        "sine=frequency=440:duration=0.5",
        d.p("voice.wav").to_str().unwrap(),
    ]);
    ff(&[
        "-f",
        "lavfi",
        "-i",
        "testsrc2=size=320x180:rate=12",
        "-t",
        "1",
        "-c:v",
        "libx264",
        d.p("clip.mp4").to_str().unwrap(),
    ]);
    ff(&[
        "-i",
        d.p("clip.mp4").to_str().unwrap(),
        "-frames:v",
        "1",
        d.p("screen.png").to_str().unwrap(),
    ]);
    ff(&[
        "-f",
        "lavfi",
        "-i",
        "testsrc2=size=800x450:rate=15",
        "-t",
        "8",
        "-c:v",
        "libx264",
        "-pix_fmt",
        "yuv420p",
        d.p("capture.mp4").to_str().unwrap(),
    ]);
    fs::write(
        d.p("events.json"),
        json!({"schema": "journey-events/1", "viewport": {"width": 800, "height": 450, "scale": 1.0},
          "capture": {"path": "capture.mp4", "fps": 15, "duration": 8.0},
          "marks": [
            {"id": "ch1", "t": 0.0, "box": {"x": 0, "y": 0, "width": 800, "height": 450}, "hold": 3.0},
            {"id": "ch2", "t": 3.0, "box": {"x": 480, "y": 170, "width": 220, "height": 110}, "hold": 4.0}]})
        .to_string(),
    )
    .unwrap();
}

fn plan() -> Value {
    let base = |id: &str, kind: &str| {
        json!({"id": id, "kind": kind, "title": format!("Scene {id}"), "duration": 1,
        "narration": "Hello there.", "audio": "voice.wav", "evidence": ["source.py"]})
    };
    let mut flow = base("flow", "diagram");
    flow["nodes"] = json!(["User", "Hello function", "Response"]);
    let mut screen = base("screen", "image");
    screen["asset"] = json!("screen.png");
    let mut clip = base("clip", "video");
    clip["asset"] = json!("clip.mp4");
    clip["generation"] = json!({"model": "fixture-model", "workflow": "workflow.json", "prompt_id": "fixture", "receipt": "comfy-receipt.json"});
    let mut intro = base("intro", "title");
    intro["title"] = json!("Hello: 100% 'world'");
    json!({"schema_version": 2, "title": "Hello", "audience": "New maintainers", "repo_root": ".",
      "width": 960, "height": 540, "fps": 12, "badge": "Local build",
      "scenes": [intro, flow, screen, clip,
        {"id": "tour", "kind": "journey", "title": "Booking a slot", "asset": "capture.mp4", "events": "events.json",
         "evidence": ["source.py"],
         "beats": [
           {"mark": "ch1", "wide": true, "narration": "The page opens on today's slots.", "duration": 2.0, "audio": "voice.wav"},
           {"mark": "ch2", "zoom": 1.35, "narration": "One click books the slot.", "duration": 2.5, "audio": "voice.wav",
            "callout": {"title": "Booked in one step", "sub": "No form, no reload", "place": "auto"}}]}]})
}

fn write_plan(d: &Dir, p: &Value) -> PathBuf {
    fs::write(d.p("plan.json"), p.to_string()).unwrap();
    d.p("plan.json")
}

fn opts() -> Options {
    Options {
        profile: Some("master".into()),
        ..Options::default()
    }
}

fn check(d: &Dir, p: &Value, delivery: bool) -> Result<(), String> {
    let path = write_plan(d, p);
    let o = Options {
        preview: !delivery,
        ..Options::default()
    };
    let l = compose::load(&path, &o)?;
    compose::validate(&l.plan, &l.root, delivery, false, 1.5).map(|_| ())
}

fn first_frame_gray(video: &Path, w: usize, h: usize) -> Vec<u8> {
    let out = Command::new("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(video)
        .args(["-frames:v", "1", "-f", "rawvideo", "-pix_fmt", "gray", "-"])
        .output()
        .unwrap()
        .stdout;
    assert_eq!(out.len(), w * h);
    out
}

#[test]
fn all_five_kinds_render_with_programme_audio_chapters_and_poster() {
    need_ffmpeg!();
    let d = Dir::new("five");
    production(&d);
    let path = write_plan(&d, &plan());
    let out = d.p("delivery");
    let receipt = compose::compose(&path, &out, &opts()).unwrap();
    let info = ffprobe(&out.join("explainer.mp4")).unwrap();
    for k in ["video", "audio", "subtitle"] {
        assert!(has_stream(&info, k), "missing {k}");
    }
    let v = info["streams"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["codec_type"] == "video")
        .unwrap();
    assert_eq!(
        (v["width"].as_u64(), v["height"].as_u64()),
        (Some(960), Some(540))
    );
    assert!(
        (probe_duration(&info) - 8.5).abs() < 0.3,
        "{}",
        probe_duration(&info)
    );
    let chapters: Value =
        serde_json::from_str(&fs::read_to_string(out.join("chapters.json")).unwrap()).unwrap();
    let list = chapters["chapters"].as_array().unwrap();
    assert_eq!(
        list.len(),
        6,
        "five scenes plus the beat with a callout: {list:?}"
    );
    assert_eq!(list[5]["title"], "Booked in one step");
    assert!((list[5]["t"].as_f64().unwrap() - 6.0).abs() < 0.05);
    assert_eq!(receipt["status"], "rendered-needs-editorial-review");
    assert_eq!(receipt["provisional"], true);
    assert_eq!(receipt["acceptance"], "editorial");
    assert_eq!(receipt["caption_timing"], "scene-paced");
    assert_eq!(receipt["encode"]["profile"], "master");
    assert_eq!(receipt["encode"]["final_crf"], 18);
    assert_eq!(receipt["generation_calls"], 1);
    let g = &receipt["generation"][0];
    assert_eq!(g["scene_id"], "clip");
    for f in ["workflow", "receipt"] {
        let name = g[f].as_str().unwrap().to_owned();
        assert!(!name.starts_with('/'), "root-relative: {name}");
        let sha = g[format!("{f}_sha256")].as_str().unwrap();
        assert_eq!(receipt["assets"][&name], sha);
        assert_eq!(sha, compose::sha256_file(&d.p(&name)).unwrap());
    }
    assert_eq!(
        g["asset_sha256"],
        compose::sha256_file(&d.p("clip.mp4")).unwrap()
    );
    assert!(
        receipt["poster_t"].as_f64().unwrap() > 0.5,
        "poster must not be the first frame"
    );
    assert_eq!(
        receipt["source_commit"],
        Value::Null,
        "a temp dir is not a git tree"
    );
    assert!(
        receipt["source_commit_reason"]
            .as_str()
            .unwrap()
            .contains("git")
    );
    assert!(
        receipt["assets"]
            .as_object()
            .unwrap()
            .contains_key("capture.mp4")
    );
    assert!(
        receipt["sources"]
            .as_object()
            .unwrap()
            .contains_key("source.py")
    );
    for f in [
        "explainer.mp4",
        "poster.jpg",
        "captions.vtt",
        "captions.srt",
        "transcript.md",
        "chapters.json",
        "plan.json",
        "receipt.json",
    ] {
        assert!(out.join(f).is_file(), "{f}");
    }
    assert!(
        fs::read_to_string(out.join("captions.vtt"))
            .unwrap()
            .starts_with("WEBVTT")
    );
    assert!(
        fs::read_to_string(out.join("transcript.md"))
            .unwrap()
            .contains("One click books the slot.")
    );
    // The delivered plan validates again from its production root, paths root-relative.
    let delivered: Value =
        serde_json::from_str(&fs::read_to_string(out.join("plan.json")).unwrap()).unwrap();
    assert_eq!(delivered["scenes"][4]["asset"], "capture.mp4");
    let again = Options {
        root: Some(d.0.clone()),
        preview: false,
        ..Options::default()
    };
    let l = compose::load(&out.join("plan.json"), &again).unwrap();
    compose::validate(&l.plan, &l.root, true, false, 1.5).unwrap();
    // The output must be new.
    assert!(
        compose::compose(&path, &out, &opts())
            .unwrap_err()
            .contains("already exists")
    );
    // Keep frames for human review.
    if let Ok(keep) = std::env::var("VPR_KEEP_DIR") {
        for (i, t) in ["6.1", "7.5", "4.1", "0.8"].iter().enumerate() {
            let _ = Command::new("ffmpeg")
                .args(["-v", "error", "-y", "-ss", t, "-i"])
                .arg(out.join("explainer.mp4"))
                .args(["-frames:v", "1"])
                .arg(Path::new(&keep).join(format!("f{i}-{t}.png")))
                .output();
        }
        let _ = fs::copy(
            out.join("explainer.mp4"),
            Path::new(&keep).join("explainer.mp4"),
        );
        let _ = fs::copy(out.join("plan.json"), Path::new(&keep).join("plan.json"));
    }
}

#[test]
fn a_supplied_mix_is_muxed_once_and_must_match_the_video() {
    need_ffmpeg!();
    let d = Dir::new("mix");
    production(&d);
    let mut p = plan();
    for s in p["scenes"].as_array_mut().unwrap() {
        s.as_object_mut().unwrap().remove("audio");
        for b in s["beats"].as_array_mut().into_iter().flatten() {
            b.as_object_mut().unwrap().remove("audio");
        }
    }
    let path = write_plan(&d, &p);
    ff(&[
        "-f",
        "lavfi",
        "-i",
        "sine=frequency=330:duration=8.5",
        "-ar",
        "48000",
        "-ac",
        "2",
        d.p("mix.wav").to_str().unwrap(),
    ]);
    ff(&[
        "-f",
        "lavfi",
        "-i",
        "sine=frequency=330:duration=7",
        "-ar",
        "48000",
        "-ac",
        "2",
        d.p("short.wav").to_str().unwrap(),
    ]);
    // Delivery without a mix or narration audio is refused.
    assert!(
        compose::compose(&path, &d.p("nomix"), &opts())
            .unwrap_err()
            .contains("requires narration")
    );
    let bad = Options {
        mix: Some(d.p("short.wav")),
        ..opts()
    };
    assert!(
        compose::compose(&path, &d.p("bad"), &bad)
            .unwrap_err()
            .contains("within 0.1 s")
    );
    assert!(
        !d.p("bad").exists(),
        "a failed compose leaves nothing behind"
    );
    let good = Options {
        mix: Some(d.p("mix.wav")),
        ..opts()
    };
    let r = compose::compose(&path, &d.p("good"), &good).unwrap();
    assert_eq!(r["audio"]["source"], "mix");
    assert!(r["inputs"]["mix"]["sha256"].as_str().unwrap().len() == 64);
}

#[test]
fn the_built_in_track_is_measured_to_minus_16_lufs() {
    need_ffmpeg!();
    let d = Dir::new("lufs");
    production(&d);
    let path = write_plan(&d, &plan());
    let r = compose::compose(&path, &d.p("out"), &opts()).unwrap();
    assert_eq!(r["audio"]["source"], "built-in");
    assert!(r["audio"]["gain_db"].as_f64().is_some());
    let o = Command::new("ffmpeg")
        .args(["-nostats", "-i"])
        .arg(d.p("out/explainer.mp4"))
        .args(["-af", "ebur128", "-f", "null", "-"])
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&o.stderr).into_owned();
    let summary = err.rsplit("Integrated loudness:").next().unwrap();
    let line = summary
        .lines()
        .find(|l| l.trim_start().starts_with("I:"))
        .unwrap();
    let lufs: f64 = line.split_whitespace().nth(1).unwrap().parse().unwrap();
    assert!((lufs + 16.0).abs() < 1.0, "delivered loudness {lufs} LUFS");
}

#[test]
fn the_receipt_records_the_source_commit_and_whether_the_tree_is_dirty() {
    need_ffmpeg!();
    if !have("git") {
        return;
    }
    let d = Dir::new("git");
    let repo = d.p("repo");
    fs::create_dir(&repo).unwrap();
    let git = |args: &[&str]| {
        let o = Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
            .args(args)
            .output()
            .unwrap();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    };
    git(&["init", "-q"]);
    fs::write(repo.join("source.py"), "x = 1\n").unwrap();
    git(&["add", "."]);
    git(&["commit", "-q", "-m", "init"]);
    let mut p = v1(&d);
    p["repo_root"] = json!("repo");
    let path = write_plan(&d, &p);
    let o = Options {
        preview: true,
        profile: Some("master".into()),
        ..Options::default()
    };
    let clean = compose::compose(&path, &d.p("clean"), &o).unwrap();
    assert_eq!(clean["source_commit"].as_str().unwrap().len(), 40);
    assert_eq!(clean["dirty"], false);
    fs::write(repo.join("source.py"), "x = 2\n").unwrap();
    let dirty = compose::compose(&path, &d.p("dirty"), &o).unwrap();
    assert_eq!(dirty["source_commit"], clean["source_commit"]);
    assert_eq!(dirty["dirty"], true);
}

#[test]
fn a_hold_shorter_than_the_beat_fails_beyond_the_freeze_cap() {
    need_ffmpeg!();
    let d = Dir::new("freeze");
    production(&d);
    let mut p = plan();
    p["scenes"][4]["beats"][1]["duration"] = json!(5.6);
    let e = check(&d, &p, true).unwrap_err();
    assert!(
        e.contains("tour/ch2")
            && e.contains("holds 4.0 s")
            && e.contains("re-record with hold ≥ 5.6 s"),
        "{e}"
    );
    p["scenes"][4]["beats"][1]["duration"] = json!(5.5);
    check(&d, &p, true).unwrap();
    assert!(
        check(
            &d,
            &{
                p["scenes"][4]["beats"][1]["duration"] = json!(5.51);
                p.clone()
            },
            true
        )
        .is_err()
    );
}

#[test]
fn a_callout_that_covers_its_target_or_leaves_the_margin_fails_validation() {
    need_ffmpeg!();
    let d = Dir::new("card");
    production(&d);
    let mut p = plan();
    // Target at x 480..700 of 800 under a 1.35 zoom lies right of centre in the frame.
    p["scenes"][4]["beats"][1]["callout"]["place"] = json!({"x": 560, "y": 250});
    let e = check(&d, &p, true).unwrap_err();
    assert!(e.contains("tour/ch2") && e.contains("cover"), "{e}");
    p["scenes"][4]["beats"][1]["callout"]["place"] = json!({"x": 900, "y": 250});
    assert!(check(&d, &p, true).unwrap_err().contains("safe margin"));
    p["scenes"][4]["beats"][1]["callout"]["place"] = json!("left");
    check(&d, &p, true).unwrap();
}

#[test]
fn over_budget_after_the_crf_ceiling_names_the_figures() {
    need_ffmpeg!();
    let d = Dir::new("budget");
    production(&d);
    let path = write_plan(&d, &plan());
    let o = Options {
        profile: Some("custom".into()),
        budget: Some(0.001),
        ..Options::default()
    };
    let e = compose::compose(&path, &d.p("out"), &o).unwrap_err();
    assert!(
        e.contains("over budget") && e.contains("MB/min") && e.contains("0.00 MB"),
        "{e}"
    );
    assert!(!d.p("out").exists());
}

// ---- ported from test_video_project.py ---------------------------------------------

fn v1(d: &Dir) -> Value {
    fs::write(d.p("source.py"), "def hello(): return 'hello'\n").unwrap();
    json!({"schema_version": 1, "title": "Hello", "audience": "New maintainers", "repo_root": ".", "width": 320, "height": 180, "fps": 12,
      "scenes": [{"id": "intro", "kind": "title", "duration": 1, "title": "Hello: 100% 'world'", "narration": "Hello there.", "evidence": ["source.py"]}]})
}

#[test]
fn v1_validation_rules_are_unchanged() {
    let d = Dir::new("v1");
    let mut p = v1(&d);
    assert!(
        check(&d, &p, true)
            .unwrap_err()
            .contains("requires narration")
    );
    check(&d, &p, false).unwrap();
    p["scenes"][0]["evidence"] = json!(["../escape"]);
    assert!(
        check(&d, &p, false)
            .unwrap_err()
            .contains("source evidence")
    );
    p["scenes"][0]["evidence"] = json!(["source.py"]);
    p["scenes"][0]["kind"] = json!("image");
    p["scenes"][0]["asset"] = json!("missing.png");
    assert!(check(&d, &p, false).unwrap_err().contains("missing asset"));
    fs::write(d.p("clip.mp4"), b"x").unwrap();
    p["scenes"][0]["kind"] = json!("video");
    p["scenes"][0]["asset"] = json!("clip.mp4");
    p["scenes"][0]["role"] = json!("hero");
    assert!(
        check(&d, &p, false)
            .unwrap_err()
            .contains("model, workflow")
    );
    p["scenes"][0].as_object_mut().unwrap().remove("role");
    for g in [
        json!(null),
        json!("model"),
        json!({}),
        json!({"model": "m"}),
        json!({"model": "m", "workflow": "source.py", "prompt_id": 42}),
    ] {
        p["scenes"][0]["generation"] = g;
        let e = check(&d, &p, false).unwrap_err();
        assert!(e.contains("generation needs"), "{e}");
    }
}

#[test]
fn v1_readability_and_title_rules() {
    let d = Dir::new("v1b");
    let mut p = v1(&d);
    p["scenes"][0]["narration"] = json!("Many words ".repeat(300));
    assert!(check(&d, &p, false).unwrap_err().contains("readability"));
    p["scenes"][0]["narration"] = json!("Hello there.");
    p["scenes"][0]["title"] = json!("Long title ".repeat(100));
    assert!(check(&d, &p, false).unwrap_err().contains("two lines"));
}

#[test]
fn v1_audio_must_fit_the_scene() {
    need_ffmpeg!();
    let d = Dir::new("v1c");
    let mut p = v1(&d);
    ff(&[
        "-f",
        "lavfi",
        "-i",
        "sine=frequency=440:duration=0.5",
        d.p("voice.wav").to_str().unwrap(),
    ]);
    p["scenes"][0]["audio"] = json!("voice.wav");
    check(&d, &p, true).unwrap();
    p["scenes"][0]["duration"] = json!(0.3);
    assert!(
        check(&d, &p, true)
            .unwrap_err()
            .contains("exceeds scene duration")
    );
}

#[test]
fn v1_portrait_caption_stays_inside_the_rendered_frame() {
    need_ffmpeg!();
    let d = Dir::new("portrait");
    let mut p = v1(&d);
    p["width"] = json!(360);
    p["height"] = json!(640);
    p["scenes"][0]["title"] = json!("Portrait");
    p["scenes"][0]["caption"] = json!("Exactly fifty-two characters of on-screen caption txt");
    assert!(
        check(&d, &p, false)
            .unwrap_err()
            .contains("caption must fit two lines")
    );
    p["scenes"][0]["caption"] = json!("A clear message on screen");
    let path = write_plan(&d, &p);
    let o = Options {
        preview: true,
        ..Options::default()
    };
    let out = d.p("portrait-out");
    let r = compose::compose(&path, &out, &o).unwrap();
    assert_eq!(r["status"], "preview");
    let raw = first_frame_gray(&out.join("explainer.mp4"), 360, 640);
    let edges: Vec<u8> = (540..640)
        .flat_map(|y| (0..8).chain(352..360).map(move |x| (y, x)))
        .map(|(y, x)| raw[y * 360 + x])
        .collect();
    let centre: Vec<u8> = (540..640)
        .flat_map(|y| (30..330).map(move |x| (y, x)))
        .map(|(y, x)| raw[y * 360 + x])
        .collect();
    assert!(
        *edges.iter().max().unwrap() < 100,
        "caption touches frame edge"
    );
    assert!(
        *centre.iter().max().unwrap() > 200,
        "caption text must actually be visible"
    );
}

#[test]
fn v1_low_fps_compose_and_all_kinds() {
    need_ffmpeg!();
    let d = Dir::new("v1d");
    production(&d);
    let mut p = plan();
    p["schema_version"] = json!(1);
    p["scenes"].as_array_mut().unwrap().pop();
    p.as_object_mut().unwrap().remove("badge");
    p["width"] = json!(320);
    p["height"] = json!(180);
    p["fps"] = json!(1);
    let path = write_plan(&d, &p);
    let r = compose::compose(&path, &d.p("low"), &opts()).unwrap();
    assert!((r["duration"].as_f64().unwrap() - 4.0).abs() < 0.3);
}

// ---- render-gate ------------------------------------------------------------------

fn gate_bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_render-gate"))
}

fn listing(d: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(d)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}

fn titled_delivery(d: &Dir, title: &str) -> PathBuf {
    fs::write(d.p("source.py"), "x = 1\n").unwrap();
    let p = json!({"schema_version": 1, "title": "Gate", "audience": "Reviewers", "repo_root": ".", "width": 1280, "height": 720, "fps": 12,
      "scenes": [{"id": "intro", "kind": "title", "duration": 3, "title": title, "narration": "A plain sentence.", "evidence": ["source.py"]}]});
    let path = write_plan(d, &p);
    let out = d.p("delivery");
    compose::compose(
        &path,
        &out,
        &Options {
            preview: true,
            profile: Some("master".into()),
            ..Options::default()
        },
    )
    .unwrap();
    out
}

#[test]
fn render_gate_catches_a_deny_listed_word_drawn_into_a_frame() {
    need_ffmpeg!();
    if !have("tesseract") {
        eprintln!("skipped: tesseract is not installed");
        return;
    }
    let d = Dir::new("gate");
    let out = titled_delivery(&d, "NIGHTINGALE");
    fs::write(d.p("deny.txt"), "nightingale\n\n").unwrap();
    let before = listing(&out);
    let review = d.p("review");
    let run = gate_bin()
        .arg(out.join("explainer.mp4"))
        .args(["--plan"])
        .arg(out.join("plan.json"))
        .args(["--out"])
        .arg(&review)
        .args(["--deny"])
        .arg(d.p("deny.txt"))
        .args(["--text"])
        .arg(out.join("captions.vtt"))
        .args(["--profile", "master", "--require-ocr"])
        .output()
        .unwrap();
    assert!(
        !run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stdout)
    );
    let rep: Value =
        serde_json::from_str(&fs::read_to_string(review.join("render-gate.json")).unwrap())
            .unwrap();
    assert_eq!(rep["checks"]["deny"]["verdict"], "FAIL");
    assert_eq!(rep["checks"]["deny"]["hits"][0]["term"], "nightingale");
    assert_eq!(rep["checks"]["deny"]["hits"][0]["source"], "frame");
    assert_eq!(rep["checks"]["streams"]["verdict"], "PASS");
    assert_eq!(rep["checks"]["size"]["verdict"], "PASS");
    assert_eq!(
        listing(&out),
        before,
        "nothing is written into the delivery directory"
    );
    assert!(review.join("contact-sheet.png").is_file() && review.join("frames.json").is_file());
}

#[test]
fn render_gate_passes_a_clean_video_flags_failure_words_and_refuses_a_review_dir_in_the_delivery() {
    need_ffmpeg!();
    if !have("tesseract") {
        eprintln!("skipped: tesseract is not installed");
        return;
    }
    let d = Dir::new("gate2");
    let out = titled_delivery(&d, "Error 503 Service Unavailable");
    fs::write(d.p("deny.txt"), "zebra\n").unwrap();
    let args = |review: &Path| {
        let mut c = gate_bin();
        c.arg(out.join("explainer.mp4"))
            .arg("--plan")
            .arg(out.join("plan.json"))
            .arg("--out")
            .arg(review);
        c.arg("--deny")
            .arg(d.p("deny.txt"))
            .args(["--profile", "master"]);
        c
    };
    let refused = args(&out.join("review")).output().unwrap();
    assert!(
        !refused.status.success()
            && String::from_utf8_lossy(&refused.stderr).contains("outside the delivery directory")
    );
    assert!(!out.join("review").exists());
    let run = args(&d.p("review")).output().unwrap();
    assert!(!run.status.success());
    let rep: Value =
        serde_json::from_str(&fs::read_to_string(d.p("review/render-gate.json")).unwrap()).unwrap();
    assert_eq!(rep["checks"]["failing"]["verdict"], "FAIL");
    assert_eq!(rep["checks"]["deny"]["verdict"], "PASS");
    let allowed = args(&d.p("review2"))
        .args(["--allow-text", "service unavailable"])
        .output()
        .unwrap();
    assert!(
        allowed.status.success(),
        "{}",
        String::from_utf8_lossy(&allowed.stdout)
    );
}

#[test]
fn a_missing_tesseract_is_not_run_or_a_failure_never_a_silent_pass() {
    need_ffmpeg!();
    let d = Dir::new("noocr");
    let out = titled_delivery(&d, "Plain title");
    // A PATH holding only ffmpeg and ffprobe.
    let bin = d.p("bin");
    fs::create_dir(&bin).unwrap();
    for tool in ["ffmpeg", "ffprobe"] {
        let found = std::env::split_paths(&std::env::var_os("PATH").unwrap())
            .map(|p| p.join(tool))
            .find(|p| p.is_file())
            .unwrap();
        std::os::unix::fs::symlink(found, bin.join(tool)).unwrap();
    }
    let run = |review: &str, extra: &[&str]| {
        let mut c = gate_bin();
        c.env("PATH", &bin)
            .arg(out.join("explainer.mp4"))
            .arg("--plan")
            .arg(out.join("plan.json"))
            .arg("--out")
            .arg(d.p(review));
        c.args(["--profile", "master"]).args(extra);
        let o = c.output().unwrap();
        let rep: Value = serde_json::from_str(
            &fs::read_to_string(d.p(review).join("render-gate.json")).unwrap(),
        )
        .unwrap();
        (o.status.success(), rep)
    };
    let (ok, rep) = run("r1", &[]);
    assert!(ok);
    assert_eq!(rep["checks"]["failing"]["verdict"], "NOT_RUN");
    let (ok, rep) = run("r2", &["--require-ocr"]);
    assert!(!ok);
    assert_eq!(rep["checks"]["failing"]["verdict"], "FAIL");
}

#[test]
fn the_cli_resolves_every_relative_path_against_the_root_not_the_working_directory() {
    need_ffmpeg!();
    let d = Dir::new("cli-root");
    let mut p = v1(&d);
    let mut total = 0.0;
    for s in p["scenes"].as_array_mut().unwrap() {
        s.as_object_mut().unwrap().remove("audio");
        total += s["duration"].as_f64().unwrap();
    }
    write_plan(&d, &p);
    ff(&[
        "-f",
        "lavfi",
        "-i",
        &format!("sine=frequency=330:duration={total}"),
        "-ar",
        "48000",
        "-ac",
        "2",
        d.p("mix.wav").to_str().unwrap(),
    ]);
    // Run from somewhere else: `plan.json`, `mix.wav` and `out` all mean "under --root".
    let o = Command::new(env!("CARGO_BIN_EXE_explainer-compose"))
        .current_dir(std::env::temp_dir())
        .env_remove("BLENDER_SHARE")
        .args(["compose", "plan.json", "--root"])
        .arg(&d.0)
        .args(["--mix", "mix.wav", "--output", "out", "--preview"])
        .args(["--profile", "master"])
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    assert!(d.p("out/plan.json").is_file());
    assert!(!std::env::temp_dir().join("out").join("plan.json").exists());
}

#[test]
fn a_repository_outside_the_root_is_named_not_located_in_the_delivered_plan() {
    need_ffmpeg!();
    let d = Dir::new("ext-repo");
    let outside = Dir::new("ext-repo-src");
    fs::write(outside.p("source.py"), "x = 1\n").unwrap();
    let mut p = v1(&d);
    p["repo_root"] = json!(outside.0.to_str().unwrap());
    let path = write_plan(&d, &p);
    let o = Options {
        preview: true,
        profile: Some("master".into()),
        ..Options::default()
    };
    compose::compose(&path, &d.p("out"), &o).unwrap();
    let delivered = fs::read_to_string(d.p("out/plan.json")).unwrap();
    let v: Value = serde_json::from_str(&delivered).unwrap();
    assert!(
        v["repo_root"].as_str().unwrap().starts_with("external:"),
        "{}",
        v["repo_root"]
    );
    assert!(!delivered.contains(std::env::temp_dir().to_str().unwrap()));
}
