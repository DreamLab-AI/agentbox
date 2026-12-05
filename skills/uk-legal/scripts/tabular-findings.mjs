#!/usr/bin/env node
// tabular-findings — hold a tabular (many-document) review to its documents.
//
// A tabular review has one row per document and one cell per column. It is
// only usable if every quote a cell relies on is really in THAT document (not
// a neighbouring one), every column is answered for every row, "not found"
// cells claim nothing, and answers fit the column's format. This runs on the
// JSON a review produces (see ../references/tabular-review.md).
//
//   node tabular-findings.mjs <documents-dir> <review.json> [--columns <columns.yaml>]
//
// Exit 0: clean. Exit 1: violations (listed). Exit 2: usage or unreadable input.

import { readFileSync, readdirSync, existsSync } from 'node:fs';
import { resolve, join, basename } from 'node:path';
import { fileURLToPath } from 'node:url';
import { fileToText, normaliseSource, exactMatch } from '../../citation-audit/scripts/citation-audit.mjs';

export const FORMATS = ['text', 'date', 'monetary_amount', 'percentage', 'bulleted_list', 'yes_no', 'tag'];
const NOT_FOUND = /^\s*(not found|n\/a)?\s*\.?\s*$/i;

/**
 * Read the column names, formats and tags from a columns YAML file in the
 * shape of references/columns/*.yaml. Only the keys the gate needs are read;
 * prompts are ignored. No YAML dependency: the files are a flat list.
 */
export function parseColumns(yamlText) {
  const cols = [];
  let cur = null; let inTags = false;
  const unq = (s) => s.trim().replace(/^["']|["']$/g, '');
  for (const raw of yamlText.split('\n')) {
    const line = raw.replace(/\s+#.*$/, '');
    let m;
    if ((m = line.match(/^\s*-\s+index:\s*(\d+)/))) { cur = { index: Number(m[1]), tags: null }; cols.push(cur); inTags = false; continue; }
    if (!cur) continue;
    if ((m = line.match(/^\s+name:\s*(.+)$/))) { cur.name = unq(m[1]); inTags = false; } else if ((m = line.match(/^\s+format:\s*(.+)$/))) { cur.format = unq(m[1]); inTags = false; } else if ((m = line.match(/^\s+tags:\s*\[(.*)\]\s*$/))) { cur.tags = m[1].split(',').map(unq).filter(Boolean); inTags = false; } else if (/^\s+tags:\s*$/.test(line)) { cur.tags = []; inTags = true; } else if (inTags && (m = line.match(/^\s+-\s+(.+)$/))) cur.tags.push(unq(m[1]));
    else if (/^\s+[a-z_]+:/.test(line)) inTags = false;
  }
  return cols;
}

function formatProblem(col, answer) {
  const a = (answer || '').trim();
  switch (col.format) {
    case 'yes_no': return /^(yes|no)\b/i.test(a) ? null : 'a yes_no answer must start with Yes or No';
    case 'date': return /\b\d{4}\b/.test(a) || /\b\d{1,2}[/.-]\d{1,2}[/.-]\d{2,4}\b/.test(a) ? null : 'a date answer carries no date';
    case 'monetary_amount': return /\d/.test(a) ? null : 'a monetary_amount answer carries no figure';
    case 'percentage': return /\d\s*(%|per\s*cent)/i.test(a) ? null : 'a percentage answer carries no percentage';
    case 'tag': return col.tags?.includes(a) ? null : `a tag answer must be one of: ${(col.tags || []).join(', ')}`;
    default: return null;
  }
}

/**
 * Validate a review against its documents. `docs` maps a document name (as
 * the rows name it) to its normalised text. Returns violations, empty when clean.
 */
export function validateTabular(docs, review, { columns: expected = null } = {}) {
  const v = [];
  if (!review || !Array.isArray(review.columns) || !review.columns.length) return ['columns must be a non-empty array under "columns"'];
  if (!Array.isArray(review.rows) || !review.rows.length) return ['rows must be a non-empty array under "rows"'];
  const cols = review.columns;
  const names = cols.map((c) => c.name);
  const dup = names.filter((n, i) => names.indexOf(n) !== i);
  if (dup.length) v.push(`duplicate column name(s): ${[...new Set(dup)].join(', ')}`);
  for (const c of cols) if (!FORMATS.includes(c.format)) v.push(`column "${c.name}": format "${c.format}" is not one of ${FORMATS.join(', ')}`);
  if (expected) {
    const want = expected.map((c) => c.name);
    const missing = want.filter((n) => !names.includes(n));
    const extra = names.filter((n) => !want.includes(n));
    if (missing.length) v.push(`column set: missing ${missing.map((n) => `"${n}"`).join(', ')}`);
    if (extra.length) v.push(`column set: not in the column file ${extra.map((n) => `"${n}"`).join(', ')}`);
    if (!missing.length && !extra.length && want.join('\u0000') !== names.join('\u0000')) v.push(`column set: order differs from the column file (${want.join(' | ')})`);
    for (const e of expected) {
      const c = cols.find((x) => x.name === e.name);
      if (c && e.format && c.format !== e.format) v.push(`column "${e.name}": format "${c.format}" differs from the column file's "${e.format}"`);
      if (c && e.tags && !c.tags) c.tags = e.tags;
    }
  }
  const seen = new Set();
  for (const row of review.rows) {
    const doc = row.document;
    const at = `row "${doc}"`;
    if (seen.has(doc)) v.push(`${at}: document appears in more than one row`);
    seen.add(doc);
    const text = docs.get(doc);
    if (text === undefined) { v.push(`${at}: no such document in the documents directory`); continue; }
    const cells = Array.isArray(row.cells) ? row.cells : [];
    for (const n of names) {
      const hits = cells.filter((c) => c.column === n);
      if (!hits.length) v.push(`${at}: column "${n}" is not answered`);
      if (hits.length > 1) v.push(`${at}: column "${n}" is answered ${hits.length} times`);
    }
    for (const cell of cells) {
      const col = cols.find((c) => c.name === cell.column);
      const cat = `${at}, "${cell.column}"`;
      if (!col) { v.push(`${cat}: not a column of this review`); continue; }
      const quotes = Array.isArray(cell.quotes) ? cell.quotes.filter((q) => q && q.trim()) : [];
      if (cell.status === 'not_found') {
        if (quotes.length) v.push(`${cat}: a not_found cell must carry no quotes`);
        if (!NOT_FOUND.test(cell.answer || '')) v.push(`${cat}: a not_found cell must not assert an answer ("${String(cell.answer).slice(0, 60)}")`);
        continue;
      }
      if (cell.status !== 'found') { v.push(`${cat}: status "${cell.status}" is not found or not_found`); continue; }
      if (!cell.answer?.trim() || NOT_FOUND.test(cell.answer)) v.push(`${cat}: a found cell needs an answer`);
      if (!quotes.length) v.push(`${cat}: a found cell needs at least one verbatim quote from the document`);
      const fp = formatProblem(col, cell.answer);
      if (fp) v.push(`${cat}: ${fp}`);
      for (const q of quotes) {
        if (exactMatch(q, text).ok) continue;
        const elsewhere = [...docs].filter(([name, t]) => name !== doc && exactMatch(q, t).ok).map(([name]) => name);
        v.push(elsewhere.length
          ? `${cat}: quote is from ${elsewhere.join(', ')}, not this document: "${q.slice(0, 80)}"`
          : `${cat}: quote is not verbatim document text: "${q.slice(0, 80)}"`);
      }
    }
  }
  return v;
}

/** Load every readable document in a directory, keyed by filename. */
export function loadDocuments(dir) {
  const docs = new Map();
  for (const name of readdirSync(dir).sort()) {
    if (name.startsWith('.')) continue;
    try { docs.set(name, normaliseSource(fileToText(join(dir, name)))); } catch { /* unreadable: reported when a row names it */ }
  }
  return docs;
}

export function main(argv = process.argv.slice(2), io = console) {
  const ci = argv.indexOf('--columns');
  const colFile = ci >= 0 ? argv[ci + 1] : null;
  const pos = argv.filter((a, i) => !a.startsWith('--') && argv[i - 1] !== '--columns');
  if (pos.length !== 2 || (ci >= 0 && !colFile)) { io.error('usage: tabular-findings.mjs <documents-dir> <review.json> [--columns <columns.yaml>]'); return 2; }
  let docs; let review; let columns = null;
  try {
    if (!existsSync(pos[0])) throw new Error(`no such directory: ${pos[0]}`);
    docs = loadDocuments(pos[0]);
    review = JSON.parse(readFileSync(pos[1], 'utf8'));
    if (colFile) columns = parseColumns(readFileSync(colFile, 'utf8'));
  } catch (e) { io.error(`tabular-findings: ${e.message}`); return 2; }
  const v = validateTabular(docs, review, { columns });
  if (v.length) { io.log(v.map((x) => `✗ ${x}`).join('\n')); return 1; }
  const cells = review.rows.reduce((n, r) => n + r.cells.length, 0);
  io.log(`✓ ${review.rows.length} document(s), ${cells} cell(s) hold to their documents${colFile ? ` and ${basename(colFile)}` : ''}`);
  return 0;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) process.exit(main());
