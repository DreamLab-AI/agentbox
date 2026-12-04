'use strict';

/**
 * jj-items — the JunkieJarvis problem-item ledger (ADR-2088 amendment, 2026-12).
 *
 * A forum member's problem report becomes an ITEM. The local investigator works
 * it; it may ask the reporter to clarify (in the thread or by DM, its choice),
 * answer it, or escalate it to the operator (beema). Escalation is gated by an
 * explicit, single-use, expiring approval that is bound to a FROZEN brief: the
 * text beema approves is byte-for-byte the text the escalated agent receives,
 * so nothing a member posts after the approval request can reach that agent.
 *
 * State machine:
 *   investigating ──► answered
 *        │  ▲  ├────► awaiting-clarification ──(reporter replies)──► investigating
 *        │  │  └────► awaiting-approval ──(approve)──► escalated ──► resolved | declined | failed
 *        └──┴───────► failed
 *   awaiting-clarification / awaiting-approval expire to `stale`.
 *
 * Persistence is a small JSON file (default `$WORKSPACE/.agentbox/jj-items.json`,
 * mode 0600). Every method that changes state saves. No key material is stored.
 */

const fs = require('fs');
const path = require('path');
const crypto = require('crypto');

const DEFAULT_WORKSPACE = '/home/devuser/workspace';
const FILE_VERSION = 1;

/** Clarification and approval windows. */
const CLARIFY_EXPIRY_MS = 7 * 24 * 60 * 60 * 1000;
const APPROVAL_EXPIRY_MS = 24 * 60 * 60 * 1000;

/** Cap on stored member text per item, so one chatty thread cannot bloat the file. */
const MAX_TURNS = 30;
const MAX_TURN_CHARS = 4000;

const STATES = Object.freeze([
  'investigating',
  'awaiting-clarification',
  'awaiting-approval',
  'escalated',
  'answered',
  'resolved',
  'declined',
  'failed',
  'stale',
]);

/** States in which the item is still live (watched, resumable). */
const OPEN_STATES = new Set(['investigating', 'awaiting-clarification', 'awaiting-approval', 'escalated']);

function itemsFilePath(env = process.env) {
  return env.JJ_ITEMS_FILE
    || path.join(env.WORKSPACE || DEFAULT_WORKSPACE, '.agentbox/jj-items.json');
}

/** Short, human-typeable id: `jj-` + 6 lowercase base32-ish chars. */
function mintItemId(randomBytes = crypto.randomBytes) {
  const alphabet = 'abcdefghijkmnpqrstuvwxyz23456789';
  const bytes = randomBytes(6);
  let out = '';
  for (const b of bytes) out += alphabet[b % alphabet.length];
  return `jj-${out}`;
}

function sha256Hex(text) {
  return crypto.createHash('sha256').update(String(text), 'utf8').digest('hex');
}

function clip(text, n = MAX_TURN_CHARS) {
  const s = typeof text === 'string' ? text : '';
  return s.length > n ? `${s.slice(0, n)}…` : s;
}

class ItemLedger {
  /**
   * @param {{ file?: string, fsImpl?: object, persist?: boolean, now?: () => number, randomBytes?: Function }} opts
   */
  constructor({ file = itemsFilePath(), fsImpl = fs, persist = true, now = () => Date.now(), randomBytes } = {}) {
    this.file = file;
    this.fs = fsImpl;
    this.persist = persist;
    this.now = now;
    this.randomBytes = randomBytes || crypto.randomBytes;
    this.data = persist ? this._load() : { version: FILE_VERSION, items: {} };
  }

  _load() {
    try {
      const raw = JSON.parse(this.fs.readFileSync(this.file, 'utf8'));
      if (raw && raw.version === FILE_VERSION && raw.items && typeof raw.items === 'object') return raw;
    } catch { /* absent or unreadable: start empty */ }
    return { version: FILE_VERSION, items: {} };
  }

  _save() {
    if (!this.persist) return;
    const dir = path.dirname(this.file);
    this.fs.mkdirSync(dir, { recursive: true });
    const tmp = `${this.file}.tmp-${process.pid}`;
    this.fs.writeFileSync(tmp, JSON.stringify(this.data, null, 2), { mode: 0o600 });
    this.fs.renameSync(tmp, this.file);
  }

  get(id) {
    return this.data.items[id] || null;
  }

  all() {
    return Object.values(this.data.items);
  }

  open() {
    return this.all().filter((it) => OPEN_STATES.has(it.state));
  }

  /** Topic ids of items whose reporter may answer in the thread. */
  watchedTopics() {
    return [...new Set(
      this.all()
        .filter((it) => it.state === 'awaiting-clarification' && it.clarifyVia === 'thread' && it.topicId)
        .map((it) => it.topicId)
    )];
  }

  /** The item waiting on `reporter` in `topicId` (thread clarification), if any. */
  awaitingInThread(topicId, reporter) {
    return this.all().find((it) => it.state === 'awaiting-clarification'
      && it.clarifyVia === 'thread' && it.topicId === topicId && it.reporter === reporter) || null;
  }

  /** The most recent item waiting on `reporter` by DM, if any. */
  awaitingByDm(reporter) {
    return this.all()
      .filter((it) => it.state === 'awaiting-clarification' && it.clarifyVia === 'dm' && it.reporter === reporter)
      .sort((a, b) => b.updatedAt - a.updatedAt)[0] || null;
  }

  /**
   * Open a new item.
   * @param {{ reporter: string, title: string, problem: string, surface: 'channel'|'dm',
   *           channelId?: string|null, topicId?: string|null, srcEventId?: string|null, zone?: string|null,
   *           keyZone?: string|null }} spec
   */
  create(spec) {
    let id = mintItemId(this.randomBytes);
    while (this.data.items[id]) id = mintItemId(this.randomBytes);
    const t = this.now();
    const item = {
      id,
      state: 'investigating',
      reporter: spec.reporter,
      title: clip(spec.title, 200),
      surface: spec.surface === 'dm' ? 'dm' : 'channel',
      channelId: spec.channelId || null,
      topicId: spec.topicId || null,
      srcEventId: spec.srcEventId || null,
      zone: spec.zone || null,
      // The encrypted zone the report was posted in (its `zk` tag), or null:
      // the only zone whose posts the investigator may see decrypted.
      keyZone: spec.keyZone || null,
      turns: [{ role: 'reporter', text: clip(spec.problem), at: t }],
      clarifyVia: null,
      clarifyRounds: 0,
      brief: null,
      briefHash: null,
      approvalExpiresAt: null,
      approvedAt: null,
      outcome: null,
      createdAt: t,
      updatedAt: t,
    };
    this.data.items[id] = item;
    this._save();
    return item;
  }

  _transition(id, from, to, patch = {}) {
    const it = this.data.items[id];
    if (!it) throw new Error(`unknown item ${id}`);
    if (from && !from.includes(it.state)) throw new Error(`item ${id} is ${it.state}, not ${from.join('|')}`);
    if (!STATES.includes(to)) throw new Error(`bad state ${to}`);
    Object.assign(it, patch, { state: to, updatedAt: this.now() });
    this._save();
    return it;
  }

  /** Record a question JJ asked; park the item until the reporter answers. */
  askClarification(id, questions, via) {
    const it = this.get(id);
    const text = (questions || []).map((q, i) => `${i + 1}. ${q}`).join('\n');
    if (it) it.turns.push({ role: 'jj', text: clip(text), at: this.now() });
    if (it && it.turns.length > MAX_TURNS) it.turns.splice(1, it.turns.length - MAX_TURNS);
    return this._transition(id, ['investigating'], 'awaiting-clarification', {
      clarifyVia: via === 'dm' ? 'dm' : 'thread',
      clarifyRounds: (it ? it.clarifyRounds : 0) + 1,
    });
  }

  /** The reporter answered: append it and resume investigating. */
  addReporterReply(id, text) {
    const it = this.get(id);
    if (it) {
      it.turns.push({ role: 'reporter', text: clip(text), at: this.now() });
      if (it.turns.length > MAX_TURNS) it.turns.splice(1, it.turns.length - MAX_TURNS);
    }
    return this._transition(id, ['awaiting-clarification'], 'investigating');
  }

  markAnswered(id, reply) {
    const it = this.get(id);
    if (it) it.turns.push({ role: 'jj', text: clip(reply), at: this.now() });
    return this._transition(id, ['investigating'], 'answered', { outcome: 'answered' });
  }

  markFailed(id, reason) {
    return this._transition(id, null, 'failed', { outcome: clip(String(reason || 'failed'), 500) });
  }

  /**
   * Freeze the escalation brief and ask for approval. The hash is what the
   * approver confirms; `approve` re-checks it so the brief cannot drift.
   */
  requestApproval(id, brief) {
    const frozen = String(brief);
    return this._transition(id, ['investigating'], 'awaiting-approval', {
      brief: frozen,
      briefHash: sha256Hex(frozen),
      approvalExpiresAt: this.now() + APPROVAL_EXPIRY_MS,
    });
  }

  /**
   * Single-use approval. Returns `{ ok: true, item }` or `{ ok: false, reason }`.
   * The approver identity is checked by the caller (seal author === rumor author
   * === the configured escalation key); this checks state, expiry and the hash
   * prefix when one is given.
   */
  approve(id, { hashPrefix = null } = {}) {
    const it = this.get(id);
    if (!it) return { ok: false, reason: `no item ${id}` };
    if (it.state !== 'awaiting-approval') return { ok: false, reason: `item ${id} is ${it.state}, not awaiting approval` };
    if (!it.brief || sha256Hex(it.brief) !== it.briefHash) return { ok: false, reason: 'frozen brief does not match its hash' };
    if (this.now() > it.approvalExpiresAt) {
      this._transition(id, ['awaiting-approval'], 'stale', { outcome: 'approval expired' });
      return { ok: false, reason: `approval window for ${id} has expired` };
    }
    if (hashPrefix && !it.briefHash.startsWith(String(hashPrefix).toLowerCase())) {
      return { ok: false, reason: 'hash does not match the brief that was sent for approval' };
    }
    const item = this._transition(id, ['awaiting-approval'], 'escalated', { approvedAt: this.now() });
    return { ok: true, item };
  }

  finishEscalation(id, { state, outcome }) {
    if (!['resolved', 'declined', 'failed'].includes(state)) throw new Error(`bad escalation end state ${state}`);
    return this._transition(id, ['escalated'], state, { outcome: clip(String(outcome || ''), 2000) });
  }

  /** Expire parked items. Returns the ids that went stale. */
  expire() {
    const t = this.now();
    const gone = [];
    for (const it of this.all()) {
      if (it.state === 'awaiting-clarification' && t - it.updatedAt > CLARIFY_EXPIRY_MS) {
        Object.assign(it, { state: 'stale', outcome: 'no reply to clarification', updatedAt: t });
        gone.push(it.id);
      } else if (it.state === 'awaiting-approval' && it.approvalExpiresAt && t > it.approvalExpiresAt) {
        Object.assign(it, { state: 'stale', outcome: 'approval expired', updatedAt: t });
        gone.push(it.id);
      }
    }
    if (gone.length) this._save();
    return gone;
  }
}

module.exports = {
  ItemLedger,
  itemsFilePath,
  mintItemId,
  sha256Hex,
  STATES,
  OPEN_STATES,
  CLARIFY_EXPIRY_MS,
  APPROVAL_EXPIRY_MS,
};
