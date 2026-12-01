#!/usr/bin/env node
'use strict';
/**
 * nostr-send — deliberate one-shot DM to the operator's phone.
 *
 *   node nostr-send.cjs "text to send"
 *   echo "text" | node nostr-send.cjs
 *
 * Gift-wraps (NIP-59) a self-DM on the mirror child key and publishes it to the
 * cloud relay on a short-lived connection, then exits. This is the crisp,
 * on-purpose counterpart to the per-turn live mirror: an agent in any tmux tab
 * can call it to push a targeted status line to Amethyst. Same child-key
 * derivation and relay as the gateway; no new deps; fail-open (exit 0).
 */
const crypto = require('crypto');
const path = require('path');
// Custody W2: the operator key, file-only under [security].role_isolation.
const { operatorKeyHex } = require(path.join(__dirname, '..', 'hooks', 'lib', 'operator-key.cjs'));
// A long message goes as numbered parts, never a silent 3,500-char cut (2026-11-18).
const { splitParts } = require(path.join(__dirname, 'dm-parts.cjs'));
const MAX_BODY = 3500;

const DEFAULT_RELAY = 'wss://dreamlab-nostr-relay-v2.solitary-paper-764d.workers.dev';
const KIND_DM_RUMOR = 14;
const KIND_AUTH = 22242;
const AB = path.resolve(__dirname, '..', '..');
const nowSec = () => Math.floor(Date.now() / 1000);
const req = (c) => { for (const p of c) { try { return require(p); } catch { /* next */ } } return null; };
const tools = req([path.join(AB, 'management-api', 'node_modules', 'nostr-tools'), path.join(AB, 'mcp', 'node_modules', 'nostr-tools'), 'nostr-tools']);
const WS = req([path.join(AB, 'management-api', 'node_modules', 'ws'), path.join(AB, 'mcp', 'node_modules', 'ws'), 'ws']);
if (!tools || !WS) process.exit(0);

const envFirst = (...ks) => { for (const k of ks) { const v = process.env[k]; if (v && String(v).trim()) return String(v).trim(); } return ''; };
// Same identity selection as the gateway: default to the whitelisted operator/
// admin key so replies reach the recipient the relay accepts (and your phone reads).
function loadIdentity() {
  const hex = operatorKeyHex({ log: (m) => process.stderr.write(`[nostr-send] ${m}\n`) });
  if (!/^[0-9a-f]{64}$/i.test(hex)) return null;
  const mode = (envFirst('AGENTBOX_GATEWAY_IDENTITY') || 'operator').toLowerCase();
  try {
    if (mode === 'child') {
      const tag = envFirst('AGENTBOX_MIRROR_KEY_TAG') || 'agentbox-mirror-v1';
      return Uint8Array.from(crypto.createHmac('sha256', Buffer.from(hex, 'hex')).update(tag).digest());
    }
    return Uint8Array.from(Buffer.from(hex, 'hex'));
  } catch { return null; }
}
const sk = loadIdentity();
if (!sk) process.exit(0);
const pub = tools.getPublicKey(sk);
const relay = /^wss?:\/\//i.test(process.env.NOSTR_MIRROR_RELAY || '') ? process.env.NOSTR_MIRROR_RELAY.trim() : DEFAULT_RELAY;

function readInput() {
  const arg = process.argv.slice(2).join(' ').trim();
  if (arg) return Promise.resolve(arg);
  return new Promise((res) => { let b = ''; process.stdin.on('data', (d) => (b += d)); process.stdin.on('end', () => res(b.trim())); setTimeout(() => res(b.trim()), 2000); });
}

(async () => {
  const text = (await readInput()) || '(empty)';
  const wraps = splitParts(text, MAX_BODY).map((content) => tools.nip59.wrapEvent(
    { kind: KIND_DM_RUMOR, created_at: nowSec(), tags: [['p', pub], ['client', 'agentbox-nostr-send']], content, pubkey: pub }, sk, pub));
  const pending = new Map(wraps.map((w) => [w.id, w]));
  let rejected = '';
  const ws = new WS(relay);
  const done = (code) => { try { ws.close(); } catch { /* noop */ } process.exit(code); };
  const timer = setTimeout(() => done(0), 8000 + 1000 * wraps.length);
  const publish = () => { for (const w of pending.values()) ws.send(JSON.stringify(['EVENT', w])); };
  ws.on('open', publish);
  ws.on('message', (d) => {
    let m; try { m = JSON.parse(typeof d === 'string' ? d : d.toString('utf8')); } catch { return; }
    if (m[0] === 'AUTH') { try { const e = tools.finalizeEvent({ kind: KIND_AUTH, created_at: nowSec(), tags: [['relay', relay], ['challenge', String(m[1])]], content: '' }, sk); ws.send(JSON.stringify(['AUTH', e])); publish(); } catch { /* noop */ } }
    if (m[0] === 'OK' && pending.has(m[1])) {
      if (!m[2]) rejected = rejected || String(m[3] || 'rejected');
      pending.delete(m[1]);
      if (!pending.size) {
        clearTimeout(timer);
        process.stdout.write(rejected ? `rejected: ${rejected}\n` : `sent${wraps.length > 1 ? ` (${wraps.length} parts)` : ''}\n`);
        done(rejected ? 1 : 0);
      }
    }
  });
  ws.on('error', () => done(0));
})();
