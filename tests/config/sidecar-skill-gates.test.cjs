'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { loadCandidates } = require('../../config/hooks/lib/skill-route.cjs');
const skills = path.resolve(__dirname, '../../skills');

function candidates(t, flags, section = 'skills.spatial_and_3d') {
  const scratch = fs.mkdtempSync(path.join(os.tmpdir(), 'sidecar-skill-gates-'));
  t.after(() => fs.rmSync(scratch, { recursive: true }));
  const manifest = path.join(scratch, 'agentbox.toml');
  fs.writeFileSync(manifest, `[${section}]\n${flags}\n`);
  return loadCandidates(skills, { manifest });
}

test('sidecar-only QGIS remains routable without offering disabled local slicing', t => {
  const offered = candidates(t, 'qgis = true\nqgis_local = false\ncad = true\ncad_print = false');
  assert.ok(offered.qgis);
  assert.equal(offered['cad-print'], undefined);
});

test('local QGIS packages cannot enable the proxy skill, and an enabled slicer is routable', t => {
  const offered = candidates(t, 'qgis = false\nqgis_local = true\ncad = true\ncad_print = true');
  assert.equal(offered.qgis, undefined);
  assert.ok(offered['cad-print']);
});

// ADR-2232: the unsloth skill names `gate: skills.data_science.unsloth` in its frontmatter. It is offered
// only while that key is literally true; absent, false or in another section keeps it out. The two
// positive/negative cases below need skills/unsloth/SKILL.md, which the skill author adds; they fail
// until it exists, by design: a gate that names a skill nobody wrote proves nothing.
test('unsloth is offered only while skills.data_science.unsloth is true', t => {
  assert.ok(fs.existsSync(path.join(skills, 'unsloth', 'SKILL.md')), 'skills/unsloth/SKILL.md must exist');
  assert.match(fs.readFileSync(path.join(skills, 'unsloth', 'SKILL.md'), 'utf8'), /^gate:\s*skills\.data_science\.unsloth\s*$/m);
  assert.ok(candidates(t, 'unsloth = true', 'skills.data_science').unsloth);
  assert.equal(candidates(t, 'unsloth = false', 'skills.data_science').unsloth, undefined);
  assert.equal(candidates(t, 'pytorch = true', 'skills.data_science').unsloth, undefined);
  assert.equal(candidates(t, 'unsloth = true', 'skills.spatial_and_3d').unsloth, undefined, 'a key in the wrong section never opens the gate');
});

test('the shipped manifest keeps the unsloth gate off and the gate machinery honours a stub skill', t => {
  const shipped = fs.readFileSync(path.resolve(__dirname, '../../agentbox.toml'), 'utf8');
  const section = shipped.split(/^\[skills\.data_science\]$/m)[1].split(/^\[/m)[0];
  assert.match(section, /^unsloth = false$/m);
  // The same mechanism against a stub tree, so this case does not depend on the skill author's file.
  const tree = fs.mkdtempSync(path.join(os.tmpdir(), 'unsloth-gate-stub-'));
  t.after(() => fs.rmSync(tree, { recursive: true }));
  fs.mkdirSync(path.join(tree, 'unsloth'));
  fs.writeFileSync(path.join(tree, 'unsloth', 'SKILL.md'),
    '---\nname: unsloth\ndescription: "Stub for the gate test."\ngate: skills.data_science.unsloth\n---\n# stub\n');
  const manifest = path.join(tree, 'agentbox.toml');
  fs.writeFileSync(manifest, '[skills.data_science]\nunsloth = false\n');
  assert.equal(loadCandidates(tree, { manifest }).unsloth, undefined);
  fs.writeFileSync(manifest, '[skills.data_science]\nunsloth = true\n');
  assert.ok(loadCandidates(tree, { manifest }).unsloth);
});
