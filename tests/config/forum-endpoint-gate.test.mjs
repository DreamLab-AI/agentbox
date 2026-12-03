import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';

const script = new URL('../../scripts/ci/check-no-v1-forum-endpoints.sh', import.meta.url);
// Assemble the historical hostname so this negative fixture is not a live reference.
const oldRelay = 'wss://dreamlab-nostr-relay' + '.solitary-paper-764d.workers.dev';
function run(t, files, repository = true) {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'forum-gate-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  if (repository) {
    const init = spawnSync('git', ['init', '--quiet', root], { encoding: 'utf8' });
    assert.equal(init.status, 0, init.stderr);
  }
  fs.writeFileSync(path.join(root, '.gitignore'), '.agentbox-build/\nbackups/\n');
  const entry = path.join(root, 'scripts/ci/check-no-v1-forum-endpoints.sh');
  fs.mkdirSync(path.dirname(entry), { recursive: true });
  fs.copyFileSync(script, entry);
  for (const [name, text] of Object.entries(files)) {
    const f = path.join(root, name);
    fs.mkdirSync(path.dirname(f), { recursive: true });
    fs.writeFileSync(f, text);
  }
  return spawnSync('sh', [entry], { encoding: 'utf8', env: { ...process.env, GIT_CEILING_DIRECTORIES: path.dirname(root) } });
}
test('live v1 consumer still fails', t => {
  const r = run(t, { 'config/client.cjs': oldRelay });
  assert.equal(r.status, 1, r.stdout + r.stderr);
});
test('historical build checkouts do not fail the live-source gate', t => {
  const r = run(t, { '.agentbox-build/old-checkout/config/client.cjs': oldRelay });
  assert.equal(r.status, 0, r.stdout + r.stderr);
});
test('current public dotenv template still fails on v1', t => {
  const r = run(t, { '.env.example': 'FORUM_RELAY_URL=' + oldRelay });
  assert.equal(r.status, 1, r.stdout + r.stderr);
});
test('ignored backup data is not treated as live source', t => {
  const r = run(t, { 'backups/ruvector-sidecar/qa-fixtures/memory-qa.v1.json': oldRelay });
  assert.equal(r.status, 0, r.stdout + r.stderr);
});
test('a missing Git source inventory fails closed', t => {
  const r = run(t, {}, false);
  assert.equal(r.status, 2, r.stdout + r.stderr);
});
