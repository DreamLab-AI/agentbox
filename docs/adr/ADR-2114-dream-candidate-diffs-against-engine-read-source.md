---
id: ADR-2114
title: Dream candidate diffs are written against source the engine reads from the dispatched commit
date: 2026-09-25
decision_status: accepted
implementation_status: complete
activation_status: live
supersedes: []
superseded_by: []
verified_commit: e31fe2f85faf79b94c1faca393d37902f8ea0db7
verified_paths: [services/dream-engine/src/engine.rs, services/dream-engine/src/candidate_flow.rs, services/dream-engine/src/prompt.rs, services/dream-engine/src/prompt/nightly.tmpl]
owner: jjohare
review_trigger: the dream engine gaining a tool-using (agentic) model call, or a month of nights in which repair.json records more NO-PATCH/absent outcomes than recovered patches; the first live dream night on a rebuilt image (activation → live)
repo: agentbox
domain: GOVERNANCE-capabilities
lineage: amends legacy ADR-061 (dream ACCEPT persisted as a draft PR — the typed ```dream-patch contract); builds on ADR-2024 (evidence-gated acceptance) and ADR-070 (self-GC evidence governance)
evidence_class: source+runtime+deployment
acceptance_boundary: Activation witnessed read-only on 2026-12-02 in the running image sha256 6aae0777 (contents = main 0fd2b5c6c), observations in the Activation witness section and docs/estate-closeout/2026-12-02/activation.md. Not claimed - The repair path (repair.json) was not inspected for a specific night. Source is not re-verified past verified_commit.
---

# ADR-2114 — Dream candidate diffs are written against source the engine reads from the dispatched commit

## Activation witness — 2026-12-02

Observed read-only in the running image `sha256:6aae0777…` (contents = main `0fd2b5c6c`), container started 2026-12-01T10:07:09Z: Nightly runs write `source.json` per repository: `dream-artefacts` commits for 2026-11-30, 2026-12-01 and 2026-12-02, with `source.json` present for the 12-01 and 12-02 nights. Not claimed: The repair path (`repair.json`) was not inspected for a specific night. `verified_commit` is unchanged; this is runtime evidence, not a source re-verification. Probe and verbatim output: [`docs/estate-closeout/2026-12-02/activation.md`](../estate-closeout/2026-12-02/activation.md).

## Scoped source re-verification — 2026-11-03

Apply-repair excerpts use the estate denylist and prompts are redacted. Remote
archives bind the expected tree. Prepared Dream tests cover wrong-tree refusal.

Evidence: [rebuild verification receipt](../estate-closeout/adr-reverification-2026-11-03.md).
This verifies the scoped source amendment, not new whole-record runtime
acceptance. Decision, implementation and activation statuses are unchanged.

## Context
ADR-061 made an ACCEPT night emit its change as a ```dream-patch unified diff, which ADR-2024's gate applies and re-evaluates.
The nightly model is one chat completion (`llm.rs`) with no tools. It received evaluator receipts but **no source text**. The prompt, written for an agent, also told it to run evaluators, build the candidate, publish gists and append the ledger.
The model could not write a diff against code it had never seen. From the dream inbox, between 2026-09-07 and 2026-09-21:
- **12 nights** declared ACCEPT with no dream-patch block (`CandidateState::NoPatch`), across dreamlab-ai-website, nostr-rust-forum, VisionFlow, dream-machine and campaignbuilder;
- **2 nights** emitted a patch that did not apply (`DidNotApply`).

The resulting INCONCLUSIVE dry streaks parked the whole roster, and every night from 2026-09-22 ran with zero eligible repos.

## Decision
1. **The engine supplies the source.** Before the main call, a bounded source-planner completion names at most `DREAM_SOURCE_MAX_FILES` (12) files, optionally with line ranges. Paths the evidence mentions verbatim are added deterministically.
   - Every path must be relative, contain no `..`, be tracked at the dispatched commit, and fall outside the secret denylist (`.env*`, `*secret*`, `*credential*`, key and keystore files).
   - Text is read with `git show <commit>:<path>` from the **same commit** that is archived to the annexe and used as the candidate worktree's base, so the text the model sees is byte-identical to the baseline its diff is applied to.
   - Files are clipped head and tail with an explicit elision marker, within `DREAM_SOURCE_BUDGET` (60 000 B) and `DREAM_SOURCE_FILE_CAP` (16 000 B).
   - The section is appended as `## Source (from <commit>)` and receipted in `<night>/source.json`. The stage is fail-open.
2. **The prompt describes a single completion.** The engine runs evaluators, writes the ledger and opens draft PRs. The model analyses the evidence, freezes a hypothesis, writes the diff and proposes a ledger row whose finding cell the engine takes. It is never asked to run, publish or persist anything. An ACCEPT without a diff is stated to be vetoed.
3. **One repair pass.** A strict ACCEPT with no dream-patch block gets exactly one follow-up completion asking for the diff alone or `NO-PATCH: <reason>`, recorded in `<night>/repair.json`. The report and its VERDICT line are not rewritten. If no diff comes back, the existing NoPatch veto stands.
4. **Tolerant apply.** `git apply` is tried in this order: plain, `--recount`, `--recount --ignore-whitespace`, then `--3way` (only when the diff names real blob ids). A final failure carries the last strategy's stderr.

## Consequences
- The ADR-061 fence and the ADR-2024 gate are unchanged. This ADR only closes the information gap in front of them and adds one bounded retry, so no acceptance is easier to reach than before: every candidate is still re-run against the required evaluators.
- Each night costs up to two extra completions: the source planner always runs, and the repair pass runs only on an ACCEPT without a diff. The prompt grows by up to about 60 KB of source.
- Source text leaves the LAN when the provider is external (Z.AI). The denylist and the existing `redact` pass apply. A repo whose source must not leave the LAN should run with `DREAM_SOURCE_READ=0` or on the Loom.
- Standby is not lifted automatically. After deploy, repos are revived with `/dream revive`. `repair.json` and `source.json` then show whether NoPatch nights stop.

## Verification
At `verified_commit`, `cargo test` in `services/dream-engine` passes 189 tests, including:
- `source::tests` (path validation, denylist, plan parsing, mention extraction, index, slicing and clipping, section budget, repair trigger and classification, blob read at a commit rather than the worktree);
- `persist::tests` (apply order, `--recount` landing a miscounted hunk, last-strategy detail, worktree pinned to an older base);
- `compile::tests` (no agent-only steps, and a proposed ledger row that parses as a ledger row).

`cargo clippy --all-targets -- -D warnings` is clean. No live night has run yet; activation stays `staged` until one has.

## Amendment — 2026-09-25 (`ef7a8c09d`)

Two guards added before landing, from the agentbox-3d session's parallel excerpts work:

- **Key material is withheld, not redacted.** `source::has_secret_content` drops a whole file from the source section when it holds a PEM private key, an `nsec1` bech32 secret (58+ data chars) or a 64-hex run on a key-named line; the receipt records `withheld-key-material`. Name-based denial cannot see a secret inside an ordinary-looking fixture or doc, and the engine's `redact` only rewrites home paths.
- **Binary deletions are refused.** `persist::deletes_binary` rejects a candidate that deletes a binary file before it is applied; the gate records the new `CandidateState::Refused` as an *unproven* veto (a model fault), never as a harness fault, so it cannot masquerade as BLOCKED-ENV. The prompt states the rule.

## Re-verification — 2026-09-26 (`4f9450ac86477bc3832933953454ea577bd3d531`)

Tripped by `engine.rs` gaining `record_digest_status` after the night digest (encrypted forum zones, forum ADR-2016). The tree-read source section, repair pass and candidate construction are untouched. Decision unaffected; `cargo test` 224 pass.

## Re-verification — 2026-09-26 (`84ce199877792a2eee45c4133c0a6c05096a43b8`)

Tripped by `engine.rs` gaining a connected-node health gate (`dispatch::annexe_health`) ahead of `runstate::begin`, with the annexe retention sweep moved in front of it. The gate only decides whether a night is BLOCKED-ENV before an attempt counts; nothing this record decides is on that path. Decision holds; `cargo test` 226 pass.

## Re-verification — 2026-10-02 (`ddfb6d05608da573f071029476f8e2ebbee37bf1`)

Tripped by two dream-engine commits. `68270e953` (NIP-09 withdrawal of resolved governance cases) adds a `withdrawn` count to the `forum.governance` ingest and publish `tool.completed` payloads in `engine.rs` (four changed lines, no control flow), and `383a471cc` changes one prompt string in `compile.rs` ("(ADR-2024)" → "(agentbox ADR-2024)"). The `compile.rs` line is the evaluator-veto sentence in the prompt, which now names the repository its ADR belongs to. The prompt still instructs against the dispatched commit's source, and `source.rs`, `persist.rs` and `candidate.rs` have no diff since `3c5213360`. `cargo test compile::` 10 passed; full crate 248 passed. Still true.

## Re-verification — 2026-10-07 at cca7ea3b151be3ea44907581d40271c714b07dd0

Five dream-engine commits trip this record. None of them touches `source.rs`, which has no diff since `ddfb6d056`. `9400bf6c1` changes one call site in `engine.rs` (`:1185-1193`): the ledger-row picker in `verdict.rs` now strips backticks and accepts only a row dated tonight. `17d366cb1` passes a contextual fallback finding to `append_and_commit_ledger` so that every row is checked against the row contract before it is written. `8dad83c83` adds `vetoed_finding`, which keeps a "Given …" hypothesis out of a vetoed row. `337a110c3` adds `pr_title`, which titles draft PRs from the head of the finding. All four govern how the engine records the model's proposed ledger row and names the PR. That fits the Decision's "proposes a ledger row whose finding cell the engine takes" and leaves the source section, repair pass, apply order and candidate construction untouched. `2d92ad3c1` runs `cargo fmt` over `candidate.rs`, `compile.rs`, `persist.rs` and `engine.rs`. Compared with all whitespace stripped, `candidate.rs` and `compile.rs` are identical. `persist.rs` and `engine.rs` differ only in trailing commas, block braces and one reordered `use` line. The prompt text and the `git apply` strategy order are therefore unchanged. The decision holds.

## Amendment — 2026-10-13 at `044f1d689` (the cost and retry statements)

The core decision stands: the engine reads source from the dispatched commit, the planner gets a single completion, the ADR-2024 gate is unchanged, and every candidate is still re-evaluated. Three statements about cost and retries no longer hold:

- "up to two extra completions" is now **up to three**: the planner, the repair pass (no diff), and **apply-repair**, a second one-shot completion that runs when a candidate diff exists but git refuses it. It carries git's error and the real file text around the failing hunk, never evaluator receipts, and is receipted in `<night>/apply-repair.json` (reused on restart only for the same failed patch digest).
- "one bounded retry" is now **two bounded retries**.
- The apply order is plain, `--recount`, `--recount --ignore-whitespace`, `--3way` (blob ids only), then a `normalise_patch` pass (synthesised `diff --git` headers, trailing blank lines dropped, trailing context padded; `+`/`-` lines untouched) retried with `--recount` and `--recount --ignore-whitespace`. The final error is the as-written failure plus the last normalised attempt, and the `dream-patch` block now ends at the first fence-only line.

`cargo test --lib` in `services/dream-engine` gives 283 passed, 0 failed. The apply-repair pass rewrites the model's diff before it is tested, so a reader of a PR body should not assume the diff is byte-for-byte what the model wrote.

Checked at `218dc12c3` by reading each claim against the code, not by the staleness diff alone. Stamped at `044f1d689`, which adds only the gate fixes in `config/custody/env-classes.json`, the `check-manifest-catalogue` baseline, `services/agentbox-vex`'s README and licence notice, a stale `agentbox.toml` comment, a stale `paths` example in the ontology-augment docs, and the grounding test's stub.

**Re-verified 2026-10-15 (ADR-2141, `58fce653822b`).** Read against the code as it stands after the engine's mechanism moved into `dream-core`/`dream-gate`: tree-read, repair and apply-repair are `dream_core::source`, the candidate build is `dream_core::candidate::run`, driven by `candidate_flow.rs`; the prompt is pinned byte-for-byte by `prompt::tests::the_prompt_matches_the_pre_extraction_golden` (one permitted difference: dream-core's evaluator-section wording drops the "(agentbox ADR-2024)" tag). `cargo test` in `services/dream-engine` passes.

Re-read at `50611f4c8a37`: `candidate_flow.rs` now keys the one apply-repair pass on the typed `AttemptError::PatchDidNotApply` instead of a message prefix, and returns the patch actually judged for replay. The single-completion contract, tree-read and repair semantics described here are unchanged.

Re-read at `33c8b3472a7a` (2026-10-16): the later `engine.rs` edits (per-night lock, finished-night skip, injectable model and forge, resolved protected-path extras) do not change the single-completion contract, tree-read or repair semantics; the candidate flow and prompt are untouched since the last stamp.

## Re-verification — 2026-10-17

ADR-2143 extends step 1: paths the previous night listed under **Sources wanted next night** (and a slot's path-shaped scans) are offered to the planner stage first, capped at half the files and half the bytes (dream-core 0.2.0, ADR-DE-008 there). They pass the same checks (relative, no `..`, tracked at the dispatched commit, outside the denylist), are read from the same commit, clipped within the same budgets, and receipted in `source.json` under `requested_honoured` / `requested_refused`. The stage stays fail-open. Verified at 2305d675e4a532f8091079deb5efcd4fa474085e.

## Re-verification — 2026-10-23

Read `git diff 2305d675e..96a9a925d -- services/dream-engine`. `dream-core` moves to `=0.3.0`, which formats a candidate's own files (ADR-DE-009 there) before the gate; `candidate_flow.rs` now copies `c.formatting` into the candidate record and `engine.rs` adds a second PR-body note when formatting was applied ("the logic is the model's, the layout the formatter's"). The source section, planner, repair pass, apply order and apply-repair are untouched in this repository. One consequence for a reader of this record: the amendment of 2026-10-13 already warned that the PR diff may not be byte-for-byte the model's; it now may also be reformatted, and the PR body says so. The single-completion contract and the "no acceptance is easier to reach" claim hold as far as this repository shows: the adapter still passes every candidate to the gate, and formatting is stated upstream to run before it. The ordering inside `dream-core` 0.3.0 was not read from source here. `judge.rs` forbids `rustfmt` and `cargo fmt` in the adapter, so formatting stays in `dream-core`. `cargo test --locked --lib` 167 passed; `night_e2e` 11 passed. The decision holds. Verified at 96a9a925dec7b19b8b75ecb891cce7a0a24d09e4.

## Scoped repair — 2026-11-03

The adapter's apply-repair path now supplies `estate::source_denylist()` to
`dream_core::source::failing_excerpt_with`, so the repair excerpt observes the
same path and whole-file credential checks as initial source gathering. The
assembled repair prompt also crosses the estate redactor. That redactor
withholds credential-bearing content using dream-core's shared Ontomark
detector before shortening host paths. The detector recognises specified token
shapes; it is not a guarantee that arbitrary confidential text can be identified.

The archive-based annexe transport now creates a local Git snapshot only after
its tree hash matches the prepared candidate. Dream-core can then recheck both
the publishable and evaluated trees after the evaluators finish. These are
identity checks, not a sandbox for arbitrary evaluator commands. Local archive
and whole-night regressions pass; the running nightly service is not updated by
these source changes. Historical verification anchors are retained.

## Re-verification — 2026-11-01 (`cc949bb79`)

Governed-path delta since `21769a881` is the RuVector Postgres credential custody change (ADR-2164 amendment 2), nothing else:

- `services/dream-engine/src/engine.rs`: one test literal: `pg_url: String::new()` becomes `pg: Default::default()` (RuVectorConfig now holds the address and a password-file path).

Nothing this record decides is changed; its status axes are unchanged. Re-run: `git diff 21769a881..cc949bb79 -- services/dream-engine/src/engine.rs`.

Re-verified 2026-11-10 at `062487bec` (PR #43, `dream-review-ledger`; ADR-2190). Governed-path delta since `c7c2f76b9`: `candidate_flow.rs` is a rustfmt re-wrap of the repair-pass `apply_repair_prompt` call (`:217-222`, same arguments, same single follow-up). In `engine.rs`, the review backfill and the archive step are added (ADR-2190). Source planning, the `git show <commit>:<path>` read, the budgets and the tolerant apply order are untouched. The decision and status axes are unchanged. Re-run: `git diff c7c2f76b9..062487bec -- services/dream-engine/src/engine.rs services/dream-engine/src/candidate_flow.rs`.

Re-verified 2026-11-10 at `69d4a8488` (PR #43 review fixes; ADR-2190). Governed-path delta since `062487bec`: `services/dream-engine/src/engine.rs` changes only `backfill_reviews` (`:510`): it now runs `review::backfill_all` on a blocking thread with the configured fallback identity, each fill under its ledger's lock. Candidate construction and the engine-read source are untouched. The decision and status axes are unchanged. Re-run: `git diff 062487bec..69d4a8488 -- services/dream-engine/src/engine.rs`.

Re-verified 2026-11-23 at `e31fe2f85` (`deps/dream-core-0.5.0`, the dream-core 0.5.0 adoption). Governed-path delta since `69d4a8488`: `services/dream-engine/src/engine.rs` only: the draft-PR step (`engine.rs:1868-1907`) sets `DraftPr::head_sha` to the branch tip read by `branch_tip` (`:2232`, `git rev-parse --verify refs/heads/<branch>^{commit}`), and a tip that cannot be read publishes nothing and takes the existing lost-PR alert. The candidate is still built from the engine-read source under the `dream-patch` contract; `candidate_flow.rs`, `prompt.rs` and `nightly.tmpl` are untouched. The decision and status axes are unchanged. Re-run: `git diff 69d4a8488..e31fe2f85 -- services/dream-engine/src/engine.rs`; `cargo test --locked` in `services/dream-engine` passes 256 + 11 + 3 at `e31fe2f85`.
