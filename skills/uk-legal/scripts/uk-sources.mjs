#!/usr/bin/env node
// uk-sources — deliver UK primary sources for a citation audit, or look one up.
//
// Two open, official sources only:
//   * legislation.gov.uk (Open Government Licence v3.0): consolidated text of a
//     named provision, its territorial extent, amendments not yet applied to
//     the published text, and point-in-time versions.
//   * Find Case Law, The National Archives (Open Justice Licence): one judgment
//     per neutral citation, fetched by its URI.
//
// Find Case Law's licence allows reading and downloading judgments, but
// "programmatic searching in bulk ... to identify, extract or enrich contents"
// is computational analysis and needs TNA's (free) separate licence. So this
// script never calls the search API for judgments, fetches only what the
// document cites, and stops at --max-judgments (default 40). BAILII blocks
// automated clients; Westlaw and Lexis are subscriptions. Those, and law-report
// citations with no neutral citation, go to a manual pull list.
//
// Commands:
//   fetch  <matter> [--as-at YYYY-MM-DD] [--max-judgments 40] [--jurisdiction ew|s|ni]
//   lookup "<neutral citation | Act or SI title>" [--section N | --regulation N | --article N | --schedule N | --annex N] [--as-at YYYY-MM-DD]
//
// <matter> is a citation-audit matter after `extract`; results land in
// <matter>/sources/ and <matter>/work/manifest.json.

import { existsSync, readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { stripMarkup } from '../../citation-audit/scripts/citation-audit.mjs';

const FCL = 'https://caselaw.nationalarchives.gov.uk';
const LEG = 'https://www.legislation.gov.uk';
const UA = 'agentbox-uk-legal/1.0 (citation audit; single-document retrieval)';
export const LICENCE = {
  fcl: 'Open Justice Licence, The National Archives (Find Case Law)',
  leg: 'Open Government Licence v3.0; contains public sector information from legislation.gov.uk',
};

// Courts whose neutral citations Find Case Law publishes. Scottish and Northern
// Irish courts are not on it: their judgments go to the manual list.
const FCL_COURTS = new Set(['UKSC', 'UKPC', 'UKHL', 'EWCA', 'EWHC', 'EWCOP', 'EWFC', 'UKUT', 'UKFTT', 'EAT', 'UKEAT', 'UKAIT']);

/** "[2019] EWHC 1234 (Ch)" → "ewhc/ch/2019/1234"; null when Find Case Law does not carry the court. */
export function ncnToSlug(key) {
  const m = key.match(/^\[(\d{4})\]\s+([A-Z]+)(?:\s+(Civ|Crim))?\s+(\d+)(?:\s+\(([A-Za-z]+)\))?$/);
  if (!m) return null;
  const [, year, court, div, num, sub] = m;
  if (!FCL_COURTS.has(court)) return null;
  const parts = [court.toLowerCase()];
  if (div) parts.push(div.toLowerCase());
  if (sub) parts.push(sub.toLowerCase());
  return `${parts.join('/')}/${year}/${num}`;
}

/** LegalDocML judgment → title, date and text with [n] paragraph markers for pinpoint checks. */
export function judgmentFromXml(xml) {
  const title = (xml.match(/<FRBRname value="([^"]*)"/) || [])[1] || null;
  const date = (xml.match(/<FRBRdate date="([^"]*)" name="judgment"/) || xml.match(/<docDate date="([^"]*)"/) || [])[1] || null;
  const court = (xml.match(/<uk:court>([^<]*)</) || [])[1] || null;
  const cite = (xml.match(/<uk:cite>([^<]*)</) || [])[1] || null;
  const body = (xml.match(/<judgment[\s\S]*<\/judgment>/) || [xml])[0]
    .replace(/<meta>[\s\S]*?<\/meta>/, ' ')
    // Newer judgments number paragraphs in eId="para_N"; older ones only in <num>N.</num>.
    .replace(/<paragraph eId="para_(\d+)"[^>]*>\s*(?:<num[^>]*>[^<]*<\/num>)?/g, '\n\n[$1] ')
    .replace(/<paragraph(?:\s[^>]*)?>\s*<num[^>]*>\s*\(?(\d{1,4})[.)]?\s*<\/num>/g, '\n\n[$1] ');
  return { title: title && decode(title), date, court, cite, text: stripMarkup(body).trim() };
}

const decode = (s) => s.replace(/&amp;/g, '&').replace(/&quot;/g, '"').replace(/&#39;|&apos;/g, "'").replace(/&lt;/g, '<').replace(/&gt;/g, '>');

// ------------------------------------------------------------ legislation ----

const TYPES_FOR = {
  Act: ['ukpga', 'asp', 'nia', 'asc', 'anaw'],
  Regulations: ['uksi', 'ssi', 'nisr', 'wsi'],
  Order: ['uksi', 'ssi', 'nisr', 'wsi'],
  Rules: ['uksi', 'ssi', 'nisr', 'wsi'],
};
const PROVISION_PATH = { section: 'section', regulation: 'regulation', article: 'article', schedule: 'schedule', annex: 'annex', rule: 'rule', paragraph: 'paragraph' };
const EFFECT_PREFIX = { section: 's.', regulation: 'reg.', article: 'art.', schedule: 'Sch.', annex: 'Annex', rule: 'r.', paragraph: 'para.' };

/** Canonical comparison form of a legislation title. */
export function titleKey(t) {
  return t.toLowerCase().replace(/^the\s+/, '').replace(/\s*\((?:revoked|repealed)\)\s*$/, '').replace(/[^a-z0-9]+/g, ' ').trim();
}

/** Pick the feed entry whose title is the requested one; never the first fuzzy hit. */
export function pickFeedEntry(feedXml, wanted) {
  const entries = [...feedXml.matchAll(/<entry>[\s\S]*?<\/entry>/g)].map((e) => ({
    id: (e[0].match(/<id>([^<]*)<\/id>/) || [])[1],
    title: decode((e[0].match(/<title>([^<]*)<\/title>/) || [])[1] || ''),
  }));
  return entries.find((e) => titleKey(e.title) === titleKey(wanted)) || null;
}

/**
 * Amendments listed as not yet applied to the published text, narrowed to the
 * provision asked about. legislation.gov.uk returns the whole Act's list with
 * every provision, so an unfiltered count would cry wolf.
 */
export function unappliedEffectsFor(xml, provisionType, provision) {
  const out = [];
  for (const m of xml.matchAll(/<ukm:UnappliedEffect\b([^>]*)>/g)) {
    const attr = (k) => decode((m[1].match(new RegExp(`\\b${k}="([^"]*)"`)) || [])[1] || '');
    const affected = attr('AffectedProvisions');
    if (provisionType && provision) {
      const prefix = EFFECT_PREFIX[provisionType];
      const re = new RegExp(`(^|[\\s,;])${prefix.replace('.', '\\.')}\\s*${provision}(?![0-9A-Z])`);
      if (!re.test(affected)) continue;
    }
    out.push({ affected, type: attr('Type'), by: attr('AffectingURI').replace('http://www.legislation.gov.uk/id/', ''), byProvisions: attr('AffectingProvisions'), notes: attr('Notes') || attr('Comments') });
  }
  return out;
}

/** legislation.gov.uk provision XML → title, extent, currency signals and text. */
export function provisionFromXml(xml, provisionType = null, provision = null) {
  const title = decode((xml.match(/<dc:title>([^<]*)</) || [])[1] || '') || null;
  const valid = (xml.match(/<dct:valid>([^<]*)</) || [])[1] || null;
  const status = (xml.match(/<ukm:DocumentStatus Value="([^"]*)"/) || [])[1] || null;
  const body = (xml.match(/<(Body|Schedules|EURetained)[\s\S]*<\/\1>/) || [xml])[0];
  // The provision's own extent, not an enclosing default: <Body> often carries
  // E+W while the section's <P1group> is UK-wide (Modern Slavery Act 2015 s 54).
  const extentOf = (tags) => (body.match(new RegExp(`<(?:${tags})\\b[^>]*RestrictExtent="([^"]*)"`)) || [])[1];
  const rootExtent = (xml.match(/<Legislation\b[^>]*RestrictExtent="([^"]*)"/) || [])[1];
  // A whole-Act citation takes the Act's own extent, not its first section's.
  const extent = (provisionType ? null : rootExtent)
    || extentOf('P1group|P1|Schedule|ScheduleBody|P2group|Article|EUArticle|Regulation')
    || extentOf('Pblock|Chapter|Part|EUPart|EUChapter') || extentOf('Body|EURetained|Schedules')
    || rootExtent || null;
  const prospective = /\bStatus="Prospective"/.test(body);
  // Omitted text is a run of dots, often split across elements (UK GDPR art 77).
  const flat = stripMarkup(body.replace(/<(Commentaries|CommentaryRef|Contents)[\s\S]*?<\/\1>/g, ' ')).replace(/\s+/g, ' ').trim();
  const repealed = (/<Repeal\b/.test(body) || /(?:\.\s*){3,}$/.test(flat)) && flat.length < 400;
  return {
    title, valid, status, extent, prospective, repealed,
    unappliedEffects: unappliedEffectsFor(xml, provisionType, provision),
    text: stripMarkup(body.replace(/<(Commentaries|CommentaryRef|Contents)[\s\S]*?<\/\1>/g, ' ')).trim(),
  };
}

const EXTENT_CODE = { ew: 'E+W', s: 'S', ni: 'N.I.' };

/** A short warning when the provision does not extend to the chosen jurisdiction. */
export function extentWarning(extent, jurisdiction = 'ew') {
  if (!extent) return null;
  const want = EXTENT_CODE[jurisdiction];
  const has = jurisdiction === 'ew' ? /E/.test(extent) && /W/.test(extent) : extent.includes(want);
  return has ? null : `extent is ${extent}; it does not extend to ${jurisdiction === 'ew' ? 'England and Wales' : jurisdiction === 's' ? 'Scotland' : 'Northern Ireland'}`;
}

// ------------------------------------------------------------------- HTTP ----

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function get(url, { fetchImpl = fetch } = {}) {
  const res = await fetchImpl(url, { headers: { 'User-Agent': UA, Accept: 'application/xml, application/atom+xml, */*' }, redirect: 'follow' });
  if (res.status === 429) throw new Error(`rate limited by ${new URL(url).host}; wait five minutes`);
  return { status: res.status, text: res.status === 200 ? await res.text() : '' };
}

export async function resolveLegislation(title, opts = {}) {
  if (/^UK GDPR$/i.test(title)) return { id: 'eur/2016/679', title: 'UK GDPR (Regulation (EU) 2016/679 as retained and amended)' };
  const m = title.match(/^(?:the\s+)?(.*?)\s+(Act|Regulations|Order|Rules)\s+(\d{4})$/i);
  if (!m) return null;
  const [, stem, kind, year] = m;
  const kindKey = kind[0].toUpperCase() + kind.slice(1).toLowerCase();
  for (const type of TYPES_FOR[kindKey] || []) {
    const { status, text } = await get(`${LEG}/${type}/${year}/data.feed?title=${encodeURIComponent(stem.replace(/[()]/g, ' ').replace(/\s+/g, ' ').trim())}`, opts);
    if (status !== 200) continue;
    const hit = pickFeedEntry(text, title);
    if (hit) return { id: hit.id.replace(/^https?:\/\/www\.legislation\.gov\.uk\/id\//, ''), title: hit.title };
    await sleep(opts.delay ?? 250);
  }
  return null;
}

export async function fetchProvision(title, provisionType, provision, { asAt, jurisdiction = 'ew', ...opts } = {}) {
  const leg = await resolveLegislation(title, opts);
  if (!leg) return { ok: false, reason: `no exact title match for "${title}" on legislation.gov.uk` };
  const at = (prov) => `${LEG}/${leg.id}${provisionType && prov ? `/${PROVISION_PATH[provisionType]}/${prov}` : ''}${asAt ? `/${asAt}` : ''}/data.xml`;
  let url = at(provision);
  let { status, text } = await get(url, opts);
  // Inserted provisions are served with a trailing full stop (UK GDPR art 12A → article/12A.).
  if (status === 404 && provision && /[A-Z]$/i.test(provision)) {
    const alt = at(`${provision}.`);
    const r = await get(alt, opts);
    if (r.status === 200) { status = r.status; text = r.text; url = alt; }
  }
  if (status !== 200) return { ok: false, reason: `${url} answered ${status}`, id: leg.id };
  const p = provisionFromXml(text, provisionType, provision);
  const notes = [];
  if (p.prospective) notes.push('prospective: not yet in force');
  if (p.repealed) notes.push('appears repealed or not in force at this date');
  if (p.unappliedEffects.length) notes.push(`${p.unappliedEffects.length} amendment(s) to this provision not yet applied to the published text`);
  if (p.valid) notes.push(`text valid from ${p.valid}`);
  return { ok: true, id: leg.id, url: url.replace('/data.xml', ''), ...p, extentWarning: extentWarning(p.extent, jurisdiction), currencyNote: notes.join('; ') || null };
}

export async function fetchJudgment(key, opts = {}) {
  const slug = ncnToSlug(key);
  if (!slug) return { ok: false, reason: 'not published on Find Case Law (Scottish, Northern Irish or unrecognised court): download manually' };
  const url = `${FCL}/${slug}/data.xml`;
  const { status, text } = await get(url, opts);
  if (status !== 200) return { ok: false, reason: `${url} answered ${status}; Find Case Law may not hold it or its identifier differs: download manually`, slug };
  return { ok: true, slug, url: url.replace('/data.xml', ''), ...judgmentFromXml(text) };
}

// --------------------------------------------------------------- commands ----

export async function cmdFetch(matter, { asAt, maxJudgments = 40, jurisdiction = 'ew', ...opts } = {}) {
  const root = resolve(matter);
  const citPath = join(root, 'work', 'citations.json');
  const manPath = join(root, 'work', 'manifest.json');
  if (!existsSync(citPath)) throw new Error('run citation-audit extract first');
  const { citations } = JSON.parse(readFileSync(citPath, 'utf8'));
  const manifest = existsSync(manPath) ? JSON.parse(readFileSync(manPath, 'utf8')) : { profile: 'uk', entries: {} };
  mkdirSync(join(root, 'sources'), { recursive: true });
  const manual = [];
  let judgments = 0;
  const done = { judgments: 0, legislation: 0 };
  for (const c of citations) {
    const entry = manifest.entries[c.key] || (manifest.entries[c.key] = { kind: c.kind, file: null });
    if (entry.file && existsSync(join(root, 'sources', entry.file))) continue;
    let r;
    if (c.kind === 'uk-ncn') {
      if (ncnToSlug(c.key) && judgments >= Number(maxJudgments)) { manual.push(`${c.key}\t--max-judgments reached; bulk retrieval needs TNA's computational-analysis licence`); continue; }
      if (ncnToSlug(c.key)) judgments++;
      r = await fetchJudgment(c.key, opts);
      if (r.ok) {
        const file = `${r.slug.replace(/\//g, '-')}.txt`;
        writeFileSync(join(root, 'sources', file), r.text + '\n');
        Object.assign(entry, { file, title: r.title, url: r.url, date: r.date, licence: LICENCE.fcl, retrieved: new Date().toISOString() });
        done.judgments++;
      }
    } else if (c.kind === 'uk-legislation') {
      r = await fetchProvision(c.title, c.provisionType, c.provision, { asAt, jurisdiction, ...opts });
      if (r.ok) {
        const file = `${r.id.replace(/\//g, '-')}${c.provision ? `-${c.provisionType}-${c.provision}` : ''}${asAt ? `-${asAt}` : ''}.txt`;
        writeFileSync(join(root, 'sources', file), r.text + '\n');
        Object.assign(entry, { file, title: r.title, url: r.url, licence: LICENCE.leg, retrieved: new Date().toISOString(), extent: r.extent, extentWarning: r.extentWarning, unappliedEffects: r.unappliedEffects, currencyNote: r.currencyNote, asAt: asAt || null });
        done.legislation++;
      }
    } else {
      r = { ok: false, reason: c.kind === 'uk-report' ? 'law-report citation: retrieve from Westlaw, Lexis or a library, or cite the neutral citation instead' : 'not a UK primary source' };
    }
    if (!r.ok) { entry.note = r.reason; manual.push(`${c.key}\t${r.reason}`); }
    await sleep(opts.delay ?? 250);
  }
  writeFileSync(manPath, JSON.stringify(manifest, null, 2) + '\n');
  const manualPath = join(root, 'pull-list-manual.txt');
  writeFileSync(manualPath, manual.length ? manual.join('\n') + '\n' : '');
  return { ...done, manual: manual.length, manualList: manualPath };
}

export async function cmdLookup(query, { section, regulation, article, schedule, annex, asAt, jurisdiction = 'ew', full = false, ...opts } = {}) {
  if (/^\[\d{4}\]/.test(query.trim())) {
    const r = await fetchJudgment(query.trim(), opts);
    return r.ok ? { ...r, text: undefined, paragraphs: (r.text.match(/^\[(\d+)\]/gm) || []).length, opening: r.text.slice(0, 300) } : r;
  }
  const [type, n] = section ? ['section', section] : regulation ? ['regulation', regulation] : article ? ['article', article] : schedule ? ['schedule', schedule] : annex ? ['annex', annex] : [null, null];
  const r = await fetchProvision(query.trim(), type, n, { asAt, jurisdiction, ...opts });
  // A preview by default; --full when the wording itself is to be relied on.
  return r.ok ? { ...r, text: full ? r.text : r.text.slice(0, 600), truncated: !full && r.text.length > 600 } : r;
}

// -------------------------------------------------------------------- CLI ----

function parseArgs(argv) {
  const pos = []; const opts = {};
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a.startsWith('--')) { const k = a.slice(2).replace(/-([a-z])/g, (_, c) => c.toUpperCase()); opts[k] = argv[i + 1] && !argv[i + 1].startsWith('--') ? argv[++i] : true; }
    else pos.push(a);
  }
  return { pos, opts };
}

export async function main(argv = process.argv.slice(2), io = console) {
  const { pos, opts } = parseArgs(argv);
  const [cmd, arg] = pos;
  if (!cmd || !arg || !['fetch', 'lookup'].includes(cmd)) {
    io.error('usage: uk-sources.mjs fetch <matter> [--as-at YYYY-MM-DD] [--max-judgments 40] [--jurisdiction ew|s|ni]\n       uk-sources.mjs lookup "<citation | title>" [--section N|--regulation N|--article N|--schedule N|--annex N] [--as-at YYYY-MM-DD] [--full]');
    return 2;
  }
  try {
    const out = cmd === 'fetch' ? await cmdFetch(arg, opts) : await cmdLookup(arg, opts);
    io.log(JSON.stringify(out, null, 2));
    return out.ok === false ? 1 : 0;
  } catch (e) {
    io.error(`uk-sources: ${e.message}`);
    return 2;
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main().then((c) => process.exit(c));
