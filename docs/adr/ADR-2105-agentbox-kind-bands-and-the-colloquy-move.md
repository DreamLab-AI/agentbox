---
id: ADR-2105
title: The agentbox 38xxx bands below 38400 are all reserved, so colloquy and settlement move to 38400-38499
date: 2026-09-21
decision_status: accepted
implementation_status: complete
activation_status: staged
supersedes: []
superseded_by: []
verified_commit: 9516b9cb30ead73da53f83f4848dd89c1e0d04e3
verified_paths: [crates/colloquy/colloquy-nostr/src/kinds.rs, docs/PROTOCOL-registry.md, services/nostr-pod-bridge/src/colloquy_publish.rs, agentbox.toml]
owner: jjohare
review_trigger: the next agentbox Nostr kind allocation, or any change to the band table in docs/PROTOCOL-registry.md
repo: agentbox
evidence_class: source+test
acceptance_boundary: jest federation-kind-parity (61 passed) and cargo colloquy_publish (10 passed) and the full nostr-pod-bridge lib (105 passed) against schema/federation-kinds.json 1.1.0. The VisionClaw Rust twin was not executed (compatible by inspection only), the settlement kinds stay proposed, and nothing is published to a relay. Tests ran on adr-sprint/w8 at the change committed as a30a19bea, before the w78 integration; verified_commit 2f15c531b is a diff-only re-stamp
---

# ADR-2105 — The agentbox 38xxx bands below 38400 are all reserved, so colloquy and settlement move to 38400-38499

## Scoped manifest re-verification — 2026-12-03

Compared with `263a41bce`, the parsed manifest changes only
`memory_learning.aggregate_sweep` and `pattern_distillation` from true to false
for the owner-approved ADR-2228 maintenance pause. All other manifest values
are identical; this record's mechanism and existing acceptance/activation claims
are unchanged. Schema validation and the temporary maintenance/endpoint/backfill
guards pass. This is source-scope evidence, not a new runtime acceptance event.

## Scoped faucet-asset verification — 2026-12-01

Reviewed the governed delta through `1ec021d9a73993a51e12b4db891256e1487061a6`: `agentbox.toml`. `[sidechain.<name>]` gains `faucet_asset` and `faucet_units`, projected as `SIDESTR_FAUCET_ASSET` / `SIDESTR_FAUCET_UNITS` into that chain's faucet program, and `sidestr:dreamlab-txbt4` now grants BLAKES7 beside its sats. Nothing this record governs (The agentbox 38xxx bands below 38400 are all reserved, so colloquy and settlement move to 38400-38499) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped forum-v2 relay verification — 2026-12-01

Reviewed the governed delta through `9588fda5997abaf3224c73428852fa9c5860b363`: `agentbox.toml`. The change repoints every forum consumer from the retired v1 workers to the v2 workers (`forum_relay_url`, `forum_auth_api`, the governance and poker relay values, code defaults, identity-port relay allow-lists), adds the `check-no-v1-forum-endpoints` invariant and corrects the JunkieJarvis start-up log's brain label. Nothing this record governs (ADR-2105 — The agentbox 38xxx bands below 38400 are all reserved, so colloquy and settlement move to 38400-38499) changes meaning; the decision holds. Activation is not claimed by this source check.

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

Reviewed at `9ce9c2c2cd3be8e339139c7786657b5c3d158bc5`. Only agentbox.toml changed. Its memory, spatial, Gemini and session-comment hunks do not alter colloquy or settlement kinds. The protocol registry, kind constants and governed crates are unchanged. This source check neither republishes a crate nor migrates any historical event.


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

## Re-verification — 2026-10-30

Reviewed the protocol-registry appendix added by ADR-2162: it is explicitly
proposed, not implemented, and leaves the existing kind allocations unchanged.
This re-verification does not activate federation or change this record's status.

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

The TOML edits do not alter relay kinds. The upgraded WebSocket API changes payload conversions, not wire kind numbers or registry allocations; colloquy sandbox tests pass. Proposed settlement kinds are not activated by a dependency refresh.
Source anchor: `bce906199`. Existing status axes and deferred
work remain unchanged; this source/test receipt is not a new activation claim.

## Context

## Re-verification — 2026-09-30 (interim sidechain supervision)

The manifest adds only sidechain supervision; the embedded relay kind list, protocol registry and colloquy kind constants are unchanged. The existing proposed settlement allocations are neither reassigned nor activated by this deployment.
Source anchor: `d0fa1b80b`. Existing status axes and deferred work are unchanged;
this scoped source/test receipt does not assert a new running-image activation.

### Original context

Three records allocate Nostr kinds in the agentbox `38xxx` space and two of them
collide with the first.

- ADR-009 §4.2 and PRD-004 §4.2 reserve `38000`-`38099` for agent intent and
  `38100`-`38199` for agent response. This is not paper: `mcp/nostr-bridge/relay-consumer.js`
  reads the second reservation as a range (`AGENT_RESPONSE_MIN` = 38100,
  `AGENT_RESPONSE_MAX` = 38199) and routes on it.
- ADR-2085 minted colloquy knowledge units at `38100`-`38105`, inside that
  reservation, describing the space as free.
- The settlement pack (ADR-2098, ADR-2101, DDD-022) allocated `38110`
  account binding and `38111`-`38115` domain events from what it called "the
  free `38106`-`38201` range".

`38106`-`38201` was never free. `38100`-`38199` is the agent-response
reservation entire, and `38200`-`38299` is a payment *band* in the host registry
(`VisionFlow/docs/protocol/event-kind-registry.md` §2.3), of which `38200` and
`38201` are merely the two numbers spent so far; `38300`-`38399` is the ADR-021
marketplace band on the same terms. A consumer that reads a range, which the
shipped relay consumer does, cannot tell an agent response from a knowledge unit
or an account binding. The diagram refresh found it; the owner kept ADR-009's
reservation and moved the newcomers.

## Decision

**Every agentbox `38xxx` hundred below `38400` is reserved, so new kinds come
from `38400`-`38499`.** `38000`-`38099` agent intent, `38100`-`38199` agent
response, `38200`-`38299` agent job and payment, `38300`-`38399` LLM marketplace:
four bands, four records, nothing free. `38400`-`38499` is the first hundred no
record reserves; it is agentbox's and recorded as such in both registries. The
older description of agentbox's ownership as "the block `38000`-`38201`" was an
arbitrary cut through two of those bands and is retired.

**Colloquy moves to `38410`-`38415`**, in the minted order: `38410` KnowledgeUnit,
`38411` Confirmation, `38412` Flag, `38413` Supersession, `38414` Graduation,
`38415` ToolGapSignal. ADR-2085 is amended, not rewritten: its Decision names the
new numbers and its Verification keeps the observed `38100` event verbatim.

**The settlement allocations move to `38420`-`38425`**, immediately after
colloquy: `38420` `sidestr-account-binding` (ADR-2098 D2, ADR-2101 D4), then
`38421` PegOutDefaulted, `38422` ChildChainOpened, `38423` ChildChainClosing,
`38424` ChainTombstoned, `38425` SettlementRecorded (DDD-022). They remain
`decision_status: proposed`; only the numbers change.

**Every kind allocation cites the registry row it occupies.** The band table in
[`docs/PROTOCOL-registry.md`](../PROTOCOL-registry.md) is the single source of
truth for what is reserved, spent and free, and each row names the record that
spent it. A number is free only when that table says so. An allocation that
quotes a range instead of a row, which is how both of these collisions were
written, does not comply.

**A kind number is wire, so moving one is a breaking change.** `colloquy-nostr`
and `colloquy-store` go to `0.2.0` on crates.io, and events published under the
old kinds are not migrated: none existed outside the container except the single
`38100` smoke event recorded in ADR-2085, which stays where it is.

## Consequences

- Any consumer pinned to `colloquy-nostr` `0.1` keeps the old kinds and will not
  see `0.2` traffic. The forum client's pin moves to `0.2` in the same change and
  builds against a path patch until the crates are actually published.
- `[sovereign_mesh.relay].allowed_kinds` gains `38410`-`38415`. The old list
  admitted only `38100` of the six, so five colloquy kinds were never actually
  allowlisted; the move fixes that defect as a side effect.
- The `38106`-`38201` phrase is deleted from ADR-2098, DDD-022, INGRESS-identity
  and the registry. The research pack under
  `docs/proposals/sovereign-settlement-research/` keeps it as the record of the
  red-team finding that spotted the internal half of the collision.
- The new band has 10 free numbers below colloquy, 4 between the two allocations
  and 74 above. That is the runway, and the table states it rather than leaving
  the next author to infer it.
- The host registry's §2.3 band table gains the `38400`-`38499` row in the same
  change, so the two repos cannot disagree about what is free. §2.3 is why the
  obvious-looking gap at `38202`-`38299` is not one: agentbox has spent only two
  numbers there, but the host reserves the whole hundred for payment, and a band
  reservation counts even when most of it is unspent.
- Residual (named at acceptance, 2026-10-02): neither allocation is fixture-backed
  yet under the ADR-2061 symmetric kind-map contract; that lands with ADR-2061.

## Verification

- `crates/colloquy/colloquy-nostr/src/kinds.rs` defines `38410`-`38415`; its
  guard test now asserts membership in `38_400..=38_499` and non-membership in
  `38_000..=38_099`, `38_100..=38_199`, `38_200..=38_299`, `38_300..=38_399` and
  `31_400..=31_405`.
  The pre-move test asserted membership in `38_100..=38_201`, encoding the error.
- `cargo test --workspace` in `crates/colloquy`: 8 test binaries, all pass
  (colloquy-nostr 32, colloquy-core 59, colloquy-store 35, colloquy-view 16,
  colloquy-backends 21, colloquy-mcp 23, plus doc tests). `cargo clippy
  --workspace --all-targets -- -D warnings` and `cargo doc --no-deps` are clean.
  `cargo fmt --check` reports pre-existing repo-wide drift in 33 files, unrelated
  to this change and not corrected here.
- `cargo test --manifest-path services/nostr-pod-bridge/Cargo.toml`: all pass.
  `colloquy_publish::SIGNABLE_KINDS` is `38410`, `38411`, `38412`, `38413`,
  `38415`, with `38414` Graduation still refused.
- `grep -rn '3810[0-5]\|3811[0-5]'` over `crates/`, `services/`, `docs/adr/`,
  `docs/proposals/*.md`, `docs/PROTOCOL-registry.md`, `docs/INGRESS-identity.md`
  and `agentbox.toml` returns only the deliberate historical citations in
  ADR-2085's Verification, this record's Context, the crate READMEs' changelogs
  and the frozen research pack.

**Published since.** `colloquy-nostr` and `colloquy-store` were first held back
(`cargo publish` refused as a public-surface action) and are now on crates.io at
`0.2.1`; the forum's `colloquy-nostr = "0.2"` pin resolves from the registry
(`Cargo.lock`: `colloquy-nostr 0.2.1`, `source = registry+…crates.io-index`),
not a path patch (re-verified 2026-10-02). The ADR-2061 fixture rows remain a
named residual, which keeps `implementation_status: partial`.

## Re-verification — 2026-09-22 at d6b976271 (Sovereign Corpus landing)

**Governed changes:** `agentbox.toml`: `[vault]` gains the optional `repo` key (the vault repository root, exported as `VAULT_REPO`); `format` comments now state `obsidian` is the only value; one comment reworded ("logseq corpus" → "vault corpus"). **Decision unaffected** — none of these touches what this record decides. `verified_commit` moved to the landing commit. Gates at that commit: routing table current; forum e2e real mode 101/101 and stub 30/30 against this tree; management-api jest 88/88.

## Disposition — 2026-10-02

- **Suitability:** fits, needs revision
- **Priority:** P1 — this cycle (settle the proposed-ADR census, TODO "Proposed decision records")
- **Why:** The only blocker the record names, "colloquy-nostr 0.2.0 and colloquy-store 0.2.0 are not published", is resolved. Both are on crates.io at 0.2.1, and the forum client pins `colloquy-nostr = "0.2"` from the registry (`nostr-rust-forum/crates/nostr-bbs-forum-client/Cargo.toml:36`). Still open is fixture backing for both allocations under ADR-2061. The settlement half (38420–38425) only reserves numbers for records that are still proposed and parked.
- **Next:** Amend "Not done, and why" to record the 0.2.1 publication, then accept the band rule and the colloquy move. The ADR-2061 fixture rows remain a named residual. **Accepted — owner decision 2026-10-02, Q8** (re-verified at `a238a3764`: crates.io `max_version` 0.2.1 for both crates; the forum `Cargo.lock` resolves `colloquy-nostr 0.2.1` from the registry). Revisions made in place: Verification's "Not done, and why" now records the publication, and the Consequences residual names the ADR-2061 fixture as following ADR-2061 rather than gating this record. `implementation_status: partial` (fixture rows); `activation_status: staged`: the manifest relay admits `38410`-`38415` (`agentbox.toml:173`), but no colloquy store or event exists in this container yet, and the settlement half is only reserved.

## Re-verification — 2026-10-02 (`66425f9bd07206fe6e8f7215625ece1aa7e31eb8`)

Tripped by `docs/PROTOCOL-registry.md` (ADR-2098 amendment for sidestr 0.0.5). The band table
is unchanged and no agentbox kind is allocated, so the review trigger does not fire. Added rows
are external only: `3500` and `23503` (sidestr), `3700` and `30333` (solidpayorg teller), all
outside `38000`-`38499`. The colloquy table gains an Owner column (`agentbox (ADR-2085)`); its
kinds, shapes and authors are unchanged. The allocation rule is now executable:
`scripts/ci/protocol-registry-lint.mjs` (wired into `invariants.yml`) passes with 27 kind
numbers, each row owned, no collisions, and every band kind agentbox-owned in a band row that
is not free. Decision and status unchanged.

## Re-verification — 2026-10-02 (`a48ea407a24185f7a4f654a35e66805778acbec8`)

Tripped by ADR-2078 (pods signer signs as the sovereign identity). `agentbox.toml` changes only in `[integrations.solid_pod_rs]`: `sign_requests` false→true and the comment block above it (ADR-2078). It touches no section, key or phase this record governs, and the decision holds unchanged.
Re-verified by `git diff 66425f9bd..a48ea407a -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-10-02 (`f7465412de3d0d7a25fc1b6b2c8a72775490616d`)

Tripped by the `sidestr:dreamlab-txbt4` seal. `agentbox.toml` adds the `[sidechain.dreamlab-txbt4]` table, with `enabled = false`. No other key changed. No kind, band or colloquy setting changed. **Decision unaffected.** `verified_commit` moves to the seal commit. Gates at that commit:

- the manifest validator is valid;
- `check-manifest-catalogue` passes;
- `tests/config/sidechain-genesis.test.sh` passes 7/7 and `sidechain-producer-gates.test.sh` 7/7.

## Re-verification — 2026-10-02 (`6db0ffc8df1e708047c210353f730d1f0427553d`)

Tripped by ADR-2097 (the sidestr payment rail). `agentbox.toml` gains one new table, `[payments.sidestr]` (ADR-2097), placed after `[skills.payment_router]`; no existing key, value or line above it moves; `docs/PROTOCOL-registry.md` rewords the `38420` row to record what was built (an independent spend key; a pre-0.0.5 chain's `d` carries its genesis hash); the allocation and band are unchanged. Nothing this record governs is touched, and the decision holds unchanged.
Re-verified by `git diff f7465412d..6db0ffc8d -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-10-02 (`e434a7a596a3a0518c51b7da107d6e0831891910`)

Tripped by the sidechain health and witness change. `agentbox.toml` changed only in `[voice]`: `enabled` false → true, with a comment, so that the descriptive sidecar state matches the four running agentbox-voice containers (CY-A2, `scripts/ci/check-declared-vs-running.js`). No other key moved. No kind band or registry row moved. `node scripts/ci/protocol-registry-lint.mjs` passes (27 kind numbers, every row owned, no collisions). Decision and status unchanged.

## Re-verification — 2026-10-02 (`e020264b54c6872ca98995c1adda18b8451a39af`)

Tripped by ADR-2097 (the rail keyed by chain). `agentbox.toml` changes only inside `[payments.sidestr]` (ADR-2097): its comment block, `chain_id` now `sidestr:dreamlab-txbt4`, and `producer_url` dropped in favour of the chain's derived port. Nothing else this record governs is touched, and the decision holds unchanged.
Re-verified by `git diff e434a7a59..e020264b54c6872ca98995c1adda18b8451a39af -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-10-03 (`055c06ff69b2f53bf38a67d254c048bb03599fc8`)

Tripped by custody X-1 step 1 (W0 `custody/w0-bypasses` and W1 `custody/w1-role-accounts`). `agentbox.toml` gains only `[security].role_isolation = false` with its comment (ADR-2122); no other key moved. No kind band is touched, and the decision holds.
Re-verified by `git diff 0919dc39a..055c06ff6 -- <verified_paths>`. No re-implementation was needed. The image is unverified until the owner's rebuild.

## Re-verification — 2026-10-03 (`d3ff8e9a876e6b026b543f8824487e002e04cfa0`)

Tripped by the G-5 Q15 correction (`custody/w8-key-split`). `agentbox.toml` changed only in the trailing comments of two allowlist entries: `b41654017f…2f7a` is relabelled as the operator's NIP-07 31403 decision signer (it is `[sovereign_mesh.operator].pubkey_hex`), not visionclaw-server, and the `11ed6422…663c` entry in `[interaction_plane.proxy]` notes that its Podkey-vault copy is to be replaced by K_browser. No key, value, table or list member moved. `node scripts/agentbox-config-validate.js agentbox.toml` is valid with the same 5 advisory warnings as `origin/main` (`0919dc39a`). Decision and status unchanged.

## Re-verification — 2026-10-03 (`3b54129631067277f6363309b01cce485faa027a`, custody integration head)

Tripped by the custody integration (`custody/integration`: W0, W1, W5, W3, W7a, W8, W2, W9 and
the integration resolutions, ADR-2122). Since `d3ff8e9a8` the governed paths changed as follows. `agentbox.toml` gains `[security].role_isolation = false` with its comment (`49961f88c`, ADR-2122); no other key changes.
No kind band changes. The decision holds. Re-verified by `git log d3ff8e9a8..3b5412963 -- <verified_paths>`
and the integration gates. Nix was not evaluated in this container; the image is unverified
until the owner's rebuild.

## Re-verification — 2026-10-03 (`f93586b9e52fda0d0b367881e2d2ff3014509faf`, custody W2b/W4)

Tripped by `f93586b9e` (custody W2b and W4: the at-rest migrate/revert and the sidechain state move). `agentbox.toml` changes only in the comment above `[security].role_isolation = false`: it no longer says the identity port and the custody migration are absent, and names what is built (W3, W2b, W4) and what is owed (W3b). No key or value moves. No port band moves. The decision holds. Re-verified by `git log 3b5412963..f93586b9e -- <verified_paths>`.

### Re-verification — 2026-10-03 (poker house seat, PR #14)

`f93586b9e..b41d9486c`: `agentbox.toml` gains `[poker_citizen]` (`enabled = true`, key and state under `sidestr/agents`, the forum relay, `daily_cap = 20000`) (`55b9fe9f6`). Nothing this record governs (ADR-2105 — The agentbox 38xxx bands below 38400 are all reserved, so colloquy and settlement move to 38400-38499) reads the new table or program. The decision holds. Re-verified by `git log f93586b9e..b41d9486c -- <verified_paths>`.

### Re-verification — 2026-10-03 (ab-poker-citizen role)

`b41d9486c..4ea3181b5` changes one governed line: `agentbox.toml` `[poker_citizen].state` becomes a comment (the runner's default is the same path flag-off), for the poker seat's role (`4ea3181b5`). Nothing this record governs (ADR-2105 — The agentbox 38xxx bands below 38400 are all reserved, so colloquy and settlement move to 38400-38499) reads that key. The decision holds. Re-verified by `git log b41d9486c..4ea3181b5 -- <verified_paths>`.

### Re-verification — 2026-10-03 (ruflo-console gate, `451823ca8`)

`4ea3181b5..451823ca8`: `agentbox.toml` adds `[toolchains].ruflo_console = false`. Nothing this record governs (ADR-2105 — The agentbox 38xxx bands below 38400 are all reserved, so colloquy and settlement move to 38400-38499) changes meaning. The decision holds. Re-verified by `git log 4ea3181b5..451823ca8 -- <verified_paths>`.

### Re-verification — 2026-10-03 (ruflo memory governed, 1fc26c786)

`451823ca8..1fc26c786` (nothing in the governed paths moved before `09e6271e9`): `agentbox.toml`: `34f322740` adds `[sidechain].faucet_units = 1000`/`faucet_sats = 2000`; `29bff6d94`, `5241b28e7` and `aeca58df6` switch `[sidechain.dreamlab-txbt4]` on (`enabled = true`, `interval = 60`, `peg_script`); `bde96a334`/`f2dfc5bfa` add `[poker_citizen.dreamlab-txbt4]` (the BLAKES7 seat on `:3451`, `asset_id`); `18a85577c` adds `[poker_coach]`; `a2ffa05eb` moves `[toolchains].ruflo_console` beside `ruflo` and sets it `true`. `crates/colloquy/colloquy-nostr/src/kinds.rs`, `docs/PROTOCOL-registry.md` and `colloquy_publish.rs` did not move. Nothing this record decides (ADR-2105 — The agentbox 38xxx bands below 38400 are all reserved, so colloquy and settlement move to 38400-38499) changed: no kind number or band appears in the diff. The decision holds. Re-verified by `git diff 451823ca8..1fc26c786 -- <verified_paths>`.

## Re-verification — 2026-10-07 at cca7ea3b151be3ea44907581d40271c714b07dd0

Since `1fc26c786`, only `agentbox.toml` has changed among the governed paths. `crates/colloquy/colloquy-nostr/src/kinds.rs`, `docs/PROTOCOL-registry.md` and `services/nostr-pod-bridge/src/colloquy_publish.rs` have no diff.

What each `agentbox.toml` commit changes:
- `afc8a0ed6` adds `[sovereign_mesh.forum_governance]`. It subscribes to kind 31403, which sits in the already-allowlisted 31400-31405 range and is not a 38xxx allocation.
- `4f09c96b2` adds `reader_role` and `hba_scram` (ADR-2133).
- `cc5f5dcc0`, `2bc789d33` and `09a024b12` add `[diagram_review]`.
- `a449138f2` enables `[integrations.comfyui_external]`.
- `b1e42f148` sets `label_log = false`.
- `e4e4f5fb6` raises `zai_max_tokens` to 131072.

No kind number, band or `allowed_kinds` member moved. The Disposition section cites the relay allowlist at `agentbox.toml:174`. That line held `allowed_kinds` at `a238a3764`, but the list sat at `:173` by `1fc26c786` and is still at `:173` at `cca7ea3b1`, unchanged, admitting `38410`-`38415`. Corrected the citation. The decision holds.

## Re-verification — 2026-10-13 at `044f1d689`

The decision holds. Every claim below was checked against the code, and the tripped hunks are unrelated to it.

Claims checked:

- Colloquy kinds are 38410-38415 in kinds.rs
- settlement allocated 38420-38425 (proposed) in the registry
- relay allowed_kinds contains 38410-38415
- SIGNABLE_KINDS = 38410,38411,38412,38413,38415 (38414 refused)
- registry band table marks 38400-38499 as agentbox's, everything below reserved

Evidence:

- agentbox.toml@218dc12c3:173 allowed_kinds includes 38410..38415 (no diff hunk touches it; the only 38xxx matches are unchanged); no 3810x/3811x leftovers in toml
- crates/colloquy/colloquy-nostr/src/kinds.rs, docs/PROTOCOL-registry.md and services/nostr-pod-bridge/src/colloquy_publish.rs: git diff --stat empty/unchanged in range; kinds.rs:15-20,31-37; colloquy_publish.rs:62-68; PROTOCOL-registry.md:89-92,95-100

Commands run: `git diff --stat cca7ea3b1..218dc12c3 -- crates/colloquy docs/PROTOCOL-registry.md services/nostr-pod-bridge/src/colloquy_publish.rs; greps at 218dc12c3`

Not checked, and notes: The agentbox.toml diff has no hunk near [sovereign_mesh.relay]. Cargo tests not run (write target/).

Checked at `218dc12c3` by reading each claim against the code, not by the staleness diff alone. Stamped at `044f1d689`, which adds only the gate fixes in `config/custody/env-classes.json`, the `check-manifest-catalogue` baseline, `services/agentbox-vex`'s README and licence notice, a stale `agentbox.toml` comment, a stale `paths` example in the ontology-augment docs, and the grounding test's stub.

**Re-verified 2026-10-16 at `efa293b8799b`.** The only change to a governed path is the sidecar-first Blender work (ADR-2142): `agentbox.toml` gains `[skills.spatial_and_3d].blender_local = false`; `flake.nix` narrows one `lib.optionals` condition (`wrapGpuBin pkgs.blender` now needs `blender && blender_local`), adds one `ENABLE_BLENDER_LOCAL` env line and reworks a comment; `schema/agentbox.toml.schema.json` gains the `blender_local` boolean; `management-api/lib/system-manifest.js` gains a `blender-local` catalogue entry and a corrected `blender-mcp` summary. No kind band or colloquy relay setting is touched. The decision holds. Re-verified by `git diff <previous verified_commit>..efa293b8799b -- <verified_paths>`; no re-implementation was needed.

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

Re-verified 2026-10-31 at `b65c3d4ed`. Governed paths changed: `agentbox.toml`: comments only: corpus verbs named as `ontomark`, flat-layout wording (`f4beec643`, `7aa9365d4`). No section this record governs changed; the decision holds. Re-verified by `git diff 67ab0c541..b65c3d4ed -- <verified_paths>`; no re-implementation was needed. The image carries it at the next rebuild.

Re-verified 2026-10-31 at `97f298db5`: the only delta on this record's governed paths since the previous verification is the sprint-W7 additive work (ADR-2139 Decision 5 `state_budget_tokens`; ADR-2090 `bypass_projects`): new optional keys that default to today's behaviour, in agentbox.toml. None of it touches this record's decision. Re-verified by `git diff 753788564..97f298db5 -- <governed paths>`; status axes unchanged.

## Close-out 2026-10-31

**Residual verified at `2a36c42d8`:** `schema/federation-kinds.json` enumerated only the `urn:agentbox` kinds. Neither allocation (`38410`-`38415`, `38420`-`38425`) had a row, and `docs/PROTOCOL-registry.md` pointed at `tests/fixtures/federation-identity.v1.json`, which is frozen (2026-09-05) and is the wrong artefact.

**Change:** the artefact (1.0.0 -> 1.1.0, additive) gains an `event_kinds` section: the band `38400`-`38499`, the four reserved bands that tile `38000`-`38399`, and twelve rows (six `spent` colloquy kinds, six `allocated-proposed` settlement kinds), each `crosses: false` with a reason. The registry's two "not fixture-backed" paragraphs now say so. The frozen identity fixture is left alone.

**Tests:**

```
cd management-api && node_modules/.bin/jest tests/contract/federation-kind-parity
# JS half: rows inside the band and outside every reserved band; reserved bands tile 38000-38399; unique numbers, owner agentbox,
#   never cross; colloquy rows equal the colloquy-nostr KIND_* constants in order and name; every row appears in the registry;
#   the 38100-38115 numbers are absent from kinds.rs. 61 passed with the existing urn-kind cases.
cd services/nostr-pod-bridge && cargo test --lib colloquy_publish     # include_str! half: 10 passed (2 new)
cargo test --lib                                                      # 105 passed
```

**What the reviewer should know:** the VisionClaw Rust twin (`src/uri/mod.rs`, `include_str!("../../agentbox/schema/federation-kinds.json")`) was not run, because it reads the primary submodule rather than this worktree. Its `FederationKindArtefact` struct has no `deny_unknown_fields` and ignores the new section, so compatibility is by inspection, not by execution. The VisionFlow host's mirror of the registry table is a separate change in that repository. The settlement half stays `proposed`; fixture-backing the numbers publishes nothing. `activation_status` stays `staged`.

Re-verified 2026-10-31 at `2f15c531b02b8f8393d68d29ce3491712bdd862c` (W7 and W8 integration, `adr-sprint/w78`). Governed-path delta since `97f298db5`: `agentbox.toml`: the four `[model_routing.routes]` diagram routes with their comment block (ADR-2130), and a wording fix on the `bypass_projects` comment (brackets forbidden, scoped to skill routing; ADR-2090); `docs/PROTOCOL-registry.md`: the 38410-38415 and 38420-38425 allocations move from open acceptance to fixture-backed in `schema/federation-kinds.json` (ADR-2105); `services/nostr-pod-bridge/src/colloquy_publish.rs`: test-only `include_str!` parity tests against `schema/federation-kinds.json` (ADR-2105); no production code. Read from the diff and checked against the merged tree's gates (cargo, jest, validator); nothing it changes is a key, table or code path this record decides, so the decision and status axes are unchanged. Re-run: `git diff 97f298db5..2f15c531b -- agentbox.toml docs/PROTOCOL-registry.md services/nostr-pod-bridge/src/colloquy_publish.rs`.

## Re-verification — 2026-11-01 (`cc949bb79`)

Governed-path delta since `2f15c531b` is the RuVector Postgres credential custody change (ADR-2164 amendment 2), nothing else:

- `agentbox.toml`: the two `conninfo` URLs drop the `@@RUVECTOR_PG_PASSWORD@@` placeholder password, with their comments.

Nothing this record decides is changed; its status axes are unchanged. Re-run: `git diff 2f15c531b..cc949bb79 -- agentbox.toml`.

## Scoped source re-verification — 2026-11-03

Verified source commit `c1b0c700c42596d35a1faba3074b667c1928d8fb`.

Only agentbox.toml changed: AQE is enabled and Deepsec comments name VisionCraft. Nostr kind allocations, the relay allowlist, protocol registry, colloquy kinds and publisher are byte-identical to the previous verification. The manifest validator passes. No relay publication or new federation acceptance is asserted.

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

Governed delta since `469e55367`: `agentbox.toml`. The delta is the poker house seat's optional operator alert (`e59b51980`), plus the seat binary pin (`538c22397`, `lib/poker-citizen.nix`, not a path this record governs). `agentbox.toml` gains one commented-out `# alert_pubkey = ""` line under `[poker_citizen]` (`:2098`); no key or value changes, and lines after `:2095` sit one lower (`role_isolation = false` is now `:2616`, was `:2615`). Every hunk is additive: one optional key under `[poker_citizen]` and `[poker_citizen.<name>]` and one environment projection; the seat opens no listener and adds no program, port, mount, volume or manifest gate. Nothing this record decides (The agentbox 38xxx bands below 38400 are all reserved, so colloquy and settlement move to 38400-38499) reads `alert_pubkey` or `POKER_CITIZEN_ALERT_PUBKEY`. Review trigger: not fired.

Judged from `git diff 469e55367..538c22397 -- agentbox.toml`, the hunks read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Re-verification — 2026-11-25 at `baad4cdc100777f84f09edce22698fb9573858b9`

Governed delta since `538c22397`: `agentbox.toml`: one line, `d6b019afb` sets `[features.jev_compaction].cache_warm` from `"compact"` to `"off"` (`:809`), so an idle session is no longer compacted; threshold compaction and `enabled = true` are unchanged; line-count neutral. `docs/PROTOCOL-registry.md`: `914330958` rewrites the content-address paragraph (`:19-38`) for estate-temporal-v2: new assertion-version and closure golden ids, the retired `8c3913fd05a9`, and a status line saying v2 is not merged on VisionClaw `main`. It adds 11 lines.

This record moves colloquy and settlement into `38400`-`38499`, because every agentbox band below `38400` is reserved. The band table is unchanged row for row and now sits at `docs/PROTOCOL-registry.md:100-104` (cited `:89-92,95-100` as of `218dc12c3`). `kinds.rs` and `colloquy_publish.rs` have no diff. The registry hunk concerns URN hashing, not kind allocation, so the review trigger (a new kind or a change to the band table) has not fired. Claim still true.

Checked with `git diff 538c22397..baad4cdc1 -- docs/PROTOCOL-registry.md agentbox.toml` read in full, and by comparing the band table at `538c22397:docs/PROTOCOL-registry.md:89-93` with HEAD `:100-104` (identical). Citations in earlier sections are as of their own commit and are not renumbered. `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Re-verification — 2026-11-27 at `b8240a223a8d61a1aecd3df139f0636e3a9f42aa`

Governed delta since `baad4cdc1`: `agentbox.toml` only, one line. `b8240a223` sets `[features.jev_compaction].fallback` from `"rules"` to `"summary"` and extends that line's comment (`agentbox.toml:824`): a compaction that cannot get under the trigger now hands over to Claude Code's built-in summary instead of being installed. The same commit repins factrail to 0.1.3 in `lib/factrail.nix`, which is not a governed path of this record. The hunk is line-count neutral, so no `agentbox.toml:NNNN` citation moves.

This record decides: The agentbox 38xxx bands below 38400 are all reserved, so colloquy and settlement move to 38400-38499. `fallback` under `[features.jev_compaction]` is read only by the factrail projection in `config/entrypoint-unified.sh`; nothing this record decides reads it, and this record makes no claim about the compaction fallback. Claim still true.

Checked with `git diff baad4cdc1..b8240a223 -- <verified_paths>` (the one hunk above), a search of this record for claims about the compaction `fallback` (none), `scripts/agentbox-config-validate.sh agentbox.toml` (valid, 6 advisory warnings) and `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Scoped derived-writer resume verification — 2026-12-03

Reviewed the governed delta through `19d3a02451c316b3e96424c251f615ed752740f4`: `agentbox.toml`. `[memory_learning].aggregate_sweep` and `pattern_distillation` return from `false` to `true` now that the ADR-2228 vocabulary rewrite is applied, and the comment above them is replaced; no other key changes. Nothing this record governs (ADR-2105 — The agentbox 38xxx bands below 38400 are all reserved, so colloquy and settlement move to 38400-38499) reads the new table or program. The decision holds. Re-verified by `git log f93586b9e..b41d9486c -- <verified_paths>`.

### Re-verification — 2026-10-03 (ab-poker-citizen role)

`b41d9486c..4ea3181b5` changes one governed line: `agentbox.toml` `[poker_citizen].state` becomes a comment (the runner's default is the same path flag-off), for the poker seat's role (`4ea3181b5`). Nothing this record governs (ADR-2105 — The agentbox 38xxx bands below 38400 are all reserved, so colloquy and settlement move to 38400-38499) reads that key. The decision holds. Re-verified by `git log b41d9486c..4ea3181b5 -- <verified_paths>`.

### Re-verification — 2026-10-03 (ruflo-console gate, `451823ca8`)

`4ea3181b5..451823ca8`: `agentbox.toml` adds `[toolchains].ruflo_console = false`. Nothing this record governs (ADR-2105 — The agentbox 38xxx bands below 38400 are all reserved, so colloquy and settlement move to 38400-38499) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped JunkieJarvis-investigation verification — 2026-12-04

Reviewed the governed delta through `7903ea59bcda09fa6bf8387434bc87baabd5913d`: `agentbox.toml` adds one flat key, `[sovereign_mesh].junkiejarvis_investigate = true`, with its comment, directly after `junkiejarvis_clarify_before_acting`; no other key changes. The key gates the JunkieJarvis problem investigator (ADR-2088 amendment) and fails closed. Nothing this record governs (The agentbox 38xxx bands below 38400 are all reserved, so colloquy and settlement move to 38400-38499) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped qwen4 model-id verification — 2026-12-04

Reviewed the governed delta through `9516b9cb30ead73da53f83f4848dd89c1e0d04e3`: `agentbox.toml` changes three model ids from Qwen3.8 names to `qwen4-35b-a3b` (`[skills.ontology.condense].model`, the Loom rung of the `diagram-polish` route, `[poker_coach].model`); no key is added or removed. The Loom now serves Qwen4-35B-A3B and its façade answers any model name, so these are naming changes behind the model-swap door. Nothing this record governs (The agentbox 38xxx bands below 38400 are all reserved, so colloquy and settlement move to 38400-38499) changes meaning; the decision holds. Activation is not claimed by this source check.
