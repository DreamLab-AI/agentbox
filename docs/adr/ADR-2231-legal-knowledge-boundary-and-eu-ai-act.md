---
id: ADR-2231
title: Legal concepts live in the ontology, dated law is read at the primary source, method lives in the skill; eu-ai-act joins uk-legal
date: 2026-12-04
decision_status: accepted
implementation_status: complete
activation_status: staged
supersedes: []
superseded_by: []
verified_commit: 2c7b3282469da77e410267e0fb1658e5b210b70a
verified_paths: [skills/citation-audit, skills/uk-legal, skills/eu-ai-act]
owner: jjohare
review_trigger: the next image build (eu-ai-act under /opt/agentbox/skills and the baked-tree parity case passing); the visionGraph legal-concept proposal being accepted, amended or rejected through its governance loop; a further amendment of Regulation (EU) 2024/1689 or a new consolidation of it; the Publications Office changing CELLAR content negotiation, its SPARQL model or the EU reuse notice; legislation.gov.uk publishing a commencement of the remaining Data (Use and Access) Act 2025 provisions; a routed turn about EU AI Act work landing on uk-legal, or UK law landing on eu-ai-act, in ~/.claude/skill-route.jsonl
repo: agentbox
domain: GOVERNANCE-capabilities
relates: [ADR-2230, ADR-2107, ADR-2129, ADR-2150, ADR-2192]
evidence_class: test
acceptance_boundary: "node --test over skills/eu-ai-act, skills/uk-legal, skills/citation-audit and skills/deep-research scripts passes offline; skills/lint-skills.sh and scripts/skill-count-check.js pass at 128 skills; a live eu-sources lookup of the AI Act names consolidation 02024R1689-20260727 and Regulation (EU) 2026/1744; the visionGraph slice passes the pinned ontomark v0.15.0 gate with 0 errors, unchanged warnings and 0 unsatisfiable classes. Not claimed: the baked-tree parity case (needs a rebuild) or publication of the corpus proposal (owner decision)."
---

# ADR-2231 — Legal concepts live in the ontology, dated law is read at the primary source, method lives in the skill; eu-ai-act joins uk-legal

## Context
- ADR-2230 put England and Wales legal method in `uk-legal` and `citation-audit`. Absorbing the rest of mike-workflows (tabular review, rule catchers, drafting, more review types, the EU AI governance and GDPR packs) would grow the skill references with domain knowledge that other skills and agents also need.
- The visionGraph corpus (ADR-2107; read through `ontology-augment`, written through `ontomark` and `vault propose`) already holds pages for UK GDPR, GDPR, the EU AI Act and some of its articles, the Data Protection Act 2018, DPIA and DPO. They are swarm-generated, carry no `verified` stamp, and some state dated or wrong law: `UK GDPR.md` says the Data (Use and Access) Act 2025 turns the DPO into a "Senior Responsible Individual" (the enacted Act's revised text contains no such phrase, and UK GDPR art 37 still requires a DPO), names a "UK data bridge framework" the Act does not contain, and calls UK GDPR "retained EU law", which is the term only for times up to the end of 2023 (Retained EU Law (Revocation and Reform) Act 2023, s 5: "assimilated law" after that).
- The EU AI Act was amended by Regulation (EU) 2026/1744 of 8 July 2026 (Digital Omnibus on AI); the current consolidation is CELEX 02024R1689-20260727 and moves the Annex III high-risk date to 2 December 2027 and the Annex I date to 2 August 2028 (art 113 as amended). Upstream triage material written before it gives the wrong dates. Recalled law is wrong in exactly the way that matters.
- The corpus is pure TBox (every page a class), changes through a governance loop slower than legislation, and publishes to a public site.

## Decision
1. **Three homes, one test each.**
   - *Ontology (visionGraph)*: legal concepts and their relations that are true without a date — Letter Before Claim is part of a Pre-Action Protocol; a Data Processing Agreement implements controller–processor obligations; a High Risk AI System is part of the EU AI Act; UK GDPR contrasts with GDPR. Pages may name where current law is read (a legislation.gov.uk or CELEX pointer) and never quote it as authority.
   - *Primary source at use*: anything with a date, period, threshold, commencement, application date, in-force status or pinpoint. `uk-sources.mjs` (legislation.gov.uk, Find Case Law) and the new `eu-sources.mjs` (Publications Office CELLAR) deliver it with the version read.
   - *Skill*: method, gates, scripts, checklist positions (what a good term looks like is a position, not a concept), column sets, templates and dated tables stamped with the provision and the date read (commencement in `uk-gdpr.md`, application dates in `eu-ai-act/references/triage.md`), which are re-read at use.
2. **The corpus is a lead, never a source.** A grounded ontology answer about law is treated like model memory: it can point to what to look up, never stand in for the lookup. `uk-legal` and `eu-ai-act` say so in their ground rules.
3. **`uk-legal` absorbs the rest of mike-workflows that applies in England and Wales**: tabular review (12 column sets and `scripts/tabular-findings.mjs`, which holds every cell quote to its own document and names a quote lifted from a neighbouring document), drafting (MSA, UK GDPR art 28 DPA, design partner templates written fresh for English law; draft-from-template; CP checklist), corporate and finance checklists (guarantee, shareholders' agreement, facility agreement, outsourcing, design partner, corporate approvals), a rule catcher for one filing (CPR, Practice Directions, court guides, judicial AI guidance), an in-their-own-words appendix workflow, and a UK GDPR reference covering the Data (Use and Access) Act 2025 provision by provision with commencement looked up. `uk-sources.mjs lookup --full` prints whole provisions.
4. **`eu-ai-act` is a separate skill**, because EU law has a different source and `uk-legal` excludes other jurisdictions. Its fetcher reads the current (or as-at) consolidation from CELLAR by content negotiation, lists the amending acts, steps back to an earlier consolidation or the Official Journal text when CELLAR does not serve one and says so, and records the EU reuse notice (Commission Decision 2011/833/EU). EUR-Lex's website challenges automated clients and is not used. The two skills name each other (ADR-2150).
5. **`citation-audit` extracts EU legislation** ("Regulation (EU) 2024/1689", "Regulation (EC) No 1907/2006", "Directive 95/46/EC", "Article 50 of the AI Act", "EU GDPR, art 28") as `eu-legislation` citations keyed by CELEX and article; existence is checked by the act number in the delivered title.
6. **Corpus changes are staged, gated and proposed, never pushed.** New concept pages and corrections to existing pages are built in a visionGraph worktree, gated with the pinned ontomark (v0.15.0, SHA-256 checked against `publish.yml`), and committed locally; publishing a `vault propose` event or pushing (which deploys the public site) waits for the owner.

## Consequences
- Domain knowledge the skills used to restate becomes reusable by every agent through `ontology-augment`; the skills stay method-sized and the dated material stays where it can be re-checked.
- The corpus inherits the legal concepts' maintenance: corrections to dated claims become removals plus a source pointer, not updated dates.
- `eu-ai-act` is a new skill (128 in the estate) with the full registration set; `uk-legal` grows by references, not by a new skill.
- The Digital Omnibus finding is the standing example for the boundary: any dated claim in the corpus is a defect, and a dated claim in a skill is a defect unless it names the provision and the date it was read, however recently written. Skills keep their dated tables in stamped appendices and re-read them at use.
- Upstream material not adopted: the jurisdiction packs other than the EU AI governance and GDPR packs' method, NIS2 triage, the Mike platform.

## Verification
- Tests, 2026-12-04: 70 pass offline across `eu-sources` (7), `uk-sources`, `tabular-findings`, `citation-audit` and `research-gates`. `lint-skills.sh` clean at 128 skills; `skill-count-check.js` ok; `routing-corpus.test.mjs` 16/17, the one failure being baked-tree parity on descriptions changed by ADR-2230 and this record, which clears at the next image build.
- Live smokes: `eu-sources.mjs lookup "AI Act" --article 113` and `lookup 02024R1689-20260727 --article 6` read the 2026-07-27 consolidation and name 32026R1744; `--as-at 2025-01-01` falls back to the Official Journal text and says the 2024-07-12 consolidation is not served; GDPR art 28 resolves. `uk-sources.mjs lookup "UK GDPR"` now resolves `--article 12A` (served at `article/12A.`), `--annex 1`, and reports art 77 as omitted.
- Corpus slice: visionGraph `feat/legal-concepts` commit caa3e9e60 (local, unpushed): 29 new draft pages and 35 corrections, plus a sweep of the touched pages that removed six further dated claims (Article 53's application date, GPAI and prohibition timelines, fine figures); dates remaining are only in footnote titles of cited sources. Pinned ontomark v0.15.0 (SHA-256 051d0ad6…, matching `publish.yml`): validate 9,847 knowledge pages, 0 errors, 25,673 warnings (baseline 9,818 / 0 / 25,673); repair bodies clean; conflicts 0; collision lint 0; plugins 0 findings; `gate --tier full` PASS, 0 unsatisfiable. `vault propose --dry-run`: one grouped proposal of 35 pages, reasoning certificates 877,315 → 878,834 derivations; not published.
- Found on the way: the image's baked `vault` 0.1.0 rejects the current visionGraph vocabulary (`working_types: invalid type: map, expected a set`); the same crate built from source accepts it. `vault propose` inside the container needs a rebuild.
- Unverified and marked so in the references: the DPDI Bill history of the "Senior Responsible Individual" (bills.parliament.uk refused automated access); privilege-waiver authority for disclosure to an AI provider; several House of Lords judgments Find Case Law does not serve; how authorities read art 113(c) for Chapter III Section 5.
