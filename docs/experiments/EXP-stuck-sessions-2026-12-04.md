# EXP-stuck-sessions — what the failure streaks are, read by a local model and checked against real error text (2026-12-04)

Follow-on evidence for [ADR-2228](../adr/ADR-2228-make-the-trajectory-corpus-fit-to-analyse-before-clustering-it.md).
Two measurements: a local model's reading of every failure streak in the corpus, and a ground-truth classification of every
failed shell call whose error text is still on disk. The second corrects the first. Per-session readings contain private
commands and are kept out of the repository (`backups/telemetry-experiments/stuck-sessions-2026-12-04/`, gitignored).

## 1. Model reading of the streaks

Population: the 126 trajectories with a run of 3 or more consecutive failed steps (`telemetry_trajectory_features.max_fail_streak >= 3`),
cut into 146 streaks holding 500 failed steps, each shown with the four commands before and after. Reader: `qwen4-35b-a3b`
through the Ontology Loom in plain passthrough, one fixed-vocabulary JSON object per streak. These rows predate ADR-2228, so
the model saw commands only, never output.

| Cause (model's label) | Streaks | Failed steps |
|---|---|---|
| permission-or-sandbox-denied | 30 | 104 |
| missing-tool-or-path | 30 | 100 |
| probe-exit-code | 28 | 97 |
| wrong-directory | 15 | 48 |
| real-build-or-test-failure | 11 | 35 |
| all other labels | 32 | 116 |

Behaviour: 94 of 146 streaks are small variations of one command; 82 end only when a different approach is tried.
Confidence as reported by the model: 5 high, 102 medium, 39 low.

**How far the reading can be trusted.** 24 streaks were re-read at each reasoning level. Three repeats of the default level
agree with a first default reading on the cause in 21 of 24, 20 of 23 and 19 of 23; on all four categorical fields in 7 to 9.
`low` agrees in 19 of 24 at about half the output tokens; thinking off agrees in 12 of 24 and is unusable. Qwen4 has no
`medium` level (the Loom's template maps it to `high`). So a single reading is a noisy guess, the suggested fix is close to
a coin flip between runs, and only a theme repeated across many readings is a finding.

One theme was checked and the model's stated reason was wrong: 25 streaks (23 sessions, 84 failed steps) are git commands
aimed at one sibling repository by absolute path. Nine readings said the path did not exist. It does. The error text in the
transcripts that survive is the harness's refusal: *"This command changes directory before running a version-control command,
which can pick up untrusted hooks or repository configuration"*.

## 2. Ground truth: every failed shell call with its error text

907 transcripts on disk, each tool call counted once by `tool_use_id` (a transcript repeats history after compaction and
resume: a first pass that counted every copy reported 243,911 calls where there are 66,228). 1,406 failed shell calls remain
after dropping the harness's missing-result placeholder. Classified with `classifyShellError`, before and after this change:

| `error_class` | Before | After |
|---|---|---|
| unclassified | 597 | 500 |
| no-such-file | 190 | 190 |
| not-executed-tool-input | 123 | 123 |
| python-exception | 118 | 118 |
| nonzero-silent | 118 | 118 |
| not-executed-permission | 68 | 113 |
| command-not-found | 76 | 95 |
| syntax-or-usage | 40 | 73 |
| test-or-build-fail | 42 | 42 |
| timeout | 16 | 16 |
| not-executed-user-rejected | 11 | 11 |
| network, db-error, permission | 7 | 7 |

- **247 of 1,406 failed calls (17.6%) never ran**: 113 refused by the harness, 123 cancelled because a sibling call in the
  same batch errored, 11 rejected by the operator. 44 of the refusals were invisible to the classifier because the refusal
  has several wordings and only `Permission for this…` was matched.
- **What the refusals are**, by wording: a compound call with one part needing approval, a read blocked by a deny rule, a
  removal stopped by the built-in safety check, and `cd <repo> && git …` ("changes directory before running a
  version-control command"). The stored labels suggest `git -C` is refused the same way in headless runs; no surviving
  error text shows it, so the instructions do not claim it.
- **118 (8.4%) exited non-zero with no output.** Their last pipeline stage is `head`, `tail`, `grep`, `echo`, `git`, `sed`,
  `wc`: mostly probes answering "no", not commands going wrong.
- **500 (35.6%) stay unclassified**: a command that ran, printed ordinary output and exited non-zero. That is the honest
  residue of a regex classifier, and where a model reading of the real text would add most.
- The model's shape was right (about a fifth refused, a fifth missing things, a fifth probes) and its detail was not. A claim
  that `pip install` is blocked rested on 9 real cases; a missing Python module is 28 of 1,406.

## 3. What changed because of this

| Change | Where |
|---|---|
| Harness refusals are recognised in all seven measured wordings, only as the first line of a call with no exit code | `config/hooks/lib/trajectory-util.cjs` `HARNESS_REFUSAL` |
| bash's unbalanced quote (`unexpected EOF while looking for matching`) and a fish syntax error are `syntax-or-usage` | same file, `SHELL_ERROR_RULES` |
| Exit code 127 or 124 names the class when the text matched no rule | same file, `EXIT_CODE_CLASS` |
| `failure_kind` on `telemetry_steps_clean` (`never-ran`, `silent-exit`, `ran-and-failed`, `unknown`) and the same split on `telemetry_label_outcomes` | `scripts/sql/telemetry-corpus-views.sql` |
| A short section on refused shell calls in the Claude workspace instructions | `config/instructions/workspace.claude.md` |

97 of 1,406 failures move out of `unclassified`. Between named classes: one refusal had been read as a timeout because the
refused command contained the word, and one call with exit code 124 and unmatched text becomes a timeout.

## 4. Second reading: the unclassified failures, with their output

The 500 failures left `unclassified` after section 3 were read by the same model with the command and its real output, at
`reasoning_effort: low` (5 s median, 500 of 500 parsed). Each reading names a kind and quotes the fragment of output that
identifies the failure; all 200 non-empty fragments are literally present in the output they cite.

| Kind | Count |
|---|---|
| A probe that answered "no" (`ls`, `which`, `grep`, a health check as the last stage) | 156 |
| The useful work succeeded and a trailing stage set the exit code | 150 |
| A real error | 140 |
| Killed or interrupted | 22 |
| Cannot tell | 21 |
| The script stopped on purpose | 11 |

- **306 of the 500 are not errors**: 21.8% of all 1,406 failures. With the 118 silent exits and the 247 calls that never
  ran, about half of what is recorded as a failed shell call is not a command going wrong.
- **Real errors, by the model's class:** 47 repository state (no class existed), 24 syntax, 14 build or test, 12 missing
  file, 6 Node module not found.
- **Exit code 144 appears 24 times; 17 of those commands contain `pkill` or `kill`.** Reproduced: `pkill -f <pattern>` matches
  the shell that runs it and kills the call; `pkill -f '[p]attern'` does not.
- **Not usable:** the model answered "avoidable: yes" for 460 of 500. That is a yes-bias, and the field is not counted.

Rules added from the quoted fragments, each counted against the 1,406 outputs and not taken on the model's word:

| Rule | Class | Outputs it moves out of `unclassified` |
|---|---|---|
| `^fatal: `, `Author/Committer identity unknown`, `.lock': File exists`, as the last rule | `git-state` (new) | 50 (44 with `git` or `gh` in the command; the other 6 are scripts that call git) |
| `exceeds complexity limits` (ugrep rejecting a pattern) | `syntax-or-usage` | 7 |
| `Cannot find module` / `Cannot find package` (Node) | `no-such-file` | 6 |

`unclassified` falls from 500 to 437; no failure moves between two named classes. Of the 50 `git-state` rows the model read
39 as real errors, 9 as a trailing stage and 2 as probes: the class names what the output says, not whether it mattered.
`jq: parse error` (5) was left alone: it means the input was not JSON, which no existing class describes.

## 5. Calls that never ran leave the learning jobs (2026-12-05)

The aggregate sweep and the pattern distiller now leave out every step tagged `not-executed-*`, from the denominator as
well as the numerator. A refused call is not a success and not a failure of the command: it is no observation of it. One
predicate, `RAN_SQL` in `mcp/servers/lib/aggregate-effectiveness.js`, is used by both queries. The stored `quality` of the
step is not changed, so the views and `failure_kind` read as before.

Measured on the live sidecar before the change shipped: 22 stored steps carry a `not-executed-*` tag (15 tool-input,
6 permission, 1 operator-rejected), all graded 0.0. Leaving them out changes 12 action patterns in the 90-day window. The
weighted success share of `cargo build [args:8 flags:3 pipe,redirect]` moves from 0.33 to 0.83 on 5 observations, and of
`tail [args:1 flags:1]` from 0.80 to 0.85 on 268. The effect today is small because only rows recorded since ADR-2228
carry the tag; on the transcripts, 247 of 1,406 failed shell calls never ran, so it grows as new rows arrive.

## 6. Not done

- **Probes and trailing-stage exits still score 0.0** and still count against the command in both jobs. The recorder
  cannot identify them, so there is nothing to filter on.
- **Old never-ran rows are still counted.** They carry no tag; the backfill below would fix that.
- **6,649 of 6,714 stored failures are `unknown`**: recorded before ADR-2228, with no class and no error text. About 1,400
  could be given a class from the transcripts still on disk, keyed by `tool_use_id`. Not built.
- **Probes and trailing-stage exits are not detected by the recorder.** Telling them from an error took a model reading the
  command's intent; no regex here does it. 437 failures stay `unclassified`.

## Reproduce

The scripts are with the readings in `backups/telemetry-experiments/stuck-sessions-2026-12-04/`: `extract.mjs` and
`digest.mjs` build the streak digests from the sidecar, `read2.mjs` reads them (`EXTRA='{"reasoning_effort":"low"}'` for a
bulk run), `tally.mjs` counts, `gt2.mjs` rebuilds the ground-truth set from `~/.claude/projects`, `read3.mjs` reads the unclassified
failures with their output.
