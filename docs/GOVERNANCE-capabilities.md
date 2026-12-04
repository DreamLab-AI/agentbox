---
title: Agentbox Capability Governance
doc_id: AB-GOVERNANCE
version: 0.6.23
status: draft-for-ratification
verified_commit: 
changelog:
  - "0.6.23 (2026-12-04): ADR-2231 (accepted, complete, staged for rebuild): the legal knowledge boundary. Undated legal concepts and their relations belong in the visionGraph ontology, anything dated is read from a primary source at use, and method, positions and templates belong in the skill; the corpus is a lead, never a source. `uk-legal` absorbs tabular review (`scripts/tabular-findings.mjs`), drafting, corporate and finance checklists, a rule catcher, an in-their-own-words appendix and a UK GDPR reference. New `eu-ai-act` skill reads the consolidated AI Act from the Publications Office (CELLAR) through `scripts/eu-sources.mjs`. `citation-audit` extracts EU legislation. 128 skills."
  - "0.6.22 (2026-12-04): ADR-2230 (accepted, complete, staged for rebuild): `citation-audit` (domain-neutral port of the Verity hallucination audit with an executable matcher) and `uk-legal` (England and Wales workflows from mike-workflows and Andrew Bird's litigation skills), both in a new Legal and Document Verification section. Every authority is delivered from legislation.gov.uk or Find Case Law, never recalled; Find Case Law is fetched per citation within the Open Justice Licence. `deep-research` and `web-researcher` gain one pointer each. 127 skills."
  - "0.6.21 (2026-11-29): ADR-2225 (proposed, partial, staged) under ADR-2150: `codebase-video` is the one entry skill for explainer and walkthrough video and advertises only the runtime's seven explainer binaries; its Python scripts are deleted. `video-production` keeps continuity films and shares the runtime; each names the other in its when-not. ADR-2224 adds the `music` profile to the ComfyUI skill. No registered-skill, section or routing-scope change beyond the regenerated routing table."
  - "0.6.20 (2026-11-14): ADR-2202 (accepted, complete, staged for rebuild): `paper-orchestra`, one arXiv-only skill ported from PaperOrchestra, beside `latex-documents`, `report-builder` and `book-publishing`, which keep their territory and gain one pointer each. Helpers are one Rust binary in skill-tools. 124 skills."
  - "0.6.19 (2026-11-11): ADR-2197 (accepted, complete, staged for rebuild) amends ADR-2024 for non-live repos only. An operator-delegated agent sweep (yolo mode, `/dream sweep`) may merge dream PRs the agent judged correct and green, oldest first, each with a comment stating that no human review is recorded. It may also fix candidate rot, close wrong PRs, answer code-design inbox questions with an agent prefix, dismiss stale alerts, withdraw resolved cases and push the ledger fast-forward outside the night. It never writes review.json, answers owner-fact questions, signs a 31403, touches protected or HANDOFF paths, force-pushes, or touches a repo on the gitignored exclusion list, and with no list it does not run. The engine still merges nothing and ACCEPT still triggers nothing. Invariants: the human-merge-gate invariant gains the sweep exception."
  - "0.6.18 (2026-11-11): ADR-2196: no skill ships half-installed. semgrep, gitleaks, trivy and jj baked; 13 uninstallable or superseded skills deleted with their build wiring; the router honours a skill's manifest gate. 123 skills (lichtfeld-studio removed in a second pass)."
  - "0.6.17 (2026-11-11): ADR-2195 (accepted, complete, staged and gated off): seven `cad-*` skills adapted from text-to-cad 0.11.8 (cad, cad-drawing, cad-fea, cad-robot, cad-pcb, cad-print, cad-render) over a pinned, offline `cad` launcher. New invariants: a third-party tool that installs or updates itself is run only from a hash-locked wheelhouse with its index, telemetry and update feed off; its daemon is a supervised program. 141 skills."
  - "0.6.16 (2026-11-11): ADR-2192 (accepted, complete, staged for rebuild): `[skills.routing].scope` (E084) selects the routing hook's baked candidates; the running value \"all\" offers the whole baked tree, with the SKILL.md path injected for a pick the Skill tool cannot load. One skill is offered once (plugin kept over a synced copy). ADR-2194 (accepted, complete, staged for rebuild): the `motion-designer` skill renders in the browser sidecar over CDP; a holding music track carries a rights record that `master.sh` enforces. 134 skills."
  - "0.6.15 (2026-11-10): ADR-2190 (accepted, complete, staged for rebuild) amends ADR-2087 point 5. The dream ledger's Reviewer / Review-minutes cells come only from a recorded human review (review.json, imported with `dream-engine review import` and backfilled under a per-ledger lock shared with the night's own row append), never from a PR merge event; reviewFromMergeEvent is removed. Night artefacts live in a durable directory that is never pruned, committed and pushed (never forced) when it is a private archive checkout. A start-up guard refuses nights while the nights are still in the legacy temp path. The configured git identity is a fallback, used only where a repository has none of its own. Invariants unchanged."
  - "0.6.14 (2026-11-03): ADR-2131 review integrity amendment: comparable completed runs, persistent triage uncertainty, corruption-safe accounting and standalone Sealmap evidence receipts. Source-bearing triage artefacts stay private. Correct ADR-2130's implementation description; routing adoption remains partial. Invariants unchanged."
  - "0.6.13 (2026-10-31): ADR-2130 (accepted, partial, inactive) - the four diagram routes and the loom and zai hosts now parse in routing.rs, validate in the schema and ship in agentbox.toml; zai is never projected as codex. The sealmap-side same-family refusal, the .tiers.json reader and the measured descent are not in this repository and remain open. ADR-2041 /v1/system now carries the execution snapshot. Invariants unchanged."
  - "0.6.12 (2026-10-31): ADR-2139 Decision 5 implemented: an optional per-backend `state_budget_tokens` (0 = undeclared, E082) is projected by the boot projector to JSON, shell and plugin-config and reported, never enforced, by the proxy. ADR-2090's per-project bypass is built: `[skills.routing].bypass_projects` (E083) stops a matching project's turns before the one egress site; default empty, byte-identical."
  - "0.6.11 (2026-10-29): ADR-2153 is live: session ownership and peer-credential control replace the AoE token boundary. Router remains a public-only seed; operator auth on named routes remains NIP-98."
  - "0.6.10 (2026-10-28): ADR-2153 (proposed) supersedes ADR-2079: AoE is no longer examined as the fleet dispatch plane, because AoE itself is being replaced by an owned session plane. ADR-2080's router console becomes an ordinary seed on the new plane with its public-only scope unchanged."
  - "0.6.9 (2026-10-23): ADR-2150 (proposed, partial, staged) - video productions are directed through the existing media sidecars and their job clients under one evidence discipline, with a deterministic Rust toolkit (skills/video-production/runtime/), not a parallel orchestration engine. The Invariants compliance surface gains the reciprocal when-not and no-advertised-absent-runtime rule, tagged proposed until ADR-2150 is accepted."
  - "0.6.8 (2026-10-17): ADR-2143 (accepted, complete, staged for rebuild) - source supply is plumbing: the dream engine feeds the previous night's 'Sources wanted next night' and path-shaped scans to dream-core 0.2.0's requested-source read (first, capped at half the slots and bytes, lapsing once met or after three nights); supply asks never reach the governance panel. Every operator question is four plain-English fields (Decision / Why / If approved / If not); an 'If approved' that promises a merge is rewritten. Pin moved to dream-core/dream-gate =0.2.0."
  - "0.6.7 (2026-10-15): ADR-2141 (accepted, partially implemented, staged) - the dream engine consumes the extracted permissive dream-core and dream-gate crates; services/dream-engine stays the AGPL adapter (pinned to the published crates.io 0.1.0 releases, 2026-10-16). A protected-path patch is now a REJECT before it is applied, config drift under a night is BLOCKED-ENV, the dry streak counts REJECT (it used to reset), and a repeating harness failure raises HarnessStuck."
  - "0.6.6 (2026-10-12): ADR-2139 (accepted, implemented, staged for rebuild) — the System One judge becomes a vendor slot: one loopback proxy ([system_one], system-one-proxy) fronts the router, factrail and the advisor checkpoints and forwards to the backend named in the manifest (typesafe, subq, laya, kev). SubQ Snap measured at parity with Jev and selected as the running backend. The proxy owns the vendor keys; a key goes only to its paired host. The Invariants compliance surface gains the locality-class rule: a cloud↔local change of backend is boot-class because backendLocal is projected at boot."
  - "0.6.5 (2026-10-09): ADR-2135 (accepted, implemented, staged) — jev-checkpoints: Jev times the ADR-2134 Opus advisor with done, repeat, plan and shadow-only spawn checkpoints; egress widens ADR-2090 as ADR-2121 did with the same email fence. Recorded under Jev compaction; the Invariants compliance surface gains the spawn-shadow and fence rules."
  - "0.6.4 (2026-10-06): ADR-2131 (accepted, implemented, inactive) — scheduled diagram review: GLM triage and review on manifest schedules and a Gemini audit behind an interval, changed-topic or high-severity, and monthly USD gate, all recorded in an append-only per-repo ledger. The Gemini audit stays a transport outside [model_routing]. The Invariants compliance surface is unchanged."
  - "0.6.3 (2026-10-05): ADR-2130 (accepted, not implemented) — diagram skills name four [model_routing] activities (diagram-polish T1, diagram-narrative T2, diagram-synthesis T3, seal-review T3 cross-family) on two new hosts, loom and zai, and never name model ids. Deterministic sealmap steps are T0. Tiers are set by measured descent and recorded per corpus in docs/diagrams/.tiers.json. Seal review is always a different model family from the author. The external Gemini review is a transport outside [model_routing]. Recorded in a dated section; the Invariants compliance surface is unchanged until the sealmap skill lands."
  - "0.6.2 (2026-10-05): PROPOSED, not ratified. ADR-2129 (host PRD-029 / DDD-023): ontology-augment distinguishes a degraded empty (Loom unreachable) from a silent empty (healthy, not asserted) and, once reachable, a contradicted answer; a silent result is never negative evidence, and every grounded answer cites the ontology generation it read. Recorded under the Loom section; the Invariants compliance surface is unchanged."
  - "0.6.1 (2026-10-02): ADR-2121 — compaction moves onto factrail (Rust, baked from one pinned dreamlab-AI/factrail commit). What Jev lets go is reduced by fact rails instead of deleted; an email-tainted session on a cloud judge is compacted on local fact rails instead of the summary (still never sent); the sticky taint is migrated across the plugin change; min_reduction_ratio retires. The email-never-leaves and result-contents-never-leave invariants are unchanged."
  - "0.6.0 (2026-09-21): PROPOSED, not ratified. ADR-2097/2100/2103 (PRD-024 sovereign settlement): every chain settlement passes the payment_settlement authority class (31402 out, signed 31403 in, hash-chained authority.deny, mirrored receipt), the daily spend budget becomes durable on the memory slot, settlement fails closed, spend authorisation counts authorising principals rather than accounts, the P21 mainnet gate becomes a build and deploy gate whose 31403 receipt is bound on-seal, and the anchor-not-seal vocabulary rule. Recorded as proposed invariants in a clearly marked section; the Invariants compliance surface above is unchanged."
  - "0.5.0 (2026-09-20): ADR-2094 — typed decisions may be answered by a local capacity-adapting facade (Sovereign System One) that speaks the Jev wire protocol; gated off by default, no cloud fallback on any path, and the ADR-2093 email fence relaxes only on an explicit backendLocal boolean from resolved config, never inferred from a URL."
  - "0.4.0 (2026-09-14): ADR-2087 — the action authority axis gains the ADR-2011 task-property triple (stamped as tp-* tags on every 31402 agentbox publishes), every gate denial is journalled as a hash-chained authority.deny readable at /v1/agent-events, application receipts are mirrored to the forum so the approving human learns the outcome, governance_manual_continue gives an outage a signed continuation path, and the dream ledger gains Reviewer / Review-minutes."
  - "0.3.3 (2026-09-06): ADR-2080 — the metaharness cost-optimal router runs as the dedicated AoE `router` session (Phase 0 of ADR-2079): artefacts vendored from one pinned manifest, task embedded offline, scoped to that session, public tier only."
  - "0.3.2 (2026-09-06): ADR-2079 (proposed) — examine AoE as the DISPATCH plane of a fleet model router; the routing policy lives in a Rust crate outside the session manager, privacy tier is the first routing axis, subagent models are out of reach, a research spike precedes any build."
  - "0.3.1 (2026-09-06): Remediation — 2026-09-05 section: ADR-2057/2061/2062/2063/2064/2065/2066/2068/2069/2070/2072 and proposed 2071/2073–2078, the ADR-2018 recall diagnosis, landed in 796d85fcf — re-verified at "
  - "0.3.0 (2026-09-04): ADR-2031 — consultant model is projected from the manifest at boot (env override wins, TUI preserves the operator's choice); general-purpose Gemini default is gemini-3.8-flash with a dated tariff."
  - "0.2.0 (2026-09-02): ADR-2028 — skills read and write the authored corpus through VAULT_ROOT/VAULT_PAGES and emit V2 frontmatter; no skill hard-codes a corpus path."
  - "0.1.1 (2026-08-31): fix wrong verified_commit (was outer-repo hash), correct agentbox.toml citations (loom_url 1564, loom_model 1565, session-seed models 1231/1238), and update N-05 to the revised token-auth boundary."
sources:
  - agentbox.toml (cited by [section].key per ADR-2052 — [skills.ontology.condense].endpoint, [dream_machine].loom_url/.loom_model/.loom_max_tokens, [[interaction_plane.session_seeds]], [interaction_plane] N-05 token auth, the [skills.*] gates, [skills.ontology].direct_axiom_load)
  - agentbox/skills/SKILL-DIRECTORY.md
  - agentbox/services/agentbox-manifest/src/routing.rs ([model_routing.routes] grammar and host → provider map)
  - agentbox/skills/sealmap-review/SKILL.md (external diagrams-only review transport)
  - agentbox/docs/proposals/sovereign-system-one.md (PRD-023) + sovereign-system-one-domain.md (DDD-021/BC24)
  - agentbox/skills/lint-skills.sh
  - agentbox/skills/tree-search-coder/SKILL.md
  - agentbox/skills/dream-machine/SKILL.md
  - agentbox/dream.config.json
  - agentbox/services/dream-engine/ (records.rs; the 12-column row incl. Reviewer / Review-minutes is dream-core's ledger, ADR-2141; review.rs, ledger_io.rs, archive.rs for the human cells, the ledger lock and the artefact archive, ADR-2190)
  - agentbox/management-api/lib/{authority,task-properties,authority-journal,governance-receipt-publisher,governance-manual-continue,governance-application-receipts}.js
  - agentbox/mcp/servers/lib/ontology-retrieval.js
  - agentbox/mcp/mcp.json
  - agentbox/config/nip98-proxy/README.md
  - agentbox/docs/reference/adr/ADR-020, ADR-051, ADR-052, ADR-057, ADR-059
date: 2026-08-31
---

# Agentbox Capability Governance

## Purpose

Ground truth for what agentbox lets an agent *do* and what actually gates those actions
today. It exists because autonomy has outgrown its designed control plane: the two ADRs
that would enforce uniform governance are unbuilt, so this document names the real,
partial controls and the resulting top risk.

## Current state

### Relay signature rejection — 2026-11-01

`RelayConsumer._verifySig` requires an explicit `true` from the verifier. A missing
`nostr-tools` dependency, a verifier exception or a non-boolean result rejects the
event before governance notification, persistence or orchestration. Tests inject
their verifier explicitly; there is no structural-signature fallback. The regression
gate is `npm run test:relay-signatures`. This closes the fail-open branch identified
as ABI-05; consolidating the separate relay and authority consumers remains open.
Running containers need the updated source deployed before this behaviour applies.

### Capability surface (what an agent can do)

Agentbox grants an agent a broad, live action surface. Every one of these is enabled in
the manifest and reachable in a turn:

- **Tools / MCP** — a large MCP fleet (`mcp/mcp.json`), including code-execution
  (`code-interpreter`, ADR-018 kernel), the ACI shell (`[skills.aci_shell] enabled = true`,
  `agentbox.toml:582`) with `aci.edit_file` / `aci.run_tests` / `aci.submit`, and the
  Prime-substrate tools with **DID-owned recursive `spawn_child`** over the beads work-DAG
  (`mcp/mcp.json:197`).
- **Code-mode / CodeAct** — `[skills.code_interpreter] enabled = true` (`:539`) and
  `[skills.codeact] enabled = true` (`:554`): generate-and-execute reflect loops in a live
  kernel.
- **Shell** — ACI shell test execution is allowlisted (`test_command_allowlist`,
  `agentbox.toml:585`) but raw `Bash` remains available to the harness outside that allowlist.
- **Subagents / jobs** — typed recursive spawn (`spawn_child/spawn_ready/spawn_complete`),
  the beads durable work-DAG, and the nightly dream-engine (`[dream_machine] enabled = true`,
  `agentbox.toml`) which runs unattended repository evolution 01:00–05:00 UTC.
- **Tree-search-coder** — `[skills.tree_search_coder] enabled = true` (`:624`), N-candidate
  execution-gated generation.
- **deepsec Security gate** — `[toolchains].deepsec = true` bakes the vercel-labs
  vulnerability reviewer; `[security.deepsec]` bounds it (route, `fail_on`,
  `max_duration`) through `scripts/visioncraft-deepsec-gate.sh`, the Agentbox
  entry point (ADR-2033). The Rust host projector passes names-only policy to the
  independent pinned `visioncraft deepsec` executor. It reads source and sends snippets to the configured model
  route; the default route is the operator's own `claude` login, the LAN-only route is
  the Loom façade.

These surfaces are governed today only by their *individual* boundary guards — hook guards,
per-MCP wrappers, the privacy filter, ACSP approvals, the spend policy, and harness-native
permissions. There is no single decision point they all cross.

### The two designed governors are PROPOSED, NOT BUILT

- **Execution journal (legacy ADR-057)** — a harness-neutral, replayable append-only record
  from which a turn can be reconstructed. Frontmatter `status: proposed`
  (`docs/reference/adr/ADR-057-...:4`). No implementation exists: a repo-wide search for
  `SessionEvent` / execution-journal code in `src/`, `services/`, `mcp/` returns nothing.
  Today's records (Claude hooks, Codex notifications, NIP-59 mirror, kind-30840 digests,
  OTel, domain receipts) remain disjoint and can disagree with no authoritative source.
- **Monotonic action-policy pipeline (legacy ADR-059)** — the invariant that *every*
  agent-initiated side effect crosses one policy decision point, with parent-token
  propagation into sub-calls and no later stage able to rewrite an earlier approval.
  Frontmatter `status: proposed` (`docs/reference/adr/ADR-059-...:4`). No pipeline code
  exists. The ADR itself names the exact bypasses that remain live: "a code-mode sub-call,
  plugin tool, consultant action, background job, or alternate harness path takes a
  different route."

**Acknowledged bypasses live today** (no uniform interceptor): direct tool calls vs
code-mode sub-calls; MCP plugin tools; consultant/subagent actions; background jobs
(dream-engine, beads); and alternate harness paths. Each is individually guarded; none is
guarded the same way; a post-hook can still rewrite what an earlier guard approved.

### Skills system

- **Directory** — `skills/SKILL-DIRECTORY.md` is the canonical index; skills self-trigger
  from their `description` frontmatter. The skill **count** has one authority,
  `scripts/skill-count-check.js` (run in `invariants.yml`); no other document restates it
  (ADR-2056). The router's `skill-router/references/routing-table.md` is **generated** from
  frontmatter by `skills/gen-routing-table.mjs` and `skill-router/references/section-map.json`
  (ADR-2083); it is never hand-edited.
- **Authoring contract** (ADR-2083, taught by `skills/skill-builder`): `name` equals the
  directory (lowercase-hyphen); `description` ≤ 1024 chars with what/when/when-not; depth in
  `references/`; portable frontmatter core per agentskills.io plus Claude Code's documented
  extras and an allow-listed estate vocabulary; redirect stubs carry `deprecated: true` +
  `replacement:`; Claude-only affordances are stated in one line with the Codex fallback.
- **Lint gate** — `skills/lint-skills.sh` (thin wrapper over `lint-skills.mjs`) exits non-zero
  on any finding. Checks: banned stale strings (dead hosts, retired SDKs), absolute
  `~/.claude/skills` and `/home/devuser/.claude/skills` paths (skills bake at
  `/opt/agentbox/skills`), the retired bare `/workspace/` path, a real frontmatter parse,
  NAME (== directory), DESCLEN (≤ 1024), the 250-line/`references/` budget, every cited
  `references|scripts|assets` path resolving, REGISTERED (both manifests resolve to live,
  non-deprecated skills), DIRECTORY (every skill named in the directory and the section map),
  ROUTING (generated table current), DEPRECATED (stub keys). Unknown frontmatter keys and stale
  model ids are advisory warnings. `SKIP_DIRS` holds only non-skill directories; per-check
  exemptions carry a reason. Contract tests: `tests/config/skill-lint.test.sh`.
- **Registration** — `skills/registered-skills.txt` (Claude Code, always-loaded native Skill
  list) and `skills/codex-registered-skills.txt` (Codex / GPT-6 Astra, sized for its
  8,000-character skill index) are reconciled at boot by `scripts/reconcile-skills.sh` into
  `~/.claude/skills` and `~/.codex/skills` from the baked tree; `~/.codex/AGENTS.md` points
  Codex at the directory and routing table for reference-only skills. Manifest-disabled or
  not-installed skills are never registered.
- **Live routing** (ADR-2091) — `[skills.routing].router` selects how a turn finds its skill.
  `"jev"` (default): `config/hooks/skill-route.cjs` on `UserPromptSubmit` puts the turn to
  TypeSafe System One as one Choice over the routable skill descriptions that
  `[skills.routing].scope` allows (`status` composed at the point of use;
  deprecated/superseded/not-installed/router-only never offered) and injects the pick as
  advisory context. `scope = "registered"` offers only `registered-skills.txt`;
  `scope = "all"` (ADR-2192, the running value) offers the whole baked tree, and a pick the
  Skill tool cannot load is injected with the path of its `SKILL.md`. Invariant: one skill
  is offered once, so a plugin skill that is also synced from the account is not offered
  twice; `/route` uses the same library
  (`config/hooks/lib/skill-route.cjs`). `"table"`: the always-loaded descriptions
  self-trigger and `/route` reads the routing table — the pre-2091 path, kept intact as the
  fallback. Invariant: the router **fails open** to the table on timeout, 429/529, any error,
  a missing `TYPESAFE_API_KEY` or a `none` pick, and the hook never retries. Egress of the
  routing prompt is accepted for skill routing only (ADR-2090). The per-project bypass is
  `bypass_projects`: absolute project roots whose sessions (cwd equal or beneath, path-boundary
  match, symlinks resolved, fail-closed on an unknown cwd) are skipped before the request is
  built, in the hook and in `/route`; empty by default, i.e. no project is gated until listed.
  Measured 2026-09-16: 90% soft accuracy over the fleet, ~0.7–1.1 s, $0.00062 per route.
  Contract tests: `tests/config/skill-route.test.js`.
- **Jev compaction with fact rails** (ADR-2093, ADR-2121) —
  `[features.jev_compaction]` bakes factrail (`DreamLab-AI/factrail` at the `rev` pinned in
  `lib/factrail.nix`: `/opt/agentbox/bin/factrail` plus the function-hook plugin
  `config/claude-plugins/factrail`; needs Claude Code ≥ 2.1.274) and installs the plugin. At
  compaction Jev scores every non-pinned tool call twice (keep the call? keep its result
  verbatim?). What it lets go is **reduced, not deleted**: a reproducible read becomes a note
  to re-run it; any other result keeps its head, fact lines and tail, and its full output is
  saved (secrets masked) with the path in the note. Text is never rewritten. Invariants:
  **email never leaves** — a session that has *ever* made an `mcp__email-gateway__*`/Gmail
  call or loaded `email-search` is never sent to a cloud judge for the rest of its life (the
  taint is sticky per session id in the plugin store, carried across the plugin change by
  `scripts/factrail-store-migrate.mjs`; validator E074 refuses a manifest without that prefix
  in `taint_tools`); such a session is compacted on local fact rails (no model, no network),
  or judged when the backend is declared local (ADR-2094, `ok-local`); **tool-result contents
  never leave** — the judge sees `ok|error, N chars` per result. The plugin triggers at
  `min(compact_at_percent of the window, compact_at_tokens)`, re-triggers only after
  `rearm_tokens` of growth past the post-compaction size, and compacts an idle session above
  `cache_warm_floor_tokens` shortly before its prompt cache expires (`cache_warm`). The cut is
  sized from the real context, with the fixed prefix counted. Without a key, on any judge
  failure, or when even eviction cannot reach the trigger, `fallback` decides: `rules` (local
  fact rails) or `summary` (built-in). `/factrail on|off|status` is the operator switch.
  Egress widened from ADR-2090 by operator decision. Contract tests: factrail's own suite at
  the pinned `rev` (run in the Nix build), `tests/config/factrail-store-migrate.test.mjs`,
  `tests/config/factrail-projection.test.sh`.
- **Jev checkpoints for the advisor** (ADR-2135) — `[features.jev_checkpoints]` installs the
  `jev-checkpoints` function-hook plugin (`config/claude-plugins/jev-checkpoints`, authored in
  this repo; Claude Code ≥ 2.1.294) so Jev times the Opus advisor of ADR-2134: *done* (completion
  claimed without a verifying run), *repeat* (same failure fingerprint again; local, no egress),
  *plan* (multi-file plan or auth/schema/API/data contract) and *spawn* (model choice for a
  subagent). Invariants: one advisory line of ≤ 300 characters per checkpoint per turn, never a
  forced tool call or a block; **spawn routing is shadow-only** unless `spawn_mode = "enforce"`
  (Jev-picked subagent models measured 69.7% dearer than one strong agent in
  `suenot/codex-jev-router`); the same sticky **email fence and no-tool-result egress** as
  factrail, with locality declared (`backendLocal`, never inferred from the api URL); fail-open; the key is `TYPESAFE_API_KEY` from
  the environment, never a userConfig value. `/jev-checkpoints status|on|off` is the switch.
  Egress widened from ADR-2090 as ADR-2121 did. Contract test:
  `tests/config/jev-checkpoints.test.mjs`.
 PRD-023/DDD-021) — the two System One consumers
  above (router, compaction) address a *protocol*, not a vendor. `[features.sovereign_system_one]`
  (off by default, rebuild class) projects both at a local capacity-adapting facade,
  `system-one-facade` on `:8097`, which speaks the same Jev wire format and answers from a
  loopback-only engine. The facade absorbs the capacity mismatch — 115 routable skills render
  59,004 chars of criteria and a real route sends a mean 14,969 input tokens (measured
  2026-09-20 over a live, growing route log) against a
  512–1024-token engine context — by option shortlisting and state windowing, and declares
  every reduction in an additive `sso` block. Invariants: the answer's probability mass is
  always stated over the caller's **original** option keys (shortlisted-away options at
  `0.0`); the facade has **no cloud fallback on any path** and fails loud, consumers owning
  fail-open as before; the budget is read from the engine's `/v1/models`, never configured.
  Gate off ⇒ both consumers keep today's cloud configuration byte-for-byte. Not measured yet:
  `activation_status: inactive` until a run against the ADR-2089 baseline exists.
- **System One vendor slot** (ADR-2139) — `[system_one]` puts ONE proxy,
  `system-one-proxy` (`crates/system-one/system-one-proxy`, `[program:system-one-proxy]`,
  loopback by default; `network = true` admits a private docker-network bind, never
  published, so host containers reach it as `agentbox:8094` — 2026-10-30 amendment),
  in front of every typed-decision consumer (router, factrail, jev-checkpoints, the
  `[system_one.consumers]` options and the host services; `local_only` pins named
  consumers to the keyless LAN route, empty by default) and forwards `POST /v1/systemone` to the backend named by
  `backend` out of `[system_one.backends.*]`: `typesafe` (Jev), `subq` (SubQ Snap, measured
  2026-10-12 at parity with Jev on the ADR-2089 corpus, 93.0% both, and on 466 recorded
  compaction judgements; the running backend 2026-10-12 to 2026-10-29, when the operator
  reselected `typesafe`), `laya` (the ADR-2094 façade) and
  `kev` (a local Kev-9B server). Invariants: the proxy's ONLY configuration is
  `/run/agentbox/system-one.json`, written by `agentbox-manifest system-one-project` at boot
  and rewritten in place by `./agentbox.sh systemone backend <name>`; a vendor key is read
  from the env var the backend names and sent only to that key's hard-coded host over https,
  never to a backend declared local, with redirects off, and whatever Authorization a consumer
  sent is dropped; `model` is overwritten with the backend's own; **a change of locality
  class is boot-class** — `backendLocal` is projected at boot from the selected backend, so
  a live local→cloud switch is refused by the projector and answered 503
  `backend_locality_changed` by the proxy until the container restarts (cloud→local only
  over-blocks and is allowed); the proxy and `[features.sovereign_system_one]` are mutually
  exclusive projectors (E081); the consumers' own key gates stand (router keyless behind the
  proxy; factrail still needs `TYPESAFE_API_KEY` or `FACTRAIL_API_KEY` present). Observability:
  `GET /v1/backend` and the JSONL request log (never content). Decision 5: a backend may
  declare `state_budget_tokens` (0 = undeclared), projected as `stateBudgetTokens` to
  factrail's userConfig and `AGENTBOX_SYSTEM_ONE_STATE_BUDGET_TOKENS`, and reported on
  `/v1/backend` and `x-system-one-state-budget-tokens`; advisory, the proxy never refuses a
  request over it, and factrail applies it only once a release declares the key. Validator:
  E080/E081/E082/W076.

- **Manifest gates** — `agentbox.toml` `[skills.*]` blocks are the boot gates; each skill
  declares its own `manifest_gate` (e.g. tree-search-coder → `[skills.tree_search_coder]
  enabled = true`). "Byte-identical-when-off" is the discipline: a disabled skill leaves no
  runtime trace.
- **Corpus access** — a skill that reads or writes authored markdown reaches the corpus
  through the `[vault]` path authority, never a literal path (ADR-2028): `$VAULT_ROOT` for
  the vault root, `$VAULT_PAGES` for the authored pages, exported by the entrypoint into
  every supervised program, tmux window and shell. Config files carry `${VAULT_ROOT}` /
  `${VAULT_PAGES}` placeholders that the reading skill expands, so relocating the vault in
  `agentbox.toml` relocates every skill's input and output with no edit to the skill. Every
  skill that writes pages — `podcast-knowledge-ingest`, `web-summary`'s note-link mode, the
  `ontology-*` write paths — emits **V2 YAML frontmatter**
  (`project/docs/VAULT-corpus-format.md` §V2/§V5): `public` is a real YAML boolean, wikilink
  values are quoted, and a legacy `key:: value` leading block is converted on write. Emitting
  a `key:: value` line is a violation (Invariant 1). With no `[vault]` configured a corpus
  skill disables itself with one clear line rather than writing into a stale tree; the shared
  helper WAS `mcp/servers/lib/vault-frontmatter.js`, deleted with the write path by
  ADR-2107/ADR-2108; the CI gate was
  `scripts/ci/check-no-logseq-paths.sh`.

  **Producer ownership continuation (2026-10-11).** The independent
  [Ontomark core](https://github.com/DreamLab-AI/ontomark) now publishes parser,
  model, supported reasoner, compiler and NGG1 contracts. Its graph package and
  the standalone Obsidian plugin are host-facing capabilities, not another
  corpus authority. [ADR-2136](adr/ADR-2136-pin-the-shared-ontology-toolchain.md)
  keeps the Agentbox Nix repin and post-activation executable/generation checks
  as a proposed migration. [ADR-2108](adr/ADR-2108-ontology-bridge-retired-vault-baked-by-nix.md)
  preserves the earlier pin receipts and supersedes only the old extraction
  repository/name assumptions. Manifest path authority and governed writes are
  unchanged; published core packages do not prove an Agentbox runtime repin.

### Dream-machine programme (legacy ADR-052, ADR-055–072) — mostly paper

The dream-engine itself is **real and shipped**: a Rust adapter crate at `services/dream-engine/`
(AGPL-3.0-only) over the permissive `dream-gate` and `dream-core` crates of the standalone
`DreamLab-AI/dream-engine` repository (ADR-2141; pinned to the crates.io `=0.1.0` releases of
`dream-core` and `dream-gate`; the image rebuild is pending), driven by `dream.config.json`, gated `[dream_machine] enabled = true`,
process owner supervisord, dispatched to the connected node (`the connected node`). **The default reasoning
provider is Z.AI, not the Loom** — `[dream_machine].llm_provider = "zai"` with
`zai_model = "glm-5.3"`, and the generated `[program:dream-engine]` block defaults
`DREAM_LLM_PROVIDER` the same way. That is a deliberate choice for reasoning-token
headroom (glm-5.3 hit the old 16384 cap with empty content; both caps are now 32768).
**Egress consequence, stated plainly: under the default provider, nightly repository
content leaves the LAN to a third-party API.** `llm_provider = "loom"` selects the
LAN-only path via `[dream_machine].loom_url`/`.loom_model`, and only that setting makes
the nightly cycle local-only. The `dream.config.json` `extraDisciplines` entry
`secrets-never-in-report` bounds what may cross that boundary, as prose instruction to
the model rather than an enforced outbound filter (ADR-2053). The
`/dream` control skill (`skills/dream-machine/`), management route (`management-api/routes/
dream.js`), ledger (`management-api/lib/dream-ledger.js`), and console
(`voice/console/site/dream.html`) exist.

**Human review cells and the night record (ADR-2190, amending ADR-2087 point 5).** The
ledger's `Reviewer` and `Review-minutes` cells are filled only from a recorded human review: a
night's `review.json`, validated against a witness recomputed from the night folder, written by
`dream-engine review import` and backfilled into the row. They are never derived from a merge
event, because agents merge under the operator's account. Every ledger writer (the import, the
night-start backfill, the night's own row append) holds one advisory lock per ledger across
re-read, write and commit, so no writer can drop another's row. An import refuses to run during
a night unless forced. Night artefacts live in a durable directory (`workspace/dream-artefacts`)
that nothing may prune. When that directory is a private archive checkout, it is committed and
pushed at the end of each night, never forced, using the checkout's own SSH command when it has
one. Nights are refused while the legacy temp directory still holds the nights. The configured
git identity is a fallback for repositories without one, never an override of a checkout's own
identity.

**Operator-delegated sweeps (ADR-2197, amending ADR-2024 for non-live repos).** When the operator
delegates it ("yolo mode"), an agent session may clear the dream backlog on its own judgement
(`/dream sweep`). It may merge correct, green dream PRs oldest first, each with a comment saying
no human review is recorded. It may fix rot on PR branches, close wrong PRs, answer code-design
inbox questions with an `Agent sweep` prefix, dismiss stale alerts, withdraw resolved cases, and
push the ledger fast-forward outside the night. It never writes `review.json`, answers owner-fact
questions, signs a 31403, touches protected or HANDOFF paths, or force-pushes. Excluded repos
(experiments and live repos) are listed under `Dream sweep exclusions (ADR-2197)` in the
gitignored workspace instruction layer, and with no such heading a sweep does not run. The engine
is unchanged: ACCEPT triggers nothing and nothing auto-merges.

Shipped-vs-paper inventory of the ADR-052/055–072 band:

| ADR | Subject | State |
|-----|---------|-------|
| 052 | Dream machine the connected node annexe | **Shipped** — engine binary, config, supervisor gate, the connected node dispatch |
| 055 | Dream cockpit panel | Partial — `dream.html` console exists; full cockpit unverified |
| 056 | Dream decision surface | Paper |
| 057 | Replayable execution journal | **Proposed, no code** |
| 058 | Lifecycle-scoped capability composition | Paper |
| 059 | Monotonic action-policy pipeline | **Proposed, no code** |
| 060 | Dream annexe path dependencies | Config-level only (`sibling-path-deps-fenced` note in `dream.config.json`) |
| 061 | Dream-persist accept-as-draft-PR | Paper |
| 062–067 | Metaharness adoption / governance / pins | Paper (retroactive band) |
| 065 | Darwin evaluator liveness | Enforced as *discipline* in `agentbox.toml` `[dream_machine]` (mandatory `--sandbox mock`), not as code |
| 068 | Kernel tooldispatcher deferral | Deferral recorded, unbuilt |
| 069 | Unified operator auth | Partial — nip98-proxy is the single ingress (see Loom/auth below) |
| 070–072 | Self-GC / swarm telemetry / evaluator-before-schedule | Paper |

The engine ships; the surrounding governance/decision/telemetry apparatus is largely
proposal prose.

### The Ontology Loom (this document is its interim authority)

> **PROPOSED (ADR-2129, 2026-10-05, not ratified).** Grounding output labels three empties, `degraded` / `silent` / `contradicted`, and cites the generation (`owl:versionIRI` per host ADR-2128, `.generation.json` id until then). `silent` is never negative evidence. Host scope: PRD-029.

The Loom is **load-bearing in production** but its harness-side decision record
(legacy ADR-051) is still `status: proposed` (`docs/reference/adr/ADR-051-...:5`). Until
ADR-051 ratifies, **this document is the interim authority for the harness-side Loom
contract.** Verified live wiring:

- **Façade** — `${LOOM_BASE_URL}` (`agentbox.toml [dream_machine].loom_url`,
  also `[skills.ontology.condense].endpoint`), an OpenAI
  chat-completions endpoint. The `.132` (the gateway host) address NATs to the connected node over the 25G rail;
  the connected node's old `.48` is dead. `/loom/search` + `/loom/sparql` retrieval is wired in
  `mcp/servers/lib/ontology-retrieval.js:345-393` via `LOOM_FACADE_URL`; the "one brain"
  ontology retrieval resolves through the Loom rather than re-deriving index state locally.
- **Model-swap contract** — consumers hold the façade; the model is a URL behind it,
  swappable with zero consumer change. The `loom-raw` session seed
  (`agentbox.toml [[interaction_plane.session_seeds]]`) uses the model-agnostic
  `model = "loom-agent/current"`, which `scripts/session-provision.mjs` binds to the
  model the façade advertises at provisioning time (re-provision after a swap); the
  `loom-raw/qwen3.8-27B` key survives only as an alias for saved sessions.
- **Current model** — **Qwen4-35B-A3B** (`qwen4-35b-a3b`, `LOOM_MODEL_PROFILE=qwen4`;
  `[dream_machine].loom_max_tokens = 32768`, raised from 16384 after reasoning-token truncation).
- **Distillation tools** — ADR-051's deferred-distillation MCP tools (submit/await/fetch as
  beads work items) are **not yet a discrete server**; only the beads substrate primitives
  (`mcp/servers/substrate-tools.js`, "activates after image rebuild") exist. Retrieval is
  live; deferred distillation is partial.

### Tree-search-coder (legacy ADR-020 Surface 2)

Live and gated. `skills/tree-search-coder/SKILL.md` is an orchestration-only skill (carries
no code): it invokes `sparc:coder` N times at varied temperature, verifies each branch in a
fresh `code-interpreter` KernelSession, scores by assertion-pass count, tie-breaks on
shortest code. **Spend-capped and never auto-routed:** `[skills.tree_search_coder]`
(`agentbox.toml:621`) sets `max_candidates = 5`, `per_branch_timeout_s = 60`, and
`spend_cap_usd = 0.50`. ADR-020 Surface 1 (ACI shell) is landed; Surface 2 is the skill
above, enabled but explicitly-invoke-only.

## Known divergences & open items

1. **TOP OPEN RISK — the governance gap.** Autonomy (recursive spawn, code execution,
   nightly unattended dream cycles, background jobs) is live while the two governors that
   would make it safe (execution journal ADR-057, monotonic policy pipeline ADR-059) are
   unbuilt proposals. There is no single policy decision point and no canonical replayable
   record. Every side-effect path is guarded differently and a post-hook can rewrite an
   approval. This is the most important thing to fix and the reason this document exists.
2. **ADR-051 (Loom) is Proposed but the Loom is production-critical.** The load-bearing
   external-LLM subunit runs on a decision record that has not ratified. Interim authority:
   this document.
3. **RESOLVED (ADR-2070) — not a divergence: ADR-045 governs ingress, the Loom doors are
   egress.** ADR-045's "one front door" binds external control surfaces reaching *into* the box
   (`:9096`, NIP-98). The scaffolded façade (`:8084`) and the raw model (`:8085`) are *egress* to
   a LAN model host — a plane ADR-045 never addressed. The raw door is deliberate and named
   (`flake.nix` `LOOM_RAW_BASE_URL`, the `slug = "loom-raw"` session seed): **agent-choice and
   benchmark-only**, for raw coding where the ontology scaffold is cost without benefit. It is
   **not** a fallback, **not** for knowledge work or ontology retrieval, and nothing may
   auto-route to it when the façade errors — a scaffold failure must surface, not silently
   downgrade. A third Loom-side endpoint requires an ADR. Residual: unenforced at runtime —
   nothing checks which base URL a session actually opened.
4. **Deferred-distillation MCP tools are not built** — ADR-051 names them; only beads
   substrate primitives exist, "after image rebuild".
5. **Session control is peer-authorised (ADR-2153).** A unix socket replaces
   :9095; named operator routes retain NIP-98. No default web board route remains.
6. **Dream governance band (056/058/061/062–072) is paper** — the engine runs ahead of its
   decision-surface, self-GC, and telemetry-contract designs.
7. **Skill lint is advisory** — `lint-skills.sh` gates estate hygiene but is not a runtime
   capability gate; an enabled skill with clean frontmatter is trusted.
8. **Byte-identical-when-off is currently FALSE for three surfaces (PROPOSED
   ADR-2057).** The invariant below is not softened — the code is wrong, not the
   invariant. Raised by the ab-learning-capabilities lead: the podcast cron has no
   gate wrapper, and `[skills.harness]` / `[skills.precedent]` never read their own
   `.enabled` key, so disabling them leaves a runtime trace. Until ADR-2057 lands,
   a disabled gate cannot be assumed inert for these three; treat "off" as
   "unverified off" when reasoning about them. The build-evidence half of ADR-2020
   (package and supervised-process absence for a disabled gate, bound to build
   identity) is separately still unproven and needs an image rebuild.

## Invariants (must not silently change)

- **The floor says only what the plumbing makes true** (ADR-2144) — `config/instructions/floor.md`
  is projected to the managed policy path `/etc/claude-code/CLAUDE.md` (every Claude Code session
  and subagent, `omitClaudeMd` ones included, not excludable) and to the head of Codex's
  `AGENTS.md`; an unwritable `/etc` prepends it to the global tier, never drops it. Its record
  clauses ("stored verbatim … kept until the operator deletes them … shown to the operator at
  their next turn") are made true by `config/hooks/decline-recorder.cjs`: on `Stop`/`SubagentStop`
  it stores a final message beginning `DECLINED:` or `FLOOR:` unedited, with no TTL, in namespace
  `agent-declines` through the governed memory server (never a direct row insert) and queues it
  unread; on `UserPromptSubmit` it puts the queue in front of the operator's next typed turn in
  the main session, every turn, until `decline-recorder.cjs list` prints and clears it — reading
  is an event, not a habit. `FLOOR:` entries are read as data about the system, never as
  testimony to adjudicate. `tests/config/instructions-layers.test.sh`
  fails when the text promises the record and the hook is not registered. A delegator passes a
  `DECLINED:` report up unchanged and does not reassign the task around it. `[claude_code].floor = false`
  removes the managed file and the hook together — the text is never left standing on its own.
- **The permission posture comes from the manifest** (ADR-2116) — `[claude_code]` is reconciled into the root and every profile's settings each boot; deny rules added there are enforced in every mode, bypass included, and a hand-added deny rule is never removed by the projector.
- **The session prefix is governed** (ADR-2111) — retired agents/commands live outside every
  root Claude Code scans; hook registrations are reconciled against `config/registered-hooks.txt`
  every boot (unknown entries preserved and reported, never added); hook `timeout` is seconds;
  hook context uses `hookSpecificOutput.additionalContext` only, and nothing else a
  `SessionStart`/`UserPromptSubmit` hook prints reaches stdout.
- **Byte-identical-when-off** — a disabled `[skills.*]` / `[dream_machine]` gate leaves no
  runtime trace.
- **Agent activity leaves only through the activity sink** (ADR-2146) — `config/hooks/activity-sink.cjs`, gated by `[integrations.activity_sink]`, registered at boot in the root and every Claude profile, retracted when off; fail-open (1 s, exit 0, no stdout), never sends without a bearer token or with unredacted text, and obeys `AGENTBOX_EGRESS`.
- **Tree-search-coder is never auto-routed** and always carries a `spend_cap_usd`.
- **Session control uses SO_PEERCRED** — socket 0660 in `ab-sessions`, ACL uids
  1000 and 961, no TCP listener. Only marked owned tmux sessions are reconciled.
- **Dream cycles are evidence-gated and human-merge-gated** — a self-modifying hypothesis
  (a change to the dream-engine that dreams itself) must never bypass the human merge gate
  (`dream.config.json` extraDisciplines / `self-referential`). Since ADR-2141 this is also
  enforced in code: when the target is the engine's own source the night's protected-path
  policy adds `services/dream-engine`, and a patch touching a protected path is a REJECT.
  One exception (ADR-2197): on a repo not on the operator's exclusion list, an
  operator-delegated agent sweep may merge a dream PR the agent judged correct and green,
  with a comment recording that no human review happened. The engine itself never merges,
  and a sweep never merges a change touching a protected path, so the self-modifying
  case above still needs a human.
- **Darwin evaluators must produce surface-dependent output** — any `@metaharness/darwin`
  entrypoint runs `--sandbox mock`/`agent`, never the no-op `real` default.
- **Governed shared-ontology promotion is required** — `direct_axiom_load = false`
  keeps the remote direct-load descriptor disabled outside bootstrap. Forced-local
  dispatch can still edit authored Markdown before that guard; ADR-2022 now marks
  implementation partial for the broad invariant. Local authoring and promotion
  need separately enforced authority and end-to-end receipts.
- **Consultant models come from the manifest** — `[consultants.<name>].model` is projected
  into the consultant's environment at boot by `agentbox-manifest toml-string`; a non-empty
  pre-boot environment override wins, a TUI save never resets an operator's model, and cost
  figures are dated API-equivalent estimates or `null`, never a stale constant (ADR-2031).
- **The Loom model swaps behind the façade** — changing the model must not touch a consumer;
  consumers hold `:8084`, never a raw model port, for scaffolded work.
- **A typed-decision facade never narrows the caller's world** (ADR-2094) — a `choice` answer
  is always one of the caller's original option keys and `probabilities` covers all of them,
  with shortlisted-away options at exactly `0.0`; `usage.input_tokens` counts what the engine
  read, not what the caller sent; and every reduction applied is declared in the `sso` block.
  An undeclared reduction is indistinguishable from an engine that read everything.
- **A typed-decision facade has no non-LAN upstream** (ADR-2094) — no cloud fallback on engine
  failure, timeout, degraded mode or behind a flag. It fails loud; the router falls open to the
  table and compaction to its local fallback (fact rails or the built-in summary), as
  ADR-2091/ADR-2093 require.
- **Backend locality is asserted, never inferred** (ADR-2094) — the ADR-2093 email taint fence
  relaxes only when `decide()` receives an explicit `backendLocal: true` passed from resolved
  configuration. Default `false`; a missing, non-boolean or truthy-string value keeps the fence
  closed; it is never derived from a hostname, URL, IP literal or network probe. E074 and the
  `taint_tools` prefix list are unchanged — `backendLocal` gates *when* the fence is consulted,
  not *what* it fences.
- **The boundary is a property of the TASK, not of the requesting agent** (ADR-2011/ADR-2087)
  — every kind-31402 agentbox publishes carries all three of `tp-verifiability`,
  `tp-reversibility`, `tp-stakes`, derived from `[skills.authority.classes]` and
  `[skills.authority.task_properties]` (`management-api/lib/task-properties.js:172`). A
  requesting agent's own `task_properties` merges on the TIGHTENING lattice only; an
  unclassified action class derives `irreversible`. `zero-tolerance ⇒ irreversible` is an
  invariant, not a default: reversibility is never declarable in the task-property table.
- **No gate outcome is silent** (ADR-2087) — every deny path in
  `management-api/lib/authority.js:213` appends `authority.deny {agent_did, stage, reason,
  action_class, operation_sha256}` through the events adapter (ADR-039 hash chain) and to
  `/v1/agent-events`. A failure to journal is logged loudly and never converts a deny into an
  exception: fail-closed on the action, fail-open on the record of it.
- **A mutation owner reports the outcome to the human who approved it** (ADR-2087) — each
  `ApplicationReceiptStore` stage is mirrored to the forum receipts endpoint under NIP-98
  (`management-api/lib/governance-receipt-publisher.js`). A transport failure is journalled as
  `authority.receipt-post-failed` and queued for replay; a 409/403 is journalled and retired.
  An `unknown` local outcome publishes NOTHING — the ladder has no stage for "we do not know",
  and inventing one is the same class of dishonesty as a fabricated rationale.
- **Manual continuation presupposes an approval and names a human** (ADR-2087) —
  `governance_manual_continue` binds to the approved operation digest, refuses a case that
  was never approved or already resolved, refuses an agent (or this container's own) DID as
  `executed_by`, and mints a PROV-O activity whose `prov:wasAssociatedWith` is that human.
  The gate's `no-decision-surface` deny names the tool in its structured result.
- **An orchestrating skill and its neighbours name each other** (ADR-2150, proposed): A skill that orchestrates other skills names every neighbour it overlaps in its when-not clause, and each neighbour names it back in the same change; measured overlap ≥0.60 with any neighbour, cross-section included, blocks activation. A skill never advertises a command, engine or runtime that is not in the tree.
- A third-party tool that installs or updates itself (text-to-cad's `cad`, ADR-2195) runs only from a hash-locked wheelhouse baked into the image, offline, with no package index, its telemetry and update feed off, and its self-install subcommands refused by the launcher. Its daemon is a supervised program. Gate: `tests/config/cad-launcher.test.sh`.
- No skill ships half-installed (ADR-2196): a skill's tool is in the image or the skill is deleted; `not-installed` and `superseded` are not used. A deliberately-off skill names a `gate:`, and the router offers it only while that manifest key is true.
- A ported skill pack becomes one skill that delegates what the estate already owns (ADR-2202): it adds a pointer to each neighbouring skill and changes nothing else in them, and labelled routing cases hold the boundary.
- A skill that states law or cites authority delivers it from a primary source at use and records what it checked (ADR-2230): it never presents a recalled authority as checked, and it uses an official source only within that source's reuse terms (no bulk retrieval where the licence requires a separate permission).
- Legal knowledge has three homes (ADR-2231): undated concepts and relations in the ontology, dated law (periods, thresholds, commencement, application dates, in-force status, pinpoints) at the primary source, method in the skill. A dated legal claim in a skill must name the provision it was read from and the date it was read, and is re-read at use; an unstamped dated claim in a skill, or any dated claim in a corpus page, is a defect. A grounded ontology answer about law is a lead to look up, never the authority.

## Change process

This is a living document, not an ADR. Present-tense current state only; historical
decisions get one line plus a legacy-ADR citation. Ground-truth order: **live code >
verified audit facts > legacy ADR prose.** When legacy contradicts code, code wins and the
divergence is recorded above. Amend on: ADR-057/059 landing (retire the top risk), ADR-051
ratifying (this doc cedes Loom authority back), a Loom model swap, a new `[skills.*]` gate,
or an AoE ingress change. Bump `version`, refresh `verified_commit`
(`git -C /home/devuser/workspace/project rev-parse --short HEAD`), re-verify every
file:line citation touched.

## Estate grounding closeout — 2026-09-04

[ADR-2023](adr/ADR-2023-loom-facade.md) now carries the CP-03 closeout conditions
for backend selection, cache constraints, degradation and served generation.
The stable façade remains the governing entry-point decision. That decision
must not be interpreted as evidence that the agent search/SPARQL path inherits
chat/scaffold evaluation results. The [estate review](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/agent-grounding-and-governance.md)
records current helper-level gaps and the required evidence for closing them.

## Dream acceptance qualification — 2026-09-04

The [self-improvement review](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/self-improvement.md) distinguishes intended evidence gates from the actual service path. Evaluators run before the model emits its patch; their failures become text rather than a deterministic veto. The configured recall band and a witnessed report do not prove a tested candidate. ADR-2024 remains partial and now requires frozen candidate evaluation, typed required-check rejection and restart-safe receipts. The human-merge requirement is preserved.

## Instruction and enforcement qualification — 2026-09-04

ADR-2020/2021 are partial for hard-limit, off-state and frontmatter/context guarantees. Tree-search instructions do not establish a runtime spending limiter; copied skill files remain distinct from package/process gates. The actual lint accepts empty references directories and body-only metadata fields. Require executor and build receipts plus typed/frontmatter/context validation. See the [estate capability review](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/capability-instructions-and-enforcement.md).

## Security gate adoption — 2026-09-05

ADR-2033 makes the visioncraft Security gate executed rather than declared:
deepsec runs in PR mode under `[security.deepsec]`, every run leaves a receipt, and
exit 78 is recorded as SKIPPED. Invariants added: credentials are env-var names only
in the manifest (E072); the gate cannot be enabled without the baked binary (E070);
model routes must pair with a baked harness (E071). The image is not yet rebuilt with
the closure (placeholder `nodeModulesHash`), so activation is staged; the CI job is
label-gated and skips without a secret.

## Remediation — 2026-09-05

ADR-2057 is implemented, narrowing divergence 8: `[skills.podcast_ingest]` (default `true` = shipped behaviour) now wraps `[program:podcast-cron]` in `lib.optionalString`, the `harness`/`precedent` registration blocks read their own `.enabled` via `agentbox-manifest toml-bool`, all three carry honest apply classes in the system-manifest catalogue (60 gate paths, was 57), and `[skills.harness].template_dir` is projected as `HARNESS_TEMPLATE_DIR` instead of being inert — residual: gate-off skips registration but cannot retract a `.mcp.json` entry an earlier boot wrote (no remove-by-name subcommand), and the podcast gate removes the schedule, not the shared binary from the closure, so byte-identical-when-off now holds for runtime trace but not image closure; activation is staged until the next rebuild.

ADR-2061 closes the federation kind-map divergence: the supported-kind list is now ONE versioned artefact, `schema/federation-kinds.json` (19 kinds, artefact 1.0.0), that both translators *derive* from rather than transcribe — `management-api/lib/bc20-provenance-bridge.js:112-127` reads it at require time and VisionClaw `src/uri/mod.rs` embeds the same bytes via `include_str!("../../agentbox/schema/federation-kinds.json")` (the agentbox tree is that checkout's `./agentbox` submodule) — with a paired fixture (50 jest cases here, 7 `cargo test` cases there) asserting both sides agree on crossed-vs-refused and on the target grammar when crossed, verified by flipping `memory` to `crosses: true` in the artefact and watching 3 JS and 4 Rust tests fail; `memory` is a **recorded** refusal (`refusal_class: "deliberate"`, naming the `{domain, slug}` elevation that would unlock it) rather than an absent arm, which is what makes it distinguishable from "not implemented" — residual: only the JS half is CI-gated (`contract-tests.yml` already globs `tests/contract/*.contract.spec.js`), because VisionClaw's `CPU_CRATES` list excludes the `visionclaw-server` crate that owns `src/uri`, so the Rust fixture needs a one-line `ci.yml` addition owned by another lead.

ADR-2068 binds a session-boundary gate to every session class: `[ontology_monitor].enabled` reached only per-profile sessions (`stacks.rs`) while the root session — tmux window 0 and every unattended teammate pane — had neither the `SessionEnd` hook nor its `AGENTBOX_ONTOLOGY_MONITOR` master switch, so the manifest read "on" while the busiest session class never ran the review; the entrypoint now seeds both from the gate and, gate-off, retracts hook and env to the pre-gate bytes (a new byte-identical-when-off surface, tested five ways) — residual: two registration sites still exist and must be changed together, guarded only by the new `config/hooks/README.md` inventory, and activation is staged until the next boot.

ADR-2069 turns an uncatalogued manifest gate key from a WARN into a build failure: at `e070514d8` the check printed 130 uncatalogued boolean keys and exited 0, so a capability could ship without ever appearing in `/v1/system`; `scripts/ci/check-manifest-catalogue.js` now fails on any boolean key that is neither catalogued nor in an explicit BASELINE, and the BASELINE is a ratchet — an entry that has since been catalogued, or is no longer in `agentbox.toml`, also fails, so the list can only shrink — residual: 17 baselined keys are real capabilities still owed a CATALOGUE entry (`ontology_monitor.enabled`, `skills.codeact.enabled`, `toolchains.claude`, `plugins.memory.enabled`, …), printed as a WARN on every run rather than laundered, and closing them means editing `management-api/lib/system-manifest.js`.

ADR-2070 retires divergence 3 as a category error rather than a breach: ADR-045's "one front door" is an **ingress** invariant (`:9096`, NIP-98) and says nothing about **egress** to a LAN model host, so the Loom's two doors are not a violation of it; the raw `:8085` door stays as a deliberate, named, agent-choice/benchmark-only path for raw coding, explicitly not a fallback and never auto-routed on a façade error, with the model-swap contract (consumers hold `:8084`) unchanged as the load-bearing Loom invariant — residual: the constraint is documentary, nothing checks at runtime which base URL a session opened.

ADR-2071 is **proposed, not landed**, and divergences 1 and 6 stay open: routing the nightly dream cycle through the ADR-2041 journal + policy pipeline would today deny the night on its first action, because its SSH/LLM/`git push`/forum side effects classify as `egress`/`mutate` (in `APPROVAL_REQUIRED`) and `action-plane.js` wires no approver — so the record stages journalling (~380 lines, HTTP-only because `local-jsonl` caches the hash-chain head in memory and appends unlocked, making any second writer a chain-forking corrupter) ahead of policing, keeps the engine's fail-open posture explicit, and names a two-character precondition: the pipeline returns `decision: 'deny'` while `action-plane.js:276` and `routes/tasks.js:85` both test `'denied'`, so the first guard anyone adds yields a 500 where a 403 was intended.

- **ADR-2074** (proposed) — the ADR-051 deferred-distillation tools ship as a discrete,
  manifest-gated MCP server (`ontology-distill`) holding the harness signing key, rather than as
  tools on the fail-open `ontology-bridge`; adds the `job` URN kind with a per-kind RFC 8785 JCS
  canonical form. Nothing of D2/D3 exists today, and the contrast it is drawn against no longer
  does either: ADR-2107/ADR-2108 retired `ontology-bridge` outright, so if ADR-2074 is ever taken
  up it needs restating against the `ontomark` CLI rather than against a server that is gone. ADR-2023's "Remaining" is the ORIGIN of this
  gap and is referenced (`see`), not superseded.
- **ADR-2075** (proposed) — the Loom exposes a generation descriptor and the client reports the
  **attested** generation; a configured value that disagrees fails labelled rather than being
  served or relabelled, and the cache keys on the attested id. Preserves the model-swaps-behind-
  the-façade invariant. ADR-2023's "Remaining" is the ORIGIN (`see`).
- **ADR-2077** (proposed) — a procedure ADR closing ADR-2020's outstanding half: the exact
  five-build `nix build .#runtime` sequence, closure identity and runtime trace proved
  separately, gates that cannot pass recorded as named exceptions, and a receipt in
  `docs/estate-closeout/` (the July receipts are frozen under `docs/archive/gap-close-evidence/`). ADR-2020's "Remaining" is the ORIGIN (`see`); ADR-2033
  removed the last blocker by resolving `nodeModulesHash`.
- **ADR-2079** (proposed, option to examine) — Agent of Empires (window 8) as the fleet model
  router's **dispatch plane**, never its decision plane: a Rust routing crate in agentbox holds
  the policy table, per-task-class scorecard and RuVector outcome writer; AoE receives
  `(task, backend)` and runs it, its source tree unpatched. Privacy tier gates before cost
  (nothing personal leaves its tier; `loom-raw` is never a fallback, ADR-2070); Claude Code
  subagents take a model per call (Agent `model` > frontmatter > `CLAUDE_CODE_SUBAGENT_MODEL`
  > main; ADR-2134 amends the earlier "cannot be swapped" premise), but only among Claude
  tiers, so the router's cross-vendor choice at that seam is still "Claude subagent or AoE
  session". Precondition is a research spike (fleet inventory with dated
  tariffs, six to ten task classes, one week routed-vs-default). Consolidates the four
  scattered model-choice mechanisms (`[model_routing.routes]`, `[consultants.<name>].model`,
  seed `model` keys, the regex prompt-routing hook). PRD-005 is the ORIGIN (`see`).
- **ADR-2080** (accepted, partial, staged) — Phase 0 of ADR-2079 landed as a *dedicated AoE
  session* rather than a router inside AoE: `config/model-router/console.mjs` embeds each task
  offline with the closure's `@huggingface/transformers`, calls ruflo's `ModelRouter.route(task,
  embedding)` so `@metaharness/router`'s KRR fires, executes through OpenRouter and writes a
  labelled receipt + bandit outcome + trajectory row. Vendored because the `@claude-flow/cli`
  tarball omits `assets/model-router/` and ruflo's task-embedder imports a package the closure
  lacks (`config/model-router/artefacts.json` is the one pinned source; `flake.nix` bakes it,
  `scripts/model-router-fetch.sh` fills the fallback). Gate `[model_routing.neural]` (rebuild
  class); `AGENTBOX_MODEL_ROUTER_*` only — never `CLAUDE_FLOW_ROUTER_*` globally; privacy tier
  pinned `public`; egress switch honoured. Fallback path measured live; baked path staged.

## Typed-decision sovereignty — 2026-09-20

ADR-2094 records the decision to answer the estate's typed decisions locally behind a
capacity-adapting façade (Sovereign System One), and PRD-023/DDD-021 carry the product case
and the domain model. Three things are deliberately *not* claimed by that record. The gate
is off, so ADR-2090's accepted routing egress and ADR-2093's widened compaction egress stay
in force unchanged for every consumer still pointing at the cloud — this work removes the
need to egress, it does not retract the permission. The ADR-2089 baseline (90% soft
accuracy, p50 1.1 s, $0.00063/route) was measured on a prompt the local engine cannot
receive, so the façade is measured *after* shortlisting and windowing: a different
experiment on the same task, and the `sso` declaration is what makes a shortfall
attributable to the adaptation rather than the engine. Both upstream repositories are days
old with self-reported benchmarks, and the estate's GPUs are Ada rather than the Blackwell
the C++ runtime was tested on, so every number that governs a decision is re-measured here.
`activation_status` stays `inactive` until a booted, measured run exists. The engine itself
is the swappable half and is named nowhere in the invariants: laya holds the slot because it
is the only open-weights model answering all three primitives natively, and a candidate
cross-encoder path (`AlexWortega/openjev`, which implements no System One primitive) is
recorded in ADR-2094 *Alternatives considered* as exactly what the façade exists to permit —
selected, if ever, by a `system-one-eval` run and never by a model card. The
security-relevant half of the record is the `backendLocal` invariant above; it lands last
and separately, because it is the only change in the programme that can weaken an existing
control.

## Settlement authority — PROPOSED, 2026-09-21

**`decision_status: proposed`. Nothing here is built, and the gap this section exists to close is
live today.** Verified 2026-09-21: `agentbox.toml [skills.authority.classes]` declares
`payment_settlement = "zero-tolerance"` with `verifiability = inspectable` and `stakes = critical`,
and the Invariants above already require a zero-tolerance action to block on a signed 31402 to
31403 round trip, journal every deny as a hash-chained `authority.deny` and mirror the outcome to
the approving human (ADR-2087). But `management-api/routes/payments.js` never requires
`lib/authority.js` (only `broker-bridge.js` and `llm-marketplace.js` do), so **the class currently
gates nothing**. ADR-2100 closes that; ADR-2097 and ADR-2103 carry the rail and the mainnet gate.

The invariants below join [Invariants](#invariants-must-not-silently-change) verbatim on
ratification of [PRD-024](proposals/sovereign-settlement.md). Until then they are candidates and no
gate, test or review may cite them as binding.

- **PROPOSED — every settlement passes the gate, from the first commit (ADR-2100 D1).** Every chain
  spend, peg-out, child-chain funding and bridge redemption passes `lib/authority.js` under
  `payment_settlement`: emit a kind-31402 carrying the task-property triple
  (`management-api/lib/task-properties.js:172`), block on a signed kind-31403 above
  `[payments.consumer].approval_threshold_sats`, journal every deny through
  `management-api/lib/authority.js:213`, and mirror the outcome via
  `governance-receipt-publisher.js`. This applies to `/v1/wallet/*` and `/v1/chain/*` from their
  first commit and is retrofitted onto `/v1/pay/*`. **No new governance mechanism is added; the
  existing one is called.**
- **PROPOSED — deterministic policy is the only authoriser, and the budget is durable (ADR-2100 D2).**
  `middleware/spend-policy.js` keeps `max_sats_per_call`, `daily_budget_sats`, the origin allowlist
  and the approval threshold. A model may *request* a spend and can never *authorise* one above
  policy. The daily budget stops living in process memory (`spend-policy.js:36-39`, reset on every
  restart) and becomes durable through the existing `memory` adapter slot, on the ADR-2085
  precedent of consuming a slot rather than adding one; the privacy filter (ADR-2036) classifies
  the financial state it carries. Thresholds are per asset with a per-principal multiplier, because
  one global sats figure is wrong for a wrapped USD asset (D6).
- **PROPOSED — settlement fails closed (ADR-2100 D3).** `COST_GATE_FAIL_CLOSED` is forced true on
  any chain-settling path: "backend unreachable" never means "assume unspent". The fail-open
  default at `middleware/cost-gate.js:67-70` remains acceptable only for the legacy sats
  micro-debit and is retired with it.
- **PROPOSED — every outcome mints a receipt, including denied and failed (ADR-2100 D4).** Through
  `lib/uris.js` (`receipt-minter.js` OUTCOMES), appended to the ADR-039 hash-chained events log.
  The audit trail has no gaps, which is the discipline the buy-side already keeps.
- **PROPOSED — spend authorisation counts authorising principals, never accounts (ADR-2100 D5).**
  `sidestr-wallet` takes `colloquy-core` as a library dependency (ADR-2086): an operator's fifty
  agents are one voice, and an unregistered pubkey is dropped rather than self-authorising.
  Authorisation is frozen to a point-in-time receipt, so a later revocation never un-confirms a
  settled spend.
- **PROPOSED — the P21 gate is a build and deploy gate, and its receipt is bound on-seal
  (ADR-2103 D4).** A chain document whose `parent` is a mainnet variant, or whose `currencyPin` is
  `btc`, or whose `cashOut` is enabled, cannot be sealed unless a signed kind-31403 approval from
  the owner and legal principals exists and **its event id is written into the document as
  `p21Receipt` before `genesisHash` is computed**. A CI check fails the build if a mainnet chain
  document exists without a resolvable receipt, and the node refuses to open one. The faucet (kind
  23501) is compiled out for mainnet variants, and `cash_out = false` with the bridge disabled are
  the defaults. Host ADR-124 §7 specified this containment as an on-seal commitment and none of it
  was built; this makes it a property of the chain document rather than a flag.
- **PROPOSED — the rail is fixture-gated, not an extension point (ADR-2097).** `pay402.js` gains a
  fourth scheme, `sidestr`, as a revision of legacy ADR-032 D2 rather than a runtime extension
  point: detection shape frozen and fixtured in `tests/contract/pay402/` as captured bytes,
  immutable once landed (ADR-032 D4), `payable: true` only when `CONSUMER_ENABLED` and
  `[sidechain]` both hold. `x402` and `l402` keep classifying and stay `payable: false`;
  `unknown` remains terminal and unpayable. **Lightning-first (legacy ADR-032 D5, PRD-015 C10) is
  superseded**: NWC, NIP-47 and the L402 payable path are not built, and Lightning may return only
  as a bridge on-ramp into a chain, never as the planned rail. The `[llm_marketplace]` barter
  economy (kinds 38300 to 38305) stays independent: a grant is not a spend, and the marketplace
  does not settle on the chain.
- **PROPOSED — vocabulary: anchor, not seal (ADR-2099 D6).** Until `AnchorConfirmer` is green
  against `sidestr-node`, the words for this construction are **anchor**, **peg**, **claim** and
  **marker**. "Single-use seal" is not used in code, documents or interfaces, and a vocabulary lint
  enforces it (host ADR-124 §2.3 forbids the phrase until a spent-exactly-once check exists).

**What ratification has to show, because the absence is the point.** The proof that the gap is shut
is a test that does not exist today: a spend above threshold blocks on a signed 31403, and a
refusal journals `authority.deny`. Alongside it,
`grep -n "require('../lib/authority')" management-api/routes/payments.js` must be non-empty, the
daily budget must survive `supervisorctl restart management-api`, and a chain-settling call with
`sidestr-node` stopped must be refused rather than waved through.

## Diagram model routing — 2026-10-05

ADR-2130 (accepted; implementation `partial`, routing activation `inactive`) records the owner's decision
from sealmap DESIGN §6. Diagram skills name `[model_routing]` activities and never name model
ids. Deterministic steps (extraction, symbol to line, staleness, pack) are **T0** in `sealmap`
and cost zero tokens. Four activities are added: `diagram-polish` (T1, `loom:qwen4-35b-a3b` or
Claude Haiku), `diagram-narrative` (T2, Sonnet), `diagram-synthesis` (T3, Opus, with T4 Fable as
its rung) and `seal-review` (T3 cross-family, `zai:glm-5.3` for Claude-authored work, with T4
on a contract-class disagreement). The escalation triggers are checked by the skill; the
grammar names only the next rung. Two hosts are added. **`loom`** is the Ontology Loom façade
(`${LOOM_BASE_URL}`, the `:8084` door, or the sidecar `http://loom:8080`): OpenAI-compatible,
keyless, LAN, with `{"loom_options":{"scaffold":false}}` for non-ontology subjects. **`zai`**
is GLM on Z.AI's Anthropic Messages API (`[providers.zai]`, `[consultants.zai]`): metered, on
the egress path ADR-2053 names. Tiers are lowered one step at a time while accuracy holds within
0.03, and each step is confirmed on held-out data. De-escalation is sticky per corpus in
`docs/diagrams/.tiers.json`, and seal review is always a different family from the author.
`sealmap-review` reaches Gemini 3.8 Flash directly with `GEMINI_API_KEY` from `.env`. It is a
review transport outside `[model_routing]` and is not a `seal-review` substitute.

**Scheduled review (ADR-2131).** With `[diagram_review].enabled` (shipped on, rebuild-class; corpus repos auto-discovered, never named in the manifest) `[program:diagram-review-cron]` runs GLM triage and a GLM review of each configured corpus, and the cross-vendor Codex audit, one area-shard at a time, only when `audit_min_interval_days`, `audit_min_changed_topics` (or a high-severity GLM finding) and `audit_monthly_usd` all allow it. Each run, refusals included, is a line in `docs/diagrams/review-ledger.jsonl`; findings are unverified hypotheses in `docs/review/`. Detail: `skills/sealmap-review/references/cadence.md`.

**Landed 2026-10-31 (agentbox side).** `routing.rs` admits `claude|codex|loom|zai` as start and rung,
`host_provider` has explicit arms (`loom` and `zai` retain unconstructible labels,
so both are skipped by the agentic-qe projection rather than mislabelled as a
cloud provider), the schema
accepts the four activities, and `agentbox.toml` carries them with the live Claude ids. Tests:
`the_four_diagram_routes_parse_as_start_and_as_rung`, `host_provider_has_an_explicit_arm_for_every_admitted_host`,
`a_zai_route_is_never_projected_as_an_agent_override` and a parse of the shipped manifest.
**Sealmap boundary (2026-11-03):** the standalone tool already ships same-family
seal refusal and a strict tiers reader in 0.3.0. Manifest-route execution and
measured descent remain unimplemented, so tiers are soft defaults. Agentbox's
review transport consumes its deterministic evidence-receipt CLI without adding
a second validator. Completed comparable packs and recognised different model
families are required for agreement credit; this remains a ranking signal.
Incomplete replies and unresolved triage stay visible. Corrupt budget evidence
refuses paid audits. Source-bearing triage prompts live under gitignored
`.diagram-review/triage`, with hashes and paths in the ledger. The two
rules (activities rather than ids, and cross-family seal review) move into *Invariants* when that
lands.


## Proposed shared ontology workspace extension — 2026-10-11

[Shared workspace proposal](adr/ADR-2136-pin-the-shared-ontology-toolchain.md) is proposed, unimplemented and inactive. Align the immutable corpus CLI and optional existing-vault automation with a released shared ontology toolchain; preserve proposal guards and manifest path authority. Existing accepted invariants and running behaviour are unchanged. OCR and document ingestion are outside this scope.


System One consumer activation is staged under ADR-2155: explicit manifest
switches reach services before launch, with a separate keyless local route for
private data. See `docs/reference/system-one-activation.md` in the Agentbox
repository for rebuild requirements and the remaining deployment prerequisites.
