---
title: "Agentbox Memory & Learning — Ground Truth"
doc_id: AB-LEARNING
version: 0.1.13
status: draft-for-ratification
verified_commit: 
changelog:
  - "0.1.13 (2026-12-05): The aggregate sweep and the pattern distiller exclude steps tagged not-executed-* (calls the harness refused or the operator rejected) from numerator and denominator. Stored quality is unchanged. EXP-stuck-sessions-2026-12-04 section 5."
  - "0.1.12 (2026-12-04): ERROR_CLASSES gains git-state; harness refusals are matched in seven wordings; the telemetry views carry failure_kind. Checked against 1,406 failed shell calls with their real output (EXP-stuck-sessions-2026-12-04)."
  - "0.1.11 (2026-12-03): ADR-2228 cutover complete. Historical actions and rollups applied; aggregate_sweep and pattern_distillation re-enabled. The sweep query no longer uses a JSON operator on the text result column (every sweep had failed since 2026-09-05). Stale distilled patterns are removed by telemetry-backfill.mjs derived; stale aggregates stay in place."
  - "0.1.10 (2026-12-03): Owner-approved ADR-2228 deployment pause: aggregate_sweep and pattern_distillation off while the action vocabulary is mixed. Recording and existing retrieval stay on. Historical backfills, derived-pattern deletion and re-enablement require separate review; this change does not authorise them."
  - "0.1.9 (2026-12-02): ADR-2228 - the trajectory corpus is made fit to analyse: leading cd/export/assignment/sleep preludes and timeout/nohup/env/git -C wrappers are not the action, a harness-lost result is undetermined, failure text reaches the classifiers and an error_class tag is persisted, NUL is stripped, the rollup is recomputed from the stored rows, and trajectories.success is declared not an outcome label. Divergence D9; Invariants 16 and 17. Implementation partial, activation inactive: the image has not been rebuilt."
  - "0.1.8 (2026-11-13): ADR-2201 - evidence references on memory_store (gated off), read counters in the memory_reads side table (gated), and a registered end-to-end memory fixture beside the recall gate. Invariants 14 and 15; D8. No retrieval-geometry change."
  - "0.1.7 (2026-11-01): ADR-2164 amendment 2 - every memory/learning client (ruvector-mcp, ruflo CLI, the aggregate/distil/sona/recall/ingest scripts, the dream-engine, the management-api memory slot) builds its Postgres connection from RUVECTOR_PG_HOST/PORT/DATABASE/USER plus the password read from the one 0600 file RUVECTOR_PG_PASSWORD_FILE (management-api/lib/pg-config.js); there is no conninfo string and no default password. The routing-label recorder (ADR-2110) writes through POST /v1/agent-events/routing-label. Retrieval geometry unchanged."
  - "0.1.6 (2026-11-01): ADR-2164 amendment - the trajectory recorder persists through POST /v1/agent-events/trajectory (management-api/lib/trajectory-store.js), not its own Postgres connection; the env gates are gone and enablement is the hook's registration. What is recorded is unchanged."
  - "0.1.5 (2026-10-29): ADR-2153 session-plane cutover retains management-owned identity and scoped memory namespaces. No retrieval geometry or durable adapter policy changes."
  - "0.1.4 (2026-10-07): ADR-2133 — `ruvector reindex` (serial rebuild beside the live index, one-transaction swap, recall before/after); `ruvector reader-role` (ruvector_reader, SELECT on memory_entries only) and `ruvector hba-harden` (non-loopback pg_hba trust → scram); invariants 8 and 13"
  - "0.1.3 (2026-09-07): ADR-2082 — the governed server forwards swarm/agent/task/coordination tools to one filtered ruflo child per session; memory_* is denied on the proxy side, so the access invariant is unchanged (invariant 9)"
  - "0.1.2 (2026-09-06): Remediation — 2026-09-05 section: ADR-2057/2061/2062/2063/2064/2065/2066/2068/2069/2070/2072 and proposed 2071/2073–2078, the ADR-2018 recall diagnosis, landed in 796d85fcf — re-verified at "
  - "0.1.1: correct duration invariant — zero/null durations are recorded, not skipped (no bug-skip branch exists)"
sources:
  - agentbox/agentbox.toml
  - agentbox/config/hooks/trajectory-recorder.cjs
  - agentbox/management-api/lib/trajectory-store.js
  - agentbox/config/hooks/lib/trajectory-util.cjs
  - agentbox/mcp/servers/lib/aggregate-effectiveness.js
  - agentbox/mcp/servers/lib/memory-hybrid.js
  - agentbox/mcp/servers/lib/memory-evidence.js
  - agentbox/mcp/servers/lib/memory-reads.js
  - agentbox/scripts/memory-qa-harness.mjs
  - agentbox/scripts/lib/memory-qa-protocol.mjs
  - agentbox/mcp/servers/lib/ruvector-gates.js
  - agentbox/mcp/servers/lib/orchestration-proxy.js
  - agentbox/scripts/ruvector-aggregate-sweep.mjs
  - agentbox/scripts/ruvector-pattern-distill.mjs
  - agentbox/scripts/ruvector-sona-feeder.mjs
  - agentbox/scripts/ruvector-recall-harness.mjs
  - agentbox/scripts/ruvector-sidecar-update.sh
  - agentbox/docs/reference/claude-context/ruvector-memory-state.md
date: 2026-08-31
---

# Agentbox Memory & Learning

## Purpose

Ground truth for how agentbox stores durable memory and how it learns from its own
work — the RuVector store, the capture→judge→distil loop, and the gates that decide
what learning reaches retrieval. Present-state only; historical decisions are cited
into the legacy corpus, not narrated.

## Current State

### Store and access invariant

All durable agent memory lives in the `ruvector-postgres` sidecar (Postgres +
RuVector HNSW). The governed `mcp/servers/ruvector-mcp.cjs` server **fails closed**
if Postgres is unreachable — there is no `sql.js` fallback (legacy ADR-015, amended
2026-07-04). Embeddings are computed **client-side** via Xinference
`bge-small-en-v1.5`, **384-dim** (`aggregate-effectiveness.js:48`,
`EMBEDDING_DIM = 384`); never MiniLM, and an A/B rejected `bge-m3`/Qwen3.

**Access invariant (load-bearing):** memory is written and read **only** through the
`mcp__claude-flow__memory_*` MCP tools. The `claude-flow memory` CLI and any raw
`INSERT INTO memory_entries` bypass the Xinference embedding step, producing
NULL-embedding rows that are invisible to HNSW search (DDD-016 I03). Every learning
component below honours this: aggregates and cursors are upserted through the
governed `createMemoryTools({backend:'external-pg'}).memStore` path, never raw SQL
(`aggregate-effectiveness.js:24-30`, `ruvector-aggregate-sweep.mjs:16-28`).

**Orchestration is not memory (ADR-2082).** The same `claude-flow` server also
advertises ruflo's swarm/agent/task/coordination tools. With
`[integrations.ruvector_external].orchestration_proxy` on it forwards them to one
filtered `ruflo mcp start` child per session (`orchestration-proxy.js`); with it
off they are honest `unimplemented` stubs. Either way the proxy's
`DENIED_PREFIXES` (`memory_`, `agentdb_`, `embeddings_`, `hooks_`, …) means no
ruflo memory tool is ever reachable through this server — the access invariant
above is unchanged. Swarm state lives in `<cwd>/.claude-flow/`, not in
`memory_entries`. The proxy fails **open** to the stubs; memory keeps failing closed.

**Namespaces in use.** Learning writes land in `memory-learning-aggregates`
(`aggregate-effectiveness.js:45`). Context namespaces searched before tasks:
`project-state` (current focus/priorities), `personal-context` (owner identity),
and `patterns` (what-worked notes). The distiller writes machine-distilled patterns
into a separate first-class `patterns` **table** (not `memory_entries`), keyed by
content address (`ruvector-pattern-distill.mjs` header §4.1).

**Index law.** HNSW graphs degrade silently under write churn. After any bulk
ingest/deletion recall must be recovered by a **non-concurrent** rebuild (`m=16`,
`ef_construction=128`, ~5 min). `CREATE INDEX CONCURRENTLY` on the RuVector HNSW
access method is forbidden — verified double-insertion (every tuple indexed twice)
(`docs/reference/claude-context/ruvector-memory-state.md:8`). The rebuild is
`./agentbox.sh ruvector reindex --yes` (ADR-2133): it records a recall run, builds
`idx_memory_embedding_hnsw_rebuild` serially beside the live index (searches keep the
old index; writes wait), swaps it in with one `DROP INDEX` + `ALTER INDEX … RENAME`
transaction, checks the planner and a duplicate-free top-20, then reruns the recall
harness and fails below the floor. Before and after land under `state.json .reindex`.

**Access roles.** Agentbox clients connect as the owner `ruvector`. Read-only
consumers (VisionClaw's read endpoints) use `ruvector_reader` from
`./agentbox.sh ruvector reader-role --yes`: `default_transaction_read_only=on`,
CONNECT, USAGE on `public`, SELECT on `memory_entries` only, and a role-scoped
`scram-sha-256` pg_hba line ahead of every host line. It is a one-time operator op,
re-run after a restore onto a fresh volume; it is not applied at boot, because
`memory_entries` only exists once the MCP server has connected. The sidecar's
pg_hba carried `trust` for both docker subnets (any role, no password);
`ruvector hba-harden` replaces those with scram after proving every known client's
password verifies (ADR-2133). The trust lines were a hand edit on the data volume (the
image entrypoint writes pg_hba only on first initdb), so a fix survives container
recreates; `status`/`check`, `update` and `rollback` warn loudly whenever a
non-loopback trust rule is present.

### The learning loop, as it is

The loop is **closed for capture→judge→distil** (v2 uplift 2026-07-21/22, legacy
PRD-018/ADR-036 producer + PRD-020/ADR-040 aggregator+consumers). Stage by stage:

**1. Capture (producer) — `config/hooks/trajectory-recorder.cjs`.**
Registered as a Claude Code `Stop` / `SubagentStop` hook. It is **transcript-driven,
not per-PostToolUse**, because on this Claude Code build a successful Bash
`tool_response` carries no exit code and PostToolUse does not fire at all for
non-zero-exit commands — the transcript's `tool_result.is_error` is the only source
that sees both outcomes (`trajectory-recorder.cjs:22-26`). On each fire it scans the
session transcript from a per-session line watermark (incremental), grades every
Bash call, and inserts one `trajectory_steps` row per graded step plus a
per-session `trajectories` rollup. Deterministic step ids make re-fires idempotent.

Hard rules enforced in code:
- **Default-off:** enablement is registration. The entrypoint registers the hook only
  when `[memory_learning]` `enabled` and `record_trajectories` are both true and
  de-registers it otherwise; the hook reads no gate variable (ADR-2164).
- **Fail-open:** any error exits 0, never blocks Claude.
- **Fail-closed on privacy (I10):** if a command cannot be redacted, the step is
  skipped, never persisted unredacted (`trajectory-util.cjs:116-127`, conservative
  over-redaction of URI creds, `*KEY/TOKEN/SECRET` assignments, bearer tokens,
  40+-char base64 and 32+-char hex runs).
- **Outcome honesty (I04):** the outcome is a real graded signal or **nothing is
  written**. `gradeResult(is_error, stderr, interrupted, content)` returns
  `success/quality/signal`, or `null` when `is_error` is absent (undetermined), the
  call was user-interrupted, or the content is the harness's own
  `[Tool result missing due to internal error]` (ADR-2228 D2: the command's outcome
  is unknown, not failed). Quality takes **three values only**: clean success `1.0`,
  success with stderr noise `0.85`, failure `0.0`. It is a binary flag with one extra
  bit, not a continuous score: do not average it as one.
- **Duration** is measured wall-clock from transcript timestamps and left `null`
  when either timestamp is unparseable or the end precedes the start
  (`trajectory-recorder.cjs:317-319`). A zero duration (both timestamps rounding to
  the same millisecond) is a valid `0`, not a skip — the step is pushed regardless
  of `durationMs` (`:331`), so `duration_ms` may legitimately be `0` or `null`.

**Persistence.** The hook holds no database client. It POSTs the computed rows to
`POST /v1/agent-events/trajectory` (operator key, or a task's `TASK_ACTION_TOKEN`), and
`management-api/lib/trajectory-store.js` writes them in one transaction through the memory
adapter's pool. The per-session watermark advances only on a 2xx.

**Trajectory schema** (parameterised INSERTs, `management-api/lib/trajectory-store.js`
`persistTrajectory`):
- `trajectories(id, task, agent, status, started_at, metadata)` — `metadata.step_count`,
  `mean_quality`, `fail_steps`, `fail_rate` and `success` are recomputed from the stored
  rows after every post (`rollup_basis: rows`, ADR-2228 D5). `success` is `mean quality >= 0.5`,
  true for 96% of sessions: **it is not an outcome label** (the false ones are sessions
  whose only call failed).
- `trajectory_steps(id, trajectory_id, action, result, quality, step_order,
  duration_ms)` — `duration_ms` written only when the column exists (probed and
  cached per pool in `trajectory-store.js`; otherwise it rides in `result.duration_ms`).

The durable `action` value is a **low-cardinality command pattern**
(`commandPattern`, `trajectory-util.cjs`): `<verb>[ <subcommand>] [args:N
flags:N markers]`, carrying no raw args or secrets. Leading preludes (`cd <dir>`,
`[export] NAME=value`, `sleep N`, joined by `&&` or `;`), one-command wrappers (`timeout`,
`nohup`, `env`) and git global options (`git -C <dir>`) are skipped so the verb is the command
that ran, and the shape describes what remains (ADR-2228 D1); `commandPatternLegacy`
is the pre-ADR vocabulary. The `result` JSON carries the
graded outcome, signal, an optional MAST `failure_mode` tag on failures (REC-5, via
`failure-taxonomy.js`, fail-open to `unmapped`), an `error_class` tag from the closed
`ERROR_CLASSES` vocabulary (ADR-2228 D3; a label only, never the text), and optional CTC fields
`token_count` / `duration_ms`. Contextual transaction cost (CTC, legacy PRD-019
REC-3) is captured per step — `tokenCountOf(usage)` sums the whole assistant turn's
token burden and `handoffIdFrom` resolves the chain-correlation id — and forwarded
into a best-effort agent-events emit (`ctcEmitBodyFromStep`,
`trajectory-util.cjs:227-304`; emit fail-open, DB persistence already done).

**2. Judge/aggregate — `scripts/ruvector-aggregate-sweep.mjs` +
`mcp/servers/lib/aggregate-effectiveness.js`.**
A scheduled, incremental, non-destructive sweep (gate `agentbox.toml [memory_learning].aggregate_sweep`,
30-min cadence from `.aggregate_sweep_interval_mins`) groups `trajectory_steps` by `action`
pattern and produces one effectiveness aggregate per pattern. The sweep is a thin
wrapper; the maths lives in `aggregate-effectiveness.js`:
- steps tagged `not-executed-*` (the call never ran) are excluded before any counting;
- successes are steps with `quality >= 0.5`, **recency-weighted** by half-life decay
  `weight = 0.5^(age_days / RECENCY_HALF_LIFE_DAYS)` (default 14 days,
  `agentbox.toml [memory_learning].recency_half_life_days`);
- **Wilson score-interval LOWER bound** (z = 1.96) of the recency-weighted success
  proportion over the recency-weighted effective sample size — not the raw rate
  (`wilsonLower`, `aggregate-effectiveness.js:71-80`). A single degenerate label
  cannot move the aggregate;
- the **sample floor uses the RAW observation count** `n`: patterns with
  `n < aggregate_min_samples` (default 20, `agentbox.toml [memory_learning].aggregate_min_samples`) are skipped (I06).

Each surviving aggregate is upserted through the governed `memStore` into
`memory-learning-aggregates`, content-addressed key
`effectiveness-sha256-12-<hash(pattern)>`, typed metadata
`{ importance: wilson, tags: ['action:<pattern>'], memory_type: 'semantic' }`
(`aggregate-effectiveness.js:28-30,86`). The incremental cursor binds on
`max(created_at)` of `trajectory_steps` (steps have `text`, non-monotonic ids) and
is stored as ordinary governed memory tagged `sweep:cursor` so consumers never
surface it as an aggregate (`ruvector-aggregate-sweep.mjs:20-31,105-107`).

**3. Distil — `scripts/ruvector-pattern-distill.mjs`.**
Gate `pattern_distillation` (live, `agentbox.toml [memory_learning].pattern_distillation`). Distils the judged corpus
into content-addressed rows in the `patterns` table (id
`distilled-sha256-12-<hash(action)>`, `ON CONFLICT DO UPDATE`), each carrying a real
Xinference embedding and `metadata.provenance = 'judge:trajectory'`. It **embeds
before insert** and skips any row whose embedding fails, so no NULL-embedding,
HNSW-invisible pattern is ever written (I03-faithful even off `memory_entries`). Its
cursor key is `__pattern_distill_cursor__` tagged `distill:cursor` — distinct from
the sweep and SONA cursors. A provenance firewall keeps W-E legacy-mining candidates
(`proxy:legacy-mining`) out of this feeder's output.

**Corpus size** (reference-doc snapshot, `ruvector-memory-state.md:8`): 405
trajectories / 8,806 judged steps → 12 Wilson aggregates past the floor → 13
`judge:trajectory` patterns, all embedded. See divergence D2 on aggregate counts.

### Consumers and their gates

Consumers are gated separately from producers; the validator flags enabling a
consumer ahead of its producer as W066 (`agentbox.toml [memory_learning]` header comment). Gate resolution is
`RUVECTOR_FEED_RETRIEVAL` / `RUVECTOR_FEED_ROUTING`
(`ruvector-gates.js:38-39`), mirrored from `agentbox.toml` by the entrypoint.

- **`feed_retrieval = true`** (enabled 2026-08-31, `agentbox.toml [memory_learning].feed_retrieval`). The
  consumer is the effectiveness re-rank in `memory-hybrid.js:57-101`: one bounded
  read (LIMIT 500) over `memory-learning-aggregates`, building a
  `action:<pattern> → max wilson` map, then adding a bounded bonus of
  `0.1 * wilson` to any result row whose `metadata.tags` intersect a
  high-effectiveness action tag. Fail-open: any error leaves base ranking untouched.
- **`feed_routing = false`** (`agentbox.toml [memory_learning].feed_routing`) — aggregates surface only as
  advisory `[INTELLIGENCE]` hints; gated on a passing observation window after the
  `feed_retrieval` flip.

### Recall gate (the geometry gate)

No consumer that changes what a query returns may flip its gate without a passing
run of `scripts/ruvector-recall-harness.mjs` (`./agentbox.sh ruvector recall`,
legacy ADR-040 D2 / I14). It runs a frozen, checked-in fixture
(`scripts/recall-fixtures/recall-fixture.v1.json`) against the live HNSW index,
**median of 3 runs** to absorb `ef_search` jitter, and reports three classes:
`self-recall@10` (200 rows), `true-recall@10` (120 rows vs a brute-force exact
scan), and `exact-token` (literal tokens; hybrid must never regress pure-vector).
The harness is read-only against the DB. Pass band in code:
`median(self) ≥ 175/200 AND median(true) ≥ 102/120 AND median(exact-token hybrid
delta) ≥ 0` (`ruvector-recall-harness.mjs` header). See divergence D3.

### End-to-end fixture (the answer measure)

The recall gate says whether a row survives in its own top-10. `scripts/memory-qa-harness.mjs`
(ADR-2201 clause 5) says whether an agent answers a question correctly from memory, and whether
the way it reads changes that. It compares four arms over frozen questions: no memory, one search,
iterative reading, and iterative reading with consolidated topic entries. It connects read-only
and writes nothing to the store. The protocol, floors and judge are in
`scripts/lib/memory-qa-protocol.mjs`; the registration record under `scripts/recall-fixtures/`
commits to that module and to the fixture by digest, and a run is refused unless the record is
committed and both match. The fixture and the run artefacts hold private memory content and stay
under `backups/ruvector-sidecar/qa-fixtures/` and `qa-runs/`. It does not gate retrieval-geometry
changes; invariant 6 still does.

**Registered run, protocol v1, 2026-11-13** (registration commit `2fbe45fb0`, fixture digest
`677d7d8c221e…`, protocol digest `b8cb42d8d8fc…`, run `2026-11-13T20-50-53-290Z`, 849 model calls,
48 minutes, read as `ruvector_reader`, no entries written to the namespace during the run):

| Arm | Latest-state (40) | Single-note (40) | All (80) |
|---|---|---|---|
| No memory (control) | 0 | 0 | 0 (0%) |
| One search | 11 | 4 | 15 (19%) |
| Iterative reading | 20 | 19 | 39 (49%) |
| Iterative with topic entries | 24 | 20 | 44 (55%) |

- **Control valid:** nothing is answerable without memory.
- **Iterative over one search: clears.** +30 points against a floor of +10, 26 questions won and 2
  lost, exact McNemar p = 0.000003. The loss is in the snippet: with the right entry in the first
  five hits (46 of 80), an answer from the snippet was right 14 times; after retrieving the entry
  (33 of 80), 30 times. Read guidance was added on this result (ADR-2201 clause 6).
- **Consolidated over iterative: inconclusive, so not built.** +10 points on latest-state
  questions, 4 won and 0 lost, p = 0.125. A topic entry was retrieved on 4 of 80 questions, and 14
  of the 40 topic entries did not contain the answer asked for. No consolidation job is written on
  this evidence (ADR-2201 clause 10).
- **Headroom is in reading, not storage.** The model retrieved the source entry on 33 of 80
  questions and 25 answers were forced at the six-step limit.

Limits: one run, one local model that also wrote the questions; a correct paraphrase scores as
wrong; 40 questions per stratum cannot confirm a gain under about 15 points. The truncation hint in
`memory-tools.js` was strengthened after this run, so protocol v1 cannot be re-run against the
current tree; a repeat is a new protocol version.

### Schedulers

Both learning loops are imaged and supervised
(`[program:ruvector-aggregate-sweep]` / `[program:ruvector-pattern-distill]` in the
generated supervisord config, `ruvector-memory-state.md:8`). Each script is
**self-gating**: launched unconditionally, it exits fast when its gate is off, so a
default-off manifest is byte-identical to the pre-learning product. A sibling
scheduler `scripts/ontology-condense-scheduler.mjs` follows the same house pattern
(gated, fail-open, staleness-driven) for the ontology condensation cache.

## Known divergences & open items

- **D1 — SONA inert; `sona_learn`/`sona_apply` OFF.** `ruvector-sona-feeder.mjs`
  streams judged trajectories into `ruvector_sona_learn` under a fixed 384-dim scope
  `agentbox_memory`, but the prebuilt `@ruvector/sona@0.1.5` NAPI binary hardcodes
  `embedding_dim = 256`: 384-dim learns return `status:learned` but accumulate
  nothing (verified live). Both gates stay off until a 384-dim-capable binary
  (`agentbox.toml [memory_learning].sona_learn_enabled` / `.sona_apply_enabled`).
  `attention_rerank` is OFF **by measurement** — on an L2-normalised corpus the
  attention blend is a mathematical identity (max diff 4e-7), not caution
  (`agentbox.toml [memory_learning].attention_rerank`).
- **D2 — aggregate-count drift.** `agentbox.toml [memory_learning].feed_retrieval`
  justifies the `feed_retrieval`
  flip with "78 aggregates ≥20 samples (2026-08-31)", while the reference-state doc
  records "12 aggregates" from the 2026-07-21 sweep (`ruvector-memory-state.md:8`).
  The toml is the running config and the more recent number; the reference doc is a
  July snapshot. Reconcile the reference doc on next ratification.
- **D3 — recall band conflict.** The harness code gates `true` at **≥102/120**
  (`ruvector-recall-harness.mjs` header); `agentbox/CLAUDE.md` and the reference doc
  quote **≥107/120** (live post-rebuild 109/120). Code is authoritative for the
  gate; the prose band is a tighter operational target. `self ≥175/200` agrees
  across both.
- **D4 — README lags the toml.** `agentbox/README.md:314` still lists
  `feed_retrieval` / `feed_routing` as open gates (`false`); the running
  `agentbox.toml` has `feed_retrieval = true` since 2026-08-31. Update the README
  table.
- **D5 — pod-sync deletion has no reverse tombstone (cross-store).** Agent memory is
  primary in RuVector; the VisionClaw Solid Pod is a separate write-master for other
  agent state. `deleteAgentMemory()` in the Pod has **no reverse tombstone into
  RuVector**, so deleting the pod copy does not revoke the RuVector-held agent
  memory. This is an estate-wide erasure gap tracked in the VisionClaw **DATA**
  ground-truth doc; cross-reference it before designing any right-to-erasure flow.
  No point-in-time RuVector backup exists (SQLite-only `backup-sqlite.sh`), so there
  is no cross-store consistent restore, RPO or RTO for memory today.
  **Design recorded — ADR-2060 (proposed, 2026-09-05):** a durable, replayable reverse
  tombstone applied through the governed delete path plus a point-in-time RuVector backup
  with a stated RPO/RTO. Note that VisionClaw has **no RuVector write client at all**, so
  the tombstone must travel as a message to a RuVector-side consumer. D5 stays open until
  that lands; cite it before any right-to-erasure work.
- **D8 — memory entries cite no source, and no gate measured answers.** Measured
  2026-11-13: agent-written memory is a dated log (79% of `project-state` keys dated, 9.3%
  revised, 5% naming another entry), not an index over the vault (1.0% of sampled entries have a
  vault page at cosine 0.80 or above), and `access_count` is not maintained.
  **ADR-2201 (accepted, partly implemented):** evidence references on `memory_store`
  (`evidence_refs`, off), read counters (`read_counts`), and a registered end-to-end fixture
  (`scripts/memory-qa-harness.mjs`). Open: the outward commitment form (ADR-2201 clause 3), and
  switching `evidence_refs` on, which waits on D5 and ADR-2060 wherever erasure requests apply.
- **D9 — the trajectory corpus is not yet fit to cluster (ADR-2228, proposed).** Measured
  2026-12-02: 63% of `action` values are the verb `cd`; every failure is `unmapped` because
  the text never reached the classifier; 14% of the stored failures that can be recovered
  never ran (refused or invalid calls); a harness-lost result is graded as a failed command
  (a recent fault: 30% of failed calls in the last 80 transcripts, 0.2% of recoverable history); 926 rollups overstate `step_count` (61,284 phantom
  steps); 28 trajectories were stuck `recording`; 2 steps could not be cast to `jsonb`.
  The upstream learning module cannot read this data (`ruvector_record_trajectory` is absent
  in this build) and `ruvector_spectral_cluster` mislabels separable graphs, so analysis is
  SQL (`scripts/sql/telemetry-corpus-views.sql`) and the recorder is fixed first. Open: the
  image rebuild, applying `actions` and `rollups` (`scripts/telemetry-backfill.mjs`), and
  re-distilling the aggregates and the `patterns` namespace afterwards. Density clustering,
  an LLM reading cluster evidence, and an accept rule for its proposals are proposed only.
- **D6 — v2 model-lifecycle keys RESERVED.** `embedding_dual_write`,
  `embedding_active_column`, `graph_backbone`, `param_tuning_enabled` and the m3/
  legacy-mining hygiene ops are declared and default-off, gated on a passing recall
  harness run before any may flip (`agentbox.toml [memory_learning]` and
  `[memory_hygiene]`).
- **D7 — Resolved: manifest line citations.** Every `agentbox.toml:<line>` citation
  in this document had drifted (the `[memory_learning]` keys had all moved). Prose
  now cites `agentbox.toml [section].key` — Resolved — ADR-2052 (2026-09-05).

## Invariants (must not silently change)

1. **MCP-only writes, and embedding is enforced.** No raw
   `INSERT INTO memory_entries`; writes use the governed `memStore`. An embedding
   failure **rejects the write** (`reason: 'embedding-unavailable'`) — the store
   does not degrade silently, so no unsearchable row is created. The single route
   to a row without an embedding is the explicit `RUVECTOR_EMBED_REPAIR=true`
   path, which marks `embedding_state: 'pending'` for `memory_repair_embeddings`
   to recover (ADR-2014, ADR-2051).
2. **Producer-before-consumer, enforced at runtime.** A learning consumer takes
   effect only when `consumerAdmission()` in `mcp/servers/lib/ruvector-gates.js`
   admits it: the master gate on, the consumer's gate on, and **either** the
   producer currently capturing **or** an operator-named retained-corpus receipt
   (`RUVECTOR_RETAINED_CORPUS_ACCEPTED`) that is non-empty, dateable, and fresher
   than `RUVECTOR_RETAINED_CORPUS_MAX_AGE_DAYS`. There is no environment override
   that means "trust me". The static validator rule (E066/W066) mirrors the same
   invariant at config time (ADR-2017, ADR-2051).
3. **Outcome honesty (I04).** A step is written only with a real graded signal;
   never default an undetermined or interrupted call to success.
4. **Privacy fail-closed (I10).** An un-redactable command is skipped, never
   persisted raw.
5. **Raw-count sample floor (I06).** The Wilson floor gates on the raw observation
   count, not the recency-weighted effective size.
6. **Recall gate before geometry change (I14).** Any change to what a query returns
   requires a passing median-of-3 harness run against the frozen fixture.
7. **384-dim embedding model** (`bge-small-en-v1.5`) is the active column; a
   dimension migration mints a fresh SONA scope, never reusing `agentbox_memory`.
8. **Non-concurrent AND serial HNSW rebuild only** after bulk churn — `max_parallel_maintenance_workers = 0` (pinned at database level 2026-09-05); the extension's parallel build leaves rows unreachable (ADR-2018 diagnosis 2026-09-05) The only sanctioned path is `ruvector reindex` (ADR-2133), which builds under a temporary name and swaps; never `CREATE INDEX CONCURRENTLY`, never `REINDEX … CONCURRENTLY`.
9. **No memory tool through the orchestration proxy (ADR-2082).** The ruflo child
   behind `claude-flow` receives only the categories named in
   `orchestration_tools`, and `DENIED_PREFIXES` in `orchestration-proxy.js` drops
   every `memory_*` / `agentdb_*` / `embeddings_*` / `hooks_*` tool it advertises
   anyway. Orchestration fails open to stubs; that never extends to memory.

10. **Confirmation weight follows authorising principals (ADR-2086).** Colloquy
   knowledge-unit confidence is computed over *authorising principals*, never
   member accounts: N agents under one principal count once, repeat attestations
   from one member do not accrue, and a pubkey the membership registry does not
   resolve is **dropped and reported**, never treated as its own principal.
   Graduation gates on the *count* of distinct principals (two plus a human for
   the shared tier, three plus a signed `31403` for the public tier), not on
   weight — which is what makes "a single member can never promote alone"
   structural rather than probabilistic.
11. **The colloquy namespace is its own (ADR-2085).** Knowledge units are written
   to a dedicated `colloquy` namespace, never into `patterns` or any namespace
   the frozen recall band is measured against. Bulk ingest into it inherits
   invariant 8: serial, non-concurrent HNSW rebuild afterwards.

12. **Search results are ranked, floored and snippeted, never crushed (ADR-2111).**
   `memory_search` returns rows best-first above `min_score` (default 0.55), as ~300-char
   snippets with `truncated`/`chars`, default limit 5; `"*"` excludes
   `RUVECTOR_PROTECTED_NAMESPACES` unless named. Whole values come from `full:true` or
   `memory_retrieve`. No lossy compressor may drop or reorder ranked rows.
13. **Read-only consumers never hold the owner role (ADR-2133).** A consumer that only
   reads uses `ruvector_reader`, whose privileges are SELECT on `memory_entries` and
   nothing else; `reader-role --verify` must show every write path refused both in the
   read-only default and after a `READ WRITE` opt-in. A new readable table is a new
   ADR, not a widened grant.

14. **Reads never update `memory_entries` (ADR-2201).** Read counters live in the
   `memory_reads` side table. An update to a row of `memory_entries` is almost never HOT, so a
   counter on the row would insert into the HNSW index on each read. The recorder is fail-open and
   is not awaited; `access_count` stays unmaintained.
15. **An evidence reference resolves or the write is refused, and it never leaves the container
   (ADR-2201).** `memory_store` rejects a write whole when a reference is malformed or does not
   resolve. Deleting a cited entry withdraws the reference in the same statement, leaving a marker
   with no key, and every rewrite drops the previous references; neither depends on the gate. No reference, trajectory id or memory key may be copied onto a vault page, a pod
   document, a relay event or a federation message; an outward artefact carries a commitment.

16. **A command's outcome is graded from the transcript or not at all, and a lost result is
   not a failure (ADR-2228).** A result the harness replaced with
   `[Tool result missing due to internal error]` writes no step. A failure's error text may
   inform a tag (`failure_mode`, `error_class`) but is never persisted; `error_class` is a
   member of `ERROR_CLASSES`, and a call the harness refused (`not-executed-*`) is still graded
   failed in the stored row but is left out of every count in the aggregate sweep and the
   pattern distiller (`RAN_SQL`, 2026-12-05): it is no observation of the command.
17. **A rollup is derived from the rows it summarises (ADR-2228).** `step_count`,
   `mean_quality` and `success` on a trajectory are recomputed from `trajectory_steps` inside
   the posting transaction; the recorder's cumulative counters are advisory. `success` is a
   coarse label, not an outcome, and no analysis may treat it as one. A backfill is dry-run by
   default, guards every write on the value it read, and keeps what it overwrites.

## Change process

This is a living document. On any change to the loop: read the code, update the
cited file:line and the `verified_commit`, bump `version`, and reconcile the
divergences above (they are the ratification checklist). Retrieval-geometry changes
additionally require a passing `./agentbox.sh ruvector recall` run recorded under
`backups/ruvector-sidecar/recall-runs/`. Cross-store erasure/backup changes must be
co-designed with the VisionClaw DATA doc (D5).

## Estate closeout qualification — 2026-09-04

The [shared-memory review](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/shared-memory.md) and [probe](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/evidence/memory-store-probes.json) establish that Postgres failure and embedding failure differ. The latter can persist a NULL vector or retain the previous value's embedding. ADR-2014 is partial for the full searchable-write guarantee; MCP-only access remains mandatory. TTL defaults to semantic metadata, whereas the expiry sweep selects episodic rows only; ordinary reads do not immediately exclude expiry. Model identity/preprocessing, value/vector coherence, repair and expiry semantics need explicit acceptance receipts. Ten existing factory tests pass with mocks; no live recall, sweep or database mutation ran.

**Resolved in part — ADR-2051 (2026-09-05).** The write-path half of this
qualification no longer holds: `memStore` now *rejects* on embedding failure rather
than persisting a NULL vector, and the `ON CONFLICT` clause assigns
`EXCLUDED.embedding` rather than `COALESCE(...)`, so a re-store cannot retain the
previous value's embedding. Invariant 1 above states the enforced rule. The
model-identity, expiry-semantics and live-recall receipts this section asks for are
still outstanding.

## Trajectory privacy and recovery qualification — 2026-09-04

The [learning evidence review](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/learning-evidence.md) qualifies I10: redaction exceptions skip writes, but successful regex processing can retain quoted-password fragments or short JSON secret fields. ADR-2015 is partial for its full privacy guarantee. Outcome quality measures command error status; Wilson confidence does not establish task achievement. Missing pg-module handling advances the local watermark, while query exceptions permit retry; partial writes and rollup/event consistency need recovery tests. Twenty-seven helper tests pass; no real transcript or deployed-loop validation ran.

## Learning ordering qualification — 2026-09-04

ADR-2017 is partial: W066 is advisory, and three consumer-before-producer manifests pass the actual validator. The actual hybrid helper with injected dependencies consumes an invented retained aggregate with recording off; this is not a deployed route test. Capture being off does not establish that durable aggregates are absent. [Evidence and acceptance](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/learning-evidence.md#producer-ordering-is-advisory) require explicit retained-corpus policy, master/consumer admission checks, freshness/provenance and restart/override coverage. No existing recall or sample gate is waived.

**Resolved — ADR-2051 (2026-09-05).** Every item this section asks for is now
implemented as `consumerAdmission()` in `mcp/servers/lib/ruvector-gates.js`: an
explicit retained-corpus policy (an operator-named receipt in
`RUVECTOR_RETAINED_CORPUS_ACCEPTED`), master **and** consumer admission checks, a
freshness bound (`RUVECTOR_RETAINED_CORPUS_MAX_AGE_DAYS`, default 30) with
empty-corpus and undateable-corpus both refused, and coverage of the runtime
override case — the helper is the single decision every consumer calls before
applying an effect, so an env override on a running process is caught. W066 is no
longer the only control. Invariant 2 above states the enforced rule.

## Remediation — 2026-09-05

- **ADR-2051** — Invariants 1 and 2 restated as the enforcement the code provides
  (embedding fail-closed; runtime `consumerAdmission`). Resolves the write-path half
  of the estate-closeout qualification and all of the ordering qualification.
- **ADR-2052** — `agentbox.toml` is cited by `[section].key`, never by line number;
  every line citation in this document had drifted. Recorded as D7 above.
- **ADR-2060** (proposed) — the D5 cross-store erasure gap gets a designed target: a
  durable reverse tombstone into RuVector and a restorable memory backup. Authority stays
  with VisionClaw's `DATA-authority-erasure`.

- **ADR-2073** (proposed) — split the Loom store into `assert` and `inferred` named graphs so
  seed and expand both carry a `GRAPH` clause and provenance scope is backend-enforced; until the
  split, an unenforceable scope is refused with an explicit limitation rather than silently
  merged. ADR-2023's "Remaining" is the ORIGIN of this gap and is referenced (`see`), not
  superseded. `GOVERNANCE-capabilities.md` keeps the harness-side Loom façade authority.
- **ADR-2076** (proposed) — benchmark the agent retrieval path (`/loom/search` + `/loom/sparql`)
  on its own terms with a frozen recall band, in the shape of the ADR-040 D2/W-B RuVector recall
  gate; scaffold and chat benchmark numbers are never cited as evidence for this path.

## Remediation — 2026-09-05

- ADR-2018 recall FAIL diagnosed and closed: not index churn (a 16-worker parallel `REINDEX` reproduced 151/200 self-recall, worse than the incrementally grown index) but the ruvector 0.3.0 HNSW **parallel build**, which leaves rows unreachable from the graph at any `ef_search` and any LIMIT. A serial rebuild (`SET max_parallel_maintenance_workers = 0; REINDEX INDEX idx_memory_embedding_hnsw;`, ~8 min) restores self 189/200 and true 115/120 (median-of-3, gate PASS). `ALTER DATABASE ruvector SET max_parallel_maintenance_workers = 0` pins it; the sidecar's `postgresql.auto.conf` still carries the `ALTER SYSTEM` 16 for other databases.


## Routing observation gate — 2026-09-07 closeout (D-1)

Keep `[memory_learning].feed_routing = false`. The observation window is seven
complete consecutive UTC days beginning with a recorded deployed retrieval
configuration, current corpus identity and a passing recall receipt. Before
activation, retain daily recall receipts at the established >=175/200 self and
>=102/120 true bands, with no unexplained corpus/index change; confirm the existing
raw-sample and independent-trajectory promotion floors and review routing advice
against structured outcomes. Any failing day or index/model change restarts the
window. Missing receipts are missing evidence, not a passing day. The historical
2026-09-06 recall pass alone does not supply seven days of observations. Activation
is an explicit reviewed configuration change after that window, not a clock-only
flip; no live learning gate was changed in this closeout.

### Session plane cutover (ADR-2153, 2026-10-29)

The interaction plane is `agentbox-sessions` (ADR-2153): a supervised tmux-backed
daemon reconciles `[[interaction_plane.session_seeds]]` through a unix socket
at `/run/agentbox-sessions/sessions.sock` (0660, `ab-sessions`, SO_PEERCRED ACL).
Sessions are `abs_<slug>` with `@agentbox-sessions=1`; `tab0` is the external
`agentbox:0` coordinator. Window 8 runs `agentbox-sessions pick`. Provider profiles
are reconciled by `scripts/session-provision.mjs`. AoE, its default upstream,
`:9095` and the web session board are retired. The NIP-98 proxy on `:9096` keeps
its named operator routes and returns 404 for unknown routes. The old
`aoe-profiles` volume remains mounted but unused for recovery and mount-stable
activation; it must not be pruned as part of delivery.
