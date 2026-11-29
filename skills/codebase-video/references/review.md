# Review and guardrails

Visual work is made, gated, seen, then revised. A render that only its maker has
looked at has not been reviewed.

## Two gates, because they catch different things

| Gate | Runs on | Catches |
|---|---|---|
| Asset gate (`explainer` skill, `asset-gate.mjs`) | source stills and diagrams, **before** composition | a capture of the product failing, a drawing lost in its frame, type too small once scaled |
| Render gate (`render-gate`) | the **final** MP4, captions and transcript | text the compositor drew, stray text in generated clips, anything visible only in motion, forbidden names, an encode over budget, a missing stream |

Reject a bad frame before narration is timed to it; scan the finished file for
what composition and generation added. Neither replaces the other.

## Pass 1: the render gate

`render-gate` writes its findings to a review directory **outside** the
delivery folder:

- one frame per scene and per journey beat at its start plus 1.3 s (when the
  callout is up) and at its midpoint, with frames at 1.5 s and in the last
  second, tiled into a contact sheet;
- the text read off the video at one frame a second, checked for failure states
  (status codes, failed fetches, loading placeholders, empty states);
- the **deny-list scan** over those frames, the captions and the transcript;
- the measured size against the stated budget, and the expected streams.

A missing OCR engine is reported as not run, or as a failure under
`--require-ocr`. It is never a silent pass.

### The deny-list

A deny-list holds what must not appear in a public video: partner and customer
names, product model numbers, internal hostnames, email addresses, taglines that
are not yours.

- The skill ships the mechanism and an empty example only. Tracked files are
  public; terms never go in them.
- Terms live in a file in the **engagement record**, one per line. An
  estate-wide list may sit in a gitignored local path and be passed as a second
  `--deny` file.
- A hit names the term and the timestamp in the review directory. Nothing about
  a hit is written into the delivery folder, `construction.md` or anything else
  that ships.

## Pass 2: a separate session sees it

A session cannot look at a picture it wrote. Attach the contact sheet and frames
to a different session and ask what is actually there:

- Does each callout cover nothing the viewer needs: the page's own toasts, side
  panels, result headings?
- Does the camera frame the subject, at the region's ratio?
- Is anything loading, half-rendered, clipped, or showing a stray cursor?
- Is every label inside its box and readable at delivery size?
- Does each frame show what its scene claims, and is the product working in it?
- Is every number in the narration visible on screen at that beat?

Callout placement usually needs two or three rounds. Move a card beside a panel,
never over it. A third round that still fails means the asset is wrong in kind,
not in detail.

## Pass 3: listen and spot-check

Play the whole film. Check pronunciation, pauses and every cut. Look at frames
between beats for flashes, jumps and overlay collisions, which the per-beat
samples do not show. Generated shots must have stable subjects, intentional
movement and no fabricated product features.

## What the record holds

Keep the render receipt separate from editorial `review.md`. `review.md` records
the inspection that actually happened, and:

- the source commit and whether the tree was clean;
- what was changed or removed for a public copy, with the de-brand script;
- duration, size and encode settings, before and after;
- the number of generation calls (cache misses);
- the findings of each pass and what was corrected;
- bugs found in the source application, reported to its owner, not fixed here.

Neither a validator nor a file called `review.md` substitutes for the
inspection. Acceptance is editorial.

## Guardrails

- Record only a local build on synthetic or seeded data, and say so on screen.
- Make no claim the video does not show.
- Keys come from environment variables only: never in source, arguments, logs or
  receipts.
- Source code, screenshots and captures never go to an external service.
- Recording and tests never launch a browser other than the sidecar's.
- Publishing is a separate action that needs the user's authority.
