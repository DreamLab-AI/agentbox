// node --test skills/uk-legal/scripts/tabular-findings.test.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { validateTabular, parseColumns, loadDocuments, main } from './tabular-findings.mjs';

const A = 'This Agreement is governed by the law of England and Wales. Either party may terminate on 90 days’ written notice.';
const B = 'This Agreement is governed by the law of Scotland. The Supplier\'s liability is capped at 150% of the annual charges.';

function dir() {
  const d = mkdtempSync(join(tmpdir(), 'tabular-'));
  writeFileSync(join(d, 'a.txt'), A);
  writeFileSync(join(d, 'b.txt'), B);
  return d;
}

const columns = [
  { name: 'Governing law', format: 'text', prompt: 'Which law governs?' },
  { name: 'Liability cap', format: 'percentage', prompt: 'Cap?' },
];
const good = { columns, rows: [
  { document: 'a.txt', cells: [
    { column: 'Governing law', answer: 'England and Wales', quotes: ['governed by the law of England and Wales'], clause: null, status: 'found' },
    { column: 'Liability cap', answer: 'Not found', quotes: [], clause: null, status: 'not_found' },
  ] },
  { document: 'b.txt', cells: [
    { column: 'Governing law', answer: 'Scotland', quotes: ['governed by the law of Scotland'], clause: null, status: 'found' },
    { column: 'Liability cap', answer: '150% of annual charges', quotes: ["The Supplier’s liability is capped at 150% of the annual charges."], clause: null, status: 'found' },
  ] },
] };

test('clean review passes; smart apostrophes are not a difference', () => {
  assert.deepEqual(validateTabular(loadDocuments(dir()), good), []);
});

test('a quote lifted from the neighbouring document is named as such, not just "not verbatim"', () => {
  const bad = structuredClone(good);
  bad.rows[0].cells[0].quotes = ['governed by the law of Scotland'];
  const v = validateTabular(loadDocuments(dir()), bad).join('\n');
  assert.match(v, /row "a.txt", "Governing law": quote is from b.txt, not this document/);
});

test('missing and duplicated cells, invented answers on not_found, unknown documents and bad formats are caught', () => {
  const bad = { columns, rows: [
    { document: 'a.txt', cells: [
      { column: 'Governing law', answer: 'England', quotes: ['governed by English law'], status: 'found' },
      { column: 'Governing law', answer: 'England', quotes: ['governed by the law of England and Wales'], status: 'found' },
    ] },
    { document: 'b.txt', cells: [
      { column: 'Governing law', answer: 'Probably Scotland', quotes: [], status: 'not_found' },
      { column: 'Liability cap', answer: 'capped', quotes: ['capped at 150% of the annual charges'], status: 'found' },
    ] },
    { document: 'c.txt', cells: [] },
  ] };
  const v = validateTabular(loadDocuments(dir()), bad).join('\n');
  assert.match(v, /row "a.txt": column "Liability cap" is not answered/);
  assert.match(v, /row "a.txt": column "Governing law" is answered 2 times/);
  assert.match(v, /quote is not verbatim document text: "governed by English law"/);
  assert.match(v, /not_found cell must not assert an answer/);
  assert.match(v, /percentage answer carries no percentage/);
  assert.match(v, /row "c.txt": no such document/);
});

test('parseColumns reads names, formats and tags; the column file is enforced', () => {
  const yaml = `columns:
  - index: 0
    name: "Governing law"
    format: "text"
    prompt: >-
      Which law governs? name: not a key
  - index: 1
    name: "Liability cap"
    format: "percentage"
    prompt: "Cap?"
  - index: 2
    name: "Direction"
    format: "tag"
    tags:
      - Mutual
      - Unilateral
    prompt: "Mutual?"
`;
  const cols = parseColumns(yaml);
  assert.deepEqual(cols.map((c) => [c.name, c.format]), [['Governing law', 'text'], ['Liability cap', 'percentage'], ['Direction', 'tag']]);
  assert.deepEqual(cols[2].tags, ['Mutual', 'Unilateral']);
  assert.match(validateTabular(loadDocuments(dir()), good, { columns: cols }).join('\n'), /column set: missing "Direction"/);
  const swapped = { ...good, columns: [columns[1], columns[0]] };
  assert.match(validateTabular(loadDocuments(dir()), swapped, { columns: cols.slice(0, 2) }).join('\n'), /order differs from the column file/);
  assert.deepEqual(validateTabular(loadDocuments(dir()), good, { columns: cols.slice(0, 2) }), []);
});

test('main: exit 0 clean, 1 on violations, 2 on usage', () => {
  const d = dir();
  const out = mkdtempSync(join(tmpdir(), 'tabular-json-'));
  const ok = join(out, 'ok.json');
  writeFileSync(ok, JSON.stringify(good));
  const quiet = { log() {}, error() {} };
  assert.equal(main([d, ok], quiet), 0);
  const bad = join(out, 'bad.json');
  writeFileSync(bad, JSON.stringify({ columns, rows: [{ document: 'zzz.txt', cells: [] }] }));
  assert.equal(main([d, bad], quiet), 1);
  assert.equal(main([d], quiet), 2);
});
