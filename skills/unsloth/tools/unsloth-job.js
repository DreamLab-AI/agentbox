#!/usr/bin/env node
/**
 * unsloth-job.js - client for the unsloth sidecar job runner (ADR-2232).
 *
 *   unsloth-job.js health                      unauthenticated liveness, token_configured, free VRAM of the pinned GPU
 *   unsloth-job.js preflight                   versions, GPU, free VRAM, free space on every volume, concurrency
 *   unsloth-job.js stage <src> [dest]          copy a file/dir into <share>/inbox (sha256 printed; symlinks refused)
 *   unsloth-job.js submit <script.py> [--kind K] [--seed N] [--require out]... [--input rel]... [--rerun]
 *                         [--offline] [--params-json '{...}'] [--min-free-gib N] [-- script args...]
 *   unsloth-job.js status <id>                 queued | running | succeeded | failed | cancelled | lost
 *   unsloth-job.js tail <id> [lines]
 *   unsloth-job.js wait <id> [--timeout S]     exit 0 succeeded, 1 failed/cancelled/lost, 3 still running at timeout
 *   unsloth-job.js artefacts <id>              names, sizes, hashes (only complete after validation)
 *   unsloth-job.js cancel <id>                 stops that job's process group only
 *   unsloth-job.js list | paths
 *
 * <script.py> and --input values are paths relative to the share (what `stage` prints); the runner
 * refuses absolute paths, `..` and symbolic links. A timeout of this client, of `wait` or of a request
 * is never a job failure: re-run `status <id>`; never resubmit to find out. Submitting identical
 * script+inputs+args+seed+offline returns the existing job (idempotent) unless --rerun.
 * --offline sets HF_HUB_OFFLINE, TRANSFORMERS_OFFLINE and HF_DATASETS_OFFLINE for that job only.
 * Env: UNSLOTH_HOST (logical host name, default unsloth), UNSLOTH_PORT (default 9891),
 *      UNSLOTH_LOCAL_SHARE (/home/devuser/gui-tools/unsloth),
 *      UNSLOTH_RUNNER_TOKEN (bearer token; must equal the runner's, sent on every request).
 */
const fs = require('fs');
const path = require('path');
const crypto = require('crypto');

const HOST = process.env.UNSLOTH_HOST || 'unsloth';
const PORT = process.env.UNSLOTH_PORT || '9891';
const URL_BASE = `http://${HOST}:${PORT}`;
const SHARE = process.env.UNSLOTH_LOCAL_SHARE || '/home/devuser/gui-tools/unsloth';
const TERMINAL = new Set(['succeeded', 'failed', 'cancelled', 'lost']);
const FLAGS = new Set(['rerun', 'offline']);

function requestHeaders() {
  const headers = { 'content-type': 'application/json' };
  const token = (process.env.UNSLOTH_RUNNER_TOKEN || '').trim();
  if (token) headers.authorization = `Bearer ${token}`;
  return headers;
}

async function call(method, route, body) {
  let res;
  try {
    res = await fetch(URL_BASE + route, {
      method, headers: requestHeaders(),
      body: body ? JSON.stringify(body) : undefined, signal: AbortSignal.timeout(20000),
    });
  } catch (e) {
    console.error(`sidecar unreachable or request timed out (${e.message}); the job, if any, is unaffected`);
    process.exit(2);
  }
  const json = await res.json().catch(() => ({}));
  const failed = res.status >= 400;
  if (res.status === 401 || res.status === 503) {
    console.error('sidecar refused the request: set UNSLOTH_RUNNER_TOKEN here to the value the unsloth container was started with');
  }
  return { status: res.status, json, failed };
}

// Exit 1 on any refused or unknown request, so a 401/404/503 is never mistaken for success or for
// "still running" (exit 3 is reserved for a wait that timed out on a job that really is running).
function exitIfFailed(r) {
  if (r.failed && !r.json.state) process.exit(1);
}

function sha256(file) {
  return crypto.createHash('sha256').update(fs.readFileSync(file)).digest('hex');
}

// Refuse a destination that reaches outside the share through a symbolic link. Every existing component
// below the share root is lstat-ed (a link anywhere is refused, leaf included), and the deepest existing
// ancestor must also resolve inside the real share. The share root itself may be a mount or a link.
function assertConfined(target) {
  const root = path.resolve(SHARE);
  const rel = path.relative(root, target);
  if (!rel || rel.startsWith('..') || path.isAbsolute(rel)) throw new Error('destination escapes the share');
  let probe = root;
  let deepest = root;
  for (const part of rel.split(path.sep)) {
    probe = path.join(probe, part);
    let st;
    try { st = fs.lstatSync(probe); } catch (e) { if (e.code === 'ENOENT') break; throw e; }
    if (st.isSymbolicLink()) throw new Error(`symbolic link refused in destination: ${probe}`);
    deepest = probe;
  }
  const real = fs.realpathSync(deepest);
  const realRoot = fs.realpathSync(root);
  if (real !== realRoot && !real.startsWith(realRoot + path.sep)) throw new Error('destination escapes the share');
}

function copyTree(src, dest) {
  assertConfined(dest);
  const st = fs.lstatSync(src);
  if (st.isSymbolicLink()) throw new Error(`symbolic link refused: ${src}`);
  if (st.isDirectory()) {
    fs.mkdirSync(dest, { recursive: true });
    for (const n of fs.readdirSync(src)) copyTree(path.join(src, n), path.join(dest, n));
    return;
  }
  fs.mkdirSync(path.dirname(dest), { recursive: true });
  assertConfined(dest);
  if (fs.existsSync(dest) && !fs.lstatSync(dest).isSymbolicLink() && sha256(dest) === sha256(src)) return;
  // Exclusive temp file, then rename: a link planted at `dest` is replaced, never followed, and a
  // reader never sees a half-written file. (A parent directory swapped for a link in the instant
  // between assertConfined and the rename is a residual race the share's owner has to prevent.)
  const tmpName = `${dest}.${process.pid}.${crypto.randomBytes(6).toString('hex')}.tmp`;
  try {
    fs.copyFileSync(src, tmpName, fs.constants.COPYFILE_EXCL);
    fs.renameSync(tmpName, dest);
  } catch (e) {
    fs.rmSync(tmpName, { force: true });
    throw e;
  }
}

function parse(argv) {
  const opts = { require: [], input: [], rest: [] };
  const pos = [];
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === '--') { opts.rest = argv.slice(i + 1); break; }
    if (a.startsWith('--')) {
      const k = a.slice(2);
      if (FLAGS.has(k)) { opts[k] = true; continue; }
      const v = argv[++i];
      if (v === undefined) throw new Error(`--${k} needs a value`);
      if (k === 'require' || k === 'input') opts[k].push(v); else opts[k.replace(/-/g, '_')] = v;
    } else pos.push(a);
  }
  return { opts, pos };
}

function jobId(pos) {
  if (!pos[0]) throw new Error('a job id is required');
  return encodeURIComponent(pos[0]);
}

async function main() {
  const [cmd, ...argv] = process.argv.slice(2);
  const { opts, pos } = parse(argv);
  const print = (o) => console.log(JSON.stringify(o, null, 2));
  switch (cmd) {
    case 'health': { const r = await call('GET', '/healthz'); print(r.json); process.exit(r.status === 200 ? 0 : 1); }
    case 'preflight': { const r = await call('GET', '/v1/capabilities'); print(r.json); process.exit(r.status === 200 ? 0 : 1); }
    case 'paths': print({ url: URL_BASE, local_share: SHARE, sidecar_root: '/exchange/unsloth' }); break;
    case 'stage': {
      const src = pos[0];
      if (!src) throw new Error('usage: stage <src> [dest]');
      const dest = pos[1] || path.join('inbox', path.basename(src));
      const target = path.resolve(SHARE, dest);
      if (!target.startsWith(path.resolve(SHARE) + path.sep)) throw new Error('destination escapes the share');
      copyTree(src, target);
      const files = fs.statSync(target).isDirectory() ? null : { sha256: sha256(target) };
      print({ staged: dest, ...files });
      break;
    }
    case 'submit': {
      if (!pos[0]) throw new Error('usage: submit <script.py> [options] [-- args]');
      const spec = { script: pos[0], kind: opts.kind || 'adhoc', seed: Number(opts.seed || 0), args: opts.rest,
        required_outputs: opts.require, inputs: opts.input, rerun: !!opts.rerun, offline: !!opts.offline };
      if (opts.params_json) spec.params = JSON.parse(opts.params_json);
      if (opts.min_free_gib) spec.min_free_gib = Number(opts.min_free_gib);
      const r = await call('POST', '/v1/jobs', spec); print(r.json);
      if (r.status >= 400) process.exit(1);
      break;
    }
    case 'status': { const r = await call('GET', `/v1/jobs/${jobId(pos)}`); print(r.json); process.exit(r.status === 200 ? 0 : 1); }
    case 'tail': { const r = await call('GET', `/v1/jobs/${jobId(pos)}/log?lines=${Number(pos[1]) || 40}`); console.log((r.json.lines || []).join('\n')); exitIfFailed(r); break; }
    case 'artefacts': { const r = await call('GET', `/v1/jobs/${jobId(pos)}/artefacts`); print(r.json); exitIfFailed(r); break; }
    case 'cancel': { const r = await call('POST', `/v1/jobs/${jobId(pos)}/cancel`); print(r.json); exitIfFailed(r); break; }
    case 'list': { const r = await call('GET', '/v1/jobs'); print(r.json); exitIfFailed(r); break; }
    case 'wait': {
      const id = jobId(pos);
      const deadline = Date.now() + Number(opts.timeout || 1800) * 1000;
      for (;;) {
        const r = await call('GET', `/v1/jobs/${id}`);
        if (r.failed) { print(r.json); process.exit(1); }
        if (TERMINAL.has(r.json.state)) { print(r.json); process.exit(r.json.state === 'succeeded' ? 0 : 1); }
        if (Date.now() > deadline) { print({ id: pos[0], state: r.json.state, note: 'observation timeout; job unaffected' }); process.exit(3); }
        await new Promise((ok) => setTimeout(ok, Number(process.env.UNSLOTH_WAIT_POLL_MS || 3000)));
      }
    }
    default:
      console.error(fs.readFileSync(__filename, 'utf8').split('*/')[0].replace(/^[/ *]+/gm, ''));
      process.exit(cmd ? 1 : 0);
  }
}

main().catch((e) => { console.error(e.message); process.exit(1); });
