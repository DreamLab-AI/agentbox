#!/usr/bin/env node
/**
 * telemetry-backfill.mjs — ADR-2228: repair the stored trajectory corpus so it
 * is fit to analyse.
 *
 *   node scripts/telemetry-backfill.mjs <mode> [--apply] [--json]
 *
 *   orphans   close the legacy `status='recording'` trajectories that no writer
 *             will ever close (the current store is transactional and cannot
 *             produce them)
 *   rollups   recompute step_count / mean_quality / success from the stored rows,
 *             and add fail_steps / fail_rate; the old figures are kept under
 *             metadata.rollup_v1 so the change is reversible
 *   nul       strip NUL bytes from `result`, which made `result::jsonb` fail
 *   actions   rewrite `cd <dir> && <cmd>` / `export A=b && <cmd>` actions to the real
 *             verb. Never part of `all`; it touches ~112,000 rows and must be named
 *   derived   delete the rows the pattern distiller wrote (`patterns` table,
 *             source_db = trajectory-distillation) for labels that no longer clear
 *             its sample floor after the `actions` rewrite, then rebuild that
 *             table's own small HNSW index serially. Hand-stored patterns are
 *             never touched. Stale aggregates in `memory_entries` are counted and
 *             left in place (a bulk delete there forces the 8-minute rebuild, and
 *             nothing matches their tags). Never part of `all`
 *   all       orphans + rollups + nul
 *
 * DRY RUN BY DEFAULT: without `--apply` nothing is written and the report says
 * what would change. Every UPDATE is guarded on the value it read, so a
 * concurrent writer wins and the row is skipped, never overwritten.
 *
 * The `actions` rewrite recomputes the pattern from the stored (redacted)
 * command with the SAME commandPattern() the recorder uses, and only touches a
 * row when the PRE-ADR algorithm reproduces its stored action exactly. A row it
 * cannot reproduce is reported as approximate and left alone.
 *
 * Connection: the one pg-config path (password from the 0600 file, ADR-2015).
 */

import { createRequire } from 'node:module';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { dirname, join, resolve } from 'node:path';

const require = createRequire(import.meta.url);
const REPO_DIR = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const util = require(join(REPO_DIR, 'config', 'hooks', 'lib', 'trajectory-util.cjs'));

export const BACKFILL_TAG = 'adr-2228';
const ORPHAN_MIN_AGE = '24 hours'; // never touch a trajectory that may still be recording
const ACTION_PAGE = 2000;

// ── pure helpers (unit-tested) ────────────────────────────────────────────────

/** Recursively drop NUL bytes from every string in a parsed JSON value. */
export function deepStripNul(v) {
  if (typeof v === 'string') return util.stripNul(v);
  if (Array.isArray(v)) return v.map(deepStripNul);
  if (v && typeof v === 'object') {
    const out = {};
    for (const [k, x] of Object.entries(v)) out[util.stripNul(k)] = deepStripNul(x);
    return out;
  }
  return v;
}

/** The row-derived rollup fields, from `{n, mq, f}` aggregated over a trajectory's steps. */
export function rowsRollup({ n, mq, f }) {
  return {
    step_count: n,
    mean_quality: mq,
    fail_steps: f,
    fail_rate: n > 0 ? f / n : 0,
    rollup_basis: 'rows',
  };
}

// The redactor's placeholders (`<redacted>`, `<redacted-b64>`, `<redacted-hex>`) contain
// angle brackets, so recomputing a pattern from a REDACTED command invents a `redirect`
// marker the original (unredacted) command never had: 6,827 of 6,830 otherwise-exact
// rows differed on that alone. A placeholder replaced a single token, so swapping it for a
// bracket-free word restores the original token structure.
const PLACEHOLDER = /<redacted(?:-[a-z0-9]+)?>/g;
const TRUNCATION_CAP = 4000; // util.redact() cuts a command here, so its shape is unknowable

/**
 * Plan one `actions` row. `exact` is whether the pre-ADR algorithm reproduces the
 * stored action from the stored command: only an exact row is safe to rewrite.
 * @returns {{ next: (string|null), exact: boolean, changed: boolean, reason: (string|null) }}
 */
export function planAction(stored, resultText) {
  let command;
  try { command = JSON.parse(resultText).command; } catch { return { next: null, exact: false, changed: false, reason: 'result-unparsable' }; }
  if (typeof command !== 'string') return { next: null, exact: false, changed: false, reason: 'no-command' };
  const truncated = command.length >= TRUNCATION_CAP;
  const neutral = command.replace(PLACEHOLDER, 'REDACTED');
  const legacy = util.commandPatternLegacy(neutral);
  const next = util.commandPattern(neutral);
  const exact = legacy === stored;
  if (!exact) return { next, exact, changed: false, reason: truncated ? 'truncated' : 'legacy-mismatch' };
  return { next, exact, changed: next != null && next !== stored, reason: null };
}

// ── modes ─────────────────────────────────────────────────────────────────────

const AGG = `SELECT count(*)::int AS n,
                    avg(quality)::double precision AS mq,
                    (count(*) FILTER (WHERE quality = 0))::int AS f,
                    max(created_at) AS last_at
               FROM trajectory_steps WHERE trajectory_id = t.id`;

export async function orphans(pool, { apply }) {
  const { rows } = await pool.query(
    `SELECT t.id, t.started_at, s.n, s.mq, s.f, s.last_at
       FROM trajectories t LEFT JOIN LATERAL (${AGG}) s ON true
      WHERE t.status = 'recording' AND t.ended_at IS NULL
        AND t.started_at < now() - interval '${ORPHAN_MIN_AGE}'`);
  const closable = rows.filter((r) => r.n > 0);
  const out = { mode: 'orphans', found: rows.length, closable: closable.length, no_steps: rows.length - closable.length, applied: 0, skipped: 0 };
  if (!apply) return out;
  for (const r of closable) {
    const patch = { ...rowsRollup(r), backfilled_by: BACKFILL_TAG, prior_status: 'recording' };
    const res = await pool.query(
      `UPDATE trajectories
          SET status = 'complete', ended_at = COALESCE(ended_at, $2), success = $3,
              metadata = COALESCE(metadata, '{}'::jsonb) || $4::jsonb
        WHERE id = $1 AND status = 'recording'`,
      [r.id, r.last_at, r.mq >= 0.5, JSON.stringify(patch)]);
    if (res.rowCount === 1) out.applied++; else out.skipped++;
  }
  return out;
}

export async function rollups(pool, { apply }) {
  const { rows } = await pool.query(
    `SELECT t.id, t.success,
            (t.metadata->>'step_count')::int AS old_n,
            (t.metadata->>'mean_quality')::double precision AS old_mq,
            (t.metadata ? 'rollup_v1') AS has_v1,
            s.n, s.mq, s.f
       FROM trajectories t JOIN LATERAL (${AGG}) s ON s.n > 0
      WHERE t.status = 'complete'
        AND COALESCE(t.metadata->>'rollup_basis', '') <> 'rows'`);
  const drifting = rows.filter((r) => r.old_n != null && r.old_n !== r.n);
  const out = {
    mode: 'rollups', to_update: rows.length, step_count_drift: drifting.length,
    phantom_steps: drifting.reduce((a, r) => a + Math.max(0, r.old_n - r.n), 0),
    label_flips: rows.filter((r) => (r.mq >= 0.5) !== r.success).length,
    applied: 0, skipped: 0,
  };
  if (!apply) return out;
  for (const r of rows) {
    const patch = { ...rowsRollup(r), backfilled_by: BACKFILL_TAG };
    if (!r.has_v1) patch.rollup_v1 = { step_count: r.old_n, mean_quality: r.old_mq, success: r.success };
    const res = await pool.query(
      `UPDATE trajectories
          SET success = $2, metadata = COALESCE(metadata, '{}'::jsonb) || $3::jsonb
        WHERE id = $1 AND status = 'complete'
          AND COALESCE(metadata->>'rollup_basis', '') <> 'rows'`,
      [r.id, r.mq >= 0.5, JSON.stringify(patch)]);
    if (res.rowCount === 1) out.applied++; else out.skipped++;
  }
  return out;
}

export async function nul(pool, { apply }) {
  // The LIKE only pre-filters: in SQL the pattern is the six characters \u0000, which matches BOTH
  // a real NUL (serialised as that JSON escape) and a command that merely CONTAINS the text
  // `\u0000` (serialised as \\u0000). Live, 21 of 23 matches were the harmless second kind and only
  // 2 held a real NUL, so a row is rewritten only when stripping actually changes it.
  const { rows } = await pool.query(`SELECT id, result FROM trajectory_steps WHERE result LIKE '%\\\\u0000%'`);
  const out = { mode: 'nul', matched: rows.length, real_nul: 0, benign_literal: 0, unparsable: 0, applied: 0, skipped: 0 };
  for (const r of rows) {
    let parsed;
    try { parsed = JSON.parse(r.result); } catch { out.unparsable++; continue; }
    const stripped = deepStripNul(parsed);
    if (JSON.stringify(stripped) === JSON.stringify(parsed)) { out.benign_literal++; continue; }
    out.real_nul++;
    if (!apply) continue;
    const fixed = JSON.stringify({ ...stripped, nul_stripped: BACKFILL_TAG });
    const res = await pool.query(`UPDATE trajectory_steps SET result = $1 WHERE id = $2 AND result = $3`, [fixed, r.id, r.result]);
    if (res.rowCount === 1) out.applied++; else out.skipped++;
  }
  return out;
}

export async function actions(pool, { apply }) {
  const out = {
    mode: 'actions', rows_scanned: 0, would_change: 0, unchanged: 0,
    approximate_left_alone: 0, left_alone_truncated: 0, unparsable: 0,
    shape_only: 0, verb_changed: 0, applied: 0, skipped: 0, by_old_head: {}, new_heads: {},
  };
  let last = '';
  for (;;) {
    const { rows } = await pool.query(
      `SELECT id, action, result FROM trajectory_steps WHERE id > $1 ORDER BY id LIMIT ${ACTION_PAGE}`, [last]);
    if (!rows.length) break;
    for (const r of rows) {
      last = r.id; out.rows_scanned++;
      const p = planAction(r.action, r.result);
      if (p.reason === 'result-unparsable' || p.reason === 'no-command') { out.unparsable++; continue; }
      if (!p.exact) {
        // Only rows the new rule WOULD have changed are a concern; a mismatch on a row it would
        // leave alone is irrelevant, so count it only when the new label differs.
        if (p.next != null && p.next !== r.action) {
          out.approximate_left_alone++;
          if (p.reason === 'truncated') out.left_alone_truncated++;
        }
        continue;
      }
      if (!p.changed) { out.unchanged++; continue; }
      const oldHead = String(r.action).split(' ')[0];
      const head = String(p.next).split(' ')[0];
      out.would_change++;
      // shape_only: same verb, the `chain` marker contributed by the prelude's own `;`/`&&` is gone.
      // verb_changed: the real verb was hidden behind a prelude, or leaked from a split `$( … )`
      // assignment (legacy verbs such as `-d`, `-i`, `+%s);`).
      if (oldHead === head) out.shape_only++; else out.verb_changed++;
      out.by_old_head[oldHead] = (out.by_old_head[oldHead] || 0) + 1;
      out.new_heads[head] = (out.new_heads[head] || 0) + 1;
      if (apply) {
        const res = await pool.query(`UPDATE trajectory_steps SET action = $1 WHERE id = $2 AND action = $3`, [p.next, r.id, r.action]);
        if (res.rowCount === 1) out.applied++; else out.skipped++;
      }
    }
  }
  const top = (o, n) => Object.fromEntries(Object.entries(o).sort((x, y) => y[1] - x[1]).slice(0, n));
  out.by_old_head = top(out.by_old_head, 8);
  out.new_heads = top(out.new_heads, 15);
  return out;
}

// ── derived ───────────────────────────────────────────────────────────────────
// The distiller content-addresses a pattern by its action label and never deletes,
// so a label that the `actions` rewrite emptied keeps its old row for ever. A row is
// stale when the distiller would not write it today: its label has fewer graded
// steps than the sample floor.

const DISTILL_SOURCE = 'trajectory-distillation';
const LIVE_CTE = `WITH live AS (
    SELECT action, count(*)::int AS n FROM trajectory_steps
     WHERE action IS NOT NULL AND action <> '' AND quality IS NOT NULL GROUP BY action)`;

function sampleFloor(opts) {
  for (const v of [opts && opts.floor, process.env.RUVECTOR_PATTERN_DISTILL_MIN_SAMPLES, process.env.RUVECTOR_AGGREGATE_MIN_SAMPLES]) {
    const n = parseInt(v, 10);
    if (Number.isFinite(n) && n >= 1) return n;
  }
  return 20;   // [memory_learning].aggregate_min_samples
}

export async function derived(pool, opts = {}) {
  const floor = sampleFloor(opts);
  const { rows: stale } = await pool.query(
    `${LIVE_CTE}
     SELECT p.id, p.type, p.metadata->>'cluster_key' AS action, COALESCE(l.n, 0) AS n_now
       FROM patterns p LEFT JOIN live l ON l.action = p.metadata->>'cluster_key'
      WHERE p.source_db = '${DISTILL_SOURCE}' AND COALESCE(l.n, 0) < $1
      ORDER BY p.id`, [floor]);
  const { rows: [tot] } = await pool.query(
    `SELECT count(*)::int AS total FROM patterns WHERE source_db = '${DISTILL_SOURCE}'`);
  // Report only. The effectiveness aggregates live in memory_entries and are written
  // through the governed store; this tool never writes that table (I03).
  const { rows: [agg] } = await pool.query(
    `WITH live AS (SELECT DISTINCT 'action:' || action AS tag FROM trajectory_steps)
     SELECT count(*)::int AS total, (count(*) FILTER (WHERE l.tag IS NULL))::int AS stale
       FROM memory_entries m LEFT JOIN live l ON l.tag = m.metadata->'tags'->>0
      WHERE m.namespace = 'memory-learning-aggregates' AND m.key LIKE 'effectiveness-%'`);
  const byType = {};
  for (const r of stale) byType[r.type] = (byType[r.type] || 0) + 1;
  const out = {
    mode: 'derived', floor, distilled_total: tot ? tot.total : 0, stale: stale.length,
    stale_by_type: Object.fromEntries(Object.entries(byType).sort((x, y) => y[1] - x[1]).slice(0, 12)),
    aggregates_total: agg ? agg.total : 0, aggregates_stale_left_in_place: agg ? agg.stale : 0,
    applied: 0, reindexed: false,
  };
  if (!opts.apply || !stale.length) return out;
  // One statement: the floor is evaluated again at delete time, so a label that has
  // since gained evidence keeps its row.
  const res = await pool.query(
    `${LIVE_CTE}
     DELETE FROM patterns p
      WHERE p.id = ANY($1::text[]) AND p.source_db = '${DISTILL_SOURCE}'
        AND COALESCE((SELECT l.n FROM live l WHERE l.action = p.metadata->>'cluster_key'), 0) < $2`,
    [stale.map((r) => r.id), floor]);
  out.applied = res.rowCount || 0;
  if (out.applied > 0) {
    // Index law: after a bulk delete, a non-concurrent, serial rebuild. One simple-protocol
    // message so the three statements share a connection.
    await pool.query('SET max_parallel_maintenance_workers = 0; REINDEX INDEX idx_patterns_embedding_hnsw; RESET max_parallel_maintenance_workers');
    out.reindexed = true;
  }
  return out;
}

export const MODES = { orphans, rollups, nul, actions, derived };
export const ALL = ['orphans', 'rollups', 'nul'];

// ── CLI ───────────────────────────────────────────────────────────────────────

const PG_SEARCH_PATHS = [
  join(REPO_DIR, 'management-api', 'node_modules', 'pg'),
  '/home/devuser/workspace/.claude-pg/node_modules/pg',
  '/opt/agentbox/management-api/node_modules/pg',
  'pg',
];
function makePool() {
  const { pgPoolConfig } = require(join(REPO_DIR, 'management-api', 'lib', 'pg-config.js'));
  let Pg;
  for (const p of PG_SEARCH_PATHS) { try { Pg = require(p); break; } catch { /* next */ } }
  if (!Pg) throw new Error(`pg module not found in: ${PG_SEARCH_PATHS.join(', ')}`);
  return new Pg.Pool({ ...pgPoolConfig(), max: 2, connectionTimeoutMillis: 5000 });
}

async function main(argv) {
  const args = argv.slice(2);
  const apply = args.includes('--apply');
  const json = args.includes('--json');
  const mode = args.find((a) => !a.startsWith('--'));
  const todo = mode === 'all' ? ALL : (MODES[mode] ? [mode] : null);
  if (!todo) {
    process.stderr.write('usage: telemetry-backfill.mjs <orphans|rollups|nul|actions|derived|all> [--apply] [--json]\n');
    return 2;
  }
  const pool = makePool();
  try {
    for (const m of todo) {
      const report = await MODES[m](pool, { apply });
      report.dry_run = !apply;
      process.stdout.write(json ? `${JSON.stringify(report)}\n` : `${m}${apply ? ' (APPLIED)' : ' (dry run)'}: ${JSON.stringify(report)}\n`);
    }
  } finally {
    await pool.end();
  }
  return 0;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  main(process.argv).then((c) => process.exit(c), (e) => { process.stderr.write(`telemetry-backfill: ${e.message}\n`); process.exit(1); });
}
