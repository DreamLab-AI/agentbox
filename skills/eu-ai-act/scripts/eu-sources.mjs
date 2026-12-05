#!/usr/bin/env node
// eu-sources — deliver EU legislation from the Publications Office (CELLAR),
// current consolidated text first, with the acts that amended it.
//
// EUR-Lex's website challenges automated clients; the Publications Office
// serves the same documents by content negotiation on the CELEX URI, and its
// SPARQL endpoint lists every consolidation and amending act. Consolidated
// texts are documentation: only the Official Journal text is authentic, so a
// lookup always names the consolidation it read and the acts folded into it.
//
//   node eu-sources.mjs lookup "AI Act" --article 6            # current consolidated art 6
//   node eu-sources.mjs lookup 32016R0679 --article 28 --as-at 2024-01-01
//   node eu-sources.mjs lookup 32024R1689 --annex III
//   node eu-sources.mjs fetch <matter> [--as-at YYYY-MM-DD]     # deliver a document's EU citations for citation-audit
//
// Exit 0 delivered; 1 not delivered; 2 usage.

import { readFileSync, writeFileSync, existsSync, mkdirSync } from 'node:fs';
import { resolve, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { setTimeout as sleep } from 'node:timers/promises';
import { EU_ALIASES } from '../../citation-audit/scripts/citation-audit.mjs';

const CELLAR = 'http://publications.europa.eu/resource/celex';
const SPARQL = 'https://publications.europa.eu/webapi/rdf/sparql';
const UA = 'agentbox-eu-sources/1.0 (citation audit; single-document retrieval)';
export const LICENCE = '© European Union, https://eur-lex.europa.eu. Reuse authorised with acknowledgement (Commission Decision 2011/833/EU). Only the Official Journal text is authentic; consolidated texts are documentation.';

/** "AI Act", "EU GDPR" or a CELEX number → CELEX of the base act. */
export function resolveCelex(q) {
  const s = String(q).trim();
  for (const [name, a] of Object.entries(EU_ALIASES)) if (s.toLowerCase() === name.toLowerCase()) return a.celex;
  if (/^3\d{4}[RLD]\d{4}$/.test(s)) return s;
  const m = s.match(/^(Regulation|Directive|Decision)\s+\((?:EU|EC|EEC|Euratom)\)\s+(No\.?\s+)?(\d{1,4})\/(\d{1,4})$/i);
  if (m) {
    const [year, num] = m[2] ? [m[4], m[3]] : [m[3], m[4]];
    return `3${year}${{ regulation: 'R', directive: 'L', decision: 'D' }[m[1].toLowerCase()]}${num.padStart(4, '0')}`;
  }
  return null;
}

const ENTITIES = { amp: '&', lt: '<', gt: '>', quot: '"', apos: "'", nbsp: ' ' };
function unescape(s) {
  return s.replace(/&(#x[0-9a-f]+|#\d+|[a-z]+);/gi, (all, e) => {
    if (e[0] === '#') return String.fromCodePoint(e[1].toLowerCase() === 'x' ? parseInt(e.slice(2), 16) : Number(e.slice(1)));
    return ENTITIES[e.toLowerCase()] ?? all;
  });
}

/** XHTML fragment → plain text, one line per block, amendment markers kept. */
export function xhtmlToText(fragment) {
  return unescape(fragment
    .replace(/<(script|style)[\s\S]*?<\/\1>/gi, '')
    .replace(/<\/(p|div|tr|li|h\d)>|<br\s*\/?>/gi, '\n')
    .replace(/<\/td>/gi, ' ')
    .replace(/<[^>]+>/g, ''))
    .split('\n').map((l) => l.replace(/[ \t ]+/g, ' ').trim()).filter(Boolean).join('\n');
}

/** The act's title, from its title-doc paragraphs. */
export function titleFromXhtml(xhtml) {
  // Consolidated texts use title-doc-first; Official Journal texts use oj-doc-ti.
  let parts = [...xhtml.matchAll(/<p class="title-doc-first"[^>]*>([\s\S]*?)<\/p>/g)].map((m) => xhtmlToText(m[1]));
  if (!parts.length) {
    // oj-doc-ti also heads each annex: the title is the run before the first ANNEX.
    const all = [...xhtml.matchAll(/<p class="oj-doc-ti"[^>]*>([\s\S]*?)<\/p>/g)].map((m) => xhtmlToText(m[1]));
    const end = all.findIndex((t) => /^ANNEX\b/.test(t));
    parts = (end === -1 ? all : all.slice(0, end)).filter((t) => !/^\(Text with EEA relevance\)$/.test(t));
  }
  // Some documents carry the title block twice (cover and body): keep the first run.
  parts = parts.filter((t, i) => parts.indexOf(t) === i);
  return parts.length ? parts.join(' ').replace(/\s+/g, ' ').trim() : null;
}

/**
 * One article (art_N) or annex (anx_N) of a CELLAR XHTML document. The
 * division runs from its anchor to the next article or annex anchor.
 */
export function divisionFromXhtml(xhtml, kind, id) {
  const prefix = kind === 'annex' ? 'anx' : 'art';
  const start = xhtml.search(new RegExp(`<[^>]*\\bid="${prefix}_${id}"`));
  if (start === -1) return null;
  const rest = xhtml.slice(start + 1);
  const next = rest.search(/<[^>]*\bid="(?:art|anx)_[0-9A-Za-z]+"/);
  const frag = next === -1 ? rest : rest.slice(0, next);
  return xhtmlToText('<' + frag);
}

async function getText(url, { fetchImpl = fetch, accept = 'application/xhtml+xml', timeoutMs = 60000 } = {}) {
  const res = await fetchImpl(url, { headers: { 'User-Agent': UA, Accept: accept, 'Accept-Language': 'eng' }, redirect: 'follow', signal: AbortSignal.timeout(timeoutMs) });
  return { status: res.status, text: res.status === 200 ? await res.text() : '' };
}

async function sparql(query, opts = {}) {
  const r = await getText(`${SPARQL}?query=${encodeURIComponent(query)}`, { ...opts, accept: 'application/sparql-results+json' });
  if (r.status !== 200) throw new Error(`Publications Office SPARQL answered ${r.status}`);
  return JSON.parse(r.text).results.bindings;
}

/** Every consolidated version of an act, oldest first: [{ celex, date }]. */
export async function consolidations(celex, opts = {}) {
  // Walk from the base act to the consolidations based on it: an indexed
  // join, where a STRSTARTS filter over every CELEX number times out.
  const rows = await sparql(`PREFIX cdm: <http://publications.europa.eu/ontology/cdm#>
SELECT DISTINCT ?celex WHERE {
  ?b cdm:resource_legal_id_celex "${celex}"^^<http://www.w3.org/2001/XMLSchema#string> .
  ?c cdm:act_consolidated_based_on_resource_legal ?b ; cdm:resource_legal_id_celex ?celex . }`, opts);
  return rows.map((b) => b.celex.value).filter((c) => /-\d{8}$/.test(c)).sort()
    .map((c) => ({ celex: c, date: `${c.slice(-8, -4)}-${c.slice(-4, -2)}-${c.slice(-2)}` }));
}

/** Acts that amend an act, with their English titles: [{ celex, title }]. */
export async function amendingActs(celex, opts = {}) {
  const rows = await sparql(`PREFIX cdm: <http://publications.europa.eu/ontology/cdm#>
SELECT DISTINCT ?celex ?title WHERE {
  ?t cdm:resource_legal_id_celex "${celex}"^^<http://www.w3.org/2001/XMLSchema#string> .
  ?a cdm:resource_legal_amends_resource_legal ?t ; cdm:resource_legal_id_celex ?celex .
  OPTIONAL { ?e cdm:expression_belongs_to_work ?a ; cdm:expression_title ?title ;
             cdm:expression_uses_language <http://publications.europa.eu/resource/authority/language/ENG> . } }`, opts);
  const out = new Map();
  for (const b of rows) if (!out.has(b.celex.value)) out.set(b.celex.value, { celex: b.celex.value, title: b.title?.value || null });
  return [...out.values()].sort((x, y) => x.celex.localeCompare(y.celex));
}

/** The consolidation in force on a date (latest on or before it), or the latest. */
export function pickConsolidation(list, asAt = null) {
  const ok = asAt ? list.filter((c) => c.date <= asAt) : list;
  return ok.length ? ok[ok.length - 1] : null;
}

/**
 * Fetch one article or annex of an EU act, from its current (or as-at)
 * consolidated text where one exists, otherwise from the Official Journal text.
 */
export async function fetchEuProvision(query, { article = null, annex = null, asAt = null, ...opts } = {}) {
  // A consolidated CELEX (0YYYYTNNNN-YYYYMMDD) names the base act as at that
  // consolidation's date; an explicit --as-at still wins.
  const cm = String(query).trim().match(/^0(\d{4}[RLD]\d{4})-(\d{4})(\d{2})(\d{2})$/);
  if (cm) { query = `3${cm[1]}`; asAt = asAt || `${cm[2]}-${cm[3]}-${cm[4]}`; }
  const celex = resolveCelex(query);
  if (!celex) return { ok: false, reason: `not an EU act this tool recognises: ${query}` };
  // The consolidation list decides which text is read, so it must answer.
  // The amending-act list only annotates it: if that query fails, say so.
  let cons;
  try { cons = await consolidations(celex, opts); } catch (e) { return { ok: false, reason: `consolidation list unavailable: ${e.message}` }; }
  let amended = [];
  let amendedUnknown = false;
  try { amended = await amendingActs(celex, opts); } catch { amendedUnknown = true; }
  // Before the first consolidation (or with none) the Official Journal text is the only version.
  const pick = pickConsolidation(cons, asAt);
  // Not every consolidation is served (the first often is not): step back to
  // the previous one, then to the Official Journal text, and say which was read.
  const candidates = [...(pick ? cons.slice(0, cons.indexOf(pick) + 1).reverse().map((c) => c.celex) : []), celex];
  let r = null; let docCelex = null; const skipped = [];
  for (const cand of candidates) {
    r = await getText(`${CELLAR}/${cand}`, opts);
    if (r.status === 200) { docCelex = cand; break; }
    skipped.push(cand);
  }
  if (!docCelex) return { ok: false, reason: `CELLAR served none of ${candidates.join(', ')}` };
  const url = `${CELLAR}/${docCelex}`;
  const read = cons.find((c) => c.celex === docCelex) || null;
  const title = titleFromXhtml(r.text);
  let text = xhtmlToText(r.text);
  if (article || annex) {
    text = divisionFromXhtml(r.text, annex ? 'annex' : 'article', annex || article);
    if (!text) return { ok: false, reason: `${annex ? 'Annex' : 'Article'} ${annex || article} not found in ${docCelex}` };
  }
  const amendedHere = /▼M\d+/.test(text);
  const latest = pickConsolidation(cons);
  const notes = [];
  if (read) notes.push(`consolidated text of ${read.date} (documentation; the Official Journal text is authentic)`);
  else notes.push('Official Journal text as adopted');
  if (skipped.length) notes.push(`not served by CELLAR, so not read: ${skipped.join(', ')}`);
  if (latest && (!read || latest.celex !== read.celex)) notes.push(`a later consolidation exists: ${latest.date}`);
  if (amended.length) notes.push(`amended by ${amended.map((a) => a.celex).join(', ')}`);
  if (amendedUnknown) notes.push('amending acts not listed: the Publications Office query failed, check EUR-Lex by hand');
  if (amendedHere) notes.push('this provision carries amended passages (▼M markers)');
  return { ok: true, celex, document: docCelex, consolidation: read?.date || null, title, text, url, amendedBy: amended, amendedHere, currencyNote: notes.join('; ') };
}

/** Deliver every eu-legislation citation of a citation-audit matter. */
export async function cmdFetch(matter, { asAt = null, ...opts } = {}) {
  const root = resolve(matter);
  const citPath = join(root, 'work', 'citations.json');
  const manPath = join(root, 'work', 'manifest.json');
  if (!existsSync(citPath)) throw new Error('run citation-audit extract first');
  const { citations } = JSON.parse(readFileSync(citPath, 'utf8'));
  const manifest = existsSync(manPath) ? JSON.parse(readFileSync(manPath, 'utf8')) : { profile: 'uk', entries: {} };
  mkdirSync(join(root, 'sources'), { recursive: true });
  const manual = [];
  let delivered = 0;
  for (const c of citations.filter((x) => x.kind === 'eu-legislation')) {
    const entry = manifest.entries[c.key] || (manifest.entries[c.key] = { kind: c.kind, file: null });
    if (entry.file && existsSync(join(root, 'sources', entry.file))) continue;
    const r = await fetchEuProvision(c.celex, { article: c.article, asAt, ...opts });
    if (r.ok) {
      const file = `${r.document}${c.article ? `-article-${c.article}` : ''}.txt`;
      writeFileSync(join(root, 'sources', file), r.text + '\n');
      Object.assign(entry, { file, title: r.title, url: r.url, licence: LICENCE, retrieved: new Date().toISOString(), consolidation: r.consolidation, unappliedEffects: [], currencyNote: r.currencyNote, asAt });
      delivered++;
    } else { entry.note = r.reason; manual.push(`${c.key}\t${r.reason}`); }
    await sleep(opts.delay ?? 250);
  }
  writeFileSync(manPath, JSON.stringify(manifest, null, 2) + '\n');
  const manualPath = join(root, 'pull-list-manual-eu.txt');
  writeFileSync(manualPath, manual.length ? manual.join('\n') + '\n' : '');
  return { delivered, manual: manual.length, manualList: manualPath };
}

function parseArgs(argv) {
  const o = { _: [] };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a.startsWith('--')) o[a.slice(2).replace(/-([a-z])/g, (_, c) => c.toUpperCase())] = argv[++i];
    else o._.push(a);
  }
  return o;
}

export async function main(argv = process.argv.slice(2), io = console) {
  const [cmd, target] = argv;
  const o = parseArgs(argv.slice(2));
  const usage = 'usage: eu-sources.mjs lookup <"AI Act"|"EU GDPR"|CELEX|consolidated CELEX|"Regulation (EU) YYYY/N"> [--article N | --annex N] [--as-at YYYY-MM-DD]\n       eu-sources.mjs fetch <matter> [--as-at YYYY-MM-DD]';
  if (!target || !['lookup', 'fetch'].includes(cmd)) { io.error(usage); return 2; }
  if (o.asAt && !/^\d{4}-\d{2}-\d{2}$/.test(o.asAt)) { io.error('--as-at takes YYYY-MM-DD'); return 2; }
  try {
    if (cmd === 'fetch') {
      const r = await cmdFetch(target, { asAt: o.asAt || null });
      io.log(`delivered ${r.delivered} EU provision(s); ${r.manual} for manual retrieval (${r.manualList})`);
      return 0;
    }
    const r = await fetchEuProvision(target, { article: o.article || null, annex: o.annex || null, asAt: o.asAt || null });
    if (!r.ok) { io.error(`not delivered: ${r.reason}`); return 1; }
    io.log(`${r.title}\n${r.url}\n${r.currencyNote}\n${r.amendedBy.map((a) => `  ${a.celex}: ${a.title || ''}`).join('\n')}\n\n${r.text}`);
    return 0;
  } catch (e) { io.error(`eu-sources: ${e.message}`); return 2; }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) process.exit(await main());
