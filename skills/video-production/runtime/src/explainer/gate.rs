//! `render-gate`: the post-render gate over a delivered explainer.
//!
//! Writes scene-indexed review frames and a contact sheet for a *separate* reviewing session,
//! reads the video's text with `tesseract` at one frame per second and checks it for failure
//! words and for deny-listed terms, and measures the size budget and the streams.
//!
//! Deny-list terms are sensitive: the report names a matched term and where it was found, so
//! the review directory is refused if it lies inside the delivery directory, and nothing is
//! ever written into the delivery directory. Verdicts are `PASS`, `FAIL` or `NOT_RUN`; a
//! missing `tesseract` is `NOT_RUN`, or `FAIL` under `--require-ocr`, never a silent pass.
use super::compose::{ffprobe, has_stream, probe_duration};
use super::encode::{MB, Profile, per_minute};
use super::plan::Res;
use crate::acceptance;
use serde_json::{Value, json};
use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const HELP: &str =
    "render-gate VIDEO --plan DELIVERY/plan.json --out REVIEW_DIR [--delivery DIR] [--chapters chapters.json]
    [--deny FILE]... [--text FILE]... [--allow-text WORD]... [--require-ocr]
    [--profile NAME | --budget-mb-per-min N [--max-file-mb N]]

REVIEW_DIR must be outside the delivery directory, which is the plan's directory unless
--delivery names it; it is created readable by you only. Exits non-zero on any FAIL.";

/// Parsed command line.
#[derive(Clone, Debug, Default)]
pub struct Options {
    /// The video.
    pub video: PathBuf,
    /// Delivery `plan.json`.
    pub plan: PathBuf,
    /// Review directory.
    pub out: PathBuf,
    /// The delivery directory, when it is not the plan's directory.
    pub delivery: Option<PathBuf>,
    /// Optional `chapters.json`.
    pub chapters: Option<PathBuf>,
    /// Deny-list files, one term per line.
    pub deny: Vec<PathBuf>,
    /// Text files (captions, transcript) to scan for deny terms.
    pub text: Vec<PathBuf>,
    /// Phrases that suppress a failure-word hit on their line.
    pub allow: Vec<String>,
    /// A missing `tesseract` is a FAIL.
    pub require_ocr: bool,
    /// Encode profile name.
    pub profile: Option<String>,
    /// Budget in MB per minute (profile `custom`).
    pub budget: Option<f64>,
    /// Per-file budget in MB.
    pub max_file: Option<f64>,
}

// ---- failure words --------------------------------------------------------------------

fn is_status(n: &str) -> bool {
    n.len() == 3
        && n.parse::<u32>()
            .is_ok_and(|n| matches!(n, 400..=418 | 421..=429 | 431 | 451 | 500..=511))
}

fn tokens(l: &str) -> Vec<(usize, usize)> {
    let mut v = Vec::new();
    let mut start = None;
    for (i, c) in l.char_indices() {
        match (c.is_ascii_alphanumeric(), start) {
            (true, None) => start = Some(i),
            (false, Some(s)) => {
                v.push((s, i));
                start = None;
            }
            _ => {}
        }
    }
    if let Some(s) = start {
        v.push((s, l.len()));
    }
    v
}

fn contains_word(l: &str, phrase: &str) -> bool {
    l.match_indices(phrase).any(|(i, _)| {
        let before = l[..i]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_ascii_alphanumeric());
        let after = l[i + phrase.len()..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_ascii_alphanumeric());
        before && after
    })
}

/// The reason a line of on-screen text reads as a failing product, if it does. Ported in
/// spirit from `asset-gate.mjs`: a status code counts only when it arrives *as* a status.
///
/// ```
/// use video_production_runtime::explainer::gate::failing_reason;
/// assert!(failing_reason("Error: 503 Service Unavailable").is_some());
/// assert!(failing_reason("Loading the dashboard...").is_some());
/// assert!(failing_reason("line 483 of the file").is_none());
/// ```
pub fn failing_reason(line: &str) -> Option<&'static str> {
    let l = line.to_lowercase();
    let toks = tokens(&l);
    for (i, &(s, e)) in toks.iter().enumerate() {
        let word = &l[s..e];
        if ["http", "status", "code", "error", "err"].contains(&word)
            && let Some(&(ns, ne)) = toks.get(i + 1)
            && l[e..ns].chars().count() <= 12
            && is_status(&l[ns..ne])
        {
            return Some("status code");
        }
        if is_status(word) {
            let rest = l[e..].trim_start_matches(|c: char| !c.is_ascii_alphanumeric());
            let skipped = l[e..].chars().count() - rest.chars().count();
            if skipped <= 4 {
                for p in [
                    "not found",
                    "forbidden",
                    "unauthorized",
                    "unauthorised",
                    "bad request",
                    "internal server error",
                    "bad gateway",
                    "service unavailable",
                    "gateway timeout",
                    "too many requests",
                    "conflict",
                    "gone",
                    "payload too large",
                    "unprocessable",
                ] {
                    if rest.starts_with(p) {
                        return Some("status code");
                    }
                }
            }
        }
    }
    for (p, why) in [
        ("fetch failed", "failed fetch"),
        ("request failed", "failed request"),
        ("unreachable", "unreachable"),
        ("not responding", "not responding"),
        ("connection refused", "connection refused"),
        ("timed out", "timed out"),
        ("please wait", "loading placeholder"),
        ("something went wrong", "error page"),
        ("an error occurred", "error page"),
        ("internal server error", "error page"),
    ] {
        if contains_word(&l, p) {
            return Some(why);
        }
    }
    for verb in ["load", "fetch", "connect"] {
        if contains_word(&l, &format!("failed to {verb}")) {
            return Some("failed fetch");
        }
    }
    if let Some(i) = l.find("loading") {
        let rest: String = l[i + 7..].chars().take(30).collect();
        if let Some(dots) = rest.find("...").or_else(|| rest.find('…'))
            && rest[..dots]
                .chars()
                .all(|c| c.is_alphanumeric() || c.is_whitespace())
            && dots <= 24
        {
            return Some("loading placeholder");
        }
    }
    for what in ["data", "results", "items", "records"] {
        for tail in ["found", "yet", "to show"] {
            if contains_word(&l, &format!("no {what} {tail}")) {
                return Some("empty state");
            }
        }
    }
    None
}

// ---- helpers --------------------------------------------------------------------------

fn run_ffmpeg(args: &[OsString]) -> Res<()> {
    let out = Command::new("ffmpeg")
        .args(["-nostdin", "-hide_banner", "-loglevel", "error", "-y"])
        .args(args)
        .output()
        .map_err(|e| format!("cannot run ffmpeg: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "ffmpeg failed: {}",
            String::from_utf8_lossy(&out.stderr)
                .lines()
                .last()
                .unwrap_or("")
        ));
    }
    Ok(())
}

fn tesseract_present() -> bool {
    Command::new("tesseract")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

fn ocr(png: &Path) -> Res<String> {
    let out = Command::new("tesseract")
        .arg(png)
        .args(["stdout", "--psm", "11"])
        .output()
        .map_err(|e| format!("cannot run tesseract: {e}"))?;
    if !out.status.success() {
        return Err(format!("tesseract failed on {}", png.display()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Canonicalise a path that may not exist yet (its nearest existing ancestor is resolved).
fn resolve_new(p: &Path) -> Res<PathBuf> {
    let abs = if p.is_absolute() {
        p.to_path_buf()
    } else {
        std::env::current_dir().map_err(|e| e.to_string())?.join(p)
    };
    let mut tail = Vec::new();
    let mut cur = abs.as_path();
    loop {
        if let Ok(c) = fs::canonicalize(cur) {
            return Ok(tail
                .iter()
                .rev()
                .fold(c, |acc, part: &&std::ffi::OsStr| acc.join(part)));
        }
        match (cur.file_name(), cur.parent()) {
            (Some(n), Some(par)) => {
                tail.push(n);
                cur = par;
            }
            _ => return Err(format!("cannot resolve {}", p.display())),
        }
    }
}

fn safe_name(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect()
}

/// A review frame to extract.
#[derive(Clone, Debug, PartialEq)]
pub struct FramePick {
    /// Scene (or beat) label used in the file name.
    pub label: String,
    /// Scene id.
    pub scene: String,
    /// Time in the video.
    pub t: f64,
    /// Why this frame was chosen.
    pub reason: &'static str,
}

/// Choose review frames from a delivery plan and the video's duration: for each scene and
/// journey beat one frame 1.3 s in and one at the midpoint, plus t = 1.5 s and the last second.
pub fn pick_frames(plan: &Value, duration: f64) -> Vec<FramePick> {
    let mut picks: Vec<FramePick> = Vec::new();
    let clamp = |t: f64| t.clamp(0.0, (duration - 0.05).max(0.0));
    let mut add = |label: String, scene: &str, t: f64, reason: &'static str| {
        let t = (clamp(t) * 100.0).round() / 100.0;
        let name = format!("{}-{t:.2}", safe_name(&label));
        if !picks
            .iter()
            .any(|p| format!("{}-{:.2}", safe_name(&p.label), p.t) == name)
        {
            picks.push(FramePick {
                label,
                scene: scene.to_owned(),
                t,
                reason,
            });
        }
    };
    let mut start = 0.0;
    for s in plan["scenes"].as_array().into_iter().flatten() {
        let id = s["id"].as_str().unwrap_or("scene");
        let d = s["duration"].as_f64().unwrap_or(0.0);
        add(
            id.to_owned(),
            id,
            start + 1.3_f64.min(d * 0.5),
            "scene start + 1.3 s",
        );
        add(id.to_owned(), id, start + d / 2.0, "scene midpoint");
        let mut bs = start;
        for b in s["beats"].as_array().into_iter().flatten() {
            let bd = b["duration"].as_f64().unwrap_or(0.0);
            let label = format!("{id}-{}", b["mark"].as_str().unwrap_or("beat"));
            add(
                label.clone(),
                id,
                bs + 1.3_f64.min(bd * 0.5),
                "beat start + 1.3 s",
            );
            add(label, id, bs + bd / 2.0, "beat midpoint");
            bs += bd;
        }
        start += d;
    }
    add("programme".into(), "programme", 1.5, "t = 1.5 s");
    add(
        "programme".into(),
        "programme",
        duration - 1.0,
        "last second",
    );
    picks
}

// ---- the gate -------------------------------------------------------------------------

/// Refuse a review directory inside the delivery: the report may name deny-listed terms.
///
/// The delivery is `delivery` when given, and it must hold the video. Otherwise it is the
/// plan's directory, and the plan must sit beside the video or in a directory above it, so a
/// video in a subfolder cannot make its parent look like it is outside the delivery.
fn check_review_dir(out: &Path, video: &Path, plan: &Path, delivery: Option<&Path>) -> Res<()> {
    let video_dir = video.parent().ok_or("the video has no directory")?;
    let plan_dir = plan.parent().ok_or("the plan has no directory")?;
    let delivery = match delivery {
        Some(d) => {
            let d = fs::canonicalize(d).map_err(|e| format!("{}: {e}", d.display()))?;
            if !video_dir.starts_with(&d) {
                return Err(format!(
                    "the video is not inside the delivery directory {}",
                    d.display()
                ));
            }
            d
        }
        None => {
            if !video_dir.starts_with(plan_dir) {
                return Err(format!(
                    "--plan must be in the video's directory or one above it (or pass --delivery DIR): \
                     the delivery directory cannot be told from {} and {}",
                    plan_dir.display(),
                    video_dir.display()
                ));
            }
            plan_dir.to_owned()
        }
    };
    for d in [delivery.as_path(), plan_dir, video_dir] {
        if out.starts_with(d) {
            return Err(format!(
                "the review directory must be outside the delivery directory ({}): the report may name deny-listed terms",
                d.display()
            ));
        }
    }
    Ok(())
}

/// Create a directory only this user can read; an existing one is tightened to the same.
fn private_dir(dir: &Path) -> Res<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    fs::set_permissions(dir, fs::Permissions::from_mode(0o700))
        .map_err(|e| format!("{}: {e}", dir.display()))
}

/// Run the gate; returns `Ok(true)` when there is no FAIL.
pub fn gate(o: &Options) -> Res<bool> {
    let video = fs::canonicalize(&o.video).map_err(|e| format!("{}: {e}", o.video.display()))?;
    let plan_path = fs::canonicalize(&o.plan).map_err(|e| format!("{}: {e}", o.plan.display()))?;
    let out = resolve_new(&o.out)?;
    check_review_dir(&out, &video, &plan_path, o.delivery.as_deref())?;
    let plan: Value =
        serde_json::from_str(&fs::read_to_string(&plan_path).map_err(|e| e.to_string())?)
            .map_err(|e| format!("plan: {e}"))?;
    let total: f64 = plan["scenes"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|s| s["duration"].as_f64().unwrap_or(0.0))
        .sum();
    let info = ffprobe(&video)?;
    let duration = probe_duration(&info);
    let mut deny: Vec<String> = Vec::new();
    for f in &o.deny {
        let t = fs::read_to_string(f).map_err(|e| format!("{}: {e}", f.display()))?;
        deny.extend(
            t.lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .map(str::to_lowercase),
        );
    }
    let mut texts = Vec::new();
    for f in &o.text {
        texts.push((
            f.file_name()
                .map_or("text".into(), |n| n.to_string_lossy().into_owned()),
            fs::read_to_string(f).map_err(|e| format!("{}: {e}", f.display()))?,
        ));
    }
    // The review directory holds frames of the video and a report that may name deny-listed
    // terms: readable by this user only.
    private_dir(&out)?;
    private_dir(&out.join("frames"))?;

    // Review frames and the contact sheet.
    let mut picks = pick_frames(&plan, duration);
    if let Some(c) = &o.chapters {
        let v: Value = serde_json::from_str(&fs::read_to_string(c).map_err(|e| e.to_string())?)
            .map_err(|e| format!("chapters: {e}"))?;
        for ch in v["chapters"].as_array().into_iter().flatten() {
            let (t, id) = (
                ch["t"].as_f64().unwrap_or(0.0),
                ch["id"].as_str().unwrap_or("chapter"),
            );
            if !picks.iter().any(|p| (p.t - (t + 1.3)).abs() < 0.05) {
                picks.push(FramePick {
                    label: format!("chapter-{id}"),
                    scene: id.to_owned(),
                    t: (t + 1.3).min((duration - 0.05).max(0.0)),
                    reason: "chapter start + 1.3 s",
                });
            }
        }
    }
    // In programme order, so the contact sheet reads left to right, top to bottom.
    picks.sort_by(|a, b| a.t.total_cmp(&b.t));
    let mut index = Vec::new();
    let mut files = Vec::new();
    for p in &picks {
        let name = format!("frames/{}-{:.2}.png", safe_name(&p.label), p.t);
        let mut a: Vec<OsString> = vec![
            "-ss".into(),
            format!("{:.3}", p.t).into(),
            "-protocol_whitelist".into(),
            "file".into(),
            "-i".into(),
            video.clone().into(),
        ];
        a.extend(["-frames:v".into(), "1".into(), out.join(&name).into()]);
        run_ffmpeg(&a)?;
        index.push(
            json!({"file": name, "t": p.t, "scene": p.scene, "label": p.label, "reason": p.reason}),
        );
        files.push(out.join(name));
    }
    let rows = files.len().div_ceil(3).max(1);
    let mut a: Vec<OsString> = Vec::new();
    let mut graph = String::new();
    for (i, f) in files.iter().enumerate() {
        a.extend(["-i".into(), f.clone().into()]);
        graph += &format!("[{i}:v]scale=800:-2,setsar=1[a{i}];");
    }
    for i in 0..files.len() {
        graph += &format!("[a{i}]");
    }
    graph += &format!(
        "concat=n={}:v=1:a=0[c];[c]tile=3x{rows}:padding=6:margin=6:color=0x101827",
        files.len()
    );
    a.extend([
        "-filter_complex".into(),
        graph.into(),
        "-frames:v".into(),
        "1".into(),
        out.join("contact-sheet.png").into(),
    ]);
    run_ffmpeg(&a)?;
    fs::write(
        out.join("frames.json"),
        serde_json::to_string_pretty(
            &json!({"contact_sheet": "contact-sheet.png", "columns": 3, "frames": index}),
        )
        .map_err(|e| e.to_string())?
            + "\n",
    )
    .map_err(|e| e.to_string())?;

    // OCR at 1 fps.
    let have_ocr = tesseract_present();
    let mut ocr_text: Vec<(usize, String)> = Vec::new();
    if have_ocr {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let scratch =
            std::env::temp_dir().join(format!("render-gate-{}-{nonce}", std::process::id()));
        {
            // Exclusive and private: a directory someone else made first is refused.
            use std::os::unix::fs::DirBuilderExt;
            fs::DirBuilder::new()
                .mode(0o700)
                .create(&scratch)
                .map_err(|e| format!("{}: {e}", scratch.display()))?;
        }
        let r = (|| -> Res<Vec<(usize, String)>> {
            let mut a: Vec<OsString> = vec![
                "-protocol_whitelist".into(),
                "file".into(),
                "-i".into(),
                video.clone().into(),
            ];
            a.extend([
                "-vf".into(),
                "fps=1".into(),
                "-start_number".into(),
                "0".into(),
                scratch.join("f%05d.png").into(),
            ]);
            run_ffmpeg(&a)?;
            let mut frames: Vec<PathBuf> = fs::read_dir(&scratch)
                .map_err(|e| e.to_string())?
                .filter_map(|e| e.ok().map(|e| e.path()))
                .collect();
            frames.sort();
            let chunk = frames.len().div_ceil(4).max(1);
            let results: Vec<Res<Vec<(usize, String)>>> = std::thread::scope(|s| {
                let hs: Vec<_> = frames
                    .chunks(chunk)
                    .enumerate()
                    .map(|(ci, c)| {
                        s.spawn(move || {
                            c.iter()
                                .enumerate()
                                .map(|(i, f)| ocr(f).map(|t| (ci * chunk + i, t)))
                                .collect::<Res<Vec<_>>>()
                        })
                    })
                    .collect();
                hs.into_iter()
                    .map(|h| {
                        h.join()
                            .unwrap_or_else(|_| Err("ocr worker panicked".into()))
                    })
                    .collect()
            });
            let mut all = Vec::new();
            for r in results {
                all.extend(r?);
            }
            Ok(all)
        })();
        let _ = fs::remove_dir_all(&scratch);
        ocr_text = r?;
    }

    // Checks.
    let ocr_missing = |extra: &str| json!({"verdict": if o.require_ocr { "FAIL" } else { "NOT_RUN" }, "reason": format!("tesseract is not installed{extra}")});
    let failing = if !have_ocr {
        ocr_missing("")
    } else {
        let mut hits = Vec::new();
        for (t, text) in &ocr_text {
            for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
                let low = line.to_lowercase();
                if o.allow.iter().any(|a| low.contains(&a.to_lowercase())) {
                    continue;
                }
                if let Some(why) = failing_reason(line) {
                    hits.push(json!({"t": t, "reason": why, "text": line.chars().take(80).collect::<String>()}));
                }
            }
        }
        json!({"verdict": if hits.is_empty() { "PASS" } else { "FAIL" }, "frames_read": ocr_text.len(), "hits": hits})
    };
    let deny_check = {
        let mut hits = Vec::new();
        for (t, text) in &ocr_text {
            let flat = text.to_lowercase().replace('\n', " ");
            for d in deny.iter().filter(|d| flat.contains(d.as_str())) {
                hits.push(json!({"term": d, "source": "frame", "t": t}));
            }
        }
        for (name, text) in &texts {
            let flat = text.to_lowercase().replace('\n', " ");
            for d in deny.iter().filter(|d| flat.contains(d.as_str())) {
                hits.push(json!({"term": d, "source": name}));
            }
        }
        let verdict = if !hits.is_empty() {
            "FAIL"
        } else if deny.is_empty() {
            "NOT_RUN"
        } else if !have_ocr {
            if o.require_ocr { "FAIL" } else { "NOT_RUN" }
        } else {
            "PASS"
        };
        json!({"verdict": verdict, "terms": deny.len(), "text_files": texts.len(), "frames_scanned": ocr_text.len(),
               "reason": if deny.is_empty() { json!("no --deny file given") } else if !have_ocr { json!("tesseract is not installed; text files were still scanned") } else { Value::Null },
               "hits": hits})
    };
    let bytes = fs::metadata(&video).map_err(|e| e.to_string())?.len();
    let mpm = per_minute(bytes, duration);
    let profile_name = o
        .profile
        .clone()
        .or_else(|| o.budget.map(|_| "custom".into()))
        .or_else(|| plan["encode"]["profile"].as_str().map(str::to_owned));
    let size = match profile_name
        .as_deref()
        .map(|n| Profile::named(n, o.budget, o.max_file))
    {
        None => {
            json!({"verdict": "NOT_RUN", "reason": "no profile or budget given", "bytes": bytes, "mb_per_min": mpm})
        }
        Some(Err(e)) => {
            json!({"verdict": "NOT_RUN", "reason": e, "bytes": bytes, "mb_per_min": mpm})
        }
        Some(Ok(p)) => {
            json!({"verdict": if p.within(bytes, duration) { "PASS" } else { "FAIL" }, "profile": p.name,
            "budget_mb_per_min": p.mb_per_min, "max_file_mb": p.max_file_mb, "bytes": bytes, "mb": bytes as f64 / MB, "mb_per_min": mpm})
        }
    };
    let missing: Vec<&str> = ["video", "audio", "subtitle"]
        .into_iter()
        .filter(|k| !has_stream(&info, k))
        .collect();
    let streams = json!({"verdict": if missing.is_empty() && (duration - total).abs() <= 0.5 { "PASS" } else { "FAIL" },
        "missing": missing, "duration": duration, "planned_duration": total});
    let checks = json!({"failing": failing, "deny": deny_check, "size": size, "streams": streams});
    let failed = checks
        .as_object()
        .is_some_and(|c| c.values().any(|v| v["verdict"] == "FAIL"));
    let mut report = json!({"schema": "render-gate/1", "video": video.file_name().map(|n| n.to_string_lossy().into_owned()),
        "verdict": if failed { "FAIL" } else { "PASS" }, "frames": picks.len(), "checks": checks});
    acceptance::stamp(&mut report);
    {
        use std::{io::Write, os::unix::fs::OpenOptionsExt};
        let path = out.join("render-gate.json");
        let _ = fs::remove_file(&path);
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
            .and_then(|mut f| {
                f.write_all(
                    (serde_json::to_string_pretty(&report).unwrap_or_default() + "\n").as_bytes(),
                )
            })
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    for (k, v) in report["checks"].as_object().into_iter().flatten() {
        println!("{k}: {}", v["verdict"].as_str().unwrap_or("?"));
    }
    println!(
        "review frames: {}/contact-sheet.png ({} frames)",
        out.display(),
        picks.len()
    );
    Ok(!failed)
}

/// Resolves a command-line path against the invoking directory, so a relative argument
/// still names the same file after the tool changes into its build directory.
fn cli_path(value: String) -> Result<PathBuf, String> {
    std::path::absolute(PathBuf::from(&value)).map_err(|e| format!("{value}: {e}"))
}
/// Entry point of the `render-gate` binary.
pub fn run(args: Vec<OsString>) -> Result<bool, String> {
    let mut it = args.into_iter().map(|a| {
        a.into_string()
            .map_err(|_| "arguments must be UTF-8".to_owned())
    });
    let mut o = Options::default();
    let (mut video, mut plan, mut out) = (None, None, None);
    while let Some(a) = it.next().transpose()? {
        let mut val = |f: &str| {
            it.next()
                .transpose()
                .and_then(|v| v.ok_or(format!("{f} needs a value")))
        };
        match a.as_str() {
            "--help" | "-h" => {
                println!("{HELP}");
                return Ok(true);
            }
            "--plan" => plan = Some(cli_path(val("--plan")?)?),
            "--out" => out = Some(PathBuf::from(val("--out")?)),
            "--delivery" => o.delivery = Some(cli_path(val("--delivery")?)?),
            "--chapters" => o.chapters = Some(cli_path(val("--chapters")?)?),
            "--deny" => o.deny.push(cli_path(val("--deny")?)?),
            "--text" => o.text.push(cli_path(val("--text")?)?),
            "--allow-text" => o.allow.push(val("--allow-text")?),
            "--require-ocr" => o.require_ocr = true,
            "--profile" => o.profile = Some(val("--profile")?),
            "--budget-mb-per-min" => {
                o.budget = Some(
                    val("--budget-mb-per-min")?
                        .parse()
                        .map_err(|_| "--budget-mb-per-min needs a number")?,
                )
            }
            "--max-file-mb" => {
                o.max_file = Some(
                    val("--max-file-mb")?
                        .parse()
                        .map_err(|_| "--max-file-mb needs a number")?,
                )
            }
            s if s.starts_with("--") => return Err(format!("unknown option {s}")),
            _ if video.is_none() => video = Some(PathBuf::from(a)),
            _ => return Err(format!("unexpected argument {a}")),
        }
    }
    o.video = video.ok_or("a VIDEO file is required")?;
    o.plan = plan.ok_or("--plan is required")?;
    o.out = out.ok_or("--out is required")?;
    if o.budget.is_some() && o.profile.as_deref().is_some_and(|p| p != "custom") {
        return Err("--budget-mb-per-min goes with --profile custom".into());
    }
    if o.budget.is_some() {
        o.profile = Some("custom".into());
    }
    gate(&o)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failing_words_follow_the_asset_gate_list() {
        for bad in [
            "HTTP 404",
            "Status: 500",
            "404 Not Found",
            "Fetch failed",
            "Failed to load data",
            "Please wait",
            "Loading...",
            "No results found",
            "Connection refused",
            "An error occurred",
        ] {
            assert!(failing_reason(bad).is_some(), "{bad}");
        }
        for ok in [
            "Line 483 of main.rs",
            "The login page",
            "error handling in Rust",
            "Loading strategy overview",
        ] {
            assert!(failing_reason(ok).is_none(), "{ok}");
        }
    }

    #[test]
    fn frames_cover_scenes_beats_and_the_programme() {
        let plan = json!({"scenes": [
            {"id": "intro", "duration": 4.0},
            {"id": "tour", "duration": 6.0, "beats": [{"mark": "a/b", "duration": 2.0}, {"mark": "c", "duration": 4.0}]}]});
        let picks = pick_frames(&plan, 10.0);
        assert!(
            picks
                .iter()
                .any(|p| p.label == "intro" && (p.t - 1.3).abs() < 1e-9)
        );
        assert!(
            picks
                .iter()
                .any(|p| p.label == "tour-c" && (p.t - 8.0).abs() < 1e-9)
        );
        assert!(
            picks
                .iter()
                .any(|p| p.label == "programme" && (p.t - 9.0).abs() < 1e-9)
        );
        assert!(picks.iter().all(|p| p.t >= 0.0 && p.t < 10.0));
    }

    #[test]
    fn review_dir_inside_the_delivery_is_refused() {
        let dir = std::env::temp_dir().join(format!("rg-refuse-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("plan.json"), "{}").unwrap();
        fs::write(dir.join("v.mp4"), "x").unwrap();
        let o = Options {
            video: dir.join("v.mp4"),
            plan: dir.join("plan.json"),
            out: dir.join("review/deeper"),
            ..Options::default()
        };
        let err = gate(&o).unwrap_err();
        assert!(err.contains("outside the delivery directory"), "{err}");
        assert!(!dir.join("review").exists());

        // A video in a subfolder, with the plan elsewhere, must not make the delivery's own
        // folder look like it is outside the delivery.
        let other = std::env::temp_dir().join(format!("rg-plan-{}", std::process::id()));
        fs::create_dir_all(dir.join("sub")).unwrap();
        fs::create_dir_all(&other).unwrap();
        fs::write(dir.join("sub/v.mp4"), "x").unwrap();
        fs::write(other.join("plan.json"), "{}").unwrap();
        let mut o = Options {
            video: dir.join("sub/v.mp4"),
            plan: other.join("plan.json"),
            out: dir.join("review"),
            ..Options::default()
        };
        let err = gate(&o).unwrap_err();
        assert!(err.contains("--delivery"), "{err}");
        o.delivery = Some(dir.clone());
        let err = gate(&o).unwrap_err();
        assert!(err.contains("outside the delivery directory"), "{err}");
        assert!(!dir.join("review").exists());
        let _ = fs::remove_dir_all(&dir);
        let _ = fs::remove_dir_all(&other);
    }
}
