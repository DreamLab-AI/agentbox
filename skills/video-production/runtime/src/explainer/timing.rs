//! The `explainer-timing/1` file: where every sentence of narration sits on the programme clock.
//!
//! `explainer-narrate` writes it; `programme-mix` and `explainer-captions` read it. Every time
//! is in seconds on the programme timeline, and speech is never stretched or compressed, so a
//! sentence's `end - start` is the measured length of its synthesised audio.
use serde::{Deserialize, Serialize};
use std::error::Error;

/// The value of `schema` in a timing file.
pub const SCHEMA: &str = "explainer-timing/1";

/// Tolerance, in seconds, when comparing times that were rounded to microseconds.
const EPSILON: f64 = 1e-5;

/// One spoken sentence and where it plays.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sentence {
    /// The written sentence (never the phonetic spelling sent to the voice).
    pub text: String,
    /// Programme time at which the sentence starts, in seconds.
    pub start: f64,
    /// Programme time at which the sentence ends, in seconds.
    pub end: f64,
}

/// One narration segment: a whole scene, or one beat of a journey scene.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Segment {
    /// `<scene>` or `<scene>/<mark>`.
    pub id: String,
    /// The scene this segment belongs to.
    pub scene: String,
    /// Programme time at which the segment starts, in seconds.
    pub start: f64,
    /// Length of the segment on the timeline: lead, speech and breathing room.
    pub duration: f64,
    /// Root-relative path of the segment's WAV file.
    pub audio: String,
    /// Lower-case hex SHA-256 of the WAV file.
    pub audio_sha256: String,
    /// The sentences, in order.
    pub sentences: Vec<Sentence>,
}

/// The whole timing file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Timing {
    /// Always [`SCHEMA`].
    pub schema: String,
    /// Silence before the first sentence of each segment, in seconds.
    pub lead: f64,
    /// The segments in programme order.
    pub segments: Vec<Segment>,
}

impl Timing {
    /// Parse and validate a timing file.
    ///
    /// # Errors
    ///
    /// Fails on malformed JSON, a wrong schema tag, a non-finite or negative time, segments
    /// out of order, or a sentence that falls outside its segment or overlaps its neighbour.
    ///
    /// ```
    /// use video_production_runtime::explainer::timing::Timing;
    /// let json = r#"{"schema":"explainer-timing/1","lead":0.3,"segments":[{"id":"a","scene":"a",
    ///   "start":0.0,"duration":3.0,"audio":"n/a.wav","audio_sha256":"00",
    ///   "sentences":[{"text":"Hello.","start":0.3,"end":1.2}]}]}"#;
    /// let timing = Timing::from_json(json.as_bytes())?;
    /// assert_eq!(timing.segments[0].sentences[0].end, 1.2);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn from_json(bytes: &[u8]) -> Result<Self, Box<dyn Error>> {
        let timing: Timing = serde_json::from_slice(bytes)?;
        timing.validate()?;
        Ok(timing)
    }

    /// Check the invariants documented on [`Timing::from_json`].
    ///
    /// # Errors
    ///
    /// Returns a one-line description of the first violated invariant.
    pub fn validate(&self) -> Result<(), Box<dyn Error>> {
        if self.schema != SCHEMA {
            return Err(format!("timing schema is {:?}, expected {SCHEMA:?}", self.schema).into());
        }
        if !(self.lead.is_finite() && self.lead >= 0.0) {
            return Err("timing lead must be a finite non-negative number".into());
        }
        let mut previous_end = 0.0_f64;
        for segment in &self.segments {
            let id = &segment.id;
            if !(segment.start.is_finite() && segment.duration.is_finite())
                || segment.start < 0.0
                || segment.duration <= 0.0
            {
                return Err(format!(
                    "{id}: segment start and duration must be finite and positive"
                )
                .into());
            }
            if segment.start + EPSILON < previous_end {
                return Err(
                    format!("{id}: segment starts before the previous segment ends").into(),
                );
            }
            previous_end = segment.start + segment.duration;
            let mut cursor = segment.start;
            for sentence in &segment.sentences {
                if !(sentence.start.is_finite() && sentence.end.is_finite())
                    || sentence.end <= sentence.start
                {
                    return Err(format!(
                        "{id}: sentence {:?} has an invalid time range",
                        sentence.text
                    )
                    .into());
                }
                if sentence.start + EPSILON < cursor || sentence.end > previous_end + EPSILON {
                    return Err(format!(
                        "{id}: sentence {:?} overlaps its neighbour or leaves its segment",
                        sentence.text
                    )
                    .into());
                }
                cursor = sentence.end;
            }
        }
        Ok(())
    }

    /// Programme time at which the last segment ends, in seconds.
    #[must_use]
    pub fn end(&self) -> f64 {
        self.segments
            .last()
            .map_or(0.0, |segment| segment.start + segment.duration)
    }
}

/// Round to microseconds so that written times are stable across runs.
#[must_use]
pub fn round_micro(seconds: f64) -> f64 {
    (seconds * 1e6).round() / 1e6
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Timing {
        Timing {
            schema: SCHEMA.into(),
            lead: 0.3,
            segments: vec![Segment {
                id: "a".into(),
                scene: "a".into(),
                start: 0.0,
                duration: 4.0,
                audio: "n/a.wav".into(),
                audio_sha256: "00".into(),
                sentences: vec![
                    Sentence {
                        text: "One.".into(),
                        start: 0.3,
                        end: 1.0,
                    },
                    Sentence {
                        text: "Two.".into(),
                        start: 1.25,
                        end: 2.0,
                    },
                ],
            }],
        }
    }

    #[test]
    fn a_consistent_file_validates_and_reports_its_end() {
        let timing = sample();
        timing.validate().unwrap();
        assert_eq!(timing.end(), 4.0);
    }

    #[test]
    fn overlapping_sentences_are_refused() {
        let mut timing = sample();
        timing.segments[0].sentences[1].start = 0.9;
        assert!(
            timing
                .validate()
                .unwrap_err()
                .to_string()
                .contains("overlaps")
        );
    }

    #[test]
    fn a_sentence_beyond_its_segment_is_refused() {
        let mut timing = sample();
        timing.segments[0].sentences[1].end = 4.5;
        assert!(timing.validate().is_err());
    }

    #[test]
    fn a_wrong_schema_is_refused() {
        let mut timing = sample();
        timing.schema = "other/1".into();
        assert!(timing.validate().is_err());
    }

    #[test]
    fn rounding_is_to_microseconds() {
        assert_eq!(round_micro(1.234_567_89), 1.234_568);
    }
}
