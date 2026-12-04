-- ADR-2228 — the trajectory corpus as an analysis surface.
--
-- Read-only views over `trajectories` / `trajectory_steps` and two pure helper
-- functions. Nothing here writes to a table, touches `memory_entries` or the HNSW
-- index, so none of the index-law rebuilds apply. Idempotent (CREATE OR REPLACE);
-- remove with scripts/sql/telemetry-corpus-views.down.sql.
--
--   docker exec -i ruvector-postgres psql -U ruvector -d ruvector -v ON_ERROR_STOP=1 \
--     < scripts/sql/telemetry-corpus-views.sql
--
-- What the views correct for (all measured on the live sidecar, 2026-12-02):
--   * the same tool_use graded under more than one trajectory (resume / fork re-emit
--     history): 1,304 extra rows. The step id is `<trajectory>:step-<sha12(tool_use_id)>`,
--     so the suffix identifies the call; the FIRST occurrence is kept.
--   * `result` is text, and a NUL byte made `result::jsonb` fail, so the cast is guarded.
--   * `trajectories.success` is NOT an outcome label: it is `mean quality >= 0.5`, true
--     for 96% of sessions, and 123 of the 131 false ones have <= 3 steps. Use the
--     step-level `failed` flag and the features below.
--   * `quality` takes only three values (1.0 clean, 0.85 success with stderr, 0.0 failed).
--     `failed` is the honest column; do not average `quality` as if it were continuous.
--   * rows recorded before the ADR-2228 backfill keep `cd <dir> &&` as their verb;
--     `cd_headed` marks them so an analysis can exclude or report them.

-- A cast that returns NULL instead of aborting the query on bad JSON.
CREATE OR REPLACE FUNCTION telemetry_try_jsonb(t text) RETURNS jsonb
LANGUAGE plpgsql IMMUTABLE PARALLEL SAFE AS $$
BEGIN
  RETURN t::jsonb;
EXCEPTION WHEN others THEN
  RETURN NULL;
END $$;

-- Lower bound of the Wilson score interval for k events in n trials (z = 1.96).
-- With k = failures it reads "the failure rate is at least this, with 95% confidence",
-- which keeps a label seen twice from outranking one seen two thousand times.
CREATE OR REPLACE FUNCTION telemetry_wilson_lower(k bigint, n bigint) RETURNS double precision
LANGUAGE sql IMMUTABLE PARALLEL SAFE AS $$
  SELECT CASE WHEN n <= 0 THEN 0::double precision ELSE
    ((k::double precision / n) + 1.9208 / n
       - 1.96 * sqrt(((k::double precision / n) * (1 - k::double precision / n) + 0.9604 / n) / n))
    / (1 + 3.8416 / n)
  END
$$;

-- One row per distinct tool call.
CREATE OR REPLACE VIEW telemetry_steps_clean AS
SELECT DISTINCT ON (split_part(s.id, ':step-', 2))
       s.id,
       s.trajectory_id,
       s.step_order,
       s.action,
       regexp_replace(s.action, ' \[.*$', '')        AS label,       -- `git commit`, `grep`
       split_part(s.action, ' ', 1)                  AS verb,        -- `git`, `grep`
       s.quality,
       (s.quality = 0)                               AS failed,
       s.duration_ms,
       s.created_at,
       (s.action LIKE 'cd %')                        AS cd_headed,   -- pre-backfill vocabulary
       j.r->>'error_class'                           AS error_class, -- NULL on rows recorded before ADR-2228
       j.r->>'failure_mode'                          AS failure_mode,
       (j.r->>'token_count')::bigint                 AS token_count, -- whole assistant turn; shared by sibling calls
       -- What kind of failure a failed step is. `never-ran`: the call was not executed (refused
       -- by the harness, rejected by the operator, or cancelled with a sibling call), which says
       -- nothing about the command itself. `silent-exit`: a
       -- non-zero exit with no output, usually a probe answering "no" (grep, test, pkill).
       -- `unknown`: recorded before ADR-2228, so no class exists. NULL on a step that did not fail.
       -- Appended last: CREATE OR REPLACE VIEW can add a column only at the end.
       CASE WHEN s.quality IS DISTINCT FROM 0                THEN NULL
            WHEN j.r->>'error_class' IS NULL                 THEN 'unknown'
            WHEN j.r->>'error_class' LIKE 'not-executed-%'   THEN 'never-ran'
            WHEN j.r->>'error_class' = 'nonzero-silent'      THEN 'silent-exit'
            ELSE 'ran-and-failed' END                AS failure_kind
  FROM trajectory_steps s
  LEFT JOIN LATERAL (SELECT telemetry_try_jsonb(s.result) AS r) j ON true
 ORDER BY split_part(s.id, ':step-', 2), s.created_at, s.id;

-- Per-label outcomes: which commands fail, with how much evidence.
CREATE OR REPLACE VIEW telemetry_label_outcomes AS
SELECT label,
       count(*)                                                    AS n,
       count(DISTINCT trajectory_id)                               AS trajectories,
       count(*) FILTER (WHERE failed)                              AS fails,
       (count(*) FILTER (WHERE failed))::double precision / count(*) AS fail_rate,
       telemetry_wilson_lower(count(*) FILTER (WHERE failed), count(*)) AS fail_rate_wilson_lower,
       percentile_cont(0.5) WITHIN GROUP (ORDER BY duration_ms)    AS median_duration_ms,
       count(*) FILTER (WHERE cd_headed)                           AS cd_headed_rows,
       -- `fails` split by kind. Only `fails_ran` is evidence against the command itself.
       count(*) FILTER (WHERE failure_kind = 'ran-and-failed')     AS fails_ran,
       count(*) FILTER (WHERE failure_kind = 'never-ran')          AS fails_never_ran,
       count(*) FILTER (WHERE failure_kind = 'silent-exit')        AS fails_silent,
       count(*) FILTER (WHERE failure_kind = 'unknown')            AS fails_unknown
  FROM telemetry_steps_clean
 GROUP BY label;

-- Which label follows which, and how often the second one fails.
CREATE OR REPLACE VIEW telemetry_label_bigrams AS
SELECT prev_label,
       label,
       count(*)                                                    AS n,
       count(*) FILTER (WHERE failed)                              AS fails,
       (count(*) FILTER (WHERE failed))::double precision / count(*) AS fail_rate,
       telemetry_wilson_lower(count(*) FILTER (WHERE failed), count(*)) AS fail_rate_wilson_lower
  FROM (SELECT label, failed,
               lag(label) OVER (PARTITION BY trajectory_id ORDER BY step_order, created_at) AS prev_label
          FROM telemetry_steps_clean) x
 WHERE prev_label IS NOT NULL
 GROUP BY prev_label, label;

-- One row per trajectory: the features a clustering step would start from.
CREATE OR REPLACE VIEW telemetry_trajectory_features AS
WITH o AS (
  SELECT c.*,
         lag(c.label)  OVER w AS prev_label,
         lag(c.failed) OVER w AS prev_failed
    FROM telemetry_steps_clean c
  WINDOW w AS (PARTITION BY c.trajectory_id ORDER BY c.step_order, c.created_at)
), isl AS (   -- gaps-and-islands: consecutive failures share a group id
  SELECT o.*,
         sum((NOT o.failed)::int) OVER (PARTITION BY o.trajectory_id ORDER BY o.step_order, o.created_at) AS grp
    FROM o
), streaks AS (
  SELECT trajectory_id, max(len) AS max_fail_streak
    FROM (SELECT trajectory_id, grp, count(*) AS len FROM isl WHERE failed GROUP BY trajectory_id, grp) z
   GROUP BY trajectory_id
), agg AS (
  SELECT trajectory_id,
         count(*)                                                        AS n_steps,
         count(*) FILTER (WHERE failed)                                  AS fail_steps,
         count(*) FILTER (WHERE prev_failed AND label = prev_label)      AS retry_after_fail,
         count(DISTINCT label)                                           AS distinct_labels,
         percentile_cont(0.5) WITHIN GROUP (ORDER BY duration_ms)        AS median_duration_ms,
         extract(epoch FROM (max(created_at) - min(created_at)))         AS span_s,
         (count(*) FILTER (WHERE cd_headed))::double precision / count(*) AS cd_headed_share,
         min(step_order) FILTER (WHERE failed)                           AS first_fail_step
    FROM isl
   GROUP BY trajectory_id
)
SELECT t.id                                   AS trajectory_id,
       t.started_at,
       t.success                              AS rollup_label,     -- NOT an outcome label; see header
       a.n_steps,
       a.fail_steps,
       a.fail_steps::double precision / a.n_steps AS fail_rate,
       a.retry_after_fail,
       coalesce(s.max_fail_streak, 0)         AS max_fail_streak,
       a.distinct_labels,
       a.median_duration_ms,
       a.span_s,
       a.cd_headed_share,
       a.first_fail_step
  FROM trajectories t
  JOIN agg a ON a.trajectory_id = t.id
  LEFT JOIN streaks s ON s.trajectory_id = t.id;

COMMENT ON VIEW telemetry_steps_clean IS 'ADR-2228: one row per distinct tool call (deduplicated across resumed trajectories), NUL-safe.';
COMMENT ON VIEW telemetry_label_outcomes IS 'ADR-2228: per-label failure counts with a Wilson lower bound.';
COMMENT ON VIEW telemetry_label_bigrams IS 'ADR-2228: label-to-label transitions with the failure rate of the second step.';
COMMENT ON VIEW telemetry_trajectory_features IS 'ADR-2228: per-trajectory features (fail streak, retries, label diversity). rollup_label is not an outcome label.';
