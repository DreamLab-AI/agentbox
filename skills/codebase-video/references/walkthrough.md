# Walkthrough craft: journeys, camera and callouts

A journey is a recorded pass through the running product. It is data, not an
edit: a `journey/1` step list that `journey-record` plays against the browser
sidecar, dropping a **mark** at each beat. The compositor turns marks into camera
moves, callout cards and chapters, so a re-record is one command.

## What may be recorded

- A **local build** of the product, reachable from the browser sidecar by name on
  the docker network. Never production, never a signed-in session, never a page
  holding customer data. The recorder refuses other origins unless one is
  explicitly allowed.
- **Synthetic or seeded data**, stated on screen with the plan's `badge`
  ("Recorded on a local build · synthetic data").
- **A de-branded build where the video is public.** Remove third-party names,
  logos, product names and claims you cannot source before recording, and keep
  the removal as a script in the production project so the public build is
  reproducible. List what was removed in `review.md`.

The browser is the one Chrome in the sidecar. The recorder opens its own tab in
a browser context of its own and closes both; it never touches another tab, and
nothing in this skill launches a local browser. The context starts with no
cookies or sign-ins, so a build that needs a login signs in as a journey step
with a seeded account. Requests to any origin that is not allowed are refused
before they are sent (an off-site font or script simply does not load), and
`events.json` lists them under `blocked_origins`; read that list before
trusting the look of the capture.

## Writing a journey

- **One beat is one idea.** A mark names the beat and the box the camera and
  callout will frame.
- **Open each chapter wide** (the whole viewport, no zoom), then move onto the
  detail.
- **Wait on application state**, never on a sleep alone: an element appearing, a
  value changing, an expression turning true. Every wait carries a maximum, and
  a timed-out wait fails naming its step.
- **Skip the dull part.** `skip_until` drops a stretch from the timeline until a
  condition holds. Nobody wants to watch a progress bar.
- **Change page by URL when an overlay fights you.** A cut is honest; wrestling a
  modal is not. Report the overlay as a bug for its owner.
- **Hold for the line.** Give each mark its narration; the recorder holds for an
  estimate (about 2.6 words a second plus 0.8 s). The estimate is a draft: after
  narration is measured the compositor trims a long hold, freezes a slightly
  short one, and fails naming the beat when the hold must be re-recorded.
- **Seed it.** The recorder seeds `Math.random` and injects a synthetic cursor,
  because the page has no visible pointer under automation.

Capture modes: `screenshot` polls full-resolution frames and is sharp, which
suits interface work; `screencast` takes the compositor's frame stream and suits
animated canvas or WebGL. The 1600 by 900 viewport at scale 1.5 gives 2400 by
1350 frames, which is the headroom a 1.35x camera move needs.

## Camera and callouts

- The picture sits in the region below the title band, not in the whole frame.
  The camera crops to **that region's ratio**; a box framed at 16:9 arrives with
  dark bars down each side.
- `zoom` runs from 1.0 to 1.5; 1.25 to 1.35 reads well. Chapter openers use
  `wide: true`.
- A callout card carries a title of at most six words and a sub-line of at most
  twelve. It sits **beside** its target, never on it. `place: auto` takes the
  side with more room; override with `left`, `right`, `above`, `below` or exact
  frame coordinates when the page's own toasts, side panels or result headings
  are in the way. Validation refuses a card that overlaps its target or leaves
  the safe margin.
- Keep all on-screen copy in the plan. The journey file holds actions; the plan
  holds words.

## Before narration is timed to it

Run the journey once and look at a frame from each mark with the box drawn on
it. A mark on the wrong element, a spinner caught mid-load or a first-run modal
over the subject is cheapest to fix here, before any speech is generated.
