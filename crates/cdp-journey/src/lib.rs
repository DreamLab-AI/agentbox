//! Record a scripted walkthrough of a local web build from Chrome over the
//! DevTools Protocol (CDP).
//!
//! A *journey* is a JSON step list (schema `journey/1`, see [`journey`]): marks,
//! clicks, typing, scrolling, waits and navigations. [`record::run`] plays it in
//! a new tab of a running Chrome, captures frames, removes waiting time from the
//! timeline, encodes `capture.mp4` with ffmpeg and writes two JSON files beside
//! it:
//!
//! * `events.json` (`journey-events/1`): each mark's post-cut time and the
//!   bounding box of its target in CSS pixels, the cuts, and the refused origins;
//! * `journey-receipt.json` (`journey-receipt/1`): browser version, viewport,
//!   frame size, frame counts, the step log with raw and timeline times, and any
//!   extra fields the caller supplies ([`record::Options::extra_receipt_fields`]).
//!
//! [`cdp`] is the small synchronous DevTools client underneath, usable on its
//! own.
//!
//! # Safety model
//!
//! The recorder is meant for local builds with synthetic or seeded data, never
//! production, signed-in or customer pages. It enforces that as follows:
//!
//! * **Isolated context.** The tab is opened in a browser context of its own
//!   (`Target.createBrowserContext` with `disposeOnDetach`), so it shares no
//!   cookies, storage or sign-ins with other tabs, and the context is disposed
//!   when the recorder's connection goes, even if the process is killed. No other
//!   tab is navigated, resized or closed; the recording tab is closed on every
//!   exit path, and in any case goes with its context when the connection
//!   closes (unless [`record::Options::keep_tab`] asks for it to be left open).
//! * **Origin rules.** The journey URL, every absolute `goto` and every resolved
//!   relative `goto` must be plain `http://` on a loopback, private-range,
//!   link-local, `localhost`/`.localhost`/`.internal`/`.local` or single-label
//!   host, or an origin listed exactly in [`record::Options::allow_origins`]
//!   ([`journey::check_origin`]). URLs are parsed with the `url` crate by the
//!   WHATWG rules Chrome follows, so `http://134744072/` is judged as `8.8.8.8`.
//!   Non-local start URLs are refused before the browser is contacted.
//! * **Page re-check.** Before each step the page's `location.href` is checked
//!   against the same rules, so a click or redirect that left the allowed origins
//!   stops the recording before any further journey script runs in the page.
//! * **Request guard.** `Fetch.enable` with a `*` pattern pauses every request
//!   the tab makes (navigations, redirects, subresources, in-process frames);
//!   requests to origins that are not allowed fail with `BlockedByClient` before
//!   they are sent. `data:`, `blob:` and `about:` URLs pass. Refused origins (the
//!   origin only, never the full URL) are listed as `blocked_origins`.
//! * **Not intercepted:** WebSocket connections and out-of-process (site-isolated)
//!   frames are outside the Fetch domain of the tab's session and are not checked
//!   by the request guard.
//! * **Paths.** The journey and output paths are resolved under a canonical root
//!   directory; `..` and absolute paths outside it are refused, and the receipt
//!   records only root-relative `/`-separated paths.
//! * **Discovery.** DevTools HTTP endpoints are fetched with `curl -q --noproxy
//!   '*'` (no `.curlrc`, no proxy) from an argument vector, never a shell.
//!
//! # Requirements
//!
//! * A Chrome or Chromium whose DevTools endpoint is reachable over HTTP (for
//!   `/json/version` and `/json/list`) and plain WebSocket (`ws://`), for example
//!   one started with `--remote-debugging-port=9222`. There is no default
//!   endpoint: the caller names it ([`record::Options::cdp`]).
//! * `curl` and `ffmpeg` (with `libx264`) on `PATH`.
//!
//! # Example
//!
//! ```no_run
//! use cdp_journey::record::{Options, run};
//!
//! // Paths are relative to the root directory.
//! let opts = Options::new("/srv/production", "journeys/tour.json", "assets/tour", "http://127.0.0.1:9222");
//! let report = run(&opts)?;
//! println!("{} ({:.1} s), events in {}", report.capture, report.duration, report.events);
//! # Ok::<(), String>(())
//! ```
//!
//! Validating a journey needs no browser:
//!
//! ```
//! use cdp_journey::journey::Journey;
//!
//! let j = Journey::parse(r#"{"schema":"journey/1","url":"http://localhost:4173/",
//!   "steps":[{"mark":"intro","target":"viewport","hold_ms":2000}]}"#)?;
//! assert_eq!(j.steps.len(), 1);
//! # Ok::<(), String>(())
//! ```
#![deny(missing_docs)]

pub mod cdp;
pub mod journey;
pub mod record;
mod root;
