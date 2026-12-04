---
name: podcast-knowledge-ingest
description: "Weekly podcast-to-ontology cron: new YouTube episodes, Loom-extracted assertions, a local confidence filter, then Episode evidence-ledger pages, plus a promotion stage. Use for '/podcast-ingest', 'process new podcast episodes into the ontology', debugging the podcast-cron schedule, or promoting ledger evidence into scored proposal dossiers. Not for archiving transcripts as notes (youtube-transcript-archiver) or non-podcast enrichment (ontology-enrich)."
version: 2.0.0
triggers:
  - /podcast-ingest
  - weekly podcast ingest
  - podcast knowledge extraction
  - ledger promotion
cron:
  schedule: "17 6 * * 1"
  description: "Every Monday at 06:17 UTC — off-minute to avoid a thundering herd; catches weekend + weekday episodes"
---

# Podcast Knowledge Ingest Skill

Automated weekly extraction of evidence-backed knowledge from podcast transcripts
into the ontology. Downloads new episodes, extracts assertions, verifies them,
and integrates into existing ontology pages.

Implemented as three Rust binaries in [`services/podcast-ingest`](../../services/podcast-ingest)
(crate `podcast-ingest`, workspace-standalone like `services/dream-engine`):
`podcast-ingest` (this skill's weekly cron, ports `ingest.py`), `podcast-promote`
(the promotion stage below, ports `promote.py`), and `podcast-bulk-ingest`
(one-off archive backfill, no skill; ports `bulk_ingest.py`). CLI flags
mirror the original Python `argparse` definitions exactly. On-disk JSON/ledger
formats are byte-compatible with the prior Python implementation — see the
crate's ledger round-trip tests.

## Architecture

```
YouTube ──yt-dlp──► Markdown ──Loom──► Assertions ──tier filter──► Verified
                        │                                             │
                        ▼                                             ▼
                  ingest-status:           `ontomark find` / `ontomark tree` ◄┘
                   downloaded                      │  (placement)
                        │                          ▼
                        └──────► ingest-status: processed:DATE:N
```

### Tools used

| Tool | Role | Cost |
|------|------|------|
| yt-dlp | Download new episodes | Free (local) |
| Ontology Loom (Qwen 3.8 at :8084) | Extract assertions from transcripts | Free (local LAN) |
| Confidence-tier filter | Keep assertions above the per-tier threshold (0.7 / 0.5 / 0.4); local, no external call | Free |
| `ontomark` CLI | Navigate the corpus, find placement, validate | Free (local, no network) |
| `vault propose` | Submit a governed proposal for a human signature | Free (local) |

## Page format

Every page this skill writes is a vault page: YAML frontmatter, then the body
(`project/docs/VAULT-corpus-format.md`, ADR-2028 D4). No writer emits
`key:: value` Logseq property lines and none emits a `json-ld` fence. Per-bullet
detail that has no page-level home is rendered as `**key:** value` prose
(contract C1 migration rule C), never as an indented property line.

Working-graph pages are **OKF-typed** (PRD Q9): `type: Episode | Transcript |
Draft Concept`, `status: draft`, and
`generated: { by: process:podcast-ingest/<version>, at: <ISO8601> }`. That last
key is how a reader tells machine output from authored work.

### Which header shape (vocabulary 2 or 3)

The writers read the target vault's `ontology/vocabulary.yaml` `version` at run
time: 3 or higher gives the vocabulary-3 shape below, anything lower (or a
directory with no vocabulary file) the vocabulary-2 shape documented in the rest
of this section. There is no flag or environment variable; a vocabulary file
that cannot be read, or a v3 vault whose `ontology/attribution.yaml` lacks
exactly one `principals:` entry of `kind: human`, makes the write fail, never
fall back. ADR-2222 records the rules.

| Page | Vocabulary 3 |
|---|---|
| Ledger (`podcast-evidence/<slug>.md`) | `type: Episode`, `status: draft`, `visibility: shared`, `page_resource`, `episode-url`, `episode-date`, one `rel: origin` source (the recording URL), `contributors`, `content-updated`; no `public`, no `ingest-date`. A ledger with no recording URL or date is not written. |
| Topic page (`<Topic>.md`) | `type: Brief`, `scope: topic`, `status: draft`, `visibility: shared`, `page_resource`, `topic`, `promotion-status` (inside the vocabulary's enum), `derived-from` sources each pinned `locator: sha256-v1:<digest of the ledger>`; no `episodes`/`assertions`/`public`. A Brief is never cited as evidence. |
| New-page proposal (`<Title>.md`) | `type: Proposal`, `status: draft`, `promotion-status: candidate`, `proposes`, `topic`, `rel: evidence` sources to the ledgers with `locator: fp:<fp>,fp:<fp>`; only claims the ledger carries are cited. Replaces `Draft Concept`. |

Stamps: `generated.by` is the operator's principal (the one `kind: human` entry
under `principals:`), `generated.via` is the process
(`process:podcast-ingest/<v>` or `process:podcast-promote/<v>`), `at` is UTC to the
second. A swarm key is never written as `by`, and the writers never write
`verified`, an approval or a confirmation. The first `generated` stamp is kept;
every later write appends one `contributors` entry. Appending claims to a ledger
that was `approved` returns it to `draft` (a content edit by a writer that may not
approve, ADR-VG-013 §1); a terminal ledger (`superseded`, `invalidated`,
`archived`) is not appended to; a page the vault migration has not reached is
left for the migration.

`page_resource` for a new page is `urn:visionflow:page:` plus the SHA-256 of
`visionflow:page:working:<id>`, `<id>` being the page's path under `working/`
without `.md` (the rule `ontomark migrate m0002` uses and `ontomark memory
resource` prints). It derives from the item's stable identity (the episode slug,
the topic's file name), so a re-run mints nothing new, and an existing page keeps
its own.

### Evidence ledger pages (PRD Q16)

The per-episode evidence ledger — the audit trail for every machine-extracted
assertion — is written to:

```
working/podcast-evidence/<episode-slug>.md
```

A **subdirectory**, never the retired flat `podcast-evidence___<slug>.md` name:
`a___b.md` namespace filenames are an `ontomark validate` rejected construct. Never
`knowledge/` — nothing this skill writes reaches the curated corpus except
through `vault propose`.

Every field is a frontmatter key:

```yaml
---
type: Episode                      # working_types, contract C1
title: AI Daily Brief — <episode title>
public: false                      # ALWAYS. Owner, 2026-09-22 14:00:
                                   # podcast evidence is never published.
                                   # Q16 publishes `public: true` from EITHER
                                   # vault, so a `true` here would put
                                   # unreviewed machine-extracted claims about
                                   # someone else's episode on the open web.
                                   # A real YAML boolean, never "false".
                                   #
                                   # PUBLISHING AN EPISODE IS A HUMAN ACT: a
                                   # person reads the page and flips the flag.
                                   # The writer never emits `true`, and a
                                   # re-ledgered page is RESET to false —
                                   # new claims have landed since the human
                                   # read it, so the review that justified
                                   # publishing no longer covers the page.
status: draft
episode-url: https://www.youtube.com/watch?v=…
episode-date: '2026-09-15'
ingest-date: '2026-09-22'
tier: 1                            # best (lowest) tier on the page
confidence: 0.95                   # highest assertion confidence on the page
generated: { by: process:podcast-ingest/2.0.0, at: 2026-09-22T06:17:00Z }
sources: [{ id: origin, resource: "https://www.youtube.com/watch?v=…" }]   # typed; no free-text `source:`
assertions: [ { fingerprint, claim, topics, tier, confidence, source,
                claim-date, evidence } … ]    # machine-readable twin of the body
---
```

Reject pages from the promotion stage stay `public: false` — they are not an
audit trail, and the gate is fail-closed for them.

Promotion into `knowledge/` is `vault propose` — never a hand-written
`elevatedFrom`, never a copied page, never an edit to a curated page. Template
shapes and the full promotion rule:
[references/pipeline-and-operations.md](references/pipeline-and-operations.md).

## Configuration

`podcasts.yaml` in the skill directory or the target output directory:

```yaml
podcasts:
  - channel: "@TheAIDailyBrief"
    name: "AI Daily Brief"
    focus: "AI industry news, policy, models, companies"
    # Paths derive from the vault path authority (ADR-2028). podcast-ingest
    # (ingest::config::expandvars) expands ${VAULT_TRANSCRIPTS} / ${VAULT_PAGES} /
    # ${VAULT_WORKING_PAGES} — the values agentbox.toml's [vault] section
    # resolves to — so relocating the vault relocates this output.
    output_dir: "${VAULT_TRANSCRIPTS}"
    # Curated topic pages, READ-ONLY here: topics resolve to them for wikilinks.
    pages_dir: "${VAULT_PAGES}"
    # The WORKING pages root. `ontology_dir` was the pre-ADR-2107 key, pointed at
    # curated pages, and is now REFUSED loudly rather than silently honoured.
    # Evidence ledgers land in <working_dir>/podcast-evidence/.
    working_dir: "${VAULT_WORKING_PAGES}"

settings:
  loom_url: "${LOOM_BASE_URL}"          # canonical façade
  loom_fallback_urls: ["${LOOM_FALLBACK_URL}"]  # optional second façade; dropped when the variable is unset
  loom_model: "qwen4-35b-a3b"
  max_assertions_per_episode: 15
  min_confidence: 0.4
  quality_threshold: 0.85
  max_episodes_per_run: 15
  backlog_batch_size: 50
```

The Loom URL is resolved once per run by probing `/health` on each candidate in
order; a fallback hit is logged. `${VAR}` references in `loom_url` and
`loom_fallback_urls` are expanded from the environment: an unset `loom_url`
variable is an error, an unset fallback variable simply means no fallback.

A failed channel listing is an error, not a quiet week. `yt-dlp` failing (a wrong
handle, no network, the binary missing) makes `podcast-ingest` and
`podcast-bulk-ingest` exit non-zero with the reason on standard error.

## Ingest-status lifecycle

A frontmatter key on the transcript page, **not** a `key::` line. The retired
`ingest-status::` marker is still *read* so a half-migrated transcript store
does not lose state; it is dropped the moment the file is rewritten.

| Value | Meaning |
|-------|---------|
| `ingest-status: downloaded` | Transcript exists, not yet processed |
| `ingest-status: pending` | Queued for this run |
| `ingest-status: processed:DATE:N` | N assertions extracted on DATE |
| `ingest-status: skipped` | No extractable assertions |
| `ingest-status: error:DATE:reason` | Processing failed |

## Pipeline phases

Five phases: delta detection/download, Loom assertion extraction,
confidence-tier verification, ontology placement/integration, then marking each file
complete. Full per-phase detail:
[references/pipeline-and-operations.md](references/pipeline-and-operations.md).

## Cron setup

The schedule lives in this skill directory, not in a `pipeline` package — there is
no `--register-cron` flag on `podcast-ingest`.

**supervisord + supercronic.** The image runs a `[program:podcast-cron]` block
(flake.nix) that launches `supercronic` against the sibling `crontab` file. The
crontab invokes `run-ingest.sh` (Monday 06:17 UTC), `run-promote.sh` (08:17) and
`submit-proposals.mjs` (08:47). The jobs inherit the PATH that block's
`environment=` builds from package references: `podcast-ingest`/`podcast-promote`,
the python env (`yt-dlp`), coreutils (`tee`), util-linux (`flock`, for
`lib-lock.sh`), node, and `vault`/`ontomark` under `[vault].cli`. A tool missing
from that PATH fails the job at the first call, so add a new dependency there,
never as a `PATH=` line in the crontab.

Files: `crontab`, `run-ingest.sh`, `lib-lock.sh`, `run-catchup.sh`,
`run-promote.sh`, `submit-proposals.mjs` — all in this skill directory.

## Manual run

```bash
# Process all unprocessed episodes
podcast-ingest --config podcasts.yaml

# Dry run (extract + verify, don't write to ontology)
podcast-ingest --config podcasts.yaml --dry-run

# Process a specific episode
podcast-ingest --config podcasts.yaml --file the-right-way-to-worry-about-ai.md
```

`--reprocess` selects already-processed files but the extract phase still skips
them, so it makes no Loom call and changes nothing. Do not "fix" that without
fingerprint dedupe that survives rewording: a forced re-extraction of an episode
(sandbox, 2026-11-11) appended 10 reworded near-duplicates beside its 12 existing
ledger bullets. To re-extract one episode on purpose, reset its
`ingest-status` to `downloaded` and run with `--file`.

## Catching up on the back catalogue (`run-catchup.sh`)

The weekly cron takes at most 15 episodes a run, so a long gap (or the first
run on a channel with years of history) would take months. `run-catchup.sh`
drains it at a steady clip instead and is safe to stop and restart:

```bash
bash run-catchup.sh --check          # preflight: binary, vault paths, config, batch
bash run-catchup.sh                  # run until "No new episodes"
CATCHUP_BATCH=3 bash run-catchup.sh  # smaller iterations
```

Each iteration is one `podcast-ingest` run capped at `CATCHUP_BATCH` episodes
(default 5), logged with timestamps to `${VAULT_TRANSCRIPTS}/.catchup-log.txt`
as `iteration N: downloaded K, remaining R`. The loop:

- holds the singleton lock (`PODCAST_INGEST_LOCK`, default
  `/tmp/podcast-ingest.lock`) shared with `run-ingest.sh`: the weekly cron
  stands down (exit 0) while the loop runs, and the loop refuses to start while
  the cron is running;
- runs one iteration at a time (one Loom slot) and does nothing between
  `CATCHUP_YIELD_START` and `CATCHUP_YIELD_END` (UTC, default 00:30-05:10): the
  dream machine's window is `window_start = 1`, `window_end = 5` in
  `[dream_machine]` and shares the Loom and the HP node;
- backs off 15, 30, 60, then 120 minutes (capped) when YouTube rate-limits the
  subtitle fetch (the binary prints `RATE-LIMITED:` and exits non-zero), and
  resets after a clean iteration;
- stops after 3 iterations in a row that made no progress, and logs the last
  lines of output as the reason;
- stops cleanly on SIGTERM/SIGINT, forwarding the signal to the binary.

It does not run promotion or submission: when it reports completion, run
`run-promote.sh` and review before `submit-proposals.mjs`. A container rebuild
ends the loop; start it again and it resumes from the state file.
Tests: `bash tests/run-catchup.test.sh`.

## Operational lessons

Hard-won facts from the Rust port (generous Loom timeout, `max_tokens`
sizing, treating zero assertions as a clean degrade not a broken pipeline,
supercronic's crontab reload behaviour): carried forward in
[references/pipeline-and-operations.md](references/pipeline-and-operations.md)
so the current code does not regress them.

## Promotion stage (`podcast-promote`)

Downstream of ingest: topics whose ledger accumulates enough evidence
(≥5 assertions across ≥2 episodes by default) become *candidates*; each is
drafted into a splice edit via the Loom, then pre-filtered by two instruments
— a blind before/after quality judge (Gemini, rubric-A prose + rubric-B
informativeness) and a lexical answer-completeness gate. Survivors land as
scored dossiers with assertion-fingerprint provenance, shaped for the
`vault propose` governed queue; nothing edits curated pages directly.

```bash
# Candidacy scan only (no network, no writes):
podcast-promote --pages-dir <graph pages dir> --proposals-dir promotions/proposals --dry-run

# Canonical full run — rejects land as readable news pages in the working graph:
podcast-promote --loom-url "$LOOM_BASE_URL" --pages-dir "$VAULT_PAGES" \
  --proposals-dir promotions/proposals --working-graph-dir "$VAULT_WORKING_PAGES" --limit 15
```

Rejected-from-ontology is not discarded: with `--working-graph-dir`, every
terminal reject also writes `<Topic>.md` into the working vault (vocabulary 2: `type: Note`,
`public: false`, `status: draft`; vocabulary 3: a `Brief`, see above), a `generated` stamp
(`process:podcast-promote/<version>`), a `sources` list linking each episode
ledger, `promotion-status`, then the Loom-drafted section and the evidence
bullets with `**key:** value` detail. A dossier refresh is a merge: it rewrites
only the keys this stage owns (`title`, `sources`, `topic`, `episodes`,
`assertions`, `promotion-status`) and the body, keeps the page's first
`generated` stamp and every other key as written, drops the retired free-text
`source:`, appends the writer under `contributors:`, and writes nothing when
nothing changed. The body is normalised with `ontomark repair bodies`
(`ONTOMARK_BIN` or `ontomark` on `PATH`); if that fails the page is left as it
was. A page of the same name that this stage did not write is left alone and
reported: this stage's pages carry `promotion-status` plus either a
`process:podcast-promote/…` stamp or contributor entry, or the heading
`# <topic> — processed news`. The curated vault is never touched.

A refresh never destroys a human edit. The generated body ends with a marker
line `<!-- podcast-promote: body sha256:<hex> -->` over everything above it. Text
below the marker is the reader's and is always kept; text above it is
regenerated only while it still matches the digest. If it does not, the page is
left untouched and the run says so (`news page NOT refreshed … was edited`). A
page with no marker (every page written before the marker existed) cannot be
proved unedited and is also left untouched, with a message, unless the run is
given `--adopt-unmarked-pages`, which regenerates it once and adds the marker.
`podcast-promote --refresh-working-pages` rewrites every reject's page from the
stored dossiers with no network call, for use after the page format changes.

A dossier records `target_page_sha256`, the hash of the curated page it was
drafted against, and a candidate is skipped only while both its evidence and
that page are unchanged. When the page changes the dossier is redrafted. The
splice is drafted against the page body only; the frontmatter is withheld from
the model and re-attached unchanged. A new section anchored on a heading is
placed after that whole section.

Survivors flow onward via `node submit-proposals.mjs` (weekly cron stage 3):
the survivor's `proposed_page` (the exact page the judge scored) is submitted
as a governed content proposal with `vault propose --level content --diff <file>`
(ADR-2107; contract C2), and only while the live page still has
`target_page_sha256`. The submitter never applies the edit itself; a dossier
that predates the hash, or whose page has changed, is reported `STALE`, is not
banked, and is redrafted by the next promote run. `vault` (the governance
transport) runs Whelk and the conflict detector as **blockers**, then posts a
forum 31402 for a human 31403 signature. There is no VisionClaw round-trip and
no MCP server in this path any more.

A non-empty `blockers` array means **nothing was posted**. The submitter banks
that outcome and never retries it: a subclass cycle or a Whelk inconsistency is
a fact about the model, and rewording the hypothesis cannot fix it.

Addressing is exact-slug-match only (`urn:ngm:class:<slug>`); target pages with
no ontology class are reported and skipped — they need a class *create*
proposal, which stays human-initiated. Idempotent per assertion-fingerprint set
(`promotions/.submitted.json`). Decision surfacing follows ADR-056's split: this
pipeline stages and reports; the signature happens on the existing governed
approval surface, never a second bespoke one.

Idempotent per assertion-fingerprint set; instrument outages defer (retry next
run) rather than reject. Full contract, thresholds, dossier JSON shape, and the
live E2E test record: [references/promotion.md](references/promotion.md).

## Relationship to other skills

- **podcast-knowledge-ingest** (this skill): Weekly cron → processes `downloaded`
  files into ontology entries, marks `processed`
- **youtube-transcript-archiver**: Interactive agent-triggered variant

## Assertion quality gate

Not everything said on a podcast belongs in the ontology. The Loom prompt
filters for:

- Claims backed by a named study, report, or official disclosure
- Quantitative data points (percentages, dollar figures, timelines)
- Direct quotes from named individuals with institutional affiliation
- Events with specific dates and named participants

Excluded: speculation, opinion, hedged predictions, "some people say",
commentary without sourcing.

## Deduplication

The state file tracks assertion fingerprints (`sha256(source + claim_normalised)`).
If the same fact appears in multiple episodes, only the first occurrence is
integrated. Later episodes that add new detail to an existing claim trigger an
update rather than a duplicate insert.
