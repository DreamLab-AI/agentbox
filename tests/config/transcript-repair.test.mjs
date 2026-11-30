// ADR-2226: a function-hook compaction replays the kept history after compact_boundary but
// leaves tool_result rows pointing at their pre-boundary parent. Run: node --test tests/config/transcript-repair.test.mjs
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { createRequire } from 'node:module';
import { spawnSync } from 'node:child_process';

const require = createRequire(import.meta.url);
const ROOT = path.resolve(path.dirname(new URL(import.meta.url).pathname), '../..');
const lib = require(path.join(ROOT, 'config/hooks/lib/transcript-repair.cjs'));
const HOOK = path.join(ROOT, 'config/hooks/transcript-repair.cjs');

let n = 0;
const id = () => `00000000-0000-4000-8000-${String(++n).padStart(12, '0')}`;
const ts = (s) => `2026-11-22T10:00:${String(s).padStart(2, '0')}.000Z`;

/** Original history: user, assistant(tool_use), tool_result(parent=assistant), assistant(text). */
function original() {
  const u = { type: 'user', uuid: id(), parentUuid: null, timestamp: ts(1), message: { role: 'user', content: 'go' } };
  const a = { type: 'assistant', uuid: id(), parentUuid: u.uuid, timestamp: ts(2), message: { id: 'msg_1', role: 'assistant', content: [{ type: 'tool_use', id: 'toolu_A', name: 'Bash' }] } };
  const r = { type: 'user', uuid: id(), parentUuid: a.uuid, timestamp: ts(3), sourceToolAssistantUUID: a.uuid, message: { role: 'user', content: [{ type: 'tool_result', tool_use_id: 'toolu_A', content: 'ok' }] }, toolUseResult: { stdout: `parentUuid ${a.uuid}` } };
  const a2 = { type: 'assistant', uuid: id(), parentUuid: r.uuid, timestamp: ts(4), message: { id: 'msg_2', role: 'assistant', content: [{ type: 'text', text: 'done' }] } };
  return [u, a, r, a2];
}

/** The faulty replay: fresh uuids, original timestamps, tool_result keeps the OLD assistant uuid. */
function faulty() {
  const orig = original();
  const boundary = { type: 'system', subtype: 'compact_boundary', uuid: id(), parentUuid: null, logicalParentUuid: orig[3].uuid, timestamp: ts(10) };
  const [u, a, r, a2] = orig.map((o) => ({ ...JSON.parse(JSON.stringify(o)), uuid: id() }));
  u.parentUuid = boundary.uuid;
  a.parentUuid = u.uuid;
  r.parentUuid = orig[1].uuid; // stale: the pre-boundary assistant
  r.sourceToolAssistantUUID = orig[1].uuid;
  a2.parentUuid = r.uuid;
  return { rows: [...orig, boundary, u, a, r, a2], copy: { a } };
}

const write = (dir, rows, name = 's.jsonl') => {
  const f = path.join(dir, name);
  fs.writeFileSync(f, rows.map((r) => JSON.stringify(r)).join('\n') + '\n');
  return f;
};
const sandbox = () => {
  const d = fs.mkdtempSync(path.join(os.tmpdir(), 'trep-'));
  process.env.AGENTBOX_TRANSCRIPT_REPAIR_DIR = path.join(d, 'state');
  return d;
};

test('repairs a stale tool_result parent to the replayed copy, byte-for-byte same length', () => {
  const d = sandbox();
  const { rows, copy } = faulty();
  const f = write(d, rows);
  const before = fs.readFileSync(f);
  assert.equal(lib.inspect(before).lastSegmentCutOff, 1);
  assert.equal(lib.inspect(before).lastWalk.reached < lib.inspect(before).lastWalk.total, true);

  const res = lib.repairFile(f);
  assert.equal(res.status, 'repaired');
  assert.equal(res.exact, 1);
  assert.equal(res.approx, 0);
  const after = fs.readFileSync(f);
  assert.equal(after.length, before.length);
  const parsed = after.toString().trim().split('\n').map((l) => JSON.parse(l));
  const fixed = parsed.find((r) => r.timestamp === ts(3) && r.parentUuid === copy.a.uuid);
  assert.ok(fixed, 'tool_result now points at the replayed assistant');
  assert.equal(fixed.sourceToolAssistantUUID, copy.a.uuid);
  assert.match(fixed.toolUseResult.stdout, /parentUuid 00000000/, 'text inside tool output is untouched');
  const w = lib.inspect(after).lastWalk;
  assert.equal(w.reached, w.total);
});

test('is idempotent and undo restores the original bytes', () => {
  const d = sandbox();
  const f = write(d, faulty().rows);
  const orig = fs.readFileSync(f);
  assert.equal(lib.repairFile(f).status, 'repaired');
  assert.equal(lib.repairFile(f).status, 'clean');
  assert.equal(lib.undoFile(f).reverted, 2);
  assert.ok(fs.readFileSync(f).equals(orig));
});

test('rejects malformed 36-character replacement UUIDs without changing transcript bytes', () => {
  for (const invalid of ['"' + 'a'.repeat(35), '\u00e9'.repeat(36), 'z'.repeat(36)]) {
    const d = sandbox();
    const { rows, copy } = faulty();
    copy.a.uuid = invalid;
    const f = write(d, rows), before = fs.readFileSync(f);
    const res = lib.repairFile(f);
    assert.equal(res.patched, 0);
    assert.ok(res.unpatchable > 0);
    assert.ok(fs.readFileSync(f).equals(before));
  }
});

test('an unwritable undo journal prevents changes to the transcript', () => {
  const d = sandbox();
  fs.writeFileSync(path.join(d, 'state'), 'not a directory');
  const f = write(d, faulty().rows), before = fs.readFileSync(f);
  const res = lib.repairFile(f);
  assert.equal(res.status, 'error');
  assert.equal(res.patched, 0);
  assert.ok(fs.readFileSync(f).equals(before));
});

test('a parent with no replayed copy is attached to the nearest earlier row and flagged approx', () => {
  const d = sandbox();
  const { rows } = faulty();
  const bad = rows.find((r) => r.timestamp === ts(3) && r.parentUuid && r.uuid !== rows[2].uuid);
  bad.parentUuid = '99999999-9999-4999-8999-999999999999';
  bad.sourceToolAssistantUUID = bad.parentUuid;
  bad.message.content[0].tool_use_id = 'toolu_nowhere';
  const res = lib.repairFile(write(d, rows));
  assert.equal(res.status, 'repaired');
  assert.equal(res.approx, 1);
});

test('when the original has no fingerprint twin, the tool_use id finds the replayed call', () => {
  const d = sandbox();
  const { rows, copy } = faulty();
  copy.a.timestamp = ts(30); // the replay re-stamped the assistant: the fingerprint no longer matches
  const res = lib.repairFile(write(d, rows));
  assert.equal(res.status, 'repaired');
  assert.equal(res.exact, 1);
  assert.equal(res.approx, 0);
});

test('torn lines and a partial trailing line are left alone', () => {
  const d = sandbox();
  const f = write(d, faulty().rows);
  fs.appendFileSync(f, '{"broken json\n');
  fs.appendFileSync(f, '{"type":"user","uuid":"x"'); // no newline: an in-flight append
  const res = lib.repairFile(f);
  assert.equal(res.status, 'repaired');
  assert.equal(res.unparsed, 1);
  assert.ok(fs.readFileSync(f, 'utf8').endsWith('{"broken json\n{"type":"user","uuid":"x"'));
});

test('native compaction with preservedSegment is clean', () => {
  const d = sandbox();
  const orig = original();
  const boundary = { type: 'system', subtype: 'compact_boundary', uuid: id(), parentUuid: null, timestamp: ts(10), compactMetadata: { preservedSegment: {} } };
  const sum = { type: 'user', isCompactSummary: true, uuid: id(), parentUuid: boundary.uuid, timestamp: ts(11), message: { role: 'user', content: 'summary' } };
  assert.equal(lib.repairFile(write(d, [...orig, boundary, sum])).status, 'clean');
});

test('hook mode prints nothing, exits 0, repairs on SessionEnd, honours the off switch', () => {
  const d = sandbox();
  const f = write(d, faulty().rows);
  const env = { ...process.env, AGENTBOX_TRANSCRIPT_REPAIR_DIR: path.join(d, 'state') };
  const off = spawnSync('node', [HOOK, 'SessionEnd'], { input: JSON.stringify({ transcript_path: f }), env: { ...env, AGENTBOX_TRANSCRIPT_REPAIR: '0' }, encoding: 'utf8' });
  assert.equal(off.status, 0);
  assert.equal(lib.inspect(fs.readFileSync(f)).lastSegmentCutOff, 1);
  const on = spawnSync('node', [HOOK, 'SessionEnd'], { input: JSON.stringify({ transcript_path: f }), env, encoding: 'utf8' });
  assert.equal(on.status, 0);
  assert.equal(on.stdout, '');
  assert.equal(lib.inspect(fs.readFileSync(f)).lastSegmentCutOff, 0);
  const bad = spawnSync('node', [HOOK, 'Stop'], { input: 'not json', env, encoding: 'utf8' });
  assert.equal(bad.status, 0);
  assert.equal(bad.stdout, '');
});

test('Stop hands a fresh boundary to a detached worker that repairs it', async () => {
  const d = sandbox();
  const f = write(d, faulty().rows);
  const env = { ...process.env, AGENTBOX_TRANSCRIPT_REPAIR_DIR: path.join(d, 'state') };
  const t0 = Date.now();
  const r = spawnSync('node', [HOOK, 'Stop'], { input: JSON.stringify({ transcript_path: f }), env, encoding: 'utf8' });
  assert.equal(r.status, 0);
  assert.equal(r.stdout, '');
  assert.ok(Date.now() - t0 < 3000, 'the hook itself returns at once');
  for (let i = 0; i < 50 && lib.inspect(fs.readFileSync(f)).lastSegmentCutOff !== 0; i++) await new Promise((ok) => setTimeout(ok, 100));
  assert.equal(lib.inspect(fs.readFileSync(f)).lastSegmentCutOff, 0);
});

test('Stop gate skips a file with no new boundary', () => {
  const d = sandbox();
  const f = write(d, original());
  const g1 = lib.boundaryAppendedSince(f);
  assert.equal(g1.fresh, true);
  g1.commit();
  assert.equal(lib.boundaryAppendedSince(f).fresh, false);
  fs.appendFileSync(f, JSON.stringify({ type: 'system', subtype: 'compact_boundary', uuid: id(), parentUuid: null }) + '\n');
  assert.equal(lib.boundaryAppendedSince(f).fresh, true);
});
