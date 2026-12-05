// node --test skills/citation-audit/scripts/citation-audit.test.mjs
//
// Each test pins an expectation or a counter-example. The counter-examples
// matter most: a matcher that reds a smart quote, a line-break hyphen or a
// marked ellipsis is worse than none, because reviewers learn to ignore red.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, writeFileSync, readFileSync, existsSync, readdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';

import {
  extractEuLegislation,
  normaliseSource, extractCitations, extractLegislation, extractQuotations, attributeQuotes,
  exactMatch, fuzzyMatch, tokens, classify, segmentsOf, nameMatches, paragraphCount, pinpointNear,
  caseNameBefore, characterisations, indexTokens, fileToText, unescapeMarkdown,
  cmdInit, cmdExtract, cmdDeliver, cmdMatch, cmdRule, cmdReport, main,
} from './citation-audit.mjs';

const SRC = `[1] The appellant appeals against the order of the Court of Appeal.
[2] A penalty is a secondary obligation which imposes a detriment on the contract-breaker out of all proportion to any legitimate interest of the innocent party in the enforcement of the primary obligation.
[3] The court will not ordinarily interfere with a bargain freely made between commercial parties of comparable bargaining power.`;

const src = (key, raw) => { const toks = tokens(raw); return { key, raw, norm: normaliseSource(raw), toks, index: indexTokens(toks) }; };

test('normaliseSource: line-break hyphen and star pagination do not break a match', () => {
  const raw = 'out of all propor-\n  tion to any *123 legitimate interest';
  assert.equal(normaliseSource(raw), 'out of all proportion to any legitimate interest');
  assert.equal(normaliseSource('a [*12] b'), 'a b');
});

test('extractCitations: UK neutral citations with division and sub-court', () => {
  const t = 'In Cavendish Square Holding BV v Makdessi [2015] UKSC 67 at [32] and Smith v Jones [2020] EWCA Civ 12, and Re X [2019] EWHC 1234 (Ch).';
  const keys = extractCitations(t, 'uk').map((c) => c.key);
  assert.deepEqual(keys.filter((k) => !k.includes('Act')), ['[2015] UKSC 67', '[2020] EWCA Civ 12', '[2019] EWHC 1234 (Ch)']);
  const c = extractCitations(t, 'uk')[0];
  assert.equal(c.caseName, 'Cavendish Square Holding BV v Makdessi');
});

test('extractCitations: law report and US reporter forms', () => {
  assert.ok(extractCitations('Arnold v Britton [2015] AC 1619', 'uk').some((c) => c.key === '[2015] AC 1619'));
  assert.ok(extractCitations('Arnold v Britton [2016] 1 WLR 1189', 'uk').some((c) => c.key === '[2016] 1 WLR 1189'));
  assert.deepEqual(extractCitations('Roe v. Wade, 410 U.S. 113 (1973)', 'us').map((c) => c.key), ['410 U.S. 113']);
});

test('extractLegislation: provision before and after the Act title, and UK GDPR articles', () => {
  const keys = extractLegislation('Under section 2(1) of the Unfair Contract Terms Act 1977 and the Consumer Rights Act 2015, s 62, and Article 28(3) UK GDPR.').map((l) => l.key);
  assert.ok(keys.includes('Unfair Contract Terms Act 1977, section 2'));
  assert.ok(keys.includes('Consumer Rights Act 2015, section 62'));
  assert.ok(keys.includes('UK GDPR, article 28'));
});

test('extractLegislation: multi-word parentheticals, commas in titles, bare titles; no sentence text swallowed', () => {
  const keys = (t) => extractLegislation(t).map((l) => l.key);
  assert.deepEqual(keys('Under section 1 of the Contracts (Rights of Third Parties) Act 1999 a third party may enforce.'), ['Contracts (Rights of Third Parties) Act 1999, section 1']);
  assert.deepEqual(keys('The Data (Use and Access) Act 2025 amends the regime.'), ['Data (Use and Access) Act 2025']);
  assert.deepEqual(keys('By section 2 of the Law of Property (Miscellaneous Provisions) Act 1989, a contract must be in writing.'), ['Law of Property (Miscellaneous Provisions) Act 1989, section 2']);
  assert.deepEqual(keys('See the Copyright, Designs and Patents Act 1988, s 11(2).'), ['Copyright, Designs and Patents Act 1988, section 11']);
  assert.deepEqual(keys('He relied on the Landlord and Tenant Act 1954, s 38A, and on regulation 4 of the Working Time Regulations 1998.'), ['Landlord and Tenant Act 1954, section 38A', 'Working Time Regulations 1998, regulation 4']);
  assert.deepEqual(keys('In 2019, the Supreme Court considered the Employment Rights Act 1996.'), ['Employment Rights Act 1996']);
  assert.deepEqual(keys('Landlord and Tenant (Covenants) Act 1995 s 16 governs AGAs.'), ['Landlord and Tenant (Covenants) Act 1995, section 16']);
  assert.deepEqual(keys('Processors must follow UK GDPR and the Data Protection Act 2018 closely.'), ['Data Protection Act 2018']);
});

test('extractQuotations: UK single quotes, double quotes and block quotes; short quotes ignored', () => {
  const raw = 'He said ‘a penalty is a secondary obligation which imposes a detriment’ and “the court will not ordinarily interfere with a bargain”.\n\n> A long block quotation that runs to well over six words in length.\n\nA ‘term of art’ is short.';
  const q = extractQuotations(raw).map((x) => x.form);
  assert.deepEqual(q, ['single', 'double', 'block']);
});

test('not-E: an apostrophe inside a quote shortens it to a prefix that still matches', () => {
  const raw = '‘the innocent party’s legitimate interest in the enforcement of the primary obligation’';
  const q = extractQuotations(raw, 3);
  assert.ok(q.length >= 1);
  assert.ok(exactMatch(q[0].text, normaliseSource('the innocent party’s legitimate interest in the enforcement of the primary obligation')).ok);
});

test('attributeQuotes: cite-after-quote, footnote reference and ibid chain', () => {
  const raw = [
    'The test is ‘a secondary obligation which imposes a detriment on the contract-breaker’: Cavendish Square Holding BV v Makdessi [2015] UKSC 67 at [2].',
    '',
    'Later, ‘will not ordinarily interfere with a bargain freely made’ (ibid).',
    '',
    'And again “out of all proportion to any legitimate interest of the innocent party”[^1].',
    '',
    '[^1]: Cavendish Square Holding BV v Makdessi [2015] UKSC 67 at [2].',
  ].join('\n');
  const cites = extractCitations(raw, 'uk');
  const q = attributeQuotes(raw, extractQuotations(raw), cites);
  assert.deepEqual(q.map((x) => x.key), ['[2015] UKSC 67', '[2015] UKSC 67', '[2015] UKSC 67']);
  assert.deepEqual(q.map((x) => x.how), ['citation after quote', 'ibid', 'footnote 1']);
  assert.deepEqual(q[0].pinpoint, { type: 'paragraph', from: 2, to: 2 });
});

test('exactMatch: smart quotes and dashes are not differences', () => {
  assert.ok(exactMatch('the contract–breaker out of all proportion', normaliseSource('the contract-breaker out of all proportion')).ok);
});

test('exactMatch: marked ellipses and brackets match in order; out of order does not', () => {
  const n = normaliseSource(SRC);
  const ok = exactMatch('A penalty is a secondary obligation … out of all proportion to any legitimate interest', n);
  assert.deepEqual([ok.ok, ok.marked], [true, true]);
  assert.ok(exactMatch('[t]he court will not ordinarily interfere with a bargain', n).ok);
  assert.equal(exactMatch('out of all proportion to any legitimate interest … A penalty is a secondary obligation', n).ok, false);
  assert.deepEqual(segmentsOf('one two three … four five six [x] seven eight nine'), ['one two three', 'four five six', 'seven eight nine']);
});

test('classify: a deleted hedge word is an alteration, and named', () => {
  const s = src('[2015] UKSC 67', SRC);
  const r = classify({ key: s.key, text: 'The court will not interfere with a bargain freely made between commercial parties of comparable bargaining power' }, s, [s]);
  assert.equal(r.status, 'altered');
  assert.equal(r.tier, 2);
  assert.deepEqual(r.hedgesRemoved, ['ordinarily']);
});

test('classify: verbatim, missing source, misattributed and not-found', () => {
  const a = src('[2015] UKSC 67', SRC);
  const b = src('[2019] UKSC 32', '[1] A covenant in restraint of trade is unenforceable unless it protects a legitimate interest of the covenantee.');
  assert.equal(classify({ key: a.key, text: 'a bargain freely made between commercial parties of comparable bargaining power' }, a, [a, b]).status, 'verbatim');
  assert.equal(classify({ key: 'X', text: 'anything at all in six words here' }, null, [a, b]).tier, 1);
  const mis = classify({ key: a.key, text: 'A covenant in restraint of trade is unenforceable unless it protects a legitimate interest' }, a, [a, b]);
  assert.deepEqual([mis.status, mis.foundIn, mis.tier], ['misattributed', '[2019] UKSC 32', 3]);
  const nf = classify({ key: a.key, text: 'damages for loss of amenity are always recoverable in full by the claimant' }, a, [a, b]);
  assert.deepEqual([nf.status, nf.tier], ['not-found', 1]);
  assert.equal(classify({ key: null, text: 'x' }, null, []).status, 'unattributed');
});

test('fuzzyMatch: a one-word slip scores as near-verbatim proofing noise', () => {
  const s = src('k', SRC + ' ' + 'filler '.repeat(200));
  const r = fuzzyMatch('a penalty is a secondary obligation which imposes a detriment on the contract breaker out of all proportion to any legitimate interest of the innocent parties in the enforcement of the primary obligation', s.toks, s.index);
  assert.ok(r.score >= 0.95 && r.score < 1, `score ${r.score}`);
});

test('nameMatches and paragraphCount support the existence and pinpoint screens', () => {
  assert.equal(nameMatches('Cavendish Square Holding BV v Makdessi', 'Cavendish Square Holding BV v Talal El Makdessi'), true);
  assert.equal(nameMatches('Smith v Jones', 'McCue v Glasgow City Council'), false);
  assert.equal(paragraphCount(SRC), 3);
  assert.equal(paragraphCount('Michaelmas Term\n\n[2015] UKSC 67\n\n[1] First.\n\n[2] Second.'), 2);
  assert.deepEqual(pinpointNear('[2015] UKSC 67 at [10]-[12]', 0), { type: 'paragraph', from: 10, to: 12 });
  assert.equal(caseNameBefore('see Tillman v Egon Zehnder Ltd ', 31), 'Tillman v Egon Zehnder Ltd');
});

test('characterisations: signals queue strong and weak claims, court-year parentheses skipped', () => {
  const raw = 'In Cavendish Square Holding BV v Makdessi [2015] UKSC 67 the court held that the penalty rule survives. Cf. Smith v Jones [2020] EWCA Civ 12. Nothing here.';
  const c = characterisations(raw, extractCitations(raw, 'uk'));
  assert.deepEqual(c.map((x) => x.weight), ['strong', 'weak']);
});

test('end to end: init → extract → deliver → match → rule → report, versions never overwritten', () => {
  const dir = mkdtempSync(join(tmpdir(), 'citation-audit-'));
  const doc = join(dir, 'brief.md');
  writeFileSync(doc, [
    'The rule is ‘a secondary obligation which imposes a detriment on the contract-breaker out of all proportion’: Cavendish Square Holding BV v Makdessi [2015] UKSC 67 at [2].',
    '',
    'The court ‘will not interfere with a bargain freely made between commercial parties’: Cavendish Square Holding BV v Makdessi [2015] UKSC 67 at [99].',
    '',
    'It is said that ‘a restraint is always void as against public policy in every case’: Smith v Jones [2020] EWCA Civ 12.',
  ].join('\n'));
  const matter = join(dir, 'matter');
  cmdInit(matter, { document: doc });
  const ex = cmdExtract(matter, { profile: 'uk' });
  assert.equal(ex.citations, 2);
  assert.equal(readFileSync(join(matter, 'pull-list.txt'), 'utf8'), '[2015] UKSC 67\n[2020] EWCA Civ 12\n');
  writeFileSync(join(matter, 'sources', 'uksc-2015-67.txt'), SRC);
  const m = JSON.parse(readFileSync(join(matter, 'work', 'manifest.json'), 'utf8'));
  m.entries['[2015] UKSC 67'].title = 'Cavendish Square Holding BV v Talal El Makdessi';
  writeFileSync(join(matter, 'work', 'manifest.json'), JSON.stringify(m));
  const d = cmdDeliver(matter);
  assert.deepEqual(d.missing, ['[2020] EWCA Civ 12']);
  const r = cmdMatch(matter);
  assert.equal(r.existence.tier1, 1);
  assert.deepEqual([r.quotes.tier1, r.quotes.tier2], [1, 1]);
  assert.equal(r.pinpoints, 1);
  assert.throws(() => cmdRule(matter, 'Q002', 'maybe'), /no grey option/);
  cmdRule(matter, 'Q002', 'flag', { principle: 'dropping a hedge from a holding is always a flag' });
  const one = cmdReport(matter, { round: 2 });
  const two = cmdReport(matter, { round: 2 });
  assert.notEqual(one.report, two.report);
  assert.equal(readdirSync(matter).filter((f) => f.startsWith('audit-r2-full-v')).length, 2);
  const text = readFileSync(two.report, 'utf8');
  assert.match(text, /flag — dropping a hedge/);
  assert.ok(text.indexOf('RED') < text.indexOf('| pass |') || !text.includes('| pass |'));
  const three = cmdReport(matter, { round: 3 });
  assert.ok(existsSync(three.report));
});

test('docx through pandoc: escaped brackets and footnotes still attribute (needs pandoc)', (t) => {
  if (spawnSync('pandoc', ['--version']).status !== 0) return t.skip('pandoc not installed');
  const dir = mkdtempSync(join(tmpdir(), 'citation-audit-docx-'));
  const md = join(dir, 'in.md');
  writeFileSync(md, 'The test is ‘a secondary obligation which imposes a detriment on the contract-breaker’.[^1]\n\n[^1]: Cavendish Square Holding BV v Makdessi [2015] UKSC 67 at [32].\n');
  const docx = join(dir, 'in.docx');
  assert.equal(spawnSync('pandoc', [md, '-o', docx]).status, 0);
  const text = fileToText(docx);
  assert.match(text, /\[2015\] UKSC 67/);
  assert.match(text, /‘a secondary obligation/);
  const q = attributeQuotes(text, extractQuotations(text), extractCitations(text, 'uk'));
  assert.deepEqual([q[0].key, q[0].how, q[0].pinpoint?.from], ['[2015] UKSC 67', 'footnote 1', 32]);
  assert.equal(unescapeMarkdown('\\[2015\\] UKSC 67 at \\[32\\]'), '[2015] UKSC 67 at [32]');
});

test('CLI: usage error exits 2', () => {
  const io = { log() {}, error() {} };
  assert.equal(main([], io), 2);
});

test('extractEuLegislation: both numbering orders, old directives, aliases and article pinpoints; UK GDPR is not EU', () => {
  const t = 'Under Article 6(2) of Regulation (EU) 2024/1689 and Regulation (EC) No 1907/2006, Directive 95/46/EC was repealed; see Directive (EU) 2022/2555, Article 50 of the AI Act and EU GDPR, art 28(3)(a). The UK GDPR differs.';
  const got = extractEuLegislation(t).map((c) => [c.key, c.celex, c.pinpoint]);
  assert.deepEqual(got, [
    ['Regulation (EU) 2024/1689, Article 6', '32024R1689', '6(2)'],
    ['Regulation (EC) No 1907/2006', '32006R1907', null],
    ['Directive (EU) 2022/2555', '32022L2555', null],
    ['Directive 95/46/EC', '31995L0046', null],
    ['Regulation (EU) 2024/1689, Article 50', '32024R1689', '50'],
    ['Regulation (EU) 2016/679, Article 28', '32016R0679', '28(3)(a)'],
  ]);
});
