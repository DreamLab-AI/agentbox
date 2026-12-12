// ADR-2232: the unsloth sidecar's static contract. Nothing here builds or runs the image; it pins
// the properties that must not drift: fail-closed GPU and token, no published port, confined
// volumes, pinned inputs, no baked credential, no Studio, and the manifest/CLI/doc registration.
// Run: node --test tests/config/unsloth-sidecar.test.cjs
'use strict';
const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const YAML = require('js-yaml');

const root = path.resolve(__dirname, '../..');
const read = (p) => fs.readFileSync(path.join(root, p), 'utf8');
const compose = YAML.safeLoad(read('docker-compose.unsloth.yml'));
const svc = compose.services.unsloth;
const dockerfile = read('unsloth-sidecar/Dockerfile');
const runner = read('unsloth-sidecar/runner/unsloth_runner.py');

test('service and hostname are `unsloth`, opt-in, with no published ports and one fixed internal port', () => {
  assert.deepEqual(Object.keys(compose.services), ['unsloth']);
  assert.equal(svc.container_name, 'unsloth');
  assert.equal(svc.hostname, 'unsloth');
  assert.equal(svc.ports, undefined, 'no published port');
  assert.deepEqual(svc.expose, ['9891']);
  assert.match(runner, /UNSLOTH_RUNNER_PORT", "9891"/);
  assert.match(read('unsloth-sidecar/healthcheck.sh'), /127\.0\.0\.1:9891\/healthz/);
  assert.equal(svc.cap_drop[0], 'ALL');
  assert.ok(svc.security_opt.includes('no-new-privileges:true'));
  assert.equal(svc.privileged, undefined);
  assert.equal(svc.init, true, 'a reaping PID 1 so job descendants cannot pile up as zombies');
  assert.equal(svc.volumes.some((v) => /docker\.sock/.test(v)), false, 'no Docker socket');
});

test('the GPU is pinned by a required UUID with no `all` default (fail closed)', () => {
  const text = read('docker-compose.unsloth.yml');
  assert.match(text, /NVIDIA_VISIBLE_DEVICES: \$\{UNSLOTH_GPU_UUID:\?/);
  assert.match(text, /device_ids: \['\$\{UNSLOTH_GPU_UUID:\?/);
  assert.doesNotMatch(text, /count:\s*all/);
  assert.doesNotMatch(text, /NVIDIA_VISIBLE_DEVICES:\s*(all|\$\{[A-Z_]+:-all\})/);
  assert.doesNotMatch(text, /UNSLOTH_GPU_UUID:-/);
});

test('the runner token has no default, no `:?` and is passed through, so the runner starts closed', () => {
  assert.equal(svc.environment.UNSLOTH_RUNNER_TOKEN, '${UNSLOTH_RUNNER_TOKEN:-}');
  assert.match(runner, /def authorise/);
  assert.match(runner, /"unconfigured"/);
  assert.doesNotMatch(dockerfile, /RUNNER_TOKEN\s*=/, 'never baked');
});

test('jobs are confined to unsloth/ in the exchange volume, with separate cache and models volumes', () => {
  assert.equal(svc.environment.UNSLOTH_RUNNER_ROOT, '/exchange/unsloth');
  assert.ok(svc.volumes.includes('gui-tools-exchange:/exchange'));
  assert.ok(svc.volumes.includes('unsloth-hf-cache:/hf-cache'));
  assert.ok(svc.volumes.includes('unsloth-models:/models'));
  assert.equal(compose.volumes['gui-tools-exchange'].external, true);
  assert.equal(compose.volumes['gui-tools-exchange'].name, '${GUI_TOOLS_EXCHANGE_VOLUME:-agentbox_gui-tools-exchange}');
  assert.ok('unsloth-hf-cache' in compose.volumes && 'unsloth-models' in compose.volumes);
  assert.equal(svc.volumes.length, 3);
});

test('resource limits, a healthcheck and a one-job default are declared', () => {
  assert.ok(svc.deploy.resources.limits.memory && svc.deploy.resources.limits.cpus);
  assert.ok(svc.pids_limit > 0);
  assert.ok(svc.healthcheck.test.join(' ').includes('/opt/unsloth-runner/healthcheck.sh'));
  assert.equal(svc.environment.UNSLOTH_MAX_CONCURRENT, '${UNSLOTH_MAX_CONCURRENT:-1}');
  assert.equal(svc.environment.UNSLOTH_MIN_FREE_GIB, '${UNSLOTH_MIN_FREE_GIB:-50}');
});

test('telemetry is off, HF_TOKEN is runtime-only, and no offline switch is forced on', () => {
  assert.equal(svc.environment.HF_HUB_DISABLE_TELEMETRY, '1');
  assert.equal(svc.environment.DO_NOT_TRACK, '1');
  assert.equal(svc.environment.HF_TOKEN, '${HF_TOKEN:-}');
  assert.doesNotMatch(dockerfile, /HF_TOKEN\s*=/, 'a token is never baked');
  assert.doesNotMatch(dockerfile, /^\s*ENV[^\n]*HF_HUB_OFFLINE/m, 'online by default; offline is a per-job runner option');
  assert.equal(svc.environment.HF_HUB_OFFLINE, undefined);
  assert.match(dockerfile, /HF_HUB_DISABLE_TELEMETRY=1/);
  assert.match(dockerfile, /DO_NOT_TRACK=1/);
  assert.match(dockerfile, /WANDB_MODE=disabled/, 'trackers are off by default');
});

test('Dockerfile pins the base by digest, verifies wheel and commit, builds llama.cpp at image build time', () => {
  assert.match(dockerfile, /^ARG CUDA_IMAGE=nvidia\/cuda:[^@\s]+@sha256:[0-9a-f]{64}$/m);
  assert.match(dockerfile, /^ARG UNSLOTH_VERSION=\d{4}\.\d+\.\d+$/m);
  assert.match(dockerfile, /^ARG UNSLOTH_SHA256=[0-9a-f]{64}$/m);
  assert.match(dockerfile, /^ARG UNSLOTH_ZOO_SHA256=[0-9a-f]{64}$/m);
  assert.match(dockerfile, /^ARG LLAMA_CPP_COMMIT=[0-9a-f]{40}$/m);
  assert.match(dockerfile, /rev-parse HEAD\)" = "\$\{LLAMA_CPP_COMMIT\}"/);
  assert.match(dockerfile, /sha256sum -c/);
  assert.match(dockerfile, /cmake --build \/tmp\/llama-build --target llama-quantize/);
  assert.match(dockerfile, /UNSLOTH_LLAMA_CPP_PATH=\/opt\/llama\.cpp/);
  assert.match(dockerfile, /UNSLOTH_LLAMA_CPP_SCRIPTS_DIR=\/opt\/llama\.cpp/);
  assert.match(dockerfile, /UNSLOTH_LLAMA_CPP_OFFLINE=1/);
  assert.match(dockerfile, /UNSLOTH_AUTO_INSTALL=0/, 'a missed install is an error, never a download');
  assert.match(dockerfile, /test -d \/opt\/llama\.cpp\/src -a -d \/opt\/llama\.cpp\/ggml -a -d \/opt\/llama\.cpp\/common/, 'unsloth treats a folder without these as corrupt');
  assert.match(dockerfile, /convert_lora_to_gguf\.py/);
  assert.match(dockerfile, /pip check/);
});

test('the AGPL Studio is neither installed nor launchable', () => {
  assert.doesNotMatch(dockerfile, /unsloth\[[^\]]*studio/i);
  assert.doesNotMatch(dockerfile, /unsloth studio|install\.sh|unsloth\.ai\/install/i);
  assert.match(dockerfile, /rm -rf "\$\{SP\}\/studio" \/opt\/unsloth-venv\/bin\/unsloth/);
});

test('the runner is standard-library only', () => {
  const imports = [...runner.matchAll(/^(?:import|from)\s+([A-Za-z0-9_.]+)/gm)].map((m) => m[1].split('.')[0]);
  const stdlib = new Set(['hashlib', 'hmac', 'json', 'os', 'sys', 're', 'shutil', 'signal', 'stat', 'subprocess', 'threading', 'time', 'uuid', 'http', 'urllib']);
  for (const mod of new Set(imports)) assert.ok(stdlib.has(mod), `${mod} is not standard library`);
});

test('manifest gate, schema, catalogue, apply map and CLI registration agree', () => {
  const toml = read('agentbox.toml');
  const section = toml.split(/^\[skills\.data_science\]$/m)[1].split(/^\[/m)[0];
  assert.match(section, /^unsloth = false$/m, 'shipped off');
  const schema = JSON.parse(read('schema/agentbox.toml.schema.json'));
  assert.equal(schema.properties.skills.properties.data_science.properties.unsloth.type, 'boolean');
  const manifest = read('management-api/lib/system-manifest.js');
  assert.match(manifest, /id: 'unsloth-sidecar'[\s\S]{0,200}gate: 'skills\.data_science\.unsloth', service: 'unsloth', apply_class: 'rebuild'/);
  const apply = JSON.parse(read('schema/agentbox.toml.apply.json'));
  assert.equal(apply.gates['skills.data_science.unsloth'].class, 'rebuild');
  const sh = read('agentbox.sh');
  assert.match(sh, /gui-tools\|isaac-sim\|unsloth\|openmed/);
  assert.match(sh, /unsloth\)\s+cmd_unsloth "\$@" ;;/);
  assert.match(sh, /UNSLOTH_COMPOSE_ARGS=/);
  assert.match(read('scripts/ci/check-declared-vs-running.js'), /'unsloth-sidecar':/);
});

test('the guide and the ADR exist and cite each other', () => {
  const guide = read('docs/developer/unsloth.md');
  assert.match(guide, /ADR-2232/);
  assert.match(guide, /not a build input/i);
  const adr = fs.readdirSync(path.join(root, 'docs/adr')).find((f) => f.startsWith('ADR-2232-'));
  assert.ok(adr, 'ADR-2232 exists');
  assert.match(read(`docs/adr/${adr}`), /docs\/developer\/unsloth\.md/);
});
