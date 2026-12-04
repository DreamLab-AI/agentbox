---
id: ADR-2139
title: Treat the System One judge as a vendor slot, measured per consumer, with SubQ Snap as the first alternative to Jev
date: 2026-10-12
decision_status: accepted
implementation_status: complete
activation_status: live
supersedes: []
superseded_by: []
verified_commit: 9516b9cb30ead73da53f83f4848dd89c1e0d04e3
verified_paths: [agentbox.toml, schema/agentbox.toml.schema.json, crates/system-one/system-one-proxy/src/config.rs, crates/system-one/system-one-proxy/tests/proxy.rs, tests/config/semantic-rules.test.js, crates/system-one/system-one-proxy/src/server.rs, crates/system-one/system-one-proxy/src/key.rs, services/agentbox-manifest/src/system_one.rs, config/entrypoint-unified.sh, config/hooks/lib/skill-route.cjs, config/seal-bootstrap.sh, lib/system-one-proxy.nix, flake.nix, scripts/agentbox-config-validate.js, agentbox.sh]
owner: jjohare
review_trigger: SubQ Snap leaving public preview or changing its price, retention default or the Decisions request shape; a Kev, Clef or pplx-decider release that serves /v1/systemone on a 9B-class checkpoint; a system-one-eval run on the ADR-2089 corpus that moves any backend by more than 5 points; the first compaction replay whose keep-rate is above 5%
repo: agentbox
evidence_class: source+test+runtime+deployment
acceptance_boundary: cargo system-one-proxy (13 + 7 passed), agentbox-manifest full suite, jest semantic-rules (80 passed), catalogue check and manifest validation. state_budget_tokens is advisory only and factrail, a pinned external, does not yet read stateBudgetTokens; the baked proxy and projector reach the image at the next rebuild. Tests ran at d149a0f33, re-verified at 97f298db5 (adr-sprint/w7); verified_commit 2f15c531b is a diff-only re-stamp after the w78 integration Activation witnessed 2026-12-02 in image sha256:6aae0777… (contents = main 0fd2b5c6c), container started 2026-12-01T10:07:09Z; any pending-rebuild clause above is discharged by it (see the Activation witness section).
---

# ADR-2139 — Treat the System One judge as a vendor slot, measured per consumer, with SubQ Snap as the first alternative to Jev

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

## Activation witness — 2026-12-02

Observed read-only in the running image `sha256:6aae0777…` (contents = main `0fd2b5c6c`), container started 2026-12-01T10:07:09Z: `system-one-proxy` is RUNNING. `/health` returns `{"ok":true,"backend":"laya","local":true}`, and `/v1/backend` shows `active: laya`, `projected_at` 2026-12-01T10:07:18Z. Not claimed: factrail does not read `stateBudgetTokens` (advisory only, as recorded). `verified_commit` is unchanged; this is runtime evidence, not a source re-verification. Probe and verbatim output: [`docs/estate-closeout/2026-12-02/activation.md`](../estate-closeout/2026-12-02/activation.md).

## Scoped faucet-asset verification — 2026-12-01

Reviewed the governed delta through `fc10fcfe6c55087a48724524490a86d9bd097714`: `agentbox.toml`, `flake.nix`, `schema/agentbox.toml.schema.json`. `[sidechain.<name>]` gains `faucet_asset` and `faucet_units`, projected as `SIDESTR_FAUCET_ASSET` / `SIDESTR_FAUCET_UNITS` into that chain's faucet program (the schema declares both on `[sidechain.dreamlab-txbt4]`), and `sidestr:dreamlab-txbt4` now grants BLAKES7 beside its sats. Nothing this record governs (Treat the System One judge as a vendor slot, measured per consumer, with SubQ Snap as the first alternative to Jev) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped forum-v2 relay verification — 2026-12-01

Reviewed the governed delta through `9588fda5997abaf3224c73428852fa9c5860b363`: `agentbox.toml`. The change repoints every forum consumer from the retired v1 workers to the v2 workers (`forum_relay_url`, `forum_auth_api`, the governance and poker relay values, code defaults, identity-port relay allow-lists), adds the `check-no-v1-forum-endpoints` invariant and corrects the JunkieJarvis start-up log's brain label. Nothing this record governs (Treat the System One judge as a vendor slot, measured per consumer, with SubQ Snap as the first alternative to Jev) changes meaning; the decision holds. Activation is not claimed by this source check.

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

Reviewed the governed-path delta through `7b610b630f256ae673c3d950d04690781fdcdd2a`: `agentbox.sh`, `agentbox.toml`, `flake.nix`, `schema/agentbox.toml.schema.json`.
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

Reviewed at `9ce9c2c2cd3be8e339139c7786657b5c3d158bc5`. The launcher changes only session/voice wording and displayed routes. Shared manifest, boot, schema and flake changes do not alter the system_one backends, proxy configuration, key pairing or projected locality. Existing source and fixture evidence remains scoped; no backend switch, new vendor evaluation or live request is claimed.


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

## Re-verification — 2026-10-15

The only changed hunk in the governed agentbox.sh adds `security` to the subcommand allowlist (ER-14); its existing scanner dispatch is unchanged. CLI regression checks pass, and all 23 runtime-delivery tests pass. Instruction projection, executable volumes, image evidence and vendor routing are unchanged.
Source anchor: `df584b3fd`. Existing status axes and deferred work remain unchanged.


## Context

Three consumers put typed decisions to TypeSafe's Jev: the skill router (ADR-2091), factrail
compaction (ADR-2093/2121) and the advisor checkpoints (ADR-2135). ADR-2094 built a local façade
behind the same wire and measured laya at 53.5% on the 86-case routing corpus against Jev's 93.0%;
openjev reached 88.4% at p50 4.9 s (ADR-2095 addendum). Since then the wire has become a de-facto
standard: Hugging Face `transformers serve` ships `/v1/systemone`, Kev serves it natively on
Qwen3.5 adapters, and Subquadratic's SubQ Snap (`subq-snap-preview`, public preview) serves it
hosted with images and a claimed 384K context. The estate's HP model container runs
`llama-server` 0.3.0-dev, not `transformers serve`, and answers 404 on the route. Every
consumer but the checkpoints plugin sends the TypeSafe key to whatever endpoint it is given;
the checkpoints plugin sends it only to `*.typesafe.ai`.

## Decision

1. **The judge is a vendor slot behind one loopback proxy.** `[system_one]` names the active
   `backend` out of `[system_one.backends.*]` (shipped: `typesafe`, `subq`, `laya` = the ADR-2094
   façade, `kev` = a local Kev-9B server), each with `url`, `model`, `key_env`, declared `local`,
   `timeout_ms` and `usd_per_mtok_in`. `system-one-proxy` (`crates/system-one/system-one-proxy`,
   `[program:system-one-proxy]`, `127.0.0.1:8094`) is what all three consumers call; it forwards
   `POST /v1/systemone`, overwrites `model` with the backend's own, drops the consumer's
   Authorization and attaches the backend's key. The proxy's only configuration is
   `/run/agentbox/system-one.json`, written by `agentbox-manifest system-one-project` at boot and
   rewritten in place by `./agentbox.sh systemone backend <name>`; it re-reads on change, so a
   same-class switch is live without a restart. `[features.sovereign_system_one]` and
   `[system_one]` are mutually exclusive projectors (E081).
2. **Keys go only to their paired host.** A key is read from the env var the backend names
   (`<NAME>_FILE` first), sent only when the backend is not local, the URL is https and its host is
   in the proxy's hard-coded allowlist for that variable (`typesafe.ai`, `subq.ai`), with redirects
   off; a local backend is keyless by rule and must sit on a LAN/loopback host. Both keys stay
   devuser-class under custody Q8 (the proxy runs as devuser like its consumers). The
   checkpoints plugin's `isTypeSafeApi` guard stays: behind the proxy it simply sends nothing.
3. **Locality class is boot-class; vendor within a class is live.** `backendLocal` is projected to
   the consumers at boot from the selected backend's declared `local` and cannot change until the
   container restarts, so the projector refuses a live local→cloud switch and the proxy answers
   503 `backend_locality_changed` if the file ever says so; cloud→local only over-blocks and is
   allowed. The projector records `projected_local` in the file so a proxy restart cannot
   re-baseline it (the advisor's finding on the first draft).
4. **Running backend: subq, by measurement.** Measured 2026-10-12 (receipts below): SubQ Snap is
   at parity with Jev 1.13.0 on routing and on the recorded compaction judgements, 130 ms slower
   at p50, 11% fewer tokens, 5% dearer per route. The operator chose to run SubQ across the
   estate for a period and judge it on the proxy's request log and `/v1/backend`; `typesafe`
   stays configured one switch away. A vendor is adopted for a consumer only on a
   `system-one-eval` run or a decision-log replay against the incumbent on the same cases.
5. **SubQ is the only backend that accepts a compaction state whole.** factrail fits transcripts
   into 25,000 tokens through six shrink stages because Jev's budget is ~32K. SubQ accepted a
   73,612-token state in 1.5 s. The shrink stages stay (they are what makes the fallback honest)
   but the vendor slot carries a `state_budget_tokens` so factrail can stop shrinking early on a
   backend that does not need it. Whether that changes what compaction keeps is the first thing to
   measure after a switch, because the ADR-2094 threshold-drift consequence applies in reverse.
6. **Images are a new question class, not a new consumer.** SubQ's `images` field (≤ 4, raw
   base64) answered a colour Choice and a blankness Noul correctly on a generated PNG. The first
   consumer for it is the browser skill's screenshot checks, which today go to a frontier model;
   it is a candidate in `estate-integration.md`, not wired.
7. **Egress widens by one vendor and no further.** SubQ's default retention is *retain
   indefinitely*; zero-data-retention is per-organisation on request and leaves the Decisions
   endpoint unaffected. **ZDR is requested and confirmed before SubQ becomes a default for any
   consumer.** The email fence, the no-tool-result rule and the must-not-leave classes
   (`skills/system-one/references/data-boundary.md`) apply to SubQ exactly as to TypeSafe.
8. **The local engine candidates are re-ranked.** laya stays the measured floor. Kev-9B is the
   next engine to measure behind the ADR-2094 door because it serves the route natively, scores
   up to 255 options against a 65K state, and fits the free Ada card (~17 GB). `transformers
   serve` is not a routing candidate: its hard cap of 26 options per question cannot see the
   118-skill corpus without the façade shortlist, and it cannot serve the custom decision heads
   the strongest open checkpoints carry. Kev-9B measured 2026-10-12 (table below): 3.5 points
   under Jev on the same run and inside the ADR-2095 noise, with `none` precision of 100%, but
   7.6 s per route as served here (bf16, 117 options scored as independent rows, no
   flash-linear-attention), which is over the router's 4 s budget and inside factrail's 15 s. It is
   therefore a candidate local backend for **compaction**, not routing, until the serving path is
   tuned; it is configured as the `kev` backend and today runs interim from a session scratchpad,
   not a durable service. The strongest open-weights model on the independent
   Decision Index (pplx-decider v1.1, Qwen3.8-27B, Apache-2.0, 62.75 vs Jev 60.11) needs the HP
   card the Loom model already fills and speaks `/v1/decisions`, so it waits on an adapter and a
   second 27B slot.

### Review hardening (2026-10-12, Opus review of the staged diff)

- **URL grammar is strict, not parsed.** `strict_host` (proxy `config.rs`, manifest `sso.rs`) accepts only `scheme://host[:port]` with a DNS name, four plain decimal octets or a bracketed IPv6 literal. Userinfo, backslashes, octal/hex/short/dotless IPv4 spellings are refused outright, because a WHATWG parser (reqwest) reads `https://evil.com\@api.subq.ai/` as evil.com while a naive split reads api.subq.ai. The key pairing and the locality rule both sit on this grammar, so the host that is checked is the host that is dialled.
- **No blind switch.** `systemone backend <name>` refuses without a readable, enabled projection: the file carries `projected_local`, and deleting it must not re-baseline the ADR-2094 §5 fence.
- **An unusable slot writes a disabled stub.** Boot writes `{"enabled":false,"reason":…}` when the gate is on but the projection fails; the proxy prints one line and exits 0 (the serve-identity contract), the seal promise holds, the consumers fall back to `sso-project`.
- **Honest persistence.** A live switch edits the checkout's manifest; boot projects from the baked `/etc/agentbox.toml`, so a restart reverts until the next rebuild. The CLI now says so.

## Consequences

- One more cloud vendor holds routing prompts and compaction transcripts. Nothing private is sent
  that is not already sent to TypeSafe, but it is sent to two companies instead of one once the
  slot is switched, and SubQ's retention default is worse until ZDR is confirmed.
- The consumers' own key gates stand. The router is keyless behind the proxy
  (`AGENTBOX_SYSTEM_ONE_PROXY=1`, inlined in its hook command); factrail (pinned external) still
  requires `TYPESAFE_API_KEY` or `FACTRAIL_API_KEY` to be *present* for a non-local backend even
  though the proxy drops it, and the checkpoints plugin proceeds keyless to a non-TypeSafe host.
  `usdPerMTokIn` is projected at boot, so a consumer's cost line goes stale after a live switch;
  `/v1/backend` is the live figure.
- Staged for the next rebuild: `lib/system-one-proxy.nix`, the supervisor stanza and the seal
  promise are baked text. Until then the proxy runs interim under tmux from a cargo build at the
  path supervisor will use, and the plugins' userConfig was reinstalled once by hand with the
  projection the entrypoint will produce (one-off, recorded in the session log, not a script, to
  avoid a second copy of the entrypoint's install logic).
- `jev-latest` resolved to `jev-1.13.0` on 2026-10-12; TypeSafe's own model moved under the
  alias. Every number below is pinned to that version and to `subq-snap-preview` as served that
  day. A preview model can change without notice, which is why §2 makes re-measurement the switch
  condition rather than this table.
- The compaction parity figure is weaker than it reads. All 466 replayed nouls fell below the 0.5
  keep threshold on both judges (keep-rate 0.2%), so threshold agreement is total but says nothing
  about the positive class; Pearson r on the raw probabilities is 0.587 and SubQ is systematically
  lower (mean 0.075 vs 0.213). A replay with recorded keeps is the review trigger.
- Skill-routing is now a three-way tie within noise (Jev 93.0, SubQ 93.0, openjev 88.4 at p=0.39).
  The remaining differentiators are latency, locality and price, not accuracy, and the corpus is
  self-authored (ADR-2095). The next accuracy gain comes from a better corpus, not a better judge.

## Verification

Measured 2026-10-12 from this container, receipts in the session scratchpad and summarised here.
`implementation_status: partial`: the slot, proxy, projector, validator, router flag and docs are
in the tree with unit, contract and router tests; the baked program and seal promise apply on
the next rebuild. Not done: a SubQ fixture in `tests/system-one/consumer-compat.test.mjs`, the
a durable home for the Kev server (it runs from a session scratchpad under nohup), and ZDR confirmation from Subquadratic.

| Measurement | Jev 1.13.0 | SubQ Snap preview |
|---|---|---|
| `system-one-eval parity`, 86 cases, 118 options + none | 93.0% (80/86), soft 100% | 93.0% (80/86), soft 100% |
| `none` recall / precision | 100% / 94.1% | 100% / 94.1% |
| late-discriminator subgroup (n=32) | 93.8% | 96.9% |
| boundary subgroup (n=12) | 91.7% | 83.3% |
| latency p50 / p95 | 343 / 446 ms | 474 / 725 ms |
| input tokens per route (engine-reported) | 14,919 | 13,269 |
| cost per route | $0.00063 | $0.00066 |
| case agreement | 81/86 (94.2%); 2 right only for each | |
| factrail replay, 3 sessions, 7 requests, 466 nouls | recorded | agreement@0.5 466/466; r 0.587; p50 1.31 s; 171,605 tokens, $0.0086 |
| 73,612-token compaction-shaped state | not sent (over budget) | HTTP 200 in 1.53 s; planted fact noul 0.795, noise 0.041 |
| 64×64 solid-red PNG, Choice colour + Noul blank | unsupported | red 0.984, blank 0.979, 0.47 s |
| HP `loom-model` `POST /v1/systemone` | | `llama-server` 0.3.0-dev → 404 |
| Kev-9B (`jaredpalmer/kev-9b`, bf16, RTX 6000 Ada, no flash-linear-attention), same 86 cases, same run as a fresh Jev pass | Jev 91.9% (79/86), p50 333 ms | **88.4%** (76/86), soft 98.8%, `none` recall 93.8% / precision 100%, **p50 7,578 ms**, 13,003 tokens, $0; 77/86 agree, Jev-only 5, Kev-only 2 |

Commands: `crates/system-one/target/release/system-one-eval parity --a-url
https://api.typesafe.ai/v1/systemone --b-url https://api.subq.ai/v1/systemone --b-model
subq-snap-preview --b-usd-per-mtok-in 0.05`; the replay and image probes are the Python in the
session scratchpad (`factrail-replay-subq.json`, `img.json`, `long.json`).

Request metadata logs rotate at 10 MiB and retain three archives; daemon stdout and stderr use the bounded supervisor logs. Host operator commands delegate through the inspected project mount to container loopback.

## Amendment — 2026-10-13 at `044f1d689` (`state_budget_tokens` is planned, not implemented)

Decision 5 says the vendor slot "carries a `state_budget_tokens` so factrail can stop shrinking early". It does not. The string occurs nowhere in the code or manifest: not in `[system_one.backends.*]`, `agentbox-manifest system-one-project`, `system-one-proxy` or the validator, and factrail (a pinned external) is not told a per-backend state budget. The field is **planned and unimplemented**; `implementation_status: partial` already covers it. The measured fact stands (SubQ accepted a 73,612-token state in 1.5 s), and factrail's six shrink stages still run to their 25,000-token budget on every backend. Adding the field needs a `state_budget_tokens` key on each backend, a projection into the factrail userConfig, and a factrail release that reads it.

The other claims checked hold. Not re-checked: the vendor measurement figures, retention and ZDR status, and the Syft/Grype interoperability numbers (`syft` and `grype` are not on this container's path). Two unrelated drifts were noticed and left alone: `E080` is used in the validator for both the ADR-2138 relative-path check and the System One checks, and the `agentbox.toml:823-825` comment gives `E081` the wrong meaning (the validator and the ADR are right).

Checked at `218dc12c3` by reading each claim against the code, not by the staleness diff alone. Stamped at `044f1d689`, which adds only the gate fixes in `config/custody/env-classes.json`, the `check-manifest-catalogue` baseline, `services/agentbox-vex`'s README and licence notice, a stale `agentbox.toml` comment, a stale `paths` example in the ontology-augment docs, and the grounding test's stub.

**Re-verified 2026-10-16 at `efa293b8799b`.** The only change to a governed path is the sidecar-first Blender work (ADR-2142): `agentbox.toml` gains `[skills.spatial_and_3d].blender_local = false`; `flake.nix` narrows one `lib.optionals` condition (`wrapGpuBin pkgs.blender` now needs `blender && blender_local`), adds one `ENABLE_BLENDER_LOCAL` env line and reworks a comment; `schema/agentbox.toml.schema.json` gains the `blender_local` boolean; `management-api/lib/system-manifest.js` gains a `blender-local` catalogue entry and a corrected `blender-mcp` summary. `[system_one]` is untouched. The decision holds. Re-verified by `git diff <previous verified_commit>..efa293b8799b -- <verified_paths>`; no re-implementation was needed.

**Re-verified 2026-10-17 at `e8d59c23c`.** The only change on a governed path since the previous verification is the flat-vault pages default (agentbox `a2c6d5520`, ADR-2028 amendment; Ontomark ADR-OM-007): `[vault].pages = "."` in `agentbox.toml` and the default manifest, the schema default and description for that key, the entrypoint deriving `VAULT_PAGES`/`VAULT_WORKING_PAGES` from it, and the ontology skills' corpus-verb names (`ontomark find|retrieve|tree`). None of it touches this record's decision. Re-verified by `git diff efa293b87..e8d59c23c -- <verified_paths>`; no re-implementation was needed.

Re-verified 2026-10-17 against `f33c4fc030d199ce957f7ba274d428bc6475c159`: the governed-path delta from the flat-vault amendment is the DeepSeek model/default and MCP metadata refresh plus ownership reconciliation for the OpenCode state directory. The reviewed change preserves this record’s capability, identity, memory, vault and isolation invariants; status axes are unchanged.

Re-verified 2026-10-19 at `dfe78f0766e52ae6cfbae32c395e22c9590d6785`: Reviewed governed-path changes: the flake only repins the vault source; the entrypoint delta corrects the role-isolation class comment; the catalogue makes the baked privilege change rebuild-class. No ingress, retrieval geometry, capability gate, image-delivery or subsystem runtime configuration is changed by those deltas. Existing implementation and activation statuses are retained.

Re-verified 2026-10-19 at `52183d76fde866ab1f05aea524aeea33d8573c3f`: The reviewed flake delta adds the local-cuda-gated stable nvcc link, and the entrypoint/catalogue propagate and describe its scoped host compiler. Backend and wrapper gates pass (23 and 21 assertions); no ingress, role isolation, durable adapter, retrieval or subsystem gate is changed. Image evidence will be regenerated for the new layer closure. Existing status axes are retained.

Re-verified 2026-10-19 at `3acd4fa08f06e2c4543debd46f0ce51605033d3e`: the reviewed delta adds the collaboration and welfare floor (ADR-2144) — one new manifest key `[claude_code].floor`, a floor block and managed-path projection in the entrypoint's instructions and Codex-append sections, two `instructions-project` flags in `agentbox-manifest`, and `config/hooks/decline-recorder.cjs`. No ingress, role isolation, durable adapter, retrieval, skill-routing or compaction mechanism this record governs is changed; its gates pass unchanged. Existing status axes are retained.

Re-verified 2026-10-20 at `61f27d5b375f9838ef7b7334e3f984d0d4a9ea70`: reviewed the governed-path delta for the managed floor (ADR-2144) and alpha.17 forge/proxy launcher (ADR-2145). The schema and capability catalogue now register these settings, with boot-class floor projection and rebuild-class forge/proxy changes. Bridge path dependencies use the same alpha.17 source as the server; the independent core-only registry dependency retains its upstream pin. Claude Code 2.1.304 and Codex 0.163.0 retain the full upstream package resources. Manifest validation, all 94 catalogue gates, 37 targeted Node tests, 12 instruction-layer assertions and skill lint pass. No ingress publication, adapter dispatch, retrieval geometry, mount or role-isolation gate changes. Build and activation evidence is pending; existing status axes are retained.

Re-verified 2026-10-20 at `653b8b6387470eaa3be6c20e6dbd2208e538a985`: reviewed the merged activity-sink registration in the root entrypoint and profile projector, its default-off manifest gate, schema and boot-class catalogue entry. The hook remains inactive; no sink URL, token or new prompt egress is configured. The independent managed floor remains on. Claude Code 2.1.304 and Codex 0.163.0 change pinned CLI resources, not the Jev/factrail hook protocol; their existing replay mechanisms are unchanged. Activity-sink and hook-registration tests pass (50), the Rust projector suite passes (196), manifest validation and all 95 catalogue gates pass, and the generated egress register is in sync. No changed ingress binding, mount, role isolation, retrieval geometry or adapter dispatch. Build and activation checks remain pending. Existing status axes are retained.

Re-verified and deployed 2026-10-20 at `dd6ff7e065a9a2851f7cfa9fa8c71305ce2a8782`: the reviewed flake/Compose delta adds only a root-owned 1 MiB tmpfs at `/etc/claude-code` so boot can project the managed floor on the read-only rootfs. Live file is uid 0, mode 0644, agent-readable and agent-unwritable; the same floor is present in the 13,605-byte Codex instructions. Root and all eight Claude profiles each register the three decline events once. Native pod alpha.17 serves `/forge` (HTTP 200), with testnet policy and zero mirror follows/announce relays; activity sink remains off. Readiness has no degradation, 32 persistent mounts are unchanged, and the other 17 containers are unchanged (speech-to-text was separately rebuilt for its tested marker-ordering fix). The image SBOM/VEX evidence was regenerated for the shipped image; this does not claim an online vulnerability scan or cover the host and sidecars. Existing decision and status axes are retained unless the record explicitly states activation below.


## Re-verification — 2026-10-21

The manifest diff only selects minimal thinking and a 20-minute cap for the final deepsec sweep; feature gates, identity policy, corpus paths and memory geometry are unchanged. The composition diff refreshes locked package/source versions and the Go compiler for web-researcher. Supervisor blocks, ingress bindings, adapter dispatch and persistent mounts are unchanged. The generated Compose file is byte-identical. Manifest validation, the 95 catalogue gates, 45 agent-reconciliation checks and 25 role-supervisor checks pass. This is source verification; image activation and live checks remain separate deployment evidence.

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

Re-verified 2026-10-22 at `0382cc4b5e34f75a62184bf350f865533010dc52`: reviewed the delta adding an independent, opt-in Isaac Sim lifecycle and live-class service catalogue entry, the 130th routed skill, pinned regional ComfyUI nodes/model metadata, and Blender background Python failure propagation. Existing ingress, role isolation, instruction projection, durable adapters, retrieval geometry, System One selection and image evidence boundaries are unchanged. Isaac runner/contract (15), GPU picker, launcher selection, Blender bridge (19), role supervisor (25), skill lint and catalogue checks pass. Isaac vendor-image and fixture verification remains staged until executed.

Re-verified 2026-10-23 at `951ada931e235ad45b61b2bef90b7e5c76f8d76c`: flake.nix delta does not touch System One. Re-read at HEAD: `systemOneProxyPkg` import (flake.nix:1888), the `/opt/agentbox/bin/system-one-proxy` link (flake.nix:2129) and `[program:system-one-proxy]` (flake.nix:3054). The CA override and NODE_OPTIONS do not alter the proxy, which is a Rust binary. `bash tests/config/role-isolation-supervisor.test.sh` passes 25/25 in a detached worktree at HEAD. The vendor-slot runtime checks in the review trigger were not run.

### Re-verification — 2026-10-29 (ADR-2154 Pele renderer)

`21769a881..d1dd896f4`: `flake.nix` replaces the `mermaidSidecarCliPkg` shell wrapper with `lib/pele.nix` (`pele-render` and an `mmdc` shim, still gated by `[skills.docs].mermaid`) and puts the two commands in `npmCliGatedPackages` in its place; no other gate, pin or supervisor text changes. Nothing ADR-2139 governs changes meaning. The decision holds. Re-verified by reading `git diff 21769a881..d1dd896f4 -- flake.nix` (new hunks only). Nix was not evaluated here; the image is unverified until the host rebuild.


Re-verified 2026-10-29 at `00039efb1e4a70402df86ad19cf76894fe3b9a8f` for ADR-2155. The original router, factrail and checkpoint consumers retain the selected cloud proxy. New private consumers use the separately validated keyless LAN local_backend directly, never a cloud fallback. The owner explicitly authorised this staged research rollout on 2026-10-29 before accuracy-uplift measurements; this is an exception to the earlier adoption-after-evaluation prerequisite, not an assertion that those measurements passed. No image or service activation is claimed.


Security follow-up re-verified 2026-10-29 at `7d8c3b2dfe165f4ab3f8a5e4f62b8294ea7b155d`: the changed hunks drop privilege before workspace credential writes, replace credentials atomically, reject typed-decision redirects and retain the timeout through response parsing. The stalled-body, planted-symlink and HTTP307 regressions pass. These strengthen the existing boundaries; status axes and activation limits are unchanged. The original Deepsec report remains BLOCK with a separate remediation receipt, not a claimed clean rescan.

## Amendment — 2026-10-29: running backend returned to typesafe

Decision 4's "Running backend: subq" no longer holds. On 2026-10-29 the operator ended the
SubQ period that decision opened and selected `typesafe` (Jev) again, by the mechanism decision 4
names: `./agentbox.sh systemone backend typesafe` live, then `[system_one].backend = "typesafe"`
in `agentbox.toml` (2b5074658) so the next boot projects it. The vendor slot, the declared
backends, the locality fence and the adoption-after-evaluation rule are unchanged; `subq` stays
configured one switch away. Decision 5's whole-state compaction advantage is SubQ's, so on
`typesafe` factrail's shrink stages carry the load again.

Checked at `6ceb22489`: `agentbox-manifest system-one-project --manifest agentbox.toml` projects
`model=jev-latest` and the loopback proxy endpoint for the plugin consumers; a request through
the live proxy after the switch returned HTTP 200 from model `jev-1.14.0`. factrail `d270a0a1`
(pinned at this commit) records the backend and model that actually answered from the proxy's
`x-system-one-backend` / `x-system-one-model` headers, so a later switch is visible in the
decision log without a restart. Not checked: the per-consumer accuracy comparison decision 4
asks for before adoption; this is a return to the incumbent, not an adoption.

## Amendment (2026-10-30): one route for every consumer, served on the private docker network

Operator decision: every System One consumer, in this container and in the host
containers, takes the selected backend (`typesafe`) through this proxy. Local routing
stays wired as an explicit opt-in for private data. Decision 1's "loopback" is relaxed in
one declared case only:

- `[system_one].network = true` lets `bind` be the IPv4 wildcard or an RFC 1918 address
  (`system-one-proxy` `config.rs` `is_network_bind`, mirrored in `agentbox-manifest`
  `system_one.rs`). Without it the proxy and the projector still refuse any non-loopback
  bind. The port is never published (`check-ports-loopback` is unchanged), so the listener
  is reachable only from the docker networks agentbox joins; host containers on
  `visionclaw_network` dial `http://agentbox:8094/v1/systemone`. Consequence the operator
  accepted: any container on those networks can spend the vendor key. Consumers in this
  container still dial loopback (`Projection::endpoint`).
- `[system_one].local_only = []` names the consumers pinned to `local_backend` (the
  keyless LAN route). Empty by default. The projector emits `AGENTBOX_JEV_<X>_LOCAL_ONLY`
  for the twelve agentbox consumers from that list (they were six hard-coded `=1` flags
  plus six literal `localOnly: true` call sites), and for the five external consumers
  stops projecting the laya `_ENDPOINT/_MODEL/_LOCAL` and emits `_ALLOW_CLOUD=1`. A listed
  consumer with no usable local backend is switched off, never sent to the cloud.
  Data-level fences (email taint, private ontology seeds) are unchanged.

Those networks include `browsercontainer`, whose Chrome loads arbitrary pages, and a page
can POST to `agentbox:8094` without a CORS preflight. So `POST /v1/systemone` refuses with
403, before any upstream call, any request carrying `Origin` (every browser sends it on a
cross-origin POST, `null` included) or a content type other than `application/json`
(`server.rs` `browser_shaped`; test `browser_shaped_requests_are_refused_before_any_upstream_call`).
Consumers (reqwest, curl, Node fetch) send neither. Checked before the fix: a text/plain POST
and an Origin-bearing POST were both forwarded.

Because the proxy rewrites `model` to the active backend's (checked: a request naming a
bogus model returned `jev-1.14.0`), one backend switch now reroutes every consumer.

Re-verified 2026-10-30 at `29a4b4939`: the amendment of 2026-10-30 above is this change (network-declared bind, local_only list, projection of every consumer to the selected backend); proxy 16 tests, agentbox-manifest 205 tests.

Re-verified 2026-10-30 at `59589fb3f`: server.rs gains `browser_shaped` (403 for an Origin header or a non-JSON content type, before any upstream call; recorded in the amendment above) and replaces a manual checked division with `checked_div` in the metrics mean. 17 proxy tests, clippy -D warnings clean. `check-ports-loopback` records the proxy as a sanctioned docker-network listener.

Re-verified 2026-10-30 at `cd3a29899`: agentbox-config-validate.js E080 now admits a private bind only with network = true, mirroring the proxy and projector (ADR-2139 amendment 2026-10-30); the shipped manifest validates.

Re-verified 2026-10-30 at d0e9ca786: adds `[system_one].skill_list_at_least` (0..=1, shipped 0.6). The projector exports AGENTBOX_JEV_SKILL_LIST_AT_LEAST only with consumers.skill_verify on and warns on an out-of-range value; it tunes how many runner-up skills the router lists and changes no route, backend or locality claim here.

Re-verified 2026-10-31 at `b65c3d4ed`. Governed paths changed: `agentbox.toml`: comments only: corpus verbs named as `ontomark`, flat-layout wording (`f4beec643`, `7aa9365d4`); `config/entrypoint-unified.sh`: the `ONTOLOGY_PAGES_DIR` / `AGENTBOX_VAULT_LEGACY_PATHS` override tier is removed (ADR-2028 re-verification), `ONTO_PAGES` reads `VAULT_PAGES`, and the Phase 5d skip line says "[vault] liveness gate" (`7aa9365d4`); `flake.nix`: the ontomark comment now names the verbs it owns (`4a07fbfb3`). No section this record governs changed; the decision holds. Re-verified by `git diff d0e9ca786..b65c3d4ed -- <verified_paths>`; no re-implementation was needed. The image carries it at the next rebuild.

## Close-out 2026-10-31

Decision 5's `state_budget_tokens` is implemented at every layer the 2026-10-13 amendment named as missing, at `d149a0f33` (re-verified at `97f298db5`; the commits after it only add the ADR-2090 bypass). `implementation_status` moves `partial` → `complete`; `activation_status` stays `staged` (the proxy and projector are baked, so a rebuild is needed).

- **Manifest and schema**: `[system_one.backends.<name>].state_budget_tokens`, a non-negative integer, `default 0` = undeclared (`schema/agentbox.toml.schema.json`). `subq` ships `73000`, the measured floor (SubQ accepted 73,612 tokens in 1.5 s; not its limit); every other backend is undeclared.
- **Boot projector** (`services/agentbox-manifest/src/system_one.rs`): a negative, fractional or non-numeric value refuses the whole slot (E082, as every other invalid backend field does). The value goes into `/run/agentbox/system-one.json` per backend; `export AGENTBOX_SYSTEM_ONE_STATE_BUDGET_TOKENS` and `stateBudgetTokens=` (plugin-config) are emitted **only** when the *active* backend declares one, so every existing output is byte-identical (`plugin_config_lines_are_exact` is unchanged).
- **Proxy** (`crates/system-one/system-one-proxy`): `Backend.state_budget_tokens` with `#[serde(default)]` (an old projection file still parses); reported on `GET /v1/backend` and the `x-system-one-state-budget-tokens` response header (only when declared). **Advisory by decision**: the proxy never refuses or truncates a request over it. Decision 5 says the slot *carries* the budget for factrail to read; a 413 would change outcomes for every consumer, the router included, on a token estimate that differs from factrail's.
- **Validator**: E082 (a new code; E080 is already overloaded, per the 2026-10-13 amendment) for a non-integer or negative value. The `system-one-proxy` catalogue summary is updated and `schema/agentbox.toml.apply.json` regenerated.
- **Not done, and why**: factrail is a pinned external. The entrypoint's `_jc_project` loop already passes every plugin-config line and logs `plugin declares no userConfig key 'stateBudgetTokens' — not projecting it` until a factrail release declares the key. That log line is the exact boundary of what remains: a factrail release that reads `stateBudgetTokens` and stops shrinking early, then the first compaction replay (the ADR-2094 threshold-drift check in reverse).

Evidence (worktree branch `adr-sprint/w7`):

```
cargo test -p system-one-proxy             → 13 (lib) + 7 (tests/proxy.rs) passed, 0 failed
cargo test (agentbox-manifest, full)     → 161+3+10+17+17 passed, 0 failed
jest tests/config/semantic-rules.test.js    → 80 passed, 1 skipped (E082: absent/0/73000 pass; -1/1.5 fail)
node scripts/ci/check-manifest-catalogue.js → PASS (118 gate paths)
node scripts/agentbox-config-validate.js agentbox.toml → valid
```

`tests/config/setup-ui-drift.test.mjs` has three failures that predate this change (`user_cron` has no UI label or seed entry); a fourth, a stale `apply.json`, is fixed by the regeneration.

## Re-verification — 2026-10-31 (`1e41b64b624af97cf49771d08da82fbf3743acbd`)

Tripped by the W8 ADR-sprint changes. Governed-path delta since `753788564`: `agentbox.toml` gains only four `[model_routing.routes]` entries (`diagram-polish`, `diagram-narrative`, `diagram-synthesis`, `seal-review`) and a comment block (ADR-2130); `scripts/agentbox-config-validate.js` changes only the E010 profiles root, from the retired `/workspace/profiles` to `$WORKSPACE/profiles` (ADR-2066), with `tests/config/semantic-rules.test.js` gaining the matching E010 tests (a `$WORKSPACE/profiles` fixture, a headless profile that fires E010, a non-headless one that does not; ADR-2066). No key, table or code path this record decides is touched, so the decision and status axes are unchanged. Judged from the diff (re-runnable: `git diff 753788564..1e41b64b6 -- agentbox.toml schema/agentbox.toml.schema.json crates/system-one/system-one-proxy/src/config.rs crates/system-one/system-one-proxy/tests/proxy.rs tests/config/semantic-rules.test.js crates/system-one/system-one-proxy/src/server.rs crates/system-one/system-one-proxy/src/key.rs services/agentbox-manifest/src/system_one.rs config/entrypoint-unified.sh config/hooks/lib/skill-route.cjs config/seal-bootstrap.sh lib/system-one-proxy.nix flake.nix scripts/agentbox-config-validate.js agentbox.sh`; re-run at integration and the summary above matches it), not by re-running this record's own acceptance checks.

Re-verified 2026-10-31 at `2f15c531b02b8f8393d68d29ce3491712bdd862c` (W7 and W8 integration, `adr-sprint/w78`). Governed-path delta since `97f298db5`: `agentbox.toml`: the four `[model_routing.routes]` diagram routes with their comment block (ADR-2130), and a wording fix on the `bypass_projects` comment (brackets forbidden, scoped to skill routing; ADR-2090); `config/entrypoint-unified.sh`: one line, the `system-one-project --format json` call no longer discards stderr, so a refused slot's reason reaches the boot log (zero bytes on the shipped manifest, checked; the call is still `|| true`, so boot behaviour is unchanged); `schema/agentbox.toml.schema.json`: the `model_routing.routes` host pattern widened to `claude|codex|loom|zai` with four route keys (ADR-2130), and the `bypass_projects` item pattern forbidding `[` and `]` with its description scoped to skill routing (ADR-2090); `scripts/agentbox-config-validate.js`: the E010 profiles root follows `$WORKSPACE` (ADR-2066), E083 forbids brackets and E082 rejects a TOML float (ADR-2090, ADR-2139); `tests/config/semantic-rules.test.js`: the E010 `$WORKSPACE` tests (ADR-2066) and a float-literal E082 test (ADR-2139). Read from the diff and checked against the merged tree's gates (cargo, jest, validator); the changes to this record's own surface are the ones its close-out above already records (and the status axes there stand), and nothing else it changes touches what it decides. Re-run: `git diff 97f298db5..2f15c531b -- agentbox.toml config/entrypoint-unified.sh schema/agentbox.toml.schema.json scripts/agentbox-config-validate.js tests/config/semantic-rules.test.js`.

## Re-verification — 2026-11-01 (ADR-2164 amendment)

Governed path `config/entrypoint-unified.sh` changed since `2f15c531b`: two hunks (`git diff 2f15c531b..e1893e236 -- config/entrypoint-unified.sh`), both inside the trajectory-recorder hook registration block (its comment, the removed `TRAJ_CONNINFO` input, the `pfx` prefix and the command join), which stops inlining the database conninfo and the learning gates into the registered command. Nothing else in the file changed in that range. This record's claims do not concern that block (matches for trajectory/TRAJ_/RUVECTOR_PG_CONNINFO in it: 0, none about the registration). Decision unchanged; `verified_commit` bumped.

## Re-verification — 2026-11-01 (`cc949bb79`)

Governed-path delta since `e1893e236` is the RuVector Postgres credential custody change (ADR-2164 amendment 2), nothing else:

- `agentbox.sh`: the ruvnet-brain ingest command line no longer passes a conninfo (the in-container client reads the password file), plus one comment.
- `agentbox.toml`: the two `conninfo` URLs drop the `@@RUVECTOR_PG_PASSWORD@@` placeholder password, with their comments.
- `config/entrypoint-unified.sh`: adds `_ab_pg_credential_prepare` and the credential-scrub block, replaces every `RUVECTOR_PG_CONNINFO` site (`.mcp.json`, Codex, ingest command line, runtime-env export, routing-label hook command) with the parts and the password-file path, and removes the claude-flow template copy.
- `flake.nix`: removes the claude-flow config template (`claudeFlowConfigJson` and its `cp`) and the baked `RUVECTOR_PG_CONNINFO` image Env entry, and rewords one dream-engine supervisor comment.

Nothing this record decides is changed; its status axes are unchanged. Re-run: `git diff e1893e236..cc949bb79 -- agentbox.sh agentbox.toml config/entrypoint-unified.sh flake.nix`.

Re-stamped again at `09067b095`: the one further change to `config/entrypoint-unified.sh` since `cc949bb79` extends the credential-scrub block so it also walks every `mcpServers` object in Claude Code's per-user state (`~/.claude/.claude.json`, `~/.claude.json`), where the resolved MCP config is cached. Nothing this record decides is changed. Re-run: `git diff cc949bb79..09067b095 -- config/entrypoint-unified.sh`.

## Re-verification — 2026-11-01 (`4f3bd5325`)

Governed-path delta since `09067b095`: `config/entrypoint-unified.sh`: the credential-scrub block (`PGSCRUB_MARKER`) now also rewrites Claude Code's backups and the `*.pre-*`/`*.bak*` snapshots of the projected config, writes atomically (sibling temp file, fsync, rename) keeping owner and mode, and scopes its text rules to RuVector's own values (ADR-2164 amendment 4). This record's decision does not concern these changes. Decision unchanged; `verified_commit` bumped. Re-run: `git diff 09067b095..4f3bd5325 -- config/entrypoint-unified.sh`.

Re-verified 2026-11-05 at `3beca506c` for ADR-2177: the only change to this record's governed paths since its last stamp is ADR-2177's additive SuperSplat hunk (a gated package set and supervisor block, one toml/schema key, a skill registration); this record's decision is unaffected.

Re-verified 2026-11-10 at `062487bec` (PR #43, `dream-review-ledger`; ADR-2190). Governed-path delta since `e2b49adfc`: `schema/agentbox.toml.schema.json` gains three optional string properties in the `dream_machine` object (`git_author_name`, `git_author_email`, `artefact_dir`, `:2981-2992`); no other property, type or closure in the schema changes. The `[system_one]` judge slot is untouched. The decision and status axes are unchanged. Re-run: `git diff e2b49adfc..062487bec -- schema/agentbox.toml.schema.json`.

Re-verified 2026-11-10 at `69d4a8488` (PR #43 review fixes; ADR-2190). Governed-path delta since `062487bec`: `schema/agentbox.toml.schema.json` rewrites only the `description` strings of the three `dream_machine` keys added at `062487bec` (`git_author_name`, `git_author_email`, `artefact_dir`, `:2981-2992`): the identity becomes a fallback and the artefact directory notes the legacy-path guard; no property, type, default or closure changes. The `[system_one]` keys are untouched. The decision and status axes are unchanged. Re-run: `git diff 062487bec..69d4a8488 -- schema/agentbox.toml.schema.json`.

Re-verified 2026-11-10 at `571c0ad43` (PR #45, ADR-2191, the Bend toolchain). Governed-path delta since `69d4a8488`: `agentbox.toml` gains `[toolchains].bend = true`; `flake.nix` gains `bendLib` and `bendPackages`, one `++ bendPackages` in `allPackages` and one in the `toolchains` layer group, and `ENABLE_BEND` in the image environment; `schema/agentbox.toml.schema.json` gains the boolean `toolchains.bend`. Every hunk is an addition apart from one re-wrapped line in the `toolchains` layer group. The change adds a gated language toolchain and no listener, published port, mount, volume, supervisor program, secret, identity, model route, vault path, registry entry or Nostr kind, and it alters no existing gate, so what this record decides is not touched. CI on that commit passed the flake evaluation on both architectures, config validation with the TUI round trip, the contract and adapter suites and the custody rehearsal. Re-run: `git diff 69d4a8488..571c0ad43 -- <verified_paths>`.

Re-verified 2026-11-11 at `237178730` (ADR-2192, ADR-2193, ADR-2194 at `04638a618`; ADR-2195 at this commit). Governed-path delta since `571c0ad43`: `agentbox.toml` gains `[skills.routing] scope = "all"` (ADR-2192) and `cad = false`, `cad_print = false` under `[skills.spatial_and_3d]` (ADR-2195); `config/entrypoint-unified.sh` reads `[skills.routing].scope` and, only when it is `all`, adds `AGENTBOX_SKILL_ROUTE_SCOPE=all` to the routing hook command and to `runtime-env.sh` (which also gains one comment line); `config/hooks/lib/skill-route.cjs` gains the `scope` setting, `dedupeExtras` (one skill offered once) and a `deduped` log field; `flake.nix` gains `supervisordLauncher`, listed ahead of `pythonRuntimeEnv` in `pythonBasePackages` (ADR-2193: PID 1 is started by the runtime env's interpreter; the entrypoint's `exec supervisord` line is unchanged), `motionRenderPkg` in `skillToolPackages` (ADR-2194), and the CAD gate (ADR-2195): `cadLib`, `cadEnabled`, two gated additions to `spatialPackages`, a gated `[program:cad-engine]` block bound to `127.0.0.1:3245`, gated `/usr/share/fonts` links and `ENABLE_CAD` in the image environment; `schema/agentbox.toml.schema.json` gains the `scope` enum under `skills.routing` and the `cad` and `cad_print` booleans under `skills.spatial_and_3d`; `scripts/agentbox-config-validate.js` gains one block, E084, rejecting a `[skills.routing].scope` outside `registered` and `all`. **Review trigger considered** (per-consumer measurement). The `skill` consumer's request grows at scope `all`: median 37.5k input tokens against 13.1k, about $0.0016 a route against $0.00055, with the intent and verify options unchanged. The `typesafe` backend accepted a 41k-token request. No backend, slot or consumer wiring changes. Run on this commit in the container: the configuration jest suites (294 passed), `skill-lint`, `skill-count-check`, the manifest validator, the egress register check, the secret inventory, the crate licensing check, the role-isolation and runtime-contract shell tests, `python-runtime-path` and `cad-launcher`. The flake was NOT evaluated (no Nix in the container) and no image has been built from it. The decision and status axes are unchanged. Re-run: `git diff 571c0ad43..237178730 -- <verified_paths>`.

Re-verified 2026-11-11 at `1e7d1d2b2`. Governed-path delta since `237178730`: `agentbox.toml` only, where `[skills.spatial_and_3d]` `cad` and `cad_print` go from `false` to `true` (ADR-2195, operator's decision) and their comment is reworded. No other key changes. The gated additions this turns on are the ones the previous note describes as gated off: the CAD launcher, wheelhouse and Xvfb in `spatialPackages`, `[program:cad-engine]`, the `/usr/share/fonts` links and, for `cad_print`, OrcaSlicer. None has been evaluated or built. The manifest validator and `tests/config/cad-launcher.test.sh` (35) pass on this commit.

Re-verified 2026-11-11 at `a1d16473e` (skill-estate audit). Governed-path delta since `1e7d1d2b2`: `agentbox.toml` sets `[system_one.consumers].skill_intent = false` (it doubled each routed turn's input for a blind pick that was never adopted; identical picks on the 86 labelled cases at half the cost) and rewords one comment under `[skills.routing]` (the hook is registered with an 8 s timeout); no other key changes; `config/hooks/lib/skill-route.cjs` keeps the request timer armed until the reply body is parsed, reads `description`/`status`/`deprecated` only from the frontmatter block, no longer resurrects a synced skill excluded by status through its manifest description, lets a baked skill win over a plugin or synced extra of the same bare name, excludes the three synced skills that need the Claude desktop app (`DESKTOP_ONLY_SYNCED`), and counts a registration symlink as registered only when it resolves to the baked skill. The `skill` consumer's input roughly halves with `skill_intent` off; backend, slot and consumer wiring are unchanged. The verify option stays on. Run on this commit: skill lint and its self-test, skill-count, routing-table, the manifest validator, the router jest suites (104) and configuration jest (301), corpus and parity tests (the corpus's baked-versus-repo comparison fails in this container until the next rebuild carries the new descriptions; CI has no baked tree and skips it). The decision and status axes are unchanged.

Re-verified 2026-11-11 at `924f4282a` (ADR-2196). Governed-path delta since `a1d16473e`: `agentbox.sh` deletes the remote-host step that ran `npm install -g agent-browser playwright` and `npx playwright install chromium`; `agentbox.toml` rewords the `[skills.routing].label_log` comment to record that EXP-B8 is over (the key was already `false`); no key changes; `config/entrypoint-unified.sh` drops the `_probe_closure` of the deleted openai-codex MCP server, which would have failed the boot under `ENABLE_CODEX`; `config/hooks/lib/skill-route.cjs` offers a skill naming a `gate:` only while that key is literally true in the `agentbox.toml` beside the skills tree (`gateOpen`, `loadCandidates`); `flake.nix` adds `semgrep`, `gitleaks`, `trivy` and `jujutsu` to the ungated `basePackages`; removes `codexMcpPkg`, its `npmServicePackages` entry and its copy into the openai-codex skill folder (the codex CLI, `toolchains.codex` and the codex-plugin-cc payload are unchanged); and gives `[program:podcast-cron]`'s `environment=` PATH util-linux and `vaultPackages` via `lib.makeBinPath`. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (124), skill-count, routing-table, the manifest validator, router and configuration jest, the corpus test (its baked-versus-repo comparison fails in-container until the next rebuild), and the agentbox-manifest and podcast-ingest cargo tests. The Nix changes are not evaluated or built. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `0ed05167b` (ADR-2196, removal of the dead `skills.browser.playwright` switch). Governed-path delta since `924f4282a`: `agentbox.toml` removes `[skills.browser].playwright` and its comment (the key was `false` and drove no skill); `flake.nix` drops `playwright` from the security-exception filter and `ENABLE_PLAYWRIGHT` from the image environment (the playwright skill is gone and local browsers are forbidden here); `schema/agentbox.toml.schema.json` removes the `skills.browser.playwright` property and the `security.exceptions.playwright` block; `scripts/agentbox-config-validate.js` removes `playwright` from its exception feature map and known gates; `tests/config/semantic-rules.test.js` uses `code-server` and `gaussian-splatting` where it used the playwright exception. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator, manifest catalogue, configuration jest (301), agentbox-manifest cargo tests (235), skill lint (124). The flake edits are two whole-line deletions, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `f475e0b8e` (ADR-2196, removal of the dead `skills.browser.qe_browser` switch). Governed-path delta since `0ed05167b`: `agentbox.toml` removes `[skills.browser].qe_browser`; `flake.nix` drops `ENABLE_QE_BROWSER` from the image environment (nothing read it); `schema/agentbox.toml.schema.json` removes the `skills.browser.qe_browser` property; `tests/config/semantic-rules.test.js` fixtures use `agent_browser` in its place. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator (live and default manifests), manifest catalogue, configuration jest (301), the TUI non-interactive validation (5), agentbox-manifest cargo tests (235). The flake edit is one whole-line deletion, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `2c4b365b4` (ADR-2196, second pass). Governed-path delta since `f475e0b8e`: `flake.nix` puts `torch-bin` and `torchvision-bin` inside `pythonRuntimeEnv` behind `[skills.data_science].pytorch` (replacing a bare, unimportable package), adds `openssl.bin`, `gdal`, `pngquant`, `bun` and `manim` to `basePackages`, `trunk`, `cargo-leptos`, `leptosfmt` and `rust-analyzer` to `wasmPackages`, `arnisPkg` (lib/arnis.nix, pinned v3.4.0) to `skillToolPackages`, and drops the lichtfeld comment from the GPU-wrap list. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (123), skill-count, routing-table, manifest validator and catalogue, configuration jest (301), corpus and parity tests (the baked-versus-repo comparison fails in-container until the rebuild), system-one-eval. arnis's source hash was reproduced independently with scripts/nar-hash.py, which also reproduces the pinned StatCraft hash. The Nix is not evaluated or built. The decision and status axes are unchanged.

## Scoped source check — 2026-11-16

The only change to this record's governed paths since its previous `verified_commit` is `25f751250` plus `e188960d9` (a `flake.nix` PATH edit for the same leg) (the diagram-review audit leg: `[diagram_review]` keys `gemini_*` renamed `audit_*` with aliases, `producer_family` added, system-manifest and setup-seed text, a supervisor comment; ADR-2131 amendment of the same date). Checked mechanically: nothing else touched these paths in between. The change does not concern this record's decision, and its claims were not otherwise re-read. Decision and status axes are unchanged.

**Amendment (2026-11-17).** The shipped default judge is local. Owner decision of the 2026-11-15 estate review, merged to main at `8c895455a` (`fix/estate-review-hardening`); it is a change of default, not an adoption of laya on evidence. The vendor slot, the declared backends (`typesafe`, `subq`, `laya`, `kev` all stay configured), the locality fence, `local_backend = "laya"`, the private-network bind (`bind = "0.0.0.0:8094"`, `network = true`) and the adoption-after-evaluation rule are unchanged. What is now true on main:

- `[system_one].backend = "laya"` (`agentbox.toml:915`), so the consumers with no private route, which follow `backend` (the skill router, factrail compaction and the advisor checkpoints, per the comment at `:918-924`), take the keyless LAN route and nothing leaves the LAN by default. This replaces the 2026-10-29 amendment's "running backend returned to typesafe" and the 2026-10-30 amendment's "every System One consumer ... takes the selected backend (`typesafe`)", and with it "one backend switch now reroutes every consumer" (a switch now moves only the consumers not in `local_only`).
- `[system_one].local_only` (`agentbox.toml:925-944`) lists eighteen consumers: failure_taxonomy, manifest_plan, voice_intent, approval_review, memory_rerank, headroom_evidence, consult_advice, trajectory_classify, ontology_relevance, ontology_rerank, ontology_proposals, governance_rubric, dream_triage, visionflow_advisories, website_advisories, solid_pod_advisories, vault_rank and ontomark_suggestions. This replaces "`local_only = []` ... Empty by default" in the 2026-10-30 amendment. A listed consumer stays on `local_backend` even if `backend` is later switched to a cloud vendor; opting a consumer in to a vendor means removing it from the list and running `./agentbox.sh systemone backend <name>` (local to cloud needs a restart).
- The 2026-10-30 consequence "any container on those networks can spend the vendor key" holds only once a cloud backend is selected.

Cost the owner accepted, from this record's own Context: laya measured 53.5% on the 86-case routing corpus against Jev's 93.0%, so the skill router's escalations are less accurate by default until a better local engine is adopted; the measurement was not repeated here. Checked by reading `git diff c0d8382a2 8c895455a -- agentbox.toml`; no proxy was started and no projection was run, so what the running proxy serves is unchecked and follows the next boot. Decision, implementation and activation statuses are unchanged: the amendment changes a default, not the decision.

## Scoped SystemScape mount review — 2026-11-18

Reviewed at `de01d60a408b9eb057a3b6257aabd9f764671c94`; governed deltas: config/entrypoint-unified.sh, flake.nix.
The reviewed source delta is limited to the read-only SystemScape settings mount
and its boot-time link, plus the 0.4.0 package pin and exact upstream lock.
No published port, credential, identity, role or adapter authority changes.
Package tests (49), hosts-layer checks (8), actual boot-block fixture and
persistent-volume checks passed. Production mount acceptance remains separate;
this scoped review does not re-audit unrelated history or promote status axes.

## Re-verification — 2026-11-20 at `9263a39761c0c69e651e77ec1c91be33f015a1b5`

Governed delta: `config/entrypoint-unified.sh` changed in one block: the browser-gpu registration probe (~:2248) now accepts HTTP 200 or 503 from `http://browsercontainer:8931/health` instead of `curl -f` (ADR-2207 D5), a net +2 lines, so every line after ~:2248 sits two lines lower. Nothing else in the file moved; `agentbox.sh` changed only in the `browsercontainer` verbs (new `diagnose`, `health` reads 200/503, usage text and the WebGPU/display/exchange wording; ADR-2207 D5, D7); lines before ~1497 are unchanged and later ones shift by +4 after the `health` block (~:1497-1512), +9 after the `diagnose` verb (~:1542) and +10 from the usage text (~:1576) to the end of the file. The `systemone` verbs and the projection are untouched. The Decision is unchanged and no claim of this record is falsified by the ADR-2207 sidecar refresh. Commands run: `git diff de01d60a4..9263a3976 -- agentbox.toml schema/agentbox.toml.schema.json crates/system-one/system-one-proxy/src/config.rs crates/system-one/system-one-proxy/tests/proxy.rs tests/config/semantic-rules.test.js crates/system-one/system-one-proxy/src/server.rs crates/system-one/system-one-proxy/src/key.rs services/agentbox-manifest/src/system_one.rs config/entrypoint-unified.sh config/hooks/lib/skill-route.cjs config/seal-bootstrap.sh lib/system-one-proxy.nix flake.nix scripts/agentbox-config-validate.js agentbox.sh`; `bash -n agentbox.sh` → clean. Re-run the diff to reproduce.

## Re-verification — 2026-11-20 at `f6a87328266381a2f2f1bf6ddf7050ebd72eda49`

Governed delta: `config/entrypoint-unified.sh` changed in one hunk, `:2336-2348` (W3-05, ADR-2210): the `[interaction_plane.proxy]` projection now sources `config/lib/nip98-config.sh` and calls `ab_nip98_project` when that file is readable, and otherwise falls back to the previous `agentbox-manifest nip98-config` call. The hunk is a net +6 lines, so every entrypoint line after about `:2348` sits six lower than at the previous stamp; line citations in earlier notes are as of their own commits. Governed delta: `flake.nix` changed in one line, `:3169`: the `[program:nip98-proxy]` supervisor `environment=` gains `NIP98_PROXY_REQUIRE_CONFIG="1"` (W3-05, ADR-2210). One line replaces one line, so no `flake.nix` citation moves, and nothing else in the file changed. Neither change touches what this record decides. `bash -n config/entrypoint-unified.sh` → clean. The Decision is unchanged and no claim of this record is falsified by the JOURNAL-LOCK (ADR-2211), W3-05 (ADR-2210) or Podkey-policy (ADR-2212) merges. Commands run: `git diff 2ebc3859c..f6a873282 -- agentbox.toml schema/agentbox.toml.schema.json crates/system-one/system-one-proxy/src/config.rs crates/system-one/system-one-proxy/tests/proxy.rs tests/config/semantic-rules.test.js crates/system-one/system-one-proxy/src/server.rs crates/system-one/system-one-proxy/src/key.rs services/agentbox-manifest/src/system_one.rs config/entrypoint-unified.sh config/hooks/lib/skill-route.cjs config/seal-bootstrap.sh lib/system-one-proxy.nix flake.nix scripts/agentbox-config-validate.js agentbox.sh`. Re-run the diff to reproduce.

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

Governed delta: `agentbox.toml` changed only in the comment above `[sidechain.dreamlab-txbt4]` (`:2042-2043`): "Off until the lead starts it" becomes "On since 2026-10-03", which matches `enabled = true` and the baked `autostart=true` producer, mirror and faucet programs. It is line-count neutral, so no `agentbox.toml:NNNN` citation moves, and no key or value changes. `services/agentbox-manifest/src/system_one.rs` changed only in the comment above `AGENTBOX_LOCAL` (`:535-537`): `[system_one].local_only` is empty when the key is absent, and the shipped manifest lists every consumer with a private route. It is line-count neutral and no executable line changes, so the comment now agrees with this record's 2026-11-17 amendment (eighteen consumers listed). No decision, status axis or claim of this record is affected. Run: `git diff 59b1aca1c..469e55367 -- <governed paths>` read in full; the agentbox-manifest crate passes `cargo test` and `cargo clippy --all-targets -- -D warnings`, and `scripts/agentbox-config-validate.sh agentbox.toml` reports the manifest valid.

## Re-verification — 2026-11-23 at `06c2f701130aa94edf24a20f9f86de2131a0bcf4`

Governed delta since `469e55367`: `agentbox.sh`, `config/entrypoint-unified.sh`, `schema/agentbox.toml.schema.json`. In `config/entrypoint-unified.sh` the only hunk is in the `[interaction_plane.proxy]` projection (`:2343-2357`): the fallback branch, taken only when `config/lib/nip98-config.sh` is unreadable, now chowns a root-owned workspace `.agentbox` back to devuser first (`:2348-2350`), and a comment records that the fallback leaves the file `1000:1000 0600` so the door stays closed under role isolation (`:2353-2354`). Five lines added, so lines after `:2347` sit five lower than at `8db362bc5`. `schema/agentbox.toml.schema.json` gains the optional `adapters.connect_timeout_ms` property (ADR-2035: one integer, or a table of per-slot integers, each at least 1) at `:101-145`. It is additive, 45 lines, so lines after `:99` sit 45 lower than at `8db362bc5`; no existing property is changed or tightened. `agentbox.sh` adds `config` to the usage text (`:62`) and to the subcommand allowlist (`:2055`). The `config)` dispatch to `cmd_config` already existed (`:2900`, `cmd_config` at `:2448`), so an existing verb is exposed and nothing else changes; lines after `:61` sit one lower than at `8db362bc5`. The `system_one` schema (including `state_budget_tokens`) and the `systemone` verbs are untouched.

Judged from `git diff 469e55367..06c2f7011 -- agentbox.sh config/entrypoint-unified.sh schema/agentbox.toml.schema.json`, read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Re-verification — 2026-11-23 (2) at `538c223973ee1aa1fb18a7521b5ea91d3e9535ac`

Governed delta since `06c2f7011`: `agentbox.toml`, `flake.nix`, `schema/agentbox.toml.schema.json`. The delta is the poker house seat's optional operator alert (`e59b51980`), plus the seat binary pin (`538c22397`, `lib/poker-citizen.nix`, not a path this record governs). `agentbox.toml` gains one commented-out `# alert_pubkey = ""` line under `[poker_citizen]` (`:2098`); no key or value changes, and lines after `:2095` sit one lower (`role_isolation = false` is now `:2616`, was `:2615`); `flake.nix` gains `pokerCitizenAlert` (`:473`) and the per-seat `alertPubkey` (`:489`), each `unplaceheld (… or "")`, and appends `POKER_CITIZEN_ALERT_PUBKEY` to the `[program:poker-citizen]` and `[program:poker-citizen-<name>]` environment lines only when the value is non-empty (`:3434`, `:3449`); lines after `:468` sit three lower and lines after `:486` four lower; `schema/agentbox.toml.schema.json` declares an optional `alert_pubkey` string (pattern `^([0-9a-fA-F]{64}|npub1[0-9a-z]+)?$`) on `[poker_citizen]` (`:4281`) and on `[poker_citizen.<name>]` (`:4311`); the per-seat object keeps `additionalProperties: false`; lines after `:4277` sit five lower and after `:4302` ten lower. Every hunk is additive: one optional key under `[poker_citizen]` and `[poker_citizen.<name>]` and one environment projection; the seat opens no listener and adds no program, port, mount, volume or manifest gate. Nothing this record decides (Treat the System One judge as a vendor slot, measured per consumer, with SubQ Snap as the first alternative to Jev) reads `alert_pubkey` or `POKER_CITIZEN_ALERT_PUBKEY`. Review trigger: not fired.

Judged from `git diff 06c2f7011..538c22397 -- agentbox.toml flake.nix schema/agentbox.toml.schema.json`, the hunks read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Re-verification — 2026-11-25 at `baad4cdc100777f84f09edce22698fb9573858b9`

Governed delta since `538c22397`: `agentbox.toml`: one line, `d6b019afb` sets `[features.jev_compaction].cache_warm` from `"compact"` to `"off"` (`:809`), so an idle session is no longer compacted; threshold compaction and `enabled = true` are unchanged; line-count neutral. `agentbox.sh`: the optional bonsai LLM sidecar (`adf95e15a`) adds a usage line (`:61`), `BONSAI_FILE`/`BONSAI_COMPOSE_ARGS` (`:593-594`), `bonsai` in the subcommand allowlist (`:2058`), `cmd_bonsai` (`:2314-2351`) and its dispatch (`:2941`). The diff from `538c22397` also shows `config` in the usage text (`:63`) and allowlist, which the 2026-11-23 sections already recorded on the other branch. No existing function body changes. Lines after `:60` sit two lower, after `:592` four lower, after `:2313` 43 lower, and after `:2940` 44 lower.

This record treats the System One judge as a vendor slot, measured per consumer. `./agentbox.sh systemone backend <name>` is unchanged (`backend)` at `agentbox.sh:2638`). The `[system_one]` keys and consumer comments it cites (`agentbox.toml:823-825`, `:915`, `:918-944`) sit below the changed line and are byte-identical. With `cache_warm` off, factrail sends no idle-time compaction to the judge, but factrail compaction is still a consumer through threshold compaction. The consumer list, backends and proxy are unchanged. `scripts/agentbox-config-validate.sh agentbox.toml` still reports W076 with the active backend `laya` behind the proxy. Claim still true. (Observed while verifying, not a claim of this record: the bonsai sidecar is a separate OpenAI-compatible LLM endpoint and is not a System One backend.)

Checked with `git diff 538c22397..baad4cdc1 -- agentbox.toml agentbox.sh` read in full, `scripts/agentbox-config-validate.sh agentbox.toml` (valid, 6 advisory warnings) and `bash -n agentbox.sh`. Citations in earlier sections are as of their own commit and are not renumbered. `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Re-verified — 2026-11-26 at `c556773556095e0b7a6e5736f28f1c95acf39ce9`

Governed delta since `baad4cdc1`: `agentbox.sh`, three lines inside `cmd_bonsai` and its usage text (`c55677355`): the health URL and the help text name port 8086 literally, and the help text no longer lists `BONSAI_PORT`. No line was added or removed, so every line citation in this record stands. The change touches no System One or judge-slot path. Claim still true. Checked with `git diff baad4cdc1..c55677355 -- agentbox.sh` read in full and `bash -n agentbox.sh`. Decision and status axes unchanged.

## Re-verification — 2026-11-27 at `b8240a223a8d61a1aecd3df139f0636e3a9f42aa`

Governed delta since `0b8d2b188`: `agentbox.toml` only, one line. `b8240a223` sets `[features.jev_compaction].fallback` from `"rules"` to `"summary"` and extends that line's comment (`agentbox.toml:824`): a compaction that cannot get under the trigger now hands over to Claude Code's built-in summary instead of being installed. The same commit repins factrail to 0.1.3 in `lib/factrail.nix`, which is not a governed path of this record. The hunk is line-count neutral, so no `agentbox.toml:NNNN` citation moves.

This record decides: Treat the System One judge as a vendor slot, measured per consumer, with SubQ Snap as the first alternative to Jev. `fallback` under `[features.jev_compaction]` is read only by the factrail projection in `config/entrypoint-unified.sh`; nothing this record decides reads it, and this record makes no claim about the compaction fallback. Claim still true.

Checked with `git diff 0b8d2b188..b8240a223 -- <verified_paths>` (the one hunk above), a search of this record for claims about the compaction `fallback` (none), `scripts/agentbox-config-validate.sh agentbox.toml` (valid, 6 advisory warnings) and `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Scoped VNC-credential re-verification — 2026-12-03

The diff to `1e192d592` (ADR-2040 follow-on, including the finite-input mint fix) touches this record's governed paths as follows. `config/entrypoint-unified.sh` gains one block after the jupyter-lab token, gated on `ENABLE_DESKTOP`, that mints the VNC credential 0600 under `~/.local/share/vnc`; no other boot phase, order or variable changes. `flake.nix` changes only two supervisor command lines: `[program:xvnc]` swaps `-SecurityTypes None` for `-SecurityTypes VncAuth -PasswordFile /home/devuser/.local/share/vnc/passwd`, and `[program:x11vnc]` swaps `-nopw` for `-passwdfile /home/devuser/.local/share/vnc/password`. `tests/config/vnc-credential.test.sh` (12 checks), `tests/security/check-listeners.test.mjs` (15) and the role-isolation supervisor and secrets-delivery contracts pass. Only this change was re-verified; existing decision, implementation and activation claims are retained, not promoted.

## Scoped derived-writer resume verification — 2026-12-03

Reviewed the governed delta through `19d3a02451c316b3e96424c251f615ed752740f4`: `agentbox.toml`. `[memory_learning].aggregate_sweep` and `pattern_distillation` return from `false` to `true` now that the ADR-2228 vocabulary rewrite is applied, and the comment above them is replaced; no other key changes. Nothing this record governs (Treat the System One judge as a vendor slot, measured per consumer, with SubQ Snap as the first alternative to Jev) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped JunkieJarvis-investigation verification — 2026-12-04

Reviewed the governed delta through `7903ea59bcda09fa6bf8387434bc87baabd5913d`: `agentbox.toml` adds one flat key, `[sovereign_mesh].junkiejarvis_investigate = true`, with its comment, directly after `junkiejarvis_clarify_before_acting`; no other key changes; `schema/agentbox.toml.schema.json` adds the boolean property `sovereign_mesh.junkiejarvis_investigate`; no other property changes. The key gates the JunkieJarvis problem investigator (ADR-2088 amendment) and fails closed. Nothing this record governs (Treat the System One judge as a vendor slot, measured per consumer, with SubQ Snap as the first alternative to Jev) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped qwen4 model-id verification — 2026-12-04

Reviewed the governed delta through `9516b9cb30ead73da53f83f4848dd89c1e0d04e3`: `agentbox.toml` changes three model ids from Qwen3.8 names to `qwen4-35b-a3b` (`[skills.ontology.condense].model`, the Loom rung of the `diagram-polish` route, `[poker_coach].model`); no key is added or removed. The Loom now serves Qwen4-35B-A3B and its façade answers any model name, so these are naming changes behind the model-swap door. Nothing this record governs (Treat the System One judge as a vendor slot, measured per consumer, with SubQ Snap as the first alternative to Jev) changes meaning; the decision holds. Activation is not claimed by this source check.
