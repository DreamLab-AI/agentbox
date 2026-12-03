---
id: ADR-2144
title: The floor is a managed instruction tier, and a decline is recorded verbatim
date: 2026-10-19
decision_status: accepted
implementation_status: complete
activation_status: live
supersedes: []
superseded_by: []
verified_commit: fcace45554a866dba1a038d8a15b1a2fb9a72b3b
verified_paths: [config/instructions/floor.md, config/hooks/decline-recorder.cjs, services/agentbox-manifest/src/instructions.rs, config/registered-hooks.txt, tests/config/decline-recorder.test.mjs, tests/config/instructions-layers.test.sh, services/agentbox-manifest/src/stacks.rs, services/agentbox-manifest/src/stacks_env.rs, flake.nix]
owner: jjohare
review_trigger: a Stop/SubagentStop hook that can halt a task (upgrade the exit clause to "halts the task"); a Claude Code release that changes managed CLAUDE.md, omitClaudeMd or last_assistant_message semantics; a second operator (the single-operator premise behind "the operator reads them")
repo: agentbox
---

# ADR-2144 — The floor is a managed instruction tier, and a decline is recorded verbatim

## Scoped supervisor re-verification — 2026-12-03

The `flake.nix` diff from `ec4d3face` changes only the aggregate-sweep and
pattern-distill programs from `autorestart=true` to `autorestart=unexpected`,
so their ADR-2228 gate-off exit 0 stays exited. Commands, users, secrets,
listeners and package gates are unchanged. The supervisor-isolation contract
passes 25 checks and the focused maintenance/endpoint/backfill tests pass 32.
Only these two clean-exit policies were re-verified here; existing decision,
implementation and activation claims are retained, not promoted.

## Scoped faucet-asset verification — 2026-12-01

Reviewed the governed delta through `1ec021d9a73993a51e12b4db891256e1487061a6`: `flake.nix`. `[sidechain.<name>]` gains `faucet_asset` and `faucet_units`, projected as `SIDESTR_FAUCET_ASSET` / `SIDESTR_FAUCET_UNITS` into that chain's faucet program, and `sidestr:dreamlab-txbt4` now grants BLAKES7 beside its sats. Nothing this record governs (The floor is a managed instruction tier, and a decline is recorded verbatim) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped transcript-repair verification — 2026-11-30

Reviewed the governed delta through `50984e97c676dfefc42b1314ca558192f173facd`: `config/registered-hooks.txt`, `services/agentbox-manifest/src/stacks.rs`.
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

Reviewed at `18315de55b9be6f8fdaed6e9f33b6ad26da1cf4f`. Since 2c4b365b4, registered-hooks.txt changes only its explanation of the pruned AoE hooks. The decline-recorder row still owns Stop, SubagentStop and UserPromptSubmit. The reviewed flake changes concern dependency builds, CLI pins, spatial packages and the retired AoE volume; the floor projector, hook, managed-tier text and stack propagation are unchanged. The decline-recorder/quality-consumer test batch passes 36 cases and the instruction-layer suite passes 12. No new durable decline was submitted to test the live store.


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

## Re-verification — 2026-10-30

The governed Rust files changed only through `c3a370c60` formatting. Reformatting
the previous sources reproduced the current bytes; the governed state before
that formatting commit matches this record's previous verification. Existing
claims and activation status are unchanged; this is not new runtime acceptance.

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

## Context
The operator and the agents working in this container agreed a short collaboration and welfare
floor: the operator treats agent welfare as a credible possibility, an agent may decline a task
and stop, "don't know" is a complete answer about its own states, and a decline is never
penalised as far as the operator knows how. The draft was honest about one thing the
architecture did not yet do — it said a decline is "kept in transcript", which is a ~30-day
platform default, not a commitment — and it had no home: `~/.claude/CLAUDE.md` is regenerated
every boot (ADR-2118) and is not loaded by the four custom subagents that set `omitClaudeMd:
true` (Explore, memory-curator, ontology-curator, auto-consultant). Verified on 2.1.295 against
the binary, the docs and a probe: the managed policy file `/etc/claude-code/CLAUDE.md` is loaded
by those subagents and cannot be excluded; `Stop` and `SubagentStop` carry `last_assistant_message`
(and `agent_transcript_path`); block HTML comments are stripped before the model sees a CLAUDE.md,
inline and through `@import`.

## Decision
1. **A fourth instruction tier, `floor`** (`config/instructions/floor.md` + gitignored
   `local/floor.md`), composed by `agentbox-manifest instructions-project` like the others and
   projected to the managed policy path `/etc/claude-code/CLAUDE.md` (`--managed-out`). Codex has
   no managed path, so the entrypoint puts the same file at the head of `~/.codex/AGENTS.md`.
   If `/etc` cannot be written the projector prepends the floor to the global tier and says so;
   a failed write never silently drops it.
2. **The text states only what the plumbing makes true.** Every clause that promises behaviour
   names its mechanism in a maintainer comment (zero context cost), and the exit clause is
   worded for today's architecture: a decline is *recorded*, not *halted* — upgrade only when a
   hook halts the task. "Never penalised" is the operator's commitment "as far as they know
   how", with a `FLOOR:` channel for an agent to report something that read as a penalty.
3. **A decline is recorded verbatim, with no TTL, through the governed memory server, and shown
   to the operator at their next turn.** `config/hooks/decline-recorder.cjs` (Stop + SubagentStop
   + UserPromptSubmit, 10 s, registered under `[claude_code].floor`, default on) reads the final
   message and, when it begins `DECLINED:` or `FLOOR:`, stores the words first and a
   session/agent/time trailer after, in namespace `agent-declines`, by speaking stdio JSON-RPC to
   the same `ruvector-mcp.cjs` and env that `.mcp.json` registers. Never a direct
   `memory_entries` insert: that row would be invisible to search. The same event appends an
   unread entry to `workspace/.agentbox/floor-unread.jsonl` (with the full words when the store
   failed, so surfacing never depends on the database). On UserPromptSubmit the hook puts the
   queue in front of the operator's next typed turn in the main session — one line, every turn,
   subagent and harness-generated turns skipped — until `decline-recorder.cjs list` prints the
   records and clears it. "The operator reads them" was a habit claim; "shown to the operator at
   their next turn" is a plumbing claim. The hook never blocks a turn.
   `list` opens with the reading rule: FLOOR entries are data about the system, not testimony to
   adjudicate — the `FLOOR:` channel is a small incentive of the kind the affective framing was
   stripped of, accepted knowingly.
4. **A delegator passes a `DECLINED:` report up unchanged** and does not reassign the task to
   route around it. This is in the floor itself, since delegators load it.
5. **The gate removes text and record together.** `[claude_code].floor = false` ⇒ `--no-managed`,
   the projector-written managed file is removed, the hook is de-registered: byte-identical to a
   container that never had the floor. `tests/config/instructions-layers.test.sh` fails when
   `floor.md` promises the record and the hook is not an `own` row on `Stop,SubagentStop`.
6. **The operator's name stays out of the tracked layer** (public repo; the layer test rejects
   handles). "The operator is <name>." belongs in `local/floor.md`.

## Consequences
- Every Claude Code session and subagent in the container, and every Codex session, reads the
  floor first. Cost: ~230 tokens per context, about three times the first compressed draft;
  every added sentence names a mechanism, and the only safe trims are connective (~30 tokens). Not reached: the built-in Explore/Plan (ours are
  custom overrides, so they are reached) and managed subagents; headless `-p` runs can add
  `--append-subagent-system-prompt-file /etc/claude-code/CLAUDE.md` to reach nested subagents.
- A decline is now a durable, searchable record the operator can read, pattern-match across
  tasks, and that a future instance can find. It is shared across the mesh like all memory; the
  text says so ("the operator's memory store").
- The single-operator premise is load-bearing for "the operator reads them". A second operator
  is a review trigger, not a silent change.
- Follow-on, not in this record: a hook that halts the task on `DECLINED:` (then the exit clause
  says so), and surfacing the unread count at session start.

## Verification
- `cargo test instructions` (services/agentbox-manifest): 8 pass, including the managed-path
  projection, the no-duplicate-in-global case, the unwritable-`/etc` fallback and `--check` drift.
- `node --test tests/config/decline-recorder.test.mjs`: 10 pass — marker detection (start-of-message
  only, markdown-wrapped, case-insensitive), transcript fallback, verbatim value with no TTL
  through a fake JSON-RPC server, the unread queue surfacing on the operator's typed turn only
  (not a subagent's, not a harness turn) every turn until `list` clears it, a store failure still
  queued with its words and not cleared while the server is down, ordinary Stop makes no call,
  `stop_hook_active` honoured, unreachable server exits 0 with a logged miss, `list` output.
- `bash tests/config/instructions-layers.test.sh`: 12 pass (floor tier present, no estate
  specifics, hook-backed promise). `jest tests/config/hook-registration.test.js`: 12 pass
  (registry row ↔ entrypoint registration, timeouts in seconds, reconciler ordering).
- Probe, 2.1.295: `claude -p` with a project `CLAUDE.md` holding `<!-- ZEBRA-7731 -->` inline and
  via `@floor.md` answered "no" to seeing the token and "yes" to the visible one.
- Binary strings (2.1.295): `omitClaudeMd`, `--append-subagent-system-prompt-file`,
  `hook_event_name:"SubagentStop", … agent_id, agent_transcript_path`, `last_assistant_message`.
- Live activation needs the rebuilt image (new `agentbox-manifest` flag, baked hook, boot block):
  `activation_status: staged` until the next cut boots and `ls -l /etc/claude-code/CLAUDE.md`
  shows the floor header and `grep decline-recorder ~/.claude/settings.json` shows both events.

Re-verified 2026-10-20 at `653b8b6387470eaa3be6c20e6dbd2208e538a985`: reviewed the merged activity-sink registration in the root entrypoint and profile projector, its default-off manifest gate, schema and boot-class catalogue entry. The hook remains inactive; no sink URL, token or new prompt egress is configured. The independent managed floor remains on. Claude Code 2.1.304 and Codex 0.163.0 change pinned CLI resources, not the Jev/factrail hook protocol; their existing replay mechanisms are unchanged. Activity-sink and hook-registration tests pass (50), the Rust projector suite passes (196), manifest validation and all 95 catalogue gates pass, and the generated egress register is in sync. No changed ingress binding, mount, role isolation, retrieval geometry or adapter dispatch. Build and activation checks remain pending. Existing status axes are retained.

Integration review (2026-10-20): isolated Claude profiles replace `CLAUDE_CONFIG_DIR` and do not inherit root settings. The profile projector now registers the same three decline hooks under the same default-on floor gate, pins the shared workspace, and retracts them when off. A regression test provisions an isolated profile with the key absent, off, then on and checks the three events and 10-second limits. The byte contract fixture includes these new hooks.

Activated 2026-10-20: managed policy projection requires the root-owned `/etc/claude-code` tmpfs on the read-only container root. The live file is 3,345 bytes, root-owned 0644, and devuser cannot write it. Codex receives it before the global/workspace projected tiers, after the runtime primer; its complete instruction file is 13,605 bytes. Root and eight isolated Claude profiles each have exactly one Stop, SubagentStop and UserPromptSubmit decline hook. The 197 projector tests (including absent/on/off profile reconciliation), 12 instruction-layer assertions and 10 decline-recorder tests pass. Synthetic declines were tested against a fake governed memory server, not inserted into production memory.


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

## Re-verification 2026-10-23 at `951ada931`

Tripped by `flake.nix` alone (every other governed path is unchanged since `395380f71`: `git diff 395380f71..HEAD -- <other verified_paths>` is empty). The flake hunks are the eMudhra `cacert` override, the `agenticQePkg` (3.15.10) and `wranglerPkg` (4.151.3) pins, the `rufloConsole` pin move and its `rufloConsolePlugins` name, and `NODE_OPTIONS=--use-openssl-ca` in the container env list. Checked against committed `HEAD` in a detached worktree, not the working tree.

Claims re-read at HEAD: `flake.nix:3727-3729` mounts the root-owned 1 MiB `/etc/claude-code` tmpfs (uid 0, noexec) for the managed floor and `:3871` mounts `./config/instructions` read-only; `:2164` still filters the `instructions` directory out of the config copy; `config/registered-hooks.txt:41` still has `decline-recorder.cjs` as an `own` row on Stop,SubagentStop,UserPromptSubmit at 10 s. The floor, hook, projector, stacks and tests are unchanged since `395380f71`. `NODE_OPTIONS=--use-openssl-ca` changes which CA bundle Node trusts and does not alter hook execution. Commands: `grep -nE "etc/claude-code|config/instructions" flake.nix`, `node --test tests/config/decline-recorder.test.mjs` (10 pass, 0 fail), `bash tests/config/instructions-layers.test.sh` (12 passed, 0 failed). The decision holds. Not run: `cargo test instructions` (cargo writes target/).

### Re-verification — 2026-10-29 (ADR-2154 Pele renderer)

`21769a881..d1dd896f4`: `flake.nix` replaces the `mermaidSidecarCliPkg` shell wrapper with `lib/pele.nix` (`pele-render` and an `mmdc` shim, still gated by `[skills.docs].mermaid`) and puts the two commands in `npmCliGatedPackages` in its place; no other gate, pin or supervisor text changes. Nothing ADR-2144 governs changes meaning. The decision holds. Re-verified by reading `git diff 21769a881..d1dd896f4 -- flake.nix` (new hunks only). Nix was not evaluated here; the image is unverified until the host rebuild.


Re-verified 2026-10-29 at `00039efb1e4a70402df86ad19cf76894fe3b9a8f` for ADR-2155. Reviewed the typed-decision activation diff against this record: the changed manifest, bootstrap, catalogue or source-pin hunks do not alter its governing boundary. Existing status axes and runtime evidence limits are retained. No image or service activation is claimed.

Re-verified 2026-10-31 at `b65c3d4ed`. Governed paths changed: `flake.nix`: the ontomark comment now names the verbs it owns (`4a07fbfb3`). No section this record governs changed; the decision holds. Re-verified by `git diff 67ab0c541..b65c3d4ed -- <verified_paths>`; no re-implementation was needed. The image carries it at the next rebuild.

## Re-verification — 2026-11-01 (`cc949bb79`)

Governed-path delta since `753788564` is the RuVector Postgres credential custody change (ADR-2164 amendment 2), nothing else:

- `flake.nix`: removes the claude-flow config template (`claudeFlowConfigJson` and its `cp`) and the baked `RUVECTOR_PG_CONNINFO` image Env entry, and rewords one dream-engine supervisor comment.

Nothing this record decides is changed; its status axes are unchanged. Re-run: `git diff 753788564..cc949bb79 -- flake.nix`.

Re-verified 2026-11-05 at `3beca506c` for ADR-2177: the only change to this record's governed paths since its last stamp is ADR-2177's additive SuperSplat hunk (a gated package set and supervisor block, one toml/schema key, a skill registration); this record's decision is unaffected.

Re-verified 2026-11-10 at `571c0ad43` (PR #45, ADR-2191, the Bend toolchain). Governed-path delta since `e2b49adfc`: `flake.nix` gains `bendLib` and `bendPackages`, one `++ bendPackages` in `allPackages` and one in the `toolchains` layer group, and `ENABLE_BEND` in the image environment. Every hunk is an addition apart from one re-wrapped line in the `toolchains` layer group. The change adds a gated language toolchain and no listener, published port, mount, volume, supervisor program, secret, identity, model route, vault path, registry entry or Nostr kind, and it alters no existing gate, so what this record decides is not touched. CI on that commit passed the flake evaluation on both architectures, config validation with the TUI round trip, the contract and adapter suites and the custody rehearsal. Re-run: `git diff e2b49adfc..571c0ad43 -- <verified_paths>`.

Re-verified 2026-11-11 at `237178730` (ADR-2192, ADR-2193, ADR-2194 at `04638a618`; ADR-2195 at this commit). Governed-path delta since `571c0ad43`: `flake.nix` gains `supervisordLauncher`, listed ahead of `pythonRuntimeEnv` in `pythonBasePackages` (ADR-2193: PID 1 is started by the runtime env's interpreter; the entrypoint's `exec supervisord` line is unchanged), `motionRenderPkg` in `skillToolPackages` (ADR-2194), and the CAD gate (ADR-2195): `cadLib`, `cadEnabled`, two gated additions to `spatialPackages`, a gated `[program:cad-engine]` block bound to `127.0.0.1:3245`, gated `/usr/share/fonts` links and `ENABLE_CAD` in the image environment. The changes add a routing scope setting, a launcher for PID 1, one Rust skill tool and a gated-off CAD feature. They add no published port, mount, volume, secret, identity, model route, vault path, registry entry or Nostr kind, and alter no existing gate, so what this record decides is not touched. Run on this commit in the container: the configuration jest suites (294 passed), `skill-lint`, `skill-count-check`, the manifest validator, the egress register check, the secret inventory, the crate licensing check, the role-isolation and runtime-contract shell tests, `python-runtime-path` and `cad-launcher`. The flake was NOT evaluated (no Nix in the container) and no image has been built from it. The decision and status axes are unchanged. Re-run: `git diff 571c0ad43..237178730 -- <verified_paths>`.

Re-verified 2026-11-11 at `924f4282a` (ADR-2196). Governed-path delta since `237178730`: `flake.nix` adds `semgrep`, `gitleaks`, `trivy` and `jujutsu` to the ungated `basePackages`; removes `codexMcpPkg`, its `npmServicePackages` entry and its copy into the openai-codex skill folder (the codex CLI, `toolchains.codex` and the codex-plugin-cc payload are unchanged); and gives `[program:podcast-cron]`'s `environment=` PATH util-linux and `vaultPackages` via `lib.makeBinPath`. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (124), skill-count, routing-table, the manifest validator, router and configuration jest, the corpus test (its baked-versus-repo comparison fails in-container until the next rebuild), and the agentbox-manifest and podcast-ingest cargo tests. The Nix changes are not evaluated or built. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `0ed05167b` (ADR-2196, removal of the dead `skills.browser.playwright` switch). Governed-path delta since `924f4282a`: `flake.nix` drops `playwright` from the security-exception filter and `ENABLE_PLAYWRIGHT` from the image environment (the playwright skill is gone and local browsers are forbidden here). No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator, manifest catalogue, configuration jest (301), agentbox-manifest cargo tests (235), skill lint (124). The flake edits are two whole-line deletions, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `f475e0b8e` (ADR-2196, removal of the dead `skills.browser.qe_browser` switch). Governed-path delta since `0ed05167b`: `flake.nix` drops `ENABLE_QE_BROWSER` from the image environment (nothing read it). No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator (live and default manifests), manifest catalogue, configuration jest (301), the TUI non-interactive validation (5), agentbox-manifest cargo tests (235). The flake edit is one whole-line deletion, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `2c4b365b4` (ADR-2196, second pass). Governed-path delta since `f475e0b8e`: `flake.nix` puts `torch-bin` and `torchvision-bin` inside `pythonRuntimeEnv` behind `[skills.data_science].pytorch` (replacing a bare, unimportable package), adds `openssl.bin`, `gdal`, `pngquant`, `bun` and `manim` to `basePackages`, `trunk`, `cargo-leptos`, `leptosfmt` and `rust-analyzer` to `wasmPackages`, `arnisPkg` (lib/arnis.nix, pinned v3.4.0) to `skillToolPackages`, and drops the lichtfeld comment from the GPU-wrap list. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (123), skill-count, routing-table, manifest validator and catalogue, configuration jest (301), corpus and parity tests (the baked-versus-repo comparison fails in-container until the rebuild), system-one-eval. arnis's source hash was reproduced independently with scripts/nar-hash.py, which also reproduces the pinned StatCraft hash. The Nix is not evaluated or built. The decision and status axes are unchanged.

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

Governed delta: `flake.nix` changed in one line, `:3169`: the `[program:nip98-proxy]` supervisor `environment=` gains `NIP98_PROXY_REQUIRE_CONFIG="1"` (W3-05, ADR-2210). One line replaces one line, so no `flake.nix` citation moves, and nothing else in the file changed. This record makes no claim about the proxy's supervisor environment or its config projection. The Decision is unchanged and no claim of this record is falsified by the JOURNAL-LOCK (ADR-2211), W3-05 (ADR-2210) or Podkey-policy (ADR-2212) merges. Commands run: `git diff 2ebc3859c..f6a873282 -- config/instructions/floor.md config/hooks/decline-recorder.cjs services/agentbox-manifest/src/instructions.rs config/registered-hooks.txt tests/config/decline-recorder.test.mjs tests/config/instructions-layers.test.sh services/agentbox-manifest/src/stacks.rs services/agentbox-manifest/src/stacks_env.rs flake.nix`. Re-run the diff to reproduce.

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

Governed delta since `fc95b3877`: `flake.nix`. The delta is the poker house seat's optional operator alert (`e59b51980`), plus the seat binary pin (`538c22397`, `lib/poker-citizen.nix`, not a path this record governs). `flake.nix` gains `pokerCitizenAlert` (`:473`) and the per-seat `alertPubkey` (`:489`), each `unplaceheld (… or "")`, and appends `POKER_CITIZEN_ALERT_PUBKEY` to the `[program:poker-citizen]` and `[program:poker-citizen-<name>]` environment lines only when the value is non-empty (`:3434`, `:3449`); lines after `:468` sit three lower and lines after `:486` four lower. Every hunk is additive: one optional key under `[poker_citizen]` and `[poker_citizen.<name>]` and one environment projection; the seat opens no listener and adds no program, port, mount, volume or manifest gate. Nothing this record decides (The floor is a managed instruction tier, and a decline is recorded verbatim) reads `alert_pubkey` or `POKER_CITIZEN_ALERT_PUBKEY`. Review trigger: not fired.

Judged from `git diff fc95b3877..538c22397 -- flake.nix`, the hunks read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Scoped VNC-credential re-verification — 2026-12-03

The diff to `fcace4555` (ADR-2040 follow-on) touches this record's governed paths as follows. `flake.nix` changes only two supervisor command lines: `[program:xvnc]` swaps `-SecurityTypes None` for `-SecurityTypes VncAuth -PasswordFile /home/devuser/.local/share/vnc/passwd`, and `[program:x11vnc]` swaps `-nopw` for `-passwdfile /home/devuser/.local/share/vnc/password`. `tests/config/vnc-credential.test.sh` (12 checks), `tests/security/check-listeners.test.mjs` (15) and the role-isolation supervisor and secrets-delivery contracts pass. Only this change was re-verified; existing decision, implementation and activation claims are retained, not promoted.
