const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');

// Exercise the implementation in the shipped patch, not a duplicate of it.
const patch = fs.readFileSync(path.join(__dirname, '../../lib/patches/ruflo-writable-helper-copies.patch'), 'utf8');
const patched = patch.split('\n').filter(l => (l.startsWith('+') && !l.startsWith('+++')) || l.startsWith(' ')).map(l => l.slice(1)).join('\n');
const body = patched.match(/function copyHelperPinned\([\s\S]*?\n\}/)[0];
function copier(io = fs, signed = true) {
  return new Function('fs', 'isSignedHelper', 'copyFilePinned', body + '\nreturn copyHelperPinned;')(
    io, () => signed,
    (src, dest) => fs.writeFileSync(dest, fs.readFileSync(src, 'utf8').replace('current', 'pinned')),
  );
}
function fixture(t) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'ruflo-nix-copy-'));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  const src = path.join(dir, 'source.cjs'), dest = path.join(dir, 'statusline.cjs');
  fs.writeFileSync(src, 'signed current helper\n', { mode: 0o444 });
  return { dir, src, dest };
}
const pinnedBody = patched.match(/export function copyFilePinned\([\s\S]*?\n\}/)[0].replace(/^export /, '');
function pinnedCopier(io = fs) {
  return new Function('fs', 'pinnedVersion', 'rewriteOurRefs', pinnedBody + '\nreturn copyFilePinned;')(
    io, () => '3.80.9', raw => ({ text: raw, changes: [] }),
  );
}
test('non-helper templates support first copy and forced re-init from read-only Nix files', t => {
  const { src, dest } = fixture(t);
  const copy = pinnedCopier();
  for (const channel of ['pinned', 'latest']) {
    copy(src, dest, channel);
    assert.ok(fs.statSync(dest).mode & 0o200);
    fs.chmodSync(dest, 0o444);
    copy(src, dest, channel);
    assert.ok(fs.statSync(dest).mode & 0o200);
  }
  assert.deepEqual(fs.readFileSync(dest), fs.readFileSync(src));
  assert.equal(fs.statSync(src).mode & 0o222, 0);
});
test('non-helper template copy also refuses symlink write-through', t => {
  const { src, dest } = fixture(t);
  fs.symlinkSync(src, dest);
  assert.throws(() => pinnedCopier()(src, dest), /linked template destination/);
  assert.equal(fs.statSync(src).mode & 0o222, 0);
});

test('signed read-only templates stay byte-identical and copies are owner-writable', t => {
  const { src, dest } = fixture(t);
  copier()(src, dest, 'statusline.cjs', {});
  assert.deepEqual(fs.readFileSync(dest), fs.readFileSync(src));
  assert.equal(fs.statSync(src).mode & 0o222, 0);
  assert.ok(fs.statSync(dest).mode & 0o200);
  fs.writeFileSync(dest, 'generated statusline');
});
test('re-init repairs only the owned, regular copy before overwriting it', t => {
  const { src, dest } = fixture(t);
  fs.copyFileSync(src, dest);
  fs.chmodSync(dest, 0o444);
  copier()(src, dest, 'statusline.cjs', {});
  copier()(src, dest, 'statusline.cjs', {});
  assert.ok(fs.statSync(dest).mode & 0o200);
  assert.deepEqual(fs.readFileSync(dest), fs.readFileSync(src));
});
test('unsigned helper pinning still runs, without changing the source', t => {
  const { src, dest } = fixture(t);
  copier(fs, false)(src, dest, 'other.cjs', { channel: 'pinned' });
  assert.equal(fs.readFileSync(dest, 'utf8'), 'signed pinned helper\n');
  assert.equal(fs.readFileSync(src, 'utf8'), 'signed current helper\n');
});
test('symbolic links are refused without touching the target', t => {
  const { src, dest } = fixture(t);
  fs.symlinkSync(src, dest);
  assert.throws(() => copier()(src, dest, 'statusline.cjs', {}), /linked helper destination/);
  assert.equal(fs.statSync(src).mode & 0o222, 0);
  assert.equal(fs.readFileSync(src, 'utf8'), 'signed current helper\n');
});
test('dangling links are refused without creating their target', t => {
  const { dir, src, dest } = fixture(t), missing = path.join(dir, 'missing');
  fs.symlinkSync(missing, dest);
  assert.throws(() => copier()(src, dest, 'statusline.cjs', {}), /linked helper destination/);
  assert.equal(fs.existsSync(missing), false);
});
test('hard links are refused without chmod or write-through', t => {
  const { src, dest } = fixture(t);
  fs.linkSync(src, dest);
  assert.throws(() => copier()(src, dest, 'statusline.cjs', {}), /linked helper destination/);
  assert.equal(fs.statSync(src).mode & 0o222, 0);
});
test('foreign-owned destinations are refused before changing permissions', t => {
  const { src, dest } = fixture(t);
  fs.writeFileSync(dest, 'owner data', { mode: 0o400 });
  const io = { ...fs, lstatSync(p) {
    const st = fs.lstatSync(p);
    return Object.assign(Object.create(st), { uid: process.getuid() + 1 });
  } };
  assert.throws(() => copier(io)(src, dest, 'statusline.cjs', {}), /non-owned/);
  assert.equal(fs.statSync(dest).mode & 0o777, 0o400);
  assert.equal(fs.readFileSync(dest, 'utf8'), 'owner data');
});
