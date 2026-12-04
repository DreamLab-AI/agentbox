'use strict';

/**
 * jj-governance — JunkieJarvis escalation approvals on the forum's governance
 * panel (ADR-2088 amendment 2026-12-04 (b)).
 *
 * JunkieJarvis publishes one panel (31400, `d=jj-escalations`) and, per item
 * awaiting approval, one case card (31402, `d=<item id>`). Any forum admin
 * decides with a signed 31403 bound to that exact card. Pure builders and
 * validators live here; relay I/O and state changes stay in the agent.
 *
 * PRIVACY: governance events are served to every socket unauthenticated and
 * have no scoping field, so a card carries NOTHING derived from member text:
 * only the item id, the zone's public display name, the frozen brief's sha256,
 * the risk tier and fixed wording. The brief itself travels only by NIP-17 DM
 * (`brief jj-xxxxxx`, admins only).
 *
 * Builders reuse agent-control-surface (no hand-built governance events), and
 * the 31402 content key order is the builder's fixed order, so a rebuilt card
 * for the same item and timestamp has the same id.
 */

const acs = require('./agent-control-surface');
const contract = require('./governance-contract');

/** The panel's `d` tag. */
const PANEL_D = 'jj-escalations';
const PANEL_TITLE = 'Member problem escalations';
const KIND_DELETION = 5;

/** Decisions JunkieJarvis acts on. delegate/promote/demote/precedent are ignored. */
const ACCEPTED_ACTIONS = Object.freeze(['approve', 'reject', 'amend']);

/** Longest amendment accepted: refused, never truncated (the brief DM must fit one NIP-44 message). */
const MAX_AMENDMENT_CHARS = 4000;

/** check-whitelist timeout. A slow relay is "not admin", never "admin". */
const ADMIN_CHECK_TIMEOUT_MS = 5000;

/** Cache window for `brief` requests only. Decisions always use a fresh lookup. */
const BRIEF_ADMIN_CACHE_MS = 60 * 1000;

const HEX64 = /^[0-9a-f]{64}$/;

let nostrTools = null;
function nt() {
  if (!nostrTools) nostrTools = require('nostr-tools');
  return nostrTools;
}

function nowSecs() {
  return Math.floor(Date.now() / 1000);
}

/** Fixed card title. Contains the id only. */
function cardTitle(itemId) {
  return `Member problem escalation ${itemId}`;
}

/** Fixed instruction line shown on the card. Contains the id only. */
function cardInstruction(itemId) {
  return `The brief is private. DM JunkieJarvis \`brief ${itemId}\` to read it. `
    + 'Decision text on this card is public: do not quote member posts in your reason or amendment.';
}

/** Unsigned 31400: the escalation panel. */
function buildPanel({ createdAt } = {}) {
  return acs.buildPanelDefinition({
    panelId: PANEL_D,
    title: PANEL_TITLE,
    description: 'JunkieJarvis could not resolve these forum problem reports itself. '
      + 'Approving hands the frozen brief to a Claude session in the agentbox that may fix, merge and deploy. '
      + 'Briefs are private: DM JunkieJarvis `brief <id>` to read one.',
    schema: 'action-inbox',
    layout: 'inbox-table',
    fields: [
      { name: 'item', fieldType: 'string', label: 'Item' },
      { name: 'zone', fieldType: 'string', label: 'Zone' },
      { name: 'brief_sha256', fieldType: 'string', label: 'Brief sha256' },
      { name: 'risk_tier', fieldType: 'string', label: 'Risk tier' },
    ],
    actions: [
      { id: 'approve', label: 'Approve', style: 'primary' },
      { id: 'reject', label: 'Reject', style: 'destructive' },
      { id: 'amend', label: 'Amend and approve', style: 'secondary' },
    ],
    createdAt,
    extraTags: [['t', 'jj-escalation']],
  });
}

/**
 * Unsigned 31402: one item's case card. `zoneLabel` must be public config (the
 * zone's display name), never anything a member wrote.
 * @param {{ id: string, briefHash: string }} item
 * @param {{ jjPubkey: string, zoneLabel?: string|null, createdAt?: number }} opts
 */
function buildCard(item, { jjPubkey, zoneLabel = null, createdAt } = {}) {
  if (!item || !/^jj-[a-z2-9]{6}$/.test(item.id || '')) throw new TypeError('buildCard: item id is malformed');
  if (!HEX64.test(item.briefHash || '')) throw new TypeError('buildCard: item has no brief hash');
  if (!HEX64.test(jjPubkey || '')) throw new TypeError('buildCard: jjPubkey must be 64 hex');
  return acs.buildActionRequest({
    panelId: item.id,
    priority: 'high',
    category: 'manual_submission',
    subjectKind: 'opaque',
    subjectId: item.id,
    title: cardTitle(item.id),
    reasoning: cardInstruction(item.id),
    fields: {
      item: item.id,
      zone: typeof zoneLabel === 'string' && zoneLabel ? zoneLabel : 'direct message',
      brief_sha256: item.briefHash,
      risk_tier: 'high',
    },
    createdAt,
    extraTags: [
      ['a', `${contract.PANEL_DEFINITION}:${jjPubkey}:${PANEL_D}`],
      ['panel', PANEL_D],
      ['risk-tier', 'high'],
      ['t', 'jj-escalation'],
    ],
  });
}

/**
 * Unsigned kind-5 withdrawal of a published card: `e` = the card id, `a` = its
 * coordinate, `k` = 31402. The reason is fixed wording plus the item id.
 */
function buildWithdrawal({ itemId, card, jjPubkey, reason = 'closed', createdAt } = {}) {
  if (!card || !HEX64.test(card.eventId || '')) throw new TypeError('buildWithdrawal: card has no event id');
  return {
    kind: KIND_DELETION,
    created_at: typeof createdAt === 'number' ? createdAt : nowSecs(),
    tags: [
      ['e', card.eventId],
      ['a', `${contract.ACTION_REQUEST}:${jjPubkey}:${card.d}`],
      ['k', String(contract.ACTION_REQUEST)],
    ],
    content: `${itemId} ${reason}`,
  };
}

function tagValue(ev, name) {
  const t = (ev.tags || []).find((x) => Array.isArray(x) && x[0] === name);
  return t ? t[1] : undefined;
}

/** The first `e` tag with no marker: the request a decision is bound to (dream-engine `bound_request`). */
function boundRequest(ev) {
  const t = (ev.tags || []).find((x) => Array.isArray(x) && x[0] === 'e' && (x[3] === undefined || x[3] === ''));
  return t ? t[1] : undefined;
}

/**
 * Signature check that ignores any cached verification on the object
 * (nostr-tools memoises a verified flag on the event; a clone has none).
 */
function verifyFresh(ev) {
  if (!ev || typeof ev !== 'object') return false;
  const plain = {
    id: ev.id, pubkey: ev.pubkey, created_at: ev.created_at, kind: ev.kind, tags: ev.tags, content: ev.content, sig: ev.sig,
  };
  try { return nt().verifyEvent(JSON.parse(JSON.stringify(plain))) === true; } catch { return false; }
}

/**
 * Validate a 31403 against the card JunkieJarvis published. Everything except
 * the admin check (async, done by the caller with a FRESH lookup).
 *
 * @param {object} ev  the 31403
 * @param {{ card: { eventId: string, d: string }, jjPubkey: string, verify?: (ev) => boolean }} ctx
 * @returns {{ ok: true, action: 'approve'|'reject'|'amend', diff: string|null, decider: string }
 *          | { ok: false, reason: string }}
 */
function validateDecision(ev, { card, jjPubkey, verify = verifyFresh } = {}) {
  if (!ev || ev.kind !== contract.ACTION_RESPONSE) return { ok: false, reason: 'not a 31403' };
  if (!card || !card.eventId || !card.d) return { ok: false, reason: 'no published card for this case' };
  if (typeof ev.pubkey !== 'string' || !HEX64.test(ev.pubkey)) return { ok: false, reason: 'bad pubkey' };
  if (ev.pubkey === jjPubkey) return { ok: false, reason: 'self-signed' };
  if (!verify(ev)) return { ok: false, reason: 'signature does not verify' };
  if (tagValue(ev, 'd') !== card.d) return { ok: false, reason: 'd does not match the case' };
  if (boundRequest(ev) !== card.eventId) return { ok: false, reason: 'not bound to the current card' };
  let body;
  try { body = JSON.parse(ev.content); } catch { return { ok: false, reason: 'content is not JSON' }; }
  const action = body && typeof body.action === 'string' ? body.action : '';
  if (!ACCEPTED_ACTIONS.includes(action)) return { ok: false, reason: `action ${JSON.stringify(action)} is not handled` };
  let diff = null;
  if (action === 'amend') {
    diff = typeof body.diff === 'string' ? body.diff.trim() : '';
    if (!diff) return { ok: false, reason: 'amend without an amendment' };
    if (diff.length > MAX_AMENDMENT_CHARS) return { ok: false, reason: `amendment longer than ${MAX_AMENDMENT_CHARS} characters` };
  }
  return { ok: true, action, diff, decider: ev.pubkey };
}

/** The frozen amended brief Claude receives (pure). */
function amendBrief(brief, approverLabel, diff) {
  return `${brief}\n\nOperator amendment (${approverLabel}):\n${diff}`;
}

/** npub for display; hex when nostr-tools is unavailable (jest). */
function npubOf(hex) {
  try { return nt().nip19.npubEncode(hex); } catch { return hex; }
}

/**
 * A FRESH admin check against the relay's public `GET /api/check-whitelist`.
 * No cache. Fails closed: a timeout, network error, non-2xx, non-JSON or a
 * non-boolean `isAdmin` all answer `{ admin: false, error }`.
 *
 * @returns {(pubkey: string) => Promise<{ admin: boolean, error?: string }>}
 */
function makeFreshAdminCheck({ fetchImpl = globalThis.fetch, baseUrl, timeoutMs = ADMIN_CHECK_TIMEOUT_MS } = {}) {
  return async function checkAdmin(pubkey) {
    if (!HEX64.test(pubkey || '')) return { admin: false, error: 'bad pubkey' };
    if (!baseUrl) return { admin: false, error: 'FORUM_RELAY_URL is not set' };
    if (typeof fetchImpl !== 'function') return { admin: false, error: 'no fetch' };
    const ctrl = typeof AbortController === 'function' ? new AbortController() : null;
    let timer = null;
    const timeout = new Promise((resolve) => {
      timer = setTimeout(() => { if (ctrl) ctrl.abort(); resolve({ admin: false, error: 'check-whitelist timed out' }); }, timeoutMs);
    });
    const lookup = (async () => {
      let res;
      try {
        res = await fetchImpl(`${baseUrl}/api/check-whitelist?pubkey=${pubkey}`, ctrl ? { signal: ctrl.signal } : undefined);
      } catch (err) {
        return { admin: false, error: `check-whitelist unreachable: ${err && err.message}` };
      }
      if (!res || !res.ok) return { admin: false, error: `check-whitelist HTTP ${res ? res.status : 'no response'}` };
      let body;
      try { body = await res.json(); } catch { return { admin: false, error: 'check-whitelist returned non-JSON' }; }
      if (!body || typeof body.isAdmin !== 'boolean') return { admin: false, error: 'check-whitelist response has no isAdmin' };
      return { admin: body.isAdmin === true };
    })();
    try {
      return await Promise.race([lookup, timeout]);
    } finally {
      clearTimeout(timer);
    }
  };
}

/**
 * Wrap a fresh check with a short positive-and-negative cache, for `brief`
 * requests ONLY. Errors are never cached.
 */
function withShortCache(check, { ttlMs = BRIEF_ADMIN_CACHE_MS, now = () => Date.now() } = {}) {
  const cache = new Map();
  return async function cachedAdmin(pubkey) {
    const hit = cache.get(pubkey);
    if (hit && now() - hit.at < ttlMs) return { admin: hit.admin };
    const r = await check(pubkey);
    if (!r.error) cache.set(pubkey, { admin: r.admin, at: now() });
    return r;
  };
}

module.exports = {
  PANEL_D,
  PANEL_TITLE,
  KIND_DELETION,
  ACCEPTED_ACTIONS,
  MAX_AMENDMENT_CHARS,
  ADMIN_CHECK_TIMEOUT_MS,
  BRIEF_ADMIN_CACHE_MS,
  cardTitle,
  cardInstruction,
  buildPanel,
  buildCard,
  buildWithdrawal,
  boundRequest,
  verifyFresh,
  validateDecision,
  amendBrief,
  npubOf,
  makeFreshAdminCheck,
  withShortCache,
};
