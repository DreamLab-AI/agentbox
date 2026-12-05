---
id: ADR-2153
title: Replace Agent of Empires with an owned, tmux-backed session plane that reconciles to the manifest
date: 2026-10-28
decision_status: accepted
implementation_status: partial
activation_status: live
supersedes: [ADR-2002, ADR-2063, ADR-2079]
superseded_by: []
verified_commit: 2da5bddf8bcb370651986429769c8ee62cded775
verified_paths: [services/agentbox-sessions, config/session-plane, lib/agentbox-sessions.nix, flake.nix, flake.lock, agentbox.toml, config/entrypoint-unified.sh, config/role-accounts.json, config/custody/session-plane-acl.json, config/tab0-bridge, config/nostr-gateway/gateway.cjs, config/nip98-proxy, config/tmux-autostart.sh, config/hooks/session-state.cjs, config/registered-hooks.txt, scripts/session-provision.mjs, scripts/session-control.cjs, scripts/activation/session-plane-acceptance.mjs, management-api/lib/system-manifest.js, schema/agentbox.toml.schema.json, services/agentbox-manifest/src/stacks.rs, services/agentbox-manifest/src/stacks_env.rs, tests/cli/session-launch-contract.test.mjs, tests/cli/session-control.test.cjs, tests/config/session-plane-notify.test.sh]
owner: jjohare
review_trigger: Antigravity signed in and OpenRouter answering the canned round trip (closes §11 acceptance → implementation complete); any AoE consumer found to have been missed
repo: agentbox
---

# ADR-2153 — Replace Agent of Empires with an owned, tmux-backed session plane that reconciles to the manifest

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

Reviewed the governed delta through `fc10fcfe6c55087a48724524490a86d9bd097714`: `agentbox.toml`, `flake.nix`, `schema/agentbox.toml.schema.json`. `[sidechain.<name>]` gains `faucet_asset` and `faucet_units`, projected as `SIDESTR_FAUCET_ASSET` / `SIDESTR_FAUCET_UNITS` into that chain's faucet program (the schema declares both on `[sidechain.dreamlab-txbt4]`), and `sidestr:dreamlab-txbt4` now grants BLAKES7 beside its sats. Nothing this record governs (eplace Agent of Empires with an owned, tmux-backed session plane that reconciles to the manifest) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped forum-v2 relay verification — 2026-12-01

Reviewed the governed delta through `9588fda5997abaf3224c73428852fa9c5860b363`: `agentbox.toml`, `config/nostr-gateway/gateway.cjs`. The change repoints every forum consumer from the retired v1 workers to the v2 workers (`forum_relay_url`, `forum_auth_api`, the governance and poker relay values, code defaults, identity-port relay allow-lists), adds the `check-no-v1-forum-endpoints` invariant and corrects the JunkieJarvis start-up log's brain label. Nothing this record governs (Replace Agent of Empires with an owned, tmux-backed session plane that reconciles to the manifest) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped transcript-repair verification — 2026-11-30

Reviewed the governed delta through `50984e97c676dfefc42b1314ca558192f173facd`: `config/entrypoint-unified.sh`, `config/registered-hooks.txt`, `services/agentbox-manifest/src/stacks.rs`.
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


## Scoped source check — 2026-11-18 (SystemScape 0.5)

Only the System pane's guarded `--record` argument changed among governed
paths since the prior stamp. Session ownership, seeds, ACLs and worktree
protection are untouched. Bash syntax, three recorder-launcher cases and six
offline launch-contract cases pass; daemon/live-provider launch cases were
not rerun. Existing partial/live status and provider acceptance limits remain.

### Scoped gateway verification — 2026-11-17

The gateway singleton check now rejects reused PIDs belonging to other programs,
threads (Tgid differs from PID), or its own previous-boot PID. The process check
does not change session ownership, role authority or route authentication.
Six isolated regression cases cover those branches and the no-procfs fallback
(`tests/config/nostr-gateway-lock.test.cjs`). Concurrent stale-lock takeover is
still a known race; this verification does not claim to fix it or promote the
record's partial implementation status.


## Scoped deployment review — 2026-11-16

Reviewed at `350772de92685339dfff117e66088d8adeb44bec`; governed changes since the prior stamp: `agentbox.toml`. The reviewed rollout is limited to the journal/review integration, its Codex cron PATH and the operator-approved zero-budget audit hold. The guard refuses even a zero estimate; no model is called by its tests. Review/transport tests (83), journal tests (43) and cron checks (21) pass. Existing decision/status axes and unrelated acceptance limits remain. In particular, the Codex audit stays off until turn/spend confinement is implemented; this is not its activation receipt.


## Scoped source check — 2026-11-15

At `e521b1136ba912f63a18b2f9eeffbb8489b672eb`, PR #49 changes only a
SystemScape comment among this record's governed paths. The executable tmux
script is byte-identical after removing full-line comments and blank lines;
Bash syntax validation passes. Session-plane commands, seed reconciliation,
worktree protection, ACLs and tmux ownership are unchanged. This does not rerun
the live provider round-trip or promote partial implementation to complete.

## Scoped source check — 2026-11-14

Reviewed at `0b97c79c2a2cab3a72e165a8110fc89392611014`. The launch contract uses abs- worktrees and adopts registered aoe- worktrees without discarding edits or submodule state; a foreign session in the old directory defers adoption. AoE mount/config remnants and redundant proxy flags retire. The Decision now records that migration. The two integration fixtures wait for pane_current_path before asserting reconciliation behaviour. All 47 unit and 17 integration tests and Clippy pass, as do eight offline launch/control checks and the proxy selftest. The separate live provider round-trip is not rerun; partial/live remains.


## AoE residue retired — 2026-11-12

Closes the two follow-ups this record deferred: the worktree name and the
`agentbox-aoe-profiles` mount. No decision changes.

- **Worktree prefix `aoe-` → `abs-`.** `config/session-plane/launch.json` sets
  `worktree_prefix = "abs-"`, matching the `abs_<slug>` tmux names, and lists
  `legacy_worktree_prefixes = ["aoe-"]`. On a seed's next start the daemon adopts
  `wt/aoe-<slug>` as `wt/abs-<slug>` (`worktree::adopt`): rename, `git worktree
  repair`, then each submodule's `core.worktree` is rewritten, because `git
  worktree move` refuses worktrees with submodules and `repair` leaves that
  pointer stale. Uncommitted work survives. If any session other than the seed's
  own runs in the legacy directory, the start is refused and retried, so no second
  worktree is cut on the same branch. Folder trust is seeded for the new path by
  the existing step; stale `aoe-` trust entries are inert.
- **Mount dropped.** The three record files (`profiles/main/{sessions,groups}.json`,
  `.storage.lock`) were archived and checksum-verified outside the container
  before removal from compose, the flake volume baseline, the entrypoint ownership
  list and `compose-persistence.test.cjs`, which now asserts the mount is absent.
  Removing the host volume itself is an operator step after the rebuild.
- **Dead wiring removed.** The nip98-proxy `isAoe` branch (always false since the
  cutover; selftest 133/133), the `_AOE_*` env classes, the voice console's `/aoe`
  path handling, the one-shot `scripts/activation/session-plane-cutover.mjs` (it
  calls the retired `aoe` binary), and stale AoE wording in the default template,
  schema labels, CLI help and wrappers.
- **Kept on purpose.** The `aoe-session` / `aoe-turn` tags written by
  `/v1/sessions/boundary` are stored identifiers on durable records; renaming them
  would split history for any consumer. `prune aoe-hooks` stays so a settings
  file restored from before the cutover is cleaned. The schema still accepts the
  retired `port`, `dashboard` and coordinator fields as deprecated. The manifest's
  golden `live-agentbox.toml` is a historical fixture and is unchanged.
- **Guard generalised.** `tests/cli/aoe-launch-never-attaches-from-scripts.test.mjs`
  becomes `scripts-never-switch-operator-tmux.test.mjs`: no tracked script may run
  `tmux switch-client` or the `aoe` CLI.

Evidence on branch `chore/aoe-retire`: `agentbox-sessions` 64 tests (47 unit, 17
tmux integration, including adoption with a submodule and a dirty tree, and
refusal while another session holds the directory), clippy clean;
nip98-proxy selftest 133 pass / 0 fail / 0 skip; env-secret-inventory PASS.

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

Gateway crypto uses typed custody when isolation selects it. The owned daemon,
peer-authorised socket and dirty-worktree protection remain. Antigravity
sign-in/provider round trips are still separate acceptance.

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
- Live on 2026-10-28, 5 of 10 AoE sessions are dead and one (`zai`) reports Idle while blocked on a trust prompt. The causes, each reproduced:
  - OpenCode v2.0.32 has no model flag on its TUI (`-m` and `--model` both fail: "Unrecognized flag"), and AoE 1.13 passes one. That kills `deepseek`, `loom` and `loom-raw`.
  - The worktrees under `${PROJECT}-worktrees/` are gone, so `codex`, `antigravity` and the OpenCode sessions have no cwd. The status-hook `ENOENT` in `debug.log` occurs only for those sessions.
  - `trust-seed.cjs` writes only the root `~/.claude.json`. A wrapper profile reads its own `profiles/<slug>/.claude/.claude.json` (its `CLAUDE_CONFIG_DIR`). zai's does not trust `~/workspace/project`. openrouter's does, but only because the prompt was once accepted by hand.
  - `agy` is not signed in.
- The seeder creates sessions and never reconciles them ("already exists — skipping (never killed)"). The records are frozen as of 2026-09-06 (`deepseek` still runs `deepseek-chat`, while the manifest says `deepseek-flash`).
- We run a fork (`DreamLab-AI/agentbox-of-empires@33e806ad`) that is 1 commit ahead and 970 behind upstream. v1.16 adds a one-way data migration.
- What we actually consume from AoE: create/list/send (seeder, tab0-bridge, nostr-gateway `/spawn`), the status hook into `/v1/sessions/boundary` (ADR-043 identity), `aoe session show` (`tmux-autostart.sh`), the TUI picker (tab 8), and the web board behind `:9096` and the `:8444` cockpit.
- The only AoE test in CI is `aoe-launch-never-attaches`. Nothing checks that a seeded command is accepted by the pinned CLI, or that its pane survives boot.

## Decision
1. **AoE is removed.** This covers the `aoe` flake input, `[program:aoe-serve]`, the `aoe-profiles` volume, `scripts/aoe-*`, the `:9095` listener, and the nip98-proxy default upstream to it. The web board is dropped and is not replaced. The proxy keeps `/mgmt/*`.
2. **A Rust crate, `services/agentbox-sessions`, replaces it.** It is a supervised daemon plus a CLI on the same binary, gated by `[interaction_plane]`.
3. **The manifest is the only declaration.** `[[interaction_plane.session_seeds]]` (slug, tool, model, worktree) is the desired state. The per-tool command lines live in `config/session-plane/launch.json`, the launch contract. Each command is verified against the pinned CLI versions by `tests/cli/session-launch-contract.test.mjs`.
4. **Reconcile, not create-only.**
   - At boot and on a timer, a seed whose session is missing, whose pane is dead, whose pane is blocked, or whose command/path/model differs from the manifest is recreated.
   - Before recreating, the daemon checks the worktree for work in progress: tracked changes and untracked files (`git status --porcelain`, ignored files excluded). If there are any it reports and does not touch the session. Ignored build output (`node_modules`, `coverage`, `target`) must not count, or a built worktree would hold its session out of reconcile for ever; recreating a tmux session deletes no files. Deleting a worktree is stricter and also refuses when an ignored path is not regenerable, because `git worktree remove` deletes ignored files without warning.
   - Sessions the daemon did not create are never touched.
5. **Worktrees live at `~/workspace/wt/abs-<slug>`** (global one-root rule). A registered worktree under the legacy `aoe-` prefix is adopted with its branch, submodules and uncommitted work preserved; another session using it defers adoption. Before launch, the daemon seeds folder trust for each session directory in every config store the session's tool reads: the root `~/.claude.json`, every wrapper profile's `profiles/<slug>/.claude/.claude.json`, and `~/.codex/config.toml`.
6. **The daemon runs as devuser**, as the retired `aoe-serve` did: it must own devuser's tmux server, and it launches agents, which a role account never hosts. Its one secret is `MANAGEMENT_API_KEY`, and that is devuser-class (`config/custody/env-classes.json`). It therefore gets no `role-accounts.json` row.
   - **The API is a unix socket only**, offering `list`, `create`, `send` and `status`. It follows the identity-port precedent: mode 0660 in a dedicated socket group whose members are devuser and `ab-gateway`, authorised by `SO_PEERCRED` against an ACL of uid 1000 and 961. That way nostr-gateway still reaches it under `[security].role_isolation`.
   - tab0-bridge and nostr-gateway move to the socket and keep their existing tmux fallbacks.
   - There is no TCP listener, so ADR-2002's token boundary and the gateway's `aoe-share` token copy retire with `:9095`.
   - **`tab0` (the coordinator) is an external entry.** It names `agentbox:0`. It is listed and sendable, and it carries an identity binding, but it is never launched, recreated or reconciled.
7. **Status is explicit.**
   - `dead` comes from tmux `#{pane_dead}`.
   - `blocked` is a pane-capture match against the launch contract's blocker patterns (trust, sign-in, unrecognised flag).
   - `busy` and `idle` come from agent hooks where they exist: Claude Code Stop/Notification and Codex `notify`, the same spool voicelink uses. OpenCode and `agy` fall back to the contract's `ready` pattern.
   - A blocked session is never reported idle.
8. **Identity binding stays in management-api.** The daemon emits create/turn/close to `/v1/sessions/boundary`, and minting stays in `uris.js`. At cut-over, each AoE-keyed session epic is closed (`phase=close`) and the replacement sessions mint new bindings. Nothing is migrated in place.
9. **The picker is `agentbox-sessions pick`**, run in tab 8. It only ever calls `switch-client` on its own client (it carries the ADR-2063 / no-attach invariant forward).
10. **The roster is the current seeds minus `loom`.** The ontology-scaffolded OpenCode session is dropped, and `loom-raw` is the local Qwen session (`scaffold:false`).
11. **Acceptance.** After a cold boot, every seed has a live, unblocked pane within 60 s, and every chat seed answers one canned prompt end to end. `router` is excluded from the round-trip because it is a dispatcher console that sends work to the public fleet. This runs as the live tier of the launch contract test and as a boot health line.

## Consequences
- Fixes stop arriving through a fork that is 970 commits behind. We own about 1–2k lines of Rust in its place, and about 1.1k lines of AoE-specific JS go: `aoe-seed-sessions.mjs`, `aoe-session-boundary.cjs` and `aoe-curl.sh`. The proxy, tab0-bridge, the wrappers and `sessions-boundary.js` stay.
- The browser and phone dashboard, and the `:8444` cockpit's AoE board, go away. Remote control remains through Nostr DMs (nostr-gateway → socket) and voice (`voice-paned`, unaffected).
- INGRESS-identity's `:9095` invariants and door rows retire. The `:9096` row narrows to `/mgmt/*` and the other existing routes. `check-listeners.test.mjs` and `check-ports-loopback.sh` update with it.
- The daemon needs:
  - a `system-manifest.js` entry (apply class `rebuild`);
  - a gate on both its Nix package and its supervisor block;
  - a socket-group entry in `config/role-accounts.json`, alongside `ab-identity-port`, but no role account.
- ADR-2079 is superseded, because it examined AoE as a dispatch plane. ADR-2080's router console becomes an ordinary seed on the new plane and keeps its scope rules. ADR-2002 and ADR-2063 are retired when this ADR goes live, not before.
- `agy` sign-in remains an operator action. The acceptance gate reports it as `blocked: sign-in` and does not hide it.
- Until the daemon lands, AoE stays as it is, broken (operator decision 2026-10-28). The local Qwen model can still be reached directly at the Loom door with `scaffold:false`.

## Verification
The context facts were established on 2026-10-28 from:
- `aoe list --json` and `aoe session show` for each session;
- `~/.config/agent-of-empires/debug.log`;
- pane captures of `aoe_loom*`;
- an isolated `tmux -L` launch of each seed command against the installed CLIs: opencode 2.0.32, codex-cli 0.164.0, agy 1.4.4, claude-code 2.1.309;
- `git -C ~/workspace/project worktree list`;
- `profiles/{zai,openrouter}/.claude/.claude.json` (the project is trusted in openrouter's and not in zai's);
- `gh api …/compare` against upstream.

The OpenCode template was verified working: `OPENCODE_CONFIG_CONTENT='{"model":"loom-agent/current"}' opencode --standalone` reaches the full TUI on `qwen3.8-27b-heretic-q8_0 (Loom passthrough)`. Implementation status is `none`. `tests/cli/session-launch-contract.test.mjs` is written first. Its static tier passes, 6/6. Its live tier (`AGENTBOX_LIVE_LAUNCH=1`) is red, 5 of 7, until the daemon exists:
- `codex`, `antigravity`, `deepseek` and `loom-raw` fail because their session directories under `~/workspace/wt/` are not prepared;
- `zai` is blocked on the trust prompt;
- `openrouter` and `router` pass.

With `AGENTBOX_LAUNCH_DIR=~/workspace/project/agentbox`, which checks the CLI contract without prepared directories, the 2026-10-28 runs show:
- **Round trip passes:** `codex`, `zai`, `deepseek` and `loom-raw` each answer the canned prompt. This is after `trust-seed.cjs` began seeding the wrapper profile stores, and after the send path started pausing before Enter. Codex treats text and Enter in one burst as a paste.
- **Launches clean:** `router`, which is excluded from the round trip.
- **Fails on a credential:** `openrouter` returns `401 User not found`. Its key is invalid; this is not a launch problem.
- **Fails on sign-in:** `antigravity` stays blocked until signed in.
- **Known flake:** `zai` timed out once and passed on the next two runs. The wrapper kind has no `ready` pattern, so the prompt is sent after a fixed settle time.

A mutation check that restores the old OpenCode `-m` argv fails both the static tier and the live tier (`pane died: Unrecognized flag: -m in command opencode`).

## Implementation (2026-10-29, before cutover): dormant daemon
`services/agentbox-sessions` is built, tested and baked into the image when `[interaction_plane].enabled`, but its supervisor program has `autostart=false`. Agent of Empires is still the live session plane and its consumers still call it, so starting both would run every agent twice. The cut-over is a separate change that removes `aoe-serve`, repoints the consumers and flips the daemon on.

Landed, with the decisions it forced:
- **Ownership is a marker, not a name.** Sessions are `abs_<slug>` and carry the tmux session option `@agentbox-sessions=1`. Reconcile only ever considers marked sessions, so `agentbox:0`, a leftover `aoe_*` session and anything the operator started are never touched. A foreign session holding a seed's name is reported as a conflict.
- **The recreate gate ignores ignored files** (see §4 above, amended). Found by checking the campaignbuilder agent worktrees, which held only build output and would have blocked reconcile permanently.
- **Restarts are bounded.** Three per seed per hour, then `hold (backoff)`, so a command that dies on launch cannot spin the daemon. A sign-in blocker is reported and left; only trust prompts are cleared by recreating.
- **Socket group owned by `devuser`.** §6 asked for a socket group with no role account, but the role-accounts validator required every group owner to be a role. It now accepts `devuser` as owner (devuser must be a member) and creates no `/run/secrets/<group>` directory for it. The group is `ab-sessions`, gid 973; the ACL is `config/custody/session-plane-acl.json` (uids 1000 and 961). Peer credentials are read through `rustix`, because `UnixStream::peer_cred` is not stable on every toolchain.
- **Provisioning is not yet split out.** `provisionOpenRouter`, `provisionZai` and `provisionOpenCode` still live in `scripts/aoe-seed-sessions.mjs`, which still runs at boot. The daemon runs `scripts/session-provision.mjs` when it exists, and the cut-over creates it.
- **Busy/idle** come from `agentbox-sessions mark <slug> busy|idle` (hooks write it), else the contract's `ready` pattern, else age. Wiring Claude Stop/Notification and Codex `notify` to `mark` is part of the cut-over.
- **The daemon waits for the operator's tmux server** (up to 120 s) before its first pass, so the server always starts with the baked `tmux.conf`.

Not yet done, and not claimed: the consumer repoint (tab0-bridge, nostr-gateway, `tmux-autostart.sh`, the other `aoe-curl` users), AoE removal, the retirement of ADR-2002 and ADR-2063, and the §11 cold-boot acceptance. The acceptance can only be measured after a rebuild and the cut-over.

The 2026-10-29 verification found a tmux shutdown race when recreating the
server's only session. Creation retries the specific server-exit error at most
twice, only after checking that the session name does not already exist. The
private-tmux regression passed 100 isolated repetitions, and the full suite
passed 44 unit and 13 integration tests; this is not a live cut-over test.

## Cutover implementation (2026-10-29)

The interaction plane is `agentbox-sessions` (ADR-2153): a supervised tmux-backed
daemon reconciles `[[interaction_plane.session_seeds]]` through a unix socket
at `/run/agentbox-sessions/sessions.sock` (0660, `ab-sessions`, SO_PEERCRED ACL).
Sessions are `abs_<slug>` with `@agentbox-sessions=1`; `tab0` is the external
`agentbox:0` coordinator. Window 8 runs `agentbox-sessions pick`. Provider profiles
are reconciled by `scripts/session-provision.mjs`. AoE, its default upstream,
`:9095` and the web session board are retired. The NIP-98 proxy on `:9096` keeps
its named operator routes and returns 404 for unknown routes. The old
`aoe-profiles` volume remains mounted but unused for recovery and mount-stable
activation; it must not be pruned as part of delivery.

Consumers (tab0-bridge, nostr-gateway, picker, generated controller instructions)
use the session plane. Alternate-project and Z.AI dynamic spawns retain the
confined tmux fallback. Root and profile Claude hooks and Codex notify report
status; Codex keeps its existing voice spool. Legacy AoE hooks are pruned. Boundary
create failures retry on reconciliation, and the external coordinator gets its
own fresh binding. Before activation the host closes the old AoE session epics;
no old session identifier is reused.

This is implementation evidence, not a cold-boot acceptance claim. Provider
credentials and Antigravity sign-in remain live gates. The retained mount is an
explicit exception to decision 1's immediate volume removal: it allows fast
activation's unchanged-mount invariant and keeps the recovery image usable.
Removal requires a later mount migration; no data is deleted by this cutover.

## Activation evidence — 2026-10-29T18:14:17.085Z

- Running image: `127.0.0.1:15000/agentbox@sha256:ef1f99398eba048d9c9d2d03237ea6150caafc581ba7d02fa5bf95c67d5f8fa8`.
- Prepared source: `3b498088e5a35e78158a9eb8d6f0266996d31f82`; `sourceDirty: false`.
- Nine legacy AoE boundary close requests succeeded before replacement. The foreign
  grouped record was left alone. Dirty/foreign worktree protections remain; no recovery image or volume was deleted.
- Only Agentbox was recreated. Persistent mounts match the receipt. Caddy was
  reloaded without recreating its sidecar; the other container IDs were retained.
- `agentbox-sessions`, nip98-proxy, tab0-bridge and nostr-gateway are running.
  No AoE binary/program or :9095 listener remains. Socket mode is 0660, group
  ab-sessions; devuser is accepted and an unlisted uid is rejected.
- Acceptance results: antigravity=fail, codex=pass, deepseek=pass, loom-raw=pass, openrouter=fail, router=pass, zai=pass.
- Remaining acceptance failures: antigravity: blocked: You are currently not signed in; openrouter: API Error: 401.

Acceptance details are in the host-only
`.agentbox-build/session-plane-acceptance.json`. Router is excluded from the
round trip by design. Implementation remains `partial` until the full cold-boot
and provider acceptance condition is met; `live` records the actual cutover,
not an all-provider success claim.

### Final cold-boot and status evidence

The host observer saw all seven seed panes present by 9.06 seconds after
container start. At 60 seconds, six seeds were live and unblocked; Antigravity
was explicitly blocked on sign-in. Four chat seeds generated fresh arithmetic
PONG replies. OpenRouter's request returned `API Error: 401`, now classified as
blocked; router is excluded from chat round trips. After successful replies,
Codex, DeepSeek, loom-raw and Z.AI returned to idle. A regression test ensures a
pane-detected agent without completion hooks does not retain a synthetic busy
mark (44 unit and 15 integration tests pass).

The first live boot exposed an unset Stage-A variable in the new Stage-B notify
projection. The fix resolves both voice gates in Stage B; the isolated shell
execution test removes Stage-A variables and verifies fanout and retraction.
The final image booted normally and passed /ready without the manual recovery
used during diagnosis of that earlier image.

Separate limitations observed: session-boundary turn events report HTTP 500
while the beads privacy redactor returns RedactionShapeError, so successful
agent responses are not proof of successful session-epic binding. The initial
fresh worktree creation also reported an unavailable parent-project submodule
gitlink; its failure was left visible and no parent-project pin was changed.
Readiness can additionally report an aged optional sidechain tip. These remain
reported limits, not an all-capability acceptance claim. The pre-cutover recovery
receipt is `.agentbox-build/pre-session-plane-active.json`; candidate history in
previous.json is not a last-known-good deployment guarantee.

Re-verified at 70bd88d9e: tab0-bridge now probes the session plane on every tick and clears coordinator readiness on a failed send, so the voice meta-agent falls back to tmux after a daemon death instead of advertising session-control.cjs (which has none). This restores the "keep their existing tmux fallbacks" consequence above; `tests/cli/tab0-coordinator-readiness.test.mjs` covers it in CI.

Re-verified 2026-10-30 at `29a4b4939`: the agentbox.toml delta is three lines inside [system_one] only (bind 0.0.0.0:8094, network = true, local_only = []); this record's sections are untouched.

Re-verified 2026-10-30 at `cd3a29899`: the delta in schema/agentbox.toml.schema.json is [system_one] only (new `network` and `local_only` properties; `bind` admits 0.0.0.0/RFC 1918); management-api/lib/system-manifest.js gains one entry, `system-one-network`; scripts/agentbox-config-validate.js changes only the [system_one] E080 bind rule. This record's sections are untouched.

Re-verified 2026-10-30 at d0e9ca786: the only change to the governed paths is the new `[system_one].skill_list_at_least` key and its schema property (router runner-up listing, ADR-2091); no section this record governs changed.

## Close-out 2026-10-30 — status check, no axis change

Status stays `accepted / partial / live`. The old trigger ("the session-plane daemon lands") has fired, so `review_trigger` now names the events that close the remaining gap.

- Running image: `.agentbox-build/active.json` (host, read via the project bind) records `sourceCommit` `e786197ccb9f56c638d4b0181e77f33ab38b7db9`, `sourceDirty: false`, `delivery: registry`, `activatedAt` 2026-10-30T14:22:59.281Z, `imageId` `sha256:9776d2fc515c…`; `docker inspect agentbox --format '{{.Image}}'` and `$AGENTBOX_IMAGE_HASH` both return `sha256:9776d2fc515c5922cde9f7791248f731416192a6b4a66e8d6d06b15bfd5c892d`. The running container therefore runs main at `e786197cc`.
- `supervisorctl status agentbox-sessions` → `RUNNING pid 491, uptime 5:00:52`. `ls -l /run/agentbox-sessions/sessions.sock` → `srw-rw---- devuser ab-sessions`.
- `agentbox-sessions list` → eight rows: seven seeds (`abs_*`, `origin: seed`) plus `tab0` (`agentbox:0`, `origin: external`). `antigravity` is `blocked: You are currently not signed in`; `codex`, `deepseek`, `loom-raw`, `openrouter`, `router`, `tab0` and `zai` are `idle`. `agentbox-sessions call '{"op":"list"}'` returns the same set with `"ok":true`.
- `command -v aoe` → not found; `ss -ltn | grep -c ':9095 '` → 0.
- `git grep -nE '\baoe\b|agent-of-empires|aoe-curl|aoe-serve' -- ':!docs' ':!*.md'` at `e786197cc` finds no live consumer, only residue: the retained `aoe-profiles` volume (`docker-compose.yml:144,194`, `flake.nix:3868,3906`, by design in the cutover section); stale help text naming `/aoe/*` routes (`agentbox.sh:2767,2841`); a stale apply-catalogue summary (`schema/agentbox.toml.apply.json:92`); stale comments (`config/entrypoint-unified.sh:1516`, `management-api/middleware/auth.js:23`, `management-api/routes/sessions-boundary.js:10`); the `aoe-hooks` prune rule (`config/registered-hooks.txt:53-54`); the one-shot `scripts/activation/session-plane-cutover.mjs:6`; and the CI test that guards the no-attach invariant (`.github/workflows/invariants.yml:85`).

Remaining gap (why `partial` stays): §11 all-seed acceptance. Antigravity needs operator sign-in. OpenRouter now reports `idle`, but no round trip was sent from this close-out, so its 401 is not shown fixed. The session-boundary HTTP 500 (`RedactionShapeError`) is not visible in the `supervisorctl tail` window of this boot, which is not evidence of a fix.

Re-verified 2026-10-31 at `b65c3d4ed`. Governed paths changed: `agentbox.toml`: comments only: corpus verbs named as `ontomark`, flat-layout wording (`f4beec643`, `7aa9365d4`); `config/entrypoint-unified.sh`: the `ONTOLOGY_PAGES_DIR` / `AGENTBOX_VAULT_LEGACY_PATHS` override tier is removed (ADR-2028 re-verification), `ONTO_PAGES` reads `VAULT_PAGES`, and the Phase 5d skip line says "[vault] liveness gate" (`7aa9365d4`); `config/tmux-autostart.sh`: a comment names `ontomark` (`f4beec643`); `flake.nix`: the ontomark comment now names the verbs it owns (`4a07fbfb3`); `management-api/lib/system-manifest.js`: the `[vault].pages` fallback is `"."`, matching the schema default (`eff6c29c1`); `schema/agentbox.toml.schema.json`: the `[vault].working` description says pages sit at the working root (`f4beec643`). No section this record governs changed; the decision holds. Re-verified by `git diff 67ab0c541..b65c3d4ed -- <verified_paths>`; no re-implementation was needed. The image carries it at the next rebuild.

Re-verified 2026-10-31 at `97f298db5`: the only delta on this record's governed paths since the previous verification is the sprint-W7 additive work (ADR-2139 Decision 5 `state_budget_tokens`; ADR-2090 `bypass_projects`): new optional keys that default to today's behaviour, in agentbox.toml, config/entrypoint-unified.sh, management-api/lib/system-manifest.js, schema/agentbox.toml.schema.json. None of it touches this record's decision. Re-verified by `git diff 753788564..97f298db5 -- <governed paths>`; status axes unchanged.

## Re-verification — 2026-10-31 (`1e41b64b624af97cf49771d08da82fbf3743acbd`)

Tripped by the W8 ADR-sprint changes. Governed-path delta since `753788564`: `agentbox.toml` gains only four `[model_routing.routes]` entries (`diagram-polish`, `diagram-narrative`, `diagram-synthesis`, `seal-review`) and a comment block (ADR-2130); `schema/agentbox.toml.schema.json` widens the `model_routing.routes` host pattern to `claude|codex|loom|zai` and adds those four keys (ADR-2130). No key, table or code path this record decides is touched, so the decision and status axes are unchanged. Judged from the diff (re-runnable: `git diff 753788564..1e41b64b6 -- services/agentbox-sessions config/session-plane lib/agentbox-sessions.nix flake.nix flake.lock agentbox.toml config/entrypoint-unified.sh config/role-accounts.json config/custody/session-plane-acl.json config/tab0-bridge config/nostr-gateway/gateway.cjs config/nip98-proxy config/tmux-autostart.sh config/hooks/session-state.cjs config/registered-hooks.txt scripts/session-provision.mjs scripts/session-control.cjs scripts/activation/session-plane-cutover.mjs scripts/activation/session-plane-acceptance.mjs management-api/lib/system-manifest.js schema/agentbox.toml.schema.json services/agentbox-manifest/src/stacks.rs services/agentbox-manifest/src/stacks_env.rs tests/cli/session-launch-contract.test.mjs tests/cli/session-control.test.cjs tests/config/session-plane-notify.test.sh`; re-run at integration and the summary above matches it), not by re-running this record's own acceptance checks.

Re-verified 2026-10-31 at `2f15c531b02b8f8393d68d29ce3491712bdd862c` (W7 and W8 integration, `adr-sprint/w78`). Governed-path delta since `97f298db5`: `agentbox.toml`: the four `[model_routing.routes]` diagram routes with their comment block (ADR-2130), and a wording fix on the `bypass_projects` comment (brackets forbidden, scoped to skill routing; ADR-2090); `config/entrypoint-unified.sh`: one line, the `system-one-project --format json` call no longer discards stderr, so a refused slot's reason reaches the boot log (zero bytes on the shipped manifest, checked; the call is still `|| true`, so boot behaviour is unchanged); `management-api/lib/system-manifest.js`: one summary string, the `bypass_projects` wording scoped to skill routing (ADR-2090); `schema/agentbox.toml.schema.json`: the `model_routing.routes` host pattern widened to `claude|codex|loom|zai` with four route keys (ADR-2130), and the `bypass_projects` item pattern forbidding `[` and `]` with its description scoped to skill routing (ADR-2090). Read from the diff and checked against the merged tree's gates (cargo, jest, validator); nothing it changes is a key, table or code path this record decides, so the decision and status axes are unchanged. Re-run: `git diff 97f298db5..2f15c531b -- agentbox.toml config/entrypoint-unified.sh management-api/lib/system-manifest.js schema/agentbox.toml.schema.json`.

## Re-verification — 2026-11-01 (ADR-2164 amendment)

Governed path `config/entrypoint-unified.sh` changed since `2f15c531b`: two hunks (`git diff 2f15c531b..e1893e236 -- config/entrypoint-unified.sh`), both inside the trajectory-recorder hook registration block (its comment, the removed `TRAJ_CONNINFO` input, the `pfx` prefix and the command join), which stops inlining the database conninfo and the learning gates into the registered command. Nothing else in the file changed in that range. This record's claims do not concern that block (matches for trajectory/TRAJ_/RUVECTOR_PG_CONNINFO in it: 0, none about the registration). Decision unchanged; `verified_commit` bumped.

## Re-verification — 2026-11-01 (`cc949bb79`)

Governed-path delta since `e1893e236` is the RuVector Postgres credential custody change (ADR-2164 amendment 2), nothing else:

- `agentbox.toml`: the two `conninfo` URLs drop the `@@RUVECTOR_PG_PASSWORD@@` placeholder password, with their comments.
- `config/entrypoint-unified.sh`: adds `_ab_pg_credential_prepare` and the credential-scrub block, replaces every `RUVECTOR_PG_CONNINFO` site (`.mcp.json`, Codex, ingest command line, runtime-env export, routing-label hook command) with the parts and the password-file path, and removes the claude-flow template copy.
- `flake.nix`: removes the claude-flow config template (`claudeFlowConfigJson` and its `cp`) and the baked `RUVECTOR_PG_CONNINFO` image Env entry, and rewords one dream-engine supervisor comment.

Nothing this record decides is changed; its status axes are unchanged. Re-run: `git diff e1893e236..cc949bb79 -- agentbox.toml config/entrypoint-unified.sh flake.nix`.

Re-stamped again at `09067b095`: the one further change to `config/entrypoint-unified.sh` since `cc949bb79` extends the credential-scrub block so it also walks every `mcpServers` object in Claude Code's per-user state (`~/.claude/.claude.json`, `~/.claude.json`), where the resolved MCP config is cached. Nothing this record decides is changed. Re-run: `git diff cc949bb79..09067b095 -- config/entrypoint-unified.sh`.

## Re-verification — 2026-11-01 (`4f3bd5325`)

Governed-path delta since `09067b095`: `config/entrypoint-unified.sh`: the credential-scrub block (`PGSCRUB_MARKER`) now also rewrites Claude Code's backups and the `*.pre-*`/`*.bak*` snapshots of the projected config, writes atomically (sibling temp file, fsync, rename) keeping owner and mode, and scopes its text rules to RuVector's own values (ADR-2164 amendment 4). This record's decision does not concern these changes. Decision unchanged; `verified_commit` bumped. Re-run: `git diff 09067b095..4f3bd5325 -- config/entrypoint-unified.sh`.

Re-verified 2026-11-05 at `3beca506c` for ADR-2177: the only change to this record's governed paths since its last stamp is ADR-2177's additive SuperSplat hunk (a gated package set and supervisor block, one toml/schema key, a skill registration); this record's decision is unaffected.

Re-verified 2026-11-10 at `062487bec` (PR #43, `dream-review-ledger`; ADR-2190). Governed-path delta since `e2b49adfc`: `config/tmux-autostart.sh` changes one line, the fallback `dream-engine` tmux session (used only when supervisord does not own the loop), which now creates `/home/devuser/workspace/dream-artefacts` and tees `loop.log` there instead of under `.tmp` (`:463`); `schema/agentbox.toml.schema.json` gains three optional string properties in the `dream_machine` object (`git_author_name`, `git_author_email`, `artefact_dir`, `:2981-2992`); no other property, type or closure in the schema changes. The session-plane consumers in `tmux-autostart.sh` are untouched. The decision and status axes are unchanged. Re-run: `git diff e2b49adfc..062487bec -- config/tmux-autostart.sh schema/agentbox.toml.schema.json`.

Re-verified 2026-11-10 at `69d4a8488` (PR #43 review fixes; ADR-2190). Governed-path delta since `062487bec`: `config/tmux-autostart.sh` moves the fallback `dream-engine` tmux session's log from the artefact directory to `/home/devuser/workspace/.agentbox/dream-loop.log` and adds a two-line comment (`:454-465`); nothing else in the script changes; `schema/agentbox.toml.schema.json` rewrites only the `description` strings of the three `dream_machine` keys added at `062487bec` (`git_author_name`, `git_author_email`, `artefact_dir`, `:2981-2992`): the identity becomes a fallback and the artefact directory notes the legacy-path guard; no property, type, default or closure changes. The session-plane consumers in `tmux-autostart.sh` are untouched. The decision and status axes are unchanged. Re-run: `git diff 062487bec..69d4a8488 -- config/tmux-autostart.sh schema/agentbox.toml.schema.json`.

Re-verified 2026-11-10 at `571c0ad43` (PR #45, ADR-2191, the Bend toolchain). Governed-path delta since `69d4a8488`: `agentbox.toml` gains `[toolchains].bend = true`; `flake.nix` gains `bendLib` and `bendPackages`, one `++ bendPackages` in `allPackages` and one in the `toolchains` layer group, and `ENABLE_BEND` in the image environment; `management-api/lib/system-manifest.js` gains the `bend` entry (rebuild class); `schema/agentbox.toml.schema.json` gains the boolean `toolchains.bend`. Every hunk is an addition apart from one re-wrapped line in the `toolchains` layer group. The change adds a gated language toolchain and no listener, published port, mount, volume, supervisor program, secret, identity, model route, vault path, registry entry or Nostr kind, and it alters no existing gate, so what this record decides is not touched. CI on that commit passed the flake evaluation on both architectures, config validation with the TUI round trip, the contract and adapter suites and the custody rehearsal. Re-run: `git diff 69d4a8488..571c0ad43 -- <verified_paths>`.

Re-verified 2026-11-11 at `237178730` (ADR-2192, ADR-2193, ADR-2194 at `04638a618`; ADR-2195 at this commit). Governed-path delta since `571c0ad43`: `agentbox.toml` gains `[skills.routing] scope = "all"` (ADR-2192) and `cad = false`, `cad_print = false` under `[skills.spatial_and_3d]` (ADR-2195); `config/entrypoint-unified.sh` reads `[skills.routing].scope` and, only when it is `all`, adds `AGENTBOX_SKILL_ROUTE_SCOPE=all` to the routing hook command and to `runtime-env.sh` (which also gains one comment line); `flake.nix` gains `supervisordLauncher`, listed ahead of `pythonRuntimeEnv` in `pythonBasePackages` (ADR-2193: PID 1 is started by the runtime env's interpreter; the entrypoint's `exec supervisord` line is unchanged), `motionRenderPkg` in `skillToolPackages` (ADR-2194), and the CAD gate (ADR-2195): `cadLib`, `cadEnabled`, two gated additions to `spatialPackages`, a gated `[program:cad-engine]` block bound to `127.0.0.1:3245`, gated `/usr/share/fonts` links and `ENABLE_CAD` in the image environment; `management-api/lib/system-manifest.js` rewords the skill-router summary for the scope setting and gains the `cad` and `cad-print` entries (both `rebuild`); `schema/agentbox.toml.schema.json` gains the `scope` enum under `skills.routing` and the `cad` and `cad_print` booleans under `skills.spatial_and_3d`. The session plane, its seeds, `config/role-accounts.json` and its supervisor block are untouched; the deltas are in skill routing, PID 1's launcher and the CAD gate. Run on this commit in the container: the configuration jest suites (294 passed), `skill-lint`, `skill-count-check`, the manifest validator, the egress register check, the secret inventory, the crate licensing check, the role-isolation and runtime-contract shell tests, `python-runtime-path` and `cad-launcher`. The flake was NOT evaluated (no Nix in the container) and no image has been built from it. The decision and status axes are unchanged. Re-run: `git diff 571c0ad43..237178730 -- <verified_paths>`.

Re-verified 2026-11-11 at `1e7d1d2b2`. Governed-path delta since `237178730`: `agentbox.toml` only, where `[skills.spatial_and_3d]` `cad` and `cad_print` go from `false` to `true` (ADR-2195, operator's decision) and their comment is reworded. No other key changes. The gated additions this turns on are the ones the previous note describes as gated off: the CAD launcher, wheelhouse and Xvfb in `spatialPackages`, `[program:cad-engine]`, the `/usr/share/fonts` links and, for `cad_print`, OrcaSlicer. None has been evaluated or built. The manifest validator and `tests/config/cad-launcher.test.sh` (35) pass on this commit.

Re-verified 2026-11-11 at `a1d16473e` (skill-estate audit). Governed-path delta since `1e7d1d2b2`: `agentbox.toml` sets `[system_one.consumers].skill_intent = false` (it doubled each routed turn's input for a blind pick that was never adopted; identical picks on the 86 labelled cases at half the cost) and rewords one comment under `[skills.routing]` (the hook is registered with an 8 s timeout); no other key changes. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint and its self-test, skill-count, routing-table, the manifest validator, the router jest suites (104) and configuration jest (301), corpus and parity tests (the corpus's baked-versus-repo comparison fails in this container until the next rebuild carries the new descriptions; CI has no baked tree and skips it). The decision and status axes are unchanged.

Re-verified 2026-11-11 at `924f4282a` (ADR-2196). Governed-path delta since `a1d16473e`: `agentbox.toml` rewords the `[skills.routing].label_log` comment to record that EXP-B8 is over (the key was already `false`); no key changes; `config/entrypoint-unified.sh` drops the `_probe_closure` of the deleted openai-codex MCP server, which would have failed the boot under `ENABLE_CODEX`; `flake.nix` adds `semgrep`, `gitleaks`, `trivy` and `jujutsu` to the ungated `basePackages`; removes `codexMcpPkg`, its `npmServicePackages` entry and its copy into the openai-codex skill folder (the codex CLI, `toolchains.codex` and the codex-plugin-cc payload are unchanged); and gives `[program:podcast-cron]`'s `environment=` PATH util-linux and `vaultPackages` via `lib.makeBinPath`; `management-api/lib/system-manifest.js` drops the openai-codex MCP server from the codex toolchain summary. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (124), skill-count, routing-table, the manifest validator, router and configuration jest, the corpus test (its baked-versus-repo comparison fails in-container until the next rebuild), and the agentbox-manifest and podcast-ingest cargo tests. The Nix changes are not evaluated or built. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `0ed05167b` (ADR-2196, removal of the dead `skills.browser.playwright` switch). Governed-path delta since `924f4282a`: `agentbox.toml` removes `[skills.browser].playwright` and its comment (the key was `false` and drove no skill); `flake.nix` drops `playwright` from the security-exception filter and `ENABLE_PLAYWRIGHT` from the image environment (the playwright skill is gone and local browsers are forbidden here); `schema/agentbox.toml.schema.json` removes the `skills.browser.playwright` property and the `security.exceptions.playwright` block. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator, manifest catalogue, configuration jest (301), agentbox-manifest cargo tests (235), skill lint (124). The flake edits are two whole-line deletions, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `f475e0b8e` (ADR-2196, removal of the dead `skills.browser.qe_browser` switch). Governed-path delta since `0ed05167b`: `agentbox.toml` removes `[skills.browser].qe_browser`; `flake.nix` drops `ENABLE_QE_BROWSER` from the image environment (nothing read it); `schema/agentbox.toml.schema.json` removes the `skills.browser.qe_browser` property. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator (live and default manifests), manifest catalogue, configuration jest (301), the TUI non-interactive validation (5), agentbox-manifest cargo tests (235). The flake edit is one whole-line deletion, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `2c4b365b4` (ADR-2196, second pass). Governed-path delta since `f475e0b8e`: `flake.nix` puts `torch-bin` and `torchvision-bin` inside `pythonRuntimeEnv` behind `[skills.data_science].pytorch` (replacing a bare, unimportable package), adds `openssl.bin`, `gdal`, `pngquant`, `bun` and `manim` to `basePackages`, `trunk`, `cargo-leptos`, `leptosfmt` and `rust-analyzer` to `wasmPackages`, `arnisPkg` (lib/arnis.nix, pinned v3.4.0) to `skillToolPackages`, and drops the lichtfeld comment from the GPU-wrap list. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (123), skill-count, routing-table, manifest validator and catalogue, configuration jest (301), corpus and parity tests (the baked-versus-repo comparison fails in-container until the rebuild), system-one-eval. arnis's source hash was reproduced independently with scripts/nar-hash.py, which also reproduces the pinned StatCraft hash. The Nix is not evaluated or built. The decision and status axes are unchanged.

## Scoped source check — 2026-11-16

The only change to this record's governed paths since its previous `verified_commit` is `25f751250` plus `e188960d9` (a `flake.nix` PATH edit for the same leg) (the diagram-review audit leg: `[diagram_review]` keys `gemini_*` renamed `audit_*` with aliases, `producer_family` added, system-manifest and setup-seed text, a supervisor comment; ADR-2131 amendment of the same date). Checked mechanically: nothing else touched these paths in between. The change does not concern this record's decision, and its claims were not otherwise re-read. Decision and status axes are unchanged.

Re-verified 2026-11-17 at 8c895455a: `agentbox.toml` changes only inside `[system_one]` (`backend` `typesafe` to `laya`, `local_only` filled with eighteen consumers), and `flake.nix` vendors the governance contract module into the management-api and nostr-bridge packages and adds `AGENTBOX_RELAY_ALLOWED_PUBKEYS` to the management-api supervisor environment; this record makes no claim about it.

## Scoped SystemScape mount review — 2026-11-18

Reviewed at `de01d60a408b9eb057a3b6257aabd9f764671c94`; governed deltas: config/entrypoint-unified.sh, flake.nix.
The reviewed source delta is limited to the read-only SystemScape settings mount
and its boot-time link, plus the 0.4.0 package pin and exact upstream lock.
No published port, credential, identity, role or adapter authority changes.
Package tests (49), hosts-layer checks (8), actual boot-block fixture and
persistent-volume checks passed. Production mount acceptance remains separate;
this scoped review does not re-audit unrelated history or promote status axes.

## Messaging rollout source review — 2026-11-18

Reviewed at `ceab43d415f6efd28c0bbf39def9179e07f7fb2c`. Existing size caps now
mark cuts; long DMs use bounded numbered parts; peek retains the newest tail;
large session sends use a private named tmux buffer, with UTF-8 forced for
machine-readable replies under a C locale. Ownership and transport authority
are unchanged. Egress-register edits only refresh line citations, not consent
or destinations. Consumer-test locality follows the explicitly selected vendor.
Focused message tests and the sessions, System One and plugin regressions were
run; deployment acceptance remains separate. No status axis is promoted.

## Re-verification — 2026-11-20 at `9263a39761c0c69e651e77ec1c91be33f015a1b5`

Governed delta: `config/entrypoint-unified.sh` changed in one block: the browser-gpu registration probe (~:2248) now accepts HTTP 200 or 503 from `http://browsercontainer:8931/health` instead of `curl -f` (ADR-2207 D5), a net +2 lines, so every line after ~:2248 sits two lines lower. Nothing else in the file moved. The session-plane code is untouched. The stale-`aoe` residue list in the 2026-10-13 note cited `agentbox.sh:2767,2841`; `grep -nw aoe agentbox.sh` and `grep -n '/aoe/' agentbox.sh` find nothing on either origin/main or this branch, so the cited lines no longer carry it; the citation is historical. `config/entrypoint-unified.sh:1516` is before the change. The Decision is unchanged and no claim of this record is falsified by the ADR-2207 sidecar refresh. Commands run: `git diff f97628381..9263a3976 -- services/agentbox-sessions config/session-plane lib/agentbox-sessions.nix flake.nix flake.lock agentbox.toml config/entrypoint-unified.sh config/role-accounts.json config/custody/session-plane-acl.json config/tab0-bridge config/nostr-gateway/gateway.cjs config/nip98-proxy config/tmux-autostart.sh config/hooks/session-state.cjs config/registered-hooks.txt scripts/session-provision.mjs scripts/session-control.cjs scripts/activation/session-plane-acceptance.mjs management-api/lib/system-manifest.js schema/agentbox.toml.schema.json services/agentbox-manifest/src/stacks.rs services/agentbox-manifest/src/stacks_env.rs tests/cli/session-launch-contract.test.mjs tests/cli/session-control.test.cjs tests/config/session-plane-notify.test.sh`; `bash -n config/entrypoint-unified.sh` → clean. Re-run the diff to reproduce.

## Re-verification — 2026-11-20 at `f6a87328266381a2f2f1bf6ddf7050ebd72eda49`

Governed delta: `config/entrypoint-unified.sh` changed in one hunk, `:2336-2348` (W3-05, ADR-2210): the `[interaction_plane.proxy]` projection now sources `config/lib/nip98-config.sh` and calls `ab_nip98_project` when that file is readable, and otherwise falls back to the previous `agentbox-manifest nip98-config` call. The hunk is a net +6 lines, so every entrypoint line after about `:2348` sits six lower than at the previous stamp; line citations in earlier notes are as of their own commits. Governed delta: `flake.nix` changed in one line, `:3169`: the `[program:nip98-proxy]` supervisor `environment=` gains `NIP98_PROXY_REQUIRE_CONFIG="1"` (W3-05, ADR-2210). One line replaces one line, so no `flake.nix` citation moves, and nothing else in the file changed. `config/nip98-proxy/proxy.mjs` also changed (W3-05, ADR-2210).

**Amendment (additive, no claim falsified).** This record says the NIP-98 proxy on `:9096` keeps its named operator routes and returns 404 for unknown routes, with no default upstream. No hunk touches routing. What changed is the proxy's behaviour while its boot config file is absent: under `NIP98_PROXY_REQUIRE_CONFIG="1"` (`flake.nix:3169`) it refuses every NIP-98 and session identity until `nip98-proxy-config.json` is readable (`proxy.mjs:182-183`, `:260-272`, `:1086-1099`), where before an absent file meant "no allowlist, any valid signer". The session-plane claims (socket, ACL, `abs_` sessions, picker) are not touched. Code drift for the owner: the comment above the entrypoint hunk, `config/entrypoint-unified.sh:2336-2337` ("absent section ⇒ file removed (proxy then runs on baked env alone)"), is no longer true, because `ab_nip98_project` writes an explicit empty config when the section is absent (`config/lib/nip98-config.sh:28-31`) and an absent file now closes the door. The comment was left alone; this task writes only `docs/adr/`. `bash -n config/entrypoint-unified.sh` → clean. Commands run: `git diff 2ebc3859c..f6a873282 -- services/agentbox-sessions config/session-plane lib/agentbox-sessions.nix flake.nix flake.lock agentbox.toml config/entrypoint-unified.sh config/role-accounts.json config/custody/session-plane-acl.json config/tab0-bridge config/nostr-gateway/gateway.cjs config/nip98-proxy config/tmux-autostart.sh config/hooks/session-state.cjs config/registered-hooks.txt scripts/session-provision.mjs scripts/session-control.cjs scripts/activation/session-plane-acceptance.mjs management-api/lib/system-manifest.js schema/agentbox.toml.schema.json services/agentbox-manifest/src/stacks.rs services/agentbox-manifest/src/stacks_env.rs tests/cli/session-launch-contract.test.mjs tests/cli/session-control.test.cjs tests/config/session-plane-notify.test.sh`. Re-run the diff to reproduce.

Re-verified 2026-11-20 at dd78dba42: `git diff 57136dbc0..dd78dba42 -- config/nip98-proxy/proxy.mjs`. One hunk, in the pending-config poll (now `proxy.mjs:1086-1105`): the restart probe parses the file as well as checking it is readable, so a half-written file is still pending. No request path, route or identity check changes, so no claim in this record is affected.

## Re-verification — 2026-11-20 at `0913d5458837d8c4d1fa4b5b3e52b70e7975cb5a` (closeout branch)

Governed delta: `config/entrypoint-unified.sh` changed only in a comment block at `:2333-2339` above the nip98 projection (net +2 lines, so lines after `:2338` move by +2). No executable line changed. `config/nip98-proxy/proxy.mjs` (NIP98-STALE-CONFIG): under `NIP98_PROXY_REQUIRE_CONFIG=1` the config poll now also runs when a file was loaded. The proxy keeps the loaded text (`LOADED_CONFIG_RAW`) and exits 0 for a supervised restart when a readable, parsing file differs from it, never before 3.5 s of uptime (`proxy.mjs:1094-1118`, the comparison at `:1112`). The pending behaviour (refuse every identity until a readable file appears), routing, header stripping and re-injection, the verifier and the allow-list parsing are untouched. The fix is partial, as the ADR-2210 note says: the previous boot's file is still served until Stage B rewrites it. `flake.nix` changed only in a comment in the generated compose file's header (R-025, the optional `claude-zai` sidecar, `:4164-4169`): comment text, one line longer, so `flake.nix` lines after `:4165` move by +1. No program, port, mount, environment value or derivation changes. Citations in this record to lines after these points are as of their own commit and are not renumbered. Commands run on this commit: `git diff 6a73c5a73..0913d5458 -- <the paths above>` read in full; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified.

## Re-verification — 2026-11-21 at `aa6c38322068d21b39515feeecc128434612051e` (lost beema key)

Tripped by `fix/beema-key`. The governed delta is three hunks, the same in every record it trips: `agentbox.toml` and `setup/agentbox.default.toml` drop one allowlist entry, the operator's lost older beema key `cd37af94…`, and relabel `b41654017f…` as beema in two trailing comments; the manifest golden fixture drops the same entry. This record was read for any claim about those lines and makes none; its decision is untouched. Checked with `git diff origin/main..aa6c38322 -- agentbox.toml setup/agentbox.default.toml services/agentbox-manifest/tests/golden/live-agentbox.toml` and `cargo test` in `services/agentbox-manifest` (all pass).

## ADR-2214 drift check — 2026-11-22

Compared every governed path changed by `fc95b3877` (ADR-2214). Those changes
move `/home/devuser/.gemini` from a tmpfs to the named volume `agentbox-
antigravity-state`, set `[providers.gemini].auth_mode = "oauth"`, add `gemini`
to the OAuth-capable providers, export `AGENTBOX_ANTIGRAVITY_AUTH_MODE` to the
Antigravity consultant, and correct comments and docs. No session seed changes.
ADR-2214 is the route to closing this record's Antigravity sign-in gate; that
gate stays open until a sign-in survives a restart. No value, authority,
boundary or runtime behaviour governed by this decision changes. This is source
verification, not activation.

## ADR-2215 drift check — 2026-11-22

The launch contract adds each CLI's approval-bypass flag to the codex, antigravity
and opencode templates; the matching Rust and contract assertions follow. The
resolution rules, the roster, worktrees, blockers, trust and daemon parity are
unchanged, and the live launch tier still starts every seed unblocked. The §11
acceptance gaps recorded above are unaffected. Source verification only.

## Comment-drift check — 2026-11-23 at `469e55367`

Governed delta: `agentbox.toml` changed only in the comment above `[sidechain.dreamlab-txbt4]` (`:2042-2043`): "Off until the lead starts it" becomes "On since 2026-10-03", which matches `enabled = true` and the baked `autostart=true` producer, mirror and faucet programs. It is line-count neutral, so no `agentbox.toml:NNNN` citation moves, and no key or value changes. No decision, status axis or claim of this record is affected. Run: `git diff 59b1aca1c..469e55367 -- <governed paths>` read in full; the agentbox-manifest crate passes `cargo test` and `cargo clippy --all-targets -- -D warnings`, and `scripts/agentbox-config-validate.sh agentbox.toml` reports the manifest valid.

## Re-verification — 2026-11-23 at `06c2f701130aa94edf24a20f9f86de2131a0bcf4`

Governed delta since `469e55367`: `config/entrypoint-unified.sh`, `config/nip98-proxy/config-path.mjs`, `config/nip98-proxy/proxy.mjs`, `config/nip98-proxy/selftest.mjs`, `schema/agentbox.toml.schema.json`. In `config/entrypoint-unified.sh` the only hunk is in the `[interaction_plane.proxy]` projection (`:2343-2357`): the fallback branch, taken only when `config/lib/nip98-config.sh` is unreadable, now chowns a root-owned workspace `.agentbox` back to devuser first (`:2348-2350`), and a comment records that the fallback leaves the file `1000:1000 0600` so the door stays closed under role isolation (`:2353-2354`). Five lines added, so lines after `:2347` sit five lower than at `8db362bc5`. `schema/agentbox.toml.schema.json` gains the optional `adapters.connect_timeout_ms` property (ADR-2035: one integer, or a table of per-slot integers, each at least 1) at `:101-145`. It is additive, 45 lines, so lines after `:99` sit 45 lower than at `8db362bc5`; no existing property is changed or tightened. `agentbox.sh` adds `config` to the usage text (`:62`) and to the subcommand allowlist (`:2055`). The `config)` dispatch to `cmd_config` already existed (`:2900`, `cmd_config` at `:2448`), so an existing verb is exposed and nothing else changes; lines after `:61` sit one lower than at `8db362bc5`. `config/nip98-proxy/proxy.mjs` changes in three ways. (1) The boot-config path is chosen by uid through the new `config/nip98-proxy/config-path.mjs` (`proxy.mjs:254`; uid 1000 keeps the workspace file, any other uid reads only `$AGENTBOX_SECRETS_DIR/nip98-proxy-config.json`, and no permitted path means PENDING, `proxy.mjs:274`, `:1126`). (2) The URL it verifies is the raw query minus the proxy's own credential parameters, with one `forwardedProto()` value (`proxy.mjs:532-541`). (3) An inbound `X-Forwarded-Prefix` is dropped and the proxy re-emits its own, taken from the route's stripped prefix (`:891`, `:914`, `:1039`, `:1051`); an inbound `x-forwarded-proto` is likewise dropped on the WebSocket path and re-emitted once (`:1040`). The strip-and-re-inject of `x-agentbox-pubkey` and `x-agentbox-auth-mode` (`:888`, `:915`, `:1032`), route and allow-list parsing, verifier loading and the identity checks are not touched. `config/nip98-proxy/selftest.mjs` grows to cover the above (`NODE_PATH=management-api/node_modules node config/nip98-proxy/selftest.mjs`: 142 PASS, `OK - 0 failure(s), 0 skip(s)`); the "133 pass" figure on line 116 is as of that commit. The session-plane claims (socket, ACL, `abs_` sessions, picker) and the proxy's named routes with no default upstream are untouched: `routeFor` only gains `strippedPrefix` in its return value (`proxy.mjs:358`). One open item from the 2026-11-20 amendment is resolved: the entrypoint comment that said an absent section removes the file now reads "absent section => an explicit empty config (ab_nip98_project), never an absent file" (`entrypoint-unified.sh:2336-2338`). `agentbox.sh:2767,2841`, cited in the 2026-10-13 note, remains historical.

Judged from `git diff 469e55367..06c2f7011 -- config/entrypoint-unified.sh config/nip98-proxy/config-path.mjs config/nip98-proxy/proxy.mjs config/nip98-proxy/selftest.mjs schema/agentbox.toml.schema.json`, read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Re-verification — 2026-11-23 (2) at `538c223973ee1aa1fb18a7521b5ea91d3e9535ac`

Governed delta since `06c2f7011`: `agentbox.toml`, `flake.nix`, `schema/agentbox.toml.schema.json`. The delta is the poker house seat's optional operator alert (`e59b51980`), plus the seat binary pin (`538c22397`, `lib/poker-citizen.nix`, not a path this record governs). `agentbox.toml` gains one commented-out `# alert_pubkey = ""` line under `[poker_citizen]` (`:2098`); no key or value changes, and lines after `:2095` sit one lower (`role_isolation = false` is now `:2616`, was `:2615`); `flake.nix` gains `pokerCitizenAlert` (`:473`) and the per-seat `alertPubkey` (`:489`), each `unplaceheld (… or "")`, and appends `POKER_CITIZEN_ALERT_PUBKEY` to the `[program:poker-citizen]` and `[program:poker-citizen-<name>]` environment lines only when the value is non-empty (`:3434`, `:3449`); lines after `:468` sit three lower and lines after `:486` four lower; `schema/agentbox.toml.schema.json` declares an optional `alert_pubkey` string (pattern `^([0-9a-fA-F]{64}|npub1[0-9a-z]+)?$`) on `[poker_citizen]` (`:4281`) and on `[poker_citizen.<name>]` (`:4311`); the per-seat object keeps `additionalProperties: false`; lines after `:4277` sit five lower and after `:4302` ten lower. Every hunk is additive: one optional key under `[poker_citizen]` and `[poker_citizen.<name>]` and one environment projection; the seat opens no listener and adds no program, port, mount, volume or manifest gate. Nothing this record decides (Replace Agent of Empires with an owned, tmux-backed session plane that reconciles to the manifest) reads `alert_pubkey` or `POKER_CITIZEN_ALERT_PUBKEY`. Line correction: the `NIP98_PROXY_REQUIRE_CONFIG="1"` citation (`flake.nix:3169`) in the 2026-11-20 amendment is now `flake.nix:3174`. Review trigger: not fired.

Judged from `git diff 06c2f7011..538c22397 -- agentbox.toml flake.nix schema/agentbox.toml.schema.json`, the hunks read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified beyond the line corrections above. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Re-verification — 2026-11-25 at `baad4cdc100777f84f09edce22698fb9573858b9`

Governed delta since `538c22397`: `agentbox.toml` only, one line. `d6b019afb` sets `[features.jev_compaction].cache_warm` from `"compact"` to `"off"` (`agentbox.toml:809`): an idle session near prompt-cache expiry is no longer compacted; threshold compaction (`compact_at_percent`, `compact_at_tokens`) and `enabled = true` (`:802`) are unchanged. The hunk is line-count neutral, so no `agentbox.toml:NNNN` citation moves.

This record replaces Agent of Empires with the tmux-backed session plane, which reconciles to `[[sessions]]` in the manifest. The session declarations are untouched. The record's busy/idle wording is session state and unrelated to the cache-warm idle timer. Claim still true. (Observed while verifying, not a claim of this record: at this revision `scripts/ci/check-ports-loopback.mjs` exits 1 on `docker-compose.bonsai.yml:19`; see ADR-2013's 2026-11-25 note.)

Checked with `git diff 538c22397..baad4cdc1 -- <verified_paths>` (the one hunk above), a search of this record for `cache_warm`, cache-warm, prompt-cache and idle-compaction claims (none), `scripts/agentbox-config-validate.sh agentbox.toml` (valid, 6 advisory warnings) and `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Re-verification — 2026-11-27 at `b8240a223a8d61a1aecd3df139f0636e3a9f42aa`

Governed delta since `0b8d2b188`: `agentbox.toml` only, one line. `b8240a223` sets `[features.jev_compaction].fallback` from `"rules"` to `"summary"` and extends that line's comment (`agentbox.toml:824`): a compaction that cannot get under the trigger now hands over to Claude Code's built-in summary instead of being installed. The same commit repins factrail to 0.1.3 in `lib/factrail.nix`, which is not a governed path of this record. The hunk is line-count neutral, so no `agentbox.toml:NNNN` citation moves.

This record decides: Replace Agent of Empires with an owned, tmux-backed session plane that reconciles to the manifest. `fallback` under `[features.jev_compaction]` is read only by the factrail projection in `config/entrypoint-unified.sh`; nothing this record decides reads it, and this record makes no claim about the compaction fallback. Claim still true.

Checked with `git diff 0b8d2b188..b8240a223 -- <verified_paths>` (the one hunk above), a search of this record for claims about the compaction `fallback` (none), `scripts/agentbox-config-validate.sh agentbox.toml` (valid, 6 advisory warnings) and `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Scoped VNC-credential re-verification — 2026-12-03

The diff to `1e192d592` (ADR-2040 follow-on, including the finite-input mint fix) touches this record's governed paths as follows. `config/entrypoint-unified.sh` gains one block after the jupyter-lab token, gated on `ENABLE_DESKTOP`, that mints the VNC credential 0600 under `~/.local/share/vnc`; no other boot phase, order or variable changes. `flake.nix` changes only two supervisor command lines: `[program:xvnc]` swaps `-SecurityTypes None` for `-SecurityTypes VncAuth -PasswordFile /home/devuser/.local/share/vnc/passwd`, and `[program:x11vnc]` swaps `-nopw` for `-passwdfile /home/devuser/.local/share/vnc/password`. `tests/config/vnc-credential.test.sh` (12 checks), `tests/security/check-listeners.test.mjs` (15) and the role-isolation supervisor and secrets-delivery contracts pass. Only this change was re-verified; existing decision, implementation and activation claims are retained, not promoted.

## Scoped derived-writer resume verification — 2026-12-03

Reviewed the governed delta through `19d3a02451c316b3e96424c251f615ed752740f4`: `agentbox.toml`. `[memory_learning].aggregate_sweep` and `pattern_distillation` return from `false` to `true` now that the ADR-2228 vocabulary rewrite is applied, and the comment above them is replaced; no other key changes. Nothing this record governs (Replace Agent of Empires with an owned, tmux-backed session plane that reconciles to the manifest) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped JunkieJarvis-investigation verification — 2026-12-04

Reviewed the governed delta through `7903ea59bcda09fa6bf8387434bc87baabd5913d`: `agentbox.toml` adds one flat key, `[sovereign_mesh].junkiejarvis_investigate = true`, with its comment, directly after `junkiejarvis_clarify_before_acting`; no other key changes; `schema/agentbox.toml.schema.json` adds the boolean property `sovereign_mesh.junkiejarvis_investigate`; no other property changes. The key gates the JunkieJarvis problem investigator (ADR-2088 amendment) and fails closed. Nothing this record governs (Replace Agent of Empires with an owned, tmux-backed session plane that reconciles to the manifest) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped qwen4 model-id verification — 2026-12-04

Reviewed the governed delta through `9516b9cb30ead73da53f83f4848dd89c1e0d04e3`: `agentbox.toml` changes three model ids from Qwen3.8 names to `qwen4-35b-a3b` (`[skills.ontology.condense].model`, the Loom rung of the `diagram-polish` route, `[poker_coach].model`); no key is added or removed; `scripts/session-provision.mjs` changes only the `loom-lan` fallback model key used when `LOOM_MODEL` is unset; the `loom-agent/current` binding and the `loom-raw/qwen3.8-27B` legacy alias for saved sessions are unchanged. The Loom now serves Qwen4-35B-A3B and its façade answers any model name, so these are naming changes behind the model-swap door. Nothing this record governs (Replace Agent of Empires with an owned, tmux-backed session plane that reconciles to the manifest) changes meaning; the decision holds. Activation is not claimed by this source check.
