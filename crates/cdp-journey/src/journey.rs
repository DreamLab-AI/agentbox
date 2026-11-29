//! The `journey/1` step list: parsing, validation and the pure arithmetic around it.
//!
//! A journey is data, not a script. [`Journey::parse`] reads a JSON document and
//! reports problems as `step N (kind): message`. Everything here is pure (no
//! browser), so it is unit-tested offline: hold-from-narration, the post-cut
//! [`Timeline`], box clamping, origin refusal and relative URL resolution.
//!
//! # The `journey/1` document
//!
//! ```json
//! {"schema": "journey/1", "url": "http://localhost:4173/",
//!  "viewport": {"width": 1600, "height": 900, "scale": 1.5},
//!  "color_scheme": "dark", "seed": 1, "ready": {"selector": "main"}, "settle_ms": 500,
//!  "steps": [
//!   {"mark": "intro", "target": "viewport", "hold_ms": 5000},
//!   {"click": {"role": "button", "name": "Run"}, "after_ms": 600},
//!   {"skip_until": {"selector": ".result"}, "max_ms": 90000},
//!   {"mark": "result", "target": {"selector": ".result", "pad": 6}, "narration": "One click books the slot."},
//!   {"goto": "?step=2", "ready": {"selector": ".step-2"}, "settle_ms": 1500},
//!   {"type": {"selector": "#q", "text": "hello"}},
//!   {"wait_for": {"expression": "window.appReady === true"}, "max_ms": 10000},
//!   {"scroll_to": ".comparison"},
//!   {"move_to": {"selector": ".x"}, "duration_ms": 600}]}
//! ```
//!
//! Unknown keys are refused everywhere. Defaults: viewport 1600x900 at scale
//! 1.5, light scheme, seed 1, `ready` = document complete with a
//! [`READY_MAX_MS`] ceiling, `settle_ms` 500. A *locator* is a CSS selector
//! string or an object with exactly one of `selector`, `role` (+ optional
//! `name`) or `text` ([`Locator`]). A *wait* is a locator (present and visible)
//! or `{"expression": "..."}` ([`Wait`]); `skip_until` and `wait_for` require
//! `max_ms`. Each step has exactly one action key ([`Action`]).
use serde_json::Value;

/// The schema tag every journey file carries.
pub const SCHEMA: &str = "journey/1";

/// Words per second assumed when a hold is derived from narration.
pub const WORDS_PER_SECOND: f64 = 2.6;
/// Seconds added to a narration-derived hold.
pub const NARRATION_PAD_S: f64 = 0.8;
/// Default ceiling for a journey-level or `goto` readiness wait.
pub const READY_MAX_MS: u64 = 30_000;

/// Capture size: CSS pixels and device scale factor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Viewport {
    /// CSS width.
    pub width: u32,
    /// CSS height.
    pub height: u32,
    /// Device scale factor (frames are `width*scale` by `height*scale`).
    pub scale: f64,
}

/// Emulated `prefers-color-scheme`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorScheme {
    /// `prefers-color-scheme: light`.
    Light,
    /// `prefers-color-scheme: dark`.
    Dark,
}

impl ColorScheme {
    /// The CSS media-feature value.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

/// How an element is found.
#[derive(Clone, Debug, PartialEq)]
pub enum Locator {
    /// A CSS selector.
    Css(String),
    /// An ARIA role plus an optional accessible name (case-insensitive substring).
    Role {
        /// ARIA role, explicit or implicit (`button`, `link`, `textbox`, …).
        role: String,
        /// Accessible name to contain, if any.
        name: Option<String>,
    },
    /// The smallest visible element whose own text contains this string.
    Text(String),
}

impl Locator {
    /// The locator as the JSON the in-page helper consumes.
    pub fn to_json(&self) -> Value {
        match self {
            Self::Css(s) => serde_json::json!({"selector": s}),
            Self::Role { role, name } => serde_json::json!({"role": role, "name": name}),
            Self::Text(t) => serde_json::json!({"text": t}),
        }
    }

    /// A short human description for error messages.
    pub fn describe(&self) -> String {
        match self {
            Self::Css(s) => format!("selector {s:?}"),
            Self::Role {
                role,
                name: Some(n),
            } => format!("role {role} named {n:?}"),
            Self::Role { role, name: None } => format!("role {role}"),
            Self::Text(t) => format!("text {t:?}"),
        }
    }
}

/// An application-state condition.
#[derive(Clone, Debug, PartialEq)]
pub enum Wait {
    /// The element exists and is visible.
    Visible(Locator),
    /// The JavaScript expression evaluates truthy.
    Expression(String),
}

impl Wait {
    /// A short human description for error messages.
    pub fn describe(&self) -> String {
        match self {
            Self::Visible(l) => format!("{} to be visible", l.describe()),
            Self::Expression(e) => format!("expression {e:?} to be true"),
        }
    }
}

/// What a mark frames.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    /// The whole viewport.
    Viewport,
    /// An element's bounding box, grown by `pad` CSS pixels each side.
    Element {
        /// How to find the element.
        locator: Locator,
        /// Padding in CSS pixels.
        pad: f64,
    },
}

/// How long a mark holds the capture.
#[derive(Clone, Debug, PartialEq)]
pub enum Hold {
    /// An explicit duration.
    Ms(u64),
    /// Derived from narration text (a draft; the compositor trims to audio).
    Narration(String),
}

impl Hold {
    /// The hold in seconds.
    pub fn seconds(&self) -> f64 {
        match self {
            Self::Ms(ms) => *ms as f64 / 1000.0,
            Self::Narration(text) => hold_from_narration(text),
        }
    }
}

/// One step of a journey.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// Name a beat, record its box and hold the capture on it.
    Mark {
        /// Beat id (`[A-Za-z0-9._-]+`, unique).
        id: String,
        /// What the beat frames.
        target: Target,
        /// How long to stay.
        hold: Hold,
    },
    /// Move the cursor to the element, click, then wait `after_ms`.
    Click {
        /// Element to click.
        locator: Locator,
        /// Pause after the click.
        after_ms: u64,
        /// Cursor travel time.
        duration_ms: u64,
    },
    /// Remove the time until the condition holds from the capture.
    SkipUntil {
        /// Condition to wait for.
        wait: Wait,
        /// Mandatory ceiling.
        max_ms: u64,
    },
    /// Navigate (a recorded cut): absolute, or relative to the current page.
    Goto {
        /// URL, `?query`, `#fragment`, `/path` or relative path.
        url: String,
        /// Condition to wait for after load.
        ready: Option<Wait>,
        /// Ceiling for `ready`.
        ready_max_ms: u64,
        /// Extra settle time after readiness (also cut).
        settle_ms: u64,
    },
    /// Ease-scroll the element into view.
    ScrollTo {
        /// Element to reveal.
        locator: Locator,
        /// Scroll time.
        duration_ms: u64,
    },
    /// Click an element to focus it, then type human-paced.
    Type {
        /// Element to type into.
        locator: Locator,
        /// Text to type (`\n` presses Enter).
        text: String,
    },
    /// Wait on app state (kept in the capture).
    WaitFor {
        /// Condition to wait for.
        wait: Wait,
        /// Mandatory ceiling.
        max_ms: u64,
    },
    /// Ease the cursor over an element without clicking.
    MoveTo {
        /// Element to point at.
        locator: Locator,
        /// Travel time.
        duration_ms: u64,
    },
}

impl Action {
    /// The step's key name, as used in error messages and the step log.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Mark { .. } => "mark",
            Self::Click { .. } => "click",
            Self::SkipUntil { .. } => "skip_until",
            Self::Goto { .. } => "goto",
            Self::ScrollTo { .. } => "scroll_to",
            Self::Type { .. } => "type",
            Self::WaitFor { .. } => "wait_for",
            Self::MoveTo { .. } => "move_to",
        }
    }
}

/// A parsed, validated journey.
#[derive(Clone, Debug, PartialEq)]
pub struct Journey {
    /// Start URL (plain http, local).
    pub url: String,
    /// Capture size.
    pub viewport: Viewport,
    /// Emulated colour scheme.
    pub color_scheme: ColorScheme,
    /// Seed for `Math.random` and typing cadence.
    pub seed: u32,
    /// Condition that must hold before recording starts.
    pub ready: Wait,
    /// Ceiling for `ready`.
    pub ready_max_ms: u64,
    /// Extra settle time before recording starts.
    pub settle_ms: u64,
    /// The steps, in order.
    pub steps: Vec<Action>,
}

/// Seconds a narration-derived hold lasts: `words / 2.6 + 0.8`.
///
/// ```
/// use cdp_journey::journey::hold_from_narration;
/// let h = hold_from_narration("one two three four five six seven eight nine ten eleven twelve thirteen");
/// assert!((h - 5.8).abs() < 1e-9);
/// ```
pub fn hold_from_narration(text: &str) -> f64 {
    text.split_whitespace().count() as f64 / WORDS_PER_SECOND + NARRATION_PAD_S
}

type Obj = serde_json::Map<String, Value>;

fn check_keys(obj: &Obj, allowed: &[&str]) -> Result<(), String> {
    for key in obj.keys() {
        if !allowed.contains(&key.as_str()) {
            return Err(format!(
                "unknown key {key:?} (allowed: {})",
                allowed.join(", ")
            ));
        }
    }
    Ok(())
}

fn str_field(obj: &Obj, key: &str) -> Result<Option<String>, String> {
    match obj.get(key) {
        None => Ok(None),
        Some(Value::String(s)) if !s.is_empty() => Ok(Some(s.clone())),
        Some(_) => Err(format!("{key} must be a non-empty string")),
    }
}

fn u64_field(obj: &Obj, key: &str) -> Result<Option<u64>, String> {
    match obj.get(key) {
        None => Ok(None),
        Some(v) => v
            .as_u64()
            .map(Some)
            .ok_or_else(|| format!("{key} must be a non-negative integer")),
    }
}

fn required_max(obj: &Obj) -> Result<u64, String> {
    match u64_field(obj, "max_ms")? {
        Some(n) if n > 0 => Ok(n),
        Some(_) => Err("max_ms must be greater than zero".into()),
        None => Err("max_ms is mandatory (a wait needs a ceiling)".into()),
    }
}

/// A locator from a bare string (CSS) or an object (`selector` | `role`+`name` | `text`).
fn locator_from(value: &Value, extra: &[&str]) -> Result<Locator, String> {
    match value {
        Value::String(s) if !s.is_empty() => Ok(Locator::Css(s.clone())),
        Value::Object(obj) => {
            let mut allowed = vec!["selector", "role", "name", "text"];
            allowed.extend_from_slice(extra);
            check_keys(obj, &allowed)?;
            let selector = str_field(obj, "selector")?;
            let role = str_field(obj, "role")?;
            let text = str_field(obj, "text")?;
            let name = str_field(obj, "name")?;
            match (selector, role, text) {
                (Some(s), None, None) if name.is_none() => Ok(Locator::Css(s)),
                (None, Some(role), None) => Ok(Locator::Role { role, name }),
                (None, None, Some(t)) if name.is_none() => Ok(Locator::Text(t)),
                _ => Err("a locator is exactly one of selector, role (+name) or text".into()),
            }
        }
        _ => Err("a locator is a CSS selector string or an object".into()),
    }
}

fn wait_from(value: &Value, extra: &[&str]) -> Result<Wait, String> {
    if let Value::Object(obj) = value
        && obj.contains_key("expression")
    {
        let mut allowed = vec!["expression"];
        allowed.extend_from_slice(extra);
        check_keys(obj, &allowed)?;
        return Ok(Wait::Expression(
            str_field(obj, "expression")?.ok_or("expression must be a non-empty string")?,
        ));
    }
    locator_from(value, extra).map(Wait::Visible)
}

fn step_from(value: &Value, seen_marks: &mut Vec<String>) -> Result<Action, String> {
    const ACTIONS: [&str; 8] = [
        "mark",
        "click",
        "skip_until",
        "goto",
        "scroll_to",
        "type",
        "wait_for",
        "move_to",
    ];
    let obj = value.as_object().ok_or("a step must be an object")?;
    let present: Vec<&str> = ACTIONS
        .iter()
        .copied()
        .filter(|k| obj.contains_key(*k))
        .collect();
    let [kind] = present.as_slice() else {
        return Err(format!(
            "a step has exactly one of {} (found {})",
            ACTIONS.join(", "),
            present.len()
        ));
    };
    let field = &obj[*kind];
    let wrap = |e: String| format!("{kind}: {e}");
    match *kind {
        "mark" => {
            check_keys(obj, &["mark", "target", "hold_ms", "narration"]).map_err(wrap)?;
            let id = field
                .as_str()
                .filter(|s| {
                    !s.is_empty()
                        && s.chars()
                            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
                })
                .ok_or_else(|| wrap("id must match [A-Za-z0-9_-]+".into()))?
                .to_owned();
            if seen_marks.contains(&id) {
                return Err(wrap(format!("duplicate mark id {id:?}")));
            }
            seen_marks.push(id.clone());
            let target = match obj.get("target") {
                None => {
                    return Err(wrap(
                        "target is required (\"viewport\" or a locator)".into(),
                    ));
                }
                Some(Value::String(s)) if s == "viewport" => Target::Viewport,
                Some(v) => {
                    let locator = locator_from(v, &["pad"]).map_err(wrap)?;
                    let pad = match v.get("pad") {
                        None => 0.0,
                        Some(p) => p
                            .as_f64()
                            .filter(|p| *p >= 0.0)
                            .ok_or_else(|| wrap("pad must be a non-negative number".into()))?,
                    };
                    Target::Element { locator, pad }
                }
            };
            let hold = match (
                u64_field(obj, "hold_ms").map_err(wrap)?,
                str_field(obj, "narration").map_err(wrap)?,
            ) {
                (Some(ms), None) => Hold::Ms(ms),
                (None, Some(text)) => Hold::Narration(text),
                _ => return Err(wrap("give exactly one of hold_ms or narration".into())),
            };
            Ok(Action::Mark { id, target, hold })
        }
        "click" => {
            check_keys(obj, &["click", "after_ms", "duration_ms"]).map_err(wrap)?;
            Ok(Action::Click {
                locator: locator_from(field, &[]).map_err(wrap)?,
                after_ms: u64_field(obj, "after_ms").map_err(wrap)?.unwrap_or(400),
                duration_ms: u64_field(obj, "duration_ms").map_err(wrap)?.unwrap_or(600),
            })
        }
        "skip_until" => {
            check_keys(obj, &["skip_until", "max_ms"]).map_err(wrap)?;
            Ok(Action::SkipUntil {
                wait: wait_from(field, &[]).map_err(wrap)?,
                max_ms: required_max(obj).map_err(wrap)?,
            })
        }
        "wait_for" => {
            check_keys(obj, &["wait_for", "max_ms"]).map_err(wrap)?;
            Ok(Action::WaitFor {
                wait: wait_from(field, &[]).map_err(wrap)?,
                max_ms: required_max(obj).map_err(wrap)?,
            })
        }
        "goto" => {
            check_keys(obj, &["goto", "ready", "max_ms", "settle_ms"]).map_err(wrap)?;
            let url = field
                .as_str()
                .filter(|s| !s.is_empty())
                .ok_or_else(|| wrap("goto must be a non-empty URL string".into()))?
                .to_owned();
            let ready = obj
                .get("ready")
                .map(|v| wait_from(v, &[]))
                .transpose()
                .map_err(wrap)?;
            Ok(Action::Goto {
                url,
                ready,
                ready_max_ms: u64_field(obj, "max_ms")
                    .map_err(wrap)?
                    .unwrap_or(READY_MAX_MS),
                settle_ms: u64_field(obj, "settle_ms").map_err(wrap)?.unwrap_or(500),
            })
        }
        "scroll_to" => {
            check_keys(obj, &["scroll_to", "duration_ms"]).map_err(wrap)?;
            Ok(Action::ScrollTo {
                locator: locator_from(field, &[]).map_err(wrap)?,
                duration_ms: u64_field(obj, "duration_ms").map_err(wrap)?.unwrap_or(800),
            })
        }
        "move_to" => {
            check_keys(obj, &["move_to", "duration_ms"]).map_err(wrap)?;
            Ok(Action::MoveTo {
                locator: locator_from(field, &[]).map_err(wrap)?,
                duration_ms: u64_field(obj, "duration_ms").map_err(wrap)?.unwrap_or(600),
            })
        }
        "type" => {
            check_keys(obj, &["type"]).map_err(wrap)?;
            let mut target = field.clone();
            if let Some(o) = target.as_object_mut() {
                o.remove("text");
            }
            let locator = locator_from(&target, &[]).map_err(wrap)?;
            let text = field
                .get("text")
                .and_then(Value::as_str)
                .ok_or_else(|| wrap("type needs a text string".into()))?
                .to_owned();
            Ok(Action::Type { locator, text })
        }
        _ => unreachable!("kind comes from ACTIONS"),
    }
}

impl Journey {
    /// Parse and validate a `journey/1` document.
    ///
    /// ```
    /// use cdp_journey::journey::Journey;
    /// let j = Journey::parse(r#"{"schema":"journey/1","url":"http://app:4173/",
    ///   "steps":[{"mark":"a","target":"viewport","hold_ms":1000}]}"#).unwrap();
    /// assert_eq!(j.viewport.width, 1600);
    /// assert_eq!(j.steps.len(), 1);
    /// let err = Journey::parse(r#"{"schema":"journey/1","url":"http://x/","steps":[{"click":"a","bogus":1}]}"#);
    /// assert!(err.unwrap_err().starts_with("step 1 (click)"));
    /// ```
    pub fn parse(text: &str) -> Result<Self, String> {
        let value: Value =
            serde_json::from_str(text).map_err(|e| format!("journey is not JSON: {e}"))?;
        let obj = value.as_object().ok_or("journey must be a JSON object")?;
        check_keys(
            obj,
            &[
                "schema",
                "url",
                "viewport",
                "color_scheme",
                "seed",
                "ready",
                "settle_ms",
                "steps",
            ],
        )?;
        if obj.get("schema").and_then(Value::as_str) != Some(SCHEMA) {
            return Err(format!("schema must be {SCHEMA:?}"));
        }
        let url = str_field(obj, "url")?.ok_or("url is required")?;
        let viewport = match obj.get("viewport") {
            None => Viewport {
                width: 1600,
                height: 900,
                scale: 1.5,
            },
            Some(v) => {
                let o = v.as_object().ok_or("viewport must be an object")?;
                check_keys(o, &["width", "height", "scale"])
                    .map_err(|e| format!("viewport: {e}"))?;
                let dim = |k: &str, d: u64| -> Result<u32, String> {
                    let n = u64_field(o, k)?.unwrap_or(d);
                    u32::try_from(n)
                        .ok()
                        .filter(|n| (200..=4000).contains(n))
                        .ok_or_else(|| format!("viewport.{k} must be 200..=4000"))
                };
                let scale = o.get("scale").map_or(Ok(1.5), |s| {
                    s.as_f64()
                        .filter(|s| (1.0..=3.0).contains(s))
                        .ok_or("viewport.scale must be 1..=3")
                })?;
                Viewport {
                    width: dim("width", 1600)?,
                    height: dim("height", 900)?,
                    scale,
                }
            }
        };
        let color_scheme = match obj.get("color_scheme").and_then(Value::as_str) {
            None | Some("light") => ColorScheme::Light,
            Some("dark") => ColorScheme::Dark,
            Some(_) => return Err("color_scheme must be \"light\" or \"dark\"".into()),
        };
        let seed = match obj.get("seed") {
            None => 1,
            Some(v) => v
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .ok_or("seed must be an unsigned 32-bit integer")?,
        };
        let (ready, ready_max_ms) = match obj.get("ready") {
            None => (
                Wait::Expression("document.readyState === 'complete'".into()),
                READY_MAX_MS,
            ),
            Some(v) => (
                wait_from(v, &["max_ms"]).map_err(|e| format!("ready: {e}"))?,
                v.get("max_ms").map_or(Ok(READY_MAX_MS), |m| {
                    m.as_u64()
                        .filter(|m| *m > 0)
                        .ok_or("ready.max_ms must be a positive integer".to_owned())
                })?,
            ),
        };
        let settle_ms = u64_field(obj, "settle_ms")?.unwrap_or(500);
        let raw_steps = obj
            .get("steps")
            .and_then(Value::as_array)
            .filter(|s| !s.is_empty())
            .ok_or("steps must be a non-empty array")?;
        let mut seen = Vec::new();
        let mut steps = Vec::new();
        for (i, raw) in raw_steps.iter().enumerate() {
            steps.push(step_from(raw, &mut seen).map_err(|e| {
                // `kind: message` becomes `step N (kind): message`.
                match e.split_once(": ") {
                    Some((kind, rest))
                        if kind.chars().all(|c| c.is_ascii_lowercase() || c == '_') =>
                    {
                        format!("step {} ({kind}): {rest}", i + 1)
                    }
                    _ => format!("step {}: {e}", i + 1),
                }
            })?);
        }
        Ok(Self {
            url,
            viewport,
            color_scheme,
            seed,
            ready,
            ready_max_ms,
            settle_ms,
            steps,
        })
    }
}

/// A rectangle in CSS pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    /// Left edge.
    pub x: f64,
    /// Top edge.
    pub y: f64,
    /// Width.
    pub width: f64,
    /// Height.
    pub height: f64,
}

impl Rect {
    /// This box grown by `pad` on every side and clamped to the viewport.
    ///
    /// ```
    /// use cdp_journey::journey::{Rect, Viewport};
    /// let vp = Viewport { width: 1600, height: 900, scale: 1.5 };
    /// let r = Rect { x: 2.0, y: 890.0, width: 100.0, height: 30.0 }.padded_clamped(6.0, &vp);
    /// assert_eq!((r.x, r.y, r.width, r.height), (0.0, 884.0, 108.0, 16.0));
    /// ```
    pub fn padded_clamped(self, pad: f64, vp: &Viewport) -> Rect {
        let (w, h) = (f64::from(vp.width), f64::from(vp.height));
        let x0 = (self.x - pad).clamp(0.0, w);
        let y0 = (self.y - pad).clamp(0.0, h);
        let x1 = (self.x + self.width + pad).clamp(0.0, w);
        let y1 = (self.y + self.height + pad).clamp(0.0, h);
        Rect {
            x: x0,
            y: y0,
            width: x1 - x0,
            height: y1 - y0,
        }
    }

    /// The whole viewport.
    pub fn viewport(vp: &Viewport) -> Rect {
        Rect {
            x: 0.0,
            y: 0.0,
            width: f64::from(vp.width),
            height: f64::from(vp.height),
        }
    }
}

/// Raw-clock intervals that were cut, and the mapping to the post-cut timeline.
///
/// Raw times are seconds since the recording clock started; `origin` is the raw
/// time of the first kept frame, which is `t = 0`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Timeline {
    /// Raw time of `t = 0`.
    pub origin: f64,
    /// Cut intervals `(raw_start, raw_end, reason)`, in order, non-overlapping.
    pub cuts: Vec<(f64, f64, String)>,
}

impl Timeline {
    /// Total raw seconds removed before `raw`.
    pub fn removed_before(&self, raw: f64) -> f64 {
        self.cuts
            .iter()
            .map(|(a, b, _)| (raw.min(*b) - a).max(0.0))
            .sum()
    }

    /// The post-cut time of `raw`, or `None` when it falls inside a cut or
    /// before the origin.
    ///
    /// ```
    /// use cdp_journey::journey::Timeline;
    /// let tl = Timeline { origin: 1.0, cuts: vec![(5.0, 15.0, "skip_until".into())] };
    /// assert_eq!(tl.map(1.0), Some(0.0));
    /// assert_eq!(tl.map(4.0), Some(3.0));
    /// assert_eq!(tl.map(10.0), None);
    /// assert_eq!(tl.map(16.0), Some(5.0));
    /// assert_eq!(tl.map(0.5), None);
    /// ```
    pub fn map(&self, raw: f64) -> Option<f64> {
        if raw < self.origin || self.cuts.iter().any(|(a, b, _)| raw >= *a && raw < *b) {
            return None;
        }
        Some(raw - self.origin - self.removed_before(raw))
    }

    /// The post-cut time at a raw instant that is allowed to sit on a cut edge
    /// (marks and the end of the capture).
    pub fn at(&self, raw: f64) -> f64 {
        (raw - self.origin - self.removed_before(raw)).max(0.0)
    }
}

/// Resolve `target` against the current page URL `base` (both plain URLs).
///
/// Handles absolute URLs, `?query`, `#fragment`, `/path` and relative paths.
///
/// ```
/// use cdp_journey::journey::resolve_url;
/// let base = "http://app:4173/app/index.html?a=1#x";
/// assert_eq!(resolve_url(base, "?step=2"), "http://app:4173/app/index.html?step=2");
/// assert_eq!(resolve_url(base, "#y"), "http://app:4173/app/index.html?a=1#y");
/// assert_eq!(resolve_url(base, "/other"), "http://app:4173/other");
/// assert_eq!(resolve_url(base, "two.html"), "http://app:4173/app/two.html");
/// assert_eq!(resolve_url(base, "http://localhost:1/"), "http://localhost:1/");
/// ```
pub fn resolve_url(base: &str, target: &str) -> String {
    if target.contains("://") {
        return target.to_owned();
    }
    let (origin, rest) = split_origin(base);
    let path_and_query = rest.split('#').next().unwrap_or("");
    let path = path_and_query.split('?').next().unwrap_or("");
    if let Some(frag) = target.strip_prefix('#') {
        return format!("{origin}{path_and_query}#{frag}");
    }
    if target.starts_with('?') {
        return format!("{origin}{path}{target}");
    }
    if target.starts_with('/') {
        return format!("{origin}{target}");
    }
    let dir = path
        .rsplit_once('/')
        .map_or("/", |(d, _)| if d.is_empty() { "" } else { d });
    format!("{origin}{dir}/{target}")
}

fn split_origin(url: &str) -> (&str, &str) {
    let after = url.find("://").map_or(0, |i| i + 3);
    match url[after..].find('/') {
        Some(i) => (&url[..after + i], &url[after + i..]),
        None => (url, "/"),
    }
}

/// Check that `url` may be recorded and return its origin.
///
/// Only plain `http` URLs on loopback, private-range, link-local, single-label
/// (docker-network) or `.localhost`/`.internal`/`.local` hosts pass, plus origins
/// listed exactly in `allowed`. Production, signed-in and customer pages are
/// never recorded.
///
/// ```
/// use cdp_journey::journey::check_origin;
/// assert_eq!(check_origin("http://app:4173/x", &[]).unwrap(), "http://app:4173");
/// assert!(check_origin("http://192.168.2.10/", &[]).is_ok());
/// assert!(check_origin("https://app/", &[]).is_err());
/// assert!(check_origin("http://example.com/", &[]).is_err());
/// assert!(check_origin("http://example.com/", &["http://example.com".to_owned()]).is_ok());
/// assert!(check_origin("http://8.8.8.8/", &[]).is_err());
/// ```
pub fn check_origin(url: &str, allowed: &[String]) -> Result<String, String> {
    // Parsed by the WHATWG rules Chrome follows, so the host judged here is the host Chrome
    // connects to: `http://134744072/` is 8.8.8.8, and a backslash is a path separator.
    let parsed = url::Url::parse(url).map_err(|e| format!("refusing {url}: {e}"))?;
    if parsed.scheme() != "http" {
        return Err(format!(
            "refusing {url}: only plain http:// local builds are recorded"
        ));
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(format!("refusing {url}: credentials in the URL"));
    }
    let Some(host) = parsed.host() else {
        return Err(format!("refusing {url}: no host"));
    };
    let origin = parsed.origin().ascii_serialization();
    let listed = allowed
        .iter()
        .any(|a| url::Url::parse(a).is_ok_and(|a| a.origin().ascii_serialization() == origin));
    let local = match host {
        url::Host::Ipv4(ip) => ip.is_loopback() || ip.is_private() || ip.is_link_local(),
        url::Host::Ipv6(ip) => {
            let first = ip.segments()[0];
            ip.is_loopback() || (first & 0xfe00) == 0xfc00 || (first & 0xffc0) == 0xfe80
        }
        url::Host::Domain(name) => is_local_name(name),
    };
    if listed || local {
        Ok(origin)
    } else {
        Err(format!(
            "refusing {origin}: only local builds are recorded (private, loopback or docker-network host); \
             allow {origin} explicitly (--allow-origin) if this is a local build behind another name"
        ))
    }
}

/// A name that cannot be a public site: `localhost`, a reserved local suffix, or a single
/// label (a docker-network service name).
fn is_local_name(name: &str) -> bool {
    let name = name.trim_end_matches('.');
    name == "localhost"
        || name.ends_with(".localhost")
        || name.ends_with(".internal")
        || name.ends_with(".local")
        || (!name.is_empty() && !name.contains('.'))
}

/// The deterministic PRNG shared by the page (`Math.random`) and the typing
/// cadence: mulberry32. Returns the next state and a value in `[0, 1)`.
///
/// ```
/// use cdp_journey::journey::mulberry32;
/// let (s, v) = mulberry32(1);
/// assert!((0.0..1.0).contains(&v));
/// assert_eq!(mulberry32(1), (s, v));
/// ```
pub fn mulberry32(state: u32) -> (u32, f64) {
    let s = state.wrapping_add(0x6D2B_79F5);
    let mut t = (s ^ (s >> 15)).wrapping_mul(1 | s);
    t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
    (s, f64::from(t ^ (t >> 14)) / 4_294_967_296.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = r##"{"schema":"journey/1","url":"http://app:4173/","viewport":{"width":1600,"height":900,"scale":1.5},
      "color_scheme":"dark","seed":1,"ready":{"selector":"main"},"steps":[
      {"mark":"ch1","target":"viewport","hold_ms":5000},
      {"click":{"role":"button","name":"Run"},"after_ms":600},
      {"skip_until":{"selector":".result"},"max_ms":90000},
      {"mark":"ch1-result","target":{"selector":".result","pad":6},"narration":"One click books the slot."},
      {"goto":"?step=2","ready":{"selector":".step-2"},"settle_ms":1500},
      {"scroll_to":".comparison"},
      {"type":{"selector":"#q","text":"hello"}},
      {"wait_for":{"expression":"window.appReady === true"},"max_ms":10000},
      {"move_to":{"selector":".x"},"duration_ms":600}]}"##;

    #[test]
    fn the_documented_journey_parses() {
        let j = Journey::parse(GOOD).unwrap();
        assert_eq!(j.steps.len(), 9);
        assert_eq!(j.color_scheme, ColorScheme::Dark);
        assert_eq!(j.steps[1].kind(), "click");
        let Action::Mark { hold, target, .. } = &j.steps[3] else {
            panic!()
        };
        assert!(matches!(hold, Hold::Narration(_)));
        assert!(matches!(target, Target::Element { pad, .. } if *pad == 6.0));
    }

    fn err(steps: &str) -> String {
        Journey::parse(&format!(
            r#"{{"schema":"journey/1","url":"http://a/","steps":{steps}}}"#
        ))
        .unwrap_err()
    }

    #[test]
    fn invalid_steps_name_the_step() {
        assert!(
            err(r#"[{"skip_until":{"selector":"a"}}]"#)
                .contains("step 1 (skip_until): max_ms is mandatory")
        );
        assert!(err(r#"[{"wait_for":{"selector":"a"},"max_ms":0}]"#).contains("greater than zero"));
        assert!(
            err(r#"[{"mark":"a","target":"viewport"}]"#)
                .contains("exactly one of hold_ms or narration")
        );
        assert!(
            err(r#"[{"mark":"a","target":"viewport","hold_ms":1,"narration":"x"}]"#)
                .contains("exactly one")
        );
        assert!(
            err(r#"[{"mark":"a b","target":"viewport","hold_ms":1}]"#).contains("id must match")
        );
        assert!(err(r#"[{"mark":"a","target":"viewport","hold_ms":1},{"mark":"a","target":"viewport","hold_ms":1}]"#)
            .contains("step 2 (mark): duplicate"));
        assert!(err(r#"[{"click":"a","goto":"b"}]"#).contains("exactly one of"));
        assert!(
            err(r#"[{"click":{"selector":"a","role":"b"}}]"#).contains("exactly one of selector")
        );
        assert!(err(r#"[{"click":"a","speed":1}]"#).contains("unknown key"));
        assert!(err(r#"[{"type":{"selector":"a"}}]"#).contains("needs a text"));
        assert!(err("[]").contains("non-empty"));
    }

    #[test]
    fn invalid_documents_are_refused() {
        assert!(Journey::parse("{").is_err());
        assert!(
            Journey::parse(r#"{"schema":"journey/2","url":"http://a/","steps":[]}"#)
                .unwrap_err()
                .contains("schema")
        );
        assert!(
            Journey::parse(r#"{"schema":"journey/1","steps":[]}"#)
                .unwrap_err()
                .contains("url")
        );
        let bad_scale = r#"{"schema":"journey/1","url":"http://a/","viewport":{"scale":9},"steps":[{"click":"a"}]}"#;
        assert!(Journey::parse(bad_scale).unwrap_err().contains("scale"));
    }

    #[test]
    fn narration_hold_is_words_over_2_6_plus_0_8() {
        assert!((hold_from_narration("a b c d e") - (5.0 / 2.6 + 0.8)).abs() < 1e-12);
        assert!((hold_from_narration("") - 0.8).abs() < 1e-12);
        assert_eq!(Hold::Ms(2500).seconds(), 2.5);
    }

    #[test]
    fn timeline_removes_cut_time() {
        let tl = Timeline {
            origin: 2.0,
            cuts: vec![
                (10.0, 20.0, "skip_until".into()),
                (30.0, 31.5, "goto".into()),
            ],
        };
        assert_eq!(tl.map(2.0), Some(0.0));
        assert_eq!(tl.map(9.0), Some(7.0));
        assert_eq!(tl.map(10.0), None);
        assert_eq!(tl.map(25.0), Some(13.0));
        assert_eq!(tl.map(40.0), Some(40.0 - 2.0 - 11.5));
        // A mark placed exactly at a cut edge maps to the cut's post-cut time.
        assert_eq!(tl.at(10.0), 8.0);
        assert_eq!(tl.at(20.0), 8.0);
        assert_eq!(tl.removed_before(25.0), 10.0);
        assert_eq!(tl.at(1.0), 0.0);
    }

    #[test]
    fn origins_are_refused_unless_local_or_allowed() {
        for ok in [
            "http://localhost:3000/",
            "http://127.0.0.1/",
            "http://172.18.0.3:8080/a",
            "http://app:4173",
            "http://[::1]:80/",
            "http://app.internal/",
            "http://10.1.2.3/",
        ] {
            assert!(check_origin(ok, &[]).is_ok(), "{ok}");
        }
        for bad in [
            "https://localhost/",
            "http://example.com/",
            "http://172.32.0.1/",
            "http://user:pw@localhost/",
            "ftp://app/",
            "http://1.1.1.1/",
            "file:///etc/passwd",
            "http://134744072/",
            "http://0x08080808/",
            "http://example.com\\.local/",
            "not a url",
        ] {
            assert!(check_origin(bad, &[]).is_err(), "{bad}");
        }
        let allow = vec!["http://staging.example.com".to_owned()];
        assert!(check_origin("http://staging.example.com/p", &allow).is_ok());
        assert!(check_origin("http://prod.example.com/p", &allow).is_err());
        assert!(check_origin("https://staging.example.com/p", &allow).is_err());
    }

    #[test]
    fn boxes_are_padded_then_clamped_to_the_viewport() {
        let vp = Viewport {
            width: 1600,
            height: 900,
            scale: 1.5,
        };
        let r = Rect {
            x: 100.0,
            y: 50.0,
            width: 200.0,
            height: 40.0,
        }
        .padded_clamped(6.0, &vp);
        assert_eq!((r.x, r.y, r.width, r.height), (94.0, 44.0, 212.0, 52.0));
        let r = Rect {
            x: -50.0,
            y: 800.0,
            width: 2000.0,
            height: 400.0,
        }
        .padded_clamped(10.0, &vp);
        assert_eq!((r.x, r.y, r.width, r.height), (0.0, 790.0, 1600.0, 110.0));
        assert_eq!(Rect::viewport(&vp).width, 1600.0);
    }

    #[test]
    fn prng_is_deterministic_and_spread() {
        let mut s = 7;
        let mut seen = Vec::new();
        for _ in 0..50 {
            let (n, v) = mulberry32(s);
            s = n;
            assert!((0.0..1.0).contains(&v));
            seen.push(v);
        }
        assert!(seen.windows(2).any(|w| w[0] != w[1]));
        assert_eq!(mulberry32(7).1, seen[0]);
    }
}
