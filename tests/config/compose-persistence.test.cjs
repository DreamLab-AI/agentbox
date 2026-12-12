// Host-side gate: inspect Compose's resolved model, never print environment values.
const assert = require('node:assert/strict');
const { execFileSync } = require('node:child_process');
const path = require('node:path');
const cwd = path.resolve(__dirname, '../..');
const model = JSON.parse(execFileSync('docker', ['compose', '-f', 'docker-compose.yml',
  '-f', 'docker-compose.override.yml', 'config', '--format', 'json'], { cwd, encoding: 'utf8' }));
const expected = {
  '/var/lib/ruvector': 'agentbox-ruvector-data',
  '/var/lib/solid': 'agentbox-solid-data',
  '/var/lib/agentbox/identities': 'agentbox-sovereign-identities',
  '/var/lib/agentbox/secrets': 'agentbox-secrets',
  '/var/lib/agentbox/events': 'agentbox-events',
  '/var/lib/agentbox/code-harness': 'agentbox-code-harness-data',
  '/var/lib/agentbox/consultations': 'agentbox-consultations-data',
  '/var/lib/agentbox/telemetry': 'agentbox-telemetry-data',
  '/home/devuser/.cache/huggingface': 'agentbox-hf-cache',
  '/home/devuser/.local': 'agentbox-local-home',
  '/home/devuser/.local/share/code-server': 'agentbox-codeserver-config',
  '/home/devuser/.local/share/opencode': 'agentbox-opencode-store',
  '/home/devuser/.codex': 'agentbox-codex-home',
  '/home/devuser/.codex/packages': 'agentbox-codex-packages',
  '/home/devuser/.gemini': 'agentbox-antigravity-state',
  '/var/lib/nostr-relay': 'agentbox-nostr-relay-data',
  '/var/lib/tailscale': 'agentbox-tailscale-state',
  '/home/devuser/.claude': 'agentbox-claude-home',
};
for (const [target, name] of Object.entries(expected)) {
  const mount = model.services.agentbox.volumes.find(v => v.target === target);
  assert.equal(mount?.type, 'volume', target);
  assert.equal(model.volumes[mount.source]?.name, name, target);
}
// Agent of Empires is retired (ADR-2153); its records volume was archived and dropped.
assert.ok(!model.services.agentbox.volumes.some(v => String(v.target).includes('agent-of-empires')), 'no Agent of Empires mount');
assert.ok(!Object.values(model.volumes).some(v => v?.name === 'agentbox-aoe-profiles'), 'no agentbox-aoe-profiles volume');
assert.equal(model.volumes['agentbox-claude-home'].external, true);
const instructions = model.services.agentbox.volumes.find(v => v.target === '/etc/agentbox/instructions');
assert.equal(instructions?.read_only, true);
const systemscape = model.services.agentbox.volumes.find(v => v.target === '/etc/agentbox/systemscape');
assert.equal(systemscape?.read_only, true);
assert.equal(model.services.agentbox.pids_limit, model.services.agentbox.deploy.resources.limits.pids);
// ADR-2207 D2: the exchange volume at the canonical path and the skills' alias,
// pinned to the live name the sidecars share.
for (const target of ['/home/devuser/exchange', '/home/devuser/gui-tools']) {
  const m = model.services.agentbox.volumes.find(v => v.target === target);
  assert.equal(m?.type, 'volume', target);
  assert.equal(m.source, 'gui-tools-exchange', target);
}
assert.equal(model.volumes['gui-tools-exchange']?.name, process.env.GUI_TOOLS_EXCHANGE_VOLUME || 'agentbox_gui-tools-exchange');
console.log(`PASS: ${Object.keys(expected).length} persistent volume identities, external Claude home, read-only instructions and SystemScape hosts, and PID parity`);

// Nested tool/credential mounts must not be the only durable home state.
for (const target of ['/home/devuser/.codex', '/home/devuser/.claude', '/home/devuser/.local', '/home/devuser/.gemini']) {
  assert.ok(!(model.services.agentbox.tmpfs || []).some(entry =>
    (typeof entry === 'string' ? entry.split(':')[0] : entry.target) === target),
    `${target} must not be shadowed by tmpfs`);
}
// Login and refresh must be able to replace auth.json inside the writable home.
const codexHome = '/home/devuser/.codex';
const mounts = model.services.agentbox.volumes;
assert.ok(!mounts.find(v => v.target === codexHome).read_only);
assert.ok(!mounts.some(v => v.target === codexHome + '/auth.json'),
  'Codex credentials must stay in the home volume');
console.log('PASS: Codex owns its login in the writable home volume');
