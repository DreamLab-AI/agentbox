//! Captions: WebVTT and SRT cues from sentence times, and coarse scene-paced cues for previews.
//!
//! # Rules for timed cues
//!
//! * Cue text is the **written** narration, never the phonetic spelling sent to the voice.
//! * A cue is at most two lines of 42 characters. A sentence that does not fit is split at
//!   clause boundaries (after `,` `;` `:` or a dash), and a clause that still does not fit is
//!   split at word boundaries.
//! * Cues within a sentence share the sentence's time in proportion to their characters.
//! * A cue shows for at least one second and at most 25 characters per second. A cue that is
//!   too short is first extended into the silence that follows it (up to the next cue, or the
//!   end of its segment), then merged with a neighbouring cue if the two fit in two lines.
//!   If neither helps the line is **refused**, naming the segment: that is a "shorten or
//!   merge this line" error for the author, not something to paper over.
use crate::explainer::{
    narrate::PlanView,
    timing::{Timing, round_micro},
};
use std::{error::Error, fmt, fs, path::Path};

/// Characters per caption line.
pub const LINE_CHARS: usize = 42;
/// Lines per cue.
pub const MAX_LINES: usize = 2;
/// Fastest reading speed accepted, in characters per second.
pub const MAX_CPS: f64 = 25.0;
/// Shortest time a cue stays on screen, in seconds.
pub const MIN_CUE_SECONDS: f64 = 1.0;

const EPS: f64 = 1e-9;

/// One caption cue.
#[derive(Clone, Debug, PartialEq)]
pub struct Cue {
    /// Programme time at which the cue appears, in seconds.
    pub start: f64,
    /// Programme time at which the cue disappears, in seconds.
    pub end: f64,
    /// The written text, wrapped to at most two lines with `\n`.
    pub text: String,
}

/// Why a line cannot be captioned.
#[derive(Debug, PartialEq)]
pub struct CaptionError {
    /// The narration segment concerned.
    pub segment: String,
    /// What is wrong and what to do.
    pub reason: String,
}

impl fmt::Display for CaptionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.segment, self.reason)
    }
}

impl Error for CaptionError {}

fn chars(text: &str) -> usize {
    text.chars().count()
}

/// Split written narration into sentences.
///
/// A sentence ends at `.`, `!` or `?` (optionally followed by closing quotes or brackets) and
/// whitespace, when the next word does not start with a lower-case letter; `e.g. the` and
/// `cognitum.one` therefore stay whole. Whitespace is normalised.
///
/// ```
/// use video_production_runtime::explainer::captions::split_sentences;
/// assert_eq!(
///     split_sentences("It opens.  One click books it, e.g. now. Done!"),
///     ["It opens.", "One click books it, e.g. now.", "Done!"]
/// );
/// ```
#[must_use]
pub fn split_sentences(text: &str) -> Vec<String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut sentences = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    for (i, word) in words.iter().enumerate() {
        current.push(word);
        let trimmed = word.trim_end_matches(['"', '\'', ')', ']', '”', '’']);
        let ends = trimmed.ends_with(['.', '!', '?', '…']);
        let next_continues = words
            .get(i + 1)
            .and_then(|w| {
                w.trim_start_matches(['"', '\'', '(', '[', '“', '‘'])
                    .chars()
                    .next()
            })
            .is_some_and(char::is_lowercase);
        if ends && !next_continues {
            sentences.push(current.join(" "));
            current.clear();
        }
    }
    if !current.is_empty() {
        sentences.push(current.join(" "));
    }
    sentences
}

/// Greedy word wrap at `width` characters; a word longer than `width` is broken.
///
/// ```
/// use video_production_runtime::explainer::captions::wrap;
/// assert_eq!(wrap("one two three", 7), ["one two", "three"]);
/// ```
#[must_use]
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let mut word = word.to_owned();
        while chars(&word) > width {
            if !line.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            let head: String = word.chars().take(width).collect();
            word = word.chars().skip(width).collect();
            lines.push(head);
        }
        if word.is_empty() {
            continue;
        }
        if line.is_empty() {
            line = word;
        } else if chars(&line) + 1 + chars(&word) <= width {
            line.push(' ');
            line.push_str(&word);
        } else {
            lines.push(std::mem::replace(&mut line, word));
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

fn fits(text: &str) -> bool {
    wrap(text, LINE_CHARS).len() <= MAX_LINES
}

fn display(text: &str) -> String {
    wrap(text, LINE_CHARS).join("\n")
}

fn is_dash(word: &str) -> bool {
    matches!(word, "—" | "–" | "-" | "--")
}

/// Pack `units` greedily into cues that fit two lines, joining with spaces.
fn pack(units: &[String]) -> Vec<String> {
    let mut cues: Vec<String> = Vec::new();
    for unit in units {
        if let Some(last) = cues.last_mut() {
            let joined = format!("{last} {unit}");
            if fits(&joined) {
                *last = joined;
                continue;
            }
        }
        cues.push(unit.clone());
    }
    cues
}

/// Split one sentence into cue texts: whole if it fits two lines, else at clauses, then words.
///
/// ```
/// use video_production_runtime::explainer::captions::chunk_sentence;
/// let s = "One click books the slot for the whole team, and the confirmation arrives by email within a minute.";
/// let cues = chunk_sentence(s);
/// assert_eq!(cues.len(), 2);
/// assert!(cues[0].ends_with("team,"));
/// ```
#[must_use]
pub fn chunk_sentence(sentence: &str) -> Vec<String> {
    let sentence = sentence.split_whitespace().collect::<Vec<_>>().join(" ");
    if fits(&sentence) {
        return vec![sentence];
    }
    let mut clauses: Vec<String> = Vec::new();
    let mut open: Vec<&str> = Vec::new();
    for word in sentence.split(' ') {
        open.push(word);
        if word.ends_with([',', ';', ':']) || is_dash(word) {
            clauses.push(open.join(" "));
            open.clear();
        }
    }
    if !open.is_empty() {
        clauses.push(open.join(" "));
    }
    let mut units: Vec<String> = Vec::new();
    for clause in clauses {
        if fits(&clause) {
            units.push(clause);
        } else {
            let words: Vec<String> = clause
                .split(' ')
                .flat_map(|w| wrap(w, LINE_CHARS * MAX_LINES))
                .collect();
            units.extend(pack(&words));
        }
    }
    pack(&units)
}

/// Seconds a cue of this text needs: at least one second, and no faster than [`MAX_CPS`].
fn needed(text: &str) -> f64 {
    MIN_CUE_SECONDS.max(chars(text) as f64 / MAX_CPS)
}

/// The least time the captions of `written` need on screen, in seconds.
///
/// This is the reading floor that narration retiming applies: the sum over the cues of
/// [`chunk_sentence`] of their individual minimum.
///
/// ```
/// use video_production_runtime::explainer::captions::reading_minimum;
/// assert_eq!(reading_minimum("A short line."), 1.0);
/// assert!(reading_minimum(&"A complex explanation takes time to read. ".repeat(10)) >= 15.0);
/// ```
#[must_use]
pub fn reading_minimum(written: &str) -> f64 {
    split_sentences(written)
        .iter()
        .flat_map(|s| chunk_sentence(s))
        .map(|cue| needed(&cue))
        .sum()
}

/// Share `total` seconds between cues by character count, giving every cue at least one second
/// when the total allows it.
fn allocate(texts: &[String], total: f64) -> Vec<f64> {
    let weights: Vec<f64> = texts.iter().map(|t| chars(t) as f64).collect();
    let mut fixed = vec![false; texts.len()];
    let mut durations = vec![0.0; texts.len()];
    loop {
        let free_total = total - fixed.iter().filter(|f| **f).count() as f64 * MIN_CUE_SECONDS;
        let free_weight: f64 = weights
            .iter()
            .zip(&fixed)
            .filter(|(_, f)| !**f)
            .map(|(w, _)| w)
            .sum();
        let mut changed = false;
        for i in 0..texts.len() {
            if fixed[i] {
                durations[i] = MIN_CUE_SECONDS;
                continue;
            }
            durations[i] = free_total * weights[i] / free_weight;
            if durations[i] < MIN_CUE_SECONDS - EPS {
                fixed[i] = true;
                changed = true;
            }
        }
        if !changed {
            return durations;
        }
    }
}

/// Merge the adjacent pair of cue texts with the least combined length that still fits two
/// lines. Returns `false` when no pair can merge.
fn merge_smallest(texts: &mut Vec<String>) -> bool {
    let best = (0..texts.len().saturating_sub(1))
        .filter(|&i| fits(&format!("{} {}", texts[i], texts[i + 1])))
        .min_by_key(|&i| chars(&texts[i]) + chars(&texts[i + 1]));
    let Some(i) = best else { return false };
    let next = texts.remove(i + 1);
    texts[i] = format!("{} {next}", texts[i]);
    true
}

fn sentence_cues(sentence: &crate::explainer::timing::Sentence) -> Vec<Cue> {
    let mut texts = chunk_sentence(&sentence.text);
    let total = sentence.end - sentence.start;
    while texts.len() > 1
        && total + EPS < texts.len() as f64 * MIN_CUE_SECONDS
        && merge_smallest(&mut texts)
    {}
    let durations = allocate(&texts, total);
    let mut cursor = sentence.start;
    let mut cues = Vec::with_capacity(texts.len());
    for (text, duration) in texts.into_iter().zip(durations) {
        cues.push(Cue {
            start: cursor,
            end: cursor + duration,
            text,
        });
        cursor += duration;
    }
    if let Some(last) = cues.last_mut() {
        last.end = sentence.end;
    }
    cues
}

/// Build timed cues for a whole programme.
///
/// A cue that is shorter than it needs to be (one second, or 25 characters per second) is
/// helped in this order, and only refused when none of it works:
///
/// 1. **Linger**: it stays up after the speech ends, up to the next cue or the end of its
///    segment.
/// 2. **Pre-roll**: it appears slightly before the speech starts, back to the end of the
///    previous cue (or the start of the segment). This is ordinary subtitling practice and is
///    never more than the silence that was already there.
/// 3. **Merge**: it is joined with a neighbouring cue when both fit two lines.
/// 4. **Re-chunk**: it is joined with a neighbouring cue and the joined text is split again at
///    clauses and words, with the time of both shared out by characters.
///
/// # Errors
///
/// A [`CaptionError`] naming the segment when a line is still too short or too fast to read:
/// speech faster than 25 characters per second is a "shorten or split this line" error.
pub fn cues_from_timing(timing: &Timing) -> Result<Vec<Cue>, CaptionError> {
    let mut all = Vec::new();
    // End of the previous cue anywhere in the programme: pre-roll never reaches back past it.
    let mut previous_end = 0.0_f64;
    for segment in &timing.segments {
        let mut cues: Vec<Cue> = segment.sentences.iter().flat_map(sentence_cues).collect();
        let segment_start = segment.start;
        let segment_end = segment.start + segment.duration;
        let mut rechunks_left = cues.len() * 2 + 4;
        let mut i = 0;
        while i < cues.len() {
            let floor = if i > 0 {
                cues[i - 1].end
            } else {
                previous_end.max(segment_start)
            };
            let ceiling = cues.get(i + 1).map_or(segment_end, |next| next.start);
            let required = needed(&cues[i].text);
            let mut shortfall = required - (cues[i].end - cues[i].start);
            if shortfall > EPS {
                let linger = shortfall.min((ceiling - cues[i].end).max(0.0));
                cues[i].end += linger;
                shortfall -= linger;
            }
            if shortfall > EPS {
                let pre_roll = shortfall.min((cues[i].start - floor).max(0.0));
                cues[i].start -= pre_roll;
                shortfall -= pre_roll;
            }
            if shortfall <= EPS {
                i += 1;
                continue;
            }
            // Still short: merge with a neighbour, else split the joined text afresh.
            let neighbour = if i + 1 < cues.len() {
                i + 1
            } else if i > 0 {
                i - 1
            } else {
                usize::MAX
            };
            if neighbour != usize::MAX {
                let (a, b) = (i.min(neighbour), i.max(neighbour));
                let joined = format!("{} {}", cues[a].text, cues[b].text);
                let (start, end) = (cues[a].start, cues[b].end);
                if fits(&joined) {
                    cues.splice(
                        a..=b,
                        [Cue {
                            start,
                            end,
                            text: joined,
                        }],
                    );
                    i = a;
                    continue;
                }
                if rechunks_left > 0 {
                    rechunks_left -= 1;
                    let texts = chunk_sentence(&joined);
                    let mut cursor = start;
                    let replacement: Vec<Cue> = texts
                        .iter()
                        .zip(allocate(&texts, end - start))
                        .map(|(text, duration)| {
                            let cue = Cue {
                                start: cursor,
                                end: cursor + duration,
                                text: text.clone(),
                            };
                            cursor += duration;
                            cue
                        })
                        .collect();
                    cues.splice(a..=b, replacement);
                    i = a;
                    continue;
                }
            }
            let cue = &cues[i];
            let seconds = cue.end - cue.start;
            let reason = if seconds < MIN_CUE_SECONDS - EPS {
                format!(
                    "caption {:?} can stay up for only {seconds:.2} s (minimum {MIN_CUE_SECONDS} s); lengthen or merge this line",
                    cue.text
                )
            } else {
                format!(
                    "caption {:?} needs {:.0} characters per second (limit {MAX_CPS}); shorten or split this line",
                    cue.text,
                    chars(&cue.text) as f64 / seconds
                )
            };
            return Err(CaptionError {
                segment: segment.id.clone(),
                reason,
            });
        }
        if let Some(last) = cues.last() {
            previous_end = last.end;
        }
        all.extend(cues.into_iter().map(|c| Cue {
            start: round_micro(c.start),
            end: round_micro(c.end),
            text: display(&c.text),
        }));
    }
    Ok(all)
}

/// Coarse scene-paced cues: the port of the Python `captions`, for previews without timing.
///
/// Each scene's narration is wrapped to groups of two 42-character lines; every group gets its
/// own minimum (`max(1, chars / 25)` seconds) and the scene's slack is shared by character
/// count. These cues are *not* aligned to speech.
///
/// `scenes` holds `(duration seconds, written narration)` in programme order.
///
/// ```
/// use video_production_runtime::explainer::captions::scene_paced_cues;
/// let cues = scene_paced_cues(&[(4.0, "A short line.".to_owned()), (2.0, "Next.".to_owned())]);
/// assert_eq!(cues.len(), 2);
/// assert_eq!((cues[1].start, cues[1].end), (4.0, 5.0 + 1.0));
/// ```
#[must_use]
pub fn scene_paced_cues(scenes: &[(f64, String)]) -> Vec<Cue> {
    let mut cues = Vec::new();
    let mut offset = 0.0;
    for (duration, narration) in scenes {
        let lines = wrap(narration, LINE_CHARS);
        let groups: Vec<String> = lines.chunks(MAX_LINES).map(|c| c.join("\n")).collect();
        let minima: Vec<f64> = groups
            .iter()
            .map(|g| MIN_CUE_SECONDS.max(chars(&g.replace('\n', " ")) as f64 / MAX_CPS))
            .collect();
        let slack = (duration - minima.iter().sum::<f64>()).max(0.0);
        let total_len: usize = groups.iter().map(|g| chars(g)).sum();
        let mut cursor = offset;
        for (group, minimum) in groups.into_iter().zip(minima) {
            let span = minimum + slack * chars(&group) as f64 / total_len.max(1) as f64;
            cues.push(Cue {
                start: cursor,
                end: cursor + span,
                text: group,
            });
            cursor += span;
        }
        offset += duration;
    }
    cues
}

/// `HH:MM:SS<sep>mmm` with millisecond rounding.
fn stamp(seconds: f64, separator: char) -> String {
    let ms = (seconds * 1000.0).round() as u64;
    format!(
        "{:02}:{:02}:{:02}{separator}{:03}",
        ms / 3_600_000,
        ms / 60_000 % 60,
        ms / 1000 % 60,
        ms % 1000
    )
}

/// Render cues as WebVTT (header, `.` millisecond separator, `& < >` escaped).
///
/// ```
/// use video_production_runtime::explainer::captions::{render_vtt, Cue};
/// let vtt = render_vtt(&[Cue { start: 0.3, end: 2.0, text: "R&D works.".into() }]);
/// assert_eq!(vtt, "WEBVTT\n\n1\n00:00:00.300 --> 00:00:02.000\nR&amp;D works.\n\n");
/// ```
#[must_use]
pub fn render_vtt(cues: &[Cue]) -> String {
    let mut out = String::from("WEBVTT\n\n");
    for (i, cue) in cues.iter().enumerate() {
        let text = cue
            .text
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        out.push_str(&format!(
            "{}\n{} --> {}\n{text}\n\n",
            i + 1,
            stamp(cue.start, '.'),
            stamp(cue.end, '.')
        ));
    }
    out
}

/// Render cues as SRT (`,` millisecond separator).
///
/// ```
/// use video_production_runtime::explainer::captions::{render_srt, Cue};
/// let srt = render_srt(&[Cue { start: 0.3, end: 2.0, text: "Hello.".into() }]);
/// assert_eq!(srt, "1\n00:00:00,300 --> 00:00:02,000\nHello.\n\n");
/// ```
#[must_use]
pub fn render_srt(cues: &[Cue]) -> String {
    let mut out = String::new();
    for (i, cue) in cues.iter().enumerate() {
        out.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            i + 1,
            stamp(cue.start, ','),
            stamp(cue.end, ','),
            cue.text
        ));
    }
    out
}

/// Usage text of `explainer-captions`.
pub const USAGE: &str = "\
explainer-captions — WebVTT and SRT from sentence times

usage: explainer-captions [--root DIR] --plan PLAN.json --timing TIMING.json --vtt OUT.vtt --srt OUT.srt

Cues are at most two lines of 42 characters and at most 25 characters per second, and stay up
for at least one second. Text is the written narration. Output files must not already exist.
A line that cannot meet the limits is refused with its segment id: shorten or split it.
";

fn create_new(path: &Path, bytes: &str) -> Result<(), Box<dyn Error>> {
    use std::io::Write;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    file.write_all(bytes.as_bytes())?;
    Ok(())
}

/// Run the `explainer-captions` command line.
///
/// # Errors
///
/// Fails with a one-line message on bad arguments, a timing file that does not match the plan,
/// a line that cannot be captioned, or an output that already exists.
pub fn run_cli(raw: Vec<std::ffi::OsString>) -> Result<(), Box<dyn Error>> {
    use crate::explainer::args::{Args, Flag, wants_help};
    use crate::paths::{Root, take_root_option};
    if wants_help(&raw) {
        print!("{USAGE}");
        return Ok(());
    }
    let mut raw = raw;
    let root = Root::new(&take_root_option(&mut raw)?)?;
    let args = Args::parse(
        raw,
        &[
            Flag::Single("--plan"),
            Flag::Single("--timing"),
            Flag::Single("--vtt"),
            Flag::Single("--srt"),
        ],
    )?;
    let plan = PlanView::load(&root.resolve(Path::new(args.require("--plan")?))?)?;
    let timing = Timing::from_json(&fs::read(
        root.resolve(Path::new(args.require("--timing")?))?,
    )?)?;
    plan.check_timing(&timing)?;
    let vtt = root.resolve(Path::new(args.require("--vtt")?))?;
    let srt = root.resolve(Path::new(args.require("--srt")?))?;
    if vtt.exists() || srt.exists() {
        return Err("caption output already exists; choose new file names".into());
    }
    let cues = cues_from_timing(&timing)?;
    create_new(&vtt, &render_vtt(&cues))?;
    create_new(&srt, &render_srt(&cues))?;
    println!(
        "{} cues; wrote {} and {}",
        cues.len(),
        root.rel(&vtt)?,
        root.rel(&srt)?
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::explainer::timing::{SCHEMA, Segment, Sentence};

    fn timing(sentences: &[(&str, f64, f64)], duration: f64) -> Timing {
        Timing {
            schema: SCHEMA.into(),
            lead: 0.3,
            segments: vec![Segment {
                id: "tour/ch1".into(),
                scene: "tour".into(),
                start: 0.0,
                duration,
                audio: "n/a.wav".into(),
                audio_sha256: "00".into(),
                sentences: sentences
                    .iter()
                    .map(|(t, s, e)| Sentence {
                        text: (*t).into(),
                        start: *s,
                        end: *e,
                    })
                    .collect(),
            }],
        }
    }

    #[test]
    fn python_parity_for_the_two_reading_floor_cases() {
        // narrate.retime(2.1, 'A short line.', 24, .3) == 58/24 uses a 1.0 s caption floor.
        assert_eq!(reading_minimum("A short line."), 1.0);
        assert!(reading_minimum(&"A complex explanation takes time to read.".repeat(10)) >= 15.0);
    }

    #[test]
    fn sentences_split_on_terminators_but_not_on_abbreviations_or_domains() {
        assert_eq!(
            split_sentences("Visit cognitum.one today. It works!  Really?"),
            ["Visit cognitum.one today.", "It works!", "Really?"]
        );
        assert_eq!(
            split_sentences("Use a tool, i.e. the CLI. Then stop."),
            ["Use a tool, i.e. the CLI.", "Then stop."]
        );
        assert_eq!(
            split_sentences("He said \"stop.\" Then left."),
            ["He said \"stop.\"", "Then left."]
        );
        assert_eq!(split_sentences("No terminator"), ["No terminator"]);
        assert!(split_sentences("   ").is_empty());
    }

    #[test]
    fn wrapping_respects_width_and_breaks_overlong_words() {
        let lines = wrap(&"x".repeat(100), 42);
        assert_eq!(
            lines.iter().map(|l| chars(l)).collect::<Vec<_>>(),
            [42, 42, 16]
        );
        assert!(wrap("a b c d e f", 5).iter().all(|l| chars(l) <= 5));
    }

    #[test]
    fn a_long_sentence_splits_at_clauses_before_words() {
        let s = "One click books the slot for the whole team, and the confirmation arrives by email within a minute, so nobody has to chase it.";
        let cues = chunk_sentence(s);
        assert!(cues.len() >= 2);
        assert!(cues.iter().all(|c| fits(c)), "{cues:?}");
        assert!(
            cues[0].ends_with(','),
            "first cue should end at a clause: {cues:?}"
        );
        assert_eq!(cues.join(" "), s);
    }

    #[test]
    fn a_clause_that_is_itself_too_long_splits_at_words_and_loses_nothing() {
        let s = "word ".repeat(60).trim().to_owned();
        let cues = chunk_sentence(&s);
        assert!(cues.len() >= 3 && cues.iter().all(|c| fits(c)));
        assert_eq!(cues.join(" "), s);
    }

    #[test]
    fn cues_share_a_sentence_in_proportion_to_characters() {
        let s = "One click books the slot for the whole team, and the confirmation arrives by email within a minute.";
        let cues = cues_from_timing(&timing(&[(s, 0.3, 9.3)], 10.0)).unwrap();
        assert_eq!(cues.len(), 2);
        assert_eq!(cues[0].start, 0.3);
        assert_eq!(cues[1].end, 9.3);
        assert_eq!(
            cues[0].end, cues[1].start,
            "cues of one sentence are contiguous"
        );
        for cue in &cues {
            let cps = chars(&cue.text.replace('\n', " ")) as f64 / (cue.end - cue.start);
            assert!(
                cps <= MAX_CPS + 1e-6 && cue.end - cue.start >= 1.0,
                "{cue:?}"
            );
            assert!(cue.text.lines().count() <= 2 && cue.text.lines().all(|l| chars(l) <= 42));
        }
    }

    #[test]
    fn a_one_word_first_sentence_pre_rolls_into_the_lead_and_lingers_into_the_gap() {
        // "Done." is spoken in 0.6 s at 0.3 s into the segment, with 0.25 s before the next
        // sentence: 0.3 s of lead (pre-roll) plus 0.25 s of gap (linger) give it a second.
        let t = timing(
            &[
                ("Done.", 0.3, 0.9),
                ("The page opens on today's slots.", 1.15, 3.5),
            ],
            4.0,
        );
        let cues = cues_from_timing(&t).unwrap();
        assert_eq!(cues.len(), 2, "{cues:?}");
        assert!(cues[0].end - cues[0].start >= 1.0 - 1e-9, "{cues:?}");
        assert!(
            cues[0].start >= 0.0 && cues[0].end <= cues[1].start + 1e-9,
            "{cues:?}"
        );
        assert_eq!(
            cues[1].start, 1.15,
            "cues that already meet the limits are not moved"
        );
    }

    fn words(n: usize) -> String {
        // An 80-character sentence: 16 five-character words ("abcd" + space) minus the last space.
        let mut text = vec!["abcd"; n].join(" ");
        text.push('.');
        text
    }

    #[test]
    fn a_short_cue_between_ordinary_sentences_uses_the_silence_around_it() {
        // 79 characters at 20 cps, then "Done." in 0.6 s, then 79 more, with the default 0.25 s
        // gap: merging would need 85 characters, so it must pre-roll and linger instead.
        let long = words(16);
        assert_eq!(chars(&long), 80);
        let t = timing(
            &[(&long, 0.3, 4.3), ("Done.", 4.55, 5.15), (&long, 5.4, 9.4)],
            9.7,
        );
        let cues = cues_from_timing(&t).unwrap();
        assert_eq!(cues.len(), 3, "{cues:?}");
        let done = &cues[1];
        assert!(done.end - done.start >= 1.0 - 1e-9, "{done:?}");
        assert!(
            done.start <= 4.55 && done.end >= 5.15,
            "pre-roll and linger only extend the cue"
        );
        assert!(
            cues[0].end <= done.start + 1e-9 && done.end <= cues[2].start + 1e-9,
            "no overlap: {cues:?}"
        );
    }

    #[test]
    fn a_short_last_sentence_uses_the_tail_and_the_pre_roll() {
        let long = words(16);
        let t = timing(&[(&long, 0.3, 4.3), ("Done.", 4.55, 5.15)], 5.45);
        let cues = cues_from_timing(&t).unwrap();
        assert_eq!(cues.len(), 2, "{cues:?}");
        assert!(
            cues[1].end - cues[1].start >= 1.0 - 1e-9 && cues[1].end <= 5.45,
            "{cues:?}"
        );
    }

    #[test]
    fn when_the_silence_is_too_small_the_neighbours_are_split_again_not_refused() {
        // Gaps of 0.1 s leave only 0.8 s for "Done."; the joined 86 characters do not fit two
        // lines, so it is re-chunked together with its neighbour over their combined time.
        let long = words(16);
        let t = timing(
            &[(&long, 0.3, 4.3), ("Done.", 4.4, 5.0), (&long, 5.1, 9.1)],
            9.4,
        );
        let cues = cues_from_timing(&t).unwrap();
        assert!(cues.len() >= 3, "{cues:?}");
        for cue in &cues {
            let seconds = cue.end - cue.start;
            let cps = chars(&cue.text.replace('\n', " ")) as f64 / seconds;
            assert!(seconds >= 1.0 - 1e-9 && cps <= MAX_CPS + 1e-9, "{cue:?}");
            assert!(cue.text.lines().count() <= 2 && cue.text.lines().all(|l| chars(l) <= 42));
        }
        for pair in cues.windows(2) {
            assert!(pair[0].end <= pair[1].start + 1e-9);
        }
        let joined: Vec<String> = cues.iter().map(|c| c.text.replace('\n', " ")).collect();
        assert!(
            joined.join(" ").contains("Done."),
            "no text may be lost: {joined:?}"
        );
    }

    #[test]
    fn speech_too_fast_to_caption_names_the_segment() {
        let long =
            "This sentence is read far too quickly for anyone to follow it on screen at all.";
        let t = timing(&[(long, 0.3, 1.3)], 1.6);
        let e = cues_from_timing(&t).unwrap_err();
        assert_eq!(e.segment, "tour/ch1");
        assert!(
            e.reason.contains("characters per second") && e.reason.contains("shorten or split"),
            "{e}"
        );
    }

    #[test]
    fn a_short_cue_with_no_room_and_no_neighbour_is_refused() {
        let t = timing(&[("Done.", 0.3, 0.9)], 0.95);
        let e = cues_from_timing(&t).unwrap_err();
        assert!(e.reason.contains("minimum 1 s"), "{e}");
    }

    #[test]
    fn captions_never_overlap_and_stay_inside_the_programme() {
        let t = timing(
            &[
                (
                    "First thing here, and then more words to fill a line properly.",
                    0.3,
                    5.0,
                ),
                ("Second.", 5.25, 6.5),
                ("Third sentence follows.", 6.75, 9.0),
            ],
            9.5,
        );
        let cues = cues_from_timing(&t).unwrap();
        for pair in cues.windows(2) {
            assert!(pair[0].end <= pair[1].start + 1e-9, "{pair:?}");
        }
        assert!(cues.last().unwrap().end <= 9.5);
    }

    #[test]
    fn phonetic_spelling_never_appears_because_timing_holds_only_written_text() {
        let t = timing(&[("Visit cognitum.one now.", 0.3, 3.0)], 3.5);
        let cues = cues_from_timing(&t).unwrap();
        assert_eq!(cues[0].text, "Visit cognitum.one now.");
    }

    #[test]
    fn vtt_and_srt_have_the_right_headers_and_separators() {
        let cues = vec![
            Cue {
                start: 3_661.5,
                end: 3_662.0,
                text: "A <b> & B\nsecond line".into(),
            },
            Cue {
                start: 3_662.0,
                end: 3_663.25,
                text: "Next.".into(),
            },
        ];
        let vtt = render_vtt(&cues);
        assert!(vtt.starts_with("WEBVTT\n\n1\n01:01:01.500 --> 01:01:02.000\nA &lt;b&gt; &amp; B\nsecond line\n\n2\n"), "{vtt}");
        let srt = render_srt(&cues);
        assert!(
            srt.starts_with("1\n01:01:01,500 --> 01:01:02,000\nA <b> & B\nsecond line\n\n2\n"),
            "{srt}"
        );
    }

    #[test]
    fn scene_paced_cues_port_matches_the_python_arithmetic() {
        // Python: groups of two 42-char lines; minimum max(1, chars/25); slack shared by length.
        let narration = "x ".repeat(60);
        let cues = scene_paced_cues(&[(20.0, narration.trim().to_owned())]);
        assert!(cues.len() >= 2);
        assert_eq!(cues[0].start, 0.0);
        assert!((cues.last().unwrap().end - 20.0).abs() < 1e-9);
        assert!(cues.iter().all(|c| c.text.lines().count() <= 2));
        let tight = scene_paced_cues(&[(0.5, "Short.".into())]);
        assert_eq!(
            tight[0].end - tight[0].start,
            1.0,
            "slack is never negative"
        );
    }
}
