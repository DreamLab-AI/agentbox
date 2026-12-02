# EXP-telemetry-corpus — what the trajectory corpus can and cannot tell us (2026-12-02)

Evidence for [ADR-2228](../adr/ADR-2228-make-the-trajectory-corpus-fit-to-analyse-before-clustering-it.md). Everything here was
measured on the live sidecar and the on-disk stores on 2026-12-02; nothing is from upstream documentation unless marked.

## What was checked, and what held

| Claim | Result |
|---|---|
| The sidecar holds usable telemetry | `trajectories` 3,176 (2026-07-05 to 12-01), `trajectory_steps` 200,905, all from `claude-code` |
| The upstream learning module can analyse it | **No.** `ruvector_record_trajectory`, `_record_feedback`, `_consolidate` and `_prune` are absent from this build (`pg_proc`, extension 0.3.0). `ruvector_extract_patterns` is present but nothing can feed it, and `ruvector_learning_stats('memory_entries')` answers "Learning not enabled" |
| `ruvector_spectral_cluster` is a clustering primitive | **No.** Deterministic but wrong on trivially separable input: two 5-cliques with no bridge returned `{1,0,0,0,0,0,1,0,0,0}`; three 4-cliques returned `{1,2,2,1,1,2,0,2,1,2,1,2}`; the edge-list form returned a wrong split and the object form returned `{}`. Not used |
| `ruvector_embedding_drift` | Answered plausibly on a toy pair (`drift_score 0.0`, `stable`). Not validated further, not used |
| `trajectories.success` is an outcome label | **No.** It is `mean quality >= 0.5`: true for 3,041 of 3,172 sessions (96%). The 131 false ones have a median of 1 step and a mean fail rate of 0.97, so "false" means "the only call failed" |
| `quality` is graded | It takes three values only: 1.0 (108,706 rows), 0.85 (85,539, success with stderr output), 0.0 (6,648, failed) |

## Recorder and store defects measured

| # | Defect | Size | Fix (ADR-2228) |
|---|---|---|---|
| 1 | `cd <dir> && cmd` recorded as verb `cd` | 126,931 of 200,905 steps (63.2%) | D1 |
| 2 | Harness `[Tool result missing due to internal error]` graded as a failed command | 131 of 430 failed calls in the 80 most recent transcripts (30%), but only 3 of the 1,267 stored failures recoverable from transcripts (0.2%): a recent fault, not what inflated the history | D2 (a forward guard) |
| 3 | Error text never reaches the failure classifier (`toolUseResult` is a string or null on a failure, never an object) | 6,490 of 6,490 tagged failures are `unmapped` | D3 |
| 4 | Rollup counters advance on a re-emitted result the insert ignores | 926 of 3,148 rollups claim more steps than rows; 61,284 phantom steps; 0 labels flip | D5 |
| 5 | Same tool call graded under more than one trajectory (resume and fork re-emit history) | 1,304 extra rows (0.65%) | views (not fixable at source: records keep the new `sessionId`, 79,392 of 79,392 in the sample) |
| 6 | 28 trajectories stuck at `status='recording'` | 28 rows, all legacy (no rollup, no `task_id`) | D6 |
| 7 | A real NUL byte makes `result::jsonb` fail | 2 rows (a first scan reported 23; 21 only contained the text `\u0000`) | D4 |

A finding withdrawn: the recorder skipping 45,456 flag-less Bash results looked like a coverage hole. Keyed by `tool_use_id`
it is not: 73,197 result rows are 10,984 distinct calls, only 1 id is flag-less in every copy, and the saved factrail outputs
show it does trim some `Exit code` results, so inferring success from a missing flag would be unsafe. No inference is added.

## What the failures actually are

**Stored history** (6,613 distinct failed steps; joined to the on-disk transcripts by `sha12(tool_use_id)`, which is the step-id suffix; counts only, no text read out). 6,656 transcript files (12 GiB) were scanned and **1,267 failures (19.2%) were recoverable**; the rest have no transcript on disk. Of the 1,267:

- 85.7% ran and failed. By shell class: no such file 197, Python exception 117, non-zero with no output 112, command not found 84, bad syntax or usage 35, timeout 22, test or build failure 12, permission 2, db 1, network 1, and **503 unclassified (46% of those that ran)**.
- 14.0% never ran: 109 invalid tool input (`<tool_use_error>`), 61 permission or hook refusals, 8 user rejections. They are graded failed by design, and `error_class` now separates them.
- 0.2% (3) were the harness losing the result.

**Recent sample** (80 most recent transcripts, 430 distinct failed Bash calls): 240 ran and failed, **131 (30%) were the harness losing the result**, 36 `<tool_use_error>`, about 17 permission refusals, 3 user rejections. The two samples disagree on the harness figure by two orders of magnitude, so it is a recent fault (this very session logged several), and D2 protects the corpus going forward without explaining the past.

MAST `classify()` fed the same text: 298 `unmapped`, 1 mapped (permission). MAST is a multi-agent-protocol taxonomy and this is a shell-error problem. Hence the separate `error_class`.

The 3.31% historical failure rate is therefore **not** inflated by harness noise to any material degree. It is inflated by the 14% of failures that never ran, which are real events but not command failures. A history re-tag from transcripts is possible for the 19% recoverable and is proposed, not built.

## First results from the views (current data, before the `actions` backfill)

Views: `telemetry_steps_clean`, `telemetry_label_outcomes`, `telemetry_label_bigrams`, `telemetry_trajectory_features`
(`scripts/sql/telemetry-corpus-views.sql`). 199,601 distinct calls across 3,172 trajectories; 63.2% still `cd`-headed.

- **Failures cluster in a small set of stuck sessions.** 126 trajectories (4%) have a run of 3 or more consecutive failures and hold 22% of all failures (1,472 of 6,613); the longest run is 8. 1,408 sessions have none. 1,182 of 3,172 (37%) retry the same label straight after a failure.
- **Reliable failers by evidence (Wilson lower bound of the failure rate, n >= 100):** `pkill` 81.6% (n 267), `sleep` 34.3% (1,239), bare `git` 15.0% (1,240), `git pull` 12.9% (217), `bash` 9.2% (403), `ssh` 7.9% (1,209), `curl` 7.3% (1,324).
- **Read these with care.** `pkill` exits 1 when nothing matched, which is a probe, not a mistake. `sleep` hides a chained command (`sleep N && cmd`), `-d` is a verb leaked from a split `$( … )`, and bare `git` is `git -C <dir> <sub>`. These figures are from the stored (pre-backfill) labels. The `sleep`, `timeout`, `env`, `nohup` and `git -C` wrappers are now skipped by `commandPattern()` (ADR-2228 D1), so they disappear once `actions` is applied; they were a vocabulary defect, not a finding about the agent.
- **Worst transitions (n >= 50):** `cd -> pkill` 77.7% (94), `curl -> echo` 59.6% (52), `cd -> sleep` 42.9% (475), `node -> python3` 34.9% (86).
- `error_class` is `NULL` on all 6,613 deduplicated failures: the recorder that writes it is not in a running image yet.

## What this does not show

- Whether a stuck session is a bad session or a hard task: no outcome label exists. A real one needs a signal outside the Bash result (commit made, test run passing, user correction).
- Anything about non-Bash tools (Read, Edit, MCP calls): the recorder grades Bash only.
- Anything cross-vendor. This is one agent family on one estate.

## Reproduce

```
node scripts/telemetry-backfill.mjs all           # dry run: orphans, rollups, nul
node scripts/telemetry-backfill.mjs actions       # dry run: 116,673 rewrites (114,393 verb, 2,280 shape only), 75,858 unchanged, 8,740 left alone
docker exec -i ruvector-postgres psql -U ruvector -d ruvector < scripts/sql/telemetry-corpus-views.sql
docker exec -i ruvector-postgres psql -U ruvector -d ruvector -c "SELECT * FROM telemetry_label_outcomes WHERE n >= 100 ORDER BY fail_rate_wilson_lower DESC LIMIT 12;"
```
