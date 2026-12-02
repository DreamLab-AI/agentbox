---
id: ADR-2155
title: Activate typed-decision consumers with a separate private route
date: 2026-10-29
decision_status: accepted
implementation_status: complete
activation_status: live
supersedes: []
superseded_by: []
verified_commit: 469e55367db33e218051985e9d1c8f7b82d19889
verified_paths: [services/agentbox-manifest/src/system_one.rs, config/hooks/lib/jev-option.cjs, tests/system-one/consumer-activation.test.mjs]
owner: operator
review_trigger: a passing acceptance run per docs/reference/system-one-activation.md on the booted image, memory recall included once its six frozen fixture IDs resolve (activation → live); changes to consumer locality or acceptance thresholds
repo: agentbox
evidence_class: source+test+runtime+deployment
acceptance_boundary: Activation witnessed read-only on 2026-12-02 in the running image sha256 6aae0777 (contents = main 0fd2b5c6c), observations in the Activation witness section and docs/estate-closeout/2026-12-02/activation.md. Not claimed - Per-consumer accuracy was not re-measured. Source is not re-verified past verified_commit.
---

# ADR-2155 — Activate typed-decision consumers with a separate private route

## Activation witness — 2026-12-02

Observed read-only in the running image `sha256:6aae0777…` (contents = main `0fd2b5c6c`), container started 2026-12-01T10:07:09Z: The `[system_one.consumers]` projection is in the environment (the `AGENTBOX_JEV_*_LOCAL_ONLY=1` set), and the proxy serves the local backend. Not claimed: Per-consumer accuracy was not re-measured. `verified_commit` is unchanged; this is runtime evidence, not a source re-verification. Probe and verbatim output: [`docs/estate-closeout/2026-12-02/activation.md`](../estate-closeout/2026-12-02/activation.md).

## Context

The owner requested activation of all implemented Jev/System One integrations on
2026-10-29, with testing before rebuilding. Merged feature code was mostly off;
Stage B exports could not reach already-started supervisor siblings. Several
baked upstream sources predated their optional Jev code.

## Decision

`[system_one.consumers]` owns explicit per-consumer switches. The Rust projector
exports them before supervisord starts and again into the interactive runtime
environment. Existing public consumers retain the selected SubQ vendor. Private
consumers use `system_one.local_backend`, which must name a declared, keyless LAN
backend. Failure of that route never sends their content to the cloud. Explicit
local-only flags cover consultants, trajectories, ontology, governance and dream
triage. Claim-specific checkpoints and dream screening are enabled.

JS/Rust consumer switches control behaviour within existing services; disabling
a consumer does not remove its host process. Optional CLI/server Cargo features
require both the vendor-slot parent gate and their own consumer switch.

The owner decision accepts the bounded routing/checkpoint extensions and local
processing recorded in the egress register. It does not remove email fences,
authorisation, deterministic gates, or human approval. Unfitted thresholds that
would authorise automatic changes remain unset; spawn selection stays shadow.

Vault, Ontomark and Solid bake their optional Jev features from content-addressed
source pins that actually contain the implementation. The local façade returns
Choice, Score and Noul type discriminators for strict consumers.

## Verification and activation

See `docs/reference/system-one-activation.md`. Source configuration is staged;
no service was restarted or image activated by this work. The local sidecar also
requires rebuilding for its response compatibility fix. Transport acceptance is
not evidence of accuracy uplift. Memory recall currently cannot score because
six frozen fixture IDs no longer resolve; this must not be represented as a pass.


Security follow-up re-verified 2026-10-29 at `7d8c3b2dfe165f4ab3f8a5e4f62b8294ea7b155d`: the changed hunks drop privilege before workspace credential writes, replace credentials atomically, reject typed-decision redirects and retain the timeout through response parsing. The stalled-body, planted-symlink and HTTP307 regressions pass. These strengthen the existing boundaries; status axes and activation limits are unchanged. The original Deepsec report remains BLOCK with a separate remediation receipt, not a claimed clean rescan.

Re-verified 2026-10-30 at `29a4b4939`: AMENDED 2026-10-30 (operator): the local-only flags this record lists no longer default to 1. `[system_one].local_only` (empty by default) now drives AGENTBOX_JEV_<X>_LOCAL_ONLY for twelve consumers (the five listed here plus failure taxonomy, manifest plan, voice intent, approval review, memory rerank, headroom evidence, which were literal localOnly:true), so every consumer takes the selected backend through the proxy. The private route itself is unchanged and is used exactly for the names listed; a listed consumer with no usable local backend is off, never cloud. Data-level fences (email taint, private ontology seeds) unchanged.

Re-verified 2026-10-30 at d0e9ca786: system_one.rs gains the skill_list_at_least export (verify-gated, warned when out of range). The consumer activation set and its staged status are unchanged.

Re-verified 2026-10-31 at `97f298db5`: the only delta on this record's governed paths since the previous verification is the sprint-W7 additive work (ADR-2139 Decision 5 `state_budget_tokens`; ADR-2090 `bypass_projects`): new optional keys that default to today's behaviour, in services/agentbox-manifest/src/system_one.rs. `system_one.rs` gains the optional per-backend `state_budget_tokens` (ADR-2139 Decision 5), emitted in shell and plugin-config only when the active backend declares one; the consumer opt-ins and activation behaviour are unchanged. Re-verified by `git diff d0e9ca786..97f298db5 -- <governed paths>`; status axes unchanged.

## Messaging rollout source review — 2026-11-18

Reviewed at `ceab43d415f6efd28c0bbf39def9179e07f7fb2c`. Existing size caps now
mark cuts; long DMs use bounded numbered parts; peek retains the newest tail;
large session sends use a private named tmux buffer, with UTF-8 forced for
machine-readable replies under a C locale. Ownership and transport authority
are unchanged. Egress-register edits only refresh line citations, not consent
or destinations. Consumer-test locality follows the explicitly selected vendor.
Focused message tests and the sessions, System One and plugin regressions were
run; deployment acceptance remains separate. No status axis is promoted.

## Comment-drift check — 2026-11-23 at `469e55367`

Governed delta: `services/agentbox-manifest/src/system_one.rs` changed only in the comment above `AGENTBOX_LOCAL` (`:535-537`): `[system_one].local_only` is empty when the key is absent, and the shipped manifest lists every consumer with a private route. It is line-count neutral and no executable line changes. No decision, status axis or claim of this record is affected. Run: `git diff 59b1aca1c..469e55367 -- <governed paths>` read in full; the agentbox-manifest crate passes `cargo test` and `cargo clippy --all-targets -- -D warnings`, and `scripts/agentbox-config-validate.sh agentbox.toml` reports the manifest valid.
