'use strict';

/**
 * skill-route.cjs — the one place that knows how to ask the judge which skill
 * should handle a turn (ADR-2091; egress accepted by ADR-2090).
 *
 * Two consumers share it and must not drift apart:
 *   • config/hooks/skill-route.cjs       — the UserPromptSubmit hook (every turn)
 *   • skills/skill-router/scripts/route.mjs — the /route slash command (on demand)
 *
 * What it does: builds the candidate map from every baked skill's frontmatter
 * `description`. For the hook, `[skills.routing].scope` decides how much of it is offered:
 * "registered" narrows it to the Claude Code registration manifest
 * skills/registered-skills.txt, "all" offers the whole baked tree (ADR-2192); the /route
 * CLI always sees the whole tree. A pick the Skill tool cannot load is injected with the
 * path of its SKILL.md. Composes the ADR-2089 `status` field in at the point of use,
 * and puts ONE Choice question to System One (model Jev) with the user's turn as
 * state. It returns an OUTCOME, never throws: `routed`, `skipped` (with a reason)
 * or `failed` (with a reason). Fail-open is the contract — the always-loaded
 * descriptions and the routing table are the normal path whenever this returns
 * anything but `routed`, not an error branch (ADR-2090).
 *
 * What it deliberately does not do:
 *   • persist the prompt anywhere — the log line carries lengths and picks only;
 *   • retry inside the hook — a slow judge must cost the turn nothing; the CLI
 *     path may ask for retries because a human is waiting on purpose;
 *   • trust a high confidence — a wrong pick was measured at 0.94 (ADR-2089), so a
 *     high number never vouches for a pick and is only reported. The one use of the
 *     number is the opt-in floor (`[skills.routing].min_confidence`, off at 0): it
 *     distrusts a LOW confidence and turns that pick into `none`, so the line stays
 *     out of the model's context. It is fitted to one judge's score scale and must be
 *     re-fitted when the judge changes (ADR-2090 amendment).
 */

const fs = require('fs');
const path = require('path');
const os = require('os');
const jevOption = require('./jev-option.cjs');

const DEFAULT_API = 'https://api.typesafe.ai/v1/systemone';
const DEFAULT_MODEL = 'jev-latest';
const DEFAULT_TIMEOUT_MS = 4000;
const DEFAULT_MIN_CHARS = 24;
const DEFAULT_SKILLS_DIR = '/opt/agentbox/skills';
/**
 * Where the Claude Code registration manifest lives: the checkout this library sits in
 * (config/hooks/lib → <root>/skills), then the baked copy. The two coincide in the image
 * because the baked layout mirrors the repo (/opt/agentbox/config/hooks/lib → /opt/agentbox/skills).
 */
const REGISTERED_MANIFEST_CANDIDATES = [
  path.resolve(__dirname, '..', '..', '..', 'skills', 'registered-skills.txt'),
  '/opt/agentbox/skills/registered-skills.txt',
];
/**
 * Ceiling on the injected line. It is paid for in the primary model's input on every
 * routed turn, so SKILL.md paths are appended only while they fit.
 */
const MAX_CONTEXT_CHARS = 300;
/** Jev's shared state+questions budget is ~32k tokens; the fleet takes ~16k. */
const PROMPT_HEAD_CHARS = 9000;
const PROMPT_TAIL_CHARS = 3000;
/** $/MTok input, output free forever — ADR-2089 measured cost model. */
const JEV_USD_PER_MTOK_IN = 0.042;
/**
 * The unit price is configuration, because this library cannot know it. A self-hosted
 * endpoint bills nothing; a metered one bills its own rate; the default above is Jev's.
 * Applying one endpoint's price to another's tokens is a correct calculation of a
 * meaningless quantity — and a dangerous one, because a cheaper endpoint also consumes
 * far fewer input tokens, so a stale price reads as a large saving rather than an
 * unrelated number. Each log line therefore records the price it was costed at, so a log
 * spanning a migration can still be totalled honestly instead of silently mixing two
 * currencies of meaning.
 *
 * Note what this deliberately is NOT: the library never asks who answers. It takes a
 * price, not an identity, and infers neither from the endpoint URL — a URL tells you the
 * host you dialled, not who is billing you or where the bytes came to rest.
 */
const USD_PER_MTOK_IN_ENV = 'AGENTBOX_SKILL_ROUTE_USD_PER_MTOK_IN';

/** The option that lets the judge say "no skill applies" on conversational turns. */
const NONE = 'none';
const NONE_RUBRIC =
  'No skill applies: a conversational reply, a follow-up on work already in progress in this ' +
  'session, a yes/no or clarification, a trivial edit, or a request any general-purpose ' +
  'coding assistant handles without specialised guidance.';

const INSTRUCTIONS =
  'Which skill should handle `user_request`? Choose the single best fit, honouring each ' +
  "option's stated when-NOT-to-use boundaries. Choose `none` only when no listed skill would " +
  'change how a capable assistant approaches the request.';

/** Availability notes rendered at the point of use, never baked into prose (ADR-2089). */
const STATUS_NOTE = {
  gated: 'GATED OFF by default in this environment — do not choose unless its manifest gate is enabled.',
};
/** Statuses that are never routable at runtime; they stay in the measurement rig only. */
const EXCLUDED_STATUS = new Set(['deprecated', 'superseded', 'not-installed', 'router-only']);

/**
 * The local first stage (ADR-2095 addendum 2026-09-23). A port of the BM25 ranker in
 * `crates/system-one/system-one-eval/src/copy.rs` — stoplist, tokeniser, constants,
 * exclusion-clause stripping and summation order — because the cutoff it is gated on was
 * measured with that instrument, and a cutoff only transfers to the ranker it was read
 * from. `tests/system-one/cascade-parity.test.mjs` holds the two to the same picks and
 * margins on the routing corpus.
 */
const BM25_K1 = 1.5;
const BM25_B = 0.75;
const STOPLIST = new Set([
  'a', 'an', 'the', 'of', 'to', 'for', 'and', 'or', 'in', 'on', 'with', 'without', 'is', 'are',
  'be', 'this', 'that', 'it', 'its', 'as', 'at', 'by', 'from', 'into', 'over', 'under', 'when',
  'use', 'used', 'using', 'not', 'never', 'only', 'your', 'you', 'we', 'our', 'their', 'they',
  'them', 'there', 'here', 'what', 'which', 'who', 'how', 'why', 'do', 'does', 'did', 'can',
  'could', 'should', 'would', 'may', 'might', 'will', 'shall', 'must', 'if', 'then', 'than',
  'else', 'also', 'more', 'most', 'less', 'least', 'very',
]);
/** A rubric's "what this is NOT for" clause names its neighbours; indexed, it attracts them. */
const EXCLUSION_MARKERS = [
  'not for', 'never for', 'skip for', 'skip when', 'do not use', 'do not choose',
  'choose this only when', 'rather than this', ', not this', 'instead of this', 'use the ',
];
/**
 * Default relative-margin cutoff: the in-sample parity point of BM25 in front of the local
 * openjev judge (52.3% escalated in-sample; 86.0% top-1 at 50% escalated leave-one-out). In
 * front of cloud Jev, parity needs 0.6786 and saves only ~19% of calls.
 */
const DEFAULT_CASCADE_CUTOFF = 0.3718;

/** ASCII alphanumeric runs of the lowercased text, minus the stoplist and short tokens. */
function tokenise(text) {
  return String(text).toLowerCase().split(/[^a-z0-9]+/).filter((t) => t.length > 2 && !STOPLIST.has(t));
}

/** Everything before the first exclusion marker, or the whole rubric. */
function stripExclusion(rubric) {
  const lower = rubric.toLowerCase();
  let cut = -1;
  for (const m of EXCLUSION_MARKERS) {
    const i = lower.indexOf(m);
    if (i !== -1 && (cut === -1 || i < cut)) cut = i;
  }
  return cut === -1 ? rubric : rubric.slice(0, cut).trimEnd();
}

/** Classic BM25 of one query against a document set; distinct query terms, summed in byte order. */
function bm25(query, docs) {
  if (!docs.length) return [];
  const n = docs.length;
  const lengths = docs.map((d) => d.length);
  const avgdl = lengths.reduce((a, b) => a + b, 0) / n;
  const df = new Map();
  for (const doc of docs) for (const t of new Set(doc)) df.set(t, (df.get(t) || 0) + 1);
  const terms = [...new Set(query)].sort();
  return docs.map((doc, i) => {
    const tf = new Map();
    for (const t of doc) tf.set(t, (tf.get(t) || 0) + 1);
    let score = 0;
    for (const t of terms) {
      const f = tf.get(t);
      if (f === undefined) continue;
      const d = df.get(t) || 0;
      const idf = Math.log(1 + (n - d + 0.5) / (d + 0.5));
      score += idf * (f * (BM25_K1 + 1)) / (f + BM25_K1 * (1 - BM25_B + BM25_B * lengths[i] / avgdl));
    }
    return score;
  });
}

/**
 * Rank the candidate map for one prompt. Returns the top option (ties to the lower
 * candidate index, as the rig's stable sort) and the relative margin `(s1 − s2) / |s1|`,
 * which is 0 when nothing scores — no separation, so the turn escalates.
 */
function localRank(prompt, criteria) {
  const names = Object.keys(criteria);
  if (names.length < 2) return null;
  const docs = names.map((k) => tokenise(`${k}: ${stripExclusion(criteria[k])}`));
  const scores = bm25(tokenise(prompt), docs);
  let b1 = 0, s1 = -Infinity, s2 = -Infinity;
  scores.forEach((s, i) => {
    if (s > s1) { s2 = s1; s1 = s; b1 = i; } else if (s > s2) { s2 = s; }
  });
  const margin = Math.abs(s1) > Number.EPSILON ? (s1 - s2) / Math.abs(s1) : 0;
  return { choice: names[b1], margin, score: s1 };
}

/**
 * The leading `---…---` frontmatter block of a SKILL.md, or '' when the file has none. Every
 * field read below is confined to it: a `status:` or `description:` line in a code fence in
 * the body is documentation, not metadata.
 */
function frontmatterBlock(md) {
  const m = String(md).match(/^\uFEFF?---[ \t]*\r?\n([\s\S]*?)\r?\n(?:---|\.\.\.)[ \t]*(?:\r?\n|$)/);
  return m ? m[1] + '\n' : '';
}

/** Frontmatter `description`: folded block, quoted scalar or bare scalar. */
function description(md) {
  md = frontmatterBlock(md);
  const folded = md.match(/^description:\s*(?:>-|>|\|)\s*\n((?:[ \t]+.*\n)+)/m);
  if (folded) return folded[1].split('\n').map((l) => l.trim()).filter(Boolean).join(' ');
  const scalar = md.match(/^description:\s*"([\s\S]*?)"\s*$/m) || md.match(/^description:\s*(.+)$/m);
  return scalar ? scalar[1].trim() : null;
}

function frontmatterField(md, key) {
  const m = frontmatterBlock(md).match(new RegExp(`^${key}:\\s*(.+)$`, 'm'));
  return m ? m[1].trim() : '';
}

/**
 * Candidate map {skillName: rubric} from a skills tree. `skill-router` itself is
 * excluded by its `router-only` status; deprecated/superseded/not-installed skills
 * are excluded rather than annotated because a runtime router has nothing to gain
 * from a distractor it must never pick (the measurement rig keeps them, so the
 * eval numbers it reports are a floor for this map, not a ceiling).
 */
/**
 * A skill's manifest gate (`gate: skills.payment_router.enabled` in its frontmatter) read
 * from `manifest`: true only when the key is literally `true`. A gate that is off, absent
 * or unreadable keeps the skill out — a gated skill exists because enabling it is a
 * decision (a payment rail, a phase-2 store), so failing closed is the safe direction.
 */
function gateOpen(gate, manifest, cache) {
  const i = gate.lastIndexOf('.');
  if (i <= 0) return false;
  const section = gate.slice(0, i);
  if (!cache.has(section)) cache.set(section, readTomlSection(manifest, section));
  return cache.get(section)[gate.slice(i + 1)] === 'true';
}

/**
 * The routable skills under `skillsDir`: name → rubric. A skill whose frontmatter names a
 * `gate:` is offered only while that gate is on in `manifest`, which defaults to the
 * `agentbox.toml` beside the skills tree (`/opt/agentbox/agentbox.toml` for the baked tree,
 * the repo's for a checkout). With its gate on, a `status: gated` skill is routed as live,
 * without the "GATED OFF" note.
 */
function loadCandidates(skillsDir, { manifest = path.join(skillsDir, '..', 'agentbox.toml') } = {}) {
  const out = {};
  const sections = new Map();
  let entries = [];
  try { entries = fs.readdirSync(skillsDir, { withFileTypes: true }); } catch { return out; }
  for (const d of entries) {
    if (!d.isDirectory()) continue;
    const p = path.join(skillsDir, d.name, 'SKILL.md');
    let md;
    try { md = fs.readFileSync(p, 'utf8'); } catch { continue; }
    const gate = frontmatterField(md, 'gate');
    if (gate) {
      if (!gateOpen(gate, manifest, sections)) continue;
      const desc = description(md);
      const status = frontmatterField(md, 'status') || 'live';
      if (!desc || EXCLUDED_STATUS.has(status) || /^deprecated:\s*true/m.test(frontmatterBlock(md))) continue;
      out[d.name] = desc;
      continue;
    }
    // rubricOf also honours the legacy `deprecated: true` stub marker.
    const rubric = rubricOf(md);
    if (rubric) out[d.name] = rubric;
  }
  return out;
}

/**
 * The skill names registered for Claude Code (skills/registered-skills.txt: one name per
 * line, `#` comments and blanks ignored), or `null` when no manifest can be read. `null`
 * is the fail-open signal: the caller keeps the whole baked tree rather than routing over
 * nothing.
 */
function readRegisteredManifest(files) {
  for (const f of [].concat(files || [])) {
    if (!f) continue;
    let text;
    try { text = fs.readFileSync(f, 'utf8'); } catch { continue; }
    const names = text.split('\n').map((l) => l.replace(/#.*$/, '').trim()).filter(Boolean);
    return new Set(names);
  }
  return null;
}

/**
 * Narrow a candidate map to the registered set. The hook offers only what the Skill tool
 * can load: measured on 143 live picks, 70% named a skill outside the registered set,
 * i.e. a recommendation the model could not act on through the Skill tool.
 *
 * Returns `{ criteria, scope, scopeReason? }`. Fails open to the whole map, labelled, when
 * the manifest is unreadable or shares no name with the tree (a manifest from a different
 * tree is a misconfiguration, and routing over nothing would silently switch the router off).
 */
function restrictToRegistered(criteria, cfg) {
  const registered = readRegisteredManifest(cfg && cfg.registeredManifests);
  if (!registered) return { criteria, scope: 'all', scopeReason: 'manifest-unreadable' };
  const kept = {};
  for (const [k, v] of Object.entries(criteria)) if (registered.has(k)) kept[k] = v;
  if (!Object.keys(kept).length) return { criteria, scope: 'all', scopeReason: 'manifest-disjoint' };
  return { criteria: kept, scope: 'registered' };
}

/** The namespace Claude Code gives skills synced from the claude.ai account. */
const SYNCED_NAMESPACE = 'anthropic-skills';

/**
 * Synced account skills that drive the Claude desktop app or a browser extension on the
 * person's own machine (each declares it in its `compatibility` frontmatter). Neither exists
 * in a headless container, so offering them only invites a pick that cannot be acted on.
 */
const DESKTOP_ONLY_SYNCED = new Set(['computer-use', 'chrome-browser', 'built-in-browser']);

function readJson(file) {
  try { return JSON.parse(fs.readFileSync(file, 'utf8')); } catch { return null; }
}

/** One SKILL.md as a rubric, or null when it has no description or a non-routable status. */
function rubricOf(md) {
  const desc = description(md);
  if (!desc) return null;
  const status = frontmatterField(md, 'status') || 'live';
  if (EXCLUDED_STATUS.has(status) || /^deprecated:\s*true/m.test(frontmatterBlock(md))) return null;
  return STATUS_NOTE[status] ? `${STATUS_NOTE[status]} ${desc}` : desc;
}

/**
 * Skills the Skill tool loads from outside the baked tree, under the qualified names it
 * lists them by: account skills synced from claude.ai (`anthropic-skills:<name>`, from
 * `<claudeDir>/skills/synced/<id>/manifest.json`) and the skills of every plugin enabled in
 * `<claudeDir>/settings.json` (`<plugin>:<skill>`, from the install path recorded in
 * `plugins/installed_plugins.json`). The registration manifest says nothing about either,
 * so without this the hook never offers them. Each source is read best-effort: an
 * unreadable file contributes nothing and never fails the turn.
 */
function loadLoadableExtras(claudeDir) {
  const out = {};
  if (!claudeDir) return out;
  const syncedRoot = path.join(claudeDir, 'skills', 'synced');
  let syncs = [];
  try { syncs = fs.readdirSync(syncedRoot, { withFileTypes: true }).filter((d) => d.isDirectory()); } catch {}
  for (const s of syncs) {
    const dir = path.join(syncedRoot, s.name);
    const manifest = readJson(path.join(dir, 'manifest.json'));
    const skills = manifest && Array.isArray(manifest.skills) ? manifest.skills : [];
    for (const sk of skills) {
      const name = sk && (sk.name || sk.skillId);
      if (!name || typeof name !== 'string' || DESKTOP_ONLY_SYNCED.has(name)) continue;
      let md;
      try { md = fs.readFileSync(path.join(dir, name, 'SKILL.md'), 'utf8'); } catch { continue; }
      // The manifest text stands in only for a SKILL.md with no description at all; a skill
      // `rubricOf` rejected on its status stays rejected.
      const rubric = description(md) ? rubricOf(md)
        : (typeof sk.description === 'string' && sk.description.trim()) || null;
      if (rubric) out[`${SYNCED_NAMESPACE}:${name}`] = rubric;
    }
  }
  const settings = readJson(path.join(claudeDir, 'settings.json'));
  const installed = readJson(path.join(claudeDir, 'plugins', 'installed_plugins.json'));
  const enabled = settings && settings.enabledPlugins && typeof settings.enabledPlugins === 'object'
    ? Object.keys(settings.enabledPlugins).filter((k) => settings.enabledPlugins[k] === true) : [];
  for (const key of enabled) {
    const entries = installed && installed.plugins && installed.plugins[key];
    const install = Array.isArray(entries) && entries[0] && entries[0].installPath;
    if (!install) continue;
    const plugin = key.split('@')[0];
    let dirs = [];
    try { dirs = fs.readdirSync(path.join(install, 'skills'), { withFileTypes: true }); } catch { continue; }
    for (const d of dirs) {
      if (!d.isDirectory()) continue;
      let md;
      try { md = fs.readFileSync(path.join(install, 'skills', d.name, 'SKILL.md'), 'utf8'); } catch { continue; }
      const rubric = rubricOf(md);
      if (rubric) out[`${plugin}:${frontmatterField(md, 'name') || d.name}`] = rubric;
    }
  }
  return out;
}

/** What makes two candidates the same skill: the name without its namespace, and the rubric. */
function candidateSignature(name, rubric) {
  return `${String(name).toLowerCase().replace(/^.*:/, '')}\u0000${String(rubric).replace(/\s+/g, ' ').trim()}`;
}

/**
 * Drop the extras that are a second copy of a skill already on offer (ADR-2192). One skill
 * installed twice, as an enabled plugin and as a synced account skill, reaches the judge as
 * two options with the same rubric: it splits the probability mass between them, and in the
 * verify shortlist the pair ties and takes two of the three slots. Which copy survives is
 * fixed, not incidental: a baked skill first, then an enabled plugin (pinned by its install
 * record), then an account-synced copy. An extra sharing a bare name with a baked skill is
 * dropped whatever its rubric says (the baked skill wins, measured: the account's
 * `deep-research` summary differs from the tree's). Between two extras only the same bare
 * name AND rubric collapse; the same name with a DIFFERENT rubric is two skills. Returns `{ extras, dropped }`; key order of the survivors is kept.
 */
function dedupeExtras(criteria, extras) {
  const seen = new Set(Object.entries(criteria).map(([k, v]) => candidateSignature(k, v)));
  const bare = (k) => String(k).toLowerCase().replace(/^.*:/, '');
  const bakedNames = new Set(Object.keys(criteria).map(bare));
  const isSynced = (k) => k.startsWith(`${SYNCED_NAMESPACE}:`);
  const keep = new Set();
  const dropped = [];
  for (const pass of [(k) => !isSynced(k), isSynced]) {
    for (const [k, v] of Object.entries(extras)) {
      if (!pass(k) || k in criteria) continue;
      if (bakedNames.has(bare(k))) { dropped.push(k); continue; }
      const sig = candidateSignature(k, v);
      if (seen.has(sig)) dropped.push(k); else { seen.add(sig); keep.add(k); }
    }
  }
  const out = {};
  for (const [k, v] of Object.entries(extras)) if (keep.has(k)) out[k] = v;
  return { extras: out, dropped };
}

/** Minimal `[section]` reader for the CLI's unbooted-shell fallback (mirrors _ab_toml_val). */
function readTomlSection(file, section) {
  const out = {};
  let text;
  try { text = fs.readFileSync(file, 'utf8'); } catch { return out; }
  let inSection = false;
  const lines = text.split('\n');
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i].trim();
    if (line.startsWith('[')) { inSection = line === `[${section}]`; continue; }
    if (!inSection || !line || line.startsWith('#')) continue;
    const m = line.match(/^([A-Za-z0-9_]+)\s*=\s*(.*)$/);
    if (!m) continue;
    let v = m[2].replace(/\s+#.*$/, '').trim();
    // A multi-line array (ADR-2090 bypass_projects) is joined up to its closing bracket.
    while (v.startsWith('[') && !v.includes(']') && i + 1 < lines.length) {
      i += 1;
      v += lines[i].replace(/\s+#.*$/, '').trim();
    }
    if (/^".*"$/.test(v)) v = v.slice(1, -1);
    out[m[1]] = v;
  }
  return out;
}

function asBool(v, dflt) {
  if (v === undefined || v === null || v === '') return dflt;
  return ['1', 'true', 'yes', 'on'].includes(String(v).toLowerCase());
}
/** A non-negative rate; anything unparseable falls back rather than costing at NaN. */
function asRate(v, dflt) {
  if (v === undefined || v === null || v === '') return dflt;
  const n = Number.parseFloat(String(v));
  return Number.isFinite(n) && n >= 0 ? n : dflt;
}
/** A confidence floor: a number in [0, 1], else 0 (off). */
function asFloor(v) {
  const n = Number(String(v ?? '').trim());   // Number, not parseFloat: "0.5abc" is junk, not 0.5
  return Number.isFinite(n) && n > 0 && n <= 1 ? n : 0;
}
function asInt(v, dflt) {
  const n = Number.parseInt(String(v ?? ''), 10);
  return Number.isFinite(n) && n > 0 ? n : dflt;
}

/**
 * Resolve configuration. Environment wins (the entrypoint inlines the manifest
 * into the hook command and publishes it to runtime-env.sh); the manifest is
 * read only when `fallbackToml` is set and the env says nothing — that is the
 * /route CLI in a shell that has not been through boot.
 */
function config(env = process.env, opts = {}) {
  let router = env.AGENTBOX_SKILL_ROUTER;
  let model = env.AGENTBOX_SKILL_ROUTE_MODEL;
  let timeoutMs = env.AGENTBOX_SKILL_ROUTE_TIMEOUT_MS;
  let minChars = env.AGENTBOX_SKILL_ROUTE_MIN_CHARS;
  let cascade = env.AGENTBOX_SKILL_ROUTE_CASCADE;
  let cutoff = env.AGENTBOX_SKILL_ROUTE_CASCADE_CUTOFF;
  let minConf = env.AGENTBOX_SKILL_ROUTE_MIN_CONFIDENCE;
  let scope = env.AGENTBOX_SKILL_ROUTE_SCOPE;
  if (!router && opts.fallbackToml) {
    const t = readTomlSection(opts.fallbackToml, 'skills.routing');
    router = t.router; model = model || t.model;
    timeoutMs = timeoutMs || t.timeout_ms; minChars = minChars || t.min_prompt_chars;
    cascade = cascade ?? t.cascade; cutoff = cutoff ?? t.cascade_cutoff;
    minConf = minConf ?? t.min_confidence;
    scope = scope || t.scope;
    if (!env.AGENTBOX_SKILL_ROUTE_BYPASS_PROJECTS && t.bypass_projects) {
      env = { ...env, AGENTBOX_SKILL_ROUTE_BYPASS_PROJECTS: t.bypass_projects.replace(/[\[\]"'\s]/g, '').split(',').filter(Boolean).join(path.delimiter) };
    }
  }
  return {
    router: (router || 'table').toLowerCase(),
    api: env.AGENTBOX_SKILL_ROUTE_API || DEFAULT_API,
    model: model || DEFAULT_MODEL,
    timeoutMs: asInt(timeoutMs, DEFAULT_TIMEOUT_MS),
    minChars: asInt(minChars, DEFAULT_MIN_CHARS),
    // ADR-2095 addendum: off unless the manifest gate is on. When on, a turn whose local
    // BM25 margin reaches the cutoff is answered here and never sent to the judge.
    cascade: asBool(cascade, false),
    cascadeCutoff: asRate(cutoff, DEFAULT_CASCADE_CUTOFF),
    // ADR-2090 amendment: a judge pick whose confidence is below this becomes `none`. 0 = off,
    // and then nothing below changes behaviour or the log. A value outside [0, 1] is ignored.
    minConfidence: asFloor(minConf),
    // ADR-2110 (proposed): tag each hook log line with a hashed session id so the
    // routing label recorder can join the router's pick to the teacher's label.
    labelLog: asBool(env.AGENTBOX_SKILL_ROUTE_LABEL_LOG, false),
    // ADR-2192: which baked skills the HOOK offers the judge. "registered" (the default, and
    // any unrecognised value) is the registration manifest; "all" is the whole baked tree.
    // /route ranks the whole tree whatever this says.
    scope: String(scope || '').toLowerCase() === 'all' ? 'all' : 'registered',
    skillsDir: env.AGENTBOX_SKILL_ROUTE_SKILLS_DIR || env.SKILLS_TREE || DEFAULT_SKILLS_DIR,
    // What the Skill tool can invoke: reconcile-skills.sh projects registered-skills.txt
    // here at boot. Under scope "all", in /route and in a fail-open hook the whole baked
    // tree is ranked, so a pick outside this set must be loaded by reading its SKILL.md,
    // and the injected line says where.
    registeredDir: env.AGENTBOX_SKILL_ROUTE_REGISTERED_DIR || env.CLAUDE_SKILLS_DIR ||
      path.join(os.homedir(), '.claude', 'skills'),
    // The registration manifest the hook narrows its candidates to. An explicit override
    // wins; '0' means "no manifest", which fails open to the whole tree.
    registeredManifests: env.AGENTBOX_SKILL_ROUTE_REGISTERED_MANIFEST === '0' ? [] :
      env.AGENTBOX_SKILL_ROUTE_REGISTERED_MANIFEST ? [env.AGENTBOX_SKILL_ROUTE_REGISTERED_MANIFEST] :
      REGISTERED_MANIFEST_CANDIDATES,
    // Where synced account skills and enabled plugins are read from; '0' turns that off.
    claudeDir: env.AGENTBOX_SKILL_ROUTE_CLAUDE_DIR === '0' ? '' :
      (env.AGENTBOX_SKILL_ROUTE_CLAUDE_DIR || env.CLAUDE_CONFIG_DIR || path.join(env.HOME || os.homedir(), '.claude')),
    key: env.TYPESAFE_API_KEY || '',
    // ADR-2090 per-project bypass: PATH-style list of absolute project roots whose turns never
    // reach the judge. Unset/empty = no bypass (byte-identical to before).
    bypassProjects: String(env.AGENTBOX_SKILL_ROUTE_BYPASS_PROJECTS || '')
      .split(path.delimiter).map((x) => x.trim()).filter(Boolean),
    // The Jev option (AB-22-S1-01/-04): both refinements off unless their env flag is set.
    jev: jevConfig(env),
    // ADR-2139: behind the loopback proxy the vendor key lives in the proxy; the
    // consumer sends none (the proxy drops any it receives). Projected with the
    // endpoint by system-one-project, never inferred from the URL.
    proxy: env.AGENTBOX_SYSTEM_ONE_PROXY === '1',
    // Declared alongside the endpoint by whoever selects one; undeclared means the
    // metered default, so a misconfiguration over-states cost rather than hiding it.
    usdPerMTokIn: asRate(env[USD_PER_MTOK_IN_ENV], JEV_USD_PER_MTOK_IN),
    logPath: env.AGENTBOX_SKILL_ROUTE_LOG === '0' ? '' :
      (env.AGENTBOX_SKILL_ROUTE_LOG || path.join(os.homedir(), '.claude', 'skill-route.jsonl')),
  };
}

/**
 * ADR-2090 per-project bypass. `list` is the resolved `[skills.routing].bypass_projects`
 * (absolute paths). A project matches when the session cwd IS it or lies beneath it, on a
 * path boundary: `/x/proj` covers `/x/proj/sub` and never `/x/proj2`. Both sides are
 * realpath-resolved (falling back to a lexical resolve for a path that does not exist), so a
 * symlinked cwd cannot slip past. An empty list never bypasses (today's behaviour exactly);
 * a non-empty list with an unknown or non-absolute cwd bypasses, because the gate is a privacy
 * control and must fail closed.
 */
function projectBypassed(cwd, list) {
  if (!Array.isArray(list) || !list.length) return false;
  if (typeof cwd !== 'string' || !path.isAbsolute(cwd)) return true;
  const real = (p) => { try { return fs.realpathSync(p); } catch { return path.resolve(p); } };
  const here = real(cwd);
  return list.some((entry) => {
    if (typeof entry !== 'string' || !path.isAbsolute(entry)) return false;
    const root = real(entry);
    return here === root || here.startsWith(root.endsWith(path.sep) ? root : root + path.sep);
  });
}

/** Keep the judge inside its token budget on a pasted-document turn. */
function clampPrompt(prompt) {
  if (prompt.length <= PROMPT_HEAD_CHARS + PROMPT_TAIL_CHARS) return { text: prompt, truncated: false };
  return {
    text: `${prompt.slice(0, PROMPT_HEAD_CHARS)}\n[… ${prompt.length - PROMPT_HEAD_CHARS - PROMPT_TAIL_CHARS} chars elided …]\n${prompt.slice(-PROMPT_TAIL_CHARS)}`,
    truncated: true,
  };
}

function skip(reason, extra = {}) { return { outcome: 'skipped', reason, ...extra }; }
function fail(reason, extra = {}) { return { outcome: 'failed', reason, ...extra }; }


/**
 * The Jev option for routing (AB-22-S1-01 / AB-22-S1-04): two opt-in refinements that ride in
 * the SAME request as the Choice, so the hook's single 4 s / 0-retry call is unchanged.
 *   • `AGENTBOX_JEV_SKILL_VERIFY=1` (S1-01) — one Noul per first-stage (BM25) shortlist
 *     candidate: does the turn satisfy that skill's stated prerequisites and none of its
 *     when-NOT-to-use boundaries? A pick whose Noul is below `vetoBelow` becomes `none`
 *     (inject nothing); candidates at or above `listAtLeast` are listed beside the pick.
 *   • `AGENTBOX_JEV_SKILL_INTENT=1` (S1-04) — a SECOND, blind Choice (`skill_blind`) over the same
 *     candidates keyed by opaque capability ids (`cap_01`…), so its pick cannot ride on a name or a
 *     path; names are restored in code and validated against the candidate set. The real `skill`
 *     question is untouched. The blind pick is logged beside the real one and is adopted only when
 *     it differs from the real pick AND its confidence reaches `blindAdoptAt`. A facet Choice
 *     (`operation`) and a Noul (`multi_intent`) are reported on the outcome and never gate.
 *     Cost: the criteria are sent twice (~+16k input tokens a turn); each question stays inside
 *     the 32k per-question limit and the pair inside the 64k total.
 * Both default off. Every default threshold ACCEPTS NOTHING (`vetoBelow` 0 never vetoes,
 * `listAtLeast` 2 never lists, `blindAdoptAt` 1.01 never adopts), so even a switched-on option
 * leaves the pick and the injected line exactly as before until thresholds fitted on labelled
 * data are set. A turn that names a skill explicitly bypasses both. Authority is unchanged: the
 * Skill tool still loads only a validated name, and nothing here loads, writes or approves anything.
 */
const JEV_SKILL_QUESTION_SET = 'skill-route-jev/1';
const JEV_FACETS = {
  create: 'The request asks for something new to be built, written or generated.',
  modify: 'The request asks for an existing artifact to be changed, fixed or refactored.',
  investigate: 'The request asks for something to be found, diagnosed, reviewed or measured.',
  explain: 'The request asks for an explanation, summary or answer, with no change to any artifact.',
  operate: 'The request asks for a system to be run, deployed, configured or administered.',
  none: 'The request is conversational, a clarification, or fits none of the other facets.',
};

function jevConfig(env = process.env) {
  return {
    verify: jevOption.enabled(env, 'AGENTBOX_JEV_SKILL_VERIFY'),
    intent: jevOption.enabled(env, 'AGENTBOX_JEV_SKILL_INTENT'),
    k: asInt(env.AGENTBOX_JEV_SKILL_K, 3),
    vetoBelow: asRate(env.AGENTBOX_JEV_SKILL_VETO_BELOW, 0),
    listAtLeast: asRate(env.AGENTBOX_JEV_SKILL_LIST_AT_LEAST, 2),
    blindAdoptAt: asRate(env.AGENTBOX_JEV_SKILL_BLIND_ADOPT_AT, 1.01),
  };
}

/** True when the turn names one of the candidate skills as an instruction ("use the X skill", "X skill"). */
function explicitSkillRequest(text, names) {
  const lower = text.toLowerCase();
  return names.some((n) => {
    const base = n.toLowerCase().replace(/^.*:/, '');
    const esc = base.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    return new RegExp(`\\b(?:use|invoke|run|load|apply)\\s+(?:the\\s+)?${esc}\\b|\\b${esc}\\s+skill\\b`).test(lower);
  });
}

/** Top-k candidate names by the local BM25 ranker, ties to the lower candidate index. */
function shortlist(text, criteria, k) {
  const names = Object.keys(criteria);
  const docs = names.map((n) => tokenise(`${n}: ${stripExclusion(criteria[n])}`));
  const scores = bm25(tokenise(text), docs);
  return names.map((n, i) => ({ n, s: scores[i], i })).sort((a, b) => b.s - a.s || a.i - b.i)
    .slice(0, k).filter((x) => x.s > 0).map((x) => x.n);
}

/** The Jev option's plan for one turn, or null when neither refinement applies. */
function jevPlan(text, criteria, jc) {
  if (!jc || (!jc.verify && !jc.intent)) return null;
  const names = Object.keys(criteria);
  if (names.length < 2 || explicitSkillRequest(text, names)) return null;
  const plan = { idToName: null, shortlist: [], extra: {}, questionSet: JEV_SKILL_QUESTION_SET };
  if (jc.intent) {
    plan.idToName = {};
    const blind = {};
    names.forEach((n, i) => {
      const id = `cap_${String(i + 1).padStart(2, '0')}`;
      plan.idToName[id] = n;
      blind[id] = criteria[n];
    });
    plan.extra.skill_blind = jevOption.choiceQuestion(INSTRUCTIONS, { ...blind, [NONE]: NONE_RUBRIC });
    plan.extra.operation = jevOption.choiceQuestion(
      'Which kind of work does `user_request` mainly ask for? Choose the single best facet.', JEV_FACETS);
    plan.extra.multi_intent = jevOption.noulQuestion(
      'Does `user_request` ask for two or more distinct kinds of work that would need different specialised guidance?');
  }
  if (jc.verify) {
    plan.shortlist = shortlist(text, criteria, jc.k);
    plan.shortlist.forEach((n, i) => {
      plan.extra[`fit_${i}`] = jevOption.noulQuestion(
        'Is `user_request` a case where this skill should be loaded: every prerequisite it states holds, and none of its ' +
        `when-NOT-to-use boundaries applies? Skill description: ${criteria[n]}`);
    });
  }
  return plan;
}

/**
 * Fold the option's answers into a routed result. Returns the result with only additive
 * fields, plus a veto (`choice` → none) when the picked skill's Noul is below `vetoBelow`.
 * A missing or malformed answer annotates `jevReason` and leaves the pick untouched.
 */
function applyJev(result, answers, plan, jc) {
  const out = { ...result, jev: { set: plan.questionSet } };
  if (plan.extra.skill_blind) {
    const ids = [...Object.keys(plan.idToName), NONE];
    const b = jevOption.readChoice(answers.skill_blind, ids);
    if (!b) out.jev.reason = 'malformed';
    else {
      const blindPick = b.choice === NONE ? NONE : plan.idToName[b.choice];
      out.jev.blindPick = blindPick;
      out.jev.blindConfidence = b.confidence === null ? null : Number(b.confidence.toFixed(4));
      if (blindPick !== result.choice && b.confidence !== null && b.confidence >= jc.blindAdoptAt) {
        out.jev.blindAdopted = true;
        out.choice = blindPick;
        out.none = blindPick === NONE;
      }
    }
  }
  if (plan.extra.operation) {
    const f = jevOption.readChoice(answers.operation, Object.keys(JEV_FACETS));
    const m = jevOption.readNoul(answers.multi_intent);
    if (f) out.jev.operation = f.choice;
    if (m !== null) out.jev.multiIntent = Number(m.toFixed(4));
    if (!f || m === null) out.jev.reason = 'malformed';
  }
  if (plan.shortlist.length) {
    const fits = plan.shortlist.map((n, i) => [n, jevOption.readNoul(answers[`fit_${i}`])]);
    if (fits.some(([, p]) => p === null)) out.jev.reason = 'malformed';
    const verified = fits.filter(([, p]) => p !== null);
    out.jev.fits = Object.fromEntries(verified.map(([n, p]) => [n, Number(p.toFixed(4))]));
    const picked = verified.find(([n]) => n === out.choice);
    if (!out.none && picked && picked[1] < jc.vetoBelow) {
      out.jev.vetoed = out.choice;
      out.choice = NONE;
      out.none = true;
    } else if (!out.none && !picked && !out.jev.reason) {
      out.jev.reason = 'unverified';
    }
    const listed = verified.filter(([n, p]) => p >= jc.listAtLeast && n !== out.choice).map(([n]) => n);
    if (listed.length && !out.none) out.verified = listed;
  }
  return out;
}

/**
 * Route one prompt. Resolves to an outcome object; never rejects.
 * `retries` is 0 for the hook (a turn must not wait on 429/529) and small for the CLI.
 */
async function route(prompt, cfg, { retries = 0, candidates, registeredOnly = false, cwd } = {}) {
  const text = String(prompt || '').trim();
  if (cfg.router !== 'jev') return skip('router-off', { router: cfg.router });
  // With the cascade off the judge is the only path, so no key means nothing to do. With it
  // on, a confident local pick needs no key at all; only an escalation does.
  if (!cfg.key && !cfg.cascade && !cfg.proxy) return skip('no-key');
  if (text.startsWith('/')) return skip('slash-command');
  if (text.length < cfg.minChars) return skip('short-prompt', { chars: text.length });
  let criteria = candidates || loadCandidates(cfg.skillsDir);
  // The hook routes over what its scope allows; /route and the eval see everything. Under
  // scope "all" (ADR-2192) the hook keeps the whole tree and the log line says so.
  let scoped = {};
  if (registeredOnly && Object.keys(criteria).length) {
    if (cfg.scope === 'all') scoped = { scope: 'all' };
    else {
      const r = restrictToRegistered(criteria, cfg);
      criteria = r.criteria;
      scoped = r.scopeReason ? { scope: r.scope, scopeReason: r.scopeReason } : { scope: r.scope };
    }
  }
  // Synced account skills and enabled plugin skills are loadable whatever the manifest says;
  // an explicit candidate map (the eval rig) is left exactly as given. A second copy of a
  // skill already on offer is dropped, never offered twice.
  if (!candidates) {
    const { extras, dropped } = dedupeExtras(criteria, loadLoadableExtras(cfg.claudeDir));
    const added = Object.keys(extras);
    for (const k of added) criteria = { ...criteria, [k]: extras[k] };
    if (added.length) scoped = { ...scoped, extras: added.length };
    if (dropped.length) scoped = { ...scoped, deduped: dropped.length };
  }
  const n = Object.keys(criteria).length;
  if (!n) return skip('no-candidates', { skillsDir: cfg.skillsDir });

  // EXP-B8 (ADR-2110 label_log only): the judge-free copy-ceiling arm, scored over the same
  // candidate map in the same call and logged beside the judge's pick. Never shown to the
  // model; a skill name and a number, never text. Absent when label_log is off.
  let shadow = {};
  if (cfg.labelLog) {
    const s = localRank(text, criteria);
    if (s) shadow = { bm25Pick: s.choice, bm25Score: Number(s.score.toFixed(6)) };
  }
  scoped = { ...scoped, ...shadow };

  let esc = {};
  if (cfg.cascade) {
    const t0 = Date.now();
    const local = localRank(text, criteria);
    if (local && local.margin >= cfg.cascadeCutoff) {
      return {
        outcome: 'routed', candidates: n, chars: text.length, truncated: false, ms: Date.now() - t0,
        model: 'local-bm25', choice: local.choice, none: false, confidence: null, ranked: [],
        usage: { input_tokens: 0, output_tokens: 0 }, usdPerMTokIn: cfg.usdPerMTokIn, usd: 0,
        cascade: 'local', margin: local.margin, ...scoped,
      };
    }
    esc = { cascade: 'escalated', margin: local ? local.margin : 0 };
    if (!cfg.key && !cfg.proxy) return skip('no-key', { ...esc, ...scoped });
  }
  // ADR-2090 per-project bypass — the ONE gate in front of the ONE egress site below (the
  // Choice and every verify/intent/facet extra ride the same request). A local cascade answer
  // above involves no egress and is still allowed; only an escalation to the judge stops here.
  if (projectBypassed(cwd, cfg.bypassProjects)) return skip('project-bypass', { ...esc, ...scoped });
  if (typeof fetch !== 'function') return fail('no-fetch', { ...esc, ...scoped });

  const { text: state, truncated } = clampPrompt(text);
  // Off by default: with neither flag set `plan` is null and the body below is byte-identical.
  const plan = jevPlan(text, criteria, cfg.jev);
  const body = {
    state: { user_request: state },
    model: cfg.model,
    questions: { skill: { type: 'choice', instructions: INSTRUCTIONS, criteria: { ...criteria, [NONE]: NONE_RUBRIC } } },
  };
  if (plan) Object.assign(body.questions, plan.extra);
  const base = { candidates: n, chars: text.length, truncated, ...esc, ...scoped };

  for (let attempt = 0; ; attempt++) {
    const ctl = new AbortController();
    const timer = setTimeout(() => ctl.abort(), cfg.timeoutMs);
    const t0 = Date.now();
    let res;
    try {
      res = await fetch(cfg.api, {
        method: 'POST',
        headers: cfg.proxy
          ? { 'Content-Type': 'application/json' }
          : { Authorization: `Bearer ${cfg.key}`, 'Content-Type': 'application/json' },
        body: JSON.stringify(body),
        signal: ctl.signal,
      });
    } catch (e) {
      clearTimeout(timer);
      const reason = e && e.name === 'AbortError' ? 'timeout' : 'network';
      if (attempt < retries) continue;
      return fail(reason, { ...base, ms: Date.now() - t0 });
    }
    // The timer stays armed until the body is parsed: headers arriving is not an answer, and
    // a server that stalls mid-body would otherwise hold the hook past its own budget.
    if (res.status === 429 || res.status === 529) {
      clearTimeout(timer);
      const ms = Date.now() - t0;
      if (attempt < retries) { await new Promise((r) => setTimeout(r, 750 * (attempt + 1))); continue; }
      return fail(`http-${res.status}`, { ...base, ms });
    }
    if (!res.ok) { clearTimeout(timer); return fail(`http-${res.status}`, { ...base, ms: Date.now() - t0 }); }
    let j;
    try { j = await res.json(); } catch (e) {
      clearTimeout(timer);
      return fail(e && e.name === 'AbortError' ? 'timeout' : 'bad-json', { ...base, ms: Date.now() - t0 });
    }
    clearTimeout(timer);
    const ms = Date.now() - t0;
    const a = j && j.answers && j.answers.skill;
    if (!a || typeof a.choice !== 'string') return fail('bad-shape', { ...base, ms });
    const probs = a.probabilities && typeof a.probabilities === 'object' ? a.probabilities : {};
    const ranked = Object.entries(probs).sort((x, y) => y[1] - x[1]);
    const inTok = (j.usage && j.usage.input_tokens) || 0;
    // The proxy knows the backend that served THIS request, including live
    // switches. Cloud vendors cannot override the declared consumer rate.
    const usdPerMTokIn = cfg.proxy
      ? asRate(res.headers.get('x-system-one-usd-per-mtok-in'), cfg.usdPerMTokIn)
      : cfg.usdPerMTokIn;
    const routed = {
      outcome: 'routed', ...base, ms,
      model: j.model || cfg.model,
      choice: a.choice,
      none: a.choice === NONE,
      confidence: typeof a.confidence === 'number' ? a.confidence : null,
      ranked,
      usage: { input_tokens: inTok, output_tokens: (j.usage && j.usage.output_tokens) || 0 },
      usdPerMTokIn,
      usd: inTok * usdPerMTokIn / 1e6,
    };
    return applyFloor(plan ? applyJev(routed, j.answers, plan, cfg.jev) : routed, cfg.minConfidence);
  }
}

/**
 * ADR-2090 amendment: the opt-in confidence floor. Runs LAST, after the Jev verify/intent
 * extras, so it judges the pick those extras leave: a pick they already vetoed to `none` is
 * not floored again, and an adopted blind pick is floored on its own confidence. A routed pick
 * whose numeric confidence is below `min` becomes a `none` pick (outcome stays `routed`, so
 * cost and latency accounting are unchanged) and `floor` records the threshold and the pick
 * it replaced, so live logs can re-fit the value. Floor 0, a `none` pick and a null confidence
 * (a cascade-local answer, or a backend that gave none) are returned untouched, same object.
 */
function applyFloor(r, min) {
  if (!(min > 0) || !r || r.outcome !== 'routed' || r.none) return r;
  // An adopted blind pick replaced the choice but not `confidence`, which still belongs to the
  // pick it displaced; the floor judges the pick that is about to be shown.
  const c = r.jev && r.jev.blindAdopted && Number.isFinite(r.jev.blindConfidence) ? r.jev.blindConfidence : r.confidence;
  if (!Number.isFinite(c) || c >= min) return r;
  return { ...r, choice: NONE, none: true, floor: { min, pick: r.choice, confidence: Number(c.toFixed(4)) } };
}

/**
 * The text the hook injects. Empty string means "inject nothing".
 *
 * Deliberately terse (~35 tokens): it is paid for in the primary model's input
 * on every routed turn, and its job is to surface the options, not to argue for
 * one. The top three carry their probabilities so a flat distribution reads as
 * what it is; "advisory" is the whole of the instruction (ADR-2090: the number
 * is not a gate). `none` picks inject nothing at all.
 *
 * With `cfg`, a shown pick that the Skill tool cannot invoke (absent from
 * `cfg.registeredDir`) is followed by the path of its SKILL.md: naming a skill
 * the model cannot load is a dead end. Without `cfg`, or when the registered
 * directory cannot be read, the line is unchanged — there is nothing to compare.
 */
function formatContext(r, cfg) {
  if (!r || r.outcome !== 'routed' || r.none) return '';
  // Zero-mass entries are dropped before the slice, not after: a sovereign backend
  // shortlists the candidate set and reports the options it set aside at exactly 0.0
  // (ADR-2094), so an unfiltered top-3 would inject two skill names the judge gave no
  // weight to into every routed turn. On the cloud path every option carries some mass,
  // so this is a no-op there.
  // The pick is always advertised; probabilities are shown only where they carry
  // meaning. A backend may legitimately omit `probabilities`, and a shortlisting one
  // reports the options it set aside at exactly 0.0 — in both cases a number would be
  // noise, but the pick itself is the whole point of having asked.
  const scored = r.ranked.filter(([k, v]) => k !== NONE && v > 0).slice(0, 3)
    .map(([k, v]) => `${k} ${v.toFixed(2)}`).join(' · ');
  const top = scored || r.choice;
  if (!top) return '';
  // Present only when the Jev option listed further verified fits (AB-22-S1-01): additive text.
  const alsoFits = r.verified && r.verified.length ? ` Also verified: ${r.verified.join(' · ')}.` : '';
  const line = `[route] ${top} — advisory; load a skill only if it fits this turn.${alsoFits}`;
  const shown = scored ? r.ranked.filter(([k, v]) => k !== NONE && v > 0).slice(0, 3).map(([k]) => k) : [r.choice];
  const paths = unregisteredPaths(shown, cfg);
  if (!paths.length) return line.slice(0, MAX_CONTEXT_CHARS);
  // Paths are appended in rank order while the whole line stays within the ceiling.
  let out = `${line} Not in the Skill tool; Read its SKILL.md instead: `;
  let added = 0;
  for (const p of paths) {
    const next = `${out}${added ? ' · ' : ''}${p}`;
    if (next.length > MAX_CONTEXT_CHARS) break;
    out = next; added++;
  }
  return added ? out : line.slice(0, MAX_CONTEXT_CHARS);
}

/** `name → path` for each shown pick outside the Skill tool's set but present in the baked tree. */
function unregisteredPaths(names, cfg) {
  if (!cfg || !cfg.registeredDir || !cfg.skillsDir) return [];
  let registered;
  try { registered = new Set(fs.readdirSync(cfg.registeredDir)); } catch { return []; }
  // Registered means the entry resolves to this tree's skill (or is a real directory). A link
  // into another checkout loads that checkout's copy, so the baked path is still worth giving.
  const loadsThisTree = (k) => {
    if (!registered.has(k)) return false;
    try {
      const entry = path.join(cfg.registeredDir, k);
      if (!fs.lstatSync(entry).isSymbolicLink()) return true;
      return fs.realpathSync(entry) === fs.realpathSync(path.join(cfg.skillsDir, k));
    } catch { return false; }
  };
  return names.filter((k) => !loadsThisTree(k))
    .map((k) => [k, path.join(cfg.skillsDir, k, 'SKILL.md')])
    .filter(([, p]) => fs.existsSync(p))
    .map(([k, p]) => `${k} → ${p}`);
}

/** One JSON line per call: outcome accounting without the prompt. */
function appendLog(cfg, record) {
  if (!cfg.logPath) return;
  const { candidates, chars, truncated, ms, outcome, reason, choice, confidence, usage, usd, usdPerMTokIn,
    model, consumer, cascade, margin, session, scope, scopeReason, extras, deduped, bm25Pick, bm25Score, jev, floor } = record;
  const line = JSON.stringify({ ts: new Date().toISOString(), consumer, outcome, reason, model, choice, confidence,
    candidates, chars, truncated, ms, input_tokens: usage && usage.input_tokens,
    // `usd` is only meaningful against the price it was costed at; carry both so a log
    // spanning a change of endpoint can still be totalled honestly (ADR-2094).
    usd_per_mtok_in: usdPerMTokIn, usd,
    // Present only with the cascade on, so a cascade-off log line is unchanged.
    ...(cascade ? { cascade, margin } : {}),
    // Present only with label logging on: a 12-hex digest, never the raw session id.
    ...(session ? { session } : {}),
    // EXP-B8 shadow copy-ceiling arm: present only with label logging on.
    ...(bm25Pick !== undefined ? { bm25_pick: bm25Pick, bm25_score: bm25Score } : {}),
    // Present only when the caller narrowed the candidates (the hook): which set was ranked.
    ...(scope ? { scope } : {}), ...(scopeReason ? { scope_reason: scopeReason } : {}),
    // Present only when synced account or plugin skills joined the candidates.
    ...(extras ? { extras } : {}),
    // Present only when a second copy of an offered skill was dropped (ADR-2192).
    ...(deduped ? { deduped } : {}),
    // Present only with the Jev option on: question-set version, facet, fit scores, veto and
    // reason. Names and numbers, never prompt text.
    ...(jev ? { jev } : {}),
    // Present only when the confidence floor fired: its value and the pick it replaced.
    ...(floor ? { floor } : {}) });
  try {
    fs.mkdirSync(path.dirname(cfg.logPath), { recursive: true });
    fs.appendFileSync(cfg.logPath, line + '\n');
  } catch { /* logging is best-effort; never affects the turn */ }
}

module.exports = {
  NONE, INSTRUCTIONS, JEV_USD_PER_MTOK_IN, USD_PER_MTOK_IN_ENV, DEFAULT_API, DEFAULT_MODEL,
  description, frontmatterField, loadCandidates, readTomlSection, config, clampPrompt, route, formatContext, unregisteredPaths, appendLog,
  tokenise, stripExclusion, bm25, localRank, DEFAULT_CASCADE_CUTOFF, applyFloor,
  readRegisteredManifest, restrictToRegistered, REGISTERED_MANIFEST_CANDIDATES, MAX_CONTEXT_CHARS,
  loadLoadableExtras, SYNCED_NAMESPACE, DESKTOP_ONLY_SYNCED, dedupeExtras, candidateSignature,
  projectBypassed, jevConfig, jevPlan, applyJev, explicitSkillRequest, shortlist, JEV_SKILL_QUESTION_SET, JEV_FACETS,
};
