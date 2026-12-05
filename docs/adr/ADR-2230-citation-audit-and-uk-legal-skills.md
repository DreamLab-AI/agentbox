---
id: ADR-2230
title: Citation audit and England and Wales legal work are two skills whose authorities are delivered from primary sources, never recalled
date: 2026-12-04
decision_status: accepted
implementation_status: complete
activation_status: staged
supersedes: []
superseded_by: []
verified_commit: 6ff2f3ea8ee6b183ddc02f0fced5702e6370f02c
verified_paths: [skills/citation-audit, skills/uk-legal]
owner: jjohare
review_trigger: the next image build (both skills under /opt/agentbox/skills and the baked-tree parity case in tests/system-one passing); legislation.gov.uk or Find Case Law changing their URI scheme, XML shape or reuse terms; The National Archives changing what the Open Justice Licence treats as computational analysis; an upstream mike-workflows or awesome-legal-skills release changing an adapted workflow; a routed turn about writing a research brief landing on citation-audit, or about generic web research landing on uk-legal, in ~/.claude/skill-route.jsonl
repo: agentbox
domain: GOVERNANCE-capabilities
relates: [ADR-2091, ADR-2150, ADR-2192, ADR-2202]
evidence_class: test
acceptance_boundary: "Node tests for the three scripts pass offline (citation-audit 18, uk-sources 9, review-findings 3), deep-research's gate suite stays green (26), skill lint, count and routing-table checks pass, and a live end-to-end audit of a sample advice note against legislation.gov.uk and Find Case Law produced the expected RED, AMBER and pinpoint findings, and a self-audit of the six uk-legal references found all 45 authorities they name in the primary sources (0 RED; 12 AMBER: 9 with amendments not yet applied to the published text, 3 Scotland-only Acts cited as Scots law). Legal content was checked against primary sources on 2026-12-04 and is a point-in-time check, not a guarantee of currency. No routing-accuracy figure is claimed for the seven new labelled cases; the baked-tree parity case fails until the image is rebuilt."
---

# ADR-2230 — Citation audit and England and Wales legal work are two skills whose authorities are delivered from primary sources, never recalled

## Context
- The estate could check that a reference exists (web-researcher) and gate its own briefs for fabricated quotations (deep-research), but nothing audited a document someone else wrote: a brief, advice, report or AI draft.
- open-legal-products/mike-workflows (MIT) publishes about 190 portable legal SKILL.md files. Lee Czocher's *Verity: the Hallucination Audit* is the strongest: sources delivered, quotations matched by script, cost-ordered rounds, a person ruling only on exceptions. The rest are jurisdiction packs (Finland, Germany, Poland, Singapore, Australia, China, EU) and jurisdiction-neutral reviews; none covers the UK.
- Andrew Bird's England and Wales litigation skills (lawvable/awesome-legal-skills) cover pre-action letters, disclosure, chronologies and premortems. Their SKILL.md frontmatter says MIT and their READMEs say Apache-2.0.
- Free official UK sources exist with APIs: legislation.gov.uk (Open Government Licence v3.0) and Find Case Law (Open Justice Licence; "programmatic searching in bulk" is computational analysis needing TNA's separate free licence). BAILII blocks automated clients.

## Decision
1. **`citation-audit`** is a domain-neutral port of Verity with an executable matcher (`scripts/citation-audit.mjs`): sources delivered to disk, matched exact → segmented (marked ellipses and brackets, in order) → fuzzy (removed qualifiers named) → whole-corpus search before anything is flagged; existence by the source's own title; paragraph pinpoint range; rounds with approval gates; Flag/Research/Pass rulings with precedents; a versioned, severity-sorted report regenerated from disk that refuses to write if a row fails to trace. It reuses `normaliseText` from deep-research's gates so the two fabricated-quote checks cannot disagree.
2. **`uk-legal`** is one router skill for England and Wales with depth in references: contract review (checklist and firm-playbook modes, Mike's review method), five per-type checklists, negotiation workflows, litigation workflows, a four-rung verification gradient, and an authorities guide. Every authority it names is looked up with `scripts/uk-sources.mjs` (extent, in-force status, amendments not yet applied, point-in-time), never recalled; the references carry a dated appendix of what was checked. A playbook review is held to the contract by `scripts/review-findings.mjs` (verbatim quotes, the six statuses, edit rules, issues-only scope).
3. Find Case Law is used within its licence: one judgment per neutral citation by URI, never its search API, capped at 40 per matter; anything else (law reports, Scottish and NI courts, BAILII, subscriptions) goes to a manual pull list.
4. Licences are carried, not flattened: MIT upstream notices in each skill's `LICENSE`; Apache-2.0 for the portions derived from Larissa Meredith-Flister's skills (via Wiesław Mazur's adaptations) and for Andrew Bird's skills, whose conflicting declarations are resolved by following the stricter terms. AGPL and CC BY-NC-ND material in awesome-legal-skills is not used.
5. Neither skill is added to `registered-skills.txt`; the router offers both (ADR-2192). Neighbours `deep-research` and `web-researcher` gain one when-not pointer each (ADR-2150).

## Consequences
- A document with citations can be audited before it goes out, in any domain; UK sources arrive with provenance and licence recorded per file.
- Legal content dates: statutes amend and commence (the Employment Rights Act 2025 commences in stages; the Data (Use and Access) Act 2025 has prospective provisions). The skills tell the agent to look up currency at use; the references' appendices are a dated check, and the review trigger above names the events that require a re-check.
- The scripts are Node, not Rust, to share the deep-research normaliser and match the neighbouring skill gates; a Rust port would duplicate the normaliser and split the two checks.
- Upstream jurisdiction packs and the Mike platform itself are not ported. Larissa Meredith-Flister's AGPL-licensed skills (agentbox is AGPL-3.0-only, so they could be) are left for a separate decision.
- The baked-tree parity case in `tests/system-one/routing-corpus.test.mjs` fails until the image is rebuilt, as for any description change.

## Verification
- `node --test skills/citation-audit/scripts/citation-audit.test.mjs skills/uk-legal/scripts/*.test.mjs skills/deep-research/scripts/research-gates.test.mjs`
- `bash skills/lint-skills.sh`; `node scripts/skill-count-check.js`; `node skills/gen-routing-table.mjs --check`
- Self-audit: the six uk-legal references concatenated and run through `citation-audit` (`extract --profile uk`, `uk-sources.mjs fetch`, `deliver`, `match`): 45 citations, 45 delivered, 0 RED.
- Live: `uk-sources.mjs lookup` for `[2015] UKSC 67`, `[2019] UKSC 32`, `[2013] EWHC 111 (QB)`, UCTA 1977 ss 2 and 11, UK GDPR art 28, DPA 2018 s 170, WTR 1998 reg 4, MSA 2015 s 54; and an end-to-end audit of a sample note (one verbatim, one altered, one fabricated quotation, one out-of-range pinpoint), all classified as expected.

## Scoped source check — 2026-12-04 (ADR-2231)
Reviewed at `6ff2f3ea8ee6b183ddc02f0fced5702e6370f02c`. `citation-audit` gains EU legislation extraction
(`eu-legislation`, keyed by CELEX); `uk-legal` gains references, templates,
`tabular-findings.mjs`, and `uk-sources.mjs` `--full`, `--annex`, the
trailing-full-stop retry and omitted-text detection, each with a test. The
two skills' decisions here are unchanged: authorities are still delivered
from primary sources and the matcher is unchanged for UK citations. Tests
pass (70).
