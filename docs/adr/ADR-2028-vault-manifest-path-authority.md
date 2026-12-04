---
id: ADR-2028
title: "`[vault]` in agentbox.toml is the single path authority for the authored corpus; no consumer hard-codes a Logseq path"
date: 2026-09-02
decision_status: accepted
implementation_status: complete
activation_status: live
supersedes: []
superseded_by: []
verified_commit: 9516b9cb30ead73da53f83f4848dd89c1e0d04e3
verified_paths: [agentbox.toml, setup/agentbox.default.toml, schema/agentbox.toml.schema.json, config/entrypoint-unified.sh, mcp/servers/lib/ontology-local.js, mcp/servers/lib/ontology-index-build.js, scripts/ontology-condense-scheduler.mjs, scripts/ontology-condense-refresh.sh, skills/podcast-knowledge-ingest/SKILL.md, skills/ontology-core/SKILL.md, skills/ontology-enrich/SKILL.md, skills/ontology-augment/SKILL.md, skills/web-summary/SKILL.md]
owner: jjohare
review_trigger: any new skill, MCP server, or supervised program that reads or writes authored markdown
repo: agentbox
domain: BASELINE-container
lineage: ADR-2003 (manifest-driven composition), ADR-2008 (single source of truth + reconciling projector), legacy ADR-113 (condensation trigger on the corpus)
---

# ADR-2028 — `[vault]` is the single path authority for the authored corpus

## Scoped manifest re-verification — 2026-12-03

Compared with `263a41bce`, the parsed manifest changes only
`memory_learning.aggregate_sweep` and `pattern_distillation` from true to false
for the owner-approved ADR-2228 maintenance pause. All other manifest values
are identical; this record's mechanism and existing acceptance/activation claims
are unchanged. Schema validation and the temporary maintenance/endpoint/backfill
guards pass. This is source-scope evidence, not a new runtime acceptance event.

## Scoped faucet-asset verification — 2026-12-01

Reviewed the governed delta through `fc10fcfe6c55087a48724524490a86d9bd097714`: `agentbox.toml`, `schema/agentbox.toml.schema.json`. `[sidechain.<name>]` gains `faucet_asset` and `faucet_units`, projected as `SIDESTR_FAUCET_ASSET` / `SIDESTR_FAUCET_UNITS` into that chain's faucet program (the schema declares both on `[sidechain.dreamlab-txbt4]`), and `sidestr:dreamlab-txbt4` now grants BLAKES7 beside its sats. Nothing this record governs (`[vault]` is the single path authority for the authored corpus) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped forum-v2 relay verification — 2026-12-01

Reviewed the governed delta through `9588fda5997abaf3224c73428852fa9c5860b363`: `agentbox.toml`, `setup/agentbox.default.toml`. The change repoints every forum consumer from the retired v1 workers to the v2 workers (`forum_relay_url`, `forum_auth_api`, the governance and poker relay values, code defaults, identity-port relay allow-lists), adds the `check-no-v1-forum-endpoints` invariant and corrects the JunkieJarvis start-up log's brain label. Nothing this record governs (`[vault]` is the single path authority for the authored corpus) changes meaning; the decision holds. Activation is not claimed by this source check.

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

Reviewed the governed-path delta through `7b610b630f256ae673c3d950d04690781fdcdd2a`: `agentbox.toml`, `schema/agentbox.toml.schema.json`, `setup/agentbox.default.toml`, `skills/ontology-enrich/SKILL.md`.
Shared composition changes are limited to gated glTF tooling, Home Assistant
manifest/schema/catalogue and custody registration, and four npm CLI pin/lock/hash
tuples. The Home Assistant lifecycle is separate from Agentbox; its rebuild now
keeps the live service and cached layers until a successful build. Existing
Agentbox supervisor, role, adapter, mount, ingress and retrieval policies are
unchanged. Setup/schema, custody, 45 agent-registry checks, 25 supervisor
contracts, OAuth/persistence/ingress tests and Ruflo no-mods/memory guards pass.
Ontology authoring guidance now requires acyclic prerequisites and the released conflict check; it does not change vault roots or guarded write authority.
Existing decision/status axes and unrelated acceptance limits are retained;
this scoped review does not claim a fresh whole-system rehearsal or a completed
real-codebase video/music acceptance run.

## Scoped consolidation check — 2026-11-22

Compared every governed path since the previous verification. The only changes
are the description of `user_cron.enabled` in the shared schema and, where
governed here, its explicit default-off setup seed. No existing value, authority,
privacy boundary or runtime implementation governed by this decision changes.
The setup drift suite passes 8/8. This is source verification, not activation.

## Scoped re-verification — 2026-11-22

Reviewed the governed delta through `8482214befe8ee2f40cd35e422ac43c78e392a7c`:
the podcast skill documents page-hash freshness, valid private working notes
and exact judged-page proposals (ADR-2213). It still uses the exported
`VAULT_*` paths; no corpus path, manifest value or boot precedence changes.
The promoter's 182 offline Rust tests and 11 proposal tests pass. Existing
status axes and unrelated acceptance boundaries remain unchanged; no live
corpus refresh or proposal was executed.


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

Reviewed at `350772de92685339dfff117e66088d8adeb44bec`; governed changes since the prior stamp: `agentbox.toml`, `setup/agentbox.default.toml`. The reviewed rollout is limited to the journal/review integration, its Codex cron PATH and the operator-approved zero-budget audit hold. The guard refuses even a zero estimate; no model is called by its tests. Review/transport tests (83), journal tests (43) and cron checks (21) pass. Existing decision/status axes and unrelated acceptance limits remain. In particular, the Codex audit stays off until turn/spend confinement is implemented; this is not its activation receipt.


## Scoped source check — 2026-11-14

Reviewed at `9ce9c2c2cd3be8e339139c7786657b5c3d158bc5`. Manifest, schema and template changes concern memory accounting, Gemini, spatial packages and session-plane wording. The boot diff adds memory projection, Antigravity provisioning and read-in-steps guidance, and removes obsolete AoE volume setup. Vault resolution is unchanged. The Decision now removes its obsolete legacy-variable override claim. Vault precedence checks pass 10 cases and consumer fallback checks pass 11; no corpus was published.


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

## Scoped source re-verification — 2026-11-03

Shared-file changes add pinned VisionCraft and direct AQE registration, retire
the unused precedent-bridge default, and extend governance custody/config
scrubbing. This record's own mechanism is retained; existing partial/staged
limitations and historical receipts are not promoted to new runtime acceptance.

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

Four agentbox surfaces hard-code `/home/devuser/workspace/logseq/...`:
the entrypoint (`config/entrypoint-unified.sh:504`), two MCP server libraries
(`mcp/servers/lib/ontology-local.js:22`, `ontology-index-build.js:15`), the
condensation scheduler, and the `podcast-knowledge-ingest` skill
(`SKILL.md:62-63`). The host project is moving the corpus to an Obsidian vault
(VisionClaw ADR-2040) whose root will be a different directory. Every
hard-coded path is a silent-degradation point: the consumer keeps "working"
against a stale tree.

## Decision

1. `agentbox.toml` gains a top-level `[vault]` section, schema-validated:

   ```toml
   [vault]
   root   = "/home/devuser/workspace/visionGraph/knowledge"   # vault root = the visionGraph corpus checkout, knowledge/ vault (bind-mounted)
   pages  = "pages"                            # authored pages, relative to root
   format = "obsidian"                         # obsidian only (logseq-legacy withdrawn 2026-09-22)
   tui    = "rune"                             # rune | none — see ADR-2029
   working     = "/home/devuser/workspace/visionGraph/working"      # second vault root (pages at <working>/pages)
   transcripts = "/home/devuser/workspace/visionGraph/transcripts"  # podcast transcript store, outside both vaults
   ```

   The corpus repo is `jjohare/visionGraph` (owner decision 2026-09-02, a
   history-preserving split of the archived `jjohare/logseq`): two sibling
   Obsidian vaults, `knowledge/` and `working/`, plus `transcripts/`. A
   layout with more than one vault root cannot be expressed by `root`
   alone, hence the two extra keys.

2. The entrypoint exports `VAULT_ROOT`, `VAULT_PAGES` (= `root/pages`),
   `VAULT_WORKING_ROOT`, `VAULT_WORKING_PAGES`, `VAULT_TRANSCRIPTS` and
   `VAULT_FORMAT` from the manifest for every supervised program and every
   tmux window. `VAULT_PAGES` is the sole corpus-path authority; the retired
   `ONTOLOGY_PAGES_DIR` and `AGENTBOX_VAULT_LEGACY_PATHS` variables are ignored.
3. Every consumer listed in `verified_paths` reads `VAULT_PAGES` /
   `VAULT_ROOT`; the former Logseq literals are deleted, not left as fallbacks.
   If `VAULT_ROOT` is unset **and** the manifest lacks `[vault]`, consumers
   log one clear line and disable themselves (fail-loud), mirroring the
   ADR-2004 adapter posture.
4. Skills that write pages (`podcast-knowledge-ingest`, `web-summary`'s
   note-link mode) emit the frontmatter format of the governing doc
   `project/docs/VAULT-corpus-format.md` §V2; `web-summary`'s default
   `format` becomes `obsidian`. The Logseq option was withdrawn on 2026-09-22;
   `obsidian` is the only format (see the Disposition, 2026-10-02).
5. `system-manifest` reports the resolved vault root and format so the
   management API and the doctor can show drift.

## Consequences

- One edit in the manifest relocates the corpus for every agent surface.
- Containers without a manifest vault report disabled, but the retained legacy override can still direct consumers to a corpus. That compatibility path must be shown separately.
- The skills directory prose (`SKILL-DIRECTORY.md`, the ontology-* skills)
  changes from "Logseq" to "vault" wording; historical archive docs are left
  untouched.

## Verification

2026-09-02 on the `obsidian` branch: `bash -n config/entrypoint-unified.sh`
clean; the `_ab_toml_*` manifest readers were hoisted above the Stage A/B
dispatch and `_ab_vault_resolve` exports `VAULT_ROOT`/`VAULT_PAGES`/
`VAULT_FORMAT`/`VAULT_TUI` before `exec supervisord` and appends them to
`/run/agentbox/runtime-env.sh` (the channel bash/fish shells and tmux windows
already source); verified against the live manifest (`tui=rune`), the
vanilla default (`tui=none`), a manifest without `[vault]` (one
`[vault] disabled` line, `VAULT_ROOT` unset) and an unreadable manifest
(same, fail-open). `npm run test:vault` — 20/20 for
`mcp/servers/lib/vault-frontmatter.js`. Schema validator: both manifests
valid. `scripts/ci/check-no-logseq-paths.sh` (wired into
`.github/workflows/invariants.yml`) passes and was shown to fail on a
planted literal. `management-api/lib/system-manifest.js` carries the
`vault` catalogue entry (`apply_class: boot`; the Rune package is
`rebuild`-class under ADR-2029) and reports the resolved root/pages/format.
`implementation_status: partial`; `activation_status: staged` until the
next container boot runs the new entrypoint.

## Closeout extension — 2026-09-04

CP-01/02/06/08. Owner remains jjohare with vault/runtime maintainers. An isolated call to the actual resolver with no manifest vault retains ONTOLOGY_PAGES_DIR while setting AGENTBOX_VAULT_ENABLED=0. Consumers prefer that override. Implementation changes to partial for the broad all-consumers-disabled claim; the manifest projection itself remains implemented.

**Acceptance condition:** Define and test manifest/environment/legacy precedence, disabled-with-override behaviour, path relocation and consumer read identity. Include namespaces, private pages and absent roots; removing old path literals is not proof of equivalent inclusion. Reopen on resolver, consumer, launcher, storage or TUI changes. Both shell files pass syntax checking; no live terminal/editor or image activation test ran. See the [vault review](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/authored-vault-transition.md#runtime-path-overrides-and-notes-launch) and [source/probe receipt](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/evidence/vault-path-probe.json).

## Acceptance progress — 2026-09-05

- **Implemented** — `_ab_vault_resolve()` in `config/entrypoint-unified.sh` now
  documents and enforces an explicit three-tier precedence in its comment block:
  (1) the manifest `[vault]` projection is the highest authority — `VAULT_PAGES`
  is always the manifest's, whatever the inherited environment said; (2) an
  explicit environment override is honoured ONLY while the vault is enabled, or
  under the new opt-in `AGENTBOX_VAULT_LEGACY_PATHS=1`; (3) the deprecated
  `ONTOLOGY_PAGES_DIR` is CLEARED (exported empty) with one clear warning naming
  the path and the opt-in when `AGENTBOX_VAULT_ENABLED=0` and no opt-in is set,
  so no consumer can silently fall back while the system reports the vault
  disabled. Behaviour with the vault enabled is unchanged (the override still
  applies, now with a note). All four consumers were given the matching guard and
  fail clearly instead of using a legacy path: `ontology-local.js` refuses the
  override and serves an empty index with a `REFUSING corpus path …` line;
  `ontology-index-build.js` and `scripts/ontology-condense-refresh.sh` exit **2**
  and leave the index and PUSH cache untouched; the scheduler returns
  `error/legacy-path-vault-disabled`, exits 2 for `--once`/`--dry-run` and stops
  the loop (a refused path is a configuration error, not a transient fault, so
  the house fail-open rule does not apply). An explicitly typed `argv` pages dir
  is still honoured — with a warning — because it is not a silent fallback.
  Incidental fix in `ontology-condense-refresh.sh`: `exec 9>"$LOCK" 2>/dev/null`
  had permanently re-pointed the whole script's stderr at `/dev/null`, swallowing
  every diagnostic it printed; stderr is now saved on fd 8 and restored after the
  lock attempt.
- **Tests and results** — new `tests/config/vault-path-precedence.test.sh`
  extracts the ACTUAL `_ab_vault_resolve` from `config/entrypoint-unified.sh`
  (same anchored `^_ab_vault_resolve\(\) \{ … ^\}` extraction as
  `vault-path-probe.py`) with a stub `_ab_toml_val`, and also drives the shell
  consumer: **13 passed, 0 failed, exit 0** — no-vault+no-override;
  no-vault+legacy-override (cleared, warning naming the path AND the opt-in);
  no-vault+legacy-override+`AGENTBOX_VAULT_LEGACY_PATHS=1` (retained, says so);
  vault-present with a competing env override (manifest wins for `VAULT_PAGES`,
  tier-2 override still honoured and noted); vault-present with no override
  (derived); relocation; relocation with a stale Logseq-era override still set.
  New `tests/config/vault-consumer-fallback.test.mjs` runs each JS consumer as a
  child process against throwaway fixture corpora: **13 passed, 0 failed, exit
  0** — refusal, opt-in honouring, vault-enabled behaviour unchanged, typed-argv
  warning, and the scheduler's exit codes. `bash -n` and `node --check` clean on
  every file touched.
- **Receipts** —
  `docs/estate-closeout/2026-09-05/adr-2028-vault-path-precedence.json`
  (both suites' full stdout, exit codes, syntax/`--check` results, source
  SHA-256s). No real manifest, vault or corpus was read or written.
- **Remaining** — not exercised here: namespace/private-page inclusion identity
  between a Logseq-era tree and the Obsidian vault (path precedence is not proof
  of equivalent inclusion), the podcast/transcript sibling roots, and activation
  on a booted image running the new entrypoint. `activation_status` therefore
  stays `staged` and `implementation_status` stays `partial`.
- **Governed paths changed** — `config/entrypoint-unified.sh` (the
  `_ab_vault_resolve` function and its comment block only),
  `mcp/servers/lib/ontology-local.js`, `mcp/servers/lib/ontology-index-build.js`,
  `scripts/ontology-condense-scheduler.mjs`,
  `scripts/ontology-condense-refresh.sh`,
  `tests/config/vault-path-precedence.test.sh` (new),
  `tests/config/vault-consumer-fallback.test.mjs` (new).

## Disposition — 2026-10-02

- **Suitability:** fits, needs revision
- **Priority:** P1 — this cycle (settle the proposed-ADR census, TODO "Proposed decision records"; CY-A4 ratchet to 20 Oct)
- **Why:** The image booted on 2026-10-01 projects the manifest: `/run/agentbox/runtime-env.sh` exports `VAULT_ROOT`, `VAULT_PAGES`, `VAULT_WORKING_*`, `VAULT_TRANSCRIPTS`, `VAULT_FORMAT=obsidian`, `VAULT_TUI=rune` and `VAULT_REPO`, all verified in this session. The text has fallen behind in three places. `logseq-legacy` is no longer a `format` value (only `obsidian`, per the ADR-2105 re-verification of `d6b976271`). The `repo` key and `VAULT_REPO` were added. The Logseq-to-Obsidian inclusion-equivalence item in Remaining is moot, because the converter is retired (host ADR-2117, TODO N-1). ADR-2107 now names the vault CLI as the agent door, building on this record.
- **Next:** Note the three revisions in an amendment, then it is ready to accept, with activation `live` on the runtime-env evidence above. **Accepted — owner decision 2026-10-02, Q8** (re-verified at `a238a3764`: `/run/agentbox/runtime-env.sh` exports all eight `VAULT_*` names, `VAULT_FORMAT="obsidian"`, `VAULT_TUI="rune"`). Revisions made in place: Decision 1's `format` comment and Decision 4 now say `obsidian` is the only format; Decision 2's export list is extended by the `repo` key's `VAULT_REPO` (added at `d6b976271`, ADR-2105 re-verification); the inclusion-equivalence item under Remaining (2026-09-05) is moot because the converter is retired (host ADR-2117). `implementation_status: complete`, `activation_status: live`.

## Re-verification — 2026-10-02 (`a48ea407a24185f7a4f654a35e66805778acbec8`)

Tripped by ADR-2078 (pods signer signs as the sovereign identity). `agentbox.toml` changes only in `[integrations.solid_pod_rs]`: `sign_requests` false→true and the comment block above it (ADR-2078); `config/entrypoint-unified.sh` changes only in Phase 3: an `AGENTBOX_IDENTITY_ROOT` default export before `nostr-pod-bridge bootstrap`, and a chown to devuser plus chmod 0600 of the bootstrap identity file after it (ADR-2078); `setup/agentbox.default.toml` carries the same single `sign_requests` change and comment block. It touches no section, key or phase this record governs, and the decision holds unchanged.
Re-verified by `git diff be358df7b..a48ea407a -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-10-02 (`f7465412de3d0d7a25fc1b6b2c8a72775490616d`)

Tripped by the `sidestr:dreamlab-txbt4` seal. `agentbox.toml` adds the `[sidechain.dreamlab-txbt4]` table, with `enabled = false`. No other key changed. `schema/agentbox.toml.schema.json` adds the `dreamlab-txbt4` object under `sidechain`. No other property changed. No `[vault]` key or vault schema property changed. **Decision unaffected.** `verified_commit` moves to the seal commit. Gates at that commit:

- the manifest validator is valid;
- `check-manifest-catalogue` passes;
- `tests/config/sidechain-genesis.test.sh` passes 7/7 and `sidechain-producer-gates.test.sh` 7/7.

## Re-verification — 2026-10-02 (`6db0ffc8df1e708047c210353f730d1f0427553d`)

Tripped by ADR-2097 (the sidestr payment rail). `agentbox.toml` gains one new table, `[payments.sidestr]` (ADR-2097), placed after `[skills.payment_router]`; no existing key, value or line above it moves; `schema/agentbox.toml.schema.json` gains `payments.properties.sidestr` only. Nothing this record governs is touched, and the decision holds unchanged.
Re-verified by `git diff f7465412d..6db0ffc8d -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-10-02 (`e434a7a596a3a0518c51b7da107d6e0831891910`)

Tripped by the sidechain health and witness change. `agentbox.toml` changed only in `[voice]`: `enabled` false → true, with a comment, so that the descriptive sidecar state matches the four running agentbox-voice containers (CY-A2, `scripts/ci/check-declared-vs-running.js`). No other key moved. `[vault]` is untouched. The manifest validator reports the file valid. Decision and status unchanged.

## Re-verification — 2026-10-02 (`e020264b54c6872ca98995c1adda18b8451a39af`)

Tripped by ADR-2097 (the rail keyed by chain). `agentbox.toml` changes only inside `[payments.sidestr]` (ADR-2097): its comment block, `chain_id` now `sidestr:dreamlab-txbt4`, and `producer_url` dropped in favour of the chain's derived port; `schema/agentbox.toml.schema.json` changes only `payments.properties.sidestr` (`producer_url` optional, `mirror_url` added). Nothing else this record governs is touched, and the decision holds unchanged.
Re-verified by `git diff e434a7a59..e020264b54c6872ca98995c1adda18b8451a39af -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-10-03 (`055c06ff69b2f53bf38a67d254c048bb03599fc8`)

Tripped by custody X-1 step 1 (W0 `custody/w0-bypasses` and W1 `custody/w1-role-accounts`). `agentbox.toml` gains only `[security].role_isolation = false` with its comment (ADR-2122); no other key moved. `config/entrypoint-unified.sh` changed only as follows. W0: the root boot `PATH` is store-only, the workspace cargo bin is appended for devuser shells only, Stage B is one-shot and the Docker socket is gated. W1: the role-custody lib is sourced, and the `/run/secrets` and supervisor-config steps are gated on `[security].role_isolation`; flag-off statements are verbatim (ADR-2122). `setup/agentbox.default.toml` and the schema gain only `role_isolation`. `_ab_vault_resolve` and the `[vault]` resolution are unchanged and still run before any consumer. The decision holds.
Re-verified by `git diff 0919dc39a..055c06ff6 -- <verified_paths>`. No re-implementation was needed. The image is unverified until the owner's rebuild.

## Re-verification — 2026-10-03 (`d3ff8e9a876e6b026b543f8824487e002e04cfa0`)

Tripped by the G-5 Q15 correction (`custody/w8-key-split`). `agentbox.toml` changed only in the trailing comments of two allowlist entries: `b41654017f…2f7a` is relabelled as the operator's NIP-07 31403 decision signer (it is `[sovereign_mesh.operator].pubkey_hex`), not visionclaw-server, and the `11ed6422…663c` entry in `[interaction_plane.proxy]` notes that its Podkey-vault copy is to be replaced by K_browser. No key, value, table or list member moved. `setup/agentbox.default.toml` received the same comment correction on its `b41654017f…` relay entry and nothing else. `node scripts/agentbox-config-validate.js agentbox.toml` is valid with the same 5 advisory warnings as `origin/main` (`0919dc39a`). Decision and status unchanged.

## Re-verification — 2026-10-03 (`275e12356319a9630846656580d497d53de3d38c`)

Tripped by custody X-1 step 1, W2 (`custody/w2-env-scrub`: `0965a9c8c`, `042115499`, `275e12356`; bypass 3, ROLE secrets out of PID 1's environment). `config/entrypoint-unified.sh` gains the W2 role-env block (`_AB_ROLE_ENV_VARS`, `_ab_role_env_capture` before the identity bootstrap, `_ab_role_env_scrub` on the line before `exec supervisord`, `_ab_role_key_file_own` in Phase 5c). Every function returns at its first line unless `[security].role_isolation` is on, so the flag-off boot is unchanged (RC-X1-06 compares the environment handed to supervisord byte for byte). The decision holds.
Re-verified by `git diff 055c06ff6..275e12356 -- <verified_paths>`. No re-implementation was needed. The image is unverified until the owner's rebuild.

## Re-verification — 2026-10-03 (`3b54129631067277f6363309b01cce485faa027a`, custody integration head)

Tripped by the custody integration (`custody/integration`: W0, W1, W5, W3, W7a, W8, W2, W9 and
the integration resolutions, ADR-2122). Since `275e12356` the governed paths changed as follows. `agentbox.toml` changed only in the trailing comments of two allowlist entries (`d3ff8e9a8`, the Q15 correction: `b4165401` is the operator's decision signer). `config/entrypoint-unified.sh` changed in a comment and a log line (the config's new name, `760ed01e4`). W2's role-env capture now runs `mkdir -p` on the secrets root and `mkdir -m 0700` on the role dir (`3b5412963`). That fixes shellcheck SC2174 and behaves the same. Both changes are reached only with the flag on. `setup/agentbox.default.toml` changed only in the same allowlist comment (`d3ff8e9a8`).
`[vault]` stays the single path authority; no vault path or consumer changes. The decision holds. Re-verified by `git log 275e12356..3b5412963 -- <verified_paths>`
and the integration gates. Nix was not evaluated in this container; the image is unverified
until the owner's rebuild.

## Re-verification — 2026-10-03 (`dc91e092ab646b4a825805b8229602ac8b15bad3`, custody W10)

Tripped by the W10 gap fixes on `custody/integration`. `config/entrypoint-unified.sh` (`dc91e092a`) gains `_ab_devuser_privilege_check` and its call after the docker-socket check; it reads files only and is a no-op with `[security].role_isolation` off. Nothing this record governs changes meaning. The decision holds. Re-verified by `git log 3b5412963..dc91e092a -- <verified_paths>`. Nix was not evaluated in this container.

## Re-verification — 2026-10-03 (`f93586b9e52fda0d0b367881e2d2ff3014509faf`, custody W2b/W4)

Tripped by `f93586b9e` (custody W2b and W4: the at-rest migrate/revert and the sidechain state move). `agentbox.toml` changes only in the comment above `[security].role_isolation = false`: it no longer says the identity port and the custody migration are absent, and names what is built (W3, W2b, W4) and what is owed (W3b). No key or value moves. `config/entrypoint-unified.sh` changes only in three custody blocks (ADR-2122, design 3.2). (1) A new at-rest step before Phase 3: `ab_custody_migrate` when `[security].role_isolation` is on, otherwise `ab_custody_revert`, which changes nothing on a volume that was never migrated (`tests/config/role-custody-migrate.test.sh` shows the stat set, ctime included, byte-identical). (2) Under the flag only, the volume-root chown loop skips `/var/lib/agentbox/secrets`. (3) After the identity bootstrap, the identity file goes to ab-identity 0400 under the flag; with the flag off, the devuser 0600 statements are unchanged. `[vault]` and `_ab_vault_resolve` are unchanged and still run before any consumer. The decision holds. Re-verified by `git log dc91e092a..f93586b9e -- <verified_paths>`.

### Re-verification — 2026-10-03 (poker house seat, PR #14)

`f93586b9e..b41d9486c`: `agentbox.toml` gains `[poker_citizen]` (`enabled = true`, key and state under `sidestr/agents`, the forum relay, `daily_cap = 20000`) (`55b9fe9f6`); the schema declares the closed `[poker_citizen]` object (`b41d9486c`). Nothing this record governs (ADR-2028 — `[vault]` is the single path authority for the authored corpus) reads the new table or program. The decision holds. Re-verified by `git log f93586b9e..b41d9486c -- <verified_paths>`.

### Re-verification — 2026-10-03 (ab-poker-citizen role)

`b41d9486c..4ea3181b5` changes one governed line: `agentbox.toml` `[poker_citizen].state` becomes a comment (the runner's default is the same path flag-off), for the poker seat's role (`4ea3181b5`). Nothing this record governs (ADR-2028 — `[vault]` is the single path authority for the authored corpus) reads that key. The decision holds. Re-verified by `git log b41d9486c..4ea3181b5 -- <verified_paths>`.

### Re-verification — 2026-10-03 (ruflo-console gate, `451823ca8`)

`4ea3181b5..451823ca8`: `agentbox.toml` adds `[toolchains].ruflo_console = false`; `config/entrypoint-unified.sh` adds the ruflo-console boot block after factrail's, and factrail's function-hook switch and `agentbox` marketplace removal also respect the new gate; with it off both behave as before; the schema declares `toolchains.ruflo_console` (boolean, default false). Nothing this record governs (ADR-2028 — `[vault]` in agentbox.toml is the single path authority for the authored corpus; no consumer hard-codes a Logseq path) changes meaning. The decision holds. Re-verified by `git log 4ea3181b5..451823ca8 -- <verified_paths>`.

### Re-verification — 2026-10-03 (ruflo memory governed, 1fc26c786)

`451823ca8..1fc26c786` (nothing in the governed paths moved before `09e6271e9`): `agentbox.toml`: `34f322740` adds `[sidechain].faucet_units = 1000`/`faucet_sats = 2000`; `29bff6d94`, `5241b28e7` and `aeca58df6` switch `[sidechain.dreamlab-txbt4]` on (`enabled = true`, `interval = 60`, `peg_script`); `bde96a334`/`f2dfc5bfa` add `[poker_citizen.dreamlab-txbt4]` (the BLAKES7 seat on `:3451`, `asset_id`); `18a85577c` adds `[poker_coach]`; `a2ffa05eb` moves `[toolchains].ruflo_console` beside `ruflo` and sets it `true`. `schema/agentbox.toml.schema.json` declares `faucet_units`/`faucet_sats`, `peg_script`, the `[poker_citizen.<name>]` sub-objects and `[poker_coach]` (`bde96a334`, `a2ffa05eb`, `18a85577c`). `config/entrypoint-unified.sh` changes in one place (`012bf98f5`): three exports in the runtime-env block after `RUFLO_DAEMON_AI_WORKERS` — `RUFLO_DAEMON_AUTOSTART` (default `0`), `CLAUDE_FLOW_DISABLE_BRIDGE` (default `1`) and `CLAUDE_FLOW_MEMORY_PATH` (default `/home/devuser/.cache/ruflo/memory`), each `${X:-default}` so an operator export wins (ADR-2123). No other governed path moved. Nothing this record decides (ADR-2028 — `[vault]` in agentbox.toml is the single path authority for the authored corpus; no consumer hard-codes a Logseq path) changed: `[vault]` is untouched and no change introduces a vault or Logseq path. The decision holds. Re-verified by `git diff 451823ca8..1fc26c786 -- <verified_paths>`.

### Re-verification — 2026-10-03 (runtime-env path escape, 34f5e4254)

`1fc26c786..34f5e4254`: `config/entrypoint-unified.sh` changes one line in the runtime-env heredoc — `CLAUDE_FLOW_MEMORY_PATH` is escaped so it resolves in the sourcing shell (`$HOME/.cache/ruflo/memory`) instead of as a root-side `/home/devuser` literal (RC-X1-01, `34f5e4254`). No path, gate, projection or program this record governs changed. Nothing this record decides changed.

## Re-verification — 2026-10-07 at cca7ea3b151be3ea44907581d40271c714b07dd0

Since `34f5e4254`, `config/entrypoint-unified.sh`, both ontology MCP libraries, the condense scheduler and refresh script, and four of the five skills are unchanged, so `_ab_vault_resolve` and every consumer guard stand. `agentbox.toml`, `setup/agentbox.default.toml` and `schema/agentbox.toml.schema.json` gain `[sovereign_mesh.forum_governance]` (`afc8a0ed6`), the RuVector `reader_role`/`hba_scram` flags (`4f09c96b2`) and `[diagram_review]` (`cc5f5dcc0`, `2bc789d33`, `09a024b12`). `agentbox.toml` also changes `comfyui_external`, `label_log` and `zai_max_tokens`. No `[vault]` key, value or schema property moves. `a449138f2` changes `skills/ontology-augment/SKILL.md` only for the ADR-2129 grounding envelope and adds no corpus path.

The one new corpus writer is the forum-governance path in `afc8a0ed6`. It resolves its repo only from `VAULT_REPO`, else from `VAULT_ROOT`, and refuses to run when neither is set (`management-api/lib/ontology-apply.js:107-145`), so `[vault]` remains its sole authority. `[diagram_review]` scans `$WORKSPACE` for `docs/diagrams/`, not the authored corpus. `sh scripts/ci/check-no-logseq-paths.sh` passes. The decision holds.

## Re-verification — 2026-10-13 at `044f1d689`

The decision holds. Every claim below was checked against the code, and the tripped hunks are unrelated to it.

Claims checked:

- agentbox.toml [vault] carries root/pages/repo/format=obsidian/tui/cli/working/transcripts; schema declares them, format enum is obsidian only
- _ab_vault_resolve exports VAULT_ROOT/REPO/PAGES/FORMAT/TUI/WORKING_ROOT/WORKING_PAGES/TRANSCRIPTS/AGENTBOX_VAULT_ENABLED from the manifest
- three-tier precedence: manifest wins for VAULT_PAGES; legacy ONTOLOGY_PAGES_DIR cleared when vault disabled unless AGENTBOX_VAULT_LEGACY_PATHS=1
- consumers (ontology-local.js, ontology-index-build.js, condense scheduler/refresh) refuse legacy path when vault disabled
- no hard-coded Logseq corpus path outside docs/archive and docs/adr
- entrypoint syntax is clean

Evidence:

- git diff cca7ea3b1..218dc12c3 -- config/entrypoint-unified.sh: the only _ab_vault_resolve hunk (around line 134-160) ADDS HP_LOOM_SYNC/LOOM_URL/LOOM_HP_HOST reads from new [vault] keys loom_sync/loom_url/loom_host (ADR-2140) and appends them to the export line; existing exports and the precedence block are untouched. Other hunks: Phase 5d(iii) HP Loom reconcile, System One proxy projection (ADR-2139), jev-checkpoints plugin block (ADR-2135), mcp-mirror-server for claude-flow. None touches a vault path consumer.
- git diff of agentbox.toml/setup/agentbox.default.toml/schema: [vault] hunks are only the added loom_sync/loom_url/loom_host keys (additive; schema description line 310 of the diff). No existing [vault] key changed.
- git show 218dc12c3:agentbox.toml [vault] block: root=.../visionGraph/knowledge, pages=pages, repo, format=obsidian, tui=rune, cli=true, working, transcripts. Schema vault.format enum = [obsidian].
- skills/ontology-augment/SKILL.md diff: only the neighbours/paths /mcp wording (Loom ADR-140 live) and a description case change; no corpus path.
- bash tests/config/vault-path-precedence.test.sh → 13 passed, 0 failed
- node tests/config/vault-consumer-fallback.test.mjs → 13 passed, 0 failed
- sh scripts/ci/check-no-logseq-paths.sh → PASS
- bash -n config/entrypoint-unified.sh → ok; git status clean afterwards

Commands run: `bash tests/config/vault-path-precedence.test.sh; node tests/config/vault-consumer-fallback.test.mjs; sh scripts/ci/check-no-logseq-paths.sh; bash -n config/entrypoint-unified.sh`

Not checked, and notes: Not exercised: live booted-image runtime-env.sh export (needs a running container). Optional: the Decision 2 export list could mention the new HP_LOOM_SYNC/LOOM_URL/LOOM_HP_HOST exports from ADR-2140 for completeness; it is additive, not a falsification.

Checked at `218dc12c3` by reading each claim against the code, not by the staleness diff alone. Stamped at `044f1d689`, which adds only the gate fixes in `config/custody/env-classes.json`, the `check-manifest-catalogue` baseline, `services/agentbox-vex`'s README and licence notice, a stale `agentbox.toml` comment, a stale `paths` example in the ontology-augment docs, and the grounding test's stub.

**Re-verified 2026-10-16 at `efa293b8799b`.** The only change to a governed path is the sidecar-first Blender work (ADR-2142): `agentbox.toml` gains `[skills.spatial_and_3d].blender_local = false`; `flake.nix` narrows one `lib.optionals` condition (`wrapGpuBin pkgs.blender` now needs `blender && blender_local`), adds one `ENABLE_BLENDER_LOCAL` env line and reworks a comment; `schema/agentbox.toml.schema.json` gains the `blender_local` boolean; `management-api/lib/system-manifest.js` gains a `blender-local` catalogue entry and a corrected `blender-mcp` summary. `[vault]` is untouched; the schema change is the single `blender_local` property. The decision holds. Re-verified by `git diff <previous verified_commit>..efa293b8799b -- <verified_paths>`; no re-implementation was needed.

## Amendment and re-verification — 2026-10-17 (the vaults are flat; `pages = "."`)

visionGraph flattened on 2026-10-16 (Ontomark ADR-OM-007): authored pages sit at each vault root, and the Logseq-era `pages/` folder is gone. Decision 1's example `pages = "pages"` and decision 2's derivation `VAULT_PAGES = root/pages` therefore pointed every manifest-driven consumer here at a directory that no longer exists (the live container exported `VAULT_PAGES=…/knowledge/pages` and `VAULT_WORKING_PAGES=…/working/pages`, both absent). The authority itself is unchanged; its value moves.

- `[vault].pages` keeps its meaning, the authored-pages directory relative to each vault root, and gains the value `"."`, now the schema default, meaning the root itself. An absent key means the same. A vault that still keeps a folder names it (`"pages"`), so the key stays general.
- `config/entrypoint-unified.sh` derives `VAULT_PAGES = root` when `pages` is `"."`, `"./"` or absent, and applies the same relative value to the working root for `VAULT_WORKING_PAGES` instead of a hard-coded `/pages`. `ONTOLOGY_PAGES_DIR` follows `VAULT_PAGES` as before.
- `agentbox.toml` and `setup/agentbox.default.toml` set `pages = "."`. `skills/ontology-augment/SKILL.md` and `skills/podcast-knowledge-ingest/SKILL.md` stop spelling `…/pages/…` paths. The ontology-augment SKILL.md change that first tripped this record (ADR-2129, ADR-2140: `vault find|retrieve|tree` renamed to `ontomark …`) does not touch path authority.
- The consumers (`ontology-local.js`, `ontology-index-build.js`, the condense scheduler and refresh) read `VAULT_PAGES` only and need no change.

Gates at `1a3ed1260`: `tests/config/vault-path-precedence.test.sh` 14 passed, 0 failed (one new case: `pages = "."` resolves to the root, and so does the derived legacy variable); `tests/config/vault-consumer-fallback.test.mjs` 13 passed, 0 failed; `scripts/agentbox-config-validate.js` clean; `tests/skills/ontology-augment-grounding.test.sh` 87 passed, 0 failed. The exported values take effect at the next container start; the image rebuild that bakes ontomark 0.4.0 is pending with the owner. The decision holds with the amended default.

Re-verified 2026-10-17 against `f33c4fc030d199ce957f7ba274d428bc6475c159`: the governed-path delta from the flat-vault amendment is the DeepSeek model/default and MCP metadata refresh plus ownership reconciliation for the OpenCode state directory. The reviewed change preserves this record’s capability, identity, memory, vault and isolation invariants; status axes are unchanged.

Re-verified 2026-10-19 at `dfe78f0766e52ae6cfbae32c395e22c9590d6785`: Reviewed governed-path changes: the flake only repins the vault source; the entrypoint delta corrects the role-isolation class comment; the catalogue makes the baked privilege change rebuild-class. No ingress, retrieval geometry, capability gate, image-delivery or subsystem runtime configuration is changed by those deltas. Existing implementation and activation statuses are retained.

Re-verified 2026-10-19 at `52183d76fde866ab1f05aea524aeea33d8573c3f`: Podcast ledger reads/writes and catch-up documentation follow the existing working-vault paths; the new shared ingest lock and resumable state do not change the manifest corpus-path authority. The entrypoint adds CUDA compiler environment propagation only. Existing status axes are retained.

Re-verified 2026-10-19 at `3acd4fa08f06e2c4543debd46f0ce51605033d3e`: the reviewed delta adds the collaboration and welfare floor (ADR-2144) — one new manifest key `[claude_code].floor`, a floor block and managed-path projection in the entrypoint's instructions and Codex-append sections, two `instructions-project` flags in `agentbox-manifest`, and `config/hooks/decline-recorder.cjs`. No ingress, role isolation, durable adapter, retrieval, skill-routing or compaction mechanism this record governs is changed; its gates pass unchanged. Existing status axes are retained.

Re-verified 2026-10-20 at `61f27d5b375f9838ef7b7334e3f984d0d4a9ea70`: reviewed the governed-path delta for the managed floor (ADR-2144) and alpha.17 forge/proxy launcher (ADR-2145). The schema and capability catalogue now register these settings, with boot-class floor projection and rebuild-class forge/proxy changes. Bridge path dependencies use the same alpha.17 source as the server; the independent core-only registry dependency retains its upstream pin. Claude Code 2.1.304 and Codex 0.163.0 retain the full upstream package resources. Manifest validation, all 94 catalogue gates, 37 targeted Node tests, 12 instruction-layer assertions and skill lint pass. No ingress publication, adapter dispatch, retrieval geometry, mount or role-isolation gate changes. Build and activation evidence is pending; existing status axes are retained.

Re-verified 2026-10-20 at `653b8b6387470eaa3be6c20e6dbd2208e538a985`: reviewed the merged activity-sink registration in the root entrypoint and profile projector, its default-off manifest gate, schema and boot-class catalogue entry. The hook remains inactive; no sink URL, token or new prompt egress is configured. The independent managed floor remains on. Claude Code 2.1.304 and Codex 0.163.0 change pinned CLI resources, not the Jev/factrail hook protocol; their existing replay mechanisms are unchanged. Activity-sink and hook-registration tests pass (50), the Rust projector suite passes (196), manifest validation and all 95 catalogue gates pass, and the generated egress register is in sync. No changed ingress binding, mount, role isolation, retrieval geometry or adapter dispatch. Build and activation checks remain pending. Existing status axes are retained.


## Re-verification — 2026-10-21

The manifest diff only selects minimal thinking and a 20-minute cap for the final deepsec sweep; feature gates, identity policy, corpus paths and memory geometry are unchanged. Manifest validation, the 95 catalogue gates, 45 agent-reconciliation checks and 25 role-supervisor checks pass. This is source verification; image activation and live checks remain separate deployment evidence.


Re-verified 2026-10-29 at `00039efb1e4a70402df86ad19cf76894fe3b9a8f` for ADR-2155. Reviewed the typed-decision activation diff against this record: the changed manifest, bootstrap, catalogue or source-pin hunks do not alter its governing boundary. Existing status axes and runtime evidence limits are retained. No image or service activation is claimed.


Security follow-up re-verified 2026-10-29 at `7d8c3b2dfe165f4ab3f8a5e4f62b8294ea7b155d`: the changed hunks drop privilege before workspace credential writes, replace credentials atomically, reject typed-decision redirects and retain the timeout through response parsing. The stalled-body, planted-symlink and HTTP307 regressions pass. These strengthen the existing boundaries; status axes and activation limits are unchanged. The original Deepsec report remains BLOCK with a separate remediation receipt, not a claimed clean rescan.

Re-verified 2026-10-30 at `29a4b4939`: the agentbox.toml delta is three lines inside [system_one] only (bind 0.0.0.0:8094, network = true, local_only = []); this record's sections are untouched.

Re-verified 2026-10-30 at `cd3a29899`: the delta in schema/agentbox.toml.schema.json is [system_one] only (new `network` and `local_only` properties; `bind` admits 0.0.0.0/RFC 1918); management-api/lib/system-manifest.js gains one entry, `system-one-network`; scripts/agentbox-config-validate.js changes only the [system_one] E080 bind rule. This record's sections are untouched.

Re-verified 2026-10-30 at d0e9ca786: the only change to the governed paths is the new `[system_one].skill_list_at_least` key and its schema property (router runner-up listing, ADR-2091); no section this record governs changed.

## Re-verification — 2026-10-31 at `b65c3d4ed` (override tier removed)

Today's commits: `2d49681bf` (management API), `b7a1d0955` (ontology-augment), `f4beec643` (skills and docs), `7aa9365d4` (path tiers), `6aaf3bb46` (podcast submitter), `eff6c29c1`, `4a07fbfb3` (ontomark v0.6.1 pin). Owner decision 2026-10-31 (Ontomark DEPRECATION §14): `ontomark` is the one corpus CLI; `vault` keeps only the governance transport, `propose` and `panel publish`, per Ontomark ADR-OM-005 decisions 5-6.

The middle tier of the precedence is gone. `7aa9365d4` deletes the `ONTOLOGY_PAGES_DIR` override and its `AGENTBOX_VAULT_LEGACY_PATHS` opt-in from `config/entrypoint-unified.sh`, `scripts/ontology-condense-*`, `mcp/servers/lib/ontology-local.js` and `ontology-index-build.js`; `eff6c29c1` drops both names from the custody list. Precedence is now two-valued: the manifest `[vault]` decides every `VAULT_*` path, and with no `[vault]` there is no corpus. The partial-disablement gap recorded above (the no-vault resolver retaining a legacy override that consumers preferred) is closed by removal. `management-api/lib/system-manifest.js` falls back to `pages = "."`, matching the schema default, instead of the Logseq-era `"pages"`.

Gates: `tests/config/vault-path-precedence.test.sh` 10 passed, 0 failed (rewritten to assert the retired pair is ignored); `tests/config/vault-consumer-fallback.test.mjs` 11 passed, 0 failed. The decision (the manifest is the path authority) holds and is stricter. Takes effect at the next image rebuild.

Re-verified 2026-10-31 at `9dadda3ed`. Governed paths changed: the ontology-augment skill gains per-call result labels, a --ref option and explicit stop rules in SKILL.md (new envelope fields only); the vault path authority this record decides is untouched. No section of this record's decision changed; re-verified by `git diff b65c3d4ed..9dadda3ed -- <verified_paths>`.

Re-verified 2026-10-31 at `97f298db5`: the only delta on this record's governed paths since the previous verification is the sprint-W7 additive work (ADR-2139 Decision 5 `state_budget_tokens`; ADR-2090 `bypass_projects`): new optional keys that default to today's behaviour, in agentbox.toml, config/entrypoint-unified.sh, schema/agentbox.toml.schema.json, setup/agentbox.default.toml. None of it touches this record's decision. Re-verified by `git diff 753788564..97f298db5 -- <governed paths>`; status axes unchanged.

## Re-verification — 2026-10-31 (`1e41b64b624af97cf49771d08da82fbf3743acbd`)

Tripped by the W8 ADR-sprint changes. Governed-path delta since `753788564`: `agentbox.toml` gains only four `[model_routing.routes]` entries (`diagram-polish`, `diagram-narrative`, `diagram-synthesis`, `seal-review`) and a comment block (ADR-2130); `schema/agentbox.toml.schema.json` widens the `model_routing.routes` host pattern to `claude|codex|loom|zai` and adds those four keys (ADR-2130). No key, table or code path this record decides is touched, so the decision and status axes are unchanged. Judged from the diff (re-runnable: `git diff 753788564..1e41b64b6 -- agentbox.toml setup/agentbox.default.toml schema/agentbox.toml.schema.json config/entrypoint-unified.sh mcp/servers/lib/ontology-local.js mcp/servers/lib/ontology-index-build.js scripts/ontology-condense-scheduler.mjs scripts/ontology-condense-refresh.sh skills/podcast-knowledge-ingest/SKILL.md skills/ontology-core/SKILL.md skills/ontology-enrich/SKILL.md skills/ontology-augment/SKILL.md skills/web-summary/SKILL.md`; re-run at integration and the summary above matches it), not by re-running this record's own acceptance checks.

Re-verified 2026-10-31 at `2f15c531b02b8f8393d68d29ce3491712bdd862c` (W7 and W8 integration, `adr-sprint/w78`). Governed-path delta since `97f298db5`: `agentbox.toml`: the four `[model_routing.routes]` diagram routes with their comment block (ADR-2130), and a wording fix on the `bypass_projects` comment (brackets forbidden, scoped to skill routing; ADR-2090); `config/entrypoint-unified.sh`: one line, the `system-one-project --format json` call no longer discards stderr, so a refused slot's reason reaches the boot log (zero bytes on the shipped manifest, checked; the call is still `|| true`, so boot behaviour is unchanged); `schema/agentbox.toml.schema.json`: the `model_routing.routes` host pattern widened to `claude|codex|loom|zai` with four route keys (ADR-2130), and the `bypass_projects` item pattern forbidding `[` and `]` with its description scoped to skill routing (ADR-2090). Read from the diff and checked against the merged tree's gates (cargo, jest, validator); nothing it changes is a key, table or code path this record decides, so the decision and status axes are unchanged. Re-run: `git diff 97f298db5..2f15c531b -- agentbox.toml config/entrypoint-unified.sh schema/agentbox.toml.schema.json`.

## Re-verification — 2026-11-01 (ADR-2164 amendment)

Governed path `config/entrypoint-unified.sh` changed since `2f15c531b`: two hunks (`git diff 2f15c531b..e1893e236 -- config/entrypoint-unified.sh`), both inside the trajectory-recorder hook registration block (its comment, the removed `TRAJ_CONNINFO` input, the `pfx` prefix and the command join), which stops inlining the database conninfo and the learning gates into the registered command. Nothing else in the file changed in that range. This record's claims do not concern that block (matches for trajectory/TRAJ_/RUVECTOR_PG_CONNINFO in it: 0, none about the registration). Decision unchanged; `verified_commit` bumped.

## Re-verification — 2026-11-01 (`cc949bb79`)

Governed-path delta since `e1893e236` is the RuVector Postgres credential custody change (ADR-2164 amendment 2), nothing else:

- `agentbox.toml`: the two `conninfo` URLs drop the `@@RUVECTOR_PG_PASSWORD@@` placeholder password, with their comments.
- `config/entrypoint-unified.sh`: adds `_ab_pg_credential_prepare` and the credential-scrub block, replaces every `RUVECTOR_PG_CONNINFO` site (`.mcp.json`, Codex, ingest command line, runtime-env export, routing-label hook command) with the parts and the password-file path, and removes the claude-flow template copy.
- `setup/agentbox.default.toml`: the two `conninfo` URLs drop the `@@RUVECTOR_PG_PASSWORD@@` placeholder password, with their comments.

Nothing this record decides is changed; its status axes are unchanged. Re-run: `git diff e1893e236..cc949bb79 -- agentbox.toml config/entrypoint-unified.sh setup/agentbox.default.toml`.

Re-stamped again at `09067b095`: the one further change to `config/entrypoint-unified.sh` since `cc949bb79` extends the credential-scrub block so it also walks every `mcpServers` object in Claude Code's per-user state (`~/.claude/.claude.json`, `~/.claude.json`), where the resolved MCP config is cached. Nothing this record decides is changed. Re-run: `git diff cc949bb79..09067b095 -- config/entrypoint-unified.sh`.

## Re-verification — 2026-11-01 (`4f3bd5325`)

Governed-path delta since `09067b095`: `config/entrypoint-unified.sh`: the credential-scrub block (`PGSCRUB_MARKER`) now also rewrites Claude Code's backups and the `*.pre-*`/`*.bak*` snapshots of the projected config, writes atomically (sibling temp file, fsync, rename) keeping owner and mode, and scopes its text rules to RuVector's own values (ADR-2164 amendment 4). This record's decision does not concern these changes. Decision unchanged; `verified_commit` bumped. Re-run: `git diff 09067b095..4f3bd5325 -- config/entrypoint-unified.sh`.

Re-verified 2026-11-10 at `062487bec` (PR #43, `dream-review-ledger`; ADR-2190). Governed-path delta since `e2b49adfc`: `schema/agentbox.toml.schema.json` gains three optional string properties in the `dream_machine` object (`git_author_name`, `git_author_email`, `artefact_dir`, `:2981-2992`); no other property, type or closure in the schema changes; `setup/agentbox.default.toml` gains the same three keys as commented examples in `[dream_machine]` (`:1513-1515`). `artefact_dir` names a dream-engine output directory, not a vault path, and takes no part in the `[vault]` path authority this record decides. The decision and status axes are unchanged. Re-run: `git diff e2b49adfc..062487bec -- schema/agentbox.toml.schema.json setup/agentbox.default.toml`.

Re-verified 2026-11-10 at `69d4a8488` (PR #43 review fixes; ADR-2190). Governed-path delta since `062487bec`: `schema/agentbox.toml.schema.json` rewrites only the `description` strings of the three `dream_machine` keys added at `062487bec` (`git_author_name`, `git_author_email`, `artefact_dir`, `:2981-2992`): the identity becomes a fallback and the artefact directory notes the legacy-path guard; no property, type, default or closure changes; `setup/agentbox.default.toml` rewords the comments on the two commented-out identity keys (`:1513-1514`) to say "fallback"; no live key changes. The vault path keys this record governs are untouched. The decision and status axes are unchanged. Re-run: `git diff 062487bec..69d4a8488 -- schema/agentbox.toml.schema.json setup/agentbox.default.toml`.

Re-verified 2026-11-10 at `571c0ad43` (PR #45, ADR-2191, the Bend toolchain). Governed-path delta since `69d4a8488`: `agentbox.toml` gains `[toolchains].bend = true`; `schema/agentbox.toml.schema.json` gains the boolean `toolchains.bend`. Every hunk is an addition. The change adds a gated language toolchain and no listener, published port, mount, volume, supervisor program, secret, identity, model route, vault path, registry entry or Nostr kind, and it alters no existing gate, so what this record decides is not touched. CI on that commit passed the flake evaluation on both architectures, config validation with the TUI round trip, the contract and adapter suites and the custody rehearsal. Re-run: `git diff 69d4a8488..571c0ad43 -- <verified_paths>`.

Re-verified 2026-11-11 at `237178730` (ADR-2192, ADR-2193, ADR-2194 at `04638a618`; ADR-2195 at this commit). Governed-path delta since `571c0ad43`: `agentbox.toml` gains `[skills.routing] scope = "all"` (ADR-2192) and `cad = false`, `cad_print = false` under `[skills.spatial_and_3d]` (ADR-2195); `config/entrypoint-unified.sh` reads `[skills.routing].scope` and, only when it is `all`, adds `AGENTBOX_SKILL_ROUTE_SCOPE=all` to the routing hook command and to `runtime-env.sh` (which also gains one comment line); `schema/agentbox.toml.schema.json` gains the `scope` enum under `skills.routing` and the `cad` and `cad_print` booleans under `skills.spatial_and_3d`. **Review trigger considered** (a new skill or supervised program that reads or writes authored markdown). The `cad*` skills and `[program:cad-engine]` read and write model scripts and exports in project folders and state under `$WORKSPACE/.agentbox/cad`; none touches the vault or reads `[vault]`. Run on this commit in the container: the configuration jest suites (294 passed), `skill-lint`, `skill-count-check`, the manifest validator, the egress register check, the secret inventory, the crate licensing check, the role-isolation and runtime-contract shell tests, `python-runtime-path` and `cad-launcher`. The flake was NOT evaluated (no Nix in the container) and no image has been built from it. The decision and status axes are unchanged. Re-run: `git diff 571c0ad43..237178730 -- <verified_paths>`.

Re-verified 2026-11-11 at `1e7d1d2b2`. Governed-path delta since `237178730`: `agentbox.toml` only, where `[skills.spatial_and_3d]` `cad` and `cad_print` go from `false` to `true` (ADR-2195, operator's decision) and their comment is reworded. No other key changes. The gated additions this turns on are the ones the previous note describes as gated off: the CAD launcher, wheelhouse and Xvfb in `spatialPackages`, `[program:cad-engine]`, the `/usr/share/fonts` links and, for `cad_print`, OrcaSlicer. None has been evaluated or built. The manifest validator and `tests/config/cad-launcher.test.sh` (35) pass on this commit.

Re-verified 2026-11-11 at `a1d16473e` (skill-estate audit). Governed-path delta since `1e7d1d2b2`: `agentbox.toml` sets `[system_one.consumers].skill_intent = false` (it doubled each routed turn's input for a blind pick that was never adopted; identical picks on the 86 labelled cases at half the cost) and rewords one comment under `[skills.routing]` (the hook is registered with an 8 s timeout); no other key changes; `skills/ontology-augment/SKILL.md`: a skill audit edit to its own `SKILL.md` or reference (2026-11-11: descriptions sharpened for routing, statuses made honest, stale paths and tool names fixed); `skills/podcast-knowledge-ingest/SKILL.md`: a skill audit edit to its own `SKILL.md` or reference (2026-11-11: descriptions sharpened for routing, statuses made honest, stale paths and tool names fixed); `skills/web-summary/SKILL.md`: a skill audit edit to its own `SKILL.md` or reference (2026-11-11: descriptions sharpened for routing, statuses made honest, stale paths and tool names fixed). No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint and its self-test, skill-count, routing-table, the manifest validator, the router jest suites (104) and configuration jest (301), corpus and parity tests (the corpus's baked-versus-repo comparison fails in this container until the next rebuild carries the new descriptions; CI has no baked tree and skips it). The decision and status axes are unchanged.

Re-verified 2026-11-11 at `924f4282a` (ADR-2196). Governed-path delta since `a1d16473e`: `agentbox.toml` rewords the `[skills.routing].label_log` comment to record that EXP-B8 is over (the key was already `false`); no key changes; `config/entrypoint-unified.sh` drops the `_probe_closure` of the deleted openai-codex MCP server, which would have failed the boot under `ENABLE_CODEX`; the podcast skill's own files (stale comments corrected, the EXP-B8 crontab block removed, `run-promote.sh` passes `$LOOM_BASE_URL`, two dead setup files deleted, Perplexity claims corrected); a skill edit within its own folder (ADR-2196 audit). No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (124), skill-count, routing-table, the manifest validator, router and configuration jest, the corpus test (its baked-versus-repo comparison fails in-container until the next rebuild), and the agentbox-manifest and podcast-ingest cargo tests. The Nix changes are not evaluated or built. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `0ed05167b` (ADR-2196, removal of the dead `skills.browser.playwright` switch). Governed-path delta since `924f4282a`: `agentbox.toml` removes `[skills.browser].playwright` and its comment (the key was `false` and drove no skill); `schema/agentbox.toml.schema.json` removes the `skills.browser.playwright` property and the `security.exceptions.playwright` block; `setup/agentbox.default.toml` removes the same key. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator, manifest catalogue, configuration jest (301), agentbox-manifest cargo tests (235), skill lint (124). The flake edits are two whole-line deletions, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `f475e0b8e` (ADR-2196, removal of the dead `skills.browser.qe_browser` switch). Governed-path delta since `0ed05167b`: `agentbox.toml` removes `[skills.browser].qe_browser`; `schema/agentbox.toml.schema.json` removes the `skills.browser.qe_browser` property; `setup/agentbox.default.toml` removes the same key. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator (live and default manifests), manifest catalogue, configuration jest (301), the TUI non-interactive validation (5), agentbox-manifest cargo tests (235). The flake edit is one whole-line deletion, not evaluated. The decision and status axes are unchanged.

## Scoped source check — 2026-11-16

The only change to this record's governed paths since its previous `verified_commit` is `25f751250` (the diagram-review audit leg: `[diagram_review]` keys `gemini_*` renamed `audit_*` with aliases, `producer_family` added, system-manifest and setup-seed text, a supervisor comment; ADR-2131 amendment of the same date). Checked mechanically: nothing else touched these paths in between. The change does not concern this record's decision, and its claims were not otherwise re-read. Decision and status axes are unchanged.

Re-verified 2026-11-17 at 8c895455a: `agentbox.toml` changes only inside `[system_one]` (`backend` `typesafe` to `laya`, `local_only` filled with eighteen consumers); this record makes no claim about it.

## Scoped SystemScape mount review — 2026-11-18

Reviewed at `de01d60a408b9eb057a3b6257aabd9f764671c94`; governed deltas: config/entrypoint-unified.sh.
The rollout adds only the read-only SystemScape settings mount and its boot-time
link, plus the 0.4.0 package pin and exact upstream lock. No published port,
credential, identity, role or adapter authority changes. Package tests (49),
hosts-layer checks (8), actual boot-block fixture and persistent-volume checks
passed. Production mount acceptance remains a separate deployment check;
this source stamp does not promote this record's status axes.

## Re-verification — 2026-11-20 at `9263a39761c0c69e651e77ec1c91be33f015a1b5`

Governed delta: `config/entrypoint-unified.sh` changed in one block: the browser-gpu registration probe (~:2248) now accepts HTTP 200 or 503 from `http://browsercontainer:8931/health` instead of `curl -f` (ADR-2207 D5), a net +2 lines, so every line after ~:2248 sits two lines lower. Nothing else in the file moved. The `[vault]` projection is untouched; the cited `:504` is before the change and still correct. The Decision is unchanged and no claim of this record is falsified by the ADR-2207 sidecar refresh. Commands run: `git diff de01d60a4..9263a3976 -- agentbox.toml setup/agentbox.default.toml schema/agentbox.toml.schema.json config/entrypoint-unified.sh mcp/servers/lib/ontology-local.js mcp/servers/lib/ontology-index-build.js scripts/ontology-condense-scheduler.mjs scripts/ontology-condense-refresh.sh skills/podcast-knowledge-ingest/SKILL.md skills/ontology-core/SKILL.md skills/ontology-enrich/SKILL.md skills/ontology-augment/SKILL.md skills/web-summary/SKILL.md`; `bash -n config/entrypoint-unified.sh` → clean. Re-run the diff to reproduce.

## Re-verification — 2026-11-20 at `f6a87328266381a2f2f1bf6ddf7050ebd72eda49`

Governed delta: `config/entrypoint-unified.sh` changed in one hunk, `:2336-2348` (W3-05, ADR-2210): the `[interaction_plane.proxy]` projection now sources `config/lib/nip98-config.sh` and calls `ab_nip98_project` when that file is readable, and otherwise falls back to the previous `agentbox-manifest nip98-config` call. The hunk is a net +6 lines, so every entrypoint line after about `:2348` sits six lower than at the previous stamp; line citations in earlier notes are as of their own commits. This record makes no claim about the proxy's supervisor environment or its config projection. `bash -n config/entrypoint-unified.sh` → clean. The Decision is unchanged and no claim of this record is falsified by the JOURNAL-LOCK (ADR-2211), W3-05 (ADR-2210) or Podkey-policy (ADR-2212) merges. Commands run: `git diff 2ebc3859c..f6a873282 -- agentbox.toml setup/agentbox.default.toml schema/agentbox.toml.schema.json config/entrypoint-unified.sh mcp/servers/lib/ontology-local.js mcp/servers/lib/ontology-index-build.js scripts/ontology-condense-scheduler.mjs scripts/ontology-condense-refresh.sh skills/podcast-knowledge-ingest/SKILL.md skills/ontology-core/SKILL.md skills/ontology-enrich/SKILL.md skills/ontology-augment/SKILL.md skills/web-summary/SKILL.md`. Re-run the diff to reproduce.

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

Governed delta since `469e55367`: `config/entrypoint-unified.sh`, `schema/agentbox.toml.schema.json`. In `config/entrypoint-unified.sh` the only hunk is in the `[interaction_plane.proxy]` projection (`:2343-2357`): the fallback branch, taken only when `config/lib/nip98-config.sh` is unreadable, now chowns a root-owned workspace `.agentbox` back to devuser first (`:2348-2350`), and a comment records that the fallback leaves the file `1000:1000 0600` so the door stays closed under role isolation (`:2353-2354`). Five lines added, so lines after `:2347` sit five lower than at `8db362bc5`. `schema/agentbox.toml.schema.json` gains the optional `adapters.connect_timeout_ms` property (ADR-2035: one integer, or a table of per-slot integers, each at least 1) at `:101-145`. It is additive, 45 lines, so lines after `:99` sit 45 lower than at `8db362bc5`; no existing property is changed or tightened. This record governs the vault path authority. Neither hunk touches a vault path, `[vault]` key, `_ab_vault_resolve` or an ontology consumer.

Judged from `git diff 469e55367..06c2f7011 -- config/entrypoint-unified.sh schema/agentbox.toml.schema.json`, read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Re-verification — 2026-11-23 (2) at `538c223973ee1aa1fb18a7521b5ea91d3e9535ac`

Governed delta since `06c2f7011`: `agentbox.toml`, `schema/agentbox.toml.schema.json`, `setup/agentbox.default.toml`. The delta is the poker house seat's optional operator alert (`e59b51980`), plus the seat binary pin (`538c22397`, `lib/poker-citizen.nix`, not a path this record governs). `agentbox.toml` gains one commented-out `# alert_pubkey = ""` line under `[poker_citizen]` (`:2098`); no key or value changes, and lines after `:2095` sit one lower (`role_isolation = false` is now `:2616`, was `:2615`); `schema/agentbox.toml.schema.json` declares an optional `alert_pubkey` string (pattern `^([0-9a-fA-F]{64}|npub1[0-9a-z]+)?$`) on `[poker_citizen]` (`:4281`) and on `[poker_citizen.<name>]` (`:4311`); the per-seat object keeps `additionalProperties: false`; lines after `:4277` sit five lower and after `:4302` ten lower; `setup/agentbox.default.toml` gains the same commented-out `# alert_pubkey = ""` line (`:1894`); lines after `:1891` sit one lower. Every hunk is additive: one optional key under `[poker_citizen]` and `[poker_citizen.<name>]` and one environment projection; the seat opens no listener and adds no program, port, mount, volume or manifest gate. Nothing this record decides ("`[vault]` in agentbox.toml is the single path authority for the authored corpus; no consumer hard-codes a Logseq path") reads `alert_pubkey` or `POKER_CITIZEN_ALERT_PUBKEY`. Review trigger: not fired.

Judged from `git diff 06c2f7011..538c22397 -- agentbox.toml schema/agentbox.toml.schema.json setup/agentbox.default.toml`, the hunks read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Re-verification — 2026-11-25 at `baad4cdc100777f84f09edce22698fb9573858b9`

Governed delta since `538c22397`: `agentbox.toml`: one line, `d6b019afb` sets `[features.jev_compaction].cache_warm` from `"compact"` to `"off"` (`:809`), so an idle session is no longer compacted; threshold compaction and `enabled = true` are unchanged; line-count neutral. `skills/podcast-knowledge-ingest/SKILL.md`: the vocabulary-aware writers (ADR-2222, `0983b03a4`, `595ba82e1`) add a "Which header shape (vocabulary 2 or 3)" section, type the ledger's source as `id: origin` in place of the free-text `source:`, and describe the edit-keeping refresh of working pages.

This record makes `[vault]` the single path authority for the corpus, with no consumer hard-coding a path, and has page-writing skills emit the frontmatter of VisionClaw `docs/VAULT-corpus-format.md` §V2. At HEAD the skill still addresses the vaults only through the exported `VAULT_*` variables (8 uses). It has no `logseq`, `/pages/` or absolute visionGraph path. The writers choose the header shape by reading the target vault's own `ontology/vocabulary.yaml`, which is a vault-relative file. That fits Decision 4: §V2 of the format doc now covers both vocabularies through its V10 section (VisionClaw `7da4c1798`, read-only). `[vault]` is untouched by the `cache_warm` line. Claim still true.

Checked with `git diff 538c22397..baad4cdc1 -- agentbox.toml skills/podcast-knowledge-ingest/SKILL.md` read in full, `grep -nE 'logseq|/pages/|/home/devuser/workspace/visionGraph'` over the skill (no hits), and `node --test skills/podcast-knowledge-ingest/tests/submit-proposals.test.mjs` (11 passed). Citations in earlier sections are as of their own commit and are not renumbered. `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Re-verification — 2026-11-27 at `b8240a223a8d61a1aecd3df139f0636e3a9f42aa`

Governed delta since `baad4cdc1`: `agentbox.toml` only, one line. `b8240a223` sets `[features.jev_compaction].fallback` from `"rules"` to `"summary"` and extends that line's comment (`agentbox.toml:824`): a compaction that cannot get under the trigger now hands over to Claude Code's built-in summary instead of being installed. The same commit repins factrail to 0.1.3 in `lib/factrail.nix`, which is not a governed path of this record. The hunk is line-count neutral, so no `agentbox.toml:NNNN` citation moves.

This record decides: `[vault]` in agentbox.toml is the single path authority for the authored corpus; no consumer hard-codes a Logseq path. `fallback` under `[features.jev_compaction]` is read only by the factrail projection in `config/entrypoint-unified.sh`; nothing this record decides reads it, and this record makes no claim about the compaction fallback. Claim still true.

Checked with `git diff baad4cdc1..b8240a223 -- <verified_paths>` (the one hunk above), a search of this record for claims about the compaction `fallback` (none), `scripts/agentbox-config-validate.sh agentbox.toml` (valid, 6 advisory warnings) and `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Scoped VNC-credential re-verification — 2026-12-03

The diff to `1e192d592` (ADR-2040 follow-on, including the finite-input mint fix) touches this record's governed paths as follows. `config/entrypoint-unified.sh` gains one block after the jupyter-lab token, gated on `ENABLE_DESKTOP`, that mints the VNC credential 0600 under `~/.local/share/vnc`; no other boot phase, order or variable changes. `tests/config/vnc-credential.test.sh` (12 checks), `tests/security/check-listeners.test.mjs` (15) and the role-isolation supervisor and secrets-delivery contracts pass. Only this change was re-verified; existing decision, implementation and activation claims are retained, not promoted.

## Scoped derived-writer resume verification — 2026-12-03

Reviewed the governed delta through `19d3a02451c316b3e96424c251f615ed752740f4`: `agentbox.toml`. `[memory_learning].aggregate_sweep` and `pattern_distillation` return from `false` to `true` now that the ADR-2228 vocabulary rewrite is applied, and the comment above them is replaced; no other key changes. Nothing this record governs (ADR-2028 — `[vault]` is the single path authority for the authored corpus) reads the new table or program. The decision holds. Re-verified by `git log f93586b9e..b41d9486c -- <verified_paths>`.

### Re-verification — 2026-10-03 (ab-poker-citizen role)

`b41d9486c..4ea3181b5` changes one governed line: `agentbox.toml` `[poker_citizen].state` becomes a comment (the runner's default is the same path flag-off), for the poker seat's role (`4ea3181b5`). Nothing this record governs (ADR-2028 — `[vault]` is the single path authority for the authored corpus) reads that key. The decision holds. Re-verified by `git log b41d9486c..4ea3181b5 -- <verified_paths>`.

### Re-verification — 2026-10-03 (ruflo-console gate, `451823ca8`)

`4ea3181b5..451823ca8`: `agentbox.toml` adds `[toolchains].ruflo_console = false`; `config/entrypoint-unified.sh` adds the ruflo-console boot block after factrail's, and factrail's function-hook switch and `agentbox` marketplace removal also respect the new gate; with it off both behave as before; the schema declares `toolchains.ruflo_console` (boolean, default false). Nothing this record governs (ADR-2028 — `[vault]` in agentbox.toml is the single path authority for the authored corpus; no consumer hard-codes a Logseq path) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped JunkieJarvis-investigation verification — 2026-12-04

Reviewed the governed delta through `7903ea59bcda09fa6bf8387434bc87baabd5913d`: `agentbox.toml` adds one flat key, `[sovereign_mesh].junkiejarvis_investigate = true`, with its comment, directly after `junkiejarvis_clarify_before_acting`; no other key changes; `schema/agentbox.toml.schema.json` adds the boolean property `sovereign_mesh.junkiejarvis_investigate`; no other property changes; `setup/agentbox.default.toml` adds `junkiejarvis_investigate = false` with its comment; no other key changes. The key gates the JunkieJarvis problem investigator (ADR-2088 amendment) and fails closed. Nothing this record governs ("`[vault]` in agentbox.toml is the single path authority for the authored corpus; no consumer hard-codes a Logseq path") changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped qwen4 model-id verification — 2026-12-04

Reviewed the governed delta through `9516b9cb30ead73da53f83f4848dd89c1e0d04e3`: `agentbox.toml` changes three model ids from Qwen3.8 names to `qwen4-35b-a3b` (`[skills.ontology.condense].model`, the Loom rung of the `diagram-polish` route, `[poker_coach].model`); no key is added or removed; `setup/agentbox.default.toml` changes the commented `loom_model` example; `skills/podcast-knowledge-ingest/SKILL.md` changes the example `loom_model`. The Loom now serves Qwen4-35B-A3B and its façade answers any model name, so these are naming changes behind the model-swap door. Nothing this record governs (`[vault]` in agentbox.toml is the single path authority for the authored corpus; no consumer hard-codes a Logseq path) changes meaning; the decision holds. Activation is not claimed by this source check.
