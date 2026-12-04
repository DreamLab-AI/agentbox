---
id: ADR-2023
title: The Loom is a façade — consumers hold the :8084 door and the model is a swappable URL behind it
date: 2026-08-31
decision_status: accepted
implementation_status: partial
activation_status: live
supersedes: []
superseded_by: []
verified_commit: 9516b9cb30ead73da53f83f4848dd89c1e0d04e3
verified_paths: [agentbox.toml, mcp/servers/lib/ontology-retrieval.js]
owner: jjohare
review_trigger: model swap behind the Loom, or ADR-051 deferred-distillation MCP tools becoming a discrete server
repo: agentbox
domain: GOVERNANCE-capabilities
lineage: legacy ADR-051 (Loom client + deferred distillation, status 'proposed'), ADR-045 (sovereign ingress / one front door)
---

# ADR-2023 — The Loom is a façade — consumers hold the :8084 door and the model is a swappable URL behind it

## Scoped manifest re-verification — 2026-12-03

Compared with `263a41bce`, the parsed manifest changes only
`memory_learning.aggregate_sweep` and `pattern_distillation` from true to false
for the owner-approved ADR-2228 maintenance pause. All other manifest values
are identical; this record's mechanism and existing acceptance/activation claims
are unchanged. Schema validation and the temporary maintenance/endpoint/backfill
guards pass. This is source-scope evidence, not a new runtime acceptance event.

## Scoped faucet-asset verification — 2026-12-01

Reviewed the governed delta through `1ec021d9a73993a51e12b4db891256e1487061a6`: `agentbox.toml`. `[sidechain.<name>]` gains `faucet_asset` and `faucet_units`, projected as `SIDESTR_FAUCET_ASSET` / `SIDESTR_FAUCET_UNITS` into that chain's faucet program, and `sidestr:dreamlab-txbt4` now grants BLAKES7 beside its sats. Nothing this record governs (The Loom is a façade — consumers hold the :8084 door and the model is a swappable URL behind it) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped forum-v2 relay verification — 2026-12-01

Reviewed the governed delta through `9588fda5997abaf3224c73428852fa9c5860b363`: `agentbox.toml`. The change repoints every forum consumer from the retired v1 workers to the v2 workers (`forum_relay_url`, `forum_auth_api`, the governance and poker relay values, code defaults, identity-port relay allow-lists), adds the `check-no-v1-forum-endpoints` invariant and corrects the JunkieJarvis start-up log's brain label. Nothing this record governs (ADR-2023 — The Loom is a façade — consumers hold the :8084 door and the model is a swappable URL behind it) changes meaning; the decision holds. Activation is not claimed by this source check.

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

Reviewed the governed-path diff from `f475e0b8e` to `9fa78f77ebaa8862c2e2e74c0e8617ac87a69fc5`. Only `agentbox.toml` changed, in memory accounting, spatial tools and provider/session configuration. The Loom consumer still uses `${LOOM_BASE_URL}`, an empty model override and a 32,768-token ceiling (`agentbox.toml:2644`–`:2651`). The unchanged retrieval implementation still selects `LOOM_FACADE_URL` and uses `/loom/search` and `/loom/sparql`, with the documented VisionClaw fallback (`ontology-retrieval.js:534`, `:659`, `:734`, `:753`). No live façade request or deferred-distillation acceptance was run; the existing partial/live status is retained.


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

## Scoped re-verification — 2026-10-31

Reviewed the governed-path delta since the previous verification: only the
operator user-cron gate, devuser supervisor block, rebuild-class catalogue entry
and its boolean schema registration changed. Existing capability, identity,
storage and network contracts are unchanged. Preflight, manifest validation,
25 role-isolation supervisor checks and the user-cron schema regression pass.
This does not promote any activation status or claim a live role-isolation rehearsal.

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

## Re-verification — 2026-10-02 at caab741c6 (factrail landing, ADR-2121)

The factrail landing (ADR-2121, `b7fc2b0e5` + `caab741c6`) touched governed paths without touching this decision: `agentbox.toml` changes only inside `[features.jev_compaction]` (comments, `min_reduction_ratio` removed, five new keys). No hunk falls in code this record governs, so its claims and status axes stand unchanged.

## Re-verification — 2026-10-01 (dependency refresh)

Removed stale Loom model-name defaults: an empty selection discovers the facade's single advertised model. Explicit LOOM_MODEL remains the operator override. The request still goes through the existing facade, not a new raw-model route; multi-model selection remains operator configuration.
Source anchor: `bce906199`. Existing status axes and deferred
work remain unchanged; this source/test receipt is not a new activation claim.

## Context

## Re-verification — 2026-09-30 (interim sidechain supervision)

The manifest diff adds only sidechain configuration; Loom facade routing and consumers are unchanged. No new raw-model endpoint or facade bypass is introduced.
Source anchor: `d0fa1b80b`. Existing status axes and deferred work are unchanged;
this scoped source/test receipt does not assert a new running-image activation.

### Original context

The self-hosted reasoning model must be swappable without touching every
consumer. The old `a retired address` model host is dead; naming a raw model port in
consumer config re-creates the same brittle coupling. ADR-045 established one
front door; ADR-051 (still 'proposed') sketched the Loom client and deferred
distillation. The Loom is the stable model-swap door — a façade at
`${LOOM_BASE_URL}` that grounds calls in the ontology and delegates
to whatever model sits behind it (currently `qwen3.8-27B`).

## Decision

Scaffolded consumers call the stable façade `${LOOM_BASE_URL}` and
**never a raw model port**. Ontology retrieval resolves through the Loom when
`LOOM_FACADE_URL` is set (seed via `/loom/search`, expand via `/loom/sparql`),
falling back transparently to VisionClaw when it is unset. Swapping the deployed
model behind the façade must not touch any consumer. This is the interim
governing decision; the ADR-051 deferred-distillation MCP tools are **not yet a
discrete server** — hence implementation partial.

## Consequences

- The model becomes an operational detail: a swap is a change behind :8084, not
  a fleet-wide config edit.
- Retrieval degrades gracefully — an unset/absent Loom falls back to VisionClaw
  rather than failing the turn.
- Cost/caveat: retrieval-through-Loom is live, but the fuller ADR-051 surface
  (deferred distillation as its own MCP server) is deferred; the façade contract
  is currently expressed as config + a retrieval lib, not a single enforcing
  service. Governing detail in `docs/GOVERNANCE-capabilities.md`.

## Verification



At `cbe7335b9`, `agentbox.toml`: `loom_url = "${LOOM_BASE_URL}"`,
`loom_model = "qwen3.8-27B"`, `loom_max_tokens = 16384` (:1564-1566), and the
condense `endpoint` façade at :650 commented "Ontology Loom façade (model-swap
door; DNAT via ml). Was the dead .48 host."
`mcp/servers/lib/ontology-retrieval.js`: `LOOM_FACADE_URL` seed+expand path with
transparent VisionClaw fallback (:339-417).

**2026-09-05 re-verified at 08e817f39.** Governed paths changed by `agentbox.toml` gate additions elsewhere in the manifest and by the ADR-2016/2054 rework touching `mcp/servers/lib/ontology-retrieval.js`; neither alters the façade contract, so the decision still holds. Re-checked at HEAD: `agentbox.toml:1672-1673` `loom_url = "${LOOM_BASE_URL}"` and `loom_model = "qwen3.8-27B"`, `:1677` `loom_max_tokens = 32768`, and the condense endpoint façade at `:656` commented "Ontology Loom façade (model-swap door; DNAT via ml). Was the dead .48 host." (every line number in the Verification paragraph above — `:1564-1566`, `:650` — has drifted). `mcp/servers/lib/ontology-retrieval.js:472` reads `LOOM_FACADE_URL` and `:463-466` documents the transparent VisionClaw selection when it is unset, so the fallback is an ordinary path rather than a fault. The `loom_max_tokens = 16384` figure in the Verification paragraph above remains wrong at HEAD (live value 32768) — it is already flagged in the CORRECTION note in this record's closeout section and is repeated here so a reader arriving at the older paragraph is not misled. `implementation_status` stays `partial`: the ADR-051 deferred-distillation MCP tools are still not a discrete server, and no live call through :8084 was made by this pass. Commands: `git diff --name-only 89301ec7..HEAD -- agentbox.toml mcp/servers/lib/ontology-retrieval.js`, `grep -n 'loom_url\|loom_model\|loom_max_tokens' agentbox.toml`, `grep -n 'LOOM_FACADE_URL' mcp/servers/lib/ontology-retrieval.js`.

## Closeout extension — 2026-09-04

**Work package:** CP-03, grounded execution. **Accountable owner:** the existing
owner above, with the Loom maintainer responsible for served-bundle identity.
**Dependencies:** CP-01 consumer revision/feature map and CP-02 corpus exports.

The façade decision is implemented as a configuration boundary, but choosing
the same URL does not prove equivalent grounding. Agent retrieval uses search
and SPARQL, not Loom chat/scaffold. The current cache omits domain and token
override from its key: the actual helper returned an AI seed and 830 tokens for
a subsequent robotics request capped at 50 tokens. Expansion failure also
returned `degraded: false`. See [agent grounding evidence](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/agent-grounding-and-governance.md)
and [receipts](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/evidence/agent-snapshot.json).

**Remaining work:** preserve every effective request constraint on cache hits,
return stage-specific degradation, and distinguish requested provenance from
backend-enforced provenance. Bind retrieval to the generation actually loaded
by Loom. Define the behaviour of configured-but-unavailable Loom separately
from the existing unset-URL VisionClaw selection.

**Acceptance:** backend-selection, cache-hit, low-budget, domain-change,
expansion-failure and two-generation activation fixtures preserve the declared
contract or return an explicit limitation. Run these against the agent search/
SPARQL path as well as chat where applicable. Retain the partial implementation
status until the relevant evidence and deferred capability disposition are
recorded; current passing helper tests alone do not close CP-03.

## Acceptance progress — 2026-09-05

- **Implemented** (`mcp/servers/lib/ontology-retrieval.js`)
  - **Cache key completeness.** `cacheKey()` no longer hashes an implicit request shape. It
    hashes `field=value` pairs for every entry of the named `CACHE_KEY_FIELDS` constant —
    `query, model_tier, mode, depth, provenance, full, domain, max_tokens, budget (the resolved
    ceiling), min_maturity, backend, generation` — with a comment recording that an omitted
    field is a **correctness bug, not a perf tweak**. Absent/null/empty collapse to one
    sentinel so absence cannot alias a value. This closes the reproduced defect where an
    AI-domain 830-token body was served to a robotics request capped at 50 tokens.
  - **Stage-specific degradation.** Results carry `degraded_stages` drawn from
    `DEGRADED_STAGES` (`seed`, `expansion`, `sparql`, `backend-unavailable`) plus a named
    `DEGRADED_OUTCOMES` error. An expansion failure is now `degraded: true` with the stage
    named — previously `degraded: false`, which made a menu-only answer indistinguishable from
    a fully expanded one. `defaultExpandFn` / `loomExpandFn` tag thrown SPARQL errors with
    `stage: 'sparql'` so the sub-stage is nameable rather than inferred.
  - **Cache-hit semantics.** A hit replays the degradation state it was stored with (a partial
    answer stays partial) and is revalidated against the *current* request's constraints via
    `cacheEntrySatisfies()`. Documented policy on a violation: **miss and re-retrieve**, never
    truncate — the stored Turtle has already been clamped once, and a second deterministic cut
    would slice a seed mid-triple and silently change what the grounding asserts. A
    seed-stage transport failure is not cached, so an outage cannot pin an empty answer for
    the TTL.
  - **Configured-but-unavailable is a named outcome.** `selectBackend()` returns
    `{name, url, configured, generation, reason}`. An unset `LOOM_FACADE_URL` selects
    VisionClaw with reason `loom_facade_url_unset_visionclaw_selected` and is not a fault; a
    *configured* Loom that fails on availability/timeout returns
    `backend_configured_but_unavailable` with stages `[seed, backend-unavailable]`; an
    unconfigured backend returns `backend_not_configured`; a 401/validation rejection returns
    `seed_rejected` and is not treated as unavailability. Every result carries `backend`,
    `backend_configured` and `generation`, so one backend's answer can never be mistaken for
    another's.
  - The dependency-injection shape (`seedFn`/`expandFn`/`cache`/`clock`) is unchanged;
    `backend` and `generation` are new optional deps, and `getBackend()` exposes the selection.

- **Tests and results**
  - `node --test tests/integration/ontology-retrieval-cache.test.mjs` — **21 tests, 21 pass, 0
    fail** (hermetic, injected transports, no network). Fixtures: backend-selection (4),
    cache-hit preserving constraints (3), low budget after a high-budget hit for the same
    domain (1), domain change with identical other fields (1), expansion failure → stage-named
    degradation (3), two-generation activation (2), configured-but-unavailable Loom (5),
    cache-key completeness (2).
  - `node --test mcp/servers/lib/ontology-retrieval.test.js` — **20 tests, 20 pass, 0 fail**.
    One stale assertion in that pre-existing suite was updated: the expansion-failure case
    asserted `degraded: false`, which was the defect itself; it now asserts `degraded: true`
    with the stages named.

- **Receipts**
  - `docs/estate-closeout/2026-09-05/adr-2023-loom-cache.json` (source hashes, per-defect
    disposition, cache-hit policy rationale, fixture list, limitations).

- **Remaining**
  - Generation/bundle identity is honoured as an *input* (`deps.backend.generation`,
    `LOOM_GENERATION`, or a per-request pin) and keyed on, so two generations are two cache
    entries. Binding it to the generation the Loom has actually loaded needs a Loom-side
    identity surface that does not exist yet; today the value is asserted by configuration,
    not attested by the server.
  - The Loom expand helper still queries one merged graph and does not isolate asserted from
    inferred, so `provenance` remains a *requested* scope. Unchanged by this work, now visible
    alongside the backend name on every result.
  - Agent retrieval still uses `/loom/search` + `/loom/sparql`, not `/loom/scaffold` or chat;
    Loom's scaffold/chat benchmarks remain no evidence for this path. These fixtures are
    helper-level with injected transports and do not establish a live round-trip.
  - The ADR-051 deferred-distillation MCP surface is still not a discrete server.
  - `implementation_status` stays `partial` for those reasons.

- **Governed paths changed**
  - None. This is the client-side façade contract only: no manifest key, no authority class and
    no ingress boundary changed. `loom_url` / `loom_model` in `agentbox.toml` are untouched, and
    consumers still hold the `:8084` door. The observable change is the richer result shape
    (`degraded_stages`, `backend`, `backend_configured`, `generation`, `domain`, `budget`,
    `error`, `error_cause`) and the fact that a constraint-violating cache entry is no longer
    served.

### Re-verification 2026-09-05 (ADR-2023)

Verification ran on the **uncommitted working tree** above `89301ec7c911eab270c00a0cf81596d0d4f15535`.
`verified_commit` is set to that SHA and `verified_paths` emptied; **both must be
restored at the landing commit** — the prior list was
`[agentbox.toml, mcp/servers/lib/ontology-retrieval.js]`.

Each claim re-checked, with **two corrections**:

- **Façade URL — unchanged.** `agentbox.toml [dream_machine].loom_url` (`:1613`) is
  `${LOOM_BASE_URL}`, and `[skills.ontology.condense].endpoint` (`:649`)
  carries the same value with the comment "Ontology Loom façade (model-swap door; DNAT
  via ml). Was the dead .48 host."
- **CORRECTION — token cap.** This record's Verification said `loom_max_tokens = 16384`
  at `:1564-1566`. The live value is **32768** at `[dream_machine].loom_max_tokens`
  (`:1618`), raised after glm-5.3 exhausted the old cap and returned empty content twice.
  `loom_model = "qwen3.8-27B"` (`:1614`) is unchanged. Per ADR-2052 these are now cited
  by key rather than line.
- **CORRECTION — `opf-router` is not a Loom surface.** `docs/BASELINE-container.md`
  describes `opf-router` as an "OpenAI-compatible façade router" on `:8084`. It is the
  **privacy-filter redaction sidecar** (legacy ADR-008) on **9092**
  (`agentbox.toml [privacy_filter].port`, `scripts/opf-router.py:41`,
  `flake.nix` `[program:opf-router]`). **No agentbox program binds `:8084`** — the only
  two `8084` hits in `flake.nix` are outbound `LOOM_URL`/`LOOM_BASE_URL` client defaults.
  The Loom façade is a service on the gateway host reached over the LAN, not a supervised
  agentbox program. Recorded as ADR-2055; the BASELINE row edit is routed to its owner.
- **Retrieval resolves through the Loom when configured — unchanged and extended.**
  `mcp/servers/lib/ontology-retrieval.js:472` reads `LOOM_FACADE_URL` in `selectBackend`
  (`:471`), with the three documented outcomes at `:463-467`. The 2026-09-05 acceptance
  work is present: `CACHE_KEY_FIELDS` (`:46`) and `DEGRADED_STAGES` (`:93`).
- `implementation_status` stays **partial** on its own terms: the ADR-051
  deferred-distillation MCP surface is still not a discrete server.

## Landing re-verification — 2026-09-05 (ddd1f1ec8)

Governed paths changed in the landing commit: agentbox.toml: a new `[skills.podcast_ingest]` section (ADR-2057) only; every section this record governs is untouched. Decision unaffected; `verified_commit` moved to the landing commit.

## Landing re-verification — 2026-09-06 (796d85fcf)

Governed paths changed in the Wave 3 landing commit: agentbox.toml. The changes are the ones recorded by the Wave 3 records landed in that commit (ADR-2061, 2064, 2065, 2066, 2068, 2069, 2070, 2072, the proposed 2071/2073–2078) and the ADR-2018 recall diagnosis; none alters this record's decision. Gates at the landing commit: management-api 81 suites / 1290 tests, exposure gate PASS, catalogue 60 paths, config validation clean. `verified_commit` moved to the landing commit.


## Bounded source re-verification — 2026-09-07

The retrieval source now verifies loaded Loom identity before cache and requires matching per-response headers.27 local retrieval tests pass. Older live Loom and mixed semantic/graph generations are explicitly rejected by the staged client; source implementation does not establish rollout. The complete intervening change to the governed source was reviewed at `a0ee1fe5740baa38e14c4ff3fe512dd557bcbb6e`; prior runtime/approval limitations remain.

### 2026-09-07 documentation and workflow pin re-verification

The governed manifest diff at `7bf2382c031d696b0b2f5eb466f7e6615c88cc2c`
adds only two comments distinguishing the consultant wire alias from the documented
weight variant. The invariants workflow replaces action version tags with exact
commit pins and retains the same checks. Neither diff changes this decision’s
runtime behaviour; existing implementation and activation qualifications remain.

**2026-09-07 re-verified at `ee742ade5`.** Governed paths changed by `ee742ade5` (ADR-2082 orchestration proxy): agentbox.toml. The changes are additive — two new `[integrations.ruvector_external]` keys, their entrypoint env projection, one catalogue entry and two schema properties — and touch none of the sections this record governs; the decision and its invariant hold unchanged. Re-verified by `git diff 7bf2382c0..ee742ade5 -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-09-21 (`b680a7aeef604276af73e00e1eb5156f379530ae`)

Tripped by `agentbox.toml`; `mcp/servers/lib/ontology-retrieval.js` also moved (attestation work, ADR-2075). The façade contract is intact at `HEAD`: consumers hold `${LOOM_BASE_URL}` (`agentbox.toml:743`, `:1940`) and no consumer names a raw model port — commit `2899b3b7e` generalised the literal estate address out of this public repository, which strengthens rather than breaks "the model is a swappable URL behind the door". Retrieval still resolves through the Loom when `LOOM_FACADE_URL` is set and falls back transparently to VisionClaw when it is not (`ontology-retrieval.js:492-514`, `:611-617`), seeding via `/loom/search` (`:692`) and expanding via `/loom/sparql` (`:711`). Claim STILL TRUE. Note the Consequences prose above still says "a change behind :8084"; that is a narrative address, not a config value, and is left as written.

## Re-verification — 2026-09-21 (`e57156a8ff72a4b84145b7de1d67d8d0c79fd41d`)

Tripped by `agentbox.toml` alone (`b680a7ae`, ADR-2094); `mcp/servers/lib/ontology-retrieval.js` is unchanged since the previous anchor. ADR-2094 adds a second external endpoint to the manifest, so this record's "never a raw model port" clause was checked directly rather than waved through. The added block names `endpoint = "http://systemone:8097/v1/systemone"` (the typed-decision façade — choice/score/noul, its own protocol, not an OpenAI chat surface) and `embeddings_url = "http://192.168.2.132:9997/v1/embeddings"` (the estate's Xinference embeddings service). Neither is a model port behind the Loom, and no scaffolded consumer is re-pointed: `agentbox.toml:807` `endpoint = "${LOOM_BASE_URL}"` and `:2004` `loom_url = "${LOOM_BASE_URL}"` are unchanged, so the façade remains the door for every consumer that had it. The two subsystems are disjoint — the Loom is the model-swap door for grounded generation, the SSO façade is the door for typed decisions — and each keeps a stable endpoint its consumers hold. Claim STILL TRUE.

**2026-09-21 re-verified at `ab785f08c`.** Governed paths changed by the ADR-2105 kind move: agentbox.toml. The change is a kind-number relocation (colloquy 38100-38105 to 38410-38415, settlement 38110-38115 to 38420-38425) plus six numbers appended to `[sovereign_mesh.relay].allowed_kinds` and a comment above it; it touches no section this record governs. The decision and its invariant hold unchanged. Re-verified by `git diff e57156a8f..224afae65 -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-09-22 at d6b976271 (Sovereign Corpus landing)

**Governed changes:** `agentbox.toml`: `[vault]` gains the optional `repo` key (the vault repository root, exported as `VAULT_REPO`); `format` comments now state `obsidian` is the only value; one comment reworded ("logseq corpus" → "vault corpus"). **Decision unaffected** — none of these touches what this record decides. `verified_commit` moved to the landing commit. Gates at that commit: routing table current; forum e2e real mode 101/101 and stub 30/30 against this tree; management-api jest 88/88.

## Re-verification — 2026-10-02 (`a48ea407a24185f7a4f654a35e66805778acbec8`)

Tripped by ADR-2078 (pods signer signs as the sovereign identity). `agentbox.toml` changes only in `[integrations.solid_pod_rs]`: `sign_requests` false→true and the comment block above it (ADR-2078). It touches no section, key or phase this record governs, and the decision holds unchanged.
Re-verified by `git diff be358df7b..a48ea407a -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-10-02 (`f7465412de3d0d7a25fc1b6b2c8a72775490616d`)

Tripped by the `sidestr:dreamlab-txbt4` seal. `agentbox.toml` adds the `[sidechain.dreamlab-txbt4]` table, with `enabled = false`. No other key changed. No Loom setting changed. **Decision unaffected.** `verified_commit` moves to the seal commit. Gates at that commit:

- the manifest validator is valid;
- `check-manifest-catalogue` passes;
- `tests/config/sidechain-genesis.test.sh` passes 7/7 and `sidechain-producer-gates.test.sh` 7/7.

## Re-verification — 2026-10-02 (`6db0ffc8df1e708047c210353f730d1f0427553d`)

Tripped by ADR-2097 (the sidestr payment rail). `agentbox.toml` gains one new table, `[payments.sidestr]` (ADR-2097), placed after `[skills.payment_router]`; no existing key, value or line above it moves. Nothing this record governs is touched, and the decision holds unchanged.
Re-verified by `git diff f7465412d..6db0ffc8d -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-10-02 (`e434a7a596a3a0518c51b7da107d6e0831891910`)

Tripped by the sidechain health and witness change. `agentbox.toml` changed only in `[voice]`: `enabled` false → true, with a comment, so that the descriptive sidecar state matches the four running agentbox-voice containers (CY-A2, `scripts/ci/check-declared-vs-running.js`). No other key moved. The Loom endpoints and the façade configuration are untouched. The manifest validator reports the file valid. Decision and status unchanged.

## Re-verification — 2026-10-02 (`e020264b54c6872ca98995c1adda18b8451a39af`)

Tripped by ADR-2097 (the rail keyed by chain). `agentbox.toml` changes only inside `[payments.sidestr]` (ADR-2097): its comment block, `chain_id` now `sidestr:dreamlab-txbt4`, and `producer_url` dropped in favour of the chain's derived port. Nothing else this record governs is touched, and the decision holds unchanged.
Re-verified by `git diff e434a7a59..e020264b54c6872ca98995c1adda18b8451a39af -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-10-03 (`055c06ff69b2f53bf38a67d254c048bb03599fc8`)

Tripped by custody X-1 step 1 (W0 `custody/w0-bypasses` and W1 `custody/w1-role-accounts`). `agentbox.toml` gains only `[security].role_isolation = false` with its comment (ADR-2122); no other key moved. `[skills.ontology.condense]` and the Loom door are untouched, and the decision holds.
Re-verified by `git diff 0919dc39a..055c06ff6 -- <verified_paths>`. No re-implementation was needed. The image is unverified until the owner's rebuild.

## Re-verification — 2026-10-03 (`d3ff8e9a876e6b026b543f8824487e002e04cfa0`)

Tripped by the G-5 Q15 correction (`custody/w8-key-split`). `agentbox.toml` changed only in the trailing comments of two allowlist entries: `b41654017f…2f7a` is relabelled as the operator's NIP-07 31403 decision signer (it is `[sovereign_mesh.operator].pubkey_hex`), not visionclaw-server, and the `11ed6422…663c` entry in `[interaction_plane.proxy]` notes that its Podkey-vault copy is to be replaced by K_browser. No key, value, table or list member moved. `node scripts/agentbox-config-validate.js agentbox.toml` is valid with the same 5 advisory warnings as `origin/main` (`0919dc39a`). Decision and status unchanged.

## Re-verification — 2026-10-03 (`3b54129631067277f6363309b01cce485faa027a`, custody integration head)

Tripped by the custody integration (`custody/integration`: W0, W1, W5, W3, W7a, W8, W2, W9 and
the integration resolutions, ADR-2122). Since `d3ff8e9a8` the governed paths changed as follows. `agentbox.toml` gains `[security].role_isolation = false` with its comment (`49961f88c`, ADR-2122); no other key changes.
No Loom URL or consumer of the :8084 door changes. The decision holds. Re-verified by `git log d3ff8e9a8..3b5412963 -- <verified_paths>`
and the integration gates. Nix was not evaluated in this container; the image is unverified
until the owner's rebuild.

## Re-verification — 2026-10-03 (`f93586b9e52fda0d0b367881e2d2ff3014509faf`, custody W2b/W4)

Tripped by `f93586b9e` (custody W2b and W4: the at-rest migrate/revert and the sidechain state move). `agentbox.toml` changes only in the comment above `[security].role_isolation = false`: it no longer says the identity port and the custody migration are absent, and names what is built (W3, W2b, W4) and what is owed (W3b). No key or value moves. The Loom door and the model URL behind it are untouched. The decision holds. Re-verified by `git log 3b5412963..f93586b9e -- <verified_paths>`.

### Re-verification — 2026-10-03 (poker house seat, PR #14)

`f93586b9e..b41d9486c`: `agentbox.toml` gains `[poker_citizen]` (`enabled = true`, key and state under `sidestr/agents`, the forum relay, `daily_cap = 20000`) (`55b9fe9f6`). Nothing this record governs (ADR-2023 — The Loom is a façade — consumers hold the :8084 door and the model is a swappable URL behind it) reads the new table or program. The decision holds. Re-verified by `git log f93586b9e..b41d9486c -- <verified_paths>`.

### Re-verification — 2026-10-03 (ab-poker-citizen role)

`b41d9486c..4ea3181b5` changes one governed line: `agentbox.toml` `[poker_citizen].state` becomes a comment (the runner's default is the same path flag-off), for the poker seat's role (`4ea3181b5`). Nothing this record governs (ADR-2023 — The Loom is a façade — consumers hold the :8084 door and the model is a swappable URL behind it) reads that key. The decision holds. Re-verified by `git log b41d9486c..4ea3181b5 -- <verified_paths>`.

### Re-verification — 2026-10-03 (ruflo-console gate, `451823ca8`)

`4ea3181b5..451823ca8`: `agentbox.toml` adds `[toolchains].ruflo_console = false`. Nothing this record governs (ADR-2023 — The Loom is a façade — consumers hold the :8084 door and the model is a swappable URL behind it) changes meaning. The decision holds. Re-verified by `git log 4ea3181b5..451823ca8 -- <verified_paths>`.

### Re-verification — 2026-10-03 (ruflo memory governed, 1fc26c786)

`451823ca8..1fc26c786` (nothing in the governed paths moved before `09e6271e9`): `agentbox.toml`: `34f322740` adds `[sidechain].faucet_units = 1000`/`faucet_sats = 2000`; `29bff6d94`, `5241b28e7` and `aeca58df6` switch `[sidechain.dreamlab-txbt4]` on (`enabled = true`, `interval = 60`, `peg_script`); `bde96a334`/`f2dfc5bfa` add `[poker_citizen.dreamlab-txbt4]` (the BLAKES7 seat on `:3451`, `asset_id`); `18a85577c` adds `[poker_coach]`; `a2ffa05eb` moves `[toolchains].ruflo_console` beside `ruflo` and sets it `true`. `mcp/servers/lib/ontology-retrieval.js` did not move; `loom_url`, `loom_model` and `loom_max_tokens` are unchanged. One new consumer appears: `[poker_coach].llm_url = "http://192.168.2.132:8084/v1"` holds the `:8084` door, with `[poker_coach].model` naming what the endpoint expects (`18a85577c`) — the façade contract this record requires, not a second door. Nothing this record decides (ADR-2023 — The Loom is a façade — consumers hold the :8084 door and the model is a swappable URL behind it) changed. The decision holds. Re-verified by `git diff 451823ca8..1fc26c786 -- <verified_paths>`.

## Re-verification — 2026-10-07 at cca7ea3b151be3ea44907581d40271c714b07dd0

`mcp/servers/lib/ontology-retrieval.js` is unchanged since `1fc26c786`, so the `LOOM_FACADE_URL` seed and expand path and the ordinary VisionClaw selection when it is unset (`:105`, `:483-486`) stand. In `agentbox.toml`, `e4e4f5fb6` raises `[dream_machine].zai_max_tokens` to 131072. That is the dream engine's direct Z.AI provider, not a Loom consumer and not a raw model port. `a449138f2` changes only `[integrations.comfyui_external].enabled`, and the remaining hunks (forum governance, RuVector flags, `[diagram_review]`, `label_log`) are unrelated. The façade entries have moved but their values are unchanged: `loom_url = "${LOOM_BASE_URL}"` at `agentbox.toml:2298`, `loom_model = ""` (façade discovery) at `:2301`, `loom_max_tokens = 32768` at `:2305`, and the condense `endpoint = "${LOOM_BASE_URL}"` with its façade comment at `:887`. No consumer gains a raw model address. The ADR-051 distillation server is still not discrete, so `implementation_status: partial` stands. The decision holds.

## Re-verification — 2026-10-13 at `044f1d689`

The decision holds. Every claim below was checked against the code, and the tripped hunks are unrelated to it.

Claims checked:

- Consumers call ${LOOM_BASE_URL} facade, never a raw model port
- condense endpoint = ${LOOM_BASE_URL} with facade comment
- ontology-retrieval.js uses LOOM_FACADE_URL for seed/expand with transparent VisionClaw fallback when unset
- dream_machine loom_url/loom_max_tokens
- model behind the Loom currently qwen3.8-27B (descriptive)

Evidence:

- agentbox.toml@218dc12c3:1029 endpoint="${LOOM_BASE_URL}" # Ontology Loom facade; :2489 loom_url="${LOOM_BASE_URL}"; :2496 loom_max_tokens=32768
- mcp/servers/lib/ontology-retrieval.js: git diff --stat empty; :105,:126,:492 LOOM_FACADE_URL + loom_facade_url_unset_visionclaw_selected
- Only new Loom-related hunk: [vault] loom_url="http://192.168.2.132:8084" (the :8084 door, the facade; no :8085/.48 anywhere in agentbox.toml per grep) plus loom_sync/loom_host for ADR-2140
- qwen3.8-27B alias confirmed by workspace CLAUDE.md (loom-model container)

Commands run: `grep -n 'loom_url|8085|192.168.2.48' on agentbox.toml@218dc12c3`

Not checked, and notes: Pre-existing doc drift, not caused by this diff: the body still says loom_model = "qwen3.8-27B" (lines 75, 81, 200) but the manifest has loom_model = "" (facade discovery, line 2492; already so at cca7ea3b1); the 2026-10-07 re-verification already records this. Optional tidy-up only.

Checked at `218dc12c3` by reading each claim against the code, not by the staleness diff alone. Stamped at `044f1d689`, which adds only the gate fixes in `config/custody/env-classes.json`, the `check-manifest-catalogue` baseline, `services/agentbox-vex`'s README and licence notice, a stale `agentbox.toml` comment, a stale `paths` example in the ontology-augment docs, and the grounding test's stub.

**Re-verified 2026-10-16 at `efa293b8799b`.** The only change to a governed path is the sidecar-first Blender work (ADR-2142): `agentbox.toml` gains `[skills.spatial_and_3d].blender_local = false`; `flake.nix` narrows one `lib.optionals` condition (`wrapGpuBin pkgs.blender` now needs `blender && blender_local`), adds one `ENABLE_BLENDER_LOCAL` env line and reworks a comment; `schema/agentbox.toml.schema.json` gains the `blender_local` boolean; `management-api/lib/system-manifest.js` gains a `blender-local` catalogue entry and a corrected `blender-mcp` summary. No Loom endpoint or `[loom]` key is touched. The decision holds. Re-verified by `git diff <previous verified_commit>..efa293b8799b -- <verified_paths>`; no re-implementation was needed.

**Re-verified 2026-10-17 at `e8d59c23c`.** The only change on a governed path since the previous verification is the flat-vault pages default (agentbox `a2c6d5520`, ADR-2028 amendment; Ontomark ADR-OM-007): `[vault].pages = "."` in `agentbox.toml` and the default manifest, the schema default and description for that key, the entrypoint deriving `VAULT_PAGES`/`VAULT_WORKING_PAGES` from it, and the ontology skills' corpus-verb names (`ontomark find|retrieve|tree`). None of it touches this record's decision. Re-verified by `git diff efa293b87..e8d59c23c -- <verified_paths>`; no re-implementation was needed.

Re-verified 2026-10-17 against `f33c4fc030d199ce957f7ba274d428bc6475c159`: the governed-path delta from the flat-vault amendment is the DeepSeek model/default and MCP metadata refresh plus ownership reconciliation for the OpenCode state directory. The reviewed change preserves this record’s capability, identity, memory, vault and isolation invariants; status axes are unchanged.

Re-verified 2026-10-19 at `3acd4fa08f06e2c4543debd46f0ce51605033d3e`: the reviewed delta adds the collaboration and welfare floor (ADR-2144) — one new manifest key `[claude_code].floor`, a floor block and managed-path projection in the entrypoint's instructions and Codex-append sections, two `instructions-project` flags in `agentbox-manifest`, and `config/hooks/decline-recorder.cjs`. No ingress, role isolation, durable adapter, retrieval, skill-routing or compaction mechanism this record governs is changed; its gates pass unchanged. Existing status axes are retained.

Re-verified 2026-10-20 at `61f27d5b375f9838ef7b7334e3f984d0d4a9ea70`: reviewed the governed-path delta for the managed floor (ADR-2144) and alpha.17 forge/proxy launcher (ADR-2145). The schema and capability catalogue now register these settings, with boot-class floor projection and rebuild-class forge/proxy changes. Bridge path dependencies use the same alpha.17 source as the server; the independent core-only registry dependency retains its upstream pin. Claude Code 2.1.304 and Codex 0.163.0 retain the full upstream package resources. Manifest validation, all 94 catalogue gates, 37 targeted Node tests, 12 instruction-layer assertions and skill lint pass. No ingress publication, adapter dispatch, retrieval geometry, mount or role-isolation gate changes. Build and activation evidence is pending; existing status axes are retained.

Re-verified 2026-10-20 at `653b8b6387470eaa3be6c20e6dbd2208e538a985`: reviewed the merged activity-sink registration in the root entrypoint and profile projector, its default-off manifest gate, schema and boot-class catalogue entry. The hook remains inactive; no sink URL, token or new prompt egress is configured. The independent managed floor remains on. Claude Code 2.1.304 and Codex 0.163.0 change pinned CLI resources, not the Jev/factrail hook protocol; their existing replay mechanisms are unchanged. Activity-sink and hook-registration tests pass (50), the Rust projector suite passes (196), manifest validation and all 95 catalogue gates pass, and the generated egress register is in sync. No changed ingress binding, mount, role isolation, retrieval geometry or adapter dispatch. Build and activation checks remain pending. Existing status axes are retained.


## Re-verification — 2026-10-21

The manifest diff only selects minimal thinking and a 20-minute cap for the final deepsec sweep; feature gates, identity policy, corpus paths and memory geometry are unchanged. Manifest validation, the 95 catalogue gates, 45 agent-reconciliation checks and 25 role-supervisor checks pass. This is source verification; image activation and live checks remain separate deployment evidence.


Re-verified 2026-10-29 at `00039efb1e4a70402df86ad19cf76894fe3b9a8f` for ADR-2155. Reviewed the typed-decision activation diff against this record: the changed manifest, bootstrap, catalogue or source-pin hunks do not alter its governing boundary. Existing status axes and runtime evidence limits are retained. No image or service activation is claimed.

Re-verified 2026-10-30 at `29a4b4939`: the agentbox.toml delta is three lines inside [system_one] only (bind 0.0.0.0:8094, network = true, local_only = []); this record's sections are untouched.

Re-verified 2026-10-30 at d0e9ca786: the only change to the governed paths is the new `[system_one].skill_list_at_least` key and its schema property (router runner-up listing, ADR-2091); no section this record governs changed.

Re-verified 2026-10-31 at `b65c3d4ed`. Governed paths changed: `agentbox.toml`: comments only: corpus verbs named as `ontomark`, flat-layout wording (`f4beec643`, `7aa9365d4`). No section this record governs changed; the decision holds. Re-verified by `git diff d0e9ca786..b65c3d4ed -- <verified_paths>`; no re-implementation was needed. The image carries it at the next rebuild.

Re-verified 2026-10-31 at `97f298db5`: the only delta on this record's governed paths since the previous verification is the sprint-W7 additive work (ADR-2139 Decision 5 `state_budget_tokens`; ADR-2090 `bypass_projects`): new optional keys that default to today's behaviour, in agentbox.toml. None of it touches this record's decision. Re-verified by `git diff 753788564..97f298db5 -- <governed paths>`; status axes unchanged.

## Re-verification — 2026-10-31 (`1e41b64b624af97cf49771d08da82fbf3743acbd`)

Tripped by the W8 ADR-sprint changes. Governed-path delta since `753788564`: `agentbox.toml` gains only four `[model_routing.routes]` entries (`diagram-polish`, `diagram-narrative`, `diagram-synthesis`, `seal-review`) and a comment block (ADR-2130). No key, table or code path this record decides is touched, so the decision and status axes are unchanged. Judged from the diff (re-runnable: `git diff 753788564..1e41b64b6 -- agentbox.toml mcp/servers/lib/ontology-retrieval.js`; re-run at integration and the summary above matches it), not by re-running this record's own acceptance checks.

Re-verified 2026-10-31 at `2f15c531b02b8f8393d68d29ce3491712bdd862c` (W7 and W8 integration, `adr-sprint/w78`). Governed-path delta since `97f298db5`: `agentbox.toml`: the four `[model_routing.routes]` diagram routes with their comment block (ADR-2130), and a wording fix on the `bypass_projects` comment (brackets forbidden, scoped to skill routing; ADR-2090). Read from the diff and checked against the merged tree's gates (cargo, jest, validator); nothing it changes is a key, table or code path this record decides, so the decision and status axes are unchanged. Re-run: `git diff 97f298db5..2f15c531b -- agentbox.toml`.

## Re-verification — 2026-11-01 (`cc949bb79`)

Governed-path delta since `2f15c531b` is the RuVector Postgres credential custody change (ADR-2164 amendment 2), nothing else:

- `agentbox.toml`: the two `conninfo` URLs drop the `@@RUVECTOR_PG_PASSWORD@@` placeholder password, with their comments.

Nothing this record decides is changed; its status axes are unchanged. Re-run: `git diff 2f15c531b..cc949bb79 -- agentbox.toml`.

## Scoped source re-verification — 2026-11-03

Verified source commit `c1b0c700c42596d35a1faba3074b667c1928d8fb`.

Only agentbox.toml changed: AQE is enabled and Deepsec comments name VisionCraft. No Loom URL, port, model or ontology-retrieval code changes. AQE is not configured to use the Loom or bge embedding endpoint. Manifest validation passes. This is source-delta verification, not a new live Loom probe; existing status axes retain their prior scope.

Re-verified 2026-11-05 at `3beca506c` for ADR-2177: the only change to this record's governed paths since its last stamp is ADR-2177's additive SuperSplat hunk (a gated package set and supervisor block, one toml/schema key, a skill registration); this record's decision is unaffected.

Re-verified 2026-11-10 at `571c0ad43` (PR #45, ADR-2191, the Bend toolchain). Governed-path delta since `e2b49adfc`: `agentbox.toml` gains `[toolchains].bend = true`. Every hunk is an addition. The change adds a gated language toolchain and no listener, published port, mount, volume, supervisor program, secret, identity, model route, vault path, registry entry or Nostr kind, and it alters no existing gate, so what this record decides is not touched. CI on that commit passed the flake evaluation on both architectures, config validation with the TUI round trip, the contract and adapter suites and the custody rehearsal. Re-run: `git diff e2b49adfc..571c0ad43 -- <verified_paths>`.

Re-verified 2026-11-11 at `237178730` (ADR-2192, ADR-2193, ADR-2194 at `04638a618`; ADR-2195 at this commit). Governed-path delta since `571c0ad43`: `agentbox.toml` gains `[skills.routing] scope = "all"` (ADR-2192) and `cad = false`, `cad_print = false` under `[skills.spatial_and_3d]` (ADR-2195). The changes add a routing scope setting, a launcher for PID 1, one Rust skill tool and a gated-off CAD feature. They add no published port, mount, volume, secret, identity, model route, vault path, registry entry or Nostr kind, and alter no existing gate, so what this record decides is not touched. Run on this commit in the container: the configuration jest suites (294 passed), `skill-lint`, `skill-count-check`, the manifest validator, the egress register check, the secret inventory, the crate licensing check, the role-isolation and runtime-contract shell tests, `python-runtime-path` and `cad-launcher`. The flake was NOT evaluated (no Nix in the container) and no image has been built from it. The decision and status axes are unchanged. Re-run: `git diff 571c0ad43..237178730 -- <verified_paths>`.

Re-verified 2026-11-11 at `1e7d1d2b2`. Governed-path delta since `237178730`: `agentbox.toml` only, where `[skills.spatial_and_3d]` `cad` and `cad_print` go from `false` to `true` (ADR-2195, operator's decision) and their comment is reworded. No other key changes. The gated additions this turns on are the ones the previous note describes as gated off: the CAD launcher, wheelhouse and Xvfb in `spatialPackages`, `[program:cad-engine]`, the `/usr/share/fonts` links and, for `cad_print`, OrcaSlicer. None has been evaluated or built. The manifest validator and `tests/config/cad-launcher.test.sh` (35) pass on this commit.

Re-verified 2026-11-11 at `a1d16473e` (skill-estate audit). Governed-path delta since `1e7d1d2b2`: `agentbox.toml` sets `[system_one.consumers].skill_intent = false` (it doubled each routed turn's input for a blind pick that was never adopted; identical picks on the 86 labelled cases at half the cost) and rewords one comment under `[skills.routing]` (the hook is registered with an 8 s timeout); no other key changes. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint and its self-test, skill-count, routing-table, the manifest validator, the router jest suites (104) and configuration jest (301), corpus and parity tests (the corpus's baked-versus-repo comparison fails in this container until the next rebuild carries the new descriptions; CI has no baked tree and skips it). The decision and status axes are unchanged.

Re-verified 2026-11-11 at `924f4282a` (ADR-2196). Governed-path delta since `a1d16473e`: `agentbox.toml` rewords the `[skills.routing].label_log` comment to record that EXP-B8 is over (the key was already `false`); no key changes. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (124), skill-count, routing-table, the manifest validator, router and configuration jest, the corpus test (its baked-versus-repo comparison fails in-container until the next rebuild), and the agentbox-manifest and podcast-ingest cargo tests. The Nix changes are not evaluated or built. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `0ed05167b` (ADR-2196, removal of the dead `skills.browser.playwright` switch). Governed-path delta since `924f4282a`: `agentbox.toml` removes `[skills.browser].playwright` and its comment (the key was `false` and drove no skill). No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator, manifest catalogue, configuration jest (301), agentbox-manifest cargo tests (235), skill lint (124). The flake edits are two whole-line deletions, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `f475e0b8e` (ADR-2196, removal of the dead `skills.browser.qe_browser` switch). Governed-path delta since `0ed05167b`: `agentbox.toml` removes `[skills.browser].qe_browser`. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator (live and default manifests), manifest catalogue, configuration jest (301), the TUI non-interactive validation (5), agentbox-manifest cargo tests (235). The flake edit is one whole-line deletion, not evaluated. The decision and status axes are unchanged.

## Scoped source check — 2026-11-16

The only change to this record's governed paths since its previous `verified_commit` is `25f751250` (the diagram-review audit leg: `[diagram_review]` keys `gemini_*` renamed `audit_*` with aliases, `producer_family` added, system-manifest and setup-seed text, a supervisor comment; ADR-2131 amendment of the same date). Checked mechanically: nothing else touched these paths in between. The change does not concern this record's decision, and its claims were not otherwise re-read. Decision and status axes are unchanged.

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

## Re-verification — 2026-11-23 (2) at `538c223973ee1aa1fb18a7521b5ea91d3e9535ac`

Governed delta since `469e55367`: `agentbox.toml`. The delta is the poker house seat's optional operator alert (`e59b51980`), plus the seat binary pin (`538c22397`, `lib/poker-citizen.nix`, not a path this record governs). `agentbox.toml` gains one commented-out `# alert_pubkey = ""` line under `[poker_citizen]` (`:2098`); no key or value changes, and lines after `:2095` sit one lower (`role_isolation = false` is now `:2616`, was `:2615`). Every hunk is additive: one optional key under `[poker_citizen]` and `[poker_citizen.<name>]` and one environment projection; the seat opens no listener and adds no program, port, mount, volume or manifest gate. Nothing this record decides (The Loom is a façade — consumers hold the :8084 door and the model is a swappable URL behind it) reads `alert_pubkey` or `POKER_CITIZEN_ALERT_PUBKEY`. Review trigger: not fired.

Judged from `git diff 469e55367..538c22397 -- agentbox.toml`, the hunks read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Re-verification — 2026-11-25 at `baad4cdc100777f84f09edce22698fb9573858b9`

Governed delta since `538c22397`: `agentbox.toml` only, one line. `d6b019afb` sets `[features.jev_compaction].cache_warm` from `"compact"` to `"off"` (`agentbox.toml:809`): an idle session near prompt-cache expiry is no longer compacted; threshold compaction (`compact_at_percent`, `compact_at_tokens`) and `enabled = true` (`:802`) are unchanged. The hunk is line-count neutral, so no `agentbox.toml:NNNN` citation moves.

This record makes the Loom a façade: consumers hold the :8084 door and the model behind it is swappable. The consumers that hold `${LOOM_BASE_URL}` are unchanged: `endpoint = "${LOOM_BASE_URL}"` is now at `agentbox.toml:1174` and `loom_url` at `:2679` (the `:807` and `:2004` citations in the 2026-10 section are as of their own commit). The changed line is two lines below where that section cited `:807` and names no endpoint. Claim still true.

Checked with `git diff 538c22397..baad4cdc1 -- <verified_paths>` (the one hunk above), a search of this record for `cache_warm`, cache-warm, prompt-cache and idle-compaction claims (none), `scripts/agentbox-config-validate.sh agentbox.toml` (valid, 6 advisory warnings) and `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Re-verification — 2026-11-27 at `b8240a223a8d61a1aecd3df139f0636e3a9f42aa`

Governed delta since `baad4cdc1`: `agentbox.toml` only, one line. `b8240a223` sets `[features.jev_compaction].fallback` from `"rules"` to `"summary"` and extends that line's comment (`agentbox.toml:824`): a compaction that cannot get under the trigger now hands over to Claude Code's built-in summary instead of being installed. The same commit repins factrail to 0.1.3 in `lib/factrail.nix`, which is not a governed path of this record. The hunk is line-count neutral, so no `agentbox.toml:NNNN` citation moves.

This record decides: The Loom is a façade — consumers hold the :8084 door and the model is a swappable URL behind it. `fallback` under `[features.jev_compaction]` is read only by the factrail projection in `config/entrypoint-unified.sh`; nothing this record decides reads it, and this record makes no claim about the compaction fallback. Claim still true.

Checked with `git diff baad4cdc1..b8240a223 -- <verified_paths>` (the one hunk above), a search of this record for claims about the compaction `fallback` (none), `scripts/agentbox-config-validate.sh agentbox.toml` (valid, 6 advisory warnings) and `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Scoped derived-writer resume verification — 2026-12-03

Reviewed the governed delta through `19d3a02451c316b3e96424c251f615ed752740f4`: `agentbox.toml`. `[memory_learning].aggregate_sweep` and `pattern_distillation` return from `false` to `true` now that the ADR-2228 vocabulary rewrite is applied, and the comment above them is replaced; no other key changes. Nothing this record governs (ADR-2023 — The Loom is a façade — consumers hold the :8084 door and the model is a swappable URL behind it) reads the new table or program. The decision holds. Re-verified by `git log f93586b9e..b41d9486c -- <verified_paths>`.

### Re-verification — 2026-10-03 (ab-poker-citizen role)

`b41d9486c..4ea3181b5` changes one governed line: `agentbox.toml` `[poker_citizen].state` becomes a comment (the runner's default is the same path flag-off), for the poker seat's role (`4ea3181b5`). Nothing this record governs (ADR-2023 — The Loom is a façade — consumers hold the :8084 door and the model is a swappable URL behind it) reads that key. The decision holds. Re-verified by `git log b41d9486c..4ea3181b5 -- <verified_paths>`.

### Re-verification — 2026-10-03 (ruflo-console gate, `451823ca8`)

`4ea3181b5..451823ca8`: `agentbox.toml` adds `[toolchains].ruflo_console = false`. Nothing this record governs (ADR-2023 — The Loom is a façade — consumers hold the :8084 door and the model is a swappable URL behind it) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped JunkieJarvis-investigation verification — 2026-12-04

Reviewed the governed delta through `7903ea59bcda09fa6bf8387434bc87baabd5913d`: `agentbox.toml` adds one flat key, `[sovereign_mesh].junkiejarvis_investigate = true`, with its comment, directly after `junkiejarvis_clarify_before_acting`; no other key changes. The key gates the JunkieJarvis problem investigator (ADR-2088 amendment) and fails closed. Nothing this record governs (The Loom is a façade — consumers hold the :8084 door and the model is a swappable URL behind it) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped qwen4 model-id verification — 2026-12-04

Reviewed the governed delta through `9516b9cb30ead73da53f83f4848dd89c1e0d04e3`: `agentbox.toml` changes three model ids from Qwen3.8 names to `qwen4-35b-a3b` (`[skills.ontology.condense].model`, the Loom rung of the `diagram-polish` route, `[poker_coach].model`); no key is added or removed. The Loom now serves Qwen4-35B-A3B and its façade answers any model name, so these are naming changes behind the model-swap door. Nothing this record governs (The Loom is a façade — consumers hold the :8084 door and the model is a swappable URL behind it) changes meaning; the decision holds. Activation is not claimed by this source check.
