---
id: ADR-2026
title: Session-mirror cloud egress boundary
date: 2026-08-31
decision_status: proposed
implementation_status: partial
activation_status: inactive
supersedes: []
superseded_by: []
verified_commit: 9588fda5997abaf3224c73428852fa9c5860b363
verified_paths: [config/egress-policy.json, config/hooks/lib/egress-policy.cjs, config/hooks/nostr-live-mirror.cjs, tests/sovereign/egress-boundary.test.js]
owner: jjohare
review_trigger: any change to config/hooks/nostr-live-mirror.cjs or the mobile_bridge digest, or the recipient/relay configuration
repo: agentbox
domain: SECURITY-profiles
---

# ADR-2026 — Session-mirror cloud egress boundary

## Scoped forum-v2 relay verification — 2026-12-01

Reviewed the governed delta through `9588fda5997abaf3224c73428852fa9c5860b363`: `config/hooks/nostr-live-mirror.cjs`. The change repoints every forum consumer from the retired v1 workers to the v2 workers (`forum_relay_url`, `forum_auth_api`, the governance and poker relay values, code defaults, identity-port relay allow-lists), adds the `check-no-v1-forum-endpoints` invariant and corrects the JunkieJarvis start-up log's brain label. The live mirror's default destination moves from the v1 to the v2 forum relay: the same operator relay class, so the egress boundary this record draws is unchanged. Nothing this record governs (ADR-2026 — Session-mirror cloud egress boundary) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped source re-verification — 2026-11-03

Mirror crypto selects mirror_key/mirror_wrap under isolation; compatibility
signing, redaction, allowlist and off-switch remain. Live delivery and retention
remain unverified.

Evidence: [rebuild verification receipt](../estate-closeout/adr-reverification-2026-11-03.md).
This verifies the scoped source amendment, not new whole-record runtime
acceptance. Decision, implementation and activation statuses are unchanged.

## Re-verification — 2026-10-03 at a10f336fc (prompt egress register, N-7)

`a10f336fc` touched the governed `config/egress-policy.json` without touching this decision. It adds a top-level `register` key (31 routes, rendered into `docs/SECURITY-profiles.md` by `scripts/ci/render-egress-register.js`), and changes no byte of `paths`, `switches`, `invariants` or `outcomes` beyond the comma that separates the new key. The register cites this record as `proposed` for the `live-mirror` and `session-digest` rows, beside their accepted predecessors (ADR-029 D3, ADR-030 D3). Test: `jest --roots=tests/sovereign --testPathPatterns egress-boundary` → 25 passed, including the assertion that `paths` holds exactly `live-mirror` and `session-digest`. Status axes unchanged.

## Re-verification — 2026-09-29 (instruction-home migration)

Stop-only mirroring narrows the default event set; explicit event overrides still pass through the existing off-switch, recipient and redaction checks. The isolated egress and mirror-provenance suites pass alongside the adapter contracts (613 tests, 31 suites). No real transcript or relay send was exercised; existing activation/status limitations remain. Verification anchor: `526b97dc6`. Status axes are unchanged by this source check.

## Context
The live hook mirrors selected lifecycle, prompt and last-assistant text through
NIP-59. A separate Rust SessionEnd path sends flattened transcript text to a
summarisation provider and publishes a signed kind-30840 digest. Source review
and isolated dry-run probes now establish their distinct content and gating
boundaries; deployed configuration, remote retention and delivery remain unverified.

## Decision
The session mirror MUST have a governed boundary that decides, and is enforced by
code checked against this record:
- (a) **Content scope** — exactly what leaves the box, and whether transcript
  bodies are redacted before NIP-59 wrapping (default posture: redact, not raw).
- (b) **Authority model** — the encryption/authority model and which key signs the
  gift-wrapped events and the kind-30840 digests.
- (c) **Off-switch fail-mode** — `AGENTBOX_LIVE_MIRROR=0` and any missing-recipient
  path fail **closed** (no send), not fail-open. Absence of configuration means no
  egress, never unbounded egress.
- (d) **Recipient allowlist** — egress is permitted only to an enumerated set of
  recipient pubkeys, mirroring the ingress allowlist posture of ADR-2012.
The hook has now been inspected, but this record remains proposed and its complete
egress policy remains unverified. The source review does not establish a sovereignty
guarantee.

## Consequences
Brings the mirror under the compliance surface and pairs it with ADR-2012 so both
directions of the relay boundary are governed. Forces an explicit redaction
decision on transcript bodies rather than a silent full-content default. Cost:
fail-closed off-switch semantics and a recipient allowlist may drop mirror events
that today are delivered by default; the hook must gain enforcement code and a
verified_paths anchor before this ADR can move to accepted/complete.

## Verification

2026-09-04 source inspection and isolated probes establish working off/no-identity gates in the live hook, derived-child default and legacy recipient paths, and raw sentinel preservation before wrapping. The digest source sends flattened transcript input to its provider before publication. Neither path establishes the proposed shared redaction/recipient policy. Status changes from none to partial for the existing gates and transport components; decision remains proposed and activation inactive for the complete policy.

**2026-09-05 re-verified at 08e817f39.** Governed paths changed by `11804ba4b` ("single egress redaction contract"), which landed the acceptance work recorded below. The decision still holds, and the four clauses it demanded now have code behind them: (a) **content scope** — `config/egress-policy.json` enumerates content, recipients, providers, encryption, transport and log retention per path, with `switches`, `invariants` and an `outcomes` vocabulary as top-level keys; (b) **authority model** — the same document names the signing key per path, implemented twice and held together by the paired fixture `tests/fixtures/egress-redaction.v1.json`, which `services/nostr-pod-bridge/src/egress_policy.rs:444-448` loads by `include_str!` so a Node/Rust divergence fails `cargo test` rather than a review; (c) **off-switch fail-mode** — `config/hooks/lib/egress-policy.cjs:143` refuses on the global disable, `:145-147` on the per-path switch (`AGENTBOX_LIVE_MIRROR` / `AGENTBOX_SESSION_DIGEST`), `:152` refuses outright when redaction is disabled, and `:155` when there is no sender identity, each returning `OUTCOME.SKIPPED` (`:29-30`) rather than proceeding; (d) **recipient allowlist** — `:42` resolves the configured allowlist and `:65` denies with `recipient-not-allowlisted`. The live hook now redacts before wrapping at `config/hooks/nostr-live-mirror.cjs:409-411`, where a `null` from `redactForEgress` is a fail-closed skip, closing the reviewed hole where a `password=` sentinel survived into the composed rumor. **The record's own status fields are deliberately left as they are**: `decision_status` stays `proposed` and `activation_status` `inactive` because this pass verified source and fixtures only — no deployed configuration, remote retention or actual delivery was exercised, which is exactly what the record says is missing. `implementation_status` stays `partial`. Commands: `git diff --stat 89301ec7..HEAD -- config/hooks/nostr-live-mirror.cjs services/nostr-pod-bridge/src/`, `grep -n 'OUTCOME\|allowlist\|redaction-disabled' config/hooks/lib/egress-policy.cjs`, `node -e` dump of `config/egress-policy.json` keys.

## Closeout extension — 2026-09-04

CP-04/07/08. Owner remains jjohare with runtime and privacy maintainers. Dependencies: ADR-2027 custody/rotation and effective relay/read policy. The live hook switch is not proof that the separately configured Rust digest path is off. Encryption, summary generation, redaction and delivery are different properties.

**Acceptance condition:** enumerate content, recipients, providers, encryption and log retention per path; enforce redaction before egress; test explicit off, absent identity, child derivation, malformed recipient, configured override and transport failure. Verify both paths with network-denial fixtures and distinguish skipped, attempted and accepted outcomes. Reopen on hook, summariser, key, recipient or transport changes. See the [review](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/runtime-egress-and-profiles.md) and [source/probe receipt](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/evidence/runtime-egress-probes.json). No real transcript or external send was used.

## Provenance consumer closeout extension — 2026-09-05

CP-04/05/08: [pocket-provenance review](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/pocket-provenance.md) verifies naming/composition but reproduces newest-match selection and eviction in the 1,000-event in-memory resolver. Require durable exact decision references, authorised resource lookup and actual phone reconstruction after restart. Nine existing tests and five synthetic route assertions do not establish live delivery or a persisted session-to-decision binding. Preserve the earlier privacy and egress obligations.

## Acceptance progress — 2026-09-05

**Implemented — one policy, two runtimes.** `config/egress-policy.json`
enumerates, per path, the content, recipients, providers, encryption, transport
and log retention, plus the switch table and the outcome vocabulary. It is
implemented twice — `config/hooks/lib/egress-policy.cjs` for the live mirror and
`services/nostr-pod-bridge/src/egress_policy.rs` for the digest — and the two are
held together by a **paired fixture**
(`tests/fixtures/egress-redaction.v1.json`) that both must satisfy exactly. The
Rust test reads that file, so a divergence fails `cargo test` rather than being
noticed later by a reviewer; a shared comment is not a shared contract.

**Implemented — redaction before egress.** The review found no redaction stage at
all between body selection and wrapping, and reproduced a `password=` sentinel
surviving into the composed rumor on both the child-key and explicit-recipient
configurations. The live hook now redacts **before composition and before the
NIP-59 wrap**; the digest path redacts **before the provider request is built**,
because curating the provider's output does not undo its receipt of the input.
Encryption is not redaction, and the code now reflects that ordering. Redaction
failure is a **skip**: `AGENTBOX_EGRESS_REDACTION=0` disables the path rather
than sending raw text, so there is no configuration that egresses unredacted
content.

**Implemented — one off switch, real recipients, honest outcomes.**
`AGENTBOX_EGRESS=0` disables **every** path — the review's point was that setting
the live-hook switch proved nothing about the separately configured Rust path.
Recipients are validated for grammar *and* against an optional enumerated
allowlist. `publishWrap()` previously resolved with nothing on relay-OK,
rejection, socket error, close and timeout alike, which is the mechanical reason
exit zero could not distinguish delivery from failure; it now returns which
outcome occurred, and both paths emit `skipped` / `attempted` / `accepted` /
`failed`. The dry run prints the **redacted** body, so diagnostics never retain
more than the wire.

**Implemented — provenance durability (09-05 extension).**
`management-api/utils/agent-event-archive.js` is a bounded, rotating, fail-open
JSONL archive the publisher appends to *before* eviction can occur, and the
resolver falls back to it. Three consequences: an evicted reference still
resolves; the resolver returns the **full ordered history** for a reference
rather than an arbitrary latest event, reporting `source` and `history_complete`;
and a bare numeric event id is labelled **process-local** and deliberately not
resolved against the archive, because ids restart at 1 in a new process and
matching them across incarnations would return unrelated records and call it a
history. A 404 now names *what was searched*, so "expired", "never existed" and
"could not look" are three different answers. The lookup also matches the CTC
chain id, which previously resolved to nothing.

**Tests and results.** `tests/sovereign/egress-boundary.test.js` — 20 pass;
`tests/sovereign/provenance-durability.test.js` — 9 pass; the Rust
`egress_policy` module — 9 pass; the whole `nostr-pod-bridge` crate — 126 pass, 0
fail. The **network-denial** fixtures point the relay at `ws://127.0.0.1:1`, so
nothing can leave the machine: a denied relay yields ATTEMPTED then FAILED and
never ACCEPTED, a disabled path never reaches ATTEMPTED, and exit zero holds in
all three cases and proves nothing. The off-switch matrix covers explicit global
and per-path off, absent identity, child derivation, child derivation disabled
with an explicit recipient, a malformed recipient, a non-allowlisted recipient
and the redaction-disabled refusal. The provenance suite asserts eviction as a
**precondition** (1,005 unrelated events) before showing the reference still
resolves.

**Receipts.**
`docs/estate-closeout/2026-09-05/adr-2026-egress-provenance.json`.

**Governed paths changed.** `config/egress-policy.json` (new),
`config/hooks/lib/egress-policy.cjs` (new),
`services/nostr-pod-bridge/src/egress_policy.rs` (new),
`services/nostr-pod-bridge/src/session_summary.rs`,
`services/nostr-pod-bridge/src/lib.rs`, `config/hooks/nostr-live-mirror.cjs`,
`management-api/utils/agent-event-archive.js` (new),
`management-api/utils/agent-event-publisher.js`,
`management-api/routes/agent-events.js`,
`tests/fixtures/egress-redaction.v1.json` (new), plus the two new test suites and
an isolation fix to `tests/sovereign/agent-events-id-resolution.test.js` (its
count assertions encoded the newest-match behaviour this ADR replaces).

**Remaining.** No real transcript, provider call or relay send was exercised: the
digest path is source-verified and unit-tested, not run. The resolver still has
no caller or resource authorisation of its own, so an authorised mobile journey
from decryption through lookup to the original evidence and applied outcome is
not demonstrated. The archive is a provenance record, not a database — retention
is bounded by rotation. Relay/read policy for the signed kind-30840 digest
remains a separate boundary. `decision_status` stays `proposed` pending
maintainer adoption of the policy document.


## Recipient enumeration implementation — 2026-09-07 (G-4)

`recipientAllowed` now refuses absent, empty or malformed allowlists, as well as
unlisted recipients. `nostr-live-mirror.cjs` derives the actual child or explicit
recipient and checks it before reading/composing turn text, including dry-run.
The policy JSON now declares mandatory enumeration for live mirror; the separate
public signed digest's visibility remains the relay/read policy, not a falsely
claimed gift-wrap recipient list. Twenty-five isolated egress tests pass,
including unset/invalid lists, permitted/denied keys and no diagnostic body output
before admission. This closes the source enumeration gap.

Activation is staged: configure an explicit reviewed AGENTBOX_MIRROR_RECIPIENTS
set containing the actual recipient public keys before enabling the new hook.
No recipient set was inferred from private runtime state and no message sent.
The source change does not certify external retention or per-process key custody.

The source verification anchor for this execution is `a0ee1fe5740baa38e14c4ff3fe512dd557bcbb6e`; it does not identify the loaded container.

## Re-verification — 2026-09-26 at 6ea592ee0 (ADR-2111/2116 landing)

**Governed change:** `config/hooks/nostr-live-mirror.cjs` only (`b25903ec8`). `main()` now evaluates `egress.egressDecision('live-mirror', {})` and `egress.recipientAllowlist()` *first* and returns 0 on a refusal or a missing/malformed allowlist, before deriving the child key, loading nostr-tools or reading stdin (the hook fires four times a turn and spent ~170 ms reaching the same skip). This strengthens clause (c): absence of configuration now does less work and still sends nothing, logged with the same `recipient-allowlist-missing-or-invalid` outcome. The full per-recipient check after key derivation (G-4) is still in place for a configured allowlist; `egress-policy.cjs` and `egress-policy.json` did not move. Test: `jest --roots=tests/sovereign --testPathPattern egress-boundary` → 25 passed (the G-4 count). Status fields unchanged. Claim STILL TRUE.

## Disposition — 2026-10-02

- **Suitability:** fits
- **Priority:** P2 — next cycle (owner decision 2026-10-02, Q4; was P1, Track C item 10, fresh-host bring-up; row G-4)
- **Why:** All four clauses have code and tests behind them (`config/hooks/lib/egress-policy.cjs`, `egress_policy.rs`, 25 egress-boundary tests; G-4 recipient enumeration 2026-09-07; `b25903ec8` checks the allowlist before any work). The mirror hook is registered on every turn in `~/.claude/settings.json`, and in this container no `AGENTBOX_MIRROR_RECIPIENTS` is set, so it skips. A deployment on Trust-owned hardware (§2 Track C, §9) has to show that nothing leaves the box by default. That is this record's clause (c), and it is the one thing the record has not demonstrated on a running instance.
- **Next:** During the Track C fresh-host run, capture a receipt showing every egress path reports `skipped` with no allowlist configured. With that and the owner's reviewed recipient set (G-4), it is ready to accept. **Moved to P2 — owner decision 2026-10-02, Q4:** the Trust runbook will not include an egress-nothing-by-default receipt or name who holds each secret, so the Track C fresh-host run will not produce clause (c)'s receipt this cycle. The receipt step above stands for next cycle.

## Re-verification — 2026-10-03 (`275e12356319a9630846656580d497d53de3d38c`)

Tripped by custody X-1 step 1, W2 (`custody/w2-env-scrub`: `0965a9c8c`, `042115499`, `275e12356`; bypass 3, ROLE secrets out of PID 1's environment). `config/hooks/nostr-live-mirror.cjs` takes the operator key from `config/hooks/lib/operator-key.cjs`. Flag off that is the pre-W2 `envFirst` read, unchanged, so the phone's mirror child key cannot move. Under the flag only `<NAME>_FILE` counts. **Consequence under the flag with W1:** the files are `ab-identity` 0400, so the devuser hook gets no key and seals under a throwaway key with no child key (fail-open, as designed) until the identity port's `mirror_wrap` (W3a/W3b) exists. The egress gates (`AGENTBOX_LIVE_MIRROR`, `AGENTBOX_EGRESS`, `config/egress-policy.json`) are untouched. The decision holds.
Re-verified by `git diff 526b97dc6..275e12356 -- <verified_paths>`. No re-implementation was needed. The image is unverified until the owner's rebuild.

## Re-verification — 2026-10-03 (`3b54129631067277f6363309b01cce485faa027a`, custody integration head)

Tripped by the custody integration (`custody/integration`: W0, W1, W5, W3, W7a, W8, W2, W9 and
the integration resolutions, ADR-2122). Since `275e12356` the governed paths changed as follows. `config/egress-policy.json` gains the `.register` catalogue of egress routes (`a10f336fc`, N-7); `paths`, the redaction contract, is unchanged.
The session mirror's egress boundary and its redaction paths are unchanged. The register only catalogues routes. The decision holds. Re-verified by `git log 275e12356..3b5412963 -- <verified_paths>`
and the integration gates. Nix was not evaluated in this container; the image is unverified
until the owner's rebuild.

Re-verified 2026-10-20 at `653b8b6387470eaa3be6c20e6dbd2208e538a985`: reviewed the merged activity-sink registration in the root entrypoint and profile projector, its default-off manifest gate, schema and boot-class catalogue entry. The hook remains inactive; no sink URL, token or new prompt egress is configured. The independent managed floor remains on. Claude Code 2.1.304 and Codex 0.163.0 change pinned CLI resources, not the Jev/factrail hook protocol; their existing replay mechanisms are unchanged. Activity-sink and hook-registration tests pass (50), the Rust projector suite passes (196), manifest validation and all 95 catalogue gates pass, and the generated egress register is in sync. No changed ingress binding, mount, role isolation, retrieval geometry or adapter dispatch. Build and activation checks remain pending. Existing status axes are retained.


Re-verified 2026-10-29 at `00039efb1e4a70402df86ad19cf76894fe3b9a8f` for ADR-2155. Reviewed the typed-decision activation diff against this record: the changed manifest, bootstrap, catalogue or source-pin hunks do not alter its governing boundary. Existing status axes and runtime evidence limits are retained. No image or service activation is claimed.

Re-verified 2026-10-31 at `97f298db5`: the only delta on this record's governed paths since the previous verification is the sprint-W7 additive work (ADR-2139 Decision 5 `state_budget_tokens`; ADR-2090 `bypass_projects`): new optional keys that default to today's behaviour, in config/egress-policy.json. None of it touches this record's decision. Re-verified by `git diff ef768e785..97f298db5 -- <governed paths>`; status axes unchanged.

Re-verified 2026-10-31 at `2f15c531b02b8f8393d68d29ce3491712bdd862c` (W7 and W8 integration, `adr-sprint/w78`). Governed-path delta since `97f298db5`: `config/egress-policy.json`: the `skill-router` row's `notes` only, now saying the bypass stops the skill router and not factrail or jev-checkpoints (ADR-2090). Read from the diff and checked against the merged tree's gates (cargo, jest, validator); nothing it changes is a key, table or code path this record decides, so the decision and status axes are unchanged. Re-run: `git diff 97f298db5..2f15c531b -- config/egress-policy.json`.

Re-verified 2026-11-11 at `237178730` (ADR-2192, ADR-2193, ADR-2194 at `04638a618`; ADR-2195 at this commit). Governed-path delta since `c7c2f76b9`: `config/egress-policy.json` re-anchors three `skill-route.cjs` line citations that the router edit moved; no route, host, class or policy field changes. The changes add a routing scope setting, a launcher for PID 1, one Rust skill tool and a gated-off CAD feature. They add no published port, mount, volume, secret, identity, model route, vault path, registry entry or Nostr kind, and alter no existing gate, so what this record decides is not touched. Run on this commit in the container: the configuration jest suites (294 passed), `skill-lint`, `skill-count-check`, the manifest validator, the egress register check, the secret inventory, the crate licensing check, the role-isolation and runtime-contract shell tests, `python-runtime-path` and `cad-launcher`. The flake was NOT evaluated (no Nix in the container) and no image has been built from it. The decision and status axes are unchanged. Re-run: `git diff c7c2f76b9..237178730 -- <verified_paths>`.

## Messaging rollout source review — 2026-11-18

Reviewed at `ceab43d415f6efd28c0bbf39def9179e07f7fb2c`. Existing size caps now
mark cuts; long DMs use bounded numbered parts; peek retains the newest tail;
large session sends use a private named tmux buffer, with UTF-8 forced for
machine-readable replies under a C locale. Ownership and transport authority
are unchanged. Egress-register edits only refresh line citations, not consent
or destinations. Consumer-test locality follows the explicitly selected vendor.
Focused message tests and the sessions, System One and plugin regressions were
run; deployment acceptance remains separate. No status axis is promoted.
