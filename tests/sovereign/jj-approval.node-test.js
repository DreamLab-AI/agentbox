'use strict';

/**
 * JunkieJarvis escalation approval over REAL NIP-17 crypto (ADR-2088
 * amendment, 2026-12). The jest suite (jj-investigator.test.js) fakes the
 * signer's unwrapAny; this proves the production path: `signerFromHex` has no
 * unwrapAny of its own, so the agent falls through to `zoneKeys.unwrapAny`,
 * which must report the seal author for an approval to count.
 *
 * Runner: node:test (`node --test tests/sovereign/jj-approval.node-test.js`,
 * part of management-api `npm run test:node`) — nostr-tools pulls ESM-only
 * @noble packages the jest runtime cannot require. Keys are generated per run.
 */

const { test } = require('node:test');
const assert = require('node:assert/strict');
const { generateSecretKey, getPublicKey, finalizeEvent, verifyEvent, nip17, nip19 } = require('../../management-api/node_modules/nostr-tools');

const jj = require('../../management-api/lib/junkiejarvis-agent');
const { ItemLedger, sha256Hex } = require('../../management-api/lib/jj-items');
const gov = require('../../management-api/lib/jj-governance');

const silentLogger = { info() {}, warn() {}, error() {}, debug() {} };
const FORUM_RELAY = 'wss://forum.test';

function makeBridge() {
  const governance = [];
  return {
    governance,
    subscribe() { return 's'; },
    unsubscribe() {},
    async publish(e) { return e; },
    async publishSigned(ev) { governance.push(ev); return { [FORUM_RELAY]: { ok: true, message: '' } }; },
  };
}

/**
 * `admins` are the pubkeys the (injected) relay check-whitelist calls admins.
 * Everything else is production: signerFromHex, zoneKeys.unwrapAny, the real
 * Schnorr verifier, real npub encoding.
 */
function setup(escalationSk, { admins = [getPublicKey(escalationSk)] } = {}) {
  const jjSk = generateSecretKey();
  const signer = jj.signerFromHex(Buffer.from(jjSk).toString('hex'));
  const ledger = new ItemLedger({ persist: false });
  const calls = [];
  const dms = [];
  const bridge = makeBridge();
  const adminSet = new Set(admins);
  const agent = new jj.JunkieJarvisAgent({
    bridge, signer, logger: silentLogger, items: ledger,
    llm: async () => 'chat reply',
    investigate: async () => ({ verdict: null, error: 'unused' }),
    escalationPubkey: getPublicKey(escalationSk),
    runEscalation: async (item) => { calls.push({ ...item }); return { ok: true, declined: false, report: 'done' }; },
    adminCheck: async (pk) => ({ admin: adminSet.has(pk) }),
    governanceRelay: FORUM_RELAY,
    relayHttpBase: null,
    zoneLabelOf: () => null,
    queryOnce: async () => [],
  });
  agent._startedAt = 0;
  agent._sendDm = async (to, text) => { dms.push([to, text]); return {}; };
  const it = ledger.create({ reporter: 'a'.repeat(64), title: 'T', problem: 'P', surface: 'dm' });
  ledger.requestApproval(it.id, 'FROZEN BRIEF');
  return { agent, ledger, calls, dms, bridge, signer, jjSk, jjPk: signer.pubkey, it: ledger.get(it.id) };
}

/** A real, Schnorr-signed 31403 from `sk`. */
function signedDecision(sk, card, { action = 'approve', diff, e = card.eventId, d = card.d, createdAt } = {}) {
  return finalizeEvent({
    kind: 31403,
    created_at: createdAt || Math.floor(Date.now() / 1000),
    tags: [['d', d], ['e', e]],
    content: JSON.stringify({ action, ...(diff !== undefined ? { diff } : {}), reasoning: 'Read the brief by DM; safe to run as written.' }),
  }, sk);
}

async function settle(agent) {
  await agent._decisions._tail;
  await agent._escalations._tail;
}

test('production signer has no unwrapAny, so zoneKeys.unwrapAny (which reports the sealer) is used', () => {
  assert.equal(jj.signerFromHex(Buffer.from(generateSecretKey()).toString('hex')).unwrapAny, undefined);
});

test('a real gift-wrapped "approve <id> <hash>" from the escalation key hands the frozen brief to Claude', async () => {
  const beemaSk = generateSecretKey();
  const { agent, ledger, calls, jjPk, it } = setup(beemaSk);
  const wrap = nip17.wrapEvent(beemaSk, { publicKey: jjPk }, `approve ${it.id} ${it.briefHash.slice(0, 12)}`);
  await agent._handleDm(wrap);
  await agent._escalations._tail;
  assert.equal(calls.length, 1);
  assert.equal(calls[0].brief, 'FROZEN BRIEF');
  assert.equal(ledger.get(it.id).state, 'resolved');
});

test('the same approval from any other key is ordinary chat and approves nothing', async () => {
  const beemaSk = generateSecretKey();
  const { agent, ledger, calls, jjPk, it } = setup(beemaSk);
  const wrap = nip17.wrapEvent(generateSecretKey(), { publicKey: jjPk }, `approve ${it.id} ${it.briefHash.slice(0, 12)}`);
  await agent._handleDm(wrap);
  await agent._escalations._tail;
  assert.equal(calls.length, 0);
  assert.equal(ledger.get(it.id).state, 'awaiting-approval');
});

// ── governance panel (amendment 2026-12-04 (b)): real signatures ─────────────

test('the card JunkieJarvis publishes is a real signed 31402 with a verifiable id, recorded in the ledger', async () => {
  const { agent, ledger, bridge, jjPk, it } = setup(generateSecretKey());
  const card = await agent._publishCard(it);
  assert.ok(card);
  assert.equal(card.pubkey, jjPk);
  assert.equal(verifyEvent(card), true);
  assert.deepEqual(bridge.governance.map((e) => e.kind), [31400, 31402]);
  assert.equal(ledger.get(it.id).card.eventId, card.id);
});

test('a real 31403 from an admin bound to the card approves; npub is recorded and Claude gets the frozen brief', async () => {
  const beemaSk = generateSecretKey();
  const adminSk = generateSecretKey();
  const { agent, ledger, calls, it } = setup(beemaSk, { admins: [getPublicKey(beemaSk), getPublicKey(adminSk)] });
  await agent._publishCard(it);
  await agent._onEvent(signedDecision(adminSk, ledger.get(it.id).card));
  await settle(agent);
  assert.equal(calls.length, 1);
  assert.equal(calls[0].brief, 'FROZEN BRIEF');
  assert.equal(calls[0].approver, getPublicKey(adminSk));
  assert.equal(calls[0].approverLabel, nip19.npubEncode(getPublicKey(adminSk)));
  assert.equal(ledger.get(it.id).state, 'resolved');
  assert.equal(ledger.get(it.id).card.withdrawnAt > 0, true);
});

test('real 31403s that must not count: non-admin key, self-signed, wrong e, tampered after signing', async () => {
  const beemaSk = generateSecretKey();
  const adminSk = generateSecretKey();
  const { agent, ledger, calls, jjSk, it } = setup(beemaSk, { admins: [getPublicKey(adminSk)] });
  await agent._publishCard(it);
  const card = ledger.get(it.id).card;
  const tampered = signedDecision(adminSk, card, { action: 'reject' });
  verifyEvent(tampered); // nostr-tools memoises a verified flag on the object…
  tampered.content = JSON.stringify({ action: 'approve' }); // …which must not survive tampering
  for (const ev of [
    signedDecision(generateSecretKey(), card),                      // not an admin (e.g. a delegated reviewer)
    signedDecision(jjSk, card),                                     // JunkieJarvis's own key
    signedDecision(adminSk, card, { e: 'f'.repeat(64) }),           // bound to some other request
    tampered,
  ]) await agent._onEvent(ev);
  await settle(agent);
  assert.equal(calls.length, 0);
  assert.equal(ledger.get(it.id).state, 'awaiting-approval');
});

test('a stale republish: an approval bound to the previous card does not carry over', async () => {
  const adminSk = generateSecretKey();
  const { agent, ledger, calls, it } = setup(generateSecretKey(), { admins: [getPublicKey(adminSk)] });
  await agent._publishCard(it);
  const first = ledger.get(it.id).card;
  // Republished a second later: same d, new id (same second → same id, by design).
  const again = await agent._publishGovernance(gov.buildCard(it, { jjPubkey: agent.pubkey, createdAt: first.publishedAt + 1 }), 'card');
  ledger.setCard(it.id, { eventId: again.id, d: it.id, publishedAt: again.created_at, briefHash: it.briefHash });
  assert.notEqual(ledger.get(it.id).card.eventId, first.eventId);
  await agent._onEvent(signedDecision(adminSk, first));
  await settle(agent);
  assert.equal(calls.length, 0);
});

test('a real amend: Claude receives brief + amendment, re-hashed; the original hash is kept', async () => {
  const adminSk = generateSecretKey();
  const { agent, ledger, calls, it } = setup(generateSecretKey(), { admins: [getPublicKey(adminSk)] });
  await agent._publishCard(it);
  await agent._onEvent(signedDecision(adminSk, ledger.get(it.id).card, { action: 'amend', diff: 'Fix the worker only.' }));
  await settle(agent);
  const want = `FROZEN BRIEF\n\nOperator amendment (${nip19.npubEncode(getPublicKey(adminSk))}):\nFix the worker only.`;
  assert.equal(calls[0].brief, want);
  assert.equal(calls[0].briefHash, sha256Hex(want));
  assert.equal(calls[0].originalBriefHash, sha256Hex('FROZEN BRIEF'));
});

test('a real NIP-17 "approve" from a non-beema admin approves; beema is copied', async () => {
  const beemaSk = generateSecretKey();
  const adminSk = generateSecretKey();
  const { agent, ledger, calls, dms, jjPk, it } = setup(beemaSk, { admins: [getPublicKey(beemaSk), getPublicKey(adminSk)] });
  await agent._handleDm(nip17.wrapEvent(adminSk, { publicKey: jjPk }, `approve ${it.id} ${it.briefHash.slice(0, 12)}`));
  await settle(agent);
  assert.equal(calls.length, 1);
  assert.equal(calls[0].approvedVia, 'dm');
  assert.ok(dms.some(([to, text]) => to === getPublicKey(beemaSk) && text.startsWith(`Approved ${it.id}`)));
  assert.equal(ledger.get(it.id).state, 'resolved');
});

test('a real NIP-17 "brief" from an admin returns the brief; from a non-admin, a refusal with no item content', async () => {
  const adminSk = generateSecretKey();
  const strangerSk = generateSecretKey();
  const { agent, dms, jjPk, it } = setup(generateSecretKey(), { admins: [getPublicKey(adminSk)] });
  await agent._handleDm(nip17.wrapEvent(adminSk, { publicKey: jjPk }, `brief ${it.id}`));
  assert.equal(dms[0][0], getPublicKey(adminSk));
  assert.ok(dms[0][1].includes('FROZEN BRIEF') && dms[0][1].includes(it.briefHash));
  await agent._handleDm(nip17.wrapEvent(strangerSk, { publicKey: jjPk }, `brief ${it.id}`));
  assert.deepEqual(dms[1], [getPublicKey(strangerSk), jj.NOT_ADMIN_REPLY]);
  assert.ok(!dms[1][1].includes('FROZEN') && !dms[1][1].includes(it.briefHash));
});

test('verifyFresh ignores the verified flag nostr-tools caches on an event object', () => {
  const sk = generateSecretKey();
  const ev = finalizeEvent({ kind: 31403, created_at: 1, tags: [], content: '{"action":"approve"}' }, sk);
  assert.equal(verifyEvent(ev), true);
  ev.content = '{"action":"reject"}';
  assert.equal(gov.verifyFresh(ev), false);
});
