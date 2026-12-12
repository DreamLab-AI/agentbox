---
id: ADR-2090
title: Skill-routing prompts may egress to the judge; per-project gates are deferred, not waived
date: 2026-09-16
decision_status: accepted
implementation_status: complete
activation_status: inactive
supersedes: []
superseded_by: []
verified_commit: 9516b9cb30ead73da53f83f4848dd89c1e0d04e3
verified_paths: [agentbox.toml, schema/agentbox.toml.schema.json, scripts/agentbox-config-validate.js, config/entrypoint-unified.sh, config/hooks/skill-route.cjs, config/hooks/lib/skill-route.cjs, skills/skill-router/scripts/route.mjs, config/egress-policy.json, tests/config/skill-route.test.js]
owner: jjohare
review_trigger: the first project whose content must not reach the judge, or any proposal to widen this beyond skill routing
repo: agentbox
evidence_class: source+test
acceptance_boundary: jest skill-route 70 passed, semantic-rules and routing-labels green, egress register in sync, manifest validates. The bypass gates the skill router only, not factrail compaction or jev-checkpoints; the shipped list is empty so no project is gated until the operator lists one and boots. Tests ran at 97f298db5 (adr-sprint/w7, code f8b02b93d); verified_commit 2f15c531b is a diff-only re-stamp after the w78 integration
---

# ADR-2090 — Skill-routing prompts may egress to the judge; per-project gates are deferred, not waived

## Scoped manifest re-verification — 2026-12-03

Compared with `263a41bce`, the parsed manifest changes only
`memory_learning.aggregate_sweep` and `pattern_distillation` from true to false
for the owner-approved ADR-2228 maintenance pause. All other manifest values
are identical; this record's mechanism and existing acceptance/activation claims
are unchanged. Schema validation and the temporary maintenance/endpoint/backfill
guards pass. This is source-scope evidence, not a new runtime acceptance event.

## Scoped faucet-asset verification — 2026-12-01

Reviewed the governed delta through `fc10fcfe6c55087a48724524490a86d9bd097714`: `agentbox.toml`, `schema/agentbox.toml.schema.json`. `[sidechain.<name>]` gains `faucet_asset` and `faucet_units`, projected as `SIDESTR_FAUCET_ASSET` / `SIDESTR_FAUCET_UNITS` into that chain's faucet program (the schema declares both on `[sidechain.dreamlab-txbt4]`), and `sidestr:dreamlab-txbt4` now grants BLAKES7 beside its sats. Nothing this record governs (Skill-routing prompts may egress to the judge; per-project gates are deferred, not waived) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped forum-v2 relay verification — 2026-12-01

Reviewed the governed delta through `9588fda5997abaf3224c73428852fa9c5860b363`: `agentbox.toml`. The change repoints every forum consumer from the retired v1 workers to the v2 workers (`forum_relay_url`, `forum_auth_api`, the governance and poker relay values, code defaults, identity-port relay allow-lists), adds the `check-no-v1-forum-endpoints` invariant and corrects the JunkieJarvis start-up log's brain label. Nothing this record governs (Skill-routing prompts may egress to the judge; per-project gates are deferred, not waived) changes meaning; the decision holds. Activation is not claimed by this source check.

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

## Scoped source and deployment checks — 2026-11-29

Reviewed the governed-path delta through `7b610b630f256ae673c3d950d04690781fdcdd2a`: `agentbox.toml`, `schema/agentbox.toml.schema.json`.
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

Reviewed at `9ce9c2c2cd3be8e339139c7786657b5c3d158bc5`. The manifest/schema/boot diffs concern memory accounting, spatial packaging, Gemini provisioning and AoE retirement. No skills.routing value, bypass-project rule, egress classification or router transport changes. The combined skill-route/activity-sink Jest suites pass 126 tests. This does not widen the prompt-egress exception or make a new live judge call.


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

## Context

ADR-2089 established measured skill discovery using a third-party judgement API (TypeSafe
System One / Jev) offline, against this repo's own public skill descriptions. Routing *live*
was blocked on one thing: the state of a routing call is the user's own turn text, and it
cannot be redacted and still routed on. Measured economics (2026-09-16): a full-fleet route
costs **$0.000662** (15.8k input tokens at $0.042/MTok, output free) against **$0.001446 per
turn** for the 20 always-loaded descriptions in Opus cache reads, and **$0.0823** for one
`/route`. Cost argues for the router; only egress argued against it.

## Decision

**Operator decision: for skill routing, the routing prompt may leave the network.** The
selection of which skill handles a request is not treated as sensitive content, and a live
router may send the user's turn text to the judge.

**Scope is exactly skill routing.** This decision does not widen the boundary for any other
use case. The must-not-leave classes in
`skills/system-one/references/data-boundary.md` — the owner's personal mail, the private
context portfolio, private knowledge-graph instance data, credentials and key material,
client content under confidentiality — remain closed for every purpose other than choosing a
skill, and closed to every consumer other than the router.

**Per-project gates are deferred, not waived.** Tightening is expected to arrive
project-by-project as projects with content that must not reach the judge appear. Until then
there is no per-project gate, and this ADR is the record that its absence is a known, accepted
state rather than an oversight.

## Consequences

- A live skill router is unblocked. It is cheaper than the status quo, covers all 127 skills
  rather than a curated 20, and returns ~2,900 tokens per turn to the context window.
- **A routing call carries whatever the user typed**, including, on some turns, content from a
  must-not-leave class. That is the accepted cost of this decision, not an edge case: the turns
  where routing matters most are the ones most likely to carry real content.
- The first project that cannot accept this needs a gate before it runs, and the router needs a
  bypass path for it. Neither exists yet. That is the debt this ADR records.
- Nothing about the offline measurement rig changes; it never sent a user turn and still does
  not.
- Two engineering consequences carry over from ADR-2089 and are unaffected by this decision:
  a sole-dispatch router must fail **open** to existing description matching on 429/529 (the
  fallback is the normal path when the service is slow, not an error branch), and **confidence
  is not a safety net** — a wrong pick was measured at 0.94, so no low-confidence-escalates
  rule may be relied on without local threshold measurement.

## Verification

Not implemented. `implementation_status: none` is the honest state: this ADR records a
decision that unblocks work, not work that has been done. No live router exists; skill
selection is still the always-loaded manifest plus `/route`. When a router is built, it gets
its own record and this one gains a `superseded_by` or an amendment.

## Amendment — 2026-09-16

The router was built the same day: **ADR-2091** (`[skills.routing]`, `config/hooks/skill-route.cjs`,
`/route` over the shared library). This record is unchanged in force — it is the egress
decision ADR-2091 relies on — and its `implementation_status` stays `none` because it never
described work of its own. The two carried-over consequences are now tested rather than
stated: fail-open on 429/529/timeout and the no-retry rule are contract cases in
`tests/config/skill-route.test.js`. The per-project bypass remains the open debt.

## Cross-reference — 2026-10-03 (prompt egress register, N-7)

This record is the `skill-router` row's accepted-egress record in the
[prompt egress register](../SECURITY-profiles.md#prompt-egress-register--2026-10-03)
(`config/egress-policy.json` `.register`), which catalogues every route by which a prompt,
code, a secret-adjacent string or a key leaves the box, beside the routes this record does
**not** widen to. Re-verified at `0919dc39a`: the router still sends the user's turn, clamped
head+tail (`config/hooks/lib/skill-route.cjs:408-414`), to `api.typesafe.ai`
(`config/hooks/lib/skill-route.cjs:33`); `[skills.routing].router` (`agentbox.toml:962`) is
still the switch; and no per-project gate or bypass exists yet, so the debt in Consequences
stands. Decision and status axes unchanged.

## Close-out 2026-10-31 (per-project bypass built)

The debt this record carried is paid at `f8b02b93d` (multi-line-array fix `97f298db5`); the decision itself is unchanged (skill routing may egress by default). `implementation_status` moves `none` → `complete`. `activation_status` stays `inactive`: the manifest list ships empty, so no project is gated until the operator lists one, and applying it needs a boot (BOOT-class, no rebuild).

- **Key**: `[skills.routing].bypass_projects`, an array of absolute project roots, default `[]` (schema, `agentbox.toml`, validator **E083**: absolute, no whitespace, quote, comma, colon, `#`, `[` or `]`; brackets are refused because the shell and JS array readers end a multi-line array at the first `]`, so `/srv/p[1]` would have projected as `/srv/p1` and dropped every later entry, a gate that fails open; schema pattern and tests/config/skill-route.test.js cover it).
- **Gate**: `config/hooks/lib/skill-route.cjs` `route()`, immediately before the single `fetch` site. The hook and `/route` share the library, and the Choice plus every verify/intent/facet extra ride that one request, so one gate covers all of them. A bypassed turn returns `skipped: project-bypass`, is logged without prompt text, and never builds a request.
- **Identity**: the hook passes `hook.cwd`; `route.mjs` passes `process.cwd()`. Match is realpath on both sides plus a path-boundary test (`/x/proj` covers `/x/proj/sub` and a symlink to it, never `/x/proj2`).
- **Fails closed**: with a non-empty list and an unknown or non-absolute cwd, nothing is sent. The list is a privacy control, so uncertainty must not egress.
- **Scope of the claim**: the bypass stops the *skill router* (the hook and `/route`) only. `jev_compaction` (factrail, ADR-2121) and `jev_checkpoints` (ADR-2135) are both enabled in the shipped manifest and call the same System One judge; a listed project's turns still reach it by those routes. The key's description, `agentbox.toml`, the schema, `system-manifest.js` and the register's `skill-router` row now say "skill-routing turns", not "turns". Bypassed projects that must not reach the judge at all need those two consumers gated separately.
- **Cascade choice**: a local BM25 cascade answer involves no egress and still applies to a bypassed project; only an escalation to the judge is stopped.
- **Projection**: the entrypoint (`_ab_toml_array`, single- or multi-line, comments tolerated) turns the array into a PATH-style value and inlines `AGENTBOX_SKILL_ROUTE_BYPASS_PROJECTS` into the registered hook command and `runtime-env.sh` **only when the list is non-empty**, so the default hook command and env are byte-identical to before. `config()` also reads the manifest as the `/route` fallback in an unbooted shell.
- **Register**: `config/egress-policy.json` `.register` (`skill-router` row) and `docs/SECURITY-profiles.md` no longer say no bypass exists; the Cross-reference above is superseded on that point.
- **Silent-open guard**: a key that is set but projects no path (a malformed array, say) prints a boot WARNING instead of leaving the gate quietly off; the `/route` fallback parser joins multi-line arrays too.
- **Known limits**: `route.mjs` prefers the baked `/opt/agentbox/config/hooks/lib` copy of the library, so the CLI honours the key only after a rebuild; the hook, run from the registered path, is covered by the same bake. The gate bounds the judge call only: the optional label-log embedding (ADR-2110, LAN, off in default use) is a separate route and is not gated by this key.

Evidence (worktree branch `adr-sprint/w7`):

```
jest tests/config/skill-route.test.js       → 70 passed, 0 failed (14 new: bypassed cwd/subdir/symlink → 0 judge requests;
                                              sibling prefix still routes; list is PATH-delimited; no cwd → nothing sent;
                                              default/empty list unchanged; verify+intent request bypassed; cascade escalation
                                              stopped; route() direct; boundary helper; manifest fallback incl. multi-line array; _ab_toml_array single/multi-line/empty/absent; E083; entrypoint source)
jest tests/config/semantic-rules.test.js tests/config/routing-labels.test.js tests/config/exp-b8-label-log.test.js → green
node scripts/ci/render-egress-register.js --check → 46 routes in sync
node scripts/agentbox-config-validate.js agentbox.toml → valid
```

**Owner question (open):** should `bypass_projects` also gate factrail compaction and the jev-checkpoints plugin, or is a project that must not reach the judge to be handled by disabling `jev_compaction` and `jev_checkpoints` for it? Until the owner answers, listing a project protects it from skill routing alone.

Re-verified 2026-10-31 at `2f15c531b02b8f8393d68d29ce3491712bdd862c` (W7 and W8 integration, `adr-sprint/w78`). Governed-path delta since `97f298db5`: `agentbox.toml`: the four `[model_routing.routes]` diagram routes with their comment block (ADR-2130), and a wording fix on the `bypass_projects` comment (brackets forbidden, scoped to skill routing; ADR-2090); `config/egress-policy.json`: the `skill-router` row's `notes` only, now saying the bypass stops the skill router and not factrail or jev-checkpoints (ADR-2090); `config/entrypoint-unified.sh`: one line, the `system-one-project --format json` call no longer discards stderr, so a refused slot's reason reaches the boot log (zero bytes on the shipped manifest, checked; the call is still `|| true`, so boot behaviour is unchanged); `schema/agentbox.toml.schema.json`: the `model_routing.routes` host pattern widened to `claude|codex|loom|zai` with four route keys (ADR-2130), and the `bypass_projects` item pattern forbidding `[` and `]` with its description scoped to skill routing (ADR-2090); `scripts/agentbox-config-validate.js`: the E010 profiles root follows `$WORKSPACE` (ADR-2066), E083 forbids brackets and E082 rejects a TOML float (ADR-2090, ADR-2139); `tests/config/skill-route.test.js`: a bracket E083 test (ADR-2090). Read from the diff and checked against the merged tree's gates (cargo, jest, validator); the changes to this record's own surface are the ones its close-out above already records (and the status axes there stand), and nothing else it changes touches what it decides. Re-run: `git diff 97f298db5..2f15c531b -- agentbox.toml config/egress-policy.json config/entrypoint-unified.sh schema/agentbox.toml.schema.json scripts/agentbox-config-validate.js tests/config/skill-route.test.js`.

## Re-verification — 2026-11-01 (ADR-2164 amendment)

Governed path `config/entrypoint-unified.sh` changed since `2f15c531b`: two hunks (`git diff 2f15c531b..e1893e236 -- config/entrypoint-unified.sh`), both inside the trajectory-recorder hook registration block (its comment, the removed `TRAJ_CONNINFO` input, the `pfx` prefix and the command join), which stops inlining the database conninfo and the learning gates into the registered command. Nothing else in the file changed in that range. This record's claims do not concern that block (matches for trajectory/TRAJ_/RUVECTOR_PG_CONNINFO in it: 0, none about the registration). Decision unchanged; `verified_commit` bumped.

## Re-verification — 2026-11-01 (`cc949bb79`)

Governed-path delta since `e1893e236` is the RuVector Postgres credential custody change (ADR-2164 amendment 2), nothing else:

- `agentbox.toml`: the two `conninfo` URLs drop the `@@RUVECTOR_PG_PASSWORD@@` placeholder password, with their comments.
- `config/entrypoint-unified.sh`: adds `_ab_pg_credential_prepare` and the credential-scrub block, replaces every `RUVECTOR_PG_CONNINFO` site (`.mcp.json`, Codex, ingest command line, runtime-env export, routing-label hook command) with the parts and the password-file path, and removes the claude-flow template copy.

Nothing this record decides is changed; its status axes are unchanged. Re-run: `git diff e1893e236..cc949bb79 -- agentbox.toml config/entrypoint-unified.sh`.

Re-stamped again at `09067b095`: the one further change to `config/entrypoint-unified.sh` since `cc949bb79` extends the credential-scrub block so it also walks every `mcpServers` object in Claude Code's per-user state (`~/.claude/.claude.json`, `~/.claude.json`), where the resolved MCP config is cached. Nothing this record decides is changed. Re-run: `git diff cc949bb79..09067b095 -- config/entrypoint-unified.sh`.

## Re-verification — 2026-11-01 (`4f3bd5325`)

Governed-path delta since `09067b095`: `config/entrypoint-unified.sh`: the credential-scrub block (`PGSCRUB_MARKER`) now also rewrites Claude Code's backups and the `*.pre-*`/`*.bak*` snapshots of the projected config, writes atomically (sibling temp file, fsync, rename) keeping owner and mode, and scopes its text rules to RuVector's own values (ADR-2164 amendment 4). This record's decision does not concern these changes. Decision unchanged; `verified_commit` bumped. Re-run: `git diff 09067b095..4f3bd5325 -- config/entrypoint-unified.sh`.

Re-verified 2026-11-05 at `3beca506c` for ADR-2177: the only change to this record's governed paths since its last stamp is ADR-2177's additive SuperSplat hunk (a gated package set and supervisor block, one toml/schema key, a skill registration); this record's decision is unaffected.

Re-verified 2026-11-10 at `062487bec` (PR #43, `dream-review-ledger`; ADR-2190). Governed-path delta since `e2b49adfc`: `schema/agentbox.toml.schema.json` gains three optional string properties in the `dream_machine` object (`git_author_name`, `git_author_email`, `artefact_dir`, `:2981-2992`); no other property, type or closure in the schema changes. No routing or egress key is touched. The decision and status axes are unchanged. Re-run: `git diff e2b49adfc..062487bec -- schema/agentbox.toml.schema.json`.

Re-verified 2026-11-10 at `69d4a8488` (PR #43 review fixes; ADR-2190). Governed-path delta since `062487bec`: `schema/agentbox.toml.schema.json` rewrites only the `description` strings of the three `dream_machine` keys added at `062487bec` (`git_author_name`, `git_author_email`, `artefact_dir`, `:2981-2992`): the identity becomes a fallback and the artefact directory notes the legacy-path guard; no property, type, default or closure changes. The skill-routing keys and the egress site are untouched. The decision and status axes are unchanged. Re-run: `git diff 062487bec..69d4a8488 -- schema/agentbox.toml.schema.json`.

Re-verified 2026-11-10 at `571c0ad43` (PR #45, ADR-2191, the Bend toolchain). Governed-path delta since `69d4a8488`: `agentbox.toml` gains `[toolchains].bend = true`; `schema/agentbox.toml.schema.json` gains the boolean `toolchains.bend`. Every hunk is an addition. The change adds a gated language toolchain and no listener, published port, mount, volume, supervisor program, secret, identity, model route, vault path, registry entry or Nostr kind, and it alters no existing gate, so what this record decides is not touched. CI on that commit passed the flake evaluation on both architectures, config validation with the TUI round trip, the contract and adapter suites and the custody rehearsal. Re-run: `git diff 69d4a8488..571c0ad43 -- <verified_paths>`.

Re-verified 2026-11-11 at `237178730` (ADR-2192, ADR-2193, ADR-2194 at `04638a618`; ADR-2195 at this commit). Governed-path delta since `571c0ad43`: `agentbox.toml` gains `[skills.routing] scope = "all"` (ADR-2192) and `cad = false`, `cad_print = false` under `[skills.spatial_and_3d]` (ADR-2195); `config/egress-policy.json` re-anchors three `skill-route.cjs` line citations that the router edit moved; no route, host, class or policy field changes; `config/entrypoint-unified.sh` reads `[skills.routing].scope` and, only when it is `all`, adds `AGENTBOX_SKILL_ROUTE_SCOPE=all` to the routing hook command and to `runtime-env.sh` (which also gains one comment line); `config/hooks/lib/skill-route.cjs` gains the `scope` setting, `dedupeExtras` (one skill offered once) and a `deduped` log field; `config/hooks/skill-route.cjs` changes its header comment only; `schema/agentbox.toml.schema.json` gains the `scope` enum under `skills.routing` and the `cad` and `cad_print` booleans under `skills.spatial_and_3d`; `scripts/agentbox-config-validate.js` gains one block, E084, rejecting a `[skills.routing].scope` outside `registered` and `all`; `tests/config/skill-route.test.js` gains nine tests (scope, dedupe, E084, boot projection). **Review trigger considered** (widening beyond skill routing). What leaves about a turn is unchanged: the same prompt text, to the same judge, under the same `bypass_projects` gate. Scope `all` widens the candidate map sent with it from the registered skills' descriptions to every routable baked skill's, which is text from this public repository. No new consumer, host or data class. Run on this commit in the container: the configuration jest suites (294 passed), `skill-lint`, `skill-count-check`, the manifest validator, the egress register check, the secret inventory, the crate licensing check, the role-isolation and runtime-contract shell tests, `python-runtime-path` and `cad-launcher`. The flake was NOT evaluated (no Nix in the container) and no image has been built from it. The decision and status axes are unchanged. Re-run: `git diff 571c0ad43..237178730 -- <verified_paths>`.

Re-verified 2026-11-11 at `1e7d1d2b2`. Governed-path delta since `237178730`: `agentbox.toml` only, where `[skills.spatial_and_3d]` `cad` and `cad_print` go from `false` to `true` (ADR-2195, operator's decision) and their comment is reworded. No other key changes. The gated additions this turns on are the ones the previous note describes as gated off: the CAD launcher, wheelhouse and Xvfb in `spatialPackages`, `[program:cad-engine]`, the `/usr/share/fonts` links and, for `cad_print`, OrcaSlicer. None has been evaluated or built. The manifest validator and `tests/config/cad-launcher.test.sh` (35) pass on this commit.

Re-verified 2026-11-11 at `a1d16473e` (skill-estate audit). Governed-path delta since `1e7d1d2b2`: `agentbox.toml` sets `[system_one.consumers].skill_intent = false` (it doubled each routed turn's input for a blind pick that was never adopted; identical picks on the 86 labelled cases at half the cost) and rewords one comment under `[skills.routing]` (the hook is registered with an 8 s timeout); no other key changes; `config/hooks/lib/skill-route.cjs` keeps the request timer armed until the reply body is parsed, reads `description`/`status`/`deprecated` only from the frontmatter block, no longer resurrects a synced skill excluded by status through its manifest description, lets a baked skill win over a plugin or synced extra of the same bare name, excludes the three synced skills that need the Claude desktop app (`DESKTOP_ONLY_SYNCED`), and counts a registration symlink as registered only when it resolves to the baked skill; `tests/config/skill-route.test.js` gains 24 tests covering those fixes (104 pass). What leaves about a turn is unchanged: the same prompt to the same judge under the same bypass gate. The candidate map shrinks (desktop-only and duplicate extras dropped; 135 candidates). Run on this commit: skill lint and its self-test, skill-count, routing-table, the manifest validator, the router jest suites (104) and configuration jest (301), corpus and parity tests (the corpus's baked-versus-repo comparison fails in this container until the next rebuild carries the new descriptions; CI has no baked tree and skips it). The decision and status axes are unchanged.

Re-verified 2026-11-11 at `924f4282a` (ADR-2196). Governed-path delta since `a1d16473e`: `agentbox.toml` rewords the `[skills.routing].label_log` comment to record that EXP-B8 is over (the key was already `false`); no key changes; `config/entrypoint-unified.sh` drops the `_probe_closure` of the deleted openai-codex MCP server, which would have failed the boot under `ENABLE_CODEX`; `config/hooks/lib/skill-route.cjs` offers a skill naming a `gate:` only while that key is literally true in the `agentbox.toml` beside the skills tree (`gateOpen`, `loadCandidates`); `tests/config/skill-route.test.js` gains the gate test. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (124), skill-count, routing-table, the manifest validator, router and configuration jest, the corpus test (its baked-versus-repo comparison fails in-container until the next rebuild), and the agentbox-manifest and podcast-ingest cargo tests. The Nix changes are not evaluated or built. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `0ed05167b` (ADR-2196, removal of the dead `skills.browser.playwright` switch). Governed-path delta since `924f4282a`: `agentbox.toml` removes `[skills.browser].playwright` and its comment (the key was `false` and drove no skill); `schema/agentbox.toml.schema.json` removes the `skills.browser.playwright` property and the `security.exceptions.playwright` block; `scripts/agentbox-config-validate.js` removes `playwright` from its exception feature map and known gates. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator, manifest catalogue, configuration jest (301), agentbox-manifest cargo tests (235), skill lint (124). The flake edits are two whole-line deletions, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `f475e0b8e` (ADR-2196, removal of the dead `skills.browser.qe_browser` switch). Governed-path delta since `0ed05167b`: `agentbox.toml` removes `[skills.browser].qe_browser`; `schema/agentbox.toml.schema.json` removes the `skills.browser.qe_browser` property. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator (live and default manifests), manifest catalogue, configuration jest (301), the TUI non-interactive validation (5), agentbox-manifest cargo tests (235). The flake edit is one whole-line deletion, not evaluated. The decision and status axes are unchanged.

## Scoped source check — 2026-11-16

The only change to this record's governed paths since its previous `verified_commit` is `25f751250` (the diagram-review audit leg: `[diagram_review]` keys `gemini_*` renamed `audit_*` with aliases, `producer_family` added, system-manifest and setup-seed text, a supervisor comment; ADR-2131 amendment of the same date). Checked mechanically: nothing else touched these paths in between. The change does not concern this record's decision, and its claims were not otherwise re-read. Decision and status axes are unchanged.

**Amendment (2026-11-17).** The shipped default no longer egresses. The cross-reference of 2026-10-03 says the router sends the user's turn to `api.typesafe.ai`, and the Decision says routing may egress by default. On main at `8c895455a` the shipped `[system_one].backend` is `laya` (`agentbox.toml:915`, ADR-2139 amendment of the same date), and the skill router is one of the consumers that follows `backend` (comment at `agentbox.toml:918-924`). With the System One proxy on, as shipped, the router's escalation is therefore a keyless LAN call and the user's turn does not leave the LAN. `DEFAULT_API = 'https://api.typesafe.ai/v1/systemone'` (`config/hooks/lib/skill-route.cjs:36`) still applies when the proxy is off, and egress to TypeSafe returns when the operator selects a cloud backend. The decision (routing prompts may egress to the judge, per-project bypass deferred then built) is unchanged and still permits it; only the default state of the system changed. The register row for `skill-router` in `config/egress-policy.json` describes the route's maximum and was not edited. The router's accuracy cost under laya is recorded in the ADR-2139 amendment. Source reading only; no router call was made.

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

Governed delta: `config/entrypoint-unified.sh` changed in one block: the browser-gpu registration probe (~:2248) now accepts HTTP 200 or 503 from `http://browsercontainer:8931/health` instead of `curl -f` (ADR-2207 D5), a net +2 lines, so every line after ~:2248 sits two lines lower. Nothing else in the file moved. The skill-routing egress block is untouched. The Decision is unchanged and no claim of this record is falsified by the ADR-2207 sidecar refresh. Commands run: `git diff ceab43d41..9263a3976 -- agentbox.toml schema/agentbox.toml.schema.json scripts/agentbox-config-validate.js config/entrypoint-unified.sh config/hooks/skill-route.cjs config/hooks/lib/skill-route.cjs skills/skill-router/scripts/route.mjs config/egress-policy.json tests/config/skill-route.test.js`; `bash -n config/entrypoint-unified.sh` → clean. Re-run the diff to reproduce.

## Re-verification — 2026-11-20 at `f6a87328266381a2f2f1bf6ddf7050ebd72eda49`

Governed delta: `config/entrypoint-unified.sh` changed in one hunk, `:2336-2348` (W3-05, ADR-2210): the `[interaction_plane.proxy]` projection now sources `config/lib/nip98-config.sh` and calls `ab_nip98_project` when that file is readable, and otherwise falls back to the previous `agentbox-manifest nip98-config` call. The hunk is a net +6 lines, so every entrypoint line after about `:2348` sits six lower than at the previous stamp; line citations in earlier notes are as of their own commits. This record makes no claim about the proxy's supervisor environment or its config projection. `bash -n config/entrypoint-unified.sh` → clean. The Decision is unchanged and no claim of this record is falsified by the JOURNAL-LOCK (ADR-2211), W3-05 (ADR-2210) or Podkey-policy (ADR-2212) merges. Commands run: `git diff 2ebc3859c..f6a873282 -- agentbox.toml schema/agentbox.toml.schema.json scripts/agentbox-config-validate.js config/entrypoint-unified.sh config/hooks/skill-route.cjs config/hooks/lib/skill-route.cjs skills/skill-router/scripts/route.mjs config/egress-policy.json tests/config/skill-route.test.js`. Re-run the diff to reproduce.

## Re-verification — 2026-11-20 at `0913d5458837d8c4d1fa4b5b3e52b70e7975cb5a` (closeout branch)

Governed delta: `config/entrypoint-unified.sh` changed only in a comment block at `:2333-2339` above the nip98 projection (net +2 lines, so lines after `:2338` move by +2). No executable line changed. Citations in this record to lines after these points are as of their own commit and are not renumbered. Commands run on this commit: `git diff 6a73c5a73..0913d5458 -- <the paths above>` read in full; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified.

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

Governed delta since `469e55367`: `config/entrypoint-unified.sh`, `schema/agentbox.toml.schema.json`. In `config/entrypoint-unified.sh` the only hunk is in the `[interaction_plane.proxy]` projection (`:2343-2357`): the fallback branch, taken only when `config/lib/nip98-config.sh` is unreadable, now chowns a root-owned workspace `.agentbox` back to devuser first (`:2348-2350`), and a comment records that the fallback leaves the file `1000:1000 0600` so the door stays closed under role isolation (`:2353-2354`). Five lines added, so lines after `:2347` sit five lower than at `8db362bc5`. `schema/agentbox.toml.schema.json` gains the optional `adapters.connect_timeout_ms` property (ADR-2035: one integer, or a table of per-slot integers, each at least 1) at `:101-145`. It is additive, 45 lines, so lines after `:99` sit 45 lower than at `8db362bc5`; no existing property is changed or tightened. Skill-routing egress is unaffected; the schema hunk is in `adapters`, not `skills.routing` or `egress`.

Judged from `git diff 469e55367..06c2f7011 -- config/entrypoint-unified.sh schema/agentbox.toml.schema.json`, read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Re-verification — 2026-11-23 (2) at `538c223973ee1aa1fb18a7521b5ea91d3e9535ac`

Governed delta since `06c2f7011`: `agentbox.toml`, `schema/agentbox.toml.schema.json`. The delta is the poker house seat's optional operator alert (`e59b51980`), plus the seat binary pin (`538c22397`, `lib/poker-citizen.nix`, not a path this record governs). `agentbox.toml` gains one commented-out `# alert_pubkey = ""` line under `[poker_citizen]` (`:2098`); no key or value changes, and lines after `:2095` sit one lower (`role_isolation = false` is now `:2616`, was `:2615`); `schema/agentbox.toml.schema.json` declares an optional `alert_pubkey` string (pattern `^([0-9a-fA-F]{64}|npub1[0-9a-z]+)?$`) on `[poker_citizen]` (`:4281`) and on `[poker_citizen.<name>]` (`:4311`); the per-seat object keeps `additionalProperties: false`; lines after `:4277` sit five lower and after `:4302` ten lower. Every hunk is additive: one optional key under `[poker_citizen]` and `[poker_citizen.<name>]` and one environment projection; the seat opens no listener and adds no program, port, mount, volume or manifest gate. Nothing this record decides (Skill-routing prompts may egress to the judge; per-project gates are deferred, not waived) reads `alert_pubkey` or `POKER_CITIZEN_ALERT_PUBKEY`. Review trigger: not fired.

Judged from `git diff 06c2f7011..538c22397 -- agentbox.toml schema/agentbox.toml.schema.json`, the hunks read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Re-verification — 2026-11-25 at `baad4cdc100777f84f09edce22698fb9573858b9`

Governed delta since `538c22397`: `agentbox.toml` only, one line. `d6b019afb` sets `[features.jev_compaction].cache_warm` from `"compact"` to `"off"` (`agentbox.toml:809`): an idle session near prompt-cache expiry is no longer compacted; threshold compaction (`compact_at_percent`, `compact_at_tokens`) and `enabled = true` (`:802`) are unchanged. The hunk is line-count neutral, so no `agentbox.toml:NNNN` citation moves.

This record lets skill-routing prompts egress to the judge, with per-project gates deferred. It states that `bypass_projects` stops only the skill router, while `jev_compaction` and `jev_checkpoints` stay enabled; `jev_compaction` is still `enabled = true` (`:802`). Turning `cache_warm` off removes one idle-time trigger for a factrail compaction call, but it widens nothing and does not change the bypass's scope, so the open owner question about the bypass stands as written. Claim still true.

Checked with `git diff 538c22397..baad4cdc1 -- <verified_paths>` (the one hunk above), a search of this record for `cache_warm`, cache-warm, prompt-cache and idle-compaction claims (none), `scripts/agentbox-config-validate.sh agentbox.toml` (valid, 6 advisory warnings) and `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Re-verification — 2026-11-27 at `b8240a223a8d61a1aecd3df139f0636e3a9f42aa`

Governed delta since `baad4cdc1`: `agentbox.toml` only, one line. `b8240a223` sets `[features.jev_compaction].fallback` from `"rules"` to `"summary"` and extends that line's comment (`agentbox.toml:824`): a compaction that cannot get under the trigger now hands over to Claude Code's built-in summary instead of being installed. The same commit repins factrail to 0.1.3 in `lib/factrail.nix`, which is not a governed path of this record. The hunk is line-count neutral, so no `agentbox.toml:NNNN` citation moves.

This record decides: Skill-routing prompts may egress to the judge; per-project gates are deferred, not waived. `fallback` under `[features.jev_compaction]` is read only by the factrail projection in `config/entrypoint-unified.sh`; nothing this record decides reads it, and this record makes no claim about the compaction fallback. Claim still true.

Checked with `git diff baad4cdc1..b8240a223 -- <verified_paths>` (the one hunk above), a search of this record for claims about the compaction `fallback` (none), `scripts/agentbox-config-validate.sh agentbox.toml` (valid, 6 advisory warnings) and `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Scoped VNC-credential re-verification — 2026-12-03

The diff to `1e192d592` (ADR-2040 follow-on, including the finite-input mint fix) touches this record's governed paths as follows. `config/entrypoint-unified.sh` gains one block after the jupyter-lab token, gated on `ENABLE_DESKTOP`, that mints the VNC credential 0600 under `~/.local/share/vnc`; no other boot phase, order or variable changes. `tests/config/vnc-credential.test.sh` (12 checks), `tests/security/check-listeners.test.mjs` (15) and the role-isolation supervisor and secrets-delivery contracts pass. Only this change was re-verified; existing decision, implementation and activation claims are retained, not promoted.

## Scoped derived-writer resume verification — 2026-12-03

Reviewed the governed delta through `19d3a02451c316b3e96424c251f615ed752740f4`: `agentbox.toml`. `[memory_learning].aggregate_sweep` and `pattern_distillation` return from `false` to `true` now that the ADR-2228 vocabulary rewrite is applied, and the comment above them is replaced; no other key changes. Nothing this record governs (Skill-routing prompts may egress to the judge; per-project gates are deferred, not waived) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped JunkieJarvis-investigation verification — 2026-12-04

Reviewed the governed delta through `7903ea59bcda09fa6bf8387434bc87baabd5913d`: `agentbox.toml` adds one flat key, `[sovereign_mesh].junkiejarvis_investigate = true`, with its comment, directly after `junkiejarvis_clarify_before_acting`; no other key changes; `schema/agentbox.toml.schema.json` adds the boolean property `sovereign_mesh.junkiejarvis_investigate`; no other property changes. The key gates the JunkieJarvis problem investigator (ADR-2088 amendment) and fails closed. Nothing this record governs (Skill-routing prompts may egress to the judge; per-project gates are deferred, not waived) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped qwen4 model-id verification — 2026-12-04

Reviewed the governed delta through `9516b9cb30ead73da53f83f4848dd89c1e0d04e3`: `agentbox.toml` changes three model ids from Qwen3.8 names to `qwen4-35b-a3b` (`[skills.ontology.condense].model`, the Loom rung of the `diagram-polish` route, `[poker_coach].model`); no key is added or removed. The Loom now serves Qwen4-35B-A3B and its façade answers any model name, so these are naming changes behind the model-swap door. Nothing this record governs (Skill-routing prompts may egress to the judge; per-project gates are deferred, not waived) changes meaning; the decision holds. Activation is not claimed by this source check.

## Amendment — 2026-12-12: an opt-in confidence floor, `[skills.routing].min_confidence`

Decision. `[skills.routing].min_confidence` (a number in [0, 1], default `0`, validator E085) turns a judge pick whose reported confidence is below it into a `none` pick: nothing is injected, the outcome stays `routed`, and the log line gains `floor: {min, pick, confidence}` so live data can re-fit the value. At `0` nothing changes: no new log field, the same injected text, a registered hook command and `runtime-env.sh` that gain no variable. It is applied after the Jev verify/intent extras, so a pick they already vetoed is not floored twice. A `null` confidence, which is what a cascade-local BM25 answer carries, is never floored.

What it does not do. It distrusts low confidence and does not trust high confidence. The 0.94 wrong pick that made this record say "reported, never used to gate" (ADR-2089) is untouched, and the header comment in `lib/skill-route.cjs` now says exactly that instead of "never used to gate".

Evidence and its limit. Local laya, 205 labelled cases (`tests/system-one/routing-cases.json`), split deterministically into a development half (103) and a confirmation half (102): a floor of 0.31 moved the control tree from 63 to 66 correct on development and from 48 to 53 on confirmation, losing at most one skill case. The gain is real on both halves but small, and it is entirely on `none` turns. The number is fitted to laya's score scale. openjev scores each option in its own sequence and cloud Jev has its own calibration, so the value must be re-fitted per judge from the logged `floor` records, and the shipped default stays `0`. A top-two margin floor was tried and rejected: it cost more skill picks than it won `none` turns.

Verified by `tests/config/skill-route.test.js` (floor, default-identity, cascade and entrypoint cases; E085) and `node scripts/gen-setup-apply.cjs --check`. Not re-measured against a running openjev.
