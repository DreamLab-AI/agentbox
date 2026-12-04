---
id: ADR-2130
title: Diagram skills route by four model_routing activities on loom and zai hosts, with tiers set by measured descent and seal review always cross-family
date: 2026-10-05
decision_status: accepted
implementation_status: partial
activation_status: inactive
supersedes: []
superseded_by: []
verified_commit: 9516b9cb30ead73da53f83f4848dd89c1e0d04e3
verified_paths: [services/agentbox-manifest/src/routing.rs, agentbox.toml, schema/agentbox.toml.schema.json]
owner: jjohare
review_trigger: the sealmap skill landing (DESIGN §10 step 5) with the four routes and two hosts; a Loom model swap; a change of the GLM model behind [consultants.zai]; a seal review whose author and reviewer share a family; ADR-2079's router consolidating [model_routing.routes]
repo: agentbox
domain: GOVERNANCE-capabilities
lineage: ADR-2079 (the routing table this extends; still proposed); ADR-2080 (the [model_routing] section it extends, not its neural router); ADR-2023 (the Loom is a façade on the :8084 door); ADR-2053 (Z.AI egress posture); ADR-2031 (consultant models from the manifest); sealmap docs/DESIGN.md §6 and §11.4 (owner-accepted 2026-10-05) is the source of truth.
---

# ADR-2130 — Diagram work routes by activity, with measured tiers

## Scoped manifest re-verification — 2026-12-03

Compared with `263a41bce`, the parsed manifest changes only
`memory_learning.aggregate_sweep` and `pattern_distillation` from true to false
for the owner-approved ADR-2228 maintenance pause. All other manifest values
are identical; this record's mechanism and existing acceptance/activation claims
are unchanged. Schema validation and the temporary maintenance/endpoint/backfill
guards pass. This is source-scope evidence, not a new runtime acceptance event.

## Scoped faucet-asset verification — 2026-12-01

Reviewed the governed delta through `fc10fcfe6c55087a48724524490a86d9bd097714`: `agentbox.toml`, `schema/agentbox.toml.schema.json`. `[sidechain.<name>]` gains `faucet_asset` and `faucet_units`, projected as `SIDESTR_FAUCET_ASSET` / `SIDESTR_FAUCET_UNITS` into that chain's faucet program (the schema declares both on `[sidechain.dreamlab-txbt4]`), and `sidestr:dreamlab-txbt4` now grants BLAKES7 beside its sats. Nothing this record governs (iagram work routes by activity, with measured tiers) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped forum-v2 relay verification — 2026-12-01

Reviewed the governed delta through `9588fda5997abaf3224c73428852fa9c5860b363`: `agentbox.toml`. The change repoints every forum consumer from the retired v1 workers to the v2 workers (`forum_relay_url`, `forum_auth_api`, the governance and poker relay values, code defaults, identity-port relay allow-lists), adds the `check-no-v1-forum-endpoints` invariant and corrects the JunkieJarvis start-up log's brain label. Nothing this record governs (Diagram work routes by activity, with measured tiers) changes meaning; the decision holds. Activation is not claimed by this source check.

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

Reviewed at `9ce9c2c2cd3be8e339139c7786657b5c3d158bc5`. The manifest/schema deltas add memory, Gemini and QGIS configuration and retire AoE wording; the diagram activity routes are unchanged in this range. The Decision's table now matches the already-landed Sonnet/Opus 5.5 routes, and its address wording reflects ADR-2023's direct-access amendment. No tier is lowered and no cross-family review is claimed by this source check.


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

Diagrams-as-code work (sealmap: extract, seal, condense, narrate, review) has steps that need no model at all, steps a 27B local model does well, and steps that need a frontier model. Without a rule, a skill hard-codes a model id and one swap means editing every skill. `[model_routing.routes]` already maps an *activity* to `host:model` with one optional ` -> host:model` escalation rung. The parser accepts only the `claude` and `codex` hosts (`services/agentbox-manifest/src/routing.rs:82-87`). `host_provider` sends every non-`claude` host to `codex` (`routing.rs:68-73`), and that fallthrough would mislabel a new host. A seal reviewed by the model family that wrote it shares that family's blind spots. The `sealmap-review` skill (`c4ea4efca`) already sends diagrams, never source, to Gemini 3.8 Flash.

## Decision

Diagram skills name `[model_routing]` activities and never name model ids. The deterministic steps (extraction, symbol to line, staleness, pack) are **T0**: they run in `sealmap`, cost zero tokens and have no route. Four activities are added. The route each one will carry is in the grammar below; the escalation triggers are checked by the skill, and the grammar names only the next rung:

| Activity | Start → rung | Escalate when |
|---|---|---|
| `diagram-polish` | **T1** `loom:qwen3.8-27B -> claude:claude-sonnet-5-5`. Claude Haiku is the alternative T1 that the descent may select | the render gate fails twice; diagram-ir finds an invented edge; more than 25 % of calls are inferred |
| `diagram-narrative` | **T2** `claude:claude-sonnet-5-5 -> claude:claude-opus-5-5` | seal-review rejects; the topic spans 3 or more areas |
| `diagram-synthesis` | **T3** `claude:claude-opus-5-5 -> claude:claude-fable-5-1` | the corpus is too large for T3 → T4 Fable |
| `seal-review` | **T3 cross-family** `zai:glm-5.3 -> claude:claude-fable-5-1` | contract-class disagreement → T4 |

Two hosts are added, described the same way as `claude → claude-code` and `codex → codex`:

- **`loom`** → the Ontology Loom façade: `${LOOM_BASE_URL}`, the `:8084` door (ADR-2023), or the compose-profile `loom` sidecar `http://loom:8080`. It speaks OpenAI chat-completions, needs no key, stays on the LAN and costs $0 at the margin. The model behind it is swappable. The façade remains the preferred stable address; direct model access is permitted under the ADR-2023 amendment. Non-ontology subjects send `{"loom_options":{"scaffold":false}}`.
- **`zai`** → the GLM model on Z.AI's Anthropic Messages API: `ZAI_URL` and `ZAI_ANTHROPIC_API_KEY` under `[providers.zai]`, with the auth home `[consultants.zai].home`. Calls are metered and leave the estate. This is the egress path that ADR-2053 already names.

**Tiers are set by measured descent.** A tier is lowered one step at a time, and only while accuracy holds within 0.03 of the tier above. Each step is confirmed on held-out data. A confirmed de-escalation is sticky per corpus and recorded in `docs/diagrams/.tiers.json`; the route is the default start for a corpus with no record. **Seal review is always a different model family from the author.** The `seal-review` route must not share a family with the route that authored the topic. If a skill finds that the author and the reviewer share a family, it refuses to seal; it never reviews with the same family.

**External review is outside `[model_routing]`.** `sealmap-review` calls Gemini 3.8 Flash directly, using `GEMINI_API_KEY` from agentbox `.env`. It is a review transport, not an activity: it is not routed, it sends diagrams only, and it does not stand in for `seal-review`.

## Consequences

- A model swap, including a Loom model swap, is one manifest edit and touches no skill. T0 work never spends tokens.
- **Landed 2026-10-31 (agentbox side); the sealmap side is still open.** The four routes, the `loom`/`zai` hosts in `route_re` and explicit `host_provider` arms are implemented and tested here. The `.tiers.json` reader and the same-family seal-review refusal belong to the `sealmap` tool, which is packaged from `DreamLab-AI/sealmap` (`lib/sealmap.nix`) and is not in this repository, so they remain open. The path `skills/sealmap` this record named does not exist and is not created: the in-repo skill is `skills/sealmap-review`, which the record says is not an activity and not a `seal-review` substitute.
- Neither new host maps to the agentic-qe subscription tier. Neither `loom` nor `zai` has a constructible agentic-qe type, so the QE-fleet projection must skip both rather than mislabel them (`zai` as `codex`, `loom` as `openai`, which would target api.openai.com; amended 2026-10-31, see the close-out).
- `seal-review` on `zai` sends topic content to a cloud provider. This decision does not yet name a LAN-only reviewer from another family, so a corpus that must not leave the estate has no conforming seal reviewer. That is an open item, not a licence to review it with the same family.
- What this forecloses: a skill choosing a model by id, a same-family seal review, and lowering a tier without a held-out measurement.
- Revisit if ADR-2079's router absorbs `[model_routing.routes]`; if GLM leaves Z.AI or `[consultants.zai].model` changes family (`seal-review` then needs another non-Claude family); or if the grammar gains more than one rung.
- **Rejected:** naming model ids in skills, because every swap then edits every skill; same-family review, because it is cheaper but blind to that family's own mistakes; and choosing tiers by assumption, because DESIGN §6 makes tiers an output of measurement.

## Verification

`implementation_status: none`. Checked at `66f975561` by reading committed code: `routing.rs:82-87`'s regex admits only `claude|codex`; `routing.rs:68-73` maps every other host to `codex`; the test `an_unknown_host_is_rejected` (`routing.rs:412`) holds; and no `skills/sealmap/` directory exists. The `[model_routing.routes]`, `[providers.zai]`, `[consultants.zai]` and `[[interaction_plane.session_seeds]] slug = "loom"` keys were read in `agentbox.toml`. **Acceptance for `complete`:** the four routes parse; `host_provider` has explicit `loom` and `zai` arms; and the sealmap skill refuses a same-family seal review in a test.

## Close-out 2026-10-31 (partial)

**Verified at `2a36c42d8`:** the regex admitted only `claude|codex`, `host_provider` sent every other host to `codex`, and `agentbox.toml` had none of the four routes. `sealmap-review` exists in-repo (`skills/sealmap-review`, also baked at `/opt/agentbox/skills`), already registered and lint-clean, so no skills authoring step is owed. `skills/sealmap` was never a path in this repo.

**Implemented:**

- `routing.rs`: `route_re` admits `claude|codex|loom|zai` as start and rung. `host_provider` has explicit arms: `loom` -> `loom` and `zai` -> `zai`, both deliberately absent from `AQE_CONSTRUCTIBLE`, so the agentic-qe projection skips them (fail closed) and never mislabels them `codex` or `openai`.
- `schema/agentbox.toml.schema.json`: the twelve route patterns widened and the four activities added.
- `agentbox.toml`: `diagram-polish`, `diagram-narrative`, `diagram-synthesis` and `seal-review` as the record's table gives them. Claude ids follow the manifest's live ids (`claude-sonnet-5-5`, `claude-opus-5-5`, `claude-fable-5-1`), not the shorthand `claude-sonnet-5` / `claude-opus-5` in this record's table. The Loom start model is the record's `qwen3.8-27B`; the Loom's current alias is `hemmingway-1.5-q8_0` and the workspace notes say old `qwen3.8` names are still accepted, which this change did not verify against a live Loom. Models are soft defaults.

**Tests:**

```
cd services/agentbox-manifest && cargo test --offline     # 210 passed across all binaries, golden llm-config unchanged
#   new: the_four_diagram_routes_parse_as_start_and_as_rung, host_provider_has_an_explicit_arm_for_every_admitted_host,
#        a_zai_route_is_never_projected_as_an_agent_override, the_shipped_manifest_routes_all_parse_and_include_the_diagram_activities
node scripts/agentbox-config-validate.js agentbox.toml    # valid, same 6 advisory warnings as the primary checkout
node scripts/ci/check-manifest-catalogue.js               # PASS, 118 gate paths
```

**Remaining, so `implementation_status` stays `partial`:**

1. The `sealmap` tool must read these routes, refuse a same-family seal review in a test (this record's acceptance), and own the `.tiers.json` reader. All of it lives in `DreamLab-AI/sealmap`.
2. The measured descent has not run. The tiers are soft defaults until accuracy is measured on held-out data, one step at a time within 0.03.
3. A corpus that must not leave the estate still has no conforming LAN-only cross-family seal reviewer (an open item the record already names).

`activation_status` stays `inactive`: the projection skips these activities for the QE fleet (none maps to an `AGENT_ACTIVITY_MAP` entry), and nothing consumes them until `sealmap` does.

**Correction (F3, 2026-10-31): loom fails closed.** The first W8 cut mapped `loom` to `openai`, a latent egress fault. agentic-qe's `openai` provider targets api.openai.com and nothing here sets `OPENAI_BASE_URL` to the Loom, so a QE activity routed to `loom:*` would have sent its prompt, with the Loom model name, to OpenAI. The shipped manifest was not affected (no `AGENT_ACTIVITY_MAP` activity routes to `loom`). `host_provider("loom")` now returns the unconstructible `loom` label, the override loop skips it exactly as it skips `zai`, and `routing.rs` tests assert no `openai` agent override and no Loom model in any fallback-chain entry (`cargo test routing` in `services/agentbox-manifest`: 11 passed). Reinstating a Loom-backed QE provider needs a constructible base-URL provider first, as a new decision.

Re-verified 2026-10-31 at `2f15c531b02b8f8393d68d29ce3491712bdd862c` (W7 and W8 integration, `adr-sprint/w78`). Governed-path delta since `1e41b64b6`: `routing.rs`: `host_provider("loom")` now returns the unconstructible `loom` label instead of `openai`, so the agentic-qe projection skips loom routes as it skips zai (the correction recorded in this record's close-out), with tests; `agentbox.toml` and `schema/agentbox.toml.schema.json`: since the W8 stamp, only the W7 additive keys (`state_budget_tokens`, `bypass_projects = []`) and the bracket and wording fixes (ADR-2090, ADR-2139); the four diagram routes and host patterns this record decides are unchanged. Read from the diff and checked against the merged tree's gates (cargo, jest, validator); the changes to this record's own surface are the ones its close-out above already records (and the status axes there stand), and nothing else it changes touches what it decides. Re-run: `git diff 1e41b64b6..2f15c531b -- agentbox.toml schema/agentbox.toml.schema.json services/agentbox-manifest/src/routing.rs`.

**Tag and pin, 2026-10-31 (owner: tag and pin, no rebuild).** Item 1's refusal half is now in sealmap 0.3.0, tagged `v0.3.0` at `b767769815934a9d53ac38023575f853893e010d` and pushed 2026-11-01. `seal sign` refuses a reviewer that shares a model family with any author rung, refuses an unknown family (so the check fails closed), and takes exactly one reviewing model. `.tiers.json` is read strictly: a duplicate key or an unknown activity is an error. Workspace tests: 254 passed, 0 failed.

On branch `adr-sprint/sealmap-030`, `lib/sealmap.nix` pins `v0.3.0` and the tag's lockfile replaces `sealmap-0.2.1.Cargo.lock`. The `hash` was computed locally as the NAR hash of `git archive v0.3.0`, which is what GitHub serves for the tag. The method was checked first: it reproduces the pinned v0.2.1 hash exactly. The pin is only fetchable once the tag is pushed.

**Still partial:**
- The image has not been rebuilt (owner-run).
- sealmap does not yet read the manifest routes (item 1's first clause).
- The tiers reader is library-only, so nothing reachable from the image uses it yet.
- Items 2 and 3 above are unchanged.

## Re-verification — 2026-11-01 (`cc949bb79`)

Governed-path delta since `2f15c531b` is the RuVector Postgres credential custody change (ADR-2164 amendment 2), nothing else:

- `agentbox.toml`: the two `conninfo` URLs drop the `@@RUVECTOR_PG_PASSWORD@@` placeholder password, with their comments.

Nothing this record decides is changed; its status axes are unchanged. Re-run: `git diff 2f15c531b..cc949bb79 -- agentbox.toml`.


## Scoped adoption — 2026-11-03, Sealmap 0.4

The 0.4.0 source tag is `ad2e960f1f36eb2b8b63eb66ac508dae4ad30762`.
`lib/sealmap.nix` now consumes its actual GitHub archive and byte-identical
lockfile. The archive NAR hash is
`sha256-uThGCztA6RVxz97uLiNkHgg6APK6EN6w9T/HbkZ5npk=`; the hashing tool first
reproduced the existing 0.3.0 pin before checking the published 0.4.0 archive.

Sealmap is independent of Agentbox. Generic route and tier APIs accept portable
providers, model namespaces and activity identifiers; `parse_agentbox` preserves
this estate's narrow adapter policy. Exact family catalogues support other
models without treating serving providers as model identities. Prefix-boundary
regressions prevent names such as `gpt-j` being misclassified as OpenAI. The
cross-family refusal and conservative unknown-family behaviour are tested;
independent revalidation marked the reproduced prefix issue fixed.

This does not finish activity execution or measured tier descent. The manifest
routes are not yet dispatched by Sealmap, the tier reader remains a library API,
and no LAN-only independent reviewer has been qualified here. Therefore the
partial implementation and inactive activity-routing status remain accurate.

The running image was observed with `sealmap 0.3.0` during this release task,
correcting the historical statement that no rebuild had occurred since 0.3.
The source pin to 0.4 is a rebuild input, not evidence of live 0.4 activation.

## Scoped source re-verification — 2026-11-03

Verified source commit `c1b0c700c42596d35a1faba3074b667c1928d8fb`.

The governed deltas are AQE enablement, quality-method naming, Deepsec duration documentation and an optional Deepsec subprocess-output cap. No model_routing activity, route parser, tier or model-family rule changes. The 235-test manifest suite includes the existing routing tests; configuration/catalogue checks pass. Diagram activity activation remains inactive and no measured tier descent or paid review is asserted.

Re-verified 2026-11-05 at `3beca506c` for ADR-2177: the only change to this record's governed paths since its last stamp is ADR-2177's additive SuperSplat hunk (a gated package set and supervisor block, one toml/schema key, a skill registration); this record's decision is unaffected.

Re-verified 2026-11-10 at `062487bec` (PR #43, `dream-review-ledger`; ADR-2190). Governed-path delta since `e2b49adfc`: `schema/agentbox.toml.schema.json` gains three optional string properties in the `dream_machine` object (`git_author_name`, `git_author_email`, `artefact_dir`, `:2981-2992`); no other property, type or closure in the schema changes. `[model_routing]` is untouched. The decision and status axes are unchanged. Re-run: `git diff e2b49adfc..062487bec -- schema/agentbox.toml.schema.json`.

Re-verified 2026-11-10 at `69d4a8488` (PR #43 review fixes; ADR-2190). Governed-path delta since `062487bec`: `schema/agentbox.toml.schema.json` rewrites only the `description` strings of the three `dream_machine` keys added at `062487bec` (`git_author_name`, `git_author_email`, `artefact_dir`, `:2981-2992`): the identity becomes a fallback and the artefact directory notes the legacy-path guard; no property, type, default or closure changes. The `[model_routing]` keys are untouched. The decision and status axes are unchanged. Re-run: `git diff 062487bec..69d4a8488 -- schema/agentbox.toml.schema.json`.

Re-verified 2026-11-10 at `571c0ad43` (PR #45, ADR-2191, the Bend toolchain). Governed-path delta since `69d4a8488`: `agentbox.toml` gains `[toolchains].bend = true`; `schema/agentbox.toml.schema.json` gains the boolean `toolchains.bend`. Every hunk is an addition. The change adds a gated language toolchain and no listener, published port, mount, volume, supervisor program, secret, identity, model route, vault path, registry entry or Nostr kind, and it alters no existing gate, so what this record decides is not touched. CI on that commit passed the flake evaluation on both architectures, config validation with the TUI round trip, the contract and adapter suites and the custody rehearsal. Re-run: `git diff 69d4a8488..571c0ad43 -- <verified_paths>`.

Re-verified 2026-11-11 at `237178730` (ADR-2192, ADR-2193, ADR-2194 at `04638a618`; ADR-2195 at this commit). Governed-path delta since `571c0ad43`: `agentbox.toml` gains `[skills.routing] scope = "all"` (ADR-2192) and `cad = false`, `cad_print = false` under `[skills.spatial_and_3d]` (ADR-2195); `schema/agentbox.toml.schema.json` gains the `scope` enum under `skills.routing` and the `cad` and `cad_print` booleans under `skills.spatial_and_3d`. The changes add a routing scope setting, a launcher for PID 1, one Rust skill tool and a gated-off CAD feature. They add no published port, mount, volume, secret, identity, model route, vault path, registry entry or Nostr kind, and alter no existing gate, so what this record decides is not touched. Run on this commit in the container: the configuration jest suites (294 passed), `skill-lint`, `skill-count-check`, the manifest validator, the egress register check, the secret inventory, the crate licensing check, the role-isolation and runtime-contract shell tests, `python-runtime-path` and `cad-launcher`. The flake was NOT evaluated (no Nix in the container) and no image has been built from it. The decision and status axes are unchanged. Re-run: `git diff 571c0ad43..237178730 -- <verified_paths>`.

Re-verified 2026-11-11 at `1e7d1d2b2`. Governed-path delta since `237178730`: `agentbox.toml` only, where `[skills.spatial_and_3d]` `cad` and `cad_print` go from `false` to `true` (ADR-2195, operator's decision) and their comment is reworded. No other key changes. The gated additions this turns on are the ones the previous note describes as gated off: the CAD launcher, wheelhouse and Xvfb in `spatialPackages`, `[program:cad-engine]`, the `/usr/share/fonts` links and, for `cad_print`, OrcaSlicer. None has been evaluated or built. The manifest validator and `tests/config/cad-launcher.test.sh` (35) pass on this commit.

Re-verified 2026-11-11 at `a1d16473e` (skill-estate audit). Governed-path delta since `1e7d1d2b2`: `agentbox.toml` sets `[system_one.consumers].skill_intent = false` (it doubled each routed turn's input for a blind pick that was never adopted; identical picks on the 86 labelled cases at half the cost) and rewords one comment under `[skills.routing]` (the hook is registered with an 8 s timeout); no other key changes. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint and its self-test, skill-count, routing-table, the manifest validator, the router jest suites (104) and configuration jest (301), corpus and parity tests (the corpus's baked-versus-repo comparison fails in this container until the next rebuild carries the new descriptions; CI has no baked tree and skips it). The decision and status axes are unchanged.

Re-verified 2026-11-11 at `924f4282a` (ADR-2196). Governed-path delta since `a1d16473e`: `agentbox.toml` rewords the `[skills.routing].label_log` comment to record that EXP-B8 is over (the key was already `false`); no key changes. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (124), skill-count, routing-table, the manifest validator, router and configuration jest, the corpus test (its baked-versus-repo comparison fails in-container until the next rebuild), and the agentbox-manifest and podcast-ingest cargo tests. The Nix changes are not evaluated or built. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `0ed05167b` (ADR-2196, removal of the dead `skills.browser.playwright` switch). Governed-path delta since `924f4282a`: `agentbox.toml` removes `[skills.browser].playwright` and its comment (the key was `false` and drove no skill); `schema/agentbox.toml.schema.json` removes the `skills.browser.playwright` property and the `security.exceptions.playwright` block. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator, manifest catalogue, configuration jest (301), agentbox-manifest cargo tests (235), skill lint (124). The flake edits are two whole-line deletions, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `f475e0b8e` (ADR-2196, removal of the dead `skills.browser.qe_browser` switch). Governed-path delta since `0ed05167b`: `agentbox.toml` removes `[skills.browser].qe_browser`; `schema/agentbox.toml.schema.json` removes the `skills.browser.qe_browser` property. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator (live and default manifests), manifest catalogue, configuration jest (301), the TUI non-interactive validation (5), agentbox-manifest cargo tests (235). The flake edit is one whole-line deletion, not evaluated. The decision and status axes are unchanged.

## Scoped source check — 2026-11-16

The only change to this record's governed paths since its previous `verified_commit` is `25f751250` (the diagram-review audit leg: `[diagram_review]` keys `gemini_*` renamed `audit_*` with aliases, `producer_family` added, system-manifest and setup-seed text, a supervisor comment; ADR-2131 amendment of the same date). Checked mechanically: nothing else touched these paths in between. Its statement that external review is a transport outside `[model_routing]` still holds, and a manual `sealmap-review` external run still calls Gemini. The scheduled audit no longer does: it runs the Codex CLI through `external-review.cjs --provider codex` (ADR-2131, amended 2026-11-16), still outside `[model_routing]`. The sentence is left as written. Its other claims were not re-read. Decision and status axes are unchanged.

Re-verified 2026-11-17 at 8c895455a: `agentbox.toml` changes only inside `[system_one]` (`backend` `typesafe` to `laya`, `local_only` filled with eighteen consumers); this record makes no claim about it.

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

Governed delta since `469e55367`: `schema/agentbox.toml.schema.json`. `schema/agentbox.toml.schema.json` gains the optional `adapters.connect_timeout_ms` property (ADR-2035: one integer, or a table of per-slot integers, each at least 1) at `:101-145`. It is additive, 45 lines, so lines after `:99` sit 45 lower than at `8db362bc5`; no existing property is changed or tightened. The routing table and `model_routing` schema are untouched.

Judged from `git diff 469e55367..06c2f7011 -- schema/agentbox.toml.schema.json`, read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Re-verification — 2026-11-23 (2) at `538c223973ee1aa1fb18a7521b5ea91d3e9535ac`

Governed delta since `06c2f7011`: `agentbox.toml`, `schema/agentbox.toml.schema.json`. The delta is the poker house seat's optional operator alert (`e59b51980`), plus the seat binary pin (`538c22397`, `lib/poker-citizen.nix`, not a path this record governs). `agentbox.toml` gains one commented-out `# alert_pubkey = ""` line under `[poker_citizen]` (`:2098`); no key or value changes, and lines after `:2095` sit one lower (`role_isolation = false` is now `:2616`, was `:2615`); `schema/agentbox.toml.schema.json` declares an optional `alert_pubkey` string (pattern `^([0-9a-fA-F]{64}|npub1[0-9a-z]+)?$`) on `[poker_citizen]` (`:4281`) and on `[poker_citizen.<name>]` (`:4311`); the per-seat object keeps `additionalProperties: false`; lines after `:4277` sit five lower and after `:4302` ten lower. Every hunk is additive: one optional key under `[poker_citizen]` and `[poker_citizen.<name>]` and one environment projection; the seat opens no listener and adds no program, port, mount, volume or manifest gate. Nothing this record decides (Diagram skills route by four model_routing activities on loom and zai hosts, with tiers set by measured descent and seal review always cross-family) reads `alert_pubkey` or `POKER_CITIZEN_ALERT_PUBKEY`. Review trigger: not fired.

Judged from `git diff 06c2f7011..538c22397 -- agentbox.toml schema/agentbox.toml.schema.json`, the hunks read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Re-verification — 2026-11-25 at `baad4cdc100777f84f09edce22698fb9573858b9`

Governed delta since `538c22397`: `agentbox.toml` only, one line. `d6b019afb` sets `[features.jev_compaction].cache_warm` from `"compact"` to `"off"` (`agentbox.toml:809`): an idle session near prompt-cache expiry is no longer compacted; threshold compaction (`compact_at_percent`, `compact_at_tokens`) and `enabled = true` (`:802`) are unchanged. The hunk is line-count neutral, so no `agentbox.toml:NNNN` citation moves.

This record routes diagram skills by four `model_routing` activities, with measured tiers and cross-family seal review. The `[model_routing.routes]` entries are untouched. Claim still true.

Checked with `git diff 538c22397..baad4cdc1 -- <verified_paths>` (the one hunk above), a search of this record for `cache_warm`, cache-warm, prompt-cache and idle-compaction claims (none), `scripts/agentbox-config-validate.sh agentbox.toml` (valid, 6 advisory warnings) and `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Re-verification — 2026-11-27 at `b8240a223a8d61a1aecd3df139f0636e3a9f42aa`

Governed delta since `baad4cdc1`: `agentbox.toml` only, one line. `b8240a223` sets `[features.jev_compaction].fallback` from `"rules"` to `"summary"` and extends that line's comment (`agentbox.toml:824`): a compaction that cannot get under the trigger now hands over to Claude Code's built-in summary instead of being installed. The same commit repins factrail to 0.1.3 in `lib/factrail.nix`, which is not a governed path of this record. The hunk is line-count neutral, so no `agentbox.toml:NNNN` citation moves.

This record decides: Diagram skills route by four model_routing activities on loom and zai hosts, with tiers set by measured descent and seal review always cross-family. `fallback` under `[features.jev_compaction]` is read only by the factrail projection in `config/entrypoint-unified.sh`; nothing this record decides reads it, and this record makes no claim about the compaction fallback. Claim still true.

Checked with `git diff baad4cdc1..b8240a223 -- <verified_paths>` (the one hunk above), a search of this record for claims about the compaction `fallback` (none), `scripts/agentbox-config-validate.sh agentbox.toml` (valid, 6 advisory warnings) and `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Scoped derived-writer resume verification — 2026-12-03

Reviewed the governed delta through `19d3a02451c316b3e96424c251f615ed752740f4`: `agentbox.toml`. `[memory_learning].aggregate_sweep` and `pattern_distillation` return from `false` to `true` now that the ADR-2228 vocabulary rewrite is applied, and the comment above them is replaced; no other key changes. Nothing this record governs (Diagram work routes by activity, with measured tiers) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped JunkieJarvis-investigation verification — 2026-12-04

Reviewed the governed delta through `7903ea59bcda09fa6bf8387434bc87baabd5913d`: `agentbox.toml` adds one flat key, `[sovereign_mesh].junkiejarvis_investigate = true`, with its comment, directly after `junkiejarvis_clarify_before_acting`; no other key changes; `schema/agentbox.toml.schema.json` adds the boolean property `sovereign_mesh.junkiejarvis_investigate`; no other property changes. The key gates the JunkieJarvis problem investigator (ADR-2088 amendment) and fails closed. Nothing this record governs (Diagram skills route by four model_routing activities on loom and zai hosts, with tiers set by measured descent and seal review always cross-family) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped qwen4 model-id verification — 2026-12-04

Reviewed the governed delta through `9516b9cb30ead73da53f83f4848dd89c1e0d04e3`: `agentbox.toml` changes three model ids from Qwen3.8 names to `qwen4-35b-a3b` (`[skills.ontology.condense].model`, the Loom rung of the `diagram-polish` route, `[poker_coach].model`); no key is added or removed; `services/agentbox-manifest/src/routing.rs` changes model-id strings in test fixtures only. The Loom now serves Qwen4-35B-A3B and its façade answers any model name, so these are naming changes behind the model-swap door. Nothing this record governs (Diagram skills route by four model_routing activities on loom and zai hosts, with tiers set by measured descent and seal review always cross-family) changes meaning; the decision holds. Activation is not claimed by this source check.
