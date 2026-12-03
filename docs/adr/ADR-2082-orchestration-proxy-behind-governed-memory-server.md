---
id: ADR-2082
title: The governed server projects one pinned Ruflo capability; memory never crosses
date: 2026-09-07
decision_status: accepted
implementation_status: complete
activation_status: live
supersedes: []
superseded_by: []
verified_commit: 1e192d592fb639bf6581c7c69d91d0dd6603a58d
verified_paths: [mcp/servers/lib/orchestration-proxy.js, mcp/servers/ruvector-mcp.cjs, mcp/servers/lib/ruvector-gates.js, config/entrypoint-unified.sh]
owner: jjohare
review_trigger: next image rebuild (activation), a Ruflo release that changes plugin/runtime resolution or renames the swarm/agent/task/coordination tools, or any proposal to forward a memory_* tool
repo: agentbox
domain: LEARNING-memory
---

# ADR-2082 — The governed server projects one pinned Ruflo capability; memory never crosses

## Scoped transcript-repair verification — 2026-11-30

Reviewed the governed delta through `50984e97c676dfefc42b1314ca558192f173facd`: `config/entrypoint-unified.sh`.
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

## Scoped source check — 2026-11-14

Reviewed at `0b97c79c2a2cab3a72e165a8110fc89392611014`. The memory server adds independently gated evidence references and asynchronous returned-hit counters under ADR-2201; the gate table and boot projection add their flags. The orchestration dispatcher and denied-prefix boundary are unchanged. All 11 orchestration-proxy fixtures pass. The Decision now scopes gate-off identity to orchestration, rather than incorrectly freezing the entire memory tool list at 26 tools. No external memory or orchestration process was activated.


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

## Scoped source re-verification — 2026-11-03

Shared-file changes add pinned VisionCraft and direct AQE registration, retire
the unused precedent-bridge default, and extend governance custody/config
scrubbing. This record's own mechanism is retained; existing partial/staged
limitations and historical receipts are not promoted to new runtime acceptance.

Evidence: [rebuild verification receipt](../estate-closeout/adr-reverification-2026-11-03.md).
This verifies the scoped source amendment, not new whole-record runtime
acceptance. Decision, implementation and activation statuses are unchanged.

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

## Amendment — 2026-10-26 (main alignment and ruRE)

The inspected main commit `631c1557b5f325163c4f9f029a397bb30a61c730`
contains the security and ruRE plugin work; the published `ruflo` and
`@claude-flow/cli` runtime is 3.63.1. Agentbox pins that commit and runtime
together. The running manifest enables `ruflo-rure` alongside the existing
security-audit plugin, and adds the `rure` category to the existing governed
MCP child's allowlist. RuRE provides eight static-analysis tools for
user-authorized local targets. Seven only read inputs; `rure_extract_asar`
unpacks an archive into a newly created scratch directory after checking
its declared size (512 MiB) and file count (50,000). No second MCP server is registered, and the
proxy-side `memory_*`, `agentdb_*`, `embeddings_*` and `hooks_*` deny rules remain.
This is source-verified and staged; an image build and live tool-list/call check
are required before claiming activation.

## Amendment — 2026-10-23 (one capability, host-specific projections)

Ruflo is one upstream capability, not two products merely because Agentbox has
both a Nix CLI closure and a plugin-source input. The exact release identity is
projected differently for each host:

- Claude Code consumes the selected plugin payload (console, mods and swarm).
- Codex consumes only upstream plugins that actually ship a `.codex-plugin`
  surface; 3.60 does not yet provide Codex manifests for core, console or mods.
- The governed MCP server and plugin actions consume the same pinned CLI runtime.

The runtime payload remains necessary. Ruflo 3.60's `ruflo-core` plugin does not
contain the orchestration engine: `scripts/mcp-launch.cjs` resolves a local
`@claude-flow/cli`, then falls back to mutable `npx @latest`. Agentbox must never
take that fallback. Nor may installing `ruflo-core` register a second MCP server:
the existing `claude-flow` registration remains the sole memory-governed entry
and forwards only the allowlisted orchestration families.

Accordingly, future updates must align the plugin source commit, the published
`ruflo`/`@claude-flow/cli` version and the generated lock as one reviewed update.
The separate Nix inputs are packaging mechanics, not independent capabilities.
The 3.60 release branch was inspected at `856de8f3` on 23 October. Its plugin
source and CI/security gates existed and that exact commit is now the staged
plugin pin. Its npm runtime artefacts and immutable release tag did not yet
exist, so the Nix CLI closure deliberately trails at 3.57.0. The divergence is
temporary, explicit and must close before claiming a fully aligned 3.60 runtime.

## Re-verification — 2026-10-02 at caab741c6 (factrail landing, ADR-2121)

The factrail landing (ADR-2121, `b7fc2b0e5` + `caab741c6`) touched governed paths without touching this decision: `config/entrypoint-unified.sh` changes only inside the compaction section (install/uninstall factrail, store migration, key projection). No hunk falls in code this record governs, so its claims and status axes stand unchanged.

## Re-verification — 2026-10-01 (dependency refresh)

ruflo moves to 3.47.0 without a second MCP registration. The same governed server owns memory; all 11 orchestration-proxy tests pass, including denied prefixes, category filtering, unavailable-child stubs and respawn. Live child compatibility remains a deployment check.
Source anchor: `bce906199`. Existing status axes and deferred
work remain unchanged; this source/test receipt is not a new activation claim.

## Re-verification — 2026-09-29 (instruction-home migration)

The RV_ORCH_PROXY/RV_ORCH_TOOLS projection still configures the single governed claude-flow server. All 11 orchestration-proxy assertions pass with a fake child, including memory denial, missing-binary fallback and respawn. No second ruflo MCP registration was introduced. Verification anchor: `526b97dc6`. Status axes are unchanged by this source check.

## Context
`ruvector-mcp.cjs` replaced `claude-flow mcp start` as the `claude-flow` MCP server so
that every `memory_*` call rides ruvector-postgres + Xinference (ADR-2014). It kept
advertising `swarm_init`, `agent_spawn`, `task_orchestrate`, `swarm_status`,
`coordination_sync` and ten other orchestration names, but since the 2026-06-11 audit
removed the legacy server they have answered `{ ok:false, error:'unimplemented' }`.
Forty-one agent templates bind those names as `mcp__claude-flow__*`; the mesh/hive
capability the product advertises was therefore a set of honest stubs. The Nix closure
bakes ruflo v3.38, whose `ruflo mcp start` implements them and honours a category
filter (`CLAUDE_FLOW_MCP_TOOLS`, ruflo #2726). Registering ruflo as a second MCP
server would change every tool name and re-expose ruflo's SQLite `memory_*` tools.

## Decision
The governed server stays the single `claude-flow` entry. Behind the manifest gate
`[integrations.ruvector_external].orchestration_proxy` (env
`RUVECTOR_ORCHESTRATION_PROXY`) it spawns **one** `ruflo mcp start` child per
session, lazily at the client's first `tools/list`, with `CLAUDE_FLOW_MCP_TOOLS` set
from `orchestration_tools` (default `swarm,agent,task,coordination`). The child's
tools replace the stubs of the same name and are appended otherwise
(`mcp/servers/lib/orchestration-proxy.js`).

- **Memory never crosses.** `DENIED_PREFIXES` (`memory_`, `agentdb_`, `embeddings_`,
  `hooks_`, `agentic_flow_`, `ruvllm_`, `agenticow_`) is enforced on the proxy side
  regardless of the filter. The ADR-2014 access invariant is unchanged: the only
  `memory_*` tools a client can reach are the governed ones.
- **Legacy names are aliases, not fabrications.** `task_orchestrate` →
  `coordination_orchestrate`, `load_balance` → `coordination_load_balance`,
  `bottleneck_analyze` → `performance_bottleneck`, with a thin argument shim
  (`type`→`agentType` on `agent_spawn`; v2 strategies → `parallel`). A legacy name
  whose target is outside the enabled categories stays an honest stub.
- **Fail-open for orchestration only.** No ruflo binary, a failed handshake or a dead
  child ⇒ the stub list is advertised and answered exactly as before, the failure is
  logged, and memory is unaffected. The child is respawned at most three times per
  session. Memory keeps its ADR-2014 fail-closed contract.
- **Gate off ⇒ no orchestration child.** With the gate off no ruflo child is
  required or spawned, and no child tools are advertised. Governed memory tools
  keep their own independently gated schemas (including ADR-2201).
- Apply class **boot**: the entrypoint projects the gate and filter into the
  `claude-flow` env block of `.mcp.json`; a new Claude session picks them up.

## Consequences
- The 41 agent templates that call `mcp__claude-flow__swarm_init` / `agent_spawn` /
  `task_orchestrate` get real ruflo implementations without renaming.
- One extra node process per Claude session (~105 MB RSS measured, ruflo 3.38.21) and
  ~39 extra tool schemas (~7k tokens) per session. Widening `orchestration_tools`
  widens both; it is the operator's knob.
- Swarm/agent/task state lives where ruflo puts it: `<cwd>/.claude-flow/` (gitignored),
  not in ruvector-postgres. That is orchestration state, not durable memory.
- ruflo's `coordination_orchestrate` records an orchestration and says so in its
  response (`executor: "none"`); execution still happens through Claude Code's own
  agent runtime. The proxy does not hide that note.
- The runtime copy under `/opt/agentbox` is baked, so the capability is live only
  after the next image rebuild; until then sessions see the stubs.

## Verification
Verified at `ee742ade5` (the landing commit), 2026-09-07:
- `node mcp/servers/lib/orchestration-proxy.test.js` — 11 pass (pure merge/alias/deny
  rules; fake child for spawn, forward, timeout, crash-respawn, missing-binary
  fail-open).
- `node mcp/servers/lib/memory-tools.test.js` — 23 assertions pass (memory path
  untouched).
- Gate off: `tools/list` from the repo server and the baked `/opt/agentbox` server both
  return 26 tools.
- Gate on, against the baked ruflo: 59 tools (39 forwarded, 3 legacy aliases, 9 honest
  stubs). `swarm_init{topology:mesh}` → persisted swarm; `agent_spawn{type:'coder',
  name:'c1'}` → registered `agentId:'c1'`; `task_orchestrate{strategy:'adaptive'}` →
  `coordination_orchestrate` with `strategy:'parallel'`; `swarm_status` → `agentCount:1`;
  `neural_patterns` → `error:'unimplemented'`; `memory_search` → ruvector-postgres
  (`method:'hnsw-xinference'`). No ruflo child survives the server's exit.
- `node scripts/agentbox-config-validate.js agentbox.toml` and `setup/agentbox.default.toml`
  valid; `node scripts/ci/check-manifest-catalogue.js` PASS (62 gate paths).

## Re-verification — 2026-09-21 (`b680a7aeef604276af73e00e1eb5156f379530ae`)

Tripped by `config/entrypoint-unified.sh` alone (`0950527d3`, the ADR-2093 compaction block — 66 pure insertions elsewhere in the file); `orchestration-proxy.js`, `ruvector-mcp.cjs` and `ruvector-gates.js` are unchanged since the previous anchor. The boot projection is intact at `HEAD`: the gate and filter are read at `config/entrypoint-unified.sh:979-980` (`_ab_toml_bool integrations.ruvector_external orchestration_proxy` / `_ab_toml_val … orchestration_tools`) and projected into the `claude-flow` env block of `.mcp.json` at `:1115` (`RUVECTOR_ORCHESTRATION_PROXY`). Claim STILL TRUE.

## Re-verification — 2026-09-21 (`e57156a8ff72a4b84145b7de1d67d8d0c79fd41d`)

Tripped by `config/entrypoint-unified.sh` alone (`b680a7ae`, ADR-2094); the three `mcp/servers/**` paths are unchanged since the previous anchor, so the proxy's own logic — `DENIED_PREFIXES`, the alias table, the fail-open-for-orchestration-only rule — is untouched by this diff. ADR-2094's entrypoint edits are three insertions (a projector block at `:2026`, two consumer sites, and a `runtime-env.sh` line at `:2722`), all after the ruvector projection this record governs. Re-read at HEAD in a detached worktree: `:980` still reads `orchestration_tools` with `_ab_toml_val` and `:1115` still projects `RUVECTOR_ORCHESTRATION_PROXY` into the `claude-flow` env block of `.mcp.json`, which is the apply-class-`boot` mechanism decision point 6 claims. `bash -n config/entrypoint-unified.sh` → clean. Gate-off byte-identity is unaffected: nothing in the ADR-2094 additions reads or writes the ruvector gate. Claim STILL TRUE.

### Re-verified 2026-09-21 at 6669e9f3b22af1e2b651037cf39a4a551a346d3f

One governed path moved, `config/entrypoint-unified.sh`, in a COMMENT-ONLY hunk: `git diff 1639f86ab..6669e9f3b -- config/entrypoint-unified.sh` is 6 insertions and 1 deletion, all of them `#` lines. The ShellCheck directive above the jev-compaction plugin install carried its rationale inside the directive, which SC1125 rejects and which made ShellCheck ignore the whole directive; the rationale is now a separate comment above a bare `# shellcheck disable=SC2086`. No executable line changed anywhere in the file, and the shell ignores comments, so runtime behaviour is byte-identical. The entrypoint's role in this claim is the .mcp.json registration of the governed claude-flow server and the orchestration_proxy gate read; neither line is in the hunk, and the other three governed paths (orchestration-proxy.js, ruvector-mcp.cjs, ruvector-gates.js) did not move at all. Claim STILL TRUE.

## Re-verification — 2026-09-22 at d6b976271 (Sovereign Corpus landing)

**Governed changes:** `config/entrypoint-unified.sh`: exports `VAULT_REPO` (from `[vault].repo`, else derived from `VAULT_ROOT`; empty when unresolvable so the management API fails closed) and adds it to the vault-disabled `unset` list. Nothing else in boot order, gating or service start changed. **Decision unaffected** — none of these touches what this record decides. `verified_commit` moved to the landing commit. Gates at that commit: routing table current; forum e2e real mode 101/101 and stub 30/30 against this tree; management-api jest 88/88.

## Re-verification — 2026-09-26 at 6ea592ee0 (ADR-2111/2116 landing)

**Governed changes:** `ruvector-mcp.cjs` (`b25903ec8`, ADR-2111 D4) now shapes `memory_search` output (limit 5, `min_score` 0.55, 300-char snippets, protected namespaces excluded from `"*"`) and emits compact JSON; `config/entrypoint-unified.sh` moved for other records. `orchestration-proxy.js` and `ruvector-gates.js` did not move, so `DENIED_PREFIXES`, the alias table and fail-open-for-orchestration-only are untouched; the memory tools stay the governed ones. The projection still reads the gate/filter (`entrypoint-unified.sh:1054`, `_RV_ORCH_TOOLS`) into the `claude-flow` env block (`:1189-1190`).

**Deployment narrowed, Decision unchanged.** The running manifest sets `orchestration_tools = "swarm,agent"` (2026-09-25, ~185 tok/tool; `task`/`coordination` unused). The code default this record names is still `swarm,agent,task,coordination` (`orchestration-proxy.js:46`, `setup/agentbox.default.toml`, schema). Under the narrowed filter the Decision's own rule applies: `task_orchestrate` and `load_balance` (targets in `coordination`) are honest stubs in this deployment, so the first Consequence ("templates … `task_orchestrate` get real ruflo implementations") holds only for `swarm_*`/`agent_*` until an operator widens the filter. The catalogue summary (`management-api/lib/system-manifest.js:208`) still says it forwards `task_*`/`coordination_*`; that is the default, not this deployment. `node mcp/servers/lib/orchestration-proxy.test.js` → 11 passed. Claim STILL TRUE.

## Re-verification — 2026-10-02 (`a48ea407a24185f7a4f654a35e66805778acbec8`)

Tripped by ADR-2078 (pods signer signs as the sovereign identity). `config/entrypoint-unified.sh` changes only in Phase 3: an `AGENTBOX_IDENTITY_ROOT` default export before `nostr-pod-bridge bootstrap`, and a chown to devuser plus chmod 0600 of the bootstrap identity file after it (ADR-2078). It touches no section, key or phase this record governs, and the decision holds unchanged.
Re-verified by `git diff caab741c6..a48ea407a -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-10-03 (`055c06ff69b2f53bf38a67d254c048bb03599fc8`)

Tripped by custody X-1 step 1 (W0 `custody/w0-bypasses` and W1 `custody/w1-role-accounts`). `config/entrypoint-unified.sh` changed only as follows. W0: the root boot `PATH` is store-only, the workspace cargo bin is appended for devuser shells only, Stage B is one-shot and the Docker socket is gated. W1: the role-custody lib is sourced, and the `/run/secrets` and supervisor-config steps are gated on `[security].role_isolation`; flag-off statements are verbatim (ADR-2122). The orchestration-proxy registration is untouched. The decision holds.
Re-verified by `git diff 0919dc39a..055c06ff6 -- <verified_paths>`. No re-implementation was needed. The image is unverified until the owner's rebuild.

## Re-verification — 2026-10-03 (`275e12356319a9630846656580d497d53de3d38c`)

Tripped by custody X-1 step 1, W2 (`custody/w2-env-scrub`: `0965a9c8c`, `042115499`, `275e12356`; bypass 3, ROLE secrets out of PID 1's environment). `config/entrypoint-unified.sh` gains the W2 role-env block (`_AB_ROLE_ENV_VARS`, `_ab_role_env_capture` before the identity bootstrap, `_ab_role_env_scrub` on the line before `exec supervisord`, `_ab_role_key_file_own` in Phase 5c). Every function returns at its first line unless `[security].role_isolation` is on, so the flag-off boot is unchanged (RC-X1-06 compares the environment handed to supervisord byte for byte). The decision holds.
Re-verified by `git diff 055c06ff6..275e12356 -- <verified_paths>`. No re-implementation was needed. The image is unverified until the owner's rebuild.

## Re-verification — 2026-10-03 (`3b54129631067277f6363309b01cce485faa027a`, custody integration head)

Tripped by the custody integration (`custody/integration`: W0, W1, W5, W3, W7a, W8, W2, W9 and
the integration resolutions, ADR-2122). Since `275e12356` the governed paths changed as follows. `config/entrypoint-unified.sh` changed in a comment and a log line (the config's new name, `760ed01e4`). W2's role-env capture now runs `mkdir -p` on the secrets root and `mkdir -m 0700` on the role dir (`3b5412963`). That fixes shellcheck SC2174 and behaves the same. Both changes are reached only with the flag on.
The orchestration proxy and its memory fence are untouched. The decision holds. Re-verified by `git log 275e12356..3b5412963 -- <verified_paths>`
and the integration gates. Nix was not evaluated in this container; the image is unverified
until the owner's rebuild.

## Re-verification — 2026-10-03 (`dc91e092ab646b4a825805b8229602ac8b15bad3`, custody W10)

Tripped by the W10 gap fixes on `custody/integration`. `config/entrypoint-unified.sh` (`dc91e092a`) gains `_ab_devuser_privilege_check` and its call after the docker-socket check; it reads files only and is a no-op with `[security].role_isolation` off. Nothing this record governs changes meaning. The decision holds. Re-verified by `git log 3b5412963..dc91e092a -- <verified_paths>`. Nix was not evaluated in this container.

## Re-verification — 2026-10-03 (`f93586b9e52fda0d0b367881e2d2ff3014509faf`, custody W2b/W4)

Tripped by `f93586b9e` (custody W2b and W4: the at-rest migrate/revert and the sidechain state move). `config/entrypoint-unified.sh` changes only in three custody blocks (ADR-2122, design 3.2). (1) A new at-rest step before Phase 3: `ab_custody_migrate` when `[security].role_isolation` is on, otherwise `ab_custody_revert`, which changes nothing on a volume that was never migrated (`tests/config/role-custody-migrate.test.sh` shows the stat set, ctime included, byte-identical). (2) Under the flag only, the volume-root chown loop skips `/var/lib/agentbox/secrets`. (3) After the identity bootstrap, the identity file goes to ab-identity 0400 under the flag; with the flag off, the devuser 0600 statements are unchanged. The orchestration-proxy registration is untouched. The decision holds. Re-verified by `git log dc91e092a..f93586b9e -- <verified_paths>`.

### Re-verification — 2026-10-03 (ruflo-console gate, `451823ca8`)

`f93586b9e..451823ca8`: `config/entrypoint-unified.sh` adds the ruflo-console boot block after factrail's, and factrail's function-hook switch and `agentbox` marketplace removal also respect the new gate; with it off both behave as before. Nothing this record governs (ADR-2082 — The governed claude-flow server forwards orchestration tools to a filtered ruflo child; memory never crosses) changes meaning. The decision holds. Re-verified by `git log f93586b9e..451823ca8 -- <verified_paths>`.

### Re-verification — 2026-10-03 (ruflo memory governed, 1fc26c786)

`451823ca8..1fc26c786` (nothing in the governed paths moved before `09e6271e9`): `config/entrypoint-unified.sh` changes in one place (`012bf98f5`): three exports in the runtime-env block after `RUFLO_DAEMON_AI_WORKERS` — `RUFLO_DAEMON_AUTOSTART` (default `0`), `CLAUDE_FLOW_DISABLE_BRIDGE` (default `1`) and `CLAUDE_FLOW_MEMORY_PATH` (default `/home/devuser/.cache/ruflo/memory`), each `${X:-default}` so an operator export wins (ADR-2123). `orchestration-proxy.js`, `ruvector-mcp.cjs` and `ruvector-gates.js` did not move, so `DENIED_PREFIXES`, the alias table and fail-open-for-orchestration-only are untouched, and the projection of `RUVECTOR_ORCHESTRATION_PROXY` into the `claude-flow` env block is unchanged. The proxy child is still `claude-flow-mcp`, which `rufloGovernedPkg` links through unwrapped (`flake.nix`, `012bf98f5`); it inherits the three exports from the session environment, so ruflo's AgentDB bridge is off and its sql.js bookkeeping lands under `~/.cache/ruflo/memory` in the child as well. That narrows what the child writes locally and leaves the governed memory tools as the only durable memory path, which is what this record requires. Nothing this record decides (ADR-2082 — The governed claude-flow server forwards orchestration tools to a filtered ruflo child; memory never crosses) changed. The decision holds. Re-verified by `git diff 451823ca8..1fc26c786 -- <verified_paths>`.

### Re-verification — 2026-10-03 (runtime-env path escape, 34f5e4254)

`1fc26c786..34f5e4254`: one line in the runtime-env heredoc (`config/entrypoint-unified.sh`): `CLAUDE_FLOW_MEMORY_PATH` is now escaped so it resolves in the sourcing shell to `$HOME/.cache/ruflo/memory` instead of a root-side `/home/devuser` literal (RC-X1-01). The `claude-flow-mcp` proxy child still receives the same default; memory still never crosses the proxy. Nothing this record decides changed.

## Re-verification — 2026-10-13 at `044f1d689`

The decision holds. Every claim below was checked against the code, and the tripped hunks are unrelated to it.

Claims checked:

- gate orchestration_proxy / orchestration_tools projected by the entrypoint into the claude-flow env block
- DENIED_PREFIXES incl. memory_ enforced in orchestration-proxy.js
- default categories swarm,agent,task,coordination when manifest is silent
- fail-open for orchestration only

Evidence:

- entrypoint diff hunks do not touch the orchestration block; config/entrypoint-unified.sh:1458-1459 reads both keys, :1594 sets RUVECTOR_ORCHESTRATION_PROXY
- mcp/servers/lib/orchestration-proxy.js:43 DENIED_PREFIXES exactly as in the ADR; :46 DEFAULT_CATEGORIES='swarm,agent,task,coordination'
- node mcp/servers/lib/orchestration-proxy.test.js -> 11 passed (includes missing binary fails open)
- new mcp-mirror-server block copies the final claude-flow entry to ~/.claude/.claude.json after hub projection; carries gate env, no contradiction

Commands run: `node mcp/servers/lib/orchestration-proxy.test.js`

Not checked, and notes: Shipped agentbox.toml sets orchestration_tools = "swarm,agent" (deployment override); the ADR's 'default' still describes the code default. Not run: live 59-tool check, memory-tools.test.js.

Checked at `218dc12c3` by reading each claim against the code, not by the staleness diff alone. Stamped at `044f1d689`, which adds only the gate fixes in `config/custody/env-classes.json`, the `check-manifest-catalogue` baseline, `services/agentbox-vex`'s README and licence notice, a stale `agentbox.toml` comment, a stale `paths` example in the ontology-augment docs, and the grounding test's stub.

**Re-verified 2026-10-17 at `e8d59c23c`.** The only change on a governed path since the previous verification is the flat-vault pages default (agentbox `a2c6d5520`, ADR-2028 amendment; Ontomark ADR-OM-007): `[vault].pages = "."` in `agentbox.toml` and the default manifest, the schema default and description for that key, the entrypoint deriving `VAULT_PAGES`/`VAULT_WORKING_PAGES` from it, and the ontology skills' corpus-verb names (`ontomark find|retrieve|tree`). None of it touches this record's decision. Re-verified by `git diff 044f1d689..e8d59c23c -- <verified_paths>`; no re-implementation was needed.

Re-verified 2026-10-17 against `f33c4fc030d199ce957f7ba274d428bc6475c159`: the governed-path delta from the flat-vault amendment is the DeepSeek model/default and MCP metadata refresh plus ownership reconciliation for the OpenCode state directory. The reviewed change preserves this record’s capability, identity, memory, vault and isolation invariants; status axes are unchanged.

Re-verified 2026-10-19 at `dfe78f0766e52ae6cfbae32c395e22c9590d6785`: Reviewed governed-path changes: the flake only repins the vault source; the entrypoint delta corrects the role-isolation class comment; the catalogue makes the baked privilege change rebuild-class. No ingress, retrieval geometry, capability gate, image-delivery or subsystem runtime configuration is changed by those deltas. Existing implementation and activation statuses are retained.

Re-verified 2026-10-19 at `52183d76fde866ab1f05aea524aeea33d8573c3f`: The reviewed flake delta adds the local-cuda-gated stable nvcc link, and the entrypoint/catalogue propagate and describe its scoped host compiler. Backend and wrapper gates pass (23 and 21 assertions); no ingress, role isolation, durable adapter, retrieval or subsystem gate is changed. Image evidence will be regenerated for the new layer closure. Existing status axes are retained.

Re-verified 2026-10-19 at `3acd4fa08f06e2c4543debd46f0ce51605033d3e`: the reviewed delta adds the collaboration and welfare floor (ADR-2144) — one new manifest key `[claude_code].floor`, a floor block and managed-path projection in the entrypoint's instructions and Codex-append sections, two `instructions-project` flags in `agentbox-manifest`, and `config/hooks/decline-recorder.cjs`. No ingress, role isolation, durable adapter, retrieval, skill-routing or compaction mechanism this record governs is changed; its gates pass unchanged. Existing status axes are retained.

Re-verified 2026-10-20 at `653b8b6387470eaa3be6c20e6dbd2208e538a985`: reviewed the merged activity-sink registration in the root entrypoint and profile projector, its default-off manifest gate, schema and boot-class catalogue entry. The hook remains inactive; no sink URL, token or new prompt egress is configured. The independent managed floor remains on. Claude Code 2.1.304 and Codex 0.163.0 change pinned CLI resources, not the Jev/factrail hook protocol; their existing replay mechanisms are unchanged. Activity-sink and hook-registration tests pass (50), the Rust projector suite passes (196), manifest validation and all 95 catalogue gates pass, and the generated egress register is in sync. No changed ingress binding, mount, role isolation, retrieval geometry or adapter dispatch. Build and activation checks remain pending. Existing status axes are retained.


Re-verified 2026-10-29 at `00039efb1e4a70402df86ad19cf76894fe3b9a8f` for ADR-2155. Reviewed the typed-decision activation diff against this record: the changed manifest, bootstrap, catalogue or source-pin hunks do not alter its governing boundary. Existing status axes and runtime evidence limits are retained. No image or service activation is claimed.


Security follow-up re-verified 2026-10-29 at `7d8c3b2dfe165f4ab3f8a5e4f62b8294ea7b155d`: the changed hunks drop privilege before workspace credential writes, replace credentials atomically, reject typed-decision redirects and retain the timeout through response parsing. The stalled-body, planted-symlink and HTTP307 regressions pass. These strengthen the existing boundaries; status axes and activation limits are unchanged. The original Deepsec report remains BLOCK with a separate remediation receipt, not a claimed clean rescan.

## Close-out 2026-10-30 — staged → live

The record's activation event was the next image rebuild. Executed against the baked server on the running image: `node /opt/agentbox/mcp/servers/ruvector-mcp.cjs` with the `claude-flow` env from `/home/devuser/workspace/.mcp.json`, JSON-RPC `initialize` then `tools/list` → 56 tools. Besides the native stubs and the ten governed `memory_*` tools, the list carries the projected Ruflo capability: `agent_execute agent_terminate agent_status agent_list agent_pool agent_health agent_update agent_logs swarm_pheromone_update swarm_pheromone_status swarm_shutdown swarm_health` and the `rure_*` set (8 tools). That matches the running manifest's `orchestration_tools = "swarm,agent,rure"` (`/etc/agentbox.toml:456`). No forwarded `memory_*` tool is present. The proxy's denial of a forwarded `memory_*` call was not re-exercised here.

Re-verified 2026-10-31 at `b65c3d4ed`. Governed paths changed: `config/entrypoint-unified.sh`: the `ONTOLOGY_PAGES_DIR` / `AGENTBOX_VAULT_LEGACY_PATHS` override tier is removed (ADR-2028 re-verification), `ONTO_PAGES` reads `VAULT_PAGES`, and the Phase 5d skip line says "[vault] liveness gate" (`7aa9365d4`). No section this record governs changed; the decision holds. Re-verified by `git diff 3b498088e..b65c3d4ed -- <verified_paths>`; no re-implementation was needed. The image carries it at the next rebuild.

Re-verified 2026-10-31 at `9dadda3ed`. Governed paths changed: mcp/servers/lib/ruvector-gates.js gains one read-only param, hybridFusion (RUVECTOR_HYBRID_FUSION, default blend, env-gated reciprocal rank fusion in memory-hybrid.js); the proxy's denied memory_* prefixes and the filtered child are untouched. No section of this record's decision changed; re-verified by `git diff b65c3d4ed..9dadda3ed -- <verified_paths>`.

Re-verified 2026-10-31 at `97f298db5`: the only delta on this record's governed paths since the previous verification is the sprint-W7 additive work (ADR-2139 Decision 5 `state_budget_tokens`; ADR-2090 `bypass_projects`): new optional keys that default to today's behaviour, in config/entrypoint-unified.sh. None of it touches this record's decision. Re-verified by `git diff 9dadda3ed..97f298db5 -- <governed paths>`; status axes unchanged.

Re-verified 2026-10-31 at `2f15c531b02b8f8393d68d29ce3491712bdd862c` (W7 and W8 integration, `adr-sprint/w78`). Governed-path delta since `97f298db5`: `config/entrypoint-unified.sh`: one line, the `system-one-project --format json` call no longer discards stderr, so a refused slot's reason reaches the boot log (zero bytes on the shipped manifest, checked; the call is still `|| true`, so boot behaviour is unchanged). Read from the diff and checked against the merged tree's gates (cargo, jest, validator); nothing it changes is a key, table or code path this record decides, so the decision and status axes are unchanged. Re-run: `git diff 97f298db5..2f15c531b -- config/entrypoint-unified.sh`.

## Re-verification — 2026-11-01 (ADR-2164 amendment)

Governed path `config/entrypoint-unified.sh` changed since `2f15c531b`: two hunks (`git diff 2f15c531b..e1893e236 -- config/entrypoint-unified.sh`), both inside the trajectory-recorder hook registration block (its comment, the removed `TRAJ_CONNINFO` input, the `pfx` prefix and the command join), which stops inlining the database conninfo and the learning gates into the registered command. Nothing else in the file changed in that range. This record's claims do not concern that block (matches for trajectory/TRAJ_/RUVECTOR_PG_CONNINFO in it: 0, none about the registration). Decision unchanged; `verified_commit` bumped.

## Re-verification — 2026-11-01 (`cc949bb79`)

Governed-path delta since `e1893e236` is the RuVector Postgres credential custody change (ADR-2164 amendment 2), nothing else:

- `config/entrypoint-unified.sh`: adds `_ab_pg_credential_prepare` and the credential-scrub block, replaces every `RUVECTOR_PG_CONNINFO` site (`.mcp.json`, Codex, ingest command line, runtime-env export, routing-label hook command) with the parts and the password-file path, and removes the claude-flow template copy.
- `mcp/servers/ruvector-mcp.cjs`: the pool config comes from `management-api/lib/pg-config.js`; the conninfo parser and `password=ruvector` default are gone.

Nothing this record decides is changed; its status axes are unchanged. Re-run: `git diff e1893e236..cc949bb79 -- config/entrypoint-unified.sh mcp/servers/ruvector-mcp.cjs`.

Re-stamped again at `09067b095`: the one further change to `config/entrypoint-unified.sh` since `cc949bb79` extends the credential-scrub block so it also walks every `mcpServers` object in Claude Code's per-user state (`~/.claude/.claude.json`, `~/.claude.json`), where the resolved MCP config is cached. Nothing this record decides is changed. Re-run: `git diff cc949bb79..09067b095 -- config/entrypoint-unified.sh`.

## Re-verification — 2026-11-01 (`4f3bd5325`)

Governed-path delta since `09067b095`: `config/entrypoint-unified.sh`: the credential-scrub block (`PGSCRUB_MARKER`) now also rewrites Claude Code's backups and the `*.pre-*`/`*.bak*` snapshots of the projected config, writes atomically (sibling temp file, fsync, rename) keeping owner and mode, and scopes its text rules to RuVector's own values (ADR-2164 amendment 4). This record's decision does not concern these changes. Decision unchanged; `verified_commit` bumped. Re-run: `git diff 09067b095..4f3bd5325 -- config/entrypoint-unified.sh`.

Re-verified 2026-11-11 at `237178730` (ADR-2192, ADR-2193, ADR-2194 at `04638a618`; ADR-2195 at this commit). Governed-path delta since `e2b49adfc`: `config/entrypoint-unified.sh` reads `[skills.routing].scope` and, only when it is `all`, adds `AGENTBOX_SKILL_ROUTE_SCOPE=all` to the routing hook command and to `runtime-env.sh` (which also gains one comment line). The changes add a routing scope setting, a launcher for PID 1, one Rust skill tool and a gated-off CAD feature. They add no published port, mount, volume, secret, identity, model route, vault path, registry entry or Nostr kind, and alter no existing gate, so what this record decides is not touched. Run on this commit in the container: the configuration jest suites (294 passed), `skill-lint`, `skill-count-check`, the manifest validator, the egress register check, the secret inventory, the crate licensing check, the role-isolation and runtime-contract shell tests, `python-runtime-path` and `cad-launcher`. The flake was NOT evaluated (no Nix in the container) and no image has been built from it. The decision and status axes are unchanged. Re-run: `git diff e2b49adfc..237178730 -- <verified_paths>`.

Re-verified 2026-11-11 at `924f4282a` (ADR-2196). Governed-path delta since `237178730`: `config/entrypoint-unified.sh` drops the `_probe_closure` of the deleted openai-codex MCP server, which would have failed the boot under `ENABLE_CODEX`. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (124), skill-count, routing-table, the manifest validator, router and configuration jest, the corpus test (its baked-versus-repo comparison fails in-container until the next rebuild), and the agentbox-manifest and podcast-ingest cargo tests. The Nix changes are not evaluated or built. The decision and status axes are unchanged.

## Scoped SystemScape mount review — 2026-11-18

Reviewed at `de01d60a408b9eb057a3b6257aabd9f764671c94`; governed deltas: config/entrypoint-unified.sh.
The reviewed source delta is limited to the read-only SystemScape settings mount
and its boot-time link, plus the 0.4.0 package pin and exact upstream lock.
No published port, credential, identity, role or adapter authority changes.
Package tests (49), hosts-layer checks (8), actual boot-block fixture and
persistent-volume checks passed. Production mount acceptance remains separate;
this scoped review does not re-audit unrelated history or promote status axes.

## Re-verification — 2026-11-20 at `9263a39761c0c69e651e77ec1c91be33f015a1b5`

Governed delta: `config/entrypoint-unified.sh` changed in one block: the browser-gpu registration probe (~:2248) now accepts HTTP 200 or 503 from `http://browsercontainer:8931/health` instead of `curl -f` (ADR-2207 D5), a net +2 lines, so every line after ~:2248 sits two lines lower. Nothing else in the file moved. The orchestration forwarding and its `memory_*` denial are untouched; cited lines `:979-980`, `:1054` and `:1458-1459` are before the change and keep their numbers. The Decision is unchanged and no claim of this record is falsified by the ADR-2207 sidecar refresh. Commands run: `git diff de01d60a4..9263a3976 -- mcp/servers/lib/orchestration-proxy.js mcp/servers/ruvector-mcp.cjs mcp/servers/lib/ruvector-gates.js config/entrypoint-unified.sh`; `bash -n config/entrypoint-unified.sh` → clean. Re-run the diff to reproduce.

## Re-verification — 2026-11-20 at `f6a87328266381a2f2f1bf6ddf7050ebd72eda49`

Governed delta: `config/entrypoint-unified.sh` changed in one hunk, `:2336-2348` (W3-05, ADR-2210): the `[interaction_plane.proxy]` projection now sources `config/lib/nip98-config.sh` and calls `ab_nip98_project` when that file is readable, and otherwise falls back to the previous `agentbox-manifest nip98-config` call. The hunk is a net +6 lines, so every entrypoint line after about `:2348` sits six lower than at the previous stamp; line citations in earlier notes are as of their own commits. This record makes no claim about the proxy's supervisor environment or its config projection. `bash -n config/entrypoint-unified.sh` → clean. The Decision is unchanged and no claim of this record is falsified by the JOURNAL-LOCK (ADR-2211), W3-05 (ADR-2210) or Podkey-policy (ADR-2212) merges. Commands run: `git diff 9263a3976..f6a873282 -- mcp/servers/lib/orchestration-proxy.js mcp/servers/ruvector-mcp.cjs mcp/servers/lib/ruvector-gates.js config/entrypoint-unified.sh`. Re-run the diff to reproduce.

## Re-verification — 2026-11-20 at `0913d5458837d8c4d1fa4b5b3e52b70e7975cb5a` (closeout branch)

Governed delta: `config/entrypoint-unified.sh` changed only in a comment block at `:2333-2339` above the nip98 projection (net +2 lines, so lines after `:2338` move by +2). No executable line changed. Citations in this record to lines after these points are as of their own commit and are not renumbered. Commands run on this commit: `git diff 6a73c5a73..0913d5458 -- <the paths above>` read in full; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified.

## ADR-2214 drift check — 2026-11-22

Compared every governed path changed by `fc95b3877` (ADR-2214). Those changes
move `/home/devuser/.gemini` from a tmpfs to the named volume `agentbox-
antigravity-state`, set `[providers.gemini].auth_mode = "oauth"`, add `gemini`
to the OAuth-capable providers, export `AGENTBOX_ANTIGRAVITY_AUTH_MODE` to the
Antigravity consultant, and correct comments and docs. No value, authority,
boundary or runtime behaviour governed by this decision changes. This is source
verification, not activation.

## Re-verification — 2026-11-23 at `06c2f701130aa94edf24a20f9f86de2131a0bcf4`

Governed delta since `fc95b3877`: `config/entrypoint-unified.sh`. In `config/entrypoint-unified.sh` the only hunk is in the `[interaction_plane.proxy]` projection (`:2343-2357`): the fallback branch, taken only when `config/lib/nip98-config.sh` is unreadable, now chowns a root-owned workspace `.agentbox` back to devuser first (`:2348-2350`), and a comment records that the fallback leaves the file `1000:1000 0600` so the door stays closed under role isolation (`:2353-2354`). Five lines added, so lines after `:2347` sit five lower than at `8db362bc5`. The orchestration-proxy and memory-server wiring is outside the hunk.

Judged from `git diff fc95b3877..06c2f7011 -- config/entrypoint-unified.sh`, read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Scoped VNC-credential re-verification — 2026-12-03

The diff to `1e192d592` (ADR-2040 follow-on, including the finite-input mint fix) touches this record's governed paths as follows. `config/entrypoint-unified.sh` gains one block after the jupyter-lab token, gated on `ENABLE_DESKTOP`, that mints the VNC credential 0600 under `~/.local/share/vnc`; no other boot phase, order or variable changes. `tests/config/vnc-credential.test.sh` (12 checks), `tests/security/check-listeners.test.mjs` (15) and the role-isolation supervisor and secrets-delivery contracts pass. Only this change was re-verified; existing decision, implementation and activation claims are retained, not promoted.
