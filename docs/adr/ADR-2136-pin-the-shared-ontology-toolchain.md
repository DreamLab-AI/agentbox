---
id: ADR-2136
title: Pin the shared ontology toolchain independently of the host application
date: 2026-10-11
decision_status: proposed
implementation_status: partial
activation_status: inactive
supersedes: []
superseded_by: []
verified_commit: 7b610b630f256ae673c3d950d04690781fdcdd2a
verified_paths: [lib/ontomark.nix]
owner: jjohare
review_trigger: Before shared workspace extraction or any consumer dependency or generation migration
repo: agentbox
---

# ADR-2136 — Pin the shared ontology toolchain independently of the host application

## Scoped source and deployment checks — 2026-11-29

Reviewed the governed-path delta through `7b610b630f256ae673c3d950d04690781fdcdd2a`: `lib/ontomark.nix`.
Shared composition changes are limited to gated glTF tooling, Home Assistant
manifest/schema/catalogue and custody registration, and four npm CLI pin/lock/hash
tuples. The Home Assistant lifecycle is separate from Agentbox; its rebuild now
keeps the live service and cached layers until a successful build. Existing
Agentbox supervisor, role, adapter, mount, ingress and retrieval policies are
unchanged. Setup/schema, custody, 45 agent-registry checks, 25 supervisor
contracts, OAuth/persistence/ingress tests and Ruflo no-mods/memory guards pass.
Ontomark moves from 0.10.0 to 0.12.0 with the release checksum, Jev-enabled source revision/hash and exact corresponding lockfile. This adds dependency-cycle conflict reporting. Nix build and post-activation identity remain rollout checks, not established by this source review.
Existing decision/status axes and unrelated acceptance limits are retained;
this scoped review does not claim a fresh whole-system rehearsal or a completed
real-codebase video/music acceptance run.

## Scoped source re-verification — 2026-11-03

Consumed Ontomark is 0.7.3 at 6c3f693b with matching fixed hashes and lock. The
hermetic build passed. This does not complete the proposed cross-estate ontology
migration.

Evidence: [rebuild verification receipt](../estate-closeout/adr-reverification-2026-11-03.md).
This verifies the scoped source amendment, not new whole-record runtime
acceptance. Decision, implementation and activation statuses are unchanged.

## Released producer adoption — 2026-11-03

`lib/ontomark.nix` now pins v0.8.0 (2026-11-04, ontomark ADR-OM-012). The
binary's SHA-256 is
`a1dfb1e913d5fe38b7b694dac82c8e2b44b00699382999a08cf56933c6c10d64`;
the release workflow passed, the downloaded bytes pass that checksum, and the
binary reports `ontomark 0.8.0`. The Jev variant uses the same release's source
`1176316b055b4eea5e7aa0b1ffb8e73a00415f73` with its checked-in Cargo.lock and a
Nix unpack hash computed by a NAR serialiser that reproduces the previous v0.7.3
hash exactly. Nix was not available to parse the file in the container. These are package
inputs prepared for a rebuild, not evidence that the running image has changed.

## Context

The immutable `vault` binary currently builds from an entire pinned host workspace through `vaultSrc`. Its source pin differs from the corpus publisher's pin. Extraction should give agents the same ontology semantics and release identity without making a database or a desktop plugin the corpus authority.

Estate ownership decision: [VisionFlow ADR-2014](../../../../VisionFlow/docs/adr/ADR-2014-shared-ontology-workspace.md). Evidence: [workspace investigation](../../../../visionGraph/planning/ontology-workspace/README.md). Proposed extension to [GOVERNANCE-capabilities](../GOVERNANCE-capabilities.md) and [BASELINE-container](../BASELINE-container.md).

## Decision

This is a proposed extension. Existing accepted invariants remain in force until a separately reviewed implementation and migration establish the new baseline.

1. Repoint the Nix source input and immutable CLI package to [DreamLab-AI/ontomark](https://github.com/DreamLab-AI/ontomark), the selected independent producer, once the Agentbox-specific compatibility gates pass against its released native CLI. Preserve the `vault` command contract or ship an explicitly versioned transition; no mutable user-installed executable replaces the baked tool.
2. Keep authored Markdown and machine-readable headers authoritative. Agentbox memory, Loom, graph stores and caches remain separate derived or operational systems, never a second ontology write authority. Existing manifest corpus-path authority and governed proposal/edit guards remain intact.
3. Consume shared crate capabilities where appropriate, with rich native features available independently of Obsidian. Route optional existing-vault automation through the same typed proposals, validation and approval boundaries. Do not add OCR or document ingestion work.
4. Record the producer version, source revision, lockfile, schema/artefact capabilities and selected corpus policy in build evidence. Update Nix hashes, source pin and compatibility tests together. Validate generation agreement with the publisher and Loom; build, staged package and activated runtime are separately evidenced states.
5. Preserve licence boundaries and feature gates. A permissive package must not silently acquire an AGPL dependency. Optional serving/query adapters are independently gated; the core corpus operations remain usable offline without database services.

## Consequences

The image no longer needs the host application's full source to build the corpus tool. Coordinated release testing and retained rollback packages cost maintenance, but remove an existing source of pin drift. Activation remains an operator-controlled deployment step after package verification; writing this proposal changes no manifest or running service.

## Verification

No Agentbox Nix repin or runtime activation is claimed by this record. The independent producer now has released implementations, described below. Source inspected at `b9991c372f4172a3e7b24a5bca35bc22aab000da`: `flake.nix:42` pins `3213e314f82491f338660c79b77332da6610ed9c`; `lib/vault.nix:75` (cited as `:74` at inspection; the line moved) reads the producer lockfile and `:80` selects the crate. Required evidence: Nix package build with checks enabled, CLI JSON/exit-code compatibility, guarded edits and proposal rejection fixtures, declared feature-on/off tests, fixture generation compatibility and post-activation executable/generation identity. Reinspect live configuration before implementation; this document is not a runtime audit.

## Producer ownership continuation — 2026-10-11

[Ontomark source and release evidence](https://github.com/DreamLab-AI/ontomark/blob/4abbce9/README.md)
records parser/model/NGG1 0.1.0, corrected Whelk/reasoner 0.1.1 and compiler 0.1.2,
plus the native CLI and portable engine rc1 assets. The compiler owns the C3
marker and shared scaffold/prose wire types; reader-only consumers disable default
features. Its optional typed projection receives an explicit model/profile and
authoring/public scope, rather than importing a host application's runtime.
Missing/duplicate identities and unsupported reasoning retain explicit refusals;
there are no implicit phantom identities or fabricated compatibility defaults.

[Graph ownership](https://github.com/DreamLab-AI/ontomark/blob/7f5b2bb/docs/adr/ADR-OM-002-shared-graph-and-obsidian-boundary.md)
is distinct from the corpus producer. Ontomark `packages/graph` owns the offline
Canvas renderer, hierarchy adapter and focus traversal; `ontomark-ngg1` owns the
binary codec. VOWL consumes that codec through its compatibility API and retains
physics. The publisher owns tiers, routes and simulation; the separate
[Obsidian plugin](https://github.com/DreamLab-AI/ontomark-obsidian) owns vault events,
commands, settings and edit UI. Agentbox consumes released capabilities; it does
not become a graph host or duplicate the compiler by baking the CLI.

The permissive core's rights-holder grant and excluded governance/signing code
are recorded in [NOTICE](https://github.com/DreamLab-AI/ontomark/blob/340b8a0/NOTICE).
Whelk preserves the Rust MIT and Scala BSD notices. These published packages do not
prove the currently activated Agentbox executable has moved: Nix source/hash
updates, local command compatibility, governed-write tests and post-activation
identity remain this proposal's gates. The core's nightly nomination is separate
from an Agentbox image repin and does not change those obligations.

## Estate alignment and the ADR-2108 mapping — 2026-10-12

Owner decisions, with evidence in [Ontomark ADR-OM-005](https://github.com/DreamLab-AI/ontomark/blob/ffe06e4/docs/adr/ADR-OM-005-estate-alignment-one-producer-explicit-projections.md). This record stays **proposed**.

**Mapping to ADR-2108** (accepted, "the vault binary is baked by Nix"). This record overturns 2108's packaging decision and keeps its retirement decision; on acceptance it supersedes 2108, not before.

| ADR-2108 section | ADR-2136 disposition |
|---|---|
| ontology-bridge retired; no MCP server fronts the corpus | **kept unchanged** |
| `vault` built by Nix from the `vaultSrc` flake input (`flake.nix:40-43` pins a VisionClaw commit; `lib/vault.nix` builds `crates/vault`) | **replaced** by Decision 1: the released `ontomark` CLI by tag and sha256 (`ontomarkSrc` or a fetched release asset), plus a thin AGPL governance adapter for `propose`/`apply`/`panel publish` during the window (DEPRECATION AB-P1..P5, D4) |
| `vault --version` boot gate | **kept**, gating the new binary and the adapter |
| review trigger "crates/vault pushed to a remote" | **fired** by the shared workspace existing; this record is the response |

**New responsibility: AB-P6.** Agentbox produces the VisionClaw pod-resource pack from the released CLI (`ontomark build --scope machine`, Ontomark ADR-OM-005 decision 4: the private machine bundle that keeps `working/` for the GPU view; it is a scope flag on `build`, not a separate verb, and never writes `publish/`) and serves it to VisionClaw, which reaches Agentbox directly. VisionClaw's own publish build job (DEPRECATION VC-60) is retired only when the pack is byte-equal for a dated window and VisionClaw ADR-2106 has been re-verified or amended.

**Licence (Decision 5 restated with facts).** `horned-owl` is LGPL-3.0 and an opt-in `whelk-el` feature, off by default and absent from the CLI tree; the package here must not enable it. `nostr-bbs-core` is AGPL-3.0-only (owner-held) and stays in the adapter, never in the permissive package. Dependencies flow permissive → AGPL, never the reverse.

**Identity.** `visionGraph@<sha>` is the generation identity (Loom ADR-141); the bundle this image serves is a distribution of it, sha256-pinned. Re-minting identities is permitted at this stage with the migration artefacts ADR-2137 §4 requires.

## The shipped `vault` could not read the migrated corpus — 2026-10-18

- **Observed.** The `vault` CLI baked into the running image (`/nix/store/…-vault-0.1.0`) refuses the current visionGraph corpus: `vault --repo . validate` exits 1 with `./knowledge is not a vault: no pages/ directory`. The corpus moved to flat Obsidian vaults, and `vaultSrc` pinned VisionClaw `3213e314f`, which predates VisionClaw `4fe620296` ("Read the flat Obsidian vaults: pages at the vault root").
- **Change.** `vaultSrc` moves to VisionClaw `4fe620296a8266e47f96b106aadd15a513082b97` (on `main` upstream) in `flake.nix` and `flake.lock`. The lock's `narHash` was computed outside Nix by serialising the GitHub source tree in NAR format; the same procedure reproduces the previous lock entry's hash exactly. The `whelk` git dependency is unchanged, so `lib/vault.nix`'s `outputHashes` stand.
- **Evidence at the new pin.** `cargo test -p vault` passes: 384 tests, 0 failures, across 11 test targets. The binary built from it validates the corpus and agrees with ontomark 0.4.0 on every summary figure: 9546 pages, 9546 with ontology, 9244 public, 0 errors, 28875 warnings, and the two sorted issue lists are identical entry for entry (31253 issues by path, code, line and message). That also answers estate register ER-12: the two frontmatter parsers do not disagree on the real corpus.
- **Not yet true.** The image has not been rebuilt. The owner rebuilds from the host shell; until then the running `vault` remains the broken one.

## Close-out 2026-10-30

`implementation_status: none → partial`, verified at `e786197ccb9f56c638d4b0181e77f33ab38b7db9`. `decision_status` stays `proposed`, as this record says, and `activation_status` stays `inactive` because the repin itself has not happened.

- `flake.nix:948-959` bakes `ontomarkPkg = import ./lib/ontomark.nix` beside `vaultPkg` under the same gate, and the comment there calls it "agentbox ADR-2136 first step". `lib/ontomark.nix` exists on main.
- In the running image, built from `e786197cc` (receipt `.agentbox-build/active.json`, `sourceDirty: false`), `command -v ontomark` → `/nix/store/h0x241pq9mqv9mhb0p2v869nn564b9vf-ontomark-0.6.0/bin/ontomark`.
- Not done: Decision 1's repin of the `vault` source and the preservation of the `vault` command contract. The current `vaultSrc` already drops `find`/`retrieve`/`tree`/`edit`/`create`/`apply` (see ADR-2109's close-out), which breaks that contract for the management-api governance path.

## Re-verification — 2026-10-31 at `b65c3d4ed` (ontomark 0.6.1 pin)

Today's commits: `2d49681bf` (management API), `b7a1d0955` (ontology-augment), `f4beec643` (skills and docs), `7aa9365d4` (path tiers), `6aaf3bb46` (podcast submitter), `eff6c29c1`, `4a07fbfb3` (ontomark v0.6.1 pin). Owner decision 2026-10-31 (Ontomark DEPRECATION §14): `ontomark` is the one corpus CLI; `vault` keeps only the governance transport, `propose` and `panel publish`, per Ontomark ADR-OM-005 decisions 5-6.

`lib/ontomark.nix` moves from 0.6.0 to 0.6.1 for both the release asset and the `jev` source build (`4a07fbfb3`). 0.6.1 applies one CommonMark fence rule across the Ontomark workspace, so the baked CLI agrees with visionGraph's publish pipeline (also pinned to v0.6.1) about which pages carry outline residue (0.6.0 read a line such as ```` ```prose``` ```` as an opening fence and hid what followed). 0.6.1 is also on crates.io (`ontomark`, `ontomark-compile`, `ontomark-jev`, `ontomark-profile-estate`; `ontomark-parse` 0.1.3, `ontomark-ingest` 0.1.1), and its release assets are now built by Ontomark's `release.yml` from the tag. Statuses are unchanged: this record's decision is still `proposed`, and the running image carries 0.6.0 until the owner's rebuild.

Re-verified at `484ee3497` (31 October 2026): the toolchain pin moves to Ontomark **v0.7.0** (release asset `2b814b04…`, source rev `0caae5d4`, lockfile `ontomark-0caae5d4.Cargo.lock`). The pinning method this record sets is unchanged.

## Scoped provenance adoption — 2026-11-15

Ontomark 0.9.0 is pinned for both the release binary and optional Jev source build. The release binary SHA-256 and version were executed successfully. Source NAR hashing used nix-nar-cli 0.6.0 and reproduced the prior pin exactly as a control; the new source hash and vendored Cargo.lock match release f9ba200b. The three Jev creation controls passed. Nix evaluation and image activation are not claimed: this container has no Nix CLI or host build pane. This does not complete the broader proposed migration.

## Scoped host activation evidence — 2026-11-15

The subsequent host build from `c254a24bfbfd3c7703193aaaa2e4cf0f8212d9fe`
completed the enabled Ontomark 0.9.0 Nix derivation and its upstream tests. The
replacement Agentbox image
`sha256:beb8f9792a5d4f20b873a62c5a23514530e01d74fa4cbbbbef2a2c3da301b925`
passes `ontomark --version` both in the offline candidate and after activation.
Persistent mounts are unchanged and readiness settles without degradation.
This verifies adoption of the pinned CLI, not a corpus migration, provenance
write or the broader proposed cross-estate extraction. The record's proposed,
partial and inactive status axes therefore remain unchanged.

## Pin moved to Ontomark 0.10.0 — 2026-11-25 (source checked in part; `verified_commit` left at `b1640d820`)

`baad4cdc1` moves `lib/ontomark.nix` from 0.9.0 to **0.10.0**. 0.10.0 reads vocabulary 3 and is the binary the podcast writers call (ADR-2222). Where the 2026-11-15 sections say "Ontomark 0.9.0 is pinned", the pin is now 0.10.0. The release binary SRI is `sha256-lmXBpeWMXrok4H5m/uf28CUPDOAPGJUlleQPcJvRPKU=`. The Jev source build uses `fetchFromGitHub` rev `fa173a183e65a29944becb6eb4d55b52b9ba6b06`, hash `sha256-pGo/N4RcMc7uy2J8npidgMOxJ3204bPVRWEEfnU4FLA=`, and lock file `lib/lockfiles/ontomark-fa173a18.Cargo.lock`, which replaces `ontomark-f9ba200b.Cargo.lock`.

Checked from the repository and the release on 2026-11-25:
- The release's `ontomark-x86_64-unknown-linux-gnu.sha256` asset is `9665c1a5e58c5eba24e07e66fee7f6f0250f0ce00f18952595e40f709bd13ca5`. In SRI form that is exactly the pinned `hash`.
- Tag `v0.10.0` of DreamLab-AI/ontomark resolves to commit `fa173a18…`, the pinned `rev`.
- The lock file's `ontomark` package is at version 0.10.0.

Not checked, so the record is **not** re-pinned:
- The Jev source `hash`. The repin commit says it was computed outside Nix, and that the image build is its first run.
- Nix evaluation of the file.
- Whether the binary runs.
- Image activation. The 2026-11-15 host activation evidence covers 0.9.0, not 0.10.0.

These depend on a host image build that this pass cannot run. Re-pin after a host build of the source including `baad4cdc1` builds the Ontomark derivation and `ontomark --version` reports 0.10.0. The shipped manifest makes that derivation the Jev source build, not the release fetch: `[system_one].enabled = true` and `[system_one.consumers].ontomark_suggestions = true` (`agentbox.toml:912`, `:975`) set `jev = true` at `flake.nix:1082`. So a passing host build does exercise the unverified source hash. No NAR serialiser is available in this container to check it beforehand. Status axes unchanged: proposed, partial, inactive.

## Re-verified — 2026-11-26 at `c556773556095e0b7a6e5736f28f1c95acf39ce9`

A host image build has now exercised the pin. On 2026-11-25 `./agentbox.sh prepare` on the host, from a checkout at `aea14766c` (which contains the `baad4cdc1` pin), built the image and imported it as a candidate without restarting the running container. The shipped manifest selects the Jev source build of Ontomark, so that build fetched the source at `fa173a183e65a29944becb6eb4d55b52b9ba6b06` under the pinned fixed-output hash and ran the CLI's tests in its check phase. A wrong source hash or lock file fails such a build; it passed. The first attempt the same evening failed for an unrelated reason, a podcast-ingest test that shelled out to `ontomark` inside the sandbox (fixed in `aea14766c`).

Not observed, stated plainly: `ontomark --version` was not run inside the built image, and the candidate has not been activated, so no running container carries 0.10.0 yet. The release binary run on its own reports `ontomark 0.10.0`, and the source at that revision declares 0.10.0. The 2026-11-15 activation evidence still covers 0.9.0 only. The pin values this record governs are verified; activation is the operator's step and is not claimed here.

Checked with `git diff b1640d820..c55677355 -- lib/ontomark.nix lib/lockfiles`, the release's `.sha256` asset against the pinned binary hash, and the host build described above. Decision and status axes unchanged.

## Pin moved to Ontomark 0.12.0 — 2026-11-29 (`verified_commit` left unchanged)

`lib/ontomark.nix` moves from 0.10.0 to **0.12.0**. 0.12.0 adds the `DEPENDENCY_CYCLE` conflict (a `requires` / `depends-on` cycle of any length is blocking), and visionGraph's `publish.yml` pins the same release. The release binary SRI is `sha256-PpDM11CBOZq6nl/ua81/exjSfbqP3pYDU9pBWxKwBl8=`, the SRI form of the release's `.sha256` asset `3e90ccd75081399aba9e5fee6bcd7f7b18d27dba8fde960353da415b12b0065f`. The Jev source build uses `fetchFromGitHub` rev `b903e060ecbb08e61d1e1d53b421d4c5dd9a614a` (tag `v0.12.0`), hash `sha256-66YTRsoh00pnaTDu5jl/ABC+9l9/X0cethBj6aKpjxU=`, and lock file `lib/lockfiles/ontomark-b903e060.Cargo.lock`, which replaces `ontomark-fa173a18.Cargo.lock`.

Checked: the source hash was computed with a NAR serialiser over `git archive` of that revision, and the same serialiser reproduces the 0.10.0 hash above exactly. Not checked: no Nix is available where this was written, so neither fixed-output hash has been exercised by a build, and `ontomark --version` has not been run in an image. The next `./agentbox.sh prepare` on the host is the test; a wrong hash fails that build loudly, and the "got:" value it prints is the correction.

## Pin moved to Ontomark 0.14.0 — 2026-12-01 (`verified_commit` left unchanged)

`lib/ontomark.nix` moves from 0.12.0 to **0.14.0**. 0.14.0 reads the optional `working_private_store` vocabulary key: with `git` declared, working pages accept `visibility: private` and new pages default to it (visionGraph ADR-VG-012 §5 amendment, ontomark ADR-OM-014). Without the key, behaviour is unchanged. visionGraph's `publish.yml` pins the same release. The release binary SRI is `sha256-Fzov0G2piYfkevJ1PG0pVo5WtLIzFsdG/Cy/2G1cCkY=`, the SRI form of the release's `.sha256` asset `173a2fd06da98987e47af2753c6d29568e56b4b23316c746fc2cbfd86d5c0a46`. The Jev source build uses `fetchFromGitHub` rev `0767cb39172a129e3cce801ed7286cfca6f5ee43` (tag `v0.14.0`), hash `sha256-A2fSzxqbiAKtJ4Pvn7Z3V3idsorcoaEkrERwhdc08f0=`, and lock file `lib/lockfiles/ontomark-0767cb39.Cargo.lock`, which replaces `ontomark-b903e060.Cargo.lock`.

Checked: the downloaded release binary matches its `.sha256` asset and reports `ontomark 0.14.0`; tag `v0.14.0` resolves to the pinned `rev`; the lock file's `ontomark` package is at 0.14.0; the source hash was computed with the NAR serialiser that reproduces the 0.12.0 source hash above exactly. Not checked: no Nix is available where this was written, so neither fixed-output hash has been exercised by a build, and `ontomark --version` has not been run in an image. The next `./agentbox.sh prepare` on the host is the test; a wrong hash fails that build loudly, and the "got:" value it prints is the correction.
