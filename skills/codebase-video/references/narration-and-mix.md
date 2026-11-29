# Narration, music bed, mix and captions

## Writing for the ear

- Short sentences. Concrete numbers. No term the picture does not show.
- Lead with the problem, show the change, give the result as a comparison the
  viewer can see ("ten stops against one").
- One narration segment per scene, or per beat in a journey. A segment that will
  not fit its picture is rewritten shorter; it is never crammed.
- Spell names for the voice in the plan's `pronunciations` map (written form to
  spoken form), or give a segment its own `spoken` text with the same number of
  sentences. Captions and the transcript always carry the written form.

## Generating speech

`explainer-narrate` synthesises one sentence at a time and joins them with a
set gap, because sentences synthesised separately lose their natural pause and
their measured lengths are what time the captions. It writes a retimed plan,
`timing.json` and a receipt.

- The local Pocket service is the default (`http://pocket-tts:8000`, CPU,
  English, speed 1.0, background priority so interactive speech goes first). Do
  not install a second speech model in the skill environment.
- **Speech is cached by request hash.** Pocket is not deterministic: the same
  text gives a different take each time. The cache therefore keeps the take that
  was reviewed, and a re-run after editing one line regenerates only that line.
  The run ends by reporting its cache misses; that count is the bill.
- Test the voice on the first two sentences before generating the whole script,
  and listen for names and acronyms. Non-silence is not proof of correct speech.
- User recordings are equally valid; supply them as segment audio and the same
  timing rules apply.
- **Speech is never time-stretched.** When a hero clip or a recorded hold is
  shorter than its line, the tool fails and names the line to shorten or the
  hold to re-record.

## Music bed

A bed is optional; omit it when it reduces clarity. When used:

- Instrumental only. Prompt for "no vocals, no drums, soft even dynamics, no big
  crescendo, background under narration"; calm ambient piano and strings suits
  most product stories.
- Sources, in order: a locally generated bed from the ComfyUI music workflow (see
  the comfyui skill's music reference), a user-supplied licensed track with its
  provenance recorded, or a cloud model under a written authorisation.
- Music models treat duration as a hint. Measure the file; the mix loops it with
  crossfades to cover the programme.

## The mix

`programme-mix` builds one programme track for the whole video:

1. Each voice segment is placed at its programme time, after a short lead so
   speech does not start on the cut frame.
2. The bed is looped with 1.5 s crossfades, set to a **constant low level**
   (about -38 LUFS) by one measured gain, faded in over 0.8 s and out over 2.5 s.
3. **No ducking.** Ducking pumps; a constant low bed under clear speech sounds
   produced.
4. Voice and bed are summed and **one fixed gain** brings the programme to
   -16 LUFS integrated, followed by a limiter at -1.5 dBFS. A dynamic normaliser
   is never used on the bed or the programme: it rides the music up between
   lines, and applied per scene it makes the bed jump at every cut (measured at
   about 5 dB).
5. The mix must equal the video's length within 0.1 s, and its final loudness
   and peak are measured and written to the receipt.

The compositor muxes that one track over the finished picture. It applies no
per-scene loudness processing.

## Captions

`explainer-captions` writes WebVTT and SRT from the measured sentence times.
Each sentence is split by clause, then by word, so no cue exceeds two lines of
42 characters; cues within a sentence are timed in proportion to their length,
with at least one second each and at most 25 characters a second. Speech too
fast to caption is a line to shorten, and the tool says which.

Sentence boundaries are exact because they come from the files that ship. Word
timing inside a sentence is proportional, not aligned: do not present it as word
alignment. A narration edit invalidates the timing and the captions; regenerate
both.

Selectable captions are embedded in the MP4 and shipped as sidecars. For a
social export that needs burnt-in captions use **ffmpeg-processing** with the
rendered SRT and review the safe areas at the target aspect ratio.
