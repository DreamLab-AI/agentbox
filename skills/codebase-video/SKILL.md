---
name: codebase-video
description: "Create a complete audience-targeted explainer or walkthrough video of the current codebase: recorded journeys of the running app with camera moves and callouts, verified screenshots, diagrams, animation, locally generated ComfyUI hero clips, narration over an optional music bed, and timed captions. Use for repository explainer videos, technical onboarding films, product walkthroughs, demo videos and feature tours; use the ComfyUI skill directly for a standalone generated clip; for a continuity-held multi-tool film use video-production."
---

# Codebase Video

Produce an actual playable video and its editable production project from the
repository in the current working directory. Tailor the story to the nominated
audience. A storyboard, silent montage or unreviewed render is an intermediate
artifact, not the completed request.

Asking for **codebase video** invokes the complete process below by default.
The user supplies the audience, relevant context and the final MP4 destination
for that request, plus any explicit constraints. Source grounding, recording,
visual asset production, local generation, narration, captions, verification and
the editable project are the skill's responsibility; they need no additional
prompt wording.

The method rests on four ideas:

1. **Every claim is grounded.** Narration follows from source and from behaviour
   you watched run, at a recorded revision.
2. **The plan is the single timeline.** Scenes, beats and marks live in
   `plan.json`; camera, callouts, chapters, captions, the mix and the review
   sheet all derive from it, so a change is a re-run, not a re-edit.
3. **Everything is deterministic and cached.** Seeded recordings, pinned models,
   and every generated file cached by a hash of its request. The count of cache
   misses is the bill, and a re-run never pays twice for an unchanged line.
4. **Nothing ships unseen.** Assets are gated before composition, the final
   render is gated again, and a session that did not make the frames looks at
   them.

## Pipeline

```
ground → record/make → narrate → mix → compose → gate → see → deliver
claims   journeys,     measured   one     camera,   frames,  separate  encode to
ledger   stills,       speech,    fixed   callouts, OCR,     session   the stated
         diagrams,     timing     gain    chapters  deny-    reviews   budget
         hero clips                                 list
```

The tools are Rust binaries in the shared runtime at
`../video-production/runtime` (`cargo build --release` there). Read
[the production reference](references/production.md) before planning or
composing: it holds the plan schema, every command and the size budgets.

## Ground the story

Read the repository's instructions, entrypoints, README, relevant implementation
and tests. Verify the running behaviour when describing a user flow. Record the
repository revision and map each factual narration claim to a source file and,
where useful, line ranges in `research.md`. Do not narrate a README's claims as
tested behaviour.

Use the user's audience, purpose and brand constraints. Let the material and the
audience's needs determine the video's length, then derive scene timings from
the narration. Honour an explicit duration constraint when supplied; otherwise
there is no fixed runtime target. If the audience is absent, inspect context and
ask one short question while gathering evidence. Explain user outcomes to
buyers, concrete interactions to users, and interfaces, data flow and tradeoffs
to engineers.

Draft narration around one concrete problem, a demonstrated solution, an
understandable mechanism and a useful next action. Lead with the problem, show
the change, then state the result as a comparison the picture supports. Make no
claim the video does not show: every number spoken is visible on screen at that
beat.

Create a project folder outside the source tree by default, or use the user's
chosen output location. Keep `research.md`, `plan.json`, journeys, assets,
narration, ComfyUI workflow JSON and runtime receipts together. Use the final
MP4 destination specified for the current request; if it is missing, ask while
progressing. After validation, copy the finished MP4 there and verify that its
hash matches the project export.

## Produce the scenes

Plan a varied visual sequence; one beat is one idea.

- **Record the running app as a journey.** Where the product runs in a browser,
  a `journey` scene is the default for anything a user does: `journey-record`
  drives a local build through the browser sidecar and drops a *mark* (a
  timestamp and a target box) at each beat. Read
  [walkthrough craft](references/walkthrough.md) before writing one. Record a
  local build on synthetic or seeded data only, and say so on screen.
- **Capture stills where nothing moves.** Use the **browser** skill for a
  screenshot; for a library or CLI capture a real invocation and its output
  instead of inventing a web interface. Record the command or URL and the
  resulting asset. Capture at the region's ratio, not the frame's.
- **Draw architecture and data flow from source evidence.** The compositor has a
  sequential diagram reveal; use **mermaid-diagrams** or code-native browser
  visuals for richer diagrams, composed for the frame they will sit in. Keep
  graph labels, code, captions, logos and exact UI text deterministic. For
  precise algorithms, queues, graph traversal or mathematical transformations
  use [manim](../manim/SKILL.md) and its
  [video handoff](../manim/references/handoffs.md).
- **Generate cinematic hero sequences locally with comfyui.** Read its current
  video workflow reference, probe the sidecar and installed models, and follow
  the model download and smoke-test path before committing to a model. Look up
  the request in the generation cache before submitting, so an unchanged hero is
  never queued twice. Save the API workflow, model identity, seed, prompt ID,
  history and output. Include at least one actual local model-generated hero by
  default unless the user opts out; a colour card or stock clip does not satisfy
  that. Prompts contain visual descriptions, never repository contents.
- **Use blender** when explanatory 3D geometry, camera moves or spatial
  mechanisms clarify the topic. Coordinate GPU use: finish and unload the heavy
  model before a Blender render if VRAM is tight, and resume the same submitted
  job after an observation timeout instead of resubmitting.

Every production step is a runtime binary. Hand-written FFmpeg is for a
transformation the compositor does not offer, recorded as such, never for laying
out a scene.

## Narrate, mix and caption

Write for the ear: short sentences, concrete numbers, no term the picture does
not show. Read [narration and mix](references/narration-and-mix.md) for the
craft and the exact rules; the essentials are:

- **Narration is generated before durations are locked**, with the local speech
  service or user recordings, one sentence at a time, and measured. Scene and
  beat lengths come from the measured speech. Speech is never sped up: a line
  that does not fit its picture is shortened, or the hold is re-recorded.
- **Names are spelt for the voice and written for the reader.** The plan's
  pronunciation map carries the spoken form; captions and the transcript always
  show the written one.
- **One programme mix.** Voice sits clearly above an optional, constant, low
  music bed. No ducking, no dynamic normalisation: one measured gain brings the
  whole programme to its target loudness.
- **Captions ship with every video**, timed from the measured sentences, as
  WebVTT and SRT. That is an accessibility requirement.

Local generation is the default for speech, music and footage. A cloud provider
runs only under an explicit, written authorisation for that production; read
[the generation tier](references/generation-tier.md) before proposing one.
Source code, screenshots and captures never leave the estate.

## Compose, gate and see

Validate, then compose into a new delivery folder; iteration creates
`delivery-v2` rather than overwriting a reviewed one. Then follow
[review and guardrails](references/review.md):

1. **Gate the render.** `render-gate` samples every scene and beat, tiles a
   contact sheet, reads the text off the frames, and scans frames, captions and
   transcript for failure states and for the engagement's deny-list.
2. **See it.** A session cannot judge a picture it made. Hand the contact sheet
   and frames to a separate session and ask what is actually there: does each
   callout sit beside its subject, does the camera frame it, is anything
   loading, half-rendered, unreadable or misnamed.
3. **Listen and spot-check.** Play the narration through every cut, and check
   frames between beats for flashes, jumps and collisions.

Expect two or three rounds; callout placement rarely lands first time. Correct
clipping, unreadable text, bad pronunciation, unsupported claims and visual
artifacts, then gate and see again. Record the inspection in `review.md`; the
automated receipt deliberately says `rendered-needs-editorial-review` and cannot
prove these qualities.

Deliver the encode for the stated size budget, with `poster.jpg`,
`captions.vtt`, `captions.srt`, `transcript.md`, `chapters.json`, `plan.json`,
`receipt.json` and the production project with source assets and workflows.
Record the source commit, what was removed for a public copy, the duration and
size, the number of generation calls, the review findings and any bugs found in
the source application. Explain any unresolved limitation accurately.
Completion requires the audience's central question to be answered by the
rendered and reviewed video, not merely a green validation. Publishing is a
separate action and needs user authority.

## Related skills

- `explainer` — the family hub for codebase explainers. When its video delivery
  hands off here, it passes the audience and a claims ledger (`claim →
  file:line`) already gathered from its own orientation pass; this skill still
  independently re-verifies runtime behaviour rather than accepting a claim on
  trust.
- `video-production` — use it instead for video with no codebase grounding: a
  trailer, an avatar spokesperson, a podcast repurpose, or any request not
  targeting the current repository. It shares this skill's runtime, receipts and
  generation cache.
