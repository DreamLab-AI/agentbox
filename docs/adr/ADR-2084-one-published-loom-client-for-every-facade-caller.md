---
id: ADR-2084
title: One published loom-client for every façade caller
date: 2026-09-13
decision_status: accepted
implementation_status: complete
activation_status: live
supersedes: []
superseded_by: []
verified_commit: 9516b9cb30ead73da53f83f4848dd89c1e0d04e3
verified_paths: [services/dream-engine/src/llm.rs, services/podcast-ingest/src/ingest/loom.rs, services/podcast-ingest/src/promote/loom.rs, services/explainer-tools/src/bin/loom_draft.rs, services/agentbox-mcp/src/web_summary/llm.rs, lib/explainer-tools.nix]
owner: jjohare
review_trigger: the Loom façade changes its request or telemetry contract, or a fifth caller appears
repo: agentbox
---

# ADR-2084 — One published loom-client for every façade caller

## Scoped re-verification — 2026-11-22

The governed delta through `8482214befe8ee2f40cd35e422ac43c78e392a7c` changes
only podcast promotion prompt/splice handling: frontmatter is withheld and
the judged full page is retained. `call_loom` still uses the same published
`LoomClient`, request types and options; no hand-rolled façade transport or
provider fallback was introduced. The 182 offline crate tests pass; no live
model call or transport-wide acceptance rehearsal is claimed. Existing status
axes and unrelated limitations remain unchanged.

## Context

Five callers of the Ontology Loom façade grew up independently: `dream-engine/src/llm.rs`,
both `podcast-ingest` Loom modules, `agentbox-mcp/src/web_summary/llm.rs`, and
`skills/explainer/scripts/loom-draft.mjs` in JavaScript. Each hand-rolled
`/v1/chat/completions` and each had learned a different subset of the same lessons. Only
dream-engine knew a façade can answer HTTP 200 with ontology prose and never call the model;
only loom-draft knew about truncation retries and the ADR-139 passthrough assertion; only
agentbox-mcp floored `max_tokens`, so the others could ask a reasoning model for 400 tokens
and read the resulting empty content as a success.

The façade's two per-request switches were also being conflated. `loom_options.verbatim` and
`loom_options.scaffold` are independent controls: three callers sent only the first, and
agentbox-mcp sent neither, leaving a page-summary request open to being answered from the
ontology without the page being read at all.

## Decision

Every caller of a Loom façade uses the `loom-client` crate, published to crates.io under
MIT OR Apache-2.0 from the `loom` repository. Hand-rolled `/v1/chat/completions` request
construction against a façade is prohibited.

The crate owns four things no caller reimplements: the `max_tokens` floor for reasoning
models, truncation retry on a doubled budget, the refusal of scaffold-only responses, and
the passthrough assertion. `LoomOptions` exposes `verbatim` and `scaffold` as separate
constructors — `declining_verbatim()` for a subject the ontology covers, `passthrough()`
for one it does not — so the choice is made explicitly rather than by copying a neighbour.

A façade that reports no `loom` telemetry is treated as passthrough by nature, so the crate
works unchanged against a bare OpenAI-compatible server.

## Consequences

The `loom` repository is relicensed from AGPL-3.0-only to MIT OR Apache-2.0, which is what
made publication possible. `deny.toml` now enforces the RocksDB Apache-2.0 election rather
than merely permitting either branch, so a future copyleft dependency fails CI.

`skills/explainer/scripts/loom-draft.mjs` is deleted; `explainer-loom-draft` in the new
`services/explainer-tools` crate replaces it, and the explainer skill no longer needs `node`
on that path. Four callers gained behaviour they did not have: the token floor in the dream
and podcast paths, truncation retries everywhere but the explainer, the scaffold-only
refusal in the podcast and web-summary paths, and a verbatim opt-out in web summary.

One behaviour is deliberately dropped. `agentbox-mcp` used to fall back to `content` or
`response` at the body root and, failing those, return an empty string as a success. An
empty summary reported as a success is worse than an error, so an unusable body is now
`Error::Empty`.

The cost is a crates.io release cadence for a protocol that changes with the façade. The
`review_trigger` above exists for that: a contract change means a new `loom-client` version
before consumers can follow.

## Verification

`cargo deny check licenses` passes against the narrowed policy at `loom` commit `96c4dc2`.
`loom-client` 0.1.0 is published and carries 51 tests (24 unit, 8 doctest, 19 wire-level
against a mock façade), clippy pedantic clean, `cargo doc -D warnings` clean.

In agentbox: `cargo test` gives 155 passing in `dream-engine`, 77 in `agentbox-mcp`, 117 in `podcast-ingest`
(previously 113 passing with 1 failing — `ingest::loom::tests::strips_trailing_v1` asserted
the opposite of its own name and was red on main), and 18 in `explainer-tools` including six
end-to-end tests that run the built binary against a mock façade. `skills/lint-skills.sh`
reports the estate clean at 129 skills, 0 warnings.

## Re-verification — 2026-09-21 (`b680a7aeef604276af73e00e1eb5156f379530ae`)

Tripped by `services/agentbox-mcp/src/web_summary/llm.rs` via `e2fdb363f` — **the fifth caller named in this record's own `review_trigger`**, which ported web-summary onto `loom-client` rather than away from it. Re-established at `HEAD`: `grep -rln loom_client services/*/src/` returns `agentbox-mcp/src/web_summary/llm.rs`, `podcast-ingest/src/{ingest,promote}/loom.rs`, `dream-engine/src/{llm,config}.rs` and `explainer-tools/src/bin/loom_draft.rs` — every façade caller in the repository, with no hand-rolled `reqwest` chat/completions path left; `lib/explainer-tools.nix:12,19,47` still documents the shared crate as the sole protocol owner. The claim is not merely still true but strictly stronger than at the previous anchor. Claim STILL TRUE.

## Re-verification — 2026-10-07 at cca7ea3b151be3ea44907581d40271c714b07dd0

One commit since `b680a7aee` touches the governed paths. `e4e4f5fb6` adds `zai_timeout()` to `services/dream-engine/src/llm.rs` and makes `call_zai` use it, so the timeout scales with the token budget (`max_tokens/50 + 120` s, never below 600 s). It also adds a unit test. `call_zai` is the direct Z.AI provider path, not a Loom façade caller. `call_loom` (`llm.rs:205`) still goes through `loom_client::{ChatRequest, LoomClient, LoomOptions, Message}` (`:1`). At HEAD, `grep -rln loom_client services/*/src/` returns the same six files as at the previous anchor. `loom-client = "0.1"` is declared in `agentbox-mcp`, `dream-engine`, `podcast-ingest` and `explainer-tools`. The only `chat/completions` strings under `services/*/src` are a mock-server route in the `web_summary/llm.rs` tests and the non-façade Gemini client in `promote/gemini.rs`. `lib/explainer-tools.nix` is unchanged. The decision holds.

**Re-verified 2026-10-15 (ADR-2141, `58fce653822b`).** Read against the code as it stands after the engine's mechanism moved into `dream-core`/`dream-gate`: `llm.rs` still calls the façade through `loom-client` only (`call_loom` is unchanged); it additionally exposes `LlmAdapter`, the `dream_core::seams::Llm` implementation. `cargo test` in `services/dream-engine` passes.

Re-verified 2026-10-19 at `52183d76fde866ab1f05aea524aeea33d8573c3f`: Both podcast Loom call-site deltas are formatting-only; the published Loom client and endpoint/health contracts are unchanged. Existing status axes are retained.

## Scoped qwen4 model-id verification — 2026-12-04

Reviewed the governed delta through `9516b9cb30ead73da53f83f4848dd89c1e0d04e3`: `services/podcast-ingest/src/ingest/loom.rs` rewords one doc comment (the token budget was measured on Qwen3.8); no code changes. The Loom now serves Qwen4-35B-A3B and its façade answers any model name, so these are naming changes behind the model-swap door. Nothing this record governs (One published loom-client for every façade caller) changes meaning; the decision holds. Activation is not claimed by this source check.
