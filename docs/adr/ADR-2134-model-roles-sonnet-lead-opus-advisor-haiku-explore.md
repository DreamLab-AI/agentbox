---
id: ADR-2134
title: Model roles — Sonnet leads, an Opus advisor is on call, search fans out to Haiku
date: 2026-10-09
decision_status: accepted
implementation_status: complete
activation_status: live
supersedes: []
superseded_by: []
verified_commit: 2ebc3859c77fce7996eb584d78a2b89c286d72c2
verified_paths: [services/agentbox-manifest/src/permissions.rs, agents/Explore.md, scripts/bake-ruflo-console.sh]
owner: jjohare
review_trigger: a Claude Code release that changes advisor pairing rules, or the ADR-2135 shadow log showing a subagent-model policy that beats this one; root ~/.claude/settings.json observed at `model: sonnet` straight after a boot (activation → live)
repo: agentbox
evidence_class: source+runtime+deployment
acceptance_boundary: Activation witnessed 2026-12-03 after a fresh boot of image sha256 df8bbf51 - settings.json written 14 s after container start carries model sonnet, effortLevel high, advisorModel opus, matching [claude_code]; Explore is on haiku. Routing quality and resumed sessions (which keep their last model) are not covered.
---

# ADR-2134 — Model roles: Sonnet leads, an Opus advisor is on call, search fans out to Haiku

## Activation witness — 2026-12-03

Observed read-only after the rebuild: image `sha256:df8bbf51…`, container started 2026-12-03T11:22:13Z. `~/.claude/settings.json` was last written at 11:22:27Z, 14 seconds into the boot, and carries `model: sonnet`, `effortLevel: high` and `advisorModel: opus`. Those match the baked manifest's `[claude_code]` `model = "sonnet"`, `effort = "high"` and `advisor_model = "opus"`. `~/.claude/agents/Explore.md` links to `/opt/agentbox/agents/Explore.md`, `model: haiku`. This discharges the 2026-12-02 review below, which could not witness the boot projection of `model`. Not claimed: how well the roles route work. A session's own `/model` switch still rewrites `settings.json` until the next boot, and a resumed session keeps the model it last used: on 2026-12-03 no `claude` process carried `--model` and `ANTHROPIC_MODEL` was empty, yet the resumed operator session ran Opus while the projection read Sonnet. `verified_commit` is unchanged; this is runtime evidence, not a source re-verification.

## Activation review — 2026-12-02

The baked manifest projects `[claude_code]` model `sonnet`, effort `high` and advisor `opus`. `effortLevel` and `advisorModel` match in `~/.claude/settings.json`, and `Explore.md` is on Haiku. `model` currently reads `fable` because an in-session model switch rewrote `settings.json` at 22:03 on 2026-12-02. The boot projection of `model` cannot be witnessed until the next boot, so the record stays staged. Evidence: [`docs/estate-closeout/2026-12-02/activation.md`](../estate-closeout/2026-12-02/activation.md).


## Scoped source verification — 2026-11-20

Reviewed the governed-path delta through `2ebc3859c77fce7996eb584d78a2b89c286d72c2` against the
[core-tool and browser source review](../estate-closeout/2026-11-20/core-tools-and-browser-source-review.md).
The change is limited to pinned tool packaging, the existing MetaHarness gate's
offline CLI, descriptive schema/catalogue text, bounded System-pane startup,
and honest classification of existing credentials. It changes no adapter,
listener, role authority, model policy or retrieval geometry. Existing decision,
implementation and activation axes and unrelated acceptance limits remain;
this is not a new whole-record runtime or role-isolation rehearsal.


## Amendment — portable quality method, 2026-11-03

VisionCraft replaces build-with-quality (ADR-2165). The portable method selects
independence against the actual producer family; it does not hard-code a Claude
producer. Agentbox's configured same-family advisor remains advisory and cannot
satisfy an independent-audit requirement. This updates the consuming method,
not the host's model-role settings or their activation status.


## Re-verification — 2026-10-30

The governed Rust files changed only through `c3a370c60` formatting. Reformatting
the previous sources reproduced the current bytes; the governed state before
that formatting commit matches this record's previous verification. Existing
claims and activation status are unchanged; this is not new runtime acceptance.

## Context
Claude Code's advisor tool (`advisorModel`, `--advisor`, `/advisor`; code.claude.com/docs/en/advisor) lets the main model consult a stronger one at decision points. The advisor must rank at or above the main model. Nothing in agentbox chose the Claude model: `model`/`effortLevel` were hand-set, ruflo's TinyDancer tiers label `agent_spawn` records that never become Claude Code subagents, `[model_routing.routes]` feeds only agentic-qe, and the ruflo-mods keyword route injected a dead `coder` recommendation every turn. A circulated "`--subagents haiku`" flag and "3× dispatcher pool" do not exist.

## Decision
- `[claude_code]` gains `model`, `effort` and `advisor_model`, reconciled every boot by `agentbox-manifest permissions-project` into the root settings and every profile whose settings carry no `env.ANTHROPIC_BASE_URL` (gateway profiles pin their own model and cannot reach the Anthropic-only advisor). A key removed from the manifest is retracted only while settings still hold the value boot wrote; `advisor_model = "off"` removes it. Running value: Sonnet, high effort, Opus advisor.
- Search subagents run on Haiku through `agents/Explore.md` (overrides the built-in by name). `CLAUDE_CODE_SUBAGENT_MODEL` is never set globally: it would also downgrade general-purpose and the `model: inherit` engineers.
- Advisor checkpoints are instructions in the Claude-only tier (`config/instructions/workspace.claude.md`): before a multi-file plan locks, after the same failure twice, before declaring done or committing. ADR-2135 nudges them mechanically.
- VisionCraft (formerly build-with-quality) treats the advisor as a same-family second opinion; the EDD evidence auditor must be independent of the actual producer family. Ruflo is coordination state, not a model router.
- ruflo-mods' prompt route is off by default (bake-time `routeTasks` option).

## Consequences
Advisor calls bill a full-transcript Opus read each; the saving relies on a Sonnet main. Operators who hand-set `/model` see it re-pinned at boot; remove the key to hand control back. GOVERNANCE-capabilities' "subagent models cannot be swapped" invariant is corrected: per-invocation `model` and frontmatter both choose.

## Verification
`cargo test --bin agentbox-manifest permissions` (7 pass); `node scripts/agentbox-config-validate.js agentbox.toml` accepts, a bad `advisor_model` is rejected; `bash tests/config/agent-reconcile.test.sh` 45/45; `node --test tests/config/ruflo-console.test.mjs` 17 pass; a bake over the real ruflo-mods tree changes exactly three lines; dry-run projection skipped openrouter and zai.


## Re-verification — 2026-10-21

Ruflo console/mods/swarm versions match the v3.57.0 source; the routeTasks-off patch retains the upstream advisory continuation. All 18 plugin bake/registration tests pass against the real pinned tree. Factrail and Jev entries are unchanged. Manifest validation, the 95 catalogue gates, 45 agent-reconciliation checks and 25 role-supervisor checks pass. This is source verification; image activation and live checks remain separate deployment evidence.

Re-verified 2026-10-23 at `951ada931e235ad45b61b2bef90b7e5c76f8d76c`: of the governed paths only `scripts/bake-ruflo-console.sh` moved since the previous stamp (3 added comment lines on the staged plugin/CLI split; `git diff 16139219..HEAD`); `permissions.rs` and `agents/Explore.md` have no diff. The bake script still carries the `routeTasks` option defaulting to false (`:73-80`). In a detached worktree at HEAD: `cargo test --bin agentbox-manifest permissions` 7 passed; `node --test tests/config/ruflo-console.test.mjs` 17 pass, 0 fail, 1 skipped; `bash tests/config/agent-reconcile.test.sh` 45 passed, 0 failed. `agentbox.toml` keeps `model = "sonnet"` and `advisor_model = "opus"`; the pin is Claude Code 2.1.309, above the 2.1.293 advisor floor. **Correction to the 2026-10-21 note above:** "versions match the v3.57.0 source" no longer holds; the plugin source is the 3.60.0 branch commit `856de8f3` (console 0.45.0) while the npm runtime stays 3.57.0. The decision does not depend on either number. I did not re-run `agentbox-config-validate.js` (the worktree lacked node modules), so the bad-`advisor_model` rejection is carried from the original verification.
