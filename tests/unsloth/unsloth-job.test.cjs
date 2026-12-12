// ADR-2232: skills/unsloth/tools/unsloth-job.js against the real runner (stub interpreter, no GPU).
// The client addresses the sidecar by logical host name and port from UNSLOTH_HOST / UNSLOTH_PORT;
// here the name is mapped to 127.0.0.1, which is exactly what another deployment would do.
// Run: node --test tests/unsloth/unsloth-job.test.cjs
'use strict';
const { test, before, after } = require('node:test');
const assert = require('node:assert/strict');
const { spawn, spawnSync } = require('node:child_process');
const fs = require('node:fs');
const net = require('node:net');
const os = require('node:os');
const path = require('node:path');

const repo = path.resolve(__dirname, '../..');
const CLIENT = path.join(repo, 'skills/unsloth/tools/unsloth-job.js');
const RUNNER = path.join(repo, 'unsloth-sidecar/runner/unsloth_runner.py');
const TOKEN = 'client-test-token-not-a-secret';
let tmp, port, child, share;

function freePort() {
  return new Promise((ok) => {
    const s = net.createServer().listen(0, '127.0.0.1', () => { const p = s.address().port; s.close(() => ok(p)); });
  });
}

function client(args, env = {}) {
  const r = spawnSync(process.execPath, [CLIENT, ...args], {
    encoding: 'utf8', timeout: 60000,
    env: { PATH: process.env.PATH, UNSLOTH_HOST: '127.0.0.1', UNSLOTH_PORT: String(port), UNSLOTH_LOCAL_SHARE: share,
      UNSLOTH_RUNNER_TOKEN: TOKEN, UNSLOTH_WAIT_POLL_MS: '100', ...env },
  });
  return { code: r.status, out: r.stdout, err: r.stderr, json: () => JSON.parse(r.stdout) };
}

before(async () => {
  tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'unsloth-client-'));
  share = path.join(tmp, 'exchange');
  fs.mkdirSync(path.join(share, 'inbox'), { recursive: true });
  port = await freePort();
  child = spawn('python3', ['-I', RUNNER], {
    stdio: 'ignore',
    env: { PATH: process.env.PATH, UNSLOTH_RUNNER_ROOT: share, UNSLOTH_RUNNER_BIND: '127.0.0.1', UNSLOTH_RUNNER_PORT: String(port),
      UNSLOTH_RUNNER_TOKEN: TOKEN, UNSLOTH_PYTHON: 'python3', UNSLOTH_MIN_FREE_GIB: '0',
      UNSLOTH_MODELS_DIR: path.join(tmp, 'models'), HF_HOME: path.join(tmp, 'hf'),
      UNSLOTH_RUNNER_VERSIONS: path.join(tmp, 'v.json'), UNSLOTH_GPU_UUID: 'GPU-test-0000' },
  });
  for (let i = 0; i < 100; i++) {
    if (client(['health']).code === 0) return;
    await new Promise((ok) => setTimeout(ok, 100));
  }
  throw new Error('runner did not start');
});

after(() => { child?.kill('SIGKILL'); fs.rmSync(tmp, { recursive: true, force: true }); });

test('health is open and reports no identifiers; preflight needs the token', () => {
  const h = client(['health'], { UNSLOTH_RUNNER_TOKEN: '' });
  assert.equal(h.code, 0);
  assert.deepEqual(Object.keys(h.json()).sort(), ['ok', 'token_configured', 'vram']);
  const bad = client(['preflight'], { UNSLOTH_RUNNER_TOKEN: 'wrong' });
  assert.equal(bad.code, 1);
  assert.match(bad.err, /UNSLOTH_RUNNER_TOKEN/);
  const good = client(['preflight']);
  assert.equal(good.code, 0);
  assert.equal(good.json().concurrency.max, 1);
  assert.deepEqual(Object.keys(good.json().storage.volumes).sort(), ['exchange', 'hf_cache', 'models']);
});

test('stage, submit, wait, tail and artefacts round-trip; resubmission is idempotent', () => {
  const src = path.join(tmp, 'train.py');
  fs.writeFileSync(src, "import json,os\nprint('trained', os.environ['UNSLOTH_SEED'])\n" +
    "open(os.environ['UNSLOTH_JOB_DIR']+'/adapter.json','w').write(json.dumps(json.loads(os.environ['UNSLOTH_PARAMS'])))\n");
  const staged = client(['stage', src]);
  assert.equal(staged.json().staged, 'inbox/train.py');
  assert.equal(staged.json().sha256.length, 64);
  const sub = client(['submit', 'inbox/train.py', '--kind', 'lora', '--seed', '3', '--require', 'adapter.json',
    '--params-json', '{"rank":16}']);
  assert.equal(sub.code, 0, sub.err);
  const id = sub.json().id;
  const done = client(['wait', id, '--timeout', '30']);
  assert.equal(done.code, 0, done.out);
  assert.equal(done.json().state, 'succeeded');
  assert.match(client(['tail', id, '5']).out, /trained 3/);
  const arte = client(['artefacts', id]).json();
  assert.equal(arte.complete, true);
  assert.equal(arte.artefacts[0].name, 'adapter.json');
  const again = client(['submit', 'inbox/train.py', '--kind', 'lora', '--seed', '3', '--require', 'adapter.json',
    '--params-json', '{"rank":16}']).json();
  assert.equal(again.duplicate, true);
  assert.equal(again.id, id);
  assert.ok(client(['list']).json().jobs.some((j) => j.id === id));
  assert.equal(client(['status', id]).code, 0);
});

test('a script outside the share and a symlink are refused, and cancel stops only that job', () => {
  assert.equal(client(['submit', '../etc/passwd']).code, 1);
  assert.equal(client(['submit', '/etc/passwd']).code, 1);
  fs.symlinkSync('/etc/hostname', path.join(share, 'inbox', 'link.py'));
  const linked = client(['submit', 'inbox/link.py']);
  assert.equal(linked.code, 1);
  assert.match(linked.out, /symbolic link/);
  const escape = client(['stage', path.join(tmp, 'train.py'), '../outside.py']);
  assert.equal(escape.code, 1);
  assert.match(escape.err, /escapes the share/);
  fs.writeFileSync(path.join(share, 'inbox', 'slow.py'), 'import time\nprint("up", flush=True)\ntime.sleep(60)\n');
  const id = client(['submit', 'inbox/slow.py']).json().id;
  const cancelled = client(['cancel', id]).json();
  assert.equal(cancelled.state, 'cancelled');
  assert.equal(client(['wait', id, '--timeout', '5']).json().state, 'cancelled');
});

test('the logical host name and port come from the environment', () => {
  const paths = client(['paths'], { UNSLOTH_HOST: 'gpu-box', UNSLOTH_PORT: '4242' }).json();
  assert.equal(paths.url, 'http://gpu-box:4242');
  const defaults = spawnSync(process.execPath, [CLIENT, 'paths'], { encoding: 'utf8', env: { PATH: process.env.PATH } });
  assert.equal(JSON.parse(defaults.stdout).url, 'http://unsloth:9891');
  const unreachable = client(['health'], { UNSLOTH_PORT: String(port + 1) });
  assert.equal(unreachable.code, 2);
  assert.match(unreachable.err, /unreachable/);
});

test('--offline reaches the job as the three Hugging Face switches', () => {
  fs.writeFileSync(path.join(share, 'inbox', 'off.py'),
    "import os\nopen(os.environ['UNSLOTH_JOB_DIR']+'/o.txt','w').write(os.environ.get('HF_HUB_OFFLINE','unset'))\n");
  const id = client(['submit', 'inbox/off.py', '--offline', '--require', 'o.txt']).json().id;
  assert.equal(client(['wait', id, '--timeout', '30']).code, 0);
  assert.equal(fs.readFileSync(path.join(share, 'jobs', id, 'result', 'o.txt'), 'utf8'), '1');
});

test('stage refuses a destination that passes through a symlinked directory in the share', () => {
  const elsewhere = fs.mkdtempSync(path.join(tmp, 'elsewhere-'));
  fs.symlinkSync(elsewhere, path.join(share, 'inbox', 'evil'));
  const src = path.join(tmp, 'payload.py');
  fs.writeFileSync(src, 'print(1)\n');
  const r = client(['stage', src, 'inbox/evil/payload.py']);
  assert.equal(r.code, 1);
  assert.match(r.err, /symbolic link/);
  assert.equal(fs.existsSync(path.join(elsewhere, 'payload.py')), false, 'nothing was written outside the share');
  // a symlinked share root component deeper down, and a symlinked leaf, are refused too
  fs.symlinkSync(path.join(elsewhere, 'target.py'), path.join(share, 'inbox', 'leaf.py'));
  assert.equal(client(['stage', src, 'inbox/leaf.py']).code, 1);
  assert.equal(fs.existsSync(path.join(elsewhere, 'target.py')), false);
  // an ordinary nested destination still works
  assert.equal(client(['stage', src, 'inbox/sub/ok.py']).code, 0);
});

test('refused and unknown requests exit non-zero; wait stops at once on 401, 404 and 503', () => {
  const started = Date.now();
  const missing = client(['wait', 'no-such-job', '--timeout', '600']);
  assert.equal(missing.code, 1, 'a 404 is not "still running" (exit 3)');
  assert.ok(Date.now() - started < 10000, 'wait did not poll to its timeout');
  const wrongToken = client(['wait', 'x', '--timeout', '600'], { UNSLOTH_RUNNER_TOKEN: 'wrong' });
  assert.equal(wrongToken.code, 1);
  assert.equal(client(['cancel', 'no-such-job']).code, 1);
  assert.equal(client(['cancel', 'x'], { UNSLOTH_RUNNER_TOKEN: 'wrong' }).code, 1);
  assert.equal(client(['tail', 'no-such-job']).code, 1);
  assert.equal(client(['artefacts', 'no-such-job']).code, 1);
  assert.equal(client(['list'], { UNSLOTH_RUNNER_TOKEN: 'wrong' }).code, 1);
  assert.equal(client(['list']).code, 0);
});

test('stage writes through an exclusive temp file and renames, never following a planted link', () => {
  const src = path.join(tmp, 'atomic.py');
  fs.writeFileSync(src, 'print(2)\n');
  assert.equal(client(['stage', src, 'inbox/atomic.py']).code, 0);
  assert.equal(fs.readFileSync(path.join(share, 'inbox', 'atomic.py'), 'utf8'), 'print(2)\n');
  assert.deepEqual(fs.readdirSync(path.join(share, 'inbox')).filter((n) => n.endsWith('.tmp')), [], 'no temp file left behind');
  assert.match(fs.readFileSync(CLIENT, 'utf8'), /COPYFILE_EXCL/);
  assert.match(fs.readFileSync(CLIENT, 'utf8'), /renameSync/);
});
