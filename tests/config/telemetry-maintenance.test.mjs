import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const toml = require('@iarna/toml');

test('ADR-2228 maintenance pause stops derived writers without stopping recording or changing retrieval', () => {
  const { memory_learning: m } = toml.parse(readFileSync(new URL('../../agentbox.toml', import.meta.url), 'utf8'));
  assert.equal(m.aggregate_sweep, false);
  assert.equal(m.pattern_distillation, false);
  assert.equal(m.enabled, true);
  assert.equal(m.record_trajectories, true);
  assert.equal(m.feed_retrieval, true);
  assert.equal(m.sona_learn_enabled, false);
  assert.equal(m.sona_apply_enabled, false);
});

test('a disabled writer exits cleanly without a supervisor restart loop', () => {
  const source = readFileSync(new URL('../../flake.nix', import.meta.url), 'utf8');
  for (const name of ['ruvector-aggregate-sweep', 'ruvector-pattern-distill']) {
    const block = source.split(`[program:${name}]`)[1]?.split('\n[program:')[0];
    assert.ok(block, name);
    assert.match(block, /^autorestart=unexpected$/m, name);
    assert.match(block, /^startsecs=0$/m, name);
  }
});
