'use strict';
/**
 * Transcript repair for function-hook compactions (ADR-2226).
 *
 * THE FAULT. When a function hook (factrail, the retired jev-compaction) installs a
 * compaction, Claude Code writes `compact_boundary` and then REPLAYS the kept history as
 * fresh rows with new uuids and the original timestamps. The replayed `tool_result` rows
 * keep the `parentUuid` (and `sourceToolAssistantUUID`) of the ORIGINAL assistant row,
 * which now sits before the boundary. Resume loads from the last boundary, so the first
 * such row is a "cut off" chain head: Claude Code prints "Earlier messages in this session
 * weren't loaded" and drops everything ahead of it, summary and kept messages included.
 * Native compaction writes `preservedSegment` metadata and never has the fault.
 *
 * THE REPAIR. For every row whose parent is missing from its segment, find the replayed
 * copy of the parent it used to have (matched by type, message id, content signature and
 * timestamp) and rewrite the 36-character uuid IN PLACE. Properties that make this safe to
 * run against a live session and to run twice:
 *   - the patch is byte-for-byte the same length, so appends by the owner are unaffected
 *     and no file is replaced (a rename would orphan the owner's append handle);
 *   - the JSON is never re-serialised, only the uuid bytes change;
 *   - only complete lines (ending in "\n") below the size read are touched, and the old
 *     bytes are re-checked immediately before each write;
 *   - every patch is logged (offset, old, new) so `undo` can reverse it;
 *   - a row with no matching copy is attached to the nearest earlier row of its segment, so
 *     the chain always loads (flagged `approx` in the report).
 * Rows that cannot be patched at the same length (torn lines, odd uuid shapes) are reported.
 */

const fs = require('fs');
const os = require('os');
const path = require('path');
const crypto = require('crypto');

const UUID_LEN = 36;
const UUID_PATTERN = /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i;
// Guard for per-turn and boot passes; `AGENTBOX_TRANSCRIPT_REPAIR_MAX_MB` raises it for a manual repair.
const MAX_FILE_BYTES = (Number(process.env.AGENTBOX_TRANSCRIPT_REPAIR_MAX_MB) || 768) * 1024 * 1024;
const HEAD_WINDOW = 600; // `"parentUuid"` is the first key of a row; never patch a nested occurrence
const MESSAGE_TYPES = new Set(['user', 'assistant', 'attachment', 'system', 'progress']);

const homeDir = () => process.env.CLAUDE_CONFIG_DIR || path.join(process.env.HOME || os.homedir(), '.claude');
const stateDir = () => process.env.AGENTBOX_TRANSCRIPT_REPAIR_DIR || path.join(homeDir(), 'transcript-repair');

/** Split a buffer into complete lines with absolute byte offsets. A trailing partial line is dropped. */
function splitLines(buf) {
  const lines = [];
  let start = 0;
  for (;;) {
    const nl = buf.indexOf(0x0a, start);
    if (nl === -1) break;
    if (nl > start) lines.push({ off: start, end: nl });
    start = nl + 1;
  }
  return { lines, completeBytes: start };
}

function parseRows(buf) {
  const { lines, completeBytes } = splitLines(buf);
  const rows = [];
  let unparsed = 0;
  for (const l of lines) {
    let obj = null;
    try { obj = JSON.parse(buf.toString('utf8', l.off, l.end)); } catch { unparsed++; }
    rows.push({ off: l.off, end: l.end, obj });
  }
  return { rows, completeBytes, unparsed };
}

const isBoundary = (o) => !!o && o.type === 'system' && o.subtype === 'compact_boundary';
const isSummary = (o) => o.type === 'user' && o.isCompactSummary === true;

/** A content signature stable across the replay: block types and ids, never text or signatures. */
function signature(o) {
  const m = o.message;
  let sig = '';
  if (m && Array.isArray(m.content)) {
    sig = m.content.map((c) => `${c && c.type}:${(c && (c.id || c.tool_use_id || c.name)) || ''}`).join('|');
  } else if (m && typeof m.content === 'string') {
    sig = 's:' + crypto.createHash('sha1').update(m.content).digest('hex').slice(0, 12);
  } else if (o.attachment) {
    sig = 'a:' + o.attachment.type;
  }
  return [o.type, o.subtype || '', (m && m.id) || '', (m && m.role) || '', sig].join('\u0001');
}
const keyWithTime = (o) => signature(o) + '\u0001' + (o.timestamp || '');

/**
 * Segments are the runs of rows starting at each compact_boundary. Segment 0 (before any
 * boundary) is reported but never patched: its parents may legitimately live in another file.
 */
function segments(rows) {
  const segs = [];
  let cur = { b: -1, from: 0, to: rows.length };
  for (let i = 0; i < rows.length; i++) {
    if (isBoundary(rows[i].obj)) {
      cur.to = i;
      segs.push(cur);
      cur = { b: i, from: i, to: rows.length };
    }
  }
  segs.push(cur);
  return segs;
}

/** The loader's own test for a cut-off chain head, applied to one segment. */
function danglingIn(rows, seg) {
  const ids = new Set();
  for (let i = seg.from; i < seg.to; i++) { const o = rows[i].obj; if (o && o.uuid) ids.add(o.uuid); }
  const out = [];
  let seen = false;
  for (let i = seg.from; i < seg.to; i++) {
    const o = rows[i].obj;
    if (!o || o.isSidechain) continue;
    if (seen && o.parentUuid && !ids.has(o.parentUuid) && !isSummary(o)) out.push(i);
    seen = seen || o.type === 'user' || o.type === 'assistant';
  }
  return { ids, dangling: out };
}

/** Walk parents from the leaf of a segment; how many of its message rows does the chain reach? */
function walk(rows, seg) {
  const byUuid = new Map();
  let leaf = null;
  let total = 0;
  for (let i = seg.from; i < seg.to; i++) {
    const o = rows[i].obj;
    if (!o || !o.uuid || o.isSidechain || !MESSAGE_TYPES.has(o.type)) continue;
    byUuid.set(o.uuid, o);
    total++;
    if (o.type === 'user' || o.type === 'assistant') leaf = o;
  }
  let reached = 0;
  for (let cur = leaf, guard = 0; cur && guard < 5e6; guard++) {
    reached++;
    cur = cur.parentUuid ? byUuid.get(cur.parentUuid) : undefined;
  }
  return { total, reached };
}

/**
 * Plan the patches for a buffer. Pure: returns what would change and what would remain.
 * @returns {{patches:Array, unpatchable:Array, before:Object, summary:Object}}
 */
function plan(buf, parsed) {
  const { rows, completeBytes, unparsed } = parsed || parseRows(buf);
  const segs = segments(rows);
  const patches = [];
  const unpatchable = [];
  const perSeg = [];
  for (const seg of segs) {
    const { ids, dangling } = danglingIn(rows, seg);
    const stat = { boundary: seg.b, dangling: dangling.length, exact: 0, approx: 0, skipped: 0, ...walkStat(rows, seg) };
    perSeg.push(stat);
    if (seg.b < 0 || dangling.length === 0) continue;

    const originals = new Map();
    for (let i = 0; i < seg.b; i++) { const o = rows[i].obj; if (o && o.uuid) originals.set(o.uuid, o); }
    const copiesTimed = new Map();
    const copiesLoose = new Map();
    for (let i = seg.from; i < seg.to; i++) {
      const o = rows[i].obj;
      if (!o || !o.uuid || o.isSidechain) continue;
      push(copiesTimed, keyWithTime(o), o.uuid);
      push(copiesLoose, signature(o), o.uuid);
    }
    // tool_use id -> replayed assistant rows carrying it: the exact link a tool_result has to its call
    const toolUseRows = new Map();
    for (let i = seg.from; i < seg.to; i++) {
      const o = rows[i].obj;
      if (!o || o.type !== 'assistant' || o.isSidechain || !o.uuid || !o.message || !Array.isArray(o.message.content)) continue;
      for (const c of o.message.content) if (c && c.type === 'tool_use' && c.id) push(toolUseRows, c.id, o.uuid);
    }
    const used = new Set();
    const pick = (list) => (list && (list.find((u) => !used.has(u)) || list[0])) || null;

    for (const i of dangling) {
      const row = rows[i];
      const o = row.obj;
      const old = o.parentUuid;
      let next = null;
      let exact = false;
      let why = 'no-original';
      const orig = originals.get(old);
      if (orig) {
        const cand = (list) => (list || []).filter((u) => u !== o.uuid);
        next = pick(cand(copiesTimed.get(keyWithTime(orig))));
        why = 'exact';
      }
      if (!next && o.message && Array.isArray(o.message.content)) {
        const tr = o.message.content.find((c) => c && c.type === 'tool_result' && c.tool_use_id);
        next = tr ? pick(toolUseRows.get(tr.tool_use_id)) : null;
        why = 'tool_use_id';
      }
      if (!next && orig) { next = pick((copiesLoose.get(signature(orig)) || []).filter((u) => u !== o.uuid)); why = 'loose'; }
      exact = !!next;
      if (!next) why = orig ? 'no-copy' : 'no-original';
      if (next) used.add(next);
      if (!next) next = nearestEarlier(rows, seg, i);
      if (!next) { stat.skipped++; unpatchable.push({ line: i, reason: 'no candidate parent' }); continue; }
      const edits = [{ key: 'parentUuid', old, next }];
      if (o.sourceToolAssistantUUID === old) edits.push({ key: 'sourceToolAssistantUUID', old, next });
      let ok = true;
      const rowPatches = [];
      for (const e of edits) {
        if (typeof e.old !== 'string' || typeof e.next !== 'string' || !UUID_PATTERN.test(e.old) || !UUID_PATTERN.test(e.next)) { ok = false; unpatchable.push({ line: i, reason: 'invalid UUID shape' }); break; }
        const needle = Buffer.from(`"${e.key}":"${e.old}"`);
        const at = buf.indexOf(needle, row.off);
        const optional = e.key !== 'parentUuid';
        if (optional) {
          // Written after the message body, so not near the head. Nested copies inside tool
          // output are JSON-escaped (\"), so an unescaped match is a real key; skip if not unique.
          const again = at === -1 || at >= row.end ? -1 : buf.indexOf(needle, at + needle.length);
          if (at === -1 || at >= row.end || (again !== -1 && again < row.end)) continue;
        } else if (at === -1 || at >= row.end || at - row.off > HEAD_WINDOW) {
          ok = false; unpatchable.push({ line: i, reason: `${e.key} not at the head of the row` }); break;
        }
        rowPatches.push({ off: at + e.key.length + 4, old: e.old, new: e.next, kind: e.key, line: i, approx: !exact, why });
      }
      if (!ok) { stat.skipped++; continue; }
      patches.push(...rowPatches);
      stat[exact ? 'exact' : 'approx']++;
    }
  }
  return { patches, unpatchable, completeBytes, unparsed, segments: perSeg, rowCount: rows.length };
}

function walkStat(rows, seg) { return seg.b < 0 ? { reached: 0, total: 0 } : walk(rows, seg); }
function push(map, k, v) { const l = map.get(k); if (l) l.push(v); else map.set(k, [v]); }
function nearestEarlier(rows, seg, i) {
  for (let j = i - 1; j >= seg.from; j--) {
    const o = rows[j].obj;
    if (o && o.uuid && !o.isSidechain && MESSAGE_TYPES.has(o.type) && o.uuid !== rows[i].obj.uuid) return o.uuid;
  }
  return null;
}

/** Summarise the state of a buffer without changing it. */
function inspect(buf, parsed) {
  const { rows, unparsed } = parsed || parseRows(buf);
  const segs = segments(rows).filter((s) => s.b >= 0);
  const last = segs[segs.length - 1];
  const cut = segs.reduce((n, s) => n + danglingIn(rows, s).dangling.length, 0);
  const lastCut = last ? danglingIn(rows, last).dangling.length : 0;
  return { rows: rows.length, boundaries: segs.length, cutOffRows: cut, lastSegmentCutOff: lastCut, unparsed, lastWalk: last ? walk(rows, last) : null };
}

/**
 * Repair one transcript in place. `dryRun` reports without writing.
 * @returns {{file:string, status:string, patched:number, exact:number, approx:number, remaining:number, unpatchable:number, unparsed:number, before:Object, after:Object}}
 */
function repairFile(file, { dryRun = false, log = true } = {}) {
  const res = { file, status: 'clean', patched: 0, exact: 0, approx: 0, remaining: 0, unpatchable: 0, unparsed: 0, before: null, after: null };
  let fd;
  try {
    fd = fs.openSync(file, dryRun ? 'r' : 'r+');
    const size = fs.fstatSync(fd).size;
    if (size === 0) { res.status = 'empty'; return res; }
    if (size > MAX_FILE_BYTES) { res.status = 'too-large'; return res; }
    const buf = Buffer.alloc(size);
    let got = 0;
    while (got < size) { const n = fs.readSync(fd, buf, got, size - got, got); if (n <= 0) break; got += n; }
    const data = buf.subarray(0, got);
    const parsed = parseRows(data);
    res.before = inspect(data, parsed);
    res.unparsed = res.before.unparsed;
    const p = plan(data, parsed);
    res.unpatchable = p.unpatchable.length;
    if (p.patches.length === 0) {
      res.remaining = res.before.lastSegmentCutOff;
      res.status = res.before.cutOffRows ? 'unrepairable' : 'clean';
      res.after = res.before;
      return res;
    }
    if (dryRun) {
      res.status = 'would-repair';
      res.patched = p.patches.length;
      res.exact = p.patches.filter((x) => x.kind === 'parentUuid' && !x.approx).length;
      res.approx = p.patches.filter((x) => x.kind === 'parentUuid' && x.approx).length;
      return res;
    }
    // Record and fsync the intended replacements before touching history. If
    // journal creation fails, the hook still fails open but leaves the file alone.
    // A concurrent owner may make an intent stale; undo already checks new bytes.
    if (log) writeUndoLog(file, p.patches);
    const applied = [];
    for (const pt of p.patches) {
      const check = Buffer.alloc(UUID_LEN);
      fs.readSync(fd, check, 0, UUID_LEN, pt.off);
      if (check.toString('ascii') !== pt.old) continue; // the owner rewrote this region; the next pass will see it
      fs.writeSync(fd, Buffer.from(pt.new, 'ascii'), 0, UUID_LEN, pt.off);
      applied.push(pt);
    }
    fs.fsyncSync(fd);
    res.patched = applied.length;
    res.exact = applied.filter((x) => x.kind === 'parentUuid' && !x.approx).length;
    res.approx = applied.filter((x) => x.kind === 'parentUuid' && x.approx).length;
    const after = Buffer.alloc(size);
    let g2 = 0;
    while (g2 < size) { const n = fs.readSync(fd, after, g2, size - g2, g2); if (n <= 0) break; g2 += n; }
    res.after = inspect(after.subarray(0, g2));
    res.remaining = res.after.lastSegmentCutOff;
    res.status = res.after.cutOffRows === 0 ? 'repaired' : 'partial';
    return res;
  } catch (e) {
    res.status = 'error';
    res.error = String((e && e.message) || e);
    return res;
  } finally {
    if (fd !== undefined) try { fs.closeSync(fd); } catch { /* ignore */ }
  }
}

function undoLogPath(file) {
  const id = crypto.createHash('sha1').update(path.resolve(file)).digest('hex').slice(0, 16);
  return path.join(stateDir(), 'undo', `${path.basename(file, '.jsonl')}-${id}.jsonl`);
}

function writeUndoLog(file, applied) {
  const p = undoLogPath(file);
  fs.mkdirSync(path.dirname(p), { recursive: true, mode: 0o700 });
  const ts = new Date().toISOString();
  const fd = fs.openSync(p, 'a', 0o600);
  try {
    fs.writeFileSync(fd, applied.map((a) => JSON.stringify({ ts, file: path.resolve(file), off: a.off, old: a.old, new: a.new, kind: a.kind, approx: a.approx })).join('\n') + '\n');
    fs.fsyncSync(fd);
  } finally { fs.closeSync(fd); }
}

/** Reverse the logged patches for a file, newest first, where the bytes still read as written. */
function undoFile(file) {
  const p = undoLogPath(file);
  if (!fs.existsSync(p)) return { file, reverted: 0, skipped: 0, status: 'no-log' };
  const entries = fs.readFileSync(p, 'utf8').split('\n').filter(Boolean).map((l) => JSON.parse(l)).reverse();
  const fd = fs.openSync(file, 'r+');
  let reverted = 0;
  let skipped = 0;
  try {
    for (const e of entries) {
      const cur = Buffer.alloc(UUID_LEN);
      fs.readSync(fd, cur, 0, UUID_LEN, e.off);
      if (cur.toString('ascii') !== e.new) { skipped++; continue; }
      fs.writeSync(fd, Buffer.from(e.old, 'ascii'), 0, UUID_LEN, e.off);
      reverted++;
    }
    fs.fsyncSync(fd);
  } finally { fs.closeSync(fd); }
  if (skipped === 0) fs.unlinkSync(p);
  return { file, reverted, skipped, status: 'ok' };
}

/** Project transcript roots: the root config dir plus every isolated profile's. */
function transcriptRoots() {
  const roots = [path.join(homeDir(), 'projects')];
  const ws = process.env.WORKSPACE || path.join(process.env.HOME || os.homedir(), 'workspace');
  try {
    for (const d of fs.readdirSync(path.join(ws, 'profiles'))) roots.push(path.join(ws, 'profiles', d, '.claude', 'projects'));
  } catch { /* no profiles */ }
  return roots.filter((r) => { try { return fs.statSync(r).isDirectory(); } catch { return false; } });
}

/** Every top-level session transcript modified within `days`. Subagent transcripts live deeper and are skipped. */
function listTranscripts(days = 30) {
  const cutoff = Date.now() - days * 864e5;
  const out = [];
  for (const root of transcriptRoots()) {
    let dirs = [];
    try { dirs = fs.readdirSync(root); } catch { continue; }
    for (const d of dirs) {
      const dir = path.join(root, d);
      let names = [];
      try { names = fs.readdirSync(dir); } catch { continue; }
      for (const n of names) {
        if (!n.endsWith('.jsonl')) continue;
        const f = path.join(dir, n);
        try { if (fs.statSync(f).mtimeMs >= cutoff) out.push(f); } catch { /* raced */ }
      }
    }
  }
  return out;
}

function sweep({ days = 30, dryRun = false } = {}) {
  const results = [];
  for (const f of listTranscripts(days)) {
    const r = repairFile(f, { dryRun });
    if (r.status !== 'clean') results.push(r);
  }
  return results;
}

/**
 * Cheap freshness gate for per-turn hooks: has a compact_boundary been appended since the
 * last pass? Reads only the appended bytes. State is a single small JSON file.
 */
function boundaryAppendedSince(file) {
  const statePath = path.join(stateDir(), 'seen.json');
  let state = {};
  try { state = JSON.parse(fs.readFileSync(statePath, 'utf8')); } catch { /* first run */ }
  const size = fs.statSync(file).size;
  const prev = state[file];
  let fresh = prev === undefined || size < prev;
  if (!fresh && size > prev) {
    const fd = fs.openSync(file, 'r');
    try {
      const len = Math.min(size - prev, 64 * 1024 * 1024);
      const b = Buffer.alloc(len);
      fs.readSync(fd, b, 0, len, size - len);
      fresh = b.includes('"subtype":"compact_boundary"');
    } finally { fs.closeSync(fd); }
  }
  return { fresh, commit: () => {
    try {
      state[file] = size;
      const keys = Object.keys(state);
      if (keys.length > 400) for (const k of keys.slice(0, keys.length - 400)) delete state[k];
      fs.mkdirSync(stateDir(), { recursive: true });
      fs.writeFileSync(statePath, JSON.stringify(state));
    } catch { /* gate state is best-effort */ }
  } };
}

module.exports = { plan, inspect, repairFile, undoFile, sweep, listTranscripts, transcriptRoots, boundaryAppendedSince, stateDir, undoLogPath, UUID_LEN };
