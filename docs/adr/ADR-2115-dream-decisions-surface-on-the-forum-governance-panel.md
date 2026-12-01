---
id: ADR-2115
title: Dream-machine decisions surface on the forum governance panel, and the nightly digest reports every outcome
date: 2026-09-25
decision_status: accepted
implementation_status: complete
activation_status: staged
supersedes: []
superseded_by: []
verified_commit: 9588fda5997abaf3224c73428852fa9c5860b363
verified_paths: [services/dream-engine/src/governance.rs, services/dream-engine/src/digest.rs, services/dream-engine/src/relay.rs, services/dream-engine/src/inbox.rs, services/dream-engine/src/engine.rs, config/hooks/dream-inbox-surface.cjs]
owner: jjohare
review_trigger: JunkieJarvis registered in the relay agent_registry and the first night that publishes cases (activation_status → live), or any change to the forum's 31402/31403 wire format
repo: agentbox
---

# ADR-2115 — Dream-machine decisions surface on the forum governance panel

## Scoped forum-v2 relay verification — 2026-12-01

Reviewed the governed delta through `9588fda5997abaf3224c73428852fa9c5860b363`: `services/dream-engine/src/relay.rs`. The change repoints every forum consumer from the retired v1 workers to the v2 workers (`forum_relay_url`, `forum_auth_api`, the governance and poker relay values, code defaults, identity-port relay allow-lists), adds the `check-no-v1-forum-endpoints` invariant and corrects the JunkieJarvis start-up log's brain label. Nothing this record governs (ADR-2115 — Dream-machine decisions surface on the forum governance panel) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped source re-verification — 2026-11-03

Digest and governance share escaped-pipe ledger parsing; context follows
configured ledger paths and rejects invalid-config decoys. Isolated signing uses
distinct governance/forum aliases. No live forum publication is certified.

Evidence: [rebuild verification receipt](../estate-closeout/adr-reverification-2026-11-03.md).
This verifies the scoped source amendment, not new whole-record runtime
acceptance. Decision, implementation and activation statuses are unchanged.

## Scoped ledger reader repair — 2026-11-03

The digest and governance case now share the escaping-aware ledger cell parser: a finding containing `\\|` retains its verdict and witness columns. Governance context also resolves the ledger through the same validated/defaulted `dream.config.json` loader as digest collection, rather than a hardcoded path. Invalid or absent configuration leaves ledger context empty; independently recorded night metadata remains available. Regressions cover a non-default ledger with a conflicting default-path decoy, escaped finding pipes, and malformed configuration. These are source and native-test checks, with no forum publication or live activation claim; the historical `verified_commit` is unchanged.

## Context

The dream engine queues human decisions (report "Human action recommended" items, night-health alerts) in `workspace/.agentbox/dream-inbox.json`. The only route to the operator was `dream-inbox-surface.cjs`, which injected two item bodies into whatever Claude session came next. The operator did not know the queue existed; it reached 59 open items between 7 and 25 September 2026. The forum digest (`scripts/dream-night-digest.mjs`) counted only ACCEPT/REJECT/INCONCLUSIVE ledger rows and never read the inbox. From 14 to 25 September it posted "No dream cycles ran tonight" while repos were failing dispatch, running without a patch, or all parked. The forum already has a decision mechanism, the Agent Control Surface Protocol: panels (31400), requests (31402) and signed admin decisions (31403), with broker-case projection, receipts, risk tiers and ageing. The dream engine never used it.

## Decision

- **The governance panel is where dream decisions are made.** JunkieJarvis publishes one kind-31400 panel with `d = dream-machine`, and one kind-31402 case per open inbox item:
  - `d = dream-<item id>`, `a = 31400:<jarvis>:dream-machine`, `panel = dream-machine`;
  - the ACSP broker tags `priority`, `risk-tier`, `category`, `subject-kind`, `subject-id` and `title`;
  - content is a core `ActionRequest`. Questions are medium tier; alerts are low.
- **Answers are the operator's signed decisions.** At the start of each night the engine ingests the kind-31403 decisions on those cases. It verifies each signature, ignores decisions signed by JunkieJarvis itself, requires the decision to name the currently published request, and takes the newest per case.
  - approve → answered (an alert → acknowledged and dismissed);
  - reject → answered, with the reason;
  - amend → answered, with the operator's text;
  - delegate → stays open.
  - The panel-level `acknowledge-alerts` action dismisses the open alerts published before it was pressed.
- **The inbox JSON is the engine's working copy, not the operator's inbox.** `scripts/dream-inbox.mjs` stays as a local break-glass path.
- **The digest reports every outcome.** It is composed in Rust from the night-health record, which now also lists the nominated, standby and cap-deferred repos. It states ACCEPT, REJECT, INCONCLUSIVE, BLOCKED-ENV, HANDOFF, FAILED and nights where nothing was eligible, and ends with the number of decisions waiting and a link to the panel. It remains visibility, not approval.
- **The session hook is a reminder only**: one line with the count and the panel URL, at most every four hours, and no item bodies.

## Consequences

- The relay admits 31400/31402 only from keys in its `agent_registry`, so JunkieJarvis must be registered there before anything reaches the panel. Until then publishing is rejected, and each item stays unpublished and is retried the next night. That is why activation is `staged`.
- Decisions get what the governance plane already provides: an admin-only signing gate, a receipt trail, supersession, ageing (`max-pending-hours = 168`) and a rationale requirement at higher tiers.
- Only the forum's fixed per-case controls exist (Approve / Reject / Amend / Delegate), so there is no per-case "dismiss". Approving an alert acknowledges it, and Amend carries free text.
- `scripts/dream-night-digest.mjs` and its `DREAM_DIGEST_STYLE=terse` form are deleted. The engine owns digest and governance I/O (`dream-engine digest`, `dream-engine governance publish|ingest`).
- Forum I/O is fail-open (`DREAM_GOVERNANCE=0` opts out). An unreachable relay delays a decision by a night but never taints one.

## Verification

At `verified_commit`, `cargo test` in `services/dream-engine` passes 212 tests (this branch also carries ADR-2114), including:
- panel/case round-trips through core `PanelDefinition`/`ActionRequest`/`PanelPolicy`/`TaskProperties`, with tag and content declarations agreeing;
- the decision mapping;
- rejection of self-signed, forged and stale-bound decisions;
- the scope of the panel acknowledgement;
- digest composition for normal, harness-failure, zero-eligible, legacy-record and missing-record nights.

`cargo clippy --all-targets -- -D warnings` is clean.

Licensing: `dream-engine` is `AGPL-3.0-only` (operator decision 2026-09-25, recorded in ADR-2030) and links `nostr-bbs-core` directly. Event types, signing (`sign_event`), strict verification (`verify_event_strict`), key parsing and every governance wire type (`PanelDefinition`, `ActionRequest`, `DecisionOutcome`, `TaskProperties`, `PanelPolicy`, `RiskTier`, `KIND_*`) are the forum's own, so the engine cannot drift from the relay and client parsers; the tests are direct round-trips through those types. (An earlier cut of this change kept the crate permissive by mirroring the wire types over the MIT `nostr` crate; the operator chose linking core instead.)

`dream-engine governance publish --dry-run` against a copy of the live inbox emitted the expected 31400/31402 wire format. `dream-engine digest --dry-run` rendered the 2026-09-25 zero-eligible night.

`node tests/config/dream-inbox-surface.test.mjs` passes 8 checks: pointer only, no item bodies, the inbox is not written, rate-limited, and fail-open.

## Amendment — 2026-09-25 (`ef7a8c09d`)

The pointer hook emits `{"hookSpecificOutput":{"hookEventName":"UserPromptSubmit","additionalContext":…}}`. Claude Code reads UserPromptSubmit context only from that shape; the previous top-level `additionalContext` was silently dropped, so the earlier inbox hook never reached a model (found by the agentbox-3d session from transcripts). The hook also skips harness-generated turns (`<task-notification>`, `<agent-message>`, `<system-reminder>`) and writes its rate-limit stamp only after the pointer is flushed.

## Re-verification — 2026-09-26 (`4f9450ac86477bc3832933953454ea577bd3d531`)

Tripped by the encrypted-zone digest (forum ADR-2016, `src/zone_crypto.rs`). `digest.rs` `publish` now encrypts the digest to the latest dreamlab zone-key epoch when `ENCRYPTION_ENABLED` is `true` and the zone is flagged encrypted, and withholds it (status `digest: skipped — no zone key …`) without a key — never plaintext; `NightHealth` gains an optional `digest` field and `engine.rs` records it plus an inbox alert, which this record's own panel then surfaces. Composition, delivery verification and the panel/decision flow are unchanged; with the gate off the digest is byte-for-byte the previous plaintext post. Decision holds.

## Re-verification — 2026-09-26 (`84ce199877792a2eee45c4133c0a6c05096a43b8`)

Tripped by `engine.rs` gaining a connected-node health gate (`dispatch::annexe_health`) ahead of `runstate::begin`, with the annexe retention sweep moved in front of it. The gate only decides whether a night is BLOCKED-ENV before an attempt counts; nothing this record decides is on that path. Decision holds; `cargo test` 226 pass.

## Re-verification — 2026-10-02 (`ddfb6d05608da573f071029476f8e2ebbee37bf1`)

Tripped by `68270e953`, which extends this decision without changing it. Once an inbox item is no longer open, the engine withdraws its kind-31402 with a NIP-09 kind-5 signed by the publishing key. The kind-5 carries `e` = request id, `a` = `31402:<agent>:<case d>` (withheld when a re-opened item shares the id) and `k` = 31402. This happens in `ingest` for items it just resolved, in the nightly `publish` sweep, and via `dream-engine governance withdraw [--dry-run]`. `inbox.rs` records `withdrawn_event_id` (serde default, so old inbox files load), and a withdrawal is never re-sent. It is fail-open, like all forum I/O here. "One kind-31402 case per open inbox item" is now true of what the relay serves, not only of what is published. `cargo test governance::` 15 passed; full crate 248 passed. Activation note: the supervised `dream-engine` in the running image predates `68270e953` (no withdrawal strings in the binary), so the nightly sweep needs the rebuild; check A4 of `scripts/activation/adr-2087-check.sh` asserts it. Still true, extended.

## Re-verification — 2026-10-03 (`275e12356319a9630846656580d497d53de3d38c`)

Tripped by custody X-1 step 1, W2 (`custody/w2-env-scrub`: `0965a9c8c`, `042115499`, `275e12356`; bypass 3, ROLE secrets out of PID 1's environment). `services/dream-engine/src/relay.rs` `load_signing_key` gains the ROLE-secret contract: `<VAR>_FILE` first; the env var and then the repo `.env` only with the flag off; under the flag a bare variable is a logged leak and `.env` is not read. Signing and verification are unchanged (dream-engine 253/253). **Consequence under the flag with W1:** the devuser engine cannot read the `ab-identity` key file, so panel and digest posts stop (fail-open: "the forum is unreachable tonight") until `forum_event` on the identity port (W3b). The decision holds.
Re-verified by `git diff ddfb6d056..275e12356 -- <verified_paths>`. No re-implementation was needed. The image is unverified until the owner's rebuild.

## Re-verification — 2026-10-07 at cca7ea3b151be3ea44907581d40271c714b07dd0

The same five dream-engine commits trip this record. `governance.rs`, `digest.rs`, `relay.rs` and `config/hooks/dream-inbox-surface.cjs` have no diff since `275e12356`. In `inbox.rs`, `2d92ad3c1` (cargo fmt) only reflows the `let … else` in `resolve_in` onto one line (`:162`). In `engine.rs`, `9400bf6c1`, `8dad83c83`, `17d366cb1` and `337a110c3` change ledger-row selection, contract repair, the VETOED prefix and draft-PR titles. `17d366cb1` also passes a fixed finding into the BLOCKED-ENV and HANDOFF ledger appends (`:1568-1576`, `:1676-1684`). The `inbox::add` alert and question writes that follow those appends are unchanged. No hunk touches panel or case publishing, decision ingest, signature checks, withdrawal or digest composition. The decision holds.

## Re-verification — 2026-10-13 at `044f1d689`

The decision holds. Every claim below was checked against the code, and the tripped hunks are unrelated to it.

Claims checked:

- one kind-31400 panel d=dream-machine and one kind-31402 case per open inbox item with d=dream-<id>, a/panel tags, ACSP broker tags, core ActionRequest, questions medium / alerts low
- decision ingest rules (signature verified, self-signed ignored, bound to current request, newest wins, mapping approve/reject/amend/delegate, acknowledge-alerts scope)
- digest composed in Rust, reports every outcome
- forum I/O fail-open, DREAM_GOVERNANCE=0 opt-out
- session hook is pointer-only

Evidence:

- governance.rs diff: request_event still builds tier/priority Low for alert, Medium for question (hunk @@ -266); title tag still emitted (title_for now takes CaseContext); panel_definition only bumps version 1.0.0->1.1.0 and adds 'outcome' and 'pr' fields; additions are case_context/CasePaths/outcome_line/reasoning_for (richer case text and PR link)
- no hunk in ingest, signature check, planner, acknowledge-alerts or withdrawal code (diff shows only publish() signature + request_event call sites + new tests)
- withdrawal_event passes CaseContext::default() to request_event so withdrawal tag matching is unchanged
- engine.rs: governance::publish(&inbox_path, &paths, false) still wrapped by nj.called('forum.governance')/completed; digest.rs, relay.rs, dream-inbox-surface.cjs not changed (empty in the diff command scope)
- cargo test --lib -> 283 passed incl. governance::tests::planner_applies_newest_valid_admin_decision_bound_to_the_request and planner_rejects_self_review_forgery_and_stale_request_binding

Commands run: `git -C agentbox diff cca7ea3b1..218dc12c3 -- services/dream-engine/src/*.rs; CARGO_TARGET_DIR=<scratch> cargo test --locked --offline --lib (services/dream-engine) -> 283 passed, 0 failed`

Not checked, and notes: Case bodies/titles are richer and the title now starts with repo and date instead of 'Alert/Decision'; the ADR makes no claim about wording, only about tags and ActionRequest shape, which still agree (tests round-trip). Optional note: panel version is now 1.1.0. node tests/config/dream-inbox-surface.test.mjs not re-run (hook file unchanged). Live relay acceptance (JunkieJarvis registration) is runtime-only.

Checked at `218dc12c3` by reading each claim against the code, not by the staleness diff alone. Stamped at `044f1d689`, which adds only the gate fixes in `config/custody/env-classes.json`, the `check-manifest-catalogue` baseline, `services/agentbox-vex`'s README and licence notice, a stale `agentbox.toml` comment, a stale `paths` example in the ontology-augment docs, and the grounding test's stub.

**Re-verified 2026-10-15 (ADR-2141, `58fce653822b`).** Read against the code as it stands after the engine's mechanism moved into `dream-core`/`dream-gate`: governance, relay and inbox are unchanged; `digest.rs` reads the dry streak from `dream_core::streak` and words it as "dry nights (rejected or inconclusive)" (ADR-2141); `engine.rs` still publishes and ingests around each night. `cargo test` in `services/dream-engine` passes.

Re-read at `50611f4c8a37`: the later `engine.rs` edits (replay capture through `judge::judge`) do not touch the governance publish and ingest path, the digest or the inbox.

Re-read at `33c8b3472a7a` (2026-10-16): `digest.rs` only gained a `DREAM_HEALTH_PATH` override for the health-record path (default unchanged), and `engine.rs` gained the lock, finished-night skip and an early return when every selected night is held by another engine, so no digest or summary is overwritten from there. The governance publish and ingest path, the digest wording and the inbox are unchanged.

## Re-verification — 2026-10-17

ADR-2143 changes only what a case says, not how it is published or answered: a question in the four-field shape (`Decision · Why · If approved · If not`) is rendered as labelled lines in `reasoning_for` and titled by its Decision; a source-supply ask never becomes a case. Event kinds, tags, the `ActionRequest` content and the decision ingest are unchanged. Verified at 2305d675e4a532f8091079deb5efcd4fa474085e.

## Re-verification — 2026-10-23

Read `git diff 2305d675e..96a9a925d -- services/dream-engine`. The single `engine.rs` hunk (`:1709-1732`) only extends the draft-PR body with a formatting note; it does not touch `governance::publish` or `ingest`, the digest, the inbox or the relay path. `governance.rs`, `digest.rs`, `relay.rs` and `inbox.rs` have no diff. The pin move to `dream-core`/`dream-gate` `=0.3.0` does not change forum event kinds, tags or `ActionRequest` shape (those come from `nostr-bbs-core`, unchanged). `cargo test --locked --lib` 167 passed. The decision holds. Verified at 96a9a925dec7b19b8b75ecb891cce7a0a24d09e4.

## Re-verification — 2026-11-01 (`cc949bb79`)

Governed-path delta since `21769a881` is the RuVector Postgres credential custody change (ADR-2164 amendment 2), nothing else:

- `services/dream-engine/src/engine.rs`: one test literal: `pg_url: String::new()` becomes `pg: Default::default()` (RuVectorConfig now holds the address and a password-file path).

Nothing this record decides is changed; its status axes are unchanged. Re-run: `git diff 21769a881..cc949bb79 -- services/dream-engine/src/engine.rs`.

Re-verified 2026-11-10 at `062487bec` (PR #43, `dream-review-ledger`; ADR-2190). Governed-path delta since `c7c2f76b9` has three parts. (1) `digest.rs:229` and `governance.rs:195`: the reports path in the digest footer and in a case's evidence line moves from `workspace/.tmp/dream-annexe-artefacts` to `workspace/dream-artefacts`. (2) `engine.rs`: an archive failure is written as an inbox `alert` (`:499`) before the governance publish, so it surfaces tonight as a low-tier case, as this record provides for alerts. (3) The review backfill runs at night start, after decision ingest. Decision ingest, signature rules, case shape and digest composition are unchanged. The decision and status axes are unchanged. Re-run: `git diff c7c2f76b9..062487bec -- services/dream-engine/src/digest.rs services/dream-engine/src/governance.rs services/dream-engine/src/engine.rs`.

Re-verified 2026-11-10 at `69d4a8488` (PR #43 review fixes; ADR-2190). Governed-path delta since `062487bec`: `services/dream-engine/src/engine.rs` changes only `backfill_reviews` (`:510`): it now runs `review::backfill_all` on a blocking thread with the configured fallback identity, each fill under its ledger's lock. Decision ingest, signature rules, case shape and digest composition are unchanged. A new inbox `alert` (repo `archive`, night id `artefact-migration`) is raised from `main.rs` when the nights are still in the legacy directory; it reaches the panel as a low-tier case, as this record provides for alerts. The decision and status axes are unchanged. Re-run: `git diff 062487bec..69d4a8488 -- services/dream-engine/src/engine.rs`.

Re-verified 2026-11-23 at `e31fe2f85` (`deps/dream-core-0.5.0`, the dream-core 0.5.0 adoption). Governed-path delta since `69d4a8488`: `services/dream-engine/src/engine.rs` only: the draft-PR step (`engine.rs:1868-1907`) sets `DraftPr::head_sha` to the branch tip read by `branch_tip` (`:2232`, `git rev-parse --verify refs/heads/<branch>^{commit}`), and a tip that cannot be read publishes nothing and takes the existing lost-PR alert. The governance publish, the digest, the relay and the inbox are untouched (`governance.rs`, `digest.rs`, `relay.rs`, `inbox.rs` unchanged). The decision and status axes are unchanged. Re-run: `git diff 69d4a8488..e31fe2f85 -- services/dream-engine/src/engine.rs`; `cargo test --locked` in `services/dream-engine` passes 256 + 11 + 3 at `e31fe2f85`.
