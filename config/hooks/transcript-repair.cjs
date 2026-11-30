#!/usr/bin/env node
'use strict';
/**
 * transcript-repair — hook and CLI (ADR-2226).
 *
 * Hook use (registered for PostCompact, Stop and SessionEnd): reads the hook JSON on stdin,
 * repairs that session's transcript so a later resume does not drop the history behind a
 * dangling tool_result parent. Prints nothing on stdout, always exits 0, never blocks a turn.
 *   PostCompact  detaches a retrying worker (Claude Code writes the compaction rows
 *                asynchronously, so the first pass can run before they land)
 *   Stop         a detached worker repairs only when a compact_boundary was appended since the last pass
 *   SessionEnd   repairs unconditionally
 *
 * CLI use:
 *   transcript-repair.cjs sweep [--days N] [--dry-run]   every recent transcript (boot uses this)
 *   transcript-repair.cjs repair <file...> [--dry-run]
 *   transcript-repair.cjs check <file...>                report only
 *   transcript-repair.cjs undo <file...>                 reverse logged patches
 * Off switch: AGENTBOX_TRANSCRIPT_REPAIR=0.
 */

const fs = require('fs');
const path = require('path');
const { spawn } = require('child_process');
const lib = require('./lib/transcript-repair.cjs');

const logLine = (msg) => {
  try {
    fs.mkdirSync(lib.stateDir(), { recursive: true });
    fs.appendFileSync(path.join(lib.stateDir(), 'hook.log'), `${new Date().toISOString()} ${msg}\n`);
  } catch { /* logging only */ }
};
const brief = (r) => `${r.status} patched=${r.patched} exact=${r.exact} approx=${r.approx} remaining=${r.remaining} unpatchable=${r.unpatchable} unparsed=${r.unparsed}`;

function readStdin() {
  try { return fs.readFileSync(0, 'utf8'); } catch { return ''; }
}

function hookMain(event) {
  if (process.env.AGENTBOX_TRANSCRIPT_REPAIR === '0') return;
  let input = {};
  try { input = JSON.parse(readStdin() || '{}'); } catch { /* no input */ }
  const file = input.transcript_path;
  if (!file || !fs.existsSync(file)) return;
  const evt = event || input.hook_event_name || '';

  // Both per-turn events hand the work to a detached worker: a transcript can be hundreds of
  // megabytes, and a hook must never hold a turn or hit its own timeout.
  if (evt === 'PostCompact' || evt === 'Stop') {
    const mode = evt === 'PostCompact' ? 'retry' : 'stopworker';
    const child = spawn(process.execPath, ['--max-old-space-size=4096', __filename, mode, file], { detached: true, stdio: 'ignore', env: process.env });
    child.unref();
    return;
  }
  const r = lib.repairFile(file);
  if (r.status !== 'clean') logLine(`${evt || 'run'} ${path.basename(file)} ${brief(r)}`);
}

/** Detached Stop worker: repair only when a boundary arrived since the last pass; remember the pass only on success. */
function stopWorkerMain(file) {
  const gate = lib.boundaryAppendedSince(file);
  if (!gate.fresh) return;
  const r = lib.repairFile(file);
  if (r.status !== 'clean') logLine(`Stop ${path.basename(file)} ${brief(r)}`);
  if (r.status === 'clean' || (r.status === 'repaired' && r.remaining === 0)) gate.commit();
}

/** Detached worker: three idempotent passes spread over ~20 s so late-landing rows are caught. */
function retryMain(file) {
  const passes = [1500, 5000, 12000];
  let i = 0;
  const run = () => {
    const r = lib.repairFile(file);
    if (r.status !== 'clean') logLine(`PostCompact#${i + 1} ${path.basename(file)} ${brief(r)}`);
    if (++i < passes.length) setTimeout(run, passes[i]); else process.exit(0);
  };
  setTimeout(run, passes[0]);
}

function print(v) { process.stdout.write(JSON.stringify(v, null, 2) + '\n'); }

function cli(argv) {
  const [cmd, ...rest] = argv;
  const dryRun = rest.includes('--dry-run');
  const di = rest.indexOf('--days');
  const days = di >= 0 ? Number(rest[di + 1]) || 30 : 30;
  const files = rest.filter((a, i) => !a.startsWith('--') && !(di >= 0 && i === di + 1));
  switch (cmd) {
    case 'sweep': {
      const res = lib.sweep({ days, dryRun });
      if (!dryRun) for (const r of res) logLine(`sweep ${path.basename(r.file)} ${brief(r)}`);
      print({ touched: res.length, results: res.map((r) => ({ file: r.file, status: r.status, patched: r.patched, exact: r.exact, approx: r.approx, remaining: r.remaining, unpatchable: r.unpatchable })) });
      return 0;
    }
    case 'repair':
      print(files.map((f) => lib.repairFile(f, { dryRun })));
      return 0;
    case 'check':
      print(files.map((f) => ({ file: f, ...lib.inspect(fs.readFileSync(f)) })));
      return 0;
    case 'undo':
      print(files.map((f) => lib.undoFile(f)));
      return 0;
    case 'retry':
      retryMain(files[0]);
      return null;
    case 'stopworker':
      stopWorkerMain(files[0]);
      return 0;
    default:
      process.stderr.write('usage: transcript-repair.cjs sweep|repair|check|undo [files] [--dry-run] [--days N]\n');
      return 2;
  }
}

if (require.main === module) {
  const a = process.argv.slice(2);
  try {
    if (['sweep', 'repair', 'check', 'undo', 'retry', 'stopworker'].includes(a[0])) {
      const code = cli(a);
      if (code !== null) process.exitCode = code;
    } else {
      hookMain(a[0]);
      process.exit(0);
    }
  } catch (e) {
    logLine(`error ${String((e && e.message) || e)}`);
    process.exitCode = a[0] && ['sweep', 'repair', 'check', 'undo'].includes(a[0]) ? 1 : 0;
  }
}
