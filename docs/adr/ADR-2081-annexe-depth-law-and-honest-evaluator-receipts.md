---
id: ADR-2081
title: Annexe mirrors workspace depth; evaluator receipts carry the producer's exit code; a no-patch ACCEPT is unproven, not a harness fault
date: 2026-09-07
decision_status: accepted
implementation_status: complete
activation_status: live
supersedes: []
superseded_by: []
verified_commit: e31fe2f85faf79b94c1faca393d37902f8ea0db7
verified_paths: [services/dream-engine/src/engine.rs, services/dream-engine/src/runner.rs, services/dream-engine/src/dispatch.rs, services/dream-engine/src/candidate_flow.rs]
owner: jjohare
review_trigger: first nightly dream-engine run on the rebuilt image (live supervised binary carries 'bash -o pipefail -c', checked 2026-10-30) whose receipts show the annexe depth layout and a pipefail-graded evaluator — that receipt moves this to live; or any change to annexe layout or receipt classification
repo: agentbox
evidence_class: source+runtime+deployment
acceptance_boundary: Activation witnessed read-only on 2026-12-02 in the running image sha256 6aae0777 (contents = main 0fd2b5c6c), observations in the Activation witness section and docs/estate-closeout/2026-12-02/activation.md. Not claimed - The annexe depth law was not observed in a night's output. Source is not re-verified past verified_commit.
---

# ADR-2081 — Annexe mirrors workspace depth; evaluator receipts carry the producer's exit code; a no-patch ACCEPT is unproven, not a harness fault

## Activation witness — 2026-12-02

Observed read-only in the running image `sha256:6aae0777…` (contents = main `0fd2b5c6c`), container started 2026-12-01T10:07:09Z: The supervised `dream-engine --loop` runs from the Nix store. The baked binary carries the pipefail wrapper and the unproven-veto strings, and the loop wrote `dream-last-night.json` at 2026-12-02T01:50Z. Not claimed: The annexe depth law was not observed in a night's output. `verified_commit` is unchanged; this is runtime evidence, not a source re-verification. Probe and verbatim output: [`docs/estate-closeout/2026-12-02/activation.md`](../estate-closeout/2026-12-02/activation.md).

## Scoped source re-verification — 2026-11-03

Remote archives reconstruct and verify the expected git tree before evaluation.
The wrong-bytes fixture passes. Canonical workspace depth and pipefail remain.

Evidence: [rebuild verification receipt](../estate-closeout/adr-reverification-2026-11-03.md).
This verifies the scoped source amendment, not new whole-record runtime
acceptance. Decision, implementation and activation statuses are unchanged.

## Context
Seven nights of dream-cycle reports (2026-09-01 → 09-07, six repos) were harvested on 2026-09-07. Four engine defects explained most of the wasted nights:
1. `services/nostr-pod-bridge` path-deps climb `../../../../`; the annexe extracted agentbox at `remote_dir/agentbox` while the checkout is `workspace/project/agentbox`, so cargo sought the siblings one directory *above* the night dir (ADR-060 shipped them *inside* it). The REQUIRED `sovereign-mesh-bridge` gate failed at manifest load every night.
2. Evaluators ran under bare `bash -c`; every declared entrypoint ends in `| tail -N`, so the receipt recorded `tail`'s 0 and the failing build classified `PASSED` — a pipe-masked false positive that upheld an ACCEPT on 09-06 (PR #4).
3. `gate.rs` graded candidate-phase receipts whenever ACCEPT was claimed, so a measurement night that shipped no patch produced three "never ran" harness vetoes and a `BLOCKED-ENV` (website 09-07) over green baseline receipts.
4. The ledger finding cell was the frozen hypothesis truncated at 80 chars, breaking the ledger row contract (dream-engine PR #10) that the engine's own target repo now enforces.

## Decision
- **Depth law.** The annexe mirrors each repo's canonical path relative to the workspace root (`engine::annexe_subpath`): target at `remote_dir/project/agentbox`, siblings at `remote_dir/<sibling>`. Symlinked nominations resolve to their real depth. A repo outside the workspace falls back to its leaf name.
- **Honest receipts.** Both runners execute `bash -o pipefail -c`. Tailing output is allowed; masking status is not. Repos need no `set -o pipefail` in `dream.config.json`.
- **Unproven ≠ harness.** Candidate-phase receipts are graded only when a candidate tree was applied. An ACCEPT without a patch is an `unproven` veto → `INCONCLUSIVE` (counts toward the dry streak; raises no operator alert).
- **Ledger cell provenance.** `sanitise_finding` takes the report's own Step-19 ledger row cell when it satisfies the contract (≤80 chars, no "Given", no pointer), then a contract-satisfying `Finding:` line, and only then the hypothesis. `sanitise_finding_full` (memory rows, PR bodies) still carries the whole hypothesis.
- The two receipt changes land together: pipefail with the siblings still unresolved would have vetoed every annexe ACCEPT (PR #4's warning, upheld).

## Consequences
- `sovereign-mesh-bridge` is a real gate again; the FALLBACK rule from PR #4 is withdrawn (`docs/dream-cycle/evaluator-status-20260906.md`).
- Any entrypoint whose producer legitimately exits non-zero on a healthy tree (a `grep` with no matches, `cargo bench` without benches) now fails honestly; nominated repos were audited the same day (loom, forum, host project, VisionFlow, website) and their configs adjusted.
- With pipefail, `| tail -N` discards the *head* of a failing run; repos should tail generously (website bench raised to 60).
- The supervised loop still runs the Nix-store binary; the fix is live for `--once` runs from `services/dream-engine/target/release` and activates for the nightly loop at the next image rebuild (**HANDOFF (rebuild)**).

## Verification
`cargo test` in `services/dream-engine`: 155 passed (new: `annexe_subpath_mirrors_real_depth_under_the_workspace`, `local_runner_does_not_let_a_tail_pipe_mask_a_failure`, `accept_without_a_candidate_patch_is_unproven_not_a_harness_fault`, `sanitise_prefers_the_reports_own_ledger_row_cell`, `sanitise_ignores_a_ledger_row_cell_that_breaks_the_contract`, `sanitise_prefers_a_self_contained_finding_line_over_the_hypothesis`). Live check: `dream-engine --once --target agentbox` after this commit must show `sovereign-mesh-bridge` compiling the bridge against shipped siblings in `receipts/baseline/`.

## Independent source re-verification — 2026-09-07

The initial ADR gate correctly refused the older `verified_commit`: the four governed files changed in implementation commit `2c521c5bb364944547a31192268a7e68b0953c20`. The [original failed-check receipt](../../../../VisionFlow/docs/estate-review/evidence/2026-09-07/adr2081-provenance-failure.json) is retained, including its old/current blob identities. This annex follows fresh source inspection and executable verification; it does not waive that failure.

| Decision clause | Current implementation inspected | Verification boundary |
|---|---|---|
| Annexe depth law | `engine.rs:541-548` derives and uses canonical repo subpath; `:815-823` reuses it for candidate worktrees; `:1420-1468` ships siblings and resolves canonical workspace-relative paths, with leaf fallback | Local real-directory/symlink/outside-workspace test passes. No remote the connected node transfer/build was run. |
| Producer exit status | `runner.rs:64-84` wraps SSH commands in `bash -o pipefail -c`; `:97-105` applies the same inner shell locally | Local failing producer piped through `tail` retains exit 101; wrapper quoting and timeout tests pass. No SSH execution claimed. |
| Candidate receipt grading | `gate.rs:216-253` marks no-patch ACCEPT unproven and grades evaluator receipts only for `CandidateState::Applied` | No-patch ACCEPT is INCONCLUSIVE rather than a harness fault; broken and valid candidate rerun tests pass. |
| Ledger finding selection | `verdict.rs:347-414` prefers a contract-valid dated table finding, then a valid Finding line; `:417-430` retains the full hypothesis selection path for full findings | Preferred/invalid ledger cell, Finding fallback, table safety and full-hypothesis tests pass. The source's older preference-order doc comment remains stale; the executable branch above governs. |

`cargo test --locked --offline --lib` in `services/dream-engine` passed **155 tests, 0 failed** on the inspected clean governed source paths. [Exact output](../../../../VisionFlow/docs/estate-review/evidence/2026-09-07/adr2081-dream-engine-tests.log) and the [source/test receipt](../../../../VisionFlow/docs/estate-review/evidence/2026-09-07/adr2081-reverification.json) bind this run to the updated revision and working-file hashes. The four source blobs are unchanged between the implementation commit and that revision. No implementation code changed during re-verification.

Retain **accepted / complete / staged** for this source-and-local-test scope. The supervised Nix-store process, rebuilt image, actual the connected node annexe layout and live evaluator receipts were not inspected or exercised. The original rebuild/activation acceptance remains required.

## Re-verification — 2026-09-21 (`b680a7aeef604276af73e00e1eb5156f379530ae`)

Tripped by `services/dream-engine/src/{engine,runner}.rs` via `2899b3b7e` (address generalisation), `fb80b1be7` (Loom placeholder resolution) and `bc4a9b259` (ADR-2087 task properties); `gate.rs` and `verdict.rs` are unchanged. All four decision points re-established at `HEAD`: `pub fn annexe_subpath(repo_path, workspace_root)` with its symlink-resolving depth test (`engine.rs:1471`, test `:1574`); both runners still build `bash -o pipefail -c` with the load-bearing comment and the propagation test (`runner.rs:65`, `:99`, `:225`); a no-patch ACCEPT is still `Veto::unproven` → `INCONCLUSIVE` (`gate.rs:62`, `:220`, `:229`, test `accept_without_a_candidate_patch_is_unproven_not_a_harness_fault` at `:483`); `sanitise_finding` / `sanitise_finding_full` both present (`verdict.rs:347`, `:417`). Claim STILL TRUE. `activation_status: staged` is unchanged — activation is still a supervised-loop receipt from a rebuilt image, which reading cannot supply.

## Re-verification — 2026-09-25 (`5a7226b797c5949771e8b8ddcd69cfddd3c7f533`)

Tripped by the governance-surfacing change (ADR-2115), which edits `run_night` in `engine.rs` (decision ingest at night start, a richer night-health record, governance publish and a Rust digest in place of the `dream-night-digest.mjs` subprocess). None of this record's four decisions is touched: `annexe_subpath` and `sanitise_finding` are unchanged (`git diff de84739ee..5a7226b79 -- services/dream-engine/src/engine.rs` adds no line mentioning either), and `runner.rs`, `gate.rs` and `verdict.rs` have no diff at all. All six tests this record names pass at `5a7226b79` (`cargo test -- --exact <name>` in `services/dream-engine`, each `1 passed`); `runner.rs:57-61` still documents and applies `-o pipefail`. Still true.

## Re-verification — 2026-09-26 (`4f9450ac86477bc3832933953454ea577bd3d531`)

Tripped by `engine.rs` gaining `record_digest_status` after the night digest (writes the digest outcome into `dream-last-night.json` and raises an inbox alert when the digest was withheld for want of a zone key — forum ADR-2016). `annexe_subpath`, `sanitise_finding` and evaluator-receipt handling are untouched. Decision unaffected; `cargo test` 224 pass, clippy `-D warnings` clean.

## Re-verification — 2026-09-26 (`84ce199877792a2eee45c4133c0a6c05096a43b8`)

Tripped by `engine.rs` gaining a connected-node health gate (`dispatch::annexe_health`) ahead of `runstate::begin`, with the annexe retention sweep moved in front of it. The gate only decides whether a night is BLOCKED-ENV before an attempt counts; nothing this record decides is on that path. Decision holds; `cargo test` 226 pass.

## Re-verification — 2026-10-02 (`ddfb6d05608da573f071029476f8e2ebbee37bf1`)

Tripped by two dream-engine commits. `68270e953` (NIP-09 withdrawal of resolved governance cases) adds a `withdrawn` count to the `forum.governance` ingest and publish `tool.completed` payloads in `engine.rs` (four changed lines, no control flow), and `383a471cc` changes one prompt string in `compile.rs` ("(ADR-2024)" → "(agentbox ADR-2024)"). No decision here is touched: the `engine.rs` change adds no line mentioning `annexe_subpath` or `sanitise_finding`, and `runner.rs`, `gate.rs` and `verdict.rs` have no diff since `3c5213360`. `cargo test` 248 passed. Still true.

## Re-verification — 2026-10-07 at cca7ea3b151be3ea44907581d40271c714b07dd0

`runner.rs` and `gate.rs` change only in `2d92ad3c1` (`cargo fmt`; `runner.rs` is token-identical). Both runners still use `bash -o pipefail -c` (`runner.rs:65`, `:102`; test `local_runner_does_not_let_a_tail_pipe_mask_a_failure` at `:221`). The no-patch ACCEPT is still `Veto::unproven` → `INCONCLUSIVE` (`gate.rs:70`, `:244`; test at `:543`, previously `:62` and `:490`). `annexe_subpath` is untouched and moves from `engine.rs:1843` to `:2151` because of the inserted code. Its test is at `:2386`. `9400bf6c1` tightens the ledger-cell rule: `sanitise_finding(report, verdict, night_date)` (`verdict.rs:347`) takes only the Step-19 row dated tonight, with backticks and blockquotes stripped, so a quoted earlier row is no longer taken. The contract checks are now one function, `finding_violations` (`:386`), which counts the 80-character limit in UTF-16 code units as `rowContract.ts` does. The preference order is still own row, then a `Finding:` line, then the hypothesis, and `sanitise_finding_full` (`:507`) still carries the whole hypothesis. `17d366cb1` adds an append-time backstop that repairs any finding that breaks the contract, and `8dad83c83` keeps a hypothesis from passing as a finding behind a `VETOED:` prefix. Both refine the decision without contradicting it. `cargo test --offline --lib` reports 269 passed. The decision holds.

## Re-verification — 2026-10-13 at `044f1d689`

The decision holds. Every claim below was checked against the code, and the tripped hunks are unrelated to it.

Claims checked:

- annexe_subpath mirrors workspace depth with leaf fallback
- both runners use bash -o pipefail -c
- no-patch ACCEPT is Veto::unproven -> INCONCLUSIVE
- sanitise_finding / sanitise_finding_full order of preference
- the six named tests exist and pass

Evidence:

- 218dc12c3:services/dream-engine/src/engine.rs:2305 pub fn annexe_subpath(...) with leaf fallback; engine.rs diff has no hunk touching annexe_subpath or sanitise_finding
- runner.rs:65 and :102 'bash -o pipefail -c'; runner.rs has no diff since cca7ea3b1
- gate.rs:70 fn unproven, :244 CandidateState::NoPatch => Veto::unproven; gate.rs no diff
- verdict.rs:347 sanitise_finding, :507 sanitise_finding_full; verdict.rs no diff
- git grep for all six test fn names at 218dc12c3 -> 1 hit each; full suite 283 passed 0 failed

Commands run: `git -C agentbox diff cca7ea3b1..218dc12c3 -- services/dream-engine/src/*.rs; CARGO_TARGET_DIR=<scratch> cargo test --locked --offline --lib (services/dream-engine) -> 283 passed, 0 failed`

Not checked, and notes: Only engine.rs moved and none of its hunks is on the annexe, receipt or ledger-cell path. The new CandidateState handling around apply-repair feeds gate.rs unchanged (NoPatch/Refused still unproven). Activation (supervised loop on rebuilt image, live annexe) remains unverifiable by reading, as the record already says.

Checked at `218dc12c3` by reading each claim against the code, not by the staleness diff alone. Stamped at `044f1d689`, which adds only the gate fixes in `config/custody/env-classes.json`, the `check-manifest-catalogue` baseline, `services/agentbox-vex`'s README and licence notice, a stale `agentbox.toml` comment, a stale `paths` example in the ontology-augment docs, and the grounding test's stub.

**Re-verified 2026-10-15 (ADR-2141, `58fce653822b`).** Read against the code as it stands after the engine's mechanism moved into `dream-core`/`dream-gate`: the depth law is `dispatch::annexe_subpath` (test moved with it), the `timeout` + `pipefail` wrapper is `runner::SshRunner`, and receipt classification and the gate are `dream-gate`'s `receipts` and `gate` (their tests moved with them; see the extraction ledger). `cargo test` in `services/dream-engine` passes.

Re-read at `50611f4c8a37`: the later edits to `engine.rs` and `candidate_flow.rs` (typed apply error, replay capture) leave the depth law, the `SshRunner` wrapper and the receipt classification as described.

Re-read at `33c8b3472a7a` (2026-10-16): the later `engine.rs` edits (per-night lock, finished-night skip, injectable forge, journal-damage BLOCKED-ENV, evaluator paths resolved against the baseline tree, `DREAM_ANNEXE_MIN_FREE_GIB` override) leave the depth law, the `SshRunner` wrapper and the receipt classification as described; the minimum free space is now read from the environment with the previous constant as the default.

## Re-verification — 2026-10-17

The `engine.rs` edits for ADR-2143 touch the source stage and the question queue only; annexe depth, receipt grading and ledger cell provenance are unchanged. Verified at 2305d675e4a532f8091079deb5efcd4fa474085e.

Re-verified 2026-10-19 at `52183d76fde866ab1f05aea524aeea33d8573c3f`: Annexe scripts now travel over SSH stdin under a fixed Bash command, avoiding fish quoting reinterpretation. A read-only probe against the connected node preserved quotes, backslashes and literal shell variables; dispatch and receipt boundaries remain unchanged. Existing status axes are retained.

## Re-verification — 2026-10-23

Read `git diff 52183d76f..96a9a925d -- services/dream-engine`: `Cargo.toml`/`Cargo.lock` move `dream-core` and `dream-gate` to `=0.3.0`, `candidate_flow.rs` and `engine.rs` carry the new `formatting` field into the candidate record and the PR-body note, and `judge.rs` adds `rustfmt` / `cargo fmt` to the tokens the adapter must not contain. `runner.rs` and `dispatch.rs` have no diff since the stamp, so the `bash -o pipefail -c` wrapper and the depth law are untouched. Receipt grading and the no-patch `unproven` veto live in `dream-gate`; 0.3.0 was not read from source here, but the pinned-crate behaviour this record names is exercised by `night_e2e` (11 passed) and `cargo test --locked --lib` (167 passed). The formatting step concerns a candidate's own files, so a no-patch ACCEPT has nothing to format; that reading is inferred from the adapter's use of the field and was not confirmed in `dream-core` source. The decision holds; `activation_status` is unchanged. Verified at 96a9a925dec7b19b8b75ecb891cce7a0a24d09e4.

## Re-verification — 2026-11-01 (`cc949bb79`)

Governed-path delta since `21769a881` is the RuVector Postgres credential custody change (ADR-2164 amendment 2), nothing else:

- `services/dream-engine/src/engine.rs`: one test literal: `pg_url: String::new()` becomes `pg: Default::default()` (RuVectorConfig now holds the address and a password-file path).

Nothing this record decides is changed; its status axes are unchanged. Re-run: `git diff 21769a881..cc949bb79 -- services/dream-engine/src/engine.rs`.

Re-verified 2026-11-10 at `062487bec` (PR #43, `dream-review-ledger`; ADR-2190). Governed-path delta since `c7c2f76b9`: `candidate_flow.rs` is a rustfmt re-wrap of one `apply_repair_prompt` call (`:217-222`, same arguments). In `engine.rs`, the review backfill and the archive step are added (ADR-2190), and the FR6.6 comment on the human columns is rewritten. `annexe_subpath`, the runners' `pipefail`, unproven-ACCEPT grading and `sanitise_finding` are untouched. The decision and status axes are unchanged. Re-run: `git diff c7c2f76b9..062487bec -- services/dream-engine/src/engine.rs services/dream-engine/src/candidate_flow.rs`; `cargo test --offline` passes 236 + 11 + 2 at `062487bec`.

Re-verified 2026-11-10 at `69d4a8488` (PR #43 review fixes; ADR-2190). Governed-path delta since `062487bec`: `services/dream-engine/src/engine.rs` changes only `backfill_reviews` (`:510`): it now runs `review::backfill_all` on a blocking thread with the configured fallback identity, each fill under its ledger's lock. Annexe dispatch, the depth law and the evaluator receipts are untouched. The decision and status axes are unchanged. Re-run: `git diff 062487bec..69d4a8488 -- services/dream-engine/src/engine.rs`.

Re-verified 2026-11-23 at `e31fe2f85` (`deps/dream-core-0.5.0`, the dream-core 0.5.0 adoption). Governed-path delta since `69d4a8488`: `services/dream-engine/src/engine.rs` only: the draft-PR step (`engine.rs:1868-1907`) sets `DraftPr::head_sha` to the branch tip read by `branch_tip` (`:2232`, `git rev-parse --verify refs/heads/<branch>^{commit}`), and a tip that cannot be read publishes nothing and takes the existing lost-PR alert. `annexe_subpath`, the runners' `pipefail`, unproven-ACCEPT grading and `sanitise_finding` are untouched, as are `runner.rs`, `dispatch.rs` and `candidate_flow.rs`. The decision and status axes are unchanged. Re-run: `git diff 69d4a8488..e31fe2f85 -- services/dream-engine/src/engine.rs`; `cargo test --locked` in `services/dream-engine` passes 256 + 11 + 3 at `e31fe2f85`.
