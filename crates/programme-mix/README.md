# programme-mix

Programme audio from measured narration. Given a timing file that records where every spoken
sentence sits on the programme clock, and one narration WAV per segment, it builds:

* **one programme mix**: voice at segment offsets over an optional constant music bed, with
  no ducking, one measured fixed gain each, a final fixed gain to a target integrated
  loudness (default -16 LUFS) and a limiter at a peak ceiling (default -1.5 dBFS), with the
  length asserted, via ffmpeg;
* **WebVTT and SRT captions** from the measured sentence times, split sentence, then clause,
  then word, at most two lines of 42 characters and 25 characters per second, with time
  shared in proportion to characters inside a sentence.

It is a library (`programme_mix`) and two command lines (`programme-mix`, `caption-cues`).

## Method, and why

* **Speech is never time-stretched.** Each segment's audio is placed at the segment start
  plus a fixed `lead`. Scenes are sized to fit the speech; a voice that would run into the
  next segment is an error.
* **Fixed gains from measured loudness, no dynamic normaliser.** Single-pass dynamic
  normalisation (ffmpeg `loudnorm`) of a programme with a music bed pumps the bed at scene
  cuts; in a measured test the bed jumped by about 5 dB where the voice stopped. Here the
  voice track, the bed and their sum are each measured (EBU R128 integrated loudness) and
  given one constant gain:
  1. Voice segments are placed on a 48 kHz stereo timeline and the voice track is measured.
     With a bed, it gets one gain to the target, so that the bed level means "in the finished
     programme".
  2. The bed loops with 1.5 s triangular crossfades to cover the programme, is measured, gets
     one gain to its level (default -38 LUFS, or the plan's `music.bed_lufs`), and fades in
     over 0.8 s and out over 2.5 s.
  3. The sum is measured and gets one gain to the target; ffmpeg's `alimiter` holds the peak
     at the ceiling.
  4. The written file is measured again. Its length must be within 0.1 s of the programme and
     its integrated loudness within 1 LU of the target, or the mix fails. `alimiter` is a
     sample-peak limiter, so a true peak more than 0.1 dB above the ceiling is recorded as a
     warning.
* **Captions from measured times.** Cue text is the written narration in the timing file. A
  cue shows for at least one second and at most 25 characters per second; a cue that is too
  short lingers into the following silence, pre-rolls into the preceding silence, then is
  merged or re-split with a neighbour. If none of that works the line is refused, naming the
  segment.

## Requirements

`ffmpeg` and `ffprobe` on `PATH` for the mix, with the `ebur128`, `alimiter`, `acrossfade`,
`amix`, `adelay` and `apad` filters (tested with ffmpeg 9.0.2). Captions need nothing outside
Rust. Inputs are opened with `-protocol_whitelist file`.

## Production root

Every path is resolved under one production root: `--root DIR`, else `$PROGRAMME_ROOT`, else
the current directory. The root is canonicalised; `..` and absolute paths outside it are
refused, and receipts record root-relative, `/`-separated paths. In the library the
environment variable name is a parameter (`paths::take_root_option(args, env_var)`,
`mix::run_cli(raw, env_var, extra_receipt)`, `captions::run_cli(raw, env_var)`).

## Command lines

```
programme-mix [--root DIR] --plan narration-v1/plan.json --timing narration-v1/timing.json
    --output narration-v1/mix.wav [--bed-lufs -38] [--target-lufs -16] [--true-peak -1.5]

caption-cues [--root DIR] --plan PLAN.json --timing TIMING.json --vtt OUT.vtt --srt OUT.srt
```

`programme-mix` writes the WAV (48 kHz, stereo, 24-bit) and `mix-receipt.json` beside it;
neither may exist beforehand. `--target-lufs` is accepted from -40 to -5, `--true-peak` from
-9 to 0, and the bed level from -70 to -10 and below the target. `caption-cues` refuses to
overwrite either output. Both print usage with `--help` and exit non-zero with a one-line
message on failure.

## `explainer-timing/1`

```json
{
  "schema": "explainer-timing/1",
  "lead": 0.3,
  "segments": [
    {
      "id": "intro",
      "scene": "intro",
      "start": 0.0,
      "duration": 4.25,
      "audio": "narration-v1/intro.wav",
      "audio_sha256": "<lower-case hex SHA-256 of the WAV>",
      "sentences": [
        { "text": "Welcome to the tour.", "start": 0.3, "end": 1.7 },
        { "text": "It is short.", "start": 1.95, "end": 3.0 }
      ]
    }
  ]
}
```

* All times are programme seconds. `lead` is the silence before the first sentence of each
  segment; a segment's voice starts at `start + lead`.
* `id` is `<scene>` or `<scene>/<mark>` (one beat of a journey scene). Segments are in
  programme order and do not overlap; sentences lie inside their segment in order.
* `audio` is a mono 16-bit PCM WAV, root-relative; its hash is checked before mixing.
* `text` is the written sentence, which the captions show.

## Plan fields read

The mix and the captions read only these fields of `plan.json` and ignore the rest:

| Field | Used for |
|---|---|
| `schema_version` | must be 1 or 2 |
| `scenes[].id` | segment ids; unique lower-case identifiers |
| `scenes[].kind` | `"journey"` selects beats |
| `scenes[].narration` | written narration of an ordinary scene (sentence count) |
| `scenes[].duration` | programme length (mix only) |
| `scenes[].beats[].mark` | segment id suffix; unique per scene |
| `scenes[].beats[].narration` | written narration of a beat (sentence count) |
| `scenes[].beats[].duration` | programme length (mix only) |
| `music.asset` | root-relative path of the optional music bed (mix only) |
| `music.bed_lufs` | bed level in the finished programme, in LUFS (mix only) |

Both tools require the timing file to list exactly the plan's segments in order, with one
timed sentence per written sentence. The mix also requires the timing to end within 0.1 s of
the sum of the durations.

## Receipt (`programme-mix-receipt/1`)

| Field | Meaning |
|---|---|
| `schema` | `"programme-mix-receipt/1"` |
| `output`, `output_sha256` | root-relative path and SHA-256 of the mix |
| `plan`, `timing` | root-relative paths of the inputs |
| `programme_seconds`, `output_seconds` | planned and measured length |
| `sample_rate`, `channels` | 48000 and 2 |
| `lead` | the timing file's lead |
| `target_lufs`, `true_peak_ceiling_dbtp` | the targets used |
| `voice` | `measured_lufs`, `gain_db` |
| `bed` | `null`, or `asset`, `asset_sha256`, `asset_seconds`, `repeats`, `crossfade_seconds`, `measured_lufs`, `target_lufs`, `gain_db`, `fade_in_seconds`, `fade_out_seconds`, `ducking` (`false`) |
| `sum` | `measured_lufs`, `gain_db` |
| `limiter` | `filter` (`"alimiter"`), `limit_linear` |
| `final` | `integrated_lufs`, `true_peak_dbtp` of the written file |
| `segments` | per segment: `id`, `audio`, `audio_sha256`, `voice_start`, `voice_end`, `next_boundary`, `lufs` |
| `warnings` | non-fatal observations (segment loudness spread above 3 LU, true peak over the ceiling) |

A library caller may add top-level fields through `mix::Options::extra_receipt` (or the
third argument of `mix::run_cli`); a key that reuses one of the names above is refused. The
bundled command line adds none.

## Library example

```rust,no_run
use programme_mix::{captions, mix, paths::Root, timing::Timing};
use std::{fs, path::Path};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Root::new(Path::new("production"))?;
    let options = mix::Options::new(
        "narration-v1/plan.json".into(),
        "narration-v1/timing.json".into(),
        "narration-v1/mix.wav".into(),
    );
    let outcome = mix::run(&root, &options, &mut std::io::stderr())?;
    println!("{} at {:.1} LUFS", outcome.output, outcome.loudness.integrated);

    let timing = Timing::from_json(&fs::read(root.resolve(Path::new("narration-v1/timing.json"))?)?)?;
    let cues = captions::cues_from_timing(&timing)?;
    fs::write(root.resolve(Path::new("narration-v1/captions.vtt"))?, captions::render_vtt(&cues))?;
    Ok(())
}
```

## Licence

Apache-2.0; see `LICENSE`.
