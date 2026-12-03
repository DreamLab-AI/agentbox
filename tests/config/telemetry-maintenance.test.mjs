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
