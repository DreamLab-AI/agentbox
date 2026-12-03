import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const toml = require('@iarna/toml');

test('ADR-2228 cutover is complete: the derived writers run again on the rewritten vocabulary', () => {
  const { memory_learning: m } = toml.parse(readFileSync(new URL('../../agentbox.toml', import.meta.url), 'utf8'));
  // Paused 2026-12-03 while action labels were mixed; lifted after `actions` and `rollups` were applied.
  assert.equal(m.aggregate_sweep, true);
  assert.equal(m.pattern_distillation, true);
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
