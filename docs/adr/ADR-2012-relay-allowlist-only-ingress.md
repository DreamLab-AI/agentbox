---
id: ADR-2012
title: Relay ingress is allowlist-only with no fallback and no auto-add
date: 2026-08-31
decision_status: accepted
implementation_status: partial
activation_status: live
supersedes: []
superseded_by: []
verified_commit: 2da5bddf8bcb370651986429769c8ee62cded775
verified_paths: [agentbox.toml, flake.nix]
owner: jjohare
review_trigger: ingress_policy changes from allowlist, or the ADR-040 D3 governance-publisher key-split lands
repo: agentbox
domain: INGRESS-identity
lineage: legacy ADR-040 (learning consumers / governance publisher key-split), sovereign-mesh relay posture (DDD-003)
---

# ADR-2012 — Relay ingress is allowlist-only, no fallback, no auto-add

## Scoped supervisor re-verification — 2026-12-03

The `flake.nix` diff from `ec4d3face` changes only the aggregate-sweep and
pattern-distill programs from `autorestart=true` to `autorestart=unexpected`,
so their ADR-2228 gate-off exit 0 stays exited. Commands, users, secrets,
listeners and package gates are unchanged. The supervisor-isolation contract
passes 25 checks and the focused maintenance/endpoint/backfill tests pass 32.
Only these two clean-exit policies were re-verified here; existing decision,
implementation and activation claims are retained, not promoted.

## Scoped manifest re-verification — 2026-12-03

Compared with `263a41bce`, the parsed manifest changes only
`memory_learning.aggregate_sweep` and `pattern_distillation` from true to false
for the owner-approved ADR-2228 maintenance pause. All other manifest values
are identical; this record's mechanism and existing acceptance/activation claims
are unchanged. Schema validation and the temporary maintenance/endpoint/backfill
guards pass. This is source-scope evidence, not a new runtime acceptance event.

## Scoped faucet-asset verification — 2026-12-01

Reviewed the governed delta through `1ec021d9a73993a51e12b4db891256e1487061a6`: `agentbox.toml`, `flake.nix`. `[sidechain.<name>]` gains `faucet_asset` and `faucet_units`, projected as `SIDESTR_FAUCET_ASSET` / `SIDESTR_FAUCET_UNITS` into that chain's faucet program, and `sidestr:dreamlab-txbt4` now grants BLAKES7 beside its sats. Nothing this record governs (elay ingress is allowlist-only, no fallback, no auto-add) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped forum-v2 relay verification — 2026-12-01

Reviewed the governed delta through `9588fda5997abaf3224c73428852fa9c5860b363`: `agentbox.toml`. The change repoints every forum consumer from the retired v1 workers to the v2 workers (`forum_relay_url`, `forum_auth_api`, the governance and poker relay values, code defaults, identity-port relay allow-lists), adds the `check-no-v1-forum-endpoints` invariant and corrects the JunkieJarvis start-up log's brain label. Nothing this record governs (ADR-2012 — Relay ingress is allowlist-only, no fallback, no auto-add) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped source and deployment checks — 2026-11-29

Reviewed the governed-path delta through `7b610b630f256ae673c3d950d04690781fdcdd2a`: `agentbox.toml`, `flake.nix`.
Shared composition changes are limited to gated glTF tooling, Home Assistant
manifest/schema/catalogue and custody registration, and four npm CLI pin/lock/hash
tuples. The Home Assistant lifecycle is separate from Agentbox; its rebuild now
keeps the live service and cached layers until a successful build. Existing
Agentbox supervisor, role, adapter, mount, ingress and retrieval policies are
unchanged. Setup/schema, custody, 45 agent-registry checks, 25 supervisor
contracts, OAuth/persistence/ingress tests and Ruflo no-mods/memory guards pass.
The changed shared-file sections do not alter this record's governed behaviour.
Existing decision/status axes and unrelated acceptance limits are retained;
this scoped review does not claim a fresh whole-system rehearsal or a completed
real-codebase video/music acceptance run.


## Scoped cache-hash verification — 2026-11-27

The complete governed delta since the previous stamp is eight `npmDepsHash`
assignments in `flake.nix`, recomputed from the already-committed security
lockfiles using the pinned nixpkgs prefetch tool. No source, feature gate,
supervisor command, mount, credential or policy changes in this delta.
Factrail projection (8), migration/delivery tests (33), and setup/advisor checks
(26) pass. This verifies source alignment; deployment acceptance is separate.

## Scoped pin verification — 2026-11-26

Compared the governed delta since `baad4cdc100777f84f09edce22698fb9573858b9`: `flake.nix`.
The flake changes only seven npm CLI version/lock/hash tuples; native agent
CLIs use official per-platform checksums. SystemScape pins the tested upstream
`7e5e842` source; its vendored Cargo.lock is unchanged byte-for-byte. The baseline
change only corrects and expands the pending SystemScape changelog entry.
No supervisor block, published port, mount, adapter, credential, feature gate
or memory-learning policy changes in this delta. Existing decision and status
axes are retained. CLI hash derivations, 301 Jest tests, 45 agent reconciliation
checks, no-mods/memory governance and the loopback gate pass; SystemScape has
189 passing tests and a passing terminal smoke. Image activation is not claimed.

## Scoped source verification — 2026-11-20

Reviewed the governed-path delta through `2ebc3859c77fce7996eb584d78a2b89c286d72c2` against the
[core-tool and browser source review](../estate-closeout/2026-11-20/core-tools-and-browser-source-review.md).
The change is limited to pinned tool packaging, the existing MetaHarness gate's
offline CLI, descriptive schema/catalogue text, bounded System-pane startup,
and honest classification of existing credentials. It changes no adapter,
listener, role authority, model policy or retrieval geometry. Existing decision,
implementation and activation axes and unrelated acceptance limits remain;
this is not a new whole-record runtime or role-isolation rehearsal.



## Scoped deployment review — 2026-11-16

Reviewed at `350772de92685339dfff117e66088d8adeb44bec`; governed changes since the prior stamp: `agentbox.toml`. The reviewed rollout is limited to the journal/review integration, its Codex cron PATH and the operator-approved zero-budget audit hold. The guard refuses even a zero estimate; no model is called by its tests. Review/transport tests (83), journal tests (43) and cron checks (21) pass. Existing decision/status axes and unrelated acceptance limits remain. In particular, the Codex audit stays off until turn/spend confinement is implemented; this is not its activation receipt.


## Scoped source check — 2026-11-14

Reviewed at `18315de55b9be6f8fdaed6e9f33b6ad26da1cf4f`. The reviewed manifest and flake diffs change memory accounting, provider and spatial-package configuration, dependency pins and the retired AoE volume. They leave ingress_policy=allowlist, agent_event_auth=nip98 and relayAllowedPubkeys sourced solely from relay.allowed_pubkeys. The empty whitelist still renders an explicit deny-all array. This source check does not complete the separate governance key split or claim a running-relay rehearsal.


## Scoped source check — 2026-11-09

Shared composition changes add gated StatCraft (rebuild-class catalogue),
update pinned VisionCraft/dependency packages, and replace the bounded .local
tmpfs with a named volume. Nested OpenCode/code-server volumes retain their
identities. Codex remote startup stays manual; the removed feature flag is
not written. This does not widen listeners, authority or retrieval geometry.
The local-home migration fixture, 26 persistence/delivery tests, 25 supervisor
checks, 13 boot checks, manifest validation and port/listener gates pass.
See [local storage migration](../developer/local-home-storage.md). Runtime
acceptance remains separate; existing status axes and open limitations remain.

## Scoped source check — 2026-11-05

The only new shared-flake delta since the previous verification pins OpenSSH
10.6p2 and its upstream SHA-256 together, without changing listeners, mounts,
role mappings or this record's own feature gate. Upstream's 2026-11-05 release
adds the Linux musl/PAM-disabled password-auth workaround. This is a custom
package override: image VEX must not claim a stock nixpkgs OpenSSH build.
Runtime acceptance and all existing status limitations remain separate.

## Scoped source re-verification — 2026-11-03

Shared-file changes add pinned VisionCraft and direct AQE registration, retire
the unused precedent-bridge default, and extend governance custody/config
scrubbing. This record's own mechanism is retained; existing partial/staged
limitations and historical receipts are not promoted to new runtime acceptance.

Evidence: [rebuild verification receipt](../estate-closeout/adr-reverification-2026-11-03.md).
This verifies the scoped source amendment, not new whole-record runtime
acceptance. Decision, implementation and activation statuses are unchanged.

## Scoped re-verification — 2026-10-31

Reviewed the governed-path delta since the previous verification: only the
operator user-cron gate, devuser supervisor block, rebuild-class catalogue entry
and its boolean schema registration changed. Existing capability, identity,
storage and network contracts are unchanged. Preflight, manifest validation,
25 role-isolation supervisor checks and the user-cron schema regression pass.
This does not promote any activation status or claim a live role-isolation rehearsal.

## Re-verification — 2026-10-29 at 3b498088e (ADR-2153 cutover)

Reviewed the governed-path diff from this record's previous verification to
`3b498088e5a35e78158a9eb8d6f0266996d31f82`. Shared manifest, schema, supervisor and bootstrap changes
are scoped to the owned session plane: AoE and its token consumers retire,
provider provisioning moves, and session status hooks are added. Other named
capability sections and their status axes retain their existing claims.
Validation: session-plane tests (44 unit, 15 integration), manifest projector
suite and Clippy for both crates, proxy selftest (zero failures/skips), hook
registration (12), role-supervisor isolation (25), boot projection (13), and
manifest catalogue/declared-state checks pass locally. This does not claim new
runtime acceptance of this record's unrelated capabilities.

## Re-verification — 2026-10-02 at caab741c6 (factrail landing, ADR-2121)

The factrail landing (ADR-2121, `b7fc2b0e5` + `caab741c6`) touched governed paths without touching this decision: `agentbox.toml` changes only inside `[features.jev_compaction]` (comments, `min_reduction_ratio` removed, five new keys); `flake.nix` gains only the factrail package, its `/opt/agentbox/bin/factrail` link and the shim copy, each under `lib.optionalString jevCompactionOn`. No hunk falls in code this record governs, so its claims and status axes stand unchanged.

## Re-verification — 2026-10-01 (runtime packaging changes)

The ontology-runtime removal, Codex package volume, Compose refresh, and
sidechain checkout pin do not change relay admission, allowed identities, or
kind policy. The NIP-98 ingress self-test passes with zero failures/skips.
Source anchor: `47e187934`.

## Re-verification — 2026-10-01 (dependency refresh)

Manifest changes affect Jev reduction and Loom model discovery, not relay admission or allowed keys/kinds. The upgraded Rust bridge now runs its complete 134-test suite in Nix, including relay admission, with its paired fixture and Git test dependency present.
Source anchor: `bce906199`. Existing status axes and deferred
work remain unchanged; this source/test receipt is not a new activation claim.

## Re-verification — 2026-09-29 (instruction-home migration)

Volume-identity correction at `efdb79475`: already-prefixed names are retained by the generator. The new resolved-Compose test passes for 15 persistent volume identities, the external Claude home, read-only instructions and PID parity. This changes no service authorization or published ports.

Packaging follow-up at `fc8ba7a7b`: the config copy now filters out mount-only instruction layers. Rechecked the changed Nix expression; it does not alter this record's runtime gates, auth commands or port inventory. The local test evidence below remains applicable.

Re-read the manifest allowlist/nip98 gates and the generator's explicit empty pubkey_whitelist branch. The instruction-home and Compose changes do not alter publisher admission or add a publisher. No relay publication was performed; the publisher-key split remains deferred. Verification anchor: `526b97dc6`. Status axes are unchanged by this source check.

## Context

## Re-verification — 2026-09-30 (interim sidechain supervision)

The manifest adds only the sidechain block; relay admission, baked allowlist and per-agent NIP-98 policy are unchanged. Public sidechain relay traffic does not widen the embedded relay allowlist.
Source anchor: `d0fa1b80b`. Existing status axes and deferred work are unchanged;
this scoped source/test receipt does not assert a new running-image activation.

### Original context
The embedded nostr-rs-relay accepts inbound events from the mesh. An open or
signed-only relay would admit any well-formed event; the sovereign posture
requires that only known keys can write. Earlier designs auto-added the operator
pubkey at boot — that claim now matches no code and is a silent trust widening.
The allowlist is baked at nix build from `relayAllowedPubkeysCsv`, so its
contents are a build-time artefact. Governing doc: `docs/INGRESS-identity.md`.

## Decision
Relay ingress policy is `allowlist` — not `signed-only`, not `open`. Inbound
events are admitted only from a static list of 64-hex pubkeys baked at build
time. There is no fallback and no auto-add: the operator pubkey is not
auto-inserted at boot, and an empty allowlist drops every inbound event.
Per-agent event emission additionally requires NIP-98 (`agent_event_auth =
"nip98"`). This forecloses open/signed-only relay modes and any runtime
widening of who may write to the relay.

## Consequences
The intended boundary permits only enumerated publishers. Current bridge
enforcement is at inbox consumption, not relay admission (see closeout below). Cost: allowlist changes are build-baked — adding a publisher needs a
rebuild and is staged to the next deploy, not hot-editable. Open follow-on: the
ADR-040 D3 governance-publisher key-split is still pending, so the
visionclaw-server publisher key is currently shared rather than split.

## Verification
Re-checked at `cbe7335b9`: `agentbox.toml:138` (`ingress_policy = "allowlist"`),
`:140-141` (comment: "NO fallback and NO auto-add: empty = every inbound relay
event is dropped"), `:144-153` (static `allowed_pubkeys`), `:172`
(`agent_event_auth = "nip98"`), `:148` (key-split pending, ADR-040 D3). Baked via
`flake.nix:1186` (`relayAllowedPubkeysCsv`), exported as
`AGENTBOX_ALLOWED_PUBKEYS` at `flake.nix:1852`.

**2026-09-05 re-verified at 08e817f39.** Governed paths changed by `11804ba4b` (the relay-admission fix this record's acceptance section describes: `flake.nix` now emits an explicit empty `pubkey_whitelist` rather than omitting the key) and by `agentbox.toml` gate additions elsewhere in the manifest. The decision still holds and is now enforced at the boundary it names. Re-checked at HEAD: `agentbox.toml:138` (`ingress_policy = "allowlist"`), `:140-141` ("NO fallback and NO auto-add … empty = every inbound relay event is dropped"), `:144-148` (static `allowed_pubkeys`, key-split still pending per ADR-040 D3 at `:148`), `:172` (`agent_event_auth = "nip98"`). Baked at `flake.nix:1436` (`relayAllowedPubkeysCsv`) and exported as `AGENTBOX_ALLOWED_PUBKEYS` at `flake.nix:2188` (the previously cited `:1186`/`:1852` have drifted). The deny-all defect is closed at `flake.nix:1440-1452`: the generator emits `pubkey_whitelist = [ ]` for an empty list with the `Option<Vec<String>>` rationale inline. Admission is at the relay boundary in `services/nostr-pod-bridge/src/admission.rs:101-109`, refusing unlisted authors and the empty-allowlist case with distinct NIP-20 `blocked:` reasons. `implementation_status` stays `partial`: the ADR-040 D3 publisher key-split is still outstanding and no deployed relay send was exercised. Commands: `git diff 89301ec7..HEAD -- agentbox.toml flake.nix`, `grep -n 'ingress_policy\|allowed_pubkeys\|agent_event_auth' agentbox.toml`, `grep -n 'pubkey_whitelist\|AGENTBOX_ALLOWED_PUBKEYS' flake.nix`.

## Closeout extension — 2026-09-04

CP-01/04/08. Owner remains jjohare with relay/identity maintainers. Implementation is partial: the bridge startup passes its allowlist to the inbox consumer, while the embedded relay verifies, stores/broadcasts and acknowledges events before consumer authorisation. Empty denies inbox processing; it does not implement the declared relay-wide rejection. Three existing helper tests pass for listed, unknown and delegation-tag authors. Historical live status remains without a fresh deployment claim.

The standalone config generator omits `pubkey_whitelist` for an empty list and separately enables NIP-42. Its effective empty/default behaviour has not been executed or certified. Validator W039 still describes a local-npub fallback; that message is not an implemented bridge fallback. Reconcile the message, both backend policies and this intended decision.

**Acceptance condition:** Place publisher admission at the chosen relay boundary, or explicitly adopt a distinct relay/inbox contract. Exercise allowed/unlisted/self authors, empty policy, gift wrapping, subscriber visibility, removal/restart, consumer lag and durable delivery. Distinguish relay OK from authorised inbox commit and define replay/recovery. Capture build/backend identity and effective key list; retain the pending publisher-key split as a separate authority dependency. Reopen on backend, admission, key projection or consumer changes. See [review](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/runtime-ingress.md#relay-admission-versus-inbox-authorisation) and [receipt](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/evidence/relay-admission-snapshot.json). No relay send, pod write or deployment ran.

## Acceptance progress — 2026-09-05

**Implemented.** Publisher admission moved to the relay boundary, and both
reconciliation items in the closeout are done.

- *Admission at the boundary.* `services/nostr-pod-bridge/src/admission.rs` (new)
  gates `EVENT` frames **before** the embedded relay verifies, stores, broadcasts
  or acknowledges them. An unlisted author is refused with a NIP-20 negative
  `["OK", <id>, false, "blocked: …"]` and never reaches the relay or the pod
  inbox — previously the relay acknowledged first and the consumer authorised
  afterwards. Relay-OK and authorised-inbox-commit remain distinct outcomes and
  are logged and counted separately, with an audit record under
  `pods/<recipient>/events/audit/relay-admission.jsonl`.
- *Empty allowlist.* Defined as **DENY-ALL** and applied consistently at both
  boundaries with its own counter, rather than denying inbox processing while the
  relay stayed open.
- *Config generator.* `flake.nix` now emits an explicit empty `pubkey_whitelist`
  for an empty list instead of omitting the key. That omission was the defect:
  `nostr-rs-relay` reads the field as `Option<Vec<String>>`, so omitting it
  yields `None` and the author check is **skipped entirely** — the relay accepts
  every author, the opposite of this decision — while `[ ]` yields `Some([])`
  whose membership test is false for every author. NIP-42 stays on for every
  non-open policy; the two settings answer different questions (prove which key
  you hold, versus may that key write) and the interaction is documented at the
  generator.
- *Validator W039.* The message no longer describes a local-npub fallback that
  neither backend implements. It states the real deny-all consequence for both,
  and notes that the embedded bridge still publishes its own locally-signed
  egress because that is not remote publication.

**Tests and results.** `cd services/nostr-pod-bridge && cargo test --offline` —
**117 passed, 0 failed** (46 + 11 + 10 + 15 + 35 across the suites), extending
rather than replacing the three existing helper tests; covers listed author
admitted, unlisted author refused **before** store/broadcast/ack, empty allowlist
denying all, self author, and delegation-tag author.
`node node_modules/.bin/jest tests/config/semantic-rules.test.js -t W039` —
**3 passed**.

**Receipts.** `docs/estate-closeout/2026-09-05/adr-2012-relay-admission.json`.

**Remaining.** No relay send, pod write or deployment ran. Subscriber visibility,
consumer lag, durable delivery, gift wrapping and replay/recovery are not
exercised against a running relay; build/backend identity and the effective key
list were not captured from a deployment; the pending publisher-key split remains
a separate authority dependency. Historical live status is retained, not
re-certified.

**Governed paths changed.** `services/nostr-pod-bridge/src/admission.rs` (new),
`services/nostr-pod-bridge/src/lib.rs`, `services/nostr-pod-bridge/src/main.rs`,
`services/nostr-pod-bridge/Cargo.toml`, `flake.nix` (relay config generator
only), `scripts/agentbox-config-validate.js` (W039 only),
`tests/config/semantic-rules.test.js` (W039 block only).

### Re-verification 2026-09-05

Re-verified at `verified_commit` 89301ec7c911eab270c00a0cf81596d0d4f15535, on the
uncommitted working tree above that SHA; re-run at the landing commit. Staleness
was `agentbox.toml` and `flake.nix` drift; `verified_paths` is emptied for the
landing commit to repopulate.

- **Allowlist content unchanged, six entries.** `agentbox.toml:144-153`
  `allowed_pubkeys` still carries operator-jjohare, visionclaw-server (governance
  publisher), beema, RedDread, junkiejarvis, and the operator's mobile. The
  ADR-040 D3 key-split remains **pending** and is still annotated inline at the
  `visionclaw-server` entry, so this ADR's `review_trigger` has not fired.
- **Build-time projection unchanged.** `flake.nix:1382` still builds
  `relayAllowedPubkeysCsv` by `concatStringsSep ","`, and `flake.nix:2122` still
  passes it to the relay program as `AGENTBOX_ALLOWED_PUBKEYS`. The allowlist is
  therefore still baked at nix build: a revocation costs an image rebuild, which
  is the compromise window ADR-2027 records against this credential.
- **Deny-all-on-empty is implemented and named.** `services/nostr-pod-bridge/src/admission.rs:93`
  defines `RejectReason::DenyAllEmptyAllowlist`, distinct from `:91`
  `NotAllowListed`, and both are counted and surfaced (`:105-108`). The module
  header at `:38` states the invariant directly. An empty allowlist drops every
  remote publisher — no fallback, no auto-add.
- **The two boundaries stay distinct, and that is the residual `partial`.**
  `admission.rs:19-33` records that relay admission and inbox authorisation are
  separate: a relay `OK` is a transport acknowledgement, not an authorised commit.
  `admission.rs:1-17` records the historical gap this closed — the relay formerly
  stored, broadcast and positively acked *before* the inbox consumer authorised.

**New finding raised by the 2026-09-05 diagram pass (AB-13.1, AB-13.7).** The
crate header at `services/nostr-pod-bridge/src/lib.rs:3-4` states this crate
"replaces the third-party `nostr-rs-relay` binary **and** the hand-rolled JS crypto
in `mcp/nostr-bridge/relay-consumer.js`". That replacement is incomplete in the
running system: `management-api/server.js:1265` still gates on
`AGENTBOX_RELAY_POD_BRIDGE === 'true'` and `:1274-1303` constructs and starts
`new RelayConsumer(...)`, logging "RelayConsumer started — pod-bridge active". Two
consumers therefore subscribe to the same embedded relay and write the same
`pods/<npub>/events/inbox/<id>.json` path under independent allowlists, which
weakens the single-admission-point property this ADR asserts. Remediation is
ADR-2043; the `server.js` edit is routed to the ab-runtime lead because that file
is theirs.

## Landing re-verification — 2026-09-05 (ddd1f1ec8)

Governed paths changed in the landing commit: agentbox.toml: a new `[skills.podcast_ingest]` section (ADR-2057) only; every section this record governs is untouched; flake.nix: the aoe-profiles volume entry and baseline volume name (ADR-2063) and the `lib.optionalString podcastIngestEnabled` wrapper around [program:podcast-cron] (ADR-2057); the aoe-serve, nip98-proxy, relay and proxy blocks are byte-identical. Decision unaffected; `verified_commit` moved to the landing commit.

## Landing re-verification — 2026-09-06 (796d85fcf)

Governed paths changed in the Wave 3 landing commit: agentbox.toml, flake.nix. The changes are the ones recorded by the Wave 3 records landed in that commit (ADR-2061, 2064, 2065, 2066, 2068, 2069, 2070, 2072, the proposed 2071/2073–2078) and the ADR-2018 recall diagnosis; none alters this record's decision. Gates at the landing commit: management-api 81 suites / 1290 tests, exposure gate PASS, catalogue 60 paths, config validation clean. `verified_commit` moved to the landing commit.


## Bounded source re-verification — 2026-09-07

The flake delta adds only secretBackupPkg; relay local/admission/bind expressions are unchanged. The exposed-relay profile remains disabled. The complete intervening change to the governed source was reviewed at `a0ee1fe5740baa38e14c4ff3fe512dd557bcbb6e`; prior runtime/approval limitations remain.

### 2026-09-07 npm closure re-verification

The intervening governed `flake.nix` change adds exact package-lock inputs for
the nine existing npm CLIs and updates five dependency-output hashes after a
manifest-by-manifest comparison. No existing package version changed; additions
are optional musl packages already present in the original locks. All nine
fixed-output derivations passed an explicit the connected node `nix build --rebuild` replay.
This changes reproducible package installation, not the ADR's admission, custody
or publication rule. Source verification is renewed at this commit; existing
activation evidence and limits remain unchanged. The active local container was
not replaced, and no key was rotated.

### 2026-09-07 documentation and workflow pin re-verification

The governed manifest diff at `7bf2382c031d696b0b2f5eb466f7e6615c88cc2c`
adds only two comments distinguishing the consultant wire alias from the documented
weight variant. The invariants workflow replaces action version tags with exact
commit pins and retains the same checks. Neither diff changes this decision’s
runtime behaviour; existing implementation and activation qualifications remain.

### 2026-09-07 development-shell re-verification

The only intervening governed flake change selects the upstream executable
`nix2container.packages.${system}.nix2container-bin` for devShell buildInputs;
the former `n2c.nix2container` attribute does not exist. The selected executable
derivation evaluates on the pinned the connected node input. Container package selection,
admission and custody behaviour are unchanged by this development-shell repair.
Existing runtime activation limits remain. Verification is renewed at
`8fcc7b79b7c93c0744ca68b7a09fa14fdae8f5e3`; the project flake.lock has not been updated.

**2026-09-07 re-verified at `ee742ade5`.** Governed paths changed by `ee742ade5` (ADR-2082 orchestration proxy): agentbox.toml. The changes are additive — two new `[integrations.ruvector_external]` keys, their entrypoint env projection, one catalogue entry and two schema properties — and touch none of the sections this record governs; the decision and its invariant hold unchanged. Re-verified by `git diff 8fcc7b79b..ee742ade5 -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-09-21 (`b680a7aeef604276af73e00e1eb5156f379530ae`)

Tripped by feature blocks added to `agentbox.toml` (colloquy, jev-compaction, skills.routing) and by unrelated `flake.nix` churn. The posture itself is unchanged at `HEAD`: `agentbox.toml:151 ingress_policy = "allowlist"` with the "there is NO fallback and NO auto-add: empty = every inbound relay event is dropped" comment and the explicit `allowed_pubkeys` list (`:157-`); `flake.nix:1499-1519` still emits `pubkey_whitelist = [ ]  # ADR-2012 deny-all` for an empty allowlist and only turns the gate off for `ingress_policy = "open"`. Claim STILL TRUE.

## Re-verification — 2026-09-21 (`e57156a8ff72a4b84145b7de1d67d8d0c79fd41d`)

Tripped by `agentbox.toml` alone (`b680a7ae`, ADR-2094 Sovereign System One); `flake.nix` is unchanged since the previous anchor. `git diff b680a7ae..HEAD -- agentbox.toml flake.nix` shows one addition: a `[features.sovereign_system_one]` block with `enabled = false`. It adds no publisher, no relay mode and no ingress path — the allowlist sections this record governs are untouched. Re-read at HEAD in a detached worktree: relay ingress policy and the 64-hex allowlist are as recorded, `agent_event_auth = "nip98"` stands, and nothing auto-inserts the operator pubkey. Claim STILL TRUE.

**2026-09-21 re-verified at `ab785f08c`.** Governed paths changed by the ADR-2105 kind move: agentbox.toml. This record governs `[sovereign_mesh.relay]` directly, so the diff was read in full: `ingress_policy = "allowlist"` (`agentbox.toml:151`) and `allowed_pubkeys` (`:157`) are untouched, and the only change is six kind numbers (38410-38415) appended to `allowed_kinds` with an explanatory comment. `allowed_kinds` widens *what* an already-admitted publisher may write, never *who* may write; the allowlist-only admission decision and its invariant hold unchanged. Re-verified by `git diff 1639f86ab..224afae65 -- agentbox.toml flake.nix`.

## Re-verification — 2026-09-22 at d6b976271 (Sovereign Corpus landing)

**Governed changes:** `agentbox.toml`: `[vault]` gains the optional `repo` key (the vault repository root, exported as `VAULT_REPO`); `format` comments now state `obsidian` is the only value; one comment reworded ("logseq corpus" → "vault corpus"). `flake.nix`: statix lint only — assignment→`inherit` (with `or` defaults preserved as `inherit ({ defaults } // cfg)`), redundant parentheses dropped, `(x or false) == true` rewritten as `let v = x or false; in builtins.isBool v && v` (same result for every input), and one comment reworded ("logseq corpus" → "vault corpus"). No derivation, port, service, gate or package changed. **Decision unaffected** — none of these touches what this record decides. `verified_commit` moved to the landing commit. Gates at that commit: routing table current; forum e2e real mode 101/101 and stub 30/30 against this tree; management-api jest 88/88.

## Re-verification — 2026-10-02 (`a48ea407a24185f7a4f654a35e66805778acbec8`)

Tripped by ADR-2078 (pods signer signs as the sovereign identity). `agentbox.toml` changes only in `[integrations.solid_pod_rs]`: `sign_requests` false→true and the comment block above it (ADR-2078). It touches no section, key or phase this record governs, and the decision holds unchanged.
Re-verified by `git diff c7b5d5f55..a48ea407a -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-10-02 (`f7465412de3d0d7a25fc1b6b2c8a72775490616d`)

Tripped by the `sidestr:dreamlab-txbt4` seal. `agentbox.toml` adds the `[sidechain.dreamlab-txbt4]` table, with `enabled = false`. No other key changed. `flake.nix` adds `sidechainChains`, one entry per `[sidechain.<name>]` table. For each table enabled under an enabled `[sidechain]` it bakes three supervisor programs, `sidestr-{producer,mirror,faucet}-<name>`: user devuser, the existing `config/sidechain` runners, and a producer the engine binds to 127.0.0.1:3451. `sidestr-agent` is baked when any faucet is on. The one table shipped is `enabled = false`, so the rendered supervisor text is unchanged. No port, Compose service, volume, user, MCP registration or other program moved. No relay configuration or ingress path changed. The new producer talks to public relays as an outbound client, exactly as `sidestr-producer` already does. **Decision unaffected.** `verified_commit` moves to the seal commit. Gates at that commit:

- the manifest validator is valid;
- `check-manifest-catalogue` passes;
- `tests/config/sidechain-genesis.test.sh` passes 7/7 and `sidechain-producer-gates.test.sh` 7/7.

## Re-verification — 2026-10-02 (`6db0ffc8df1e708047c210353f730d1f0427553d`)

Tripped by ADR-2097 (the sidestr payment rail). `agentbox.toml` gains one new table, `[payments.sidestr]` (ADR-2097), placed after `[skills.payment_router]`; no existing key, value or line above it moves. Nothing this record governs is touched, and the decision holds unchanged.
Re-verified by `git diff f7465412d..6db0ffc8d -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-10-02 (`e434a7a596a3a0518c51b7da107d6e0831891910`)

Tripped by the sidechain health and witness change. `agentbox.toml` changed only in `[voice]`: `enabled` false → true, with a comment, so that the descriptive sidecar state matches the four running agentbox-voice containers (CY-A2, `scripts/ci/check-declared-vs-running.js`). No other key moved. Relay ingress and its allowlist are untouched. `node scripts/agentbox-config-validate.js agentbox.toml` is valid (the same 5 advisory warnings as before). Decision and status unchanged.

## Re-verification — 2026-10-02 (`e020264b54c6872ca98995c1adda18b8451a39af`)

Tripped by ADR-2097 (the rail keyed by chain). `agentbox.toml` changes only inside `[payments.sidestr]` (ADR-2097): its comment block, `chain_id` now `sidestr:dreamlab-txbt4`, and `producer_url` dropped in favour of the chain's derived port. Nothing else this record governs is touched, and the decision holds unchanged.
Re-verified by `git diff e434a7a59..e020264b54c6872ca98995c1adda18b8451a39af -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-10-03 (`055c06ff69b2f53bf38a67d254c048bb03599fc8`)

Tripped by custody X-1 step 1 (W0 `custody/w0-bypasses` and W1 `custody/w1-role-accounts`). `flake.nix` changed only as follows. W0 (`8070c1010`, `6a433e6b3`): `root` loses its `devuser` member, and `[program:docker-read-proxy]` is added (root start, drops to 65534). W1 (`b8c66625a`, `055c06ff6`): role passwd and group lines are appended from `config/role-accounts.json`, `supervisord.roles.conf`, `role-secrets.tsv` and `role-accounts.json` are derived beside the unchanged `supervisord.conf`, and a root-owned `/run/secrets` tmpfs is added (ADR-2122). `agentbox.toml` gains only `[security].role_isolation = false` with its comment (ADR-2122); no other key moved. `AGENTBOX_ALLOWED_PUBKEYS` and the relay's no-fallback admission are byte-identical in both supervisor configs (`tests/config/role-isolation-supervisor.test.sh`). The decision holds.
Re-verified by `git diff 0919dc39a..055c06ff6 -- <verified_paths>`. No re-implementation was needed. The image is unverified until the owner's rebuild.

## Re-verification — 2026-10-03 (`d3ff8e9a876e6b026b543f8824487e002e04cfa0`)

Tripped by the G-5 Q15 correction (`custody/w8-key-split`). `agentbox.toml` changed only in the trailing comments of two allowlist entries: `b41654017f…2f7a` is relabelled as the operator's NIP-07 31403 decision signer (it is `[sovereign_mesh.operator].pubkey_hex`), not visionclaw-server, and the `11ed6422…663c` entry in `[interaction_plane.proxy]` notes that its Podkey-vault copy is to be replaced by K_browser. No key, value, table or list member moved. This record's claim at `:157-160` needs one correction and one confirmation. The correction: the entry it calls `visionclaw-server (governance publisher)` is the operator's decision signer. Q15 evidence, read from the dreamlab relay (every stored event of kinds 31400-31403) and from VisionClaw source: VisionClaw's 31402s are signed by `11ed6422…663c`, and `b41654017f…` signs only 31403. The confirmation: the ADR-040 D3 / G-5 key split has **not** landed, because no new pubkey is admitted yet, so `review_trigger` has not fired. The inline annotation now names G-5 rather than ADR-040 D3. `flake.nix` is untouched, so the baked allowlist is byte-identical. `node scripts/agentbox-config-validate.js agentbox.toml` is valid with the same 5 advisory warnings as `origin/main` (`0919dc39a`). Decision and status unchanged.

## Re-verification — 2026-10-03 (`275e12356319a9630846656580d497d53de3d38c`)

Tripped by custody X-1 step 1, W2 (`custody/w2-env-scrub`: `0965a9c8c`, `042115499`, `275e12356`; bypass 3, ROLE secrets out of PID 1's environment). `flake.nix` changes only `[program:tailscale-up]` (a `TAILSCALE_AUTHKEY_FILE` branch that passes `--authkey=file:<path>`; the original branch is unchanged and is the one taken with the flag off) and the `[program:nostr-gateway]` comment. The decision holds.
Re-verified by `git diff 055c06ff6..275e12356 -- <verified_paths>`. No re-implementation was needed. The image is unverified until the owner's rebuild.

## Re-verification — 2026-10-03 (`3b54129631067277f6363309b01cce485faa027a`, custody integration head)

Tripped by the custody integration (`custody/integration`: W0, W1, W5, W3, W7a, W8, W2, W9 and
the integration resolutions, ADR-2122). Since `275e12356` the governed paths changed as follows. `agentbox.toml` changed only in the trailing comments of two allowlist entries (`d3ff8e9a8`, the Q15 correction: `b4165401` is the operator's decision signer). `flake.nix` gains three things: W5's read-only bake of the sidestr upstream (`lib/sidestr-upstream.nix`, linked at `/opt/agentbox/sidestr/upstream` under `[sidechain].enabled`; `e103f81a7`); the isolated supervisor config renamed `/etc/supervisord.roles.conf` (`760ed01e4`); and a `[program:serve-identity]` block that prints one line and exits 0 while `[security].role_isolation` is off (`b49c62249`).
The relay allowlist is unchanged: no allowlist entry was added or removed, and the relay still admits only listed pubkeys. The decision holds. Re-verified by `git log 275e12356..3b5412963 -- <verified_paths>`
and the integration gates. Nix was not evaluated in this container; the image is unverified
until the owner's rebuild.

## Re-verification — 2026-10-03 (`32cedf9925ff6de8112fb45e41de048106d0d710`, custody integration CI fix)

Tripped by `32cedf992`, the fix for the PR's clippy and statix failures. `flake.nix` changes by one line in the `[sidechain.*]` normaliser: `parent = c.parent;` becomes `inherit (c) parent;` (statix W04), which evaluates to the same attribute set. Nothing this record governs changes meaning. The decision holds. Re-verified by `git log 3b5412963..32cedf992 -- <verified_paths>`.

## Re-verification — 2026-10-03 (`dc91e092ab646b4a825805b8229602ac8b15bad3`, custody W10)

Tripped by the W10 gap fixes on `custody/integration`. `flake.nix` (`dc91e092a`) gains one let-binding, `roleIsolationBaked = securityCfg.role_isolation or false`, and its inline `/etc/sudoers` lines become a call to `config/bake-devuser-privilege.sh` with that flag; with the flag off (the shipped value) the baked `/etc/group`, `/etc/sudoers` and `/etc/sudoers.d/devuser` are byte-identical (RC-X1-07). Nothing this record governs changes meaning. The decision holds. Re-verified by `git log 32cedf992..dc91e092a -- <verified_paths>`. Nix was not evaluated in this container.

## Re-verification — 2026-10-03 (`f93586b9e52fda0d0b367881e2d2ff3014509faf`, custody W2b/W4)

Tripped by `f93586b9e` (custody W2b and W4: the at-rest migrate/revert and the sidechain state move). `agentbox.toml` changes only in the comment above `[security].role_isolation = false`: it no longer says the identity port and the custody migration are absent, and names what is built (W3, W2b, W4) and what is owed (W3b). No key or value moves. The relay allowlist and its ingress are untouched. The decision holds. Re-verified by `git log dc91e092a..f93586b9e -- <verified_paths>`.

### Re-verification — 2026-10-03 (vaultSrc repin)

`f93586b9e..33cbb29e8` changes one governed line: `flake.nix` `vaultSrc` moves from VisionClaw `64512141b` to main `94dc0ff60` (`33cbb29e8`, PR #13; ADR-2108 records why). Its one consumer is `lib/vault.nix` (the vault CLI package, `flake.nix:781`); nothing this record governs (ADR-2012 — Relay ingress is allowlist-only, no fallback, no auto-add) reads it. The decision holds. Re-verified by `git log f93586b9e..33cbb29e8 -- <verified_paths>`.

### Re-verification — 2026-10-03 (poker house seat, PR #14)

`33cbb29e8..b41d9486c`: `agentbox.toml` gains `[poker_citizen]` (`enabled = true`, key and state under `sidestr/agents`, the forum relay, `daily_cap = 20000`) (`55b9fe9f6`); `flake.nix` bakes `nostr-bbs-poker-citizen` (`lib/poker-citizen.nix`) and a `[program:poker-citizen]` (`user=devuser`) only when `[sidechain].enabled` and `[poker_citizen].enabled`; it opens no listener: it dials the forum relay over `wss` and the local producer at `127.0.0.1:3450` (`55b9fe9f6`). The house seat is an outbound relay client, not an ingress path; the relay allowlist is untouched. The decision holds. Re-verified by `git log 33cbb29e8..b41d9486c -- <verified_paths>`.

### Re-verification — 2026-10-03 (ab-poker-citizen role)

`b41d9486c..4ea3181b5` changes one governed line: `agentbox.toml` `[poker_citizen].state` becomes a comment (the runner's default is the same path flag-off), for the poker seat's role (`4ea3181b5`). Nothing this record governs (ADR-2012 — Relay ingress is allowlist-only, no fallback, no auto-add) reads that key. The decision holds. Re-verified by `git log b41d9486c..4ea3181b5 -- <verified_paths>`.

### Re-verification — 2026-10-03 (key-variable rule)

`4ea3181b5..e3b06d688` changes one governed line: `flake.nix` passes `--env-classes ${./config/custody/env-classes.json}` to the build-time `role-accounts isolate`, which now refuses a devuser program holding a key variable without a role (ADR-2122). Nothing this record governs (ADR-2012 — Relay ingress is allowlist-only, no fallback, no auto-add) changes. The decision holds. Re-verified by `git log 4ea3181b5..e3b06d688 -- <verified_paths>`.

### Re-verification — 2026-10-03 (ruflo 3.51.1, Claude Code 2.1.288)

`e3b06d688..daba195e5`: `flake.nix` changes only the `rufloPkg` pin: version 3.51.1, its lock (`config/npm-locks/ruflo-3.51.1.package-lock.json`) and both hashes (`daba195e5`), with the rationale comment. The ruflo closure's bins and extraBins aliases, every gate and every other derivation are unchanged. Nothing this record governs (ADR-2012 — Relay ingress is allowlist-only with no fallback and no auto-add) changes meaning. The decision holds. Re-verified by `git log e3b06d688..daba195e5 -- <verified_paths>`. Nix was not evaluated here; the image is unverified until the host rebuild.

### Re-verification — 2026-10-03 (ruflo-console gate, `451823ca8`)

`daba195e5..451823ca8`: `agentbox.toml` adds `[toolchains].ruflo_console = false`; `flake.nix` adds the pinned `rufloConsole` input (ruflo v3.51.1, files-only), the `rufloConsolePlugins` bake (only the three mod directories) and its copy into the `agentbox` marketplace under `[toolchains].ruflo_console`, and lets that gate pull in the ruflo closure. Nothing this record governs (ADR-2012 — Relay ingress is allowlist-only with no fallback and no auto-add) changes meaning. The decision holds. Re-verified by `git log daba195e5..451823ca8 -- <verified_paths>`.

### Re-verification — 2026-10-03 (agentic-qe 3.14.7)

`451823ca8..d52d3eeb4`: `flake.nix` changes only the `agenticQePkg` pin: version 3.14.7, its lock and both hashes (`d52d3eeb4`), with the rationale comment. Nothing this record governs (ADR-2012 — Relay ingress is allowlist-only with no fallback and no auto-add) changes meaning. The decision holds. Re-verified by `git log 451823ca8..d52d3eeb4 -- <verified_paths>`. Nix was not evaluated here; the image is unverified until the host rebuild.

### Re-verification — 2026-10-03 (wrangler 4.147.0)

`d52d3eeb4..341c8bd36`: `flake.nix` changes only the `wranglerPkg` pin: version 4.147.0, its lock and both hashes (`341c8bd36`), with the rationale comment. Nothing this record governs (ADR-2012 — Relay ingress is allowlist-only with no fallback and no auto-add) changes meaning. The decision holds. Re-verified by `git log d52d3eeb4..341c8bd36 -- <verified_paths>`. Nix was not evaluated here; the image is unverified until the host rebuild.

### Re-verification — 2026-10-03 (mermaid-cli hold note)

`341c8bd36..cff75f7ea`: `flake.nix` changes only the comment above `mermaidCliPkg` (12.0.0 held, re-evaluation recorded); no pin, hash or gate changes (`cff75f7ea`). Nothing this record governs (ADR-2012 — Relay ingress is allowlist-only with no fallback and no auto-add) changes meaning. The decision holds. Re-verified by `git log 341c8bd36..cff75f7ea -- <verified_paths>`. Nix was not evaluated here; the image is unverified until the host rebuild.

### Re-verification — 2026-10-03 (web-researcher hold note)

`cff75f7ea..09e6271e9`: `flake.nix` changes only a comment in `webResearcherMcpPkg` (v1.49.4 held: needs Go 1.27.1, beyond the pinned nixpkgs); no pin, hash or gate changes (`09e6271e9`). Nothing this record governs (ADR-2012 — Relay ingress is allowlist-only with no fallback and no auto-add) changes meaning. The decision holds. Re-verified by `git log cff75f7ea..09e6271e9 -- <verified_paths>`. Nix was not evaluated here; the image is unverified until the host rebuild.

### Re-verification — 2026-10-03 (ruflo memory governed, 1fc26c786)

`09e6271e9..1fc26c786`: `agentbox.toml`: `34f322740` adds `[sidechain].faucet_units = 1000`/`faucet_sats = 2000`; `29bff6d94`, `5241b28e7` and `aeca58df6` switch `[sidechain.dreamlab-txbt4]` on (`enabled = true`, `interval = 60`, `peg_script`); `bde96a334`/`f2dfc5bfa` add `[poker_citizen.dreamlab-txbt4]` (the BLAKES7 seat on `:3451`, `asset_id`); `18a85577c` adds `[poker_coach]`; `a2ffa05eb` moves `[toolchains].ruflo_console` beside `ruflo` and sets it `true`. `flake.nix`: `34f322740` projects `[sidechain].faucet_units`/`faucet_sats` into `[program:sidestr-faucet]`'s environment; `aeca58df6` passes `SIDESTR_PEG_SCRIPT` to the per-chain producer; `bde96a334` adds the `pokerCitizenSeats` map and bakes `[program:poker-citizen-<name>]` per `[poker_citizen.<name>]` (the package gate now counts a seat); `18a85577c` bakes `[program:poker-coach]` under `[poker_coach]`; `b83e0e5d7` adds `findutils` to both producer PATHs; `012bf98f5` adds `rufloGovernedPkg` — `ruflo`/`claude-flow` wrappers that exec `mcp/servers/ruflo-memory-cli.cjs` for `memory` and otherwise run `rufloPkg` with `RUFLO_DAEMON_AUTOSTART=0`, `CLAUDE_FLOW_DISABLE_BRIDGE=1` and `CLAUDE_FLOW_MEMORY_PATH` under `~/.cache` as overridable defaults, `claude-flow-mcp` symlinked through unchanged — and swaps it for `rufloPkg` in the gated package list (ADR-2123). Nothing this record decides (ADR-2012 — Relay ingress is allowlist-only with no fallback and no auto-add) changed: the only relay URLs added (`[poker_citizen.dreamlab-txbt4].relay`, `[poker_coach].relay`) are the forum relay already named at `forum_relay_url` (`agentbox.toml:189`); no allowlist entry, fallback or auto-add appears. The decision holds. Re-verified by `git diff 09e6271e9..1fc26c786 -- <verified_paths>`. Nix was not evaluated here; the image is unverified until the host rebuild.

## Re-verification — 2026-10-07 at cca7ea3b151be3ea44907581d40271c714b07dd0

Since `1fc26c786`, `agentbox.toml` gains several unrelated changes:
- `[sovereign_mesh.forum_governance]` (`afc8a0ed6`, ADR-2109)
- the `reader_role`/`hba_scram` flags (`4f09c96b2`, ADR-2133)
- `[integrations.comfyui_external].enabled = true` (`a449138f2`)
- `[diagram_review]` (`cc5f5dcc0`, `2bc789d33`, `09a024b12`)
- `label_log = false` (`b1e42f148`)
- `zai_max_tokens = 131072` (`e4e4f5fb6`)

The relay keys are untouched at their previous lines: `ingress_policy = "allowlist"` at `agentbox.toml:150`, `allowed_pubkeys` at `:156` and `agent_event_auth = "nip98"` at `:186`. In `flake.nix` the allowlist bake has only moved: `relayAllowedPubkeysCsv` is at `:1793`, the explicit deny-all `pubkey_whitelist = [ ]` branch at `:1804-1805`, and `AGENTBOX_ALLOWED_PUBKEYS` at `:2608`. The forum-governance table adds one outbound NIP-42 subscription from `mcp/nostr-bridge/relay-consumer.js` to the external forum relay for kind 31403 from a static roster. It writes nothing to the embedded relay and does not widen who may publish to it. An empty roster refuses every ontology decision, which is fail closed. No auto-add or fallback is introduced. The ADR-040 D3 key split is still pending, so `implementation_status: partial` stands. The decision holds.

## Re-verification — 2026-10-13 at `044f1d689`

The decision holds. Every claim below was checked against the code, and the tripped hunks are unrelated to it.

Claims checked:

- ingress_policy = allowlist, no fallback/no auto-add, empty = deny-all
- allowed_pubkeys is a static build-baked list; operator not auto-added
- agent_event_auth = nip98
- flake.nix bakes relayAllowedPubkeysCsv -> AGENTBOX_ALLOWED_PUBKEYS and emits explicit empty pubkey_whitelist = [ ] for empty list
- admission.rs RejectReason::DenyAllEmptyAllowlist at relay boundary
- publisher key-split (ADR-040 D3) still pending

Evidence:

- agentbox.toml@218dc12c3:150 ingress_policy="allowlist"; :152-155 NO fallback/NO auto-add comment; :156 allowed_pubkeys (6 entries); :186 agent_event_auth="nip98"
- git diff cca7ea3b1..218dc12c3 -- agentbox.toml has no hunk in lines 140-190 (first hunk @667); the only allowed_pubkeys removal (c32b71bc…, ~line 2025) is in [interaction_plane.proxy], a different table, not the relay allowlist
- flake.nix@218dc12c3:1830-1843 relayAllowedPubkeysCsv and empty-list pubkey_whitelist = [ ]; :1850 relayNip42Auth; :2659 AGENTBOX_ALLOWED_PUBKEYS env; flake hunks touching relay region (@1805,@1821,@1974,@2053,@2087) are package/jev/instructions-filter changes, none in relay config generator logic
- services/nostr-pod-bridge/src/admission.rs@218dc12c3:93,108 DenyAllEmptyAllowlist present

Commands run: `git diff cca7ea3b1..218dc12c3 -- agentbox.toml flake.nix; git show 218dc12c3:<path> greps`

Not checked, and notes: The tripped diff is unrelated insertions (system_one, jev_checkpoints, seo_watch, target_gc, model roles, sidechain mirror URLs). The removed key in [interaction_plane.proxy] is a different allowlist from the relay one, so the ADR claim is unaffected. Rust tests and live relay behaviour not re-run (cargo writes target/); static check only, consistent with ADR's own 'partial' status.

Checked at `218dc12c3` by reading each claim against the code, not by the staleness diff alone. Stamped at `044f1d689`, which adds only the gate fixes in `config/custody/env-classes.json`, the `check-manifest-catalogue` baseline, `services/agentbox-vex`'s README and licence notice, a stale `agentbox.toml` comment, a stale `paths` example in the ontology-augment docs, and the grounding test's stub.

**Re-verified 2026-10-16 at `efa293b8799b`.** The only change to a governed path is the sidecar-first Blender work (ADR-2142): `agentbox.toml` gains `[skills.spatial_and_3d].blender_local = false`; `flake.nix` narrows one `lib.optionals` condition (`wrapGpuBin pkgs.blender` now needs `blender && blender_local`), adds one `ENABLE_BLENDER_LOCAL` env line and reworks a comment; `schema/agentbox.toml.schema.json` gains the `blender_local` boolean; `management-api/lib/system-manifest.js` gains a `blender-local` catalogue entry and a corrected `blender-mcp` summary. The relay sections of `agentbox.toml` and the relay blocks of `flake.nix` are untouched. The decision holds. Re-verified by `git diff <previous verified_commit>..efa293b8799b -- <verified_paths>`; no re-implementation was needed.

**Re-verified 2026-10-17 at `e8d59c23c`.** The only change on a governed path since the previous verification is the flat-vault pages default (agentbox `a2c6d5520`, ADR-2028 amendment; Ontomark ADR-OM-007): `[vault].pages = "."` in `agentbox.toml` and the default manifest, the schema default and description for that key, the entrypoint deriving `VAULT_PAGES`/`VAULT_WORKING_PAGES` from it, and the ontology skills' corpus-verb names (`ontomark find|retrieve|tree`). None of it touches this record's decision. Re-verified by `git diff efa293b87..e8d59c23c -- <verified_paths>`; no re-implementation was needed.

Re-verified 2026-10-17 against `f33c4fc030d199ce957f7ba274d428bc6475c159`: the governed-path delta from the flat-vault amendment is the DeepSeek model/default and MCP metadata refresh plus ownership reconciliation for the OpenCode state directory. The reviewed change preserves this record’s capability, identity, memory, vault and isolation invariants; status axes are unchanged.

Re-verified 2026-10-19 at `dfe78f0766e52ae6cfbae32c395e22c9590d6785`: Reviewed governed-path changes: the flake only repins the vault source; the entrypoint delta corrects the role-isolation class comment; the catalogue makes the baked privilege change rebuild-class. No ingress, retrieval geometry, capability gate, image-delivery or subsystem runtime configuration is changed by those deltas. Existing implementation and activation statuses are retained.

Re-verified 2026-10-19 at `52183d76fde866ab1f05aea524aeea33d8573c3f`: The reviewed flake delta adds the local-cuda-gated stable nvcc link, and the entrypoint/catalogue propagate and describe its scoped host compiler. Backend and wrapper gates pass (23 and 21 assertions); no ingress, role isolation, durable adapter, retrieval or subsystem gate is changed. Image evidence will be regenerated for the new layer closure. Existing status axes are retained.

Re-verified 2026-10-19 at `3acd4fa08f06e2c4543debd46f0ce51605033d3e`: the reviewed delta adds the collaboration and welfare floor (ADR-2144) — one new manifest key `[claude_code].floor`, a floor block and managed-path projection in the entrypoint's instructions and Codex-append sections, two `instructions-project` flags in `agentbox-manifest`, and `config/hooks/decline-recorder.cjs`. No ingress, role isolation, durable adapter, retrieval, skill-routing or compaction mechanism this record governs is changed; its gates pass unchanged. Existing status axes are retained.

Re-verified 2026-10-20 at `61f27d5b375f9838ef7b7334e3f984d0d4a9ea70`: reviewed the governed-path delta for the managed floor (ADR-2144) and alpha.17 forge/proxy launcher (ADR-2145). The schema and capability catalogue now register these settings, with boot-class floor projection and rebuild-class forge/proxy changes. Bridge path dependencies use the same alpha.17 source as the server; the independent core-only registry dependency retains its upstream pin. Claude Code 2.1.304 and Codex 0.163.0 retain the full upstream package resources. Manifest validation, all 94 catalogue gates, 37 targeted Node tests, 12 instruction-layer assertions and skill lint pass. No ingress publication, adapter dispatch, retrieval geometry, mount or role-isolation gate changes. Build and activation evidence is pending; existing status axes are retained.

Re-verified 2026-10-20 at `653b8b6387470eaa3be6c20e6dbd2208e538a985`: reviewed the merged activity-sink registration in the root entrypoint and profile projector, its default-off manifest gate, schema and boot-class catalogue entry. The hook remains inactive; no sink URL, token or new prompt egress is configured. The independent managed floor remains on. Claude Code 2.1.304 and Codex 0.163.0 change pinned CLI resources, not the Jev/factrail hook protocol; their existing replay mechanisms are unchanged. Activity-sink and hook-registration tests pass (50), the Rust projector suite passes (196), manifest validation and all 95 catalogue gates pass, and the generated egress register is in sync. No changed ingress binding, mount, role isolation, retrieval geometry or adapter dispatch. Build and activation checks remain pending. Existing status axes are retained.

Re-verified and deployed 2026-10-20 at `dd6ff7e065a9a2851f7cfa9fa8c71305ce2a8782`: the reviewed flake/Compose delta adds only a root-owned 1 MiB tmpfs at `/etc/claude-code` so boot can project the managed floor on the read-only rootfs. Live file is uid 0, mode 0644, agent-readable and agent-unwritable; the same floor is present in the 13,605-byte Codex instructions. Root and all eight Claude profiles each register the three decline events once. Native pod alpha.17 serves `/forge` (HTTP 200), with testnet policy and zero mirror follows/announce relays; activity sink remains off. Readiness has no degradation, 32 persistent mounts are unchanged, and the other 17 containers are unchanged (speech-to-text was separately rebuilt for its tested marker-ordering fix). The image SBOM/VEX evidence was regenerated for the shipped image; this does not claim an online vulnerability scan or cover the host and sidecars. Existing decision and status axes are retained unless the record explicitly states activation below.


## Re-verification — 2026-10-21

The manifest diff only selects minimal thinking and a 20-minute cap for the final deepsec sweep; feature gates, identity policy, corpus paths and memory geometry are unchanged. The composition diff refreshes locked package/source versions and the Go compiler for web-researcher. Supervisor blocks, ingress bindings, adapter dispatch and persistent mounts are unchanged. The generated Compose file is byte-identical. Manifest validation, the 95 catalogue gates, 45 agent-reconciliation checks and 25 role-supervisor checks pass. This is source verification; image activation and live checks remain separate deployment evidence.

Re-verified at `c8c20341c66feec751fe6234167c220c70fe2ffb`: the only governed code delta is the REUSE
Sphinx builder string correction. Both documentation outputs and all 872
enabled package tests pass; 23 runtime-delivery checks pass. Runtime
boundaries and activation status are unchanged.

Re-verified at `9173cdba6f0a84556bbd4c059db0a7e823aa7a2d`: the governed delta isolates Typepy 1.3.5
and fixes wrapper arguments for host-only sbomnix. Its dependency suites
pass (834 Typepy, 1682 SimpleSQLite), 23 delivery checks pass, and an actual
shipped-path smoke scan emits CycloneDX, SPDX and CSV. Runtime and activation
contracts remain unchanged.

## Re-verification — 2026-10-21 at 73bd631c0

Reviewed the committed change to the Codex home: the parent tmpfs becomes a
named volume; its package volume and credential bind remain independent. No
supervisor, ingress, toolchain, feature-gate, scanner or instruction-projector
code changes. Compose persistence and runtime-delivery checks pass (24 tests),
Compose refresh checks pass (3 tests), and role-supervisor checks pass (25 tests).
This mount migration is explicitly outside fast activation (ADR-2147).

## Re-verification — 2026-10-21 at 395380f71

Reviewed the committed remote-media change against this record. Nix changes
only the ComfyUI MCP dependency closure and its existing builtin/external gates;
`skills/mcp.json` changes only Blender's declared protocol. Blender's optional
local binary, proxy and background-job safety boundaries remain intact. No
identity, ingress, daemon role, instruction projection, persistent mount, scanner
or vendor-routing behavior changes. Media checks pass: 23 Node tests, 12 graph
client tests and 9 downloader tests. Runtime/Compose checks pass (27 tests),
role-supervisor checks pass (25), skills lint and loopback-port checks pass.
Sidecar image activation is tracked separately in the host deployment receipt.

## Re-verification 2026-10-23 at `951ada931`

Tripped by `flake.nix` alone (every other governed path is unchanged since `395380f71`: `git diff 395380f71..HEAD -- <other verified_paths>` is empty). The flake hunks are the eMudhra `cacert` override, the `agenticQePkg` (3.15.10) and `wranglerPkg` (4.151.3) pins, the `rufloConsole` pin move and its `rufloConsolePlugins` name, and `NODE_OPTIONS=--use-openssl-ca` in the container env list. Checked against committed `HEAD` in a detached worktree, not the working tree.

Claims re-read at HEAD: `flake.nix:1898` `relayAllowedPubkeysCsv`, `:1909` explicit empty `pubkey_whitelist = [ ]`, `:1919` NIP-42 on for every policy but `open`, `:4522` `AGENTBOX_RELAY_POLICY` defaulting to `allowlist`; `agentbox.toml:150` `ingress_policy = "allowlist"`, `:156` `allowed_pubkeys`, `:186` `agent_event_auth = "nip98"` (agentbox.toml unchanged since `395380f71`); `services/nostr-pod-bridge/src/admission.rs:93` `DenyAllEmptyAllowlist`. No hunk is in the relay generator. The ADR-040 D3 key split is still pending, so `partial` stands. Commands: `grep -nE "relayAllowedPubkeysCsv|pubkey_whitelist|ingress_policy" flake.nix`, `grep -nE "ingress_policy|agent_event_auth" agentbox.toml`. The decision holds. Not run: the Rust admission tests (cargo writes target/); static check only, consistent with the record being `partial`.

### Re-verification — 2026-10-29 (ADR-2154 Pele renderer)

`21769a881..d1dd896f4`: `flake.nix` replaces the `mermaidSidecarCliPkg` shell wrapper with `lib/pele.nix` (`pele-render` and an `mmdc` shim, still gated by `[skills.docs].mermaid`) and puts the two commands in `npmCliGatedPackages` in its place; no other gate, pin or supervisor text changes. Nothing ADR-2012 governs changes meaning. The decision holds. Re-verified by reading `git diff 21769a881..d1dd896f4 -- flake.nix` (new hunks only). Nix was not evaluated here; the image is unverified until the host rebuild.


Re-verified 2026-10-29 at `00039efb1e4a70402df86ad19cf76894fe3b9a8f` for ADR-2155. Reviewed the typed-decision activation diff against this record: the changed manifest, bootstrap, catalogue or source-pin hunks do not alter its governing boundary. Existing status axes and runtime evidence limits are retained. No image or service activation is claimed.

Re-verified 2026-10-30 at `29a4b4939`: the agentbox.toml delta is three lines inside [system_one] only (bind 0.0.0.0:8094, network = true, local_only = []); this record's sections are untouched.

Re-verified 2026-10-30 at d0e9ca786: the only change to the governed paths is the new `[system_one].skill_list_at_least` key and its schema property (router runner-up listing, ADR-2091); no section this record governs changed.

Re-verified 2026-10-31 at `b65c3d4ed`. Governed paths changed: `agentbox.toml`: comments only: corpus verbs named as `ontomark`, flat-layout wording (`f4beec643`, `7aa9365d4`); `flake.nix`: the ontomark comment now names the verbs it owns (`4a07fbfb3`). No section this record governs changed; the decision holds. Re-verified by `git diff d0e9ca786..b65c3d4ed -- <verified_paths>`; no re-implementation was needed. The image carries it at the next rebuild.

Re-verified 2026-10-31 at `97f298db5`: the only delta on this record's governed paths since the previous verification is the sprint-W7 additive work (ADR-2139 Decision 5 `state_budget_tokens`; ADR-2090 `bypass_projects`): new optional keys that default to today's behaviour, in agentbox.toml. None of it touches this record's decision. Re-verified by `git diff 753788564..97f298db5 -- <governed paths>`; status axes unchanged.

## Re-verification — 2026-10-31 (`1e41b64b624af97cf49771d08da82fbf3743acbd`)

Tripped by the W8 ADR-sprint changes. Governed-path delta since `753788564`: `agentbox.toml` gains only four `[model_routing.routes]` entries (`diagram-polish`, `diagram-narrative`, `diagram-synthesis`, `seal-review`) and a comment block (ADR-2130). No key, table or code path this record decides is touched, so the decision and status axes are unchanged. Judged from the diff (re-runnable: `git diff 753788564..1e41b64b6 -- agentbox.toml flake.nix`; re-run at integration and the summary above matches it), not by re-running this record's own acceptance checks.

Re-verified 2026-10-31 at `2f15c531b02b8f8393d68d29ce3491712bdd862c` (W7 and W8 integration, `adr-sprint/w78`). Governed-path delta since `97f298db5`: `agentbox.toml`: the four `[model_routing.routes]` diagram routes with their comment block (ADR-2130), and a wording fix on the `bypass_projects` comment (brackets forbidden, scoped to skill routing; ADR-2090). Read from the diff and checked against the merged tree's gates (cargo, jest, validator); nothing it changes is a key, table or code path this record decides, so the decision and status axes are unchanged. Re-run: `git diff 97f298db5..2f15c531b -- agentbox.toml`.

## Re-verification — 2026-11-01 (`cc949bb79`)

Governed-path delta since `2f15c531b` is the RuVector Postgres credential custody change (ADR-2164 amendment 2), nothing else:

- `agentbox.toml`: the two `conninfo` URLs drop the `@@RUVECTOR_PG_PASSWORD@@` placeholder password, with their comments.
- `flake.nix`: removes the claude-flow config template (`claudeFlowConfigJson` and its `cp`) and the baked `RUVECTOR_PG_CONNINFO` image Env entry, and rewords one dream-engine supervisor comment.

Nothing this record decides is changed; its status axes are unchanged. Re-run: `git diff 2f15c531b..cc949bb79 -- agentbox.toml flake.nix`.

Re-verified 2026-11-05 at `3beca506c` for ADR-2177: no relay, allowlist or event-emission change.

Re-verified 2026-11-10 at `571c0ad43` (PR #45, ADR-2191, the Bend toolchain). Governed-path delta since `e2b49adfc`: `agentbox.toml` gains `[toolchains].bend = true`; `flake.nix` gains `bendLib` and `bendPackages`, one `++ bendPackages` in `allPackages` and one in the `toolchains` layer group, and `ENABLE_BEND` in the image environment. Every hunk is an addition apart from one re-wrapped line in the `toolchains` layer group. The change adds a gated language toolchain and no listener, published port, mount, volume, supervisor program, secret, identity, model route, vault path, registry entry or Nostr kind, and it alters no existing gate, so what this record decides is not touched. CI on that commit passed the flake evaluation on both architectures, config validation with the TUI round trip, the contract and adapter suites and the custody rehearsal. Re-run: `git diff e2b49adfc..571c0ad43 -- <verified_paths>`.

Re-verified 2026-11-11 at `237178730` (ADR-2192, ADR-2193, ADR-2194 at `04638a618`; ADR-2195 at this commit). Governed-path delta since `571c0ad43`: `agentbox.toml` gains `[skills.routing] scope = "all"` (ADR-2192) and `cad = false`, `cad_print = false` under `[skills.spatial_and_3d]` (ADR-2195); `flake.nix` gains `supervisordLauncher`, listed ahead of `pythonRuntimeEnv` in `pythonBasePackages` (ADR-2193: PID 1 is started by the runtime env's interpreter; the entrypoint's `exec supervisord` line is unchanged), `motionRenderPkg` in `skillToolPackages` (ADR-2194), and the CAD gate (ADR-2195): `cadLib`, `cadEnabled`, two gated additions to `spatialPackages`, a gated `[program:cad-engine]` block bound to `127.0.0.1:3245`, gated `/usr/share/fonts` links and `ENABLE_CAD` in the image environment. The changes add a routing scope setting, a launcher for PID 1, one Rust skill tool and a gated-off CAD feature. They add no published port, mount, volume, secret, identity, model route, vault path, registry entry or Nostr kind, and alter no existing gate, so what this record decides is not touched. Run on this commit in the container: the configuration jest suites (294 passed), `skill-lint`, `skill-count-check`, the manifest validator, the egress register check, the secret inventory, the crate licensing check, the role-isolation and runtime-contract shell tests, `python-runtime-path` and `cad-launcher`. The flake was NOT evaluated (no Nix in the container) and no image has been built from it. The decision and status axes are unchanged. Re-run: `git diff 571c0ad43..237178730 -- <verified_paths>`.

Re-verified 2026-11-11 at `1e7d1d2b2`. Governed-path delta since `237178730`: `agentbox.toml` only, where `[skills.spatial_and_3d]` `cad` and `cad_print` go from `false` to `true` (ADR-2195, operator's decision) and their comment is reworded. No other key changes. The gated additions this turns on are the ones the previous note describes as gated off: the CAD launcher, wheelhouse and Xvfb in `spatialPackages`, `[program:cad-engine]`, the `/usr/share/fonts` links and, for `cad_print`, OrcaSlicer. None has been evaluated or built. The manifest validator and `tests/config/cad-launcher.test.sh` (35) pass on this commit.

Re-verified 2026-11-11 at `a1d16473e` (skill-estate audit). Governed-path delta since `1e7d1d2b2`: `agentbox.toml` sets `[system_one.consumers].skill_intent = false` (it doubled each routed turn's input for a blind pick that was never adopted; identical picks on the 86 labelled cases at half the cost) and rewords one comment under `[skills.routing]` (the hook is registered with an 8 s timeout); no other key changes. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint and its self-test, skill-count, routing-table, the manifest validator, the router jest suites (104) and configuration jest (301), corpus and parity tests (the corpus's baked-versus-repo comparison fails in this container until the next rebuild carries the new descriptions; CI has no baked tree and skips it). The decision and status axes are unchanged.

Re-verified 2026-11-11 at `924f4282a` (ADR-2196). Governed-path delta since `a1d16473e`: `agentbox.toml` rewords the `[skills.routing].label_log` comment to record that EXP-B8 is over (the key was already `false`); no key changes; `flake.nix` adds `semgrep`, `gitleaks`, `trivy` and `jujutsu` to the ungated `basePackages`; removes `codexMcpPkg`, its `npmServicePackages` entry and its copy into the openai-codex skill folder (the codex CLI, `toolchains.codex` and the codex-plugin-cc payload are unchanged); and gives `[program:podcast-cron]`'s `environment=` PATH util-linux and `vaultPackages` via `lib.makeBinPath`. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (124), skill-count, routing-table, the manifest validator, router and configuration jest, the corpus test (its baked-versus-repo comparison fails in-container until the next rebuild), and the agentbox-manifest and podcast-ingest cargo tests. The Nix changes are not evaluated or built. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `0ed05167b` (ADR-2196, removal of the dead `skills.browser.playwright` switch). Governed-path delta since `924f4282a`: `agentbox.toml` removes `[skills.browser].playwright` and its comment (the key was `false` and drove no skill); `flake.nix` drops `playwright` from the security-exception filter and `ENABLE_PLAYWRIGHT` from the image environment (the playwright skill is gone and local browsers are forbidden here). No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator, manifest catalogue, configuration jest (301), agentbox-manifest cargo tests (235), skill lint (124). The flake edits are two whole-line deletions, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `f475e0b8e` (ADR-2196, removal of the dead `skills.browser.qe_browser` switch). Governed-path delta since `0ed05167b`: `agentbox.toml` removes `[skills.browser].qe_browser`; `flake.nix` drops `ENABLE_QE_BROWSER` from the image environment (nothing read it). No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator (live and default manifests), manifest catalogue, configuration jest (301), the TUI non-interactive validation (5), agentbox-manifest cargo tests (235). The flake edit is one whole-line deletion, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `2c4b365b4` (ADR-2196, second pass). Governed-path delta since `f475e0b8e`: `flake.nix` puts `torch-bin` and `torchvision-bin` inside `pythonRuntimeEnv` behind `[skills.data_science].pytorch` (replacing a bare, unimportable package), adds `openssl.bin`, `gdal`, `pngquant`, `bun` and `manim` to `basePackages`, `trunk`, `cargo-leptos`, `leptosfmt` and `rust-analyzer` to `wasmPackages`, `arnisPkg` (lib/arnis.nix, pinned v3.4.0) to `skillToolPackages`, and drops the lichtfeld comment from the GPU-wrap list. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (123), skill-count, routing-table, manifest validator and catalogue, configuration jest (301), corpus and parity tests (the baked-versus-repo comparison fails in-container until the rebuild), system-one-eval. arnis's source hash was reproduced independently with scripts/nar-hash.py, which also reproduces the pinned StatCraft hash. The Nix is not evaluated or built. The decision and status axes are unchanged.

## Scoped source check — 2026-11-16

The only change to this record's governed paths since its previous `verified_commit` is `25f751250` plus `e188960d9` (a `flake.nix` PATH edit for the same leg) (the diagram-review audit leg: `[diagram_review]` keys `gemini_*` renamed `audit_*` with aliases, `producer_family` added, system-manifest and setup-seed text, a supervisor comment; ADR-2131 amendment of the same date). Checked mechanically: nothing else touched these paths in between. The change does not concern this record's decision, and its claims were not otherwise re-read. Decision and status axes are unchanged.

**Amendment (2026-11-17).** The Node relay consumer now enforces deny-all on an empty allowlist. The Decision says an empty allowlist drops every inbound event. The Rust admission work recorded above (`services/nostr-pod-bridge/src/admission.rs`) already did, but the Node `RelayConsumer` that `management-api/server.js` builds (`:1452-1455`) did not: its allowlist case read `this._allowedPubkeys.size === 0 || ...`, so an empty list admitted every author, and the supervised management-api process was not given a list (`AGENTBOX_RELAY_ALLOWED_PUBKEYS` was not in its `environment=` line, so the consumer ran with `[]` unless something outside the image set it). On main at `8c895455a` both halves are closed. `mcp/nostr-bridge/relay-consumer.js:773-777` fails closed (an empty or unset allowlist admits nobody; widening needs the explicit `open` or `signed-only` policy) and `:161-167` logs `relay-ingress-allowlist-empty` once at construction. `flake.nix:2882` passes `AGENTBOX_RELAY_ALLOWED_PUBKEYS="${relayAllowedPubkeysCsv}"` to the management API, the same build-baked list (`flake.nix:2064-2066`, from `[sovereign_mesh.relay].allowed_pubkeys`, `agentbox.toml:156`, non-empty on main) that the relay bridge already receives as `AGENTBOX_ALLOWED_PUBKEYS` (`flake.nix:2966`). Behaviour change for the consumer: it now admits only the listed authors, where before it admitted all. The Decision text stands unedited; the Node consumer now matches it. `implementation_status` stays `partial` (the publisher key split is still pending) and `activation_status` is unchanged: the running management API has not been rebuilt or restarted on this commit. Test: `NODE_PATH=<primary checkout>/node_modules node --test tests/sovereign/relay-consumer-allowlist.test.cjs` gave 5 pass, 0 fail (without `ws` on the path the file cannot load).

## Scoped SystemScape mount review — 2026-11-18

Reviewed at `de01d60a408b9eb057a3b6257aabd9f764671c94`; governed deltas: flake.nix.
The rollout adds only the read-only SystemScape settings mount and its boot-time
link, plus the 0.4.0 package pin and exact upstream lock. No published port,
credential, identity, role or adapter authority changes. Package tests (49),
hosts-layer checks (8), actual boot-block fixture and persistent-volume checks
passed. Production mount acceptance remains a separate deployment check;
this source stamp does not promote this record's status axes.

## Re-verification — 2026-11-20 at `f6a87328266381a2f2f1bf6ddf7050ebd72eda49`

Governed delta: `flake.nix` changed in one line, `:3169`: the `[program:nip98-proxy]` supervisor `environment=` gains `NIP98_PROXY_REQUIRE_CONFIG="1"` (W3-05, ADR-2210). One line replaces one line, so no `flake.nix` citation moves, and nothing else in the file changed. This record makes no claim about the proxy's supervisor environment or its config projection. The Decision is unchanged and no claim of this record is falsified by the JOURNAL-LOCK (ADR-2211), W3-05 (ADR-2210) or Podkey-policy (ADR-2212) merges. Commands run: `git diff 2ebc3859c..f6a873282 -- agentbox.toml flake.nix`. Re-run the diff to reproduce.

## Re-verification — 2026-11-20 at `0913d5458837d8c4d1fa4b5b3e52b70e7975cb5a` (closeout branch)

Governed delta: `flake.nix` changed only in a comment in the generated compose file's header (R-025, the optional `claude-zai` sidecar, `:4164-4169`): comment text, one line longer, so `flake.nix` lines after `:4165` move by +1. No program, port, mount, environment value or derivation changes. Citations in this record to lines after these points are as of their own commit and are not renumbered. Commands run on this commit: `git diff 6a73c5a73..0913d5458 -- <the paths above>` read in full; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified.

## Re-verification — 2026-11-21 at `aa6c38322068d21b39515feeecc128434612051e` (lost beema key)

Tripped by `fix/beema-key`, which revokes one publisher: the operator's lost older beema key `cd37af94…` leaves the static allowlist, and `b41654017f…` (the operator's NIP-07 signer) is relabelled as beema. The decision holds at that commit: `ingress_policy = "allowlist"` (`agentbox.toml:150`), the `[sovereign_mesh.relay]` `allowed_pubkeys` list is static and non-empty (5 entries, `:156`), `agent_event_auth = "nip98"` (`:185`), and the list is still baked at build by `relayAllowedPubkeysCsv` (`flake.nix:2079`). This is the build-baked revocation the Consequences describe: it takes effect at the next image rebuild. Commands: `git show aa6c38322:agentbox.toml | grep -n 'ingress_policy\|allowed_pubkeys\|agent_event_auth'`, `git show aa6c38322:flake.nix | grep -n relayAllowedPubkeysCsv`; `cargo test` in `services/agentbox-manifest` passes.

## ADR-2214 drift check — 2026-11-22

Compared every governed path changed by `fc95b3877` (ADR-2214). Those changes
move `/home/devuser/.gemini` from a tmpfs to the named volume `agentbox-
antigravity-state`, set `[providers.gemini].auth_mode = "oauth"`, add `gemini`
to the OAuth-capable providers, export `AGENTBOX_ANTIGRAVITY_AUTH_MODE` to the
Antigravity consultant, and correct comments and docs. No value, authority,
boundary or runtime behaviour governed by this decision changes. This is source
verification, not activation.

## Comment-drift check — 2026-11-23 at `469e55367`

Governed delta: `agentbox.toml` changed only in the comment above `[sidechain.dreamlab-txbt4]` (`:2042-2043`): "Off until the lead starts it" becomes "On since 2026-10-03", which matches `enabled = true` and the baked `autostart=true` producer, mirror and faucet programs. It is line-count neutral, so no `agentbox.toml:NNNN` citation moves, and no key or value changes. No decision, status axis or claim of this record is affected. Run: `git diff 59b1aca1c..469e55367 -- <governed paths>` read in full; the agentbox-manifest crate passes `cargo test` and `cargo clippy --all-targets -- -D warnings`, and `scripts/agentbox-config-validate.sh agentbox.toml` reports the manifest valid.

## Re-verification — 2026-11-23 (2) at `538c223973ee1aa1fb18a7521b5ea91d3e9535ac`

Governed delta since `469e55367`: `agentbox.toml`, `flake.nix`. The delta is the poker house seat's optional operator alert (`e59b51980`), plus the seat binary pin (`538c22397`, `lib/poker-citizen.nix`, not a path this record governs). `agentbox.toml` gains one commented-out `# alert_pubkey = ""` line under `[poker_citizen]` (`:2098`); no key or value changes, and lines after `:2095` sit one lower (`role_isolation = false` is now `:2616`, was `:2615`); `flake.nix` gains `pokerCitizenAlert` (`:473`) and the per-seat `alertPubkey` (`:489`), each `unplaceheld (… or "")`, and appends `POKER_CITIZEN_ALERT_PUBKEY` to the `[program:poker-citizen]` and `[program:poker-citizen-<name>]` environment lines only when the value is non-empty (`:3434`, `:3449`); lines after `:468` sit three lower and lines after `:486` four lower. Every hunk is additive: one optional key under `[poker_citizen]` and `[poker_citizen.<name>]` and one environment projection; the seat opens no listener and adds no program, port, mount, volume or manifest gate. Nothing this record decides (Relay ingress is allowlist-only with no fallback and no auto-add) reads `alert_pubkey` or `POKER_CITIZEN_ALERT_PUBKEY`. Review trigger: not fired.

Judged from `git diff 469e55367..538c22397 -- agentbox.toml flake.nix`, the hunks read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Re-verification — 2026-11-25 at `baad4cdc100777f84f09edce22698fb9573858b9`

Governed delta since `538c22397`: `agentbox.toml` only, one line. `d6b019afb` sets `[features.jev_compaction].cache_warm` from `"compact"` to `"off"` (`agentbox.toml:809`): an idle session near prompt-cache expiry is no longer compacted; threshold compaction (`compact_at_percent`, `compact_at_tokens`) and `enabled = true` (`:802`) are unchanged. The hunk is line-count neutral, so no `agentbox.toml:NNNN` citation moves.

This record decides that relay ingress is allowlist-only, with no fallback and no auto-add. The `[relay]` ingress keys it cites (`:138`-`:189`) sit above the changed line and are byte-identical; nothing in `[features.jev_compaction]` reads or writes relay policy. Claim still true.

Checked with `git diff 538c22397..baad4cdc1 -- <verified_paths>` (the one hunk above), a search of this record for `cache_warm`, cache-warm, prompt-cache and idle-compaction claims (none), `scripts/agentbox-config-validate.sh agentbox.toml` (valid, 6 advisory warnings) and `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Re-verification — 2026-11-27 at `b8240a223a8d61a1aecd3df139f0636e3a9f42aa`

Governed delta since `0b8d2b188`: `agentbox.toml` only, one line. `b8240a223` sets `[features.jev_compaction].fallback` from `"rules"` to `"summary"` and extends that line's comment (`agentbox.toml:824`): a compaction that cannot get under the trigger now hands over to Claude Code's built-in summary instead of being installed. The same commit repins factrail to 0.1.3 in `lib/factrail.nix`, which is not a governed path of this record. The hunk is line-count neutral, so no `agentbox.toml:NNNN` citation moves.

This record decides: Relay ingress is allowlist-only with no fallback and no auto-add. `fallback` under `[features.jev_compaction]` is read only by the factrail projection in `config/entrypoint-unified.sh`; nothing this record decides reads it, and this record makes no claim about the compaction fallback. Claim still true.

Checked with `git diff 0b8d2b188..b8240a223 -- <verified_paths>` (the one hunk above), a search of this record for claims about the compaction `fallback` (none), `scripts/agentbox-config-validate.sh agentbox.toml` (valid, 6 advisory warnings) and `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Scoped VNC-credential re-verification — 2026-12-03

The diff to `fcace4555` (ADR-2040 follow-on) touches this record's governed paths as follows. `flake.nix` changes only two supervisor command lines: `[program:xvnc]` swaps `-SecurityTypes None` for `-SecurityTypes VncAuth -PasswordFile /home/devuser/.local/share/vnc/passwd`, and `[program:x11vnc]` swaps `-nopw` for `-passwdfile /home/devuser/.local/share/vnc/password`. `tests/config/vnc-credential.test.sh` (12 checks), `tests/security/check-listeners.test.mjs` (15) and the role-isolation supervisor and secrets-delivery contracts pass. Only this change was re-verified; existing decision, implementation and activation claims are retained, not promoted.

## Scoped derived-writer resume verification — 2026-12-03

Reviewed the governed delta through `19d3a02451c316b3e96424c251f615ed752740f4`: `agentbox.toml`. `[memory_learning].aggregate_sweep` and `pattern_distillation` return from `false` to `true` now that the ADR-2228 vocabulary rewrite is applied, and the comment above them is replaced; no other key changes. Nothing this record governs (ADR-2012 — Relay ingress is allowlist-only with no fallback and no auto-add) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped JunkieJarvis-investigation verification — 2026-12-04

Reviewed the governed delta through `7903ea59bcda09fa6bf8387434bc87baabd5913d`: `agentbox.toml` adds one flat key, `[sovereign_mesh].junkiejarvis_investigate = true`, with its comment, directly after `junkiejarvis_clarify_before_acting`; no other key changes. The key gates the JunkieJarvis problem investigator (ADR-2088 amendment) and fails closed. Nothing this record governs (Relay ingress is allowlist-only with no fallback and no auto-add) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped qwen4 model-id verification — 2026-12-04

Reviewed the governed delta through `9516b9cb30ead73da53f83f4848dd89c1e0d04e3`: `agentbox.toml` changes three model ids from Qwen3.8 names to `qwen4-35b-a3b` (`[skills.ontology.condense].model`, the Loom rung of the `diagram-polish` route, `[poker_coach].model`); no key is added or removed. The Loom now serves Qwen4-35B-A3B and its façade answers any model name, so these are naming changes behind the model-swap door. Nothing this record governs (Relay ingress is allowlist-only with no fallback and no auto-add) changes meaning; the decision holds. Activation is not claimed by this source check.
