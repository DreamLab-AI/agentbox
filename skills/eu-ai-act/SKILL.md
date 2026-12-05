---
name: eu-ai-act
description: "EU Artificial Intelligence Act (Regulation (EU) 2024/1689, as amended by the Digital Omnibus on AI, Regulation (EU) 2026/1744) work for a qualified lawyer or compliance lead at a UK or other organisation that builds, sells or deploys AI touching the EU market: an eight-step triage (AI system, prohibited practices, high-risk, general-purpose AI, transparency, operator role, territorial reach, dated obligation map) ending in a triage card; obligations by role and risk class, with AI literacy, fundamental rights impact assessment against a DPIA, registration and penalties; and a privilege preflight before client material goes into an external AI tool. Articles and dates are read from the consolidated text, never recalled. Not for UK law, including UK GDPR automated decisions (uk-legal), or checking the citations of a finished document (citation-audit)."
license: "MIT"
compatibility: "Claude Code and Codex. Node >= 18 for scripts/; network access to publications.europa.eu (the Publications Office CELLAR) for lookups. EUR-Lex's own website blocks automated clients, so lookups go through CELLAR."
section: Legal and Document Verification
metadata:
  upstream: "https://github.com/open-legal-products/mike-workflows (MIT): eu-ai-governance-pack/eu-ai-act-triage and eu-ai-governance-pack/privilege-preflight by Wieslaw Mazur / MateMatic Solutions; finnish-law-pack (Aku Nikkola, MIT) consulted for structure only"
  adaptation: "Rebuilt for UK-based organisations with EU exposure; every article, date and threshold re-read on 2026-12-04 against the consolidated text CELEX 02024R1689-20260727 (which includes Regulation (EU) 2026/1744); privilege preflight rewritten for English law."
related_skills:
  - uk-legal
  - citation-audit
triggers:
  - eu ai act
  - ai act triage
  - is this high-risk under the ai act
  - digital omnibus on ai
  - provider or deployer ai act
  - ai act obligations
  - gpai systemic risk
  - privilege preflight
---

# EU AI Act

Triage and obligation work under Regulation (EU) 2024/1689 (the AI Act), adapted from the open-source Mike workflows (MIT) and rebuilt for organisations in the United Kingdom, and elsewhere outside the Union, whose AI reaches the EU market. Credits are in `LICENSE` and at the head of each reference.

**This supports a qualified lawyer or compliance lead and does not replace one.** The agent classifies, drafts and checks; it never registers a system, notifies an authority, signs a declaration or sends anything. Every output is a working document for a human decision. Say so if the user appears to be acting without one on a matter of consequence.

## Who it serves

A solicitor, in-house counsel or compliance lead who must decide whether the AI Act reaches a product or a procurement, how it classifies, which role the organisation holds and what follows, with dates. The common cases: a UK vendor selling an AI feature to EU customers; a UK deployer using a third-party model on EU data subjects or for EU decisions; an inventory of systems needing a first classification each; a UK law firm using AI tools on client material.

## Ground rules

1. ⛔ **Text is fetched, never recalled.** Before an article, paragraph, point, annex entry, date or threshold appears in anything the user will rely on, read it in the consolidated text, CELEX `02024R1689-20260727` ([references/triage.md](references/triage.md), step 0). The 2024 original is stale in many places (the Digital Omnibus changed the application dates, Article 4, Article 5, Article 6, Article 25, Article 27, the penalties and more). Model memory is a lead, never a source. A provision you could not read is marked `unverified` and can never support a "the Act does not apply" determination.
2. **Dates are checked against Article 113 as amended, and against the matter's date.** Compute APPLYING or FUTURE from the triage date; never copy a status from older material. Article 113 and Article 111 are the date authorities; the chapter table is in `triage.md`.
3. **Guidelines, codes and implementing acts are fetched, not assumed.** Commission guidelines are not binding but state the Commission's interpretation; check each is final or draft before relying on it (`triage.md`, step 0 and appendix).
4. **The UK has no AI Act.** As at 2026-12-04 a title search of legislation.gov.uk found no UK statute of that kind. UK work, including UK GDPR articles 22A to 22D on automated decision-making and the Data Protection Act 2018 code-of-practice regulations (SI 2026/425), routes to `uk-legal`. Whether and how the AI Act applies in Northern Ireland is not addressed here and is unverified: route it to `uk-legal` and say local advice is needed.
5. **Who do we act for, and in which role?** Ask before any classification that takes a side. The same organisation can be provider for one system and deployer for another.
6. **Client confidentiality.** Run the privilege preflight ([references/privilege-preflight.md](references/privilege-preflight.md)) before client-matter content goes to any external model, consultant or search service. Do not store client facts in shared memory.
7. **Before anything with citations goes out**, run `citation-audit`, with the AI Act articles delivered by `eu-sources.mjs fetch`.

## Route the task

| Task | Read |
|---|---|
| Does the Act apply to this system or organisation; how does it classify; what is our role | [references/triage.md](references/triage.md) |
| What must a provider, deployer, importer, distributor, GPAI provider owe, and from when | [references/obligations.md](references/obligations.md) (role and class matrix) |
| AI literacy, FRIA against DPIA, registration, penalties | [references/obligations.md](references/obligations.md) |
| What exactly did the Digital Omnibus change | [references/obligations.md](references/obligations.md) (Omnibus change list) |
| May this content be pasted into an external AI tool | [references/privilege-preflight.md](references/privilege-preflight.md) |
| UK GDPR, UK contracts, UK disputes, UK automated-decision rules | the `uk-legal` skill |
| Check every citation and quotation in a finished document | the `citation-audit` skill |

## Tools

```bash
EU="node skills/eu-ai-act/scripts/eu-sources.mjs"          # /opt/agentbox/skills/... in the image
$EU lookup 02024R1689-20260727 --article 6                 # consolidated AI Act, article text with amendment markers
$EU lookup 32026R1744 --article 1                          # the Digital Omnibus, as published
$EU fetch <matter>                                         # deliver a document's authorities for citation-audit
```

Sources and their terms: the Publications Office of the European Union (CELLAR, `publications.europa.eu/resource/celex/<CELEX>`) for EU legal texts; the Commission's Shaping Europe's digital future pages for guidelines and codes. EU legal texts on EUR-Lex are reusable with acknowledgement under Commission Decision 2011/833/EU, but only the authentic Official Journal text is legally binding and the consolidated version is a documentation tool (wording and caveats in `triage.md`, appendix). UK sources are fetched with `uk-legal`'s `uk-sources.mjs`.

## Output conventions

- UK English. Cite the Act as `AI Act, art 6(2)` and give the consolidation at least once per document: `consolidated text of 27 July 2026 (CELEX 02024R1689-20260727)`. Cite the amending act as `Regulation (EU) 2026/1744, art 1(7)`. Annexes: `AI Act, Annex III, point 4(a)`.
- Quotations exact, in single quotation marks, omissions `…`, insertions `[ ]`.
- Status words are computed against the stated triage date: APPLYING or FUTURE. The only tag for an unread provision is `unverified`.
- The triage card follows the format in `triage.md`. It is a draft classification for human approval, not a legal opinion.
- Public-facing prose (articles, client guides) goes through `prose-sanitiser` before it leaves.

## What was left out

The upstream pack's NIS2 triage (a separate directive, out of scope), the Finnish-language workflows (structure consulted only), national-transposition and Member State authority detail (the AI Act is a regulation, but the designation of national authorities and penalty rules is national and was not researched), and the platform plumbing. The privilege preflight is rebuilt for English law rather than the upstream's continental frame.
