#!/usr/bin/env node
// skill-route-score.mjs — score labelled prompts through the SAME lib.route the
// UserPromptSubmit hook calls (config/hooks/lib/skill-route.cjs), over any skills tree.
//
// Usage:
//   node scripts/skill-route-score.mjs --skills <tree> --cases <file>[#a:b] [--cases ...] \
//        [--out result.json] [--label name] [--baseline prev.json] [--api URL]
//        [--timeout-ms 4000] [--verify 0|1] [--min-confidence 0..1] [--cascade] [--with-extras] [--allow-remote] [-q]
//
// Case files (auto-detected): {cases:[{prompt,expected_skill}]} (tests/system-one/routing-cases.json),
// {items:[{prompt,truth}]} (skills/system-one/scripts/items.json, routing-cases in skills/*/references),
// or a bare array of {prompt,expected_skill|truth}. `none` is a valid truth. `#a:b` slices
// the case list (0-based, end exclusive), e.g. routing-cases.json#0:86 = the 86 originals.
//
// Only skill descriptions from <tree> and the labelled prompts are sent. Live turns and
// ~/.claude/skill-route.jsonl are never read. The judge must be on loopback/LAN unless
// --allow-remote is given (it is never defaulted).
//
// Env is set explicitly (nothing inherited from the session): the hook's options
// (retries 0, registeredOnly true), scope "all", router jev, proxy mode, no cascade, no log,
// no bypass, and the AGENTBOX_JEV_SKILL_* knobs as agentbox.toml projects them
// (verify on, intent off, k 3, veto 0, list-at-least 0.6, blind-adopt off).
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import { execFileSync } from 'node:child_process';

const here = path.dirname(fileURLToPath(import.meta.url));
const repo = path.resolve(here, '..');
const require = createRequire(import.meta.url);

function parseArgs(argv) {
  const o = { cases: [], skills: '', out: '', label: '', baseline: '', api: 'http://127.0.0.1:8094/v1/systemone',
    timeoutMs: 4000, minConf: '0', cascade: '0', verify: '1', extras: false, remote: false, quiet: false };
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i], v = () => argv[++i];
    if (a === '--skills') o.skills = v();
    else if (a === '--cases') o.cases.push(v());
    else if (a === '--out') o.out = v();
    else if (a === '--label') o.label = v();
    else if (a === '--baseline') o.baseline = v();
    else if (a === '--api') o.api = v();
    else if (a === '--timeout-ms') o.timeoutMs = Number(v());
    else if (a === '--verify') o.verify = v();
    else if (a === '--cascade') o.cascade = '1';
    else if (a === '--min-confidence') o.minConf = v();
    else if (a === '--with-extras') o.extras = true;
    else if (a === '--allow-remote') o.remote = true;
    else if (a === '-q') o.quiet = true;
    else { console.error(`unknown argument ${a}`); process.exit(2); }
  }
  if (!o.skills || !o.cases.length) {
    console.error('usage: node scripts/skill-route-score.mjs --skills <tree> --cases <file>[#a:b] [--cases ...] [--out result.json] [--label n] [--baseline prev.json] [--api URL] [--timeout-ms N] [--verify 0|1] [--min-confidence 0..1] [--cascade] [--with-extras] [--allow-remote] [-q]');
    process.exit(2);
  }
  return o;
}

function loadCases(spec) {
  const m = /^(.*?)(?:#(\d*):(\d*))?$/.exec(spec);
  const file = m[1];
  const j = JSON.parse(fs.readFileSync(file, 'utf8'));
  const arr = Array.isArray(j) ? j : (j.cases || j.items || []);
  let rows = arr.map((c, i) => ({ i, prompt: c.prompt, truth: c.expected_skill ?? c.truth, cls: c.class || c.tier || '' }))
    .filter((c) => c.prompt && c.truth);
  if (m[2] !== undefined || m[3] !== undefined) {
    const a = m[2] ? Number(m[2]) : 0, b = m[3] ? Number(m[3]) : rows.length;
    rows = rows.filter((c) => c.i >= a && c.i < b);
  }
  return { name: spec, file, rows };
}

const o = parseArgs(process.argv.slice(2));
const skillsDir = path.resolve(o.skills);
if (!fs.statSync(skillsDir).isDirectory()) { console.error(`not a directory: ${skillsDir}`); process.exit(2); }

const host = new URL(o.api).hostname;
const local = /^(localhost|127\.|10\.|192\.168\.|172\.(1[6-9]|2\d|3[01])\.|[a-z0-9-]+$)/.test(host);
if (!local && !o.remote) { console.error(`refusing non-local judge ${host} (pass --allow-remote to override)`); process.exit(2); }

// Explicit env, built from scratch for the library's config(); never process.env.
const env = {
  HOME: process.env.HOME || '/home/devuser',
  AGENTBOX_SKILL_ROUTER: 'jev',
  AGENTBOX_SKILL_ROUTE_SCOPE: 'all',
  AGENTBOX_SKILL_ROUTE_API: o.api,
  AGENTBOX_SKILL_ROUTE_MODEL: 'laya-typed-decisions', // the proxy overwrites it with its backend's own
  AGENTBOX_SKILL_ROUTE_TIMEOUT_MS: String(o.timeoutMs),
  AGENTBOX_SKILL_ROUTE_MIN_CHARS: '24',
  AGENTBOX_SKILL_ROUTE_CASCADE: o.cascade, // --cascade puts the BM25 cascade in front, as the hook does when on
  AGENTBOX_SKILL_ROUTE_LABEL_LOG: '0',
  AGENTBOX_SKILL_ROUTE_LOG: '0',
  AGENTBOX_SKILL_ROUTE_BYPASS_PROJECTS: '',
  AGENTBOX_SKILL_ROUTE_SKILLS_DIR: skillsDir,
  AGENTBOX_SKILL_ROUTE_REGISTERED_MANIFEST: '0',
  AGENTBOX_SKILL_ROUTE_USD_PER_MTOK_IN: '0',
  AGENTBOX_SYSTEM_ONE_PROXY: '1',
  AGENTBOX_SKILL_ROUTE_MIN_CONFIDENCE: o.minConf, // the confidence floor; 0 = off
  AGENTBOX_JEV_SKILL_VERIFY: o.verify,
  AGENTBOX_JEV_SKILL_INTENT: '0',
  AGENTBOX_JEV_SKILL_K: '3',
  AGENTBOX_JEV_SKILL_VETO_BELOW: '0',
  AGENTBOX_JEV_SKILL_LIST_AT_LEAST: '0.6',
  AGENTBOX_JEV_SKILL_BLIND_ADOPT_AT: '1.01',
};
if (!o.extras) env.AGENTBOX_SKILL_ROUTE_CLAUDE_DIR = '0'; // no synced/plugin skills: the tree alone is under test

// The library under test is the one beside this script's checkout, i.e. the tree being edited.
const lib = require(path.join(repo, 'config', 'hooks', 'lib', 'skill-route.cjs'));
const cfg = lib.config(env);
const candidates = lib.loadCandidates ? lib.loadCandidates(skillsDir) : null;
const offered = new Set(candidates ? Object.keys(candidates) : []);

const sets = o.cases.map(loadCases);
const rows = [];
for (const s of sets) {
  for (const c of s.rows) {
    // The hook's own call shape: retries 0, registeredOnly true (a no-op under scope "all").
    const r = await lib.route(c.prompt, cfg, { retries: 0, registeredOnly: true });
    const routed = r.outcome === 'routed';
    const pick = routed ? r.choice : `(${r.outcome}:${r.reason})`;
    const ok = routed && pick === c.truth;
    rows.push({ set: s.name, i: c.i, truth: c.truth, pick, ok, outcome: r.outcome, confidence: r.confidence ?? null,
      ms: r.ms ?? null, candidates: r.candidates ?? null, truthOffered: c.truth === 'none' || offered.has(c.truth),
      top3: (r.ranked || []).slice(0, 3).map(([n, p]) => [n, Number(p.toFixed(3))]),
      // every option the façade left with probability mass = the embedding shortlist the judge actually saw
      nz: (r.ranked || []).filter(([, p]) => p > 0).map(([n, p]) => [n, Number(p.toFixed(4))]), cls: c.cls });
    if (!o.quiet) console.log(`${ok ? 'ok  ' : 'MISS'} ${s.name}[${c.i}] truth=${c.truth} pick=${pick}${r.confidence != null ? ` (${r.confidence.toFixed(2)})` : ''}`);
  }
}

const summarise = (rs) => ({ n: rs.length, correct: rs.filter((r) => r.ok).length,
  accuracy: rs.length ? Number((rs.filter((r) => r.ok).length / rs.length).toFixed(4)) : null,
  failed: rs.filter((r) => r.outcome !== 'routed').length });
const perSet = Object.fromEntries(sets.map((s) => [s.name, summarise(rows.filter((r) => r.set === s.name))]));
const conf = new Map();
for (const r of rows) if (!r.ok) { const k = `${r.truth} -> ${r.pick}`; conf.set(k, (conf.get(k) || 0) + 1); }
const confusion = [...conf].sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0])).map(([k, n]) => ({ pair: k, count: n }));
const wrongWinners = {};
for (const r of rows) if (!r.ok && r.outcome === 'routed') wrongWinners[r.pick] = (wrongWinners[r.pick] || 0) + 1;

let rev = '';
try { rev = execFileSync('git', ['-C', repo, 'rev-parse', '--short', 'HEAD'], { encoding: 'utf8' }).trim(); } catch {}
const result = {
  label: o.label, when: new Date().toISOString(), repoRev: rev, skillsDir, candidatesOffered: offered.size,
  api: o.api, env: Object.fromEntries(Object.entries(env).filter(([k]) => k !== 'HOME')),
  overall: summarise(rows), perSet, confusion, wrongWinners, rows,
};
let flips = [];
if (o.baseline) {
  const prev = JSON.parse(fs.readFileSync(o.baseline, 'utf8'));
  const key = (r) => `${r.set}#${r.i}`;
  const pm = new Map(prev.rows.map((r) => [key(r), r]));
  flips = rows.filter((r) => pm.has(key(r)) && pm.get(key(r)).pick !== r.pick)
    .map((r) => ({ case: key(r), truth: r.truth, was: pm.get(key(r)).pick, now: r.pick }));
  result.vsBaseline = { file: o.baseline, changedPicks: flips.length, flips };
}
if (o.out) { fs.mkdirSync(path.dirname(path.resolve(o.out)), { recursive: true }); fs.writeFileSync(o.out, JSON.stringify(result, null, 2) + '\n'); }

console.log(`\nskills=${skillsDir} offered=${offered.size} api=${o.api}`);
for (const [n, s] of Object.entries(perSet)) console.log(`  ${n}: ${s.correct}/${s.n} = ${(100 * s.accuracy).toFixed(1)}%${s.failed ? ` (${s.failed} failed/skipped)` : ''}`);
console.log(`OVERALL ${result.overall.correct}/${result.overall.n} = ${(100 * result.overall.accuracy).toFixed(1)}%`);
const missing = rows.filter((r) => !r.truthOffered);
if (missing.length) console.log(`note: ${missing.length} cases have a truth skill not offered by this tree (unwinnable)`);
console.log('confusion (truth -> pick, count):');
for (const c of confusion) console.log(`  ${c.count}  ${c.pair}`);
if (o.baseline) console.log(`vs baseline: ${flips.length} picks changed`);
