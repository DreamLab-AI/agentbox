---
name: uk-legal
description: "Legal work under the law of England and Wales for a qualified lawyer: contract review against checklists (NDA, MSA, DPA, employment, lease, guarantee, shareholders', facility, outsourcing) or a firm playbook; tabular review of many documents; drafting from templates (MSA, UK GDPR DPA, design partner); UK GDPR and the Data (Use and Access) Act 2025; redlines, issues lists, comparison and proofreading; letters before claim, disclosure, chronologies, premortems and the rules binding a filing; stress tests of advice. Every statute and case is looked up on legislation.gov.uk or Find Case Law, never recalled. Use for any UK contract, dispute or legal document. Not for checking a finished document's citations (citation-audit), EU AI Act work (eu-ai-act) or other jurisdictions."
license: "MIT AND Apache-2.0 (portions; see LICENSE)"
compatibility: "Claude Code and Codex. Node >= 18 for scripts/; network access to legislation.gov.uk and caselaw.nationalarchives.gov.uk for lookups. pandoc and pdftotext (baked) read .docx and .pdf."
section: Legal and Document Verification
metadata:
  upstream: "https://github.com/open-legal-products/mike-workflows (MIT; includes the EU GDPR pack by Wiesław Mazur / MateMatic Solutions, adapted to UK law); https://github.com/lawvable/awesome-legal-skills (Andrew Bird's UK litigation skills; Apache-2.0 followed)"
  adaptation: "England and Wales adaptation of jurisdiction-neutral and UK litigation workflows; authorities verified against primary sources on 2026-12-04."
related_skills:
  - citation-audit
  - eu-ai-act
  - ontology-augment
  - prose-sanitiser
  - web-researcher
triggers:
  - uk contract review
  - english law
  - letter before claim
  - review this nda
  - playbook review
  - tabular review
  - uk gdpr
---

# UK legal (England and Wales)

Legal workflows under the law of England and Wales, adapted from the open-source Mike workflows (MIT) and Andrew Bird's UK litigation skills (Apache-2.0), with full credits in `LICENSE` and at the head of each reference.

**This supports a qualified lawyer and does not replace one.** The agent drafts, reviews and checks; it never sends, serves, files or signs, and every output is a working document for the responsible lawyer. Say so if the user appears to be acting without one on a matter of consequence.

## Ground rules

1. ⛔ **Authorities are delivered, not remembered.** Before a statute, provision or case appears in anything the user will rely on, look it up and read it ([references/authorities.md](references/authorities.md)). Model memory is a lead, never a source, and so is the ontology: a concept page reached through `ontology-augment` can tell you what to look up and how ideas relate, never what the law currently says (ADR-2231). A reference you could not deliver is marked unverified in the text.
2. **Currency is part of the lookup**: extent, in force, amendments not yet applied, and the version in force on the matter's date. Where an area is mid-change (staged commencement of the Employment Rights Act 2025; Data (Use and Access) Act 2025 amendments to data protection law), check the specific provision and say what you checked.
3. **England and Wales by default.** Flag Scotland, Northern Ireland and devolved Welsh law where they differ, and say local advice is needed.
4. **Who do we act for?** Ask before any review or draft that takes a side.
5. **Client confidentiality.** Client documents stay in the session and on local disk. Do not send privileged or personal material to an external model, consultant or search service; pseudonymise first if the user asks for an outside view. Do not store client facts in shared memory.
6. **Before anything with citations goes out**, run `citation-audit` (profile `uk`).

## Route the task

| Task | Read |
|---|---|
| Review a contract against standard positions | [references/contract-review.md](references/contract-review.md) (method) + [references/review-checklists.md](references/review-checklists.md) (NDA, MSA, DPA, employment, commercial lease) or [references/review-checklists-corporate.md](references/review-checklists-corporate.md) (guarantee, shareholders' agreement, facility agreement, outsourcing, design partner, corporate approvals) |
| Read many documents against the same questions (data room, lease portfolio, change of control, first-pass disclosure) | [references/tabular-review.md](references/tabular-review.md) + a column set in [references/columns/](references/columns/) |
| Draft a services agreement, a UK GDPR data processing agreement or a design partner agreement; edit a firm precedent; a conditions precedent checklist | [references/drafting.md](references/drafting.md) + [assets/](assets/) |
| UK GDPR, DPA 2018, PECR and the Data (Use and Access) Act 2025: DPIA, records of processing, breach, DSARs | [references/uk-gdpr.md](references/uk-gdpr.md) |
| Review against the firm's or client's own playbook; compile a negotiation guide into a playbook | [references/contract-review.md](references/contract-review.md) (playbook mode) |
| Counterparty redline, issues list, compare two documents, extract key terms, proofread | [references/negotiation.md](references/negotiation.md) |
| Letter before claim, disclosure list, litigation chronology, case premortem | [references/litigation.md](references/litigation.md) |
| Every rule that binds one filing (CPR, Practice Directions, court guide, judge's directions, AI guidance) | [references/rule-catcher.md](references/rule-catcher.md) |
| A court appendix of the judges' own words on the principle a case turns on | [references/in-their-own-words.md](references/in-their-own-words.md) |
| How will a judge read this; what will the other side say; is this advice ready to send | [references/verification.md](references/verification.md) |
| Find, check or cite a statute or case; is it in force; does it extend to Scotland | [references/authorities.md](references/authorities.md) |
| Check every citation and quotation in a finished document | the `citation-audit` skill, with sources from `scripts/uk-sources.mjs fetch` |
| EU AI Act: is it an AI system, prohibited, high-risk, GPAI; what applies when | the `eu-ai-act` skill |
| Return suggested language as tracked changes in Word | Claude Code's Anthropic `docx` skill where the harness offers it (not an estate skill; Codex lacks it); otherwise the redline table for the lawyer to apply |

## Tools

```bash
UK="node skills/uk-legal/scripts/uk-sources.mjs"          # /opt/agentbox/skills/... in the image
$UK lookup "Unfair Contract Terms Act 1977" --section 11  # extent, currency, unapplied amendments, text preview
$UK lookup "UK GDPR" --article 28 --full                  # the whole provision, when its wording is relied on
$UK lookup "UK GDPR" --annex 1                            # annexes; inserted articles (--article 12A) resolve too
$UK lookup "[2019] UKSC 32"                               # title, date, paragraphs
$UK fetch <matter> [--as-at YYYY-MM-DD]                   # deliver a document's authorities for citation-audit
node skills/uk-legal/scripts/review-findings.mjs <contract> <findings.json> --scope full|issues   # playbook review gate
node skills/uk-legal/scripts/tabular-findings.mjs <docs-dir> <review.json> --columns skills/uk-legal/references/columns/<type>.yaml   # tabular review gate
pandoc skills/uk-legal/assets/<template>.md -o draft.docx  # a template as a Word document
```

Sources and their terms: legislation.gov.uk (Open Government Licence v3.0); Find Case Law (Open Justice Licence: one judgment per citation, never bulk searching, which needs The National Archives' separate licence). BAILII, Westlaw and Lexis are manual: the user downloads.

## Output conventions

- UK English; OSCOLA citations (`Tillman v Egon Zehnder Ltd [2019] UKSC 32 at [87]`; `Unfair Contract Terms Act 1977, s 11(1)`).
- Quotations exact, in single quotation marks, omissions `…`, insertions `[ ]`.
- Reviews in the table formats the references set; clause references on every row.
- Public-facing prose (articles, client guides) goes through `prose-sanitiser` before it leaves.

## What was left out

Mike's Finnish, German, Polish, Singapore, Australian and Chinese packs, the NIS2 triage, US litigation workflows, and the platform itself (Supabase, Word add-in, multi-tenant playbook storage), which this estate does not need: the method is kept, the hosting is not.
