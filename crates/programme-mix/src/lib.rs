//! Programme audio from measured narration: one mix of voice over an optional constant music
//! bed, and WebVTT/SRT captions, both driven by a timing file that records where every
//! spoken sentence sits on the programme clock.
//!
//! # Method, and why
//!
//! * **Speech is never time-stretched.** Each narration segment is placed at its segment start
//!   plus a fixed `lead`; scenes are sized to fit the speech, not the other way round. A voice
//!   that would run into the next segment is an error, not something to squash.
//! * **Fixed gains from measured loudness, no dynamic normaliser.** A single-pass dynamic
//!   normaliser (ffmpeg `loudnorm`) on a programme with a music bed pumps the bed at scene cuts:
//!   in a measured test the bed jumped by about 5 dB where the voice stopped. Instead the voice
//!   track, the bed and their sum are each measured (EBU R128 integrated loudness) and given
//!   **one constant gain**. The bed sits at a constant level (default -38 LUFS) under the
//!   voice with no ducking, the sum is brought to the target (default -16 LUFS), and a limiter
//!   holds the peak at the ceiling (default -1.5 dBFS).
//! * **Verify what was written.** The finished file is measured again; its length must match
//!   the programme within 0.1 s and its loudness the target within 1 LU, or the mix fails. A
//!   receipt records every measurement, gain and input hash.
//! * **Captions from measured times.** Cues follow the sentence times in the timing file, use
//!   the written text, hold at most two lines of 42 characters at no more than 25 characters
//!   per second, and are split sentence, then clause, then word, with time shared in
//!   proportion to characters inside a sentence.
//!
//! # Requirements
//!
//! [`mix`] runs `ffmpeg` and `ffprobe`, which must be on `PATH` with the `ebur128`,
//! `alimiter`, `acrossfade`, `amix`, `adelay` and `apad` filters (tested with ffmpeg 9.0.2).
//! [`captions`], [`timing`], [`plan`] and [`wav`] need nothing outside Rust.
//!
//! # Files
//!
//! All paths are confined to one production root ([`paths::Root`]) and recorded relative to it.
//!
//! * `timing.json`, schema `explainer-timing/1` ([`timing::Timing`]): `lead` and, per segment,
//!   `id`, `scene`, `start`, `duration`, `audio` (root-relative WAV), `audio_sha256` and
//!   `sentences` (`text`, `start`, `end`), all times in programme seconds.
//! * Per-segment narration WAVs: mono 16-bit PCM ([`wav::Pcm`]), any sample rate.
//! * `plan.json`: the retimed plan; only the fields listed in [`plan`] are read.
//! * Output: a 48 kHz stereo 24-bit WAV and `mix-receipt.json` beside it
//!   ([`mix::RECEIPT_FIELDS`]); WebVTT and SRT files from [`captions`].
//!
//! # Example
//!
//! ```no_run
//! use programme_mix::{captions, mix, paths::Root, timing::Timing};
//! use std::{fs, path::Path};
//!
//! let root = Root::new(Path::new("production"))?;
//! let options = mix::Options::new(
//!     "narration-v1/plan.json".into(),
//!     "narration-v1/timing.json".into(),
//!     "narration-v1/mix.wav".into(),
//! );
//! let outcome = mix::run(&root, &options, &mut std::io::stderr())?;
//! assert!(outcome.warnings.is_empty());
//!
//! let timing = Timing::from_json(&fs::read(root.resolve(Path::new("narration-v1/timing.json"))?)?)?;
//! let cues = captions::cues_from_timing(&timing)?;
//! fs::write(root.resolve(Path::new("narration-v1/captions.vtt"))?, captions::render_vtt(&cues))?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! # Command lines
//!
//! The crate installs `programme-mix` and `caption-cues`; both take `--root DIR`, falling back
//! to `$PROGRAMME_ROOT` and then the current directory, and print usage with `--help`.
#![deny(missing_docs)]

mod args;
pub mod captions;
mod hash;
pub mod mix;
pub mod paths;
pub mod plan;
pub mod timing;
pub mod wav;
