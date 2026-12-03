// ADR-2228 — scripts/telemetry-backfill.mjs. node:test, no database: a recording
// fake pool stands in for Postgres. What is pinned here is the safety contract:
// a dry run never writes, every write is guarded on the value it read, a row the
// old algorithm cannot reproduce is left alone, and a row without a leading `cd`
// is never rewritten.

import test from 'node:test';
import assert from 'node:assert/strict';
import {
  deepStripNul, rowsRollup, planAction, orphans, rollups, nul, actions, derived, ALL, BACKFILL_TAG,
} from '../scripts/telemetry-backfill.mjs';

/** A pool that records every statement and answers from a list of [matcher, handler]. */
function fakePool(routes) {
  const calls = [];
  return {
    calls,
    writes: () => calls.filter((c) => /^\s*UPDATE/i.test(c.sql)),
    async query(sql, params = []) {
      calls.push({ sql: sql.replace(/\s+/g, ' ').trim(), params });
      for (const [re, fn] of routes) if (re.test(sql)) return fn(sql, params);
      return { rows: [], rowCount: 0 };
    },
  };
}
const upd = () => ({ rows: [], rowCount: 1 });
const cmdResult = (command) => JSON.stringify({ outcome: 'success', command });

test('deepStripNul removes NULs from nested keys and values and leaves the rest', () => {
  assert.deepEqual(deepStripNul({ a: 'x\u0000y', 'k\u0000': ['p\u0000', 3, { z: 'q\u0000' }], n: null }),
    { a: 'xy', k: ['p', 3, { z: 'q' }], n: null });
});

test('rowsRollup derives fail_rate and marks its basis', () => {
  assert.deepEqual(rowsRollup({ n: 4, mq: 0.7, f: 1 }),
    { step_count: 4, mean_quality: 0.7, fail_steps: 1, fail_rate: 0.25, rollup_basis: 'rows' });
  assert.equal(rowsRollup({ n: 0, mq: null, f: 0 }).fail_rate, 0);
});

test('planAction: a cd-headed row the old algorithm reproduces is rewritten to the real verb', () => {
  const cmd = 'cd /x && grep -rn foo src';
  const stored = 'cd [args:5 flags:1 chain]';
  assert.deepEqual(planAction(stored, cmdResult(cmd)),
    { next: 'grep [args:2 flags:1]', exact: true, changed: true, reason: null });
});

test('planAction: a lone cd is exact but unchanged', () => {
  const p = planAction('cd [args:1 flags:0]', cmdResult('cd /tmp'));
  assert.equal(p.exact, true);
  assert.equal(p.changed, false);
});

test('planAction: a row whose stored action the old algorithm cannot reproduce is approximate and not changed', () => {
  const p = planAction('cd [args:99 flags:9 chain]', cmdResult('cd /x && ls'));
  assert.equal(p.exact, false);
  assert.equal(p.changed, false);
  assert.equal(p.reason, 'legacy-mismatch');
});

test('planAction: a redaction placeholder does not invent a redirect marker (6,827 live rows)', () => {
  // Stored from the RAW command (no `<`), recomputed from the redacted one (has `<redacted-b64>`).
  const raw = 'cd /x && curl -H token abcdef https://x.test';
  const stored = 'cd [args:6 flags:1 chain]'; // what the recorder stored for `raw`
  assert.equal(planAction(stored, cmdResult('cd /x && curl -H token <redacted-b64> https://x.test')).exact, true);
  assert.equal(planAction(stored, cmdResult('cd /x && curl -H token <redacted> https://x.test')).exact, true);
  assert.equal(planAction(stored, cmdResult('cd /x && curl -H token <redacted-hex> https://x.test')).exact, true);
  assert.ok(raw.length > 0);
});

test('planAction: a command cut at the redaction cap is reported as truncated, never rewritten', () => {
  const long = `cd /x && echo ${'a'.repeat(4100)}`;
  const p = planAction('cd [args:2 flags:0 chain]', cmdResult(long));
  assert.equal(p.exact, false);
  assert.equal(p.changed, false);
  assert.equal(p.reason, 'truncated');
});

test('planAction: unparsable or command-less results are reported, never guessed', () => {
  assert.equal(planAction('cd [args:1 flags:0]', '{not json').reason, 'result-unparsable');
  assert.equal(planAction('cd [args:1 flags:0]', JSON.stringify({ outcome: 'x' })).reason, 'no-command');
});

test('planAction: a non-cd row is never changed (the vocabulary is byte-identical there)', () => {
  for (const cmd of ['git status', 'grep -rn foo src | head', 'sed -i s/a/b/ f.txt', 'cat a.txt']) {
    const stored = planAction('x', cmdResult(cmd)).next; // what the recorder would have stored
    const p = planAction(stored, cmdResult(cmd));
    assert.equal(p.exact, true, cmd);
    assert.equal(p.changed, false, cmd);
  }
});

test('orphans: a dry run reports and writes nothing', async () => {
  const pool = fakePool([[/FROM trajectories t LEFT JOIN LATERAL/, () => ({ rows: [
    { id: 'a', n: 10, mq: 0.9, f: 1, last_at: '2026-10-02' }, { id: 'b', n: 0, mq: null, f: 0, last_at: null }] })]]);
  const r = await orphans(pool, { apply: false });
  assert.equal(r.found, 2); assert.equal(r.closable, 1); assert.equal(r.no_steps, 1);
  assert.equal(pool.writes().length, 0);
});

test('orphans: apply closes only trajectories with steps, guarded on status = recording', async () => {
  const pool = fakePool([
    [/FROM trajectories t LEFT JOIN LATERAL/, () => ({ rows: [
      { id: 'a', n: 10, mq: 0.9, f: 1, last_at: '2026-10-02' }, { id: 'b', n: 0, mq: null, f: 0, last_at: null }] })],
    [/^\s*UPDATE trajectories/, upd]]);
  const r = await orphans(pool, { apply: true });
  assert.equal(r.applied, 1);
  const [w] = pool.writes();
  assert.match(w.sql, /WHERE id = \$1 AND status = 'recording'/);
  assert.equal(w.params[0], 'a');
  assert.equal(w.params[2], true);
  const patch = JSON.parse(w.params[3]);
  assert.equal(patch.backfilled_by, BACKFILL_TAG);
  assert.equal(patch.prior_status, 'recording');
  assert.equal(patch.rollup_basis, 'rows');
});

test('rollups: counts phantom steps and label flips, and keeps the old figures under rollup_v1', async () => {
  const rows = [
    { id: 'a', success: true, old_n: 30, old_mq: 0.9, has_v1: false, n: 10, mq: 0.9, f: 1 },
    { id: 'b', success: true, old_n: 5, old_mq: 0.9, has_v1: true, n: 5, mq: 0.4, f: 3 },
  ];
  const pool = fakePool([[/JOIN LATERAL/, () => ({ rows })], [/^\s*UPDATE trajectories/, upd]]);
  const dry = await rollups(pool, { apply: false });
  assert.equal(dry.to_update, 2); assert.equal(dry.step_count_drift, 1);
  assert.equal(dry.phantom_steps, 20); assert.equal(dry.label_flips, 1);
  assert.equal(pool.writes().length, 0);

  const done = await rollups(pool, { apply: true });
  assert.equal(done.applied, 2);
  const [a, b] = pool.writes();
  assert.deepEqual(JSON.parse(a.params[2]).rollup_v1, { step_count: 30, mean_quality: 0.9, success: true });
  assert.equal(JSON.parse(b.params[2]).rollup_v1, undefined, 'an existing rollup_v1 is never overwritten');
  assert.equal(b.params[1], false);
  assert.match(a.sql, /COALESCE\(metadata->>'rollup_basis', ''\) <> 'rows'/, 'the write re-checks that the row is still unconverted');
});

test('nul: strips a REAL NUL, marks the row, and guards the write on the text it read', async () => {
  const before = JSON.stringify({ command: 'echo a\u0000b', outcome: 'success' });
  const pool = fakePool([[/FROM trajectory_steps WHERE result LIKE/, () => ({ rows: [{ id: 's1', result: before }] })],
    [/^\s*UPDATE trajectory_steps/, upd]]);
  const dry = await nul(pool, { apply: false });
  assert.equal(dry.matched, 1); assert.equal(dry.real_nul, 1); assert.equal(pool.writes().length, 0);
  const r = await nul(pool, { apply: true });
  assert.equal(r.applied, 1);
  const [w] = pool.writes();
  assert.match(w.sql, /AND result = \$3/);
  assert.equal(w.params[2], before);
  assert.equal(JSON.parse(w.params[0]).command, 'echo ab');
  assert.equal(JSON.parse(w.params[0]).nul_stripped, BACKFILL_TAG);
  assert.ok(!w.params[0].includes('\\u0000'));
});

test('nul: a command that merely CONTAINS the text \\u0000 is left alone (21 of 23 live matches)', async () => {
  // JSON.stringify of the six literal characters backslash-u-0-0-0-0 is backslash-backslash-u0000.
  const benign = JSON.stringify({ command: 'node -e "src.includes(\'\\\\u0000\')"', outcome: 'success' });
  assert.ok(benign.includes('\\\\u0000'), 'fixture really has the escaped-backslash form');
  const pool = fakePool([[/FROM trajectory_steps WHERE result LIKE/, () => ({ rows: [{ id: 's2', result: benign }] })],
    [/^\s*UPDATE trajectory_steps/, upd]]);
  const r = await nul(pool, { apply: true });
  assert.equal(r.matched, 1);
  assert.equal(r.benign_literal, 1);
  assert.equal(r.real_nul, 0);
  assert.equal(pool.writes().length, 0, 'a harmless row is never rewritten or marked');
});

test('actions: only exact rows change, in pages, guarded on the old action; every change is classified', async () => {
  const rows = [
    { id: '1', action: 'cd [args:5 flags:1 chain]', result: cmdResult('cd /x && grep -rn foo src') },
    { id: '2', action: 'cd [args:1 flags:0]', result: cmdResult('cd /tmp') },
    { id: '3', action: 'cd [args:99 flags:9 chain]', result: cmdResult('cd /x && ls') },
    { id: '4', action: 'cd [args:1 flags:0]', result: '{broken' },
    { id: '5', action: 'export [args:4 flags:0 chain]', result: cmdResult('export A=1 && make test') },
    { id: '6', action: 'git status [args:1 flags:0]', result: cmdResult('git status') },
    { id: '7', action: 'cat [args:1 flags:0]', result: cmdResult('cat a.txt') },
    // same verb, only the prelude's own `;` stops being a `chain` marker
    { id: '8', action: 'grep [args:2 flags:0 chain]', result: cmdResult('FOO=x; grep a b') },
  ];
  let served = false;
  const pool = fakePool([
    [/FROM trajectory_steps WHERE id > \$1/, () => { if (served) return { rows: [] }; served = true; return { rows }; }],
    [/^\s*UPDATE trajectory_steps/, upd]]);
  const dry = await actions(pool, { apply: false });
  assert.equal(dry.rows_scanned, 8);
  assert.equal(dry.would_change, 3);                       // cd row, export row, shape-only row
  assert.equal(dry.verb_changed, 2);
  assert.equal(dry.shape_only, 1);
  assert.equal(dry.unchanged, 3);                          // lone cd, git, cat
  assert.equal(dry.approximate_left_alone, 1);             // row 3: old algorithm cannot reproduce it
  assert.equal(dry.unparsable, 1);
  assert.deepEqual(dry.new_heads, { grep: 2, make: 1 });
  assert.equal(pool.writes().length, 0, 'a dry run writes nothing');

  served = false;
  const done = await actions(pool, { apply: true });
  assert.equal(done.applied, 3);
  const [w1, w2, w3] = pool.writes();
  assert.match(w1.sql, /WHERE id = \$2 AND action = \$3/);
  assert.deepEqual(w1.params, ['grep [args:2 flags:1]', '1', 'cd [args:5 flags:1 chain]']);
  assert.deepEqual(w2.params, ['make test [args:1 flags:0]', '5', 'export [args:4 flags:0 chain]']);
  assert.deepEqual(w3.params, ['grep [args:2 flags:0]', '8', 'grep [args:2 flags:0 chain]']);
});

test('actions: a write that finds the action already changed under it is skipped, not overwritten', async () => {
  let served = false;
  const rows = [{ id: '1', action: 'cd [args:5 flags:1 chain]', result: cmdResult('cd /x && grep -rn foo src') }];
  const pool = fakePool([
    [/FROM trajectory_steps WHERE id > \$1/, () => { if (served) return { rows: [] }; served = true; return { rows }; }],
    [/^\s*UPDATE trajectory_steps/, () => ({ rows: [], rowCount: 0 })]]);
  const r = await actions(pool, { apply: true });
  assert.equal(r.applied, 0);
  assert.equal(r.skipped, 1);
});

// ── derived: rows the distiller wrote from labels that no longer clear its floor ──

const staleRows = [
  { id: 'distilled-sha256-12-aaaaaaaaaaaa', type: 'cd', action: 'cd [args:12 flags:4 pipe,chain]', n_now: 0 },
  { id: 'distilled-sha256-12-bbbbbbbbbbbb', type: 'cd', action: 'cd [args:3 flags:0 chain]', n_now: 4 },
];
const derivedRoutes = (del) => [
  [/^\s*WITH live AS[\s\S]*SELECT p\.id/, () => ({ rows: staleRows })],
  [/SELECT count\(\*\)::int AS total FROM patterns/, () => ({ rows: [{ total: 1071 }] })],
  [/FROM memory_entries m/, () => ({ rows: [{ total: 150, stale: 6 }] })],
  [/DELETE FROM patterns/, del],
];

test('derived: a dry run reports stale distilled patterns and deletes nothing', async () => {
  const pool = fakePool(derivedRoutes(() => { throw new Error('must not delete'); }));
  const r = await derived(pool, { apply: false, floor: 20 });
  assert.equal(r.distilled_total, 1071);
  assert.equal(r.stale, 2);
  assert.equal(r.floor, 20);
  assert.deepEqual(r.stale_by_type, { cd: 2 });
  assert.equal(r.applied, 0);
  assert.equal(r.reindexed, false);
  assert.ok(!pool.calls.some((c) => /DELETE|REINDEX/i.test(c.sql)));
});

test('derived: apply deletes only distilled rows, re-checks the floor in the DELETE, then rebuilds the index serially', async () => {
  const pool = fakePool(derivedRoutes(() => ({ rows: [], rowCount: 2 })));
  const r = await derived(pool, { apply: true, floor: 20 });
  assert.equal(r.applied, 2);
  assert.equal(r.reindexed, true);
  const del = pool.calls.find((c) => /DELETE FROM patterns/.test(c.sql));
  assert.match(del.sql, /source_db = 'trajectory-distillation'/);      // never a hand-stored (`manual`) pattern
  assert.match(del.sql, /WITH live AS/);                               // the floor is re-evaluated at delete time
  assert.match(del.sql, /< \$2/);
  assert.deepEqual(del.params, [staleRows.map((x) => x.id), 20]);
  assert.ok(!/memory_entries/.test(del.sql));                          // I03: never a raw write to memory_entries
  const re = pool.calls.find((c) => /REINDEX/.test(c.sql));
  assert.match(re.sql, /SET max_parallel_maintenance_workers = 0; REINDEX INDEX idx_patterns_embedding_hnsw/);
  assert.ok(!/CONCURRENTLY/i.test(re.sql));
  assert.ok(pool.calls.indexOf(re) > pool.calls.indexOf(del));
});

test('derived: nothing stale means no delete and no index rebuild', async () => {
  const pool = fakePool([
    [/^\s*WITH live AS[\s\S]*SELECT p\.id/, () => ({ rows: [] })],
    [/SELECT count\(\*\)::int AS total FROM patterns/, () => ({ rows: [{ total: 300 }] })],
    [/FROM memory_entries m/, () => ({ rows: [{ total: 150, stale: 0 }] })]]);
  const r = await derived(pool, { apply: true, floor: 20 });
  assert.equal(r.applied, 0);
  assert.equal(r.reindexed, false);
  assert.ok(!pool.calls.some((c) => /DELETE|REINDEX/i.test(c.sql)));
});

test('derived: stale aggregates in memory_entries are reported, never deleted', async () => {
  const pool = fakePool(derivedRoutes(() => ({ rows: [], rowCount: 2 })));
  const r = await derived(pool, { apply: true, floor: 20 });
  assert.equal(r.aggregates_total, 150);
  assert.equal(r.aggregates_stale_left_in_place, 6);
  assert.ok(!pool.calls.some((c) => /(DELETE|UPDATE|INSERT)[\s\S]*memory_entries/i.test(c.sql)));
});

test('derived is never part of `all`', () => {
  assert.ok(!ALL.includes('derived'));
});
