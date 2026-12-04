---
id: ADR-2107
title: No MCP inside the estate for the corpus; agents use the vault CLI
date: 2026-09-22
decision_status: accepted
implementation_status: complete
activation_status: live
supersedes: []
superseded_by: []
verified_commit: b94578f752f5d8938b652bfa54176dc3b2d602e7
verified_paths: [skills/ontology-augment, skills/podcast-knowledge-ingest, agents/ontology-curator.md, mcp/mcp.json, agentbox.toml, AGENTS.md]
owner: jjohare
review_trigger: a request to register any MCP server that reads or writes visionGraph, the ADR-140 /mcp plane reaching the deployed Loom, or the first `vault` subcommand an agent cannot express
repo: agentbox
domain: BASELINE-container
lineage: ADR-2104 (a crate is the control surface, an MCP server a disposable adapter), ADR-112 (budget-bounded fail-open grounding), ADR-2028 ([vault] path authority), VisionFlow PRD-sovereign-corpus Q10/Q11
evidence_class: source+test+runtime+deployment
acceptance_boundary: ontomark and vault --help verb checks at 3e3e09b1d, a grep for stale vault verbs returning nothing, 95 + 24 node tests passing, skills lint clean. Live image behaviour is not verified; the Loom /mcp plane on the deployed Loom was observed once on 2026-10-30 (park-2026-10-30.md:182) and not re-verified on 2026-10-31; the running image predates the re-point until the owner rebuilds Activation witnessed 2026-12-02 in image sha256:6aae0777… (contents = main 0fd2b5c6c), container started 2026-12-01T10:07:09Z; any pending-rebuild clause above is discharged by it (see the Activation witness section).
---

# ADR-2107 — No MCP inside the estate for the corpus; agents use the vault CLI

## Scoped source check — 2026-12-04

Reviewed at `63a09c29de3172b85a9eb6f3ccd6d1a5df717ae3`. Among governed paths only AGENTS.md changes: the baked
skill count becomes 127 (ADR-2230). The corpus CLI rule, vault path authority,
MCP registry and ontology/podcast skills are unchanged; skill lint and the
skill-count check pass. This count-only review claims no new corpus behaviour.

## Scoped manifest re-verification — 2026-12-03

Compared with `263a41bce`, the parsed manifest changes only
`memory_learning.aggregate_sweep` and `pattern_distillation` from true to false
for the owner-approved ADR-2228 maintenance pause. All other manifest values
are identical; this record's mechanism and existing acceptance/activation claims
are unchanged. Schema validation and the temporary maintenance/endpoint/backfill
guards pass. This is source-scope evidence, not a new runtime acceptance event.

## Activation witness — 2026-12-02

Observed read-only in the running image `sha256:6aae0777…` (contents = main `0fd2b5c6c`), container started 2026-12-01T10:07:09Z: `vault 0.1.0` is on PATH, and no ontology MCP entry is registered. Not claimed: The Loom `/mcp` plane was not re-observed. `verified_commit` is unchanged; this is runtime evidence, not a source re-verification. Probe and verbatim output: [`docs/estate-closeout/2026-12-02/activation.md`](../estate-closeout/2026-12-02/activation.md).

## Scoped faucet-asset verification — 2026-12-01

Reviewed the governed delta through `1ec021d9a73993a51e12b4db891256e1487061a6`: `agentbox.toml`. `[sidechain.<name>]` gains `faucet_asset` and `faucet_units`, projected as `SIDESTR_FAUCET_ASSET` / `SIDESTR_FAUCET_UNITS` into that chain's faucet program, and `sidestr:dreamlab-txbt4` now grants BLAKES7 beside its sats. Nothing this record governs (No MCP inside the estate for the corpus; agents use the vault CLI) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped forum-v2 relay verification — 2026-12-01

Reviewed the governed delta through `9588fda5997abaf3224c73428852fa9c5860b363`: `agentbox.toml`. The change repoints every forum consumer from the retired v1 workers to the v2 workers (`forum_relay_url`, `forum_auth_api`, the governance and poker relay values, code defaults, identity-port relay allow-lists), adds the `check-no-v1-forum-endpoints` invariant and corrects the JunkieJarvis start-up log's brain label. Nothing this record governs (ADR-2107 — No MCP inside the estate for the corpus; agents use the vault CLI) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped source and deployment checks — 2026-11-29

Reviewed the governed-path delta through `7b610b630f256ae673c3d950d04690781fdcdd2a`: `agentbox.toml`.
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

## Scoped re-verification — 2026-11-22

Reviewed the podcast skill, promotion reference, shell gate, submitter and tests
through `8482214befe8ee2f40cd35e422ac43c78e392a7c`. The submitter still calls
`ontomark find` and `vault propose --level content --diff`; no corpus MCP or
direct curated-page edit is added. It now proposes the stored judged page
only after a target-hash check, and stale dossiers remain retryable instead
of being banked as blockers. Eleven JavaScript tests and 182 offline Rust
tests pass. The existing staged status and live Loom acceptance limits remain;
no production corpus write or paid model call was executed. See ADR-2213.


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


## Scoped source check — 2026-11-15

Reviewed at `c9f8ba2676af10d55096d026301817688c3bc64c`. Among governed
paths, only AGENTS.md changes: the baked skill count becomes 125. The corpus CLI
rule, vault path authority, MCP registry and ontology/podcast skills are
unchanged. Agent reconciliation (45), instruction layers (12), boot projection
(13), skill lint and skill-count checks pass. This count-only review preserves
the existing staged activation and acceptance boundary; it claims no new corpus
write or runtime acceptance.

## Scoped source check — 2026-11-14

Reviewed at `18315de55b9be6f8fdaed6e9f33b6ad26da1cf4f`. The diff since 2c4b365b4 changes only AGENTS.md and agentbox.toml among this record's governed paths. It documents sidecar-first QGIS, retires AoE wording, adds paper-orchestra to the skill count and introduces memory-accounting/provider switches. It adds no corpus MCP registration or corpus writer; the vault configuration and governed ontology skills are unchanged. Skill lint and the retired-corpus-path gate pass. Existing staged activation and the separate live Loom acceptance boundary remain.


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

The ontology skill adds deterministic lexical `ontomark ground` guidance: unknown
is not false, ambiguous terms require clarification, and a missing command is
reported unavailable. It reads only the knowledge vault; governed writes and
generation-aware ontology-augment output remain unchanged. Grounding tests:
125 pass. Shared manifest additions gate SuperSplat; corpus paths are unchanged.
Runtime acceptance and all existing status limitations remain separate.

> Current amendment (2026-10-31, below): the corpus CLI is `ontomark`; `vault` keeps `propose` and `panel publish`.

## Context

The estate had one corpus and four doors that disagreed about its size: raw disk
said 8,433 classes, the Loom's bundle 8,146, VisionClaw's live parse 4,167, and
`ontology-bridge` silently read the raw disk after its VisionClaw URL died.
Nobody could say which number was right.

`ontology-bridge` was the agent-facing door. It cost a registration, a Node
process, twelve tool schemas in every session's context window, and a
VisionClaw round-trip — to deliver reads that are file access. ADR-2104 already
found that MCP hides failure: that bridge answered from a fallback for weeks
without any caller noticing the backend was gone.

EvoOntology measured −15.0 for static context injection against +20.0 for
exposing tools the agent drives. The lesson is about agency, not transport: a
door an agent can drive beats a context it is handed. A CLI is such a door.

## Decision

**No MCP server inside the estate fronts the sovereign corpus.** Agents reach it
two ways, both from Bash:

1. **`vault`** — the CLI (VisionClaw `crates/vault`, contract C2) for everything
   the corpus itself can answer: `find`, `retrieve`, `tree`, `validate`,
   `propose`, `edit --expect`, `gate`, `conflicts`, `build`.
2. **The Loom over HTTP** — `http://192.168.2.132:8084` for everything that
   needs the reasoned closure: `POST /loom/sparql`, `GET /health`, and the
   `/mcp` JSON-RPC plane for `loom.neighbours` / `loom.paths`.

The Loom's `/mcp` remains, as the **external-host** door. Reaching it with curl
is not a breach of this ADR: what is banned is an MCP *server registered in the
estate* — a process, a registration, a tool grant and a per-session context cost.
A JSON body on a LAN URL has none of those.

`ontology-augment`, `podcast-knowledge-ingest`, `podcast-bulk-ingest`,
`ontology-core`, `ontology-enrich`, `web-summary` and the `ontology-curator`
agent are rewritten against those two doors. `ontology-curator`'s tool grant becomes
`Read, Bash`. IWE is a source of ideas (`--expect` blast radius), never a
dependency.

ADR-112's contract is preserved and relocated, not weakened: the budget now
lives in the **arguments** (`--max-documents`, per-edge `--expand` depths) rather
than a server-side tier table, and fail-open is the wrapper degrading a Loom
failure to a marked-empty result with exit 0.

## Consequences

**Easier.** One implementation parses the corpus, so the four-way class-count
disagreement cannot recur by construction. Reads cost no session context.
`vault validate` and `vault gate` run in CI the same way an agent runs them —
the agent's door and the build's door are one binary.

**Harder.** An agent must compose Bash rather than call a typed tool, and must
now know *which* authority it asked: `vault` reads the working tree this instant,
the Loom serves a promoted generation that may be weeks old. Skill prose carries
that distinction explicitly because getting it wrong yields a confidently wrong
answer, which is worse than an error.

**Forbidden.** Registering any MCP server that reads or writes visionGraph.
Re-adding `ontology_axiom_add` in any form: axioms fall out of `vault build`
from frontmatter, they are not hand-added. A *second* CLI over the same corpus
is forbidden too, which is why `ontology-local.cjs` went with the bridge
(ADR-2108): the rule is one implementation, not one transport.

**One deliberate non-change.** `skills/system-one/references/data-boundary.md`
still says "the private Logseq graph", and that is correct: the owner's
`personal-context-portfolio` is a real Logseq graph and is not the corpus. A
`grep -ri logseq` residue sweep must not "fix" it, so the line now says so.

**Measured gap, 2026-09-22.** The generation deployed on `:8084` answers `/mcp`
with 404 — the plane is ADR-140 work that has not shipped (WS-H owns the
deploy). Until it does, `neighbours` falls back to `vault tree` (asserted edges
only, announced on stderr) and `paths` refuses outright rather than passing a
walk over asserted wikilinks off as a shortest path in the reasoned graph.
Refusing was chosen over a plausible-looking substitute: the two are different
answers, and nothing downstream could tell them apart.

**Follow-on.** WS-F rewires `handleGovernanceDecision` onto `vault edit`; the
management API's KG-elevation route still posts to VisionClaw's
`/api/ontology-agent/propose` and is the last non-`vault` propose path in this
repo (see ADR-2108).

## Verification

`implementation_status: partial` — the prose, skills, agent and registrations are
done in this repo; the binary they call is WS-C's and not yet built, and the
`/mcp` plane is not yet deployed.

`verified_commit` names the tree this work was written against (4fb44b789fa5); the
work itself is uncommitted, so `verified_paths` is left EMPTY and the staleness
gate stays inert. **In the landing commit, set `verified_paths` to
`[skills/ontology-augment, skills/podcast-knowledge-ingest, agents/ontology-curator.md, mcp/mcp.json, agentbox.toml]` and bump `verified_commit` to that commit.** Arming it now would
fire a false STALE on the commit that lands the change.

Established by:

- `grep -rn "ontology-bridge" skills/ agents/ mcp/ config/ flake.nix agentbox.toml`
  returns only retirement notes and ADR references.
- `bash skills/lint-skills.sh --check` → clean (127 skills, 0 warnings).
- `node skills/gen-routing-table.mjs` regenerated; the router no longer claims an
  MCP dependency for `ontology-augment`.
- `skills/ontology-augment/scripts/ontology-augment.sh` exercised against a stub
  `vault` on PATH (all subcommands) **and** the live Loom: `/health` and
  `/loom/sparql` returned real data; `/mcp` returned 404 and the documented
  fallbacks fired.

## Amendment — 2026-10-31: the corpus CLI is `ontomark`

Today's commits: `2d49681bf` (management API), `b7a1d0955` (ontology-augment), `f4beec643` (skills and docs), `7aa9365d4` (path tiers), `6aaf3bb46` (podcast submitter), `eff6c29c1`, `4a07fbfb3` (ontomark v0.6.1 pin). Owner decision 2026-10-31 (Ontomark DEPRECATION §14): `ontomark` is the one corpus CLI; `vault` keeps only the governance transport, `propose` and `panel publish`, per Ontomark ADR-OM-005 decisions 5-6.

The decision stands: no MCP server inside the estate fronts the corpus, and agents reach it from Bash. The CLI named in Decision 1 is now `ontomark` for `find`, `retrieve`, `tree`, `edit`, `create`, `apply`, `validate`, `gate`, `conflicts` and `build`; `vault` remains for `propose` and `panel publish` only. Skills, `agents/ontology-curator.md`, `AGENTS.md` and the management API call `ontomark` (`f4beec643`, `2d49681bf`). `ontology-augment.sh` has no `vault` fallback (`b7a1d0955`), and its `neighbours` fallback when the Loom does not answer is `ontomark tree`. Read every `vault <verb>` above as `ontomark <verb>` except `propose`. No `verified_paths` are armed on this record, so the ledger gate did not flag it; this note is the re-verification.

## Close-out 2026-10-31

Status moves to `accepted / complete / staged`. The two gaps named at the 2026-10-30 park are closed: the binary exists (`vault` and `ontomark` are baked) and the Loom `/mcp` plane lists `loom.neighbours` / `loom.paths` (observed 2026-10-30, park-2026-10-30.md:182). The park's remaining item, that `agents/ontology-curator.md` and `AGENTS.md` still taught `vault find/retrieve/tree/edit`, had already been fixed by the 2026-10-31 amendment (`f4beec643`); this pass re-verified it and swept the last residues (`3e3e09b1d`: `runtime-files.md:127`, two stale comments in `ontology-apply.js`).

`verified_paths` is armed with the ADR's prescribed set plus `AGENTS.md`, each confirmed to exist. Activation stays `staged`: the running image predates the re-point until the owner rebuilds.

Executed at `3e3e09b1d` (binaries on PATH: `vault 0.1.0`, `ontomark 0.7.0`):

- `ontomark --help` lists `find retrieve tree edit create apply validate gate conflicts build repair`; `vault --help` lists `validate propose rank panel gate conflicts build certify repair` and ends `Moved: find, retrieve, tree, edit, create and apply now live in the ontomark CLI`. The curator's examples (`ontomark find|retrieve|tree|validate|conflicts`, `ontomark edit --expect`, `vault propose`, `vault panel publish`) each name a verb that binary has.
- `grep -rnE "\bvault (find|retrieve|tree|edit|create|apply)"` over `agents/ skills/ config/ docs/reference/ management-api/ AGENTS.md CLAUDE.md flake.nix lib/` (excluding tests and ADRs) returns nothing.
- `bash skills/lint-skills.sh --check` → `OK — skills estate clean (131 skills, 0 errors)`.
- `node --test management-api/tests/{ontology-apply,ontology-propose-vault,elevation-stage}.test.js` → 95 pass, 0 fail; `node --test tests/contract/governance-flow.spec.js` → 24 pass, 0 fail (the spec uses `node:test`, not jest).

Not re-verified: the live-image behaviour (needs the owner's rebuild) and the `/mcp` plane against the deployed Loom.

Left as is on purpose: the `flake.nix` ontomark note (it omits `apply` from its verb list) and `skills/ontology-augment/references/REFERENCE.md:263` ("`vault` reads the working tree"). Both are governed paths of other ADRs; editing `flake.nix` stales 23 records at once and editing `REFERENCE.md` stales ADR-2028, ADR-2129 and ADR-2140, so they wait for a batch that re-verifies those records. `REFERENCE.md` lines 265–268 are equally stale and are deferred with line 263. Neither teaches an unavailable verb.

Re-verified 2026-10-31 at `2f15c531b02b8f8393d68d29ce3491712bdd862c` (W7 and W8 integration, `adr-sprint/w78`). Governed-path delta since `3e3e09b1d`: `agentbox.toml`: additive only: `state_budget_tokens` on the system_one backend (ADR-2139), `bypass_projects = []` (ADR-2090), the four diagram routes (ADR-2130) and their comments; no `[vault]` or corpus key is touched. Read from the diff and checked against the merged tree's gates (cargo, jest, validator); nothing it changes is a key, table or code path this record decides, so the decision and status axes are unchanged. Re-run: `git diff 3e3e09b1d..2f15c531b -- agentbox.toml`.

## Re-verification — 2026-11-01 (`cc949bb79`)

Governed-path delta since `2f15c531b` is the RuVector Postgres credential custody change (ADR-2164 amendment 2), nothing else:

- `agentbox.toml`: the two `conninfo` URLs drop the `@@RUVECTOR_PG_PASSWORD@@` placeholder password, with their comments.
- `mcp/mcp.json`: `${RUVECTOR_PG_CONNINFO}` env entries become the parts plus the password-file path.

Nothing this record decides is changed; its status axes are unchanged. Re-run: `git diff 2f15c531b..cc949bb79 -- agentbox.toml mcp/mcp.json`.

## Scoped source re-verification — 2026-11-03

Verified source commit `c1b0c700c42596d35a1faba3074b667c1928d8fb`.

Only agentbox.toml changed: the optional direct AQE toolchain is enabled and Deepsec comments name VisionCraft. The [vault] corpus configuration, corpus skills, mcp/mcp.json and ontology-curator registration are unchanged. AQE is a quality-engineering MCP, not a corpus reader/writer; this amendment adds no ontology MCP. Manifest/configuration checks and the enabled/disabled AQE projection cases pass. Existing corpus activation limits remain.

Re-verified 2026-11-10 at `571c0ad43` (PR #45, ADR-2191, the Bend toolchain). Governed-path delta since `e2b49adfc`: `agentbox.toml` gains `[toolchains].bend = true`. Every hunk is an addition. The change adds a gated language toolchain and no listener, published port, mount, volume, supervisor program, secret, identity, model route, vault path, registry entry or Nostr kind, and it alters no existing gate, so what this record decides is not touched. CI on that commit passed the flake evaluation on both architectures, config validation with the TUI round trip, the contract and adapter suites and the custody rehearsal. Re-run: `git diff e2b49adfc..571c0ad43 -- <verified_paths>`.

Re-verified 2026-11-11 at `237178730` (ADR-2192, ADR-2193, ADR-2194 at `04638a618`; ADR-2195 at this commit). Governed-path delta since `571c0ad43`: `AGENTS.md` changes its Skills bullet (the count, and one sentence on `[skills.routing].scope`); `agentbox.toml` gains `[skills.routing] scope = "all"` (ADR-2192) and `cad = false`, `cad_print = false` under `[skills.spatial_and_3d]` (ADR-2195). **Review trigger considered** (an MCP server for the corpus). None is registered. text-to-cad's own `cad-mcp` is deliberately not registered either (ADR-2195), and it has nothing to do with visionGraph. Run on this commit in the container: the configuration jest suites (294 passed), `skill-lint`, `skill-count-check`, the manifest validator, the egress register check, the secret inventory, the crate licensing check, the role-isolation and runtime-contract shell tests, `python-runtime-path` and `cad-launcher`. The flake was NOT evaluated (no Nix in the container) and no image has been built from it. The decision and status axes are unchanged. Re-run: `git diff 571c0ad43..237178730 -- <verified_paths>`.

Re-verified 2026-11-11 at `1e7d1d2b2`. Governed-path delta since `237178730`: `agentbox.toml` only, where `[skills.spatial_and_3d]` `cad` and `cad_print` go from `false` to `true` (ADR-2195, operator's decision) and their comment is reworded. No other key changes. The gated additions this turns on are the ones the previous note describes as gated off: the CAD launcher, wheelhouse and Xvfb in `spatialPackages`, `[program:cad-engine]`, the `/usr/share/fonts` links and, for `cad_print`, OrcaSlicer. None has been evaluated or built. The manifest validator and `tests/config/cad-launcher.test.sh` (35) pass on this commit.

Re-verified 2026-11-11 at `a1d16473e` (skill-estate audit). Governed-path delta since `1e7d1d2b2`: `AGENTS.md` changes the baked skill count from 141 to 136; `agentbox.toml` sets `[system_one.consumers].skill_intent = false` (it doubled each routed turn's input for a blind pick that was never adopted; identical picks on the 86 labelled cases at half the cost) and rewords one comment under `[skills.routing]` (the hook is registered with an 8 s timeout); no other key changes; `skills/ontology-augment/SKILL.md`: a skill audit edit to its own `SKILL.md` or reference (2026-11-11: descriptions sharpened for routing, statuses made honest, stale paths and tool names fixed); `skills/podcast-knowledge-ingest/SKILL.md`: a skill audit edit to its own `SKILL.md` or reference (2026-11-11: descriptions sharpened for routing, statuses made honest, stale paths and tool names fixed). No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint and its self-test, skill-count, routing-table, the manifest validator, the router jest suites (104) and configuration jest (301), corpus and parity tests (the corpus's baked-versus-repo comparison fails in this container until the next rebuild carries the new descriptions; CI has no baked tree and skips it). The decision and status axes are unchanged.

Re-verified 2026-11-11 at `924f4282a` (ADR-2196). Governed-path delta since `a1d16473e`: `AGENTS.md` changes the baked skill count to 124; `agentbox.toml` rewords the `[skills.routing].label_log` comment to record that EXP-B8 is over (the key was already `false`); no key changes; the podcast skill's own files (stale comments corrected, the EXP-B8 crontab block removed, `run-promote.sh` passes `$LOOM_BASE_URL`, two dead setup files deleted, Perplexity claims corrected). No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (124), skill-count, routing-table, the manifest validator, router and configuration jest, the corpus test (its baked-versus-repo comparison fails in-container until the next rebuild), and the agentbox-manifest and podcast-ingest cargo tests. The Nix changes are not evaluated or built. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `0ed05167b` (ADR-2196, removal of the dead `skills.browser.playwright` switch). Governed-path delta since `924f4282a`: `agentbox.toml` removes `[skills.browser].playwright` and its comment (the key was `false` and drove no skill). No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator, manifest catalogue, configuration jest (301), agentbox-manifest cargo tests (235), skill lint (124). The flake edits are two whole-line deletions, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `f475e0b8e` (ADR-2196, removal of the dead `skills.browser.qe_browser` switch). Governed-path delta since `0ed05167b`: `agentbox.toml` removes `[skills.browser].qe_browser`. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator (live and default manifests), manifest catalogue, configuration jest (301), the TUI non-interactive validation (5), agentbox-manifest cargo tests (235). The flake edit is one whole-line deletion, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `2c4b365b4` (ADR-2196, second pass). Governed-path delta since `f475e0b8e`: `AGENTS.md` changes the baked skill count to 123. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (123), skill-count, routing-table, manifest validator and catalogue, configuration jest (301), corpus and parity tests (the baked-versus-repo comparison fails in-container until the rebuild), system-one-eval. arnis's source hash was reproduced independently with scripts/nar-hash.py, which also reproduces the pinned StatCraft hash. The Nix is not evaluated or built. The decision and status axes are unchanged.

## Scoped source check — 2026-11-16

The only change to this record's governed paths since its previous `verified_commit` is `25f751250` (the diagram-review audit leg: `[diagram_review]` keys `gemini_*` renamed `audit_*` with aliases, `producer_family` added, system-manifest and setup-seed text, a supervisor comment; ADR-2131 amendment of the same date). Checked mechanically: nothing else touched these paths in between. The change does not concern this record's decision, and its claims were not otherwise re-read. Decision and status axes are unchanged.

Re-verified 2026-11-17 at 8c895455a: `agentbox.toml` changes only inside `[system_one]` (`backend` `typesafe` to `laya`, `local_only` filled with eighteen consumers); this record makes no claim about it.

## Scoped SystemScape mount review — 2026-11-18

Reviewed at `de01d60a408b9eb057a3b6257aabd9f764671c94`; governed deltas: AGENTS.md.
The reviewed source delta is limited to the read-only SystemScape settings mount
and its boot-time link, plus the 0.4.0 package pin and exact upstream lock.
No published port, credential, identity, role or adapter authority changes.
Package tests (49), hosts-layer checks (8), actual boot-block fixture and
persistent-volume checks passed. Production mount acceptance remains separate;
this scoped review does not re-audit unrelated history or promote status axes.

## Re-verification — 2026-11-20 at `9263a39761c0c69e651e77ec1c91be33f015a1b5`

Governed delta: `AGENTS.md` gains one sentence on the browser sidecar (one fixed 16:9 display, exchange path, DevTools by name; ADR-2207). It adds no corpus MCP registration or writer and does not touch the `ontomark`/`vault` guidance. Claim still true. The Decision is unchanged and no claim of this record is falsified by the ADR-2207 sidecar refresh. Commands run: `git diff de01d60a4..9263a3976 -- skills/ontology-augment skills/podcast-knowledge-ingest agents/ontology-curator.md mcp/mcp.json agentbox.toml AGENTS.md`. Re-run the diff to reproduce.

## Re-verification — 2026-11-20 at `0913d5458837d8c4d1fa4b5b3e52b70e7975cb5a` (closeout branch)

Governed delta: `AGENTS.md`, one table row: the `DreamLab-AI/sidestr-rs` entry gains "status: running, development paused, adoption of its capabilities parked (owner decision 2026-11-16)". It is not about the corpus, and no MCP server for the corpus, corpus writer or `vault`/`ontomark` instruction changed, so the decision and its review trigger are untouched. Run: `git diff 6a73c5a73..0913d5458 -- AGENTS.md` read in full. The decision and status axes are unchanged.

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

## Re-verification — 2026-11-23 (2) at `538c223973ee1aa1fb18a7521b5ea91d3e9535ac`

Governed delta since `469e55367`: `agentbox.toml`. The delta is the poker house seat's optional operator alert (`e59b51980`), plus the seat binary pin (`538c22397`, `lib/poker-citizen.nix`, not a path this record governs). `agentbox.toml` gains one commented-out `# alert_pubkey = ""` line under `[poker_citizen]` (`:2098`); no key or value changes, and lines after `:2095` sit one lower (`role_isolation = false` is now `:2616`, was `:2615`). Every hunk is additive: one optional key under `[poker_citizen]` and `[poker_citizen.<name>]` and one environment projection; the seat opens no listener and adds no program, port, mount, volume or manifest gate. Nothing this record decides (No MCP inside the estate for the corpus; agents use the vault CLI) reads `alert_pubkey` or `POKER_CITIZEN_ALERT_PUBKEY`. Review trigger: not fired.

Judged from `git diff 469e55367..538c22397 -- agentbox.toml`, the hunks read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Re-verification — 2026-11-25 at `baad4cdc100777f84f09edce22698fb9573858b9`

Governed delta since `538c22397`: `agentbox.toml`: one line, `d6b019afb` sets `[features.jev_compaction].cache_warm` from `"compact"` to `"off"` (`:809`), so an idle session is no longer compacted; threshold compaction and `enabled = true` are unchanged; line-count neutral. `skills/podcast-knowledge-ingest`: `SKILL.md` as described under ADR-2028's 2026-11-25 note; `references/pipeline-and-operations.md` drops the pointer to the deleted `weekly_ingest.py` (`d5cd601ee`); `run-promote.sh` also refuses a `podcast-promote` binary without `--adopt-unmarked-pages` (the edit-keeping writer, ADR-2222).

This record keeps the corpus free of MCP inside the estate: agents use the CLIs (`ontomark` for reads, `vault propose` for governed changes). At HEAD the submitter still looks up classes with `ontomark find` and sends `vault propose` (`submit-proposals.mjs:6`, `:32`, `:125`). The skill adds no `mcp__` tool, no ontology-bridge call and no direct curated-page write; `run-promote.sh` adds only a capability check on the binary. Claim still true.

Checked with `git diff 538c22397..baad4cdc1 -- skills/podcast-knowledge-ingest agentbox.toml` read in full, `grep -rnE 'mcp__|ontology-bridge|vault (find|retrieve|tree)'` over the skill (only the historical comment at `submit-proposals.mjs:8`), `bash -n run-promote.sh`, and the submitter tests (11 passed). Citations in earlier sections are as of their own commit and are not renumbered. `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Re-verification — 2026-11-27 at `b8240a223a8d61a1aecd3df139f0636e3a9f42aa`

Governed delta since `baad4cdc1`: `agentbox.toml` only, one line. `b8240a223` sets `[features.jev_compaction].fallback` from `"rules"` to `"summary"` and extends that line's comment (`agentbox.toml:824`): a compaction that cannot get under the trigger now hands over to Claude Code's built-in summary instead of being installed. The same commit repins factrail to 0.1.3 in `lib/factrail.nix`, which is not a governed path of this record. The hunk is line-count neutral, so no `agentbox.toml:NNNN` citation moves.

This record decides: No MCP inside the estate for the corpus; agents use the vault CLI. `fallback` under `[features.jev_compaction]` is read only by the factrail projection in `config/entrypoint-unified.sh`; nothing this record decides reads it, and this record makes no claim about the compaction fallback. Claim still true.

Checked with `git diff baad4cdc1..b8240a223 -- <verified_paths>` (the one hunk above), a search of this record for claims about the compaction `fallback` (none), `scripts/agentbox-config-validate.sh agentbox.toml` (valid, 6 advisory warnings) and `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Scoped derived-writer resume verification — 2026-12-03

Reviewed the governed delta through `19d3a02451c316b3e96424c251f615ed752740f4`: `agentbox.toml`. `[memory_learning].aggregate_sweep` and `pattern_distillation` return from `false` to `true` now that the ADR-2228 vocabulary rewrite is applied, and the comment above them is replaced; no other key changes. Nothing this record governs (ADR-2107 — No MCP inside the estate for the corpus; agents use the vault CLI) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped JunkieJarvis-investigation verification — 2026-12-04

Reviewed the governed delta through `7903ea59bcda09fa6bf8387434bc87baabd5913d`: `agentbox.toml` adds one flat key, `[sovereign_mesh].junkiejarvis_investigate = true`, with its comment, directly after `junkiejarvis_clarify_before_acting`; no other key changes. The key gates the JunkieJarvis problem investigator (ADR-2088 amendment) and fails closed. Nothing this record governs (No MCP inside the estate for the corpus; agents use the vault CLI) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped qwen4 model-id verification — 2026-12-04

Reviewed the governed delta through `9516b9cb30ead73da53f83f4848dd89c1e0d04e3`: `agentbox.toml` changes three model ids from Qwen3.8 names to `qwen4-35b-a3b` (`[skills.ontology.condense].model`, the Loom rung of the `diagram-polish` route, `[poker_coach].model`); no key is added or removed; `skills/podcast-knowledge-ingest/SKILL.md` changes the example `loom_model`; `skills/podcast-knowledge-ingest/podcasts.yaml` changes `loom_model`. The Loom now serves Qwen4-35B-A3B and its façade answers any model name, so these are naming changes behind the model-swap door. Nothing this record governs (No MCP inside the estate for the corpus; agents use the vault CLI) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped source check — 2026-12-04 (ADR-2231)
Reviewed at `b94578f752f5d8938b652bfa54176dc3b2d602e7`. Among governed paths only AGENTS.md changes: the baked
skill count becomes 128. The corpus CLI rule holds and was exercised: the
legal-concept slice was gated with the pinned ontomark and proposed with
`vault propose --dry-run`, not published. The image's baked `vault` 0.1.0
rejects the current visionGraph vocabulary (`working_types`), so a dry run
from inside the container needs the crate built from source until the next
rebuild; this is recorded in ADR-2231.
