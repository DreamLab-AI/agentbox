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

## 4. Not done

- **`quality` is unchanged.** A refused call and a silent probe still score 0.0, so the aggregate sweep and the distiller
  still count them against the command. `failure_kind` lets analysis exclude them; changing the grade is a separate decision.
- **6,649 of 6,714 stored failures are `unknown`**: recorded before ADR-2228, with no class and no error text. About 1,400
  could be given a class from the transcripts still on disk, keyed by `tool_use_id`. Not built.
- **No model reading of real error text yet.** The streak reading was of commands only. The next reading should take the
  500 unclassified failures with their text.

## Reproduce

The scripts are with the readings in `backups/telemetry-experiments/stuck-sessions-2026-12-04/`: `extract.mjs` and
`digest.mjs` build the streak digests from the sidecar, `read2.mjs` reads them (`EXTRA='{"reasoning_effort":"low"}'` for a
bulk run), `tally.mjs` counts, `gt2.mjs` rebuilds the ground-truth set from `~/.claude/projects`.
