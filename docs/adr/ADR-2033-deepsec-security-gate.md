---
id: ADR-2033
title: Deepsec is the optional VisionCraft security reviewer, baked under a names-only credential policy
date: 2026-09-05
decision_status: accepted
implementation_status: partial
activation_status: staged
supersedes: []
superseded_by: []
verified_commit: 2da5bddf8bcb370651986429769c8ee62cded775
verified_paths: [flake.nix, agentbox.toml, schema/agentbox.toml.schema.json, scripts/agentbox-config-validate.js, management-api/lib/system-manifest.js, scripts/visioncraft-deepsec-gate.sh, services/agentbox-manifest/src/deepsec_gate.rs, skills/visioncraft/references/deepsec.md, .github/workflows/deepsec.yml, lib/visioncraft.nix, config/visioncraft-source.json, lib/lockfiles/visioncraft-0.3.0.Cargo.lock, tests/config/visioncraft-deepsec.test.mjs]
owner: jjohare
review_trigger: a deepsec major version, a change to its CLI exit-code contract or model-route schema, any new model route, or the first paid full-repo run
repo: agentbox
domain: GOVERNANCE-capabilities
---

# ADR-2033 — Deepsec is the optional VisionCraft security reviewer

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

Reviewed the governed delta through `fc10fcfe6c55087a48724524490a86d9bd097714`: `agentbox.toml`, `flake.nix`, `schema/agentbox.toml.schema.json`. `[sidechain.<name>]` gains `faucet_asset` and `faucet_units`, projected as `SIDESTR_FAUCET_ASSET` / `SIDESTR_FAUCET_UNITS` into that chain's faucet program (the schema declares both on `[sidechain.dreamlab-txbt4]`), and `sidestr:dreamlab-txbt4` now grants BLAKES7 beside its sats. Nothing this record governs (eepsec is the optional VisionCraft security reviewer) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped forum-v2 relay verification — 2026-12-01

Reviewed the governed delta through `9588fda5997abaf3224c73428852fa9c5860b363`: `agentbox.toml`. The change repoints every forum consumer from the retired v1 workers to the v2 workers (`forum_relay_url`, `forum_auth_api`, the governance and poker relay values, code defaults, identity-port relay allow-lists), adds the `check-no-v1-forum-endpoints` invariant and corrects the JunkieJarvis start-up log's brain label. Nothing this record governs (Deepsec is the optional VisionCraft security reviewer) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped source and deployment checks — 2026-11-29

Reviewed the governed-path delta through `7b610b630f256ae673c3d950d04690781fdcdd2a`: `agentbox.toml`, `flake.nix`, `management-api/lib/system-manifest.js`, `schema/agentbox.toml.schema.json`.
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

## Scoped consolidation check — 2026-11-22

Compared every governed path since the previous verification. The only changes
are the description of `user_cron.enabled` in the shared schema and, where
governed here, its explicit default-off setup seed. No existing value, authority,
privacy boundary or runtime implementation governed by this decision changes.
The setup drift suite passes 8/8. This is source verification, not activation.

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

Reviewed at `9ce9c2c2cd3be8e339139c7786657b5c3d158bc5`. The flake pins Deepsec 2.3.12; other reviewed manifest/schema/catalogue changes concern memory, spatial packages and session naming. Deepsec gate implementation and names-only credential policy are unchanged. The Decision now names the current thin host wrapper and VisionCraft execution boundary rather than the retired skill script. The previously run quality-consumer batch passes, including Deepsec fixtures. Paid whole-repository and rebuilt-image acceptance remain separate; partial/staged is retained.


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

## Amendment — VisionCraft ownership, 2026-11-03

ADR-2165 moves the executable gate to the pinned independent VisionCraft release.
VisionCraft 0.1.0 source and registry publication are confirmed; the current
source consumed upstream `9cf450c5fb82033139527ace29d5731a77d96fc7`; since 2026-11-05 it
consumes 0.2.0 at `b7e579f99e4c431b34ca911b80980b18c2e948d9` (skill-only change; library, CLI and Deepsec protocol unchanged, Deepsec fixtures 18/18, `verified_commit` moved to `83637b7c3615`), and since 2026-11-06 0.3.0 at `2c6627ce01d0e68bb0f48fc55a209b2c674716f1` (skill-only: Rune UI guidance; library, CLI and Deepsec protocol unchanged). Activation is
staged for the operator rebuild. Historical live receipts below describe the
retired wrapper at their recorded revisions, not the new image.
Agentbox owns installation and the Rust `agentbox-manifest deepsec-gate` policy
projection; the old skill shell implementation is removed. The host reads typed
TOML and environment overrides, passes credential names only through literal
`--policy-json`, and preserves stdin and executor exit codes. An explicit missing
or malformed manifest refuses with 78; an absent default manifest can use defaults.
The generic executor owns findings validation, output limits and the total deadline.
Ordinary explicit gate flags retain precedence; callers cannot replace host policy
with a second `--policy-json`. No `init`, login or automatic update runs here.
The canonical Agentbox entry is `scripts/visioncraft-deepsec-gate.sh`; tests live
in `tests/config/visioncraft-deepsec.test.mjs`. Existing Deepsec packaging and
paid-review gates remain. Source integration does not establish image activation.


## Scoped repair — 2026-11-03

The Sealmap review exposed a false PASS: a relative `--files-from` manifest
became missing after the wrapper changed directory; Deepsec exited 1 and the
wrapper treated an empty export as a completed review. Inspection of the baked
2.3.10 implementation confirms exit 1 also covers invalid input, quota and
batch failures. A findings comment is written only after successful batches.

The CI Deepsec pin now matches the inspected image version, 2.3.10.
The wrapper now resolves and validates file manifests before invocation,
requires a fresh report directory, requires that invocation's nonempty comment
for a findings exit, and rejects failed, missing or malformed exports. Five
new regression groups failed before the repair; all 16 fixture tests pass
with it, including positive no-finding and real-finding controls. Same-family peer review
also reproduced malformed-row and unknown-severity false passes; both now fail
closed with their own regression controls. These are
wrapper tests, separate from paid model review. Source integration does not
assert that an already running image contains this repaired script.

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

The factrail landing (ADR-2121, `b7fc2b0e5` + `caab741c6`) touched governed paths without touching this decision: `agentbox.toml` changes only inside `[features.jev_compaction]` (comments, `min_reduction_ratio` removed, five new keys); `flake.nix` gains only the factrail package, its `/opt/agentbox/bin/factrail` link and the shim copy, each under `lib.optionalString jevCompactionOn`; `management-api/lib/system-manifest.js` changes only the `jev-compaction` catalogue entry (name, summary, `apply_class` boot → rebuild); `schema/agentbox.toml.schema.json` changes only inside the `jev_compaction` object; `scripts/agentbox-config-validate.js` changes only the W072 comment and message. No hunk falls in code this record governs, so its claims and status axes stand unchanged.

## Re-verification — 2026-10-01 (dependency refresh)

The pinned CLI moves to 2.3.10 with reviewed lock and resolved hashes. Runtime policy, names-only credentials and the sole gate entry point are unchanged. All 10 deepsec-gate fixture tests pass; this does not assert a paid provider scan.
Source anchor: `bce906199`. Existing status axes and deferred
work remain unchanged; this source/test receipt is not a new activation claim.

## Re-verification — 2026-09-29 (instruction-home migration)

Volume-identity correction at `efdb79475`: already-prefixed names are retained by the generator. The new resolved-Compose test passes for 15 persistent volume identities, the external Claude home, read-only instructions and PID parity. This changes no service authorization or published ports.

Packaging follow-up at `fc8ba7a7b`: the config copy now filters out mount-only instruction layers. Rechecked the changed Nix expression; it does not alter this record's runtime gates, auth commands or port inventory. The local test evidence below remains applicable.

Re-read the deepsecPkg/toolchain gate and catalogue entry: the new instruction and credential entries do not alter the names-only policy or execution gate. All ten fake-CLI deepsec-gate tests pass; no paid security scan was run. Verification anchor: `526b97dc6`. Status axes are unchanged by this source check.

## Context

## Re-verification — 2026-09-30 (interim sidechain supervision)

The Nix, manifest and schema changes are sidechain-only. Deepsec policy and package pin are unchanged; all 10 deepsec-gate tests pass. Catalogue parent-gate handling preserves existing entries.
Source anchor: `d0fa1b80b`. Existing status axes and deferred work are unchanged;
this scoped source/test receipt does not assert a new running-image activation.

### Original context

The build-with-quality skill declared a Security gate ("SAST/DAST scanning, zero
critical/high vulnerabilities") with no executor behind it, so the gate was a
narrated claim. vercel-labs/deepsec (Apache-2.0, npm `deepsec`) is an agent-driven
vulnerability reviewer with a documented PR mode (`process --diff`, exit 0 = no
net-new findings, 1 = findings) and a persisted, non-secret model route. Its
default onboarding (`deepsec init`) writes a `.deepsec/` workspace with its own
`node_modules`, links a Vercel project and can spend without a bound, none of which
fits an immutable, manifest-governed image (ADR-2020) or the names-only secret
posture (ADR-2027).

## Decision

1. deepsec is baked as a global npm CLI via `lib/npm-cli.nix` (`deepsecPkg`,
   exact pin 2.3.12) gated by `[toolchains].deepsec`; `ENABLE_DEEPSEC` is projected
   at boot and the catalogue entry `deepsec` (ADR-039) reports both gates.
2. Runtime policy lives in `[security.deepsec]` (agent, model route, thinking
   level, `fail_on` severity, `max_duration`, batching, provider names). The
   manifest stores env-var names only; the validator rejects values (E072) and
   enforces the route/toolchain pairings (E070, E071) and warns on a baked but
   ungated binary (W070).
3. The host entry point is `scripts/visioncraft-deepsec-gate.sh`, which delegates
   to `agentbox-manifest deepsec-gate` for typed policy projection. The pinned
   VisionCraft payload owns execution and receipt validation (ADR-2165).
   Names-only credentials, explicit caller overrides, duration and severity
   limits remain policy inputs. Exit 78 (disabled/unavailable) must be recorded
   as SKIPPED, never as a pass.
4. The default route is `model_auth = "local"` (the logged-in `claude` CLI); the
   LAN-only alternative is `custom` through the Loom façade with the `pi` agent.
5. CI runs the same script in PR mode on same-repo PRs carrying the `deepsec`
   label, with the two-job no-write/comment split and full-SHA action pins.

## Consequences

- The Security gate is executed evidence with a receipt; EDD auditors re-run the
  same command on the same revision.
- A paid AI stage exists behind a label and a bound; `--scan-only` stays free.
- The image grows by the deepsec closure (Claude Agent SDK, Codex SDK, ink).
- The manifest TUI does not yet expose `toolchains.deepsec`; a TUI save in merged
  mode preserves the key verbatim, so exposure is deferred without data loss.

## Verification

Source at `89301ec7c911eab270c00a0cf81596d0d4f15535` plus this working tree: `node --test
skills/build-with-quality/scripts/deepsec-gate.test.mjs` (fake CLI: policy
resolution, exits 78/70/1/0, threshold, receipts, names-only config) passes;
`node scripts/agentbox-config-validate.js agentbox.toml` accepts the manifest
with the new block; `node scripts/ci/check-manifest-catalogue.js` resolves the
new gates; `bash skills/lint-skills.sh` accepts the skill changes. The tarball
sha256 was computed from the registry download on 2026-09-05; the
`nodeModulesHash` is the placeholder until the first `nix build .#runtime` on the
host prints it — implementation is therefore **partial** and activation
**staged** until that rebuild lands and a real `--diff` receipt exists.

**2026-09-05 re-verified at 08e817f39.** Governed paths changed by `7e7b2d586` (`.github/workflows/deepsec.yml` and the invariants wiring) and `08e817f39` (`flake.nix`). The decision still holds, and **one arm of the partial status has closed**: `deepsecPkg` at `flake.nix:444-448` (line numbers at HEAD `08e817f39`; the working tree carries other lanes' uncommitted edits that shift them) now carries a resolved `nodeModulesHash = "sha256-svwTvpVDYWCKfTnO4YL70f1qcDDiEQ0JLFpZfK36qIk="` rather than the placeholder the Verification paragraph above describes, together with `stripDevDeps = true` (`:460`) and the inline rationale at `:451-459` (deepsec 2.3.9's published tarball keeps `workspace:*` monorepo packages in `devDependencies`, which modern npm resolves before `--omit=dev` prunes, aborting the build; the shipped `dist/cli.mjs` is pre-bundled so they are never needed). Re-checked at HEAD: the exact 2.3.9 pin at `flake.nix:446` gated by `[toolchains].deepsec` at `:475`, `ENABLE_DEEPSEC` projected at `flake.nix:3517`, `agentbox.toml:1362` `deepsec = true`, the `[security.deepsec]` policy block from `:1615`, and the catalogue entry at `management-api/lib/system-manifest.js:91-93` reporting both gates with `apply_class: 'rebuild'`. Validator codes E070/E071/E072/W070 are implemented at `scripts/agentbox-config-validate.js:1225-1260`. The gate script documents exit `0/1/70/78/124` at `skills/build-with-quality/scripts/deepsec-gate.sh:22-23` with `EX_CONFIG=78` at `:27`, validates `fail_on` against the six-value set at `:111`, and writes `receipt.json` at `:232`. CI runs the same script in PR mode behind the `deepsec` label at `.github/workflows/deepsec.yml:32` and `:69`, with full-SHA action pins. Live runs: `node --test skills/build-with-quality/scripts/deepsec-gate.test.mjs` → **10 pass, 0 fail**; `node scripts/agentbox-config-validate.js agentbox.toml` → valid (5 advisory warnings, none deepsec); `node scripts/ci/check-manifest-catalogue.js` → `PASS … all 57 catalogue gate paths resolve`. `implementation_status` stays `partial` and `activation_status` `staged`: the hash is resolved but no host `nix build .#runtime` image digest was captured by this pass and no real `--diff` receipt exists, which is the remaining acceptance condition. Commands: `git diff --name-only 89301ec7..HEAD -- flake.nix agentbox.toml .github/workflows/deepsec.yml skills/build-with-quality/`, the three test/validator runs above.

## Closeout extension — 2026-09-05

CP-04/07/08. Owner remains jjohare with capability/runtime maintainers.
**Acceptance condition:** resolve `nodeModulesHash` on the host rebuild and
record the image digest; run `deepsec-gate.sh --diff` on a real change with the
local route and archive the receipt; run one `--full` pass with a cost bound and
compare the FP rate after `revalidate`; verify the CI job on a labelled PR with
the secret present and absent (SKIPPED path); decide whether the Loom `custom`
route is the estate default for private repositories. Reopen on the review
trigger above.

## Amendment — 2026-09-05 (schema declarations added, ADR-2039 sweep)

This record's manifest keys were added to `agentbox.toml` without the corresponding declarations in
`schema/agentbox.toml.schema.json`, whose `skills`/`toolchains`/`security` nodes are
`additionalProperties: false`. The tree therefore failed its own static gate:

    node scripts/agentbox-config-validate.js
    E016 UnknownManifestKey: unknown key "deepsec" at /toolchains
    E016 UnknownManifestKey: unknown key "deepsec" at /security

Both are now declared: `[toolchains].deepsec` as a boolean, and `[security.deepsec]` as an object
whose `agent`, `model_auth`, `thinking_level` and `fail_on` carry the enums this record's own comments
state, with `ai_api_key_env` documented as holding the NAME of an env var and never a credential.
`node scripts/agentbox-config-validate.js` now exits 0 with zero `E` diagnostics.

This is the failure mode ADR-2003's rule exists to prevent — adding a gate means gating the package
set, the supervisor block, the manifest schema and the `system-manifest.js` catalogue entry together.
A key that only exists on one side of that set is invisible to review and fails the build gate for
everyone. Verified on the uncommitted working tree above agentbox SHA
`89301ec7c911eab270c00a0cf81596d0d4f15535`.

## Landing re-verification — 2026-09-05 (ddd1f1ec8)

Governed paths changed in the landing commit: agentbox.toml, schema/agentbox.toml.schema.json, management-api/lib/system-manifest.js, flake.nix: the ADR-2057 podcast_ingest gate and catalogue entries; skills/build-with-quality/scripts/deepsec-gate.sh: dropped `--no-tui`, which the baked deepsec 2.3.9 rejects, so the gate now executes for real (SCANNED, 1153 candidates, exit 0) where before it exited 70 on every run; deepsec-gate.test.mjs: the fake CLI rejects unknown options and the missing-binary case no longer leaks the ambient PATH (10/10). The decision holds and is strengthened; status stays partial/staged pending a host image receipt. Decision unaffected; `verified_commit` moved to the landing commit.

## Landing re-verification — 2026-09-06 (796d85fcf)

Governed paths changed in the Wave 3 landing commit: agentbox.toml, flake.nix. The changes are the ones recorded by the Wave 3 records landed in that commit (ADR-2061, 2064, 2065, 2066, 2068, 2069, 2070, 2072, the proposed 2071/2073–2078) and the ADR-2018 recall diagnosis; none alters this record's decision. Gates at the landing commit: management-api 81 suites / 1290 tests, exposure gate PASS, catalogue 60 paths, config validation clean. `verified_commit` moved to the landing commit.


## Bounded source re-verification — 2026-09-07

The flake delta adds only secretBackupPkg; deepsec package gating,2.3.9 pin and supervisor/policy wiring are unchanged. No scan or paid provider activation is asserted. The complete intervening change to the governed source was reviewed at `a0ee1fe5740baa38e14c4ff3fe512dd557bcbb6e`; prior runtime/approval limitations remain.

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

**2026-09-07 re-verified at `ee742ade5`.** Governed paths changed by `ee742ade5` (ADR-2082 orchestration proxy): agentbox.toml management-api/lib/system-manifest.js schema/agentbox.toml.schema.json. The changes are additive — two new `[integrations.ruvector_external]` keys, their entrypoint env projection, one catalogue entry and two schema properties — and touch none of the sections this record governs; the decision and its invariant hold unchanged. Re-verified by `git diff 8fcc7b79b..ee742ade5 -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-09-21 (`b680a7aeef604276af73e00e1eb5156f379530ae`)

Tripped by six of its eight governed paths, all moving for unrelated reasons (feature blocks, the Loom generalisation, new validator rules). Every numbered point re-established at `HEAD`: (1) `deepsecPkg` pinned to 2.3.9 via `mkNpmCli` (`flake.nix:480-500`) behind `[toolchains].deepsec = true` (`agentbox.toml:1630`), catalogue entry `deepsec` naming both gates with `apply_class: rebuild` (`management-api/lib/system-manifest.js:91-93`); (2) `[security.deepsec]` policy block intact with env-var *names* only (`agentbox.toml:1887-1899`), and E070/E071/E072/W070 all present (`scripts/agentbox-config-validate.js:1225-1258`); (3) `skills/build-with-quality/scripts/deepsec-gate.sh` is the sole entry point, documents `78 gate unavailable or misconfigured`, sets `EX_CONFIG=78`, instructs "record the gate as SKIPPED, not passed" and generates its own `deepsec.config.mjs` without `deepsec init`; (4) `model_auth = "local"`, `agent = "claude"`; (5) `.github/workflows/deepsec.yml` present. `node scripts/agentbox-config-validate.js agentbox.toml` → valid, no E070/E071. Claim STILL TRUE.

## Re-verification — 2026-09-21 (`e57156a8ff72a4b84145b7de1d67d8d0c79fd41d`)

Tripped by four of the eight governed paths (`b680a7ae`, ADR-2094): `agentbox.toml`, `management-api/lib/system-manifest.js`, `schema/agentbox.toml.schema.json`, `scripts/agentbox-config-validate.js`. `flake.nix`, the two `skills/build-with-quality/**` paths and `.github/workflows/deepsec.yml` are unchanged, so decision points 1, 3 and 5 rest on untouched files.

The four that moved were all extended for a new gate, not edited for this one, and each of this record's surfaces was re-read at HEAD in a detached worktree rather than inferred from the diff shape:

- **Point 2, runtime policy and its validator rules.** `scripts/agentbox-config-validate.js:1225` still opens the `E070-E072 / W070` block for `[security.deepsec]`; E070 (enabled requires `[toolchains].deepsec`), E071 (`model_auth="local"` + `agent="claude"` requires `[toolchains].claude_code`), E072 (env-var NAME, not a value) and W070 (baked but ungated) are all present and unmodified. ADR-2094 appended `E075`/`W073` for a different gate; the codes do not collide and the deepsec block is not in their path.
- **Point 1, the catalogue entry.** `management-api/lib/system-manifest.js:91` still carries `{ id: 'deepsec', … }`; the ADR-2094 entry was inserted elsewhere in the array.
- **Schema.** The `deepsec` blocks are still present in `schema/agentbox.toml.schema.json`; the SSO properties were added under `features`, a sibling.
- **Point 4, the default route.** `[security.deepsec]` in `agentbox.toml` is untouched by the diff; `model_auth = "local"` stands, and the LAN-only `custom` alternative through the Loom façade is unaffected — ADR-2094's façade is a typed-decision endpoint, not a deepsec model route, and does not re-point one.

`node scripts/agentbox-config-validate.js agentbox.toml` → `agentbox manifest valid: agentbox.toml (5 advisory warnings)`, none of them deepsec's and none new. Claim STILL TRUE.

### Re-verified 2026-09-21 at 5763f1014682c4a69175cd2e30528c6a46f80850

Two governed paths moved for reasons outside this claim. `management-api/lib/system-manifest.js` changed in two places, both about the ADR-2091 skill router: its catalogue gate moved from the section `skills.routing` (which has no `enabled` key, so it resolved to undefined and failed the ADR-039 parity gate) to the mode string `skills.routing.router`, and `stateOf` learned per-entry `off_values` so `router = "table"` reads as off. The `deepsec` catalogue entry, its `security.deepsec` gate and its apply class are byte-identical. `flake.nix` moved only in the mcp-hub supervisor block (ADR-2104); `git diff e57156a8f..HEAD -- flake.nix | grep -i deepsec` is empty, so the baked CLI, its manifest gate and the names-only credential policy are untouched. Re-established at HEAD: `node scripts/ci/check-manifest-catalogue.js` PASSes all 65 gate paths, the composed view reports `deepsec: on`, and `node --test skills/build-with-quality/scripts/deepsec-gate.test.mjs` is green. Claim STILL TRUE.

**2026-09-21 re-verified at `ab785f08c`.** Governed paths changed by the ADR-2105 kind move: agentbox.toml. The change is a kind-number relocation (colloquy 38100-38105 to 38410-38415, settlement 38110-38115 to 38420-38425) plus six numbers appended to `[sovereign_mesh.relay].allowed_kinds` and a comment above it; it touches no section this record governs. The decision and its invariant hold unchanged. Re-verified by `git diff 5763f1014..224afae65 -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-09-22 at d6b976271 (Sovereign Corpus landing)

**Governed changes:** `agentbox.toml`: `[vault]` gains the optional `repo` key (the vault repository root, exported as `VAULT_REPO`); `format` comments now state `obsidian` is the only value; one comment reworded ("logseq corpus" → "vault corpus"). `flake.nix`: statix lint only — assignment→`inherit` (with `or` defaults preserved as `inherit ({ defaults } // cfg)`), redundant parentheses dropped, `(x or false) == true` rewritten as `let v = x or false; in builtins.isBool v && v` (same result for every input), and one comment reworded ("logseq corpus" → "vault corpus"). No derivation, port, service, gate or package changed. `schema/agentbox.toml.schema.json`: `vault.repo` declared (string, optional); `vault.format` enum narrowed to `obsidian` ("logseq-legacy" was read by nothing); one description reworded. **Decision unaffected** — none of these touches what this record decides. `verified_commit` moved to the landing commit. Gates at that commit: routing table current; forum e2e real mode 101/101 and stub 30/30 against this tree; management-api jest 88/88.

## Re-verification — 2026-09-26 at 6ea592ee0 (ADR-2111/2116 landing)

**Governed changes, none to the decision:** `flake.nix` rehashed the deepsec `nodeModulesHash` (`7f5a224e4`) with the exact pin `2.3.9`, `packageLock` and tarball `sha256` unchanged; the other flake, `agentbox.toml`, schema, validator and catalogue hunks belong to other records (tmpfs, Transformers, jupyter tests, `[claude_code]`, jev-compaction keys, routing cascade/labels: schema blocks, E076, E077, W074, three catalogue entries; plus a `—` re-escaping of existing schema descriptions, including `[security.deepsec]`'s, with identical decoded text). E070/E071/E072/W070 remain in `scripts/agentbox-config-validate.js`; `node scripts/agentbox-config-validate.js agentbox.toml` → valid (5 unrelated advisories); `check-manifest-catalogue.js` → PASS (69). `deepsec-gate.sh`, its reference and the workflow did not move. Claim STILL TRUE.

## Re-verification — 2026-10-02 (`a48ea407a24185f7a4f654a35e66805778acbec8`)

Tripped by ADR-2078 (pods signer signs as the sovereign identity). `agentbox.toml` changes only in `[integrations.solid_pod_rs]`: `sign_requests` false→true and the comment block above it (ADR-2078). It touches no section, key or phase this record governs, and the decision holds unchanged.
Re-verified by `git diff c7b5d5f55..a48ea407a -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-10-02 (`f7465412de3d0d7a25fc1b6b2c8a72775490616d`)

Tripped by the `sidestr:dreamlab-txbt4` seal. `agentbox.toml` adds the `[sidechain.dreamlab-txbt4]` table, with `enabled = false`. No other key changed. `flake.nix` adds `sidechainChains`, one entry per `[sidechain.<name>]` table. For each table enabled under an enabled `[sidechain]` it bakes three supervisor programs, `sidestr-{producer,mirror,faucet}-<name>`: user devuser, the existing `config/sidechain` runners, and a producer the engine binds to 127.0.0.1:3451. `sidestr-agent` is baked when any faucet is on. The one table shipped is `enabled = false`, so the rendered supervisor text is unchanged. No port, Compose service, volume, user, MCP registration or other program moved. `management-api/lib/system-manifest.js` adds the `sidechain-dreamlab-txbt4` catalogue entry. `stateOf` gains an optional `requires` list: every gate listed must be true, or the module is off. Entries without `requires` resolve as before. `schema/agentbox.toml.schema.json` adds the `dreamlab-txbt4` object under `sidechain`. No other property changed. No deepsec gate, program, catalogue entry or schema property changed. **Decision unaffected.** `verified_commit` moves to the seal commit. Gates at that commit:

- the manifest validator is valid;
- `check-manifest-catalogue` passes;
- `tests/config/sidechain-genesis.test.sh` passes 7/7 and `sidechain-producer-gates.test.sh` 7/7.

## Re-verification — 2026-10-02 (`6db0ffc8df1e708047c210353f730d1f0427553d`)

Tripped by ADR-2097 (the sidestr payment rail). `agentbox.toml` gains one new table, `[payments.sidestr]` (ADR-2097), placed after `[skills.payment_router]`; no existing key, value or line above it moves; `schema/agentbox.toml.schema.json` gains `payments.properties.sidestr` only; `scripts/agentbox-config-validate.js` gains the E-PAY5/E-PAY6 block for that table and one header line; no existing rule changes. Nothing this record governs is touched, and the decision holds unchanged.
Re-verified by `git diff f7465412d..6db0ffc8d -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-10-02 (`9b02329673e6f44eb721210b5dbf40c87be33cd6`)

Tripped by the ADR-2097 catalogue fix. `management-api/lib/system-manifest.js` gains one CATALOGUE entry, `payments-sidestr` (gate `payments.sidestr.enabled`, apply class boot). No existing entry, including deepsec's, changes, and the decision holds unchanged.
Re-verified by `git diff 6db0ffc8d..9b0232967 -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-10-02 (`e434a7a596a3a0518c51b7da107d6e0831891910`)

Tripped by the sidechain health and witness change. `agentbox.toml` changed only in `[voice]`: `enabled` false → true, with a comment, so that the descriptive sidecar state matches the four running agentbox-voice containers (CY-A2, `scripts/ci/check-declared-vs-running.js`). No other key moved. `management-api/lib/system-manifest.js` changes in three places. `buildSystemView` gains an optional per-module `health` input and a top-level `health` block. The sidechain summary describes the tip-age probe. The sovereign-mesh entry's `service` is corrected to its supervisor program, `nostr-relay`. The deepsec catalogue entry and `[security.deepsec]` are unchanged. The deepsec-gate unit tests pass 10/10, and `check-manifest-catalogue` passes. Decision and status unchanged.

## Re-verification — 2026-10-02 (`e020264b54c6872ca98995c1adda18b8451a39af`)

Tripped by ADR-2097 (the rail keyed by chain). `agentbox.toml` changes only inside `[payments.sidestr]` (ADR-2097): its comment block, `chain_id` now `sidestr:dreamlab-txbt4`, and `producer_url` dropped in favour of the chain's derived port; `schema/agentbox.toml.schema.json` changes only `payments.properties.sidestr` (`producer_url` optional, `mirror_url` added). Nothing else this record governs is touched, and the decision holds unchanged.
Re-verified by `git diff e434a7a59..e020264b54c6872ca98995c1adda18b8451a39af -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-10-03 (`055c06ff69b2f53bf38a67d254c048bb03599fc8`)

Tripped by custody X-1 step 1 (W0 `custody/w0-bypasses` and W1 `custody/w1-role-accounts`). `flake.nix` changed only as follows. W0 (`8070c1010`, `6a433e6b3`): `root` loses its `devuser` member, and `[program:docker-read-proxy]` is added (root start, drops to 65534). W1 (`b8c66625a`, `055c06ff6`): role passwd and group lines are appended from `config/role-accounts.json`, `supervisord.roles.conf`, `role-secrets.tsv` and `role-accounts.json` are derived beside the unchanged `supervisord.conf`, and a root-owned `/run/secrets` tmpfs is added (ADR-2122). `agentbox.toml` gains only `[security].role_isolation = false` with its comment (ADR-2122); no other key moved. The schema gains `security.role_isolation` beside `security.deepsec`, and the catalogue gains a sibling `role-isolation` entry. The deepsec package, policy and catalogue row are unchanged. `check-manifest-catalogue` passes. The decision holds.
Re-verified by `git diff 0919dc39a..055c06ff6 -- <verified_paths>`. No re-implementation was needed. The image is unverified until the owner's rebuild.

## Re-verification — 2026-10-03 (`d3ff8e9a876e6b026b543f8824487e002e04cfa0`)

Tripped by the G-5 Q15 correction (`custody/w8-key-split`). `agentbox.toml` changed only in the trailing comments of two allowlist entries: `b41654017f…2f7a` is relabelled as the operator's NIP-07 31403 decision signer (it is `[sovereign_mesh.operator].pubkey_hex`), not visionclaw-server, and the `11ed6422…663c` entry in `[interaction_plane.proxy]` notes that its Podkey-vault copy is to be replaced by K_browser. No key, value, table or list member moved. `node scripts/agentbox-config-validate.js agentbox.toml` is valid with the same 5 advisory warnings as `origin/main` (`0919dc39a`). Decision and status unchanged.

## Re-verification — 2026-10-03 (`275e12356319a9630846656580d497d53de3d38c`)

Tripped by custody X-1 step 1, W2 (`custody/w2-env-scrub`: `0965a9c8c`, `042115499`, `275e12356`; bypass 3, ROLE secrets out of PID 1's environment). `flake.nix` changes only `[program:tailscale-up]` (a `TAILSCALE_AUTHKEY_FILE` branch that passes `--authkey=file:<path>`; the original branch is unchanged and is the one taken with the flag off) and the `[program:nostr-gateway]` comment. The decision holds.
Re-verified by `git diff 055c06ff6..275e12356 -- <verified_paths>`. No re-implementation was needed. The image is unverified until the owner's rebuild.

## Re-verification — 2026-10-03 (`3b54129631067277f6363309b01cce485faa027a`, custody integration head)

Tripped by the custody integration (`custody/integration`: W0, W1, W5, W3, W7a, W8, W2, W9 and
the integration resolutions, ADR-2122). Since `275e12356` the governed paths changed as follows. `agentbox.toml` changed only in the trailing comments of two allowlist entries (`d3ff8e9a8`, the Q15 correction: `b4165401` is the operator's decision signer). `flake.nix` gains three things: W5's read-only bake of the sidestr upstream (`lib/sidestr-upstream.nix`, linked at `/opt/agentbox/sidestr/upstream` under `[sidechain].enabled`; `e103f81a7`); the isolated supervisor config renamed `/etc/supervisord.roles.conf` (`760ed01e4`); and a `[program:serve-identity]` block that prints one line and exits 0 while `[security].role_isolation` is off (`b49c62249`). `management-api/lib/system-manifest.js` changes two summary strings only (the producer runs the baked upstream; the roles config's name).
deepsec stays baked and manifest-gated, and its credential handling is unchanged. The decision holds. Re-verified by `git log 275e12356..3b5412963 -- <verified_paths>`
and the integration gates. Nix was not evaluated in this container; the image is unverified
until the owner's rebuild.

## Re-verification — 2026-10-03 (`32cedf9925ff6de8112fb45e41de048106d0d710`, custody integration CI fix)

Tripped by `32cedf992`, the fix for the PR's clippy and statix failures. `flake.nix` changes by one line in the `[sidechain.*]` normaliser: `parent = c.parent;` becomes `inherit (c) parent;` (statix W04), which evaluates to the same attribute set. Nothing this record governs changes meaning. The decision holds. Re-verified by `git log 3b5412963..32cedf992 -- <verified_paths>`.

## Re-verification — 2026-10-03 (`dc91e092ab646b4a825805b8229602ac8b15bad3`, custody W10)

Tripped by the W10 gap fixes on `custody/integration`. `flake.nix` (`dc91e092a`) gains one let-binding, `roleIsolationBaked = securityCfg.role_isolation or false`, and its inline `/etc/sudoers` lines become a call to `config/bake-devuser-privilege.sh` with that flag; with the flag off (the shipped value) the baked `/etc/group`, `/etc/sudoers` and `/etc/sudoers.d/devuser` are byte-identical (RC-X1-07). Nothing this record governs changes meaning. The decision holds. Re-verified by `git log 32cedf992..dc91e092a -- <verified_paths>`. Nix was not evaluated in this container.

## Re-verification — 2026-10-03 (`f93586b9e52fda0d0b367881e2d2ff3014509faf`, custody W2b/W4)

Tripped by `f93586b9e` (custody W2b and W4: the at-rest migrate/revert and the sidechain state move). `agentbox.toml` changes only in the comment above `[security].role_isolation = false`: it no longer says the identity port and the custody migration are absent, and names what is built (W3, W2b, W4) and what is owed (W3b). No key or value moves. The deepsec gate and its credential policy are untouched. The decision holds. Re-verified by `git log dc91e092a..f93586b9e -- <verified_paths>`.

### Re-verification — 2026-10-03 (vaultSrc repin)

`f93586b9e..33cbb29e8` changes one governed line: `flake.nix` `vaultSrc` moves from VisionClaw `64512141b` to main `94dc0ff60` (`33cbb29e8`, PR #13; ADR-2108 records why). Its one consumer is `lib/vault.nix` (the vault CLI package, `flake.nix:781`); nothing this record governs (ADR-2033 — deepsec is the executed Security gate of build-with-quality, baked as a manifest-gated CLI under a names-only credential policy) reads it. The decision holds. Re-verified by `git log f93586b9e..33cbb29e8 -- <verified_paths>`.

### Re-verification — 2026-10-03 (poker house seat, PR #14)

`33cbb29e8..b41d9486c`: `agentbox.toml` gains `[poker_citizen]` (`enabled = true`, key and state under `sidestr/agents`, the forum relay, `daily_cap = 20000`) (`55b9fe9f6`); `flake.nix` bakes `nostr-bbs-poker-citizen` (`lib/poker-citizen.nix`) and a `[program:poker-citizen]` (`user=devuser`) only when `[sidechain].enabled` and `[poker_citizen].enabled`; it opens no listener: it dials the forum relay over `wss` and the local producer at `127.0.0.1:3450` (`55b9fe9f6`); the CATALOGUE gains `poker_citizen.enabled` (`apply_class: rebuild`) (`b41d9486c`); the schema declares the closed `[poker_citizen]` object (`b41d9486c`). Nothing this record governs (ADR-2033 — deepsec is the executed Security gate of build-with-quality, baked as a manifest-gated CLI under a names-only credential policy) reads the new table or program. The decision holds. Re-verified by `git log 33cbb29e8..b41d9486c -- <verified_paths>`.

### Re-verification — 2026-10-03 (ab-poker-citizen role)

`b41d9486c..4ea3181b5` changes one governed line: `agentbox.toml` `[poker_citizen].state` becomes a comment (the runner's default is the same path flag-off), for the poker seat's role (`4ea3181b5`). Nothing this record governs (ADR-2033 — deepsec is the executed Security gate of build-with-quality, baked as a manifest-gated CLI under a names-only credential policy) reads that key. The decision holds. Re-verified by `git log b41d9486c..4ea3181b5 -- <verified_paths>`.

### Re-verification — 2026-10-03 (key-variable rule)

`4ea3181b5..e3b06d688` changes one governed line: `flake.nix` passes `--env-classes ${./config/custody/env-classes.json}` to the build-time `role-accounts isolate`, which now refuses a devuser program holding a key variable without a role (ADR-2122). Nothing this record governs (ADR-2033 — deepsec is the executed Security gate of build-with-quality, baked as a manifest-gated CLI under a names-only credential policy) changes. The decision holds. Re-verified by `git log 4ea3181b5..e3b06d688 -- <verified_paths>`.

### Re-verification — 2026-10-03 (ruflo 3.51.1, Claude Code 2.1.288)

`e3b06d688..daba195e5`: `flake.nix` changes only the `rufloPkg` pin: version 3.51.1, its lock (`config/npm-locks/ruflo-3.51.1.package-lock.json`) and both hashes (`daba195e5`), with the rationale comment. The ruflo closure's bins and extraBins aliases, every gate and every other derivation are unchanged. Nothing this record governs (ADR-2033 — deepsec is the executed Security gate of build-with-quality, baked as a manifest-gated CLI under a names-only credential policy) changes meaning. The decision holds. Re-verified by `git log e3b06d688..daba195e5 -- <verified_paths>`. Nix was not evaluated here; the image is unverified until the host rebuild.

### Re-verification — 2026-10-03 (ruflo-console gate, `451823ca8`)

`daba195e5..451823ca8`: `agentbox.toml` adds `[toolchains].ruflo_console = false`; `flake.nix` adds the pinned `rufloConsole` input (ruflo v3.51.1, files-only), the `rufloConsolePlugins` bake (only the three mod directories) and its copy into the `agentbox` marketplace under `[toolchains].ruflo_console`, and lets that gate pull in the ruflo closure; `system-manifest.js` adds the rebuild-class `ruflo-console` catalogue entry; the schema declares `toolchains.ruflo_console` (boolean, default false). Nothing this record governs (ADR-2033 — deepsec is the executed Security gate of build-with-quality, baked as a manifest-gated CLI under a names-only credential policy) changes meaning. The decision holds. Re-verified by `git log daba195e5..451823ca8 -- <verified_paths>`.

### Re-verification — 2026-10-03 (agentic-qe 3.14.7)

`451823ca8..d52d3eeb4`: `flake.nix` changes only the `agenticQePkg` pin: version 3.14.7, its lock and both hashes (`d52d3eeb4`), with the rationale comment. Nothing this record governs (ADR-2033 — deepsec is the executed Security gate of build-with-quality, baked as a manifest-gated CLI under a names-only credential policy) changes meaning. The decision holds. Re-verified by `git log 451823ca8..d52d3eeb4 -- <verified_paths>`. Nix was not evaluated here; the image is unverified until the host rebuild.

### Re-verification — 2026-10-03 (wrangler 4.147.0)

`d52d3eeb4..341c8bd36`: `flake.nix` changes only the `wranglerPkg` pin: version 4.147.0, its lock and both hashes (`341c8bd36`), with the rationale comment. Nothing this record governs (ADR-2033 — deepsec is the executed Security gate of build-with-quality, baked as a manifest-gated CLI under a names-only credential policy) changes meaning. The decision holds. Re-verified by `git log d52d3eeb4..341c8bd36 -- <verified_paths>`. Nix was not evaluated here; the image is unverified until the host rebuild.

### Re-verification — 2026-10-03 (mermaid-cli hold note)

`341c8bd36..cff75f7ea`: `flake.nix` changes only the comment above `mermaidCliPkg` (12.0.0 held, re-evaluation recorded); no pin, hash or gate changes (`cff75f7ea`). Nothing this record governs (ADR-2033 — deepsec is the executed Security gate of build-with-quality, baked as a manifest-gated CLI under a names-only credential policy) changes meaning. The decision holds. Re-verified by `git log 341c8bd36..cff75f7ea -- <verified_paths>`. Nix was not evaluated here; the image is unverified until the host rebuild.

### Re-verification — 2026-10-03 (web-researcher hold note)

`cff75f7ea..09e6271e9`: `flake.nix` changes only a comment in `webResearcherMcpPkg` (v1.49.4 held: needs Go 1.27.1, beyond the pinned nixpkgs); no pin, hash or gate changes (`09e6271e9`). Nothing this record governs (ADR-2033 — deepsec is the executed Security gate of build-with-quality, baked as a manifest-gated CLI under a names-only credential policy) changes meaning. The decision holds. Re-verified by `git log cff75f7ea..09e6271e9 -- <verified_paths>`. Nix was not evaluated here; the image is unverified until the host rebuild.

### Re-verification — 2026-10-03 (ruflo memory governed, 1fc26c786)

`09e6271e9..1fc26c786`: `flake.nix`: `34f322740` projects `[sidechain].faucet_units`/`faucet_sats` into `[program:sidestr-faucet]`'s environment; `aeca58df6` passes `SIDESTR_PEG_SCRIPT` to the per-chain producer; `bde96a334` adds the `pokerCitizenSeats` map and bakes `[program:poker-citizen-<name>]` per `[poker_citizen.<name>]` (the package gate now counts a seat); `18a85577c` bakes `[program:poker-coach]` under `[poker_coach]`; `b83e0e5d7` adds `findutils` to both producer PATHs; `012bf98f5` adds `rufloGovernedPkg` — `ruflo`/`claude-flow` wrappers that exec `mcp/servers/ruflo-memory-cli.cjs` for `memory` and otherwise run `rufloPkg` with `RUFLO_DAEMON_AUTOSTART=0`, `CLAUDE_FLOW_DISABLE_BRIDGE=1` and `CLAUDE_FLOW_MEMORY_PATH` under `~/.cache` as overridable defaults, `claude-flow-mcp` symlinked through unchanged — and swaps it for `rufloPkg` in the gated package list (ADR-2123). `agentbox.toml`: `34f322740` adds `[sidechain].faucet_units = 1000`/`faucet_sats = 2000`; `29bff6d94`, `5241b28e7` and `aeca58df6` switch `[sidechain.dreamlab-txbt4]` on (`enabled = true`, `interval = 60`, `peg_script`); `bde96a334`/`f2dfc5bfa` add `[poker_citizen.dreamlab-txbt4]` (the BLAKES7 seat on `:3451`, `asset_id`); `18a85577c` adds `[poker_coach]`; `a2ffa05eb` moves `[toolchains].ruflo_console` beside `ruflo` and sets it `true`. `schema/agentbox.toml.schema.json` declares `faucet_units`/`faucet_sats`, `peg_script`, the `[poker_citizen.<name>]` sub-objects and `[poker_coach]` (`bde96a334`, `a2ffa05eb`, `18a85577c`). `management-api/lib/system-manifest.js` adds the rebuild-class catalogue entries `poker-citizen-dreamlab-txbt4` (requires `sidechain.dreamlab-txbt4.enabled`) and `poker-coach` (`bde96a334`, `18a85577c`). `scripts/agentbox-config-validate.js`, the build-with-quality scripts and reference, and `.github/workflows/deepsec.yml` did not move. Nothing this record decides (ADR-2033 — deepsec is the executed Security gate of build-with-quality, baked as a manifest-gated CLI under a names-only credential policy) changed: no deepsec package, gate, catalogue entry or credential-policy line changes. The decision holds. Re-verified by `git diff 09e6271e9..1fc26c786 -- <verified_paths>`. Nix was not evaluated here; the image is unverified until the host rebuild.

## Re-verification — 2026-10-07 at cca7ea3b151be3ea44907581d40271c714b07dd0

`skills/build-with-quality/scripts`, `skills/build-with-quality/references/deepsec-security-gate.md` and `.github/workflows/deepsec.yml` are unchanged since `1fc26c786`. `flake.nix`, `agentbox.toml`, `setup/agentbox.default.toml` and the schema change only as described for ADR-2029: layer dedup (`7dadf61d7`), the sealmap bake (`a98aba880`), the diagram-review cron (`cc5f5dcc0`, `2bc789d33`, `feb608318`), forum governance (`afc8a0ed6`), the faucet PATH (`6e4e4a0f8`), `vaultSrc` moves, and the ComfyUI, `label_log`, `zai_max_tokens` and ruvector reader-role keys. No hunk names deepsec. `scripts/agentbox-config-validate.js` gains only E079 for `[diagram_review]` (`cc5f5dcc0`) and E078/W075 for `[sovereign_mesh.forum_governance]` (`afc8a0ed6`). `management-api/lib/system-manifest.js` gains only the `diagram-review` catalogue entry. Those insertions move line numbers without changing behaviour. The E070–E072/W070 block moves from `:1226` to `:1284-1337`. In `flake.nix`, `deepsecPkg` (pin `2.3.10`) moves from `:695` to `:709`, the `toolchainCfg.deepsec` gate from `:732` to `:746`, and `ENABLE_DEEPSEC` from `:4213` to `:4257`. In `agentbox.toml`, `deepsec = true` moves from `:1909` to `:1974` and `[security.deepsec]` from `:2180` to `:2245`. The catalogue entry stays at `system-manifest.js:91-93`, and `EX_CONFIG=78` stays at `deepsec-gate.sh:27`. `node --test skills/build-with-quality/scripts/deepsec-gate.test.mjs` reports 10 passed, 0 failed. The decision holds.

## Re-verification — 2026-10-13 at `044f1d689`

The decision holds. Every claim below was checked against the code, and the tripped hunks are unrelated to it.

Claims checked:

- deepsecPkg baked via mkNpmCli, exact pin 2.3.10, gated by [toolchains].deepsec; ENABLE_DEEPSEC projected
- catalogue entry `deepsec` gates toolchains.deepsec + security.deepsec.enabled, apply_class rebuild
- [security.deepsec] policy block holds env-var names only; defaults model_auth=local, fail_on=HIGH, max_duration=45m
- validator E070/E071/E072/W070 exist
- sole entry point skills/build-with-quality/scripts/deepsec-gate.sh: exit 78 disabled, never `deepsec init`, receipt.json, gitignored workspace
- CI workflow is label-gated on same-repo PRs with full-SHA action pins
- 10 fake-CLI gate tests pass; manifest validator accepts agentbox.toml

Evidence:

- grep deepsec on the full diff of agentbox.toml, flake.nix, system-manifest.js, schema, validator over cca7ea3b1..218dc12c3 → no deepsec-touching hunk. The validator hunks are E080/W077 (Cargo target sweeper), W071/W072 comment re ADR-2139, E080/E081/W076 (System One); the catalogue hunks are the System One entries.
- flake.nix:732-738 (218dc12c3): deepsecPkg = mkNpmCli { pkgName="deepsec"; version="2.3.10"; packageLock=./config/npm-locks/deepsec-2.3.10.package-lock.json; ... }; flake.nix:769 gates it on toolchainCfg.deepsec; flake.nix:4381 ENABLE_DEEPSEC.
- agentbox.toml:2436-2448 [security.deepsec] enabled=true agent=claude model_auth=local thinking_level=high fail_on=HIGH max_duration=45m ai_api_key_env="" (names only).
- scripts/agentbox-config-validate.js:1313-1366 E070-E072/W070 present; management-api/lib/system-manifest.js:94-96 deepsec entry, gates [toolchains.deepsec, security.deepsec.enabled], apply_class rebuild.
- .github/workflows/deepsec.yml:15-16,31-32 label `deepsec` + same-repo condition; actions pinned to full SHAs; skills/build-with-quality/scripts/deepsec-gate.sh unchanged in range (header documents exits 0/1/70/78/124, line 190 writes .gitignore, receipt.json at line 235).
- git diff of skills/build-with-quality (8 doc files, none mention deepsec/security gate).
- node --test skills/build-with-quality/scripts/deepsec-gate.test.mjs → 10 pass, 0 fail
- node scripts/agentbox-config-validate.js agentbox.toml → 'agentbox manifest valid ... (6 advisory warnings)', no errors

Commands run: `node --test skills/build-with-quality/scripts/deepsec-gate.test.mjs; node scripts/agentbox-config-validate.js agentbox.toml`

Not checked, and notes: Cosmetic drift, not a record falsity: agentbox.toml:2165 comment still says deepsec@2.3.9 and the flake.nix comment above deepsecPkg still calls nodeModulesHash a placeholder although a resolved hash is set; the pin in code is 2.3.10. Implementation partial / activation staged status is unchanged: a real --diff receipt, a --full pass and the labelled-PR CI run remain unverifiable without a paid provider/running image.

Checked at `218dc12c3` by reading each claim against the code, not by the staleness diff alone. Stamped at `044f1d689`, which adds only the gate fixes in `config/custody/env-classes.json`, the `check-manifest-catalogue` baseline, `services/agentbox-vex`'s README and licence notice, a stale `agentbox.toml` comment, a stale `paths` example in the ontology-augment docs, and the grounding test's stub.

**Re-verified 2026-10-16 at `efa293b8799b`.** The only change to a governed path is the sidecar-first Blender work (ADR-2142): `agentbox.toml` gains `[skills.spatial_and_3d].blender_local = false`; `flake.nix` narrows one `lib.optionals` condition (`wrapGpuBin pkgs.blender` now needs `blender && blender_local`), adds one `ENABLE_BLENDER_LOCAL` env line and reworks a comment; `schema/agentbox.toml.schema.json` gains the `blender_local` boolean; `management-api/lib/system-manifest.js` gains a `blender-local` catalogue entry and a corrected `blender-mcp` summary. The deepsec package, schema entries and catalogue entries are untouched; the catalogue gains only the `blender-local` entry. The decision holds. Re-verified by `git diff <previous verified_commit>..efa293b8799b -- <verified_paths>`; no re-implementation was needed.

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

Re-verified 2026-10-22 at `0382cc4b5e34f75a62184bf350f865533010dc52`: reviewed the delta adding an independent, opt-in Isaac Sim lifecycle and live-class service catalogue entry, the 130th routed skill, pinned regional ComfyUI nodes/model metadata, and Blender background Python failure propagation. Existing ingress, role isolation, instruction projection, durable adapters, retrieval geometry, System One selection and image evidence boundaries are unchanged. Isaac runner/contract (15), GPU picker, launcher selection, Blender bridge (19), role supervisor (25), skill lint and catalogue checks pass. Isaac vendor-image and fixture verification remains staged until executed.

Re-verified 2026-10-23 at `951ada931e235ad45b61b2bef90b7e5c76f8d76c`: flake.nix delta since 0382cc4 (cacert override, NODE_OPTIONS=--use-openssl-ca, agentic-qe, wrangler, rufloConsole pins) touches no deepsec wiring. Re-read at HEAD: `deepsecPkg` is `mkNpmCli` exact pin 2.3.10 (flake.nix:761-765), gated by `toolchainCfg.deepsec` (flake.nix:798), `ENABLE_DEEPSEC` projected (flake.nix:4462). The deepsec gate is a fake-CLI fixture suite with no TLS path, so the CA bundle change cannot reach it. `node --test skills/build-with-quality/scripts/deepsec-gate.test.mjs` passes 10/10 in a detached worktree at HEAD. No paid scan run.

### Re-verification — 2026-10-29 (ADR-2154 Pele renderer)

`21769a881..d1dd896f4`: `flake.nix` replaces the `mermaidSidecarCliPkg` shell wrapper with `lib/pele.nix` (`pele-render` and an `mmdc` shim, still gated by `[skills.docs].mermaid`) and puts the two commands in `npmCliGatedPackages` in its place; no other gate, pin or supervisor text changes. Nothing ADR-2033 governs changes meaning. The decision holds. Re-verified by reading `git diff 21769a881..d1dd896f4 -- flake.nix` (new hunks only). Nix was not evaluated here; the image is unverified until the host rebuild.


Re-verified 2026-10-29 at `00039efb1e4a70402df86ad19cf76894fe3b9a8f` for ADR-2155. Reviewed the typed-decision activation diff against this record: the changed manifest, bootstrap, catalogue or source-pin hunks do not alter its governing boundary. Existing status axes and runtime evidence limits are retained. No image or service activation is claimed.

Re-verified 2026-10-30 at `29a4b4939`: the agentbox.toml delta is three lines inside [system_one] only (bind 0.0.0.0:8094, network = true, local_only = []); this record's sections are untouched.

Re-verified 2026-10-30 at `cd3a29899`: the delta in schema/agentbox.toml.schema.json is [system_one] only (new `network` and `local_only` properties; `bind` admits 0.0.0.0/RFC 1918); management-api/lib/system-manifest.js gains one entry, `system-one-network`; scripts/agentbox-config-validate.js changes only the [system_one] E080 bind rule. This record's sections are untouched.

Re-verified 2026-10-30 at d0e9ca786: the only change to the governed paths is the new `[system_one].skill_list_at_least` key and its schema property (router runner-up listing, ADR-2091); no section this record governs changed.

## Close-out 2026-10-30 — activation staged → live (implementation stays partial)

Activation waited for the rebuild and a real `--diff` receipt. Both exist now:
- `deepsec --version` → `2.3.10` from `/nix/store/z5xpqmf1…-deepsec-2.3.10/bin/deepsec`, and `/etc/agentbox.toml:2519-2520` `[security.deepsec] enabled = true`.
- Receipt `/home/devuser/workspace/QR-WASM/.deepsec-gate/reports/20261027T212112Z/receipt.json` → `gate: deepsec`, `mode: diff`, `deepsec_version: 2.3.10`, `policy_source: /etc/agentbox.toml`, `fail_on: HIGH`, `deepsec_exit: 1`, `result: BLOCK`, `candidates: 13`, clean tree at `8ec1397f6`. This is a real diff-mode gate run on the baked CLI, and it blocked.
`implementation_status` stays `partial` because a `--full` pass and the labelled-PR CI run (`.github/workflows/deepsec.yml`) remain unexecuted.

Re-verified 2026-10-31 at `b65c3d4ed`. Governed paths changed: `agentbox.toml`: comments only: corpus verbs named as `ontomark`, flat-layout wording (`f4beec643`, `7aa9365d4`); `flake.nix`: the ontomark comment now names the verbs it owns (`4a07fbfb3`); `management-api/lib/system-manifest.js`: the `[vault].pages` fallback is `"."`, matching the schema default (`eff6c29c1`); `schema/agentbox.toml.schema.json`: the `[vault].working` description says pages sit at the working root (`f4beec643`). No section this record governs changed; the decision holds. Re-verified by `git diff d0e9ca786..b65c3d4ed -- <verified_paths>`; no re-implementation was needed. The image carries it at the next rebuild.

Re-verified 2026-10-31 at `97f298db5`: the only delta on this record's governed paths since the previous verification is the sprint-W7 additive work (ADR-2139 Decision 5 `state_budget_tokens`; ADR-2090 `bypass_projects`): new optional keys that default to today's behaviour, in agentbox.toml, management-api/lib/system-manifest.js, schema/agentbox.toml.schema.json, scripts/agentbox-config-validate.js. None of it touches this record's decision. Re-verified by `git diff 753788564..97f298db5 -- <governed paths>`; status axes unchanged.

## Re-verification — 2026-10-31 (`1e41b64b624af97cf49771d08da82fbf3743acbd`)

Tripped by the W8 ADR-sprint changes. Governed-path delta since `753788564`: `agentbox.toml` gains only four `[model_routing.routes]` entries (`diagram-polish`, `diagram-narrative`, `diagram-synthesis`, `seal-review`) and a comment block (ADR-2130); `schema/agentbox.toml.schema.json` widens the `model_routing.routes` host pattern to `claude|codex|loom|zai` and adds those four keys (ADR-2130); `scripts/agentbox-config-validate.js` changes only the E010 profiles root, from the retired `/workspace/profiles` to `$WORKSPACE/profiles` (ADR-2066). No key, table or code path this record decides is touched, so the decision and status axes are unchanged. Judged from the diff (re-runnable: `git diff 753788564..1e41b64b6 -- flake.nix agentbox.toml schema/agentbox.toml.schema.json scripts/agentbox-config-validate.js management-api/lib/system-manifest.js skills/build-with-quality/scripts skills/build-with-quality/references/deepsec-security-gate.md .github/workflows/deepsec.yml`; re-run at integration and the summary above matches it), not by re-running this record's own acceptance checks.

Re-verified 2026-10-31 at `2f15c531b02b8f8393d68d29ce3491712bdd862c` (W7 and W8 integration, `adr-sprint/w78`). Governed-path delta since `97f298db5`: `agentbox.toml`: the four `[model_routing.routes]` diagram routes with their comment block (ADR-2130), and a wording fix on the `bypass_projects` comment (brackets forbidden, scoped to skill routing; ADR-2090); `management-api/lib/system-manifest.js`: one summary string, the `bypass_projects` wording scoped to skill routing (ADR-2090); `schema/agentbox.toml.schema.json`: the `model_routing.routes` host pattern widened to `claude|codex|loom|zai` with four route keys (ADR-2130), and the `bypass_projects` item pattern forbidding `[` and `]` with its description scoped to skill routing (ADR-2090); `scripts/agentbox-config-validate.js`: the E010 profiles root follows `$WORKSPACE` (ADR-2066), E083 forbids brackets and E082 rejects a TOML float (ADR-2090, ADR-2139). Read from the diff and checked against the merged tree's gates (cargo, jest, validator); nothing it changes is a key, table or code path this record decides, so the decision and status axes are unchanged. Re-run: `git diff 97f298db5..2f15c531b -- agentbox.toml management-api/lib/system-manifest.js schema/agentbox.toml.schema.json scripts/agentbox-config-validate.js`.

## Re-verification — 2026-11-01 (`cc949bb79`)

Governed-path delta since `2f15c531b` is the RuVector Postgres credential custody change (ADR-2164 amendment 2), nothing else:

- `agentbox.toml`: the two `conninfo` URLs drop the `@@RUVECTOR_PG_PASSWORD@@` placeholder password, with their comments.
- `flake.nix`: removes the claude-flow config template (`claudeFlowConfigJson` and its `cp`) and the baked `RUVECTOR_PG_CONNINFO` image Env entry, and rewords one dream-engine supervisor comment.

Nothing this record decides is changed; its status axes are unchanged. Re-run: `git diff 2f15c531b..cc949bb79 -- agentbox.toml flake.nix`.

## Re-verification — 2026-10-31 (`5a010d084`)

Governed-path delta since `cc949bb79` is three documentation commits to `skills/build-with-quality/references/deepsec-security-gate.md` (042d5cfc4, 9dfbf7cec, 686db14b1: review-evidence and boundary-check guidance, +24 lines). Nothing this record decides is changed. Re-run: `git diff cc949bb79..5a010d084 -- skills/build-with-quality/references/deepsec-security-gate.md`.

## Scoped source re-verification — 2026-11-03

Verified source commit `c1b0c700c42596d35a1faba3074b667c1928d8fb`.

The current paths now bind the thin host wrapper, typed Rust policy projector, published VisionCraft payload, source pin and released lockfile. Since the previous verification, pre-existing shared-file deltas were the Deepsec CI pin correction to 2.3.10 and removal of retired precedent-bridge from a default hub list; neither weakens this policy boundary. The owned changes replace shell execution/receipt interpretation with the single published VisionCraft implementation and preserve names-only credentials and explicit caller overrides. All 18 protocol cases pass against the actual crates.io-installed 0.1.0 binary, with unchanged SHA-256 ae5d7568af0a56e46cb134d93391d2ede856544bbead6a0d68a43d5f510dce17; 235 Rust tests, Clippy, policy/catalogue checks and Nix parsing pass. The independent production review receipts remain ERROR; the separate one-file real-provider PASS proves only the adapter path. A full production review, labelled-PR CI execution and rebuilt-image acceptance remain unverified, so partial/staged is retained.

Re-verified 2026-11-05 at `3beca506c` for ADR-2177: the only change to this record's governed paths since its last stamp is ADR-2177's additive SuperSplat hunk (a gated package set and supervisor block, one toml/schema key, a skill registration); this record's decision is unaffected.

Re-verified 2026-11-08 at `a0f91fba2`. Governed-path delta since `cfa535b8c`: (1) `.github/workflows/deepsec.yml` (`840468521`) gains only a workflow-level `concurrency` group (cancel-in-progress). Its triggers, the `deepsec` label and same-repo condition (now `:33-36`, previously `:31-32`) and the full-SHA action pins are unchanged. (2) `lib/visioncraft.nix` (`a0f91fba2`): `version = pin.version;` becomes `inherit (pin) version;` (statix W04). That is the same attribute set; the `${pin.version}` lockfile references are untouched. The decision and status axes are unchanged. Re-run: `git diff cfa535b8c..a0f91fba2 -- .github/workflows/deepsec.yml lib/visioncraft.nix`. Nix was not evaluated here; the image is unverified until the host rebuild.

Re-verified 2026-11-10 at `062487bec` (PR #43, `dream-review-ledger`; ADR-2190). Governed-path delta since `e2b49adfc`: `schema/agentbox.toml.schema.json` gains three optional string properties in the `dream_machine` object (`git_author_name`, `git_author_email`, `artefact_dir`, `:2981-2992`); no other property, type or closure in the schema changes. The deepsec keys and the gate are untouched. The decision and status axes are unchanged. Re-run: `git diff e2b49adfc..062487bec -- schema/agentbox.toml.schema.json`.

Re-verified 2026-11-10 at `69d4a8488` (PR #43 review fixes; ADR-2190). Governed-path delta since `062487bec`: `schema/agentbox.toml.schema.json` rewrites only the `description` strings of the three `dream_machine` keys added at `062487bec` (`git_author_name`, `git_author_email`, `artefact_dir`, `:2981-2992`): the identity becomes a fallback and the artefact directory notes the legacy-path guard; no property, type, default or closure changes. The deepsec keys and the gate are untouched. The decision and status axes are unchanged. Re-run: `git diff 062487bec..69d4a8488 -- schema/agentbox.toml.schema.json`.

Re-verified 2026-11-10 at `571c0ad43` (PR #45, ADR-2191, the Bend toolchain). Governed-path delta since `69d4a8488`: `agentbox.toml` gains `[toolchains].bend = true`; `flake.nix` gains `bendLib` and `bendPackages`, one `++ bendPackages` in `allPackages` and one in the `toolchains` layer group, and `ENABLE_BEND` in the image environment; `management-api/lib/system-manifest.js` gains the `bend` entry (rebuild class); `schema/agentbox.toml.schema.json` gains the boolean `toolchains.bend`. Every hunk is an addition apart from one re-wrapped line in the `toolchains` layer group. The change adds a gated language toolchain and no listener, published port, mount, volume, supervisor program, secret, identity, model route, vault path, registry entry or Nostr kind, and it alters no existing gate, so what this record decides is not touched. CI on that commit passed the flake evaluation on both architectures, config validation with the TUI round trip, the contract and adapter suites and the custody rehearsal. Re-run: `git diff 69d4a8488..571c0ad43 -- <verified_paths>`.

Re-verified 2026-11-11 at `237178730` (ADR-2192, ADR-2193, ADR-2194 at `04638a618`; ADR-2195 at this commit). Governed-path delta since `571c0ad43`: `agentbox.toml` gains `[skills.routing] scope = "all"` (ADR-2192) and `cad = false`, `cad_print = false` under `[skills.spatial_and_3d]` (ADR-2195); `flake.nix` gains `supervisordLauncher`, listed ahead of `pythonRuntimeEnv` in `pythonBasePackages` (ADR-2193: PID 1 is started by the runtime env's interpreter; the entrypoint's `exec supervisord` line is unchanged), `motionRenderPkg` in `skillToolPackages` (ADR-2194), and the CAD gate (ADR-2195): `cadLib`, `cadEnabled`, two gated additions to `spatialPackages`, a gated `[program:cad-engine]` block bound to `127.0.0.1:3245`, gated `/usr/share/fonts` links and `ENABLE_CAD` in the image environment; `management-api/lib/system-manifest.js` rewords the skill-router summary for the scope setting and gains the `cad` and `cad-print` entries (both `rebuild`); `schema/agentbox.toml.schema.json` gains the `scope` enum under `skills.routing` and the `cad` and `cad_print` booleans under `skills.spatial_and_3d`; `scripts/agentbox-config-validate.js` gains one block, E084, rejecting a `[skills.routing].scope` outside `registered` and `all`. The changes add a routing scope setting, a launcher for PID 1, one Rust skill tool and a gated-off CAD feature. They add no published port, mount, volume, secret, identity, model route, vault path, registry entry or Nostr kind, and alter no existing gate, so what this record decides is not touched. Run on this commit in the container: the configuration jest suites (294 passed), `skill-lint`, `skill-count-check`, the manifest validator, the egress register check, the secret inventory, the crate licensing check, the role-isolation and runtime-contract shell tests, `python-runtime-path` and `cad-launcher`. The flake was NOT evaluated (no Nix in the container) and no image has been built from it. The decision and status axes are unchanged. Re-run: `git diff 571c0ad43..237178730 -- <verified_paths>`.

Re-verified 2026-11-11 at `1e7d1d2b2`. Governed-path delta since `237178730`: `agentbox.toml` only, where `[skills.spatial_and_3d]` `cad` and `cad_print` go from `false` to `true` (ADR-2195, operator's decision) and their comment is reworded. No other key changes. The gated additions this turns on are the ones the previous note describes as gated off: the CAD launcher, wheelhouse and Xvfb in `spatialPackages`, `[program:cad-engine]`, the `/usr/share/fonts` links and, for `cad_print`, OrcaSlicer. None has been evaluated or built. The manifest validator and `tests/config/cad-launcher.test.sh` (35) pass on this commit.

Re-verified 2026-11-11 at `a1d16473e` (skill-estate audit). Governed-path delta since `1e7d1d2b2`: `agentbox.toml` sets `[system_one.consumers].skill_intent = false` (it doubled each routed turn's input for a blind pick that was never adopted; identical picks on the 86 labelled cases at half the cost) and rewords one comment under `[skills.routing]` (the hook is registered with an 8 s timeout); no other key changes. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint and its self-test, skill-count, routing-table, the manifest validator, the router jest suites (104) and configuration jest (301), corpus and parity tests (the corpus's baked-versus-repo comparison fails in this container until the next rebuild carries the new descriptions; CI has no baked tree and skips it). The decision and status axes are unchanged.

Re-verified 2026-11-11 at `924f4282a` (ADR-2196). Governed-path delta since `a1d16473e`: `agentbox.toml` rewords the `[skills.routing].label_log` comment to record that EXP-B8 is over (the key was already `false`); no key changes; `flake.nix` adds `semgrep`, `gitleaks`, `trivy` and `jujutsu` to the ungated `basePackages`; removes `codexMcpPkg`, its `npmServicePackages` entry and its copy into the openai-codex skill folder (the codex CLI, `toolchains.codex` and the codex-plugin-cc payload are unchanged); and gives `[program:podcast-cron]`'s `environment=` PATH util-linux and `vaultPackages` via `lib.makeBinPath`; `management-api/lib/system-manifest.js` drops the openai-codex MCP server from the codex toolchain summary. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (124), skill-count, routing-table, the manifest validator, router and configuration jest, the corpus test (its baked-versus-repo comparison fails in-container until the next rebuild), and the agentbox-manifest and podcast-ingest cargo tests. The Nix changes are not evaluated or built. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `0ed05167b` (ADR-2196, removal of the dead `skills.browser.playwright` switch). Governed-path delta since `924f4282a`: `agentbox.toml` removes `[skills.browser].playwright` and its comment (the key was `false` and drove no skill); `flake.nix` drops `playwright` from the security-exception filter and `ENABLE_PLAYWRIGHT` from the image environment (the playwright skill is gone and local browsers are forbidden here); `schema/agentbox.toml.schema.json` removes the `skills.browser.playwright` property and the `security.exceptions.playwright` block; `scripts/agentbox-config-validate.js` removes `playwright` from its exception feature map and known gates. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator, manifest catalogue, configuration jest (301), agentbox-manifest cargo tests (235), skill lint (124). The flake edits are two whole-line deletions, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `f475e0b8e` (ADR-2196, removal of the dead `skills.browser.qe_browser` switch). Governed-path delta since `0ed05167b`: `agentbox.toml` removes `[skills.browser].qe_browser`; `flake.nix` drops `ENABLE_QE_BROWSER` from the image environment (nothing read it); `schema/agentbox.toml.schema.json` removes the `skills.browser.qe_browser` property. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator (live and default manifests), manifest catalogue, configuration jest (301), the TUI non-interactive validation (5), agentbox-manifest cargo tests (235). The flake edit is one whole-line deletion, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `2c4b365b4` (ADR-2196, second pass). Governed-path delta since `f475e0b8e`: `flake.nix` puts `torch-bin` and `torchvision-bin` inside `pythonRuntimeEnv` behind `[skills.data_science].pytorch` (replacing a bare, unimportable package), adds `openssl.bin`, `gdal`, `pngquant`, `bun` and `manim` to `basePackages`, `trunk`, `cargo-leptos`, `leptosfmt` and `rust-analyzer` to `wasmPackages`, `arnisPkg` (lib/arnis.nix, pinned v3.4.0) to `skillToolPackages`, and drops the lichtfeld comment from the GPU-wrap list. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (123), skill-count, routing-table, manifest validator and catalogue, configuration jest (301), corpus and parity tests (the baked-versus-repo comparison fails in-container until the rebuild), system-one-eval. arnis's source hash was reproduced independently with scripts/nar-hash.py, which also reproduces the pinned StatCraft hash. The Nix is not evaluated or built. The decision and status axes are unchanged.

## Scoped source check — 2026-11-16

The only change to this record's governed paths since its previous `verified_commit` is `25f751250` plus `e188960d9` (a `flake.nix` PATH edit for the same leg) (the diagram-review audit leg: `[diagram_review]` keys `gemini_*` renamed `audit_*` with aliases, `producer_family` added, system-manifest and setup-seed text, a supervisor comment; ADR-2131 amendment of the same date). Checked mechanically: nothing else touched these paths in between. The change does not concern this record's decision, and its claims were not otherwise re-read. Decision and status axes are unchanged.

Re-verified 2026-11-17 at 8c895455a: `agentbox.toml` changes only inside `[system_one]` (`backend` `typesafe` to `laya`, `local_only` filled with eighteen consumers), and `flake.nix` vendors the governance contract module into the management-api and nostr-bridge packages and adds `AGENTBOX_RELAY_ALLOWED_PUBKEYS` to the management-api supervisor environment; this record makes no claim about it.

## Scoped SystemScape mount review — 2026-11-18

Reviewed at `de01d60a408b9eb057a3b6257aabd9f764671c94`; governed deltas: flake.nix.
The reviewed source delta is limited to the read-only SystemScape settings mount
and its boot-time link, plus the 0.4.0 package pin and exact upstream lock.
No published port, credential, identity, role or adapter authority changes.
Package tests (49), hosts-layer checks (8), actual boot-block fixture and
persistent-volume checks passed. Production mount acceptance remains separate;
this scoped review does not re-audit unrelated history or promote status axes.

## Re-verification — 2026-11-20 at `f6a87328266381a2f2f1bf6ddf7050ebd72eda49`

Governed delta: `flake.nix` changed in one line, `:3169`: the `[program:nip98-proxy]` supervisor `environment=` gains `NIP98_PROXY_REQUIRE_CONFIG="1"` (W3-05, ADR-2210). One line replaces one line, so no `flake.nix` citation moves, and nothing else in the file changed. This record makes no claim about the proxy's supervisor environment or its config projection. The Decision is unchanged and no claim of this record is falsified by the JOURNAL-LOCK (ADR-2211), W3-05 (ADR-2210) or Podkey-policy (ADR-2212) merges. Commands run: `git diff 2ebc3859c..f6a873282 -- flake.nix agentbox.toml schema/agentbox.toml.schema.json scripts/agentbox-config-validate.js management-api/lib/system-manifest.js scripts/visioncraft-deepsec-gate.sh services/agentbox-manifest/src/deepsec_gate.rs skills/visioncraft/references/deepsec.md .github/workflows/deepsec.yml lib/visioncraft.nix config/visioncraft-source.json lib/lockfiles/visioncraft-0.3.0.Cargo.lock tests/config/visioncraft-deepsec.test.mjs`. Re-run the diff to reproduce.

## Re-verification — 2026-11-20 at `0913d5458837d8c4d1fa4b5b3e52b70e7975cb5a` (closeout branch)

Governed delta: `flake.nix` changed only in a comment in the generated compose file's header (R-025, the optional `claude-zai` sidecar, `:4164-4169`): comment text, one line longer, so `flake.nix` lines after `:4165` move by +1. No program, port, mount, environment value or derivation changes. Citations in this record to lines after these points are as of their own commit and are not renumbered. Commands run on this commit: `git diff 6a73c5a73..0913d5458 -- <the paths above>` read in full; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified.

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

## Re-verification — 2026-11-23 at `06c2f701130aa94edf24a20f9f86de2131a0bcf4`

Governed delta since `469e55367`: `schema/agentbox.toml.schema.json`. `schema/agentbox.toml.schema.json` gains the optional `adapters.connect_timeout_ms` property (ADR-2035: one integer, or a table of per-slot integers, each at least 1) at `:101-145`. It is additive, 45 lines, so lines after `:99` sit 45 lower than at `8db362bc5`; no existing property is changed or tightened. The `deepsec` schema blocks and the security-gate paths are untouched.

Judged from `git diff 469e55367..06c2f7011 -- schema/agentbox.toml.schema.json`, read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Re-verification — 2026-11-23 (2) at `538c223973ee1aa1fb18a7521b5ea91d3e9535ac`

Governed delta since `06c2f7011`: `agentbox.toml`, `flake.nix`, `schema/agentbox.toml.schema.json`. The delta is the poker house seat's optional operator alert (`e59b51980`), plus the seat binary pin (`538c22397`, `lib/poker-citizen.nix`, not a path this record governs). `agentbox.toml` gains one commented-out `# alert_pubkey = ""` line under `[poker_citizen]` (`:2098`); no key or value changes, and lines after `:2095` sit one lower (`role_isolation = false` is now `:2616`, was `:2615`); `flake.nix` gains `pokerCitizenAlert` (`:473`) and the per-seat `alertPubkey` (`:489`), each `unplaceheld (… or "")`, and appends `POKER_CITIZEN_ALERT_PUBKEY` to the `[program:poker-citizen]` and `[program:poker-citizen-<name>]` environment lines only when the value is non-empty (`:3434`, `:3449`); lines after `:468` sit three lower and lines after `:486` four lower; `schema/agentbox.toml.schema.json` declares an optional `alert_pubkey` string (pattern `^([0-9a-fA-F]{64}|npub1[0-9a-z]+)?$`) on `[poker_citizen]` (`:4281`) and on `[poker_citizen.<name>]` (`:4311`); the per-seat object keeps `additionalProperties: false`; lines after `:4277` sit five lower and after `:4302` ten lower. Every hunk is additive: one optional key under `[poker_citizen]` and `[poker_citizen.<name>]` and one environment projection; the seat opens no listener and adds no program, port, mount, volume or manifest gate. Nothing this record decides (Deepsec is the optional VisionCraft security reviewer, baked under a names-only credential policy) reads `alert_pubkey` or `POKER_CITIZEN_ALERT_PUBKEY`. Review trigger: not fired.

Judged from `git diff 06c2f7011..538c22397 -- agentbox.toml flake.nix schema/agentbox.toml.schema.json`, the hunks read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Re-verification — 2026-11-25 at `baad4cdc100777f84f09edce22698fb9573858b9`

Governed delta since `538c22397`: `agentbox.toml` only, one line. `d6b019afb` sets `[features.jev_compaction].cache_warm` from `"compact"` to `"off"` (`agentbox.toml:809`): an idle session near prompt-cache expiry is no longer compacted; threshold compaction (`compact_at_percent`, `compact_at_tokens`) and `enabled = true` (`:802`) are unchanged. The hunk is line-count neutral, so no `agentbox.toml:NNNN` citation moves.

This record bakes Deepsec as VisionCraft's optional security reviewer under a names-only credential policy. Its `[visioncraft]`/deepsec keys and the credential name lists it cites are untouched. Claim still true.

Checked with `git diff 538c22397..baad4cdc1 -- <verified_paths>` (the one hunk above), a search of this record for `cache_warm`, cache-warm, prompt-cache and idle-compaction claims (none), `scripts/agentbox-config-validate.sh agentbox.toml` (valid, 6 advisory warnings) and `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Re-verification — 2026-11-27 at `b8240a223a8d61a1aecd3df139f0636e3a9f42aa`

Governed delta since `0b8d2b188`: `agentbox.toml` only, one line. `b8240a223` sets `[features.jev_compaction].fallback` from `"rules"` to `"summary"` and extends that line's comment (`agentbox.toml:824`): a compaction that cannot get under the trigger now hands over to Claude Code's built-in summary instead of being installed. The same commit repins factrail to 0.1.3 in `lib/factrail.nix`, which is not a governed path of this record. The hunk is line-count neutral, so no `agentbox.toml:NNNN` citation moves.

This record decides: Deepsec is the optional VisionCraft security reviewer, baked under a names-only credential policy. `fallback` under `[features.jev_compaction]` is read only by the factrail projection in `config/entrypoint-unified.sh`; nothing this record decides reads it, and this record makes no claim about the compaction fallback. Claim still true.

Checked with `git diff 0b8d2b188..b8240a223 -- <verified_paths>` (the one hunk above), a search of this record for claims about the compaction `fallback` (none), `scripts/agentbox-config-validate.sh agentbox.toml` (valid, 6 advisory warnings) and `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Scoped VNC-credential re-verification — 2026-12-03

The diff to `fcace4555` (ADR-2040 follow-on) touches this record's governed paths as follows. `flake.nix` changes only two supervisor command lines: `[program:xvnc]` swaps `-SecurityTypes None` for `-SecurityTypes VncAuth -PasswordFile /home/devuser/.local/share/vnc/passwd`, and `[program:x11vnc]` swaps `-nopw` for `-passwdfile /home/devuser/.local/share/vnc/password`. `tests/config/vnc-credential.test.sh` (12 checks), `tests/security/check-listeners.test.mjs` (15) and the role-isolation supervisor and secrets-delivery contracts pass. Only this change was re-verified; existing decision, implementation and activation claims are retained, not promoted.

## Scoped derived-writer resume verification — 2026-12-03

Reviewed the governed delta through `19d3a02451c316b3e96424c251f615ed752740f4`: `agentbox.toml`. `[memory_learning].aggregate_sweep` and `pattern_distillation` return from `false` to `true` now that the ADR-2228 vocabulary rewrite is applied, and the comment above them is replaced; no other key changes. Nothing this record governs (ADR-2033 — deepsec is the executed Security gate of build-with-quality, baked as a manifest-gated CLI under a names-only credential policy) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped JunkieJarvis-investigation verification — 2026-12-04

Reviewed the governed delta through `7903ea59bcda09fa6bf8387434bc87baabd5913d`: `agentbox.toml` adds one flat key, `[sovereign_mesh].junkiejarvis_investigate = true`, with its comment, directly after `junkiejarvis_clarify_before_acting`; no other key changes; `schema/agentbox.toml.schema.json` adds the boolean property `sovereign_mesh.junkiejarvis_investigate`; no other property changes. The key gates the JunkieJarvis problem investigator (ADR-2088 amendment) and fails closed. Nothing this record governs (Deepsec is the optional VisionCraft security reviewer, baked under a names-only credential policy) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped qwen4 model-id verification — 2026-12-04

Reviewed the governed delta through `9516b9cb30ead73da53f83f4848dd89c1e0d04e3`: `agentbox.toml` changes three model ids from Qwen3.8 names to `qwen4-35b-a3b` (`[skills.ontology.condense].model`, the Loom rung of the `diagram-polish` route, `[poker_coach].model`); no key is added or removed. The Loom now serves Qwen4-35B-A3B and its façade answers any model name, so these are naming changes behind the model-swap door. Nothing this record governs (Deepsec is the optional VisionCraft security reviewer, baked under a names-only credential policy) changes meaning; the decision holds. Activation is not claimed by this source check.
