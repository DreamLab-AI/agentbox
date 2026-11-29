//! The fields of a retimed `plan.json` that the mix and the captions read.
//!
//! A plan describes a programme as scenes. An ordinary scene is one narration segment with id
//! `<scene>`; a scene with `"kind": "journey"` is split into beats, each its own segment with
//! id `<scene>/<mark>`. After narration has been timed every scene (or, for a journey, every
//! beat) carries a `duration` in seconds, and the programme length is their sum.
//!
//! Only these fields are read; every other field is ignored, so a full production plan can be
//! passed as it is:
//!
//! | Field | Used for |
//! |---|---|
//! | `schema_version` | must be 1 or 2 |
//! | `scenes[].id` | segment ids; unique lower-case identifiers |
//! | `scenes[].kind` | `"journey"` selects beats |
//! | `scenes[].narration` | written narration of an ordinary scene (sentence count) |
//! | `scenes[].duration` | programme length (mix only) |
//! | `scenes[].beats[].mark` | segment id suffix; unique per scene |
//! | `scenes[].beats[].narration` | written narration of a beat (sentence count) |
//! | `scenes[].beats[].duration` | programme length (mix only) |
//! | `music.asset` | root-relative path of the optional music bed (mix only) |
//! | `music.bed_lufs` | bed level in the finished programme, in LUFS (mix only) |
//!
//! ```
//! use programme_mix::plan::Plan;
//! let plan = Plan::from_json(br#"{"schema_version": 2,
//!   "scenes": [{"id": "intro", "narration": "Hello. Welcome.", "duration": 3.0},
//!              {"id": "tour", "kind": "journey", "beats": [
//!                {"mark": "ch1", "narration": "Click here.", "duration": 2.5}]}],
//!   "music": {"asset": "audio/bed.wav", "bed_lufs": -38}}"#)?;
//! let ids: Vec<String> = plan.segments().into_iter().map(|s| s.id).collect();
//! assert_eq!(ids, ["intro", "tour/ch1"]);
//! assert_eq!(plan.programme_seconds()?, 5.5);
//! assert_eq!(plan.music.and_then(|m| m.asset).as_deref(), Some("audio/bed.wav"));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use crate::{captions::split_sentences, timing::Timing};
use serde::Deserialize;
use std::{collections::BTreeSet, error::Error, fs, path::Path};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Clone, Debug, Deserialize)]
struct Beat {
    mark: String,
    narration: Option<String>,
    duration: Option<f64>,
}

#[derive(Clone, Debug, Deserialize)]
struct Scene {
    id: String,
    kind: Option<String>,
    narration: Option<String>,
    duration: Option<f64>,
    #[serde(default)]
    beats: Vec<Beat>,
}

impl Scene {
    fn is_journey(&self) -> bool {
        self.kind.as_deref() == Some("journey")
    }
}

/// The `music` block of a plan.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Music {
    /// Path of the bed, relative to the production root.
    pub asset: Option<String>,
    /// Target loudness of the bed in the finished programme, in LUFS.
    pub bed_lufs: Option<f64>,
}

/// One narration segment of a plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanSegment {
    /// `<scene>` or `<scene>/<mark>`.
    pub id: String,
    /// The scene id.
    pub scene: String,
    /// Written narration.
    pub written: String,
}

/// The fields of `plan.json` that the mix and the captions read; see the [module
/// documentation](self) for the list.
#[derive(Clone, Debug, Deserialize)]
pub struct Plan {
    schema_version: Option<u32>,
    #[serde(default)]
    scenes: Vec<Scene>,
    /// The optional music bed.
    pub music: Option<Music>,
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

impl Plan {
    /// Read and validate a plan file.
    ///
    /// # Errors
    ///
    /// As [`Plan::from_json`], plus an unreadable file. Messages name the file.
    pub fn load(path: &Path) -> Result<Self> {
        let bytes =
            fs::read(path).map_err(|e| format!("cannot read plan {}: {e}", path.display()))?;
        Self::from_json(&bytes).map_err(|e| format!("plan {}: {e}", path.display()).into())
    }

    /// Parse and validate a plan.
    ///
    /// # Errors
    ///
    /// Fails on malformed JSON, a `schema_version` other than 1 or 2, no scenes, an unsafe or
    /// duplicate scene id or beat mark, a scene or beat without narration, or a journey scene
    /// with scene-level narration or no beats.
    pub fn from_json(bytes: &[u8]) -> Result<Self> {
        let plan: Self = serde_json::from_slice(bytes)?;
        plan.check()?;
        Ok(plan)
    }

    fn check(&self) -> Result<()> {
        if !matches!(self.schema_version, Some(1 | 2)) {
            return Err("plan needs schema_version 1 or 2".into());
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
            if scene.is_journey() {
                if scene.narration.is_some() {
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

    /// The narration segments in programme order.
    #[must_use]
    pub fn segments(&self) -> Vec<PlanSegment> {
        let mut out = Vec::new();
        for scene in &self.scenes {
            if scene.is_journey() {
                for beat in &scene.beats {
                    out.push(PlanSegment {
                        id: format!("{}/{}", scene.id, beat.mark),
                        scene: scene.id.clone(),
                        written: beat.narration.clone().unwrap_or_default(),
                    });
                }
            } else {
                out.push(PlanSegment {
                    id: scene.id.clone(),
                    scene: scene.id.clone(),
                    written: scene.narration.clone().unwrap_or_default(),
                });
            }
        }
        out
    }

    /// Length of the programme: the sum of the scene (or beat) durations of a retimed plan.
    ///
    /// # Errors
    ///
    /// Fails when a scene (or, for a journey scene, a beat) has no `duration`: the plan's
    /// narration has not been timed.
    pub fn programme_seconds(&self) -> Result<f64> {
        let mut total = 0.0;
        for scene in &self.scenes {
            if scene.is_journey() {
                for beat in &scene.beats {
                    total += beat.duration.ok_or_else(|| {
                        format!(
                            "{}/{}: beat has no duration; time the narration first",
                            scene.id, beat.mark
                        )
                    })?;
                }
            } else {
                total += scene.duration.ok_or_else(|| {
                    format!(
                        "{}: scene has no duration; time the narration first",
                        scene.id
                    )
                })?;
            }
        }
        Ok(total)
    }

    /// Check that a timing file covers exactly this plan's segments, in order, with one
    /// timed sentence per written sentence.
    ///
    /// # Errors
    ///
    /// Fails naming the first missing, extra or misplaced segment, or a sentence count that
    /// differs from the written narration (as split by
    /// [`split_sentences`]).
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timing::{SCHEMA, Segment, Sentence};
    use serde_json::json;

    fn plan(value: &serde_json::Value) -> Result<Plan> {
        Plan::from_json(&serde_json::to_vec(value).unwrap())
    }

    fn sample() -> serde_json::Value {
        json!({
            "schema_version": 2, "repo_root": "repo", "fps": 24, "width": 1280,
            "pronunciations": {"x": "y"},
            "scenes": [
                {"id": "intro", "kind": "title", "asset": "a.png",
                 "narration": "One. Two.", "duration": 3.0},
                {"id": "tour", "kind": "journey", "beats": [
                    {"mark": "ch1", "narration": "Three.", "duration": 2.0},
                    {"mark": "ch1-Result", "narration": "Four.", "duration": 1.5}]}
            ],
            "music": {"asset": "audio/bed.wav", "bed_lufs": -40, "prompt": "ignored"}
        })
    }

    fn segment(id: &str, sentences: usize) -> Segment {
        Segment {
            id: id.into(),
            scene: id.split('/').next().unwrap().into(),
            start: 0.0,
            duration: 1.0,
            audio: "a.wav".into(),
            audio_sha256: "00".into(),
            sentences: (0..sentences)
                .map(|i| Sentence {
                    text: format!("S{i}."),
                    start: 0.0,
                    end: 0.1,
                })
                .collect(),
        }
    }

    fn timing(segments: Vec<Segment>) -> Timing {
        Timing {
            schema: SCHEMA.into(),
            lead: 0.3,
            segments,
        }
    }

    #[test]
    fn unknown_fields_are_ignored_and_segments_follow_scenes_and_beats() {
        let p = plan(&sample()).unwrap();
        let ids: Vec<String> = p.segments().into_iter().map(|s| s.id).collect();
        assert_eq!(ids, ["intro", "tour/ch1", "tour/ch1-Result"]);
        assert_eq!(p.programme_seconds().unwrap(), 6.5);
        assert_eq!(
            p.music,
            Some(Music {
                asset: Some("audio/bed.wav".into()),
                bed_lufs: Some(-40.0)
            })
        );
    }

    #[test]
    fn structural_errors_are_refused() {
        let mut v = sample();
        v["schema_version"] = json!(3);
        assert!(plan(&v).is_err());
        let mut v = sample();
        v["scenes"][1]["id"] = json!("intro");
        assert!(plan(&v).unwrap_err().to_string().contains("unique"));
        let mut v = sample();
        v["scenes"][1]["narration"] = json!("Scene level.");
        assert!(plan(&v).unwrap_err().to_string().contains("journey"));
        let mut v = sample();
        v["scenes"][0]["narration"] = json!("  ");
        assert!(plan(&v).unwrap_err().to_string().contains("narration"));
        let mut v = sample();
        v["scenes"][1]["beats"] = json!([]);
        assert!(plan(&v).unwrap_err().to_string().contains("beats"));
        assert!(plan(&json!({"schema_version": 2, "scenes": []})).is_err());
    }

    #[test]
    fn an_untimed_plan_has_no_programme_length() {
        let mut v = sample();
        v["scenes"][1]["beats"][0]
            .as_object_mut()
            .unwrap()
            .remove("duration");
        let e = plan(&v).unwrap().programme_seconds().unwrap_err();
        assert!(e.to_string().contains("tour/ch1"), "{e}");
    }

    #[test]
    fn timing_must_match_segments_and_sentence_counts() {
        let p = plan(&sample()).unwrap();
        let good = || {
            vec![
                segment("intro", 2),
                segment("tour/ch1", 1),
                segment("tour/ch1-Result", 1),
            ]
        };
        p.check_timing(&timing(good())).unwrap();
        let mut short = good();
        short.pop();
        assert!(p.check_timing(&timing(short)).is_err());
        let mut extra = good();
        extra.push(segment("outro", 1));
        assert!(
            p.check_timing(&timing(extra))
                .unwrap_err()
                .to_string()
                .contains("extra")
        );
        let mut renamed = good();
        renamed[1].id = "tour/ch2".into();
        assert!(p.check_timing(&timing(renamed)).is_err());
        let mut counted = good();
        counted[0] = segment("intro", 1);
        assert!(
            p.check_timing(&timing(counted))
                .unwrap_err()
                .to_string()
                .contains("sentences")
        );
    }
}
