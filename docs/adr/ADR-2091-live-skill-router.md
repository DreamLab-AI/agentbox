---
id: ADR-2091
title: Route each turn to a skill with one typed judgement, failing open to the table
date: 2026-09-16
decision_status: accepted
implementation_status: complete
activation_status: live
supersedes: []
superseded_by: []
verified_commit: 1e192d592fb639bf6581c7c69d91d0dd6603a58d
verified_paths: [config/hooks/lib/skill-route.cjs, config/hooks/skill-route.cjs, skills/skill-router/scripts/route.mjs, config/entrypoint-unified.sh, tests/config/skill-route.test.js, skills/visioncraft/SKILL.md, skills/registered-skills.txt, skills/codex-registered-skills.txt, tests/system-one/visioncraft-picker.test.mjs]
owner: jjohare
review_trigger: the first project that needs a per-project routing bypass (ADR-2090), a Jev model change, or a measured runtime-path accuracy below 85% on the 40-item set
repo: agentbox
---

# ADR-2091 — Route each turn to a skill with one typed judgement, failing open to the table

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

Reviewed at `9ce9c2c2cd3be8e339139c7786657b5c3d158bc5`. Only the shared entrypoint changed, adding memory flags, Antigravity provisioning and memory-reading instructions while removing retired AoE volume setup. The skill-route registration and runtime-env projection are unchanged. The skill-route/activity-sink suites pass all 126 offline tests; no new routing accuracy measurement or live judge acceptance is claimed.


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

## Amendment — VisionCraft picker cutover, 2026-11-03

ADR-2165 replaces the build-with-quality candidate with VisionCraft. Both the
UserPromptSubmit hook and `/route` call `loadCandidates` in
`config/hooks/lib/skill-route.cjs`, which reads the current skill tree per request.
The hook then narrows it through `registered-skills.txt`. BM25 is recomputed for
that candidate map; there is no persisted picker index. The Jev Choice request
therefore receives the canonical description after the new image is activated.
Offline tests in `tests/system-one/visioncraft-picker.test.mjs` assert the real
registered quality prompt selects VisionCraft and a mocked Jev request exposes
no retired candidate. This establishes plumbing, not live Jev model accuracy.
The existing baked/source parity check remains an explicit rebuild acceptance
check; source tests do not silently promote the current image to the new payload.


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

Reviewed the local skill-router change: synced account and enabled-plugin skills are offered under their qualified Skill-tool names, best-effort from the selected Claude directory; explicit evaluation candidates remain untouched. All 46 routing tests pass. Failure still continues the turn.
Source anchor: `bce906199`. Existing status axes and deferred
work remain unchanged; this source/test receipt is not a new activation claim.

## Re-verification — 2026-09-29 (instruction-home migration)

The hook registration and de-registration blocks remain intact; only instruction composition elsewhere in the entrypoint changed. All 42 skill-route tests pass against a local fake judge, including failure fallback and prompt-free logs. No real prompt was sent to a provider. Verification anchor: `526b97dc6`. Status axes are unchanged by this source check.

## Context

Skill discovery was two mechanisms: twenty always-loaded descriptions (~2,900 tokens per
turn, $0.0014 in Opus cache reads) and `/route` reading a 127-row table into context
(~$0.08). ADR-2089 measured that a System One Choice over the full fleet routes at 90% soft
accuracy for $0.00066; ADR-2090 accepted the egress of the routing prompt for this use only.
What remained was the runtime: where the judgement plugs in, how it is switched, and what
happens when the judge is slow, rate-limited or absent. The estate already has the seam — a
`UserPromptSubmit` hook registered by the entrypoint from a manifest gate, off by default and
byte-identical when off (ADR-2020, ADR-2068).

## Decision

1. **`[skills.routing].router` is the switch: `"jev"` (default) or `"table"`.** `"table"` is
   the pre-2091 system exactly — always-loaded descriptions self-trigger, `/route` reads
   `routing-table.md` — and it is never removed, because it is also the fallback.
2. **One library, two consumers.** `config/hooks/lib/skill-route.cjs` owns the candidate map,
   the wire shape, the outcome vocabulary (`routed` / `skipped` / `failed`) and the log line.
   `config/hooks/skill-route.cjs` (the per-turn hook, `hook = true`) and
   `skills/skill-router/scripts/route.mjs` (the `/route` command) do nothing but call it.
3. **The judgement is one Choice per turn.** Every routable skill's frontmatter
   `description` is its option rubric; ADR-2089 `status` is composed at the point of use
   (`gated` annotated; `deprecated`, `superseded`, `not-installed`, `router-only` never
   offered — `skill-router` itself now carries `router-only`); a `none` option lets the judge
   decline conversational turns. The user's turn is the state, clamped head+tail at 12k chars
   to stay inside the judge's budget.
4. **Fail-open is the contract.** Timeout, 429/529, any HTTP or parse error, a missing
   `TYPESAFE_API_KEY`, a turn under `min_prompt_chars`, a slash command, or a `none` pick ⇒
   `{result:"continue"}` with no injection. The hook never retries; `/route` retries twice
   because a human asked and is waiting. A fallback is the normal path, reported as
   `router: table (fallback: <reason>)`, not an error.
5. **The pick is advisory; its probability is not a gate.** The injected line is one short
   ranking — `[route] x 0.91 · y 0.05 · z 0.02 — advisory; load a skill only if it fits this
   turn.` (~33 tokens, paid in the primary model's input on every routed turn) — whose job is
   to surface the options, not to argue for one. A wrong pick was measured at 0.94
   (ADR-2089); no threshold rule exists in this design and none may be added without a
   measured local calibration.
6. **BOOT-class, inlined.** The entrypoint reads the section with `_ab_toml_*`, inlines
   model/timeout/min-chars into the registered command as `AGENTBOX_SKILL_ROUTE_*`, publishes
   the same to `runtime-env.sh` for shells, and on `"table"` or `hook = false` filters the
   registration back out. Schema block, E073 (enum) and W071 (jev without key), and a
   catalogue entry (`skill-router`, gate `skills.routing`, `boot`) accompany it.
7. **The log never carries the prompt.** `~/.claude/skill-route.jsonl` records outcome,
   reason, model, pick, confidence, candidate count, prompt length, latency, input tokens and
   cost. The prompt left the network by decision (ADR-2090); it does not also get persisted.

## Consequences

- Routing sees all routable skills on every turn instead of a curated twenty, at less than
  half of one turn's residency tax for those twenty. Per-turn latency rises by ~0.7–1.1 s
  when the judge is asked; short and slash turns are never sent.
- Runtime-path measurement (2026-09-16, 3 reps × 40 items, 115 candidates + `none`): 36.0/40
  soft (90%), 3 `none` picks, 0 failed calls in 120, 676 ms and $0.00062 per route — the same
  headline as the offline rig, so the exclusions and `none` cost nothing measurable.
- The rig and the runtime are measured separately and must stay so: `route-eval.mjs` answers
  "how well do descriptions discriminate", `route.mjs --eval` answers "what does a turn get".
- Per-project bypass remains the open debt (ADR-2090). `[skills.routing]` has no per-project
  key; the first project that cannot accept egress needs one before it runs.
- `activation_status: staged`: the hook is registered in the running container on the repo
  path and becomes the baked path at the next boot; nothing here needs a rebuild.
- Build order item 1 (re-choose the always-loaded twenty by measurement) is unchanged and
  still cheaper than anything else on the list.
- **Mid-run routing is analysed, not built.** Routing every model step is bounded against
  recursion only by an event blocklist and inject-on-change, and its cost is dominated by the
  injected lines' context residency (~$0.19 re-read vs $0.09 judge on a 150-step turn), not
  by the judge. The plan — replay recorded trajectories offline first, then a default-off
  `mid_run` gate on `PostToolUse` — is in
  `skills/system-one/references/routing-cost-and-scope.md` §Mid-run routing.

## Verification

At `verified_commit`:

- `HOME=<scratch> node_modules/.bin/jest tests/config/skill-route.test.js` → 23 passed:
  off-by-default (no env / `table` / no key / short / slash), routed (injection text, one
  Choice with `none`, log without prompt, model honoured, clamping), fail-open (timeout,
  429, 529, 500, malformed JSON, wrong shape, unreachable, no retry), CLI (ranked output,
  `--router table`, degrade with reason after retrying, `--json`, manifest read in an
  unbooted shell). The fake judge is a local `http.Server`; nothing leaves the machine.
- `node scripts/agentbox-config-validate.js agentbox.toml` → no new findings; a `router =
  "jevv"` copy → `E073`; the same manifest without `TYPESAFE_API_KEY` → `W071`.
- `bash -n config/entrypoint-unified.sh` → clean. `bash skills/lint-skills.sh` → `OK — skills
  estate clean (127 skills … 0 warnings)` with `skill-router` at `status: router-only` and the
  routing table regenerated.
- Live: `echo '{"prompt":"…diagrams…"}' | AGENTBOX_SKILL_ROUTER=jev node config/hooks/skill-route.cjs`
  → `[SKILL ROUTE] jev-1.13.0 picked \`diagrams-as-code\` … (p=1.00 …)` in 1.16 s; the
  conversational turn → `{"result":"continue"}` (`none` at 0.98); gate off → no request.
- `node skills/skill-router/scripts/route.mjs --eval skills/system-one/scripts/items.json
  --reps 3` → `36.0/40 (90%) · none-picks 3 · failed calls 0/120 · 676 ms/call ·
  $0.000620/call`.
- First real dispatch: a standing project-state item (nested `block_on` in the ontology
  query handlers) routed to `rust-development` at 0.92 with `build-with-quality` at 0.07.

## Re-verification — 2026-09-21 (`b680a7aeef604276af73e00e1eb5156f379530ae`)

Tripped by `config/entrypoint-unified.sh` alone (`0950527d3`, ADR-2093, purely additive elsewhere in the file); the four other governed paths are unchanged since the previous anchor. Decision point 6 re-established at `HEAD`: the section is read with `_ab_toml_val` / `_ab_toml_bool` / `_ab_toml_int` (`:2037-2042`), `AGENTBOX_SKILL_ROUTER` / `_ROUTE_MODEL` / `_ROUTE_TIMEOUT_MS` / `_ROUTE_MIN_CHARS` are inlined into the registered command (`:2051-2052`) and published to the runtime-env file for shells (`:2660-2663`), and `router = "table"` or `hook = false` still filters the registration back out (`:2065-2078`, logging "de-registered routing hook"). Claim STILL TRUE. Verified against committed `HEAD` deliberately: `config/hooks/lib/skill-route.cjs` carries uncommitted working-tree changes that this record does not cover.

## Re-verification — 2026-09-21 (`e57156a8ff72a4b84145b7de1d67d8d0c79fd41d`)

Tripped by `config/entrypoint-unified.sh` and `config/hooks/lib/skill-route.cjs` (`b680a7ae`, ADR-2094 Sovereign System One — the working-tree changes the previous note declined to cover are now committed and are re-verified here). `config/hooks/skill-route.cjs`, `skills/skill-router/scripts/route.mjs` and `tests/config/skill-route.test.js` are unchanged since the previous anchor. Checked in a detached worktree at HEAD.

Three decision points were touched and each was re-established against the code rather than the commit message:

- **Point 4, fail-open.** The clause is unchanged in the library and still tested: `HOME=<scratch> node_modules/.bin/jest tests/config/skill-route.test.js` → **23 passed**, the same 23 as at the previous anchor, including the missing-key, timeout, 429/529/500, malformed-JSON, wrong-shape, unreachable and no-retry cases.
- **Point 5, the advisory line.** `formatContext()` now filters zero-probability options before its top-3 slice and falls back to naming the pick when nothing carries mass (`skill-route.cjs:275-290`). On the cloud path every option carries some mass, so this is a no-op there; it exists so a shortlisting backend cannot inject two skill names the judge gave no weight to. The line is still one short ranking, still advisory, and **no threshold rule was added** — the prohibition in point 5 is intact.
- **Point 7, the log.** The per-token price is now configuration (`AGENTBOX_SKILL_ROUTE_USD_PER_MTOK_IN`, default unchanged at the measured Jev rate `0.042`), and each line additionally records `usd_per_mtok_in`. The log still carries no prompt — the one property this point actually protects. Additive.

**Narrowing recorded, not glossed.** Point 6 lists "W071 (jev without key)" among the accompaniments. At HEAD that warning is conditional: `scripts/agentbox-config-validate.js` suppresses it when `[features.sovereign_system_one].enabled` is true, because the judge is then on the LAN and a missing `TYPESAFE_API_KEY` is no longer a defect. Verified both ways against the committed manifest: `env -u TYPESAFE_API_KEY node scripts/agentbox-config-validate.js agentbox.toml` → **W071 fires**, exactly as this record's Verification section records; the same command against a copy with the SSO gate flipped on → **W071 stands down and W073 appears** instead. Since the committed manifest has that gate `enabled = false`, the record's claim and its reproduction command are both still true as written at HEAD; the exception is governed by ADR-2094 and is named here so the ledger carries it. `bash -n config/entrypoint-unified.sh` → clean; the registration/de-registration mechanism of point 6 is unchanged, with the SSO endpoint inlined only when projected (empty otherwise, leaving the pre-2094 command byte-for-byte). Claim STILL TRUE.

### Re-verified 2026-09-21 at 6669e9f3b22af1e2b651037cf39a4a551a346d3f

One governed path moved, `config/entrypoint-unified.sh`, in a COMMENT-ONLY hunk: `git diff 1639f86ab..6669e9f3b -- config/entrypoint-unified.sh` is 6 insertions and 1 deletion, all of them `#` lines. The ShellCheck directive above the jev-compaction plugin install carried its rationale inside the directive, which SC1125 rejects and which made ShellCheck ignore the whole directive; the rationale is now a separate comment above a bare `# shellcheck disable=SC2086`. No executable line changed anywhere in the file, and the shell ignores comments, so runtime behaviour is byte-identical. The entrypoint's role here is registering config/hooks/skill-route.cjs on UserPromptSubmit and inlining model/timeout/min-chars; none of those lines is in the hunk, and the hook, the /route script and tests/config/skill-route.test.js did not move. (Separately, the ADR-2091 gate is now correctly catalogued: 8302d8f4d moved the system-manifest entry from the section `skills.routing` to the mode string `skills.routing.router`, which does not change this decision's mechanism, only how /v1/system reports it.) Claim STILL TRUE.

## Re-verification — 2026-09-22 at d6b976271 (Sovereign Corpus landing)

**Governed changes:** `config/entrypoint-unified.sh`: exports `VAULT_REPO` (from `[vault].repo`, else derived from `VAULT_ROOT`; empty when unresolvable so the management API fails closed) and adds it to the vault-disabled `unset` list. Nothing else in boot order, gating or service start changed. **Decision unaffected** — none of these touches what this record decides. `verified_commit` moved to the landing commit. Gates at that commit: routing table current; forum e2e real mode 101/101 and stub 30/30 against this tree; management-api jest 88/88.

## Re-verification — 2026-09-26 at 6ea592ee0 (ADR-2111/2116 landing)

**Amended by ADR-2111 D2; this record's Decision text is left as written.** Governed changes: `config/hooks/lib/skill-route.cjs`, `config/hooks/skill-route.cjs`, `route.mjs` and the test (`4794ab229`, `b25903ec8`); `config/entrypoint-unified.sh`. Checked against the code, point by point:

- **Point 3 no longer describes the hook.** The hook calls `route(…, { registeredOnly: true })`, and `restrictToRegistered` narrows the candidates to `skills/registered-skills.txt`. If the manifest is unreadable or shares no name with the tree, it fails open to the whole baked tree and logs `scope_reason` `manifest-unreadable` / `manifest-disjoint`. Why: on 143 live picks, 70% named a skill the Skill tool could not load. "Every routable skill" now holds for `/route` only. `/route` still ranks the whole tree and marks `(unregistered)` picks. Live probe: 19 candidates (20 registered, less `router-only` `skill-router`). The Consequences' "all routable skills on every turn" and the 115-candidate runtime measurement describe the pre-ADR-2111 hook. They have not been re-measured over the registered set.
- **Before `b25903ec8` the pick never reached the model.** The hook wrote a top-level `{"result":"continue","additionalContext":…}`, and Claude Code ignores that shape. The Verification's "Live" line checked stdout, not delivery. The hook now emits `{"hookSpecificOutput":{"hookEventName":"UserPromptSubmit","additionalContext":…}}` via `config/hooks/lib/hook-output.cjs`. Nothing to inject means no stdout. Point 4's fail-open is unchanged in effect: "`{result:"continue"}` with no injection" now reads "empty stdout, exit 0". Point 5's line is still one advisory ranking with no threshold rule. It is capped at 300 chars (`MAX_CONTEXT_CHARS`), and a shown pick outside `~/.claude/skills` gets its `SKILL.md` path appended within that cap. The ~33 tokens per routed turn are now actually paid.
- **Point 4, under an off-by-default gate:** with `[skills.routing].cascade = true` (ADR-2095 addendum), a missing `TYPESAFE_API_KEY` no longer skips a turn whose local BM25 margin clears the cutoff. Only escalations need the key. With the shipped `cascade = false` the clause holds as written.
- **Point 6:** the registered timeout is now seconds, `max(8, ceil(2·timeout_ms/1000))`. The old `max(8000, …)` was read as seconds. Accompaniments now also include E076, E077 and W074 alongside E073/W071.
- **Point 7:** the log gains `cascade`/`margin`, `scope`/`scope_reason`, and (only with `label_log`) a 12-hex `session` digest. It still never holds the prompt, confirmed in the probe's log line.

Gates at this commit: `jest tests/config/skill-route.test.js tests/config/routing-labels.test.js` → 57 passed. Hook probes: gate off → no stdout; `jev` without key → no stdout, `no-key` logged; cascade forced local → honoured-shape `diagrams-as-code` line, `scope: registered`. Validator valid; `bash -n` clean. `activation_status` is left `staged`: ADR-2111 records the rebuild live, but this pass did not inspect the loaded container. Claim STILL TRUE as amended by ADR-2111 D2.

## Note 2026-10-02 — EXP-B8 shadow arm (ADR-2110 label_log only)

`be358df7b` adds, only when `labelLog` is on, a judge-free BM25 score over the same candidate map in the same call: `localRank` now also returns its top raw `score`, and `route()` carries `bm25Pick`/`bm25Score` into the log line as `bm25_pick`/`bm25_score`. The judge still decides and the injected context is unchanged; the shadow is never shown to the model. **Point 7:** the log line gains a skill name and a number and still never holds the prompt (`tests/config/skill-route.test.js`, "the shadow is recorded on a failed judge call too, and never the prompt"). With `label_log` off the log line is byte-identical to before. The cascade's picks and margins are unchanged (`node --test tests/system-one/cascade-parity.test.mjs` → 4 passed). Router suite: 99 passed with the label and experiment suites. Claim STILL TRUE.

## Re-verification — 2026-10-02 (`a48ea407a24185f7a4f654a35e66805778acbec8`)

Tripped by ADR-2078 (pods signer signs as the sovereign identity). `config/entrypoint-unified.sh` changes only in Phase 3: an `AGENTBOX_IDENTITY_ROOT` default export before `nostr-pod-bridge bootstrap`, and a chown to devuser plus chmod 0600 of the bootstrap identity file after it (ADR-2078). It touches no section, key or phase this record governs, and the decision holds unchanged.
Re-verified by `git diff be358df7b..a48ea407a -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-10-03 (`055c06ff69b2f53bf38a67d254c048bb03599fc8`)

Tripped by custody X-1 step 1 (W0 `custody/w0-bypasses` and W1 `custody/w1-role-accounts`). `config/entrypoint-unified.sh` changed only as follows. W0: the root boot `PATH` is store-only, the workspace cargo bin is appended for devuser shells only, Stage B is one-shot and the Docker socket is gated. W1: the role-custody lib is sourced, and the `/run/secrets` and supervisor-config steps are gated on `[security].role_isolation`; flag-off statements are verbatim (ADR-2122). The skill-router projection is untouched. It runs in Stage B, which is now one-shot per container start, so a `supervisorctl start bootstrap` replay no longer re-projects; a container restart does. The decision holds.
Re-verified by `git diff 0919dc39a..055c06ff6 -- <verified_paths>`. No re-implementation was needed. The image is unverified until the owner's rebuild.

## Re-verification — 2026-10-03 (`275e12356319a9630846656580d497d53de3d38c`)

Tripped by custody X-1 step 1, W2 (`custody/w2-env-scrub`: `0965a9c8c`, `042115499`, `275e12356`; bypass 3, ROLE secrets out of PID 1's environment). `config/entrypoint-unified.sh` gains the W2 role-env block (`_AB_ROLE_ENV_VARS`, `_ab_role_env_capture` before the identity bootstrap, `_ab_role_env_scrub` on the line before `exec supervisord`, `_ab_role_key_file_own` in Phase 5c). Every function returns at its first line unless `[security].role_isolation` is on, so the flag-off boot is unchanged (RC-X1-06 compares the environment handed to supervisord byte for byte). The decision holds.
Re-verified by `git diff 055c06ff6..275e12356 -- <verified_paths>`. No re-implementation was needed. The image is unverified until the owner's rebuild.

## Re-verification — 2026-10-03 (`3b54129631067277f6363309b01cce485faa027a`, custody integration head)

Tripped by the custody integration (`custody/integration`: W0, W1, W5, W3, W7a, W8, W2, W9 and
the integration resolutions, ADR-2122). Since `275e12356` the governed paths changed as follows. `config/entrypoint-unified.sh` changed in a comment and a log line (the config's new name, `760ed01e4`). W2's role-env capture now runs `mkdir -p` on the secrets root and `mkdir -m 0700` on the role dir (`3b5412963`). That fixes shellcheck SC2174 and behaves the same. Both changes are reached only with the flag on.
The skill router hook and its fail-open path are untouched. The decision holds. Re-verified by `git log 275e12356..3b5412963 -- <verified_paths>`
and the integration gates. Nix was not evaluated in this container; the image is unverified
until the owner's rebuild.

## Re-verification — 2026-10-03 (`dc91e092ab646b4a825805b8229602ac8b15bad3`, custody W10)

Tripped by the W10 gap fixes on `custody/integration`. `config/entrypoint-unified.sh` (`dc91e092a`) gains `_ab_devuser_privilege_check` and its call after the docker-socket check; it reads files only and is a no-op with `[security].role_isolation` off. Nothing this record governs changes meaning. The decision holds. Re-verified by `git log 3b5412963..dc91e092a -- <verified_paths>`. Nix was not evaluated in this container.

## Re-verification — 2026-10-03 (`f93586b9e52fda0d0b367881e2d2ff3014509faf`, custody W2b/W4)

Tripped by `f93586b9e` (custody W2b and W4: the at-rest migrate/revert and the sidechain state move). `config/entrypoint-unified.sh` changes only in three custody blocks (ADR-2122, design 3.2). (1) A new at-rest step before Phase 3: `ab_custody_migrate` when `[security].role_isolation` is on, otherwise `ab_custody_revert`, which changes nothing on a volume that was never migrated (`tests/config/role-custody-migrate.test.sh` shows the stat set, ctime included, byte-identical). (2) Under the flag only, the volume-root chown loop skips `/var/lib/agentbox/secrets`. (3) After the identity bootstrap, the identity file goes to ab-identity 0400 under the flag; with the flag off, the devuser 0600 statements are unchanged. The skill-router projection is untouched. The decision holds. Re-verified by `git log dc91e092a..f93586b9e -- <verified_paths>`.

### Re-verification — 2026-10-03 (ruflo-console gate, `451823ca8`)

`f93586b9e..451823ca8`: `config/entrypoint-unified.sh` adds the ruflo-console boot block after factrail's, and factrail's function-hook switch and `agentbox` marketplace removal also respect the new gate; with it off both behave as before. Nothing this record governs (ADR-2091 — Route each turn to a skill with one typed judgement, failing open to the table) changes meaning. The decision holds. Re-verified by `git log f93586b9e..451823ca8 -- <verified_paths>`.

### Re-verification — 2026-10-03 (ruflo memory governed, 1fc26c786)

`451823ca8..1fc26c786` (nothing in the governed paths moved before `09e6271e9`): `config/entrypoint-unified.sh` changes in one place (`012bf98f5`): three exports in the runtime-env block after `RUFLO_DAEMON_AI_WORKERS` — `RUFLO_DAEMON_AUTOSTART` (default `0`), `CLAUDE_FLOW_DISABLE_BRIDGE` (default `1`) and `CLAUDE_FLOW_MEMORY_PATH` (default `/home/devuser/.cache/ruflo/memory`), each `${X:-default}` so an operator export wins (ADR-2123). `config/hooks/lib/skill-route.cjs`, `config/hooks/skill-route.cjs`, `skills/skill-router/scripts/route.mjs` and `tests/config/skill-route.test.js` did not move. Nothing this record decides (ADR-2091 — Route each turn to a skill with one typed judgement, failing open to the table) changed: the router's projection block and the fail-open rule are untouched. The decision holds. Re-verified by `git diff 451823ca8..1fc26c786 -- <verified_paths>`.

### Re-verification — 2026-10-03 (runtime-env path escape, 34f5e4254)

`1fc26c786..34f5e4254`: `config/entrypoint-unified.sh` changes one line in the runtime-env heredoc — `CLAUDE_FLOW_MEMORY_PATH` is escaped so it resolves in the sourcing shell (`$HOME/.cache/ruflo/memory`) instead of as a root-side `/home/devuser` literal (RC-X1-01, `34f5e4254`). No path, gate, projection or program this record governs changed. Nothing this record decides changed.

## Amendment — 2026-10-13 at `044f1d689` (the System One proxy path, ADR-2139)

Points 4 and 6 describe a hook that holds its own vendor key and skips the turn when `TYPESAFE_API_KEY` is missing. With `[system_one].enabled = true` (the shipped value, backend `subq`) the hook runs behind the loopback system-one-proxy instead: `AGENTBOX_SYSTEM_ONE_PROXY=1` is inlined into the registered command, the hook sends no `Authorization` header, and a missing `TYPESAFE_API_KEY` no longer skips a turn. The proxy holds the vendor key. A missing key skips a turn only when the proxy flag is off. The fail-open clauses (timeout, 429/529, HTTP or parse error, short prompt, slash command, no pick) and the rule that the prompt is never logged are unchanged (`skill-route` jest: 56 passed). The logged USD rate may come from the proxy's `x-system-one-usd-per-mtok-in` header.

The 2026-09-21 note that warning W071 fires on the committed manifest no longer reproduces: W071 stands down whenever `[system_one].enabled` is true, and the validator prints W076 naming the active vendor. Set `[system_one].enabled = false` with `[features.sovereign_system_one]` off to reproduce W071.

The tripped paths named the right files; the falsifying parts were ADR-2139's `[system_one]` block in `agentbox.toml` and the validator, neither of which is in `verified_paths`. Earlier re-verifications treated the ADR-2094 façade as the only exception; the 2026-10-03 proxy path was never recorded here. Whether the proxy is actually projected at runtime is not checked by reading.

Checked at `218dc12c3` by reading each claim against the code, not by the staleness diff alone. Stamped at `044f1d689`, which adds only the gate fixes in `config/custody/env-classes.json`, the `check-manifest-catalogue` baseline, `services/agentbox-vex`'s README and licence notice, a stale `agentbox.toml` comment, a stale `paths` example in the ontology-augment docs, and the grounding test's stub.

**Re-verified 2026-10-17 at `e8d59c23c`.** The only change on a governed path since the previous verification is the flat-vault pages default (agentbox `a2c6d5520`, ADR-2028 amendment; Ontomark ADR-OM-007): `[vault].pages = "."` in `agentbox.toml` and the default manifest, the schema default and description for that key, the entrypoint deriving `VAULT_PAGES`/`VAULT_WORKING_PAGES` from it, and the ontology skills' corpus-verb names (`ontomark find|retrieve|tree`). None of it touches this record's decision. Re-verified by `git diff 044f1d689..e8d59c23c -- <verified_paths>`; no re-implementation was needed.

Re-verified 2026-10-17 against `f33c4fc030d199ce957f7ba274d428bc6475c159`: the governed-path delta from the flat-vault amendment is the DeepSeek model/default and MCP metadata refresh plus ownership reconciliation for the OpenCode state directory. The reviewed change preserves this record’s capability, identity, memory, vault and isolation invariants; status axes are unchanged.

Re-verified 2026-10-19 at `dfe78f0766e52ae6cfbae32c395e22c9590d6785`: Reviewed governed-path changes: the flake only repins the vault source; the entrypoint delta corrects the role-isolation class comment; the catalogue makes the baked privilege change rebuild-class. No ingress, retrieval geometry, capability gate, image-delivery or subsystem runtime configuration is changed by those deltas. Existing implementation and activation statuses are retained.

Re-verified 2026-10-19 at `52183d76fde866ab1f05aea524aeea33d8573c3f`: The reviewed flake delta adds the local-cuda-gated stable nvcc link, and the entrypoint/catalogue propagate and describe its scoped host compiler. Backend and wrapper gates pass (23 and 21 assertions); no ingress, role isolation, durable adapter, retrieval or subsystem gate is changed. Image evidence will be regenerated for the new layer closure. Existing status axes are retained.

Re-verified 2026-10-19 at `3acd4fa08f06e2c4543debd46f0ce51605033d3e`: the reviewed delta adds the collaboration and welfare floor (ADR-2144) — one new manifest key `[claude_code].floor`, a floor block and managed-path projection in the entrypoint's instructions and Codex-append sections, two `instructions-project` flags in `agentbox-manifest`, and `config/hooks/decline-recorder.cjs`. No ingress, role isolation, durable adapter, retrieval, skill-routing or compaction mechanism this record governs is changed; its gates pass unchanged. Existing status axes are retained.

Re-verified 2026-10-20 at `653b8b6387470eaa3be6c20e6dbd2208e538a985`: reviewed the merged activity-sink registration in the root entrypoint and profile projector, its default-off manifest gate, schema and boot-class catalogue entry. The hook remains inactive; no sink URL, token or new prompt egress is configured. The independent managed floor remains on. Claude Code 2.1.304 and Codex 0.163.0 change pinned CLI resources, not the Jev/factrail hook protocol; their existing replay mechanisms are unchanged. Activity-sink and hook-registration tests pass (50), the Rust projector suite passes (196), manifest validation and all 95 catalogue gates pass, and the generated egress register is in sync. No changed ingress binding, mount, role isolation, retrieval geometry or adapter dispatch. Build and activation checks remain pending. Existing status axes are retained.


Re-verified 2026-10-29 at `00039efb1e4a70402df86ad19cf76894fe3b9a8f` for ADR-2155. The original one-Choice route is extended by the explicitly enabled intent and verification consumers: blind Choice, operation facet, multi-intent and shortlist Nouls share the bounded request. Adoption and veto thresholds remain unset; no automatic model-selection authority is added. No image or service activation is claimed.


Security follow-up re-verified 2026-10-29 at `7d8c3b2dfe165f4ab3f8a5e4f62b8294ea7b155d`: the changed hunks drop privilege before workspace credential writes, replace credentials atomically, reject typed-decision redirects and retain the timeout through response parsing. The stalled-body, planted-symlink and HTTP307 regressions pass. These strengthen the existing boundaries; status axes and activation limits are unchanged. The original Deepsec report remains BLOCK with a separate remediation receipt, not a claimed clean rescan.

## Close-out 2026-10-30 — activation

`activation_status: staged → live`. The condition above ("the hook is registered in the running container … and becomes the baked path at the next boot") holds on the booted image.

- Running image: `.agentbox-build/active.json` (host, read via the project bind) records `sourceCommit` `e786197ccb9f56c638d4b0181e77f33ab38b7db9`, `sourceDirty: false`, `delivery: registry`, `activatedAt` 2026-10-30T14:22:59.281Z, `imageId` `sha256:9776d2fc515c…`; `docker inspect agentbox --format '{{.Image}}'` and `$AGENTBOX_IMAGE_HASH` both return `sha256:9776d2fc515c5922cde9f7791248f731416192a6b4a66e8d6d06b15bfd5c892d`. The running container therefore runs main at `e786197cc`.
- `jq -r '.hooks.UserPromptSubmit[]?.hooks[]?.command' ~/.claude/settings.json | grep skill-route` → `AGENTBOX_SKILL_ROUTER=jev … AGENTBOX_SKILL_ROUTE_API=http://127.0.0.1:8094/v1/systemone AGENTBOX_SYSTEM_ONE_PROXY=1 … node /opt/agentbox/config/hooks/skill-route.cjs || true` (the baked path).
- `jq -r 'select(.ts>="2026-10-30T14:23")|.outcome' ~/.claude/skill-route.jsonl | sort | uniq -c` → `47 routed`, `14 skipped` since boot; last line `outcome: routed`, `model: jev-1.14.0`, `scope: registered`, 318 ms.

Implementation axis and `verified_commit` are unchanged; this is an activation receipt only. Accuracy against the 85 % trigger is not re-measured here.

Re-verified 2026-10-31 at `b65c3d4ed`. Governed paths changed: `config/entrypoint-unified.sh`: the `ONTOLOGY_PAGES_DIR` / `AGENTBOX_VAULT_LEGACY_PATHS` override tier is removed (ADR-2028 re-verification), `ONTO_PAGES` reads `VAULT_PAGES`, and the Phase 5d skip line says "[vault] liveness gate" (`7aa9365d4`). No section this record governs changed; the decision holds. Re-verified by `git diff 3b498088e..b65c3d4ed -- <verified_paths>`; no re-implementation was needed. The image carries it at the next rebuild.

Re-verified 2026-10-31 at `97f298db5`: the only delta on this record's governed paths since the previous verification is the sprint-W7 additive work (ADR-2139 Decision 5 `state_budget_tokens`; ADR-2090 `bypass_projects`): new optional keys that default to today's behaviour, in config/entrypoint-unified.sh, config/hooks/lib/skill-route.cjs, config/hooks/skill-route.cjs, skills/skill-router/scripts/route.mjs, tests/config/skill-route.test.js. The router gains one optional gate, `[skills.routing].bypass_projects` (ADR-2090), checked in `route()` immediately before the single fetch; the entrypoint adds the env to the registered hook command only when the list is non-empty. With the shipped empty list the hook command, env and request are byte-identical (`tests/config/skill-route.test.js`, 70 passing). Re-verified by `git diff b65c3d4ed..97f298db5 -- <governed paths>`; status axes unchanged.

Re-verified 2026-10-31 at `2f15c531b02b8f8393d68d29ce3491712bdd862c` (W7 and W8 integration, `adr-sprint/w78`). Governed-path delta since `97f298db5`: `config/entrypoint-unified.sh`: one line, the `system-one-project --format json` call no longer discards stderr, so a refused slot's reason reaches the boot log (zero bytes on the shipped manifest, checked; the call is still `|| true`, so boot behaviour is unchanged); `tests/config/skill-route.test.js`: a bracket E083 test (ADR-2090). Read from the diff and checked against the merged tree's gates (cargo, jest, validator); nothing it changes is a key, table or code path this record decides, so the decision and status axes are unchanged. Re-run: `git diff 97f298db5..2f15c531b -- config/entrypoint-unified.sh tests/config/skill-route.test.js`.

## Re-verification — 2026-11-01 (ADR-2164 amendment)

Governed path `config/entrypoint-unified.sh` changed since `2f15c531b`: two hunks (`git diff 2f15c531b..e1893e236 -- config/entrypoint-unified.sh`), both inside the trajectory-recorder hook registration block (its comment, the removed `TRAJ_CONNINFO` input, the `pfx` prefix and the command join), which stops inlining the database conninfo and the learning gates into the registered command. Nothing else in the file changed in that range. This record's claims do not concern that block (matches for trajectory/TRAJ_/RUVECTOR_PG_CONNINFO in it: 1, none about the registration). Decision unchanged; `verified_commit` bumped.

## Re-verification — 2026-11-01 (`cc949bb79`)

Governed-path delta since `e1893e236` is the RuVector Postgres credential custody change (ADR-2164 amendment 2), nothing else:

- `config/entrypoint-unified.sh`: adds `_ab_pg_credential_prepare` and the credential-scrub block, replaces every `RUVECTOR_PG_CONNINFO` site (`.mcp.json`, Codex, ingest command line, runtime-env export, routing-label hook command) with the parts and the password-file path, and removes the claude-flow template copy.

Nothing this record decides is changed; its status axes are unchanged. Re-run: `git diff e1893e236..cc949bb79 -- config/entrypoint-unified.sh`.

Re-stamped again at `09067b095`: the one further change to `config/entrypoint-unified.sh` since `cc949bb79` extends the credential-scrub block so it also walks every `mcpServers` object in Claude Code's per-user state (`~/.claude/.claude.json`, `~/.claude.json`), where the resolved MCP config is cached. Nothing this record decides is changed. Re-run: `git diff cc949bb79..09067b095 -- config/entrypoint-unified.sh`.

## Re-verification — 2026-11-01 (`4f3bd5325`)

Governed-path delta since `09067b095`: `config/entrypoint-unified.sh`: the credential-scrub block (`PGSCRUB_MARKER`) now also rewrites Claude Code's backups and the `*.pre-*`/`*.bak*` snapshots of the projected config, writes atomically (sibling temp file, fsync, rename) keeping owner and mode, and scopes its text rules to RuVector's own values (ADR-2164 amendment 4). This record's decision does not concern these changes. Decision unchanged; `verified_commit` bumped. Re-run: `git diff 09067b095..4f3bd5325 -- config/entrypoint-unified.sh`.

## Scoped source re-verification — 2026-11-03

Verified source commit `c1b0c700c42596d35a1faba3074b667c1928d8fb`.

The previous-to-current governed delta includes the earlier DREAM_GOVERNANCE_PRIVKEY_HEX role classification and the new boot call projecting AQE into Codex TOML. Neither changes the picker algorithm, per-request candidate loading or typed Choice contract. The active candidate comes from the newly pinned 34-file VisionCraft snapshot and both registries; no persistent Jev cache requires migration. All 71 existing Jev router tests and the focused candidate/mock-wire cases pass. Existing live-router status describes the mechanism; the VisionCraft candidate is source-complete and pending rebuild, not yet live.

Re-verified at `83637b7c3615`. The governed change is the VisionCraft 0.2.0 `SKILL.md` description adding browser-targeted code (Rust compiled to WebAssembly) as a trigger. The candidate map, wire shape and typed Choice contract are unchanged; the picker fixture (2/2) selects VisionCraft from the new description. **Decision unaffected.** `verified_commit` moved to the landing commit.

Re-verified at `cfa535b8c846`. The governed change is the VisionCraft 0.3.0 `SKILL.md` description adding Rust-native desktop and web UI with the Rune GPU framework as a trigger. The candidate map, wire shape and typed Choice contract are unchanged; the picker fixture (2/2) passes. Local BM25 over the real candidate set ranks VisionCraft first for two Rune UI prompts (15.53 against 14.01 for rust-development; 17.53 against 5.95), where the 0.2.0 description left it outside the top three. **Decision unaffected.** `verified_commit` moved to the landing commit.

Re-verified 2026-11-05 at `3beca506c` for ADR-2177: `supersplat` is registered in `registered-skills.txt` and routed from its frontmatter description; the router, its library and the table fallback are unchanged.

Re-verified 2026-11-11 at `237178730` (ADR-2192, ADR-2193, ADR-2194 at `04638a618`; ADR-2195 at this commit). Governed-path delta since `e2b49adfc`: `config/entrypoint-unified.sh` reads `[skills.routing].scope` and, only when it is `all`, adds `AGENTBOX_SKILL_ROUTE_SCOPE=all` to the routing hook command and to `runtime-env.sh` (which also gains one comment line); `config/hooks/lib/skill-route.cjs` gains the `scope` setting, `dedupeExtras` (one skill offered once) and a `deduped` log field; `config/hooks/skill-route.cjs` changes its header comment only; `skills/registered-skills.txt` gains a comment saying the list is not the router's candidate set; no entry changes; `tests/config/skill-route.test.js` gains nine tests (scope, dedupe, E084, boot projection). **Review trigger considered** (measured accuracy below 85%). On the 86 labelled cases plus 4 media cases, exact picks were 38/90 with the registered set and 84/90 (93%) at scope `all`, measured 2026-11-11 against cloud Jev 1.14.0 by calling the router library; not measured on live turns or in a rebuilt image. The one-typed-judgement shape and the fail-open paths are unchanged. Run on this commit in the container: the configuration jest suites (294 passed), `skill-lint`, `skill-count-check`, the manifest validator, the egress register check, the secret inventory, the crate licensing check, the role-isolation and runtime-contract shell tests, `python-runtime-path` and `cad-launcher`. The flake was NOT evaluated (no Nix in the container) and no image has been built from it. The decision and status axes are unchanged. Re-run: `git diff e2b49adfc..237178730 -- <verified_paths>`.

Re-verified 2026-11-11 at `a1d16473e` (skill-estate audit). Governed-path delta since `237178730`: `config/hooks/lib/skill-route.cjs` keeps the request timer armed until the reply body is parsed, reads `description`/`status`/`deprecated` only from the frontmatter block, no longer resurrects a synced skill excluded by status through its manifest description, lets a baked skill win over a plugin or synced extra of the same bare name, excludes the three synced skills that need the Claude desktop app (`DESKTOP_ONLY_SYNCED`), and counts a registration symlink as registered only when it resolves to the baked skill; `tests/config/skill-route.test.js` gains 24 tests covering those fixes (104 pass). **Review trigger considered** (accuracy). Measured 2026-11-11 through `lib.route` at scope `all`: 83 of 86 on the original labelled cases. The fail-open paths are unchanged, and a stalled reply body now fails as `timeout` inside the hook's own limit instead of being killed by Claude Code unlogged. Run on this commit: skill lint and its self-test, skill-count, routing-table, the manifest validator, the router jest suites (104) and configuration jest (301), corpus and parity tests (the corpus's baked-versus-repo comparison fails in this container until the next rebuild carries the new descriptions; CI has no baked tree and skips it). The decision and status axes are unchanged.

Re-verified 2026-11-11 at `924f4282a` (ADR-2196). Governed-path delta since `a1d16473e`: `config/entrypoint-unified.sh` drops the `_probe_closure` of the deleted openai-codex MCP server, which would have failed the boot under `ENABLE_CODEX`; `config/hooks/lib/skill-route.cjs` offers a skill naming a `gate:` only while that key is literally true in the `agentbox.toml` beside the skills tree (`gateOpen`, `loadCandidates`); `skills/registered-skills.txt` changes one comment (playwright gone, qe-browser live); no entry changes; `tests/config/skill-route.test.js` gains the gate test. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (124), skill-count, routing-table, the manifest validator, router and configuration jest, the corpus test (its baked-versus-repo comparison fails in-container until the next rebuild), and the agentbox-manifest and podcast-ingest cargo tests. The Nix changes are not evaluated or built. The decision and status axes are unchanged.

## Scoped SystemScape mount review — 2026-11-18

Reviewed at `de01d60a408b9eb057a3b6257aabd9f764671c94`; governed deltas: config/entrypoint-unified.sh.
The reviewed source delta is limited to the read-only SystemScape settings mount
and its boot-time link, plus the 0.4.0 package pin and exact upstream lock.
No published port, credential, identity, role or adapter authority changes.
Package tests (49), hosts-layer checks (8), actual boot-block fixture and
persistent-volume checks passed. Production mount acceptance remains separate;
this scoped review does not re-audit unrelated history or promote status axes.

## Re-verification — 2026-11-20 at `9263a39761c0c69e651e77ec1c91be33f015a1b5`

Governed delta: `config/entrypoint-unified.sh` changed in one block: the browser-gpu registration probe (~:2248) now accepts HTTP 200 or 503 from `http://browsercontainer:8931/health` instead of `curl -f` (ADR-2207 D5), a net +2 lines, so every line after ~:2248 sits two lines lower. Nothing else in the file moved. The router registration is untouched. The Decision is unchanged and no claim of this record is falsified by the ADR-2207 sidecar refresh. Commands run: `git diff de01d60a4..9263a3976 -- config/hooks/lib/skill-route.cjs config/hooks/skill-route.cjs skills/skill-router/scripts/route.mjs config/entrypoint-unified.sh tests/config/skill-route.test.js skills/visioncraft/SKILL.md skills/registered-skills.txt skills/codex-registered-skills.txt tests/system-one/visioncraft-picker.test.mjs`; `bash -n config/entrypoint-unified.sh` → clean. Re-run the diff to reproduce.

## Re-verification — 2026-11-20 at `f6a87328266381a2f2f1bf6ddf7050ebd72eda49`

Governed delta: `config/entrypoint-unified.sh` changed in one hunk, `:2336-2348` (W3-05, ADR-2210): the `[interaction_plane.proxy]` projection now sources `config/lib/nip98-config.sh` and calls `ab_nip98_project` when that file is readable, and otherwise falls back to the previous `agentbox-manifest nip98-config` call. The hunk is a net +6 lines, so every entrypoint line after about `:2348` sits six lower than at the previous stamp; line citations in earlier notes are as of their own commits. This record makes no claim about the proxy's supervisor environment or its config projection. `bash -n config/entrypoint-unified.sh` → clean. The Decision is unchanged and no claim of this record is falsified by the JOURNAL-LOCK (ADR-2211), W3-05 (ADR-2210) or Podkey-policy (ADR-2212) merges. Commands run: `git diff 9263a3976..f6a873282 -- config/hooks/lib/skill-route.cjs config/hooks/skill-route.cjs skills/skill-router/scripts/route.mjs config/entrypoint-unified.sh tests/config/skill-route.test.js skills/visioncraft/SKILL.md skills/registered-skills.txt skills/codex-registered-skills.txt tests/system-one/visioncraft-picker.test.mjs`. Re-run the diff to reproduce.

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

Governed delta since `fc95b3877`: `config/entrypoint-unified.sh`. In `config/entrypoint-unified.sh` the only hunk is in the `[interaction_plane.proxy]` projection (`:2343-2357`): the fallback branch, taken only when `config/lib/nip98-config.sh` is unreadable, now chowns a root-owned workspace `.agentbox` back to devuser first (`:2348-2350`), and a comment records that the fallback leaves the file `1000:1000 0600` so the door stays closed under role isolation (`:2353-2354`). Five lines added, so lines after `:2347` sit five lower than at `8db362bc5`. The skill-router projection is outside the hunk.

Judged from `git diff fc95b3877..06c2f7011 -- config/entrypoint-unified.sh`, read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Scoped VNC-credential re-verification — 2026-12-03

The diff to `1e192d592` (ADR-2040 follow-on, including the finite-input mint fix) touches this record's governed paths as follows. `config/entrypoint-unified.sh` gains one block after the jupyter-lab token, gated on `ENABLE_DESKTOP`, that mints the VNC credential 0600 under `~/.local/share/vnc`; no other boot phase, order or variable changes. `tests/config/vnc-credential.test.sh` (12 checks), `tests/security/check-listeners.test.mjs` (15) and the role-isolation supervisor and secrets-delivery contracts pass. Only this change was re-verified; existing decision, implementation and activation claims are retained, not promoted.
