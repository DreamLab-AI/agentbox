---
id: ADR-2020
title: Optional capabilities are manifest-gated and byte-identical-when-off; execution-gated tools are spend-capped and never auto-routed
date: 2026-08-31
decision_status: accepted
implementation_status: partial
activation_status: live
supersedes: []
superseded_by: []
verified_commit: 9516b9cb30ead73da53f83f4848dd89c1e0d04e3
verified_paths: [agentbox.toml, skills/tree-search-coder/SKILL.md, services/agentbox-ops/src/bin/tree-search-cap.rs]
owner: jjohare
review_trigger: any new optional skill/feature block added to agentbox.toml, or any change to the tree-search-coder spend/route posture
repo: agentbox
domain: GOVERNANCE-capabilities
lineage: legacy ADR-039 (system-manifest apply-class catalogue), ADR-020 (ACI MCP + execution-gated tree-search, Surface 2 spend/route posture); manifest mechanism in BASELINE-container ADR-2003
---

# ADR-2020 — Optional capabilities are manifest-gated and byte-identical-when-off; execution-gated tools are spend-capped and never auto-routed

## Scoped manifest re-verification — 2026-12-03

Compared with `263a41bce`, the parsed manifest changes only
`memory_learning.aggregate_sweep` and `pattern_distillation` from true to false
for the owner-approved ADR-2228 maintenance pause. All other manifest values
are identical; this record's mechanism and existing acceptance/activation claims
are unchanged. Schema validation and the temporary maintenance/endpoint/backfill
guards pass. This is source-scope evidence, not a new runtime acceptance event.

## Scoped faucet-asset verification — 2026-12-01

Reviewed the governed delta through `1ec021d9a73993a51e12b4db891256e1487061a6`: `agentbox.toml`. `[sidechain.<name>]` gains `faucet_asset` and `faucet_units`, projected as `SIDESTR_FAUCET_ASSET` / `SIDESTR_FAUCET_UNITS` into that chain's faucet program, and `sidestr:dreamlab-txbt4` now grants BLAKES7 beside its sats. Nothing this record governs (Optional capabilities are manifest-gated and byte-identical-when-off; execution-gated tools are spend-capped and never auto-routed) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped forum-v2 relay verification — 2026-12-01

Reviewed the governed delta through `9588fda5997abaf3224c73428852fa9c5860b363`: `agentbox.toml`. The change repoints every forum consumer from the retired v1 workers to the v2 workers (`forum_relay_url`, `forum_auth_api`, the governance and poker relay values, code defaults, identity-port relay allow-lists), adds the `check-no-v1-forum-endpoints` invariant and corrects the JunkieJarvis start-up log's brain label. Nothing this record governs (ADR-2020 — Optional capabilities are manifest-gated and byte-identical-when-off; execution-gated tools are spend-capped and never auto-routed) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped source and deployment checks — 2026-11-29

Reviewed the governed-path delta through `7b610b630f256ae673c3d950d04690781fdcdd2a`: `agentbox.toml`.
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

Reviewed at `9ce9c2c2cd3be8e339139c7786657b5c3d158bc5`. Only agentbox.toml changed: it disables local QGIS and CAD printing, retains their parent capabilities, adds memory accounting switches and updates Gemini configuration. The tree-search skill and Rust spend-cap implementation are unchanged; no automatic route is added. Catalogue validation passes with the existing omission baseline. This does not prove disabled-image byte identity; partial implementation is retained.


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

The factrail landing (ADR-2121, `b7fc2b0e5` + `caab741c6`) touched governed paths without touching this decision: `agentbox.toml` changes only inside `[features.jev_compaction]` (comments, `min_reduction_ratio` removed, five new keys). No hunk falls in code this record governs, so its claims and status axes stand unchanged.

## Re-verification — 2026-10-01 (dependency refresh)

No capability gate is newly enabled by this refresh. Updated AQE and built-in ComfyUI locks remain for disabled gates. Nix/package gates are preserved, manifest validation passes and all 73 catalogue paths resolve (16 existing advisory omissions remain).
Source anchor: `bce906199`. Existing status axes and deferred
work remain unchanged; this source/test receipt is not a new activation claim.

## Context

## Re-verification — 2026-09-30 (interim sidechain supervision)

Reviewed the new sidechain gate: enabled dominates mirror/faucet; faucet gates both its standalone Nix package and supervisor block. Setup defaults are off. Catalogue regression tests prove parent-off wins; manifest validation and Nix build pass. Shared JS/runtime dependencies remain shared, not a zero-footprint claim.
Source anchor: `d0fa1b80b`. Existing status axes and deferred work are unchanged;
this scoped source/test receipt does not assert a new running-image activation.

### Original context

The box ships a growing set of optional capabilities (`code_interpreter`,
`codeact`, `aci_shell`, `tree_search_coder`, `dream_machine`, …). Two forces:
an operator must be able to turn any of them off and get a provably clean
runtime; and execution-gated tools that spend money or fan out N candidates
must not silently drain budget or be reached by automatic routing. Prior art:
the system-manifest apply-class catalogue (ADR-039) and the Surface-2 spend/route
posture from the ACI/tree-search work (ADR-020).

## Decision

Every optional capability is gated by an `agentbox.toml` block that gates **both**
the Nix package set and the supervisor block, each carrying a system-manifest
apply-class. A disabled gate is intended to omit its executable package and supervised process.
Instructional files are still copied with the skills tree; byte identity and zero
footprint require separate build evidence. The
N-candidate execution-gated `tree_search_coder` additionally requires an enforced
per-invocation `spend_cap_usd` plus `max_candidates`/`per_branch_timeout_s`
ceilings, and is **never wired into automatic routing** — it is explicitly
invoked only. The governing invariants live in
`docs/GOVERNANCE-capabilities.md`.

## Consequences

- Turning a capability off is a one-line `enabled = false` edit with a defined
  apply-class, and the operator can trust the off-state is footprint-free.
- Explicit routing and a spend cap are required policy, and the cap is now an
  enforced runtime limiter: every branch must be admitted by `tree-search-cap
  reserve` before dispatch and settled after (`services/agentbox-ops/src/bin/tree-search-cap.rs`).
  Absence of every automatic route is still established by the skill's own
  declaration, not by a mechanism.
- Cost: activation of a gate requires an image rebuild (nix-baked package +
  supervisord), so toggling is not hot; and the byte-identical-when-off
  guarantee must be re-checked whenever a new gate is added.

## Verification

At `cbe7335b9`, `agentbox.toml`: `[skills.code_interpreter]` (:535),
`[skills.codeact]` (:551), `[skills.aci_shell]` (:579),
`[skills.tree_search_coder]` (:621) carrying `max_candidates = 5`,
`per_branch_timeout_s = 60`, `spend_cap_usd = 0.50` and the inline comment
"explicitly invoked, never auto-routed" (:624), and `[dream_machine]` (:1560).
`skills/tree-search-coder/SKILL.md` frontmatter is orchestration-only and states
"NEVER auto-routed; only ever invoked explicitly". Manifest apply-class mechanism
defined in ADR-2003.

**2026-09-05 re-verified at 08e817f39.** Governed paths changed by `385027e71` (explicit gate declarations in `agentbox.toml`) and `205d370ba` (the `tree-search-cap` limiter), which rewrote `skills/tree-search-coder/SKILL.md` from an advisory cap to an enforced one. The decision still holds and is now backed by a mechanism. Re-checked at HEAD: `agentbox.toml:534` `[skills.code_interpreter]`, `:550` `[skills.codeact]`, `:578` `[skills.aci_shell]`, `:620` `[skills.tree_search_coder]` with `max_candidates = 5` (`:625`), `per_branch_timeout_s = 60` (`:626`), `spend_cap_usd = 0.50` (`:627`) and the "invoked, never auto-routed" comment at `:623`; `[dream_machine]` at `:1668` (the previously cited `:1560` has drifted, as have all four skill-block line numbers). `skills/tree-search-coder/SKILL.md:9` still states "NEVER auto-routed; only ever invoked explicitly". **Record correction made by this pass:** the Consequences bullet claimed "the inspected orchestration-only skill does not establish a runtime limiter". A limiter now exists — `services/agentbox-ops/src/bin/tree-search-cap.rs` requires `reserve` before every branch dispatch and `settle` after, refusing with `EXIT_REFUSED = 3` (`:32`) on spend, candidate count or wall clock, holding each reservation under a file lock so concurrent branches cannot jointly exceed the cap — so that bullet has been corrected in place and `tree-search-cap.rs` added to `verified_paths` as the file the enforcement claim now depends on. `implementation_status` stays `partial`: the byte-identical-when-off guarantee still has no build evidence, and no automatic-route absence proof exists beyond the skill's own declaration. Commands: `git diff 89301ec7..HEAD -- agentbox.toml skills/tree-search-coder/SKILL.md`, `grep -n '^\[skills\.' agentbox.toml`, `grep -n 'EXIT_REFUSED\|reserve' services/agentbox-ops/src/bin/tree-search-cap.rs`.

## Closeout extension — 2026-09-04

CP-01/07/08. Owner remains jjohare with capability/runtime maintainers. Tree-search is an orchestration-only skill; the named cap fields were not found consumed by a limiter in the inspected runtime paths. The flake copies the skills tree independently of per-capability execution gates.

Implementation status changes to partial for the broader guarantee; existing conventions and manifest policy remain accepted. **Acceptance condition:** Prove package/process/registration/execution off-states independently and bind them to build/runtime identity. Exercise the real executor with concurrent and in-flight cost reservations, candidate/time limits and explicit invocation checks. Reopen on lint, registry, build, routing or executor changes. See the [capability review](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/capability-instructions-and-enforcement.md) and [source/fixture receipt](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/evidence/skill-lint-probes.json). No provider, model orchestration or image rebuild ran.

## Acceptance progress — 2026-09-05

- **Implemented**
  - The declared cap fields are now consumed by an enforced limiter: `agentbox_ops::cost_cap` (`services/agentbox-ops/src/cost_cap/mod.rs` + `ledger.rs`), exposed as the `tree-search-cap` binary (`reserve` | `settle` | `status` | `reset` | `config`).
  - **Why Rust, not JS.** No JS dispatcher routes tree-search — `management-api/` and `mcp/servers/` contain no invocation path for it (only `scripts/agentbox-config-validate.js`'s W051/W052 *validation* and `management-api/lib/system-manifest.js`'s gate catalogue). The skill is orchestration-only and runs as a sequence of short-lived tool calls, so the enforcement boundary is a callable limiter with durable, lock-guarded state; that belongs in `services/agentbox-ops`, beside the existing `token_audit` cost accounting it sits alongside rather than duplicating (`token_audit` reports historical transcript spend; `cost_cap` gates prospective spend).
  - **Reserve before dispatch, settle after.** A branch's estimated cost is held against the run's budget for its whole lifetime, so concurrent and in-flight reservations cannot jointly exceed `spend_cap_usd`. `settle` releases the hold on **both** the success and the failure path; a double settle is refused as `unknown_reservation`. An unsettled hold expires at `per_branch_timeout_s` and is charged its **full estimate**, so a crashed branch can never hand back budget it may have spent.
  - **Concurrency safety.** Every check-and-admit is a read-modify-write of the JSON ledger performed while holding an exclusive `flock` (rustix) — one atomic step across threads *and* processes, never a read-then-write.
  - **All three declared ceilings enforced**, plus the manifest gate itself: `spend_cap_usd`, `max_candidates` (only granted reservations consume a slot), `per_branch_timeout_s` (`guard_branch` mid-branch and expiry at `reserve`), and `enabled = false` → every reservation refused. Refusals are typed (`spend_cap_exceeded`, `candidate_limit_exceeded`, `branch_timeout`, `capability_disabled`, …) and exit `3`.
  - **Documented default.** An absent block or field falls back to `spend_cap_usd = 0.50`, `max_candidates = 5`, `per_branch_timeout_s = 60`, with the inferred field named in `CapConfig.defaulted`. There is no unlimited mode — an absent cap is 0.50 USD, never infinity.
  - **Skill wired to the limiter.** `skills/tree-search-coder/SKILL.md` and `references/algorithm.md` §Enforced cost cap make reserve-before-dispatch and settle-after-completion mandatory steps of the algorithm; `references/exemplars.md` exemplar 3 now shows the limiter's refusal payload instead of an agent-side cost check.
- **Tests and results**
  - `cargo test -p agentbox-ops --offline` → **157 passed, 0 failed** (lib) plus 1 doc-test, including 17 `cost_cap` cases: under-cap succeeds; single over-cap refused; exactly-at-cap admitted and the next cent refused; in-flight holds block a second branch; release on both success and failure paths; double settle refused; **8 concurrent threads at 0.20 against a 0.50 cap admit exactly 2**; 12 threads at 0.15 against 1.00 admit exactly 6; candidate ceiling enforced independently of spend; per-branch wall clock enforced; abandoned reservation expires and is charged at estimate; overrun actual cost tightens remaining budget; disabled capability refuses; negative/non-finite amounts refused; runs accounted independently; the real `agentbox.toml` still declares an enforceable cap.
  - `bash tests/capability/tree-search-cap.test.sh` → **13 passed, 0 failed** — the cross-**process** contract, which is what the real dispatch path looks like: **10 concurrent `tree-search-cap reserve --estimate 0.20` processes against a 0.50 cap admit exactly 2 and refuse 8 with exit 3**, outstanding holds measured at 0.40 ≤ cap; failure-path release; the 6th candidate refused at `max_candidates = 5`; an absent manifest block enforcing the documented 0.50 default; a disabled gate refusing.
- **Receipts** — `docs/estate-closeout/2026-09-05/adr-2020-cost-cap.json`
- **Remaining** — the other half of this ADR is untouched: byte-identical-when-off / zero-footprint build evidence for a disabled gate's package and supervised process, bound to build and runtime identity, still needs an image rebuild to establish. The never-auto-routed property remains an instruction in the skill description and routing tables, not a mechanical block. No provider, model orchestration or image rebuild ran.
- **Governed paths changed** — `services/agentbox-ops/src/cost_cap/{mod.rs,ledger.rs,mod_tests.rs}` (new), `services/agentbox-ops/src/bin/tree-search-cap.rs` (new), `services/agentbox-ops/src/lib.rs`, `services/agentbox-ops/Cargo.toml` (new bin target + `toml` dependency), `tests/capability/tree-search-cap.test.sh` (new), `skills/tree-search-coder/SKILL.md`, `skills/tree-search-coder/references/{algorithm.md,exemplars.md}`, `docs/estate-closeout/2026-09-05/adr-2020-cost-cap.json` (new).

### Re-verification 2026-09-05

Re-verified at `verified_commit` 89301ec7c911eab270c00a0cf81596d0d4f15535, on the
uncommitted working tree above that SHA; re-run at the landing commit. The
staleness was `agentbox.toml` drift, so the manifest half is what was re-checked.
`verified_paths` is emptied for the landing commit to repopulate.

- **The spend cap is still declared and enforceable.** `agentbox.toml:620-627`
  `[skills.tree_search_coder]` reads `enabled = true`, `max_candidates = 5`,
  `per_branch_timeout_s = 60`, `spend_cap_usd = 0.50` — unchanged in value from the
  previous verification, so the cross-process contract test's assumption still holds.
- **Never-auto-routed is still declaration, not mechanism.** The comment at
  `agentbox.toml:621-623` states "Slow path — explicitly invoked, never
  auto-routed"; enforcement remains the skill description plus routing tables. That
  is unchanged and is still the weaker half of this ADR's Invariant.
- **Manifest-gate breadth.** 21 `[skills.*]` blocks now exist in `agentbox.toml`.
  Each is a boot gate; none of them carries build-time off-state evidence.
- **Validator coverage confirmed.** `scripts/agentbox-config-validate.js:1283-1350`
  enforces this ADR's posture at config time: `E052` (`:1329`) requires
  `code_interpreter.enabled` when `tree_search_coder.enabled`, `W051` (`:1336`)
  warns above `max_candidates = 5`, `W052` (`:1340-1341`) treats an absent or zero
  `spend_cap_usd` as a hard-error advisory — "the tree-search skill has no
  default-unlimited mode". Note a pre-existing defect found while re-verifying: the
  code `E052` is used twice in this validator for two unrelated rules — the
  tree-search dependency at `:1329` and an SRI-hash format check at `:1103`. Not
  fixed here; recorded so a future reader is not misled by a duplicate code.

`implementation_status` stays `partial` for the reason already recorded: the
byte-identical-when-off half still needs an image rebuild to establish package and
supervised-process absence for a disabled gate. Diagram AB-15.1 carries that as a
`DIVERGENCE:` note rather than asserting the property holds.

## Landing re-verification — 2026-09-05 (ddd1f1ec8)

Governed paths changed in the landing commit: agentbox.toml: a new `[skills.podcast_ingest]` section (ADR-2057) only; every section this record governs is untouched, which is this decision applied (a formerly ungated program now has a manifest gate and a catalogue entry, 60 gate paths resolve). Decision unaffected; `verified_commit` moved to the landing commit.

## Landing re-verification — 2026-09-06 (796d85fcf)

Governed paths changed in the Wave 3 landing commit: agentbox.toml. The changes are the ones recorded by the Wave 3 records landed in that commit (ADR-2061, 2064, 2065, 2066, 2068, 2069, 2070, 2072, the proposed 2071/2073–2078) and the ADR-2018 recall diagnosis; none alters this record's decision. Gates at the landing commit: management-api 81 suites / 1290 tests, exposure gate PASS, catalogue 60 paths, config validation clean. `verified_commit` moved to the landing commit.

### 2026-09-07 documentation and workflow pin re-verification

The governed manifest diff at `7bf2382c031d696b0b2f5eb466f7e6615c88cc2c`
adds only two comments distinguishing the consultant wire alias from the documented
weight variant. The invariants workflow replaces action version tags with exact
commit pins and retains the same checks. Neither diff changes this decision’s
runtime behaviour; existing implementation and activation qualifications remain.

**2026-09-07 re-verified at `ee742ade5`.** Governed paths changed by `ee742ade5` (ADR-2082 orchestration proxy): agentbox.toml. The changes are additive — two new `[integrations.ruvector_external]` keys, their entrypoint env projection, one catalogue entry and two schema properties — and touch none of the sections this record governs; the decision and its invariant hold unchanged. Re-verified by `git diff 7bf2382c0..ee742ade5 -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-09-21 (`b680a7aeef604276af73e00e1eb5156f379530ae`)

Tripped by `agentbox.toml`; `skills/tree-search-coder/SKILL.md` and `services/agentbox-ops/src/bin/tree-search-cap.rs` are unchanged. The tree-search posture is intact at `HEAD` (`agentbox.toml:707-714`): `enabled = true` with the "explicitly invoked, never auto-routed" comment, `spend_cap_usd = 0.50`, `max_candidates = 5`, `per_branch_timeout_s = 60`. The blocks added since the previous anchor are themselves manifest-gated with an off path — `[features.jev_compaction]` (uninstalls the plugin and deletes the env key when off, `config/entrypoint-unified.sh:2083-2148`) and `[skills.routing]` (de-registers the hook when `router = "table"` or `hook = false`, `:2065-2078`) — so the gating law held for the new capabilities rather than being bypassed by them. `node scripts/agentbox-config-validate.js agentbox.toml` at `HEAD` → valid, 5 advisory warnings, no errors. Claim STILL TRUE.

## Re-verification — 2026-09-21 (`e57156a8ff72a4b84145b7de1d67d8d0c79fd41d`)

Tripped by `agentbox.toml` (`b680a7ae`, ADR-2094); `skills/tree-search-coder/SKILL.md` and `services/agentbox-ops/src/bin/tree-search-cap.rs` are unchanged since the previous anchor, so the `tree_search_coder` clauses stand untouched (re-read at HEAD: `max_candidates`, `per_branch_timeout_s`, `spend_cap_usd` and the "invoked, never auto-routed" comment are all present).

The diff adds a new capability, which makes this record the one being *tested* rather than merely disturbed. `[features.sovereign_system_one]` is gated, defaults `enabled = false`, and carries a `system-manifest.js` catalogue entry (`management-api/lib/system-manifest.js:215`, id `sovereign-system-one`, gate `features.sovereign_system_one`) with `apply_class: 'boot'` — which is the honest class: the consumer projection is an entrypoint re-read, and the record's own summary separates it from the REBUILD-class sidecar lifecycle. So the decision's procedural requirement was met by the new gate rather than bypassed.

**One caveat recorded honestly, not papered over.** The entrypoint emits `$_SSO_EXPORTS` unquoted into the expanding heredoc that generates `runtime-env.sh` (`config/entrypoint-unified.sh:2722`). With the gate off that variable is empty, so the *exported environment* is byte-identical to the pre-2094 state — every consumer resolves exactly what it did before — but the generated *file* gains three comment lines and one blank line. This is the same shape already in place for `$_MRN_EXPORTS` (ADR-2080) two dozen lines above, so it is an established pattern rather than a new departure, and it is inert. It is noted here because this record's Consequences explicitly say the byte-identical-when-off guarantee "must be re-checked whenever a new gate is added" — this is that re-check, and its result is: identical in effect, not identical in bytes, for the generated env file. `implementation_status` stays `partial` for the reason already recorded: that guarantee still has no build evidence.

Commands: `git diff b680a7ae..HEAD -- agentbox.toml skills/tree-search-coder/SKILL.md services/agentbox-ops/src/bin/tree-search-cap.rs`; `node scripts/agentbox-config-validate.js agentbox.toml` → `agentbox manifest valid (5 advisory warnings)`, none of them new. Claim STILL TRUE.

**2026-09-21 re-verified at `ab785f08c`.** Governed paths changed by the ADR-2105 kind move: agentbox.toml. The change is a kind-number relocation (colloquy 38100-38105 to 38410-38415, settlement 38110-38115 to 38420-38425) plus six numbers appended to `[sovereign_mesh.relay].allowed_kinds` and a comment above it; it touches no section this record governs. The decision and its invariant hold unchanged. Re-verified by `git diff e57156a8f..224afae65 -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-09-22 at d6b976271 (Sovereign Corpus landing)

**Governed changes:** `agentbox.toml`: `[vault]` gains the optional `repo` key (the vault repository root, exported as `VAULT_REPO`); `format` comments now state `obsidian` is the only value; one comment reworded ("logseq corpus" → "vault corpus"). **Decision unaffected** — none of these touches what this record decides. `verified_commit` moved to the landing commit. Gates at that commit: routing table current; forum e2e real mode 101/101 and stub 30/30 against this tree; management-api jest 88/88.

## Re-verification — 2026-09-26 at 6ea592ee0 (ADR-2111/2116 landing)

**Review trigger fired** ("any new optional skill/feature block added to agentbox.toml"). New since `d6b976271`: `[skills.routing].cascade`/`cascade_cutoff` (ADR-2095 addendum) and `label_log`/`label_embeddings_url` (ADR-2110), both `false`; `[claude_code]` (ADR-2116, a posture projection rather than an optional package); six `[features.jev_compaction]` keys (ADR-2093 amendment); `[toolchains].agentic_qe` flipped to `false`; `[resources.tmpfs]` sizes. Each new gate carries a catalogue entry with an honest apply class (`skill-router-cascade`, `routing-teacher-labels`, `claude-code-permissions`, all `boot`; `agentic_qe` stays `rebuild`), and `node scripts/ci/check-manifest-catalogue.js` → PASS, 69 gate paths. Off-state: cascade and label-log inline nothing into the hook command when off, and `label_log=false` strips any prior Stop registration (`config/entrypoint-unified.sh`, `_SR_CASCADE` / `_RL_HOOK` blocks). The `agentic_qe=false` flip drops `agenticQePkg` from the package set (`flake.nix:550`) and the entrypoint now also removes the `agentic-qe` entry from the host-mounted `.mcp.json` (`ENABLE_AGENTIC_QE` else-branch), which closes a residue the "gate omits its process" claim did not cover before. `tree-search-coder` files did not move. Claim STILL TRUE.

## Re-verification — 2026-10-02 (`a48ea407a24185f7a4f654a35e66805778acbec8`)

Tripped by ADR-2078 (pods signer signs as the sovereign identity). `agentbox.toml` changes only in `[integrations.solid_pod_rs]`: `sign_requests` false→true and the comment block above it (ADR-2078). It touches no section, key or phase this record governs, and the decision holds unchanged.
Re-verified by `git diff be358df7b..a48ea407a -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-10-02 (`f7465412de3d0d7a25fc1b6b2c8a72775490616d`)

Tripped by the `sidestr:dreamlab-txbt4` seal. `agentbox.toml` adds the `[sidechain.dreamlab-txbt4]` table, with `enabled = false`. No other key changed. The new table follows this record's rule: off by default, catalogued (`check-manifest-catalogue` PASS, 76 gate paths), and dominated by its parent gate `[sidechain].enabled` (`tests/config/sidechain-mirror.test.cjs`). **Decision unaffected.** `verified_commit` moves to the seal commit. Gates at that commit:

- the manifest validator is valid;
- `check-manifest-catalogue` passes;
- `tests/config/sidechain-genesis.test.sh` passes 7/7 and `sidechain-producer-gates.test.sh` 7/7.

## Re-verification — 2026-10-02 (`6db0ffc8df1e708047c210353f730d1f0427553d`)

Tripped by ADR-2097 (the sidestr payment rail). `agentbox.toml` gains one block, `[payments.sidestr]`, after `[skills.payment_router]`; no existing key moves. This fires the review trigger ("any new optional … block"), so the check is against the decision itself:

- The block is a runtime gate inside the always-on management-api, like `[payments.consumer]`. It adds no Nix package and no supervised program; `sidestr-agent` was already baked under `[sidechain]`. Package and supervisor gating therefore have nothing to omit.
- With the block off, every route it governs answers 503.
- Its spend is capped per payment and per payer per day, and the cap is enforced by spend-policy on `POST /v1/chain/pay`.
- Payments are explicitly invoked only; nothing routes to that endpoint automatically.

The decision holds unchanged. Re-verified by `git diff f7465412d..6db0ffc8d -- <verified_paths>`.

## Re-verification — 2026-10-02 (`e434a7a596a3a0518c51b7da107d6e0831891910`)

Tripped by the sidechain health and witness change. `agentbox.toml` changed only in `[voice]`: `enabled` false → true, with a comment, so that the descriptive sidecar state matches the four running agentbox-voice containers (CY-A2, `scripts/ci/check-declared-vs-running.js`). No other key moved. No gate was added. `[voice]` is still descriptive and consumed by no boot path, so ADR-2020's byte-identical-when-off rule is not engaged. `check-manifest-catalogue` passes (77 gate paths). Decision and status unchanged.

## Re-verification — 2026-10-02 (`e020264b54c6872ca98995c1adda18b8451a39af`)

Tripped by ADR-2097 (the rail keyed by chain). `agentbox.toml` changes only inside `[payments.sidestr]` (ADR-2097): its comment block, `chain_id` now `sidestr:dreamlab-txbt4`, and `producer_url` dropped in favour of the chain's derived port. The block still adds no package or supervised program, stays capped, and is explicitly invoked only. Nothing else this record governs is touched, and the decision holds unchanged.
Re-verified by `git diff e434a7a59..e020264b54c6872ca98995c1adda18b8451a39af -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-10-03 (`055c06ff69b2f53bf38a67d254c048bb03599fc8`)

Tripped by custody X-1 step 1 (W0 `custody/w0-bypasses` and W1 `custody/w1-role-accounts`). `agentbox.toml` gains only `[security].role_isolation = false` with its comment (ADR-2122); no other key moved. This is a new gate, so the byte-identical-when-off re-check is due. Result: **identical in effect, not identical in bytes**, the shape already recorded here for ADR-2094. With the flag off the boot executes today's statements and `exec supervisord -c /etc/supervisord.conf` (`tests/config/role-isolation-boot.test.sh`). The image does gain inert role passwd and group lines, `/etc/supervisord.roles.conf`, `/etc/agentbox/role-secrets.tsv`, `/etc/agentbox/role-accounts.json` and a root-owned `/run/secrets` tmpfs. The tmpfs is the one change visible in both modes: devuser can no longer rename `/run/secrets`. The flag is boot-class by design (ADR-2122), so these ship ungated. `implementation_status` stays `partial` for the reason already recorded.
Re-verified by `git diff 0919dc39a..055c06ff6 -- <verified_paths>`. No re-implementation was needed. The image is unverified until the owner's rebuild.

## Re-verification — 2026-10-03 (`d3ff8e9a876e6b026b543f8824487e002e04cfa0`)

Tripped by the G-5 Q15 correction (`custody/w8-key-split`). `agentbox.toml` changed only in the trailing comments of two allowlist entries: `b41654017f…2f7a` is relabelled as the operator's NIP-07 31403 decision signer (it is `[sovereign_mesh.operator].pubkey_hex`), not visionclaw-server, and the `11ed6422…663c` entry in `[interaction_plane.proxy]` notes that its Podkey-vault copy is to be replaced by K_browser. No key, value, table or list member moved. `node scripts/agentbox-config-validate.js agentbox.toml` is valid with the same 5 advisory warnings as `origin/main` (`0919dc39a`). Decision and status unchanged.

## Re-verification — 2026-10-03 (`3b54129631067277f6363309b01cce485faa027a`, custody integration head)

Tripped by the custody integration (`custody/integration`: W0, W1, W5, W3, W7a, W8, W2, W9 and
the integration resolutions, ADR-2122). Since `d3ff8e9a8` the governed paths changed as follows. `agentbox.toml` gains `[security].role_isolation = false` with its comment (`49961f88c`, ADR-2122); no other key changes.
The new key defaults to off. Off, the boot is today's, which `tests/config/role-isolation-boot.test.sh` shows. It is identical in effect, in the record's sense. The decision holds. Re-verified by `git log d3ff8e9a8..3b5412963 -- <verified_paths>`
and the integration gates. Nix was not evaluated in this container; the image is unverified
until the owner's rebuild.

## Re-verification — 2026-10-03 (`f93586b9e52fda0d0b367881e2d2ff3014509faf`, custody W2b/W4)

Tripped by `f93586b9e` (custody W2b and W4: the at-rest migrate/revert and the sidechain state move). `agentbox.toml` changes only in the comment above `[security].role_isolation = false`: it no longer says the identity port and the custody migration are absent, and names what is built (W3, W2b, W4) and what is owed (W3b). No key or value moves. No capability gate or spend cap moves. The decision holds. Re-verified by `git log 3b5412963..f93586b9e -- <verified_paths>`.

### Re-verification — 2026-10-03 (poker house seat, PR #14)

`f93586b9e..b41d9486c`: `agentbox.toml` gains `[poker_citizen]` (`enabled = true`, key and state under `sidestr/agents`, the forum relay, `daily_cap = 20000`) (`55b9fe9f6`). The new gate is catalogued and validated like every other, which is what this record requires. The decision holds. Re-verified by `git log f93586b9e..b41d9486c -- <verified_paths>`.

### Re-verification — 2026-10-03 (ab-poker-citizen role)

`b41d9486c..4ea3181b5` changes one governed line: `agentbox.toml` `[poker_citizen].state` becomes a comment (the runner's default is the same path flag-off), for the poker seat's role (`4ea3181b5`). Nothing this record governs (ADR-2020 — Optional capabilities are manifest-gated and byte-identical-when-off; execution-gated tools are spend-capped and never auto-routed) reads that key. The decision holds. Re-verified by `git log b41d9486c..4ea3181b5 -- <verified_paths>`.

### Re-verification — 2026-10-03 (ruflo-console gate, `451823ca8`)

`4ea3181b5..451823ca8`: `agentbox.toml` adds `[toolchains].ruflo_console = false`. Nothing this record governs (ADR-2020 — Optional capabilities are manifest-gated and byte-identical-when-off; execution-gated tools are spend-capped and never auto-routed) changes meaning. This record's rule is exercised directly: the gate defaults off, flake.nix bakes nothing under it when off, and the boot projection leaves `settings.json` and `installed_plugins.json` byte-identical when none of the three ids is present (asserted in `tests/config/ruflo-console.test.mjs`). The decision holds. Re-verified by `git log 4ea3181b5..451823ca8 -- <verified_paths>`.

### Re-verification — 2026-10-03 (ruflo memory governed, 1fc26c786)

`451823ca8..1fc26c786` (nothing in the governed paths moved before `09e6271e9`): `agentbox.toml`: `34f322740` adds `[sidechain].faucet_units = 1000`/`faucet_sats = 2000`; `29bff6d94`, `5241b28e7` and `aeca58df6` switch `[sidechain.dreamlab-txbt4]` on (`enabled = true`, `interval = 60`, `peg_script`); `bde96a334`/`f2dfc5bfa` add `[poker_citizen.dreamlab-txbt4]` (the BLAKES7 seat on `:3451`, `asset_id`); `18a85577c` adds `[poker_coach]`; `a2ffa05eb` moves `[toolchains].ruflo_console` beside `ruflo` and sets it `true`. `skills/tree-search-coder/SKILL.md` and `tree-search-cap.rs` did not move. Each new table is a manifest gate in this record's shape: `[poker_citizen.<name>]` and `[poker_coach]` are schema-declared, catalogued rebuild-class, and bake nothing when off; the `[sidechain.dreamlab-txbt4]` and `ruflo_console` flips are gate *states* changing in the shipped manifest, not the rule. The previous note's "the gate defaults off" for `ruflo_console` describes the manifest at `451823ca8`; since `a2ffa05eb` it ships on, and `tests/config/ruflo-console.test.mjs` asserts byte-identity when off and the three ids when on (15/15 at HEAD). Nothing this record decides (ADR-2020 — Optional capabilities are manifest-gated and byte-identical-when-off; execution-gated tools are spend-capped and never auto-routed) changed. The decision holds. Re-verified by `git diff 451823ca8..1fc26c786 -- <verified_paths>`.

## Re-verification — 2026-10-07 at cca7ea3b151be3ea44907581d40271c714b07dd0

`skills/tree-search-coder/SKILL.md` and `services/agentbox-ops/src/bin/tree-search-cap.rs` are unchanged since `1fc26c786`. "NEVER auto-routed" is still at `SKILL.md:9` and `EXIT_REFUSED = 3` at `tree-search-cap.rs:32`. In `agentbox.toml`, `[skills.tree_search_coder]` is at `:850`, its comment at `:853` and `max_candidates = 5`, `per_branch_timeout_s = 60` and `spend_cap_usd = 0.50` at `:855-857`, all with values unchanged. The other gates have also moved: `[skills.code_interpreter]` `:614`, `[skills.codeact]` `:630`, `[skills.aci_shell]` `:808`, `[dream_machine]` `:2294`.

The one new capability gate is `[diagram_review]` (`cc5f5dcc0`, `2bc789d33`, `09a024b12`; ADR-2131). It follows the pattern: `diagramReviewEnabled` at `flake.nix:252` defaults off and gates `[program:diagram-review-cron]` at `flake.nix:2891-2902`, with a `rebuild`-class catalogue entry at `management-api/lib/system-manifest.js:278`. Its spend sits behind a `gemini_monthly_usd` cap. Its `sealmap` binary is baked without a gate in `skillToolPackages` (`flake.nix:1752`), beside diagram-ir and prose-sanitiser. That is consistent with this record's own `partial` status: the off state is not proven footprint-free.

`[sovereign_mesh.forum_governance]` is off when empty and carries no package. `comfyui_external` is switched on, and `label_log` and `zai_max_tokens` change values; none of these alters the gating rule. The decision holds.

## Re-verification — 2026-10-13 at `044f1d689`

The decision holds. Every claim below was checked against the code, and the tripped hunks are unrelated to it.

Claims checked:

- [skills.tree_search_coder] has max_candidates=5, per_branch_timeout_s=60, spend_cap_usd=0.50 and 'explicitly invoked, never auto-routed'
- SKILL.md says NEVER auto-routed
- tree-search-cap.rs enforces reserve/settle with EXIT_REFUSED=3
- code_interpreter, codeact, aci_shell, dream_machine gate blocks exist
- new optional gates follow the pattern: manifest key gates Nix package + supervisor block with a catalogued apply-class
- byte-identical-when-off still unproven (ADR says partial)

Evidence:

- agentbox.toml@218dc12c3:992-999 tree_search_coder block with values and comment; :614,:630,:950,:2485 other gates
- skills/tree-search-coder and services/agentbox-ops/src/bin/tree-search-cap.rs: no diff in range (git diff --stat shows only target_gc.rs and process_identity_tests.rs under services/agentbox-ops/src); SKILL.md:9 NEVER auto-routed; tree-search-cap.rs:32 EXIT_REFUSED=3
- New gates in the diff: [system_one] -> flake.nix:275,1821-1822 systemOneProxyOn gates package, system-manifest.js:254 catalogue (boot/rebuild); [seo_watch] -> flake.nix:269,2994 optionalString, catalogue :293; [resources.target_gc] -> flake.nix:216,3291 optionalString (default false), catalogue :347; [features.jev_checkpoints] -> flake.nix:1809, catalogue :251; vault.loom_sync -> catalogue :320
- node scripts/ci/check-manifest-catalogue.js exits 1 at 218dc12c3: 7 uncatalogued booleans: integrations.ruvector_external.reader_role, .hba_scram, diagram_review.weekly_window (all present at cca7ea3b1 too) and four system_one.backends.*.local (new; declared-locality flags, not capability gates)

Commands run: `node scripts/ci/check-manifest-catalogue.js (exit 1, 7 keys); git diff greps`

Not checked, and notes: All tree-search claims verified directly. New gates (system_one, seo_watch, target_gc, jev_checkpoints) do carry catalogue entries and flake gating. Caveat for the owner: the catalogue lint is red at HEAD (exit 1). 3 of the 7 keys pre-date the verified commit; the 4 new ones are `local` locality declarations that should be added to BASELINE in scripts/ci/check-manifest-catalogue.js. That is a lint gap, not a falsification of this ADR's decision. Note system_one, seo_watch, target_gc ship enabled=true, but the ADR's rule is about gating, not defaults. Cargo test / tree-search-cap.test.sh not run (writes target/).

Checked at `218dc12c3` by reading each claim against the code, not by the staleness diff alone. Stamped at `044f1d689`, which adds only the gate fixes in `config/custody/env-classes.json`, the `check-manifest-catalogue` baseline, `services/agentbox-vex`'s README and licence notice, a stale `agentbox.toml` comment, a stale `paths` example in the ontology-augment docs, and the grounding test's stub.

**Re-verified 2026-10-16 at `efa293b8799b`.** The only change to a governed path is the sidecar-first Blender work (ADR-2142): `agentbox.toml` gains `[skills.spatial_and_3d].blender_local = false`; `flake.nix` narrows one `lib.optionals` condition (`wrapGpuBin pkgs.blender` now needs `blender && blender_local`), adds one `ENABLE_BLENDER_LOCAL` env line and reworks a comment; `schema/agentbox.toml.schema.json` gains the `blender_local` boolean; `management-api/lib/system-manifest.js` gains a `blender-local` catalogue entry and a corrected `blender-mcp` summary. **Substantive for this record's gate rule, and the decision holds with a corrected gate model.** A new rebuild-class package gate (`blender_local`) now exists beside the `blender` gate: `blender` gates the skill, the `blender-mcp` proxy and its supervisor block, and `blender_local` (default true when absent) gates only the in-container binary. Off (`blender_local = false`), `flake.nix` bakes no Blender package, which is the byte-identical-when-off rule applied to a finer gate; `tests/toolchains/blender-present.sh` skips (77) when it is false. The first version of the change violated this record by adding the key to `agentbox.toml` and the schema with no catalogue entry, so `scripts/ci/check-manifest-catalogue.js` failed; the `blender-local` entry (`apply_class: 'rebuild'`, `requires` the `blender` gate, so it reports `off` when `blender_local` is false) now exists and the check passes at this commit. One residual: with the key absent the entry reports `available` while the binary is baked (the schema default is true); the entry summary states that default. Re-verified by `git diff <previous verified_commit>..efa293b8799b -- <verified_paths>`; no re-implementation was needed.

**Re-verified 2026-10-17 at `e8d59c23c`.** The only change on a governed path since the previous verification is the flat-vault pages default (agentbox `a2c6d5520`, ADR-2028 amendment; Ontomark ADR-OM-007): `[vault].pages = "."` in `agentbox.toml` and the default manifest, the schema default and description for that key, the entrypoint deriving `VAULT_PAGES`/`VAULT_WORKING_PAGES` from it, and the ontology skills' corpus-verb names (`ontomark find|retrieve|tree`). None of it touches this record's decision. Re-verified by `git diff efa293b87..e8d59c23c -- <verified_paths>`; no re-implementation was needed.

Re-verified 2026-10-17 against `f33c4fc030d199ce957f7ba274d428bc6475c159`: the governed-path delta from the flat-vault amendment is the DeepSeek model/default and MCP metadata refresh plus ownership reconciliation for the OpenCode state directory. The reviewed change preserves this record’s capability, identity, memory, vault and isolation invariants; status axes are unchanged.

Re-verified 2026-10-19 at `3acd4fa08f06e2c4543debd46f0ce51605033d3e`: the reviewed delta adds the collaboration and welfare floor (ADR-2144) — one new manifest key `[claude_code].floor`, a floor block and managed-path projection in the entrypoint's instructions and Codex-append sections, two `instructions-project` flags in `agentbox-manifest`, and `config/hooks/decline-recorder.cjs`. No ingress, role isolation, durable adapter, retrieval, skill-routing or compaction mechanism this record governs is changed; its gates pass unchanged. Existing status axes are retained.

Re-verified 2026-10-20 at `61f27d5b375f9838ef7b7334e3f984d0d4a9ea70`: reviewed the governed-path delta for the managed floor (ADR-2144) and alpha.17 forge/proxy launcher (ADR-2145). The schema and capability catalogue now register these settings, with boot-class floor projection and rebuild-class forge/proxy changes. Bridge path dependencies use the same alpha.17 source as the server; the independent core-only registry dependency retains its upstream pin. Claude Code 2.1.304 and Codex 0.163.0 retain the full upstream package resources. Manifest validation, all 94 catalogue gates, 37 targeted Node tests, 12 instruction-layer assertions and skill lint pass. No ingress publication, adapter dispatch, retrieval geometry, mount or role-isolation gate changes. Build and activation evidence is pending; existing status axes are retained.

Re-verified 2026-10-20 at `653b8b6387470eaa3be6c20e6dbd2208e538a985`: reviewed the merged activity-sink registration in the root entrypoint and profile projector, its default-off manifest gate, schema and boot-class catalogue entry. The hook remains inactive; no sink URL, token or new prompt egress is configured. The independent managed floor remains on. Claude Code 2.1.304 and Codex 0.163.0 change pinned CLI resources, not the Jev/factrail hook protocol; their existing replay mechanisms are unchanged. Activity-sink and hook-registration tests pass (50), the Rust projector suite passes (196), manifest validation and all 95 catalogue gates pass, and the generated egress register is in sync. No changed ingress binding, mount, role isolation, retrieval geometry or adapter dispatch. Build and activation checks remain pending. Existing status axes are retained.


## Re-verification — 2026-10-21

The manifest diff only selects minimal thinking and a 20-minute cap for the final deepsec sweep; feature gates, identity policy, corpus paths and memory geometry are unchanged. Manifest validation, the 95 catalogue gates, 45 agent-reconciliation checks and 25 role-supervisor checks pass. This is source verification; image activation and live checks remain separate deployment evidence.


Re-verified 2026-10-29 at `00039efb1e4a70402df86ad19cf76894fe3b9a8f` for ADR-2155. ADR-2155 adds behaviour switches inside existing services. They do not remove host processes or packages. Optional Vault, Ontomark and Solid Cargo features require both system_one.enabled and their consumer switch. Catalogue gates and build gates agree. No image or service activation is claimed.

Re-verified 2026-10-30 at `29a4b4939`: the agentbox.toml delta is three lines inside [system_one] only (bind 0.0.0.0:8094, network = true, local_only = []); this record's sections are untouched.

Re-verified 2026-10-30 at d0e9ca786: the only change to the governed paths is the new `[system_one].skill_list_at_least` key and its schema property (router runner-up listing, ADR-2091); no section this record governs changed.

Re-verified 2026-10-31 at `b65c3d4ed`. Governed paths changed: `agentbox.toml`: comments only: corpus verbs named as `ontomark`, flat-layout wording (`f4beec643`, `7aa9365d4`). No section this record governs changed; the decision holds. Re-verified by `git diff d0e9ca786..b65c3d4ed -- <verified_paths>`; no re-implementation was needed. The image carries it at the next rebuild.

Re-verified 2026-10-31 at `97f298db5`: the only delta on this record's governed paths since the previous verification is the sprint-W7 additive work (ADR-2139 Decision 5 `state_budget_tokens`; ADR-2090 `bypass_projects`): new optional keys that default to today's behaviour, in agentbox.toml. None of it touches this record's decision. Re-verified by `git diff 753788564..97f298db5 -- <governed paths>`; status axes unchanged.

## Re-verification — 2026-10-31 (`1e41b64b624af97cf49771d08da82fbf3743acbd`)

Tripped by the W8 ADR-sprint changes. Governed-path delta since `753788564`: `agentbox.toml` gains only four `[model_routing.routes]` entries (`diagram-polish`, `diagram-narrative`, `diagram-synthesis`, `seal-review`) and a comment block (ADR-2130). No key, table or code path this record decides is touched, so the decision and status axes are unchanged. Judged from the diff (re-runnable: `git diff 753788564..1e41b64b6 -- agentbox.toml skills/tree-search-coder/SKILL.md services/agentbox-ops/src/bin/tree-search-cap.rs`; re-run at integration and the summary above matches it), not by re-running this record's own acceptance checks.

Re-verified 2026-10-31 at `2f15c531b02b8f8393d68d29ce3491712bdd862c` (W7 and W8 integration, `adr-sprint/w78`). Governed-path delta since `97f298db5`: `agentbox.toml`: the four `[model_routing.routes]` diagram routes with their comment block (ADR-2130), and a wording fix on the `bypass_projects` comment (brackets forbidden, scoped to skill routing; ADR-2090). Read from the diff and checked against the merged tree's gates (cargo, jest, validator); nothing it changes is a key, table or code path this record decides, so the decision and status axes are unchanged. Re-run: `git diff 97f298db5..2f15c531b -- agentbox.toml`.

## Re-verification — 2026-11-01 (`cc949bb79`)

Governed-path delta since `2f15c531b` is the RuVector Postgres credential custody change (ADR-2164 amendment 2), nothing else:

- `agentbox.toml`: the two `conninfo` URLs drop the `@@RUVECTOR_PG_PASSWORD@@` placeholder password, with their comments.

Nothing this record decides is changed; its status axes are unchanged. Re-run: `git diff 2f15c531b..cc949bb79 -- agentbox.toml`.

## Scoped source re-verification — 2026-11-03

Verified source commit `c1b0c700c42596d35a1faba3074b667c1928d8fb`.

The optional agentic_qe gate changes false to true; both Claude and Codex projection retain disabled/missing-binary removal and preserve unrelated settings. Its existing rebuild-class catalogue contract remains. Tree-search skill references change the neighbouring quality method to VisionCraft without altering explicit opt-in, spend limits or never-auto-route rules; tree-search-cap.rs is unchanged. Three AQE boot cases, the manifest validator and all 118 catalogue paths pass. The running image has not yet enabled AQE.

Re-verified 2026-11-05 at `3beca506c` for ADR-2177: ADR-2177 follows this record: `[skills.spatial_and_3d].supersplat` gates both the Nix package set (`spatialPackages`) and the supervisor block, with a `rebuild` apply class in `system-manifest.js`.

Re-verified 2026-11-10 at `571c0ad43` (PR #45, ADR-2191, the Bend toolchain). Governed-path delta since `e2b49adfc`: `agentbox.toml` gains `[toolchains].bend = true`. Every hunk is an addition. The change adds a gated language toolchain and no listener, published port, mount, volume, supervisor program, secret, identity, model route, vault path, registry entry or Nostr kind, and it alters no existing gate, so what this record decides is not touched. **Review trigger fired** (a new optional gate in `agentbox.toml`). `[toolchains].bend` follows the gating rule: with the gate off `bendPackages` is the empty list, so no Bend store path reaches `allPackages` or a layer. `ENABLE_BEND=false` is still emitted when off, as every other `ENABLE_*` flag is. The byte-identical-when-off half of this record still needs a rebuilt image and is not advanced by this. CI on that commit passed the flake evaluation on both architectures, config validation with the TUI round trip, the contract and adapter suites and the custody rehearsal. Re-run: `git diff e2b49adfc..571c0ad43 -- <verified_paths>`.

Re-verified 2026-11-11 at `237178730` (ADR-2192, ADR-2193, ADR-2194 at `04638a618`; ADR-2195 at this commit). Governed-path delta since `571c0ad43`: `agentbox.toml` gains `[skills.routing] scope = "all"` (ADR-2192) and `cad = false`, `cad_print = false` under `[skills.spatial_and_3d]` (ADR-2195). **Review trigger considered** (a new optional feature block). `cad` and `cad_print` are manifest gates that ship `false`. With them off the image differs from before only by `ENABLE_CAD=false` in its environment, the same shape `ENABLE_BEND` took; the package set, supervisor text and root filesystem are unchanged. `scope` defaults to `registered`, where the hook command is byte-identical and `runtime-env.sh` gains one comment line. Neither is an execution-gated or spend-capped tool. The running manifest sets `scope = "all"`, which raises judge input per routed turn about threefold (ADR-2192); that spend has no cap. Run on this commit in the container: the configuration jest suites (294 passed), `skill-lint`, `skill-count-check`, the manifest validator, the egress register check, the secret inventory, the crate licensing check, the role-isolation and runtime-contract shell tests, `python-runtime-path` and `cad-launcher`. The flake was NOT evaluated (no Nix in the container) and no image has been built from it. The decision and status axes are unchanged. Re-run: `git diff 571c0ad43..237178730 -- <verified_paths>`.

Re-verified 2026-11-11 at `1e7d1d2b2`. Governed-path delta since `237178730`: `agentbox.toml` only, where `[skills.spatial_and_3d]` `cad` and `cad_print` go from `false` to `true` (ADR-2195, operator's decision) and their comment is reworded. No other key changes. The gated additions this turns on are the ones the previous note describes as gated off: the CAD launcher, wheelhouse and Xvfb in `spatialPackages`, `[program:cad-engine]`, the `/usr/share/fonts` links and, for `cad_print`, OrcaSlicer. None has been evaluated or built. The manifest validator and `tests/config/cad-launcher.test.sh` (35) pass on this commit.

Re-verified 2026-11-11 at `a1d16473e` (skill-estate audit). Governed-path delta since `1e7d1d2b2`: `agentbox.toml` sets `[system_one.consumers].skill_intent = false` (it doubled each routed turn's input for a blind pick that was never adopted; identical picks on the 86 labelled cases at half the cost) and rewords one comment under `[skills.routing]` (the hook is registered with an 8 s timeout); no other key changes; `skills/tree-search-coder/SKILL.md`: a skill audit edit to its own `SKILL.md` or reference (2026-11-11: descriptions sharpened for routing, statuses made honest, stale paths and tool names fixed). No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint and its self-test, skill-count, routing-table, the manifest validator, the router jest suites (104) and configuration jest (301), corpus and parity tests (the corpus's baked-versus-repo comparison fails in this container until the next rebuild carries the new descriptions; CI has no baked tree and skips it). The decision and status axes are unchanged.

Re-verified 2026-11-11 at `924f4282a` (ADR-2196). Governed-path delta since `a1d16473e`: `agentbox.toml` rewords the `[skills.routing].label_log` comment to record that EXP-B8 is over (the key was already `false`); no key changes. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (124), skill-count, routing-table, the manifest validator, router and configuration jest, the corpus test (its baked-versus-repo comparison fails in-container until the next rebuild), and the agentbox-manifest and podcast-ingest cargo tests. The Nix changes are not evaluated or built. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `0ed05167b` (ADR-2196, removal of the dead `skills.browser.playwright` switch). Governed-path delta since `924f4282a`: `agentbox.toml` removes `[skills.browser].playwright` and its comment (the key was `false` and drove no skill). No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator, manifest catalogue, configuration jest (301), agentbox-manifest cargo tests (235), skill lint (124). The flake edits are two whole-line deletions, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `f475e0b8e` (ADR-2196, removal of the dead `skills.browser.qe_browser` switch). Governed-path delta since `0ed05167b`: `agentbox.toml` removes `[skills.browser].qe_browser`. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator (live and default manifests), manifest catalogue, configuration jest (301), the TUI non-interactive validation (5), agentbox-manifest cargo tests (235). The flake edit is one whole-line deletion, not evaluated. The decision and status axes are unchanged.

## Scoped source check — 2026-11-16

The only change to this record's governed paths since its previous `verified_commit` is `25f751250` (the diagram-review audit leg: `[diagram_review]` keys `gemini_*` renamed `audit_*` with aliases, `producer_family` added, system-manifest and setup-seed text, a supervisor comment; ADR-2131 amendment of the same date). Checked mechanically: nothing else touched these paths in between. This record's one affected sentence is the `[diagram_review]` paragraph: its "`gemini_monthly_usd` cap" is now `audit_monthly_usd` (the old name is kept as a deprecated alias), and the audit it caps is run by the Codex consultant (ADR-2131, amended 2026-11-16). The gate pattern it describes is unchanged. The sentence itself is left as written. Its other claims were not re-read. Decision and status axes are unchanged.

Re-verified 2026-11-17 at 8c895455a: `agentbox.toml` changes only inside `[system_one]` (`backend` `typesafe` to `laya`, `local_only` filled with eighteen consumers); this record makes no claim about it.

## Re-verification — 2026-11-21 at `aa6c38322068d21b39515feeecc128434612051e` (lost beema key)

Tripped by `fix/beema-key`. The governed delta is three hunks, the same in every record it trips: `agentbox.toml` and `setup/agentbox.default.toml` drop one allowlist entry, the operator's lost older beema key `cd37af94…`, and relabel `b41654017f…` as beema in two trailing comments; the manifest golden fixture drops the same entry. This record was read for any claim about those lines and makes none; its decision is untouched. Checked with `git diff origin/main..aa6c38322 -- agentbox.toml setup/agentbox.default.toml services/agentbox-manifest/tests/golden/live-agentbox.toml` and `cargo test` in `services/agentbox-manifest` (all pass).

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

Governed delta since `469e55367`: `agentbox.toml`. The delta is the poker house seat's optional operator alert (`e59b51980`), plus the seat binary pin (`538c22397`, `lib/poker-citizen.nix`, not a path this record governs). `agentbox.toml` gains one commented-out `# alert_pubkey = ""` line under `[poker_citizen]` (`:2098`); no key or value changes, and lines after `:2095` sit one lower (`role_isolation = false` is now `:2616`, was `:2615`). Every hunk is additive: one optional key under `[poker_citizen]` and `[poker_citizen.<name>]` and one environment projection; the seat opens no listener and adds no program, port, mount, volume or manifest gate. Nothing this record decides (Optional capabilities are manifest-gated and byte-identical-when-off; execution-gated tools are spend-capped and never auto-routed) reads `alert_pubkey` or `POKER_CITIZEN_ALERT_PUBKEY`. The record's byte-identical-when-off rule holds for the new key: the binding is evaluated from `pokerCitizenCfg`/`c.alert_pubkey or ""` and used only inside `lib.optionalString (… != "")` within the seat programs, which are themselves gated by `pokerCitizenEnabled` (`flake.nix:3426`) or the enabled-seat filter, and the shipped manifests carry the key commented out, so with the gate off or the key unset the supervisor text is unchanged. Review trigger: not fired.

Judged from `git diff 469e55367..538c22397 -- agentbox.toml`, the hunks read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Re-verification — 2026-11-25 at `baad4cdc100777f84f09edce22698fb9573858b9`

Governed delta since `538c22397`: `agentbox.toml` only, one line. `d6b019afb` sets `[features.jev_compaction].cache_warm` from `"compact"` to `"off"` (`agentbox.toml:809`): an idle session near prompt-cache expiry is no longer compacted; threshold compaction (`compact_at_percent`, `compact_at_tokens`) and `enabled = true` (`:802`) are unchanged. The hunk is line-count neutral, so no `agentbox.toml:NNNN` citation moves.

This record makes optional capabilities manifest-gated and byte-identical when off. It names `[features.jev_compaction]` as such a gate; the gate is `enabled` (`:802`, still `true`), and `cache_warm` is a policy value inside the enabled feature, not a gate, so neither the off path nor the plugin's install/uninstall projection changes. Claim still true.

Checked with `git diff 538c22397..baad4cdc1 -- <verified_paths>` (the one hunk above), a search of this record for `cache_warm`, cache-warm, prompt-cache and idle-compaction claims (none), `scripts/agentbox-config-validate.sh agentbox.toml` (valid, 6 advisory warnings) and `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Re-verification — 2026-11-27 at `b8240a223a8d61a1aecd3df139f0636e3a9f42aa`

Governed delta since `baad4cdc1`: `agentbox.toml` only, one line. `b8240a223` sets `[features.jev_compaction].fallback` from `"rules"` to `"summary"` and extends that line's comment (`agentbox.toml:824`): a compaction that cannot get under the trigger now hands over to Claude Code's built-in summary instead of being installed. The same commit repins factrail to 0.1.3 in `lib/factrail.nix`, which is not a governed path of this record. The hunk is line-count neutral, so no `agentbox.toml:NNNN` citation moves.

This record decides: Optional capabilities are manifest-gated and byte-identical-when-off; execution-gated tools are spend-capped and never auto-routed. `fallback` under `[features.jev_compaction]` is read only by the factrail projection in `config/entrypoint-unified.sh`; nothing this record decides reads it, and this record makes no claim about the compaction fallback. Claim still true.

Checked with `git diff baad4cdc1..b8240a223 -- <verified_paths>` (the one hunk above), a search of this record for claims about the compaction `fallback` (none), `scripts/agentbox-config-validate.sh agentbox.toml` (valid, 6 advisory warnings) and `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Scoped derived-writer resume verification — 2026-12-03

Reviewed the governed delta through `19d3a02451c316b3e96424c251f615ed752740f4`: `agentbox.toml`. `[memory_learning].aggregate_sweep` and `pattern_distillation` return from `false` to `true` now that the ADR-2228 vocabulary rewrite is applied, and the comment above them is replaced; no other key changes. Nothing this record governs (ADR-2020 — Optional capabilities are manifest-gated and byte-identical-when-off; execution-gated tools are spend-capped and never auto-routed) reads that key. The decision holds. Re-verified by `git log b41d9486c..4ea3181b5 -- <verified_paths>`.

### Re-verification — 2026-10-03 (ruflo-console gate, `451823ca8`)

`4ea3181b5..451823ca8`: `agentbox.toml` adds `[toolchains].ruflo_console = false`. Nothing this record governs (ADR-2020 — Optional capabilities are manifest-gated and byte-identical-when-off; execution-gated tools are spend-capped and never auto-routed) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped JunkieJarvis-investigation verification — 2026-12-04

Reviewed the governed delta through `7903ea59bcda09fa6bf8387434bc87baabd5913d`: `agentbox.toml` adds one flat key, `[sovereign_mesh].junkiejarvis_investigate = true`, with its comment, directly after `junkiejarvis_clarify_before_acting`; no other key changes. The key gates the JunkieJarvis problem investigator (ADR-2088 amendment) and fails closed. Nothing this record governs (Optional capabilities are manifest-gated and byte-identical-when-off; execution-gated tools are spend-capped and never auto-routed) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped qwen4 model-id verification — 2026-12-04

Reviewed the governed delta through `9516b9cb30ead73da53f83f4848dd89c1e0d04e3`: `agentbox.toml` changes three model ids from Qwen3.8 names to `qwen4-35b-a3b` (`[skills.ontology.condense].model`, the Loom rung of the `diagram-polish` route, `[poker_coach].model`); no key is added or removed. The Loom now serves Qwen4-35B-A3B and its façade answers any model name, so these are naming changes behind the model-swap door. Nothing this record governs (Optional capabilities are manifest-gated and byte-identical-when-off; execution-gated tools are spend-capped and never auto-routed) changes meaning; the decision holds. Activation is not claimed by this source check.
