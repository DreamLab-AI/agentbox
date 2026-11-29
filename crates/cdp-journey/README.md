# cdp-journey

Record a scripted walkthrough of a local web build from Chrome over the
DevTools Protocol (CDP).

A *journey* is a JSON step list (`journey/1`): marks, clicks, typing,
scrolling, waits and navigations. The recorder plays it in a new tab of a
running Chrome, captures frames, removes waiting time from the timeline,
encodes `capture.mp4` with ffmpeg and writes:

- `events.json` (`journey-events/1`): each mark's time on the post-cut
  timeline and the bounding box of its target, the cuts, and the refused
  origins;
- `journey-receipt.json` (`journey-receipt/1`): browser version, viewport,
  frame size, frame counts and the step log with raw and timeline times.

The crate is a library (`cdp`, `journey`, `record`) and a `journey-record`
binary.

## Requirements

- A Chrome or Chromium whose DevTools endpoint is reachable over HTTP
  (`/json/version`, `/json/list`) and plain WebSocket (`ws://`), for example
  one started with `--remote-debugging-port=9222`. There is no default
  endpoint.
- `curl` and `ffmpeg` (with `libx264`) on `PATH`.
- Rust 1.88 or later to build.

## Safety model

The recorder is for local builds with synthetic or seeded data, never
production, signed-in or customer pages.

- **Isolated context.** The tab is opened in a browser context of its own
  (`Target.createBrowserContext` with `disposeOnDetach`). It shares no cookies,
  storage or sign-ins with other tabs, and the context is disposed when the
  recorder's connection goes, even if the process is killed. No other tab is
  navigated, resized or closed. The recording tab is closed on every exit path,
  and in any case goes with its context when the recorder exits.
- **Origin rules.** The journey URL and every `goto` must be plain `http://` on
  one of:
  - a loopback, private-range or link-local address;
  - `localhost`, or a name ending in `.localhost`, `.internal` or `.local`;
  - a single-label host, such as a container name;
  - an origin passed with `--allow-origin`.

  URLs are parsed with the `url` crate by the WHATWG rules Chrome follows, so
  `http://134744072/` is judged as `8.8.8.8`. A non-local start URL is refused
  before the browser is contacted.
- **Page re-check.** The page origin is checked against the same rules before
  each step. A click or redirect that left the allowed origins stops the
  recording.
- **Request guard.** Every request the tab makes is paused at the network
  layer (`Fetch.enable`): navigations, redirects, subresources and in-process
  frames. A request to an origin that is not allowed fails with
  `BlockedByClient` before it is sent. `events.json` lists the refused origins,
  never full URLs, as `blocked_origins`.
- **Not intercepted.** The request guard does not see WebSocket connections
  or out-of-process (site-isolated) frames.
- **Paths.** The journey and output paths are resolved under a canonical root
  directory, and `..` or absolute paths outside it are refused. The receipt
  records root-relative, `/`-separated paths only.
- **Discovery.** DevTools HTTP endpoints are fetched with
  `curl -q --noproxy '*'`, so no `.curlrc` and no proxy are used. curl is run
  from an argument vector, never through a shell.

## Command line

```
journey-record [--root DIR] --journey FILE --output DIR [--cdp URL]
               [--fps 15] [--mode screenshot|screencast]
               [--frame-format png|jpeg] [--allow-origin URL]... [--keep-tab]
```

| Option | Meaning |
|---|---|
| `--root DIR` | Root directory (default `.`). `FILE` and `DIR` are relative to it and may not leave it. |
| `--journey FILE` | The `journey/1` file. |
| `--output DIR` | Output directory, created if missing. |
| `--cdp URL` | DevTools HTTP endpoint, e.g. `http://127.0.0.1:9222`. If it is not given, the `CDP_URL` environment variable is used, and it is an error if neither is set. |
| `--fps N` | Constant output frame rate, 1 to 60 (default 15). |
| `--mode M` | `screenshot` (default) polls `Page.captureScreenshot`. `screencast` uses `Page.startScreencast`, which suits animated canvas and WebGL. |
| `--frame-format F` | `png` (default, lossless) or `jpeg`, in screenshot mode. |
| `--allow-origin URL` | Also allow this exact `http` origin. Repeatable. |
| `--keep-tab` | Skip the explicit tab close. The tab still goes with its isolated context when the recorder exits (`disposeOnDetach`), so this does not leave it open afterwards. |

Progress lines prefixed `journey-record:` go to stderr. The binary exits with
status 1 and a one-line message on any error. A failed step reads
`step N (kind): …`.

## Library

```rust
use cdp_journey::record::{Options, run};

fn main() -> Result<(), String> {
    let mut opts = Options::new("/srv/production", "journeys/tour.json", "assets/tour",
                                "http://127.0.0.1:9222");
    // Optional: your own top-level receipt fields.
    opts.extra_receipt_fields.insert("provisional".into(), serde_json::json!(true));
    let report = run(&opts)?;
    println!("{} ({:.1} s)", report.capture, report.duration);
    Ok(())
}
```

`Options::extra_receipt_fields` merges extra top-level fields into
`journey-receipt.json`. A key the recorder writes itself (`RECEIPT_FIELDS`) is
refused before the browser is contacted. `cdp::Cdp` and `cdp::Mux` are a small
synchronous DevTools client that can be used on its own.

## `journey/1`

```json
{"schema":"journey/1","url":"http://localhost:4173/",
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

- **Unknown keys** are refused everywhere.
- **Defaults:** viewport 1600×900 at scale 1.5, so frames are 2400×1350; light
  colour scheme; seed 1; `ready` waits for the document to be complete, with a
  30 s ceiling; `settle_ms` is 500.
- **Locator** (wherever an element is named): a CSS selector string, or an
  object with exactly one of `selector`, `role` (with an optional `name`) or
  `text`.
  - `role` matches the explicit `role` attribute or the implicit role of common
    elements.
  - `name` is a case-insensitive substring of the accessible name, and exact
    matches rank first. This is an in-page approximation of Chrome's
    accessible-name computation, not the full algorithm.
  - `text` matches the smallest visible element containing the text.
- **Wait** (`ready`, `skip_until`, `wait_for`, `goto.ready`): a locator, which
  must be present and visible, or `{"expression": "<JS truthy>"}`.
  `skip_until` and `wait_for` must give `max_ms`. `ready` and `goto` default
  to 30 000 ms.
- **Steps.** Each step has exactly one action key:

  | Step | Options and defaults |
  |---|---|
  | `mark` | `target` is `"viewport"` or a locator with an optional `pad`. Give exactly one of `hold_ms` or `narration`. Ids match `[A-Za-z0-9_-]+` and are unique. |
  | `click` | `after_ms` 400, `duration_ms` 600. |
  | `skip_until` | Waits for a condition. The waiting time is cut from the capture. |
  | `goto` | An absolute URL, `?query`, `#fragment`, `/path` or relative path. `ready`, `max_ms`, `settle_ms` 500. The navigation is cut from the capture. |
  | `scroll_to` | `duration_ms` 800. |
  | `type` | Human-paced typing with a seeded cadence; `\n` presses Enter. |
  | `wait_for` | Waits for a condition. The waiting time stays in the capture. |
  | `move_to` | `duration_ms` 600. |

- **Narration holds.** A `narration` hold lasts words ÷ 2.6 s + 0.8 s.
- **Pointer steps.** `click`, `move_to` and `type` scroll the element into view
  if needed and ease a synthetic cursor to its centre. They refuse an element
  that another element covers.
- **Determinism.** `Math.random` is replaced, before any page script runs, by
  mulberry32 seeded from `seed`. The same generator drives the typing cadence.

## `journey-events/1`

```json
{"schema":"journey-events/1",
 "viewport":{"width":1600,"height":900,"scale":1.5},
 "capture":{"path":"assets/tour/capture.mp4","sha256":"…","mode":"screenshot",
            "fps":15,"duration":12.4,"poll_fps":9.8},
 "marks":[{"id":"ch1","t":0.0,"hold":1.5,
           "box":{"x":0.0,"y":0.0,"width":1600.0,"height":900.0}}],
 "cuts":[{"t":3.2,"removed":2.71,"reason":"skip_until"}],
 "journey_sha256":"…","seed":1,"url_origin":"http://localhost:4173",
 "blocked_origins":[]}
```

- Times are seconds on the post-cut timeline.
- `cuts[].t` is where the cut sits on that timeline, and `removed` is the raw
  time taken out.
- A mark's `box` is its target's bounding box in CSS pixels at mark time,
  padded and clamped to the viewport.
- `poll_fps` is the achieved capture rate: frames kept per second of timeline.

## Capture

- **Screenshot mode** polls as fast as the browser answers. It encodes at a
  constant `--fps` by showing each frame until the next one's timestamp, using
  the ffmpeg concat demuxer and H.264 at CRF 15 (yuv420p, bt709, even
  dimensions, `+faststart`).
- **Output safety.** `capture.mp4` is encoded beside its final name and moved
  in only when whole, so a failed run leaves an earlier recording in place.
- **Emulation and input.** Emulation overrides belong to the DevTools session
  that set them, so input and capture share one page session.
- **Pointer coordinates.** Chrome divides the coordinates of button events
  dispatched while a screenshot is in flight by the device scale factor. The
  capturer is therefore held off for each press and release.

## Tests

`cargo test` runs offline. It covers the schema, timeline, origin and path
rules and box clamping. It also tests the protocol client against an
in-process mock WebSocket server, and an ffmpeg encode that is skipped when
ffmpeg is absent.

The live test needs a browser:

```
CDP_URL=http://127.0.0.1:9222 JOURNEY_LIVE_HOST=localhost \
  cargo test --test journey_live -- --ignored --nocapture
```

It serves a fixture page from the test process. `JOURNEY_LIVE_HOST` is the
name the browser uses to reach that process (default `agentbox`).

## Dependencies

- `tungstenite` with only the `handshake` feature provides the synchronous
  WebSocket client. It has no TLS, because DevTools is plain `ws://`.
- `url` parses origins by WHATWG rules.
- `serde_json` reads and writes the documents.
- `sha2` hashes the journey and the capture.
- `data-encoding` decodes base64 frames.

## Licence

Apache-2.0. See [LICENSE](LICENSE).
