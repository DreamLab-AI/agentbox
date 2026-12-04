---
id: ADR-2089
title: Make skill availability a contract field and gate progressive discovery on measurement
date: 2026-09-16
decision_status: accepted
implementation_status: complete
activation_status: live
supersedes: []
superseded_by: []
verified_commit: b94578f752f5d8938b652bfa54176dc3b2d602e7
verified_paths: [skills/lint-skills.mjs, skills/gen-routing-table.mjs, skills/SKILL-DIRECTORY.md, skills/system-one/scripts/route-eval.mjs]
owner: jjohare
review_trigger: the next time a skill is demoted, merged, or added to a cluster that already shows measured overlap
repo: agentbox
---

# ADR-2089 — Make skill availability a contract field and gate progressive discovery on measurement

## Scoped source check — 2026-12-04

Reviewed at `63a09c29de3172b85a9eb6f3ccd6d1a5df717ae3`. Among governed paths only `skills/SKILL-DIRECTORY.md`
changes: `citation-audit` and `uk-legal` join the inventory in a new *Legal and
Document Verification* section, a decision-tree branch [O] and two composition
rows, and the count moves from 125 to 127 (ADR-2230). Neither skill carries a
`status:` field, so both are live by the contract this record set; lint, count
and routing-table checks pass. No routing-accuracy measurement is claimed.

## Scoped source and deployment checks — 2026-11-29

Reviewed the governed-path delta through `7b610b630f256ae673c3d950d04690781fdcdd2a`: `skills/SKILL-DIRECTORY.md`.
Shared composition changes are limited to gated glTF tooling, Home Assistant
manifest/schema/catalogue and custody registration, and four npm CLI pin/lock/hash
tuples. The Home Assistant lifecycle is separate from Agentbox; its rebuild now
keeps the live service and cached layers until a successful build. Existing
Agentbox supervisor, role, adapter, mount, ingress and retrieval policies are
unchanged. Setup/schema, custody, 45 agent-registry checks, 25 supervisor
contracts, OAuth/persistence/ingress tests and Ruflo no-mods/memory guards pass.
The sole skill-directory change expands the existing codebase-video description for journeys and gated delivery. Status/frontmatter and routing implementation are unchanged; skill lint passes. No routing-accuracy measurement is claimed.
Existing decision/status axes and unrelated acceptance limits are retained;
this scoped review does not claim a fresh whole-system rehearsal or a completed
real-codebase video/music acceptance run.

## Scoped source check — 2026-11-15

Reviewed at `c9f8ba2676af10d55096d026301817688c3bc64c`. The only
governed-path delta is the modern-web-guidance inventory row and skill count
124 to 125. Its MCP column agrees with the frontmatter; it remains routing-only.
Skill lint, structural validation, count and generated-table freshness pass.
The pinned wrapper's search and retrieval execute successfully. Status parsing,
badge rendering and evaluation code are unchanged. These checks do not measure
routing accuracy or cluster overlap, and do not authorise merging neighbours.

## Scoped source check — 2026-11-14

Reviewed at `18315de55b9be6f8fdaed6e9f33b6ad26da1cf4f`. Only SKILL-DIRECTORY.md changed since 2c4b365b4: paper-orchestra joins the inventory, document-routing tree and composition table, taking the count from 123 to 124. The status parser, generated badge logic and evaluation code are unchanged. Skill lint, skill-count-check and routing-table freshness pass. No new overlap or live routing-accuracy measurement is claimed; the requirement to measure a proposed merge remains.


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

## Context

Progressive discovery routes on a skill's frontmatter `description` (ADR-2021/2083). A
skill's *availability* was recorded elsewhere: comments in `registered-skills.txt`, markers
in `SKILL-DIRECTORY.md`. Nothing that matches on descriptions can read either, so demoted
skills kept competing for triggers — measured 2026-09-16, `playwright` (manifest-disabled)
and `browser-automation` together absorbed 1.07 of routing probability from the canonical
browser skill. The estate had no way to *measure* discovery quality, so cluster overlap was
adjudicated in prose: the `SKILL-DIRECTORY` overlap ledger recorded the browser cluster as
"well-differentiated, no merge needed" while it measured 0.80 pairwise overlap. Two further
facts were hand-maintained and had drifted: the inventory's `MCP` column (12 disagreements
with frontmatter) and the generated routing table's `DESC_MAX = 160`.

## Decision

1. **`status:` is a frontmatter contract field.** Vocabulary: `live` (default, omit),
   `foundation`, `gated`, `router-only`, `not-installed`, `superseded`, `deprecated`. It
   states availability, not maturity. `superseded` and `deprecated` must carry a
   `replacement:` that resolves to a skill directory.
2. **Status is rendered at the point of use, never baked into prose.** `gen-routing-table.mjs`
   emits a status badge; `skills/system-one/scripts/route-eval.mjs` composes a status
   sentence into its criteria. One source, many renderings. Hand-prefixing a status onto a
   description is prohibited — it re-creates the duplication this ADR removes.
3. **Derivable facts are gated, authored facts are kept.** Lint now fails when the inventory's
   `MCP` column disagrees with frontmatter (`mcp_server: true` or `depends_on_mcps:`), and
   when a `SKILL-DIRECTORY` row carries an unavailability marker while the frontmatter
   declares no `status:`. The inventory's prose columns stay hand-written: `When to Choose`
   carries operator routing nuance the description does not, and is independent evidence
   when descriptions are under test.
4. **`DESC_MAX = 640`** in the generated routing table, from the measured curve (below).
5. **Cluster overlap is settled by measurement, not assertion.** The overlap ledger records a
   measured pairwise number and the date. A claim of "no merge needed" without one is not a
   finding. The instrument is `route-eval.mjs` plus the pairwise overlap scan.
6. **A skill may be removed, not only deprecated,** when measurement and an operator decision
   agree. Applied 2026-09-16 to four tooling-free thinking lenses (`adaptive-communication`,
   `human-architect-mindset`, `negentropy-lens`, `renaissance-architecture`), two of which were
   also each other's only overlap pair. Removal is git-recoverable and requires re-pointing every
   inbound reference; it does not licence trimming depth out of a skill that stays.
7. **Prefer an explicit boundary to a merge.** Where two skills measure as overlapping, first
   try naming the boundary in both descriptions and re-measure; merge only if that fails.
   Two of three clusters resolved this way, with no content lost.

## Consequences

- A demoted skill is visible as demoted to every consumer that reads descriptions, including
  Claude's own trigger matching — not only to a human reading a manifest comment.
- Adding a skill now means declaring status when it is not live; the drift gate fails otherwise.
- Discovery quality is a number. Measured over 40 labelled items across all 131 skills:
  **92% soft accuracy (3 reps), 96% on the independent tier.** Truncation curve: 160 chars
  → 78%, 320 → 83%, 640 → 88%, untruncated → 90% (1 rep). Estate overlap fell from 9 pairs
  at ≥0.60 to **0**: five cleared by naming boundaries, one by supersession, one by removal.
- The measurement instrument is a third-party cloud API (TypeSafe System One / Jev). It is
  used **offline against this repo's own public skill descriptions only**. Using it as a live
  router is a separate decision, not taken here: the state of a routing call is the user's own
  prompt, the widest data class in the estate, with no redaction story
  (`skills/system-one/references/routing-cost-and-scope.md`).
- Costs: measured ~15.8k input tokens and ~600 ms per full-fleet routing call. At Jev's
  $0.042/MTok input with **output free**, that is **$0.000662 per route** — roughly half what
  one turn of the 20 always-loaded skill descriptions costs in Opus cache reads ($0.001446),
  and ~124× cheaper than one `/route`, which pulls ~16k tokens into our own context at
  $5.00/MTok. Re-running the rig over the whole estate is effectively free; the scarce
  resource is our context window, not the judge's tokens
  (`skills/system-one/references/routing-cost-and-scope.md`).
- Known limitation: **the judge is not deterministic at fleet scale.** At 10 candidates picks
  were bit-identical across repeats; at 131 candidates two runs of an identical configuration
  scored 34/40 and 36/40. Single-rep comparisons are inside the noise. `--reps 3` and the soft
  score are mandatory — the same lesson `skill-tuning` learnt on its target agent.
- Known limitation: **confidence is not a safety net.** A wrong pick was returned at 0.94
  confidence. TypeSafe's own intent-routing guidance
  (`https://docs.typesafe.ai/patterns/intent-routing.md`) gates escalation on
  `confidence < 0.5`; that is their pattern for their customer-service use case and it does
  **not** transfer to skill selection on this evidence. Do not build a
  low-confidence-escalates rule on it here without measuring the threshold locally
  (`skills/system-one/references/evaluation.md`).
- A judge/label disagreement is not automatically a model error. Two of four apparent misses
  were wrong labels, one corrected by operator policy (`browser-automation` is the entry point
  for all browser work). Check the label first.

## Verification

At the commit recording this ADR:

- `bash skills/lint-skills.sh` → `OK — skills estate clean (127 skills … 0 warnings)`, with the
  new `STATUS` and `DIRECTORY` (MCP) checks active. The STATUS gate failed 9 skills on first
  run — including two that had invented their own vocabularies (`active`, `requires-install`) —
  all since remediated.
- `node scripts/skill-count-check.js --quiet` → exit 0.
- `node skills/gen-routing-table.mjs --check` → clean (run by the lint above).
- Routing accuracy: `node skills/system-one/scripts/route-eval.mjs --items items.json --reps 3`
  → 36.0/40 soft (90%) across 127 skills, tier B 25.0/26 (96%). Before the cull, at 131
  skills: 36.7/40 (92%), tier B 96%.
- Overlap: the pairwise scan over within-section live skills reports 4 pairs at ≥0.60
  reports **0 pairs at ≥0.60**, down from 9. Known blind spot: it compares pairs within a
  routing section, so cross-section near-neighbours are invisible — two that misroute anyway
  (`diagrams-as-code`↔`github-workflow-automation`, `perplexity-research`↔`web-researcher`) are
  recorded in the ledger rather than fixed, to avoid tuning descriptions to a 40-item test set.

## Re-verification — 2026-09-22 at e1ba33a1c

Governed paths changed since `cb5d34270` only by `f5d71b874` (the vault CLI becomes the
governed ontology door): two lines of `skills/SKILL-DIRECTORY.md` now describe
`ontology-augment` as Bash over `vault` and the Loom rather than the retired
`ontology-bridge` MCP server. No `status:` value, badge rendering, lint rule or route-eval
behaviour changed; the status contract and measured-discovery decision stand.

## Re-verification — 2026-09-23 at 9c24aad52

Governed paths changed since `e1ba33a1c` only by `d5f5ebccf` (deep-research fans out to
ceramic-search, Perplexity and web-researcher): two lines of `skills/SKILL-DIRECTORY.md`
now describe `deep-research`'s search backends. The row's `No` (not always-loaded) is
unchanged, no `status:` value, badge, lint rule or route-eval behaviour changed, and the
skill stays unregistered in both manifests; the status contract and measured-discovery
decision stand.

## Re-verification — 2026-09-26 at 6ea592ee0 (ADR-2111/2116 landing)

**Governed change:** `skills/lint-skills.mjs` only (`b25903ec8`, ADR-2111). A new `DESC_WARN = 600` soft budget warns, never fails, on a frontmatter `description` longer than 600 chars, because a registered description is paid for in every session's prefix; the hard `DESC_MAX = 1024` fail is unchanged. This is a lint-side budget, distinct from Decision point 4's `DESC_MAX = 640` in the generated routing table (`gen-routing-table.mjs`, unchanged). No `status:` value, badge, gate or route-eval behaviour changed. `bash skills/lint-skills.sh` → OK, 127 skills, 30 warnings, all 30 of them the new `> 600 soft budget` DESCLEN. Claim STILL TRUE.

## Re-verification — 2026-10-07 at cca7ea3b151be3ea44907581d40271c714b07dd0

Since `47e187934`, only `skills/SKILL-DIRECTORY.md` has changed among the governed paths. `c4ea4efca` adds an inventory row for the new `sealmap-review` skill. Its `MCP` column reads `No`, and the skill's frontmatter has no `mcp_server`, `depends_on_mcps` or `status:`, so the lint's MCP and unavailability-marker gates agree with it. `897e8e013` moves the skill count from 127 to 128 in the header, the Artefact 1 title, the `skill-router` row and Q0 of the decision tree. `skills/lint-skills.mjs`, `skills/gen-routing-table.mjs` and `skills/system-one/scripts/route-eval.mjs` have no diff. No `status:` vocabulary, badge rendering, lint rule, `DESC_MAX` or route-eval behaviour changed. The 127-skill figures in Verification are dated measurements, not current-state claims. The decision holds.

## Re-verification — 2026-10-13 at `044f1d689`

The decision holds. Every claim below was checked against the code, and the tripped hunks are unrelated to it.

Claims checked:

- `status:` frontmatter vocabulary and lint gates (STATUS, DIRECTORY MCP column, unavailability marker vs no status) still pass
- gen-routing-table.mjs DESC_MAX = 640 and routing table is current
- SKILL-DIRECTORY rows do not carry an unavailability marker without frontmatter status
- route-eval.mjs/lint/gen unchanged

Evidence:

- git diff cca7ea3b1..218dc12c3 -- skills/SKILL-DIRECTORY.md: count 128→129 (header, Artefact 1 title, skill-router row, decision tree), a new `anatomy` row (MCP column `No`), a GitHub org-name case change in the email-search row, prose in the prose-sanitiser row. No status badge or marker added.
- git diff --stat for skills/lint-skills.mjs, skills/gen-routing-table.mjs, skills/system-one/scripts/route-eval.mjs, skills/lint-skills.sh → empty (no change).
- bash skills/lint-skills.sh → 'OK — skills estate clean (129 skills ... 31 warnings)' (the DIRECTORY MCP-column and STATUS gates are part of that run)
- node skills/gen-routing-table.mjs --check → 'routing-table.md is current'; skills/gen-routing-table.mjs:28 `const DESC_MAX = 640;`

Commands run: `bash skills/lint-skills.sh; node skills/gen-routing-table.mjs --check`

Not checked, and notes: The measured routing accuracy (92%/96%) and overlap numbers are dated measurements needing the cloud System One judge; not re-run and not claimed as current. Skill count 129 vs the ADR's historical 127/131 figures is expected; those are dated.

Checked at `218dc12c3` by reading each claim against the code, not by the staleness diff alone. Stamped at `044f1d689`, which adds only the gate fixes in `config/custody/env-classes.json`, the `check-manifest-catalogue` baseline, `services/agentbox-vex`'s README and licence notice, a stale `agentbox.toml` comment, a stale `paths` example in the ontology-augment docs, and the grounding test's stub.

Re-verified 2026-10-22 at `0382cc4b5e34f75a62184bf350f865533010dc52`: reviewed the delta adding an independent, opt-in Isaac Sim lifecycle and live-class service catalogue entry, the 130th routed skill, pinned regional ComfyUI nodes/model metadata, and Blender background Python failure propagation. Existing ingress, role isolation, instruction projection, durable adapters, retrieval geometry, System One selection and image evidence boundaries are unchanged. Isaac runner/contract (15), GPU picker, launcher selection, Blender bridge (19), role supervisor (25), skill lint and catalogue checks pass. Isaac vendor-image and fixture verification remains staged until executed.

### Re-verification — 2026-10-29 (ADR-2154 Pele renderer)

`21769a881..d1dd896f4`: `skills/SKILL-DIRECTORY.md` changes one cell, the `mermaid-diagrams` engine description (rendering via Pele instead of the browsercontainer sidecar). No availability marker, row, section or overlap-ledger entry changes, so nothing ADR-2089 governs changes meaning. The decision holds. Re-verified by reading `git diff 21769a881..d1dd896f4 -- skills/SKILL-DIRECTORY.md`; `bash skills/lint-skills.sh` passes.

Re-verified 2026-10-31 at `b65c3d4ed`. Governed paths changed: `skills/SKILL-DIRECTORY.md`: the build-with-quality rows (`8151fe8d0`, PR #39) and the ontology-augment row naming `ontomark` (`f4beec643`). No section this record governs changed; the decision holds. Re-verified by `git diff d1dd896f4..b65c3d4ed -- <verified_paths>`; no re-implementation was needed. The image carries it at the next rebuild.

## Scoped source re-verification — 2026-11-03

Verified source commit `c1b0c700c42596d35a1faba3074b667c1928d8fb`.

The governed change is SKILL-DIRECTORY.md: quality-method links move to the single canonical VisionCraft entry, while dated historical observations retain their original names. The status vocabulary, linter, routing-table generator and evaluator are unchanged. All 131 skills lint clean, the generated table and count match, and the real candidate/registration plus mocked Jev wire tests expose VisionCraft without the retired candidate. The small paired method evaluation showed no measured regression, not improved routing accuracy; live activation awaits rebuild.

Re-verified at `83637b7c3615`. The governed change is the VisionCraft 0.2.0 SKILL-DIRECTORY row gaining "browser targets as Rust compiled to WebAssembly". Status vocabulary, linter, routing-table generator and evaluator are unchanged; all 131 skills lint clean and the routing table regenerates current. **Decision unaffected.** `verified_commit` moved to the landing commit.

Re-verified at `cfa535b8c846`. The governed change is the VisionCraft 0.3.0 SKILL-DIRECTORY row gaining "Rune Rust-native desktop/web UI guidance with a verified scaffold". Status vocabulary, linter, routing-table generator and evaluator are unchanged; all 132 skills lint clean and the routing table regenerates current. **Decision unaffected.** `verified_commit` moved to the landing commit.

Re-verified 2026-11-05 at `3beca506c` for ADR-2177: the new `supersplat` skill carries no `status:` field (live by default) and its SKILL-DIRECTORY row carries no unavailability marker; `skills/lint-skills.sh` passes.

Re-verified 2026-11-11 at `237178730` (ADR-2192, ADR-2193, ADR-2194 at `04638a618`; ADR-2195 at this commit). Governed-path delta since `e2b49adfc`: `skills/SKILL-DIRECTORY.md` gains rows and decision-tree branches for `motion-designer` and the seven `cad*` skills, and its count goes from 133 to 141. **Review trigger considered** (a skill added to a cluster with measured overlap). `motion-designer` joins the media cluster beside `open-montage`; both descriptions gained a 'not for' line, and four media prompts routed to the intended skill at scope `all`. The seven `cad*` skills join the 3D cluster beside `blender` and `isaac-sim`; `cad-render` against `blender` and `cad-robot` against `isaac-sim` are disambiguated in their descriptions, and that overlap has NOT been measured. Run on this commit in the container: the configuration jest suites (294 passed), `skill-lint`, `skill-count-check`, the manifest validator, the egress register check, the secret inventory, the crate licensing check, the role-isolation and runtime-contract shell tests, `python-runtime-path` and `cad-launcher`. The flake was NOT evaluated (no Nix in the container) and no image has been built from it. The decision and status axes are unchanged. Re-run: `git diff e2b49adfc..237178730 -- <verified_paths>`.

Re-verified 2026-11-11 at `a1d16473e` (skill-estate audit). Governed-path delta since `237178730`: `skills/SKILL-DIRECTORY.md` marks five deprecated skills removed and moves the count from 141 to 136; `skills/lint-skills.mjs` fails a frontmatter value a YAML parser would reject (an unquoted `: ` in a plain scalar), which four skills carried; `skills/system-one/scripts/route-eval.mjs` uses the library's frontmatter readers instead of its own copies (syntax-checked only; it calls the paid judge). **Review trigger considered** (description measurement). Descriptions were re-measured through the runtime router path, not the rig: the original 86 labelled cases went 80 -> 83 of 86 (two of the three from relabelling `browser-automation` cases to `browser`, now that it is router-only), repeat run identical; 98 new cases scored 93 of 95 but were written alongside the descriptions. Run on this commit: skill lint and its self-test, skill-count, routing-table, the manifest validator, the router jest suites (104) and configuration jest (301), corpus and parity tests (the corpus's baked-versus-repo comparison fails in this container until the next rebuild carries the new descriptions; CI has no baked tree and skips it). The decision and status axes are unchanged.

Re-verified 2026-11-11 at `924f4282a` (ADR-2196). Governed-path delta since `a1d16473e`: `skills/SKILL-DIRECTORY.md` drops thirteen deleted skills and goes to 124. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (124), skill-count, routing-table, the manifest validator, router and configuration jest, the corpus test (its baked-versus-repo comparison fails in-container until the next rebuild), and the agentbox-manifest and podcast-ingest cargo tests. The Nix changes are not evaluated or built. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `0ed05167b` (ADR-2196, removal of the dead `skills.browser.playwright` switch). Governed-path delta since `924f4282a`: `skills/SKILL-DIRECTORY.md` notes `openai-codex`'s removal. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator, manifest catalogue, configuration jest (301), agentbox-manifest cargo tests (235), skill lint (124). The flake edits are two whole-line deletions, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `2c4b365b4` (ADR-2196, second pass). Governed-path delta since `0ed05167b`: `skills/SKILL-DIRECTORY.md` drops `lichtfeld-studio` and goes to 123. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (123), skill-count, routing-table, manifest validator and catalogue, configuration jest (301), corpus and parity tests (the baked-versus-repo comparison fails in-container until the rebuild), system-one-eval. arnis's source hash was reproduced independently with scripts/nar-hash.py, which also reproduces the pinned StatCraft hash. The Nix is not evaluated or built. The decision and status axes are unchanged.

## Re-verification — 2026-11-20 at `9263a39761c0c69e651e77ec1c91be33f015a1b5`

Governed delta: `skills/SKILL-DIRECTORY.md` changes two lines in the browser sidecar diagram (GPU line now "operator-selected NVIDIA", plus a "Files: /home/devuser/exchange" line; ADR-2207). No skill is added, removed or re-statused, and the status contract and discovery measurement are untouched. `node skills/lint-skills.mjs` → exit 0. Claim still true. The Decision is unchanged and no claim of this record is falsified by the ADR-2207 sidecar refresh. Commands run: `git diff c9f8ba267..9263a3976 -- skills/lint-skills.mjs skills/gen-routing-table.mjs skills/SKILL-DIRECTORY.md skills/system-one/scripts/route-eval.mjs`. Re-run the diff to reproduce.

## Scoped source check — 2026-12-04 (ADR-2231)
Reviewed at `b94578f752f5d8938b652bfa54176dc3b2d602e7`. Among governed paths only `skills/SKILL-DIRECTORY.md`
changes: `eu-ai-act` joins the Legal and Document Verification section with a
decision-tree branch and a composition row, the `uk-legal` row lists its new
areas, and the count moves from 127 to 128. `eu-ai-act` carries no `status:`
field, so it is live by this record's contract; lint, count and routing-table
checks pass. No routing-accuracy measurement is claimed.
