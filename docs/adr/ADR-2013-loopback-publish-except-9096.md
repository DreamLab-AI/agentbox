---
id: ADR-2013
title: Every compose publish binds 127.0.0.1 unless on the sanctioned-exposure list, CI-enforced across all overlays
date: 2026-08-31
decision_status: accepted
implementation_status: partial
activation_status: live
supersedes: []
superseded_by: []
verified_commit: fcace45554a866dba1a038d8a15b1a2fb9a72b3b
verified_paths: [scripts/ci/check-ports-loopback.sh, scripts/ci/check-ports-loopback.mjs, tests/security/ports-gate.test.mjs, .github/workflows/invariants.yml, flake.nix, docker-compose*.yml]
owner: jjohare
review_trigger: Any new entry on the SANCTIONED list, or a new compose overlay file
repo: agentbox
domain: INGRESS-identity
lineage: legacy ADR-045 (sovereign ingress front door), R-003 (loopback publish rule); scope extended to all overlays 2026-08-31 (external review closure 3)
---

# ADR-2013 — Loopback-only compose publishes except the sanctioned-exposure list

## Scoped supervisor re-verification — 2026-12-03

The `flake.nix` diff from `ec4d3face` changes only the aggregate-sweep and
pattern-distill programs from `autorestart=true` to `autorestart=unexpected`,
so their ADR-2228 gate-off exit 0 stays exited. Commands, users, secrets,
listeners and package gates are unchanged. The supervisor-isolation contract
passes 25 checks and the focused maintenance/endpoint/backfill tests pass 32.
Only these two clean-exit policies were re-verified here; existing decision,
implementation and activation claims are retained, not promoted.

## Scoped rebuild verification — 2026-12-03

Reviewed through `f571a7d63eb30e35f6e06b75ead542e6bc98caab`: `.github/workflows/invariants.yml`.
The delta limits the endpoint gate to tracked/non-ignored source (historical
build checkouts and backup data stay untouched), fails closed on Git errors,
redacts malformed provider endpoints, and corrects a faucet-runner comment.
Five gate regressions, 87 mocked forum-agent tests, the manifest crate suite,
45 agent and 25 supervisor checks, custody and skill lint pass. Effective
Compose relay values are v2; a WebSocket handshake succeeds without sending
an event. The faucet CLI supports asset/units flags; no test grant is issued.
No port, role, memory geometry, key, grant policy or activation invariant is
changed by these fixes. Existing status axes and acceptance limits remain;
this source check does not claim live activation or an end-to-end payout.

## Scoped faucet-asset verification — 2026-12-01

Reviewed the governed delta through `1ec021d9a73993a51e12b4db891256e1487061a6`: `flake.nix`. `[sidechain.<name>]` gains `faucet_asset` and `faucet_units`, projected as `SIDESTR_FAUCET_ASSET` / `SIDESTR_FAUCET_UNITS` into that chain's faucet program, and `sidestr:dreamlab-txbt4` now grants BLAKES7 beside its sats. Nothing this record governs (Loopback-only compose publishes except the sanctioned-exposure list) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped forum-v2 relay verification — 2026-12-01

Reviewed the governed delta through `9588fda5997abaf3224c73428852fa9c5860b363`: `.github/workflows/invariants.yml`. The change repoints every forum consumer from the retired v1 workers to the v2 workers (`forum_relay_url`, `forum_auth_api`, the governance and poker relay values, code defaults, identity-port relay allow-lists), adds the `check-no-v1-forum-endpoints` invariant and corrects the JunkieJarvis start-up log's brain label. Nothing this record governs (ADR-2013 — Loopback-only compose publishes except the sanctioned-exposure list) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped transcript-repair verification — 2026-11-30

Reviewed the governed delta through `50984e97c676dfefc42b1314ca558192f173facd`: `.github/workflows/invariants.yml`.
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

## Scoped CI verification — 2026-11-29

Reviewed through `33daf858a91f3809db66b18ef918091861ba321c`. The workflow delta only adds
Ruflo helper-copy/no-mods regression tests and their path triggers. Existing
port, source-match, mount and non-disruptive activation gates are unchanged.
Nine permission tests pass; patched init and forced re-init succeed as uid 1000
in an isolated image with no network, credentials or production volumes.
No whole-system acceptance or change of status is claimed.

## Scoped source and deployment checks — 2026-11-29

Reviewed the governed-path delta through `7b610b630f256ae673c3d950d04690781fdcdd2a`: `docker-compose.homeassistant.yml`, `flake.nix`, `scripts/ci/check-ports-loopback.mjs`, `tests/security/ports-gate.test.mjs`.
Shared composition changes are limited to gated glTF tooling, Home Assistant
manifest/schema/catalogue and custody registration, and four npm CLI pin/lock/hash
tuples. The Home Assistant lifecycle is separate from Agentbox; its rebuild now
keeps the live service and cached layers until a successful build. Existing
Agentbox supervisor, role, adapter, mount, ingress and retrieval policies are
unchanged. Setup/schema, custody, 45 agent-registry checks, 25 supervisor
contracts, OAuth/persistence/ingress tests and Ruflo no-mods/memory guards pass.
The new Home Assistant publish is loopback by default; the only interpolation exception is restricted to its own compose file. Positive and negative fixtures reject reuse elsewhere or a non-loopback default; the all-overlay port gate passes.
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

Compared the governed delta since `c556773556095e0b7a6e5736f28f1c95acf39ce9`: `flake.nix`.
The flake changes only seven npm CLI version/lock/hash tuples; native agent
CLIs use official per-platform checksums. SystemScape pins the tested upstream
`7e5e842` source; its vendored Cargo.lock is unchanged byte-for-byte. The baseline
change only corrects and expands the pending SystemScape changelog entry.
No supervisor block, published port, mount, adapter, credential, feature gate
or memory-learning policy changes in this delta. Existing decision and status
axes are retained. CLI hash derivations, 301 Jest tests, 45 agent reconciliation
checks, no-mods/memory governance and the loopback gate pass; SystemScape has
189 passing tests and a passing terminal smoke. Image activation is not claimed.

## Scoped source verification — 2026-11-20

Reviewed the governed-path delta through `2ebc3859c77fce7996eb584d78a2b89c286d72c2` against the
[core-tool and browser source review](../estate-closeout/2026-11-20/core-tools-and-browser-source-review.md).
The change is limited to pinned tool packaging, the existing MetaHarness gate's
offline CLI, descriptive schema/catalogue text, bounded System-pane startup,
and honest classification of existing credentials. It changes no adapter,
listener, role authority, model policy or retrieval geometry. Existing decision,
implementation and activation axes and unrelated acceptance limits remain;
this is not a new whole-record runtime or role-isolation rehearsal.


## Scoped source check — 2026-11-14

Reviewed at `18315de55b9be6f8fdaed6e9f33b6ad26da1cf4f`. The ComfyUI overlay now declares 127.0.0.1:8188:8188 explicitly; the gate rejects its former interpolated bind. Base Compose only retires the AoE volume; workflow changes rename the operator-tmux guard. The Decision now matches the strict parser already documented in the acceptance progress, and verified_paths includes that implementation, its fixtures and all root overlays. All 39 parser fixtures pass. The source gate passes 15 Compose files/14 port blocks and the declared-listener audit. Effective deployment and active-listener acceptance remain outstanding; partial/live status is retained.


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

## Re-verification — 2026-10-03 at a10f336fc (prompt egress register, N-7)

`a10f336fc` touched the governed `.github/workflows/invariants.yml` without touching this decision: it adds `docs/SECURITY-profiles.md`, `config/egress-policy.json` and `docs/LAN-door-threat-model.md` to the push paths and one step, `check-egress-register`, after `check-adr-index`. The `check-ports-loopback` step this record relies on is unchanged (`.github/workflows/invariants.yml:63-64`). No publish, SANCTIONED entry or overlay changed. Status axes unchanged.

## Re-verification — 2026-10-02 at caab741c6 (factrail landing, ADR-2121)

The factrail landing (ADR-2121, `b7fc2b0e5` + `caab741c6`) touched governed paths without touching this decision: `.github/workflows/invariants.yml` adds the ADR-ratchet self-test step and renames the ratchet step; `flake.nix` gains only the factrail package, its `/opt/agentbox/bin/factrail` link and the shim copy, each under `lib.optionalString jevCompactionOn`. No hunk falls in code this record governs, so its claims and status axes stand unchanged.

## Re-verification — 2026-10-01 (runtime packaging changes)

Generated Compose adds only the named Codex package volume and no published
port. The full inventory passes across 14 Compose files and 11 port blocks;
the declared-listener audit also passes with no new exposure. Source anchor:
`47e187934`.

## Re-verification — 2026-10-01 (dependency refresh)

Regenerated Compose is byte-identical to the deployed source. Loom defaults changed, not host publishing; the upstream ComfyUI fix joins the shared network without adding a published port. All 14 Compose files/11 port blocks pass the sanctioned-exposure check.
Source anchor: `bce906199`. Existing status axes and deferred
work remain unchanged; this source/test receipt is not a new activation claim.

## Re-verification — 2026-09-29 (instruction-home migration)

Volume-identity correction at `efdb79475`: already-prefixed names are retained by the generator. The new resolved-Compose test passes for 15 persistent volume identities, the external Claude home, read-only instructions and PID parity. This changes no service authorization or published ports.

Packaging follow-up at `fc8ba7a7b`: the config copy now filters out mount-only instruction layers. Rechecked the changed Nix expression; it does not alter this record's runtime gates, auth commands or port inventory. The local test evidence below remains applicable.

Regenerated Compose now validates with Docker, preserving existing persistent stores and environment fallbacks; resource PID settings agree. scripts/ci/check-ports-loopback.sh passes across 14 Compose files and 11 port blocks, and its listener check reports only existing sanctioned non-loopback listeners. The 9096 exception and unpublished 9095 remain unchanged. Verification anchor: `526b97dc6`. Status axes are unchanged by this source check.

## Context

## Re-verification — 2026-09-30 (interim sidechain supervision)

Generated Compose is byte-identical; no sidechain port is published. The port gate passes across 14 Compose files and 11 ports blocks. Listener source/runtime checks remain distinct from host publishing.
Source anchor: `d0fa1b80b`. Existing status axes and deferred work are unchanged;
this scoped source/test receipt does not assert a new running-image activation.

### Original context
The identity boundary (ADR-2009) is only as strong as the exposure surface
around it. If any container service publishes on a routable interface, it
becomes a second door around the nip98-proxy. The gate originally parsed only
`docker-compose.yml`, which left the voice cockpit (`:8443`/`:8444`) and three
sidecar overlays (browsercontainer, gui-tools, xr-runtime) publishing `0.0.0.0`
uninspected — an admitted invariant breach while the record claimed
complete/live. The invariant must cover every compose file, with every
intentional exposure modelled rather than hidden. Governing doc:
`docs/INGRESS-identity.md`.

## Decision
The CI gate (`scripts/ci/check-ports-loopback.sh`) sweeps **every**
`docker-compose*.yml`. A publish must bind `127.0.0.1:` or appear on the
in-script `SANCTIONED` list — an explicit `(file, mapping)` inventory of the
LAN doors, each citing its governing rationale: `9096` (ADR-045 sovereign
ingress), voice `8443`/`8444` (cockpit TLS door — the former "second LAN
ingress" is now modelled, not silent), browsercontainer `5903`/`8931`/`9222`
(sidecar VNC / MCP SSE / raw CDP), gui-tools `5905`/`9876`/`9877`, xr-runtime
`5904`. Anything else fails CI. The strict YAML reader normalises short and
long syntax to the same host, published port, target and protocol tuple, including
resolved aliases and merges. Unsupported syntax, interpolation, port ranges,
bare container ports and unknown long-syntax keys fail closed. Adding a
SANCTIONED line is a security decision requiring a citation. This forecloses
silent new LAN doors in any overlay, present or future.

## Consequences
- The list records sanctioned mappings in the scanned root compose files;
  effective deployment inputs and active listeners need separate inventory.
- The voice cockpit and sidecar exposures are now *decided* exposures; closing
  or narrowing any of them is a one-line delete that CI then enforces.
- Cost: the sanctioned list must be maintained alongside overlay changes; a
  legitimate new exposure fails CI until explicitly sanctioned (that friction
  is the point).

## Verification
Re-checked 2026-08-31 (gate-extension commit): `scripts/ci/check-ports-loopback.sh`
iterates `"$ROOT"/docker-compose*.yml`; run locally passes with the ten
sanctioned mappings and fails on any unsanctioned `0.0.0.0` publish (negative
test: three deliberately-wrong container ports were rejected before the list
was corrected). Wired in `.github/workflows/invariants.yml`. The `9096:9096`
LAN publish remains declared at `flake.nix:1997` (D2 exposure policy).

**2026-09-05 re-verified at 08e817f39.** Governed paths changed by `11804ba4b` (the parser rewrite this record's acceptance section describes) and by `7e7b2d586` (`.github/workflows/invariants.yml` gained the deepsec, ADR-index and crate-licensing jobs alongside this one). The decision still holds. Re-checked at HEAD: `scripts/ci/check-ports-loopback.sh` is now a thin wrapper that hard-fails (exit 3) when the `.mjs` gate or `node` is absent — a missing interpreter is a failure, never a skip — and `exec`s `scripts/ci/check-ports-loopback.mjs`, which carries the ten-entry `SANCTIONED` inventory at `:76-87` with a per-entry citation block at `:57-75` and matches on the normalised `(host_ip, published, target, protocol)` tuple at `:611`. Wired at `.github/workflows/invariants.yml:52-53`. The `9096` LAN publish is declared at `flake.nix:2645-2651` (`agentboxPorts`; the previously cited `flake.nix:1997` has drifted), with every other entry `127.0.0.1:`-bound. Live run: `sh scripts/ci/check-ports-loopback.sh` → exit 0, `PASS … 10 compose file(s), 7 ports block(s) — all publishes loopback-only or explicitly sanctioned`. `implementation_status` stays `partial`: the sanctioned list still records mappings in the scanned compose files, not deployed listeners, and the CP-08 deployment receipts remain outstanding. Commands: `git diff --name-only 89301ec7..HEAD -- scripts/ci/check-ports-loopback.sh .github/workflows/invariants.yml flake.nix docker-compose.yml`, `sh scripts/ci/check-ports-loopback.sh`.

**2026-09-05 — the checker gained a listener rule (ADR-2062).** `scripts/ci/check-ports-loopback.sh` now applies two rules in one run: this record's publish rule over `docker-compose*.yml` `ports:`, unchanged in behaviour and byte-identical in output, and a new listener rule that reads the generated supervisord `command=` / `environment=` lines in `flake.nix` for `--bind` / `--bind-addr` / `--host` / `--listen` / `--ip` / `--address` / host-carrying `--port` arguments and `*_BIND` / `*_HOST` env assignments, resolving Nix `${…}` interpolation to a literal or reporting it UNRESOLVED. This closes the coverage gap ADR-2062 names: a loopback publish constrains host→container only, so a container-internal `0.0.0.0` bind on the shared `visionclaw_network` was invisible to a ports-based gate in every syntax. This record's own invariant, sanctioned list and exit codes for the publish plane are unchanged; `verified_commit` is not bumped here. Fixtures: `tests/security/check-listeners.test.mjs` (15 cases), wired in `.github/workflows/invariants.yml` next to the gate step.

## Closeout extension — 2026-09-04

CP-01/04/08. Owner remains jjohare with ingress/release maintainers. Current compose files pass the actual gate. Four isolated fixtures show that a block public port is rejected while equivalent nested service-flow and JSON-flow short mappings pass. The line walker misses `ports` keys that do not begin a line. Implementation is partial against the structural-bypass guarantee; sanctioned exposure decisions and historical live status are preserved without current deployment certification.

**Acceptance condition:** Parse or reliably reject all supported configuration forms, then audit the resolved deployment input set, including overlay order, interpolation and external files. Cover block/flow, aliases/merges, long syntax and filename scope with negative controls. Bind each exposure exception to service identity, authentication, intended audience and active listener evidence. The root filename glob and a ten-entry mapping list do not establish every network door. Reopen on parser, workflow, deployment invocation or sanctioned mapping changes; dependencies are CP-01 release identity and CP-08 deployment receipts.

See the [ingress review](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/runtime-ingress.md#port-gate-syntax-and-exposure-coverage), [actual-gate reproducer](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/evidence/ports-gate-probe.py) and [receipt](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/evidence/ports-gate-probe.json). No compose deployment or port binding ran; fixtures do not assert a current exposed service.

## Acceptance progress — 2026-09-05

**Implemented.** The gate no longer pattern-matches lines; it parses the
document.

- `scripts/ci/check-ports-loopback.mjs` (new) carries a strict, dependency-free
  YAML reader for the subset compose files use: block mappings and sequences,
  flow mappings and sequences — so JSON parses for free, including a multi-line
  whole-document JSON file — single/double-quoted scalars, block scalars,
  multiple documents, anchors, aliases and merge keys. Anything outside that
  subset (YAML tags, tabs in indentation, unterminated flow collections,
  undefined aliases) is **rejected with a file and line**, never skipped. "Parse,
  or reliably reject" is the guarantee; there is no third outcome in which a
  construct is silently ignored, which is what the previous walker did.
- Because the document is parsed, long syntax is no longer banned by spelling:
  `{target, published, host_ip, protocol}` is normalised to the same tuple as
  `"0.0.0.0:8080:80"` and judged identically. Anchors and merge keys are
  resolved, so `ports: *public_ports` is audited on what it resolves to.
- The sanctioned list is now explicit tuples matched **semantically**. A sanction
  therefore cannot be smuggled in by re-spelling, does not transfer between
  compose files, and a sanctioned published port with a different target is a
  different door.
- Still rejected as unauditable in every syntax: environment interpolation, port
  ranges, bare container-only ports, IPv6 binds (including `[::1]`), a `ports`
  value that is not a sequence, and unknown long-syntax keys.
- `scripts/ci/check-ports-loopback.sh` remains the CI entry point and execs the
  gate; a copy of the wrapper without its implementation exits 3 with an explicit
  message rather than looking like a pass. `.github/workflows/invariants.yml` is
  unchanged.

**Tests and results.** `node tests/security/ports-gate.test.mjs` — **39 passed,
0 failed**. The reproduced bypass is covered in all six spellings of the same
door (block, nested service-flow, JSON-flow, flow-on-key, long syntax block and
inline, and long syntax with no `host_ip`), plus alias and merge-key sources,
filename scope (`.yaml`, a non-root-named overlay, a second YAML document, a
top-level `x-` extension), the unauditable shapes, the accepted loopback shapes,
semantic sanction matching, an empty root, and the lone-wrapper failure mode.
`sh scripts/ci/check-ports-loopback.sh` on the current tree — exit 0, 10 compose
files, 7 ports blocks.

**Receipts.** `docs/estate-closeout/2026-09-05/adr-2013-ports-gate.json`.

**Remaining.** The gate audits the compose **source** files matched by the root
glob. It does not resolve overlay order, `--env-file` interpolation, `extends`,
`include:` or files outside the repository root, and it certifies nothing about a
running deployment: a pass means the checked-in files declare no unsanctioned
door, not that no unsanctioned door is open. Binding each exposure exception to
service identity, authentication, intended audience and active-listener evidence
is not done, and no compose deployment or port binding ran.

**Governed paths changed.** `scripts/ci/check-ports-loopback.sh`,
`scripts/ci/check-ports-loopback.mjs` (new), `tests/security/ports-gate.test.mjs`
(new).

### Re-verification 2026-09-05

Re-verified at `verified_commit` 89301ec7c911eab270c00a0cf81596d0d4f15535, on the
uncommitted working tree above that SHA; re-run at the landing commit.
`verified_paths` is emptied because the previous list named
`scripts/ci/check-ports-loopback.sh` as the gate, and the gate has since moved to
the sibling `.mjs`; the landing commit sets the correct list.

Each claim re-checked against current lines:

- **Entry point.** `scripts/ci/check-ports-loopback.sh:2-18` is now a wrapper that
  resolves and execs `check-ports-loopback.mjs` relative to itself, and exits 3
  with an explicit message if the gate is missing — a stray copy of the wrapper
  cannot look like a pass. The `sh scripts/ci/check-ports-loopback.sh` invocation
  in `.github/workflows/invariants.yml` is unchanged, so the workflow needed no edit.
- **Parser.** `check-ports-loopback.mjs:2-47` states the subset and the
  "parse, or reliably reject" guarantee; `:162-202` is the flow-collection reader
  that makes JSON parse for free and raises `ParseError` with a line for
  unterminated flow collections and comments inside them.
- **Sanctioned list — ten entries, not two.** `check-ports-loopback.mjs:75-86`
  is matched on the normalised `(host_ip, published, target, protocol)` tuple, not
  on source spelling: `docker-compose.yml` 9096 (ADR-045 sovereign ingress);
  `docker-compose.voice.yml` 8443 and 8444 (voice cockpit TLS door, "second LAN
  ingress, modelled not hidden"); `docker-compose.browsercontainer.yml` 5903, 8931
  and 9222→9223; `docker-compose.gui-tools.yml` 5905, 9876 and 9877;
  `docker-compose.xr-runtime.yml` 5904. The comment block at `:55-73` carries the
  governing citation for each.
- **`host_ip: null`.** `:71-73` records that a mapping stating no host address is
  read by Docker as every interface, that 9096 is written that way today, and that
  it is sanctioned in that exact form.
- **Current result.** `sh scripts/ci/check-ports-loopback.sh` →
  `PASS (check-ports-loopback): 10 compose file(s), 7 ports block(s) — all
  publishes loopback-only or explicitly sanctioned`, per the receipt at
  `docs/estate-closeout/2026-09-05/adr-2013-ports-gate.json`.

`implementation_status` stays `partial`, but the partial half has moved. The
structural-bypass half of the 2026-09-04 acceptance condition is **closed** — all
supported configuration forms now parse or are rejected with a location. What
remains open is the deployment half: overlay order, interpolation, external files,
and binding each exposure exception to service identity, authentication, intended
audience and active-listener evidence. No compose deployment or port binding ran.

**Correction to a downstream reading.** `docs/INGRESS-identity.md` "Compose
exposure qualification — 2026-09-04" still describes the line-oriented walker as
the current gate; that text is stale and is corrected under ADR-2047. Diagram
AB-10.1 carries the same correction.

## Landing re-verification — 2026-09-05 (ddd1f1ec8)

Governed paths changed in the landing commit: .github/workflows/invariants.yml: the check-listeners unit-test step added beside the check-ports-loopback step; docker-compose.yml: tmpfs sizes synced to [resources.tmpfs] and the aoe-profiles volume, no `ports:` change; scripts/ci/check-ports-loopback.{mjs,sh}: the ADR-2062 listener rule, publish output byte-identical; flake.nix: the aoe-profiles volume entry and baseline volume name (ADR-2063) and the `lib.optionalString podcastIngestEnabled` wrapper around [program:podcast-cron] (ADR-2057); the aoe-serve, nip98-proxy, relay and proxy blocks are byte-identical. `bash scripts/ci/check-ports-loopback.sh` exits 0 at this commit (10 compose files, 7 ports blocks, three sanctioned VNC binds). Decision unaffected; `verified_commit` moved to the landing commit.

## Landing re-verification — 2026-09-06 (796d85fcf)

Governed paths changed in the Wave 3 landing commit: flake.nix. The changes are the ones recorded by the Wave 3 records landed in that commit (ADR-2061, 2064, 2065, 2066, 2068, 2069, 2070, 2072, the proposed 2071/2073–2078) and the ADR-2018 recall diagnosis; none alters this record's decision. Gates at the landing commit: management-api 81 suites / 1290 tests, exposure gate PASS, catalogue 60 paths, config validation clean. `verified_commit` moved to the landing commit.


## Bounded source re-verification — 2026-09-07

The flake delta adds only secretBackupPkg; compose publications and SANCTIONED matching are unchanged. Package inclusion is not a new listener. The complete intervening change to the governed source was reviewed at `a0ee1fe5740baa38e14c4ff3fe512dd557bcbb6e`; prior runtime/approval limitations remain.

### 2026-09-07 npm closure re-verification

The intervening governed `flake.nix` change adds exact package-lock inputs for
the nine existing npm CLIs and updates five dependency-output hashes after a
manifest-by-manifest comparison. No existing package version changed; additions
are optional musl packages already present in the original locks. All nine
fixed-output derivations passed an explicit the connected node `nix build --rebuild` replay.
This changes reproducible package installation, not the ADR's admission, custody
or publication rule. Source verification is renewed at this commit; existing
activation evidence and limits remain unchanged. The active local container was
not replaced, and no key was rotated.

### 2026-09-07 documentation and workflow pin re-verification

The governed manifest diff at `7bf2382c031d696b0b2f5eb466f7e6615c88cc2c`
adds only two comments distinguishing the consultant wire alias from the documented
weight variant. The invariants workflow replaces action version tags with exact
commit pins and retains the same checks. Neither diff changes this decision’s
runtime behaviour; existing implementation and activation qualifications remain.

### 2026-09-07 development-shell re-verification

The only intervening governed flake change selects the upstream executable
`nix2container.packages.${system}.nix2container-bin` for devShell buildInputs;
the former `n2c.nix2container` attribute does not exist. The selected executable
derivation evaluates on the pinned the connected node input. Container package selection,
admission and custody behaviour are unchanged by this development-shell repair.
Existing runtime activation limits remain. Verification is renewed at
`8fcc7b79b7c93c0744ca68b7a09fa14fdae8f5e3`; the project flake.lock has not been updated.

## Re-verification — 2026-09-21 (`b680a7aeef604276af73e00e1eb5156f379530ae`)

Tripped by `.github/workflows/invariants.yml` (new unrelated steps), `docker-compose.yml` (Loom/annexe env, an `opencode-store` volume) and `flake.nix`. Re-established by running the gate itself over a clean worktree at `HEAD` (`git worktree add --detach … HEAD; bash scripts/ci/check-ports-loopback.sh`) → exit 0, with the 8 declared supervisor binds reported and every non-loopback one sanctioned. The CI wiring is still present at `.github/workflows/invariants.yml:52-53`. Claim STILL TRUE. **Caveat for the record, not a defect in it:** the same check fails in the *working tree* on the untracked `docker-compose.system-one.yml:85` (`0.0.0.0:8097:8097`), which will break this invariant the moment that work is committed unsanctioned.

### Re-verified 2026-09-21 at 5763f1014682c4a69175cd2e30528c6a46f80850

Two governed paths moved, neither touching the exposure surface. `.github/workflows/invariants.yml` gained ONE trigger path, `tests/security/**`, so that editing a gate's own unit test re-runs the job that asserts the rule: the check-ports-loopback and check-listeners steps themselves are unchanged and still run on every push and pull request. `flake.nix` changed only the supervisor restart policy of `[program:agentbox-mcp-hub]` (ADR-2104: `--wait-config-secs 120`, `autorestart=unexpected`, `startsecs=130`, `startretries=2`); its bind is still `--bind ${mcpHubBind}`, loopback, and no publish or listener was added or moved. Re-established at HEAD: `sh scripts/ci/check-ports-loopback.sh` PASSes over every compose overlay, and `node --test tests/security/check-listeners.test.mjs` is 15/15 including the restored non-loopback fixtures. Claim STILL TRUE.

## Re-verification — 2026-09-22 at d6b976271 (Sovereign Corpus landing)

**Governed changes:** `flake.nix`: statix lint only — assignment→`inherit` (with `or` defaults preserved as `inherit ({ defaults } // cfg)`), redundant parentheses dropped, `(x or false) == true` rewritten as `let v = x or false; in builtins.isBool v && v` (same result for every input), and one comment reworded ("logseq corpus" → "vault corpus"). No derivation, port, service, gate or package changed. **Decision unaffected** — none of these touches what this record decides. `verified_commit` moved to the landing commit. Gates at that commit: routing table current; forum e2e real mode 101/101 and stub 30/30 against this tree; management-api jest 88/88.

## Re-verification — 2026-10-02 (`66425f9bd07206fe6e8f7215625ece1aa7e31eb8`)

Tripped by `.github/workflows/invariants.yml`, which gains two steps unrelated to exposure
(`protocol-registry-lint` and its unit tests, ADR-2098 amendment) and two trigger paths
(`docs/PROTOCOL-registry.md`, `tests/config/protocol-registry-lint.test.mjs`). The
check-ports-loopback and check-listeners steps are unchanged, and no other governed path moved.
Re-established by running the gate at this commit: `bash scripts/ci/check-ports-loopback.sh`
exits 0. Decision and status unchanged.

## Re-verification — 2026-10-02 (`f7465412de3d0d7a25fc1b6b2c8a72775490616d`)

Tripped by the `sidestr:dreamlab-txbt4` seal. `flake.nix` adds `sidechainChains`, one entry per `[sidechain.<name>]` table. For each table enabled under an enabled `[sidechain]` it bakes three supervisor programs, `sidestr-{producer,mirror,faucet}-<name>`: user devuser, the existing `config/sidechain` runners, and a producer the engine binds to 127.0.0.1:3451. `sidestr-agent` is baked when any faucet is on. The one table shipped is `enabled = false`, so the rendered supervisor text is unchanged. No port, Compose service, volume, user, MCP registration or other program moved. The new producer binds 127.0.0.1 (siding `produce`, `.listen(port, '127.0.0.1')`) and is published nowhere. `scripts/ci/check-ports-loopback.sh` passes. **Decision unaffected.** `verified_commit` moves to the seal commit. Gates at that commit:

- the manifest validator is valid;
- `check-manifest-catalogue` passes;
- `tests/config/sidechain-genesis.test.sh` passes 7/7 and `sidechain-producer-gates.test.sh` 7/7.

## Re-verification — 2026-10-02 (`e434a7a596a3a0518c51b7da107d6e0831891910`)

Tripped by the sidechain health and witness change. `.github/workflows/invariants.yml` gains the CY-A2 `check-declared-vs-running` step, its unit tests and two trigger paths, none of them about exposure. The check-ports-loopback and check-listeners steps are unchanged. `sh scripts/ci/check-ports-loopback.sh` exits 0. Decision and status unchanged.

## Re-verification — 2026-10-03 (`055c06ff69b2f53bf38a67d254c048bb03599fc8`)

Tripped by custody X-1 step 1 (W0 `custody/w0-bypasses` and W1 `custody/w1-role-accounts`). `flake.nix` changed only as follows. W0 (`8070c1010`, `6a433e6b3`): `root` loses its `devuser` member, and `[program:docker-read-proxy]` is added (root start, drops to 65534). W1 (`b8c66625a`, `055c06ff6`): role passwd and group lines are appended from `config/role-accounts.json`, `supervisord.roles.conf`, `role-secrets.tsv` and `role-accounts.json` are derived beside the unchanged `supervisord.conf`, and a root-owned `/run/secrets` tmpfs is added (ADR-2122). `docker-compose.yml` gains one tmpfs line (`/run/secrets`) and no `ports:` entry. The read proxy is a unix socket. No publish changes, so the decision holds.
Re-verified by `git diff 0919dc39a..055c06ff6 -- <verified_paths>`. No re-implementation was needed. The image is unverified until the owner's rebuild.

## Re-verification — 2026-10-03 (`275e12356319a9630846656580d497d53de3d38c`)

Tripped by custody X-1 step 1, W2 (`custody/w2-env-scrub`: `0965a9c8c`, `042115499`, `275e12356`; bypass 3, ROLE secrets out of PID 1's environment). `.github/workflows/invariants.yml` gains the env-secret-inventory check, its unit tests and RC-X1-06; no existing step changes. `flake.nix` changes only `[program:tailscale-up]` (a `TAILSCALE_AUTHKEY_FILE` branch that passes `--authkey=file:<path>`; the original branch is unchanged and is the one taken with the flag off) and the `[program:nostr-gateway]` comment. The decision holds.
Re-verified by `git diff 055c06ff6..275e12356 -- <verified_paths>`. No re-implementation was needed. The image is unverified until the owner's rebuild.

## Re-verification — 2026-10-03 (`3b54129631067277f6363309b01cce485faa027a`, custody integration head)

Tripped by the custody integration (`custody/integration`: W0, W1, W5, W3, W7a, W8, W2, W9 and
the integration resolutions, ADR-2122). Since `275e12356` the governed paths changed as follows. `.github/workflows/invariants.yml` gains the `check-egress-register` step (`a10f336fc`, N-7). `flake.nix` gains three things: W5's read-only bake of the sidestr upstream (`lib/sidestr-upstream.nix`, linked at `/opt/agentbox/sidestr/upstream` under `[sidechain].enabled`; `e103f81a7`); the isolated supervisor config renamed `/etc/supervisord.roles.conf` (`760ed01e4`); and a `[program:serve-identity]` block that prints one line and exits 0 while `[security].role_isolation` is off (`b49c62249`).
No compose publish is added or widened; `check-ports-loopback.sh` passes. The decision holds. Re-verified by `git log 275e12356..3b5412963 -- <verified_paths>`
and the integration gates. Nix was not evaluated in this container; the image is unverified
until the owner's rebuild.

## Re-verification — 2026-10-03 (`32cedf9925ff6de8112fb45e41de048106d0d710`, custody integration CI fix)

Tripped by `32cedf992`, the fix for the PR's clippy and statix failures. `flake.nix` changes by one line in the `[sidechain.*]` normaliser: `parent = c.parent;` becomes `inherit (c) parent;` (statix W04), which evaluates to the same attribute set. Nothing this record governs changes meaning. The decision holds. Re-verified by `git log 3b5412963..32cedf992 -- <verified_paths>`.

## Re-verification — 2026-10-03 (`dc91e092ab646b4a825805b8229602ac8b15bad3`, custody W10)

Tripped by the W10 gap fixes on `custody/integration`. `.github/workflows/invariants.yml` (`e9f5cd6da`, `dc91e092a`) adds the RC-X1-01..05 and -07 steps and the compose-role-env step, widens its path filter, and corrects one step label; no existing step changes; `flake.nix` (`dc91e092a`) gains one let-binding, `roleIsolationBaked = securityCfg.role_isolation or false`, and its inline `/etc/sudoers` lines become a call to `config/bake-devuser-privilege.sh` with that flag; with the flag off (the shipped value) the baked `/etc/group`, `/etc/sudoers` and `/etc/sudoers.d/devuser` are byte-identical (RC-X1-07). Nothing this record governs changes meaning. The decision holds. Re-verified by `git log 32cedf992..dc91e092a -- <verified_paths>`. Nix was not evaluated in this container.

### Re-verification — 2026-10-03 (vaultSrc repin)

`dc91e092a..33cbb29e8` changes one governed line: `flake.nix` `vaultSrc` moves from VisionClaw `64512141b` to main `94dc0ff60` (`33cbb29e8`, PR #13; ADR-2108 records why). Its one consumer is `lib/vault.nix` (the vault CLI package, `flake.nix:781`); nothing this record governs (ADR-2013 — Loopback-only compose publishes except the sanctioned-exposure list) reads it. The decision holds. Re-verified by `git log dc91e092a..33cbb29e8 -- <verified_paths>`.

### Re-verification — 2026-10-03 (poker house seat, PR #14)

`33cbb29e8..b41d9486c`: `flake.nix` bakes `nostr-bbs-poker-citizen` (`lib/poker-citizen.nix`) and a `[program:poker-citizen]` (`user=devuser`) only when `[sidechain].enabled` and `[poker_citizen].enabled`; it opens no listener: it dials the forum relay over `wss` and the local producer at `127.0.0.1:3450` (`55b9fe9f6`). No port is published or bound; the loopback-publish rule is untouched. The decision holds. Re-verified by `git log 33cbb29e8..b41d9486c -- <verified_paths>`.

### Re-verification — 2026-10-03 (key-variable rule)

`b41d9486c..e3b06d688` changes one governed line: `flake.nix` passes `--env-classes ${./config/custody/env-classes.json}` to the build-time `role-accounts isolate`, which now refuses a devuser program holding a key variable without a role (ADR-2122). Nothing this record governs (ADR-2013 — Loopback-only compose publishes except the sanctioned-exposure list) changes. The decision holds. Re-verified by `git log b41d9486c..e3b06d688 -- <verified_paths>`.

### Re-verification — 2026-10-03 (ruflo 3.51.1, Claude Code 2.1.288)

`e3b06d688..daba195e5`: `flake.nix` changes only the `rufloPkg` pin: version 3.51.1, its lock (`config/npm-locks/ruflo-3.51.1.package-lock.json`) and both hashes (`daba195e5`), with the rationale comment. The ruflo closure's bins and extraBins aliases, every gate and every other derivation are unchanged. Nothing this record governs (ADR-2013 — Every compose publish binds 127.0.0.1 unless on the sanctioned-exposure list, CI-enforced across all overlays) changes meaning. The decision holds. Re-verified by `git log e3b06d688..daba195e5 -- <verified_paths>`. Nix was not evaluated here; the image is unverified until the host rebuild.

### Re-verification — 2026-10-03 (ruflo-console gate, `451823ca8`)

`daba195e5..451823ca8`: `invariants.yml` runs `tests/config/ruflo-console.test.mjs` and widens its path filter; `flake.nix` adds the pinned `rufloConsole` input (ruflo v3.51.1, files-only), the `rufloConsolePlugins` bake (only the three mod directories) and its copy into the `agentbox` marketplace under `[toolchains].ruflo_console`, and lets that gate pull in the ruflo closure. Nothing this record governs (ADR-2013 — Every compose publish binds 127.0.0.1 unless on the sanctioned-exposure list, CI-enforced across all overlays) changes meaning. The decision holds. Re-verified by `git log daba195e5..451823ca8 -- <verified_paths>`.

### Re-verification — 2026-10-03 (agentic-qe 3.14.7)

`451823ca8..d52d3eeb4`: `flake.nix` changes only the `agenticQePkg` pin: version 3.14.7, its lock and both hashes (`d52d3eeb4`), with the rationale comment. Nothing this record governs (ADR-2013 — Every compose publish binds 127.0.0.1 unless on the sanctioned-exposure list, CI-enforced across all overlays) changes meaning. The decision holds. Re-verified by `git log 451823ca8..d52d3eeb4 -- <verified_paths>`. Nix was not evaluated here; the image is unverified until the host rebuild.

### Re-verification — 2026-10-03 (wrangler 4.147.0)

`d52d3eeb4..341c8bd36`: `flake.nix` changes only the `wranglerPkg` pin: version 4.147.0, its lock and both hashes (`341c8bd36`), with the rationale comment. Nothing this record governs (ADR-2013 — Every compose publish binds 127.0.0.1 unless on the sanctioned-exposure list, CI-enforced across all overlays) changes meaning. The decision holds. Re-verified by `git log d52d3eeb4..341c8bd36 -- <verified_paths>`. Nix was not evaluated here; the image is unverified until the host rebuild.

### Re-verification — 2026-10-03 (mermaid-cli hold note)

`341c8bd36..cff75f7ea`: `flake.nix` changes only the comment above `mermaidCliPkg` (12.0.0 held, re-evaluation recorded); no pin, hash or gate changes (`cff75f7ea`). Nothing this record governs (ADR-2013 — Every compose publish binds 127.0.0.1 unless on the sanctioned-exposure list, CI-enforced across all overlays) changes meaning. The decision holds. Re-verified by `git log 341c8bd36..cff75f7ea -- <verified_paths>`. Nix was not evaluated here; the image is unverified until the host rebuild.

### Re-verification — 2026-10-03 (web-researcher hold note)

`cff75f7ea..09e6271e9`: `flake.nix` changes only a comment in `webResearcherMcpPkg` (v1.49.4 held: needs Go 1.27.1, beyond the pinned nixpkgs); no pin, hash or gate changes (`09e6271e9`). Nothing this record governs (ADR-2013 — Every compose publish binds 127.0.0.1 unless on the sanctioned-exposure list, CI-enforced across all overlays) changes meaning. The decision holds. Re-verified by `git log cff75f7ea..09e6271e9 -- <verified_paths>`. Nix was not evaluated here; the image is unverified until the host rebuild.

### Re-verification — 2026-10-03 (ruflo memory governed, 1fc26c786)

`09e6271e9..1fc26c786`: `flake.nix`: `34f322740` projects `[sidechain].faucet_units`/`faucet_sats` into `[program:sidestr-faucet]`'s environment; `aeca58df6` passes `SIDESTR_PEG_SCRIPT` to the per-chain producer; `bde96a334` adds the `pokerCitizenSeats` map and bakes `[program:poker-citizen-<name>]` per `[poker_citizen.<name>]` (the package gate now counts a seat); `18a85577c` bakes `[program:poker-coach]` under `[poker_coach]`; `b83e0e5d7` adds `findutils` to both producer PATHs; `012bf98f5` adds `rufloGovernedPkg` — `ruflo`/`claude-flow` wrappers that exec `mcp/servers/ruflo-memory-cli.cjs` for `memory` and otherwise run `rufloPkg` with `RUFLO_DAEMON_AUTOSTART=0`, `CLAUDE_FLOW_DISABLE_BRIDGE=1` and `CLAUDE_FLOW_MEMORY_PATH` under `~/.cache` as overridable defaults, `claude-flow-mcp` symlinked through unchanged — and swaps it for `rufloPkg` in the gated package list (ADR-2123). `docker-compose.yml`, `scripts/ci/check-ports-loopback.sh` and the invariants workflow did not move. Nothing this record decides (ADR-2013 — Every compose publish binds 127.0.0.1 unless on the sanctioned-exposure list, CI-enforced across all overlays) changed: the `flake.nix` changes add supervisor programs and a package wrapper, not compose publishes. The decision holds. Re-verified by `git diff 09e6271e9..1fc26c786 -- <verified_paths>`. Nix was not evaluated here; the image is unverified until the host rebuild.

## Re-verification — 2026-10-07 at cca7ea3b151be3ea44907581d40271c714b07dd0

`6d3d21b05` (ADR-2132) touches `.github/workflows/invariants.yml`. It adds `tests/config/runtime-delivery.test.cjs`, `config/build-registry.json` and `agentbox.sh` to the push paths, plus one step that runs the runtime-delivery tests. The `check-ports-loopback` step is unchanged and has moved to `.github/workflows/invariants.yml:78-79`, with the `check-listeners` unit tests at `:81-82`. `docker-compose*.yml`, `scripts/ci/check-ports-loopback.sh` and `.mjs` are unchanged. `flake.nix` adds no publish. `agentboxPorts` at `flake.nix:3350` still binds every entry to `127.0.0.1:` except the interaction-plane proxy port, and the new `[program:diagram-review-cron]` (`flake.nix:2902`) has no listener. Running `sh scripts/ci/check-ports-loopback.sh` exits 0 with `14 compose file(s), 11 ports block(s)`. The only non-loopback listeners it reports are the already sanctioned ADR-2040 entries: jupyter-lab, wayvnc and code-server. The decision holds.

## Re-verification — 2026-10-13 at `044f1d689`

The decision holds. Every claim below was checked against the code, and the tripped hunks are unrelated to it.

Claims checked:

- CI gate sweeps every docker-compose*.yml; publish must be 127.0.0.1 or on the SANCTIONED list
- 9096:9096 LAN publish is the declared exception
- gate wired in CI
- listener rule reads supervisord lines in flake.nix

Evidence:

- flake.nix diff 926f626..218dc12c3 is insertions only (vexPkg/securityTools, target_gc, seo_watch, system_one flags, ontomarkPkg in vaultPackages, system-one-proxy/seo-watch-cron/target-gc programs, mkImage securityEvidence); no hunk touches aoe-serve, the nip98 proxy or port publishes.
- sh scripts/ci/check-ports-loopback.sh -> exit 0: PASS 13 compose file(s), 11 ports block(s), all publishes loopback-only or explicitly sanctioned
- node --test tests/security/check-listeners.test.mjs -> 15 pass, 0 fail
- docker-compose.yml:47 "9096:9096"; flake.nix:385 proxy_port default 9096; :2866 'Published to the LAN as 9096:9096'
- the new flake supervisor blocks (system-one-proxy, seo-watch-cron, target-gc) raise no listener failure

Commands run: `sh scripts/ci/check-ports-loopback.sh; node --test tests/security/check-listeners.test.mjs`

Not checked, and notes: I did not inspect system-one-proxy's internal bind (no --bind flag for the scanner to see). Body counts ('ten mappings', 10 compose files) are now stale but are dated snapshots. implementation_status partial stays accurate.

Checked at `218dc12c3` by reading each claim against the code, not by the staleness diff alone. Stamped at `044f1d689`, which adds only the gate fixes in `config/custody/env-classes.json`, the `check-manifest-catalogue` baseline, `services/agentbox-vex`'s README and licence notice, a stale `agentbox.toml` comment, a stale `paths` example in the ontology-augment docs, and the grounding test's stub.

**Re-verified 2026-10-16 at `efa293b8799b`.** The only change to a governed path is the sidecar-first Blender work (ADR-2142): `agentbox.toml` gains `[skills.spatial_and_3d].blender_local = false`; `flake.nix` narrows one `lib.optionals` condition (`wrapGpuBin pkgs.blender` now needs `blender && blender_local`), adds one `ENABLE_BLENDER_LOCAL` env line and reworks a comment; `schema/agentbox.toml.schema.json` gains the `blender_local` boolean; `management-api/lib/system-manifest.js` gains a `blender-local` catalogue entry and a corrected `blender-mcp` summary. No port, publish or compose change; the loopback-publish rule and the single `:9096` exception are unaffected. The decision holds. Re-verified by `git diff <previous verified_commit>..efa293b8799b -- <verified_paths>`; no re-implementation was needed.

Re-verified 2026-10-19 at `dfe78f0766e52ae6cfbae32c395e22c9590d6785`: Reviewed governed-path changes: the flake only repins the vault source; the entrypoint delta corrects the role-isolation class comment; the catalogue makes the baked privilege change rebuild-class. No ingress, retrieval geometry, capability gate, image-delivery or subsystem runtime configuration is changed by those deltas. Existing implementation and activation statuses are retained.

Re-verified 2026-10-19 at `52183d76fde866ab1f05aea524aeea33d8573c3f`: The reviewed flake delta adds the local-cuda-gated stable nvcc link, and the entrypoint/catalogue propagate and describe its scoped host compiler. Backend and wrapper gates pass (23 and 21 assertions); no ingress, role isolation, durable adapter, retrieval or subsystem gate is changed. Image evidence will be regenerated for the new layer closure. Existing status axes are retained.

Re-verified 2026-10-20 at `61f27d5b375f9838ef7b7334e3f984d0d4a9ea70`: reviewed the governed-path delta for the managed floor (ADR-2144) and alpha.17 forge/proxy launcher (ADR-2145). The schema and capability catalogue now register these settings, with boot-class floor projection and rebuild-class forge/proxy changes. Bridge path dependencies use the same alpha.17 source as the server; the independent core-only registry dependency retains its upstream pin. Claude Code 2.1.304 and Codex 0.163.0 retain the full upstream package resources. Manifest validation, all 94 catalogue gates, 37 targeted Node tests, 12 instruction-layer assertions and skill lint pass. No ingress publication, adapter dispatch, retrieval geometry, mount or role-isolation gate changes. Build and activation evidence is pending; existing status axes are retained.

Re-verified and deployed 2026-10-20 at `dd6ff7e065a9a2851f7cfa9fa8c71305ce2a8782`: the reviewed flake/Compose delta adds only a root-owned 1 MiB tmpfs at `/etc/claude-code` so boot can project the managed floor on the read-only rootfs. Live file is uid 0, mode 0644, agent-readable and agent-unwritable; the same floor is present in the 13,605-byte Codex instructions. Root and all eight Claude profiles each register the three decline events once. Native pod alpha.17 serves `/forge` (HTTP 200), with testnet policy and zero mirror follows/announce relays; activity sink remains off. Readiness has no degradation, 32 persistent mounts are unchanged, and the other 17 containers are unchanged (speech-to-text was separately rebuilt for its tested marker-ordering fix). The image SBOM/VEX evidence was regenerated for the shipped image; this does not claim an online vulnerability scan or cover the host and sidecars. Existing decision and status axes are retained unless the record explicitly states activation below.


## Re-verification — 2026-10-21

The composition diff refreshes locked package/source versions and the Go compiler for web-researcher. Supervisor blocks, ingress bindings, adapter dispatch and persistent mounts are unchanged. The generated Compose file is byte-identical. Manifest validation, the 95 catalogue gates, 45 agent-reconciliation checks and 25 role-supervisor checks pass. This is source verification; image activation and live checks remain separate deployment evidence.

Re-verified at `c8c20341c66feec751fe6234167c220c70fe2ffb`: the only governed code delta is the REUSE
Sphinx builder string correction. Both documentation outputs and all 872
enabled package tests pass; 23 runtime-delivery checks pass. Runtime
boundaries and activation status are unchanged.

Re-verified at `9173cdba6f0a84556bbd4c059db0a7e823aa7a2d`: the governed delta isolates Typepy 1.3.5
and fixes wrapper arguments for host-only sbomnix. Its dependency suites
pass (834 Typepy, 1682 SimpleSQLite), 23 delivery checks pass, and an actual
shipped-path smoke scan emits CycloneDX, SPDX and CSV. Runtime and activation
contracts remain unchanged.

## Re-verification — 2026-10-21 at 73bd631c0

Reviewed the committed change to the Codex home: the parent tmpfs becomes a
named volume; its package volume and credential bind remain independent. No
supervisor, ingress, toolchain, feature-gate, scanner or instruction-projector
code changes. Compose persistence and runtime-delivery checks pass (24 tests),
Compose refresh checks pass (3 tests), and role-supervisor checks pass (25 tests).
This mount migration is explicitly outside fast activation (ADR-2147).

## Re-verification — 2026-10-21 at 395380f71

Reviewed the committed remote-media change against this record. Nix changes
only the ComfyUI MCP dependency closure and its existing builtin/external gates;
`skills/mcp.json` changes only Blender's declared protocol. Blender's optional
local binary, proxy and background-job safety boundaries remain intact. No
identity, ingress, daemon role, instruction projection, persistent mount, scanner
or vendor-routing behavior changes. Media checks pass: 23 Node tests, 12 graph
client tests and 9 downloader tests. Runtime/Compose checks pass (27 tests),
role-supervisor checks pass (25), skills lint and loopback-port checks pass.
Sidecar image activation is tracked separately in the host deployment receipt.

## Re-verification 2026-10-23 at `951ada931`

Tripped by `flake.nix` alone (every other governed path is unchanged since `395380f71`: `git diff 395380f71..HEAD -- <other verified_paths>` is empty). The flake hunks are the eMudhra `cacert` override, the `agenticQePkg` (3.15.10) and `wranglerPkg` (4.151.3) pins, the `rufloConsole` pin move and its `rufloConsolePlugins` name, and `NODE_OPTIONS=--use-openssl-ca` in the container env list. Checked against committed `HEAD` in a detached worktree, not the working tree.

Claims re-read at HEAD: `docker-compose.yml:47` `"9096:9096"` is the single LAN exception, declared in `flake.nix:2941` and defaulted by `interactionPlaneProxyPort` at `:414`; `:3548` states `:9095` is never published; the gate, the workflow and `docker-compose.yml` are unchanged since `395380f71`. No hunk adds a publish, a listener or a SANCTIONED entry. Commands: `sh scripts/ci/check-ports-loopback.sh` (PASS, 14 compose files, 11 ports blocks, all loopback-only or sanctioned; the listener audit reports only the existing sanctioned jupyter-lab, wayvnc and code-server binds), `node --test tests/security/check-listeners.test.mjs` (15 pass, 0 fail). The decision holds.

Review trigger fired and was actioned: `docker-compose.isaac-sim.yml` is a new overlay since `395380f71` (ADR-2149, `git diff --name-status 395380f71..HEAD | grep -i compose`). It declares no `ports:` block (`git show HEAD:docker-compose.isaac-sim.yml | grep -n ports` finds only comments saying so), `scripts/ci/check-ports-loopback.mjs` is unchanged so the SANCTIONED list gained no entry, and the gate above sweeps it with the other compose files. The invariant holds for the new overlay.

### Re-verification — 2026-10-29 (ADR-2154 Pele renderer)

`21769a881..d1dd896f4`: `flake.nix` replaces the `mermaidSidecarCliPkg` shell wrapper with `lib/pele.nix` (`pele-render` and an `mmdc` shim, still gated by `[skills.docs].mermaid`) and puts the two commands in `npmCliGatedPackages` in its place; no other gate, pin or supervisor text changes. Nothing ADR-2013 governs changes meaning. The decision holds. Re-verified by reading `git diff 21769a881..d1dd896f4 -- flake.nix` (new hunks only). Nix was not evaluated here; the image is unverified until the host rebuild.


Re-verified 2026-10-29 at `00039efb1e4a70402df86ad19cf76894fe3b9a8f` for ADR-2155. Reviewed the typed-decision activation diff against this record: the changed manifest, bootstrap, catalogue or source-pin hunks do not alter its governing boundary. Existing status axes and runtime evidence limits are retained. No image or service activation is claimed.

Re-verified 2026-10-31 at `b65c3d4ed`. Governed paths changed: `.github/workflows/invariants.yml`: `check-no-logseq-paths` also rejects `mainKnowledgeGraph` and `pages/` literals (`bbb942058`); `flake.nix`: the ontomark comment now names the verbs it owns (`4a07fbfb3`). No section this record governs changed; the decision holds. Re-verified by `git diff 358e5d32c..b65c3d4ed -- <verified_paths>`; no re-implementation was needed. The image carries it at the next rebuild.

## Re-verification — 2026-10-31

Re-verified 2026-10-31 at `3d27cc11e5dcbeeab9584358ab5a614f921d6dba` (evidence-gate port from VisionFlow ADR-2007, branch `adr-sprint/w10`). Governed path changed: `.github/workflows/invariants.yml`: one new step, "adr-ratchet evidence gate self-test", running `tests/config/adr-ratchet-evidence.test.sh` beside the existing adr-ratchet self-test. It touches neither this record's decision nor the steps it relies on, so the decision and status axes stand. Re-run: `git diff 75378856483d13f952569018421c4526da0aede2..3d27cc11e5dcbeeab9584358ab5a614f921d6dba -- .github/workflows/invariants.yml`.

## Re-verification — 2026-11-01 (`cc949bb79`)

Governed-path delta since `3d27cc11e` is the RuVector Postgres credential custody change (ADR-2164 amendment 2), nothing else:

- `flake.nix`: removes the claude-flow config template (`claudeFlowConfigJson` and its `cp`) and the baked `RUVECTOR_PG_CONNINFO` image Env entry, and rewords one dream-engine supervisor comment.

Nothing this record decides is changed; its status axes are unchanged. Re-run: `git diff 3d27cc11e..cc949bb79 -- flake.nix`.

Re-verified 2026-11-05 at `3beca506c` for ADR-2177: `[program:supersplat]` binds 0.0.0.0:8795 on the docker network and publishes no compose port, so the `SANCTIONED` publish inventory is unchanged; its in-container listener is sanctioned separately under ADR-2062's `LISTENER_SANCTIONED`.

Re-verified 2026-11-08 at `a0f91fba2`. Governed-path delta since `18b79218d`: `.github/workflows/invariants.yml` only (`840468521`, `d2d39d26a`, the CI pare-back). It adds `branches: [main]` to `push`, gives `pull_request` the same path list as `push` (it was unfiltered), and adds a workflow-level `concurrency` group (cancel-in-progress), `timeout-minutes: 20` and a `Swatinem/rust-cache` step for `services/agentbox-manifest`. No step's command changes. The earlier note's "run on every push and pull request" now reads: on pushes to `main` and on pull requests touching the listed paths. Those paths still cover every input the gate reads: `docker-compose*.yml`, `flake.nix`, `scripts/**` (the `.sh`/`.mjs` gate) and `tests/security/**`. Citations move: `check-ports-loopback` from `:78-79` to `.github/workflows/invariants.yml:154-155`, `check-listeners` unit tests from `:81-82` to `:157-158`. `flake.nix`, `docker-compose.yml` and `scripts/ci/check-ports-loopback.sh` did not move. The decision and status axes are unchanged. Re-run: `git diff 18b79218d..a0f91fba2 -- <verified_paths>`.

Re-verified 2026-11-10 at `571c0ad43` (PR #45, ADR-2191, the Bend toolchain). Governed-path delta since `e2b49adfc`: `flake.nix` gains `bendLib` and `bendPackages`, one `++ bendPackages` in `allPackages` and one in the `toolchains` layer group, and `ENABLE_BEND` in the image environment. Every hunk is an addition apart from one re-wrapped line in the `toolchains` layer group. The change adds a gated language toolchain and no listener, published port, mount, volume, supervisor program, secret, identity, model route, vault path, registry entry or Nostr kind, and it alters no existing gate, so what this record decides is not touched. CI on that commit passed the flake evaluation on both architectures, config validation with the TUI round trip, the contract and adapter suites and the custody rehearsal. Re-run: `git diff e2b49adfc..571c0ad43 -- <verified_paths>`.

Re-verified 2026-11-11 at `237178730` (ADR-2192, ADR-2193, ADR-2194 at `04638a618`; ADR-2195 at this commit). Governed-path delta since `571c0ad43`: `flake.nix` gains `supervisordLauncher`, listed ahead of `pythonRuntimeEnv` in `pythonBasePackages` (ADR-2193: PID 1 is started by the runtime env's interpreter; the entrypoint's `exec supervisord` line is unchanged), `motionRenderPkg` in `skillToolPackages` (ADR-2194), and the CAD gate (ADR-2195): `cadLib`, `cadEnabled`, two gated additions to `spatialPackages`, a gated `[program:cad-engine]` block bound to `127.0.0.1:3245`, gated `/usr/share/fonts` links and `ENABLE_CAD` in the image environment. No compose file or publish changes. The new `[program:cad-engine]` listens on `127.0.0.1:3245` inside the container and is gated off. Run on this commit in the container: the configuration jest suites (294 passed), `skill-lint`, `skill-count-check`, the manifest validator, the egress register check, the secret inventory, the crate licensing check, the role-isolation and runtime-contract shell tests, `python-runtime-path` and `cad-launcher`. The flake was NOT evaluated (no Nix in the container) and no image has been built from it. The decision and status axes are unchanged. Re-run: `git diff 571c0ad43..237178730 -- <verified_paths>`.

Re-verified 2026-11-11 at `924f4282a` (ADR-2196). Governed-path delta since `237178730`: `flake.nix` adds `semgrep`, `gitleaks`, `trivy` and `jujutsu` to the ungated `basePackages`; removes `codexMcpPkg`, its `npmServicePackages` entry and its copy into the openai-codex skill folder (the codex CLI, `toolchains.codex` and the codex-plugin-cc payload are unchanged); and gives `[program:podcast-cron]`'s `environment=` PATH util-linux and `vaultPackages` via `lib.makeBinPath`. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (124), skill-count, routing-table, the manifest validator, router and configuration jest, the corpus test (its baked-versus-repo comparison fails in-container until the next rebuild), and the agentbox-manifest and podcast-ingest cargo tests. The Nix changes are not evaluated or built. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `0ed05167b` (ADR-2196, removal of the dead `skills.browser.playwright` switch). Governed-path delta since `924f4282a`: `flake.nix` drops `playwright` from the security-exception filter and `ENABLE_PLAYWRIGHT` from the image environment (the playwright skill is gone and local browsers are forbidden here). **Review trigger considered** (security exceptions). One exception name, `playwright`, leaves the filter; the remaining exceptions and their gates are unchanged. Run on this commit: the manifest validator, manifest catalogue, configuration jest (301), agentbox-manifest cargo tests (235), skill lint (124). The flake edits are two whole-line deletions, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `f475e0b8e` (ADR-2196, removal of the dead `skills.browser.qe_browser` switch). Governed-path delta since `0ed05167b`: `flake.nix` drops `ENABLE_QE_BROWSER` from the image environment (nothing read it). No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator (live and default manifests), manifest catalogue, configuration jest (301), the TUI non-interactive validation (5), agentbox-manifest cargo tests (235). The flake edit is one whole-line deletion, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `2c4b365b4` (ADR-2196, second pass). Governed-path delta since `f475e0b8e`: `flake.nix` puts `torch-bin` and `torchvision-bin` inside `pythonRuntimeEnv` behind `[skills.data_science].pytorch` (replacing a bare, unimportable package), adds `openssl.bin`, `gdal`, `pngquant`, `bun` and `manim` to `basePackages`, `trunk`, `cargo-leptos`, `leptosfmt` and `rust-analyzer` to `wasmPackages`, `arnisPkg` (lib/arnis.nix, pinned v3.4.0) to `skillToolPackages`, and drops the lichtfeld comment from the GPU-wrap list. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (123), skill-count, routing-table, manifest validator and catalogue, configuration jest (301), corpus and parity tests (the baked-versus-repo comparison fails in-container until the rebuild), system-one-eval. arnis's source hash was reproduced independently with scripts/nar-hash.py, which also reproduces the pinned StatCraft hash. The Nix is not evaluated or built. The decision and status axes are unchanged.

## Scoped source check — 2026-11-16

The only change to this record's governed paths since its previous `verified_commit` is `25f751250` plus `e188960d9` (a `flake.nix` PATH edit for the same leg) (the diagram-review audit leg: `[diagram_review]` keys `gemini_*` renamed `audit_*` with aliases, `producer_family` added, system-manifest and setup-seed text, a supervisor comment; ADR-2131 amendment of the same date). Checked mechanically: nothing else touched these paths in between. The change does not concern this record's decision, and its claims were not otherwise re-read. Decision and status axes are unchanged.

**Amendment (2026-11-17).** The sidecar ports are no longer sanctioned; they publish on a loopback default. Merged to main at `8c895455a` (`fix/estate-review-hardening`). This replaces the Decision's enumeration of sanctioned exposures that includes browsercontainer 5903/8931/9222, gui-tools 5905/9876/9877 and xr-runtime 5904, and the Acceptance note "Sanctioned list - ten entries, not two". What is true now:

- `SANCTIONED` (`scripts/ci/check-ports-loopback.mjs:100-104`) has three entries: `docker-compose.yml` 9096 and `docker-compose.voice.yml` 8443 and 8444. The seven sidecar entries are gone.
- The seven sidecar ports are published as `${AGENTBOX_SIDECAR_BIND:-127.0.0.1}:<port>:<target>` (`docker-compose.browsercontainer.yml:48-53`, `docker-compose.gui-tools.yml:46-50`, `docker-compose.xr-runtime.yml:64`). Loopback is the default; exporting one address before `docker compose up` moves every sidecar port together to that address.
- This narrows the 2026-11-14 statement that the gate rejects interpolated binds: exactly one form is now accepted, `${AGENTBOX_SIDECAR_BIND:-127.0.0.1}:` as a host prefix, and only in the three files in `SIDECAR_BIND_FILES` (`:97-98`, `:535-542`, `:657-660`). Any other interpolation, the same variable in another file, a non-loopback default, and a sidecar port left on `0.0.0.0` all fail. `tests/security/ports-gate.test.mjs` adds three reject cases and one accept case.
- Limit, stated plainly: CI now proves the default, not the deployed address. Setting `AGENTBOX_SIDECAR_BIND=0.0.0.0` publishes seven unauthenticated ports (VNC, CDP, browser MCP, Blender and QGIS MCP) and the gate still passes, because it cannot see the environment. `docs/LAN-door-threat-model.md` now says a LAN bind is not an authentication mechanism, and the browsercontainer and gui-tools READMEs say `0.0.0.0` belongs only on a trusted network. This record's `review_trigger` names new `SANCTIONED` entries and new overlays but not a change to `SIDECAR_BIND_FILES`; the trigger was left as written.

Checked: `node scripts/ci/check-ports-loopback.mjs` exits 0 (15 compose files, 14 port blocks; listener audit unchanged) and `node --test tests/security/ports-gate.test.mjs` passes 1 of 1. The running sidecars were not inspected: a container created before this commit keeps its old publish until recreated, so the 9096 and voice facts hold while the sidecar change takes effect at the next `docker compose up`. Status axes are unchanged; `implementation_status: partial` retains its existing reasons (resolved deployment input is not audited).

## Scoped SystemScape mount review — 2026-11-18

Reviewed at `de01d60a408b9eb057a3b6257aabd9f764671c94`; governed deltas: docker-compose.yml, flake.nix.
The rollout adds only the read-only SystemScape settings mount and its boot-time
link, plus the 0.4.0 package pin and exact upstream lock. No published port,
credential, identity, role or adapter authority changes. Package tests (49),
hosts-layer checks (8), actual boot-block fixture and persistent-volume checks
passed. Production mount acceptance remains a separate deployment check;
this source stamp does not promote this record's status axes.

## Re-verification — 2026-11-20 at `9263a39761c0c69e651e77ec1c91be33f015a1b5`

Governed delta: the compose overlays only (`docker-compose.browsercontainer.yml`: `BROWSER_DISPLAY_SIZE` and `BROWSER_EXCHANGE_DIR` env, pinned exchange volume name, the `/tmp/chrome-profile` alias mount removed, CDP comment; `docker-compose.gui-tools.yml`, `docker-compose.concat.yml`: pinned exchange volume name; `docker-compose.override.yml`: exchange mounted at `/home/devuser/exchange`). No published port is added or re-bound. Run: `bash scripts/ci/check-ports-loopback.sh` → PASS (15 compose files, 14 ports blocks, all loopback or sanctioned). Citation correction: the browsercontainer ports now sit at `docker-compose.browsercontainer.yml:52-60` (5903 at :54, 8931 at :56, 9222→9223 at :60), not :48-53; the amendment's line citations for the other overlays are unchanged by this branch. The Decision is unchanged and no claim of this record is falsified by the ADR-2207 sidecar refresh. Commands run: `git diff de01d60a4..9263a3976 -- scripts/ci/check-ports-loopback.sh scripts/ci/check-ports-loopback.mjs tests/security/ports-gate.test.mjs .github/workflows/invariants.yml flake.nix docker-compose*.yml`. Re-run the diff to reproduce.

## Re-verification — 2026-11-20 at `f6a87328266381a2f2f1bf6ddf7050ebd72eda49`

Governed delta: `flake.nix` changed in one line, `:3169`: the `[program:nip98-proxy]` supervisor `environment=` gains `NIP98_PROXY_REQUIRE_CONFIG="1"` (W3-05, ADR-2210). One line replaces one line, so no `flake.nix` citation moves, and nothing else in the file changed. It adds no published port and changes no bind. Run: `bash scripts/ci/check-ports-loopback.sh` → exit 0. The Decision is unchanged and no claim of this record is falsified by the JOURNAL-LOCK (ADR-2211), W3-05 (ADR-2210) or Podkey-policy (ADR-2212) merges. Commands run: `git diff 2ebc3859c..f6a873282 -- scripts/ci/check-ports-loopback.sh scripts/ci/check-ports-loopback.mjs tests/security/ports-gate.test.mjs .github/workflows/invariants.yml flake.nix docker-compose*.yml`. Re-run the diff to reproduce.

## Re-verification — 2026-11-20 at `0913d5458837d8c4d1fa4b5b3e52b70e7975cb5a` (closeout branch)

Governed delta: `docker-compose.yml` changed only in the R-025 header comment (`:5-10`), one line longer, so lines after `:10` move by +1 (the `"9096:9096"` line is now `:48`). No service, port, mount or environment value changed. `flake.nix` changed only in a comment in the generated compose file's header (R-025, the optional `claude-zai` sidecar, `:4164-4169`): comment text, one line longer, so `flake.nix` lines after `:4165` move by +1. No program, port, mount, environment value or derivation changes. The isaac-sim overlay gains an `ISAAC_RUNNER_TOKEN` environment entry and header comments, the system-one overlay gains comments and `HF_HUB_OFFLINE`; neither adds a `ports:` block or changes a bind. Run: `sh scripts/ci/check-ports-loopback.sh` exit 0; `node --test tests/security/ports-gate.test.mjs` 1 pass, 0 fail. Citations in this record to lines after these points are as of their own commit and are not renumbered. Commands run on this commit: `git diff 6a73c5a73..0913d5458 -- <the paths above>` read in full; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified.

## Re-verification — 2026-11-21 at `9df43fd17c698bf687b9a90a84a69fee6302ebd6` (pin bumps)

Governed delta: `docker-compose.system-one.yml:34` changes only the `LAYA_MODELS` default, which now pins both models to revision `e333cb7c` (CD-F4). No `ports:` entry, bind address or published port changed in any overlay, so the loopback-publish rule and the sanctioned-exposure list are unaffected. Checked by reading the diff; the ports gate was not re-run.

## ADR-2214 drift check — 2026-11-22

Compared every governed path changed by `fc95b3877` (ADR-2214). Those changes
move `/home/devuser/.gemini` from a tmpfs to the named volume `agentbox-
antigravity-state`, set `[providers.gemini].auth_mode = "oauth"`, add `gemini`
to the OAuth-capable providers, export `AGENTBOX_ANTIGRAVITY_AUTH_MODE` to the
Antigravity consultant, and correct comments and docs. No value, authority,
boundary or runtime behaviour governed by this decision changes. This is source
verification, not activation.

## Re-verification — 2026-11-23 (2) at `538c223973ee1aa1fb18a7521b5ea91d3e9535ac`

Governed delta since `fc95b3877`: `flake.nix`. The delta is the poker house seat's optional operator alert (`e59b51980`), plus the seat binary pin (`538c22397`, `lib/poker-citizen.nix`, not a path this record governs). `flake.nix` gains `pokerCitizenAlert` (`:473`) and the per-seat `alertPubkey` (`:489`), each `unplaceheld (… or "")`, and appends `POKER_CITIZEN_ALERT_PUBKEY` to the `[program:poker-citizen]` and `[program:poker-citizen-<name>]` environment lines only when the value is non-empty (`:3434`, `:3449`); lines after `:468` sit three lower and lines after `:486` four lower. Every hunk is additive: one optional key under `[poker_citizen]` and `[poker_citizen.<name>]` and one environment projection; the seat opens no listener and adds no program, port, mount, volume or manifest gate. Nothing this record decides (Every compose publish binds 127.0.0.1 unless on the sanctioned-exposure list, CI-enforced across all overlays) reads `alert_pubkey` or `POKER_CITIZEN_ALERT_PUBKEY`. Review trigger: not fired.

Judged from `git diff fc95b3877..538c22397 -- flake.nix`, the hunks read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Drift found — 2026-11-25 at `baad4cdc100777f84f09edce22698fb9573858b9` (not re-verified; `verified_commit` left at `538c22397`)

Governed delta since `538c22397`: one new overlay, `docker-compose.bonsai.yml` (`adf95e15a`, the optional Ternary Bonsai LLM sidecar). It publishes `"${BONSAI_BIND:-127.0.0.1}:${BONSAI_PORT:-8086}:${BONSAI_PORT:-8086}"` (`docker-compose.bonsai.yml:19`). The default is loopback, but the bind is taken from an environment variable this record does not sanction.

**The code breaks this decision.** The decision is that every compose publish binds `127.0.0.1` unless it is on the sanctioned-exposure list, and that CI enforces this across all overlays. The gate rejects the new overlay. `node scripts/ci/check-ports-loopback.mjs` and `sh scripts/ci/check-ports-loopback.sh` both exit 1: `docker-compose.bonsai.yml:19: services.bonsai.ports: environment interpolation in "${BONSAI_BIND:-127.0.0.1}:…" is unauditable`. `node --test tests/security/ports-gate.test.mjs` fails on the same line. The only interpolation the gate accepts is `${AGENTBOX_SIDECAR_BIND:-127.0.0.1}:`, and only in the three files listed in `SIDECAR_BIND_FILES` (`scripts/ci/check-ports-loopback.mjs:97-98`). The CI step `check-ports-loopback` (`.github/workflows/invariants.yml:154-155`) has failed on every push to `main` since `adf95e15a` (2026-11-24; runs on `adf95e15a`, `474ea5d47`, `aab9b6f27` and `baad4cdc1`). The last green run was on `ca07b5960`.

This record is right and the overlay is wrong: the overlay drifted by accident, and the decision was not deliberately changed. The fix is code, outside this documentation-only pass. Two ways to fix it: publish through `${AGENTBOX_SIDECAR_BIND:-127.0.0.1}` and add the file to `SIDECAR_BIND_FILES`, or publish on a literal `127.0.0.1`. Either needs the gate's own change review. `verified_commit` stays at `538c22397` until that lands and the gate passes, so the index generator keeps reporting this record as stale.

Everything else this record governs is unchanged: the gate scripts, `ports-gate.test.mjs`, the workflow, `flake.nix` and every other `docker-compose*.yml` have no diff, and the gate passes on every other overlay.

## Re-verified — 2026-11-26 at `c556773556095e0b7a6e5736f28f1c95acf39ce9`

The drift recorded on 2026-11-25 is fixed in code (`c55677355`). `docker-compose.bonsai.yml` now publishes `"${AGENTBOX_SIDECAR_BIND:-127.0.0.1}:8086:8086"`, and the file is on `SIDECAR_BIND_FILES` with the other three sidecar overlays. `BONSAI_BIND` and `BONSAI_PORT` are removed: the port is literal because the gate accepts no interpolation after the bind prefix, and the container command and health check name 8086 to match. `node scripts/ci/check-ports-loopback.mjs` and `sh scripts/ci/check-ports-loopback.sh` both exit 0; the sixteen gate tests pass. The Decision is unchanged and holds again across every overlay.

One consequence widens a limit this record already states. Setting `AGENTBOX_SIDECAR_BIND` to a LAN address now also publishes the Bonsai LLM endpoint on 8086, which carries no authentication, alongside the seven sidecar ports counted in the 2026-11-14 section: eight in all. The default remains loopback, and CI still proves the default, not the deployed address. An operator who wants Bonsai on the LAN and the other sidecars on loopback has no knob for that; it would need a sanctioned entry with its own record.

Checked with `git diff 538c22397..c55677355 -- <verified_paths>` read in full, both gate scripts, `tests/security/ports-gate.test.mjs` and `tests/security/check-listeners.test.mjs`. Status axes unchanged.

## Amendment 2026-11-28 (ADR-2223): one more interpolated form, for Home Assistant

`docker-compose.homeassistant.yml` publishes `"${HOMEASSISTANT_BIND:-127.0.0.1}:${HOMEASSISTANT_PORT:-8123}:8123"`. The gate accepts that exact string, only in that file (`HA_BIND_FILE`, `HA_BIND_MAPPING` in `scripts/ci/check-ports-loopback.mjs`; three fixtures in `tests/security/ports-gate.test.mjs`); a non-loopback default or any other file still fails. Its own variable, rather than `AGENTBOX_SIDECAR_BIND`, so publishing Home Assistant on the LAN does not also publish the unauthenticated GUI and browser sidecars. As with the sidecar form, CI proves the default, not the deployed address, and Home Assistant authenticates its own users. Status axes unchanged; the `verified_paths` above changed, so this record needs re-verification at the commit that lands ADR-2223.

## Scoped VNC-credential re-verification — 2026-12-03

The diff to `fcace4555` (ADR-2040 follow-on) touches this record's governed paths as follows. `flake.nix` changes only two supervisor command lines: `[program:xvnc]` swaps `-SecurityTypes None` for `-SecurityTypes VncAuth -PasswordFile /home/devuser/.local/share/vnc/passwd`, and `[program:x11vnc]` swaps `-nopw` for `-passwdfile /home/devuser/.local/share/vnc/password`. `scripts/ci/check-ports-loopback.mjs` changes only the `LISTENER_SANCTIONED` reasons for xvnc and x11vnc (now authenticated) and wayvnc (still the recorded exception); the rule logic is unchanged. The compose publish stays `127.0.0.1:5901:5901`; this record's loopback-publish claim is unaffected, and the listener gate passes. `tests/config/vnc-credential.test.sh` (12 checks), `tests/security/check-listeners.test.mjs` (15) and the role-isolation supervisor and secrets-delivery contracts pass. Only this change was re-verified; existing decision, implementation and activation claims are retained, not promoted.
