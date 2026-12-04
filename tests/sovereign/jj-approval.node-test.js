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
const { generateSecretKey, getPublicKey, nip17 } = require('../../management-api/node_modules/nostr-tools');

const jj = require('../../management-api/lib/junkiejarvis-agent');
const { ItemLedger } = require('../../management-api/lib/jj-items');

const silentLogger = { info() {}, warn() {}, error() {}, debug() {} };
const bridge = { subscribe() { return 's'; }, unsubscribe() {}, async publish(e) { return e; } };

function setup(escalationSk) {
  const jjSk = generateSecretKey();
  const signer = jj.signerFromHex(Buffer.from(jjSk).toString('hex'));
  const ledger = new ItemLedger({ persist: false });
  const calls = [];
  const agent = new jj.JunkieJarvisAgent({
    bridge, signer, logger: silentLogger, items: ledger,
    llm: async () => 'chat reply',
    investigate: async () => ({ verdict: null, error: 'unused' }),
    escalationPubkey: getPublicKey(escalationSk),
    runEscalation: async (item) => { calls.push(item); return { ok: true, declined: false, report: 'done' }; },
  });
  agent._startedAt = 0;
  agent._sendDm = async () => ({});
  const it = ledger.create({ reporter: 'a'.repeat(64), title: 'T', problem: 'P', surface: 'dm' });
  ledger.requestApproval(it.id, 'FROZEN BRIEF');
  return { agent, ledger, calls, jjPk: signer.pubkey, it: ledger.get(it.id) };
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
