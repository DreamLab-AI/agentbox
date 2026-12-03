---
id: ADR-2031
title: Consultant model selection is projected from the manifest at boot; environment wins, TUI preserves the operator's choice, and tariffs are dated
date: 2026-09-04
decision_status: accepted
implementation_status: complete
activation_status: live
supersedes: []
superseded_by: []
verified_commit: 1e192d592fb639bf6581c7c69d91d0dd6603a58d
verified_paths: [config/entrypoint-unified.sh, services/agentbox-manifest/src/tui_write.rs, mcp/consultants/antigravity/server.js, skills/mcp.json]
owner: jjohare
review_trigger: any change to a consultant's default model, a Gemini model retirement, the 2027-01-01 Gemini tariff step, or a wizard that starts exposing the consultant model field; activation — a receipt on the running image for the absent, empty and explicit override cases and a TUI save (explicit case observed live 2026-10-30)
repo: agentbox
evidence_class: source+runtime+deployment
acceptance_boundary: Activation witnessed read-only on 2026-12-02 in the running image sha256 6aae0777 (contents = main 0fd2b5c6c), observations in the Activation witness section and docs/estate-closeout/2026-12-02/activation.md. Not claimed - Environment-over-manifest precedence and the null-cost tariff case were not exercised. Source is not re-verified past verified_commit.
---

# ADR-2031 — Consultant model selection is projected from the manifest at boot; environment wins, TUI preserves the operator's choice, and tariffs are dated

## Activation witness — 2026-12-02

Observed read-only in the running image `sha256:6aae0777…` (contents = main `0fd2b5c6c`), container started 2026-12-01T10:07:09Z: The baked manifest resolves `consultants.antigravity.model` to `gemini-4-hydrogen`, and the running `agy` carries `--model gemini-4-hydrogen`. Not claimed: Environment-over-manifest precedence and the null-cost tariff case were not exercised. `verified_commit` is unchanged; this is runtime evidence, not a source re-verification. Probe and verbatim output: [`docs/estate-closeout/2026-12-02/activation.md`](../estate-closeout/2026-12-02/activation.md).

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

## Scoped source check — 2026-11-14

Reviewed at `9ce9c2c2cd3be8e339139c7786657b5c3d158bc5`. The consultant and registry now default to Hydrogen; API-key calls pass the Gemini provider/custom-model settings, with GEMINI_API_KEY preceding Google aliases. Boot provisions both writable homes before projecting MCP configuration while preserving an explicit model override. The Decision distinguishes the retained Flash setup-template and URL-context defaults. Offline consultant argv/auth/tariff and provisioning fixtures pass. No paid inference, quota check or current price verification is claimed.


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

## Scoped source re-verification — 2026-11-03

Shared-file changes add pinned VisionCraft and direct AQE registration, retire
the unused precedent-bridge default, and extend governance custody/config
scrubbing. This record's own mechanism is retained; existing partial/staged
limitations and historical receipts are not promoted to new runtime acceptance.

Evidence: [rebuild verification receipt](../estate-closeout/adr-reverification-2026-11-03.md).
This verifies the scoped source amendment, not new whole-record runtime
acceptance. Decision, implementation and activation statuses are unchanged.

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

The factrail landing (ADR-2121, `b7fc2b0e5` + `caab741c6`) touched governed paths without touching this decision: `config/entrypoint-unified.sh` changes only inside the compaction section (install/uninstall factrail, store migration, key projection). No hunk falls in code this record governs, so its claims and status axes stand unchanged.

## Re-verification — 2026-10-01 (dependency refresh)

The boot edit quarantines stale cargo ELF binaries; consultant projection precedence is unchanged. All 149 manifest tests pass in the Nix build, including consultant and TUI preservation cases after the TOML API update.
Source anchor: `bce906199`. Existing status axes and deferred
work remain unchanged; this source/test receipt is not a new activation claim.

## Re-verification — 2026-09-29 (instruction-home migration)

The env-first AGENTBOX_ANTIGRAVITY_MODEL projection remains unchanged. Manifest tests including consultant/TUI precedence pass, as do the two consultant CLI/tariff fixtures. This rechecks source and local fixtures, not provider availability or live tariffs. Verification anchor: `526b97dc6`. Status axes are unchanged by this source check.

## Context
`[consultants.antigravity].model` in `agentbox.toml` was declarative only: the
MCP registry (`skills/mcp.json:409`) and the consultant server each carried
their own hard-coded fallback, and the TUI writer rendered a fixed literal, so a
`tui-write` save silently reset an operator's model. The consultant's price
constants were a single undated pair applied to whatever model was configured.
Google released `gemini-3.8-flash` on 2026-09-02 with an introductory tariff
that doubles on 2027-01-01, making both problems visible.

## Decision
The manifest is the source of the consultant model. At boot the entrypoint
projects `consultants.antigravity.model` into `AGENTBOX_ANTIGRAVITY_MODEL`
through `agentbox-manifest toml-string` (`config/entrypoint-unified.sh`),
a fail-open subcommand that prints an empty string for a missing, non-string or
unparseable value. Precedence is fixed: a non-empty environment variable set
before boot wins, then the manifest, then the registry default. The TUI writer
carries an existing manifest model forward unless the flat state names one
explicitly (`services/agentbox-manifest/src/tui_write.rs:37`). Consultant cost
figures are API-equivalent estimates selected by call time against a published,
dated tariff; a model with no configured tariff reports `cost_usd: null` and
`cost_estimate` says so rather than inventing a number. The current manifest, schema, consultant and MCP registry default to
`gemini-4-hydrogen`; the owned Antigravity session seed names the same model.
The setup template and URL-context MCP retain `gemini-3.8-flash`. These are
separate defaults, not one estate-wide model choice. API-key calls select the
Gemini provider and register Hydrogen as a custom model for CLI 1.5.7;
`GEMINI_API_KEY` is primary, with the existing Google aliases accepted.

## Consequences
Operators change a consultant model in one place and it survives TUI saves and
rebuilds. No boot-path Python is reintroduced (the projection rides the Rust
manifest binary). Anyone overriding to a model without a tariff loses the cost
figure rather than receiving a wrong one. The tariff table needs refreshing at
the 2027-01-01 step and whenever a new default lands. Already-running AoE
sessions keep their old model argument until recreated.

## Verification
Working tree of 2026-09-04, before the rebuild: `cargo test --locked` in
`services/agentbox-manifest` (108 passed; `tests/consultant_model.rs` covers
`toml-string` fail-open, TUI precedence state → existing → default, and the
entrypoint block under env-set / env-empty / env-unset / manifest-missing);
`node --test mcp/consultants/antigravity/server.test.cjs` (2 passed: argv
carries the model, tariff steps at the UTC year boundary); the model id and
tariff were checked against Google's model reference and release post. Nix
evaluation of the staged fixture in `lib/agentbox-manifest.nix` and boot in the
rebuilt image remain to be confirmed on the host (see
`docs/archive/upgrades-2026-09/upgrades-2026-09.md`).

## Closeout extension — 2026-09-04

CP-01/08. Owner remains jjohare with consultant/runtime maintainers. Source reinspection confirms environment-over-manifest boot projection. Existing tests and pricing references retain their original scope/date; this pass does not re-verify external model availability or tariffs. Staged activation remains unchanged.

**Acceptance condition:** retain the staged Nix/boot receipt, effective projected model and actual process argument across absent/empty/explicit overrides and TUI saves. Distinguish old sessions from newly created sessions. Report unknown tariff without an invented cost and date any future tariff verification. Reopen on model precedence, registry defaults, TUI write or boot changes. See the [configuration review](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/configuration-projection.md).

## Landing re-verification — 2026-09-05 (ddd1f1ec8)

Governed paths changed in the landing commit: config/entrypoint-unified.sh: the ADR-2063 hub start/restart nudge and `.git/worktrees` chown, and the ADR-2057 harness/precedent gate reads and HARNESS_TEMPLATE_DIR export; the consultant model projection block is unchanged and `cargo test --test consultant_model` (agentbox-manifest) passes 3/3 against it. Range ec257a256..08e817f39 was re-read as well: 204 lines landed by the ADR-2034 hub projection and sprint blocks, none touching the projection. Decision unaffected; `verified_commit` moved to the landing commit.

## Landing re-verification — 2026-09-06 (796d85fcf)

Governed paths changed in the Wave 3 landing commit: config/entrypoint-unified.sh. The changes are the ones recorded by the Wave 3 records landed in that commit (ADR-2061, 2064, 2065, 2066, 2068, 2069, 2070, 2072, the proposed 2071/2073–2078) and the ADR-2018 recall diagnosis; none alters this record's decision. Gates at the landing commit: management-api 81 suites / 1290 tests, exposure gate PASS, catalogue 60 paths, config validation clean. `verified_commit` moved to the landing commit.


## Bounded source re-verification — 2026-09-07

The entrypoint delta replaces only the agent identity block; consultants.antigravity.model projection and operator-override precedence are unchanged. A failed identity now aborts boot rather than allowing downstream consumers to start with a placeholder. The complete intervening change to the governed source was reviewed at `a0ee1fe5740baa38e14c4ff3fe512dd557bcbb6e`; prior runtime/approval limitations remain.

**2026-09-07 re-verified at `ee742ade5`.** Governed paths changed by `ee742ade5` (ADR-2082 orchestration proxy): config/entrypoint-unified.sh. The changes are additive — two new `[integrations.ruvector_external]` keys, their entrypoint env projection, one catalogue entry and two schema properties — and touch none of the sections this record governs; the decision and its invariant hold unchanged. Re-verified by `git diff a0ee1fe57..ee742ade5 -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-09-21 (`b680a7aeef604276af73e00e1eb5156f379530ae`)

Tripped by `config/entrypoint-unified.sh` (six unrelated blocks added) and `skills/mcp.json` (skill paths moved to `/opt/agentbox`, ComfyUI moved to the sidecar, Codex default → `gpt-6-astra`); neither touched the antigravity projection. Re-established at `HEAD`: the environment-wins precedence is still `if [ -z "${AGENTBOX_ANTIGRAVITY_MODEL:-}" ] … export AGENTBOX_ANTIGRAVITY_MODEL="$(agentbox-manifest toml-string …)"` — **now at `config/entrypoint-unified.sh:2165-2169`, not `:1585` as the Decision cites**; the TUI carry-forward is at `services/agentbox-manifest/src/tui_write.rs:37` as cited; and `gemini-3.8-flash` is still the single default across `agentbox.toml:1156`/`:1555`, `schema/agentbox.toml.schema.json:1111`/`:1119`, `mcp/consultants/antigravity/server.js:20`/`:25` and `skills/mcp.json:194`/`:408`. Claim STILL TRUE; the `:1585` citation in the Decision is stale line-drift and should be read as `:2165`.

### Finding — `file:line` citations are ungated

The `:1585` → `:2165` drift above is worth naming as a class problem rather than a typo.
The pack's own lookup order (`PREAMBLE.md`) is "governing doc → its `file:line` citations
into code → the ledger records", which makes those citations part of the compliance
surface. Nothing checks them. The staleness gate watches *whether a governed file changed*,
not whether the line a record points into still holds what the record says it holds — so a
citation degrades silently under ordinary insertions above it, and does so most
aggressively in exactly the files that attract the most additive change
(`config/entrypoint-unified.sh` has taken six unrelated blocks since this record's previous
anchor, moving this citation by ~580 lines).

The failure is quiet and asymmetric: a *stale* citation sends a reader to unrelated code,
which they will usually notice; a citation that has drifted onto *plausible but different*
code is the dangerous one, because it reads as confirmation. Both are worse than a citation
that names a symbol.

No gate is proposed here — building one is separate work, and the cheap mitigation is
cheaper: cite a stable anchor (a function or shell variable name, e.g.
`entrypoint-unified.sh` `_SR_ROUTER`) and let the line number be advisory, so a reader can
`grep` their way back when it drifts. Recorded so the next person re-verifying this pack
knows line numbers carry no guarantee.

## Re-verification — 2026-09-21 (`e57156a8ff72a4b84145b7de1d67d8d0c79fd41d`)

Tripped by `config/entrypoint-unified.sh` alone (`b680a7ae`, ADR-2094); `services/agentbox-manifest/src/tui_write.rs`, `mcp/consultants/antigravity/server.js` and `skills/mcp.json` are unchanged since the previous anchor. ADR-2094's edits to the entrypoint are three insertions for the Sovereign System One projection and touch no consultant surface.

Re-read at HEAD in a detached worktree: the projection is intact and unchanged in behaviour — `if [ -z "${AGENTBOX_ANTIGRAVITY_MODEL:-}" ]` guards `export AGENTBOX_ANTIGRAVITY_MODEL="$(agentbox-manifest toml-string --path consultants.antigravity.model …)"`, so the fixed precedence this record claims (pre-set env wins, then the manifest, then the registry default) still holds structurally. `bash -n config/entrypoint-unified.sh` → clean.

**Record correction made by this pass:** the Decision cited `config/entrypoint-unified.sh:1585` for that projection. It is at `:2223` at HEAD, and was already at `:2165` at the previous anchor `b680a7ae` (`git show b680a7ae:config/entrypoint-unified.sh | grep -n AGENTBOX_ANTIGRAVITY_MODEL`), so the citation was long-standing drift rather than anything ADR-2094 caused. It has been corrected in place. The claim itself was never affected — only the pointer to it. Claim STILL TRUE.

### Re-verified 2026-09-21 at 6669e9f3b22af1e2b651037cf39a4a551a346d3f

One governed path moved, `config/entrypoint-unified.sh`, in a COMMENT-ONLY hunk: `git diff 1639f86ab..6669e9f3b -- config/entrypoint-unified.sh` is 6 insertions and 1 deletion, all of them `#` lines. The ShellCheck directive above the jev-compaction plugin install carried its rationale inside the directive, which SC1125 rejects and which made ShellCheck ignore the whole directive; the rationale is now a separate comment above a bare `# shellcheck disable=SC2086`. No executable line changed anywhere in the file, and the shell ignores comments, so runtime behaviour is byte-identical. The consultant projection block (model selection read from the manifest at boot, environment winning, dated tariffs) is untouched: the hunk is in the jev-compaction plugin phase, hundreds of lines away, and none of its lines execute. Claim STILL TRUE.

## Re-verification — 2026-09-22 at d6b976271 (Sovereign Corpus landing)

**Governed changes:** `config/entrypoint-unified.sh`: exports `VAULT_REPO` (from `[vault].repo`, else derived from `VAULT_ROOT`; empty when unresolvable so the management API fails closed) and adds it to the vault-disabled `unset` list. Nothing else in boot order, gating or service start changed. **Decision unaffected** — none of these touches what this record decides. `verified_commit` moved to the landing commit. Gates at that commit: routing table current; forum e2e real mode 101/101 and stub 30/30 against this tree; management-api jest 88/88.

## Re-verification — 2026-09-26 at 6ea592ee0 (ADR-2111/2116 landing)

**Governed changes:** `config/entrypoint-unified.sh` only (`b25903ec8`, `2bf05d775`, `6ea592ee0`): permission-posture projection, session-default seeding, hook-timeout units, hook registry reconcile, AGENTS.md embed, Codex AGENTS.md/skills ownership, jev-compaction config fingerprint. None touches the consultant surface. The projection is intact: `if [ -z "${AGENTBOX_ANTIGRAVITY_MODEL:-}" ]` guarding `export AGENTBOX_ANTIGRAVITY_MODEL="$(agentbox-manifest toml-string …)"`, so pre-set env still wins, then the manifest, then the registry default. **Citation drift, not corrected in the Decision:** that block is now at `config/entrypoint-unified.sh:2411-2412`, not `:2223`; per the finding above, grep for `AGENTBOX_ANTIGRAVITY_MODEL`. `tui_write.rs`, `antigravity/server.js` and `skills/mcp.json` did not move. `bash -n` → clean. Claim STILL TRUE.

## Re-verification — 2026-10-02 (`a48ea407a24185f7a4f654a35e66805778acbec8`)

Tripped by ADR-2078 (pods signer signs as the sovereign identity). `config/entrypoint-unified.sh` changes only in Phase 3: an `AGENTBOX_IDENTITY_ROOT` default export before `nostr-pod-bridge bootstrap`, and a chown to devuser plus chmod 0600 of the bootstrap identity file after it (ADR-2078). It touches no section, key or phase this record governs, and the decision holds unchanged.
Re-verified by `git diff caab741c6..a48ea407a -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-10-03 (`055c06ff69b2f53bf38a67d254c048bb03599fc8`)

Tripped by custody X-1 step 1 (W0 `custody/w0-bypasses` and W1 `custody/w1-role-accounts`). `config/entrypoint-unified.sh` changed only as follows. W0: the root boot `PATH` is store-only, the workspace cargo bin is appended for devuser shells only, Stage B is one-shot and the Docker socket is gated. W1: the role-custody lib is sourced, and the `/run/secrets` and supervisor-config steps are gated on `[security].role_isolation`; flag-off statements are verbatim (ADR-2122). The consultant-model projection block is untouched. `tests/consultant_model.rs` passes (cargo, 161 tests). The decision holds.
Re-verified by `git diff 0919dc39a..055c06ff6 -- <verified_paths>`. No re-implementation was needed. The image is unverified until the owner's rebuild.

## Re-verification — 2026-10-03 (`275e12356319a9630846656580d497d53de3d38c`)

Tripped by custody X-1 step 1, W2 (`custody/w2-env-scrub`: `0965a9c8c`, `042115499`, `275e12356`; bypass 3, ROLE secrets out of PID 1's environment). `config/entrypoint-unified.sh` gains the W2 role-env block (`_AB_ROLE_ENV_VARS`, `_ab_role_env_capture` before the identity bootstrap, `_ab_role_env_scrub` on the line before `exec supervisord`, `_ab_role_key_file_own` in Phase 5c). Every function returns at its first line unless `[security].role_isolation` is on, so the flag-off boot is unchanged (RC-X1-06 compares the environment handed to supervisord byte for byte). The decision holds.
Re-verified by `git diff 055c06ff6..275e12356 -- <verified_paths>`. No re-implementation was needed. The image is unverified until the owner's rebuild.

## Re-verification — 2026-10-03 (`3b54129631067277f6363309b01cce485faa027a`, custody integration head)

Tripped by the custody integration (`custody/integration`: W0, W1, W5, W3, W7a, W8, W2, W9 and
the integration resolutions, ADR-2122). Since `275e12356` the governed paths changed as follows. `config/entrypoint-unified.sh` changed in a comment and a log line (the config's new name, `760ed01e4`). W2's role-env capture now runs `mkdir -p` on the secrets root and `mkdir -m 0700` on the role dir (`3b5412963`). That fixes shellcheck SC2174 and behaves the same. Both changes are reached only with the flag on.
Consultant model projection is untouched. The decision holds. Re-verified by `git log 275e12356..3b5412963 -- <verified_paths>`
and the integration gates. Nix was not evaluated in this container; the image is unverified
until the owner's rebuild.

## Re-verification — 2026-10-03 (`dc91e092ab646b4a825805b8229602ac8b15bad3`, custody W10)

Tripped by the W10 gap fixes on `custody/integration`. `config/entrypoint-unified.sh` (`dc91e092a`) gains `_ab_devuser_privilege_check` and its call after the docker-socket check; it reads files only and is a no-op with `[security].role_isolation` off. Nothing this record governs changes meaning. The decision holds. Re-verified by `git log 3b5412963..dc91e092a -- <verified_paths>`. Nix was not evaluated in this container.

## Re-verification — 2026-10-03 (`f93586b9e52fda0d0b367881e2d2ff3014509faf`, custody W2b/W4)

Tripped by `f93586b9e` (custody W2b and W4: the at-rest migrate/revert and the sidechain state move). `config/entrypoint-unified.sh` changes only in three custody blocks (ADR-2122, design 3.2). (1) A new at-rest step before Phase 3: `ab_custody_migrate` when `[security].role_isolation` is on, otherwise `ab_custody_revert`, which changes nothing on a volume that was never migrated (`tests/config/role-custody-migrate.test.sh` shows the stat set, ctime included, byte-identical). (2) Under the flag only, the volume-root chown loop skips `/var/lib/agentbox/secrets`. (3) After the identity bootstrap, the identity file goes to ab-identity 0400 under the flag; with the flag off, the devuser 0600 statements are unchanged. The consultant-model projection block is untouched. The decision holds. Re-verified by `git log dc91e092a..f93586b9e -- <verified_paths>`.

### Re-verification — 2026-10-03 (ruflo-console gate, `451823ca8`)

`f93586b9e..451823ca8`: `config/entrypoint-unified.sh` adds the ruflo-console boot block after factrail's, and factrail's function-hook switch and `agentbox` marketplace removal also respect the new gate; with it off both behave as before. Nothing this record governs (ADR-2031 — Consultant model selection is projected from the manifest at boot; environment wins, TUI preserves the operator's choice, and tariffs are dated) changes meaning. The decision holds. Re-verified by `git log f93586b9e..451823ca8 -- <verified_paths>`.

### Re-verification — 2026-10-03 (ruflo memory governed, 1fc26c786)

`451823ca8..1fc26c786` (nothing in the governed paths moved before `09e6271e9`): `config/entrypoint-unified.sh` changes in one place (`012bf98f5`): three exports in the runtime-env block after `RUFLO_DAEMON_AI_WORKERS` — `RUFLO_DAEMON_AUTOSTART` (default `0`), `CLAUDE_FLOW_DISABLE_BRIDGE` (default `1`) and `CLAUDE_FLOW_MEMORY_PATH` (default `/home/devuser/.cache/ruflo/memory`), each `${X:-default}` so an operator export wins (ADR-2123). No other governed path moved. Nothing this record decides (ADR-2031 — Consultant model selection is projected from the manifest at boot; environment wins, TUI preserves the operator's choice, and tariffs are dated) changed: the consultant projection block, its environment-wins rule and the tariff dates are untouched. The decision holds. Re-verified by `git diff 451823ca8..1fc26c786 -- <verified_paths>`.

### Re-verification — 2026-10-03 (runtime-env path escape, 34f5e4254)

`1fc26c786..34f5e4254`: `config/entrypoint-unified.sh` changes one line in the runtime-env heredoc — `CLAUDE_FLOW_MEMORY_PATH` is escaped so it resolves in the sourcing shell (`$HOME/.cache/ruflo/memory`) instead of as a root-side `/home/devuser` literal (RC-X1-01, `34f5e4254`). No path, gate, projection or program this record governs changed. Nothing this record decides changed.

## Re-verification — 2026-10-13 at `044f1d689`

The decision holds. Every claim below was checked against the code, and the tripped hunks are unrelated to it.

Claims checked:

- entrypoint projects consultants.antigravity.model into AGENTBOX_ANTIGRAVITY_MODEL via agentbox-manifest toml-string; env wins; fail-open
- TUI writer preserves an existing manifest model unless flat state names one
- default gemini-3.8-flash in skills/mcp.json
- consultant test: argv carries model, tariff steps at UTC year boundary

Evidence:

- entrypoint diff hunks (ADR-2140 loom_sync vars, ADR-2139 system-one projection, factrail key warning, claude-flow user-scope mirror) do not touch the consultant block
- config/entrypoint-unified.sh:3057-3061 at 218dc12c3: [ -z AGENTBOX_ANTIGRAVITY_MODEL ] && toml-string --path consultants.antigravity.model || true
- services/agentbox-manifest/src/tui_write.rs:36-45 preserves existing model
- skills/mcp.json:194,408 default gemini-3.8-flash
- node --test mcp/consultants/antigravity/server.test.cjs -> 2 pass, 0 fail

Commands run: `node --test mcp/consultants/antigravity/server.test.cjs`

Not checked, and notes: The cited line :2223 was already stale at 926f626 (it was :2977). Not run: cargo test in services/agentbox-manifest (writes target/), Nix fixture eval and image boot (ADR itself says unconfirmed).

Checked at `218dc12c3` by reading each claim against the code, not by the staleness diff alone. Stamped at `044f1d689`, which adds only the gate fixes in `config/custody/env-classes.json`, the `check-manifest-catalogue` baseline, `services/agentbox-vex`'s README and licence notice, a stale `agentbox.toml` comment, a stale `paths` example in the ontology-augment docs, and the grounding test's stub.

**Re-verified 2026-10-17 at `e8d59c23c`.** The only change on a governed path since the previous verification is the flat-vault pages default (agentbox `a2c6d5520`, ADR-2028 amendment; Ontomark ADR-OM-007): `[vault].pages = "."` in `agentbox.toml` and the default manifest, the schema default and description for that key, the entrypoint deriving `VAULT_PAGES`/`VAULT_WORKING_PAGES` from it, and the ontology skills' corpus-verb names (`ontomark find|retrieve|tree`). None of it touches this record's decision. Re-verified by `git diff 044f1d689..e8d59c23c -- <verified_paths>`; no re-implementation was needed.

Re-verified 2026-10-17 against `f33c4fc030d199ce957f7ba274d428bc6475c159`: the governed-path delta from the flat-vault amendment is the DeepSeek model/default and MCP metadata refresh plus ownership reconciliation for the OpenCode state directory. The reviewed change preserves this record’s capability, identity, memory, vault and isolation invariants; status axes are unchanged.

Re-verified 2026-10-19 at `dfe78f0766e52ae6cfbae32c395e22c9590d6785`: Reviewed governed-path changes: the flake only repins the vault source; the entrypoint delta corrects the role-isolation class comment; the catalogue makes the baked privilege change rebuild-class. No ingress, retrieval geometry, capability gate, image-delivery or subsystem runtime configuration is changed by those deltas. Existing implementation and activation statuses are retained.

Re-verified 2026-10-19 at `52183d76fde866ab1f05aea524aeea33d8573c3f`: The reviewed flake delta adds the local-cuda-gated stable nvcc link, and the entrypoint/catalogue propagate and describe its scoped host compiler. Backend and wrapper gates pass (23 and 21 assertions); no ingress, role isolation, durable adapter, retrieval or subsystem gate is changed. Image evidence will be regenerated for the new layer closure. Existing status axes are retained.

Re-verified 2026-10-19 at `3acd4fa08f06e2c4543debd46f0ce51605033d3e`: the reviewed delta adds the collaboration and welfare floor (ADR-2144) — one new manifest key `[claude_code].floor`, a floor block and managed-path projection in the entrypoint's instructions and Codex-append sections, two `instructions-project` flags in `agentbox-manifest`, and `config/hooks/decline-recorder.cjs`. No ingress, role isolation, durable adapter, retrieval, skill-routing or compaction mechanism this record governs is changed; its gates pass unchanged. Existing status axes are retained.

Re-verified 2026-10-20 at `653b8b6387470eaa3be6c20e6dbd2208e538a985`: reviewed the merged activity-sink registration in the root entrypoint and profile projector, its default-off manifest gate, schema and boot-class catalogue entry. The hook remains inactive; no sink URL, token or new prompt egress is configured. The independent managed floor remains on. Claude Code 2.1.304 and Codex 0.163.0 change pinned CLI resources, not the Jev/factrail hook protocol; their existing replay mechanisms are unchanged. Activity-sink and hook-registration tests pass (50), the Rust projector suite passes (196), manifest validation and all 95 catalogue gates pass, and the generated egress register is in sync. No changed ingress binding, mount, role isolation, retrieval geometry or adapter dispatch. Build and activation checks remain pending. Existing status axes are retained.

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


Re-verified 2026-10-29 at `00039efb1e4a70402df86ad19cf76894fe3b9a8f` for ADR-2155. Reviewed the typed-decision activation diff against this record: the changed manifest, bootstrap, catalogue or source-pin hunks do not alter its governing boundary. Existing status axes and runtime evidence limits are retained. No image or service activation is claimed.


Security follow-up re-verified 2026-10-29 at `7d8c3b2dfe165f4ab3f8a5e4f62b8294ea7b155d`: the changed hunks drop privilege before workspace credential writes, replace credentials atomically, reject typed-decision redirects and retain the timeout through response parsing. The stalled-body, planted-symlink and HTTP307 regressions pass. These strengthen the existing boundaries; status axes and activation limits are unchanged. The original Deepsec report remains BLOCK with a separate remediation receipt, not a claimed clean rescan.

Re-verified 2026-10-31 at `b65c3d4ed`. Governed paths changed: `config/entrypoint-unified.sh`: the `ONTOLOGY_PAGES_DIR` / `AGENTBOX_VAULT_LEGACY_PATHS` override tier is removed (ADR-2028 re-verification), `ONTO_PAGES` reads `VAULT_PAGES`, and the Phase 5d skip line says "[vault] liveness gate" (`7aa9365d4`). No section this record governs changed; the decision holds. Re-verified by `git diff 3b498088e..b65c3d4ed -- <verified_paths>`; no re-implementation was needed. The image carries it at the next rebuild.

Re-verified 2026-10-31 at `97f298db5`: the only delta on this record's governed paths since the previous verification is the sprint-W7 additive work (ADR-2139 Decision 5 `state_budget_tokens`; ADR-2090 `bypass_projects`): new optional keys that default to today's behaviour, in config/entrypoint-unified.sh. None of it touches this record's decision. Re-verified by `git diff b65c3d4ed..97f298db5 -- <governed paths>`; status axes unchanged.

Re-verified 2026-10-31 at `2f15c531b02b8f8393d68d29ce3491712bdd862c` (W7 and W8 integration, `adr-sprint/w78`). Governed-path delta since `97f298db5`: `config/entrypoint-unified.sh`: one line, the `system-one-project --format json` call no longer discards stderr, so a refused slot's reason reaches the boot log (zero bytes on the shipped manifest, checked; the call is still `|| true`, so boot behaviour is unchanged). Read from the diff and checked against the merged tree's gates (cargo, jest, validator); nothing it changes is a key, table or code path this record decides, so the decision and status axes are unchanged. Re-run: `git diff 97f298db5..2f15c531b -- config/entrypoint-unified.sh`.

## Re-verification — 2026-11-01 (ADR-2164 amendment)

Governed path `config/entrypoint-unified.sh` changed since `2f15c531b`: two hunks (`git diff 2f15c531b..e1893e236 -- config/entrypoint-unified.sh`), both inside the trajectory-recorder hook registration block (its comment, the removed `TRAJ_CONNINFO` input, the `pfx` prefix and the command join), which stops inlining the database conninfo and the learning gates into the registered command. Nothing else in the file changed in that range. This record's claims do not concern that block (matches for trajectory/TRAJ_/RUVECTOR_PG_CONNINFO in it: 0, none about the registration). Decision unchanged; `verified_commit` bumped.

## Re-verification — 2026-11-01 (`cc949bb79`)

Governed-path delta since `e1893e236` is the RuVector Postgres credential custody change (ADR-2164 amendment 2), nothing else:

- `config/entrypoint-unified.sh`: adds `_ab_pg_credential_prepare` and the credential-scrub block, replaces every `RUVECTOR_PG_CONNINFO` site (`.mcp.json`, Codex, ingest command line, runtime-env export, routing-label hook command) with the parts and the password-file path, and removes the claude-flow template copy.
- `skills/mcp.json`: `${RUVECTOR_PG_CONNINFO}` env entries become the parts plus the password-file path, and the reference-only claude-flow entry loses its literal `ruvector` passwords.

Nothing this record decides is changed; its status axes are unchanged. Re-run: `git diff e1893e236..cc949bb79 -- config/entrypoint-unified.sh skills/mcp.json`.

Re-stamped again at `09067b095`: the one further change to `config/entrypoint-unified.sh` since `cc949bb79` extends the credential-scrub block so it also walks every `mcpServers` object in Claude Code's per-user state (`~/.claude/.claude.json`, `~/.claude.json`), where the resolved MCP config is cached. Nothing this record decides is changed. Re-run: `git diff cc949bb79..09067b095 -- config/entrypoint-unified.sh`.

## Re-verification — 2026-11-01 (`4f3bd5325`)

Governed-path delta since `09067b095`: `config/entrypoint-unified.sh`: the credential-scrub block (`PGSCRUB_MARKER`) now also rewrites Claude Code's backups and the `*.pre-*`/`*.bak*` snapshots of the projected config, writes atomically (sibling temp file, fsync, rename) keeping owner and mode, and scopes its text rules to RuVector's own values (ADR-2164 amendment 4). This record's decision does not concern these changes. Decision unchanged; `verified_commit` bumped. Re-run: `git diff 09067b095..4f3bd5325 -- config/entrypoint-unified.sh`.

Re-verified 2026-11-11 at `237178730` (ADR-2192, ADR-2193, ADR-2194 at `04638a618`; ADR-2195 at this commit). Governed-path delta since `e2b49adfc`: `config/entrypoint-unified.sh` reads `[skills.routing].scope` and, only when it is `all`, adds `AGENTBOX_SKILL_ROUTE_SCOPE=all` to the routing hook command and to `runtime-env.sh` (which also gains one comment line). The changes add a routing scope setting, a launcher for PID 1, one Rust skill tool and a gated-off CAD feature. They add no published port, mount, volume, secret, identity, model route, vault path, registry entry or Nostr kind, and alter no existing gate, so what this record decides is not touched. Run on this commit in the container: the configuration jest suites (294 passed), `skill-lint`, `skill-count-check`, the manifest validator, the egress register check, the secret inventory, the crate licensing check, the role-isolation and runtime-contract shell tests, `python-runtime-path` and `cad-launcher`. The flake was NOT evaluated (no Nix in the container) and no image has been built from it. The decision and status axes are unchanged. Re-run: `git diff e2b49adfc..237178730 -- <verified_paths>`.

Re-verified 2026-11-11 at `924f4282a` (ADR-2196). Governed-path delta since `237178730`: `config/entrypoint-unified.sh` drops the `_probe_closure` of the deleted openai-codex MCP server, which would have failed the boot under `ENABLE_CODEX`; `skills/mcp.json` drops the server entries of four deleted skills (notebooklm, defense-security, clipcannon, scrapling). No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (124), skill-count, routing-table, the manifest validator, router and configuration jest, the corpus test (its baked-versus-repo comparison fails in-container until the next rebuild), and the agentbox-manifest and podcast-ingest cargo tests. The Nix changes are not evaluated or built. The decision and status axes are unchanged.

## Scoped SystemScape mount review — 2026-11-18

Reviewed at `de01d60a408b9eb057a3b6257aabd9f764671c94`; governed deltas: config/entrypoint-unified.sh.
The rollout adds only the read-only SystemScape settings mount and its boot-time
link, plus the 0.4.0 package pin and exact upstream lock. No published port,
credential, identity, role or adapter authority changes. Package tests (49),
hosts-layer checks (8), actual boot-block fixture and persistent-volume checks
passed. Production mount acceptance remains a separate deployment check;
this source stamp does not promote this record's status axes.

## Re-verification — 2026-11-20 at `9263a39761c0c69e651e77ec1c91be33f015a1b5`

Governed delta: `config/entrypoint-unified.sh` changed in one block: the browser-gpu registration probe (~:2248) now accepts HTTP 200 or 503 from `http://browsercontainer:8931/health` instead of `curl -f` (ADR-2207 D5), a net +2 lines, so every line after ~:2248 sits two lines lower. Nothing else in the file moved. The consultant projection is untouched. Citation correction: the `AGENTBOX_ANTIGRAVITY_MODEL` guard is at `config/entrypoint-unified.sh:3381` at this commit (two lower than on origin/main, `:3379`); the `:2411-2412` and `:3057-3061` in the notes above were true only at their own commits. Grep for `AGENTBOX_ANTIGRAVITY_MODEL`. The Decision is unchanged and no claim of this record is falsified by the ADR-2207 sidecar refresh. Commands run: `git diff de01d60a4..9263a3976 -- config/entrypoint-unified.sh services/agentbox-manifest/src/tui_write.rs mcp/consultants/antigravity/server.js skills/mcp.json`; `bash -n config/entrypoint-unified.sh` → clean. Re-run the diff to reproduce.

## Re-verification — 2026-11-20 at `f6a87328266381a2f2f1bf6ddf7050ebd72eda49`

Governed delta: `config/entrypoint-unified.sh` changed in one hunk, `:2336-2348` (W3-05, ADR-2210): the `[interaction_plane.proxy]` projection now sources `config/lib/nip98-config.sh` and calls `ab_nip98_project` when that file is readable, and otherwise falls back to the previous `agentbox-manifest nip98-config` call. The hunk is a net +6 lines, so every entrypoint line after about `:2348` sits six lower than at the previous stamp; line citations in earlier notes are as of their own commits. Citation correction: the `AGENTBOX_ANTIGRAVITY_MODEL` guard is at `config/entrypoint-unified.sh:3387` at this commit (`:3381` at the previous stamp, `:3379` and `:3057-3061` at earlier ones). The consultant projection itself is untouched. `bash -n config/entrypoint-unified.sh` → clean. The Decision is unchanged and no claim of this record is falsified by the JOURNAL-LOCK (ADR-2211), W3-05 (ADR-2210) or Podkey-policy (ADR-2212) merges. Commands run: `git diff 9263a3976..f6a873282 -- config/entrypoint-unified.sh services/agentbox-manifest/src/tui_write.rs mcp/consultants/antigravity/server.js skills/mcp.json`. Re-run the diff to reproduce.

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

Governed delta since `fc95b3877`: `config/entrypoint-unified.sh`. In `config/entrypoint-unified.sh` the only hunk is in the `[interaction_plane.proxy]` projection (`:2343-2357`): the fallback branch, taken only when `config/lib/nip98-config.sh` is unreadable, now chowns a root-owned workspace `.agentbox` back to devuser first (`:2348-2350`), and a comment records that the fallback leaves the file `1000:1000 0600` so the door stays closed under role isolation (`:2353-2354`). Five lines added, so lines after `:2347` sit five lower than at `8db362bc5`. The consultant model projection (the `AGENTBOX_ANTIGRAVITY_MODEL` guard) is outside the hunk.

Judged from `git diff fc95b3877..06c2f7011 -- config/entrypoint-unified.sh`, read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Scoped VNC-credential re-verification — 2026-12-03

The diff to `1e192d592` (ADR-2040 follow-on, including the finite-input mint fix) touches this record's governed paths as follows. `config/entrypoint-unified.sh` gains one block after the jupyter-lab token, gated on `ENABLE_DESKTOP`, that mints the VNC credential 0600 under `~/.local/share/vnc`; no other boot phase, order or variable changes. `tests/config/vnc-credential.test.sh` (12 checks), `tests/security/check-listeners.test.mjs` (15) and the role-isolation supervisor and secrets-delivery contracts pass. Only this change was re-verified; existing decision, implementation and activation claims are retained, not promoted.
