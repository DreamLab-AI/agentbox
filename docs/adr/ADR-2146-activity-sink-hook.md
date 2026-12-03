---
id: ADR-2146
title: Agent activity leaves through one generic, manifest-gated, fail-open sink hook
date: 2026-10-17
decision_status: accepted
implementation_status: complete
activation_status: inactive
supersedes: []
superseded_by: []
verified_commit: 1e192d592fb639bf6581c7c69d91d0dd6603a58d
verified_paths: [config/hooks/activity-sink.cjs, config/entrypoint-unified.sh, services/agentbox-manifest/src/stacks.rs, services/agentbox-manifest/src/stacks_env.rs, tests/config/activity-sink.test.js, config/egress-policy.json]
owner: jjohare
review_trigger: a second consumer of the sink, a change to the wire body, a new event or tool class, moving the token under role isolation (ADR-2122), or any change to the ADR-2026 redactor
repo: agentbox
domain: GOVERNANCE-capabilities
---

# ADR-2146 — Agent activity leaves through one generic, manifest-gated, fail-open sink hook

## Scoped transcript-repair verification — 2026-11-30

Reviewed the governed delta through `50984e97c676dfefc42b1314ca558192f173facd`: `config/entrypoint-unified.sh`, `services/agentbox-manifest/src/stacks.rs`.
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

Reviewed at `9ce9c2c2cd3be8e339139c7786657b5c3d158bc5`. Only the shared entrypoint changed. Its memory and Antigravity additions and AoE directory removal leave activity-sink registration, token handling and event filtering unchanged. The combined activity-sink/skill-route suites pass 126 offline tests. No real prompt or token was sent to an external sink.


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
External consumers want live agent activity: which files an agent is touching, what it was asked, and what it answered. The first consumer is a host-side code-visualisation service (Codescape), which draws agents as presences on the code graph and listens on a compose-network-only ingest port (for example `http://codescape:4101/ingest/v1/activity`). Two existing seams were considered and rejected (see Alternatives). Hooks have two registration sites, the root session (`config/entrypoint-unified.sh`) and per-profile settings (`services/agentbox-manifest/src/stacks.rs`), and a new hook has to be wired in both (ADR-2068). Prompt and answer text leaving the container is egress under ADR-2026.

## Decision
1. **One generic hook:** `config/hooks/activity-sink.cjs`. It names no consumer. For each event it POSTs one record `{actor, kind:"agent", event, tool, paths, text, ts_ms, session_id}` with `Authorization: Bearer <token>`:
   - `PostToolUse`: Read, Edit, Write, MultiEdit and NotebookEdit post their file path; Grep and Glob post `path`, or the cwd if there is none. Paths are absolute. Every other tool, Bash included, posts nothing.
   - `UserPromptSubmit`: the prompt.
   - `Stop`: the last assistant text read from the transcript tail.
   - `actor` is `<ACTIVITY_SINK_ACTOR | AGENTBOX_PROFILE | AGENT_STACK | claude>:<first 8 characters of the session id>`.
2. **Gated by `[integrations.activity_sink]`** (`enabled`, `url`, `token_file`, `token_env`, `events`). The gate is boot-class:
   - The entrypoint registers the hook in `~/.claude/settings.json`, and `provision-stacks` registers it in every Claude profile.
   - Only the selected events are registered. `post_tool_use` carries a file-tool matcher, so node never starts for a Bash call.
   - Root registration filters out any prior entry and then pushes the canonical one, so a changed url or token path corrects itself. Profile settings are rewritten whole every boot.
   - When the gate is off, or the url is empty or not http(s), every registration is retracted. A settings file with no entry is left byte-identical.
3. **The token value is never inlined.** The command carries only the url, the token file *path* or env-var *name*, and the event list. `settings.json` is a host mount.
4. **Fail-open, with the egress side fail-closed:**
   - The request budget is 1 s, with a hard exit shortly after it. The hook writes nothing to stdout and always exits 0.
   - It never sends without a token.
   - It never sends the token over plaintext to a public host. `https:` is always allowed. `http:` is allowed only to localhost, 127.0.0.0/8, `::1`, RFC 1918 addresses or a single-label compose service name. Anything else is refused before the token is read, with one stderr line naming only the host.
   - `AGENTBOX_EGRESS=0` stops the route, and `AGENTBOX_EGRESS_REDACTION=0` refuses it.
   - Text is redacted with the ADR-2026 prose redactor (`lib/egress-policy.cjs`) **before** it is truncated to 2 KiB on a UTF-8 boundary. If redaction fails, `text` is `null`, never the raw string.
   - The route is listed in the egress register (`config/egress-policy.json`, row `activity-sink`).
5. **Redactor choice.** The consumer's decision record asked for the trajectory recorder's redactor. That one is shell-shaped. The ADR-2026 prose redactor is the contract for session text leaving the container, and on prose the two agreed in every case probed.

## Invariants
| Invariant | Enforced by |
|---|---|
| Wire body shape and bearer header; Bash posts nothing | `tests/config/activity-sink.test.js` (wire contract) |
| Redact before truncate; ≤ 2048 bytes; no split character | same, `UserPromptSubmit` and boundary cases |
| A silent sink cannot hold a turn: exit 0 in < 1.5 s; stdout always empty | same, "never holds the turn" |
| Empty url → no request; no token → no request; `AGENTBOX_EGRESS=0` → no request | same |
| No bearer token over `http:` to a public host; the token never appears in any log line | same, "transport guard" and "the token is never logged" |
| Root registration self-heals, never inlines the token, retracts when off | same, `<<'ASJS'` block cases; `tests/config/hook-registration.test.js` (registry row, order before reconcile) |
| Profile registration only when the gate is usable; token path only | `cargo test` in `services/agentbox-manifest` (`stacks::tests::activity_sink_*`) |
| The route is registered as egress | `node scripts/ci/render-egress-register.js --check` |

## Consequences
- An external consumer gets file-level presence without agentbox knowing it exists. A second consumer is a second sink URL behind another hook instance, not a change here.
- **The token is devuser-class (Q8).** The hook runs in the agent's own process, so ADR-2122's root-owned `/run/secrets/<role>/` cannot hold it. Moving the token under role isolation needs a devuser-readable delivery path or a relay through the identity port. This ADR does not claim either.
- Each selected event costs one `node` process: 50–65 ms wall-clock in this container for both the disabled no-op and a post to a refused port (5 runs, 2026-10-17). Only hook-tracked tools, prompts and turn ends pay it.
- Paths are not redacted. Prompt text and answer text leave, redacted. A sink URL off the LAN is possible: the url is the operator's declaration and is not checked.

## Alternatives
- **tab0-bridge `/feed`:** covers the tab-0 session only and carries text without file paths.
- **The trajectory recorder's `/v1/agent-events/emit` publisher:** gated behind the learning flags, Stop-time and Bash-centric (it grades commands, not file touches). PostToolUse does not fire for failing Bash.
- **`claude-flow-hook-adapter.cjs`:** spawns the claude-flow CLI per event and has no sink abstraction.
- **Reading the manifest in the hook (live-class):** a TOML parse on every tool call, plus a second copy of the gate logic outside the projector.

## Verification
At the worktree on 2026-10-17 (uncommitted on `feat/codescape-activity-sink`):
- `jest tests/config/activity-sink.test.js`: 38/38 pass. Mutation check: swapping redact and truncate in `safeText` turns the boundary case red (18/19).
- `jest tests/config/hook-registration.test.js`: 12/12 pass. `tests/sovereign/egress-boundary.test.js` passes with the management-api dependencies present.
- `cargo test` in `services/agentbox-manifest`: 146 unit tests plus 47 integration tests pass, including `stacks::tests::activity_sink_*` (2).
- `node scripts/agentbox-config-validate.js agentbox.toml`: valid. An unknown event is rejected (E016).
- `render-egress-register.js --check`: in sync.

Merged and re-verified at `653b8b6387470eaa3be6c20e6dbd2208e538a985` on 2026-10-20: 50 activity-sink/registration tests and 196 Rust projector tests pass; the manifest and all 95 catalogue gates validate; the egress register is in sync. The colliding branch ADR number was changed to ADR-2146. The gate remains off and acceptance remains proposed. The image itself is unverified until the host rebuild runs, so activation stays `inactive` (the gate defaults off).

Re-verified 2026-10-20 at `ca056f04622659d54d4d4546d033d80d7203aa9d`: isolated-profile provisioning now includes the default-on managed floor decline hooks on Stop, SubagentStop and UserPromptSubmit, using the shared workspace and 10-second fail-open commands. The new test checks default/on/off reconciliation; the byte-contract fixture is updated. All 197 projector tests pass. Activity-sink policy remains independently default-off. Activation evidence remains pending.


Re-verified 2026-10-29 at `00039efb1e4a70402df86ad19cf76894fe3b9a8f` for ADR-2155. Reviewed the typed-decision activation diff against this record: the changed manifest, bootstrap, catalogue or source-pin hunks do not alter its governing boundary. Existing status axes and runtime evidence limits are retained. No image or service activation is claimed.


Security follow-up re-verified 2026-10-29 at `7d8c3b2dfe165f4ab3f8a5e4f62b8294ea7b155d`: the changed hunks drop privilege before workspace credential writes, replace credentials atomically, reject typed-decision redirects and retain the timeout through response parsing. The stalled-body, planted-symlink and HTTP307 regressions pass. These strengthen the existing boundaries; status axes and activation limits are unchanged. The original Deepsec report remains BLOCK with a separate remediation receipt, not a claimed clean rescan.

## Close-out 2026-10-30

`proposed → accepted` under the close-out rubric (code landed on main), re-verified at `e786197ccb9f56c638d4b0181e77f33ab38b7db9`. `implementation_status: complete` and `activation_status: inactive` are unchanged: the gate is off in the running manifest.

- `NODE_PATH=…/node_modules jest --rootDir . --testMatch '**/tests/config/activity-sink.test.js'` → `Tests: 38 passed, 38 total`.
- `git diff --stat 67ab0c541..e786197cc -- <the six verified_paths>` → empty: nothing this record governs changed since its previous verification.
- `grep -A4 '^\[integrations.activity_sink\]' /opt/agentbox/agentbox.toml` → `enabled = false`, `url = ""`, so no route is registered and `inactive` is honest. `activation_status` moves when a consumer (Codescape) sets `url` and a token path.

Re-verified 2026-10-31 at `b65c3d4ed`. Governed paths changed: `config/entrypoint-unified.sh`: the `ONTOLOGY_PAGES_DIR` / `AGENTBOX_VAULT_LEGACY_PATHS` override tier is removed (ADR-2028 re-verification), `ONTO_PAGES` reads `VAULT_PAGES`, and the Phase 5d skip line says "[vault] liveness gate" (`7aa9365d4`). No section this record governs changed; the decision holds. Re-verified by `git diff e786197cc..b65c3d4ed -- <verified_paths>`; no re-implementation was needed. The image carries it at the next rebuild.

Re-verified 2026-10-31 at `97f298db5`: the only delta on this record's governed paths since the previous verification is the sprint-W7 additive work (ADR-2139 Decision 5 `state_budget_tokens`; ADR-2090 `bypass_projects`): new optional keys that default to today's behaviour, in config/egress-policy.json, config/entrypoint-unified.sh. None of it touches this record's decision. Re-verified by `git diff b65c3d4ed..97f298db5 -- <governed paths>`; status axes unchanged.

Re-verified 2026-10-31 at `2f15c531b02b8f8393d68d29ce3491712bdd862c` (W7 and W8 integration, `adr-sprint/w78`). Governed-path delta since `97f298db5`: `config/egress-policy.json`: the `skill-router` row's `notes` only, now saying the bypass stops the skill router and not factrail or jev-checkpoints (ADR-2090); `config/entrypoint-unified.sh`: one line, the `system-one-project --format json` call no longer discards stderr, so a refused slot's reason reaches the boot log (zero bytes on the shipped manifest, checked; the call is still `|| true`, so boot behaviour is unchanged). Read from the diff and checked against the merged tree's gates (cargo, jest, validator); nothing it changes is a key, table or code path this record decides, so the decision and status axes are unchanged. Re-run: `git diff 97f298db5..2f15c531b -- config/egress-policy.json config/entrypoint-unified.sh`.

## Re-verification — 2026-11-01 (ADR-2164 amendment)

Governed path `config/entrypoint-unified.sh` changed since `2f15c531b`: two hunks (`git diff 2f15c531b..e1893e236 -- config/entrypoint-unified.sh`), both inside the trajectory-recorder hook registration block (its comment, the removed `TRAJ_CONNINFO` input, the `pfx` prefix and the command join), which stops inlining the database conninfo and the learning gates into the registered command. Nothing else in the file changed in that range. This record's claims do not concern that block (matches for trajectory/TRAJ_/RUVECTOR_PG_CONNINFO in it: 2, none about the registration). Its line about the recorder's emit publisher being gated behind the learning flags still holds in effect: the hook is registered only when those flags are on; the gate is now the registration rather than an inline env prefix. Decision unchanged; `verified_commit` bumped.

## Re-verification — 2026-11-01 (`cc949bb79`)

Governed-path delta since `e1893e236` is the RuVector Postgres credential custody change (ADR-2164 amendment 2), nothing else:

- `config/entrypoint-unified.sh`: adds `_ab_pg_credential_prepare` and the credential-scrub block, replaces every `RUVECTOR_PG_CONNINFO` site (`.mcp.json`, Codex, ingest command line, runtime-env export, routing-label hook command) with the parts and the password-file path, and removes the claude-flow template copy.

Nothing this record decides is changed; its status axes are unchanged. Re-run: `git diff e1893e236..cc949bb79 -- config/entrypoint-unified.sh`.

Re-stamped again at `09067b095`: the one further change to `config/entrypoint-unified.sh` since `cc949bb79` extends the credential-scrub block so it also walks every `mcpServers` object in Claude Code's per-user state (`~/.claude/.claude.json`, `~/.claude.json`), where the resolved MCP config is cached. Nothing this record decides is changed. Re-run: `git diff cc949bb79..09067b095 -- config/entrypoint-unified.sh`.

## Re-verification — 2026-11-01 (`4f3bd5325`)

Governed-path delta since `09067b095`: `config/entrypoint-unified.sh`: the credential-scrub block (`PGSCRUB_MARKER`) now also rewrites Claude Code's backups and the `*.pre-*`/`*.bak*` snapshots of the projected config, writes atomically (sibling temp file, fsync, rename) keeping owner and mode, and scopes its text rules to RuVector's own values (ADR-2164 amendment 4). This record's decision does not concern these changes. Decision unchanged; `verified_commit` bumped. Re-run: `git diff 09067b095..4f3bd5325 -- config/entrypoint-unified.sh`.

Re-verified 2026-11-11 at `237178730` (ADR-2192, ADR-2193, ADR-2194 at `04638a618`; ADR-2195 at this commit). Governed-path delta since `e2b49adfc`: `config/egress-policy.json` re-anchors three `skill-route.cjs` line citations that the router edit moved; no route, host, class or policy field changes; `config/entrypoint-unified.sh` reads `[skills.routing].scope` and, only when it is `all`, adds `AGENTBOX_SKILL_ROUTE_SCOPE=all` to the routing hook command and to `runtime-env.sh` (which also gains one comment line). The changes add a routing scope setting, a launcher for PID 1, one Rust skill tool and a gated-off CAD feature. They add no published port, mount, volume, secret, identity, model route, vault path, registry entry or Nostr kind, and alter no existing gate, so what this record decides is not touched. Run on this commit in the container: the configuration jest suites (294 passed), `skill-lint`, `skill-count-check`, the manifest validator, the egress register check, the secret inventory, the crate licensing check, the role-isolation and runtime-contract shell tests, `python-runtime-path` and `cad-launcher`. The flake was NOT evaluated (no Nix in the container) and no image has been built from it. The decision and status axes are unchanged. Re-run: `git diff e2b49adfc..237178730 -- <verified_paths>`.

Re-verified 2026-11-11 at `924f4282a` (ADR-2196). Governed-path delta since `237178730`: `config/entrypoint-unified.sh` drops the `_probe_closure` of the deleted openai-codex MCP server, which would have failed the boot under `ENABLE_CODEX`. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (124), skill-count, routing-table, the manifest validator, router and configuration jest, the corpus test (its baked-versus-repo comparison fails in-container until the next rebuild), and the agentbox-manifest and podcast-ingest cargo tests. The Nix changes are not evaluated or built. The decision and status axes are unchanged.

## Scoped SystemScape mount review — 2026-11-18

Reviewed at `de01d60a408b9eb057a3b6257aabd9f764671c94`; governed deltas: config/entrypoint-unified.sh.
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

Governed delta: `config/entrypoint-unified.sh` changed in one block: the browser-gpu registration probe (~:2248) now accepts HTTP 200 or 503 from `http://browsercontainer:8931/health` instead of `curl -f` (ADR-2207 D5), a net +2 lines, so every line after ~:2248 sits two lines lower. Nothing else in the file moved. The activity-sink hook registration is untouched. The Decision is unchanged and no claim of this record is falsified by the ADR-2207 sidecar refresh. Commands run: `git diff ceab43d41..9263a3976 -- config/hooks/activity-sink.cjs config/entrypoint-unified.sh services/agentbox-manifest/src/stacks.rs services/agentbox-manifest/src/stacks_env.rs tests/config/activity-sink.test.js config/egress-policy.json`; `bash -n config/entrypoint-unified.sh` → clean. Re-run the diff to reproduce.

## Re-verification — 2026-11-20 at `f6a87328266381a2f2f1bf6ddf7050ebd72eda49`

Governed delta: `config/entrypoint-unified.sh` changed in one hunk, `:2336-2348` (W3-05, ADR-2210): the `[interaction_plane.proxy]` projection now sources `config/lib/nip98-config.sh` and calls `ab_nip98_project` when that file is readable, and otherwise falls back to the previous `agentbox-manifest nip98-config` call. The hunk is a net +6 lines, so every entrypoint line after about `:2348` sits six lower than at the previous stamp; line citations in earlier notes are as of their own commits. This record makes no claim about the proxy's supervisor environment or its config projection. `bash -n config/entrypoint-unified.sh` → clean. The Decision is unchanged and no claim of this record is falsified by the JOURNAL-LOCK (ADR-2211), W3-05 (ADR-2210) or Podkey-policy (ADR-2212) merges. Commands run: `git diff 9263a3976..f6a873282 -- config/hooks/activity-sink.cjs config/entrypoint-unified.sh services/agentbox-manifest/src/stacks.rs services/agentbox-manifest/src/stacks_env.rs tests/config/activity-sink.test.js config/egress-policy.json`. Re-run the diff to reproduce.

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

Governed delta since `fc95b3877`: `config/entrypoint-unified.sh`. In `config/entrypoint-unified.sh` the only hunk is in the `[interaction_plane.proxy]` projection (`:2343-2357`): the fallback branch, taken only when `config/lib/nip98-config.sh` is unreadable, now chowns a root-owned workspace `.agentbox` back to devuser first (`:2348-2350`), and a comment records that the fallback leaves the file `1000:1000 0600` so the door stays closed under role isolation (`:2353-2354`). Five lines added, so lines after `:2347` sit five lower than at `8db362bc5`. The activity-sink hook projection and its token handling are outside the hunk. Review trigger "moving the token under role isolation": not fired.

Judged from `git diff fc95b3877..06c2f7011 -- config/entrypoint-unified.sh`, read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Scoped VNC-credential re-verification — 2026-12-03

The diff to `1e192d592` (ADR-2040 follow-on, including the finite-input mint fix) touches this record's governed paths as follows. `config/entrypoint-unified.sh` gains one block after the jupyter-lab token, gated on `ENABLE_DESKTOP`, that mints the VNC credential 0600 under `~/.local/share/vnc`; no other boot phase, order or variable changes. `tests/config/vnc-credential.test.sh` (12 checks), `tests/security/check-listeners.test.mjs` (15) and the role-isolation supervisor and secrets-delivery contracts pass. Only this change was re-verified; existing decision, implementation and activation claims are retained, not promoted.
