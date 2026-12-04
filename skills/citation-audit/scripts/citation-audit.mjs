#!/usr/bin/env node
// citation-audit — mechanical half of the citation audit (see ../SKILL.md).
//
// Checks a finished document's citations against delivered source texts:
// existence, quotation accuracy and pinpoint range. Ground truth is the
// delivered text on disk, never model recall. The script disposes of the
// volume; only its exception queue reaches a person.
//
// Matter layout (created by `init`):
//   <matter>/document.<ext>           the document under audit (copied in)
//   <matter>/sources/                 delivered source files, one per authority
//   <matter>/work/                    JSON state; the reader never opens it
//   <matter>/audit-r<N>-<scope>-v<k>.md  the deliverable, versioned, never overwritten
//
// Commands:
//   init    <matter> --document <file>
//   extract <matter> [--profile uk|us|generic]
//   deliver <matter>                  convert sources, count-check against the pull list
//   match   <matter> [--near 0.97] [--altered 0.75]
//   rule    <matter> <findingId> flag|research|pass [--principle "..."]
//   report  <matter> --round 1|2|3 [--scope <label>]
//
// Text normalisation is shared with deep-research's integrity gates so the two
// fabricated-quote checks cannot disagree about what counts as verbatim.

import { existsSync, mkdirSync, readFileSync, writeFileSync, readdirSync, copyFileSync, appendFileSync } from 'node:fs';
import { join, basename, extname, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { normaliseText } from '../../deep-research/scripts/research-gates.mjs';

export const EXIT_OK = 0;
export const EXIT_FINDINGS = 1;
export const EXIT_USAGE = 2;

// ---------------------------------------------------------------- text ----

/**
 * Normalise a source text for matching. On top of the shared normaliser:
 * rejoin words hyphenated across a line break, and drop star-pagination
 * markers (`*123`, `[*12]`) that reporters insert mid-sentence. Both cause
 * false "not found" results that teach reviewers to ignore the red rows.
 */
export function normaliseSource(raw) {
  const dehyphenated = raw.replace(/(\w)[-­]\r?\n[ \t]*(\w)/g, '$1$2');
  const unstarred = dehyphenated.replace(/\[\*\d+\]|(?<=\s)\*\d+(?=\s)/g, ' ');
  return normaliseText(unstarred);
}

/** Lower-cased word tokens, used by the fuzzy aligner. */
export function tokens(s) {
  return normaliseText(s).toLowerCase().replace(/[^\p{L}\p{N}\s']/gu, ' ').split(/\s+/).filter(Boolean);
}

/** Convert a delivered or audited file to plain text. Markdown keeps footnotes as [^n]. */
export function fileToText(path) {
  const ext = extname(path).toLowerCase();
  if (ext === '.docx' || ext === '.odt' || ext === '.rtf') {
    // markdown-smart keeps curly quotes as written (UK single quotes stay unambiguous);
    // pandoc's backslash escapes (\[2015\] UKSC 67) are undone so citations match.
    const r = spawnSync('pandoc', [path, '-t', 'markdown-smart', '--wrap=none'], { encoding: 'utf8', maxBuffer: 64 << 20 });
    if (r.status !== 0) throw new Error(`pandoc failed on ${path}: ${r.stderr || r.error}`);
    return unescapeMarkdown(r.stdout);
  }
  if (ext === '.pdf') {
    const r = spawnSync('pdftotext', ['-enc', 'UTF-8', path, '-'], { encoding: 'utf8', maxBuffer: 64 << 20 });
    if (r.status !== 0) throw new Error(`pdftotext failed on ${path}: ${r.stderr || r.error}`);
    if (r.stdout.trim().length < 200) throw new Error(`${path} has no usable text layer; it needs OCR before it can be audited`);
    return r.stdout;
  }
  const text = readFileSync(path, 'utf8');
  if (ext === '.html' || ext === '.htm' || ext === '.xml') return stripMarkup(text);
  return text;
}

/** Undo pandoc's Markdown backslash escapes; footnote markers ([^1]) are never escaped. */
export function unescapeMarkdown(s) {
  return s.replace(/\\([\\`*_{}[\]()#+\-.!|<>~^$'"&@])/g, '$1');
}

export function stripMarkup(s) {
  return s
    .replace(/<(script|style)[\s\S]*?<\/\1>/gi, ' ')
    .replace(/<\/(p|div|li|h\d|tr|paragraph|blockQuote)>/gi, '\n\n')
    .replace(/<br\s*\/?>/gi, '\n')
    .replace(/<[^>]+>/g, ' ')
    .replace(/&nbsp;/g, ' ').replace(/&amp;/g, '&').replace(/&lt;/g, '<').replace(/&gt;/g, '>')
    .replace(/&quot;/g, '"').replace(/&#39;|&apos;/g, "'")
    .replace(/&#(\d+);/g, (_, n) => String.fromCodePoint(Number(n)))
    .replace(/[ \t]+/g, ' ')
    .replace(/\n\s*\n\s*(\n\s*)+/g, '\n\n');
}

// ------------------------------------------------------------ citations ----

const UK_NCN_COURTS = 'UKSC|UKPC|UKHL|UKUT|UKFTT|UKEAT|UKAIT|EAT|EWCA|EWHC|EWCOP|EWFC|EWMC|EWCC|CSIH|CSOH|HCJAC|SAC|NICA|NIQB|NICh|NIFam|NICty|NICC';
const UK_REPORTS = "AC|QB|KB|Ch|Fam|WLR|All ER(?: \\(Comm\\))?|Lloyd's Rep|BCLC|BCC|ICR|IRLR|EG|P & CR|Bus LR|CLC|BLR|Con LR|EMLR|FSR|RPC|Cr App R|HLR|Lloyd's Rep IR|PNLR|SC|SLT|NI";

/** A canonical key per authority, stable across body, footnotes and ibid chains. */
export function extractCitations(text, profile = 'uk') {
  const found = new Map();
  const add = (key, kind, index, extra = {}) => {
    const k = key.replace(/\s+/g, ' ').trim();
    if (!found.has(k)) found.set(k, { key: k, kind, occurrences: [], ...extra });
    found.get(k).occurrences.push(index);
  };
  if (profile === 'uk' || profile === 'generic') {
    const ncn = new RegExp(`\\[(\\d{4})\\]\\s+(${UK_NCN_COURTS})(?:\\s+(Civ|Crim))?\\s+(\\d+)(?:\\s+\\(([A-Za-z]+)\\))?`, 'g');
    for (const m of text.matchAll(ncn)) {
      const [, year, court, div, num, sub] = m;
      const key = `[${year}] ${court}${div ? ' ' + div : ''} ${num}${sub ? ` (${sub})` : ''}`;
      add(key, 'uk-ncn', m.index, { year, court, division: div || null, number: num, sub: sub || null, caseName: caseNameBefore(text, m.index) });
    }
    const rep = new RegExp(`[\\[(](\\d{4})[\\])]\\s+(?:(\\d+)\\s+)?(${UK_REPORTS})\\s+(\\d+)`, 'g');
    for (const m of text.matchAll(rep)) {
      const [, year, vol, series, page] = m;
      add(`[${year}] ${vol ? vol + ' ' : ''}${series} ${page}`, 'uk-report', m.index, { caseName: caseNameBefore(text, m.index) });
    }
    for (const leg of extractLegislation(text)) add(leg.key, leg.kind, leg.index, leg);
    for (const eu of extractEuLegislation(text)) add(eu.key, eu.kind, eu.index, eu);
  }
  if (profile === 'us') {
    const us = /\b(\d{1,4})\s+(U\.S\.|S\.\s?Ct\.|L\.\s?Ed\.(?:\s?2d)?|F\.(?:\s?(?:2d|3d|4th))?|F\.\s?Supp\.(?:\s?(?:2d|3d))?|F\.\s?App'x)\s+(\d{1,5})/g;
    for (const m of text.matchAll(us)) add(`${m[1]} ${m[2].replace(/\s+/g, ' ')} ${m[3]}`, 'us-reporter', m.index, { caseName: caseNameBefore(text, m.index) });
  }
  for (const m of text.matchAll(/\b10\.\d{4,9}\/[^\s"<>)\]]+[^\s"<>)\].,;]/g)) add(`doi:${m[0]}`, 'doi', m.index);
  if (profile === 'generic') for (const m of text.matchAll(/https?:\/\/[^\s"<>)\]]+[^\s"<>)\].,;]/g)) add(m[0], 'url', m.index);
  return [...found.values()];
}

/** Short names that stand for one EU act, so "Article 50 of the AI Act" resolves. */
export const EU_ALIASES = { 'AI Act': { celex: '32024R1689', label: 'Regulation (EU) 2024/1689' }, 'EU GDPR': { celex: '32016R0679', label: 'Regulation (EU) 2016/679' } };
const EU_TYPE = { Regulation: 'R', Directive: 'L', Decision: 'D' };

/** CELEX number for an EU act: sector 3, year, type letter, number padded to four. */
export function euCelex(type, year, num) {
  return `3${year}${EU_TYPE[type]}${String(num).padStart(4, '0')}`;
}

/**
 * EU legislation references: "Regulation (EU) 2024/1689" (year/number since
 * 2015), "Regulation (EC) No 1907/2006" (number/year before), "Directive
 * 95/46/EC", "Directive (EU) 2022/2555", and "Article 50 of the AI Act" or
 * "EU GDPR, art 28". An "Article N of" lead becomes the pinpoint; the key
 * names the article so each provision is delivered once.
 */
export function extractEuLegislation(text) {
  const out = [];
  const lead = (index) => {
    const m = text.slice(Math.max(0, index - 60), index).match(/\b(?:Article|Art\.?|art\.?)\s+(\d+[a-z]?)((?:\(\d+[a-z]?\))*(?:\([a-z]+\))?)\s+(?:of\s+)?(?:the\s+)?$/);
    return m ? { article: m[1], pinpoint: m[1] + (m[2] || '') } : null;
  };
  const push = (type, year, num, index, art, label) => {
    const celex = euCelex(type, year, num);
    out.push({ key: `${label}${art ? `, Article ${art.article}` : ''}`, kind: 'eu-legislation', index, celex, label, article: art?.article || null, pinpoint: art?.pinpoint || null });
  };
  const re = /\b(Regulation|Directive|Decision)\s+\((EU|EC|EEC|Euratom)\)\s+(No\.?\s+)?(\d{1,4})\/(\d{1,4})\b/g;
  for (const m of text.matchAll(re)) {
    const [, type, inst, no, a, b] = m;
    const [year, num] = no ? [b, a] : [a, b];
    if (!/^\d{4}$/.test(year)) continue;
    push(type, year, num, m.index, lead(m.index), `${type} (${inst}) ${no ? `No ${a}/${b}` : `${a}/${b}`}`);
  }
  for (const m of text.matchAll(/\bDirective\s+(\d{2}|\d{4})\/(\d{1,4})\/(EC|EEC|EU)\b/g)) {
    const y = m[1].length === 2 ? (Number(m[1]) > 50 ? `19${m[1]}` : `20${m[1]}`) : m[1];
    push('Directive', y, m[2], m.index, lead(m.index), `Directive ${m[1]}/${m[2]}/${m[3]}`);
  }
  const names = Object.keys(EU_ALIASES).join('|');
  const alias = (name, art, index) => {
    const a = EU_ALIASES[name];
    out.push({ key: `${a.label}, Article ${art.article}`, kind: 'eu-legislation', index, celex: a.celex, label: a.label, article: art.article, pinpoint: art.pinpoint });
  };
  for (const m of text.matchAll(new RegExp(`\\b(${names})\\b`, 'g'))) {
    const before = lead(m.index);
    const after = text.slice(m.index + m[0].length, m.index + m[0].length + 30).match(/^,?\s+(?:Article|Art\.?|art\.?)\s+(\d+[a-z]?)((?:\(\d+[a-z]?\))*(?:\([a-z]+\))?)/);
    if (before) alias(m[1], before, m.index);
    else if (after) alias(m[1], { article: after[1], pinpoint: after[1] + (after[2] || '') }, m.index);
  }
  return out;
}

/** The "X v Y" immediately before a citation, if there is one. */
export function caseNameBefore(text, index) {
  const window = text.slice(Math.max(0, index - 220), index).replace(/\*|_/g, '');
  const m = window.match(/((?:Re |R \(on the application of [^)]+\) )?[A-Z][\w.'&-]*(?:[ ,]+(?:[A-Z(][\w.'&()-]*|v|and|of|the|for|de|du|von|plc|Ltd|LLP|SA|AG|BV|Inc))*\s+v\.?\s+[A-Z][^[\]\n;]{1,120}?)\s*[,(\s]*$/);
  if (m) return m[1].replace(/[\s,]+$/, '').replace(/^.*?(?:in|see|See|cf\.?|Cf\.?|and|In)\s+(?=[A-Z][\w.'&-]*\b.*\sv\.?\s)/, '');
  const re = window.match(/\b(Re [A-Z][\w.'&() -]{1,80}?)\s*[,(\s]*$/);
  return re ? re[1].trim() : null;
}

/**
 * Legislation references: "section 2 of the Unfair Contract Terms Act 1977",
 * "s 2(1) of the X Act 1977", "the X Act 1977, s 2", "regulation 4 of the
 * Working Time Regulations 1998", "Article 28 UK GDPR". A bare Act mention
 * with no provision is kept too: Round 1 still checks that the Act exists.
 */
export function extractLegislation(text) {
  const out = [];
  // A title is capitalised words, lower-case connectors and parenthetical groups
  // ("Contracts (Rights of Third Parties) Act 1999"), with a comma allowed only
  // before another capitalised word ("Copyright, Designs and Patents Act 1988").
  const word = "[A-Z][A-Za-z'’\\-]*";
  const conn = '(?:and|of|for|to|in|on|the|&)';
  const paren = '\\([^()\\n]{1,80}\\)';
  const title = `(${word}(?:(?:\\s+|,\\s+(?=[A-Z]))(?:${word}|${conn}|${paren}))*\\s+(?:Act|Regulations|Order|Rules)\\s+\\d{4})`;
  const prov = '(s|ss|section|sections|reg|regs|regulation|regulations|art|arts|article|articles|para|paragraph|sch|schedule|r|rule)\\.?\\s*(\\d+[A-Z]*(?:\\(\\d+[A-Za-z]*\\))*)';
  // Sentence openers and signals that a capitalised-word run picks up in front of a title.
  const LEAD = /^(?:(?:See|Under|By|In|Also|Cf|Per|Section|Sections|Part|Parts|Schedule|Regulation|Regulations|Article|This|That|These|Its|Our|Their|Both|Whereas|Pursuant|Following|Since|As|Of|To|For|On|At|With|And|He|She|It|They|We|Following|Then|Thus|However|Moreover|Applying|Under|Note|Unlike|Like)\s+)+/;
  // "UK GDPR and the Data Protection Act 2018" is two instruments: keep the titled one.
  const clean = (t) => t.replace(LEAD, '').replace(/^the\s+/i, '').split(/\s+and\s+the\s+/).pop().trim();
  const provKind = (p) => /^(s|ss|section)/i.test(p) ? 'section' : /^reg/i.test(p) ? 'regulation' : /^art/i.test(p) ? 'article' : /^(sch|schedule)/i.test(p) ? 'schedule' : /^(para)/i.test(p) ? 'paragraph' : 'rule';
  const taken = [];
  const push = (index, end, rawTitle, p, n) => {
    const t = clean(rawTitle);
    const base = p && n ? (n.match(/^\d+[A-Z]*/) || [null])[0] : null;
    const key = base ? `${t}, ${provKind(p)} ${base}` : t;
    if (taken.some((x) => x.key === key && x.index === index)) return;
    taken.push({ index, end, key });
    out.push({ key, kind: 'uk-legislation', index, title: t, provisionType: base ? provKind(p) : null, provision: base, pinpoint: base ? n : null });
  };
  for (const m of text.matchAll(new RegExp(`\\b${prov}\\s+of\\s+(?:the\\s+)?${title}`, 'g'))) push(m.index, m.index + m[0].length, m[3], m[1], m[2]);
  for (const m of text.matchAll(new RegExp(`${title},?\\s+${prov}`, 'g'))) push(m.index, m.index + m[0].length, m[1], m[2], m[3]);
  for (const m of text.matchAll(new RegExp(title, 'g'))) {
    const end = m.index + m[0].length;
    if (!taken.some((x) => x.end >= end - 1 && x.index <= m.index + m[0].length)) push(m.index, end, m[1], null, '');
  }
  for (const m of text.matchAll(/\b(art(?:icle)?s?\.?)\s*(\d+[A-Z]*(?:\(\d+[a-z]*\))*)\s+(?:of\s+(?:the\s+)?)?(UK GDPR)/gi)) push(m.index, m.index + m[0].length, m[3], 'article', m[2]);
  return out.sort((a, b) => a.index - b.index);
}

// --------------------------------------------------------------- quotes ----

/**
 * Quotations of at least `minWords` words: double-quoted, single-quoted (the
 * usual UK form; the opening ‘ is unambiguous, and a closing apostrophe taken
 * too early only shortens the quote to a prefix that still matches) and
 * block quotes. Each carries its offset so it can be attributed.
 */
export function extractQuotations(raw, minWords = 6) {
  const out = [];
  const seen = new Set();
  const push = (body, index, end, form) => {
    const q = normaliseText(body).replace(/^[\s,;:]+|[\s,;:]+$/g, '');
    if (q.split(/\s+/).length < minWords) return;
    const k = `${index}|${q}`;
    if (seen.has(k)) return;
    seen.add(k);
    out.push({ text: q, index, end, form });
  };
  for (const m of raw.matchAll(/[“"]([^”"\n]{2,1500})[”"]/g)) push(m[1], m.index, m.index + m[0].length, 'double');
  for (const m of raw.matchAll(/(?<![\p{L}\p{N}])[‘']([^\n]{2,1500}?)[’'](?![\p{L}\p{N}])/gu)) {
    if (m[1].includes('“') || m[1].includes('"')) continue;
    push(m[1], m.index, m.index + m[0].length, 'single');
  }
  let offset = 0;
  for (const para of raw.split(/(\n\s*\n)/)) {
    if (/^\s*>/.test(para)) push(para.replace(/^\s*>\s?/gm, ' '), offset, offset + para.length, 'block');
    offset += para.length;
  }
  return out.sort((a, b) => a.index - b.index);
}

/** Footnote definitions in pandoc markdown: `[^n]: text`. */
export function footnotes(raw) {
  const notes = new Map();
  for (const m of raw.matchAll(/^\[\^([^\]]+)\]:\s*([\s\S]*?)(?=^\[\^[^\]]+\]:|(?![\s\S]))/gm)) notes.set(m[1], { text: m[2], index: m.index });
  return notes;
}

/**
 * Attribute each quotation to an authority. Order of preference: a footnote
 * reference straight after the quote; the first citation after it in the same
 * paragraph (the usual UK cite-after-quote order); the last citation before it
 * in the same paragraph; an ibid/Id. chain back to the last attributed authority.
 */
export function attributeQuotes(raw, quotes, citations) {
  const notes = footnotes(raw);
  const occ = citations.flatMap((c) => c.occurrences.map((i) => ({ key: c.key, kind: c.kind, index: i }))).sort((a, b) => a.index - b.index);
  const paraBounds = (i) => {
    const start = raw.lastIndexOf('\n\n', i) + 1;
    const endRaw = raw.indexOf('\n\n', i);
    return [start, endRaw === -1 ? raw.length : endRaw];
  };
  let last = null;
  return quotes.map((q, n) => {
    const id = `Q${String(n + 1).padStart(3, '0')}`;
    const qEnd = q.end ?? q.index + q.text.length;
    const fn = raw.slice(qEnd - 1, qEnd + 12).match(/^[”"’']?\s*[,.;:]?\s*\[\^([^\]]+)\]/);
    let key = null; let how = null; let pinpoint = null;
    if (fn && notes.has(fn[1])) {
      const note = notes.get(fn[1]);
      const inNote = occ.filter((o) => o.index >= note.index && o.index < note.index + note.text.length + 10);
      if (inNote.length) { key = inNote[0].key; how = `footnote ${fn[1]}`; pinpoint = pinpointNear(raw, inNote[0].index); }
      else if (/\b(ibid|id\.)/i.test(note.text) && last) { key = last; how = `footnote ${fn[1]} (ibid)`; }
    }
    if (!key) {
      const [s, e] = paraBounds(q.index);
      const nextIn = occ.find((o) => o.index >= qEnd && o.index < e);
      const prevIn = [...occ].reverse().find((o) => o.index < q.index && o.index >= s);
      const tail = raw.slice(qEnd, e);
      if (nextIn) { key = nextIn.key; how = 'citation after quote'; pinpoint = pinpointNear(raw, nextIn.index); }
      else if (/^\W{0,6}(ibid|id\.)/i.test(tail) && last) { key = last; how = 'ibid'; pinpoint = pinpointNear(raw, qEnd); }
      else if (prevIn) { key = prevIn.key; how = 'citation before quote'; pinpoint = pinpointNear(raw, prevIn.index); }
    }
    if (key) last = key;
    return { id, ...q, key, how, pinpoint };
  });
}

/** "at [45]", "at para 45", "at p 123", "[45]-[47]" just after a citation. */
export function pinpointNear(raw, index) {
  const s = raw.slice(index, index + 120);
  const m = s.match(/\bat\s+(?:\[(\d+)\](?:\s*[-–]\s*\[(\d+)\])?|paras?\.?\s*(\d+)(?:\s*[-–]\s*(\d+))?|pp?\.?\s*(\d+)(?:\s*[-–]\s*(\d+))?)/);
  if (!m) return null;
  if (m[1] || m[3]) return { type: 'paragraph', from: Number(m[1] || m[3]), to: Number(m[2] || m[4] || m[1] || m[3]) };
  return { type: 'page', from: Number(m[5]), to: Number(m[6] || m[5]) };
}

// -------------------------------------------------------------- matching ----

const HEDGES = new Set(['not', 'no', 'never', 'only', 'may', 'might', 'could', 'generally', 'usually', 'ordinarily', 'normally', 'arguably', 'unless', 'save', 'except', 'subject', 'prima', 'facie', 'perhaps', 'possibly', 'probably', 'rarely', 'seldom', 'some', 'often', 'necessarily', 'without']);

/** Split a quotation on ellipses and bracketed alterations; each piece must match in order. */
export function segmentsOf(quote) {
  return quote
    .split(/\s*(?:\.\s?\.\s?\.|…)\s*|\s*\[[^\]]*\]\s*/)
    .map((s) => s.trim().replace(/^[,;:.\s]+|[,;:\s]+$/g, ''))
    .filter((s) => s.split(/\s+/).length >= 3);
}

/** Exact, in-order match of every segment; `marked` when the quote carried ellipses or brackets. */
export function exactMatch(quote, sourceNorm) {
  const q = normaliseText(quote);
  if (sourceNorm.includes(q)) return { ok: true, marked: false, at: sourceNorm.indexOf(q) };
  if (!/\.\s?\.\s?\.|…|\[[^\]]*\]/.test(q)) return { ok: false };
  const segs = segmentsOf(q);
  if (!segs.length) return { ok: false };
  let from = 0; let first = -1;
  for (const seg of segs) {
    const at = sourceNorm.indexOf(seg, from);
    if (at === -1) return { ok: false };
    if (first === -1) first = at;
    from = at + seg.length;
  }
  return { ok: true, marked: true, at: first };
}

/**
 * Best semi-global token alignment of the quote inside the source: the quote
 * is aligned end to end, the source window is free. Candidates are anchored on
 * the quote's rarest tokens so the cost stays proportional to the quote, not
 * the source. Returns the similarity (1 - edits/quoteLength) and the diff.
 */
export function fuzzyMatch(quote, sourceTokens, sourceIndex = null) {
  const q = tokens(quote.replace(/\.\s?\.\s?\.|…|\[[^\]]*\]/g, ' '));
  if (!q.length || !sourceTokens.length) return { score: 0 };
  const index = sourceIndex || indexTokens(sourceTokens);
  const ranked = [...new Set(q)].sort((a, b) => (index.get(a)?.length || 0) - (index.get(b)?.length || 0));
  const starts = new Set();
  for (const t of ranked.slice(0, 4)) {
    for (const p of (index.get(t) || []).slice(0, 60)) {
      const qi = q.indexOf(t);
      starts.add(Math.max(0, p - qi - Math.ceil(q.length * 0.3)));
    }
  }
  let best = { score: 0 };
  for (const s of starts) {
    const win = sourceTokens.slice(s, s + Math.ceil(q.length * 1.6) + 4);
    const a = align(q, win);
    if (a.score > best.score) best = { ...a, start: s + a.start };
    if (best.score === 1) break;
  }
  return best;
}

export function indexTokens(toks) {
  const m = new Map();
  toks.forEach((t, i) => { if (!m.has(t)) m.set(t, []); m.get(t).push(i); });
  return m;
}

function align(q, w) {
  const n = q.length; const m = w.length;
  const D = Array.from({ length: n + 1 }, () => new Int32Array(m + 1));
  for (let i = 1; i <= n; i++) D[i][0] = i;
  for (let i = 1; i <= n; i++) {
    for (let j = 1; j <= m; j++) {
      const sub = D[i - 1][j - 1] + (q[i - 1] === w[j - 1] ? 0 : 1);
      D[i][j] = Math.min(sub, D[i - 1][j] + 1, D[i][j - 1] + 1);
    }
  }
  let endJ = 0;
  for (let j = 1; j <= m; j++) if (D[n][j] < D[n][endJ]) endJ = j;
  const deleted = []; const inserted = [];
  let i = n; let j = endJ;
  while (i > 0) {
    if (j > 0 && D[i][j] === D[i - 1][j - 1] + (q[i - 1] === w[j - 1] ? 0 : 1)) {
      if (q[i - 1] !== w[j - 1]) { deleted.unshift(w[j - 1]); inserted.unshift(q[i - 1]); }
      i--; j--;
    } else if (D[i][j] === D[i - 1][j] + 1) { inserted.unshift(q[i - 1]); i--; }
    else if (j > 0) { deleted.unshift(w[j - 1]); j--; }
    else { inserted.unshift(q[i - 1]); i--; }
  }
  return { score: 1 - D[n][endJ] / n, start: j, end: endJ, deleted, inserted };
}

/**
 * Classify one attributed quotation.
 * Tier 1: source missing, or the quote appears nowhere in source or corpus.
 * Tier 2: an unmarked or misleading alteration (hedge words removed are called out).
 * Tier 3: proofing noise, or a real quote attributed to the wrong authority.
 */
export function classify(quote, source, corpus, { near = 0.97, altered = 0.75 } = {}) {
  if (!quote.key) return { status: 'unattributed', tier: null, note: 'no citation could be tied to this quotation; check by hand or leave out of scope' };
  if (!source) return { status: 'source-missing', tier: 1, note: 'authority not delivered: fabricated or unverifiable until a source is supplied' };
  const ex = exactMatch(quote.text, source.norm);
  if (ex.ok) return { status: ex.marked ? 'verbatim-marked' : 'verbatim', tier: 0, note: ex.marked ? 'matches in order across marked ellipses or brackets' : '' };
  const fz = fuzzyMatch(quote.text, source.toks, source.index);
  if (fz.score >= near) return { status: 'near-verbatim', tier: 3, score: fz.score, deleted: fz.deleted, inserted: fz.inserted, note: 'proofing difference only' };
  if (fz.score >= altered) {
    const hedges = fz.deleted.filter((t) => HEDGES.has(t));
    return { status: 'altered', tier: 2, score: fz.score, deleted: fz.deleted, inserted: fz.inserted, hedgesRemoved: hedges, note: hedges.length ? `unmarked alteration; removed qualifier(s): ${hedges.join(', ')}` : 'unmarked alteration' };
  }
  for (const other of corpus) {
    if (other.key === source.key) continue;
    if (exactMatch(quote.text, other.norm).ok || fuzzyMatch(quote.text, other.toks, other.index).score >= near) {
      return { status: 'misattributed', tier: 3, score: fz.score, foundIn: other.key, note: `real quotation, but it is in ${other.key}, not the cited authority` };
    }
  }
  return { status: 'not-found', tier: 1, score: fz.score, note: 'appears nowhere in the cited source or the delivered corpus' };
}

// ------------------------------------------------------------- existence ----

/** Does the delivered source's own title carry the cited case name? Token overlap on party names. */
export function nameMatches(cited, delivered) {
  if (!cited || !delivered) return null;
  const sig = (s) => new Set(tokens(s).filter((t) => t.length > 2 && !['the', 'and', 'ltd', 'plc', 'llp', 'limited', 'others', 'another', 'application', 'council', 'secretary', 'state'].includes(t)));
  const a = sig(cited); const b = sig(delivered);
  if (!a.size) return null;
  let hit = 0;
  for (const t of a) if (b.has(t)) hit++;
  return hit / a.size >= 0.5;
}

/** Paragraph count of a delivered judgment, from its [n] markers. */
export function paragraphCount(text) {
  // "[2015] UKSC 67" in a judgment's header is a citation, not paragraph 2015:
  // a bracketed number followed by a court code is skipped.
  let max = 0;
  for (const m of text.matchAll(/^\s*(?:\[(\d{1,4})\](?!\s+[A-Z]{2,})|(\d{1,4})\.)\s/gm)) max = Math.max(max, Number(m[1] || m[2]));
  return max;
}

// ----------------------------------------------------------------- state ----

const paths = (matter) => ({
  matter: resolve(matter),
  sources: join(resolve(matter), 'sources'),
  work: join(resolve(matter), 'work'),
  text: join(resolve(matter), 'work', 'text'),
  doc: join(resolve(matter), 'work', 'document.txt'),
  citations: join(resolve(matter), 'work', 'citations.json'),
  quotes: join(resolve(matter), 'work', 'quotes.json'),
  manifest: join(resolve(matter), 'work', 'manifest.json'),
  findings: join(resolve(matter), 'work', 'findings.json'),
  rulings: join(resolve(matter), 'work', 'rulings.jsonl'),
  pull: join(resolve(matter), 'pull-list.txt'),
});

const readJson = (p, d) => (existsSync(p) ? JSON.parse(readFileSync(p, 'utf8')) : d);
const writeJson = (p, v) => writeFileSync(p, JSON.stringify(v, null, 2) + '\n');

export function loadManifest(matter) { return readJson(paths(matter).manifest, { profile: 'uk', entries: {} }); }

function loadCorpus(matter) {
  const P = paths(matter);
  const manifest = loadManifest(matter);
  const corpus = [];
  for (const [key, e] of Object.entries(manifest.entries)) {
    if (!e.file) continue;
    const textPath = join(P.text, basename(e.file) + '.txt');
    if (!existsSync(textPath)) continue;
    const raw = readFileSync(textPath, 'utf8');
    const toks = tokens(raw);
    corpus.push({ key, entry: e, raw, norm: normaliseSource(raw), toks, index: indexTokens(toks) });
  }
  return corpus;
}

function readRulings(matter) {
  const p = paths(matter).rulings;
  if (!existsSync(p)) return new Map();
  const m = new Map();
  for (const line of readFileSync(p, 'utf8').split('\n').filter(Boolean)) { const r = JSON.parse(line); m.set(r.id, r); }
  return m;
}

// -------------------------------------------------------------- commands ----

export function cmdInit(matter, { document }) {
  if (!document || !existsSync(document)) throw new Error('init needs --document <existing file>');
  const P = paths(matter);
  for (const d of [P.matter, P.sources, P.work, P.text]) mkdirSync(d, { recursive: true });
  const dest = join(P.matter, 'document' + extname(document).toLowerCase());
  copyFileSync(document, dest);
  writeFileSync(P.doc, fileToText(dest));
  return { matter: P.matter, document: dest, text: P.doc };
}

export function cmdExtract(matter, { profile = 'uk' } = {}) {
  const P = paths(matter);
  if (!existsSync(P.doc)) throw new Error('run init first');
  const raw = readFileSync(P.doc, 'utf8');
  const citations = extractCitations(raw, profile);
  const quotes = attributeQuotes(raw, extractQuotations(raw), citations);
  writeJson(P.citations, { profile, citations });
  writeJson(P.quotes, quotes);
  const manifest = loadManifest(matter);
  manifest.profile = profile;
  for (const c of citations) if (!manifest.entries[c.key]) manifest.entries[c.key] = { kind: c.kind, file: null };
  writeJson(P.manifest, manifest);
  // Bare keys, one per line: full citation forms break bulk-retrieval parsers.
  const pull = citations.map((c) => c.key).join('\n') + '\n';
  writeFileSync(P.pull, pull);
  return { citations: citations.length, quotes: quotes.length, unattributed: quotes.filter((q) => !q.key).length, pullList: P.pull };
}

/**
 * Convert every delivered source to text and count-check against the pull
 * list. A file whose name contains a citation's slug is mapped automatically;
 * anything else is mapped by editing work/manifest.json. A silent retrieval
 * miss has to surface here, not in Round 2.
 */
export function cmdDeliver(matter) {
  const P = paths(matter);
  const manifest = loadManifest(matter);
  const files = existsSync(P.sources) ? readdirSync(P.sources).filter((f) => !f.startsWith('.')) : [];
  // A file maps to a citation when every word of the citation key appears in
  // its name, in any order: uksc-2015-67.txt carries [2015] UKSC 67.
  const parts = (s) => new Set(s.toLowerCase().replace(/\.[a-z0-9]+$/, '').split(/[^a-z0-9]+/).filter(Boolean));
  for (const f of files) {
    const out = join(P.text, f + '.txt');
    if (!existsSync(out)) writeFileSync(out, fileToText(join(P.sources, f)));
    const fp = parts(f);
    for (const [key, e] of Object.entries(manifest.entries)) {
      const kp = [...parts(key)];
      if (!e.file && kp.length && kp.every((w) => fp.has(w))) e.file = f;
    }
  }
  writeJson(P.manifest, manifest);
  const claimed = new Set(Object.values(manifest.entries).map((e) => e.file).filter(Boolean));
  const missing = Object.entries(manifest.entries).filter(([, e]) => !e.file || !files.includes(e.file)).map(([k]) => k);
  const unclaimed = files.filter((f) => !claimed.has(f));
  return { requested: Object.keys(manifest.entries).length, delivered: files.length, missing, unclaimed };
}

/** Round 1 (existence + pinpoint range) and Round 2 (quotations) findings. */
export function cmdMatch(matter, opts = {}) {
  const P = paths(matter);
  const { citations } = readJson(P.citations, { citations: [] });
  const quotes = readJson(P.quotes, []);
  const manifest = loadManifest(matter);
  const corpus = loadCorpus(matter);
  const byKey = new Map(corpus.map((c) => [c.key, c]));

  const existence = citations.map((c, n) => {
    const id = `E${String(n + 1).padStart(3, '0')}`;
    const src = byKey.get(c.key);
    const e = manifest.entries[c.key] || {};
    if (!src) return { id, key: c.key, status: 'not-delivered', tier: 1, citedName: c.caseName || c.title || null, note: e.note || 'no source delivered for this authority' };
    const deliveredTitle = e.title || null;
    // An EU act is named by its number: the delivered title must carry it.
    const nm = c.kind === 'uk-legislation' ? nameMatches(c.title, deliveredTitle)
      : c.kind === 'eu-legislation' ? (deliveredTitle ? deliveredTitle.includes(c.label.split(' ').pop()) : null)
        : nameMatches(c.caseName, deliveredTitle);
    const extra = { extent: e.extent || null, unappliedEffects: e.unappliedEffects || [], currencyNote: e.currencyNote || null };
    if (nm === false) return { id, key: c.key, status: 'name-mismatch', tier: 1, citedName: c.caseName || c.title, deliveredTitle, note: 'the authority at this citation is not the one named', ...extra };
    const flags = [];
    if (extra.unappliedEffects.length) flags.push(`${extra.unappliedEffects.length} amendment(s) not yet applied to the published text`);
    if (e.extentWarning) flags.push(e.extentWarning);
    return { id, key: c.key, status: flags.length ? 'exists-with-flags' : 'exists', tier: flags.length ? 2 : 0, citedName: c.caseName || c.title || null, deliveredTitle, note: flags.join('; '), ...extra };
  });

  const pinpoints = [];
  quotes.forEach((q) => {
    if (!q.key || !q.pinpoint || q.pinpoint.type !== 'paragraph') return;
    const src = byKey.get(q.key);
    if (!src) return;
    const max = paragraphCount(src.raw);
    if (max && q.pinpoint.to > max) pinpoints.push({ id: `P${q.id.slice(1)}`, quote: q.id, key: q.key, status: 'pinpoint-out-of-range', tier: 2, note: `cited at [${q.pinpoint.from}]${q.pinpoint.to !== q.pinpoint.from ? `-[${q.pinpoint.to}]` : ''} but the judgment has ${max} paragraphs` });
  });

  const quoteFindings = quotes.map((q) => ({ id: q.id, key: q.key, how: q.how, quote: q.text, pinpoint: q.pinpoint, ...classify(q, byKey.get(q.key), corpus, opts) }));
  const findings = { generated: new Date().toISOString(), existence, pinpoints, quotes: quoteFindings };
  writeJson(P.findings, findings);
  const count = (arr, t) => arr.filter((f) => f.tier === t).length;
  return {
    existence: { total: existence.length, tier1: count(existence, 1), flagged: count(existence, 2) },
    quotes: { total: quoteFindings.length, tier1: count(quoteFindings, 1), tier2: count(quoteFindings, 2), tier3: count(quoteFindings, 3), unattributed: quoteFindings.filter((f) => f.status === 'unattributed').length },
    pinpoints: pinpoints.length,
  };
}

export function cmdRule(matter, id, ruling, { principle = '' } = {}) {
  if (!['flag', 'research', 'pass'].includes(ruling)) throw new Error('ruling must be flag, research or pass (there is no grey option)');
  const P = paths(matter);
  const f = readJson(P.findings, null);
  if (!f) throw new Error('run match first');
  const all = [...f.existence, ...f.pinpoints, ...f.quotes, ...(f.characterisations || [])];
  if (!all.some((x) => x.id === id)) throw new Error(`no finding ${id}`);
  const rec = { id, ruling, principle, at: new Date().toISOString() };
  appendFileSync(P.rulings, JSON.stringify(rec) + '\n');
  return rec;
}

/**
 * Round 3 queue: characterisations ("held that", "see", "cf.") with their
 * authority and pinpoint, for the judgment rounds. Court-year parentheticals
 * are skipped. The script only assembles the queue; it never rules.
 */
export function characterisations(raw, citations) {
  const occ = citations.flatMap((c) => c.occurrences.map((i) => ({ key: c.key, index: i }))).sort((a, b) => a.index - b.index);
  const out = [];
  const signal = /\b(held that|holding that|decided that|found that|established that|confirmed that|the court (?:held|said|found)|see(?:,? e\.g\.,?| also| generally)?|cf\.?|contra|but see|approved in|applied in|followed in|distinguished in)\b/gi;
  // Split after a full stop or semicolon, but not after "Cf.", "e.g.", "v.", "s." and the like.
  const splitter = /(?<!\b(?:[Cc]f|e\.g|i\.e|v|vs|paras?|pp?|ss?|arts?|No|regs?|Sch|Ltd|Co)\.)(?<=[.;])\s+(?=[A-Z(])/;
  for (const s of raw.split(splitter)) {
    const sig = s.match(signal);
    if (!sig) continue;
    const start = raw.indexOf(s);
    const cites = occ.filter((o) => o.index >= start && o.index < start + s.length);
    if (!cites.length) continue;
    out.push({ signal: sig[0].toLowerCase(), text: normaliseText(s).slice(0, 600), keys: [...new Set(cites.map((c) => c.key))], weight: /held|holding|decided|established|confirmed|court/.test(sig[0].toLowerCase()) ? 'strong' : /cf|contra|but see/.test(sig[0].toLowerCase()) ? 'weak' : 'support' });
  }
  return out.map((c, n) => ({ id: `C${String(n + 1).padStart(3, '0')}`, ...c }));
}

const TIER_LABEL = { 1: 'RED', 2: 'AMBER', 3: 'AMBER', 0: 'pass', null: 'n/a' };

/**
 * Regenerate the deliverable from the working files on disk, never from chat
 * recall. Every version is a new file named for its round and scope. The
 * handoff check: every row traces to a finding id and section counts match.
 */
export function cmdReport(matter, { round, scope = 'full' }) {
  const P = paths(matter);
  const r = Number(round);
  if (![1, 2, 3].includes(r)) throw new Error('report needs --round 1|2|3');
  const f = readJson(P.findings, null);
  if (!f) throw new Error('run match first');
  const rulings = readRulings(matter);
  if (r === 3 && !f.characterisations) {
    const raw = readFileSync(P.doc, 'utf8');
    f.characterisations = characterisations(raw, readJson(P.citations, { citations: [] }).citations);
    writeJson(P.findings, f);
  }
  const order = (t) => (t === 1 ? 0 : t === 2 ? 1 : t === 3 ? 2 : t === 0 ? 4 : 3);
  const sorted = (rows) => [...rows].sort((a, b) => order(a.tier) - order(b.tier));
  const esc = (s) => String(s ?? '').replace(/\|/g, '\\|').replace(/\n/g, ' ');
  const ruling = (id) => (rulings.has(id) ? `${rulings.get(id).ruling}${rulings.get(id).principle ? ` — ${rulings.get(id).principle}` : ''}` : '');
  const lines = [];
  const rows = [];
  lines.push(`# Citation audit — ${basename(P.matter)}`, '', `Round ${r} of 3 · scope: ${scope} · generated ${new Date().toISOString()} from \`work/findings.json\` (${f.generated})`, '');
  lines.push('Severity: **RED** fabricated, missing or unverifiable · **AMBER** alteration, flag or proofing note · pass. Rows are sorted by severity.', '');
  lines.push('## Round 1 — Existence', '', '| Id | Sev | Authority | Cited as | Delivered as | Finding | Ruling |', '|---|---|---|---|---|---|---|');
  for (const e of sorted(f.existence)) { lines.push(`| ${e.id} | ${TIER_LABEL[e.tier]} | ${esc(e.key)} | ${esc(e.citedName)} | ${esc(e.deliveredTitle)} | ${esc(e.status + (e.note ? ': ' + e.note : ''))} | ${esc(ruling(e.id))} |`); rows.push(e.id); }
  if (r >= 2) {
    lines.push('', '## Round 2 — Quotations', '', '| Id | Sev | Authority | Quotation | Finding | Ruling |', '|---|---|---|---|---|---|');
    for (const q of sorted(f.quotes)) {
      const diff = q.deleted?.length || q.inserted?.length ? ` (source: “${(q.deleted || []).join(' ')}” / quoted: “${(q.inserted || []).join(' ')}”)` : '';
      lines.push(`| ${q.id} | ${TIER_LABEL[q.tier]} | ${esc(q.key)} | ${esc(q.quote.slice(0, 160))}${q.quote.length > 160 ? '…' : ''} | ${esc(q.status + (q.note ? ': ' + q.note : '') + diff)} | ${esc(ruling(q.id))} |`);
      rows.push(q.id);
    }
    if (f.pinpoints.length) {
      lines.push('', '### Pinpoints', '', '| Id | Sev | Authority | Finding | Ruling |', '|---|---|---|---|---|');
      for (const p of f.pinpoints) { lines.push(`| ${p.id} | ${TIER_LABEL[p.tier]} | ${esc(p.key)} | ${esc(p.note)} | ${esc(ruling(p.id))} |`); rows.push(p.id); }
    }
  }
  if (r >= 3) {
    lines.push('', '## Round 3 — Characterisations (judgment queue)', '', 'No recommendations: each row is the filed text and its authority. Rulings are Flag, Research or Pass.', '', '| Id | Weight | Signal | Authority | As filed | Ruling |', '|---|---|---|---|---|---|');
    for (const c of f.characterisations) { lines.push(`| ${c.id} | ${c.weight} | ${esc(c.signal)} | ${esc(c.keys.join('; '))} | ${esc(c.text.slice(0, 220))} | ${esc(ruling(c.id))} |`); rows.push(c.id); }
  }
  const counted = f.existence.length + (r >= 2 ? f.quotes.length + f.pinpoints.length : 0) + (r >= 3 ? f.characterisations.length : 0);
  if (counted !== rows.length) throw new Error(`handoff check failed: ${rows.length} rows written, ${counted} findings on disk`);
  const allIds = new Set([...f.existence, ...f.pinpoints, ...f.quotes, ...(f.characterisations || [])].map((x) => x.id));
  for (const id of rows) if (!allIds.has(id)) throw new Error(`handoff check failed: row ${id} has no working-file entry`);
  lines.push('', `---`, `${rows.length} rows, each traced to a finding in work/findings.json; ${rulings.size} ruling(s) from work/rulings.jsonl.`, '');
  const stem = `audit-r${r}-${scope.replace(/[^a-z0-9-]+/gi, '-')}`;
  let k = 1;
  while (existsSync(join(P.matter, `${stem}-v${k}.md`))) k++;
  const out = join(P.matter, `${stem}-v${k}.md`);
  writeFileSync(out, lines.join('\n'));
  return { report: out, rows: rows.length, red: [...f.existence, ...f.quotes].filter((x) => x.tier === 1).length };
}

// ------------------------------------------------------------------- CLI ----

export function parseArgs(argv) {
  const pos = []; const opts = {};
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a.startsWith('--')) { const k = a.slice(2); const v = argv[i + 1] && !argv[i + 1].startsWith('--') ? argv[++i] : true; opts[k] = v; }
    else pos.push(a);
  }
  return { pos, opts };
}

const USAGE = `usage: citation-audit.mjs <command> <matter> [options]
  init    <matter> --document <file>
  extract <matter> [--profile uk|us|generic]
  deliver <matter>
  match   <matter> [--near 0.97] [--altered 0.75]
  rule    <matter> <findingId> flag|research|pass [--principle "..."]
  report  <matter> --round 1|2|3 [--scope <label>]`;

export function main(argv = process.argv.slice(2), io = console) {
  const { pos, opts } = parseArgs(argv);
  const [cmd, matter, ...rest] = pos;
  if (!cmd || !matter) { io.error(USAGE); return EXIT_USAGE; }
  try {
    let out;
    if (cmd === 'init') out = cmdInit(matter, opts);
    else if (cmd === 'extract') out = cmdExtract(matter, opts);
    else if (cmd === 'deliver') { out = cmdDeliver(matter); io.log(JSON.stringify(out, null, 2)); return out.missing.length ? EXIT_FINDINGS : EXIT_OK; }
    else if (cmd === 'match') { out = cmdMatch(matter, { near: Number(opts.near || 0.97), altered: Number(opts.altered || 0.75) }); io.log(JSON.stringify(out, null, 2)); return out.existence.tier1 + out.quotes.tier1 + out.quotes.tier2 ? EXIT_FINDINGS : EXIT_OK; }
    else if (cmd === 'rule') out = cmdRule(matter, rest[0], rest[1], opts);
    else if (cmd === 'report') out = cmdReport(matter, opts);
    else { io.error(USAGE); return EXIT_USAGE; }
    io.log(JSON.stringify(out, null, 2));
    return EXIT_OK;
  } catch (e) {
    io.error(`citation-audit: ${e.message}`);
    return EXIT_USAGE;
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) process.exit(main());
