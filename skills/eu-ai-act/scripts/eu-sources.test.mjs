// node --test skills/eu-ai-act/scripts/eu-sources.test.mjs
//
// Offline: every network call goes to a stub. The live smoke is
//   node skills/eu-ai-act/scripts/eu-sources.mjs lookup "AI Act" --article 113
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, writeFileSync, readFileSync, mkdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { resolveCelex, xhtmlToText, titleFromXhtml, divisionFromXhtml, pickConsolidation, fetchEuProvision, cmdFetch } from './eu-sources.mjs';

const CONS_XHTML = `<html><body>
<p class="title-doc-first" id="a">REGULATION (EU) 2024/1689 OF THE EUROPEAN PARLIAMENT AND OF THE COUNCIL</p>
<p class="title-doc-first" id="b">of 13 June 2024</p>
<p class="title-doc-first" id="c">laying down harmonised rules on artificial intelligence (Artificial Intelligence Act)</p>
<p class="title-doc-first" id="d">REGULATION (EU) 2024/1689 OF THE EUROPEAN PARLIAMENT AND OF THE COUNCIL</p>
<div class="eli-subdivision" id="art_1"><p class="title-article-norm">Article 1</p><p class="norm">1. The purpose of this Regulation is to improve the functioning of the internal market.</p></div>
<div class="eli-subdivision" id="art_113"><p class="title-article-norm">Article 113</p><p class="norm">It shall apply from 2 August 2026.</p><p class="arrow">▼M1</p><p class="norm">(c) Chapter III shall apply from 2 December 2027 &amp; later.</p></div>
<div class="eli-subdivision" id="anx_III"><p>ANNEX III</p><p>High-risk AI systems referred to in Article 6(2)</p></div>
</body></html>`;
const OJ_XHTML = `<html><body><p class="oj-doc-ti">REGULATION (EU) 2024/1689</p><p class="oj-doc-ti">(Text with EEA relevance)</p>
<div id="art_50"><p>Article 50</p><p>Transparency obligations.</p></div><p class="oj-doc-ti">ANNEX I</p><div id="anx_I"><p>List</p></div></body></html>`;

const bindings = (rows) => JSON.stringify({ results: { bindings: rows } });
function stub({ cons = ['02024R1689-20240712', '02024R1689-20260727'], served = ['02024R1689-20260727', '32024R1689'], amendsFail = false } = {}) {
  const seen = [];
  const f = async (url) => {
    seen.push(url);
    const ok = (body) => ({ status: 200, text: async () => body });
    if (url.includes('/sparql')) {
      const q = decodeURIComponent(url.split('query=')[1]);
      if (q.includes('act_consolidated_based_on')) return ok(bindings(cons.map((c) => ({ celex: { value: c } }))));
      if (q.includes('amends')) return amendsFail ? { status: 503, text: async () => '' } : ok(bindings([{ celex: { value: '32026R1744' }, title: { value: 'Digital Omnibus on AI' } }]));
    }
    const celex = url.split('/celex/')[1];
    if (celex && served.includes(celex)) return ok(celex.startsWith('0') ? CONS_XHTML : OJ_XHTML);
    return { status: 404, text: async () => '' };
  };
  return { f, seen };
}

test('resolveCelex: aliases, CELEX numbers, and both numbering orders', () => {
  assert.equal(resolveCelex('AI Act'), '32024R1689');
  assert.equal(resolveCelex('eu gdpr'), '32016R0679');
  assert.equal(resolveCelex('Regulation (EU) 2024/1689'), '32024R1689');
  assert.equal(resolveCelex('Regulation (EC) No 1907/2006'), '32006R1907');
  assert.equal(resolveCelex('Directive (EU) 2022/2555'), '32022L2555');
  assert.equal(resolveCelex('UK GDPR'), null);
});

test('xhtml parsing: entities, de-duplicated title, divisions end at the next anchor, amendment markers kept', () => {
  assert.equal(titleFromXhtml(CONS_XHTML), 'REGULATION (EU) 2024/1689 OF THE EUROPEAN PARLIAMENT AND OF THE COUNCIL of 13 June 2024 laying down harmonised rules on artificial intelligence (Artificial Intelligence Act)');
  assert.equal(titleFromXhtml(OJ_XHTML), 'REGULATION (EU) 2024/1689');
  const art = divisionFromXhtml(CONS_XHTML, 'article', '113');
  assert.match(art, /▼M1\n\(c\) Chapter III shall apply from 2 December 2027 & later\./);
  assert.doesNotMatch(art, /ANNEX III/);
  assert.match(divisionFromXhtml(CONS_XHTML, 'annex', 'III'), /High-risk AI systems/);
  assert.equal(divisionFromXhtml(CONS_XHTML, 'article', '999'), null);
  assert.equal(xhtmlToText('<p>a&nbsp;b &#8220;c&#x201D;</p>'), 'a b “c”');
});

test('pickConsolidation: latest on or before the date, or the latest', () => {
  const list = [{ celex: 'x-1', date: '2024-07-12' }, { celex: 'x-2', date: '2026-07-27' }];
  assert.equal(pickConsolidation(list).celex, 'x-2');
  assert.equal(pickConsolidation(list, '2025-01-01').celex, 'x-1');
  assert.equal(pickConsolidation(list, '2020-01-01'), null);
});

test('fetchEuProvision: current consolidation, amending acts named, amended passage flagged', async () => {
  const { f } = stub();
  const r = await fetchEuProvision('AI Act', { article: '113', fetchImpl: f });
  assert.equal(r.ok, true);
  assert.equal(r.document, '02024R1689-20260727');
  assert.equal(r.consolidation, '2026-07-27');
  assert.deepEqual(r.amendedBy.map((a) => a.celex), ['32026R1744']);
  assert.equal(r.amendedHere, true);
  assert.match(r.currencyNote, /consolidated text of 2026-07-27.*amended by 32026R1744.*▼M markers/);
});

test('fetchEuProvision: a consolidated CELEX reads that consolidation', async () => {
  const { f } = stub();
  const r = await fetchEuProvision('02024R1689-20260727', { article: '113', fetchImpl: f });
  assert.equal(r.document, '02024R1689-20260727');
  const old = await fetchEuProvision('02024R1689-20240712', { article: '50', fetchImpl: f });
  assert.equal(old.document, '32024R1689');
  assert.match(old.currencyNote, /not served by CELLAR, so not read: 02024R1689-20240712/);
});

test('fetchEuProvision: an unserved consolidation falls back to the OJ text and says so; a failed amendment query is reported, not hidden', async () => {
  const { f, seen } = stub({ amendsFail: true });
  const r = await fetchEuProvision('AI Act', { article: '50', asAt: '2025-01-01', fetchImpl: f });
  assert.equal(r.ok, true);
  assert.equal(r.document, '32024R1689');
  assert.equal(r.consolidation, null);
  assert.match(r.currencyNote, /Official Journal text as adopted; not served by CELLAR, so not read: 02024R1689-20240712; a later consolidation exists: 2026-07-27/);
  assert.match(r.currencyNote, /amending acts not listed/);
  assert.ok(seen.some((u) => u.endsWith('/celex/02024R1689-20240712')));
  assert.match(r.text, /Transparency obligations/);
});

test('cmdFetch: delivers eu-legislation citations with the EU reuse notice; others are left to their own fetchers', async () => {
  const dir = mkdtempSync(join(tmpdir(), 'eu-sources-'));
  mkdirSync(join(dir, 'work'), { recursive: true });
  writeFileSync(join(dir, 'work', 'citations.json'), JSON.stringify({ profile: 'uk', citations: [
    { key: 'Regulation (EU) 2024/1689, Article 113', kind: 'eu-legislation', celex: '32024R1689', article: '113', occurrences: [0] },
    { key: 'Regulation (EU) 2024/1689, Article 999', kind: 'eu-legislation', celex: '32024R1689', article: '999', occurrences: [1] },
    { key: '[2015] UKSC 67', kind: 'uk-ncn', occurrences: [2] },
  ] }));
  const { f } = stub();
  const r = await cmdFetch(dir, { fetchImpl: f, delay: 0 });
  assert.deepEqual([r.delivered, r.manual], [1, 1]);
  const m = JSON.parse(readFileSync(join(dir, 'work', 'manifest.json'), 'utf8'));
  const e = m.entries['Regulation (EU) 2024/1689, Article 113'];
  assert.equal(e.file, '02024R1689-20260727-article-113.txt');
  assert.match(e.licence, /2011\/833\/EU/);
  assert.equal(m.entries['[2015] UKSC 67'], undefined);
  assert.match(readFileSync(join(dir, 'pull-list-manual-eu.txt'), 'utf8'), /Article 999 not found/);
});
