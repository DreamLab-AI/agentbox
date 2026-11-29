# video-production-runtime

Verification-first command-line tools for the `video-production` skill. Each
tool refuses to proceed on a stale hash, a wrong clock or an unbacked claim, and
writes receipts that record **root-relative paths only**. Not published to
crates.io (`publish = false`); `src/clock.rs` is written to be lifted out later.

External programs: `ffmpeg`/`ffprobe` (all media tools) and `curl` (ComfyUI
upload and DevTools discovery; the multipart body is built in Rust and piped in, so filenames never
pass through curl's `--form` syntax). Hashing is `sha2`; there is no other
cryptography.

## Production root

Every tool resolves one root: `--root DIR`, else `$BLENDER_SHARE` (the Blender
skill's exchange directory), else the current directory. All other paths are
relative to it. Paths outside it are rejected.

## Published crates

Three parts of the explainer tools are standalone crates on crates.io, with their source in
this repository under `crates/`. The runtime depends on the published versions and re-exports
them as `explainer::{cdp, journey, record}`, `explainer::generation` and
`explainer::{timing, wav, mix, captions}`; its binaries add only the estate defaults (the
sidecar's DevTools address, `$BLENDER_SHARE` as the root variable, the editorial acceptance
stamp on receipts).

| Crate | What it holds |
|---|---|
| [`cdp-journey`](https://crates.io/crates/cdp-journey) | `journey/1`, the DevTools client and the recorder (`journey-record`) |
| [`programme-mix`](https://crates.io/crates/programme-mix) | `explainer-timing/1`, the fixed-gain programme mix and the caption splitter |
| [`generation-cache`](https://crates.io/crates/generation-cache) | the request-hash cache and receipt ledger |

A change to one of them is made in `crates/<name>`, published as a new version, and then taken
here by raising the version in `Cargo.toml`. The live recorder test lives with `cdp-journey`
(`CDP_URL=http://browsercontainer:9223 cargo test --test journey_live -- --ignored`).

## Binaries

| Binary | One line |
|---|---|
| `film-bake` | Prepare guides and anchor/video ComfyUI graphs for a whole film, then assemble hash-verified outputs (`prepare`, `videos`, `assemble`). |
| `contract-check` | Check a gate ledger: traceability, safe package paths, hash-backed `PASS` evidence, honest verdicts. |
| `render-cache` | Assemble a complete render cache after a scoped scene edit, within an explicit allowed frame scope (`--allow`, or `--allow-from-diff` with a `window-diff/1` planned for the same frame count). |
| `review-cut` | Assemble a fixed-clock diagnostic edit from hashed media and producer receipts. |
| `dialogue-bake` | Import recorded takes, derive Rhubarb mouth cues, mix audio sample-exactly and report invalidated shots. |
| `performance-prompts` | Compile authored performance phases into timed video prompts bound to a scene timeline. |
| `guide-check` | Verify a guide video's decoded clock and that its padding holds the last delivery frame. |
| `scene-exchange` | Validate a software-independent scene and compile observed views into prompt data. |
| `seam-qa` | Measure every join (look, detail, audio, overlap fidelity) against a local baseline; a PASS is a measurement and acceptance is editorial; static shots fall back to absolute floors. |
| `stitch` | Frame-exact `assemble` and `retake` (trim + linear blend, one bt709 encode, approved audio copied by packet hash) and `plan-retake` geometry. |
| `window-plan` | Plan generation windows on a model grid with chained checkpoint keys (`plan`), and diff two plans into a re-render scope (`diff`). |
| `prompt-lint` | Static reference, start-image, look, emotion, continuity and take-cap checks over film and performance plans before GPU spend. |
| `explainer-compose` | `validate` and `compose` an explainer plan (schema 1 or 2: title, diagram, image, video and journey scenes): one programme audio mux, encode profiles with a measured size budget, chapters, poster and a receipt with the source commit. |
| `render-gate` | Post-render gate: scene-indexed review frames and contact sheet, OCR at 1 fps, failure words, deny-list over frames and text files, size budget and streams. |
| `journey-record` | Run a `journey/1` step list against a new tab of the sidecar Chrome over CDP and write `capture.mp4`, `events.json` (`journey-events/1`) and `journey-receipt.json`; see *Journey recording*. |
| `explainer-narrate` | Per-sentence speech through a provider (Pocket by default), speech cache, pronunciation map, scene/beat retiming; writes `plan.json`, `timing.json` (`explainer-timing/1`), `narration-receipt.json` and per-segment WAVs. |
| `programme-mix` | One 48 kHz stereo programme mix: voice at segment offsets, optional constant bed, one measured fixed gain per stage to -16 LUFS, limiter at -1.5 dBFS, length and loudness asserted. |
| `explainer-captions` | WebVTT and SRT from `timing.json`: sentence > clause > word split, at most two 42-character lines and 25 characters per second. |
| `generation-cache` | `key` / `lookup` / `store` for any generated asset by request hash; appends `generation-receipt.jsonl`. |
| `art-extract`, `masked-composite`, `planar-art`, `surface-masks`, `surface-graphs` | Artwork extraction, masked repair, planar art compositing, surface masks and their graphs; configs listed in their source headers. |

## Explainer compose (`src/explainer/{plan,compose,camera,encode,gate}.rs`)

```text
explainer-compose validate PLAN [--preview] [--mix F] [--timing F] [--root DIR] [--freeze-cap S]
explainer-compose compose  PLAN --output DIR [--preview] [--mix mix.wav] [--timing timing.json]
    [--captions-vtt F --captions-srt F] [--profile master|repo-pack|repo-motion|web|custom]
    [--budget-mb-per-min N] [--max-file-mb N] [--root DIR] [--freeze-cap S]
render-gate VIDEO --plan DELIVERY/plan.json --out REVIEW_DIR [--delivery DIR] [--chapters F] [--deny F]...
    [--text F]... [--allow-text WORD]... [--require-ocr] [--profile NAME | --budget-mb-per-min N]
```

* **Root.** One rule, as in every tool: `--root`, else `$BLENDER_SHARE`, else the current
  directory. `PLAN`, `--output`, `--mix`, `--timing`, `--captions-*` and every path inside the
  plan are relative to it. (The library call takes the plan's directory when no root is given.)
  `repo_root` may lie outside it (evidence is confined to the repository); the delivered plan
  then names it as `external:<directory name>`. The delivery `plan.json` and `receipt.json`
  carry no host path.
* **Picture.** Every scene is composed into the region *below* the 19 per cent title band. A
  journey scene letterboxes the capture into a canvas of the region's aspect ratio and eases a
  `zoompan` camera (smoothstep, 0.6 s, from the previous framing) to each beat's mark. `zoom` 1.0–1.5
  is magnification of the fitted view centred on the mark's box (never tighter than the box); a beat
  with neither `zoom` nor `wide` shows the whole viewport. A callout card (31 % of the frame width)
  sits beside the target after the camera has settled; validation fails if it would cover the target,
  the badge or caption, or leave the safe margin. A beat takes its capture interval from the mark's
  `t` for `hold`; surplus is trimmed from the end, a shortfall freezes the last frame for at most
  `--freeze-cap` (1.5 s) and otherwise fails naming the hold to re-record with.
* **Audio.** One programme file is muxed once. `--mix` (48 kHz stereo) must match the video within
  0.1 s (half a frame below 5 fps). Without it, and when every segment carries `audio`, a built-in track
  is placed at the segment offsets with one fixed gain to −16 LUFS (ebur128) and an `alimiter` at
  −1.5 dBFS. `--preview` allows silence.
* **Encode.** Segments are rendered video-only at CRF 12, concatenated, then encoded once per CRF
  tried. Budgeted profiles step CRF 26, 28 … 34 until within both budgets (1 MB = 1 000 000 bytes);
  over budget at 34 fails naming the figures. AAC is 96 kbit/s (`web` 128, `master` 160).
* **Gate.** `render-gate` never writes into the delivery directory and refuses a review directory
  inside it (the report may name deny-listed terms). The delivery is the plan's directory, which
  must hold the video or sit above it, unless `--delivery DIR` names it. The review directory and
  report are readable by the user only; frames in it are in programme order. Verdicts are `PASS`/`FAIL`/`NOT_RUN`; a missing
  `tesseract` is `NOT_RUN`, or `FAIL` under `--require-ocr`. Exit status is non-zero on any `FAIL`.

The compositor and gate add no dependencies: argument parsing, word wrapping and the failure-word matcher are hand-written.

## Explainer audio

Library code is in `src/explainer/` (`narrate`, `captions`, `mix`, `generation`, `speech`,
`cloud`, `http`, `timing`, `wav`, `args`). No new dependencies: HTTP is `curl`
(`VP_CURL` overrides the program; bodies go on stdin), media is `ffmpeg`/`ffprobe`, hashing is
`sha2`, and WAV reading and writing is a few lines of Rust. Run any binary with `--help`.

```
explainer-narrate [--root DIR] --plan PLAN --output NEW_DIR [--provider pocket|elevenlabs|fal]
    [--voice alba] [--endpoint URL] [--breathing 0.3] [--lead 0.3] [--sentence-gap 0.25] [--speed 1.0]
programme-mix [--root DIR] --plan NEW_DIR/plan.json --timing NEW_DIR/timing.json --output NEW_DIR/mix.wav
    [--bed-lufs -38] [--target-lufs -16] [--true-peak -1.5]
explainer-captions [--root DIR] --plan P --timing T --vtt OUT.vtt --srt OUT.srt
generation-cache [--root DIR] key|lookup|store --provider P [--model M] [--params FILE]
    [--input FILE]... [--weight FILE-OR-SHA256]... [--text TEXT] [--output FILE]... [--receipt FILE]
```

* **Config.** The Pocket endpoint is `--endpoint`, else `$POCKET_TTS_URL`, else
  `http://pocket-tts:8000`. Cloud keys come from `ELEVENLABS_API_KEY` / `FAL_KEY` at call time.
* **Speech is never stretched.** `--speed` other than 1.0 is refused. Each sentence is a
  separate call (background priority) joined with `--sentence-gap` seconds of silence, so
  sentence times are exact sample counts. Scene length is
  `max(lead + speech + breathing, lead + caption reading minimum)` rounded up to a frame;
  more than 300 s fails naming the scene.
* **The cache keeps the reviewed take.** Pocket is not deterministic. The key covers the schema
  tag, provider, model, voice, format, sample rate, priority, split policy, spoken sentence and
  the service build (`"unreported"` today, because the health route carries none). Entries live
  in `<root>/cache/generation/<aa>/<hash>/` with `complete.json`; a hit re-verifies output
  hashes. Every run prints its misses: "N generation calls; that is the bill".
* **Paths.** Paths in the input plan are relative to the production root, wherever the plan
  file sits, and the retimed `plan.json` keeps them so. `repo_root` stays relative if inside
  the root and is otherwise an absolute path in the working plan (the compositor replaces it
  in the delivery). The retimed plan records `audio_lead`, so the compositor's built-in track
  places speech where `programme-mix` does.
* **Cloud (scaffold, unverified against the live APIs).** `elevenlabs` and `fal` run only with
  `<root>/cloud-authorisation.json` (`cloud-authorisation/1`; an array authorises several
  providers) listing the data classes sent (`narration_text`, `music_prompt`, `visual_prompt`)
  and `spend_cap_usd`, which is enforced against the cumulative ledger
  `<root>/generation-receipt.jsonl`. File inputs are always refused; a missing key is
  `BLOCKED`. A key is sent only to its provider's host, fixed in code, over https
  (`--endpoint` is for Pocket only). It travels to curl as a config on stdin: never in argv,
  never on disk. curl runs with `-q` and a cleared environment, and its error text is not
  echoed for a keyed request. Model ids and prices are configuration with defaults on the
  provider structs and have not been checked against the live services. The gate guards
  against accident and records intent; it is not a boundary against the caller.

## Journey recording (`journey-record`)

```
journey-record [--root DIR] --journey FILE --output DIR
               [--cdp http://browsercontainer:9223] [--fps 15]
               [--mode screenshot|screencast] [--frame-format png|jpeg]
               [--allow-origin URL]... [--keep-tab]
```

Drives **one new tab** of the one Chrome in the `browsercontainer` sidecar
(`Target.createTarget`; closed on every exit path, including errors, unless
`--keep-tab`). No other tab is navigated, resized or closed, and no browser-wide
command is issued. DevTools is reached by name (`browsercontainer:9223`; the
proxy accepts that `Host` and rewrites the WebSocket URL), discovery goes through
`curl`. Never a local Chromium, Playwright or Puppeteer.

**Only local builds with synthetic or seeded data are recorded**, never
production, signed-in or customer pages. The journey URL, every `goto`, and the
page origin before each step must be plain `http://` on a loopback, private-range,
link-local or single-label (docker-network) host, or on an origin passed with
`--allow-origin`. Everything else is refused before the browser is touched. URLs are parsed
by the rules Chrome uses, so a numeric host is judged as the address it is.

The tab lives in a browser context of its own: no cookies, storage or sign-ins from the
shared browser, disposed with the tab (also when the recorder is killed). A journey that needs
a signed-in local build signs in as one of its steps. Every request the tab makes is checked
at the network layer; a request to any other origin (a redirect, an off-site font or script,
an in-process frame) is refused before it is sent, and `events.json` lists the refused origins
as `blocked_origins`. WebSocket connections and out-of-process frames are not intercepted.

`capture.mp4` is written beside its final name and moved in when whole; a failed run leaves
the earlier recording untouched.

### `journey/1`

```json
{"schema":"journey/1","url":"http://agentbox:4173/",
 "viewport":{"width":1600,"height":900,"scale":1.5},
 "color_scheme":"dark","seed":1,"ready":{"selector":"main"},"settle_ms":500,
 "steps":[
  {"mark":"ch1","target":"viewport","hold_ms":5000},
  {"click":{"role":"button","name":"Run"},"after_ms":600},
  {"skip_until":{"selector":".result"},"max_ms":90000},
  {"mark":"ch1-result","target":{"selector":".result","pad":6},"narration":"One click books the slot."},
  {"goto":"?step=2","ready":{"selector":".step-2"},"settle_ms":1500},
  {"type":{"selector":"#q","text":"hello"}},
  {"wait_for":{"expression":"window.appReady === true"},"max_ms":10000},
  {"scroll_to":".comparison"},
  {"move_to":{"selector":".x"},"duration_ms":600}]}
```

* Defaults: viewport 1600×900 at scale 1.5 (frames are 2400×1350), light scheme,
  seed 1, `ready` = document complete (ceiling 30 s), `settle_ms` 500.
* **Locator** (everywhere an element is named): a CSS selector string, or an object
  with exactly one of `selector`, `role` (+ optional `name`) or `text`. `role` uses
  the explicit `role` attribute or the implicit role of common elements; `name` is a
  case-insensitive substring of the accessible name (aria-label, aria-labelledby,
  label, text, value, alt, title; exact matches rank first). This is an in-page
  approximation of Chrome's accessible-name computation, not the full algorithm.
  `text` is the smallest visible element containing the text. `type` locators take
  `selector` or `role`.
* **Wait** (`ready`, `skip_until`, `wait_for`, `goto.ready`): a locator (present and
  visible) or `{"expression": "<JS truthy>"}`. `skip_until` and `wait_for` need
  `max_ms` (mandatory); `ready` and `goto` default to 30 000. A timeout fails with
  `step N (kind): timed out after … waiting for …`.
* **Steps** (exactly one action key each): `mark` (`target` is `"viewport"` or a
  locator with optional `pad`; exactly one of `hold_ms` or `narration`), `click`
  (`after_ms` 400, `duration_ms` 600), `skip_until`, `goto` (URL, `?query`,
  `#fragment`, `/path` or relative; `ready`, `max_ms`, `settle_ms` 500),
  `scroll_to` (`duration_ms` 800), `type` (human-paced, seeded cadence), `wait_for`,
  `move_to` (`duration_ms` 600). Mark ids are `[A-Za-z0-9_-]+` and unique (the same rule in the plan and the narrator).
  `narration` hold = words ÷ 2.6 s + 0.8 s, a draft the compositor trims or freezes
  to the measured narration.
* `click`, `move_to` and `type` scroll the element into view if needed, ease the
  cursor to its centre and refuse an element covered by another one.
* **Timeline.** Frames carry a monotonic stamp. Time inside `skip_until` and `goto`
  is removed and recorded in `cuts[]` (`t` on the post-cut timeline, `removed`
  seconds, `reason`). A mark's `t` is on the post-cut timeline; its `box` is the
  element's bounding box in CSS px at mark time, padded and clamped to the viewport.
* **Determinism.** `Math.random` is replaced before any page script by mulberry32
  seeded from `seed` (the same generator drives typing cadence). A synthetic arrow
  cursor (inline SVG, `pointer-events:none`, shrinks on `mousedown`) follows
  `mousemove`; the real OS cursor is never captured. Colour scheme and
  device metrics are emulated together.
* **Capture.** `screenshot` polls `Page.captureScreenshot` (PNG by default) as fast
  as it returns and encodes at constant `--fps` by showing each frame until the next
  one's timestamp (ffmpeg concat demuxer; H.264 CRF 15, yuv420p, bt709, even
  dimensions, `+faststart`; durations are quantised to 40 ms by the demuxer).
  `screencast` uses `Page.startScreencast` frames with their metadata timestamps
  (for animated canvas/WebGL, which repaint between polls). The achieved rate
  (kept frames per second of timeline) is printed and written as
  `capture.poll_fps`.
* **Outputs** under `--output` (root-relative): `capture.mp4`, `events.json`
  (`journey-events/1` per the shared contract, plus the additive
  `capture.poll_fps`) and `journey-receipt.json`
  (browser version, viewport, frame size, step log with raw and timeline times,
  `provisional: true`, `acceptance: "editorial"`).

Two Chrome behaviours found while building it (not documented elsewhere in this
estate): emulation overrides belong to the DevTools *session* that set them, so
input and capture share one page connection; and button events dispatched while a
screenshot is in flight on that emulated session have their coordinates divided by
the device scale factor (mouse moves are unaffected), so the capturer is held off
for the 90 ms of each press and release.

Tests: unit tests run offline (schema, hold arithmetic, timeline, origin refusal,
box clamping, protocol client against an in-process mock WebSocket server, an
ffmpeg encode check that skips without ffmpeg). The live smoke test needs the
sidecar and lives in `crates/cdp-journey` (see *Published crates*).

### Dependencies

`tungstenite` 0.26 with only the `handshake` feature (no TLS: the DevTools endpoint
is plain `ws://` on the docker network) is the smallest maintained synchronous
WebSocket client; it brings `http`, `httparse`, `sha1`, `rand` and `data-encoding`.
`data-encoding` is also used directly to decode base64 frames, so no further crate
is added. The WebSocket handshake needs SHA-1 (RFC 6455 framing, not security).

## Clock (`src/clock.rs`)

`RationalRate` (`25`, `"30000/1001"` or `{"num":30000,"den":1001}`),
`RationalSeconds`, `DurationPolicy` and half-open `FrameInterval`, all in
integer arithmetic. 18 s at 30000/1001 is 539.46 frames: it is refused unless a
policy says how to resolve it.

```json
{"rate": {"num": 30000, "den": 1001}, "duration_s": 18,
 "policy": {"priority": "duration", "rounding": "ceil",
            "allowed_error": {"num": 1001, "den": 30000}}}
```

`priority`: `duration` | `frame_count`. `rounding`: `exact` | `floor` | `ceil` |
`nearest`. `allowed_error` bounds the gap between the requested duration and the
resolved frame count's duration (default none).

## `film-bake` plan (`film-bake/2`)

```json
{"schema": "film-bake/2", "id": "my-film", "status": "provisional",
 "clock": {"rate": 25, "duration_s": 30, "frames": null, "policy": null},
 "resolution": {"width": 1280, "height": 720, "aspect": "16:9"},
 "negative_prompt": "blur, watermark",
 "bindings": {"path": "plans/bindings.json", "sha256": "…"},
 "native_scene": {"path": "…", "sha256": "…"},
 "native_frame_map": null,
 "scene_plan": {"path": "…", "sha256": "…"},
 "render_directory": "renders/native",
 "anchor_template": {"path": "…", "sha256": "…"},
 "video_template": {"path": "…", "sha256": "…"},
 "assets": {"id": {"path": "…", "sha256": "…"}},
 "segments": [{"id": "s01", "frames": [0, 375], "source_frames": [0, 375],
   "beat_ids": ["b01"], "actors": [], "transition": "start",
   "transition_reason": "opening", "references": [],
   "anchor_prompt": {}, "video_prompt": "…"}]}
```

`clock` needs `rate` plus `duration_s` (whole seconds, or `{"num":..,"den":..}` for
fractions such as 18.5 s) or `frames`; `policy` defaults to exact
rounding and zero error. Frame count, rate, canvas and every ffmpeg expression
derive from it. Segment keys also accept `exact_art`, `firstlook_asset`,
`reference_mode`, `reference_attention`, `layout_attention` and `keyframes`.
`native_frame_map` is a hashed `native-frame-map/2` file
(`rate`, `source_frames`, `reason`, `physics_timing_status`).

### Workflow-binding map (`workflow-bindings/1`)

Names which template node plays which role, so no node id is compiled in. A
binding to a missing node or input is an error, never a silently invented node.

```json
{"schema": "workflow-bindings/1",
 "anchor": {"remove_nodes": [], "guide_image_node": "…", "guide_scale_target": "…",
   "prompt_node": "…", "positive_start": "…", "negative_start": "…",
   "vae_node": "…", "conditioning_node": "…", "output_node": "…",
   "reference_megapixels": 0.25},
 "video": {"guide_video_node": "…", "anchor_image_node": "…",
   "positive_prompt_node": "…", "negative_prompt_node": "…", "output_node": "…",
   "layout_guide_nodes": [], "reference_guide_nodes": [], "frame_multiple": 8}}
```

`frame_multiple` is the model's clip quantum (`k * multiple + 1` frames).
`prepare` also requires the native render receipt's rate (`rate` or legacy `fps`)
to equal the plan's. Uploads read each file once, check it against its declared `sha256`, and send
those exact bytes.

## `contract-check`

`contract-check [--require-pass] MANIFEST PACKAGE_ROOT`, schema
`contract-check/1`. Gates and expectations carry a verdict: `PASS`, `FAIL`,
`BLOCKED`, `NOT_RUN`, `NOT_APPLICABLE`.

```json
{"schema": "contract-check/1", "artifacts": [{"id": "A", "path": "doc.md", "status": "ready"}],
 "requirements": [{"id": "R", "expectations": ["E"], "tasks": ["T"], "gates": ["G"]}],
 "expectations": [{"id": "E", "requirement": "R", "category": "x", "regression_critical": false,
   "verification": "NOT_RUN", "tests": [], "reason": null, "evidence": null}],
 "tasks": [{"id": "T", "requires": [], "status": "planned", "implementation_paths": [], "checks": []}],
 "gates": [{"id": "G", "kind": "integration", "automated": true, "verdict": "PASS",
   "evidence": {"path": "out/g.txt", "sha256": "…"}, "reason": null}],
 "adr": null}
```

`PASS` needs evidence that exists inside the root (symlink-safe) with a matching
SHA-256. `FAIL`, `BLOCKED` and `NOT_APPLICABLE` need a `reason`. Task status:
`planned|partial|implemented|verified|blocked|deferred`; `implemented` and
`verified` need existing paths and named checks. ADR status `proposed|accepted|superseded|rejected`;
acceptance needs a 40-hex `verified_commit` and `verified_paths`. The report
gives `valid` (well formed, claims backed) and `passed` (no FAIL/BLOCKED/NOT_RUN,
at least one PASS). Exit 1 if invalid, 2 if `--require-pass` and not passed.
Evidence is checked for existence and hash only; gates are not re-run.

## Other configs

* `render-cache [--root DIR] --allow A..B … PARENT REVISION PATCH WORLD NEW`:
  revision `render-revision/2` (`source_unchanged`, `scope_unchanged`,
  `source_world_sha256`, `world_sha256`, `frames`, `scoped_world_hashes`,
  `changed_frames`); receipts carry `rate` and `frames` list. Parent and patch render receipts give
  their rate as `rate` or the legacy `fps`.
* `review-cut [--root DIR] PLAN NEW_DIR`: `review-cut/2` with
  `clock {rate, frames}`, `resolution {width, height}`, `clips` partitioning the
  frames.
* `dialogue-bake [--root DIR] SESSION OUT [PREVIOUS]`: `dialogue-session/1`
  with `rate` (or integer `fps`), `frames`, `rhubarb_bin`, `cache_dir`, `takes`,
  optional `shots`.
* `performance-prompts [--root DIR] PLAN SCENE_PLAN OUT`: `performance-plan/2`
  adds `guide_instruction`; the scene's `delivery.fps` may be rational.
* `guide-check [--root DIR] VIDEO DELIVERY MODEL RATE RECEIPT`.
* `scene-exchange validate|compile`: `video-scene/1` where `fps` may be rational;
  output `prompt-exchange/2`.
* `planar-art`, `surface-masks`: configs take `rate`, which every upstream
  receipt's `fps` must equal.

## Tests

`cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test && cargo doc --no-deps`.

## Calibration evidence

Calibrated acceptance was removed (ADR-2163): every receipt from `seam-qa`, `prompt-lint` and `stitch` is `provisional: true`, `acceptance_backing: false`, `acceptance: "editorial"`; verdicts are measurements. A config with `calibrated: true` or a `calibration` field is refused ("calibrated acceptance was removed (ADR-2163); acceptance is editorial"). Threshold sets keep their `provenance`. Each tool refuses that stale configuration with its own error exit: `prompt-lint` 2, `seam-qa` 3 (its 2 means BLOCKED/NOT_RUN), `stitch` 1. Decode refuses untagged YUV (unless a stitch segment, the `seam-qa` cut, or a `seam-qa` overlap reference declares `colour: {matrix, range}`; a declaration that contradicts any present tag, even a lone range tag, is refused), and refuses HDR transfers, BT.2020, display rotation and non-square SAR. `stitch assemble` measures frame count, rate, colour and audio only, so run `seam-qa` on the cut before editorial review. Sources are re-hashed after the encode and a changed one discards the output. `window-plan --model PATH=HEX` re-hashes the file; `--model-hash-unverified` is the escape for weights not on this box. `render-cache --allow-from-diff` requires the parent receipt's `plan_hash` and `plan_final_key` (record them with `--plan`) and both `--old-plan` and `--new-plan`, which re-run the diff; it cannot be combined with manual `--allow` ranges; only the new plan's models are compared with disk (the old plan's weights may have been overwritten). Plans are `window-plan/2` (keys `window-key/2`); older plans are refused with a re-plan message.
