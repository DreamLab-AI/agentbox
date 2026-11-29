//! `explainer-compose`: validate and render an explainer plan.
//!
//! A port of the Python compositor (`video_project.py`) extended with journey scenes, one
//! programme audio file, encode profiles with a measured size budget, chapters, a poster
//! and a receipt that records the source commit. Text reaches ffmpeg only through
//! `drawtext textfile=` with generated relative file names, so no plan text enters a
//! filter string.
//!
//! ```text
//! explainer-compose validate PLAN [--preview] [--mix F] [--timing F] [--root DIR] [--freeze-cap S]
//! explainer-compose compose PLAN --output DIR [--preview] [--mix mix.wav] [--timing timing.json]
//!     [--captions-vtt F --captions-srt F] [--profile NAME] [--budget-mb-per-min N]
//!     [--max-file-mb N] [--root DIR] [--freeze-cap S]
//! ```
use super::camera::{
    BAR, CARD_DELAY, CardSpec, EASE_SECONDS, FrameBounds, Geometry, LINE_HEIGHT, Rect, card_spec,
    place_card,
};
use super::encode::Profile;
use super::plan::{
    Events, Kind, Plan, Res, Scene, Timing, caption_groups, caption_minimum, cue_minimum,
    overlay_lines, overlay_size, safe_margin, safe_margin_y,
};
use crate::{acceptance, media::SAFE_INPUT, paths::Root};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

/// Default longest freeze of a capture's last frame, in seconds.
pub const FREEZE_CAP: f64 = 1.5;
const PANEL: &str = "0x101827";

// ---- subprocess helpers ---------------------------------------------------------------

fn tail(s: &str) -> String {
    let t: Vec<&str> = s.lines().rev().take(12).collect();
    t.into_iter().rev().collect::<Vec<_>>().join("\n")
}

fn ffmpeg(args: &[OsString], cwd: &Path) -> Res<String> {
    let out = Command::new("ffmpeg")
        .args(["-nostdin", "-hide_banner", "-y"])
        .args(args)
        .current_dir(cwd)
        .output()
        .map_err(|e| format!("cannot run ffmpeg: {e}"))?;
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    if !out.status.success() {
        return Err(format!("ffmpeg failed:\n{}", tail(&err)));
    }
    Ok(err)
}

fn os(items: &[&str]) -> Vec<OsString> {
    items.iter().map(OsString::from).collect()
}

fn input(path: &Path) -> Vec<OsString> {
    let mut v = os(&SAFE_INPUT);
    v.push("-i".into());
    v.push(path.into());
    v
}

/// ffprobe JSON (`format` and `streams`) for a local file.
pub fn ffprobe(path: &Path) -> Res<Value> {
    let out = Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-protocol_whitelist",
            "file",
            "-show_format",
            "-show_streams",
            "-of",
            "json",
            "-i",
        ])
        .arg(path)
        .output()
        .map_err(|e| format!("cannot run ffprobe: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "ffprobe {}: {}",
            path.display(),
            tail(&String::from_utf8_lossy(&out.stderr))
        ));
    }
    serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())
}

/// Container duration in seconds from an [`ffprobe`] result.
pub fn probe_duration(v: &Value) -> f64 {
    v["format"]["duration"]
        .as_str()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.0)
}

/// Whether a probe has a stream of `kind` (`video`, `audio`, `subtitle`).
pub fn has_stream(v: &Value, kind: &str) -> bool {
    v["streams"]
        .as_array()
        .is_some_and(|s| s.iter().any(|s| s["codec_type"] == kind))
}

/// Lower-case hex SHA-256 of a file.
pub fn sha256_file(path: &Path) -> Res<String> {
    use std::io::Read;
    let mut f = fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(format!("{:x}", h.finalize()))
}

// ---- assets ---------------------------------------------------------------------------

/// Resolve a plan path under the production root; it must be an existing file inside it.
pub fn asset_path(root: &Root, value: &str) -> Res<PathBuf> {
    if value.trim().is_empty() {
        return Err("asset path must be a non-empty string".into());
    }
    let p = root.resolve(Path::new(value)).map_err(|e| e.to_string())?;
    let canon = fs::canonicalize(&p).map_err(|_| format!("missing asset: {value}"))?;
    if !canon.is_file() {
        return Err(format!("missing asset: {value}"));
    }
    if !canon.starts_with(root.dir()) {
        return Err(format!(
            "asset {value} resolves outside the production root"
        ));
    }
    Ok(canon)
}

fn rel(root: &Root, p: &Path) -> Res<String> {
    root.rel(p).map_err(|e| e.to_string())
}

// ---- timeline -------------------------------------------------------------------------

/// One rendered span: a whole scene, or one journey beat.
#[derive(Clone, Debug)]
pub struct Seg {
    /// Scene index.
    pub scene: usize,
    /// Beat index within a journey scene.
    pub beat: Option<usize>,
    /// Start on the programme timeline (seconds).
    pub start: f64,
    /// Planned duration (seconds).
    pub dur: f64,
    /// Exact frame count (cumulative rounding, so error never accumulates).
    pub frames: u32,
}

/// Lay the plan's scenes and beats on one frame-exact timeline.
pub fn timeline(plan: &Plan) -> Vec<Seg> {
    let fps = f64::from(plan.fps);
    let mut segs = Vec::new();
    let mut t = 0.0;
    let mut done = 0i64;
    let mut push = |scene: usize, beat: Option<usize>, dur: f64, t: &mut f64| {
        let end = (*t + dur) * fps;
        let upto = end.round_ties_even() as i64;
        let frames = (upto - done).max(1);
        done += frames;
        segs.push(Seg {
            scene,
            beat,
            start: *t,
            dur,
            frames: frames as u32,
        });
        *t += dur;
    };
    for (i, s) in plan.scenes.iter().enumerate() {
        if s.kind == Kind::Journey {
            for (j, b) in s.beats.iter().enumerate() {
                push(i, Some(j), b.duration.unwrap_or(0.0), &mut t);
            }
        } else {
            push(i, None, s.duration.unwrap_or(0.0), &mut t);
        }
    }
    segs
}

// ---- validation -----------------------------------------------------------------------

/// A journey beat resolved against its capture: what to cut, how the camera moves and where
/// the card goes.
#[derive(Clone, Debug)]
pub struct BeatPlan {
    /// Capture time the beat starts at.
    pub src_start: f64,
    /// Seconds of capture used.
    pub src_len: f64,
    /// Seconds the last captured frame is held.
    pub freeze: f64,
    /// Camera framing before the ease (canvas pixels).
    pub from: Rect,
    /// Camera framing after the ease.
    pub to: Rect,
    /// Card text and rectangle (frame pixels) and the time it appears.
    pub card: Option<(CardSpec, Rect, f64)>,
}

/// A validated journey scene.
#[derive(Clone, Debug)]
pub struct JourneyPlan {
    /// Capture file.
    pub capture: PathBuf,
    /// Canvas geometry.
    pub geo: Geometry,
    /// One entry per beat.
    pub beats: Vec<BeatPlan>,
}

/// What validation learned about the files.
#[derive(Clone, Debug)]
pub struct Validated {
    /// Canonical repository root.
    pub repo: PathBuf,
    /// Journey scenes by id.
    pub journeys: HashMap<String, JourneyPlan>,
    /// Whether every segment has its own narration audio.
    pub all_audio: bool,
}

/// Frame height of the title band: 19 per cent, rounded down to even.
pub fn band_height(h: u32) -> u32 {
    (f64::from(h) * 0.19) as u32 / 2 * 2
}

fn caption_block(plan: &Plan, scene: &Scene) -> f64 {
    scene.caption.as_ref().map_or(0.0, |c| {
        let n = overlay_lines(plan.width, plan.height, c, "caption").len() as f64;
        n * f64::from(overlay_size(plan.height, "caption")) * 1.3 + 16.0 + 20.0
    })
}

fn avoid_rects(plan: &Plan, scene: &Scene) -> Vec<Rect> {
    let (w, h) = (f64::from(plan.width), f64::from(plan.height));
    let (mx, my) = (
        f64::from(safe_margin(plan.width)),
        f64::from(safe_margin_y(plan.height)),
    );
    let block = caption_block(plan, scene);
    let mut v = Vec::new();
    if block > 0.0 {
        v.push(Rect {
            x: 0.0,
            y: h - block,
            w,
            h: block,
        });
    }
    if let Some(b) = &plan.badge {
        let size = f64::from(overlay_size(plan.height, "badge"));
        let bh = size * 1.25 + 12.0;
        v.push(Rect {
            x: mx,
            y: h - my - block - bh,
            w: b.chars().count() as f64 * size * 0.62 + 12.0,
            h: bh,
        });
    }
    v
}

/// Check the plan against the filesystem. Durations must already be resolved.
pub fn validate(
    plan: &Plan,
    root: &Root,
    delivery: bool,
    mix_given: bool,
    freeze_cap: f64,
) -> Res<Validated> {
    let repo = fs::canonicalize(root.dir().join(&plan.repo_root))
        .ok()
        .filter(|p| p.is_dir())
        .ok_or("repo_root must exist")?;
    if let Some(f) = &plan.font_file {
        asset_path(root, f)?;
    }
    let mut journeys = HashMap::new();
    let mut all_audio = true;
    for scene in &plan.scenes {
        let id = &scene.id;
        let seconds = scene.duration.unwrap_or(0.0);
        if matches!(scene.kind, Kind::Image | Kind::Video) {
            asset_path(root, scene.asset.as_deref().unwrap_or(""))?;
        }
        for r in &scene.evidence {
            let ok = fs::canonicalize(repo.join(r))
                .ok()
                .filter(|t| t.starts_with(&repo) && t.is_file());
            if ok.is_none() {
                return Err(format!("{id}: invalid source evidence: {r}"));
            }
        }
        let check_audio = |path: &str, seconds: f64, label: &str| -> Res<()> {
            let info = ffprobe(&asset_path(root, path)?)?;
            if !has_stream(&info, "audio") {
                return Err(format!("{label}: narration file has no audio stream"));
            }
            if probe_duration(&info) > seconds + 0.001 {
                return Err(format!(
                    "{label}: narration exceeds scene duration; retime the scene"
                ));
            }
            Ok(())
        };
        if scene.kind == Kind::Journey {
            for b in &scene.beats {
                let label = format!("{id}/{}", b.mark);
                match &b.audio {
                    Some(a) => check_audio(a, b.duration.unwrap_or(0.0), &label)?,
                    None => {
                        all_audio = false;
                        if delivery && !mix_given {
                            return Err(format!(
                                "{label}: delivery requires narration audio (use --mix, or --preview for silent drafts)"
                            ));
                        }
                    }
                }
                let need = caption_minimum(&b.narration);
                if b.duration.unwrap_or(0.0) + 1e-8 < need {
                    return Err(format!(
                        "{label}: narration captions need at least {need:.2}s for readability; retime the beat"
                    ));
                }
            }
        } else {
            match &scene.audio {
                Some(a) => check_audio(a, seconds, id)?,
                None => {
                    all_audio = false;
                    if delivery && !mix_given {
                        return Err(format!(
                            "{id}: delivery requires narration audio (use --mix, or --preview for silent drafts)"
                        ));
                    }
                }
            }
            let need = caption_minimum(scene.narration.as_deref().unwrap_or(""));
            if seconds + 1e-8 < need {
                return Err(format!(
                    "{id}: narration captions need at least {need:.2}s for readability; retime the scene"
                ));
            }
        }
        if overlay_lines(plan.width, plan.height, &scene.title, "title").len() > 2 {
            return Err(format!("{id}: title exceeds two lines; shorten the title"));
        }
        if let Some(c) = &scene.caption
            && overlay_lines(plan.width, plan.height, c, "caption").len() > 2
        {
            return Err(format!("{id}: on-screen caption must fit two lines"));
        }
        if raw_role(plan, id) == Some("hero")
            && (scene.kind != Kind::Video || scene.generation.is_none())
        {
            return Err(format!(
                "{id}: generated hero needs video plus model, workflow and prompt_id"
            ));
        }
        if let Some(g) = &scene.generation {
            let o = g.as_object();
            let ok = o.is_some_and(|o| {
                ["model", "workflow", "prompt_id"].iter().all(|k| {
                    o.get(*k)
                        .and_then(Value::as_str)
                        .is_some_and(|s| !s.trim().is_empty())
                })
            });
            if !ok {
                return Err(format!(
                    "{id}: generation needs model, workflow and prompt_id strings"
                ));
            }
            let o = o.unwrap_or(&serde_json::Map::new()).clone();
            asset_path(root, o["workflow"].as_str().unwrap_or(""))?;
            if let Some(r) = o.get("receipt").and_then(Value::as_str) {
                asset_path(root, r)?;
            }
        }
        if scene.kind == Kind::Journey {
            journeys.insert(id.clone(), validate_journey(plan, root, scene, freeze_cap)?);
        }
    }
    if let Some(m) = &plan.music {
        asset_path(root, &m.asset)?;
        if let Some(p) = &m.provenance {
            asset_path(root, p)?;
        }
    }
    Ok(Validated {
        repo,
        journeys,
        all_audio,
    })
}

fn raw_role<'a>(plan: &'a Plan, id: &str) -> Option<&'a str> {
    plan.raw["scenes"]
        .as_array()?
        .iter()
        .find(|s| s["id"] == id)?["role"]
        .as_str()
}

fn validate_journey(plan: &Plan, root: &Root, scene: &Scene, freeze_cap: f64) -> Res<JourneyPlan> {
    let id = &scene.id;
    let capture = asset_path(root, scene.asset.as_deref().unwrap_or(""))?;
    let events_path = asset_path(root, scene.events.as_deref().unwrap_or(""))?;
    let events =
        Events::parse(&fs::read_to_string(&events_path).map_err(|e| format!("{id}: {e}"))?)
            .map_err(|e| format!("{id}: {e}"))?;
    let info = ffprobe(&capture)?;
    let vs = info["streams"]
        .as_array()
        .and_then(|s| s.iter().find(|s| s["codec_type"] == "video"));
    let (cw, ch) = vs
        .and_then(|s| Some((s["width"].as_u64()? as u32, s["height"].as_u64()? as u32)))
        .ok_or(format!("{id}: capture has no video stream"))?;
    let cap_dur = probe_duration(&info);
    let (sx, sy) = (
        f64::from(cw) / events.viewport.width,
        f64::from(ch) / events.viewport.height,
    );
    if (sx - sy).abs() / sx > 0.01 {
        return Err(format!(
            "{id}: capture {cw}x{ch} does not match the events viewport {}x{}",
            events.viewport.width, events.viewport.height
        ));
    }
    let (w, h) = (plan.width, plan.height);
    let band = band_height(h);
    let geo = Geometry::new(cw, ch, events.viewport.width, w, h - band);
    let bounds = FrameBounds {
        w: f64::from(w),
        h: f64::from(h),
        band: f64::from(band),
        margin_x: f64::from(safe_margin(w)),
        margin_y: f64::from(safe_margin_y(h)),
    };
    let avoid = avoid_rects(plan, scene);
    let mut beats: Vec<BeatPlan> = Vec::new();
    for b in &scene.beats {
        let label = format!("{id}/{}", b.mark);
        let mark = events
            .marks
            .iter()
            .find(|m| m.id == b.mark)
            .ok_or(format!("{label}: the events file has no mark {}", b.mark))?;
        if !(mark.t >= 0.0 && mark.t < cap_dur) || mark.hold <= 0.0 || mark.hold.is_nan() {
            return Err(format!(
                "{label}: mark {} lies outside the capture or has no hold",
                mark.id
            ));
        }
        let hold = mark.hold.min(cap_dur - mark.t);
        let d = b.duration.unwrap_or(0.0);
        let (src_len, freeze) = if hold + 1e-6 >= d {
            (d, 0.0)
        } else if d - hold <= freeze_cap + 1e-6 {
            (hold, d - hold)
        } else {
            let need = (d * 10.0).ceil() / 10.0;
            return Err(format!(
                "{label}: the beat needs {d:.1} s but mark {} holds {hold:.1} s (freeze cap {freeze_cap:.1} s); re-record with hold ≥ {need:.1} s",
                mark.id
            ));
        };
        let target = mark.bbox.as_ref().map(|bx| geo.target(bx));
        if target.is_none() && (b.callout.is_some() || (b.zoom.is_some() && !b.wide)) {
            return Err(format!(
                "{label}: mark {} has no box, which a zoom or callout needs",
                mark.id
            ));
        }
        let to = geo.framing(b.wide, b.zoom, target);
        let from = beats.last().map_or(to, |p| p.to);
        let card = match (&b.callout, target) {
            (Some(c), Some(t)) => {
                let spec = card_spec(w, h, c).map_err(|e| format!("{label}: {e}"))?;
                let rect = place_card(&bounds, &spec, geo.to_frame(&to, band, &t), c.place, &avoid)
                    .map_err(|e| format!("{label}: {e}"))?;
                let at = if from != to {
                    CARD_DELAY.max(EASE_SECONDS)
                } else {
                    CARD_DELAY
                };
                Some((spec, rect, at))
            }
            _ => None,
        };
        beats.push(BeatPlan {
            src_start: mark.t,
            src_len,
            freeze,
            from,
            to,
            card,
        });
    }
    Ok(JourneyPlan {
        capture,
        geo,
        beats,
    })
}

// ---- filters --------------------------------------------------------------------------

struct Texts<'a> {
    work: &'a Path,
    prefix: String,
    has_font: bool,
}

impl Texts<'_> {
    #[allow(clippy::too_many_arguments)]
    fn filter(
        &self,
        name: &str,
        text: &str,
        size: u32,
        color: &str,
        x: &str,
        y: &str,
        extra: &str,
    ) -> Res<String> {
        let file = format!("{}-{name}.txt", self.prefix);
        fs::write(self.work.join(&file), text).map_err(|e| e.to_string())?;
        let font = if self.has_font {
            "fontfile=font.ttf:"
        } else {
            ""
        };
        Ok(format!(
            "drawtext={font}textfile={file}:expansion=none:fontsize={size}:fontcolor={color}:x={x}:y={y}{extra}"
        ))
    }
}

fn t3(x: f64) -> String {
    let s = format!("{x:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// Everything about a segment's picture: input arguments before `-i`, the input itself and
/// the video filter chain.
struct SegRender {
    pre: Vec<OsString>,
    input: Vec<OsString>,
    filter: String,
}

fn segment_render(
    plan: &Plan,
    val: &Validated,
    root: &Root,
    seg: &Seg,
    idx: usize,
    work: &Path,
) -> Res<SegRender> {
    let scene = &plan.scenes[seg.scene];
    let (w, h, fps) = (plan.width, plan.height, plan.fps);
    let band = band_height(h);
    let region = h - band;
    let texts = Texts {
        work,
        prefix: format!("s{idx:04}"),
        has_font: work.join("font.ttf").is_file(),
    };
    let mut pre: Vec<OsString> = Vec::new();
    let input_args: Vec<OsString>;
    let mut f: Vec<String> = Vec::new();
    let flat = |f: &mut Vec<String>| {
        f.push(format!(
            "scale={w}:{region}:force_original_aspect_ratio=decrease"
        ));
        f.push(format!(
            "pad={w}:{region}:(ow-iw)/2:(oh-ih)/2:color={PANEL}"
        ));
        f.push("setsar=1".into());
        f.push(format!("fps={fps}"));
    };
    match scene.kind {
        Kind::Title | Kind::Diagram => {
            input_args = os(&[
                "-f",
                "lavfi",
                "-i",
                &format!("color=c={PANEL}:s={w}x{h}:r={fps}"),
            ]);
            flat(&mut f);
        }
        Kind::Image => {
            pre = os(&["-loop", "1"]);
            input_args = input(&asset_path(root, scene.asset.as_deref().unwrap_or(""))?);
            flat(&mut f);
            if scene.motion {
                f.push(format!("zoompan=z='min(zoom+0.0005,1.06)':x='iw/2-iw/zoom/2':y='ih/2-ih/zoom/2':d=1:s={w}x{region}:fps={fps}"));
            }
        }
        Kind::Video => {
            input_args = input(&asset_path(root, scene.asset.as_deref().unwrap_or(""))?);
            flat(&mut f);
            f.push(format!(
                "tpad=stop_mode=clone:stop_duration={}",
                t3(seg.dur)
            ));
        }
        Kind::Journey => {
            let jp = &val.journeys[&scene.id];
            let bp = &jp.beats[seg.beat.unwrap_or(0)];
            pre = vec![
                "-ss".into(),
                t3(bp.src_start).into(),
                "-t".into(),
                t3(bp.src_len).into(),
            ];
            input_args = input(&jp.capture);
            f.push(format!("fps={fps}"));
            f.push(format!(
                "tpad=stop_mode=clone:stop_duration={}",
                t3(bp.freeze + 0.25)
            ));
            f.push(jp.geo.filter(&bp.from, &bp.to, fps));
        }
    }
    f.push(format!("pad={w}:{h}:0:{band}:color={PANEL}"));
    f.push(format!(
        "drawbox=x=0:y=0:w=iw:h={band}:color={PANEL}@0.8:t=fill"
    ));
    let title = overlay_lines(w, h, &scene.title, "title").join("\n");
    f.push(texts.filter(
        "title",
        &title,
        overlay_size(h, "title"),
        "white",
        "(w-tw)/2",
        &((f64::from(h) * 0.045) as u32).to_string(),
        "",
    )?);
    if scene.kind == Kind::Diagram {
        let (box_w, box_h) = ((f64::from(w) * 0.72) as u32, (f64::from(h) * 0.1) as u32);
        let n = scene.nodes.len();
        for (i, label) in scene.nodes.iter().enumerate() {
            let y = (f64::from(h) * 0.24 + i as f64 * f64::from(h) * 0.145) as u32;
            let start = i as f64 * seg.dur / (n + 1) as f64;
            let enable = format!(":enable='gte(t,{})'", t3(start));
            f.push(format!(
                "drawbox=x={}:y={y}:w={box_w}:h={box_h}:color=0x245579:t=fill{enable}",
                (w - box_w) / 2
            ));
            f.push(texts.filter(
                &format!("node{i}"),
                label,
                12.max((f64::from(h) * 0.035) as u32),
                "white",
                "(w-tw)/2",
                &(y + (f64::from(h) * 0.025) as u32).to_string(),
                &enable,
            )?);
            if i + 1 < n {
                f.push(format!(
                    "drawbox=x={}:y={}:w=4:h={}:color=0x68d9d0:t=fill{enable}",
                    w / 2 - 2,
                    y + box_h,
                    (f64::from(h) * 0.045) as u32
                ));
            }
        }
    }
    if let Some(c) = &scene.caption {
        let text = overlay_lines(w, h, c, "caption").join("\n");
        f.push(texts.filter(
            "caption",
            &text,
            overlay_size(h, "caption"),
            "white",
            "(w-tw)/2",
            "h-th-20",
            ":box=1:boxcolor=black@0.7:boxborderw=8",
        )?);
    }
    if let (Some(b), true) = (
        &plan.badge,
        matches!(scene.kind, Kind::Image | Kind::Video | Kind::Journey),
    ) {
        let lift = caption_block(plan, scene) as u32;
        let y = format!("h-th-{}", safe_margin_y(h) + lift);
        f.push(texts.filter(
            "badge",
            b,
            overlay_size(h, "badge"),
            "white",
            &safe_margin(w).to_string(),
            &y,
            ":box=1:boxcolor=black@0.6:boxborderw=6",
        )?);
    }
    if scene.kind == Kind::Journey {
        let jp = &val.journeys[&scene.id];
        if let Some((spec, r, at)) = &jp.beats[seg.beat.unwrap_or(0)].card {
            let enable = format!(":enable='gte(t,{})'", t3(*at));
            let (x, y) = (r.x.round() as i64, r.y.round() as i64);
            f.push(format!(
                "drawbox=x={x}:y={y}:w={}:h={}:color={PANEL}@0.94:t=fill{enable}",
                r.w as i64, r.h as i64
            ));
            f.push(format!(
                "drawbox=x={x}:y={y}:w={BAR}:h={}:color=0x68d9d0:t=fill{enable}",
                r.h as i64
            ));
            let tx = x + i64::from(spec.pad + BAR);
            let spacing =
                |size: u32| ((LINE_HEIGHT - 1.17) * f64::from(size)).round().max(0.0) as i64;
            f.push(texts.filter(
                "cardt",
                &spec.title.join("\n"),
                spec.title_size,
                "white",
                &tx.to_string(),
                &(y + i64::from(spec.pad)).to_string(),
                &format!(":line_spacing={}{enable}", spacing(spec.title_size)),
            )?);
            if !spec.sub.is_empty() {
                let sy = y
                    + i64::from(spec.pad)
                    + (spec.title.len() as f64 * f64::from(spec.title_size) * LINE_HEIGHT) as i64
                    + i64::from(spec.pad / 2);
                f.push(texts.filter(
                    "cards",
                    &spec.sub.join("\n"),
                    spec.sub_size,
                    "0xcbd5e1",
                    &tx.to_string(),
                    &sy.to_string(),
                    &format!(":line_spacing={}{enable}", spacing(spec.sub_size)),
                )?);
            }
        }
    }
    Ok(SegRender {
        pre,
        input: input_args,
        filter: f.join(","),
    })
}

// ---- captions -------------------------------------------------------------------------

fn stamp(seconds: f64, sep: char) -> String {
    let ms = (seconds * 1000.0).round_ties_even() as i64;
    format!(
        "{:02}:{:02}:{:02}{sep}{:03}",
        ms / 3_600_000,
        ms / 60_000 % 60,
        ms / 1000 % 60,
        ms % 1000
    )
}

/// Coarse scene-paced cues (not speech alignment), as `(start, end, text)`.
pub fn scene_paced_cues(plan: &Plan, segs: &[Seg]) -> Vec<(f64, f64, String)> {
    let mut cues = Vec::new();
    for seg in segs {
        let scene = &plan.scenes[seg.scene];
        let text = match seg.beat {
            Some(b) => &scene.beats[b].narration,
            None => scene
                .narration
                .as_ref()
                .expect("non-journey scenes narrate"),
        };
        let groups = caption_groups(text);
        let minima: Vec<f64> = groups.iter().map(|g| cue_minimum(g)).collect();
        let slack = (seg.dur - minima.iter().sum::<f64>()).max(0.0);
        let lengths: Vec<f64> = groups.iter().map(|g| g.chars().count() as f64).collect();
        let total: f64 = lengths.iter().sum();
        let mut cursor = seg.start;
        for ((g, m), l) in groups.into_iter().zip(minima).zip(lengths) {
            let span = m + slack * l / total;
            cues.push((cursor, cursor + span, g));
            cursor += span;
        }
    }
    cues
}

/// Render cues as SRT (`vtt == false`) or WebVTT.
pub fn render_cues(cues: &[(f64, f64, String)], vtt: bool) -> String {
    let sep = if vtt { '.' } else { ',' };
    let body: Vec<String> = cues
        .iter()
        .enumerate()
        .map(|(i, (a, b, t))| {
            format!(
                "{}\n{} --> {}\n{t}\n",
                i + 1,
                stamp(*a, sep),
                stamp(*b, sep)
            )
        })
        .collect();
    if vtt {
        format!("WEBVTT\n\n{}", body.join("\n"))
    } else {
        body.join("\n")
    }
}

// ---- audio ----------------------------------------------------------------------------

fn integrated_lufs(stderr: &str) -> Option<f64> {
    let after = stderr.rsplit("Integrated loudness:").next()?;
    let line = after.lines().find(|l| l.trim_start().starts_with("I:"))?;
    line.split_whitespace().nth(1)?.parse().ok()
}

/// Build the programme track from per-segment audio: placed at the segment offsets with no
/// per-scene normalisation, then one fixed gain to −16 LUFS integrated and a −1.5 dBFS limiter.
fn fallback_programme(
    plan: &Plan,
    segs: &[Seg],
    root: &Root,
    work: &Path,
    video_dur: f64,
) -> Res<(PathBuf, Option<f64>)> {
    let mut list = String::new();
    let mut any = false;
    for (i, seg) in segs.iter().enumerate() {
        let scene = &plan.scenes[seg.scene];
        let audio = match seg.beat {
            Some(b) => scene.beats[b].audio.as_deref(),
            None => scene.audio.as_deref(),
        };
        let name = format!("pa-{i:04}.wav");
        let mut a: Vec<OsString> = Vec::new();
        // Narration files start on the first word; the lead is added here, as the mix does.
        let mut chain = String::from("aresample=48000,aformat=channel_layouts=stereo,");
        match audio {
            Some(p) => {
                any = true;
                a.extend(input(&asset_path(root, p)?));
                let lead_ms = (plan.audio_lead * 1000.0).round() as u64;
                if lead_ms > 0 {
                    chain += &format!("adelay={lead_ms}:all=1,");
                }
            }
            None => a.extend(os(&["-f", "lavfi", "-i", "anullsrc=r=48000:cl=stereo"])),
        }
        chain += "apad";
        // Cut on the sample count of the segment's whole frames, so rounding a duration to
        // the millisecond cannot accumulate into drift across a long programme.
        let samples = u64::from(seg.frames) * 48_000 / u64::from(plan.fps);
        chain += &format!(",atrim=end_sample={samples}");
        a.extend(os(&[
            "-af",
            &chain,
            "-t",
            &t3(seg.dur + 0.01),
            "-c:a",
            "pcm_s16le",
            &name,
        ]));
        ffmpeg(&a, work)?;
        list += &format!("file '{name}'\n");
    }
    fs::write(work.join("pa.txt"), list).map_err(|e| e.to_string())?;
    let mut c = os(&[
        "-f",
        "concat",
        "-safe",
        "1",
        "-protocol_whitelist",
        "file",
        "-i",
        "pa.txt",
        "-c",
        "copy",
        "pa-raw.wav",
    ]);
    ffmpeg(&c, work)?;
    let mut gain = None;
    let mut filt = String::from("apad");
    if any {
        let err = ffmpeg(
            &os(&[
                "-nostats",
                "-i",
                "pa-raw.wav",
                "-af",
                "ebur128",
                "-f",
                "null",
                "-",
            ]),
            work,
        )?;
        if let Some(i) = integrated_lufs(&err).filter(|i| *i > -69.0) {
            gain = Some(-16.0 - i);
            filt = format!(
                "volume={:.3}dB,alimiter=limit=0.8414:level=disabled:attack=5:release=50,apad",
                -16.0 - i
            );
        }
    }
    c = os(&[
        "-i",
        "pa-raw.wav",
        "-af",
        &filt,
        "-t",
        &t3(video_dur),
        "-ar",
        "48000",
        "-ac",
        "2",
        "-c:a",
        "pcm_s16le",
        "programme.wav",
    ]);
    ffmpeg(&c, work)?;
    Ok((work.join("programme.wav"), gain))
}

// ---- git ------------------------------------------------------------------------------

/// `(commit, dirty)` of the repository, or the reason it has none.
pub fn source_commit(repo: &Path) -> Result<(String, bool), String> {
    // Repository-local settings can name a program to run (`core.fsmonitor`, hooks); the
    // repository is input, so those are switched off for these two read-only commands.
    let git = |args: &[&str]| {
        Command::new("git")
            .arg("-C")
            .arg(repo)
            .args([
                "-c",
                "core.fsmonitor=false",
                "-c",
                "core.hooksPath=/dev/null",
            ])
            .args(args)
            .env("GIT_OPTIONAL_LOCKS", "0")
            .output()
    };
    let head = git(&["rev-parse", "HEAD"]).map_err(|e| format!("git unavailable: {e}"))?;
    if !head.status.success() {
        return Err("repo_root is not a git work tree".into());
    }
    let status = git(&["status", "--porcelain"]).map_err(|e| e.to_string())?;
    Ok((
        String::from_utf8_lossy(&head.stdout).trim().to_owned(),
        !status.stdout.is_empty(),
    ))
}

// ---- compose --------------------------------------------------------------------------

/// Options of `compose`.
#[derive(Clone, Debug)]
pub struct Options {
    /// Draft: allow missing narration and estimate journey beats.
    pub preview: bool,
    /// Programme mix WAV.
    pub mix: Option<PathBuf>,
    /// `explainer-timing/1` file.
    pub timing: Option<PathBuf>,
    /// Supplied WebVTT.
    pub captions_vtt: Option<PathBuf>,
    /// Supplied SRT.
    pub captions_srt: Option<PathBuf>,
    /// Encode profile.
    pub profile: Option<String>,
    /// Budget for `custom`.
    pub budget: Option<f64>,
    /// Per-file limit for `custom`.
    pub max_file: Option<f64>,
    /// Longest freeze of a capture's last frame.
    pub freeze_cap: f64,
    /// Production root; the plan's directory when absent.
    pub root: Option<PathBuf>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            preview: false,
            mix: None,
            timing: None,
            captions_vtt: None,
            captions_srt: None,
            profile: None,
            budget: None,
            max_file: None,
            freeze_cap: FREEZE_CAP,
            root: None,
        }
    }
}

/// A plan loaded, timed and ready to validate.
pub struct Loaded {
    /// The production root.
    pub root: Root,
    /// The plan with durations resolved.
    pub plan: Plan,
}

/// Read a plan, apply timing, resolve durations.
pub fn load(plan_path: &Path, opts: &Options) -> Res<Loaded> {
    let text =
        fs::read_to_string(plan_path).map_err(|e| format!("{}: {e}", plan_path.display()))?;
    let raw: Value = serde_json::from_str(&text).map_err(|e| format!("plan is not JSON: {e}"))?;
    let mut plan = Plan::parse(&raw)?;
    let dir = opts.root.clone().unwrap_or_else(|| {
        plan_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map_or(PathBuf::from("."), Path::to_path_buf)
    });
    let root = Root::new(&dir).map_err(|e| e.to_string())?;
    if let Some(t) = &opts.timing {
        let timing =
            Timing::parse(&fs::read_to_string(t).map_err(|e| format!("{}: {e}", t.display()))?)?;
        plan.apply_timing(&timing)?;
    }
    plan.resolve_durations(opts.preview)?;
    Ok(Loaded { root, plan })
}

struct Cleanup(PathBuf);
impl Drop for Cleanup {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn root_relative_plan(plan: &Plan, root: &Root, profile: &str) -> Res<Value> {
    let mut v = plan.resolved_value();
    let fix = |o: &mut Value, key: &str| -> Res<()> {
        if let Some(s) = o.get(key).and_then(Value::as_str).map(str::to_owned) {
            o[key] = json!(rel(root, &asset_path(root, &s)?)?);
        }
        Ok(())
    };
    fix(&mut v, "font_file")?;
    if let Some(m) = v.get_mut("music").filter(|m| m.is_object()) {
        fix(m, "asset")?;
        fix(m, "provenance")?;
    }
    for s in v["scenes"].as_array_mut().into_iter().flatten() {
        for k in ["asset", "audio", "events"] {
            fix(s, k)?;
        }
        for b in s
            .get_mut("beats")
            .and_then(Value::as_array_mut)
            .into_iter()
            .flatten()
        {
            fix(b, "audio")?;
        }
        if let Some(g) = s.get_mut("generation").filter(|g| g.is_object()) {
            fix(g, "workflow")?;
            fix(g, "receipt")?;
        }
    }
    // A repository outside the production root is named, never located: the delivered plan
    // carries no host path.
    if let Some(repo) = v
        .get("repo_root")
        .and_then(Value::as_str)
        .map(str::to_owned)
    {
        v["repo_root"] = json!(match root.rel(Path::new(&repo)) {
            Ok(inside) => inside,
            Err(_) if repo == "." => repo,
            Err(_) => format!(
                "external:{}",
                Path::new(&repo)
                    .file_name()
                    .map_or_else(|| "repository".into(), |n| n.to_string_lossy().into_owned())
            ),
        });
    }
    v["encode"] = json!({"profile": profile});
    v["paths_relative_to"] = json!("production root");
    let leaks = crate::paths::absolute_paths(&v);
    if !leaks.is_empty() {
        return Err(format!(
            "the delivered plan would record host paths: {}",
            leaks.join(", ")
        ));
    }
    Ok(v)
}

/// Render the plan into the new directory `output`; returns the receipt.
pub fn compose(plan_path: &Path, output: &Path, opts: &Options) -> Res<Value> {
    let Loaded { root, plan } = load(plan_path, opts)?;
    let val = validate(
        &plan,
        &root,
        !opts.preview,
        opts.mix.is_some(),
        opts.freeze_cap,
    )?;
    let name = opts
        .profile
        .clone()
        .or_else(|| plan.encode_profile.clone())
        .unwrap_or_else(|| "repo-pack".into());
    let profile = Profile::named(&name, opts.budget, opts.max_file)?;
    let output = if output.is_absolute() {
        output.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|e| e.to_string())?
            .join(output)
    };
    if output.exists() {
        return Err(format!(
            "output already exists: {}; select a new delivery directory",
            output.display()
        ));
    }
    let parent = output.parent().ok_or("output needs a parent directory")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let work = parent.join(format!(".explainer-{}-{nonce}", std::process::id()));
    fs::create_dir(&work).map_err(|e| e.to_string())?;
    let _guard = Cleanup(work.clone());
    if let Some(f) = &plan.font_file {
        fs::copy(asset_path(&root, f)?, work.join("font.ttf")).map_err(|e| e.to_string())?;
    }
    let segs = timeline(&plan);
    let fps = plan.fps;
    let mut list = String::new();
    for (i, seg) in segs.iter().enumerate() {
        let r = segment_render(&plan, &val, &root, seg, i, &work)?;
        let file = format!("segment-{i:04}.mp4");
        let mut a: Vec<OsString> = os(&[
            "-hide_banner",
            "-loglevel",
            "error",
            "-threads",
            "2",
            "-filter_threads",
            "1",
        ]);
        a.extend(r.pre);
        a.extend(r.input);
        a.extend(os(&[
            "-vf",
            &r.filter,
            "-an",
            "-frames:v",
            &seg.frames.to_string(),
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-crf",
            "12",
            "-bf",
            "0",
            "-pix_fmt",
            "yuv420p",
            "-video_track_timescale",
            "90000",
            &file,
        ]));
        ffmpeg(&a, &work).map_err(|e| format!("scene {}: {e}", plan.scenes[seg.scene].id))?;
        list += &format!("file '{file}'\n");
    }
    fs::write(work.join("segments.txt"), list).map_err(|e| e.to_string())?;
    ffmpeg(
        &os(&[
            "-f",
            "concat",
            "-safe",
            "1",
            "-protocol_whitelist",
            "file",
            "-i",
            "segments.txt",
            "-c",
            "copy",
            "video.mp4",
        ]),
        &work,
    )?;
    let video_dur = probe_duration(&ffprobe(&work.join("video.mp4"))?);
    let planned = plan.total();
    let frames: u32 = segs.iter().map(|s| s.frames).sum();
    // The segments are whole frames, so the video must match their sum to within two frames;
    // against the plan the rounding is at most half a frame per segment.
    let frame = 1.0 / f64::from(fps);
    if (video_dur - f64::from(frames) * frame).abs() > 2.0 * frame
        || (video_dur - planned).abs() > 0.5_f64.min(2.0 * frame + 0.5 * frame * segs.len() as f64)
    {
        return Err("render duration differs from plan".into());
    }
    // Programme audio: one file, muxed once.
    let tol = 0.1_f64.max(0.5 / f64::from(fps)) + 1e-3;
    let (audio_path, audio_source, gain) = if let Some(m) = &opts.mix {
        let info = ffprobe(m)?;
        if !has_stream(&info, "audio") {
            return Err("--mix has no audio stream".into());
        }
        let md = probe_duration(&info);
        if (md - video_dur).abs() > tol {
            return Err(format!(
                "mix is {md:.3} s but the video is {video_dur:.3} s; they must agree within 0.1 s"
            ));
        }
        (m.clone(), "mix", None)
    } else {
        if plan.music.is_some() {
            eprintln!(
                "note: this plan names a music bed; only programme-mix places it, so the built-in track has none"
            );
        }
        let (p, g) = fallback_programme(&plan, &segs, &root, &work, video_dur)?;
        (
            p,
            if val.all_audio {
                "built-in"
            } else {
                "built-in-with-silence"
            },
            g,
        )
    };
    // Captions.
    let cues = scene_paced_cues(&plan, &segs);
    let (vtt, srt, caption_timing) = match (&opts.captions_vtt, &opts.captions_srt) {
        (Some(v), Some(s)) => (
            fs::read_to_string(v).map_err(|e| e.to_string())?,
            fs::read_to_string(s).map_err(|e| e.to_string())?,
            "sentence-timed",
        ),
        (None, None) => (
            render_cues(&cues, true),
            render_cues(&cues, false),
            "scene-paced",
        ),
        _ => return Err("supply both --captions-vtt and --captions-srt, or neither".into()),
    };
    fs::write(work.join("captions.vtt"), &vtt).map_err(|e| e.to_string())?;
    fs::write(work.join("captions.srt"), &srt).map_err(|e| e.to_string())?;
    // Encode.
    eprintln!("{}", profile.describe());
    let outcome = profile.search(video_dur, |crf| {
        let cand = format!("candidate-{crf}.mp4");
        let mut a = os(&["-hide_banner", "-loglevel", "error"]);
        a.extend(input(&work.join("video.mp4")));
        a.extend(input(&audio_path));
        a.extend(input(&work.join("captions.srt")));
        a.extend(os(&[
            "-map",
            "0:v:0",
            "-map",
            "1:a:0",
            "-map",
            "2:s:0",
            "-c:v",
            "libx264",
            "-preset",
            "slow",
            "-profile:v",
            "high",
            "-crf",
            &crf.to_string(),
            "-pix_fmt",
            "yuv420p",
            "-c:a",
            "aac",
            "-b:a",
            &format!("{}k", profile.audio_kbps),
            "-ar",
            "48000",
            "-ac",
            "2",
            "-c:s",
            "mov_text",
            "-metadata:s:s:0",
            "language=eng",
            "-movflags",
            "+faststart",
            &cand,
        ]));
        ffmpeg(&a, &work)?;
        fs::metadata(work.join(&cand))
            .map(|m| m.len())
            .map_err(|e| e.to_string())
    })?;
    fs::rename(
        work.join(format!("candidate-{}.mp4", outcome.crf)),
        work.join("explainer.mp4"),
    )
    .map_err(|e| e.to_string())?;
    // Poster: never t=0.
    let starts: Vec<f64> = plan
        .scenes
        .iter()
        .enumerate()
        .map(|(i, _)| segs.iter().find(|s| s.scene == i).map_or(0.0, |s| s.start))
        .collect();
    let wanted = plan
        .poster_at
        .unwrap_or_else(|| starts.get(1).copied().unwrap_or(0.0) + 1.6);
    let poster_t = wanted
        .min(video_dur - 0.1)
        .max(0.1_f64.min(video_dur / 2.0));
    ffmpeg(
        &{
            let mut a = os(&["-hide_banner", "-loglevel", "error", "-ss", &t3(poster_t)]);
            a.extend(input(&work.join("explainer.mp4")));
            a.extend(os(&[
                "-frames:v",
                "1",
                "-vf",
                "scale='min(1280,iw)':-2",
                "-q:v",
                "3",
                "poster.jpg",
            ]));
            a
        },
        &work,
    )?;
    // Transcript, chapters.
    let body: Vec<String> = plan
        .scenes
        .iter()
        .map(|s| match &s.narration {
            Some(n) => n.clone(),
            None => s
                .beats
                .iter()
                .map(|b| b.narration.as_str())
                .collect::<Vec<_>>()
                .join(" "),
        })
        .collect();
    fs::write(
        work.join("transcript.md"),
        format!(
            "# {}\n\nAudience: {}\n\n{}\n",
            plan.title,
            plan.audience,
            body.join("\n\n")
        ),
    )
    .map_err(|e| e.to_string())?;
    let mut chapters = Vec::new();
    for (i, s) in plan.scenes.iter().enumerate() {
        chapters
            .push(json!({"t": (starts[i] * 100.0).round() / 100.0, "id": s.id, "title": s.title}));
        for seg in segs.iter().filter(|g| g.scene == i && g.beat.is_some()) {
            let b = &s.beats[seg.beat.unwrap_or(0)];
            if let Some(c) = &b.callout {
                chapters.push(json!({"t": (seg.start * 100.0).round() / 100.0, "id": format!("{}/{}", s.id, b.mark), "title": c.title}));
            }
        }
    }
    let final_probe = ffprobe(&work.join("explainer.mp4"))?;
    let final_dur = probe_duration(&final_probe);
    fs::write(work.join("chapters.json"), serde_json::to_string_pretty(&json!({"title": plan.title, "duration": final_dur, "video": "explainer.mp4", "poster": "poster.jpg", "chapters": chapters})).map_err(|e| e.to_string())? + "\n").map_err(|e| e.to_string())?;
    // Receipt.
    let mut sources = serde_json::Map::new();
    let mut assets = serde_json::Map::new();
    let mut generation = Vec::new();
    for s in &plan.scenes {
        for r in &s.evidence {
            sources.insert(r.clone(), json!(sha256_file(&val.repo.join(r))?));
        }
        let mut files: Vec<&str> =
            vec![s.asset.as_deref(), s.audio.as_deref(), s.events.as_deref()]
                .into_iter()
                .flatten()
                .collect();
        files.extend(s.beats.iter().filter_map(|b| b.audio.as_deref()));
        for f in files {
            let p = asset_path(&root, f)?;
            assets.insert(rel(&root, &p)?, json!(sha256_file(&p)?));
        }
        if let Some(g) = s.generation.clone() {
            let mut g = g;
            g["scene_id"] = json!(s.id);
            for field in ["workflow", "receipt"] {
                if let Some(path) = g.get(field).and_then(Value::as_str).map(str::to_owned) {
                    let p = asset_path(&root, &path)?;
                    let r = rel(&root, &p)?;
                    let h = sha256_file(&p)?;
                    g[field] = json!(r);
                    g[format!("{field}_sha256")] = json!(h);
                    assets.insert(r, json!(h));
                }
            }
            if let Some(a) = &s.asset {
                g["asset_sha256"] = json!(sha256_file(&asset_path(&root, a)?)?);
            }
            generation.push(g);
        }
    }
    for f in plan.font_file.iter().chain(
        plan.music
            .iter()
            .flat_map(|m| [&m.asset].into_iter().chain(m.provenance.iter())),
    ) {
        let p = asset_path(&root, f)?;
        assets.insert(rel(&root, &p)?, json!(sha256_file(&p)?));
    }
    let mut inputs = serde_json::Map::new();
    for (k, p) in [
        ("mix", &opts.mix),
        ("timing", &opts.timing),
        ("captions_vtt", &opts.captions_vtt),
        ("captions_srt", &opts.captions_srt),
    ] {
        if let Some(p) = p {
            inputs.insert(k.into(), json!({"sha256": sha256_file(p)?}));
        }
    }
    let mut probe_json = final_probe.clone();
    if let Some(f) = probe_json["format"].as_object_mut() {
        f.remove("filename");
    }
    let bytes = outcome.bytes;
    let mut receipt = json!({
        "schema": "explainer-receipt/2",
        "status": if opts.preview { "preview" } else { "rendered-needs-editorial-review" },
        "audience": plan.audience,
        "duration": final_dur,
        "planned_duration": planned,
        "probe": probe_json,
        "sources": sources,
        "assets": assets,
        "generation": generation,
        "generation_calls": generation.len(),
        "caption_timing": caption_timing,
        "poster_t": poster_t,
        "audio": {"source": audio_source, "gain_db": gain, "target_lufs": -16.0, "limiter_dbfs": -1.5},
        "inputs": inputs,
        "encode": {
            "profile": profile.name, "budget_mb_per_min": profile.mb_per_min, "max_file_mb": profile.max_file_mb,
            "measured_bytes": bytes, "mb_per_min": outcome.mb_per_min, "final_crf": outcome.crf, "audio_kbps": profile.audio_kbps,
        },
        "video_sha256": sha256_file(&work.join("explainer.mp4"))?,
    });
    match source_commit(&val.repo) {
        Ok((c, dirty)) => {
            receipt["source_commit"] = json!(c);
            receipt["dirty"] = json!(dirty);
        }
        Err(reason) => {
            receipt["source_commit"] = Value::Null;
            receipt["source_commit_reason"] = json!(reason);
        }
    }
    acceptance::stamp(&mut receipt);
    let leaks = crate::paths::absolute_paths(&receipt);
    if !leaks.is_empty() {
        return Err(format!(
            "receipt would record host paths: {}",
            leaks.join(", ")
        ));
    }
    let pretty = |v: &Value| {
        serde_json::to_string_pretty(v)
            .map(|s| s + "\n")
            .map_err(|e| e.to_string())
    };
    fs::write(
        work.join("plan.json"),
        pretty(&root_relative_plan(&plan, &root, &profile.name)?)?,
    )
    .map_err(|e| e.to_string())?;
    fs::write(work.join("receipt.json"), pretty(&receipt)?).map_err(|e| e.to_string())?;
    let delivery = work.join("delivery");
    fs::create_dir(&delivery).map_err(|e| e.to_string())?;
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
        fs::rename(work.join(f), delivery.join(f)).map_err(|e| e.to_string())?;
    }
    fs::rename(&delivery, &output).map_err(|e| e.to_string())?;
    eprintln!(
        "measured: {:.2} MB, {:.2} MB/min at CRF {}",
        bytes as f64 / super::encode::MB,
        outcome.mb_per_min,
        outcome.crf
    );
    Ok(receipt)
}

// ---- CLI ------------------------------------------------------------------------------

const HELP: &str = "explainer-compose validate PLAN [--preview] [--mix F] [--timing F] [--root DIR] [--freeze-cap S]
explainer-compose compose PLAN --output DIR [--preview] [--mix mix.wav] [--timing timing.json]
    [--captions-vtt F --captions-srt F] [--profile master|repo-pack|repo-motion|web|custom]
    [--budget-mb-per-min N] [--max-file-mb N] [--root DIR] [--freeze-cap S]

Paths inside the plan are relative to the production root (the plan's directory unless --root).
The delivery directory must not exist; it is created atomically.";

/// Entry point of the `explainer-compose` binary.
pub fn run(args: Vec<OsString>) -> Result<(), String> {
    let mut it = args.into_iter().map(|a| {
        a.into_string()
            .map_err(|_| "arguments must be UTF-8".to_owned())
    });
    let cmd = it.next().transpose()?.ok_or(HELP)?;
    if cmd == "--help" || cmd == "-h" {
        println!("{HELP}");
        return Ok(());
    }
    let mut o = Options::default();
    let (mut plan, mut output) = (None, None);
    let num = |v: Option<Result<String, String>>, f: &str| -> Res<f64> {
        v.transpose()?
            .and_then(|s| s.parse::<f64>().ok())
            .filter(|n| n.is_finite())
            .ok_or(format!("{f} needs a number"))
    };
    while let Some(a) = it.next().transpose()? {
        let mut val = |f: &str| {
            it.next()
                .transpose()
                .and_then(|v| v.ok_or(format!("{f} needs a value")))
        };
        match a.as_str() {
            "--help" | "-h" => {
                println!("{HELP}");
                return Ok(());
            }
            "--preview" => o.preview = true,
            "--output" => output = Some(PathBuf::from(val("--output")?)),
            "--mix" => o.mix = Some(PathBuf::from(val("--mix")?)),
            "--timing" => o.timing = Some(PathBuf::from(val("--timing")?)),
            "--captions-vtt" => o.captions_vtt = Some(PathBuf::from(val("--captions-vtt")?)),
            "--captions-srt" => o.captions_srt = Some(PathBuf::from(val("--captions-srt")?)),
            "--profile" => o.profile = Some(val("--profile")?),
            "--root" => o.root = Some(PathBuf::from(val("--root")?)),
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
            "--freeze-cap" => {
                let v = val("--freeze-cap")?;
                o.freeze_cap = num(Some(Ok(v)), "--freeze-cap")?.max(0.0);
            }
            s if s.starts_with("--") => return Err(format!("unknown option {s}")),
            _ if plan.is_none() => plan = Some(PathBuf::from(a)),
            _ => return Err(format!("unexpected argument {a}")),
        }
    }
    // One root for every path, as in the other tools: `--root`, else `$BLENDER_SHARE`, else
    // the current directory. A relative path on the command line is relative to it.
    let root = std::path::absolute(crate::paths::resolve_root(
        o.root.take(),
        std::env::var_os(crate::paths::ROOT_ENV),
    ))
    .map_err(|e| format!("production root: {e}"))?;
    let at = |p: PathBuf| if p.is_absolute() { p } else { root.join(p) };
    let plan = at(plan.ok_or("a PLAN file is required")?);
    let output = output.map(at);
    for path in [
        &mut o.mix,
        &mut o.timing,
        &mut o.captions_vtt,
        &mut o.captions_srt,
    ] {
        *path = path.take().map(at);
    }
    o.root = Some(root.clone());
    match cmd.as_str() {
        "validate" => {
            let l = load(&plan, &o)?;
            validate(&l.plan, &l.root, !o.preview, o.mix.is_some(), o.freeze_cap)?;
            println!("Manifest and assets valid");
            Ok(())
        }
        "compose" => {
            let out = output.ok_or("compose requires --output")?;
            let r = compose(&plan, &out, &o)?;
            println!(
                "{}",
                json!({"output": out, "status": r["status"], "duration": r["duration"]})
            );
            Ok(())
        }
        other => Err(format!("unknown command {other}; use validate or compose")),
    }
}
