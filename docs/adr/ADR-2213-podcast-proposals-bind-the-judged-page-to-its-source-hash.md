---
id: ADR-2213
title: Podcast promotion proposes the exact judged page only against its source hash
date: 2026-11-22
decision_status: accepted
implementation_status: complete
activation_status: staged
supersedes: []
superseded_by: []
verified_commit: 9516b9cb30ead73da53f83f4848dd89c1e0d04e3
verified_paths: [services/podcast-ingest/src/promote, skills/podcast-knowledge-ingest/submit-proposals.mjs, skills/podcast-knowledge-ingest/run-promote.sh, skills/podcast-knowledge-ingest/tests/submit-proposals.test.mjs]
owner: operator
review_trigger: dossier freshness, page splicing, working-note ownership or proposal transport changes
repo: agentbox
domain: BASELINE-container
evidence_class: source+test
acceptance_boundary: Offline Rust tests 182 passed and JavaScript proposal tests 11 passed. Source is committed; production image activation, model-quality evaluation, corpus repair and live governance proposals are not claimed.
---

# ADR-2213 — Podcast proposals carry the exact judged page and source hash

## Decision

A terminal dossier is current only while both its evidence fingerprints and
target-page SHA-256 match. Store the judged whole `proposed_page` and the
`target_page_sha256` in its proposal payload. The submitter checks the live
page hash and hands that stored page to `vault propose --level content --diff`.
It does not implement another splice algorithm or directly edit the curated
vault. A stale/legacy dossier is reported without banking a permanent blocker;
the next promotion run can redraft it. Governance still requires approval.

Draft only against the body, retaining valid LF/CRLF frontmatter byte for byte.
A section inserted after a heading goes after that section, not between its
heading and body. Private rejected-candidate working notes use `type: Note`,
`public: false`, provenance and normal Markdown instead of invalid legacy
properties. Retain existing non-stage notes; refuse symlinked/unreadable pages.
An explicit `--refresh-working-pages` rewrites derived reject notes without a
model call; builds never execute that operation. The scheduled wrapper refuses
an old binary lacking the format-change flag instead of re-breaking notes.

## Limits

The hash comparison is a freshness check, not an atomic lock through later
governance approval/application. Normal proposal conflict handling remains
necessary. Working-note marker ownership is not a cross-process write lock.
No new corpus path authority, listener, durable adapter or model policy is
introduced. Tests use fixtures/tempdirs; no live Loom/Gemini call, proposal,
working-vault refresh or corpus migration was run during preparation.

## Amendment — 2026-11-25
Working-note format is now chosen by the target vault's vocabulary version, and a refresh keeps a person's edits: see ADR-2222. Where this record says private notes use `type: Note` and `public: false`, that is the vocabulary-2 shape; vocabulary 3 writes a `Brief`. The scheduled wrapper also refuses a binary without `--adopt-unmarked-pages`. Re-verified at the pinned commit with `cargo test --offline -- --include-ignored` (226 passed).

## Re-verified — 2026-11-26 at `c556773556095e0b7a6e5736f28f1c95acf39ce9`

Governed delta since `e98d2c69a`: `services/podcast-ingest/src/promote/run.rs` (`aea14766c`). `refresh_working_pages` and `land_working_page` each gain a `_using` variant that takes the tools (normaliser, pin function, adopt flag); the public functions build the real tools and delegate, so behaviour is unchanged. The refresh test now supplies an identity normaliser, because the real one shells out to `ontomark`, which the Nix build sandbox lacks. No claim of this record is affected.

Checked with `git diff e98d2c69a..c55677355 -- services/podcast-ingest` read in full; `cargo test` for the service passed with `ontomark` made unreachable (224 pass) at `aea14766c`, and the host image build ran the same tests in its sandbox. Decision and status axes unchanged.

## Scoped qwen4 model-id verification — 2026-12-04

Reviewed the governed delta through `9516b9cb30ead73da53f83f4848dd89c1e0d04e3`: `services/podcast-ingest/src/promote/mod.rs` changes `DEFAULT_LOOM_MODEL`. The Loom now serves Qwen4-35B-A3B and its façade answers any model name, so these are naming changes behind the model-swap door. Nothing this record governs (Podcast promotion proposes the exact judged page only against its source hash) changes meaning; the decision holds. Activation is not claimed by this source check.
