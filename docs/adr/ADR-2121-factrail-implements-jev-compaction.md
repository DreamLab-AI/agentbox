---
id: ADR-2121
title: Implement Jev compaction with factrail — fact rails in Rust, baked at a pinned commit
date: 2026-10-02
decision_status: accepted
implementation_status: complete
activation_status: live
supersedes: []
superseded_by: []
verified_commit: 7903ea59bcda09fa6bf8387434bc87baabd5913d
verified_paths: [lib/factrail.nix, lib/lockfiles/factrail-4a41df38.Cargo.lock, lib/claude-code-binary.nix, config/entrypoint-unified.sh, config/claude-plugins/.claude-plugin/marketplace.json, scripts/factrail-store-migrate.mjs, tests/config/factrail-store-migrate.test.mjs, tests/config/factrail-projection.test.sh, schema/agentbox.toml.schema.json, scripts/bake-ruflo-console.sh, scripts/ruflo-console-project.mjs, tests/config/ruflo-console.test.mjs]
owner: jjohare
review_trigger: a factrail rev bump in lib/factrail.nix, the end of the post-rebuild residency soak, a Claude Code function-hook API change, or a decision to train a local judge on recorded Jev decisions
repo: agentbox
domain: GOVERNANCE-capabilities
lineage: ADR-2093 (the decision this implements; amends its implementation, not its policy), ADR-2094 (local-backend fence relaxation, unchanged)
evidence_class: source+test+runtime+deployment
acceptance_boundary: Activation witnessed read-only on 2026-12-02 in the running image sha256 6aae0777 (contents = main 0fd2b5c6c), observations in the Activation witness section and docs/estate-closeout/2026-12-02/activation.md. Not claimed - Compaction quality was not measured. Source is not re-verified past verified_commit.
---

# ADR-2121 — Implement Jev compaction with factrail — fact rails in Rust, baked at a pinned commit

## Activation witness — 2026-12-02

Observed read-only in the running image `sha256:6aae0777…` (contents = main `0fd2b5c6c`), container started 2026-12-01T10:07:09Z: `factrail 0.1.3` is baked from the Nix store, `factrail@agentbox` is installed, the old `jev-compaction` plugin is absent, and the decision log is written daily (2026-12-02). Not claimed: Compaction quality was not measured. `verified_commit` is unchanged; this is runtime evidence, not a source re-verification. Probe and verbatim output: [`docs/estate-closeout/2026-12-02/activation.md`](../estate-closeout/2026-12-02/activation.md).

## Scoped faucet-asset verification — 2026-12-01

Reviewed the governed delta through `fc10fcfe6c55087a48724524490a86d9bd097714`: `schema/agentbox.toml.schema.json`. The schema declares `faucet_asset` and `faucet_units` on `[sidechain.dreamlab-txbt4]` so that chain's faucet can grant BLAKES7 beside its sats. Nothing this record governs (Implement Jev compaction with factrail — fact rails in Rust, baked at a pinned commit) changes meaning; the decision holds. Activation is not claimed by this source check.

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

Reviewed the governed-path delta through `7b610b630f256ae673c3d950d04690781fdcdd2a`: `schema/agentbox.toml.schema.json`.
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


## Scoped pin verification — 2026-11-26

Compared the governed delta since `538c223973ee1aa1fb18a7521b5ea91d3e9535ac`: `lib/claude-code-binary.nix`.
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


## Scoped source check — 2026-11-14

Reviewed at `9ce9c2c2cd3be8e339139c7786657b5c3d158bc5`. The entrypoint/schema diff adds memory-accounting switches and Gemini/spatial configuration and removes obsolete AoE boot directories; it does not change the factrail keys, taint fence or projection. All eight projection checks and the store-migration fixtures pass. No live compaction or model-quality measurement is asserted.


## Prebuilt CLI pin check — 2026-11-11

The only governed-path delta since `237178730` is Claude Code 2.1.319 →
2.1.322, with both downloaded Linux binaries matching the upstream manifest.
Codex's complete Linux packages advance to 0.167.1. This clears the documented
Fable 5.2 client minimum (2.1.321); Sonnet + Opus, consent, compaction policy,
factrail and its projection are unchanged. This is source/integrity evidence,
not a function-hook compatibility or working-week soak result. No container
cutover is authorised in this preparation; status axes and open findings stay.

## Prebuilt CLI pin check — 2026-11-09

Claude Code advances to 2.1.319 with both upstream manifest hashes; Codex
advances to 0.167.0 with the complete package assets checked by the update
helper. The factrail 0.1.2 engine, shim and projection are unchanged. This
pin check does not close the reduced-input finding: the working-week stubs
acceptance and live hook behaviour remain separate observations.

## Scoped source check — 2026-11-09

Factrail now pins 0.1.2 (af23eca6) without rewriting tool-call arguments.
Its stubs scanner is an acceptance instrument, not proof of a clean working
week: the broken-call finding remains open until its dated acceptance passes.
Projection tests pass (8), store migration/parity tests pass (11).
The local-home migration fixture, 26 persistence/delivery tests, 25 supervisor
checks, 13 boot checks, manifest validation and port/listener gates pass.
See [local storage migration](../developer/local-home-storage.md). Runtime
acceptance remains separate; existing status axes and open limitations remain.

## Finding — 2026-11-09: reduced tool inputs are imitated in new tool calls (fix landed; open until verified)

**Symptom.** In long sessions, newly generated Bash commands and Write contents arrive containing the
literal compaction stub `…[N chars]`, so commands fail (`unexpected EOF`, `e…[1159: command not
found`) and files are written corrupt (a Python file with U+2026 on a code line). Short calls succeed.

**Cause (verified in session `0d0bbb45`).** The tools do not truncate: the Write tool wrote exactly
what was generated, stub included. factrail's `compact` reduces earlier `tool_use` *inputs* as well
as results (actions `reduced` / `drop_call`), rewriting them to `head…[N chars]`. Once most long
inputs in context have that shape, the model reproduces it when it writes a new long input. The
corruption is in-context imitation of the rewritten history, not a transport fault.

**Extent, measured 2026-11-09 across `~/.claude/projects/*/*.jsonl`.**

- 276 sessions contain stubbed `tool_use` inputs (up to 68% of a session's calls, mostly rewritten
  history persisted in the transcript).
- **72 sessions, 443 calls actually broke**: a stubbed input whose `tool_result` shows the failure
  (`unexpected EOF`, `command not found`, `SyntaxError`, or the stub echoed back).
- Worst: innovate-uk-2582 `0d0bbb45` (78), project `35190ae0` (71), VisionFlow `3bacf5e1` (46),
  agentbox `c4aec900` (37), ontomark `79281e39` (30), visionGraph `46b80485` (27).
- Scanner: `stubscan2.py` (session scratchpad; superseded by `factrail stubs`, below); pattern `…\[\d+ chars\]` on `tool_use`
  inputs, failure regex on the matching `tool_result`'s first 400 characters.

**Options, not yet decided.**

1. Stop reducing `tool_use` inputs; reduce only results. Inputs are small and are the shape the
   model copies. Likely the whole fix.
2. If inputs must shrink, use a marker the model will not imitate as content, for example a
   structured placeholder outside the input object (`{"_factrail_elided": N}`), never an inline
   ellipsis inside a command string.
3. Raise `preserve-recent` so recent calls keep their full inputs (mitigates, does not fix).
4. Add a PreToolUse guard that refuses a tool call whose input contains `…[\d+ chars]`, returning a
   clear error so the model rewrites the call instead of executing a corrupt one.

**Fix — 2026-11-09 (options 1 and 4).** factrail 0.1.1 (`cd40f2f5`; the change is `04df371b`),
pinned here at `9ae202a8a`:

- `apply` reduces results only. No call's arguments are rewritten, so `drop_call` now applies
  exactly as `drop_result`. The variant stays so recorded decisions and judge answers still parse.
  The argument cut also hit every *reproducible read* (160 chars), not only `drop_call` (200);
  both paths are gone.
- The `taint` hook, which already runs on every `tool.call`, now receives the call's arguments
  and returns `deny` when any string carries the stub. The plugin refuses the call with a message
  that names the stub in words, never in its shape, so the model rewrites the call. This covers
  sessions resumed from transcripts compacted before the fix, whose stubs keep seeding the copy
  until they leave the context.
- factrail ADR-001 carries the amendment; `docs/protocol.md` documents `input` and `deny`.

Activation requires the host image rebuild. The pin is now factrail 0.1.2 (`af23eca6`, at
`04321ea4d`), which adds the scan below and changes nothing else; the binary's store path then reads
`factrail-0.1.2`. Until then the running image has 0.1.0 (`d270a0a1`).

**Workaround until the rebuild.** Keep tool inputs short; build long files line by line; start a fresh
session for long-form writing once history is mostly stubs.

**Acceptance for closing this finding.** `factrail stubs --since <first boot on 0.1.2> --check`
(`crates/factrail-eval/src/stubs.rs`) passes over a working week of sessions: zero broken
stubbed calls, and the stubbed count itself near zero, since 0.1.2 never writes the stub. Run
on 2026-11-09 against every transcript here it reported 406 broken calls before the fix and
none after 15:00 UTC. (It counts slightly fewer than the scratchpad script's 443: it requires
the full stub shape where the script also matched a bare `…[` digit prefix in results.)
Re-verified 2026-11-09 at `9ae202a8a`: `lib/factrail.nix` moves to factrail 0.1.1 `cd40f2f5` (rev,
NAR hash, version; the lockfile is renamed and changes only in the workspace members' versions).
The decision, activation keys and store migration are unchanged; the reduction rails lose only
the argument cut described in the finding above. The other governed-path change since
`3beca506c` is `schema/agentbox.toml.schema.json` gaining the `statcraft` feature key
(`1ad45e303`), which does not touch this record.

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

## Re-verification — 2026-10-02 at caab741c6 (factrail landing anchor)

Anchored to the landing of ADR-2121 (`b7fc2b0e5`, wording follow-up `caab741c6`). Every governed path above is as verified in ADR-2121's Verification section; nothing else changed. Image build, boot and the residency soak remain unverified (`activation_status: staged`).

## Context

ADR-2093 replaced the compaction summary with Jev decisions through a vendored copy of
`tamaratran/fast-jev-compaction`, which *deletes* every call Jev lets go. Since then
`deadczarvc-labs/jev-factkeep-compaction` and `deadczarvc/hermes-jev-compaction` (both MIT)
published fact rails: reduce instead of delete, keep each result's fact lines, save the full
output. On their blind held-out test the rails kept 50 of 50 pre-registered facts against 4 of
50 for upstream, at the cost of keeping ≈45–50% of tokens instead of 7–10%. Locally,
`min_reduction_ratio = 0.55` papered over the re-arm problem with an estimate that ignored the
fixed system/tool prefix. The estate's rule is Rust for glue and evaluators, and a reusable
port becomes a published crate.

## Decision

ADR-2093's policy (Jev judgement, verbatim, email fenced out, a switch) stands. This record
replaces how it is implemented and the parts of it listed here.

1. **factrail is the implementation.** `DreamLab-AI/factrail` (public, MIT OR Apache-2.0,
   NOTICE credits the three MIT sources) re-implements the judge flow, the fact rails and
   Hermes's pooled fact budget, metadata egress and windowed state in Rust, with a thin
   TypeScript function-hook shim that delegates every decision to the binary over a
   versioned stdin/stdout protocol (factrail `docs/protocol.md`). The vendored
   `config/claude-plugins/jev-compaction` and its two test files are deleted.
2. **One pinned commit, baked.** `lib/factrail.nix` builds the factrail workspace at a full
   40-character `rev` (fetch `hash` pinned, lockfile vendored as
   `lib/lockfiles/factrail-<rev8>.Cargo.lock`, the whole workspace's tests run in the
   build). `flake.nix`, gated on `[features.jev_compaction].enabled`, links the binary at
   `/opt/agentbox/bin/factrail` and bakes the shim into the `agentbox` directory marketplace
   as `config/claude-plugins/factrail`, so shim and binary never disagree on the protocol.
   The plugin's `binary` option is the stable `/opt` path, never a store path.
3. **The gate keeps its name and its fence.** `[features.jev_compaction]` stays the gate
   (E074, W072, the catalogue id unchanged). Its `apply_class` becomes `rebuild`: the binary
   is part of the image. The email taint fence fences the same class and stays sticky per
   session. What a fenced session *gets* changes: on a cloud judge it is compacted by local
   fact rails (`fallback = "rules"`: no model, no network) instead of the built-in summary;
   on a declared-local judge it is judged and reported `ok-local`, as ADR-2094 specifies.
4. **The sticky taint survives the change of plugin.** Claude Code keys a plugin's store by
   `sha256("<name>@<marketplace>")`, so factrail starts with an empty one. At boot, before
   install, `scripts/factrail-store-migrate.mjs` merges every tainted `taint:<session>`
   record and the switch position from jev-compaction's store into factrail's (taint only
   widens; factrail's own switch is never overwritten), then renames the old file
   `.migrated`. It refuses, leaving both files untouched, when either store is unreadable,
   and says so in the boot log.
5. **`min_reduction_ratio` is retired.** factrail sizes the cut from the real context: it
   aims at 5/6 of the trigger with the fixed prefix counted, reduces result by result
   cheapest facts first, and evicts the oldest outputs (saved first) to get under the
   trigger. Only when even eviction cannot reach the trigger does `fallback` apply. The
   schema rejects the key.
6. **New manifest keys**, projected as userConfig: `egress` (`full` | `metadata`),
   `fallback` (`rules` | `summary`), `compaction_timeout_ms`, `save_full_outputs`,
   `record_decisions`. Every projected pair is checked against the userConfig the baked
   plugin declares; an undeclared key is skipped with a log line instead of failing the
   install. An empty manifest value is not projected, so the plugin's default holds.
7. **Egress does not widen.** The judge sees text, tool inputs (capped, or only their shape
   under `egress = "metadata"`) and `ok|error, N chars` for each result, never result
   contents, as ADR-2093 states. Saved outputs and the decision log stay on the machine
   (`~/.cache/factrail/outputs`, `~/.local/share/factrail/decisions`, mode 0600), and the
   decision log is never written for a tainted session.
8. **The retired plugin is removed wherever it is found**, whatever the gate, because two
   compaction plugins on one `session.compact` chain would both act.

## Consequences

- Compaction keeps facts it used to delete, and anything reduced is one `Read` away in a
  saved file. The cost is residency: more context survives each compaction. ADR-2093's
  $14–18 per busy agent-hour was measured for the deleting plugin and does not describe
  this one. **Activation condition:** `activation_status` moves to `live` only after a soak
  that records compactions per hour, post-compaction context size and cache-read spend
  against the 2026-10-01 baseline (42 compactions, median 84k after), plus the binary's
  per-call latency (the shim starts it on every tool call for the taint check, capped at
  5 s).
- Email-tainted sessions stop losing compaction quality: they get local fact rails instead
  of the summary, with nothing sent.
- The switch is `/factrail on|off|status`; `/jev-compact` is gone. Its stored position is
  carried over.
- A factrail change reaches the image only through a `rev` bump in `lib/factrail.nix`
  (hash and lockfile with it). That is the review point for every change to compaction.
- Recorded decisions are the training and evaluation data for a local judge
  (factrail `dataset`, `eval --gate`). Training on Jev's outputs waits on TypeSafe's terms
  and is not part of this decision.
- Publishing factrail's reusable crates to crates.io follows the soak, so the published API
  is one that has run live.

## Verification

At the working tree staged on `68270e953` (before the landing commit and before any rebuild):

- **Pin:** the fetch `hash` was computed as the NAR sha256 of the GitHub tarball for `rev`
  by a serialiser that first reproduced `lib/sidestr-agent.nix`'s pinned hash exactly; the
  vendored lockfile is `git show <rev>:Cargo.lock`. The baked paths (`plugin/.claude-plugin`,
  `plugin/hooks/{hooks.json,factrail.ts,protocol.ts}`, `plugin/README.md`, the licence files
  and NOTICE) exist at `rev`. The dependency graph has no git sources and no OpenSSL (rustls
  on ring). factrail CI at `rev` is green, including a Rust 1.85 job.
- **factrail itself at `rev`:** 191 Rust tests (unit, integration, doc, and end-to-end hook
  protocol tests against the built binary), clippy and rustdoc with warnings as errors, fmt;
  the shim's 50 engine tests, `tsc`, and `claude plugin validate --strict`.
- **Wire compatibility with the façade (ADR-2094):** a request captured from
  `factrail compact --judge systemone` parses and validates with
  `system_one_core::wire::Request::parse` (8 Noul questions), and factrail reads answers as
  `answers[name].noul`, the façade's serialisation of `Answer::Noul`.
- **Store migration:** `node --test tests/config/factrail-store-migrate.test.mjs` → 9
  passed, including that the store name scheme reproduces the two store files on disk. A
  dry run on a copy of the live store carried all 16 tainted sessions.
- **Projection:** `bash tests/config/factrail-projection.test.sh` → 8 passed, including
  that every key the entrypoint projects is declared by the plugin at `rev`.
  `tests/config/jev-config-stamp.test.sh` and `tests/config/boot-projection-contract.test.sh`
  → pass; `bash -n config/entrypoint-unified.sh` → clean.
- **Manifest:** `node scripts/agentbox-config-validate.js agentbox.toml` → valid, the same
  five advisory warnings as before; copies with `min_reduction_ratio`, `egress = "loud"`, or
  `taint_tools` without the email prefix → E016, E016, E074.
  `node scripts/ci/check-manifest-catalogue.js` → pass.
- **Ledger rule:** this record lands `accepted` with its implementation, so it adds nothing
  to the `proposed` backlog; `scripts/adr-ratchet.sh` counts only records added undecided
  (`tests/config/adr-ratchet.test.sh` → 6 passed).
- **Not yet verified:** the image built and booted with the plugin installed, and a live
  `/factrail status` in a fresh session. `activation_status: staged` until then, and `live`
  only after the soak above. `verified_commit` is re-anchored to the landing commit in the
  commit that follows it.

## Re-verification — 2026-10-02 (`a48ea407a24185f7a4f654a35e66805778acbec8`)

Tripped by ADR-2078 (pods signer signs as the sovereign identity). `config/entrypoint-unified.sh` changes only in Phase 3: an `AGENTBOX_IDENTITY_ROOT` default export before `nostr-pod-bridge bootstrap`, and a chown to devuser plus chmod 0600 of the bootstrap identity file after it (ADR-2078). It touches no section, key or phase this record governs, and the decision holds unchanged.
Re-verified by `git diff f63760e19..a48ea407a -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-10-02 (`f7465412de3d0d7a25fc1b6b2c8a72775490616d`)

Tripped by the `sidestr:dreamlab-txbt4` seal. `schema/agentbox.toml.schema.json` adds the `dreamlab-txbt4` object under `sidechain`. No other property changed. No `[features.jev_compaction]` or factrail schema property changed. **Decision unaffected.** `verified_commit` moves to the seal commit. Gates at that commit:

- the manifest validator is valid;
- `check-manifest-catalogue` passes;
- `tests/config/sidechain-genesis.test.sh` passes 7/7 and `sidechain-producer-gates.test.sh` 7/7.

## Re-verification — 2026-10-02 (`6db0ffc8df1e708047c210353f730d1f0427553d`)

Tripped by ADR-2097 (the sidestr payment rail). `schema/agentbox.toml.schema.json` gains `payments.properties.sidestr` only. Nothing this record governs is touched, and the decision holds unchanged.
Re-verified by `git diff f7465412d..6db0ffc8d -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-10-02 (`e020264b54c6872ca98995c1adda18b8451a39af`)

Tripped by ADR-2097 (the rail keyed by chain). `schema/agentbox.toml.schema.json` changes only `payments.properties.sidestr` (`producer_url` optional, `mirror_url` added). Nothing else this record governs is touched, and the decision holds unchanged.
Re-verified by `git diff 6db0ffc8d..e020264b54c6872ca98995c1adda18b8451a39af -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-10-03 (`055c06ff69b2f53bf38a67d254c048bb03599fc8`)

Tripped by custody X-1 step 1 (W0 `custody/w0-bypasses` and W1 `custody/w1-role-accounts`). `config/entrypoint-unified.sh` changed only as follows. W0: the root boot `PATH` is store-only, the workspace cargo bin is appended for devuser shells only, Stage B is one-shot and the Docker socket is gated. W1: the role-custody lib is sourced, and the `/run/secrets` and supervisor-config steps are gated on `[security].role_isolation`; flag-off statements are verbatim (ADR-2122). The schema gains only `security.role_isolation`. The factrail projection and `[features.jev_compaction]` are untouched. The decision holds.
Re-verified by `git diff 0919dc39a..055c06ff6 -- <verified_paths>`. No re-implementation was needed. The image is unverified until the owner's rebuild.

## Re-verification — 2026-10-03 (`275e12356319a9630846656580d497d53de3d38c`)

Tripped by custody X-1 step 1, W2 (`custody/w2-env-scrub`: `0965a9c8c`, `042115499`, `275e12356`; bypass 3, ROLE secrets out of PID 1's environment). `config/entrypoint-unified.sh` gains the W2 role-env block (`_AB_ROLE_ENV_VARS`, `_ab_role_env_capture` before the identity bootstrap, `_ab_role_env_scrub` on the line before `exec supervisord`, `_ab_role_key_file_own` in Phase 5c). Every function returns at its first line unless `[security].role_isolation` is on, so the flag-off boot is unchanged (RC-X1-06 compares the environment handed to supervisord byte for byte). The decision holds.
Re-verified by `git diff 055c06ff6..275e12356 -- <verified_paths>`. No re-implementation was needed. The image is unverified until the owner's rebuild.

## Re-verification — 2026-10-03 (`3b54129631067277f6363309b01cce485faa027a`, custody integration head)

Tripped by the custody integration (`custody/integration`: W0, W1, W5, W3, W7a, W8, W2, W9 and
the integration resolutions, ADR-2122). Since `275e12356` the governed paths changed as follows. `config/entrypoint-unified.sh` changed in a comment and a log line (the config's new name, `760ed01e4`). W2's role-env capture now runs `mkdir -p` on the secrets root and `mkdir -m 0700` on the role dir (`3b5412963`). That fixes shellcheck SC2174 and behaves the same. Both changes are reached only with the flag on.
factrail's pin and Jev compaction's wiring are untouched. The decision holds. Re-verified by `git log 275e12356..3b5412963 -- <verified_paths>`
and the integration gates. Nix was not evaluated in this container; the image is unverified
until the owner's rebuild.

## Re-verification — 2026-10-03 (`dc91e092ab646b4a825805b8229602ac8b15bad3`, custody W10)

Tripped by the W10 gap fixes on `custody/integration`. `config/entrypoint-unified.sh` (`dc91e092a`) gains `_ab_devuser_privilege_check` and its call after the docker-socket check; it reads files only and is a no-op with `[security].role_isolation` off. Nothing this record governs changes meaning. The decision holds. Re-verified by `git log 3b5412963..dc91e092a -- <verified_paths>`. Nix was not evaluated in this container.

## Re-verification — 2026-10-03 (`f93586b9e52fda0d0b367881e2d2ff3014509faf`, custody W2b/W4)

Tripped by `f93586b9e` (custody W2b and W4: the at-rest migrate/revert and the sidechain state move). `config/entrypoint-unified.sh` changes only in three custody blocks (ADR-2122, design 3.2). (1) A new at-rest step before Phase 3: `ab_custody_migrate` when `[security].role_isolation` is on, otherwise `ab_custody_revert`, which changes nothing on a volume that was never migrated (`tests/config/role-custody-migrate.test.sh` shows the stat set, ctime included, byte-identical). (2) Under the flag only, the volume-root chown loop skips `/var/lib/agentbox/secrets`. (3) After the identity bootstrap, the identity file goes to ab-identity 0400 under the flag; with the flag off, the devuser 0600 statements are unchanged. The factrail projection and `[features.jev_compaction]` are untouched. The decision holds. Re-verified by `git log dc91e092a..f93586b9e -- <verified_paths>`.

### Re-verification — 2026-10-03 (poker house seat, PR #14)

`f93586b9e..b41d9486c`: the schema declares the closed `[poker_citizen]` object (`b41d9486c`). Nothing this record governs (ADR-2121 — Implement Jev compaction with factrail — fact rails in Rust, baked at a pinned commit) reads the new table or program. The decision holds. Re-verified by `git log f93586b9e..b41d9486c -- <verified_paths>`.

### Re-verification — 2026-10-03 (ruflo 3.51.1, Claude Code 2.1.288)

`b41d9486c..daba195e5`: `lib/claude-code-binary.nix` moves Claude Code 2.1.285 → 2.1.288 (`c23592687`); both per-arch hashes equal Anthropic's 2.1.288 manifest checksums. The factrail plugin baked at the pinned rev (`share/factrail/plugin`) passes `claude plugin validate --strict` under the 2.1.288 binary with the hook surface it reports under 2.1.285, unchanged: session.start, tool.call, skill.prompt, command.run, session.compact, turn.start, turn.complete; calls include `$.session.compact` and `$.command.register`. Nothing this record governs (ADR-2121 — Implement Jev compaction with factrail — fact rails in Rust, baked at a pinned commit) changes meaning. The decision holds. Re-verified by `git log b41d9486c..daba195e5 -- <verified_paths>`. Nix was not evaluated here; the image is unverified until the host rebuild.

### Re-verification and note — 2026-10-03 (ruflo mods join the `agentbox` marketplace, `451823ca8`)

`daba195e5..451823ca8`: the `agentbox` directory marketplace this record introduced for factrail now also carries ruflo-console, ruflo-mods and ruflo-swarm. These are ruflo's function-hook mods, baked from the ruflo v3.51.1 tag (flake input `rufloConsole`, `09a1cb0`) behind `[toolchains].ruflo_console`, default off, rebuild-class. Three consequences for this record:

1. **Shared marketplace.** Factrail's gate-off branch removed the whole `agentbox` marketplace. It now does so only when `[toolchains].ruflo_console` is also off, and the ruflo block registers the marketplace itself when on. `marketplace.json` lists the three mods beside factrail. `scripts/bake-ruflo-console.sh` fails the build if a baked `plugin.json` version differs from the catalogue.
2. **Shared function-hook switch.** `CLAUDE_CODE_ENABLE_FUNCTION_HOOKS` is set when either gate is on and cleared only when both are off.
3. **A second registration pattern in one marketplace.** Factrail is still installed with `claude plugin install` into the persistent cache, with the content-digest and config-stamp reinstall. The ruflo mods follow the codex-plugin-cc pattern instead: `scripts/ruflo-console-project.mjs` registers them in `installed_plugins.json` at their stable `/opt/agentbox/config/claude-plugins/<name>` paths, so no cache copy can go stale. It rewrites a wrong path or version every boot, writes `pluginConfigs` cli=`ruflo` (the baked bin; upstream's npx-offline default fails ENOTCACHED on a fresh npm cache), and removes the three ids when the gate is off.

The schema and entrypoint diffs are otherwise limited to the new gate. Factrail's pin, projection and userConfig keys are unchanged (`tests/config/factrail-projection.test.sh` passes). The three new files join `verified_paths`. The decision holds. Re-verified by `git log daba195e5..451823ca8 -- <verified_paths>`. Nix was not evaluated in this container (no `nix` binary); the image is unverified until the owner's rebuild.

### Re-verification — 2026-10-03 (ruflo memory governed, 1fc26c786)

`451823ca8..1fc26c786` (nothing in the governed paths moved before `09e6271e9`): `scripts/ruflo-console-project.mjs` (`2df10dc94`) replaces the `import.meta.url === file://argv[1]` main guard with a realpath comparison, so the projector runs when invoked through the image's symlinked path (before, the comparison failed through the symlink and the boot projection did nothing); `tests/config/ruflo-console.test.mjs` adds that symlink case and now asserts `[toolchains].ruflo_console = true` because `a2ffa05eb` set it on in the shipped manifest; `schema/agentbox.toml.schema.json` declares `faucet_units`/`faucet_sats`, `peg_script`, the `[poker_citizen.<name>]` sub-objects and `[poker_coach]` (`bde96a334`, `a2ffa05eb`, `18a85577c`). `config/entrypoint-unified.sh` changes in one place (`012bf98f5`): three exports in the runtime-env block after `RUFLO_DAEMON_AI_WORKERS` — `RUFLO_DAEMON_AUTOSTART` (default `0`), `CLAUDE_FLOW_DISABLE_BRIDGE` (default `1`) and `CLAUDE_FLOW_MEMORY_PATH` (default `/home/devuser/.cache/ruflo/memory`), each `${X:-default}` so an operator export wins (ADR-2123). `lib/factrail.nix`, the lockfile, `lib/claude-code-binary.nix`, `marketplace.json`, the store-migrate script and both factrail tests did not move. The decision — factrail implements Jev compaction, in Rust, at a pinned commit — is not affected: the pin, the shim and the projection are unchanged. One dated statement in the `451823ca8` note moves: `ruflo_console` is no longer "default off" in the shipped manifest, so in the running configuration factrail's gate-off branch does not remove the `agentbox` marketplace (consequence 1 of that note) because the console gate holds it. `tests/config/ruflo-console.test.mjs` passes 15/15 at HEAD. Re-verified by `git diff 451823ca8..1fc26c786 -- <verified_paths>`.

### Re-verification — 2026-10-03 (runtime-env path escape, 34f5e4254)

`1fc26c786..34f5e4254`: `config/entrypoint-unified.sh` changes one line in the runtime-env heredoc — `CLAUDE_FLOW_MEMORY_PATH` is escaped so it resolves in the sourcing shell (`$HOME/.cache/ruflo/memory`) instead of as a root-side `/home/devuser` literal (RC-X1-01, `34f5e4254`). No path, gate, projection or program this record governs changed. Nothing this record decides changed.

## Re-verification — 2026-10-07 at cca7ea3b151be3ea44907581d40271c714b07dd0

Since `34f5e4254`, `lib/claude-code-binary.nix` and `schema/agentbox.toml.schema.json` changed among the governed paths. Every other governed path has no diff:
- `lib/factrail.nix` is still at rev `57ac25b59d4b5975bbed1f066eb6ec294b38116a`, and its lockfile is unchanged.
- `config/entrypoint-unified.sh`, `marketplace.json` and the store-migrate script are unchanged.
- The ruflo-console files and the three factrail and ruflo tests are unchanged.

`9415186f3` moves Claude Code from 2.1.288 to 2.1.291 with new per-arch hashes. That falls under this record's review trigger (a Claude Code function-hook API change), so it was checked. `claude plugin validate --strict` on the baked factrail plugin under the 2.1.291 binary passes. It reports the same hook surface recorded at 2.1.288: session.start, tool.call, skill.prompt, command.run, session.compact, turn.start and turn.complete, with calls including `$.session.compact` and `$.command.register`. One stale code comment came with the bump: the header in `lib/claude-code-binary.nix` still read "2.1.289" above `claudeCodeVersion = "2.1.291"`. `d39db5131` corrects it to 2.1.291, built 2026-10-06T02:41:25Z per the release manifest, and changes nothing else; the stamp moves to that commit. The schema gains only `sovereign_mesh.forum_governance` (`afc8a0ed6`, ADR-2109) and the top-level `diagram_review` object (`cc5f5dcc0`, `2bc789d33`, `09a024b12`, ADR-2131). No `[features.jev_compaction]` property changed. The decision holds.

## Re-verification — 2026-10-13 at `044f1d689`

The decision holds. Every claim below was checked against the code, and the tripped hunks are unrelated to it.

Claims checked:

- factrail pinned at one 40-char rev in lib/factrail.nix with vendored lockfile lib/lockfiles/factrail-<rev8>.Cargo.lock
- flake.nix gates factrail binary at /opt/agentbox/bin/factrail and shim in config/claude-plugins/factrail on [features.jev_compaction].enabled
- schema is closed and rejects min_reduction_ratio; new keys egress/fallback/compaction_timeout_ms/save_full_outputs/record_decisions exist
- entrypoint projects those userConfig keys, filtered against plugin-declared keys; empty value not projected
- retired jev-compaction plugin removed whatever the gate
- plugin 'binary' option is the stable /opt path
- marketplace shared with ruflo mods; bake-ruflo-console checks versions against marketplace.json
- named tests pass

Evidence:

- lib/factrail.nix:36 rev = 57ac25b59d4b…; hash line 42; lockfile lib/lockfiles/factrail-57ac25b5.Cargo.lock exists; lib/factrail.nix not in the diff
- flake.nix:1819-1820,2049-2051,2115-2119 → factrailPkg gated by jevCompactionOn, /opt/agentbox/bin/factrail link, plugin copy
- schema at 218dc12c3: features.jev_compaction additionalProperties=false, properties include egress, fallback, compaction_timeout_ms, save_full_outputs, record_decisions and NO min_reduction_ratio
- entrypoint:2833 _jc_project "binary=$_JC_BIN" (/opt/agentbox/bin/factrail); 2846-2850 projection of the five new keys; 2790-2797 retired-plugin uninstall unconditional on gate
- hunks: marketplace.json adds a jev-checkpoints entry only; schema adds vault.loom_sync/loom_url/loom_host, ruvector_external flags, system_one, features.jev_checkpoints; entrypoint adds ADR-2140/2139/2135 blocks; claude-code-binary.nix bump; bake-ruflo-console.sh adds routeTasks patch (ADR-2134) on ruflo-mods only; tests adjust boundary regexes for jev-checkpoints → none touches a claim
- bash tests/config/factrail-projection.test.sh → 8 passed, 0 failed (awk boundary now ends at '# ── ADR-2135: Jev checkpoints', which exists)
- node --test tests/config/factrail-store-migrate.test.mjs → 9/9; ruflo-console.test.mjs → 17 pass, 0 fail, 1 skipped; jev-config-stamp.test.sh PASS; boot-projection-contract.test.sh 13/13
- node scripts/agentbox-config-validate.js agentbox.toml → valid, 6 advisory warnings (record said five; W076 added by ADR-2139)

Commands run: `bash tests/config/factrail-projection.test.sh; bash tests/config/jev-config-stamp.test.sh; bash tests/config/boot-projection-contract.test.sh; node --test tests/config/factrail-store-migrate.test.mjs tests/config/ruflo-console.test.mjs; node scripts/agentbox-config-validate.js agentbox.toml; node scripts/ci/check-manifest-catalogue.js`

Not checked, and notes: Two point-in-time statements in the Verification section have drifted but are not decision claims: (1) 'check-manifest-catalogue → pass' now FAILS (rc=1) on 7 uncatalogued booleans belonging to other ADRs (integrations.ruvector_external.reader_role/hba_scram [ADR-2133], system_one.backends.*.local [ADR-2139], diagram_review.weekly_window); jev_compaction/jev_checkpoints keys are not among them. (2) validator now reports six advisory warnings, not five. Worth flagging to the owners of 2133/2139 rather than amending this ADR. Image build/boot unverified (staged).

Checked at `218dc12c3` by reading each claim against the code, not by the staleness diff alone. Stamped at `044f1d689`, which adds only the gate fixes in `config/custody/env-classes.json`, the `check-manifest-catalogue` baseline, `services/agentbox-vex`'s README and licence notice, a stale `agentbox.toml` comment, a stale `paths` example in the ontology-augment docs, and the grounding test's stub.

**Re-verified 2026-10-16 at `efa293b8799b`.** The only change to a governed path is the sidecar-first Blender work (ADR-2142): `agentbox.toml` gains `[skills.spatial_and_3d].blender_local = false`; `flake.nix` narrows one `lib.optionals` condition (`wrapGpuBin pkgs.blender` now needs `blender && blender_local`), adds one `ENABLE_BLENDER_LOCAL` env line and reworks a comment; `schema/agentbox.toml.schema.json` gains the `blender_local` boolean; `management-api/lib/system-manifest.js` gains a `blender-local` catalogue entry and a corrected `blender-mcp` summary. Only the unrelated spatial schema property is added; factrail and the Jev compaction wiring are untouched. The decision holds. Re-verified by `git diff <previous verified_commit>..efa293b8799b -- <verified_paths>`; no re-implementation was needed.

**Re-verified 2026-10-17 at `e8d59c23c`.** The only change on a governed path since the previous verification is the flat-vault pages default (agentbox `a2c6d5520`, ADR-2028 amendment; Ontomark ADR-OM-007): `[vault].pages = "."` in `agentbox.toml` and the default manifest, the schema default and description for that key, the entrypoint deriving `VAULT_PAGES`/`VAULT_WORKING_PAGES` from it, and the ontology skills' corpus-verb names (`ontomark find|retrieve|tree`). None of it touches this record's decision. Re-verified by `git diff efa293b87..e8d59c23c -- <verified_paths>`; no re-implementation was needed.

Re-verified 2026-10-17 against `f33c4fc030d199ce957f7ba274d428bc6475c159`: the governed-path delta from the flat-vault amendment is the DeepSeek model/default and MCP metadata refresh plus ownership reconciliation for the OpenCode state directory. The reviewed change preserves this record’s capability, identity, memory, vault and isolation invariants; status axes are unchanged.

Re-verified 2026-10-19 at `dfe78f0766e52ae6cfbae32c395e22c9590d6785`: Reviewed governed-path changes: the flake only repins the vault source; the entrypoint delta corrects the role-isolation class comment; the catalogue makes the baked privilege change rebuild-class. No ingress, retrieval geometry, capability gate, image-delivery or subsystem runtime configuration is changed by those deltas. Existing implementation and activation statuses are retained.

Re-verified 2026-10-19 at `52183d76fde866ab1f05aea524aeea33d8573c3f`: The reviewed flake delta adds the local-cuda-gated stable nvcc link, and the entrypoint/catalogue propagate and describe its scoped host compiler. Backend and wrapper gates pass (23 and 21 assertions); no ingress, role isolation, durable adapter, retrieval or subsystem gate is changed. Image evidence will be regenerated for the new layer closure. Existing status axes are retained.

Re-verified 2026-10-19 at `3acd4fa08f06e2c4543debd46f0ce51605033d3e`: the reviewed delta adds the collaboration and welfare floor (ADR-2144) — one new manifest key `[claude_code].floor`, a floor block and managed-path projection in the entrypoint's instructions and Codex-append sections, two `instructions-project` flags in `agentbox-manifest`, and `config/hooks/decline-recorder.cjs`. No ingress, role isolation, durable adapter, retrieval, skill-routing or compaction mechanism this record governs is changed; its gates pass unchanged. Existing status axes are retained.

Re-verified 2026-10-20 at `653b8b6387470eaa3be6c20e6dbd2208e538a985`: reviewed the merged activity-sink registration in the root entrypoint and profile projector, its default-off manifest gate, schema and boot-class catalogue entry. The hook remains inactive; no sink URL, token or new prompt egress is configured. The independent managed floor remains on. Claude Code 2.1.304 and Codex 0.163.0 change pinned CLI resources, not the Jev/factrail hook protocol; their existing replay mechanisms are unchanged. Activity-sink and hook-registration tests pass (50), the Rust projector suite passes (196), manifest validation and all 95 catalogue gates pass, and the generated egress register is in sync. No changed ingress binding, mount, role isolation, retrieval geometry or adapter dispatch. Build and activation checks remain pending. Existing status axes are retained.


## Re-verification — 2026-10-21

Ruflo console/mods/swarm versions match the v3.57.0 source; the routeTasks-off patch retains the upstream advisory continuation. All 18 plugin bake/registration tests pass against the real pinned tree. Factrail and Jev entries are unchanged. Manifest validation, the 95 catalogue gates, 45 agent-reconciliation checks and 25 role-supervisor checks pass. This is source verification; image activation and live checks remain separate deployment evidence.

Re-verified 2026-10-23 at `951ada931e235ad45b61b2bef90b7e5c76f8d76c`: `git diff --stat 16139219..HEAD` over the governed paths shows changes only in `marketplace.json`, `lib/claude-code-binary.nix` (2.1.306 to 2.1.309), `scripts/bake-ruflo-console.sh` (a comment) and `tests/config/ruflo-console.test.mjs`; the factrail, entrypoint, schema, lockfile and store-migrate paths have no diff. In a detached worktree at HEAD, `node --test tests/config/ruflo-console.test.mjs` gives 17 pass, 0 fail, 1 skipped, and `HEAD:marketplace.json` still lists factrail 0.1.0 beside ruflo-console 0.45.0, ruflo-mods 0.6.2 and ruflo-swarm 0.3.7. **Correction to the 2026-10-21 note above:** its sentence "versions match the v3.57.0 source" is no longer true. The `rufloConsole` input is now pinned to the 3.60.0 release-branch commit `856de8f3` (`flake.nix:68`, `flake.lock`) while `rufloPkg` stays at 3.57.0 (`flake.nix:519`), a deliberate and documented split until 3.60 npm artefacts publish. This record never claims plugin and runtime share a version; the local immutable `ruflo` bin remains mandatory and npx forbidden. Revisit when both pins are aligned.


Re-verified 2026-10-29 at `00039efb1e4a70402df86ad19cf76894fe3b9a8f` for ADR-2155. Reviewed the typed-decision activation diff against this record: the changed manifest, bootstrap, catalogue or source-pin hunks do not alter its governing boundary. Existing status axes and runtime evidence limits are retained. No image or service activation is claimed.


Security follow-up re-verified 2026-10-29 at `7d8c3b2dfe165f4ab3f8a5e4f62b8294ea7b155d`: the changed hunks drop privilege before workspace credential writes, replace credentials atomically, reject typed-decision redirects and retain the timeout through response parsing. The stalled-body, planted-symlink and HTTP307 regressions pass. These strengthen the existing boundaries; status axes and activation limits are unchanged. The original Deepsec report remains BLOCK with a separate remediation receipt, not a claimed clean rescan.

Re-verified 2026-10-29 at `6ceb22489`: factrail `d270a0a1` keeps the implementation this record
describes and adds judge provenance: `JudgeInfo` gains an optional `backend` (serde default, so
older decision logs still read) and records the model the response reports rather than the
configured one; `/factrail status` reads the proxy's `/health` with a 2 s fail-open timeout and
never probes the vendor cloud. `Answered` and `JudgeInfo` gain public fields, a semver-minor
break for any external struct-literal user. 209 tests and clippy -D warnings pass on the merged
tree. Not checked: an image build of the new pin.

Re-verified 2026-10-30 at `cd3a29899`: the delta in schema/agentbox.toml.schema.json is [system_one] only (new `network` and `local_only` properties; `bind` admits 0.0.0.0/RFC 1918); management-api/lib/system-manifest.js gains one entry, `system-one-network`; scripts/agentbox-config-validate.js changes only the [system_one] E080 bind rule. This record's sections are untouched.

Re-verified 2026-10-30 at d0e9ca786: the only change to the governed paths is the new `[system_one].skill_list_at_least` key and its schema property (router runner-up listing, ADR-2091); no section this record governs changed.

Re-verified 2026-10-31 at `b65c3d4ed`. Governed paths changed: `config/entrypoint-unified.sh`: the `ONTOLOGY_PAGES_DIR` / `AGENTBOX_VAULT_LEGACY_PATHS` override tier is removed (ADR-2028 re-verification), `ONTO_PAGES` reads `VAULT_PAGES`, and the Phase 5d skip line says "[vault] liveness gate" (`7aa9365d4`); `schema/agentbox.toml.schema.json`: the `[vault].working` description says pages sit at the working root (`f4beec643`). No section this record governs changed; the decision holds. Re-verified by `git diff d0e9ca786..b65c3d4ed -- <verified_paths>`; no re-implementation was needed. The image carries it at the next rebuild.

Re-verified 2026-10-31 at `97f298db5`: the only delta on this record's governed paths since the previous verification is the sprint-W7 additive work (ADR-2139 Decision 5 `state_budget_tokens`; ADR-2090 `bypass_projects`): new optional keys that default to today's behaviour, in config/entrypoint-unified.sh, schema/agentbox.toml.schema.json. The plugin-config projection gains `stateBudgetTokens` only when the active backend declares `state_budget_tokens` (ADR-2139 Decision 5); factrail ignores an undeclared key with a logged line. Shipped `typesafe` is undeclared, so factrail's userConfig is unchanged. Re-verified by `git diff 753788564..97f298db5 -- <governed paths>`; status axes unchanged.

## Re-verification — 2026-10-31 (`1e41b64b624af97cf49771d08da82fbf3743acbd`)

Tripped by the W8 ADR-sprint changes. Governed-path delta since `753788564`: `schema/agentbox.toml.schema.json` widens the `model_routing.routes` host pattern to `claude|codex|loom|zai` and adds those four keys (ADR-2130). No key, table or code path this record decides is touched, so the decision and status axes are unchanged. Judged from the diff (re-runnable: `git diff 753788564..1e41b64b6 -- lib/factrail.nix lib/lockfiles/factrail-57ac25b5.Cargo.lock lib/claude-code-binary.nix config/entrypoint-unified.sh config/claude-plugins/.claude-plugin/marketplace.json scripts/factrail-store-migrate.mjs tests/config/factrail-store-migrate.test.mjs tests/config/factrail-projection.test.sh schema/agentbox.toml.schema.json scripts/bake-ruflo-console.sh scripts/ruflo-console-project.mjs tests/config/ruflo-console.test.mjs`; re-run at integration and the summary above matches it), not by re-running this record's own acceptance checks.

Re-verified 2026-10-31 at `2f15c531b02b8f8393d68d29ce3491712bdd862c` (W7 and W8 integration, `adr-sprint/w78`). Governed-path delta since `97f298db5`: `config/entrypoint-unified.sh`: one line, the `system-one-project --format json` call no longer discards stderr, so a refused slot's reason reaches the boot log (zero bytes on the shipped manifest, checked; the call is still `|| true`, so boot behaviour is unchanged); `schema/agentbox.toml.schema.json`: the `model_routing.routes` host pattern widened to `claude|codex|loom|zai` with four route keys (ADR-2130), and the `bypass_projects` item pattern forbidding `[` and `]` with its description scoped to skill routing (ADR-2090). Read from the diff and checked against the merged tree's gates (cargo, jest, validator); nothing it changes is a key, table or code path this record decides, so the decision and status axes are unchanged. Re-run: `git diff 97f298db5..2f15c531b -- config/entrypoint-unified.sh schema/agentbox.toml.schema.json`.

## Re-verification — 2026-11-01 (ADR-2164 amendment)

Governed path `config/entrypoint-unified.sh` changed since `2f15c531b`: two hunks (`git diff 2f15c531b..e1893e236 -- config/entrypoint-unified.sh`), both inside the trajectory-recorder hook registration block (its comment, the removed `TRAJ_CONNINFO` input, the `pfx` prefix and the command join), which stops inlining the database conninfo and the learning gates into the registered command. Nothing else in the file changed in that range. This record's claims do not concern that block (matches for trajectory/TRAJ_/RUVECTOR_PG_CONNINFO in it: 0, none about the registration). Decision unchanged; `verified_commit` bumped.

## Re-verification — 2026-11-01 (`cc949bb79`)

Governed-path delta since `e1893e236` is the RuVector Postgres credential custody change (ADR-2164 amendment 2), nothing else:

- `config/entrypoint-unified.sh`: adds `_ab_pg_credential_prepare` and the credential-scrub block, replaces every `RUVECTOR_PG_CONNINFO` site (`.mcp.json`, Codex, ingest command line, runtime-env export, routing-label hook command) with the parts and the password-file path, and removes the claude-flow template copy.

Nothing this record decides is changed; its status axes are unchanged. Re-run: `git diff e1893e236..cc949bb79 -- config/entrypoint-unified.sh`.

Re-stamped again at `09067b095`: the one further change to `config/entrypoint-unified.sh` since `cc949bb79` extends the credential-scrub block so it also walks every `mcpServers` object in Claude Code's per-user state (`~/.claude/.claude.json`, `~/.claude.json`), where the resolved MCP config is cached. Nothing this record decides is changed. Re-run: `git diff cc949bb79..09067b095 -- config/entrypoint-unified.sh`.

## Re-verification — 2026-11-01 (`4f3bd5325`)

Governed-path delta since `09067b095`: `config/entrypoint-unified.sh`: the credential-scrub block (`PGSCRUB_MARKER`) now also rewrites Claude Code's backups and the `*.pre-*`/`*.bak*` snapshots of the projected config, writes atomically (sibling temp file, fsync, rename) keeping owner and mode, and scopes its text rules to RuVector's own values (ADR-2164 amendment 4). This record's decision does not concern these changes. Decision unchanged; `verified_commit` bumped. Re-run: `git diff 09067b095..4f3bd5325 -- config/entrypoint-unified.sh`.

Re-verified 2026-11-05 at `3beca506c` for ADR-2177: the only change to this record's governed paths since its last stamp is ADR-2177's additive SuperSplat hunk (a gated package set and supervisor block, one toml/schema key, a skill registration); this record's decision is unaffected.

Re-verified 2026-11-09 at `04321ea4d`: `lib/factrail.nix` moves to factrail 0.1.2 `af23eca6` (rev, NAR
hash, version; lockfile renamed, members' versions only). 0.1.2 adds the `factrail stubs`
subcommand named in the acceptance above and no engine change; the decision is unchanged.

Re-verified 2026-11-10 at `062487bec` (PR #43, `dream-review-ledger`; ADR-2190). Governed-path delta since `662848dcb`: `schema/agentbox.toml.schema.json` gains three optional string properties in the `dream_machine` object (`git_author_name`, `git_author_email`, `artefact_dir`, `:2981-2992`); no other property, type or closure in the schema changes. The factrail keys and their projection are untouched. The decision and status axes are unchanged. Re-run: `git diff 662848dcb..062487bec -- schema/agentbox.toml.schema.json`.

Re-verified 2026-11-10 at `69d4a8488` (PR #43 review fixes; ADR-2190). Governed-path delta since `062487bec`: `schema/agentbox.toml.schema.json` rewrites only the `description` strings of the three `dream_machine` keys added at `062487bec` (`git_author_name`, `git_author_email`, `artefact_dir`, `:2981-2992`): the identity becomes a fallback and the artefact directory notes the legacy-path guard; no property, type, default or closure changes. The factrail and compaction keys are untouched. The decision and status axes are unchanged. Re-run: `git diff 062487bec..69d4a8488 -- schema/agentbox.toml.schema.json`.

Re-verified 2026-11-10 at `571c0ad43` (PR #45, ADR-2191, the Bend toolchain). Governed-path delta since `69d4a8488`: `schema/agentbox.toml.schema.json` gains the boolean `toolchains.bend`. Every hunk is an addition. The change adds a gated language toolchain and no listener, published port, mount, volume, supervisor program, secret, identity, model route, vault path, registry entry or Nostr kind, and it alters no existing gate, so what this record decides is not touched. CI on that commit passed the flake evaluation on both architectures, config validation with the TUI round trip, the contract and adapter suites and the custody rehearsal. Re-run: `git diff 69d4a8488..571c0ad43 -- <verified_paths>`.

Re-verified 2026-11-11 at `237178730` (ADR-2192, ADR-2193, ADR-2194 at `04638a618`; ADR-2195 at this commit). Governed-path delta since `571c0ad43`: `config/entrypoint-unified.sh` reads `[skills.routing].scope` and, only when it is `all`, adds `AGENTBOX_SKILL_ROUTE_SCOPE=all` to the routing hook command and to `runtime-env.sh` (which also gains one comment line); `schema/agentbox.toml.schema.json` gains the `scope` enum under `skills.routing` and the `cad` and `cad_print` booleans under `skills.spatial_and_3d`. The changes add a routing scope setting, a launcher for PID 1, one Rust skill tool and a gated-off CAD feature. They add no published port, mount, volume, secret, identity, model route, vault path, registry entry or Nostr kind, and alter no existing gate, so what this record decides is not touched. Run on this commit in the container: the configuration jest suites (294 passed), `skill-lint`, `skill-count-check`, the manifest validator, the egress register check, the secret inventory, the crate licensing check, the role-isolation and runtime-contract shell tests, `python-runtime-path` and `cad-launcher`. The flake was NOT evaluated (no Nix in the container) and no image has been built from it. The decision and status axes are unchanged. Re-run: `git diff 571c0ad43..237178730 -- <verified_paths>`.

Re-verified 2026-11-11 at `924f4282a` (ADR-2196). Governed-path delta since `a09c7297b`: `config/entrypoint-unified.sh` drops the `_probe_closure` of the deleted openai-codex MCP server, which would have failed the boot under `ENABLE_CODEX`. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (124), skill-count, routing-table, the manifest validator, router and configuration jest, the corpus test (its baked-versus-repo comparison fails in-container until the next rebuild), and the agentbox-manifest and podcast-ingest cargo tests. The Nix changes are not evaluated or built. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `0ed05167b` (ADR-2196, removal of the dead `skills.browser.playwright` switch). Governed-path delta since `924f4282a`: `schema/agentbox.toml.schema.json` removes the `skills.browser.playwright` property and the `security.exceptions.playwright` block. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator, manifest catalogue, configuration jest (301), agentbox-manifest cargo tests (235), skill lint (124). The flake edits are two whole-line deletions, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `f475e0b8e` (ADR-2196, removal of the dead `skills.browser.qe_browser` switch). Governed-path delta since `0ed05167b`: `schema/agentbox.toml.schema.json` removes the `skills.browser.qe_browser` property. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator (live and default manifests), manifest catalogue, configuration jest (301), the TUI non-interactive validation (5), agentbox-manifest cargo tests (235). The flake edit is one whole-line deletion, not evaluated. The decision and status axes are unchanged.

## Scoped source check — 2026-11-16

The only change to this record's governed paths since its previous `verified_commit` is `25f751250` (the diagram-review audit leg: `[diagram_review]` keys `gemini_*` renamed `audit_*` with aliases, `producer_family` added, system-manifest and setup-seed text, a supervisor comment; ADR-2131 amendment of the same date). Checked mechanically: nothing else touched these paths in between. The change does not concern this record's decision, and its claims were not otherwise re-read. Decision and status axes are unchanged.

## Scoped SystemScape mount review — 2026-11-18

Reviewed at `de01d60a408b9eb057a3b6257aabd9f764671c94`; governed deltas: config/entrypoint-unified.sh.
The reviewed source delta is limited to the read-only SystemScape settings mount
and its boot-time link, plus the 0.4.0 package pin and exact upstream lock.
No published port, credential, identity, role or adapter authority changes.
Package tests (49), hosts-layer checks (8), actual boot-block fixture and
persistent-volume checks passed. Production mount acceptance remains separate;
this scoped review does not re-audit unrelated history or promote status axes.

## Re-verification — 2026-11-20 at `9263a39761c0c69e651e77ec1c91be33f015a1b5`

Governed delta: `config/entrypoint-unified.sh` changed in one block: the browser-gpu registration probe (~:2248) now accepts HTTP 200 or 503 from `http://browsercontainer:8931/health` instead of `curl -f` (ADR-2207 D5), a net +2 lines, so every line after ~:2248 sits two lines lower. Nothing else in the file moved. The factrail install is untouched. The Decision is unchanged and no claim of this record is falsified by the ADR-2207 sidecar refresh. Commands run: `git diff de01d60a4..9263a3976 -- lib/factrail.nix lib/lockfiles/factrail-af23eca6.Cargo.lock lib/claude-code-binary.nix config/entrypoint-unified.sh config/claude-plugins/.claude-plugin/marketplace.json scripts/factrail-store-migrate.mjs tests/config/factrail-store-migrate.test.mjs tests/config/factrail-projection.test.sh schema/agentbox.toml.schema.json scripts/bake-ruflo-console.sh scripts/ruflo-console-project.mjs tests/config/ruflo-console.test.mjs`; `bash -n config/entrypoint-unified.sh` → clean. Re-run the diff to reproduce.

## Re-verification — 2026-11-20 at `f6a87328266381a2f2f1bf6ddf7050ebd72eda49`

Governed delta: `config/entrypoint-unified.sh` changed in one hunk, `:2336-2348` (W3-05, ADR-2210): the `[interaction_plane.proxy]` projection now sources `config/lib/nip98-config.sh` and calls `ab_nip98_project` when that file is readable, and otherwise falls back to the previous `agentbox-manifest nip98-config` call. The hunk is a net +6 lines, so every entrypoint line after about `:2348` sits six lower than at the previous stamp; line citations in earlier notes are as of their own commits. Citation correction: the `_jc_project "binary=$_JC_BIN"` calls are at `config/entrypoint-unified.sh:3145` and `:3151` at this commit; the `:2833` in the notes above held only at that note's commit, and was already out of date before this change. The factrail projection is untouched. `bash -n config/entrypoint-unified.sh` → clean. The Decision is unchanged and no claim of this record is falsified by the JOURNAL-LOCK (ADR-2211), W3-05 (ADR-2210) or Podkey-policy (ADR-2212) merges. Commands run: `git diff 2ebc3859c..f6a873282 -- lib/factrail.nix lib/lockfiles/factrail-af23eca6.Cargo.lock lib/claude-code-binary.nix config/entrypoint-unified.sh config/claude-plugins/.claude-plugin/marketplace.json scripts/factrail-store-migrate.mjs tests/config/factrail-store-migrate.test.mjs tests/config/factrail-projection.test.sh schema/agentbox.toml.schema.json scripts/bake-ruflo-console.sh scripts/ruflo-console-project.mjs tests/config/ruflo-console.test.mjs`. Re-run the diff to reproduce.

## Re-verification — 2026-11-20 at `0913d5458837d8c4d1fa4b5b3e52b70e7975cb5a` (closeout branch)

Governed delta: `config/entrypoint-unified.sh` changed only in a comment block at `:2333-2339` above the nip98 projection (net +2 lines, so lines after `:2338` move by +2). No executable line changed. Citations in this record to lines after these points are as of their own commit and are not renumbered. Commands run on this commit: `git diff 6a73c5a73..0913d5458 -- <the paths above>` read in full; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified.

## ADR-2214 drift check — 2026-11-22

Compared every governed path changed by `fc95b3877` (ADR-2214). Those changes
move `/home/devuser/.gemini` from a tmpfs to the named volume `agentbox-
antigravity-state`, set `[providers.gemini].auth_mode = "oauth"`, add `gemini`
to the OAuth-capable providers, export `AGENTBOX_ANTIGRAVITY_AUTH_MODE` to the
Antigravity consultant, and correct comments and docs. No value, authority,
boundary or runtime behaviour governed by this decision changes. This is source
verification, not activation.

## Re-verification — 2026-11-23 at `06c2f701130aa94edf24a20f9f86de2131a0bcf4`

Governed delta since `fc95b3877`: `config/entrypoint-unified.sh`, `schema/agentbox.toml.schema.json`. In `config/entrypoint-unified.sh` the only hunk is in the `[interaction_plane.proxy]` projection (`:2343-2357`): the fallback branch, taken only when `config/lib/nip98-config.sh` is unreadable, now chowns a root-owned workspace `.agentbox` back to devuser first (`:2348-2350`), and a comment records that the fallback leaves the file `1000:1000 0600` so the door stays closed under role isolation (`:2353-2354`). Five lines added, so lines after `:2347` sit five lower than at `8db362bc5`. `schema/agentbox.toml.schema.json` gains the optional `adapters.connect_timeout_ms` property (ADR-2035: one integer, or a table of per-slot integers, each at least 1) at `:101-145`. It is additive, 45 lines, so lines after `:99` sit 45 lower than at `8db362bc5`; no existing property is changed or tightened. The factrail projection and `[features.jev_compaction]` schema are untouched.

Judged from `git diff fc95b3877..06c2f7011 -- config/entrypoint-unified.sh schema/agentbox.toml.schema.json`, read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Re-verification — 2026-11-23 (2) at `538c223973ee1aa1fb18a7521b5ea91d3e9535ac`

Governed delta since `06c2f7011`: `schema/agentbox.toml.schema.json`. The delta is the poker house seat's optional operator alert (`e59b51980`), plus the seat binary pin (`538c22397`, `lib/poker-citizen.nix`, not a path this record governs). `schema/agentbox.toml.schema.json` declares an optional `alert_pubkey` string (pattern `^([0-9a-fA-F]{64}|npub1[0-9a-z]+)?$`) on `[poker_citizen]` (`:4281`) and on `[poker_citizen.<name>]` (`:4311`); the per-seat object keeps `additionalProperties: false`; lines after `:4277` sit five lower and after `:4302` ten lower. Every hunk is additive: one optional key under `[poker_citizen]` and `[poker_citizen.<name>]` and one environment projection; the seat opens no listener and adds no program, port, mount, volume or manifest gate. Nothing this record decides (Implement Jev compaction with factrail — fact rails in Rust, baked at a pinned commit) reads `alert_pubkey` or `POKER_CITIZEN_ALERT_PUBKEY`. Review trigger: not fired.

Judged from `git diff 06c2f7011..538c22397 -- schema/agentbox.toml.schema.json`, the hunks read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

Re-verified 2026-11-27 at `b8240a223`: `lib/factrail.nix` moves to factrail 0.1.3 `4a41df38` (rev, NAR hash, version; lockfile renamed, members' versions only), and `agentbox.toml` sets `[features.jev_compaction].fallback = "summary"`. Cause: on 2026-11-27 a 1M-window session died at 965,604 tokens. Under `fallback = "rules"`, 0.1.2 installed compactions that freed 0–2%, and each one raised the re-arm point by `rearm_tokens` with no cap until it read 1,005,604; Claude Code's own auto-compaction then received the same near-empty install three times and stopped. 0.1.3 (DreamLab-AI/factrail#12) caps the re-arm point at 85% of the window and answers `builtin` (reason `no-headroom`) when a result plus the re-arm gap would not fit under that line, in either fallback mode. The decision (fact rails in Rust, baked at a pinned commit) is unchanged; one claim is narrowed: "no summary" holds only while reduction can keep a session under the ceiling. Not verified here: the image, until the owner's rebuild shows the store path `factrail-0.1.3`.

## Scoped VNC-credential re-verification — 2026-12-03

The diff to `1e192d592` (ADR-2040 follow-on, including the finite-input mint fix) touches this record's governed paths as follows. `config/entrypoint-unified.sh` gains one block after the jupyter-lab token, gated on `ENABLE_DESKTOP`, that mints the VNC credential 0600 under `~/.local/share/vnc`; no other boot phase, order or variable changes. `tests/config/vnc-credential.test.sh` (12 checks), `tests/security/check-listeners.test.mjs` (15) and the role-isolation supervisor and secrets-delivery contracts pass. Only this change was re-verified; existing decision, implementation and activation claims are retained, not promoted.

## Scoped JunkieJarvis-investigation verification — 2026-12-04

Reviewed the governed delta through `7903ea59bcda09fa6bf8387434bc87baabd5913d`: `schema/agentbox.toml.schema.json` adds the boolean property `sovereign_mesh.junkiejarvis_investigate`; no other property changes. The key gates the JunkieJarvis problem investigator (ADR-2088 amendment) and fails closed. Nothing this record governs (Implement Jev compaction with factrail — fact rails in Rust, baked at a pinned commit) changes meaning; the decision holds. Activation is not claimed by this source check.
