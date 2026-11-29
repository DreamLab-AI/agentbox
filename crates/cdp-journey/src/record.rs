//! Record a `journey/1` walkthrough from Chrome into `capture.mp4`, `events.json`
//! and `journey-receipt.json`.
//!
//! [`run`] opens a tab of its own, in a browser context of its own, in the
//! Chrome behind [`Options::cdp`] (`Target.createTarget`). It drives only that tab
//! over one page session shared by an *actor* (steps and input) and a *capturer*
//! (frames), and closes the tab again on every exit path (see
//! [`Options::keep_tab`]). Frames carry a monotonic stamp; time spent in
//! `skip_until` and `goto` is removed from the timeline afterwards ([`Timeline`]),
//! and the kept frames are encoded at a constant frame rate by showing each frame
//! until the next one's timestamp. See the crate documentation for the safety
//! model.
//!
//! # `journey-events/1`
//!
//! ```json
//! {"schema": "journey-events/1",
//!  "viewport": {"width": 1600, "height": 900, "scale": 1.5},
//!  "capture": {"path": "assets/tour/capture.mp4", "sha256": "…", "mode": "screenshot",
//!              "fps": 15, "duration": 12.4, "poll_fps": 9.8},
//!  "marks": [{"id": "intro", "t": 0.0, "hold": 1.5,
//!             "box": {"x": 0.0, "y": 0.0, "width": 1600.0, "height": 900.0}}],
//!  "cuts": [{"t": 3.2, "removed": 2.71, "reason": "skip_until"}],
//!  "journey_sha256": "…", "seed": 1, "url_origin": "http://localhost:4173",
//!  "blocked_origins": []}
//! ```
//!
//! Times are seconds on the post-cut timeline; boxes are CSS pixels at mark
//! time, padded and clamped to the viewport; paths are relative to the root.
//!
//! The recorder writes progress lines prefixed `journey-record:` to stderr.
use crate::cdp::{self, Cdp, Mux};
use crate::journey::{
    Action, Hold, Journey, Locator, Rect, Target, Timeline, Wait, check_origin, mulberry32,
    resolve_url,
};
use crate::root::Root;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};

/// How frames are captured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Poll `Page.captureScreenshot` as fast as it returns.
    Screenshot,
    /// `Page.startScreencast`: frames when the page repaints (animated canvas).
    Screencast,
}

/// Still-frame format for [`Mode::Screenshot`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameFormat {
    /// Lossless PNG (default).
    Png,
    /// JPEG at quality 92.
    Jpeg,
}

impl FrameFormat {
    fn ext(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
        }
    }
}

/// Everything [`run`] needs.
///
/// [`Options::new`] fills in the defaults the `journey-record` binary uses.
#[derive(Clone, Debug)]
pub struct Options {
    /// Root directory. The journey and output paths are resolved under it, and
    /// must not leave it (`..` and absolute paths outside it are refused).
    pub root: PathBuf,
    /// Journey file, relative to the root (or absolute inside it).
    pub journey: PathBuf,
    /// Output directory, relative to the root (or absolute inside it). Created
    /// if missing.
    pub output: PathBuf,
    /// DevTools HTTP endpoint, e.g. `http://127.0.0.1:9222`. Required: there is
    /// no default.
    pub cdp: String,
    /// Constant output frame rate.
    pub fps: u32,
    /// Leave the recording tab open after the run, for inspection.
    ///
    /// The tab stays in its own isolated browser context, which is then *not*
    /// disposed when the recorder disconnects: closing the tab and its context
    /// is left to the caller.
    pub keep_tab: bool,
    /// Capture mode.
    pub mode: Mode,
    /// Still-frame format (screenshot mode).
    pub format: FrameFormat,
    /// Extra origins allowed beyond local hosts, each an exact `http` origin
    /// (`http://host[:port]`; any path is ignored).
    pub allow_origins: Vec<String>,
    /// Extra top-level fields merged into `journey-receipt.json`, for a caller's
    /// own policy stamps (for example `{"provisional": true}`).
    ///
    /// A key that the recorder writes itself ([`RECEIPT_FIELDS`]) is refused
    /// before the browser is contacted, so a caller cannot overwrite the
    /// recorder's evidence. Values are written as given; they are not checked
    /// for host paths.
    pub extra_receipt_fields: serde_json::Map<String, Value>,
}

impl Options {
    /// Options with the binary's defaults: 15 fps, screenshot mode, PNG frames,
    /// no extra origins, the tab closed afterwards, no extra receipt fields.
    ///
    /// ```
    /// use cdp_journey::record::{FrameFormat, Mode, Options};
    /// let opts = Options::new(".", "tour.json", "out", "http://127.0.0.1:9222");
    /// assert_eq!((opts.fps, opts.mode, opts.format), (15, Mode::Screenshot, FrameFormat::Png));
    /// assert!(opts.extra_receipt_fields.is_empty());
    /// ```
    pub fn new(
        root: impl Into<PathBuf>,
        journey: impl Into<PathBuf>,
        output: impl Into<PathBuf>,
        cdp: impl Into<String>,
    ) -> Self {
        Self {
            root: root.into(),
            journey: journey.into(),
            output: output.into(),
            cdp: cdp.into(),
            fps: 15,
            keep_tab: false,
            mode: Mode::Screenshot,
            format: FrameFormat::Png,
            allow_origins: Vec::new(),
            extra_receipt_fields: serde_json::Map::new(),
        }
    }
}

/// The top-level keys the recorder writes into `journey-receipt.json` itself.
///
/// [`Options::extra_receipt_fields`] may not use any of them.
pub const RECEIPT_FIELDS: &[&str] = &[
    "schema",
    "tool",
    "journey",
    "journey_sha256",
    "browser",
    "viewport",
    "color_scheme",
    "seed",
    "mode",
    "frame_format",
    "frame_size",
    "fps",
    "frames_captured",
    "frames_kept",
    "poll_fps",
    "duration",
    "capture",
    "events",
    "steps",
    "page_tabs_before",
    "tab_kept_open",
    "isolated_browser_context",
    "blocked_origins",
];

/// Refuse extra receipt fields that would overwrite the recorder's own.
fn check_extra_fields(extra: &serde_json::Map<String, Value>) -> Result<(), String> {
    match extra.keys().find(|k| RECEIPT_FIELDS.contains(&k.as_str())) {
        Some(key) => Err(format!(
            "extra receipt field {key:?} would overwrite a field the recorder writes"
        )),
        None => Ok(()),
    }
}

/// What a finished recording reports.
#[derive(Clone, Debug)]
pub struct Report {
    /// Root-relative `capture.mp4`.
    pub capture: String,
    /// Root-relative `events.json`.
    pub events: String,
    /// Root-relative `journey-receipt.json`.
    pub receipt: String,
    /// Duration of the capture timeline in seconds.
    pub duration: f64,
    /// Frames kept per second of timeline: the achieved polling rate.
    pub poll_fps: f64,
    /// Pixel size of the captured frames.
    pub frame_size: (u32, u32),
}

// ---------------------------------------------------------------------------
// In-page scripts
// ---------------------------------------------------------------------------

/// The mulberry32 PRNG installed over `Math.random` (matches [`mulberry32`]).
fn prng_script(seed: u32) -> String {
    format!(
        "(()=>{{let s={seed}>>>0;Math.random=function(){{s=(s+0x6D2B79F5)>>>0;\
let t=Math.imul(s^(s>>>15),1|s);t=(t+Math.imul(t^(t>>>7),61|t))^t;\
return((t^(t>>>14))>>>0)/4294967296}}}})();"
    )
}

/// A synthetic arrow cursor that follows `mousemove` and shrinks on `mousedown`.
const CURSOR_SCRIPT: &str = r##"(()=>{
const mk=()=>{
 if(document.getElementById('__journey_cursor'))return document.getElementById('__journey_cursor');
 const c=document.createElement('div');c.id='__journey_cursor';
 c.style.cssText='position:fixed;left:0;top:0;width:28px;height:28px;z-index:2147483647;pointer-events:none;transform-origin:3px 2px;transition:transform 90ms ease-out;will-change:transform;display:none';
 c.innerHTML='<svg xmlns="http://www.w3.org/2000/svg" width="28" height="28" viewBox="0 0 28 28" style="filter:drop-shadow(0 2px 3px rgba(0,0,0,.45))"><path d="M3 2 L3 21 L8.2 16.4 L11.6 24.2 L15 22.7 L11.7 15 L18.6 15 Z" fill="#fff" stroke="#111" stroke-width="1.6" stroke-linejoin="round"/></svg>';
 (document.documentElement||document).appendChild(c);return c};
let x=0,y=0,down=false;
const draw=()=>{const c=mk();c.style.display='block';c.style.transform='translate('+x+'px,'+y+'px) scale('+(down?0.82:1)+')'};
addEventListener('mousemove',e=>{x=e.clientX;y=e.clientY;draw()},true);
addEventListener('mousedown',e=>{x=e.clientX;y=e.clientY;down=true;draw()},true);
addEventListener('mouseup',e=>{x=e.clientX;y=e.clientY;down=false;draw()},true);
})();"##;

/// `(loc) => Element|null`: CSS, role + accessible name (approximated), or text.
const FIND_FN: &str = r#"(l)=>{
const vis=e=>{const r=e.getBoundingClientRect(),s=getComputedStyle(e);return r.width>0&&r.height>0&&s.visibility!=='hidden'&&s.display!=='none'&&parseFloat(s.opacity)!==0};
if(l.selector!==undefined){const a=[...document.querySelectorAll(l.selector)];return a.find(vis)||a[0]||null}
const role=e=>{const t=e.tagName.toLowerCase(),ty=(e.getAttribute('type')||'text').toLowerCase();
 if(e.getAttribute('role'))return e.getAttribute('role');
 if(t==='button'||t==='summary')return'button';if(t==='a'&&e.hasAttribute('href'))return'link';
 if(/^h[1-6]$/.test(t))return'heading';
 if(t==='input'){if(['button','submit','reset','image'].includes(ty))return'button';
  if(ty==='checkbox')return'checkbox';if(ty==='radio')return'radio';if(ty==='range')return'slider';
  if(ty==='search')return'searchbox';return'textbox'}
 if(t==='textarea')return'textbox';if(t==='select')return'combobox';if(t==='img')return'img';
 if(t==='nav')return'navigation';if(t==='main')return'main';if(t==='ul'||t==='ol')return'list';
 if(t==='li')return'listitem';if(t==='table')return'table';return''};
const name=e=>{const a=e.getAttribute('aria-label');if(a)return a;
 const lb=e.getAttribute('aria-labelledby');
 if(lb){const s=lb.split(/\s+/).map(i=>document.getElementById(i)).filter(Boolean).map(n=>n.textContent).join(' ').trim();if(s)return s}
 if(e.labels&&e.labels.length)return[...e.labels].map(n=>n.textContent).join(' ').trim();
 const t=e.tagName.toLowerCase();if(t==='img')return e.alt||'';
 if(t==='input'&&['button','submit','reset'].includes((e.type||'').toLowerCase()))return e.value||'';
 const x=(e.innerText||e.textContent||'').trim().replace(/\s+/g,' ');
 return x||e.getAttribute('title')||e.getAttribute('placeholder')||''};
if(l.role!==undefined){const w=l.name==null?null:l.name.toLowerCase();
 const c=[...document.querySelectorAll('*')].filter(e=>role(e)===l.role&&(w===null||name(e).toLowerCase().includes(w)));
 if(w!==null)c.sort((a,b)=>(name(b).toLowerCase()===w)-(name(a).toLowerCase()===w));
 return c.find(vis)||c[0]||null}
if(l.text!==undefined){const w=l.text.toLowerCase();
 const c=[...document.querySelectorAll('body *')].filter(e=>vis(e)&&(e.innerText||'').toLowerCase().includes(w));
 return c.filter(e=>![...e.children].some(ch=>c.includes(ch)))[0]||null}
return null}"#;

fn find_call(locator: &Locator) -> String {
    format!("({FIND_FN})({})", locator.to_json())
}

// ---------------------------------------------------------------------------
// Image helpers and the encoder
// ---------------------------------------------------------------------------

/// Pixel size of a PNG or JPEG from its header bytes.
///
/// ```
/// use cdp_journey::record::image_dimensions;
/// let mut png = vec![0x89, b'P', b'N', b'G', 13, 10, 26, 10, 0, 0, 0, 13, b'I', b'H', b'D', b'R'];
/// png.extend_from_slice(&2400u32.to_be_bytes());
/// png.extend_from_slice(&1350u32.to_be_bytes());
/// assert_eq!(image_dimensions(&png), Some((2400, 1350)));
/// assert_eq!(image_dimensions(b"nope"), None);
/// ```
pub fn image_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() >= 24 && bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        let w = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
        let h = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
        return Some((w, h));
    }
    if bytes.starts_with(&[0xFF, 0xD8]) {
        let mut i = 2;
        while i + 9 < bytes.len() {
            if bytes[i] != 0xFF {
                i += 1;
                continue;
            }
            let marker = bytes[i + 1];
            if marker == 0xFF {
                i += 1;
                continue;
            }
            let len = usize::from(u16::from_be_bytes([bytes[i + 2], bytes[i + 3]]));
            if (0xC0..=0xCF).contains(&marker) && !matches!(marker, 0xC4 | 0xC8 | 0xCC) {
                let h = u32::from(u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]));
                let w = u32::from(u16::from_be_bytes([bytes[i + 7], bytes[i + 8]]));
                return Some((w, h));
            }
            i += 2 + len;
        }
    }
    None
}

/// One kept frame and how long it is shown, in seconds.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    /// Frame file name inside the frames directory.
    pub file: String,
    /// Seconds on screen.
    pub duration: f64,
}

/// Turn `(timeline t, file)` pairs and the capture length into per-frame
/// durations: each frame is shown until the next one's timestamp, the last until
/// `end`. Zero-length frames are dropped.
///
/// ```
/// use cdp_journey::record::durations;
/// let shown = durations(&[(0.0, "a".into()), (0.5, "b".into()), (0.5, "c".into())], 1.25);
/// assert_eq!(shown.len(), 2);
/// assert_eq!(shown[0].duration, 0.5);
/// assert_eq!(shown[1].file, "c");
/// assert_eq!(shown[1].duration, 0.75);
/// ```
pub fn durations(frames: &[(f64, String)], end: f64) -> Vec<Shown> {
    let mut shown = Vec::new();
    for (i, (t, file)) in frames.iter().enumerate() {
        let next = frames.get(i + 1).map_or(end, |f| f.0);
        let duration = next - t;
        if duration > 1e-6 {
            shown.push(Shown {
                file: file.clone(),
                duration,
            });
        }
    }
    shown
}

/// The ffmpeg concat-demuxer list for `shown` (the last file is repeated
/// without a duration, otherwise ffmpeg ignores the final duration).
///
/// ```
/// use cdp_journey::record::{concat_list, Shown};
/// let list = concat_list(&[Shown { file: "f1.png".into(), duration: 0.25 }]);
/// assert_eq!(list, "ffconcat version 1.0\nfile 'f1.png'\nduration 0.250000\nfile 'f1.png'\n");
/// ```
pub fn concat_list(shown: &[Shown]) -> String {
    let mut out = String::from("ffconcat version 1.0\n");
    for s in shown {
        out.push_str(&format!("file '{}'\nduration {:.6}\n", s.file, s.duration));
    }
    if let Some(last) = shown.last() {
        out.push_str(&format!("file '{}'\n", last.file));
    }
    out
}

/// Encode `shown` (files in `dir`) into `out` at constant `fps`: H.264 CRF 15,
/// yuv420p, even dimensions, bt709 tagged, `+faststart`.
pub fn encode(dir: &Path, shown: &[Shown], fps: u32, jpeg: bool, out: &Path) -> Result<(), String> {
    if shown.is_empty() {
        return Err("no frames were kept; nothing to encode".into());
    }
    let list = dir.join("frames.ffconcat");
    fs::write(&list, concat_list(shown)).map_err(|e| format!("write {}: {e}", list.display()))?;
    let range_in = if jpeg {
        ":in_range=pc:in_color_matrix=bt601"
    } else {
        ""
    };
    let filter = format!(
        "fps={fps},scale=trunc(iw/2)*2:trunc(ih/2)*2:flags=lanczos{range_in}:out_range=tv:out_color_matrix=bt709,format=yuv420p"
    );
    // The demuxer pads the final frame, so the stream is cut to the exact total.
    let total: f64 = shown.iter().map(|s| s.duration).sum();
    let output = Command::new("ffmpeg")
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-f",
            "concat",
            "-safe",
            "0",
            "-i",
        ])
        .arg(&list)
        .args([
            "-vf", &filter, "-c:v", "libx264", "-preset", "medium", "-crf", "15",
        ])
        .args([
            "-colorspace",
            "bt709",
            "-color_primaries",
            "bt709",
            "-color_trc",
            "bt709",
        ])
        .args([
            "-color_range",
            "tv",
            "-movflags",
            "+faststart",
            "-an",
            "-t",
            &format!("{total:.6}"),
        ])
        .arg(out)
        .output()
        .map_err(|e| format!("cannot run ffmpeg: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "ffmpeg failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(())
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    Ok(Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

// ---------------------------------------------------------------------------
// Capture threads
// ---------------------------------------------------------------------------

#[derive(Default)]
struct Shared {
    paused: AtomicBool,
    inflight: AtomicBool,
    stop: AtomicBool,
    /// Raw stamps of every frame captured so far, in order.
    stamps: Mutex<Vec<f64>>,
}

impl Shared {
    fn count(&self) -> usize {
        self.stamps.lock().map_or(0, |s| s.len())
    }
    fn last(&self) -> Option<f64> {
        self.stamps.lock().ok().and_then(|s| s.last().copied())
    }
}

type RawFrame = (usize, f64, String);

fn capture_screenshots(
    cdp: &Mux,
    t0: Instant,
    shared: &Shared,
    tx: &mpsc::Sender<RawFrame>,
    format: FrameFormat,
) -> Result<(), String> {
    let params = match format {
        FrameFormat::Png => {
            json!({"format": "png", "captureBeyondViewport": false, "optimizeForSpeed": true})
        }
        FrameFormat::Jpeg => {
            json!({"format": "jpeg", "quality": 92, "captureBeyondViewport": false, "optimizeForSpeed": true})
        }
    };
    let mut n = 0;
    while !shared.stop.load(Ordering::SeqCst) {
        if shared.paused.load(Ordering::SeqCst) {
            thread::sleep(Duration::from_millis(10));
            continue;
        }
        let a = t0.elapsed().as_secs_f64();
        shared.inflight.store(true, Ordering::SeqCst);
        let result = cdp.call("Page.captureScreenshot", params.clone());
        shared.inflight.store(false, Ordering::SeqCst);
        let result = result?;
        let b = t0.elapsed().as_secs_f64();
        let data = result["data"]
            .as_str()
            .ok_or("captureScreenshot returned no data")?;
        let stamp = (a + b) / 2.0;
        tx.send((n, stamp, data.to_owned()))
            .map_err(|_| "frame writer stopped")?;
        if let Ok(mut s) = shared.stamps.lock() {
            s.push(stamp);
        }
        n += 1;
    }
    Ok(())
}

fn capture_screencast(
    cdp: &Mux,
    t0: Instant,
    shared: &Shared,
    tx: &mpsc::Sender<RawFrame>,
    size: (u32, u32),
) -> Result<(), String> {
    let frames = cdp.subscribe("Page.screencastFrame");
    cdp.call(
        "Page.startScreencast",
        json!({"format": "jpeg", "quality": 92, "maxWidth": size.0, "maxHeight": size.1, "everyNthFrame": 1}),
    )?;
    let mut anchor: Option<(f64, f64)> = None;
    let mut n = 0;
    while !shared.stop.load(Ordering::SeqCst) {
        let Ok(params) = frames.recv_timeout(Duration::from_millis(100)) else {
            continue;
        };
        let event = Frame { params };
        let arrival = t0.elapsed().as_secs_f64();
        let mono = event.params["metadata"]["monotonicTimestamp"].as_f64();
        let stamp = match (mono, anchor) {
            (Some(m), Some((am, ar))) => ar + (m - am),
            (Some(m), None) => {
                anchor = Some((m, arrival));
                arrival
            }
            (None, _) => arrival,
        };
        let session = event.params["sessionId"]
            .as_i64()
            .ok_or("screencast frame without sessionId")?;
        cdp.call("Page.screencastFrameAck", json!({"sessionId": session}))?;
        let data = event.params["data"]
            .as_str()
            .ok_or("screencast frame without data")?;
        tx.send((n, stamp, data.to_owned()))
            .map_err(|_| "frame writer stopped")?;
        if let Ok(mut s) = shared.stamps.lock() {
            s.push(stamp);
        }
        n += 1;
    }
    let _ = cdp.call("Page.stopScreencast", json!({}));
    Ok(())
}

struct Frame {
    params: Value,
}

/// Frames on the cut timeline. A frame taken inside a cut is dropped, except the last one of
/// each cut, which is shown from the cut's end: a screencast sends no new frame for a page
/// that then stays still, so without it the picture before the cut would stay on screen.
fn keep_frames(frames: &[(f64, String)], timeline: &Timeline) -> Vec<(f64, String)> {
    let mut kept: Vec<(f64, String)> = Vec::new();
    let mut held: Option<(f64, &String)> = None;
    for (raw, file) in frames {
        if let Some(t) = timeline.map(*raw) {
            if let Some((end, file)) = held.take()
                && timeline.at(end) < t
            {
                kept.push((timeline.at(end), file.clone()));
            }
            kept.push((t, file.clone()));
        } else if let Some((_, end, _)) = timeline.cuts.iter().find(|(a, b, _)| raw >= a && raw < b)
        {
            held = Some((*end, file));
        }
    }
    if let Some((end, file)) = held {
        kept.push((timeline.at(end), file.clone()));
    }
    kept
}

struct Written {
    frames: Vec<(f64, String)>,
    size: Option<(u32, u32)>,
}

fn write_frames(rx: &mpsc::Receiver<RawFrame>, dir: &Path, ext: &str) -> Result<Written, String> {
    let mut frames = Vec::new();
    let mut size = None;
    while let Ok((n, stamp, data)) = rx.recv() {
        let bytes = data_encoding::BASE64
            .decode(data.as_bytes())
            .map_err(|e| format!("frame {n} is not base64: {e}"))?;
        if size.is_none() {
            size = image_dimensions(&bytes);
        }
        let name = format!("f{n:06}.{ext}");
        fs::write(dir.join(&name), bytes).map_err(|e| format!("write frame {name}: {e}"))?;
        frames.push((stamp, name));
    }
    Ok(Written { frames, size })
}

// ---------------------------------------------------------------------------
// Tab ownership
// ---------------------------------------------------------------------------

/// Owns the recording tab and closes it on drop (error, panic or success).
struct TabGuard {
    base: String,
    id: String,
    browser: Option<Cdp>,
    /// The recording's own browser context (no cookies, no storage, no sign-ins).
    context: String,
    keep: bool,
}

impl Drop for TabGuard {
    fn drop(&mut self) {
        if self.keep {
            return;
        }
        let closed = self.browser.as_mut().is_some_and(|b| {
            b.call("Target.closeTarget", json!({"targetId": self.id}))
                .is_ok()
        });
        if !closed {
            let _ = cdp::http_get(&format!(
                "{}/json/close/{}",
                self.base.trim_end_matches('/'),
                self.id
            ));
        }
        if let Some(b) = self.browser.as_mut() {
            let _ = b.call(
                "Target.disposeBrowserContext",
                json!({"browserContextId": self.context}),
            );
        }
    }
}

/// Refuses, at the network layer, every request the tab makes to an origin that is not
/// allowed: navigations, redirects, subresources and in-process frames. The page check in
/// [`Actor::check_page_origin`] sees only where the tab ended up; this stops the request
/// from being sent at all.
struct RequestGuard {
    stop: Arc<AtomicBool>,
    blocked: Arc<Mutex<Vec<String>>>,
}

impl Drop for RequestGuard {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

/// Whether the tab may request `url`. Local schemes carry no network request.
fn request_allowed(url: &str, allow: &[String]) -> bool {
    ["data:", "blob:", "about:"]
        .iter()
        .any(|p| url.starts_with(p))
        || check_origin(url, allow).is_ok()
}

/// The origin of `url` for the blocked-request record, never the full URL.
fn origin_only(url: &str) -> String {
    url::Url::parse(url).map_or_else(
        |_| "unparseable".to_owned(),
        |u| match u.origin() {
            url::Origin::Tuple(..) => u.origin().ascii_serialization(),
            url::Origin::Opaque(_) => format!("{}:", u.scheme()),
        },
    )
}

impl RequestGuard {
    fn start(page: &Mux, allow: &[String]) -> Result<Self, String> {
        let paused = page.subscribe("Fetch.requestPaused");
        page.call("Fetch.enable", json!({"patterns": [{"urlPattern": "*"}]}))?;
        let stop = Arc::new(AtomicBool::new(false));
        let blocked = Arc::new(Mutex::new(Vec::new()));
        let (page, allow) = (page.clone(), allow.to_vec());
        let (thread_stop, thread_blocked) = (Arc::clone(&stop), Arc::clone(&blocked));
        thread::spawn(move || {
            while !thread_stop.load(Ordering::SeqCst) {
                let Ok(params) = paused.recv_timeout(Duration::from_millis(100)) else {
                    continue;
                };
                let Some(id) = params["requestId"].as_str() else {
                    continue;
                };
                let url = params["request"]["url"].as_str().unwrap_or("");
                let answer = if request_allowed(url, &allow) {
                    page.call("Fetch.continueRequest", json!({"requestId": id}))
                } else {
                    if let Ok(mut list) = thread_blocked.lock() {
                        let origin = origin_only(url);
                        if !list.contains(&origin) {
                            list.push(origin);
                        }
                    }
                    page.call(
                        "Fetch.failRequest",
                        json!({"requestId": id, "errorReason": "BlockedByClient"}),
                    )
                };
                if answer.is_err() {
                    break;
                }
            }
        });
        Ok(Self { stop, blocked })
    }

    fn blocked(&self) -> Vec<String> {
        self.blocked.lock().map(|l| l.clone()).unwrap_or_default()
    }
}

struct FramesDir(PathBuf);

impl Drop for FramesDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn page_count(base: &str) -> Result<usize, String> {
    let list: Value = serde_json::from_str(&cdp::http_get(&format!(
        "{}/json/list",
        base.trim_end_matches('/')
    ))?)
    .map_err(|e| format!("bad /json/list: {e}"))?;
    Ok(list
        .as_array()
        .map_or(0, |a| a.iter().filter(|t| t["type"] == "page").count()))
}

// ---------------------------------------------------------------------------
// The actor
// ---------------------------------------------------------------------------

fn ease(p: f64) -> f64 {
    if p < 0.5 {
        4.0 * p * p * p
    } else {
        1.0 - (-2.0 * p + 2.0).powi(3) / 2.0
    }
}

fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

struct Actor<'a> {
    page: Mux,
    journey: &'a Journey,
    allow: &'a [String],
    t0: Instant,
    shared: Arc<Shared>,
    mode: Mode,
    timeline: Timeline,
    cursor: (f64, f64),
    rng: u32,
    marks: Vec<Value>,
    log: Vec<Value>,
}

impl Actor<'_> {
    fn now(&self) -> f64 {
        self.t0.elapsed().as_secs_f64()
    }

    fn eval(&self, expression: &str) -> Result<Value, String> {
        let r = self.page.call(
            "Runtime.evaluate",
            json!({"expression": expression, "returnByValue": true, "awaitPromise": true}),
        )?;
        if let Some(ex) = r.get("exceptionDetails") {
            let text = ex["exception"]["description"]
                .as_str()
                .or_else(|| ex["text"].as_str())
                .unwrap_or("script error");
            return Err(format!("page script failed: {text}"));
        }
        Ok(r["result"]["value"].clone())
    }

    fn holds(&self, wait: &Wait) -> Result<bool, String> {
        let expr = match wait {
            Wait::Visible(loc) => format!(
                "(()=>{{try{{const e={};if(!e)return false;const r=e.getBoundingClientRect(),s=getComputedStyle(e);\
return r.width>0&&r.height>0&&s.visibility!=='hidden'&&s.display!=='none'}}catch(x){{return false}}}})()",
                find_call(loc)
            ),
            Wait::Expression(e) => {
                format!("(()=>{{try{{return !!({e})}}catch(x){{return false}}}})()")
            }
        };
        Ok(self.eval(&expr)?.as_bool().unwrap_or(false))
    }

    fn wait_until(&mut self, wait: &Wait, max_ms: u64) -> Result<(), String> {
        let start = Instant::now();
        loop {
            if self.holds(wait)? {
                return Ok(());
            }
            if start.elapsed() >= Duration::from_millis(max_ms) {
                return Err(format!(
                    "timed out after {max_ms} ms waiting for {}",
                    wait.describe()
                ));
            }
            thread::sleep(Duration::from_millis(100));
        }
    }

    fn rect_of(&mut self, locator: &Locator) -> Result<Rect, String> {
        let expr = format!(
            "(()=>{{const e={};if(!e)return null;const r=e.getBoundingClientRect();\
return {{x:r.x,y:r.y,width:r.width,height:r.height}}}})()",
            find_call(locator)
        );
        let v = self.eval(&expr)?;
        if v.is_null() {
            return Err(format!("no element matches {}", locator.describe()));
        }
        let f = |k: &str| v[k].as_f64().unwrap_or(0.0);
        Ok(Rect {
            x: f("x"),
            y: f("y"),
            width: f("width"),
            height: f("height"),
        })
    }

    fn check_page_origin(&mut self) -> Result<(), String> {
        let href = self.eval("location.href")?;
        check_origin(href.as_str().unwrap_or(""), self.allow)
            .map(|_| ())
            .map_err(|e| format!("the page left the allowed origins: {e}"))
    }

    fn navigate(&mut self, url: &str, max_ms: u64) -> Result<(), String> {
        let loaded = self.page.subscribe("Page.loadEventFired");
        let r = self.page.call("Page.navigate", json!({"url": url}))?;
        if let Some(err) = r["errorText"].as_str() {
            return Err(format!("navigation to {url} failed: {err}"));
        }
        if r.get("loaderId").is_none() {
            return Ok(()); // same-document navigation: no load event
        }
        match loaded.recv_timeout(Duration::from_millis(max_ms)) {
            Ok(_) => self.check_page_origin(),
            Err(_) => Err(format!("{url} did not finish loading within {max_ms} ms")),
        }
    }

    fn mouse(&mut self, kind: &str, x: f64, y: f64, pressed: bool) -> Result<(), String> {
        let mut p = json!({"type": kind, "x": x, "y": y, "button": "none"});
        if kind != "mouseMoved" {
            p["button"] = json!("left");
            p["clickCount"] = json!(1);
        }
        p["buttons"] = json!(i32::from(pressed));
        self.page.call("Input.dispatchMouseEvent", p).map(|_| ())
    }

    fn move_mouse(&mut self, to: (f64, f64), duration_ms: u64) -> Result<(), String> {
        let (sx, sy) = self.cursor;
        let start = Instant::now();
        let total = (duration_ms as f64 / 1000.0).max(1e-3);
        loop {
            let p = (start.elapsed().as_secs_f64() / total).min(1.0);
            let e = ease(p);
            self.mouse(
                "mouseMoved",
                sx + (to.0 - sx) * e,
                sy + (to.1 - sy) * e,
                false,
            )?;
            self.cursor = (sx + (to.0 - sx) * e, sy + (to.1 - sy) * e);
            if p >= 1.0 {
                return Ok(());
            }
            thread::sleep(Duration::from_millis(10));
        }
    }

    fn scroll_to(&mut self, locator: &Locator, duration_ms: u64) -> Result<(), String> {
        let expr = format!(
            r#"(async()=>{{const e={find};if(!e)return'missing';
const sp=(n)=>{{for(let p=n.parentElement;p;p=p.parentElement){{const o=getComputedStyle(p).overflowY;
 if((o==='auto'||o==='scroll')&&p.scrollHeight>p.clientHeight)return p}}return document.scrollingElement}};
const c=sp(e),root=c===document.scrollingElement;
const r=e.getBoundingClientRect(),top=root?0:c.getBoundingClientRect().top,vh=root?innerHeight:c.clientHeight;
const lead=r.height>vh*0.7?vh*0.08:vh*0.2;
const to=Math.max(0,Math.min(c.scrollHeight-vh,c.scrollTop+(r.top-top)-lead)),from=c.scrollTop,dur={dur};
const t0=performance.now();
await new Promise(res=>{{const f=(t)=>{{const p=Math.min(1,(t-t0)/Math.max(1,dur));
 const k=p<0.5?4*p*p*p:1-Math.pow(-2*p+2,3)/2;c.scrollTop=from+(to-from)*k;
 if(p<1)requestAnimationFrame(f);else res()}};requestAnimationFrame(f)}});return'ok'}})()"#,
            find = find_call(locator),
            dur = duration_ms
        );
        match self.eval(&expr)?.as_str() {
            Some("ok") => Ok(()),
            _ => Err(format!("no element matches {}", locator.describe())),
        }
    }

    /// Bring the element on screen, move the cursor to its centre and verify it
    /// is not covered. Returns the centre.
    fn approach(&mut self, locator: &Locator, duration_ms: u64) -> Result<(f64, f64), String> {
        let mut rect = self.rect_of(locator)?;
        let vp = self.journey.viewport;
        if rect.y < 0.0 || rect.y + rect.height > f64::from(vp.height) {
            self.scroll_to(locator, 700)?;
            thread::sleep(Duration::from_millis(100));
            rect = self.rect_of(locator)?;
        }
        let target = (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
        self.move_mouse(target, duration_ms)?;
        let expr = format!(
            "(()=>{{const e={};const h=document.elementFromPoint({},{});\
return !!e&&!!h&&(e===h||e.contains(h)||h.contains(e))}})()",
            find_call(locator),
            target.0,
            target.1
        );
        if !self.eval(&expr)?.as_bool().unwrap_or(false) {
            return Err(format!(
                "{} is covered by another element at its centre",
                locator.describe()
            ));
        }
        Ok(target)
    }

    fn click(&mut self, locator: &Locator, duration_ms: u64) -> Result<(), String> {
        let (x, y) = self.approach(locator, duration_ms)?;
        // A screenshot in flight on the emulated session makes Chrome scale the
        // coordinates of button events by the device scale factor (mouse moves are
        // unaffected), so the capturer is held off for the press and release.
        self.shared.paused.store(true, Ordering::SeqCst);
        while self.shared.inflight.load(Ordering::SeqCst) {
            thread::sleep(Duration::from_millis(5));
        }
        let pressed = self.mouse("mousePressed", x, y, true);
        thread::sleep(Duration::from_millis(90));
        let released = self.mouse("mouseReleased", x, y, false);
        self.shared.paused.store(false, Ordering::SeqCst);
        pressed.and(released)
    }

    fn type_text(&mut self, locator: &Locator, text: &str, step: usize) -> Result<(), String> {
        self.click(locator, 500)?;
        thread::sleep(Duration::from_millis(200));
        self.rng = self.rng.wrapping_add(step as u32);
        for ch in text.chars() {
            let s = ch.to_string();
            let (code, vk, typed) = if ch == '\n' {
                ("Enter".to_owned(), 13, "\r".to_owned())
            } else {
                (s.clone(), 0, s.clone())
            };
            let mut down =
                json!({"type": "keyDown", "key": code, "text": typed, "unmodifiedText": typed});
            if vk != 0 {
                down["windowsVirtualKeyCode"] = json!(vk);
            }
            self.page.call("Input.dispatchKeyEvent", down)?;
            self.page.call(
                "Input.dispatchKeyEvent",
                json!({"type": "keyUp", "key": code}),
            )?;
            let (next, r) = mulberry32(self.rng);
            self.rng = next;
            thread::sleep(Duration::from_millis(45 + (r * 75.0) as u64));
        }
        thread::sleep(Duration::from_millis(200));
        Ok(())
    }

    /// Stop keeping frames, run `body`, resume, and record the removed time.
    fn cut<F>(&mut self, reason: &str, body: F) -> Result<(), String>
    where
        F: FnOnce(&mut Self) -> Result<(), String>,
    {
        let start = self.now();
        self.shared.paused.store(true, Ordering::SeqCst);
        let result = body(self);
        let end = self.now();
        self.shared.paused.store(false, Ordering::SeqCst);
        result?;
        self.timeline.cuts.push((start, end, reason.to_owned()));
        if self.mode == Mode::Screenshot {
            let deadline = Instant::now() + Duration::from_secs(10);
            while self.shared.last().is_none_or(|s| s < end) {
                if Instant::now() > deadline {
                    return Err("no fresh frame arrived after the cut".into());
                }
                thread::sleep(Duration::from_millis(10));
            }
        }
        Ok(())
    }

    fn run_step(&mut self, action: &Action, index: usize) -> Result<String, String> {
        // Journey script runs in the page from here on, so the page must still be one we may
        // record. A click or a redirect in the previous step could have moved it.
        self.check_page_origin()?;
        match action {
            Action::Mark { id, target, hold } => {
                let vp = self.journey.viewport;
                let rect = match target {
                    Target::Viewport => Rect::viewport(&vp),
                    Target::Element { locator, pad } => {
                        self.rect_of(locator)?.padded_clamped(*pad, &vp)
                    }
                };
                let t = self.timeline.at(self.now());
                let seconds = hold.seconds();
                self.marks.push(json!({
                    "id": id, "t": round3(t),
                    "box": {"x": round3(rect.x), "y": round3(rect.y), "width": round3(rect.width), "height": round3(rect.height)},
                    "hold": round3(seconds),
                }));
                thread::sleep(Duration::from_secs_f64(seconds));
                Ok(match hold {
                    Hold::Ms(ms) => format!("mark {id}, hold {ms} ms"),
                    Hold::Narration(_) => format!("mark {id}, hold {seconds:.2} s from narration"),
                })
            }
            Action::Click {
                locator,
                after_ms,
                duration_ms,
            } => {
                self.click(locator, *duration_ms)?;
                thread::sleep(Duration::from_millis(*after_ms));
                Ok(format!("click {}", locator.describe()))
            }
            Action::SkipUntil { wait, max_ms } => {
                self.cut("skip_until", |a| a.wait_until(wait, *max_ms))?;
                Ok(format!("skipped until {}", wait.describe()))
            }
            Action::Goto {
                url,
                ready,
                ready_max_ms,
                settle_ms,
            } => {
                let current = self.eval("location.href")?;
                let full = resolve_url(current.as_str().unwrap_or(&self.journey.url), url);
                check_origin(&full, self.allow)?;
                let (ready, ready_max, settle) = (ready.clone(), *ready_max_ms, *settle_ms);
                self.cut("goto", |a| {
                    a.navigate(&full, ready_max)?;
                    if let Some(w) = &ready {
                        a.wait_until(w, ready_max)?;
                    }
                    thread::sleep(Duration::from_millis(settle));
                    let (x, y) = a.cursor;
                    a.mouse("mouseMoved", x, y, false)
                })?;
                Ok(format!("goto {url}"))
            }
            Action::ScrollTo {
                locator,
                duration_ms,
            } => {
                self.scroll_to(locator, *duration_ms)?;
                Ok(format!("scrolled to {}", locator.describe()))
            }
            Action::Type { locator, text } => {
                self.type_text(locator, text, index)?;
                Ok(format!(
                    "typed {} characters into {}",
                    text.chars().count(),
                    locator.describe()
                ))
            }
            Action::WaitFor { wait, max_ms } => {
                self.wait_until(wait, *max_ms)?;
                Ok(format!("waited for {}", wait.describe()))
            }
            Action::MoveTo {
                locator,
                duration_ms,
            } => {
                self.approach(locator, *duration_ms)?;
                Ok(format!("moved to {}", locator.describe()))
            }
        }
    }
}

/// Apply the viewport size, device scale factor and colour scheme to one session.
fn emulate(cdp: &Mux, journey: &Journey) -> Result<(), String> {
    let vp = journey.viewport;
    cdp.call(
        "Emulation.setDeviceMetricsOverride",
        json!({"width": vp.width, "height": vp.height, "deviceScaleFactor": vp.scale, "mobile": false}),
    )?;
    cdp.call(
        "Emulation.setEmulatedMedia",
        json!({"features": [{"name": "prefers-color-scheme", "value": journey.color_scheme.as_str()}]}),
    )
    .map(|_| ())
}

// ---------------------------------------------------------------------------
// Orchestration
// ---------------------------------------------------------------------------

/// Record the journey described by `opts` and write its three outputs.
///
/// Refuses non-local URLs, unsafe paths and colliding
/// [`Options::extra_receipt_fields`] before touching the browser. The recording
/// tab and its context are closed on every path unless `keep_tab`, and no other
/// tab is touched.
/// `capture.mp4` is encoded beside its final name and moved in only when whole,
/// so a failed run leaves an earlier recording in place.
///
/// Errors are one-line messages; a step failure reads `step N (kind): …`.
pub fn run(opts: &Options) -> Result<Report, String> {
    check_extra_fields(&opts.extra_receipt_fields)?;
    let root = Root::new(&opts.root)?;
    let journey_path = root.resolve(&opts.journey)?;
    let out_dir = root.resolve(&opts.output)?;
    let journey_text = fs::read_to_string(&journey_path)
        .map_err(|e| format!("read {}: {e}", journey_path.display()))?;
    let journey = Journey::parse(&journey_text)?;
    let url_origin = check_origin(&journey.url, &opts.allow_origins)?;
    for (i, step) in journey.steps.iter().enumerate() {
        if let Action::Goto { url, .. } = step
            && url.contains("://")
        {
            check_origin(url, &opts.allow_origins)
                .map_err(|e| format!("step {} (goto): {e}", i + 1))?;
        }
    }
    let journey_sha = format!("{:x}", Sha256::digest(journey_text.as_bytes()));
    fs::create_dir_all(&out_dir).map_err(|e| format!("create {}: {e}", out_dir.display()))?;
    let frames_dir = FramesDir(out_dir.join(".frames"));
    fs::create_dir_all(&frames_dir.0).map_err(|e| e.to_string())?;

    let base = opts.cdp.trim_end_matches('/').to_owned();
    let version: Value = serde_json::from_str(&cdp::http_get(&format!("{base}/json/version"))?)
        .map_err(|e| format!("bad /json/version: {e}"))?;
    let browser_ws = version["webSocketDebuggerUrl"]
        .as_str()
        .ok_or("no webSocketDebuggerUrl")?;
    let pages_before = page_count(&base)?;
    let mut browser = Cdp::connect(browser_ws)?;
    // A context of its own: the tab shares no cookies, storage or sign-ins with the operator's
    // browser, and the context goes when this connection does, even on a kill.
    let context = browser.call(
        "Target.createBrowserContext",
        // A kept tab must outlive this connection; otherwise the context, and the tab with
        // it, goes when the connection does (also on a kill).
        json!({"disposeOnDetach": !opts.keep_tab}),
    )?["browserContextId"]
        .as_str()
        .ok_or("createBrowserContext returned no browserContextId")?
        .to_owned();
    let target = browser.call(
        "Target.createTarget",
        json!({"url": "about:blank", "browserContextId": context}),
    )?;
    let target_id = target["targetId"]
        .as_str()
        .ok_or("createTarget returned no targetId")?
        .to_owned();
    let _tab = TabGuard {
        base: base.clone(),
        id: target_id.clone(),
        browser: Some(browser),
        context,
        keep: opts.keep_tab,
    };
    eprintln!("journey-record: tab {target_id} opened ({pages_before} page tabs before)");

    let ws_url = cdp::page_ws_url(&base, &target_id)?;
    // One session for input and capture: emulation is per session and scales its input.
    let page = Mux::connect(&ws_url)?;
    let vp = journey.viewport;
    page.call("Page.enable", json!({}))?;
    let guard = RequestGuard::start(&page, &opts.allow_origins)?;
    emulate(&page, &journey)?;
    page.call(
        "Page.addScriptToEvaluateOnNewDocument",
        json!({"source": prng_script(journey.seed)}),
    )?;
    page.call(
        "Page.addScriptToEvaluateOnNewDocument",
        json!({"source": CURSOR_SCRIPT}),
    )?;
    page.call("Page.bringToFront", json!({}))?;

    let t0 = Instant::now();
    let shared = Arc::new(Shared::default());
    let mut actor = Actor {
        page,
        journey: &journey,
        allow: &opts.allow_origins,
        t0,
        shared: Arc::clone(&shared),
        mode: opts.mode,
        timeline: Timeline::default(),
        cursor: (f64::from(vp.width) * 0.5, f64::from(vp.height) * 0.55),
        rng: journey.seed,
        marks: Vec::new(),
        log: Vec::new(),
    };
    actor.navigate(&journey.url, journey.ready_max_ms)?;
    actor
        .wait_until(&journey.ready, journey.ready_max_ms)
        .map_err(|e| format!("ready: {e}"))?;
    thread::sleep(Duration::from_millis(journey.settle_ms));
    let (cx, cy) = actor.cursor;
    actor.mouse("mouseMoved", cx, cy, false)?;

    // Start the capturer on its own connection, then the frame writer.
    let capture_cdp = actor.page.clone();
    // The capturer sets no emulation of its own (two overrides double-scale input
    // coordinates); its screenshots ask for the scale through `clip` instead.
    let (tx, rx) = mpsc::channel::<RawFrame>();
    let ext = if opts.mode == Mode::Screencast {
        "jpg"
    } else {
        opts.format.ext()
    };
    let writer_dir = frames_dir.0.clone();
    let writer = thread::spawn(move || write_frames(&rx, &writer_dir, ext));
    let cap_shared = Arc::clone(&shared);
    let (mode, format) = (opts.mode, opts.format);
    let screencast_size = (
        (f64::from(vp.width) * vp.scale).round() as u32,
        (f64::from(vp.height) * vp.scale).round() as u32,
    );
    let capturer = thread::spawn(move || match mode {
        Mode::Screenshot => capture_screenshots(&capture_cdp, t0, &cap_shared, &tx, format),
        Mode::Screencast => capture_screencast(&capture_cdp, t0, &cap_shared, &tx, screencast_size),
    });

    let steps_result = (|| -> Result<(), String> {
        let deadline = Instant::now() + Duration::from_secs(15);
        while shared.count() == 0 {
            if Instant::now() > deadline || capturer.is_finished() {
                return Err("the capturer produced no first frame".into());
            }
            thread::sleep(Duration::from_millis(10));
        }
        actor.timeline.origin = shared.stamps.lock().map_err(|_| "poisoned")?[0];
        for (i, action) in journey.steps.iter().enumerate() {
            let started = actor.now();
            let detail = actor
                .run_step(action, i)
                .map_err(|e| format!("step {} ({}): {e}", i + 1, action.kind()))?;
            let ended = actor.now();
            eprintln!("journey-record: step {} {detail}", i + 1);
            let (ts, te) = (actor.timeline.at(started), actor.timeline.at(ended));
            actor.log.push(json!({
                "step": i + 1, "kind": action.kind(), "detail": detail,
                "raw_start": round3(started), "raw_end": round3(ended),
                "t_start": round3(ts), "t_end": round3(te),
            }));
        }
        Ok(())
    })();
    let end_raw = actor.now();
    shared.stop.store(true, Ordering::SeqCst);
    let capture_result = capturer
        .join()
        .map_err(|_| "the capturer thread panicked".to_owned())?;
    let written = writer
        .join()
        .map_err(|_| "the frame writer panicked".to_owned())??;
    steps_result?;
    capture_result?;

    // Timeline, durations, encode.
    let timeline = actor.timeline.clone();
    let polled = written.frames.len();
    let kept = keep_frames(&written.frames, &timeline);
    let duration = timeline.at(end_raw);
    let shown = durations(&kept, duration);
    let size = written.size.ok_or("no frame dimensions could be read")?;
    // Encode beside the final name and move it in only once it is whole, so a failed
    // encode never leaves a truncated capture next to an older events file.
    let capture_path = out_dir.join("capture.mp4");
    let events_path = out_dir.join("events.json");
    let partial = out_dir.join(".capture.partial.mp4");
    if let Err(e) = encode(
        &frames_dir.0,
        &shown,
        opts.fps,
        opts.mode == Mode::Screencast || opts.format == FrameFormat::Jpeg,
        &partial,
    ) {
        let _ = fs::remove_file(&partial);
        return Err(e);
    }
    match fs::remove_file(&events_path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            return Err(format!("replace events.json: {e}"));
        }
        _ => {}
    }
    fs::rename(&partial, &capture_path).map_err(|e| format!("write capture.mp4: {e}"))?;
    let poll_fps = if duration > 0.0 {
        kept.len() as f64 / duration
    } else {
        0.0
    };
    eprintln!(
        "journey-record: achieved capture rate {poll_fps:.2} frames/s ({} kept of {polled} captured, {duration:.1} s, frames {}x{})",
        kept.len(),
        size.0,
        size.1
    );

    let rel = |p: &Path| root.rel(p);
    let capture_rel = rel(&capture_path)?;
    let capture_sha = sha256_file(&capture_path)?;
    let cuts: Vec<Value> = timeline
        .cuts
        .iter()
        .map(|(a, b, reason)| json!({"t": round3(timeline.at(*a)), "removed": round3(b - a), "reason": reason}))
        .collect();
    let mode_name = if opts.mode == Mode::Screencast {
        "screencast"
    } else {
        "screenshot"
    };
    let events = json!({
        "schema": "journey-events/1",
        "viewport": {"width": vp.width, "height": vp.height, "scale": vp.scale},
        "capture": {"path": capture_rel, "sha256": capture_sha, "mode": mode_name, "fps": opts.fps,
                    "duration": round3(duration), "poll_fps": round3(poll_fps)},
        "marks": actor.marks,
        "cuts": cuts,
        "journey_sha256": journey_sha,
        "seed": journey.seed,
        "url_origin": url_origin,
        "blocked_origins": guard.blocked(),
    });
    fs::write(
        &events_path,
        serde_json::to_vec_pretty(&events).map_err(|e| e.to_string())?,
    )
    .map_err(|e| format!("write events.json: {e}"))?;

    let mut receipt = json!({
        "schema": "journey-receipt/1",
        "tool": "journey-record",
        "journey": rel(&journey_path)?,
        "journey_sha256": journey_sha,
        "browser": {"version": version["Browser"], "user_agent": version["User-Agent"]},
        "viewport": {"width": vp.width, "height": vp.height, "scale": vp.scale},
        "color_scheme": journey.color_scheme.as_str(),
        "seed": journey.seed,
        "mode": mode_name,
        "frame_format": if opts.mode == Mode::Screencast { "jpeg" } else { opts.format.ext() },
        "frame_size": {"width": size.0, "height": size.1},
        "fps": opts.fps,
        "frames_captured": polled,
        "frames_kept": kept.len(),
        "poll_fps": round3(poll_fps),
        "duration": round3(duration),
        "capture": {"path": capture_rel, "sha256": capture_sha},
        "events": rel(&events_path)?,
        "steps": actor.log,
        "page_tabs_before": pages_before,
        "tab_kept_open": opts.keep_tab,
        "isolated_browser_context": true,
        "blocked_origins": guard.blocked(),
    });
    if let Some(fields) = receipt.as_object_mut() {
        // Keys were checked against RECEIPT_FIELDS before recording started.
        fields.extend(opts.extra_receipt_fields.clone());
    }
    let receipt_path = out_dir.join("journey-receipt.json");
    fs::write(
        &receipt_path,
        serde_json::to_vec_pretty(&receipt).map_err(|e| e.to_string())?,
    )
    .map_err(|e| format!("write journey-receipt.json: {e}"))?;
    Ok(Report {
        capture: capture_rel,
        events: rel(&events_path)?,
        receipt: rel(&receipt_path)?,
        duration,
        poll_fps,
        frame_size: size,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_frame_inside_a_cut_shows_from_the_cut_end() {
        let tl = Timeline {
            origin: 0.0,
            cuts: vec![(2.0, 6.0, "goto".into())],
        };
        let f = |t: f64, n: &str| (t, n.to_owned());
        // Static page after the cut: the in-cut frame is the only picture of the new page.
        let frames = vec![f(0.0, "a"), f(1.0, "b"), f(3.0, "c"), f(5.0, "d")];
        assert_eq!(
            keep_frames(&frames, &tl),
            vec![f(0.0, "a"), f(1.0, "b"), f(2.0, "d")]
        );
        // A frame arrives after the cut: both are kept, in order.
        let frames = vec![f(1.0, "b"), f(5.0, "d"), f(6.5, "e")];
        assert_eq!(
            keep_frames(&frames, &tl),
            vec![f(1.0, "b"), f(2.0, "d"), f(2.5, "e")]
        );
    }

    #[test]
    fn only_allowed_origins_may_be_requested() {
        let allow = vec!["http://staging.example.com".to_owned()];
        for ok in [
            "http://app:4173/app.js",
            "data:image/png;base64,AA==",
            "blob:http://app:4173/1",
            "about:blank",
            "http://staging.example.com/x",
        ] {
            assert!(request_allowed(ok, &allow), "{ok}");
        }
        for bad in [
            "https://fonts.example.com/a.woff2",
            "http://example.com/",
            "http://134744072/",
            "file:///etc/passwd",
            "chrome://settings",
        ] {
            assert!(!request_allowed(bad, &allow), "{bad}");
        }
        assert_eq!(
            origin_only("https://mail.example.com/inbox?token=1"),
            "https://mail.example.com"
        );
    }

    #[test]
    fn durations_show_each_frame_until_the_next() {
        let frames = vec![
            (0.0, "a".to_owned()),
            (0.4, "b".to_owned()),
            (0.4, "dup".to_owned()),
            (1.0, "c".to_owned()),
        ];
        let shown = durations(&frames, 1.5);
        let files: Vec<_> = shown.iter().map(|s| s.file.as_str()).collect();
        assert_eq!(files, ["a", "dup", "c"]);
        let total: f64 = shown.iter().map(|s| s.duration).sum();
        assert!((total - 1.5).abs() < 1e-9);
    }

    #[test]
    fn jpeg_dimensions_are_read_from_the_sof_marker() {
        let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x04, 0x00, 0x00];
        jpeg.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x11, 0x08]);
        jpeg.extend_from_slice(&1350u16.to_be_bytes());
        jpeg.extend_from_slice(&2400u16.to_be_bytes());
        jpeg.extend_from_slice(&[0; 12]);
        assert_eq!(image_dimensions(&jpeg), Some((2400, 1350)));
    }

    #[test]
    fn the_page_prng_matches_the_rust_prng() {
        // The JS source is the same algorithm as mulberry32; the constants must agree.
        let js = prng_script(7);
        assert!(js.contains("let s=7>>>0") && js.contains("0x6D2B79F5") && js.contains("61|t"));
        assert!(
            CURSOR_SCRIPT.contains("pointer-events:none") && CURSOR_SCRIPT.contains("mousedown")
        );
    }

    fn have_ffmpeg() -> bool {
        Command::new("ffmpeg")
            .arg("-version")
            .output()
            .is_ok_and(|o| o.status.success())
    }

    fn probe(path: &Path, entries: &str) -> String {
        let out = Command::new("ffprobe")
            .args([
                "-v",
                "error",
                "-select_streams",
                "v:0",
                "-show_entries",
                entries,
                "-of",
                "csv=p=0",
            ])
            .arg(path)
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    }

    /// Uneven frame durations come out as a constant-rate, even-sized yuv420p H.264 stream.
    #[test]
    fn encode_produces_constant_rate_yuv420p() {
        if !have_ffmpeg() {
            eprintln!("skipped: ffmpeg is absent");
            return;
        }
        let dir = std::env::temp_dir().join(format!("journey-encode-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        for (i, colour) in ["red", "green", "blue"].iter().enumerate() {
            let status = Command::new("ffmpeg")
                .args([
                    "-v",
                    "error",
                    "-y",
                    "-f",
                    "lavfi",
                    "-i",
                    &format!("color=c={colour}:s=321x181:d=1"),
                    "-frames:v",
                    "1",
                ])
                .arg(dir.join(format!("f{i}.png")))
                .status()
                .unwrap();
            assert!(status.success());
        }
        let shown = vec![
            Shown {
                file: "f0.png".into(),
                duration: 0.30,
            },
            Shown {
                file: "f1.png".into(),
                duration: 1.10,
            },
            Shown {
                file: "f2.png".into(),
                duration: 0.60,
            },
        ];
        let out = dir.join("out.mp4");
        encode(&dir, &shown, 15, false, &out).unwrap();
        assert_eq!(
            probe(
                &out,
                "stream=width,height,pix_fmt,r_frame_rate,avg_frame_rate"
            ),
            "320,180,yuv420p,15/1,15/1"
        );
        let frames: f64 = probe(&out, "stream=nb_frames").parse().unwrap();
        assert!(
            (frames - 30.0).abs() <= 1.0,
            "{frames} frames for 2.0 s at 15 fps"
        );
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_non_local_journey_is_refused_before_any_browser_call() {
        let dir = std::env::temp_dir().join(format!("journey-refuse-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("j.json"),
            r#"{"schema":"journey/1","url":"https://example.com/","steps":[{"click":"a"}]}"#,
        )
        .unwrap();
        let opts = Options {
            root: dir.clone(),
            journey: "j.json".into(),
            output: "out".into(),
            cdp: "http://127.0.0.1:1".into(),
            fps: 15,
            keep_tab: false,
            mode: Mode::Screenshot,
            format: FrameFormat::Png,
            allow_origins: vec![],
            extra_receipt_fields: serde_json::Map::new(),
        };
        let err = run(&opts).unwrap_err();
        assert!(err.contains("only plain http"), "{err}");
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn colliding_extra_receipt_fields_are_refused_before_any_browser_call() {
        let dir = std::env::temp_dir().join(format!("journey-extra-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("j.json"),
            r#"{"schema":"journey/1","url":"http://localhost:1/","steps":[{"click":"a"}]}"#,
        )
        .unwrap();
        let mut opts = Options::new(&dir, "j.json", "out", "http://127.0.0.1:1");
        opts.extra_receipt_fields
            .insert("provisional".into(), json!(true));
        opts.extra_receipt_fields
            .insert("isolated_browser_context".into(), json!(false));
        let err = run(&opts).unwrap_err();
        assert!(err.contains("isolated_browser_context"), "{err}");
        assert!(
            !dir.join("out").exists(),
            "nothing is written before the check"
        );
        fs::remove_dir_all(&dir).ok();
    }

    /// RECEIPT_FIELDS must list exactly the keys of the receipt built in `run`.
    #[test]
    fn receipt_fields_match_the_receipt_written_by_run() {
        let source = include_str!("record.rs");
        let start = source.find("let mut receipt = json!({").unwrap();
        let body = &source[start..start + source[start..].find("\n    });").unwrap()];
        let mut keys: Vec<&str> = body
            .lines()
            .skip(1)
            .filter_map(|l| {
                l.trim()
                    .strip_prefix('"')?
                    .split_once("\": ")
                    .map(|(k, _)| k)
            })
            .collect();
        let mut listed = RECEIPT_FIELDS.to_vec();
        keys.sort_unstable();
        listed.sort_unstable();
        assert_eq!(keys, listed);
    }

    #[test]
    fn non_colliding_extra_fields_pass_the_check() {
        let mut extra = serde_json::Map::new();
        extra.insert("provisional".into(), json!(true));
        extra.insert("acceptance".into(), json!("editorial"));
        assert!(check_extra_fields(&extra).is_ok());
    }

    #[test]
    fn paths_outside_the_root_are_refused_before_any_browser_call() {
        let dir = std::env::temp_dir().join(format!("journey-escape-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let opts = Options::new(&dir, "../j.json", "out", "http://127.0.0.1:1");
        assert!(run(&opts).unwrap_err().contains("unsafe receipt path"));
        let opts = Options::new(&dir, "/etc/hostname", "out", "http://127.0.0.1:1");
        assert!(run(&opts).unwrap_err().contains("outside the root"));
        fs::remove_dir_all(&dir).ok();
    }
}
