---
id: ADR-2108
title: ontology-bridge is retired; the vault binary is baked by Nix
date: 2026-09-22
decision_status: accepted
implementation_status: complete
activation_status: live
supersedes: [ADR-2022, ADR-2054]
superseded_by: []
verified_commit: 9516b9cb30ead73da53f83f4848dd89c1e0d04e3
verified_paths: [lib/vault.nix, flake.nix, agentbox.toml, schema/agentbox.toml.schema.json, config/entrypoint-unified.sh, mcp/mcp.json, services/agentbox-manifest/tests/golden, management-api/lib/ontology-propose.js]
owner: jjohare
review_trigger: a `vault --version` gate failure at boot; a request to re-register any deleted server; ontology-monitor, typed-spawn and ontology-workingset re-pointed off mcp/servers/lib/ontology-local.js (vault shipped, so this is now due; ADR-2136); a vaultSrc bump that changes the vault verb set
repo: agentbox
domain: BASELINE-container
lineage: ADR-2107 (no MCP for the corpus), ADR-2029 (rune, the gated-binary pattern this follows), ADR-2028 ([vault] path authority), ADR-023/ADR-054 (the retired bridge's own records), VisionFlow PRD-sovereign-corpus §4
---

# ADR-2108 — ontology-bridge is retired; the vault binary is baked by Nix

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

Reviewed the governed delta through `fc10fcfe6c55087a48724524490a86d9bd097714`: `agentbox.toml`, `flake.nix`, `schema/agentbox.toml.schema.json`. `[sidechain.<name>]` gains `faucet_asset` and `faucet_units`, projected as `SIDESTR_FAUCET_ASSET` / `SIDESTR_FAUCET_UNITS` into that chain's faucet program (the schema declares both on `[sidechain.dreamlab-txbt4]`), and `sidestr:dreamlab-txbt4` now grants BLAKES7 beside its sats. Nothing this record governs (ontology-bridge is retired; the vault binary is baked by Nix) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped forum-v2 relay verification — 2026-12-01

Reviewed the governed delta through `9588fda5997abaf3224c73428852fa9c5860b363`: `agentbox.toml`, `services/agentbox-manifest/tests/golden/live-agentbox.toml`, `services/agentbox-manifest/tests/golden/tui-write.live-merged.toml`. The change repoints every forum consumer from the retired v1 workers to the v2 workers (`forum_relay_url`, `forum_auth_api`, the governance and poker relay values, code defaults, identity-port relay allow-lists), adds the `check-no-v1-forum-endpoints` invariant and corrects the JunkieJarvis start-up log's brain label. Nothing this record governs (ontology-bridge is retired; the vault binary is baked by Nix) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped transcript-repair verification — 2026-11-30

Reviewed the governed delta through `50984e97c676dfefc42b1314ca558192f173facd`: `config/entrypoint-unified.sh`, `services/agentbox-manifest/tests/golden/stacks.claude-core.settings.json`.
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

Reviewed the governed-path delta through `7b610b630f256ae673c3d950d04690781fdcdd2a`: `agentbox.toml`, `flake.nix`, `schema/agentbox.toml.schema.json`, `services/agentbox-manifest/tests/golden/live-agentbox.toml`, `services/agentbox-manifest/tests/golden/tui-write.live-merged.toml`.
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



## Scoped deployment review — 2026-11-16

Reviewed at `350772de92685339dfff117e66088d8adeb44bec`; governed changes since the prior stamp: `agentbox.toml`. The reviewed rollout is limited to the journal/review integration, its Codex cron PATH and the operator-approved zero-budget audit hold. The guard refuses even a zero estimate; no model is called by its tests. Review/transport tests (83), journal tests (43) and cron checks (21) pass. Existing decision/status axes and unrelated acceptance limits remain. In particular, the Codex audit stays off until turn/spend confinement is implemented; this is not its activation receipt.


## Scoped source check — 2026-11-14

Reviewed at `0b97c79c2a2cab3a72e165a8110fc89392611014`. The shared changes concern memory accounting, Gemini configuration, spatial packages and AoE retirement. All changed TUI golden rows add qgis_local or update the consultant default; vault fields are unchanged. The Decision now reflects the existing immutable VisionClaw source pin and the already-landed vault-propose helper instead of treating both as future work. The retired-corpus-path gate and 21 vault precedence/fallback checks pass. No corpus write or image activation occurred.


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

## Context

ADR-2107 decided agents reach the corpus through a CLI. That decision is only
real once the old door is gone and the new one is in the image. Neither is
automatic: `ontology-bridge` was registered in four places and asserted in seven
golden byte-fixtures, and `vault` lives in the **parent** VisionClaw workspace,
which agentbox's flake cannot read.

## Decision

**Deleted.** `mcp/servers/ontology-bridge.js`; its entry in `mcp/mcp.json`, in
`/home/devuser/workspace/.mcp-hub-servers.json` and in
`[resources.mcp_hub].servers`; the `ENABLE_ONTOLOGY`-gated registration block in
`config/entrypoint-unified.sh` and the `ENABLE_ONTOLOGY` env the flake baked for
it; the `mcp.after-ontology-bridge.json` golden and the chain step that produced
it (nine mutations become eight).

**Relocated, not deleted.** `mcp/servers/ontology-propose.js` was never an MCP
server — a pure, synchronous request-descriptor builder that lived under
`mcp/servers/` only because the bridge was its first caller. Its one remaining
caller is the management API's KG-elevation route, which already preferred a
vendored package-local copy. The file therefore moves to
`management-api/lib/ontology-propose.js`, the dual-path require collapses to one,
and the flake's `buildPhaseExtra` vendoring step disappears. PRD §4 lists it
among the deletions; deleting the *file from `mcp/servers/`* honours that, while
deleting the *function* would have unmounted a live route this workstream does
not own. ADR-2109/ADR-2116 subsequently replaced that descriptor path with
`vault propose`; the helper now returns a checked PatchProposal and defaults
to dry-run so the elevation publisher remains the single publisher.

**Also deleted — the second door.** `mcp/servers/ontology-local.cjs` was never
registered as an MCP server (zero entries in `mcp.json` and
`.mcp-hub-servers.json`): it is a shell CLI over the same corpus, doing
search/get/neighbors/path/ask/validate/add with a hand-rolled markdown parse.
That makes it a *duplicate agent-facing door* under PRD Q11 (one corpus, one
implementation), and its `add` verb was the last ungoverned corpus write in this
repo. Deleted, and the write path went with it: `axiomAdd`/`propose` are stripped
from `mcp/servers/lib/ontology-local.js`, which orphaned and therefore deleted
`lib/ontology-authoring-authority.js` (the ADR-2022/ADR-2054 gate),
`lib/vault-frontmatter.js` (used only by that write path), its unit test, the CI
step that ran it, and `[skills.ontology].local_authoring` in the manifest and
schema. **This supersedes ADR-2022 and ADR-2054**, which govern a write path that
no longer exists. A gate is the right answer to a door you must keep; deleting
the door is better, and it cannot be flipped back on by a manifest edit.

**`lib/ontology-local.js` survives as a READ-ONLY library, deliberately.** Three
live consumers need it and none is an agent-facing corpus door: the per-turn
`config/hooks/ontology-monitor.cjs`, `lib/typed-spawn.js` and
`lib/ontology-workingset.js`. Re-pointing them at `vault` today would mean
editing a per-turn hot path against a binary that does not yet exist, untestable.
The file carries a header naming `vault` as its successor and the follow-up is
tracked in this ADR's review trigger. Verified still working: the monitor hook
matched 8 concepts from the corpus after the write path was removed.

**Governance stays separate.** ADR-2107 bans MCP for **the corpus**; decision
records and governance are not the corpus. The original cutover retained
`decision-tools`, `governance-bridge`, `harness-bridge` and `precedent-bridge`;
the later retirement of precedent-bridge does not restore a corpus MCP door.

**Baked.** `lib/vault.nix` builds `crates/vault` with `rustPlatform.buildRustPackage`,
`doCheck = true` (the golden build-parity tests are exactly the ones that must
not be skipped), and a stable `/opt/agentbox/bin/vault` symlink beside
`colloquy-mcp` — a `/nix/store` path recorded in prose or config dangles at the
next GC.

Gating follows `rune` (ADR-2029): selection at image composition, execution
checked separately.

- **Selection**, `flake.nix`: `vaultCliActive = [vault].root set && [vault].cli != false`.
  New manifest key `[vault].cli`, default true, REBUILD-class.
- **Liveness**, `config/entrypoint-unified.sh` Phase 5d(ii): runs
  `vault --version` and prints `vault OK` / `FAILED` / `MISSING` with the rebuild
  command. **Fail-loud, not fail-fatal** — the same contract `[vault]` itself
  keeps. A corpus agents cannot open must never be silent, but must not stop a
  container whose other subsystems are fine.

**Source.** The crate is in the parent VisionClaw workspace so it can share the
OntologyBlock parser and Whelk-rs with VisionClaw's ingest (PRD Q11). A flake may
not read a path outside its own tree, so `src = ../../crates/vault` is not
available. It arrives as a flake input, `vaultSrc`, `flake = false` — the same
mechanism `skills` already uses — currently pinned to
`github:DreamLab-AI/VisionClaw/fc6ead2e0bec748b2d6fbd16274708713baa35bd`.

## Consequences

**The absolute path is a known wart, and deliberate.** It is the only form that
crosses the submodule boundary while keeping the pin content-addressed in
`flake.lock`. It costs portability: a checkout elsewhere must override it. Two
exits, both one line: `--override-input vaultSrc path:<dir>` for a working-tree
build, or flip the input to
`github:DreamLab-AI/VisionClaw/<rev>?dir=crates/vault` once the crate is pushed.
The review trigger above is that push.

**`nix flake lock` fails until `crates/vault` exists.** WS-C is building it
concurrently. This is honest rather than hidden: a placeholder pin would have
made `nix flake check` pass while producing no binary.

**Not evaluated here.** This container has no `nix` (builds are host-side, tmux
window 6). The expression is written to the house patterns and reviewed against
`lib/rune.nix`, `lib/colloquy.nix` and `lib/podcast-ingest.nix`, but the first
real evaluation is the owner's rebuild.

**Goldens.** Six downstream fixtures were edited by excising the 14-line
`ontology-bridge` block and nothing else, each re-parsed as JSON to prove it. A
whole-file round-trip would have reformatted them and broken the byte parity the
chain test exists to assert. `capture-from-python.py`, the documented
regeneration recipe, had its step removed too so the recipe still reproduces the
fixture set it claims to.

## Verification

`implementation_status: partial` — deletions, registrations, goldens, gate and
manifest are complete and checked; the Nix build is not, because the crate does
not exist yet and this container cannot run `nix`.

`verified_commit` names the tree this work was written against (4fb44b789fa5); the
work itself is uncommitted, so `verified_paths` is left EMPTY and the staleness
gate stays inert. **In the landing commit, set `verified_paths` to
`[lib/vault.nix, flake.nix, agentbox.toml, schema/agentbox.toml.schema.json, config/entrypoint-unified.sh, mcp/mcp.json, services/agentbox-manifest/tests/golden, management-api/lib/ontology-propose.js]` and bump `verified_commit` to that commit.** Arming it now would
fire a false STALE on the commit that lands the change.

Established by:

- `grep -rn "ontology-bridge" flake.nix agentbox.toml config/entrypoint-unified.sh mcp/ services/agentbox-manifest/{src,tests}`
  → only ADR-referencing comments remain.
- Every edited golden re-parsed with `json.loads` after excision; each shrank by
  exactly 14 lines (13 for `mcp.after-protect-ns.json`'s offset block) and
  `mcp.after-precedent-bridge.json` now begins its `precedent-bridge` key
  immediately after `agentic-qe`.
- `bash -n config/entrypoint-unified.sh` → clean.
- `node --check` / import of every rewritten JS and `.mjs`; `submit-proposals.mjs`
  exercised end-to-end against a stub `vault` (resolution, diff generation,
  dry-run state isolation).
- `agentbox.toml` `[vault].cli` validated against the extended
  `schema/agentbox.toml.schema.json` (`additionalProperties: false` made the
  schema edit mandatory, not optional).

**Owner's rebuild and check:**

```bash
# tmux window 6 (host shell) — NEVER from inside the container
tmux send-keys -t 6 './scripts/launch.sh rebuild dev' Enter    # ~15 min, REBUILD-class

# before that, to evaluate without the pin resolving:
nix flake check --override-input vaultSrc path:/home/devuser/workspace/project/crates/vault
nix build .#packages.x86_64-linux.vault \
  --override-input vaultSrc path:/home/devuser/workspace/project/crates/vault

# after boot, the gate speaks for itself:
docker logs <container> 2>&1 | grep '\[5d/8\] vault'
```

## Disposition — 2026-10-02

- **Suitability:** fits. The Nix-baked binary is the right mechanism. The *source* of the pin changes under the estate's break-out edict.
- **Priority:** P1 for the pin (done). P2 for the break-out, which waits for the owner's go.
- **Pin (owner decision 2026-10-02, R10):** `vaultSrc` moved from `0c195f7605f3` to VisionClaw main `64512141bd01` in `e70fcb5df`. At `0c195f760`, `vault build --with-rvdb` predates `f95d0acc1`, and the Loom reload check rejects its vector records. The pin is proven by a real `nix build` of `lib/vault.nix` against the locked inputs, with `doCheck` on: `/nix/store/p00pdlbychd3w5zk63grbdmqr4cdmh4c-vault-0.1.0`, all tests green. The "absolute path" wart in §Consequences is gone: the input is `github:DreamLab-AI/VisionClaw/<rev>`. Note also that `.#packages.<system>.vault` in the recipe above is not a flake output. `vaultPkg` is a `let` binding, so build `lib/vault.nix` directly.
- **Pin (2026-10-03, custody repin):** `vaultSrc` moved from `64512141bd01` to VisionClaw main `94dc0ff60923` (owner rule: estate pins move forward). The vault side of the change: `nostr-bbs-core` pinned to `=1.0.0-beta.13` (crates.io, not yanked), vault-core publish metadata, and a cast-safety change in `domain_class_id` with the same signature and results. No new `git+` source in `Cargo.lock`; the whelk rev, and with it the one `outputHashes` entry, is unchanged. The narHash was computed with the NAR-serialisation method that reproduces the previous pin's hash exactly. Unlike the entry above, this pin is **not yet proven by a `nix build`**; the owner's agentbox rebuild proves it.
- **Pin (2026-10-05, PRD-029):** `vaultSrc` moved from `94dc0ff60923` to VisionClaw main `f0ba2b2a54f2` (first `d33400fa6561`, then forward to pick up the NIP-42 publish fix so the baked `vault propose` can post to the forum relay), which carries PRD-029 (ADR-2124 to 2128): `disjoint-with` and `defines-as` are understood, `vault validate` refuses `DISJOINT_NOT_SIBLINGS`, `NON_EL_DEFINITION` and `DEFINITION_OVER_TRANSITIVE`, `vault build` refuses an unsatisfiable class and stamps `owl:versionIRI`, and reasoning refuses with `WHELK_RELEVANT_CAP` instead of hanging. No new `git+` source in `Cargo.lock` and the whelk rev is unchanged, so `outputHashes` stays. The narHash comes from the same NAR-serialisation method, which reproduced `94dc0ff`'s recorded `sha256-1mQSa9…` exactly before it was trusted for the new rev. Not yet proven by a `nix build`; the next agentbox rebuild proves it.
- **Pin (2026-10-20, ADR-2147 amended):** `vaultSrc` moved from `4a197008af1b` to VisionClaw main `e2d4e2cc1314` (merge of PR #33): `vault` now takes its certificate engine from the `rdfs-certificate` 0.1.0 crate on crates.io, shared with ontomark 0.6.0 (ontomark ADR-OM-009). The new dependency is a registry crate, fetched through `cargoLock.lockFile` by its lockfile checksum, so `outputHashes` is unchanged (still only the whelk `git+` rev). narHash by the same NAR-serialisation method as the previous entry. Proven by the next agentbox rebuild.
- **Pin (2026-10-20, ADR-2147):** `vaultSrc` moved from `4fe620296a82` to VisionClaw main `4a197008af1b` (merge of PR #32), which carries VisionClaw ADR-2147: `vault certify` (RDFS derivation certificate in the `oo-cert/1` format, Whelk-parity exit condition) and the `consequences` delta on `vault propose` / the kind-31402, plus the SHACL label-datatype fix. `Cargo.lock` gains no `git+` source; the whelk rev `79a1ee21` and its `outputHashes` entry are unchanged. The narHash comes from the same NAR-serialisation method, which reproduced `4fe62029`'s recorded `sha256-KHBP0c…` exactly before it was trusted for the new rev. Not yet proven by a `nix build`; the next agentbox rebuild proves it, and `vault certify --help` in the rebuilt image is the check.
- **Pin (2026-12-05, vocabulary 3):** `vaultSrc` moved from `f3bbb430ea00` to VisionClaw main `fc6ead2e0bec`, which carries the vault side of corpus vocabulary 3 (`37a08cf11`, `bb686f270`, `00ee6fb0b`: `working_types` read as a map, a broken roster is an error, `human:` no longer certifies, `at` must be a time, visibility honoured only on working pages). The baked `vault` at `f3bbb430` refuses the current visionGraph vocabulary (`working_types: invalid type: map, expected a set`), so `vault propose` failed inside the container (found under agentbox ADR-2231). `Cargo.lock` gains no `git+` source and the whelk rev `79a1ee21` is unchanged, so `outputHashes` stays. The narHash comes from the same NAR-serialisation method, which reproduced `f3bbb430`'s recorded `sha256-7XMSLV…` exactly before it was trusted for the new rev; `lastModified` is the commit time. At `fc6ead2e` the crate's suite passes (`cargo test --release -p vault`: 14 suites, 405 tests), and a binary built there accepts the current vocabulary: a grouped `vault propose --dry-run` of 35 pages completes (unsigned, since this rev refuses to sign grouped proposals until the consumer applies them atomically), and each page proposed singly builds a signed 31402 with no blockers. Not yet proven by a `nix build`; the next agentbox rebuild proves it.
- **Break-out judgement (standing edict 2026-10-02):** Is it generalisable, meaning could another operator use it with their own Obsidian corpus and ontology?
  - **`vault-core`: yes.** Its dependencies are all on crates.io, with no VisionClaw internals. The page/frontmatter parser, vocabulary model, OKF v0.2 types, link graph and promotion machine are format-level. Coupling points:
    1. `vocabulary.rs` defaults the namespaces to `urn:ngm:class:` / `urn:ngm:individual:` and builds in the `vc`/`ngm`/`ngmi` → `narrativegoldmine.com` prefixes. These belong in the estate's `vocabulary.yaml`.
    2. `domains.rs` is the estate's domain registry and GPU clustering ids, and VisionClaw's GPU actors call it. It is VisionClaw-only.
    3. `proposal.rs` hard-codes `PROPOSAL_NAMESPACE = urn:ngm:proposal:`, and its prose ties the payload to forum kind 31402.
    4. The `knowledge/` + `working/` two-vault layout is a convention. It is documented in VisionClaw `docs/VAULT-corpus-format.md` and can become the crate's format spec.
    5. The crates.io name `vault-core` belongs to an unrelated project.
  - **`vault` (CLI): partly.** `validate`, `find`/`retrieve`/`tree`, `edit --expect`, `gate`, `conflicts` and the TTL/OKF part of `build` are generic. Coupling points:
    1. **`whelk` is a git dependency** (`jjohare/whelk-rs` at `79a1ee2`, an MIT fork of `b-gehrke/whelk-rs`). crates.io refuses git dependencies, and the crates.io name `whelk` belongs to another author. This blocks publication.
    2. `narrativegoldmine.com` IRIs are compiled into `build/turtle.rs`, `build/webvowl.rs`, `build/graph_tiers.rs`, `projection.rs` and `whelk.rs`.
    3. `build/generation.rs` stamps `visionGraph@<commit>`.
    4. `build/rvdb.rs` defaults to the LAN embedder `192.168.2.132:9997` and `bge-small-en-v1.5`, with `loom:ontology-corpus:` record ids.
    5. NGG1 graph tiers, `scaffold-index.json` and WebVOWL are the explorer's and Loom's formats.
    6. `propose` and `nostr.rs` post dreamlab forum 31402 events.
    7. `repair bodies` is a Logseq→Obsidian migration tool.
    8. The crates.io name `vault` is taken.
- **Plan (not started: needs the owner's go):**
  1. New repository `DreamLab-AI/okf-vault`, AGPL-3.0-only unless the owner relicenses. History is carried by `git filter-repo` on `crates/vault-core` and `crates/vault`.
  2. Publish Whelk first. Either `b-gehrke/whelk-rs` upstream takes the fork's changes and publishes, or `whelk-rs` is published from the fork with attribution. Both names are free today.
  3. `okf-vault-core` 0.2.0 (lib name stays `vault_core`): drop the `ngm` defaults and builtin prefixes, so namespaces come only from `vocabulary.yaml`, and make the proposal namespace a vocabulary key. `domains.rs` stays in VisionClaw.
  4. `okf-vault` 0.2.0 (binary still `vault`): IRIs, generation prefix and embedder endpoint come from the vocabulary file or flags, with no LAN default. Behind cargo features: `rvdb` (embedding sidecar), `forum` (31402 via `nostr-bbs-core`) and `explorer` (NGG1/WebVOWL/scaffold).
  5. VisionClaw keeps a thin adapter: the domain registry, its `vocabulary.yaml` with the `ngm` namespaces, and a dependency on `okf-vault-core` with all features on. The golden-parity tests stay in VisionClaw as its adapter's acceptance test.
  6. agentbox switches `lib/vault.nix` from the `vaultSrc` flake input to the published crate. That retires the input, and with it the cross-repo commit pin this ADR documents.
- **Done today, toward step 3:** `vault-core` is publishable in place. It has crates.io metadata, a README and licence, a pedantic-clippy cast fix in `domains.rs`, clean `cargo doc --no-deps` (`-D warnings`), and 453 tests green across both crates. `cargo publish --dry-run` passes with `publish` flipped temporarily, and `publish = false` stays as the go gate. `vault` cannot package until step 2 lands.
- **Why here:** VisionClaw's `scripts/adr-ratchet.sh` admits a new proposed ADR only if a proposed one closes in the same push. Closing another record to make room is not this worker's decision, so the plan is recorded here as the brief directs. When the owner says go, it becomes a VisionClaw ADR that supersedes ADR-2113's "Crate home" clause (PRD Q11).

## Extraction ownership supersession — 2026-10-11

The historical `DreamLab-AI/okf-vault` plan in the 2026-10-02 disposition is
replaced at the repository/package ownership level by
[Ontomark](https://github.com/DreamLab-AI/ontomark) and
[ADR-2136](ADR-2136-pin-the-shared-ontology-toolchain.md). The historical pin and
build receipts above remain evidence for their own revisions; they are not
rewritten as Ontomark activation receipts.

The selected producer publishes `ontomark-parse`, `ontomark-model`,
`ontomark-reason`, `ontomark-compile`, `ontomark-ngg1` and `whelk-el`, with an
explicitly relicensed permissive core and preserved upstream notices. Governance
posting and signing stay outside that core. Graph rendering belongs to Ontomark
`packages/graph`; VOWL retains its compatibility and physics surface, and the
standalone Obsidian repository owns its host integration.

This section supersedes the proposed repository/name/licence assumptions of the
old extraction plan only. It leaves the accepted CLI-door, manifest path
authority, governed writes and immutable Nix packaging requirements intact.
Agentbox repinning and runtime acceptance remain separately tracked in ADR-2136;
publication alone does not retire the current source pin or read-only helpers.

## Close-out 2026-10-30

`partial/staged → complete/live`, verified at `e786197ccb9f56c638d4b0181e77f33ab38b7db9`. The only gap Verification named was the Nix build ("the crate does not exist yet and this container cannot run `nix`"). That build now exists and is the running binary. `verified_paths` is armed with the list Verification prescribed.

- Running image: `.agentbox-build/active.json` (host, read via the project bind) records `sourceCommit` `e786197ccb9f56c638d4b0181e77f33ab38b7db9`, `sourceDirty: false`, `delivery: registry`, `activatedAt` 2026-10-30T14:22:59.281Z, `imageId` `sha256:9776d2fc515c…`; `docker inspect agentbox --format '{{.Image}}'` and `$AGENTBOX_IMAGE_HASH` both return `sha256:9776d2fc515c5922cde9f7791248f731416192a6b4a66e8d6d06b15bfd5c892d`. The running container therefore runs main at `e786197cc`.
- `docker logs agentbox 2>&1 | grep '\[5d/8\] vault'` (the check this record names) → `[5d/8] vault OK — vault 0.1.0 (/opt/agentbox/bin/vault)`.
- `vault --version` → `vault 0.1.0`, resolved from `/nix/store/83ilg82h5ar8vvnqqzysamvxc08iycxq-vault-0.1.0/bin`.
- Deletions hold on main: `mcp/servers/ontology-bridge.js` and `mcp/servers/ontology-local.cjs` are absent; `grep -c ontology-bridge mcp/mcp.json` and the baked `/opt/agentbox/mcp/mcp.json` → 1 each, the `decision-tools` description that records the retirement. `lib/ontology-local.js` survives at `mcp/servers/lib/ontology-local.js` as the read-only library this Decision keeps on purpose.

Not claimed: the review-trigger follow-on (re-point `ontology-monitor`, `typed-spawn` and `ontology-workingset` off `ontology-local.js`); ADR-2136 still owns that. Found while verifying, and outside this record's Decision: the baked `vault 0.1.0` no longer has `find`/`retrieve`/`tree`/`edit`/`create`/`apply` ("Moved: … now live in the `ontomark` CLI"), while `flake.nix:950-953` still says vault keeps them. ADR-2109's close-out records the consumer impact.

`review_trigger` (2026-10-30): the remote-push clause was closed by the 2026-10-02 pin to `github:DreamLab-AI/VisionClaw/<rev>`, and "vault shipping" fired with this close-out. The trigger now names what is still pending.

## Re-verification — 2026-10-31 at `b65c3d4ed`

Today's commits: `2d49681bf` (management API), `b7a1d0955` (ontology-augment), `f4beec643` (skills and docs), `7aa9365d4` (path tiers), `6aaf3bb46` (podcast submitter), `eff6c29c1`, `4a07fbfb3` (ontomark v0.6.1 pin). Owner decision 2026-10-31 (Ontomark DEPRECATION §14): `ontomark` is the one corpus CLI; `vault` keeps only the governance transport, `propose` and `panel publish`, per Ontomark ADR-OM-005 decisions 5-6.

The discrepancy recorded in the 2026-10 note above is fixed: `flake.nix` no longer says `vault` keeps `find`/`retrieve`/`tree`/`edit`; its comment names the verbs `ontomark` owns and the two `vault` keeps. `lib/ontomark.nix` pins ontomark 0.6.1 (release asset sha256 `7c41ea49…`, SRI `sha256-fEHq…`; the `jev` source build at `4699ee08b`, NAR hash computed by a method that reproduces the previous `13af4234` pin). The decision (`ontology-bridge` retired; the corpus CLIs baked by Nix) holds. The running image still carries 0.6.0 until the owner's rebuild.

Re-verified 2026-10-31 at `97f298db5`: the only delta on this record's governed paths since the previous verification is the sprint-W7 additive work (ADR-2139 Decision 5 `state_budget_tokens`; ADR-2090 `bypass_projects`): new optional keys that default to today's behaviour, in agentbox.toml, config/entrypoint-unified.sh, schema/agentbox.toml.schema.json. None of it touches this record's decision. Re-verified by `git diff 753788564..97f298db5 -- <governed paths>`; status axes unchanged.

## Re-verification — 2026-10-31 (`1e41b64b624af97cf49771d08da82fbf3743acbd`)

Tripped by the W8 ADR-sprint changes. Governed-path delta since `753788564`: `agentbox.toml` gains only four `[model_routing.routes]` entries (`diagram-polish`, `diagram-narrative`, `diagram-synthesis`, `seal-review`) and a comment block (ADR-2130); `schema/agentbox.toml.schema.json` widens the `model_routing.routes` host pattern to `claude|codex|loom|zai` and adds those four keys (ADR-2130). No key, table or code path this record decides is touched, so the decision and status axes are unchanged. Judged from the diff (re-runnable: `git diff 753788564..1e41b64b6 -- lib/vault.nix flake.nix agentbox.toml schema/agentbox.toml.schema.json config/entrypoint-unified.sh mcp/mcp.json services/agentbox-manifest/tests/golden management-api/lib/ontology-propose.js`; re-run at integration and the summary above matches it), not by re-running this record's own acceptance checks.

Re-verified 2026-10-31 at `2f15c531b02b8f8393d68d29ce3491712bdd862c` (W7 and W8 integration, `adr-sprint/w78`). Governed-path delta since `97f298db5`: `agentbox.toml`: the four `[model_routing.routes]` diagram routes with their comment block (ADR-2130), and a wording fix on the `bypass_projects` comment (brackets forbidden, scoped to skill routing; ADR-2090); `config/entrypoint-unified.sh`: one line, the `system-one-project --format json` call no longer discards stderr, so a refused slot's reason reaches the boot log (zero bytes on the shipped manifest, checked; the call is still `|| true`, so boot behaviour is unchanged); `schema/agentbox.toml.schema.json`: the `model_routing.routes` host pattern widened to `claude|codex|loom|zai` with four route keys (ADR-2130), and the `bypass_projects` item pattern forbidding `[` and `]` with its description scoped to skill routing (ADR-2090). Read from the diff and checked against the merged tree's gates (cargo, jest, validator); nothing it changes is a key, table or code path this record decides, so the decision and status axes are unchanged. Re-run: `git diff 97f298db5..2f15c531b -- agentbox.toml config/entrypoint-unified.sh schema/agentbox.toml.schema.json`.

## Re-verification — 2026-11-01 (ADR-2164 amendment)

Governed path `config/entrypoint-unified.sh` changed since `2f15c531b`: two hunks (`git diff 2f15c531b..e1893e236 -- config/entrypoint-unified.sh`), both inside the trajectory-recorder hook registration block (its comment, the removed `TRAJ_CONNINFO` input, the `pfx` prefix and the command join), which stops inlining the database conninfo and the learning gates into the registered command. Nothing else in the file changed in that range. This record's claims do not concern that block (matches for trajectory/TRAJ_/RUVECTOR_PG_CONNINFO in it: 0, none about the registration). Decision unchanged; `verified_commit` bumped.

## Re-verification — 2026-11-01 (`cc949bb79`)

Governed-path delta since `e1893e236` is the RuVector Postgres credential custody change (ADR-2164 amendment 2), nothing else:

- `agentbox.toml`: the two `conninfo` URLs drop the `@@RUVECTOR_PG_PASSWORD@@` placeholder password, with their comments.
- `config/entrypoint-unified.sh`: adds `_ab_pg_credential_prepare` and the credential-scrub block, replaces every `RUVECTOR_PG_CONNINFO` site (`.mcp.json`, Codex, ingest command line, runtime-env export, routing-label hook command) with the parts and the password-file path, and removes the claude-flow template copy.
- `flake.nix`: removes the claude-flow config template (`claudeFlowConfigJson` and its `cp`) and the baked `RUVECTOR_PG_CONNINFO` image Env entry, and rewords one dream-engine supervisor comment.
- `mcp/mcp.json`: `${RUVECTOR_PG_CONNINFO}` env entries become the parts plus the password-file path.

Nothing this record decides is changed; its status axes are unchanged. Re-run: `git diff e1893e236..cc949bb79 -- agentbox.toml config/entrypoint-unified.sh flake.nix mcp/mcp.json`.

Re-stamped again at `09067b095`: the one further change to `config/entrypoint-unified.sh` since `cc949bb79` extends the credential-scrub block so it also walks every `mcpServers` object in Claude Code's per-user state (`~/.claude/.claude.json`, `~/.claude.json`), where the resolved MCP config is cached. Nothing this record decides is changed. Re-run: `git diff cc949bb79..09067b095 -- config/entrypoint-unified.sh`.

## Re-verification — 2026-11-01 (`4f3bd5325`)

Governed-path delta since `09067b095`: `config/entrypoint-unified.sh`: the credential-scrub block (`PGSCRUB_MARKER`) now also rewrites Claude Code's backups and the `*.pre-*`/`*.bak*` snapshots of the projected config, writes atomically (sibling temp file, fsync, rename) keeping owner and mode, and scopes its text rules to RuVector's own values (ADR-2164 amendment 4). This record's decision does not concern these changes. Decision unchanged; `verified_commit` bumped. Re-run: `git diff 09067b095..4f3bd5325 -- config/entrypoint-unified.sh`.

Re-verified 2026-11-05 at `3beca506c` for ADR-2177: the only change to this record's governed paths since its last stamp is ADR-2177's additive SuperSplat hunk (a gated package set and supervisor block, one toml/schema key, a skill registration); this record's decision is unaffected.

Re-verified 2026-11-10 at `062487bec` (PR #43, `dream-review-ledger`; ADR-2190). Governed-path delta since `e2b49adfc`: `schema/agentbox.toml.schema.json` gains three optional string properties in the `dream_machine` object (`git_author_name`, `git_author_email`, `artefact_dir`, `:2981-2992`); no other property, type or closure in the schema changes. The `[vault]` and ontology keys are untouched. The decision and status axes are unchanged. Re-run: `git diff e2b49adfc..062487bec -- schema/agentbox.toml.schema.json`.

Re-verified 2026-11-10 at `69d4a8488` (PR #43 review fixes; ADR-2190). Governed-path delta since `062487bec`: `schema/agentbox.toml.schema.json` rewrites only the `description` strings of the three `dream_machine` keys added at `062487bec` (`git_author_name`, `git_author_email`, `artefact_dir`, `:2981-2992`): the identity becomes a fallback and the artefact directory notes the legacy-path guard; no property, type, default or closure changes. The ontology and vault keys are untouched. The decision and status axes are unchanged. Re-run: `git diff 062487bec..69d4a8488 -- schema/agentbox.toml.schema.json`.

Re-verified 2026-11-10 at `571c0ad43` (PR #45, ADR-2191, the Bend toolchain). Governed-path delta since `69d4a8488`: `agentbox.toml` gains `[toolchains].bend = true`; `flake.nix` gains `bendLib` and `bendPackages`, one `++ bendPackages` in `allPackages` and one in the `toolchains` layer group, and `ENABLE_BEND` in the image environment; `schema/agentbox.toml.schema.json` gains the boolean `toolchains.bend`. Every hunk is an addition apart from one re-wrapped line in the `toolchains` layer group. The change adds a gated language toolchain and no listener, published port, mount, volume, supervisor program, secret, identity, model route, vault path, registry entry or Nostr kind, and it alters no existing gate, so what this record decides is not touched. CI on that commit passed the flake evaluation on both architectures, config validation with the TUI round trip, the contract and adapter suites and the custody rehearsal. Re-run: `git diff 69d4a8488..571c0ad43 -- <verified_paths>`.

Re-verified 2026-11-11 at `237178730` (ADR-2192, ADR-2193, ADR-2194 at `04638a618`; ADR-2195 at this commit). Governed-path delta since `571c0ad43`: `agentbox.toml` gains `[skills.routing] scope = "all"` (ADR-2192) and `cad = false`, `cad_print = false` under `[skills.spatial_and_3d]` (ADR-2195); `config/entrypoint-unified.sh` reads `[skills.routing].scope` and, only when it is `all`, adds `AGENTBOX_SKILL_ROUTE_SCOPE=all` to the routing hook command and to `runtime-env.sh` (which also gains one comment line); `flake.nix` gains `supervisordLauncher`, listed ahead of `pythonRuntimeEnv` in `pythonBasePackages` (ADR-2193: PID 1 is started by the runtime env's interpreter; the entrypoint's `exec supervisord` line is unchanged), `motionRenderPkg` in `skillToolPackages` (ADR-2194), and the CAD gate (ADR-2195): `cadLib`, `cadEnabled`, two gated additions to `spatialPackages`, a gated `[program:cad-engine]` block bound to `127.0.0.1:3245`, gated `/usr/share/fonts` links and `ENABLE_CAD` in the image environment; `schema/agentbox.toml.schema.json` gains the `scope` enum under `skills.routing` and the `cad` and `cad_print` booleans under `skills.spatial_and_3d`. The changes add a routing scope setting, a launcher for PID 1, one Rust skill tool and a gated-off CAD feature. They add no published port, mount, volume, secret, identity, model route, vault path, registry entry or Nostr kind, and alter no existing gate, so what this record decides is not touched. Run on this commit in the container: the configuration jest suites (294 passed), `skill-lint`, `skill-count-check`, the manifest validator, the egress register check, the secret inventory, the crate licensing check, the role-isolation and runtime-contract shell tests, `python-runtime-path` and `cad-launcher`. The flake was NOT evaluated (no Nix in the container) and no image has been built from it. The decision and status axes are unchanged. Re-run: `git diff 571c0ad43..237178730 -- <verified_paths>`.

Re-verified 2026-11-11 at `1e7d1d2b2`. Governed-path delta since `237178730`: `agentbox.toml` only, where `[skills.spatial_and_3d]` `cad` and `cad_print` go from `false` to `true` (ADR-2195, operator's decision) and their comment is reworded. No other key changes. The gated additions this turns on are the ones the previous note describes as gated off: the CAD launcher, wheelhouse and Xvfb in `spatialPackages`, `[program:cad-engine]`, the `/usr/share/fonts` links and, for `cad_print`, OrcaSlicer. None has been evaluated or built. The manifest validator and `tests/config/cad-launcher.test.sh` (35) pass on this commit.

Re-verified 2026-11-11 at `a1d16473e` (skill-estate audit). Governed-path delta since `1e7d1d2b2`: `agentbox.toml` sets `[system_one.consumers].skill_intent = false` (it doubled each routed turn's input for a blind pick that was never adopted; identical picks on the 86 labelled cases at half the cost) and rewords one comment under `[skills.routing]` (the hook is registered with an 8 s timeout); no other key changes. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint and its self-test, skill-count, routing-table, the manifest validator, the router jest suites (104) and configuration jest (301), corpus and parity tests (the corpus's baked-versus-repo comparison fails in this container until the next rebuild carries the new descriptions; CI has no baked tree and skips it). The decision and status axes are unchanged.

Re-verified 2026-11-11 at `924f4282a` (ADR-2196). Governed-path delta since `a1d16473e`: `agentbox.toml` rewords the `[skills.routing].label_log` comment to record that EXP-B8 is over (the key was already `false`); no key changes; `config/entrypoint-unified.sh` drops the `_probe_closure` of the deleted openai-codex MCP server, which would have failed the boot under `ENABLE_CODEX`; `flake.nix` adds `semgrep`, `gitleaks`, `trivy` and `jujutsu` to the ungated `basePackages`; removes `codexMcpPkg`, its `npmServicePackages` entry and its copy into the openai-codex skill folder (the codex CLI, `toolchains.codex` and the codex-plugin-cc payload are unchanged); and gives `[program:podcast-cron]`'s `environment=` PATH util-linux and `vaultPackages` via `lib.makeBinPath`; regenerated `agentbox-manifest` stacks goldens (openai-codex and playwright out, codex-companion and browser in). No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (124), skill-count, routing-table, the manifest validator, router and configuration jest, the corpus test (its baked-versus-repo comparison fails in-container until the next rebuild), and the agentbox-manifest and podcast-ingest cargo tests. The Nix changes are not evaluated or built. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `0ed05167b` (ADR-2196, removal of the dead `skills.browser.playwright` switch). Governed-path delta since `924f4282a`: `agentbox.toml` removes `[skills.browser].playwright` and its comment (the key was `false` and drove no skill); `flake.nix` drops `playwright` from the security-exception filter and `ENABLE_PLAYWRIGHT` from the image environment (the playwright skill is gone and local browsers are forbidden here); `schema/agentbox.toml.schema.json` removes the `skills.browser.playwright` property and the `security.exceptions.playwright` block; the agentbox-manifest TUI goldens, edited to drop the key. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator, manifest catalogue, configuration jest (301), agentbox-manifest cargo tests (235), skill lint (124). The flake edits are two whole-line deletions, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `f475e0b8e` (ADR-2196, removal of the dead `skills.browser.qe_browser` switch). Governed-path delta since `0ed05167b`: `agentbox.toml` removes `[skills.browser].qe_browser`; `flake.nix` drops `ENABLE_QE_BROWSER` from the image environment (nothing read it); `schema/agentbox.toml.schema.json` removes the `skills.browser.qe_browser` property; the agentbox-manifest TUI reader, writer, goldens and TUI fixtures drop the key. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator (live and default manifests), manifest catalogue, configuration jest (301), the TUI non-interactive validation (5), agentbox-manifest cargo tests (235). The flake edit is one whole-line deletion, not evaluated. The decision and status axes are unchanged.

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

## Re-verification — 2026-11-20 at `9263a39761c0c69e651e77ec1c91be33f015a1b5`

Governed delta: `config/entrypoint-unified.sh` changed in one block: the browser-gpu registration probe (~:2248) now accepts HTTP 200 or 503 from `http://browsercontainer:8931/health` instead of `curl -f` (ADR-2207 D5), a net +2 lines, so every line after ~:2248 sits two lines lower. Nothing else in the file moved. The vault bake and ontology bridge retirement are untouched. The Decision is unchanged and no claim of this record is falsified by the ADR-2207 sidecar refresh. Commands run: `git diff de01d60a4..9263a3976 -- lib/vault.nix flake.nix agentbox.toml schema/agentbox.toml.schema.json config/entrypoint-unified.sh mcp/mcp.json services/agentbox-manifest/tests/golden management-api/lib/ontology-propose.js`; `bash -n config/entrypoint-unified.sh` → clean. Re-run the diff to reproduce.

## Re-verification — 2026-11-20 at `f6a87328266381a2f2f1bf6ddf7050ebd72eda49`

Governed delta: `config/entrypoint-unified.sh` changed in one hunk, `:2336-2348` (W3-05, ADR-2210): the `[interaction_plane.proxy]` projection now sources `config/lib/nip98-config.sh` and calls `ab_nip98_project` when that file is readable, and otherwise falls back to the previous `agentbox-manifest nip98-config` call. The hunk is a net +6 lines, so every entrypoint line after about `:2348` sits six lower than at the previous stamp; line citations in earlier notes are as of their own commits. Governed delta: `flake.nix` changed in one line, `:3169`: the `[program:nip98-proxy]` supervisor `environment=` gains `NIP98_PROXY_REQUIRE_CONFIG="1"` (W3-05, ADR-2210). One line replaces one line, so no `flake.nix` citation moves, and nothing else in the file changed. Neither change touches what this record decides. `bash -n config/entrypoint-unified.sh` → clean. The Decision is unchanged and no claim of this record is falsified by the JOURNAL-LOCK (ADR-2211), W3-05 (ADR-2210) or Podkey-policy (ADR-2212) merges. Commands run: `git diff 2ebc3859c..f6a873282 -- lib/vault.nix flake.nix agentbox.toml schema/agentbox.toml.schema.json config/entrypoint-unified.sh mcp/mcp.json services/agentbox-manifest/tests/golden management-api/lib/ontology-propose.js`. Re-run the diff to reproduce.

## Re-verification — 2026-11-20 at `0913d5458837d8c4d1fa4b5b3e52b70e7975cb5a` (closeout branch)

Governed delta: `config/entrypoint-unified.sh` changed only in a comment block at `:2333-2339` above the nip98 projection (net +2 lines, so lines after `:2338` move by +2). No executable line changed. `flake.nix` changed only in a comment in the generated compose file's header (R-025, the optional `claude-zai` sidecar, `:4164-4169`): comment text, one line longer, so `flake.nix` lines after `:4165` move by +1. No program, port, mount, environment value or derivation changes. Citations in this record to lines after these points are as of their own commit and are not renumbered. Commands run on this commit: `git diff 6a73c5a73..0913d5458 -- <the paths above>` read in full; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified.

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

Governed delta since `469e55367`: `config/entrypoint-unified.sh`, `schema/agentbox.toml.schema.json`. In `config/entrypoint-unified.sh` the only hunk is in the `[interaction_plane.proxy]` projection (`:2343-2357`): the fallback branch, taken only when `config/lib/nip98-config.sh` is unreadable, now chowns a root-owned workspace `.agentbox` back to devuser first (`:2348-2350`), and a comment records that the fallback leaves the file `1000:1000 0600` so the door stays closed under role isolation (`:2353-2354`). Five lines added, so lines after `:2347` sit five lower than at `8db362bc5`. `schema/agentbox.toml.schema.json` gains the optional `adapters.connect_timeout_ms` property (ADR-2035: one integer, or a table of per-slot integers, each at least 1) at `:101-145`. It is additive, 45 lines, so lines after `:99` sit 45 lower than at `8db362bc5`; no existing property is changed or tightened. The vault bake and `[vault]` schema (`additionalProperties: false` on the vault node) are untouched; the new property is under `adapters`.

Judged from `git diff 469e55367..06c2f7011 -- config/entrypoint-unified.sh schema/agentbox.toml.schema.json`, read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Re-verification — 2026-11-23 (2) at `538c223973ee1aa1fb18a7521b5ea91d3e9535ac`

Governed delta since `06c2f7011`: `agentbox.toml`, `flake.nix`, `schema/agentbox.toml.schema.json`. The delta is the poker house seat's optional operator alert (`e59b51980`), plus the seat binary pin (`538c22397`, `lib/poker-citizen.nix`, not a path this record governs). `agentbox.toml` gains one commented-out `# alert_pubkey = ""` line under `[poker_citizen]` (`:2098`); no key or value changes, and lines after `:2095` sit one lower (`role_isolation = false` is now `:2616`, was `:2615`); `flake.nix` gains `pokerCitizenAlert` (`:473`) and the per-seat `alertPubkey` (`:489`), each `unplaceheld (… or "")`, and appends `POKER_CITIZEN_ALERT_PUBKEY` to the `[program:poker-citizen]` and `[program:poker-citizen-<name>]` environment lines only when the value is non-empty (`:3434`, `:3449`); lines after `:468` sit three lower and lines after `:486` four lower; `schema/agentbox.toml.schema.json` declares an optional `alert_pubkey` string (pattern `^([0-9a-fA-F]{64}|npub1[0-9a-z]+)?$`) on `[poker_citizen]` (`:4281`) and on `[poker_citizen.<name>]` (`:4311`); the per-seat object keeps `additionalProperties: false`; lines after `:4277` sit five lower and after `:4302` ten lower. Every hunk is additive: one optional key under `[poker_citizen]` and `[poker_citizen.<name>]` and one environment projection; the seat opens no listener and adds no program, port, mount, volume or manifest gate. Nothing this record decides (ontology-bridge is retired; the vault binary is baked by Nix) reads `alert_pubkey` or `POKER_CITIZEN_ALERT_PUBKEY`. Review trigger: not fired.

Judged from `git diff 06c2f7011..538c22397 -- agentbox.toml flake.nix schema/agentbox.toml.schema.json`, the hunks read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Re-verification — 2026-11-25 at `baad4cdc100777f84f09edce22698fb9573858b9`

Governed delta since `538c22397`: `agentbox.toml` only, one line. `d6b019afb` sets `[features.jev_compaction].cache_warm` from `"compact"` to `"off"` (`agentbox.toml:809`): an idle session near prompt-cache expiry is no longer compacted; threshold compaction (`compact_at_percent`, `compact_at_tokens`) and `enabled = true` (`:802`) are unchanged. The hunk is line-count neutral, so no `agentbox.toml:NNNN` citation moves.

This record retires ontology-bridge and bakes the `vault` binary by Nix. `[vault]` and the ontology keys are untouched. Separately, and outside this record's governed paths, `lib/ontomark.nix` now pins ontomark 0.10.0 (`baad4cdc1`); the sections here that name 0.6.1 are dated and stay as of their date. Claim still true.

Checked with `git diff 538c22397..baad4cdc1 -- <verified_paths>` (the one hunk above), a search of this record for `cache_warm`, cache-warm, prompt-cache and idle-compaction claims (none), `scripts/agentbox-config-validate.sh agentbox.toml` (valid, 6 advisory warnings) and `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Re-verification — 2026-11-27 at `b8240a223a8d61a1aecd3df139f0636e3a9f42aa`

Governed delta since `0b8d2b188`: `agentbox.toml` only, one line. `b8240a223` sets `[features.jev_compaction].fallback` from `"rules"` to `"summary"` and extends that line's comment (`agentbox.toml:824`): a compaction that cannot get under the trigger now hands over to Claude Code's built-in summary instead of being installed. The same commit repins factrail to 0.1.3 in `lib/factrail.nix`, which is not a governed path of this record. The hunk is line-count neutral, so no `agentbox.toml:NNNN` citation moves.

This record decides: ontology-bridge is retired; the vault binary is baked by Nix. `fallback` under `[features.jev_compaction]` is read only by the factrail projection in `config/entrypoint-unified.sh`; nothing this record decides reads it, and this record makes no claim about the compaction fallback. Claim still true.

Checked with `git diff 0b8d2b188..b8240a223 -- <verified_paths>` (the one hunk above), a search of this record for claims about the compaction `fallback` (none), `scripts/agentbox-config-validate.sh agentbox.toml` (valid, 6 advisory warnings) and `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Scoped VNC-credential re-verification — 2026-12-03

The diff to `1e192d592` (ADR-2040 follow-on, including the finite-input mint fix) touches this record's governed paths as follows. `config/entrypoint-unified.sh` gains one block after the jupyter-lab token, gated on `ENABLE_DESKTOP`, that mints the VNC credential 0600 under `~/.local/share/vnc`; no other boot phase, order or variable changes. `flake.nix` changes only two supervisor command lines: `[program:xvnc]` swaps `-SecurityTypes None` for `-SecurityTypes VncAuth -PasswordFile /home/devuser/.local/share/vnc/passwd`, and `[program:x11vnc]` swaps `-nopw` for `-passwdfile /home/devuser/.local/share/vnc/password`. `tests/config/vnc-credential.test.sh` (12 checks), `tests/security/check-listeners.test.mjs` (15) and the role-isolation supervisor and secrets-delivery contracts pass. Only this change was re-verified; existing decision, implementation and activation claims are retained, not promoted.

## Scoped derived-writer resume verification — 2026-12-03

Reviewed the governed delta through `19d3a02451c316b3e96424c251f615ed752740f4`: `agentbox.toml`. `[memory_learning].aggregate_sweep` and `pattern_distillation` return from `false` to `true` now that the ADR-2228 vocabulary rewrite is applied, and the comment above them is replaced; no other key changes. Nothing this record governs (ontology-bridge is retired; the vault binary is baked by Nix) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped JunkieJarvis-investigation verification — 2026-12-04

Reviewed the governed delta through `7903ea59bcda09fa6bf8387434bc87baabd5913d`: `agentbox.toml` adds one flat key, `[sovereign_mesh].junkiejarvis_investigate = true`, with its comment, directly after `junkiejarvis_clarify_before_acting`; no other key changes; `schema/agentbox.toml.schema.json` adds the boolean property `sovereign_mesh.junkiejarvis_investigate`; no other property changes. The key gates the JunkieJarvis problem investigator (ADR-2088 amendment) and fails closed. Nothing this record governs (ontology-bridge is retired; the vault binary is baked by Nix) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped qwen4 model-id verification — 2026-12-04

Reviewed the governed delta through `9516b9cb30ead73da53f83f4848dd89c1e0d04e3`: `agentbox.toml` changes three model ids from Qwen3.8 names to `qwen4-35b-a3b` (`[skills.ontology.condense].model`, the Loom rung of the `diagram-polish` route, `[poker_coach].model`); no key is added or removed. The Loom now serves Qwen4-35B-A3B and its façade answers any model name, so these are naming changes behind the model-swap door. Nothing this record governs (ontology-bridge is retired; the vault binary is baked by Nix) changes meaning; the decision holds. Activation is not claimed by this source check.
