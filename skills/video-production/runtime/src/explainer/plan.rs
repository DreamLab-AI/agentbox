//! The explainer plan (`explainer-plan/1` and `/2`), its timing and capture inputs.
//!
//! Parsing is done by hand from [`serde_json::Value`] so that every rejection keeps
//! the wording the Python compositor used. Nothing here touches the filesystem.
use serde::Deserialize;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

/// Result type of plan validation: a one-line, actionable message.
pub type Res<T> = Result<T, String>;

/// Words per second used to estimate a journey beat's length for previews.
pub const WORDS_PER_SECOND: f64 = 2.6;
/// Seconds added to the word estimate of a beat.
pub const BEAT_PAD_SECONDS: f64 = 0.8;

/// What a scene shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A text card.
    Title,
    /// A top-to-bottom sequence of labelled boxes.
    Diagram,
    /// A still picture.
    Image,
    /// A video clip.
    Video,
    /// A recorded browser journey with a camera and callouts (schema 2).
    Journey,
}

/// Where a callout card goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    /// The side of the target with the most room.
    Auto,
    /// Left of the target.
    Left,
    /// Right of the target.
    Right,
    /// Above the target.
    Above,
    /// Below the target.
    Below,
    /// Top-left corner of the card in frame pixels.
    At {
        /// Frame x.
        x: f64,
        /// Frame y.
        y: f64,
    },
}

/// A callout card on a journey beat.
#[derive(Clone, Debug, PartialEq)]
pub struct Callout {
    /// At most six words.
    pub title: String,
    /// At most twelve words; may be empty.
    pub sub: String,
    /// Placement.
    pub place: Place,
}

/// One narrated step of a journey scene.
#[derive(Clone, Debug, PartialEq)]
pub struct Beat {
    /// Id of the capture mark the beat shows.
    pub mark: String,
    /// Show the whole viewport letterboxed.
    pub wide: bool,
    /// Magnification 1.0–1.5 relative to the fitted view.
    pub zoom: Option<f64>,
    /// Written narration (captions and transcript use this).
    pub narration: String,
    /// Text for the voice when it differs from `narration`.
    pub spoken: Option<String>,
    /// Seconds on the programme timeline, once known.
    pub duration: Option<f64>,
    /// Optional per-beat narration audio (used only without `--mix`).
    pub audio: Option<String>,
    /// Optional callout.
    pub callout: Option<Callout>,
}

/// A scene of the plan.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    /// Unique `[a-z0-9_-]+` id.
    pub id: String,
    /// Scene kind.
    pub kind: Kind,
    /// Heading drawn in the title band.
    pub title: String,
    /// Narration; `None` for journey scenes (their beats narrate).
    pub narration: Option<String>,
    /// Text for the voice when it differs from `narration`.
    pub spoken: Option<String>,
    /// Seconds, once known (journey: sum of beats).
    pub duration: Option<f64>,
    /// Exact on-screen caption.
    pub caption: Option<String>,
    /// Diagram labels.
    pub nodes: Vec<String>,
    /// Image, video or capture path.
    pub asset: Option<String>,
    /// Journey events file.
    pub events: Option<String>,
    /// Narration audio.
    pub audio: Option<String>,
    /// Repository-relative evidence files.
    pub evidence: Vec<String>,
    /// Gentle zoom on images.
    pub motion: bool,
    /// Generated-hero provenance, as written.
    pub generation: Option<Value>,
    /// Journey beats.
    pub beats: Vec<Beat>,
}

/// A background music bed (validated here, mixed by `programme-mix`).
#[derive(Clone, Debug, PartialEq)]
pub struct Music {
    /// Audio file.
    pub asset: String,
    /// Bed loudness.
    pub bed_lufs: Option<f64>,
    /// Provenance receipt.
    pub provenance: Option<String>,
}

/// A parsed plan.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    /// 1 or 2.
    pub schema_version: u8,
    /// Video title.
    pub title: String,
    /// Intended audience.
    pub audience: String,
    /// Repository root as written (relative to the production root).
    pub repo_root: String,
    /// Frame width, even.
    pub width: u32,
    /// Frame height, even.
    pub height: u32,
    /// Frames per second.
    pub fps: u32,
    /// Optional TTF/OTF.
    pub font_file: Option<String>,
    /// Scenes in order.
    pub scenes: Vec<Scene>,
    /// Pronunciation map for the voice.
    pub pronunciations: BTreeMap<String, String>,
    /// Music bed.
    pub music: Option<Music>,
    /// Encode profile named by the plan.
    pub encode_profile: Option<String>,
    /// Silence before the speech in every narrated segment (`audio_lead`, or the timing's).
    pub audio_lead: f64,
    /// Poster time in seconds.
    pub poster_at: Option<f64>,
    /// Persistent on-screen label.
    pub badge: Option<String>,
    /// The plan exactly as read (written back, with resolved durations, to the delivery).
    pub raw: Value,
}

/// A capture mark in `journey-events/1`.
#[derive(Clone, Debug, Deserialize)]
pub struct Mark {
    /// Mark id.
    pub id: String,
    /// Seconds on the capture timeline.
    pub t: f64,
    /// Target box in CSS pixels.
    #[serde(rename = "box", default)]
    pub bbox: Option<CssBox>,
    /// Seconds the capture stays on the beat.
    pub hold: f64,
}

/// A box in CSS pixels.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct CssBox {
    /// Left.
    pub x: f64,
    /// Top.
    pub y: f64,
    /// Width.
    pub width: f64,
    /// Height.
    pub height: f64,
}

/// Viewport of a capture.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Viewport {
    /// CSS width.
    pub width: f64,
    /// CSS height.
    pub height: f64,
    /// Device pixel ratio.
    #[serde(default = "one")]
    pub scale: f64,
}

fn one() -> f64 {
    1.0
}

/// `journey-events/1`, as written by `journey-record`.
#[derive(Clone, Debug, Deserialize)]
pub struct Events {
    /// Must be `journey-events/1`.
    pub schema: String,
    /// Capture viewport.
    pub viewport: Viewport,
    /// Marks.
    pub marks: Vec<Mark>,
}

/// One segment of `explainer-timing/1`.
#[derive(Clone, Debug, Deserialize)]
pub struct TimingSegment {
    /// `<scene>` or `<scene>/<mark>`.
    pub id: String,
    /// Programme-timeline start.
    #[serde(default)]
    pub start: f64,
    /// Programme-timeline duration.
    pub duration: f64,
}

/// `explainer-timing/1`, as written by `explainer-narrate`.
#[derive(Clone, Debug, Deserialize)]
pub struct Timing {
    /// Must be `explainer-timing/1`.
    pub schema: String,
    /// Silence before the speech in every narrated segment, in seconds.
    #[serde(default)]
    pub lead: f64,
    /// Segments.
    pub segments: Vec<TimingSegment>,
}

impl Events {
    /// Parse and check `journey-events/1`.
    pub fn parse(text: &str) -> Res<Events> {
        let e: Events = serde_json::from_str(text).map_err(|e| format!("events file: {e}"))?;
        if e.schema != "journey-events/1" {
            return Err(format!(
                "events schema must be journey-events/1, not {}",
                e.schema
            ));
        }
        if !(e.viewport.width > 0.0 && e.viewport.height > 0.0 && e.viewport.scale > 0.0) {
            return Err("events viewport must be positive".into());
        }
        Ok(e)
    }
}

impl Timing {
    /// Parse and check `explainer-timing/1`.
    pub fn parse(text: &str) -> Res<Timing> {
        let t: Timing = serde_json::from_str(text).map_err(|e| format!("timing file: {e}"))?;
        if t.schema != "explainer-timing/1" {
            return Err(format!(
                "timing schema must be explainer-timing/1, not {}",
                t.schema
            ));
        }
        Ok(t)
    }
}

// ---- text helpers -------------------------------------------------------------------

/// Greedy word wrap like Python's `textwrap.wrap(text, width)` for plain text:
/// whitespace collapses and over-long words are broken. Words are never split at hyphens.
///
/// ```
/// use video_production_runtime::explainer::plan::wrap;
/// assert_eq!(wrap("one two three", 7), ["one two", "three"]);
/// assert_eq!(wrap("abcdefgh", 3), ["abc", "def", "gh"]);
/// ```
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut len = 0usize;
    for word in text.split_whitespace() {
        let mut chars: Vec<char> = word.chars().collect();
        while chars.len() > width {
            if len > 0 {
                lines.push(std::mem::take(&mut cur));
                len = 0;
            }
            lines.push(chars.drain(..width).collect());
        }
        let wl = chars.len();
        if wl == 0 {
            continue;
        }
        if len > 0 && len + 1 + wl > width {
            lines.push(std::mem::take(&mut cur));
            len = 0;
        }
        if len > 0 {
            cur.push(' ');
            len += 1;
        }
        cur.extend(chars);
        len += wl;
    }
    if len > 0 {
        lines.push(cur);
    }
    lines
}

/// Caption cues of at most two 42-character lines.
pub fn caption_groups(narration: &str) -> Vec<String> {
    let joined = narration.split_whitespace().collect::<Vec<_>>().join(" ");
    wrap(&joined, 42).chunks(2).map(|c| c.join("\n")).collect()
}

/// Minimum reading time of a cue: one second, or 25 characters per second.
pub fn cue_minimum(group: &str) -> f64 {
    (group.replace('\n', " ").chars().count() as f64 / 25.0).max(1.0)
}

/// Minimum seconds a narration needs for its captions to be readable.
pub fn caption_minimum(narration: &str) -> f64 {
    caption_groups(narration)
        .iter()
        .map(|g| cue_minimum(g))
        .sum()
}

/// Font size of `title`, `caption` and `badge` overlays.
pub fn overlay_size(height: u32, field: &str) -> u32 {
    let h = f64::from(height);
    match field {
        "title" => 14.max((h * 0.048) as u32),
        "badge" => 11.max((h * 0.026) as u32),
        _ => 12.max((h * 0.032) as u32),
    }
}

/// Horizontal safe margin: five per cent of the width, at least 20 px.
pub fn safe_margin(width: u32) -> u32 {
    20.max((f64::from(width) * 0.05).ceil() as u32)
}

/// Vertical safe margin: five per cent of the height, at least 12 px.
pub fn safe_margin_y(height: u32) -> u32 {
    12.max((f64::from(height) * 0.05).ceil() as u32)
}

/// Wrapped overlay text; one em per character is a deliberately conservative width.
pub fn overlay_lines(width: u32, height: u32, text: &str, field: &str) -> Vec<String> {
    let available = i64::from(width) - 2 * i64::from(safe_margin(width));
    let columns = (available / i64::from(overlay_size(height, field))).max(1) as usize;
    wrap(text, columns)
}

/// Estimated narration length of a journey beat, for previews.
pub fn estimate_beat(narration: &str) -> f64 {
    narration.split_whitespace().count() as f64 / WORDS_PER_SECOND + BEAT_PAD_SECONDS
}

// ---- parsing ------------------------------------------------------------------------

fn nonempty<'a>(o: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    o.get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
}

fn opt_str(o: &Map<String, Value>, key: &str, what: &str) -> Res<Option<String>> {
    match o.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) if !s.trim().is_empty() => Ok(Some(s.clone())),
        _ => Err(format!("{what}: {key} must be a non-empty string")),
    }
}

fn finite(o: &Map<String, Value>, key: &str) -> Option<f64> {
    o.get(key).and_then(Value::as_f64).filter(|n| n.is_finite())
}

fn parse_callout(v: &Value, what: &str) -> Res<Callout> {
    let o = v
        .as_object()
        .ok_or(format!("{what}: callout must be an object"))?;
    let title = nonempty(o, "title").ok_or(format!("{what}: callout needs a title"))?;
    let sub = o.get("sub").and_then(Value::as_str).unwrap_or("").trim();
    if title.split_whitespace().count() > 6 {
        return Err(format!("{what}: callout title is at most 6 words"));
    }
    if sub.split_whitespace().count() > 12 {
        return Err(format!("{what}: callout sub is at most 12 words"));
    }
    let place = match o.get("place") {
        None | Some(Value::Null) => Place::Auto,
        Some(Value::String(s)) => match s.as_str() {
            "auto" => Place::Auto,
            "left" => Place::Left,
            "right" => Place::Right,
            "above" => Place::Above,
            "below" => Place::Below,
            _ => {
                return Err(format!(
                    "{what}: place must be auto, left, right, above, below or {{x,y}}"
                ));
            }
        },
        Some(Value::Object(p)) => match (finite(p, "x"), finite(p, "y")) {
            (Some(x), Some(y)) => Place::At { x, y },
            _ => return Err(format!("{what}: place {{x,y}} needs numbers")),
        },
        _ => return Err(format!("{what}: invalid place")),
    };
    Ok(Callout {
        title: title.to_owned(),
        sub: sub.to_owned(),
        place,
    })
}

fn parse_beat(v: &Value, scene: &str, index: usize) -> Res<Beat> {
    let what = format!("{scene}: beat {}", index + 1);
    let o = v
        .as_object()
        .ok_or(format!("{what} must be a JSON object"))?;
    let mark = nonempty(o, "mark")
        .ok_or(format!("{what}: mark is required"))?
        .to_owned();
    // The same rule as the recorder and the narrator: the mark names an audio file.
    if !mark
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(format!("{what}: mark {mark:?} must match [A-Za-z0-9_-]+"));
    }
    let what = format!("{scene}/{mark}");
    let narration = nonempty(o, "narration")
        .ok_or(format!("{what}: narration is required"))?
        .to_owned();
    let wide = o.get("wide").and_then(Value::as_bool).unwrap_or(false);
    let zoom = match o.get("zoom") {
        None | Some(Value::Null) => None,
        Some(z) => match z.as_f64() {
            Some(z) if (1.0..=1.5).contains(&z) => Some(z),
            _ => return Err(format!("{what}: zoom must be between 1.0 and 1.5")),
        },
    };
    let duration = match o.get("duration") {
        None | Some(Value::Null) => None,
        Some(d) => match d.as_f64() {
            Some(d) if d.is_finite() && d > 0.0 && d <= 300.0 => Some(d),
            _ => {
                return Err(format!(
                    "{what}: duration must be finite and between 0 and 300"
                ));
            }
        },
    };
    Ok(Beat {
        mark,
        wide,
        zoom,
        narration,
        spoken: opt_str(o, "spoken", &what)?,
        duration,
        audio: opt_str(o, "audio", &what)?,
        callout: match o.get("callout") {
            None | Some(Value::Null) => None,
            Some(c) => Some(parse_callout(c, &what)?),
        },
    })
}

fn parse_scene(v: &Value, version: u8) -> Res<Scene> {
    let o = v.as_object().ok_or("each scene must be a JSON object")?;
    let id = o.get("id").and_then(Value::as_str).unwrap_or("");
    if id.is_empty()
        || !id
            .bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-'))
    {
        return Err("scene ids must be unique lowercase identifiers".into());
    }
    let kind = match o.get("kind").and_then(Value::as_str) {
        Some("title") => Kind::Title,
        Some("diagram") => Kind::Diagram,
        Some("image") => Kind::Image,
        Some("video") => Kind::Video,
        Some("journey") if version >= 2 => Kind::Journey,
        Some("journey") => return Err(format!("{id}: journey scenes need schema_version 2")),
        _ => return Err(format!("{id}: unsupported scene kind")),
    };
    let duration = match o.get("duration") {
        None | Some(Value::Null) => None,
        Some(d) => match d.as_f64() {
            Some(d) if d.is_finite() && d > 0.0 && d <= 300.0 => Some(d),
            _ => {
                return Err(format!(
                    "{id}: duration must be finite and between 0 and 300"
                ));
            }
        },
    };
    let title = nonempty(o, "title")
        .ok_or(format!("{id}: title is required"))?
        .to_owned();
    let narration = if kind == Kind::Journey {
        if o.contains_key("narration") {
            return Err(format!(
                "{id}: a journey scene has no narration; its beats narrate"
            ));
        }
        None
    } else {
        Some(
            nonempty(o, "narration")
                .ok_or(format!("{id}: narration is required"))?
                .to_owned(),
        )
    };
    let nodes = match o.get("nodes") {
        None | Some(Value::Null) => Vec::new(),
        Some(n) => n
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|s| s.as_str().map(str::to_owned))
                    .collect::<Option<Vec<_>>>()
            })
            .and_then(|x| x)
            .unwrap_or_default(),
    };
    if kind == Kind::Diagram {
        let ok = matches!(o.get("nodes"), Some(Value::Array(a)) if (2..=4).contains(&a.len()) && a.iter().all(|n| n.as_str().is_some_and(|s| !s.trim().is_empty() && s.chars().count() <= 45)));
        if !ok {
            return Err(format!(
                "{id}: diagram needs 2–4 labels, each at most 45 characters"
            ));
        }
    }
    let evidence = match o.get("evidence") {
        Some(Value::Array(a)) if !a.is_empty() => a
            .iter()
            .map(|r| {
                r.as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| "evidence must contain repo-relative file paths".to_owned())
            })
            .collect::<Res<Vec<_>>>()?,
        _ => return Err(format!("{id}: source evidence is required")),
    };
    let mut beats = Vec::new();
    if kind == Kind::Journey {
        let list = match o.get("beats") {
            Some(Value::Array(a)) if !a.is_empty() => a,
            _ => return Err(format!("{id}: a journey needs at least one beat")),
        };
        let mut seen = BTreeSet::new();
        for (i, b) in list.iter().enumerate() {
            let beat = parse_beat(b, id, i)?;
            if !seen.insert(beat.mark.clone()) {
                return Err(format!(
                    "{id}: mark {} is used by two beats; segment ids must be unique",
                    beat.mark
                ));
            }
            beats.push(beat);
        }
        if !matches!(o.get("asset"), Some(Value::String(s)) if !s.trim().is_empty())
            || !matches!(o.get("events"), Some(Value::String(s)) if !s.trim().is_empty())
        {
            return Err(format!("{id}: a journey needs asset (capture) and events"));
        }
    }
    Ok(Scene {
        id: id.to_owned(),
        kind,
        title,
        narration,
        spoken: opt_str(o, "spoken", id)?,
        duration,
        caption: match o.get("caption") {
            None | Some(Value::Null) => None,
            Some(Value::String(s)) if s.is_empty() => None,
            Some(Value::String(s)) => Some(s.clone()),
            Some(_) => return Err(format!("{id}: on-screen caption must fit two lines")),
        },
        nodes,
        asset: o.get("asset").and_then(Value::as_str).map(str::to_owned),
        events: o.get("events").and_then(Value::as_str).map(str::to_owned),
        audio: match o.get("audio") {
            Some(Value::String(s)) if !s.is_empty() => Some(s.clone()),
            _ => None,
        },
        evidence,
        motion: o.get("motion").and_then(Value::as_bool).unwrap_or(true),
        generation: o.get("generation").cloned(),
        beats,
    })
}

/// Profile names a plan may select.
pub const PROFILE_NAMES: [&str; 5] = ["master", "repo-pack", "repo-motion", "web", "custom"];

impl Plan {
    /// Parse and structurally validate a plan (no filesystem access).
    pub fn parse(raw: &Value) -> Res<Plan> {
        let o = raw.as_object().ok_or("plan must be a JSON object")?;
        let version = match o.get("schema_version").and_then(Value::as_u64) {
            Some(1) => 1u8,
            Some(2) => 2u8,
            _ => return Err("schema_version must be 1 or 2".into()),
        };
        let text = |f: &str| {
            nonempty(o, f)
                .map(str::to_owned)
                .ok_or(format!("{f} is required"))
        };
        let (title, audience, repo_root) = (text("title")?, text("audience")?, text("repo_root")?);
        let mut dims = [0u32; 3];
        for (slot, (field, low, high)) in
            dims.iter_mut()
                .zip([("width", 160, 3840), ("height", 90, 3840), ("fps", 1, 60)])
        {
            let n = o.get(field).and_then(|v| {
                if v.is_i64() || v.is_u64() {
                    v.as_i64()
                } else {
                    None
                }
            });
            match n {
                Some(n) if (low..=high).contains(&n) && (field == "fps" || n % 2 == 0) => {
                    *slot = n as u32
                }
                _ => return Err(format!("invalid {field}; dimensions must be even")),
            }
        }
        let list = match o.get("scenes") {
            Some(Value::Array(a)) if !a.is_empty() => a,
            _ => return Err("at least one scene is required".into()),
        };
        let mut scenes = Vec::new();
        let mut ids = BTreeSet::new();
        for s in list {
            let scene = parse_scene(s, version)?;
            if !ids.insert(scene.id.clone()) {
                return Err("scene ids must be unique lowercase identifiers".into());
            }
            scenes.push(scene);
        }
        let mut pronunciations = BTreeMap::new();
        match o.get("pronunciations") {
            None | Some(Value::Null) => {}
            Some(Value::Object(m)) if version >= 2 => {
                for (k, v) in m {
                    let v = v
                        .as_str()
                        .ok_or("pronunciations must map strings to strings")?;
                    pronunciations.insert(k.clone(), v.to_owned());
                }
            }
            Some(Value::Object(_)) => return Err("pronunciations need schema_version 2".into()),
            _ => return Err("pronunciations must be an object".into()),
        }
        for key in ["music", "encode", "poster_at", "badge"] {
            if version < 2 && o.contains_key(key) {
                return Err(format!("{key} needs schema_version 2"));
            }
        }
        let music = match o.get("music") {
            None | Some(Value::Null) => None,
            Some(Value::Object(m)) => Some(Music {
                asset: nonempty(m, "asset")
                    .ok_or("music.asset is required")?
                    .to_owned(),
                bed_lufs: match m.get("bed_lufs") {
                    None => None,
                    Some(v) => match v.as_f64() {
                        Some(n) if (-60.0..=-10.0).contains(&n) => Some(n),
                        _ => return Err("music.bed_lufs must be between -60 and -10".into()),
                    },
                },
                provenance: opt_str(m, "provenance", "music")?,
            }),
            _ => return Err("music must be an object".into()),
        };
        let encode_profile = match o.get("encode") {
            None | Some(Value::Null) => None,
            Some(Value::Object(e)) => match e.get("profile").and_then(Value::as_str) {
                Some(p) if PROFILE_NAMES.contains(&p) => Some(p.to_owned()),
                _ => {
                    return Err(format!(
                        "encode.profile must be one of {}",
                        PROFILE_NAMES.join(", ")
                    ));
                }
            },
            _ => return Err("encode must be an object".into()),
        };
        let poster_at = match o.get("poster_at") {
            None | Some(Value::Null) => None,
            Some(v) => match v.as_f64() {
                Some(n) if n.is_finite() && n >= 0.0 => Some(n),
                _ => return Err("poster_at must be a non-negative number of seconds".into()),
            },
        };
        let badge = opt_str(o, "badge", "plan")?;
        let plan = Plan {
            schema_version: version,
            title,
            audience,
            repo_root,
            width: dims[0],
            height: dims[1],
            fps: dims[2],
            font_file: opt_str(o, "font_file", "plan")?,
            scenes,
            pronunciations,
            music,
            encode_profile,
            audio_lead: match o.get("audio_lead") {
                None | Some(Value::Null) => 0.0,
                Some(v) => v
                    .as_f64()
                    .filter(|l| l.is_finite() && (0.0..=5.0).contains(l))
                    .ok_or("audio_lead must be a number of seconds from 0 to 5")?,
            },
            poster_at,
            badge,
            raw: raw.clone(),
        };
        if let Some(b) = &plan.badge
            && overlay_lines(plan.width, plan.height, b, "badge").len() > 1
        {
            return Err("badge must fit one line; shorten it".into());
        }
        Ok(plan)
    }

    /// Apply `explainer-timing/1`: segment durations replace the plan's, and must be
    /// within one frame of any duration the plan already states.
    pub fn apply_timing(&mut self, timing: &Timing) -> Res<()> {
        if !(timing.lead.is_finite() && (0.0..=5.0).contains(&timing.lead)) {
            return Err("timing lead must be a number of seconds from 0 to 5".into());
        }
        self.audio_lead = timing.lead;
        let frame = 1.0 / f64::from(self.fps);
        let find = |id: &str| timing.segments.iter().find(|s| s.id == id);
        let mut running = 0.0;
        for scene in &mut self.scenes {
            let miss =
                |id: &str| format!("timing has no segment {id}; run explainer-narrate again");
            let ids: Vec<(String, bool)> = if scene.kind == Kind::Journey {
                scene
                    .beats
                    .iter()
                    .map(|b| (format!("{}/{}", scene.id, b.mark), true))
                    .collect()
            } else {
                vec![(scene.id.clone(), false)]
            };
            for (n, (id, _)) in ids.iter().enumerate() {
                let seg = find(id).ok_or_else(|| miss(id))?;
                if (seg.start - running).abs() > frame + 1e-6 {
                    return Err(format!(
                        "{id}: timing starts it at {:.3} s but the scenes before it end at {running:.3} s; the audio would drift from the picture",
                        seg.start
                    ));
                }
                let slot = if scene.kind == Kind::Journey {
                    &mut scene.beats[n].duration
                } else {
                    &mut scene.duration
                };
                if slot.is_some_and(|p| (p - seg.duration).abs() > frame + 1e-6) {
                    return Err(format!(
                        "{id}: plan duration differs from timing by more than one frame"
                    ));
                }
                *slot = Some(seg.duration);
                running += seg.duration;
            }
        }
        Ok(())
    }

    /// Fill journey beat durations (estimating in a preview) and scene totals; every
    /// scene must end up with a duration.
    pub fn resolve_durations(&mut self, preview: bool) -> Res<()> {
        for scene in &mut self.scenes {
            if scene.kind == Kind::Journey {
                let mut total = 0.0;
                for b in &mut scene.beats {
                    if b.duration.is_none() {
                        if !preview {
                            return Err(format!(
                                "{}/{}: beat has no duration; run explainer-narrate (or use --preview to estimate)",
                                scene.id, b.mark
                            ));
                        }
                        b.duration = Some(estimate_beat(&b.narration));
                    }
                    total += b.duration.unwrap_or(0.0);
                }
                scene.duration = Some(total);
            } else if scene.duration.is_none() {
                return Err(format!(
                    "{}: duration must be finite and between 0 and 300",
                    scene.id
                ));
            }
        }
        Ok(())
    }

    /// Total planned seconds.
    pub fn total(&self) -> f64 {
        self.scenes.iter().map(|s| s.duration.unwrap_or(0.0)).sum()
    }

    /// The plan with resolved durations written back (for the delivery's `plan.json`).
    pub fn resolved_value(&self) -> Value {
        let mut v = self.raw.clone();
        if self.audio_lead > 0.0 {
            v["audio_lead"] = serde_json::json!(self.audio_lead);
        }
        if let Some(scenes) = v.get_mut("scenes").and_then(Value::as_array_mut) {
            for (raw, scene) in scenes.iter_mut().zip(&self.scenes) {
                raw["duration"] = serde_json::json!(scene.duration);
                if let Some(beats) = raw.get_mut("beats").and_then(Value::as_array_mut) {
                    for (rb, b) in beats.iter_mut().zip(&scene.beats) {
                        rb["duration"] = serde_json::json!(b.duration);
                    }
                }
            }
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn base() -> Value {
        json!({"schema_version": 1, "title": "Hello", "audience": "New maintainers", "repo_root": ".",
          "width": 320, "height": 180, "fps": 12,
          "scenes": [{"id": "intro", "kind": "title", "duration": 1, "title": "Hello: 100% 'world'",
                      "narration": "Hello there.", "evidence": ["source.py"]}]})
    }

    #[test]
    fn invalid_timing_and_dimensions() {
        for bad in [json!(-1), json!(0), json!(true), json!("1"), json!(301)] {
            let mut p = base();
            p["scenes"][0]["duration"] = bad;
            assert!(Plan::parse(&p).is_err());
        }
        let mut p = base();
        p["width"] = json!(321);
        assert!(Plan::parse(&p).unwrap_err().contains("even"));
        p["width"] = json!(320.5);
        assert!(Plan::parse(&p).is_err());
    }

    #[test]
    fn rejects_nonobject_scenes() {
        for bad in [json!("intro"), json!(null), json!(4), json!([])] {
            let mut p = base();
            p["scenes"] = json!([bad]);
            assert!(Plan::parse(&p).unwrap_err().contains("JSON object"));
        }
    }

    #[test]
    fn v2_fields_need_v2() {
        let mut p = base();
        p["badge"] = json!("x");
        assert!(Plan::parse(&p).unwrap_err().contains("schema_version 2"));
        p["schema_version"] = json!(2);
        assert!(Plan::parse(&p).is_ok());
        let mut p = base();
        p["scenes"][0]["kind"] = json!("journey");
        assert!(Plan::parse(&p).unwrap_err().contains("schema_version 2"));
    }

    #[test]
    fn callout_word_limits_and_zoom() {
        let mut p = base();
        p["schema_version"] = json!(2);
        p["scenes"] = json!([{"id": "t", "kind": "journey", "title": "T", "asset": "a", "events": "e",
            "evidence": ["x"], "beats": [{"mark": "m", "narration": "n",
            "callout": {"title": "one two three four five six seven", "sub": ""}}]}]);
        assert!(Plan::parse(&p).unwrap_err().contains("6 words"));
        p["scenes"][0]["beats"][0]["callout"] =
            json!({"title": "ok", "sub": "a b c d e f g h i j k l m"});
        assert!(Plan::parse(&p).unwrap_err().contains("12 words"));
        p["scenes"][0]["beats"][0]["callout"] = json!({"title": "ok"});
        p["scenes"][0]["beats"][0]["zoom"] = json!(2.0);
        assert!(Plan::parse(&p).unwrap_err().contains("zoom"));
    }

    #[test]
    fn wrap_matches_textwrap_for_plain_text() {
        assert_eq!(wrap("aaa bbb ccc", 7), ["aaa bbb", "ccc"]);
        assert_eq!(wrap("  a   b ", 10), ["a b"]);
        assert_eq!(caption_groups("Hello there."), ["Hello there."]);
        assert!(caption_minimum(&"Many words ".repeat(300)) > 100.0);
    }

    #[test]
    fn timing_overrides_and_checks_frames() {
        let mut plan = Plan::parse(&base()).unwrap();
        let t = Timing {
            schema: "explainer-timing/1".into(),
            lead: 0.0,
            segments: vec![TimingSegment {
                id: "intro".into(),
                start: 0.0,
                duration: 1.05,
            }],
        };
        plan.apply_timing(&t).unwrap();
        assert_eq!(plan.scenes[0].duration, Some(1.05));
        let t = Timing {
            schema: "explainer-timing/1".into(),
            lead: 0.0,
            segments: vec![TimingSegment {
                id: "intro".into(),
                start: 0.0,
                duration: 2.0,
            }],
        };
        assert!(plan.apply_timing(&t).is_err());
    }

    #[test]
    fn timing_start_must_follow_the_scenes_before_it() {
        let mut p = base();
        let second = json!({"id": "next", "kind": "title", "duration": 1, "title": "N", "narration": "Hello.", "evidence": ["x"]});
        p["scenes"].as_array_mut().unwrap().push(second);
        let seg = |id: &str, start: f64| TimingSegment {
            id: id.into(),
            start,
            duration: 1.0,
        };
        let mut plan = Plan::parse(&p).unwrap();
        let drift = Timing {
            schema: "explainer-timing/1".into(),
            lead: 0.0,
            segments: vec![seg("intro", 0.0), seg("next", 1.4)],
        };
        assert!(plan.apply_timing(&drift).unwrap_err().contains("drift"));
        let ok = Timing {
            schema: "explainer-timing/1".into(),
            lead: 0.0,
            segments: vec![seg("intro", 0.0), seg("next", 1.0)],
        };
        plan.apply_timing(&ok).unwrap();
    }

    #[test]
    fn beat_durations_are_required_for_delivery() {
        let mut p = base();
        p["schema_version"] = json!(2);
        p["scenes"] = json!([{"id": "t", "kind": "journey", "title": "T", "asset": "a", "events": "e",
            "evidence": ["x"], "beats": [{"mark": "m", "narration": "five words in this beat"}]}]);
        let mut plan = Plan::parse(&p).unwrap();
        assert!(plan.resolve_durations(false).is_err());
        plan.resolve_durations(true).unwrap();
        assert!((plan.scenes[0].duration.unwrap() - (5.0 / 2.6 + 0.8)).abs() < 1e-9);
    }
}
