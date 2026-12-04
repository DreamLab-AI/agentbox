---
name: uk-legal
description: "Legal work under the law of England and Wales for a qualified lawyer: contract review against built-in checklists (NDA, services/MSA, DPA under UK GDPR, employment, commercial lease) or a firm's own playbook; redline reduction, issues lists, comparison, key terms and proofreading; letters before claim, disclosure lists, chronologies and case premortems; and stress tests of advice, skeletons and submissions. Every statute and case is looked up on legislation.gov.uk or Find Case Law, with extent and currency checked, never recalled. Use for any UK contract, dispute or legal document. Not for checking the citations of a finished document (citation-audit) or other jurisdictions."
license: "MIT AND Apache-2.0 (portions; see LICENSE)"
compatibility: "Claude Code and Codex. Node >= 18 for scripts/; network access to legislation.gov.uk and caselaw.nationalarchives.gov.uk for lookups. pandoc and pdftotext (baked) read .docx and .pdf."
section: Legal and Document Verification
metadata:
  upstream: "https://github.com/open-legal-products/mike-workflows (MIT); https://github.com/lawvable/awesome-legal-skills (Andrew Bird's UK litigation skills; Apache-2.0 followed)"
  adaptation: "England and Wales adaptation of jurisdiction-neutral and UK litigation workflows; authorities verified against primary sources on 2026-12-04."
related_skills:
  - citation-audit
  - prose-sanitiser
  - web-researcher
triggers:
  - uk contract review
  - english law
  - letter before claim
  - review this nda
  - playbook review
---

# UK legal (England and Wales)

Legal workflows under the law of England and Wales, adapted from the open-source Mike workflows (MIT) and Andrew Bird's UK litigation skills (Apache-2.0), with full credits in `LICENSE` and at the head of each reference.

**This supports a qualified lawyer and does not replace one.** The agent drafts, reviews and checks; it never sends, serves, files or signs, and every output is a working document for the responsible lawyer. Say so if the user appears to be acting without one on a matter of consequence.

## Ground rules

1. ⛔ **Authorities are delivered, not remembered.** Before a statute, provision or case appears in anything the user will rely on, look it up and read it ([references/authorities.md](references/authorities.md)). Model memory is a lead, never a source. A reference you could not deliver is marked unverified in the text.
2. **Currency is part of the lookup**: extent, in force, amendments not yet applied, and the version in force on the matter's date. Where an area is mid-change (staged commencement of the Employment Rights Act 2025; Data (Use and Access) Act 2025 amendments to data protection law), check the specific provision and say what you checked.
3. **England and Wales by default.** Flag Scotland, Northern Ireland and devolved Welsh law where they differ, and say local advice is needed.
4. **Who do we act for?** Ask before any review or draft that takes a side.
5. **Client confidentiality.** Client documents stay in the session and on local disk. Do not send privileged or personal material to an external model, consultant or search service; pseudonymise first if the user asks for an outside view. Do not store client facts in shared memory.
6. **Before anything with citations goes out**, run `citation-audit` (profile `uk`).

## Route the task

| Task | Read |
|---|---|
| Review a contract against standard positions | [references/contract-review.md](references/contract-review.md) (method) + [references/review-checklists.md](references/review-checklists.md) (per contract type) |
| Review against the firm's or client's own playbook; compile a negotiation guide into a playbook | [references/contract-review.md](references/contract-review.md) (playbook mode) |
| Counterparty redline, issues list, compare two documents, extract key terms, proofread | [references/negotiation.md](references/negotiation.md) |
| Letter before claim, disclosure list, litigation chronology, case premortem | [references/litigation.md](references/litigation.md) |
| How will a judge read this; what will the other side say; is this advice ready to send | [references/verification.md](references/verification.md) |
| Find, check or cite a statute or case; is it in force; does it extend to Scotland | [references/authorities.md](references/authorities.md) |
| Check every citation and quotation in a finished document | the `citation-audit` skill, with sources from `scripts/uk-sources.mjs fetch` |
| Return suggested language as tracked changes in Word | Claude Code's Anthropic `docx` skill where the harness offers it (not an estate skill; Codex lacks it); otherwise the redline table for the lawyer to apply |

## Tools

```bash
UK="node skills/uk-legal/scripts/uk-sources.mjs"          # /opt/agentbox/skills/... in the image
$UK lookup "Unfair Contract Terms Act 1977" --section 11  # extent, currency, unapplied amendments, text
$UK lookup "[2019] UKSC 32"                               # title, date, paragraphs
$UK fetch <matter> [--as-at YYYY-MM-DD]                   # deliver a document's authorities for citation-audit
node skills/uk-legal/scripts/review-findings.mjs <contract> <findings.json> --scope full|issues   # playbook review gate
```

Sources and their terms: legislation.gov.uk (Open Government Licence v3.0); Find Case Law (Open Justice Licence: one judgment per citation, never bulk searching, which needs The National Archives' separate licence). BAILII, Westlaw and Lexis are manual: the user downloads.

## Output conventions

- UK English; OSCOLA citations (`Tillman v Egon Zehnder Ltd [2019] UKSC 32 at [87]`; `Unfair Contract Terms Act 1977, s 11(1)`).
- Quotations exact, in single quotation marks, omissions `…`, insertions `[ ]`.
- Reviews in the table formats the references set; clause references on every row.
- Public-facing prose (articles, client guides) goes through `prose-sanitiser` before it leaves.

## What was left out

Mike's Finnish, German, Polish, Singapore, Australian, Chinese and EU-specific packs, US litigation workflows, and the platform itself (Supabase, Word add-in, multi-tenant playbook storage), which this estate does not need: the method is kept, the hosting is not.
