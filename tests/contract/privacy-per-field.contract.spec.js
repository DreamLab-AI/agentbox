'use strict';

/**
 * ADR-2005 scoped amendment (2026-12-04) — per-field redaction and estate
 * identifier shapes.
 *
 * The earlier suites faked /redact as "replace emails, leave everything else
 * alone", which is how a defect survived to production: the middleware joined
 * all fields with a `--OPF-FIELD-<32 hex>--` delimiter, the real model
 * (openai/privacy-filter) tagged that hex run as `secret` and redacted it, the
 * response no longer split back, and every multi-field write became a
 * RedactionShapeError — soft slots wrote the ORIGINAL text, strict slots
 * rejected the write.
 *
 * The stub below behaves like the real model as measured against the live
 * sidecar on 2026-12-04:
 *   - long hex runs are tagged `secret` and come back FRAGMENTED (several
 *     spans, characters left between them), which also destroys any hex
 *     delimiter;
 *   - npub bech32 is tagged `private_person`;
 *   - a path or URN carrying a hex/bech32 run or an email is tagged
 *     `private_url` wholesale;
 *   - names and emails are tagged and split into two spans each;
 *   - a bare `nsec1…` private key is MISSED (the model really does miss it).
 *
 * Every case runs the ACTUAL middleware against this stub on loopback. No
 * model, adapter, persistence or network egress. All identifiers are
 * synthetic; the nsec is the public NIP-19 test vector.
 *
 * Run: cd management-api && npx jest ../tests/contract/privacy-per-field.contract.spec.js
 */

const assert = require('node:assert/strict');
const http = require('node:http');

const pf = require('../../management-api/middleware/privacy-filter');
const {
  wrapWithPrivacyFilter, AdapterWriteRejected, maskPublicIds, unmaskPublicIds,
} = pf;

const PK = '3bf0c63fcb93463407af97a5e5ee64fa883d107ef9e558472c4eb9aaaefa459d';
const SHA = '2496889c0e4f1a7b3c5d9e8f7a6b5c4d3e2f1a0b';
const SHORT = '4eed2a71';
const BEAD = `urn:agentbox:bead:${PK}:sha256-12-27503c8b55d6`;
const NPUB = 'npub180cvv07tjdrrgpa0j7j7tmnyl2yr6yr7l8j4s3evf6u64th6gkwsyjh6w6';
const NSEC = 'nsec1vl029mgpspedva04g90vltkh6fvh240zqtv9k0t9af8935ke9laqsnlfe5';
const EMAIL = 'jane.doe@example.com';
const POD_PATH = `/pods/${NPUB}/memory/project-state/opf-fix-${SHA.slice(0, 12)}.json`;

/** Apply the model-like tagging to one text. Returns { text, replaced }. */
function modelLike(input) {
  const replaced = [];
  const tag = (entity, n = 1) => { for (let i = 0; i < n; i += 1) replaced.push({ entity_group: entity }); };
  let text = input;
  // Paths and URNs carrying an opaque run or an email: tagged whole.
  text = text.replace(/(?:urn:|\/)[^\s"]*(?:[0-9a-f]{7,}|npub1|@|%40)[^\s"]*/g, () => { tag('private_url'); return '[PRIVATE_URL]'; });
  text = text.replace(/npub1[0-9a-z]{20,}/g, () => { tag('private_person'); return '[PRIVATE_PERSON]'; });
  text = text.replace(/[a-z0-9._%+-]+@[a-z0-9.-]+\.[a-z]{2,}/gi, () => { tag('private_email', 2); return '[PRIVATE_EMAIL][PRIVATE_EMAIL]'; });
  text = text.replace(/Jane Doe/g, () => { tag('private_person', 2); return '[PRIVATE_PERSON][PRIVATE_PERSON]'; });
  // Hex runs: fragmented spans, as the real model returns them.
  text = text.replace(/(?=[0-9a-f]*\d)(?=[0-9a-f]*[a-f])[0-9a-f]{7,}/g, (m) => {
    tag('secret', 2);
    return `[SECRET]${m.slice(Math.floor(m.length / 2), Math.floor(m.length / 2) + 2)}[SECRET]`;
  });
  return { text, replaced };
}

async function modelStub({ failOn = null, hangOn = null } = {}) {
  const calls = [];
  const server = http.createServer((req, res) => {
    let body = '';
    req.on('data', (c) => { body += c; });
    req.on('end', () => {
      const parsed = JSON.parse(body);
      calls.push(parsed.text);
      if (hangOn && parsed.text.includes(hangOn)) return; // never answer
      if (failOn && parsed.text.includes(failOn)) { res.writeHead(500); res.end('{}'); return; }
      res.writeHead(200, { 'Content-Type': 'application/json' });
      res.end(JSON.stringify(modelLike(parsed.text)));
    });
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  process.env.OPF_ENDPOINT = `http://127.0.0.1:${server.address().port}`;
  process.env.OPF_MODE = 'local-cpu';
  return {
    calls,
    close: () => new Promise((r) => { server.closeAllConnections(); server.close(r); }),
  };
}

function harness(slot, method, policy) {
  const received = [];
  const fn = async (...args) => { received.push(args); return { ok: true }; };
  const manifest = { privacy_filter: { policy: { [slot]: policy } } };
  return { received, wrapped: wrapWithPrivacyFilter(slot, method, fn, manifest) };
}

/** Capture structured stderr events emitted by the middleware. */
function captureEvents() {
  const events = [];
  const orig = process.stderr.write;
  process.stderr.write = (s, ...rest) => {
    try { events.push(JSON.parse(String(s)).event); return true; } catch { return orig.call(process.stderr, s, ...rest); }
  };
  return { events, restore: () => { process.stderr.write = orig; } };
}

let stub = null;
let cap = null;
afterEach(async () => {
  if (cap) { cap.restore(); cap = null; }
  if (stub) { await stub.close(); stub = null; }
  delete process.env.OPF_ENDPOINT;
  delete process.env.OPF_MODE;
});

// ---------------------------------------------------------------------------
// The stub really does reproduce the original defect
// ---------------------------------------------------------------------------

test('the model-like stub destroys a hex field delimiter (the original defect)', () => {
  const joined = ['a', 'b'].join('--OPF-FIELD-0123456789abcdef0123456789abcdef--');
  assert.equal(modelLike(joined).text.split('--OPF-FIELD-0123456789abcdef0123456789abcdef--').length, 1);
});

// ---------------------------------------------------------------------------
// Multi-field writes: soft and strict
// ---------------------------------------------------------------------------

test('soft beads createEpic: title is redacted (not fail-open), actor pubkey and tags intact', async () => {
  stub = await modelStub(); cap = captureEvents();
  const { received, wrapped } = harness('beads', 'createEpic', 'soft');
  await wrapped({ title: `Call Jane Doe re ${SHORT}`, priority: 1, actor: PK, tags: ['privacy', 'opf'] });
  assert.equal(received.length, 1);
  const got = received[0][0];
  assert.equal(got.title, `Call [PRIVATE_PERSON][PRIVATE_PERSON] re ${SHORT}`);
  assert.equal(got.actor, PK);
  assert.deepEqual(got.tags, ['privacy', 'opf']);
  assert.ok(!cap.events.includes('opf_fail_open'), 'a multi-field write must not fail open');
});

test('soft beads createChild: a bead-URN parent_id and pubkey actor are not flagged', async () => {
  stub = await modelStub(); cap = captureEvents();
  const { received, wrapped } = harness('beads', 'createChild', 'soft');
  await wrapped({ title: 'Add tests', parent_id: BEAD, actor: PK });
  assert.deepEqual(received[0][0], { title: 'Add tests', parent_id: BEAD, actor: PK });
  assert.ok(!cap.events.includes('opf_fail_open'));
  assert.ok(stub.calls.every((t) => !t.includes(PK)), 'the bare ids are never sent to the model');
});

test('strict memory store: hex key accepted, content PII redacted, quoted ids survive', async () => {
  stub = await modelStub();
  const { received, wrapped } = harness('memory', 'store', 'strict');
  const key = `opf-fix-${SHA.slice(0, 12)}`;
  const value = `Landed in ${SHA}; bead ${BEAD}; reviewed by ${NPUB}; contact ${EMAIL}.`;
  await wrapped(key, value, 'project-state');
  assert.deepEqual(received[0], [
    key,
    `Landed in ${SHA}; bead ${BEAD}; reviewed by ${NPUB}; contact [PRIVATE_EMAIL][PRIVATE_EMAIL].`,
    'project-state',
  ]);
});

test('strict pods write: the real pod-path shape and a JSON-LD body with an @id pass', async () => {
  stub = await modelStub();
  const { received, wrapped } = harness('pods', 'write', 'strict');
  const body = JSON.stringify({ '@id': BEAD, value: `fixed in ${SHA}` });
  await wrapped(POD_PATH, body, 'application/ld+json');
  assert.deepEqual(received[0], [POD_PATH, body, 'application/ld+json']);
});

test('each field is its own request: no delimiter, no joined body', async () => {
  stub = await modelStub();
  const { wrapped } = harness('memory', 'store', 'strict');
  await wrapped({ key: 'k1', value: 'first field', metadata: { note: 'second field' } });
  assert.deepEqual([...stub.calls].sort(), ['first field', 'k1', 'second field']);
  assert.ok(stub.calls.every((t) => !/OPF-FIELD/.test(t)));
});

test('identical field texts are sent once and applied to every occurrence', async () => {
  stub = await modelStub();
  const { received, wrapped } = harness('memory', 'store', 'strict');
  await wrapped({ key: 'k', value: { a: `x ${EMAIL}`, b: `x ${EMAIL}` } });
  assert.equal(stub.calls.filter((t) => t === `x ${EMAIL}`).length, 1);
  assert.deepEqual(received[0][0].value, { a: 'x [PRIVATE_EMAIL][PRIVATE_EMAIL]', b: 'x [PRIVATE_EMAIL][PRIVATE_EMAIL]' });
});

test('a field with no ASCII letters is still classified (non-Latin names are personal data)', async () => {
  stub = await modelStub();
  const { wrapped } = harness('beads', 'createEpic', 'soft');
  await wrapped({ title: 'Иван Петров', description: '张伟', actor: PK });
  assert.ok(stub.calls.includes('Иван Петров'));
  assert.ok(stub.calls.includes('张伟'));
  assert.ok(!stub.calls.includes(PK), 'a field that is only an estate id needs no request');
});

test('opf_requests_total counts failed dispatches too, once per dispatch', async () => {
  stub = await modelStub({ failOn: 'boom' }); cap = captureEvents();
  const before = await pf._requestCount('beads', 'createEpicMetric');
  const { wrapped } = harness('beads', 'createEpicMetric', 'soft');
  await wrapped({ title: 'fine', description: 'boom', note: 'also fine' });
  await wrapped({ title: 'fine again', description: 'still fine' });
  assert.equal(await pf._requestCount('beads', 'createEpicMetric') - before, 2,
    'one per dispatch, the failed one included, regardless of field count');
  assert.ok(cap.events.includes('opf_fail_open'));
});

// ---------------------------------------------------------------------------
// The identifier screen still catches real personal data
// ---------------------------------------------------------------------------

test('strict pods write: an email in the pod path is IdentifierPiiDetected', async () => {
  stub = await modelStub();
  const { received, wrapped } = harness('pods', 'write', 'strict');
  await assert.rejects(
    () => wrapped(`/pods/${NPUB}/memory/personal-context/${encodeURIComponent(EMAIL)}.json`, '{}', 'application/ld+json'),
    (err) => err instanceof AdapterWriteRejected && /IdentifierPiiDetected/.test(err.message),
  );
  assert.equal(received.length, 0);
});

test('soft: personal data in an identifier is allowed with a fail-open event, payload original', async () => {
  stub = await modelStub(); cap = captureEvents();
  const { received, wrapped } = harness('beads', 'createEpic', 'soft');
  await wrapped({ title: 't', actor: `Jane Doe ${EMAIL}` });
  assert.equal(received[0][0].actor, `Jane Doe ${EMAIL}`);
  assert.ok(cap.events.includes('opf_fail_open'));
});

test('nsec in content is redacted locally and never reaches the sidecar', async () => {
  stub = await modelStub();
  const { received, wrapped } = harness('memory', 'store', 'strict');
  await wrapped('backup-note', `backup key ${NSEC} do not share`, 'project-state');
  assert.equal(received[0][1], 'backup key [SECRET] do not share');
  assert.ok(stub.calls.every((t) => !t.includes('nsec1')));
});

test('nsec in a key is rejected under strict even though the model misses it', async () => {
  stub = await modelStub();
  const { received, wrapped } = harness('memory', 'store', 'strict');
  await assert.rejects(() => wrapped(NSEC, 'v', 'ns'), /IdentifierPiiDetected/);
  assert.equal(received.length, 0);
});

// ---------------------------------------------------------------------------
// Failure handling across parallel requests
// ---------------------------------------------------------------------------

test('one failing field rejects the whole strict write; soft writes the original', async () => {
  stub = await modelStub({ failOn: 'boom' });
  const s = harness('memory', 'store', 'strict');
  await assert.rejects(() => s.wrapped({ key: 'k', value: 'fine', metadata: { note: 'boom' } }), AdapterWriteRejected);
  assert.equal(s.received.length, 0);

  cap = captureEvents();
  const so = harness('beads', 'createEpic', 'soft');
  await so.wrapped({ title: `boom ${EMAIL}`, description: `ok ${EMAIL}` });
  assert.deepEqual(so.received[0][0], { title: `boom ${EMAIL}`, description: `ok ${EMAIL}` },
    'fail-open means the ORIGINAL payload, never a partial redaction');
});

test('the 5 s deadline is shared by the whole dispatch, not per field', async () => {
  stub = await modelStub({ hangOn: 'slow' });
  const { received, wrapped } = harness('memory', 'store', 'strict');
  const t0 = Date.now();
  await assert.rejects(() => wrapped({ key: 'k', value: 'slow one', metadata: { note: 'slow two', other: 'slow three' } }), AdapterWriteRejected);
  const elapsed = Date.now() - t0;
  assert.ok(elapsed >= pf.OPF_DEADLINE_MS - 100 && elapsed < pf.OPF_DEADLINE_MS + 1500, `elapsed ${elapsed}ms`);
  assert.equal(received.length, 0);
}, 15000);

// ---------------------------------------------------------------------------
// The shape rules themselves
// ---------------------------------------------------------------------------

test('public-id masking covers the estate shapes and round-trips', () => {
  for (const id of [PK, SHA, SHORT, BEAD, NPUB, `did:nostr:${PK}`, 'sha256-12-27503c8b55d6'.slice(10)]) {
    const { masked, tokens } = maskPublicIds(`see ${id} here`);
    assert.equal(masked, 'see ‹id1› here', id);
    assert.equal(unmaskPublicIds(masked, tokens), `see ${id} here`);
  }
});

test('masking leaves non-identifiers alone', () => {
  for (const t of [
    '20261204',                              // digits only: a date stays classifiable
    'deadbeefcafe',                          // letters only
    '0123456789abcdef0123456789abcdef',      // 32 hex: not an estate id shape
    'ABCDEF0123456789',                      // upper case
    NSEC,                                    // private key: never allowlisted
    `x${SHA}`,                               // glued to other alphanumerics
  ]) {
    assert.deepEqual(maskPublicIds(t).tokens, [], t);
  }
});

test('a swallowed placeholder leaves its identifier redacted (safe direction)', () => {
  const { tokens } = maskPublicIds(`a ${SHA} b`);
  assert.equal(unmaskPublicIds('a [SECRET]1› b', tokens), 'a [SECRET]1› b');
});

test('text already containing placeholder brackets is not masked', () => {
  assert.deepEqual(maskPublicIds(`‹id1› ${SHA}`).tokens, []);
});
