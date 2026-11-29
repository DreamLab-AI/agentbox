---
id: ADR-2225
title: Explainer videos are built by one Rust runtime from a single plan, with recorded journeys, a fixed-gain programme mix, a request-hash generation cache and a post-render gate
date: 2026-11-29
decision_status: proposed
implementation_status: partial
activation_status: staged
supersedes: []
superseded_by: []
verified_commit:
verified_paths: [crates/cdp-journey, crates/programme-mix, crates/generation-cache, skills/video-production/runtime/src/explainer, skills/video-production/runtime/README.md, skills/codebase-video/SKILL.md, skills/codebase-video/references/production.md, skills/codebase-video/references/generation-tier.md, skills/codebase-video/references/review.md, skills/explainer/references/delivery-video.md]
owner: jjohare
review_trigger: a change to the plan, timing or journey-events schemas; a browser sidecar change that alters DevTools reachability or emulation; a Pocket speech service change; the first authorised cloud generation call; a measured delivery that misses its loudness target or size budget; a render-gate miss found in review
repo: agentbox
domain: BASELINE-container
relates: [ADR-2150, ADR-2148, ADR-2163, ADR-2207, ADR-2224]
evidence_class:
acceptance_boundary: one real codebase explainer delivered through every stage (journey, narrate, mix, captions, compose, gate) and accepted in a separate-session review; the bed and narration judged by ear; the recorded gaps closed or accepted by the owner; the first authorised cloud call qualified and its real response shape recorded
---

# ADR-2225 — Explainer videos are built by one Rust runtime from a single plan

## Context
- `codebase-video` composed explainers with two Python scripts over FFmpeg. They took static stills only, normalised loudness dynamically per scene, wrote coarse scene-paced SRT captions, re-synthesised every line on every run, and had no check of the finished render.
- A community walkthrough skill (the `pro-walkthrough-video` gist, read 2026-11-29) showed a stronger shape: a replayable journey with marks, camera and callouts derived from the marks, a request-hash cache with misses reported as the bill, a constant music bed with one fixed gain, clause-split captions, and a contact sheet with a forbidden-text scan of the final file.
- Estate rules bound what could be taken: the only browser is the sidecar's (ADR-2207); speech is never accelerated; glue and CLIs are Rust; composition stays in the compositor; private captures never leave the estate.
- Measured here: with a bed present, per-scene single-pass `loudnorm` moved the bed about 5 dB at a cut. Pocket speech is not deterministic. The local ASR returns no word timestamps, so no aligner exists.

## Decision
1. **One runtime.** Seven binaries join `skills/video-production/runtime`: `journey-record`, `explainer-narrate`, `programme-mix`, `explainer-captions`, `explainer-compose`, `render-gate`, `generation-cache`. The Python compositor and narrator are ported and deleted. `codebase-video` is the single entry skill for explainer and walkthrough video; `video-production` keeps continuity films and shares the runtime.
2. **The plan is the timeline.** `plan.json` schema 2 adds the `journey` scene kind (beats naming marks, with `zoom`, `wide` and `callout`), `pronunciations`, `music`, `encode.profile`, `poster_at` and `badge`. Schema 1 plans validate unchanged. Chapters, captions, the mix and review frames derive from the plan.
3. **Journeys are data.** A `journey/1` step list is played over CDP in the recorder's own tab of the sidecar Chrome; it writes `capture.mp4` and `events.json` (marks with target boxes, cuts). It records plain-http local builds only unless an origin is explicitly allowed. The tab runs in a browser context of its own (no cookies or sign-ins from the shared browser), every request it makes is checked against the allowed origins at the network layer, and the page origin is re-checked before each step.
4. **Narration stays measured-first.** Speech is synthesised per sentence and measured; scene and beat durations follow it. A recorded hold is trimmed, or frozen up to a cap, and otherwise the tool fails naming the beat to re-record. No tempo change.
5. **One programme mix.** Voice at measured offsets over an optional constant bed, no ducking, fixed gains from measured loudness to -16 LUFS integrated, limiter at -1.5 dBFS, length asserted against the video. No dynamic normaliser on the bed or the programme.
6. **Captions from measured sentences.** WebVTT and SRT, split sentence, clause, word; proportional timing inside a sentence, stated as such.
7. **One cache and receipt for every generated file.** The key covers provider, model identity, parameters, seed, input bytes and text. Misses are counted and reported. For Pocket the cache preserves the reviewed take.
8. **Cloud is scaffold, gated by a written authorisation.** `cloud-authorisation.json` in the production root names provider, data classes and a spend cap. File inputs are refused. A key is sent only to its provider's host, fixed in code, over https, as a curl config on stdin; curl runs with `-q` and a cleared environment. No provider has been called.
9. **Two gates.** The asset gate stays before composition; `render-gate` checks the final file: scene-indexed frames and contact sheet, OCR, failure words, a deny-list held outside tracked and delivered files, streams and size.
10. **Size budgets are profiles.** `repo-pack` (2 MB/min, default), `repo-motion` (4 MB/min), `web` (9 MB/min), `master`, `custom`. The budget is stated before encoding and the measurement recorded.

## Alternatives
- **Adopt the gist's pipeline whole.** Rejected: it needs a local headless browser and an HTML-to-video stage, sizes holds from estimated narration and speeds speech up to fit.
- **Extend the Python.** Rejected under the Rust-first rule; the crate already held the receipt, path and cache patterns.
- **Reuse `render-cache`.** Rejected: it assembles frame-scoped scene revisions; the `dialogue-bake` pattern (versioned key, `complete.json`, re-verified hits) fits generated assets.
- **Align captions with ASR.** Not possible with the installed service.

## Consequences
- Three estate-neutral parts are published on crates.io at 0.1.0 (Apache-2.0, source in `crates/`): `cdp-journey` (recorder), `programme-mix` (mix and captions) and `generation-cache` (cache and ledger). The runtime consumes the published versions; its binaries add only estate defaults and the acceptance stamp. The crates bring `tungstenite` (handshake only, no TLS) for the DevTools WebSocket and `url`, so a recorded origin is parsed by the rules Chrome follows.
- One path rule in all seven tools: `--root`, else `$BLENDER_SHARE`, else the current directory, with every path in a plan or on a command line relative to it.
- A journey against a build that needs a login signs in as a step; off-site subresources do not load and are listed in `events.json`.
- Screenshot capture measured about four to five full-resolution frames a second on a quiet browser and one to three under load; screencast mode is smoother but 1600 by 900. Journeys suit interface work where little moves between actions.
- The recorder's tab comes to the front of the shared browser window while it runs.
- The cloud gate reads a file in a root the caller chooses, so it guards against accident and records intent; it is not a boundary against a caller that writes its own authorisation, holds the key in its environment, or edits the ledger. A real boundary needs a role-isolated broker (ADR-2122) holding the key, an operator-signed authorisation with an expiry, and the ledger; that is not built.
- Known gaps, recorded and not closed: an interrupt leaves `.frames/` and staging directories behind (the tab and its context are disposed); two concurrent narration runs can both pass the spend cap; WebSocket connections and out-of-process frames are not intercepted by the recorder; ffmpeg chooses an input's demuxer by probing, so a crafted playlist asset inside the root could pull in other local media.
- The runtime is built in place with cargo; it is not baked into the image as binaries.

## Verification
Partial, staged. Established in this change: the crate's suites pass with the three contributions merged; one plan with title, journey and image scenes was recorded through the live sidecar, narrated with live Pocket speech, mixed over a locally generated bed, captioned, composed and gated; the delivery measured -16.0 LUFS integrated and 1.06 MB/min under `repo-pack`; a second narration run made no generation calls; the gate failed on a planted deny-list term; frames from the journey render showed the camera on the target and the callout beside it. Two independent reviews (correctness, security) then reported five vulnerabilities and twelve defects; those fixed in this change are covered by tests (keyed requests bound to the provider host, `-q` and stdin config, WHATWG origin parsing, request blocking proven live against the sidecar with an off-site image, the gate's delivery check, one root rule from another working directory, no host path in the delivered plan, unified mark ids, first cached take kept, cut frames in screencast) and the end-to-end pass was repeated from a different working directory with the same measurements. Not established: any real codebase explainer; judgement by ear of the narration or bed; legibility on a dense real interface; any cloud call; the gaps listed under Consequences.
