---
id: ADR-2132
title: Separate non-disruptive image preparation from scoped runtime activation
date: 2026-10-06
decision_status: accepted
implementation_status: complete
activation_status: live
supersedes: []
superseded_by: []
verified_commit: 2da5bddf8bcb370651986429769c8ee62cded775
verified_paths: [agentbox.sh, scripts/runtime-delivery.*, scripts/refresh-compose.sh, config/build-registry.json, lib/image-layers.nix, flake.nix, tests/config/runtime-delivery*, .github/workflows/invariants.yml, docs/developer/incremental-builds.md]
owner: jjohare
review_trigger: layer grouping, delivery transport, candidate validation or cache retention changes
repo: agentbox
domain: BASELINE-container
---

# ADR-2132 — Incremental image delivery and explicit activation

## Scoped supervisor re-verification — 2026-12-03

The `flake.nix` diff from `ec4d3face` changes only the aggregate-sweep and
pattern-distill programs from `autorestart=true` to `autorestart=unexpected`,
so their ADR-2228 gate-off exit 0 stays exited. Commands, users, secrets,
listeners and package gates are unchanged. The supervisor-isolation contract
passes 25 checks and the focused maintenance/endpoint/backfill tests pass 32.
Only these two clean-exit policies were re-verified here; existing decision,
implementation and activation claims are retained, not promoted.

## Scoped rebuild verification — 2026-12-03

Reviewed through `f571a7d63eb30e35f6e06b75ead542e6bc98caab`: `.github/workflows/invariants.yml`.
The delta limits the endpoint gate to tracked/non-ignored source (historical
build checkouts and backup data stay untouched), fails closed on Git errors,
redacts malformed provider endpoints, and corrects a faucet-runner comment.
Five gate regressions, 87 mocked forum-agent tests, the manifest crate suite,
45 agent and 25 supervisor checks, custody and skill lint pass. Effective
Compose relay values are v2; a WebSocket handshake succeeds without sending
an event. The faucet CLI supports asset/units flags; no test grant is issued.
No port, role, memory geometry, key, grant policy or activation invariant is
changed by these fixes. Existing status axes and acceptance limits remain;
this source check does not claim live activation or an end-to-end payout.

## Scoped faucet-asset verification — 2026-12-01

Reviewed the governed delta through `1ec021d9a73993a51e12b4db891256e1487061a6`: `flake.nix`. `[sidechain.<name>]` gains `faucet_asset` and `faucet_units`, projected as `SIDESTR_FAUCET_ASSET` / `SIDESTR_FAUCET_UNITS` into that chain's faucet program, and `sidestr:dreamlab-txbt4` now grants BLAKES7 beside its sats. Nothing this record governs (Incremental image delivery and explicit activation) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped forum-v2 relay verification — 2026-12-01

Reviewed the governed delta through `9588fda5997abaf3224c73428852fa9c5860b363`: `.github/workflows/invariants.yml`. The change repoints every forum consumer from the retired v1 workers to the v2 workers (`forum_relay_url`, `forum_auth_api`, the governance and poker relay values, code defaults, identity-port relay allow-lists), adds the `check-no-v1-forum-endpoints` invariant and corrects the JunkieJarvis start-up log's brain label. Nothing this record governs (ADR-2132 — Incremental image delivery and explicit activation) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped transcript-repair verification — 2026-11-30

Reviewed the governed delta through `50984e97c676dfefc42b1314ca558192f173facd`: `.github/workflows/invariants.yml`.
The boot/profile changes add only the silent PostCompact, Stop and SessionEnd
repair hooks and a detached 45-day transcript sweep (ADR-2226). Typed UUID
validation and an fsynced write-ahead undo journal guard same-length edits;
journal failure leaves history untouched. Public repair switches/paths are
classified, the profile golden includes the three hooks, and CI runs the
11-case repair suite. The manifest crate tests, 45 agent reconciliation checks,
boot and supervisor contracts, custody inventory and port gates pass.
Existing adapters, model pins, memory geometry, role authority, published ports
and persistent mounts are unchanged. The native-compactor circuit breaker
remains an upstream limitation, not a claimed fix. Existing status axes and
unrelated acceptance limits remain; activation is not claimed by this source check.

## Scoped CI verification — 2026-11-29

Reviewed through `33daf858a91f3809db66b18ef918091861ba321c`. The workflow delta only adds
Ruflo helper-copy/no-mods regression tests and their path triggers. Existing
port, source-match, mount and non-disruptive activation gates are unchanged.
Nine permission tests pass; patched init and forced re-init succeed as uid 1000
in an isolated image with no network, credentials or production volumes.
No whole-system acceptance or change of status is claimed.

## Scoped source and deployment checks — 2026-11-29

Reviewed the governed-path delta through `7b610b630f256ae673c3d950d04690781fdcdd2a`: `agentbox.sh`, `flake.nix`.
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

Compared the governed delta since `c556773556095e0b7a6e5736f28f1c95acf39ce9`: `flake.nix`.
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


## Scoped verification — 2026-11-15

Reviewed at `ab215574f23c597e040cbff9cc3bacd88a2e0ced`. The only governed
delta since the prior stamp adds measured phase timings and a platform-layer
cost warning to `docs/developer/incremental-builds.md`. Layer grouping,
transport, candidate validation and cache-retention code are unchanged.
The release from `c254a24bf` exercised preparation while the old container kept
running, offline candidate checks, source/image/configuration guards, scoped
activation and persistent-mount equality. Runtime readiness and MCP, Gemini,
synthetic terminal rendering, CUDA/NVENC and QGIS probes pass. Targeted delivery
tests pass again. Data volumes, caches and recovery images are retained; no
cleanup or rollback was performed. The timed preparation excludes PR/CI work
and the earlier superseded attempt; it is not total maintenance wall time.

## Scoped source check — 2026-11-14

Reviewed at `0b97c79c2a2cab3a72e165a8110fc89392611014`. Preparation adds nix --keep-going so independent derivations populate the cache after another fails; required build failures still prevent preparation success. The fixture asserts that flag. Reviewed flake changes include cold-build repairs and package pins; developer notes add explicitly scoped warm/cold timings. All 48 delivery/listener/launch fixtures pass. No image build, activation, GC or cleanup ran for this review.


## Measurement-only re-verification — 2026-11-10

Reviewed `571c0ad43..60aa1136a` over every governed path. Only two measured
deployment rows were added to `docs/developer/incremental-builds.md`; the
delivery implementation, layer grouping, validation and retention are unchanged.
The rows reproduce the clean Nov 9 and Nov 10 receipts' aggregate timings and
layer sizes, not invented per-layer durations. The Nov 10 host prepare/activate
cycle preserved the mount contract and sidecars; readiness is healthy with no
degraded requirements. Runtime/persistence tests pass 25/25. Status axes remain
unchanged. This is post-deployment evidence for the image sourced at `f707c5690`.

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

## External review reconciliation — 2026-11-02

The external overview's fixed four-layer image and flake line count describe an older tree. At `eb570ca93`, grouping comes from `lib/image-layers.nix`; `scripts/runtime-delivery.cjs:31-45,205-206` reports actual layers and compares loaded RootFS diff IDs. A read-only observation on 2026-11-02 matched the active receipt's clean sourceCommit `eb570ca93ab4a0443dcfb0def35ac47493b059d6` and imageId `sha256:bdf63be07f48df77d2d4fe5bee93823e177230d03dc230e331d0ec42732bcdd2` to the running container. That receipt has five layers and activation time 18:34:18 UTC. This establishes the Agentbox activation only; it does not certify sidecars, XR, or newer producer dependencies. In particular `lib/solid-pod-rs.nix:58` still pins `76ab7aab3e882f32508b2461b3f51e4c09bdcfa1`, before the Solid mirror-publication repair at producer main `9b6143c`.

This is a scoped assessment; existing whole-record verification fields are retained.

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

## Re-verification — 2026-10-15

The only changed hunk in the governed agentbox.sh adds `security` to the subcommand allowlist (ER-14); its existing scanner dispatch is unchanged. CLI regression checks pass, and all 23 runtime-delivery tests pass. Instruction projection, executable volumes, image evidence and vendor routing are unchanged.
Source anchor: `df584b3fd`. Existing status axes and deferred work remain unchanged.


## Context

The previous 42.3 GiB image repeated 392 store paths between layers. A deployment
with 102 of 104 layers unchanged still spent roughly 27 minutes exporting and
loading it. Frequently edited application paths shared a 9.5 GiB layer with
heavy dependencies. The rebuild command stopped the stack before building and
ran broad cleanup afterwards.

## Decision

Keep Nix and the repository. Exclude prior closures from each ordered image
layer; put stable platform dependencies before toolchains, CLIs and services,
with application/configuration paths last. Preserve every enabled capability.

`prepare` builds and imports a candidate without stopping/recreating Agentbox or
its sidecars. The default incremental transport is a digest-pinned, loopback-only
host registry cache, not a runtime service or durable-state adapter. A separate
`activate` validates the receipt and replaces only Agentbox using merged Compose.
`rebuild` composes these two operations; `--prepare-only` omits activation.

Preparation never runs production bootstrap or attaches production state to a
smoke container. Activation refuses configuration/image/container drift and
retains a recovery image. Cleanup is not part of either operation. Keep latest,
previous and last-activated candidate roots; release only older successful
workflow-owned GC-root symlinks, never data or store paths.

## Consequences

Cold population still transfers the image. Lower-layer upgrades still affect
Docker's parent chain. Local incremental delivery needs a Linux daemon; the
explicit daemon-stream fallback retains whole-image transfer costs. Registry
cache storage needs separately scheduled operator maintenance. Splitting heavy
capabilities, private binary caching and Rust artifact caching are deferred.

## Verification

`tests/config/runtime-delivery.test.cjs` (wired to the invariants workflow) exercises failure preservation, separate
preparation, offline smoke restrictions, drift rejection and scoped activation
using mocked commands. Real candidate build/import and incremental measurements
are required before declaring the host workflow verified. The production
container is intentionally not activated during this rollout.

The first rebuilt manifest measures 35.7 GiB with five non-overlapping layers.
All prior store paths are retained except the two replaced application/root
outputs. A subsequent application-source change preserves all four dependency
layer digests and changes only the 1.02 GiB final layer. These are image-manifest
measurements, not an end-to-end activation benchmark.

At `cca7ea3b1`: `node --test tests/config/runtime-delivery.test.cjs` passes 22/22 with mocked Docker and Nix, covering help without Docker calls, `--prepare-only`, option refusal, the layer-duplication report, prepare in each delivery mode leaving the live lifecycle untouched, failure preserving the previous candidate, each drift rejection before mutation, scoped activation with a recovery tag, refusal of a foreign registry, a persistent-mount migration, a layer mismatch, and GC-root release. The source-drift guard (`c49339d0e`) compares `nix eval .#runtime.outPath` with the receipt's image path. Not run: a real host `prepare`/`activate` cycle and an end-to-end timing.

See [the operator runbook](../developer/incremental-builds.md).

## Re-verification — 2026-10-07 at cca7ea3b151be3ea44907581d40271c714b07dd0

`6d3d21b05` routes `agentbox.sh` `prepare`, `activate` and `rebuild` (`agentbox.sh:1075-1076,2577-2578`) through `scripts/runtime-delivery.sh` (flock) into `scripts/runtime-delivery.cjs`. `rebuild` no longer runs `cmd_down`, `cmd_up` or `post-deploy-cleanup.sh`, and `--prepare-only` skips activation (`:279-282`). `prepare` (`:148-228`) runs `refresh-compose.sh` and `nix build .#runtime .#runtime.copyTo`. It refuses repeated store paths and pushes to the loopback, digest-pinned registry in `config/build-registry.json`; `registry()` refuses anything else and needs a local Linux socket (`:87-122`). It then checks the loaded layers against the Nix manifest and smoke-tests with `--network none --read-only` and no mounts under an overridden entrypoint (`:123-132`). It refuses promotion if the agentbox container or `agentbox.toml` changed during the run. It never calls compose `up` or `down`. `releaseOldRoots` unlinks only `/nix/store` `result*` symlinks of successful generations other than the latest, previous and active ones (`:133-147`). `activate` validates the receipt (`:229-246`). It rejects a changed configuration hash or image identity, a changed container ID or start time, and persistent-mount drift. Since `c49339d0e`, it also rejects a `.#runtime.outPath` that differs from the prepared image (`:232-233`). It then tags `agentbox:recovery-<id>`, recreates only `agentbox` with `--no-deps --pull never`, re-checks the image and mounts, and waits for `/ready` (`:247-258`). `7dadf61d7` adds `lib/image-layers.nix`, where each group excludes all earlier layers, and orders `platform`, `toolchains`, `agent-clis`, `services` in `flake.nix:4378-4402`. `mkImage` defaults `maxLayers` to 1, so application and root paths form the fifth layer. `node --test tests/config/runtime-delivery.test.cjs` passes 22 of 22, and `.github/workflows/invariants.yml:70` runs it. Every Decision clause is in code, so `implementation_status: partial` understates it. The deferred items (capability splits, binary and Rust caches) are listed as consequences, not decision. `activation_status: staged` is honest: no activation runs without an explicit `activate`, and the ADR records that production was not activated. No real host prepare/activate cycle has been measured end to end. The decision holds.

## Re-verification — 2026-10-13 at `044f1d689`

The decision holds. Every claim below was checked against the code, and the tripped hunks are unrelated to it.

Claims checked:

- prepare builds/imports a candidate without stopping or recreating agentbox or sidecars; rebuild = prepare + activate; --prepare-only omits activation
- default transport is digest-pinned loopback-only host registry; activate validates the receipt, replaces only agentbox via merged Compose with --no-deps --pull never, retains a recovery image
- cleanup is not part of either operation; GC-root release keeps latest/previous/active
- layers: lib/image-layers.nix excludes earlier layers; order platform, toolchains, agent-clis, services; mkImage maxLayers default 1 (five layers)
- tests/config/runtime-delivery.test.cjs is wired to invariants workflow and passes
- source-drift guard compares nix eval .#runtime.outPath to the receipt image path

Evidence:

- Diff to scripts/runtime-delivery.cjs is +9/-1: prepare's single nix build now also builds '.#runtime.securityEvidence' and '.#security-tools' and runs scripts/security-scan.sh report into generation/security, adding securityReport/securityBundleChecksum to the receipt. No change to activation, registry(), smoke test, drift checks, or GC-root release
- runtime-delivery.cjs (218dc12c3):258 only compose 'up' is in activate with -d --no-deps --force-recreate --pull never agentbox; no post-deploy-cleanup or 'down' references
- lib/image-layers.nix, config/build-registry.json, scripts/runtime-delivery.sh, scripts/refresh-compose.sh, invariants.yml: no diff since cca7ea3b1
- flake.nix:4502-4527 imageLayers = platform/toolchains/agent-clis/services, mkImage maxLayers ? 1 (hunks add securityEvidence/security-tools outputs and ADR-2139 programs; layer code unchanged)
- node --test tests/config/runtime-delivery.test.cjs → 23/23 pass (was 22; added security-report failure case, which asserts prepare still preserves the previous candidate and live container)
- invariants.yml:28,70 still run the test; incremental-builds.md hunk adds a 'Security report' section only
- agentbox.sh hunks: cmd_up/cmd_build call security-scan.sh report; cmd_rebuild/prepare/activate still delegate to runtime-delivery.sh (:1079-1080, :2682-2683)

Commands run: `node --test tests/config/runtime-delivery.test.cjs`

Not checked, and notes: Cosmetic drift only: re-verification section cites 22/22 tests and flake.nix:4378-4402 / runtime-delivery.cjs line spans that have shifted (tests 23/23; layers now flake.nix:4502-4518); and prepare's nix build is now '.#runtime .#runtime.copyTo .#runtime.securityEvidence .#security-tools' (still one nix call, still non-disruptive). No real host prepare/activate cycle can be run here (needs Docker/Nix/host).

Checked at `218dc12c3` by reading each claim against the code, not by the staleness diff alone. Stamped at `044f1d689`, which adds only the gate fixes in `config/custody/env-classes.json`, the `check-manifest-catalogue` baseline, `services/agentbox-vex`'s README and licence notice, a stale `agentbox.toml` comment, a stale `paths` example in the ontology-augment docs, and the grounding test's stub.

**Re-verified 2026-10-16 at `efa293b8799b`.** The only change to a governed path is the sidecar-first Blender work (ADR-2142): `agentbox.toml` gains `[skills.spatial_and_3d].blender_local = false`; `flake.nix` narrows one `lib.optionals` condition (`wrapGpuBin pkgs.blender` now needs `blender && blender_local`), adds one `ENABLE_BLENDER_LOCAL` env line and reworks a comment; `schema/agentbox.toml.schema.json` gains the `blender_local` boolean; `management-api/lib/system-manifest.js` gains a `blender-local` catalogue entry and a corrected `blender-mcp` summary. Image layer composition only: the next `prepare` drops the Blender layer because `blender_local = false`. The prepare/activate flow, retained candidate and recovery images and the mount rules are unchanged. The decision holds. Re-verified by `git diff <previous verified_commit>..efa293b8799b -- <verified_paths>`; no re-implementation was needed.

Re-verified 2026-10-19 at `dfe78f0766e52ae6cfbae32c395e22c9590d6785`: Reviewed governed-path changes: the flake only repins the vault source; the entrypoint delta corrects the role-isolation class comment; the catalogue makes the baked privilege change rebuild-class. No ingress, retrieval geometry, capability gate, image-delivery or subsystem runtime configuration is changed by those deltas. Existing implementation and activation statuses are retained.

Re-verified 2026-10-19 at `52183d76fde866ab1f05aea524aeea33d8573c3f`: The reviewed flake delta adds the local-cuda-gated stable nvcc link, and the entrypoint/catalogue propagate and describe its scoped host compiler. Backend and wrapper gates pass (23 and 21 assertions); no ingress, role isolation, durable adapter, retrieval or subsystem gate is changed. Image evidence will be regenerated for the new layer closure. Existing status axes are retained.

Re-verified 2026-10-20 at `61f27d5b375f9838ef7b7334e3f984d0d4a9ea70`: reviewed the governed-path delta for the managed floor (ADR-2144) and alpha.17 forge/proxy launcher (ADR-2145). The schema and capability catalogue now register these settings, with boot-class floor projection and rebuild-class forge/proxy changes. Bridge path dependencies use the same alpha.17 source as the server; the independent core-only registry dependency retains its upstream pin. Claude Code 2.1.304 and Codex 0.163.0 retain the full upstream package resources. Manifest validation, all 94 catalogue gates, 37 targeted Node tests, 12 instruction-layer assertions and skill lint pass. No ingress publication, adapter dispatch, retrieval geometry, mount or role-isolation gate changes. Build and activation evidence is pending; existing status axes are retained.

Re-verified and deployed 2026-10-20 at `dd6ff7e065a9a2851f7cfa9fa8c71305ce2a8782`: the reviewed flake/Compose delta adds only a root-owned 1 MiB tmpfs at `/etc/claude-code` so boot can project the managed floor on the read-only rootfs. Live file is uid 0, mode 0644, agent-readable and agent-unwritable; the same floor is present in the 13,605-byte Codex instructions. Root and all eight Claude profiles each register the three decline events once. Native pod alpha.17 serves `/forge` (HTTP 200), with testnet policy and zero mirror follows/announce relays; activity sink remains off. Readiness has no degradation, 32 persistent mounts are unchanged, and the other 17 containers are unchanged (speech-to-text was separately rebuilt for its tested marker-ordering fix). The image SBOM/VEX evidence was regenerated for the shipped image; this does not claim an online vulnerability scan or cover the host and sidecars. Existing decision and status axes are retained unless the record explicitly states activation below.


## Re-verification — 2026-10-21

The composition diff refreshes locked package/source versions and the Go compiler for web-researcher. Supervisor blocks, ingress bindings, adapter dispatch and persistent mounts are unchanged. The generated Compose file is byte-identical. Manifest validation, the 95 catalogue gates, 45 agent-reconciliation checks and 25 role-supervisor checks pass. This is source verification; image activation and live checks remain separate deployment evidence.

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

Re-verified 2026-10-23 at `951ada931e235ad45b61b2bef90b7e5c76f8d76c`: flake.nix delta does not touch layering. Re-read at HEAD: `imageLayers` via `lib/image-layers.nix` (flake.nix:4583) and `mkImage ... maxLayers ? 1` (flake.nix:4603). The cacert override changes one package's version string and bundle contents, not layer grouping. `node --test tests/config/runtime-delivery.test.cjs` passes 23/23 and `node --test tests/config/refresh-compose.test.cjs` passes 3/3 in a detached worktree at HEAD.

### Re-verification — 2026-10-29 (ADR-2154 Pele renderer)

`21769a881..d1dd896f4`: `flake.nix` replaces the `mermaidSidecarCliPkg` shell wrapper with `lib/pele.nix` (`pele-render` and an `mmdc` shim, still gated by `[skills.docs].mermaid`) and puts the two commands in `npmCliGatedPackages` in its place; no other gate, pin or supervisor text changes. Nothing ADR-2132 governs changes meaning. The decision holds. Re-verified by reading `git diff 21769a881..d1dd896f4 -- flake.nix` (new hunks only). Nix was not evaluated here; the image is unverified until the host rebuild.


Re-verified 2026-10-29 at `00039efb1e4a70402df86ad19cf76894fe3b9a8f` for ADR-2155. Reviewed the typed-decision activation diff against this record: the changed manifest, bootstrap, catalogue or source-pin hunks do not alter its governing boundary. Existing status axes and runtime evidence limits are retained. No image or service activation is claimed.

## Close-out 2026-10-30 — activation

`activation_status: staged → live`. The Verification section's missing item, "a real host `prepare`/`activate` cycle", has now run on the host and is the delivery path of the running container.

- Running image: `.agentbox-build/active.json` (host, read via the project bind) records `sourceCommit` `e786197ccb9f56c638d4b0181e77f33ab38b7db9`, `sourceDirty: false`, `delivery: registry`, `activatedAt` 2026-10-30T14:22:59.281Z, `imageId` `sha256:9776d2fc515c…`; `docker inspect agentbox --format '{{.Image}}'` and `$AGENTBOX_IMAGE_HASH` both return `sha256:9776d2fc515c5922cde9f7791248f731416192a6b4a66e8d6d06b15bfd5c892d`. The running container therefore runs main at `e786197cc`.
- The same receipt records `preparedStartedAt` 2026-10-30T14:13:43Z, `createdAt` 14:22:04Z, and `seconds` `{build: 125.452, pushOrStream: 9.961, pull: 61.258, smokeAndVerify: 0.521, deliveryAndSmoke: 71.968}`; `candidate.json` sits beside it and generation directories are retained.
- `docker images | grep recovery` lists `agentbox:recovery-7fb68740e2f3`. A recovery tag exists, but it cannot be dated to this cycle: Nix-built images report `Created` 0001-01-01.

Implementation axis and `verified_commit` are unchanged; the timings are one cycle, not a benchmark.

Re-verified 2026-10-31 at `b65c3d4ed`. Governed paths changed: `.github/workflows/invariants.yml`: `check-no-logseq-paths` also rejects `mainKnowledgeGraph` and `pages/` literals (`bbb942058`); `flake.nix`: the ontomark comment now names the verbs it owns (`4a07fbfb3`). No section this record governs changed; the decision holds. Re-verified by `git diff 358e5d32c..b65c3d4ed -- <verified_paths>`; no re-implementation was needed. The image carries it at the next rebuild.

## Re-verification — 2026-10-31

Re-verified 2026-10-31 at `3d27cc11e5dcbeeab9584358ab5a614f921d6dba` (evidence-gate port from VisionFlow ADR-2007, branch `adr-sprint/w10`). Governed path changed: `.github/workflows/invariants.yml`: one new step, "adr-ratchet evidence gate self-test", running `tests/config/adr-ratchet-evidence.test.sh` beside the existing adr-ratchet self-test. It touches neither this record's decision nor the steps it relies on, so the decision and status axes stand. Re-run: `git diff 75378856483d13f952569018421c4526da0aede2..3d27cc11e5dcbeeab9584358ab5a614f921d6dba -- .github/workflows/invariants.yml`.

## Re-verification — 2026-11-01 (`cc949bb79`)

Governed-path delta since `3d27cc11e` is the RuVector Postgres credential custody change (ADR-2164 amendment 2), nothing else:

- `agentbox.sh`: the ruvnet-brain ingest command line no longer passes a conninfo (the in-container client reads the password file), plus one comment.
- `flake.nix`: removes the claude-flow config template (`claudeFlowConfigJson` and its `cp`) and the baked `RUVECTOR_PG_CONNINFO` image Env entry, and rewords one dream-engine supervisor comment.

Nothing this record decides is changed; its status axes are unchanged. Re-run: `git diff 3d27cc11e..cc949bb79 -- agentbox.sh flake.nix`.

Re-verified 2026-11-05 at `3beca506c` for ADR-2177: the only change to this record's governed paths since its last stamp is ADR-2177's additive SuperSplat hunk (a gated package set and supervisor block, one toml/schema key, a skill registration); this record's decision is unaffected.

Re-verified 2026-11-08 at `a0f91fba2`. Governed-path delta since `18b79218d`: `.github/workflows/invariants.yml` only (`840468521`, `d2d39d26a`, the CI pare-back). It restricts `push` to `main`, mirrors the push path list onto `pull_request`, and adds `concurrency`, `timeout-minutes: 20` and a CI `rust-cache` step. That step is a job cache for `services/agentbox-manifest`, not the image binary/Rust caches this record defers. The runtime-delivery step is unchanged and moves from `:70` to `.github/workflows/invariants.yml:146`. Both trigger lists still name its inputs (`scripts/**`, `tests/config/runtime-delivery.test.cjs`, `config/build-registry.json`, `agentbox.sh`, `lib/**`, `flake.nix`). The decision and status axes are unchanged. Re-run: `git diff 18b79218d..a0f91fba2 -- <verified_paths>`.

Re-verified 2026-11-10 at `571c0ad43` (PR #45, ADR-2191, the Bend toolchain). Governed-path delta since `e2b49adfc`: `flake.nix` gains `bendLib` and `bendPackages`, one `++ bendPackages` in `allPackages` and one in the `toolchains` layer group, and `ENABLE_BEND` in the image environment. Every hunk is an addition apart from one re-wrapped line in the `toolchains` layer group. The change adds a gated language toolchain and no listener, published port, mount, volume, supervisor program, secret, identity, model route, vault path, registry entry or Nostr kind, and it alters no existing gate, so what this record decides is not touched. **Review trigger considered** (layer grouping). The grouping scheme is unchanged: `imageLayers` still passes platform, toolchains, agent-clis and services in that order to `lib/image-layers.nix`, which has no diff, and `mkImage` still defaults `maxLayers` to 1. Only the membership of the existing `toolchains` group grows by the gated Bend package. The layer sizes this record quotes were measured before this change and no image has been built with it. CI on that commit passed the flake evaluation on both architectures, config validation with the TUI round trip, the contract and adapter suites and the custody rehearsal. Re-run: `git diff e2b49adfc..571c0ad43 -- <verified_paths>`.

Re-verified 2026-11-11 at `237178730` (ADR-2192, ADR-2193, ADR-2194 at `04638a618`; ADR-2195 at this commit). Governed-path delta since `60aa1136a`: `flake.nix` gains `supervisordLauncher`, listed ahead of `pythonRuntimeEnv` in `pythonBasePackages` (ADR-2193: PID 1 is started by the runtime env's interpreter; the entrypoint's `exec supervisord` line is unchanged), `motionRenderPkg` in `skillToolPackages` (ADR-2194), and the CAD gate (ADR-2195): `cadLib`, `cadEnabled`, two gated additions to `spatialPackages`, a gated `[program:cad-engine]` block bound to `127.0.0.1:3245`, gated `/usr/share/fonts` links and `ENABLE_CAD` in the image environment. **Review trigger considered** (layer grouping). No layer-group definition changes. `skillToolPackages` gains `motionRenderPkg`; `spatialPackages` gains the CAD launcher, its wheelhouse closure and Xvfb only when the gate is on, which would add about 0.9 GB to that group's layer. Run on this commit in the container: the configuration jest suites (294 passed), `skill-lint`, `skill-count-check`, the manifest validator, the egress register check, the secret inventory, the crate licensing check, the role-isolation and runtime-contract shell tests, `python-runtime-path` and `cad-launcher`. The flake was NOT evaluated (no Nix in the container) and no image has been built from it. The decision and status axes are unchanged. Re-run: `git diff 60aa1136a..237178730 -- <verified_paths>`.

Re-verified 2026-11-11 at `924f4282a` (ADR-2196). Governed-path delta since `237178730`: `agentbox.sh` deletes the remote-host step that ran `npm install -g agent-browser playwright` and `npx playwright install chromium`; `flake.nix` adds `semgrep`, `gitleaks`, `trivy` and `jujutsu` to the ungated `basePackages`; removes `codexMcpPkg`, its `npmServicePackages` entry and its copy into the openai-codex skill folder (the codex CLI, `toolchains.codex` and the codex-plugin-cc payload are unchanged); and gives `[program:podcast-cron]`'s `environment=` PATH util-linux and `vaultPackages` via `lib.makeBinPath`. **Review trigger considered** (layer grouping). No layer-group definition changes; `basePackages` grows by four CLIs. Run on this commit: skill lint (124), skill-count, routing-table, the manifest validator, router and configuration jest, the corpus test (its baked-versus-repo comparison fails in-container until the next rebuild), and the agentbox-manifest and podcast-ingest cargo tests. The Nix changes are not evaluated or built. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `0ed05167b` (ADR-2196, removal of the dead `skills.browser.playwright` switch). Governed-path delta since `924f4282a`: `flake.nix` drops `playwright` from the security-exception filter and `ENABLE_PLAYWRIGHT` from the image environment (the playwright skill is gone and local browsers are forbidden here). No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator, manifest catalogue, configuration jest (301), agentbox-manifest cargo tests (235), skill lint (124). The flake edits are two whole-line deletions, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `f475e0b8e` (ADR-2196, removal of the dead `skills.browser.qe_browser` switch). Governed-path delta since `0ed05167b`: `flake.nix` drops `ENABLE_QE_BROWSER` from the image environment (nothing read it). No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator (live and default manifests), manifest catalogue, configuration jest (301), the TUI non-interactive validation (5), agentbox-manifest cargo tests (235). The flake edit is one whole-line deletion, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `2c4b365b4` (ADR-2196, second pass). Governed-path delta since `f475e0b8e`: `flake.nix` puts `torch-bin` and `torchvision-bin` inside `pythonRuntimeEnv` behind `[skills.data_science].pytorch` (replacing a bare, unimportable package), adds `openssl.bin`, `gdal`, `pngquant`, `bun` and `manim` to `basePackages`, `trunk`, `cargo-leptos`, `leptosfmt` and `rust-analyzer` to `wasmPackages`, `arnisPkg` (lib/arnis.nix, pinned v3.4.0) to `skillToolPackages`, and drops the lichtfeld comment from the GPU-wrap list. **Review trigger considered** (layer grouping). No layer-group definition changes; `basePackages` and the Rust tool list grow, and the python runtime env grows by the CUDA torch closure when `pytorch = true`. Run on this commit: skill lint (123), skill-count, routing-table, manifest validator and catalogue, configuration jest (301), corpus and parity tests (the baked-versus-repo comparison fails in-container until the rebuild), system-one-eval. arnis's source hash was reproduced independently with scripts/nar-hash.py, which also reproduces the pinned StatCraft hash. The Nix is not evaluated or built. The decision and status axes are unchanged.

## Scoped source check — 2026-11-16

The only change to this record's governed paths since its previous `verified_commit` is `25f751250` plus `e188960d9` (a `flake.nix` PATH edit for the same leg) (the diagram-review audit leg: `[diagram_review]` keys `gemini_*` renamed `audit_*` with aliases, `producer_family` added, system-manifest and setup-seed text, a supervisor comment; ADR-2131 amendment of the same date). Checked mechanically: nothing else touched these paths in between. The change does not concern this record's decision, and its claims were not otherwise re-read. Decision and status axes are unchanged.

Re-verified 2026-11-17 at 8c895455a: `flake.nix` vendors the governance contract module into the management-api and nostr-bridge packages and adds `AGENTBOX_RELAY_ALLOWED_PUBKEYS` to the management-api supervisor environment; this record makes no claim about it.

## Scoped SystemScape mount review — 2026-11-18

Reviewed at `de01d60a408b9eb057a3b6257aabd9f764671c94`; governed deltas: flake.nix.
The reviewed source delta is limited to the read-only SystemScape settings mount
and its boot-time link, plus the 0.4.0 package pin and exact upstream lock.
No published port, credential, identity, role or adapter authority changes.
Package tests (49), hosts-layer checks (8), actual boot-block fixture and
persistent-volume checks passed. Production mount acceptance remains separate;
this scoped review does not re-audit unrelated history or promote status axes.

## Re-verification — 2026-11-20 at `9263a39761c0c69e651e77ec1c91be33f015a1b5`

Governed delta: `agentbox.sh` changed only in the `browsercontainer` verbs (new `diagnose`, `health` reads 200/503, usage text and the WebGPU/display/exchange wording; ADR-2207 D5, D7); lines before ~1497 are unchanged and later ones shift by +4 after the `health` block (~:1497-1512), +9 after the `diagnose` verb (~:1542) and +10 from the usage text (~:1576) to the end of the file. `prepare`, `activate` and `rebuild` and `scripts/runtime-delivery.*` are untouched. The `agentbox.sh:1075-1076,2577-2578` in the 2026-10-07 note describe that commit, not this one; find the verbs by name. The Decision is unchanged and no claim of this record is falsified by the ADR-2207 sidecar refresh. Commands run: `git diff de01d60a4..9263a3976 -- agentbox.sh scripts/runtime-delivery.* scripts/refresh-compose.sh config/build-registry.json lib/image-layers.nix flake.nix tests/config/runtime-delivery* .github/workflows/invariants.yml docs/developer/incremental-builds.md`; `bash -n agentbox.sh` → clean. Re-run the diff to reproduce.

## Re-verification — 2026-11-20 at `f6a87328266381a2f2f1bf6ddf7050ebd72eda49`

Governed delta: `flake.nix` changed in one line, `:3169`: the `[program:nip98-proxy]` supervisor `environment=` gains `NIP98_PROXY_REQUIRE_CONFIG="1"` (W3-05, ADR-2210). One line replaces one line, so no `flake.nix` citation moves, and nothing else in the file changed. This record makes no claim about the proxy's supervisor environment or its config projection. The Decision is unchanged and no claim of this record is falsified by the JOURNAL-LOCK (ADR-2211), W3-05 (ADR-2210) or Podkey-policy (ADR-2212) merges. Commands run: `git diff 2ebc3859c..f6a873282 -- agentbox.sh scripts/runtime-delivery.* scripts/refresh-compose.sh config/build-registry.json lib/image-layers.nix flake.nix tests/config/runtime-delivery* .github/workflows/invariants.yml docs/developer/incremental-builds.md`. Re-run the diff to reproduce.

## Re-verification — 2026-11-20 at `0913d5458837d8c4d1fa4b5b3e52b70e7975cb5a` (closeout branch)

Governed delta: `flake.nix` changed only in a comment in the generated compose file's header (R-025, the optional `claude-zai` sidecar, `:4164-4169`): comment text, one line longer, so `flake.nix` lines after `:4165` move by +1. No program, port, mount, environment value or derivation changes. Citations in this record to lines after these points are as of their own commit and are not renumbered. Commands run on this commit: `git diff 6a73c5a73..0913d5458 -- <the paths above>` read in full; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified.

## ADR-2214 drift check — 2026-11-22

Compared every governed path changed by `fc95b3877` (ADR-2214). Those changes
move `/home/devuser/.gemini` from a tmpfs to the named volume `agentbox-
antigravity-state`, set `[providers.gemini].auth_mode = "oauth"`, add `gemini`
to the OAuth-capable providers, export `AGENTBOX_ANTIGRAVITY_AUTH_MODE` to the
Antigravity consultant, and correct comments and docs. No value, authority,
boundary or runtime behaviour governed by this decision changes. This is source
verification, not activation.

## Re-verification — 2026-11-23 at `06c2f701130aa94edf24a20f9f86de2131a0bcf4`

Governed delta since `fc95b3877`: `agentbox.sh`. `agentbox.sh` adds `config` to the usage text (`:62`) and to the subcommand allowlist (`:2055`). The `config)` dispatch to `cmd_config` already existed (`:2900`, `cmd_config` at `:2448`), so an existing verb is exposed and nothing else changes; lines after `:61` sit one lower than at `8db362bc5`. The prepare/activate delivery path (`up --build`, `build`, `rebuild`) and the verbs this record cites are untouched; its `agentbox.sh:1075-1076,2577-2578` citations are as of their own commit.

Judged from `git diff fc95b3877..06c2f7011 -- agentbox.sh`, read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Re-verification — 2026-11-23 (2) at `538c223973ee1aa1fb18a7521b5ea91d3e9535ac`

Governed delta since `06c2f7011`: `flake.nix`. The delta is the poker house seat's optional operator alert (`e59b51980`), plus the seat binary pin (`538c22397`, `lib/poker-citizen.nix`, not a path this record governs). `flake.nix` gains `pokerCitizenAlert` (`:473`) and the per-seat `alertPubkey` (`:489`), each `unplaceheld (… or "")`, and appends `POKER_CITIZEN_ALERT_PUBKEY` to the `[program:poker-citizen]` and `[program:poker-citizen-<name>]` environment lines only when the value is non-empty (`:3434`, `:3449`); lines after `:468` sit three lower and lines after `:486` four lower. Every hunk is additive: one optional key under `[poker_citizen]` and `[poker_citizen.<name>]` and one environment projection; the seat opens no listener and adds no program, port, mount, volume or manifest gate. Nothing this record decides (Separate non-disruptive image preparation from scoped runtime activation) reads `alert_pubkey` or `POKER_CITIZEN_ALERT_PUBKEY`. Review trigger: not fired.

Judged from `git diff 06c2f7011..538c22397 -- flake.nix`, the hunks read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Re-verification — 2026-11-25 at `baad4cdc100777f84f09edce22698fb9573858b9`

Governed delta since `538c22397`: `agentbox.sh`: the optional bonsai LLM sidecar (`adf95e15a`) adds a usage line (`:61`), `BONSAI_FILE`/`BONSAI_COMPOSE_ARGS` (`:593-594`), `bonsai` in the subcommand allowlist (`:2058`), `cmd_bonsai` (`:2314-2351`) and its dispatch (`:2941`). The diff from `538c22397` also shows `config` in the usage text (`:63`) and allowlist, which the 2026-11-23 sections already recorded on the other branch. No existing function body changes. Lines after `:60` sit two lower, after `:592` four lower, after `:2313` 43 lower, and after `:2940` 44 lower.

This record separates non-disruptive image preparation from scoped runtime activation. `prepare`, `activate` and `rebuild` still route through `scripts/runtime-delivery.sh` (`agentbox.sh:2927-2928` and `:1090`; cited `:1075-1076,2577-2578` as of `6d3d21b05`). `scripts/runtime-delivery.*`, `config/build-registry.json`, `lib/image-layers.nix`, `flake.nix` and the workflow have no diff. `cmd_bonsai up` runs its own `docker compose ... up -d --build` for the sidecar project only and does not touch the agentbox image path. Claim still true. **Count moved:** `tests/config/runtime-delivery.test.cjs` now has 24 tests, all passing; earlier sections say 23.

Checked with `git diff 538c22397..baad4cdc1 -- <verified_paths>` (only `agentbox.sh`) read in full, `node --test tests/config/runtime-delivery.test.cjs` (24 passed) and `bash -n agentbox.sh`. Citations in earlier sections are as of their own commit and are not renumbered. `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Re-verified — 2026-11-26 at `c556773556095e0b7a6e5736f28f1c95acf39ce9`

Governed delta since `baad4cdc1`: `agentbox.sh`, three lines inside `cmd_bonsai` and its usage text (`c55677355`): the health URL and the help text name port 8086 literally, and the help text no longer lists `BONSAI_PORT`. No line was added or removed, so every line citation in this record stands. `prepare`, `activate` and the delivery script are unchanged; `node --test tests/config/runtime-delivery.test.cjs` passes. Claim still true. Checked with `git diff baad4cdc1..c55677355 -- agentbox.sh` read in full and `bash -n agentbox.sh`. Decision and status axes unchanged.

## Scoped VNC-credential re-verification — 2026-12-03

The diff to `fcace4555` (ADR-2040 follow-on) touches this record's governed paths as follows. `flake.nix` changes only two supervisor command lines: `[program:xvnc]` swaps `-SecurityTypes None` for `-SecurityTypes VncAuth -PasswordFile /home/devuser/.local/share/vnc/passwd`, and `[program:x11vnc]` swaps `-nopw` for `-passwdfile /home/devuser/.local/share/vnc/password`. `tests/config/vnc-credential.test.sh` (12 checks), `tests/security/check-listeners.test.mjs` (15) and the role-isolation supervisor and secrets-delivery contracts pass. Only this change was re-verified; existing decision, implementation and activation claims are retained, not promoted.
