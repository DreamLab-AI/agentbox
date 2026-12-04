// node --test skills/uk-legal/scripts/uk-sources.test.mjs
//
// Offline: every network call goes to a stub. The live smoke is
//   node skills/uk-legal/scripts/uk-sources.mjs lookup "[2015] UKSC 67"
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, writeFileSync, readFileSync, mkdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import {
  ncnToSlug, judgmentFromXml, titleKey, pickFeedEntry, unappliedEffectsFor, provisionFromXml,
  extentWarning, fetchJudgment, fetchProvision, cmdFetch,
} from './uk-sources.mjs';

const JUDGMENT_NEW = `<akomaNtoso><judgment name="judgment"><meta><FRBRname value="Smith v Jones &amp; Another"/><FRBRdate date="2024-03-01" name="judgment"/><uk:court>EWCA-Civil</uk:court><uk:cite>[2024] EWCA Civ 5</uk:cite></meta>
<judgmentBody><paragraph eId="para_1"><num>1.</num><p>The appeal is dismissed.</p></paragraph><paragraph eId="para_2"><num>2.</num><p>A term is not implied merely because it would be reasonable.</p></paragraph></judgmentBody></judgment></akomaNtoso>`;
const JUDGMENT_OLD = `<akomaNtoso><judgment name="judgment"><meta><FRBRname value="Old v Case"/></meta><judgmentBody><paragraph><num style="x">1.</num><p>First.</p></paragraph><paragraph><num>2.</num><p>Second.</p></paragraph></judgmentBody></judgment></akomaNtoso>`;
const FEED = `<feed><entry><id>http://www.legislation.gov.uk/id/uksi/2020/365</id><title>The Working Time (Coronavirus) (Amendment) Regulations 2020 (revoked)</title></entry><entry><id>http://www.legislation.gov.uk/id/uksi/1998/1833</id><title>The Working Time Regulations 1998</title></entry></feed>`;
const PROVISION = `<Legislation><ukm:Metadata><dc:title>Unfair Contract Terms Act 1977</dc:title><dct:valid>2016-10-01</dct:valid><ukm:DocumentStatus Value="revised"/>
<ukm:UnappliedEffects><ukm:UnappliedEffect AffectedProvisions="s. 2(2)" Type="words substituted" AffectingURI="http://www.legislation.gov.uk/id/ukpga/2030/1" AffectingProvisions="s. 9"/><ukm:UnappliedEffect AffectedProvisions="s. 26(2)(f)" Type="repealed" AffectingURI="http://www.legislation.gov.uk/id/ukpga/2030/1"/><ukm:UnappliedEffect AffectedProvisions="s. 21" Type="repealed" AffectingURI="x"/></ukm:UnappliedEffects></ukm:Metadata>
<Primary><Body><P1group RestrictExtent="E+W+N.I."><Title>Negligence liability</Title><P1><Pnumber>2</Pnumber><Text>A person cannot by reference to any contract term exclude or restrict his liability for death or personal injury resulting from negligence.</Text></P1></P1group></Body></Primary></Legislation>`;

const stub = (routes) => async (url) => {
  for (const [pat, body] of routes) if (url.includes(pat)) return { status: body === 404 ? 404 : 200, text: async () => body };
  return { status: 404, text: async () => '' };
};

test('ncnToSlug: Find Case Law URI scheme for divisions and sub-courts; Scotland and NI are manual', () => {
  assert.equal(ncnToSlug('[2015] UKSC 67'), 'uksc/2015/67');
  assert.equal(ncnToSlug('[2020] EWCA Civ 12'), 'ewca/civ/2020/12');
  assert.equal(ncnToSlug('[2013] EWHC 111 (QB)'), 'ewhc/qb/2013/111');
  assert.equal(ncnToSlug('[2023] UKUT 12 (IAC)'), 'ukut/iac/2023/12');
  assert.equal(ncnToSlug('[2023] EAT 1'), 'eat/2023/1');
  assert.equal(ncnToSlug('[2020] CSIH 1'), null);
  assert.equal(ncnToSlug('[2016] AC 1172'), null);
});

test('judgmentFromXml: title, date and [n] paragraph markers in both numbering forms; metadata excluded', () => {
  const j = judgmentFromXml(JUDGMENT_NEW);
  assert.equal(j.title, 'Smith v Jones & Another');
  assert.equal(j.date, '2024-03-01');
  assert.match(j.text, /\[2\] A term is not implied/);
  assert.doesNotMatch(j.text, /EWCA-Civil/);
  assert.match(judgmentFromXml(JUDGMENT_OLD).text, /\[1\] First\.[\s\S]*\[2\] Second\./);
});

test('pickFeedEntry: exact title only, ignoring "The" and a revoked amending instrument', () => {
  assert.equal(titleKey('The Working Time Regulations 1998'), titleKey('Working Time Regulations 1998'));
  assert.equal(pickFeedEntry(FEED, 'Working Time Regulations 1998').id, 'http://www.legislation.gov.uk/id/uksi/1998/1833');
  assert.equal(pickFeedEntry(FEED, 'Working Time (Amendment) Regulations 1998'), null);
});

test('unappliedEffectsFor: narrowed to the provision asked about (s 2 is not s 21 or s 26)', () => {
  const e = unappliedEffectsFor(PROVISION, 'section', '2');
  assert.equal(e.length, 1);
  assert.equal(e[0].affected, 's. 2(2)');
  assert.equal(e[0].by, 'ukpga/2030/1');
  assert.equal(unappliedEffectsFor(PROVISION, null, null).length, 3);
});

test('provisionFromXml and extentWarning: extent, validity and text', () => {
  const p = provisionFromXml(PROVISION, 'section', '2');
  assert.deepEqual([p.title, p.extent, p.valid], ['Unfair Contract Terms Act 1977', 'E+W+N.I.', '2016-10-01']);
  assert.match(p.text, /A person cannot by reference/);
  assert.equal(extentWarning('E+W+N.I.', 'ew'), null);
  assert.match(extentWarning('E+W+N.I.', 's'), /does not extend to Scotland/);
  assert.match(extentWarning('S', 'ew'), /England and Wales/);
});

test('provisionFromXml: the provision\'s own extent wins over the enclosing Body default', () => {
  const xml = '<Legislation RestrictExtent="E+W+S+N.I."><Body RestrictExtent="E+W"><Part RestrictExtent="E+W+S+N.I."><P1group RestrictExtent="E+W+S+N.I."><P1><Text>Transparency in supply chains.</Text></P1></P1group></Part></Body></Legislation>';
  assert.equal(provisionFromXml(xml).extent, 'E+W+S+N.I.');
  assert.equal(provisionFromXml('<Body RestrictExtent="E+W"><P1><Text>x</Text></P1></Body>').extent, 'E+W');
  const act = '<Legislation RestrictExtent="E+W+S+N.I."><Body><P1group RestrictExtent="S"><P1><Text>Scottish rule.</Text></P1></P1group></Body></Legislation>';
  assert.equal(provisionFromXml(act).extent, 'E+W+S+N.I.');
  assert.equal(provisionFromXml(act, 'section', '1').extent, 'S');
});

test('provisionFromXml: omitted text (dots split across elements) reads as repealed; live text does not', () => {
  const omitted = '<EURetained><EUArticle><Title>Right to lodge a complaint</Title><P><Text>. . .</Text><Text>. . . .</Text></P></EUArticle></EURetained>';
  assert.equal(provisionFromXml(omitted, 'article', '77').repealed, true);
  assert.equal(provisionFromXml('<EURetained><EUArticle><Text>The controller shall act. See p. 3.</Text></EUArticle></EURetained>').repealed, false);
});

test('fetchJudgment: 404 is a manual retrieval, never a search', async () => {
  const seen = [];
  const f = async (url) => { seen.push(url); return { status: 404, text: async () => '' }; };
  const r = await fetchJudgment('[2024] EWCA Civ 5', { fetchImpl: f });
  assert.equal(r.ok, false);
  assert.match(r.reason, /download manually/);
  assert.deepEqual(seen, ['https://caselaw.nationalarchives.gov.uk/ewca/civ/2024/5/data.xml']);
});

test('fetchProvision: title resolved through the typed-year feed, point-in-time URL honoured', async () => {
  const seen = [];
  const routes = stub([['/ukpga/1977/data.feed', '<feed><entry><id>http://www.legislation.gov.uk/id/ukpga/1977/50</id><title>Unfair Contract Terms Act 1977</title></entry></feed>'], ['/ukpga/1977/50/section/2/2010-01-01/data.xml', PROVISION]]);
  const f = async (url) => { seen.push(url); return routes(url); };
  const r = await fetchProvision('Unfair Contract Terms Act 1977', 'section', '2', { asAt: '2010-01-01', fetchImpl: f, delay: 0 });
  assert.equal(r.ok, true);
  assert.equal(r.id, 'ukpga/1977/50');
  assert.match(r.currencyNote, /1 amendment/);
  assert.ok(seen.some((u) => u.endsWith('/section/2/2010-01-01/data.xml')));
});

test('cmdFetch: writes sources and manifest, sends law reports and Scottish cases to the manual list, honours the cap', async () => {
  const dir = mkdtempSync(join(tmpdir(), 'uk-sources-'));
  mkdirSync(join(dir, 'work'), { recursive: true });
  writeFileSync(join(dir, 'work', 'citations.json'), JSON.stringify({ profile: 'uk', citations: [
    { key: '[2024] EWCA Civ 5', kind: 'uk-ncn', occurrences: [0] },
    { key: '[2024] EWCA Civ 6', kind: 'uk-ncn', occurrences: [1] },
    { key: '[2020] CSIH 1', kind: 'uk-ncn', occurrences: [2] },
    { key: '[2016] AC 1172', kind: 'uk-report', occurrences: [3] },
    { key: 'Unfair Contract Terms Act 1977, section 2', kind: 'uk-legislation', title: 'Unfair Contract Terms Act 1977', provisionType: 'section', provision: '2', occurrences: [4] },
  ] }));
  const f = stub([['/ewca/civ/2024/5/data.xml', JUDGMENT_NEW], ['/ukpga/1977/data.feed', '<feed><entry><id>http://www.legislation.gov.uk/id/ukpga/1977/50</id><title>Unfair Contract Terms Act 1977</title></entry></feed>'], ['/ukpga/1977/50/section/2/data.xml', PROVISION]]);
  const r = await cmdFetch(dir, { maxJudgments: 1, fetchImpl: f, delay: 0 });
  assert.deepEqual([r.judgments, r.legislation, r.manual], [1, 1, 3]);
  const m = JSON.parse(readFileSync(join(dir, 'work', 'manifest.json'), 'utf8'));
  assert.equal(m.entries['[2024] EWCA Civ 5'].file, 'ewca-civ-2024-5.txt');
  assert.match(m.entries['[2024] EWCA Civ 5'].licence, /Open Justice Licence/);
  assert.match(m.entries['Unfair Contract Terms Act 1977, section 2'].licence, /Open Government Licence/);
  const manual = readFileSync(join(dir, 'pull-list-manual.txt'), 'utf8');
  assert.match(manual, /EWCA Civ 6\t--max-judgments reached/);
  assert.match(manual, /CSIH 1\tnot published on Find Case Law/);
  assert.match(manual, /AC 1172\tlaw-report citation/);
});
