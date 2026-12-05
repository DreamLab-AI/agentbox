---
id: ADR-2165
title: VisionCraft owns the portable quality method; Agentbox supplies installation and policy
date: 2026-11-03
decision_status: accepted
implementation_status: complete
activation_status: live
supersedes: []
superseded_by: []
verified_commit: 2da5bddf8bcb370651986429769c8ee62cded775
verified_paths: [services/agentbox-manifest/src/deepsec_gate.rs, services/agentbox-manifest/src/visioncraft_source.rs, services/agentbox-manifest/src/jsonio.rs, services/agentbox-manifest/src/mcp.rs, services/agentbox-manifest/src/mcp_hub.rs, services/agentbox-manifest/tests/deepsec_gate.rs, services/agentbox-manifest/tests/aqe.rs, tests/config/visioncraft-deepsec.test.mjs, tests/config/visioncraft-aqe.test.mjs, tests/system-one/visioncraft-picker.test.mjs, config/visioncraft-source.json, lib/lockfiles/visioncraft-0.3.0.Cargo.lock, lib/visioncraft.nix, lib/agentbox-manifest.nix, flake.nix, skills/visioncraft, skills/registered-skills.txt, skills/codex-registered-skills.txt, scripts/reconcile-skills.sh, services/agentbox-manifest/src/main.rs, tests/config/visioncraft-cutover.test.mjs]
owner: jjohare
review_trigger: a VisionCraft release, a Deepsec protocol change, or discovery of a second active quality implementation
repo: agentbox
domain: GOVERNANCE-capabilities
evidence_class: source+test+runtime+deployment
acceptance_boundary: source and offline consumer checks; running image acceptance requires the subsequent rebuild Activation witnessed 2026-12-02 in image sha256:6aae0777… (contents = main 0fd2b5c6c), container started 2026-12-01T10:07:09Z; any pending-rebuild clause above is discharged by it (see the Activation witness section).
---

# ADR-2165 — VisionCraft owns the portable quality method

## Scoped supervisor re-verification — 2026-12-03

The `flake.nix` diff from `ec4d3face` changes only the aggregate-sweep and
pattern-distill programs from `autorestart=true` to `autorestart=unexpected`,
so their ADR-2228 gate-off exit 0 stays exited. Commands, users, secrets,
listeners and package gates are unchanged. The supervisor-isolation contract
passes 25 checks and the focused maintenance/endpoint/backfill tests pass 32.
Only these two clean-exit policies were re-verified here; existing decision,
implementation and activation claims are retained, not promoted.

## Activation witness — 2026-12-02

Observed read-only in the running image `sha256:6aae0777…` (contents = main `0fd2b5c6c`), container started 2026-12-01T10:07:09Z: `visioncraft 0.3.0` is on PATH, and `agentbox-manifest visioncraft-source-check` verifies the snapshot (40 files, `2c6627ce`). Not claimed: No VisionCraft run was observed. `verified_commit` is unchanged; this is runtime evidence, not a source re-verification. Probe and verbatim output: [`docs/estate-closeout/2026-12-02/activation.md`](../estate-closeout/2026-12-02/activation.md).

## Scoped faucet-asset verification — 2026-12-01

Reviewed the governed delta through `1ec021d9a73993a51e12b4db891256e1487061a6`: `flake.nix`. `[sidechain.<name>]` gains `faucet_asset` and `faucet_units`, projected as `SIDESTR_FAUCET_ASSET` / `SIDESTR_FAUCET_UNITS` into that chain's faucet program, and `sidestr:dreamlab-txbt4` now grants BLAKES7 beside its sats. Nothing this record governs (VisionCraft owns the portable quality method) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped source and deployment checks — 2026-11-29

Reviewed the governed-path delta through `7b610b630f256ae673c3d950d04690781fdcdd2a`: `flake.nix`.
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

Compared the governed delta since `538c223973ee1aa1fb18a7521b5ea91d3e9535ac`: `flake.nix`.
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


## Scoped source check — 2026-11-14

Reviewed at `18315de55b9be6f8fdaed6e9f33b6ad26da1cf4f`. Only flake.nix changed since 2c4b365b4. It updates Agentic QE from 3.15.10 to 3.15.19 and Deepsec from 2.3.10 to 2.3.12 with matching lockfiles and hashes, alongside unrelated package/build changes. The Decision now names the current AQE source pin. The immutable VisionCraft 0.3.0 payload, source checker, registration/projection and policy adapter sources are unchanged. The focused decline-recorder/quality-consumer batch passes all 36 tests, including AQE, Deepsec, cutover and picker fixtures. These are offline consumer checks; upstream model behaviour and rebuilt-image parity remain outside this receipt. Existing staged activation is retained.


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

## Context

The local build-with-quality skill combined a substantial engineering method,
host-specific policy and an executable review wrapper. Old package API claims,
inactive configuration and duplicated routing assumptions made ownership unclear.
The operator requested an independent reusable module and a hard Agentbox cutover.

## Decision

VisionCraft owns the portable Rust library/CLI and `skills/visioncraft` payload.
Agentbox consumes one immutable release recorded in
`config/visioncraft-source.json`. Its generated skill snapshot exists in source so
the router, agents and CI inspect the same text that the image bakes. It is not an
editable fork: `agentbox-manifest visioncraft-source-check` compares the exact file
inventory, SHA-256 digests and released lockfile, while Nix compares the skill to
the fetched upstream revision. Updating the release updates these together.

VisionCraft is always installed alongside Sealmap. The optional external Deepsec
binary remains gated by `[toolchains].deepsec`; its paid-review policy remains in
`[security.deepsec]`. Agentbox's Rust adapter projects that policy and environment
overrides, then executes the independent CLI. Credential values never become
policy JSON. There is one execution/receipt interpreter, maintained upstream.
The invocation is a trusted local CLI boundary: the caller owns PATH, environment,
explicit flags and selected manifest. It is not a privileged policy service;
CI/service credentials must be scoped by that caller.

The pinned upstream Agentic QE 3.15.19 package is re-enabled separately. Its
`aqe mcp` tools register directly in Claude's workspace MCP and Codex's TOML;
Ruflo coordinates work but does not stand in for AQE execution. The projector
repairs stale executable paths and removes registration when disabled or missing.
AQE task state is ephemeral (`AQE_MEMORY_BACKEND=memory`), periodic workers are
off, embedder endpoint/token overrides are cleared, and the image rejects the
optional local transformer dependency. Memory mode still runs upstream learning
logic; it does not itself disable embedding attempts. Durable shared memory
continues through the governed Agentbox MCP. No `aqe init`, template dump,
additional embedding service or broad unattended task is part of adoption.

The old build-with-quality payload and scripts are removed. Active skill, agent,
router, stack, preflight, CI and documentation references use VisionCraft. Native
boot reconciliation retires the old name only after the replacement is available;
local copies are moved to a hidden recoverable archive. Historical audit records
and the frozen BM25 parity oracle retain their original evidence.

Jev's picker reads the skill descriptions and registration manifest afresh for
each request. The generated routing table and active labelled corpus follow the
new name. Offline tests exercise the real candidate set and mocked Jev wire path;
they do not measure live model accuracy or authorise paid calls.

## Consequences

Portable changes are reviewed and released upstream before repinning Agentbox.
The release metadata and upstream protocol contract make the maintenance boundary
explicit. Agentbox retains its per-crate permissive projection implementation and
does not duplicate the portable method or external review engine. Supplied Rust
guidance keeps its original attribution in the vendored payload.

Source completion and live activation are separate. The operator will rebuild
Agentbox after the completed source gate; only then can runtime PATH, registered
skills and baked/source parity establish that the running image has cut over.

## Verification

Consumer checks cover typed policy precedence, explicit missing-manifest refusal,
literal argv/stdin and exit-code preservation, payload tampering and missing or
extra files, native-name retirement, the actual Jev candidate map and gate fixture
outcomes. The previously invalid invariants workflow was reproduced with a YAML
parser and repaired by quoting its colon-containing step name. The final source
pin consumes published VisionCraft 0.1.0, upstream commit
`9cf450c5fb82033139527ace29d5731a77d96fc7`. All 34 payload files and Cargo.lock match
that commit and the official-Nix-hashed archive. Source integrity, affected Jev,
skill, configuration/catalogue and environment checks pass. Nix parsing is verified;
full image evaluation, rebuild and runtime activation remain outstanding.

2026-11-05: the pin moves to VisionCraft 0.2.0, upstream commit
`b7e579f99e4c431b34ca911b80980b18c2e948d9`, a skill-only release adding the
browser-target (Rust to WebAssembly) reference. All 35 payload files and
Cargo.lock match that archive; `lib/lockfiles/visioncraft-0.2.0.Cargo.lock`
replaces the 0.1.0 lockfile.
Re-verified at `83637b7c3615`: `visioncraft-source-check` passes (35 files), agentbox-manifest 235 tests, VisionCraft Deepsec/cutover/AQE/picker fixtures 26/26, skill lint and routing table current. **Decision unaffected.** `verified_commit` moved to the landing commit.

2026-11-06: the pin moves to VisionCraft 0.3.0, upstream commit
`2c6627ce01d0e68bb0f48fc55a209b2c674716f1` (tag `v0.3.0`), a skill-only release
adding Rune Rust-native UI guidance (`references/rust/rune.md`) and a verified
`assets/rune-web/` scaffold. All 40 payload files and Cargo.lock match that
archive; `lib/lockfiles/visioncraft-0.3.0.Cargo.lock` replaces the 0.2.0
lockfile. **Decision unaffected.**

Re-verified at `cfa535b8c846`: `visioncraft-source-check` passes (40 files), VisionCraft Deepsec/cutover/AQE/picker fixtures 26/26, skill lint, skill count, environment inventory and routing table current; the image bake copies `path:./skills` unfiltered, so the `.tmpl` scaffold files reach the upstream `diff -r`. agentbox-manifest source is unchanged and was not rebuilt. `verified_commit` moved to the landing commit.

The independent host review also reproduced two existing projector faults.
Private JSON writes now use exclusive, unpredictable, owner-only staging files
and atomic replacement, including unchanged mirrored entries that need narrower
permissions. MCP writes share this path. Placeholder expansion accepts only exact
ASCII variable names; unsupported shell syntax remains literal, while a valid
unset name retains the documented empty-string behaviour. The red/green controls
and trust-boundary disposition are recorded in
[the host review](../developer/visioncraft-host-review.md).


A second independent review added source-inventory collision and configuration
preservation controls. Backslashes and duplicate inventory keys now refuse the
snapshot; Codex uses a formatting-preserving TOML editor and keeps unmanaged AQE
settings; malformed MCP object shapes are preserved rather than replaced.
Remaining baseline hub findings and the strict review's ERROR receipt are retained
in the host review, separately from this per-session AQE adoption.

## Scoped source re-verification — 2026-11-03

Verified source commit `c1b0c700c42596d35a1faba3074b667c1928d8fb`.

The final governed source is the actual Agentbox release-pin commit below. It binds the upstream published 0.1.0 source, NAR hash, complete 34-file payload, lockfile, Nix integration, host policy/source-check modules, AQE projection, registration and Jev tests. All 235 Rust tests, Clippy, 18 actual registry-artifact protocol fixtures, eight focused consumer cases and 71 existing Jev checks pass. The native integrity checker, official NAR repeat, three Nix parses, skill/configuration/catalogue/environment gates pass. The binary hash stayed ae5d7568af0a56e46cb134d93391d2ede856544bbead6a0d68a43d5f510dce17 through the registry fixture run. Rebuild and live baked/source parity remain the activation boundary; no production independent-review PASS is inferred from model findings or the separate tiny smoke.

Re-verified 2026-11-05 at `3beca506c` for ADR-2177: the only change to this record's governed paths since its last stamp is ADR-2177's additive SuperSplat hunk (a gated package set and supervisor block, one toml/schema key, a skill registration); this record's decision is unaffected.

Re-verified 2026-11-08 at `a0f91fba2`. Governed-path delta since `cfa535b8c`: `lib/visioncraft.nix` only. `version = pin.version;` becomes `inherit (pin) version;` (statix W04). That is the same attribute set; the pinned source, lockfile path and cargo flags are unchanged. The decision and status axes are unchanged. Re-run: `git diff cfa535b8c..a0f91fba2 -- lib/visioncraft.nix`. Nix was not evaluated here; the image is unverified until the host rebuild.

Re-verified 2026-11-10 at `571c0ad43` (PR #45, ADR-2191, the Bend toolchain). Governed-path delta since `e2b49adfc`: `flake.nix` gains `bendLib` and `bendPackages`, one `++ bendPackages` in `allPackages` and one in the `toolchains` layer group, and `ENABLE_BEND` in the image environment. Every hunk is an addition apart from one re-wrapped line in the `toolchains` layer group. The change adds a gated language toolchain and no listener, published port, mount, volume, supervisor program, secret, identity, model route, vault path, registry entry or Nostr kind, and it alters no existing gate, so what this record decides is not touched. CI on that commit passed the flake evaluation on both architectures, config validation with the TUI round trip, the contract and adapter suites and the custody rehearsal. Re-run: `git diff e2b49adfc..571c0ad43 -- <verified_paths>`.

Re-verified 2026-11-11 at `237178730` (ADR-2192, ADR-2193, ADR-2194 at `04638a618`; ADR-2195 at this commit). Governed-path delta since `571c0ad43`: `flake.nix` gains `supervisordLauncher`, listed ahead of `pythonRuntimeEnv` in `pythonBasePackages` (ADR-2193: PID 1 is started by the runtime env's interpreter; the entrypoint's `exec supervisord` line is unchanged), `motionRenderPkg` in `skillToolPackages` (ADR-2194), and the CAD gate (ADR-2195): `cadLib`, `cadEnabled`, two gated additions to `spatialPackages`, a gated `[program:cad-engine]` block bound to `127.0.0.1:3245`, gated `/usr/share/fonts` links and `ENABLE_CAD` in the image environment; `skills/registered-skills.txt` gains a comment saying the list is not the router's candidate set; no entry changes. The changes add a routing scope setting, a launcher for PID 1, one Rust skill tool and a gated-off CAD feature. They add no published port, mount, volume, secret, identity, model route, vault path, registry entry or Nostr kind, and alter no existing gate, so what this record decides is not touched. Run on this commit in the container: the configuration jest suites (294 passed), `skill-lint`, `skill-count-check`, the manifest validator, the egress register check, the secret inventory, the crate licensing check, the role-isolation and runtime-contract shell tests, `python-runtime-path` and `cad-launcher`. The flake was NOT evaluated (no Nix in the container) and no image has been built from it. The decision and status axes are unchanged. Re-run: `git diff 571c0ad43..237178730 -- <verified_paths>`.

Re-verified 2026-11-11 at `a1d16473e` (skill-estate audit). Governed-path delta since `237178730`: `skills/visioncraft/references/rust/NOTICE.md`: a skill audit edit to its own `SKILL.md` or reference (2026-11-11: descriptions sharpened for routing, statuses made honest, stale paths and tool names fixed). No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint and its self-test, skill-count, routing-table, the manifest validator, the router jest suites (104) and configuration jest (301), corpus and parity tests (the corpus's baked-versus-repo comparison fails in this container until the next rebuild carries the new descriptions; CI has no baked tree and skips it). The decision and status axes are unchanged.

Re-verified 2026-11-11 at `924f4282a` (ADR-2196). Governed-path delta since `a1d16473e`: `flake.nix` adds `semgrep`, `gitleaks`, `trivy` and `jujutsu` to the ungated `basePackages`; removes `codexMcpPkg`, its `npmServicePackages` entry and its copy into the openai-codex skill folder (the codex CLI, `toolchains.codex` and the codex-plugin-cc payload are unchanged); and gives `[program:podcast-cron]`'s `environment=` PATH util-linux and `vaultPackages` via `lib.makeBinPath`; `skills/registered-skills.txt` changes one comment (playwright gone, qe-browser live); no entry changes. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (124), skill-count, routing-table, the manifest validator, router and configuration jest, the corpus test (its baked-versus-repo comparison fails in-container until the next rebuild), and the agentbox-manifest and podcast-ingest cargo tests. The Nix changes are not evaluated or built. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `0ed05167b` (ADR-2196, removal of the dead `skills.browser.playwright` switch). Governed-path delta since `924f4282a`: `flake.nix` drops `playwright` from the security-exception filter and `ENABLE_PLAYWRIGHT` from the image environment (the playwright skill is gone and local browsers are forbidden here). No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator, manifest catalogue, configuration jest (301), agentbox-manifest cargo tests (235), skill lint (124). The flake edits are two whole-line deletions, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `f475e0b8e` (ADR-2196, removal of the dead `skills.browser.qe_browser` switch). Governed-path delta since `0ed05167b`: `flake.nix` drops `ENABLE_QE_BROWSER` from the image environment (nothing read it). No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator (live and default manifests), manifest catalogue, configuration jest (301), the TUI non-interactive validation (5), agentbox-manifest cargo tests (235). The flake edit is one whole-line deletion, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `a2ad8af5c`. Governed-path delta since `f475e0b8e`: `skills/visioncraft/references/rust/NOTICE.md` is restored to the released 0.3.0 text (the skill audit had edited the pinned snapshot); `agentbox-manifest visioncraft-source-check --root .` verifies all 40 files against the pin again. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `2c4b365b4` (ADR-2196, second pass). Governed-path delta since `a2ad8af5c`: `flake.nix` puts `torch-bin` and `torchvision-bin` inside `pythonRuntimeEnv` behind `[skills.data_science].pytorch` (replacing a bare, unimportable package), adds `openssl.bin`, `gdal`, `pngquant`, `bun` and `manim` to `basePackages`, `trunk`, `cargo-leptos`, `leptosfmt` and `rust-analyzer` to `wasmPackages`, `arnisPkg` (lib/arnis.nix, pinned v3.4.0) to `skillToolPackages`, and drops the lichtfeld comment from the GPU-wrap list. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (123), skill-count, routing-table, manifest validator and catalogue, configuration jest (301), corpus and parity tests (the baked-versus-repo comparison fails in-container until the rebuild), system-one-eval. arnis's source hash was reproduced independently with scripts/nar-hash.py, which also reproduces the pinned StatCraft hash. The Nix is not evaluated or built. The decision and status axes are unchanged.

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

## Re-verification — 2026-11-20 at `f6a87328266381a2f2f1bf6ddf7050ebd72eda49`

Governed delta: `flake.nix` changed in one line, `:3169`: the `[program:nip98-proxy]` supervisor `environment=` gains `NIP98_PROXY_REQUIRE_CONFIG="1"` (W3-05, ADR-2210). One line replaces one line, so no `flake.nix` citation moves, and nothing else in the file changed. This record makes no claim about the proxy's supervisor environment or its config projection. The Decision is unchanged and no claim of this record is falsified by the JOURNAL-LOCK (ADR-2211), W3-05 (ADR-2210) or Podkey-policy (ADR-2212) merges. Commands run: `git diff 2ebc3859c..f6a873282 -- services/agentbox-manifest/src/deepsec_gate.rs services/agentbox-manifest/src/visioncraft_source.rs services/agentbox-manifest/src/jsonio.rs services/agentbox-manifest/src/mcp.rs services/agentbox-manifest/src/mcp_hub.rs services/agentbox-manifest/tests/deepsec_gate.rs services/agentbox-manifest/tests/aqe.rs tests/config/visioncraft-deepsec.test.mjs tests/config/visioncraft-aqe.test.mjs tests/system-one/visioncraft-picker.test.mjs config/visioncraft-source.json lib/lockfiles/visioncraft-0.3.0.Cargo.lock lib/visioncraft.nix lib/agentbox-manifest.nix flake.nix skills/visioncraft skills/registered-skills.txt skills/codex-registered-skills.txt scripts/reconcile-skills.sh services/agentbox-manifest/src/main.rs tests/config/visioncraft-cutover.test.mjs`. Re-run the diff to reproduce.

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

## Re-verification — 2026-11-23 (2) at `538c223973ee1aa1fb18a7521b5ea91d3e9535ac`

Governed delta since `fc95b3877`: `flake.nix`. The delta is the poker house seat's optional operator alert (`e59b51980`), plus the seat binary pin (`538c22397`, `lib/poker-citizen.nix`, not a path this record governs). `flake.nix` gains `pokerCitizenAlert` (`:473`) and the per-seat `alertPubkey` (`:489`), each `unplaceheld (… or "")`, and appends `POKER_CITIZEN_ALERT_PUBKEY` to the `[program:poker-citizen]` and `[program:poker-citizen-<name>]` environment lines only when the value is non-empty (`:3434`, `:3449`); lines after `:468` sit three lower and lines after `:486` four lower. Every hunk is additive: one optional key under `[poker_citizen]` and `[poker_citizen.<name>]` and one environment projection; the seat opens no listener and adds no program, port, mount, volume or manifest gate. Nothing this record decides (VisionCraft owns the portable quality method; Agentbox supplies installation and policy) reads `alert_pubkey` or `POKER_CITIZEN_ALERT_PUBKEY`. Review trigger: not fired.

Judged from `git diff fc95b3877..538c22397 -- flake.nix`, the hunks read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Scoped VNC-credential re-verification — 2026-12-03

The diff to `fcace4555` (ADR-2040 follow-on) touches this record's governed paths as follows. `flake.nix` changes only two supervisor command lines: `[program:xvnc]` swaps `-SecurityTypes None` for `-SecurityTypes VncAuth -PasswordFile /home/devuser/.local/share/vnc/passwd`, and `[program:x11vnc]` swaps `-nopw` for `-passwdfile /home/devuser/.local/share/vnc/password`. `tests/config/vnc-credential.test.sh` (12 checks), `tests/security/check-listeners.test.mjs` (15) and the role-isolation supervisor and secrets-delivery contracts pass. Only this change was re-verified; existing decision, implementation and activation claims are retained, not promoted.
