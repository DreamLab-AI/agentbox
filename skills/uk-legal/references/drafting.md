# Drafting method (England and Wales)

Adapted from the mike-workflows `msa-draft`, `dpa-draft`, `design-partner-draft`, `draft-from-template` and `cp-checklist-draft` workflows (Open Legal Products, MIT, https://github.com/open-legal-products/mike-workflows; the msa-draft and dpa-draft authors are credited there). The intake method, the "edit a copy" rule and the CP checklist idea come from upstream; the templates in `assets/` are new England and Wales texts written for this skill, not copies of the upstream US/EU-style documents. Authorities in this file were looked up on 2026-12-04 (see the appendix).

Loaded from `uk-legal/SKILL.md`. This supports a qualified lawyer's drafting and does not replace it. The agent drafts; it never sends, signs, serves or shares a draft with the counterparty.

Contents: 1 Before drafting · 2 Intake · 3 Template or precedent · 4 Drafting conventions · 5 Self-check pass · 6 Producing Word · 7 The three templates · 8 CP checklist for a facility agreement · 9 Handing back · Appendix.

---

## 1. Before drafting

1. **Who do we act for?** Ask. The templates are a balanced starting point with a supplier lean (MSA) or a vendor lean (design partner); each carries notes for the other side. Take the client's side explicitly and say so at the top of the cover note.
2. **Is a firm precedent or playbook available?** If so, it beats the bundled template (section 3). The bundled templates are a fallback, not "market standard".
3. **Business-to-business only.** The templates assume both parties act in the course of a business. If a party is a consumer, the Consumer Rights Act 2015 replaces much of the Unfair Contract Terms Act 1977 and these templates are the wrong base. Say so and stop.
4. **Governing law.** The templates are for the law of England and Wales. If the deal is cross-border, flag local mandatory law, the possible application of UCTA s 26 (international supply contracts of goods) and, for personal data, EU GDPR where the counterparty or data subjects are in the EEA. A UK GDPR DPA does not satisfy EU GDPR on its own.
5. **What is out of scope.** Tax, employment (TUPE on a services change), sector regulation (FCA, NHS), export control and public procurement are flagged, not drafted.

## 2. Intake

Use what the user has already said; do not ask twice. Ask the remaining questions in short, related groups, explain choices in plain language, then confirm a decision summary before drafting. Record each answer as one of three things: **fact** (stated), **recommended** (our suggestion, not yet approved) or **approved** (the user has confirmed it). Never invent a party name, a number, a date or an operational promise.

Common to every document:

| Group | Ask |
|---|---|
| Parties | Full legal names, company numbers, registered offices, whether a company, LLP, partnership or individual; who signs and how (see Companies Act 2006, s 44, for execution by a company); group companies that will receive services or data. |
| Our side | Which party is the client; any playbook or precedent; non-negotiables; walk-away points. |
| Deal | One-line description; start date; term; value; whether it sits under an existing agreement; companion documents (NDA, DPA, SOW, order form). |
| Money | Charges, currency, VAT, invoicing, payment period, expenses, price review. |
| Risk | Insurance actually carried (limits, cover), appetite for caps, any statutory or regulatory constraint. |
| Process | Who approves, deadline, whether the output goes to the counterparty or stays internal. |

Material choices are **never defaulted silently**. Each of the following needs an explicit answer before it is drafted as operative text: ownership of bespoke deliverables; any right to reuse or train on customer data; regulated or special-category data; indemnity scope; any uncapped or super-capped liability; service levels, uptime, security or insurance promises that depend on what the business can actually deliver; termination for convenience. If the user cannot decide, draft the options in the document as bracketed alternatives (section 4) and mark them non-operative.

Where free-text notes conflict with a structured answer, follow the structured answer and flag the conflict.

## 3. Template or precedent

### Starting from a firm precedent or an uploaded template (draft-from-template)

1. **Copy first.** Copy the file (`cp precedent.docx matter-xyz-v1.docx`) and edit the copy. Never edit, rename or overwrite the original. If you cannot copy, stop.
2. **Edit in place; do not rebuild.** Do not recreate the document from extracted text. Keep its styles, numbering, section order, headers, footers, schedules and signature blocks unless the user asks for a change.
3. **Preserve the architecture.** Keep defined terms, clause numbering and cross-references consistent. If you insert or delete a clause, re-check every cross-reference to it and every later number that moves.
4. **Replace placeholders from facts.** Do not invent a missing fact: ask, or leave a visible bracketed placeholder and list it.
5. **Remove only what the user has resolved.** Where the precedent offers options, pick the chosen option and delete the others, their labels and their notes, but only after the user has confirmed the choice.
6. **Return the same format** as the original (a `.docx` in, a `.docx` out). If you cannot edit Word safely, deliver an edit plan keyed to exact anchor text and say the document was not modified.

If the document has tracked changes or comments, preserve them; do not accept or reject anything.

### Starting from a bundled template (`assets/`)

The three bundled Markdown templates are the fallback. Copy the file into the matter folder under a new name, then fill it. Each template opens with a comment block giving its date and provenance; keep that block in the working draft and strip it from the clean copy only when the lawyer says so.

## 4. Drafting conventions

- **UK English; OSCOLA.** `Unfair Contract Terms Act 1977, s 11(1)`; `Cavendish Square Holding BV v Makdessi [2015] UKSC 67 at [32]`. Cite statutes in drafting notes only; the operative text refers to "the Data Protection Legislation" and similar defined terms, not to section numbers that may be renumbered.
- **Fields** are square-bracketed: `[Supplier]`, `[30] days`. A number in brackets is a proposal for the lawyer to confirm. An empty field is `[●]`.
- **Options** are bracketed alternatives with a letter: `[Option A: ...] [Option B: ...]`. Each carries a drafting note that says who it favours.
- **Drafting notes** are blockquotes beginning `> Drafting note:`. They explain the choice, name the authority (looked up) and say what changes if we act for the other side. They are for the lawyer and are stripped from any copy that goes out.
- **Defined terms.** Capitalised, defined once, in clause 1 or at first use in bold with the definition in brackets, and used consistently afterwards. Do not define a term you do not use. Do not use a capitalised term you have not defined.
- **Numbering.** `1.`, `1.1`, `(a)`, `(i)`. Cross-refer by number ("clause 11.3"), never "above" or "below".
- **Plain structure.** One obligation per sub-clause. State who must do what and by when. Prefer "must" to "shall"; use it consistently.
- **Boilerplate consistency.** Notices, assignment, variation, waiver, severance, counterparts, third-party rights and governing law must be the same across the MSA, each SOW and the DPA, or the precedence clause must say which wins.
- **No stray names.** Search for client names from earlier matters and for the template's own placeholder names before delivery.

## 5. Self-check pass

Run this before handing anything back. Record the result in the cover note.

1. **Defined terms.** Every capitalised term is defined once and used; every definition is used. Quick check: list capitalised multi-letter words and compare with the definitions.
   ```bash
   grep -oE '\b[A-Z][a-z]+( [A-Z][a-z]+)*\b' draft.md | sort | uniq -c | sort -rn | head -80
   ```
2. **Cross-references resolve.** Search for "clause [0-9]", "Schedule [0-9]", "paragraph [0-9]" and "Annex [0-9]" and check each target exists and says what the reference claims.
   ```bash
   grep -noE '(clause|Clause|Schedule|Annex|paragraph) [0-9A-Z]+(\.[0-9]+)*(\([a-z]+\))?' draft.md
   ```
3. **No orphan placeholders.** Every `[...]` field is either filled or deliberately left and listed in the open-points table. Remaining drafting notes and option labels are listed too.
   ```bash
   grep -nE '\[[^]]*\]|Drafting note|Option [A-Z]' draft.md
   ```
4. **Numbers agree** wherever they appear: parties, dates, percentages, caps, periods, notice periods, and the same figure in a clause and in a Schedule.
5. **Companion documents.** The MSA cross-refers to the DPA and each SOW, the DPA to the MSA, and the order of precedence is the same in both.
6. **Boilerplate consistent** (section 4) and the governing law and jurisdiction clauses match across documents.
7. **Statutory floors respected.** Check against the template's own list: UCTA (limitation clauses), Late Payment Act (interest and payment days), Insolvency Act 1986, s 233B (insolvency termination), Contracts (Rights of Third Parties) Act 1999, UK GDPR art 28(3) elements (a)-(h).
8. **Formatting.** After conversion, open the output, check numbering, tables and the signature block (section 6).

If a check cannot be done (for instance no Word renderer is available), say so rather than implying it passed.

## 6. Producing Word

The Markdown templates convert with pandoc (baked in the image):

```bash
pandoc msa-template.md -o matter-xyz-msa.docx                       # default styles
pandoc msa-template.md --reference-doc firm-styles.docx -o out.docx # firm styles (headings, body, numbering)
pandoc out.docx -t markdown -o roundtrip.md                          # read back and diff against the source
```

Notes:

- Clause numbers in the templates are typed as text, so they survive conversion exactly; pandoc does not generate legal numbering. If the firm wants automatic multilevel numbering, apply it in the `--reference-doc` styles or in Word afterwards and re-check every cross-reference.
- Produce **two** copies when needed: an annotated copy (drafting notes kept, for the lawyer) and a clean copy (notes and unselected options removed, for the counterparty) after the lawyer's sign-off.
- Claude Code's Anthropic `docx` skill, where the harness offers it, can edit an existing Word file with tracked changes. It is not an estate skill and Codex lacks it. If it is not offered, use pandoc for new documents and, for edits to an existing file, deliver a redline table (clause, existing text, proposed text, reason) for the lawyer to apply.
- The HTML comment block at the top of each template (provenance line) is not carried into the `.docx`. Put the provenance line in the cover note or the document properties if the lawyer wants it kept.
- Always read the converted file back (`pandoc out.docx -t plain | less`, or render it) before saying it is ready.

## 7. The three templates

All three are in `assets/`, are governed by the law of England and Wales, and open with a comment block giving the date and provenance. They are starting points for a qualified lawyer.

### 7.1 Services agreement / MSA (`assets/msa-template.md`)

**Shape.** A framework agreement (terms that apply to every engagement) plus statements of work (the commercial detail for each project) and schedules for charges, change control, service levels and the DPA. It leans toward the supplier (the usual first-draft party) but keeps the balanced positions a customer will accept without a fight. Customer-side notes follow each contested clause.

**Key choices.**

- *Structure and precedence.* The MSA, each SOW and the DPA each have a stated precedence. The default is: DPA (as to personal data), then the MSA, then the SOW, unless the SOW expressly overrides a named clause.
- *Charges and payment.* Time-and-materials, fixed price or milestone is chosen per SOW. Payment period is 30 days from invoice by default. The Late Payment of Commercial Debts (Interest) Act 1998 implies statutory interest on qualifying debts unless a *substantial remedy* is agreed (ss 8, 9), and fixed-sum compensation applies once statutory interest begins to run (s 5A). Where the agreed payment day is more than 60 days after the relevant event, the statutory day may be earlier unless the agreed day is not grossly unfair to the supplier (s 4(2E)-(2F)). The template therefore uses a contractual interest rate that is a substantial remedy and says so. Reduced rates risk being void (s 8(4)).
- *IP.* Supplier keeps its pre-existing IP and tools; customer keeps its data and materials; bespoke deliverables are an express choice (assignment on payment, or licence). Copyright assignment must be in writing signed by or on behalf of the assignor (Copyright, Designs and Patents Act 1988, s 90(3)), so the assignment clause is stated as a present or future assignment and the signature block matters.
- *Warranties.* Reasonable skill and care is implied for services by the Supply of Goods and Services Act 1982, s 13, in any event; the express warranty adds a remedy cascade (re-perform, then refund) and excludes other implied terms to the extent the law allows.
- *Limitation of liability.* The clause (clause 11) sits within UCTA: death and personal injury through negligence cannot be excluded or restricted (s 2(1)); other negligence liability, and liability for the supplier's own breach where the customer deals on the supplier's written standard terms, can be limited only so far as reasonable (ss 2(2), 3; reasonableness test in s 11, with the burden on the party relying on the term, s 11(5), and for a monetary cap regard to the resources available and insurance cover, s 11(4)). The sale and supply of goods provisions are in ss 6 and 7, relevant if hardware or media pass with the services. The cap, the exclusion of heads of loss and the carve-outs are all drafted to be defensible on reasonableness, and the clause records the insurance position. The template does not rely on the parties' acknowledgement that the clause is reasonable; a court decides. The carve-out for "negligence" from a cap has been read to include negligent breach of contract (Triple Point Technology Inc v PTT Public Co Ltd [2021] UKSC 29 at [68] (Lady Arden)), so word carve-outs deliberately and do not use "negligence" casually.
- *Termination.* For material breach (with a cure period), insolvency, and (optionally) convenience. A right to terminate on the customer's insolvency is largely ineffective against a company that enters a relevant insolvency procedure (Insolvency Act 1986, s 233B), so the clause is drafted with that in mind and notes the exceptions.
- *Third parties; entire agreement; law.* The Contracts (Rights of Third Parties) Act 1999 is excluded for the parties' contract (s 1 allows enforcement only if the contract so provides or purports to confer a benefit, subject to s 1(2)). The entire-agreement and non-reliance wording is limited by the Misrepresentation Act 1967, s 3, which applies the UCTA s 11(1) reasonableness test. Exclusive jurisdiction of the courts of England and Wales.

**Intake (in addition to section 2).** Customer or supplier side; services and deliverables (one-line each); whether there will be several SOWs; pricing model; payment terms offered; data involved (personal data? special category? production data?); whether personal data is processed on the customer's instructions (a DPA is then required); whether open-source or third-party components are used; insurance cover and limits; IP position on bespoke work; liability appetite (cap multiple, any super-cap); service levels and credits; termination for convenience; subcontracting; offshore delivery; whether any goods (hardware) pass; whether the customer is overseas; whether anti-bribery and modern-slavery compliance are in the customer's standard terms.

### 7.2 Data processing agreement (`assets/dpa-template.md`)

**Shape.** A controller-to-processor agreement for UK GDPR art 28, designed to be a schedule to the MSA or a stand-alone document. Each of art 28(3)(a)-(h) is a separate, labelled clause, and the subject-matter, duration, nature, purpose, data types, categories of data subject and the controller's obligations and rights are set out in Annex 1, as art 28(3) requires. The contract must be in writing, including electronically (art 28(9)).

**Key choices.**

- *Roles.* Decide roles from conduct, not labels. If the supplier decides purposes and means for any processing, that part is controller activity and does not belong in this DPA (art 28(10)). Joint controllers and processor-to-sub-processor chains need different drafting.
- *Instructions.* Documented instructions (a), including as to transfers; the processor tells the controller if it thinks an instruction infringes data protection law.
- *Sub-processors.* General written authorisation with a notice-and-objection period (the default here) or specific authorisation (art 28(2)); flow-down of the same obligations and full liability to the controller for the sub-processor's performance (art 28(4)).
- *Breach.* The processor must notify the controller without undue delay (art 33(2)); the controller has its own duty to notify the regulator, where feasible within 72 hours of becoming aware (art 33(1)). The clause fixes a short outer limit so the controller can meet its own deadline.
- *Security.* Annex 2 is the art 32 measures, written to be completed from the supplier's real controls, not aspirations.
- *Transfers.* Chapter V of UK GDPR governs transfers outside the UK. **The Data (Use and Access) Act 2025 amended Chapter V (section 85 and Schedule 7).** On 2026-12-04 the lookup reported that section 85 and Schedule 7 are in force from 5 February 2026 (Data (Use and Access) Act 2025 (Commencement No. 6 and Transitional and Saving Provisions) Regulations 2026 (SI 2026/82), reg 2(m), reg 2(z9)), and the consolidated UK GDPR on legislation.gov.uk (text valid from 2026-09-30) shows the new text: art 44A (transfers permitted only if approved by regulations under art 45A, made subject to appropriate safeguards under art 46, or made in reliance on an art 49 derogation); art 45A (approval by regulations of the Secretary of State); art 45B (the **data protection test**: the protection in the destination must be "not materially lower" than under the UK GDPR, Part 2 of the 2018 Act and Parts 5 to 7 so far as relevant to general processing); art 45C (monitoring); and art 46(1A) (a transfer is subject to appropriate safeguards only if the safeguards are provided as described and the exporter, "acting reasonably and proportionately", considers that the data protection test is met for the transfer). Old arts 44 and 45 are omitted. The template uses the new vocabulary. The mechanisms the Commission issues under the Data Protection Act 2018, s 119A are, by name, the **International Data Transfer Agreement** and the **International Data Transfer Addendum to the EU Commission Standard Contractual Clauses**; the template names them and does not reproduce their text. Titles and versions were not checked on the regulator's site; confirm on it before relying, and check its terms before quoting more than the names. Also check the regulations currently approving transfers under art 45A (the lookup tool does not list them).
- *Regulator.* The consolidated text refers to "the Commission", defined as the Information Commission (Data Protection Act 2018, s 114A; UK GDPR art 4). The template defines "Regulator" to include the Information Commission, the Information Commissioner (for earlier periods) and any successor.
- *Audit.* Information to demonstrate compliance plus audits and inspections (art 28(3)(h)); the template adds reasonable limits (notice, frequency, confidentiality, cost) because an unrestricted audit right is the usual negotiating point. Limits must not stop the controller doing what art 28(3)(h) requires.
- *Liability.* The DPA does not set its own cap by default; liability is under the MSA cap, with a bracketed data-protection super-cap. Article 82 gives data subjects compensation rights against controllers and processors in the circumstances it sets out and the contract cannot restrict those rights as against data subjects.

**Intake.** Controller and processor identities; which agreement the DPA attaches to; processing description (subject-matter, nature, purpose, duration, data types, special-category or criminal-offence data, data subjects); instruction channel and contacts; sub-processors (names, locations, functions); data location and any access from outside the UK; transfer mechanism; security controls actually in place (certifications, encryption, access control, logging, resilience, testing); breach contacts and clock; retention and deletion choice; audit appetite; whether the customer also has EU data subjects; whether the processing involves AI or model training (separate, express permissions).

### 7.3 Design partner / early-access agreement (`assets/design-partner-template.md`)

**Shape.** A short agreement for an early customer using pre-release software in return for feedback and, usually, preferential terms. Written from the vendor's side with customer-side notes.

**Key choices.** Pilot scope, duration and success criteria; limited licence to use for evaluation only; pre-release disclaimers (as is, no service levels, may change or be withdrawn, no production reliance) and the limits of the exclusion (UCTA applies to the vendor's own negligence and, where the customer deals on the vendor's written standard terms, to the vendor's breach; ss 2, 3, 11); feedback licence; confidentiality with a specific carve-in for pre-release material and benchmarks; limited or no personal data; no obligation to convert, and a defined conversion mechanism (price, term, credit for pilot period) if both want to; publicity only with consent; either party may end on short notice. A free pilot does not remove the reasonableness test; a modest liability cap and the free nature of the pilot are relevant circumstances.

**Intake.** Product and the pre-release features; pilot start, length, extension; named users and environments; success criteria and feedback commitments (meetings, reports, access to staff); data (real or test; personal data?); fees (free, discounted, credit against later purchase); conversion terms (price guarantee, term, discount, right of first offer); publicity (logo, case study); IP in feedback; security and compliance requirements of the customer; exit and data return.

## 8. CP checklist for a facility agreement

Use for a credit or facility agreement, a loan agreement or a financing document where the agreement lists conditions that must be satisfied before the lender is obliged to lend (conditions precedent, "CPs"). A CP checklist is the working list of those conditions, who delivers each one and its status.

**Method.**

1. **Read the whole agreement,** including the conditions-precedent schedule, the drawdown conditions (initial and every later utilisation), any conditions in the clauses themselves (security, guarantees, insurance, hedging) and the definitions of any document named as a condition. Do not rely on the schedule alone.
2. **Identify the parties and roles** (borrower, guarantors, security provider, agent, security agent, arrangers, lenders, counsel for each), so each row names a responsible party.
3. **Group by category,** in this order unless the agreement dictates otherwise: Corporate; Finance Documents; Security and guarantees; Legal opinions and legal documents; Financial and information; Regulatory, KYC and sanctions; Insurance; Fees and costs; Other.
4. **One row per deliverable.** Split compound conditions (a clause asking for "certified copies of the constitutional documents, a board resolution and specimen signatures" is three rows). Keep the agreement's own words as far as possible, with the clause reference.
5. **Use exactly these columns,** one table per category:

| No | CP | Clause ref | Responsible party | Form | Status |
|---|---|---|---|---|---|

   - **No:** sequential within the category, starting at 1.
   - **CP:** a concise description of the condition.
   - **Clause ref:** the clause, schedule and paragraph where the agreement states it (for example Schedule 2, Part 1, para 1(a)).
   - **Responsible party:** who must deliver it (and, in brackets, who reviews it).
   - **Form:** what the deliverable must look like (certified copy; in the agreed form; in form and substance satisfactory to the Agent; original; scanned).
   - **Status:** left blank, or one of: outstanding, draft circulated, agreed form, signed, received, waived, satisfied.
6. **England and Wales points to check on typical rows.** Execution of a document by a company is governed by the Companies Act 2006, s 44, so a board resolution and specimen signatures should match the way the document will be signed (two authorised signatories, or a director before a witness). A charge created by a company requires registration at Companies House; the period allowed for delivery is 21 days beginning with the day after creation (s 859A(4)), with the consequences of non-delivery in s 859H. Other usual rows: copy constitutional documents; board and, where required, shareholder resolutions; officers' and compliance certificates; legal opinions on capacity and enforceability; process agent appointment where a party is overseas; know-your-customer material; fee letters; insurance certificates; evidence of title, searches and priority notices for real property and receipts for any registration fees. Do not assume any of these apply: check the agreement.
7. **Mark ambiguity.** If the agreement requires something "in form and substance satisfactory" to a party and gives no form, mark the row with the open point and propose a form; do not invent it. If a CP is stated in the agreement but not in the schedule, add it and flag the inconsistency.
8. **Output.** One Word document in landscape, a heading per category and one table per category, the columns above, no stray markdown or line breaks inside cells. Produce Markdown first and convert (`pandoc cp-checklist.md -o cp-checklist.docx`; landscape needs a reference document with landscape page setup). Check each table has the same number of cells in every row, the No column is sequential within each category and the headers match exactly.
9. **Maintaining it.** Re-issue the checklist with status updates; do not delete rows, mark them waived or satisfied. Keep a separate list of conditions subsequent and post-completion undertakings if the agreement has them.

## 9. Handing back

Return, in this order:

1. The draft (annotated copy) and, if asked, the clean copy.
2. A short drafting memo: the party we act for; decisions confirmed; positions taken and where they differ from the template; assumptions and inferences; open points (every remaining bracket, option and note); companion documents needed (DPA, SOW, order form, NDA); authorities relied on and what was checked, with dates.
3. For anything that will be relied on or sent outside: run `citation-audit` (profile `uk`).

Do not send, sign or share the draft.

---

## Appendix: Authorities checked on 2026-12-04

Each was looked up with `scripts/uk-sources.mjs lookup` (legislation.gov.uk, Open Government Licence v3.0; Find Case Law, Open Justice Licence) and read. "Valid from" is the date from which the text the tool returned is valid; none of the lookups reported an unapplied amendment to the provision looked up unless stated. The tool returns a 600-character text excerpt only, so full provision text was read from legislation.gov.uk directly for the provisions quoted in the templates.

| Authority | Extent | In force / currency | Notes |
|---|---|---|---|
| Unfair Contract Terms Act 1977, ss 1, 2, 3, 6, 7, 11, 12, 26 and Sch 2 | E+W+N.I. (s 26, Sch 2: UK-wide) | in force; text valid from 2016-10-01; no unapplied effects | s 12 ("dealing as a consumer") is repealed; consumer contracts are covered by the Consumer Rights Act 2015 (ss 2(4), 3(3), 6(5), 7(4A)); Part I applies in England and Wales |
| Late Payment of Commercial Debts (Interest) Act 1998, ss 1, 2, 4, 5A, 6, 8, 9, 14 | UK-wide | in force; text valid from 2025-02-24; no unapplied effects | s 4(2A)-(2I) inserted 2015; rate set by order under s 6 (the order was not looked up); s 5A fixed sums £40 / £70 / £100 |
| Contracts (Rights of Third Parties) Act 1999, s 1 | E+W+N.I. | in force; valid from 2014-04-22 | |
| Misrepresentation Act 1967, s 3 | E+W | in force; valid from 2015-10-01 | applies UCTA s 11(1) reasonableness |
| Supply of Goods and Services Act 1982, s 13 | E+W+N.I. | in force; valid from 2015-10-01 | implied term of reasonable care and skill in services |
| Copyright, Designs and Patents Act 1988, s 90 | UK-wide | in force; valid from 2026-07-15 | s 90(3): assignment must be in writing signed by or for assignor |
| Insolvency Act 1986, s 233B | E+W+S | in force; valid from 2026-10-01 | read the whole section and its exclusions before relying on it |
| Bribery Act 2010, ss 1, 6, 7 | UK-wide | in force; valid from 2024-01-15 | |
| Companies Act 2006, ss 44, 859A, 859H | UK-wide | in force; valid from 2026-11-27 | s 859A(4): 21 days |
| UK GDPR, arts 4, 28, 32, 33, 44, 44A, 45, 45A, 45B, 45C, 46, 82 | UK-wide | in force; consolidated text valid from 2026-09-30; no unapplied effects | arts 44 and 45 omitted; arts 44A, 45A-45C, 46(1A) inserted by the Data (Use and Access) Act 2025, Sch 7 |
| Data Protection Act 2018, ss 3, 17A-17C, 114A, 119A | UK-wide | in force; valid from 2026-09-30 | ss 17A-17C appear repealed; s 119A: the Commission may issue standard data protection clauses (the IDTA and the Addendum); s 114A establishes the Information Commission |
| Data (Use and Access) Act 2025, s 85 and Sch 7 | UK-wide | **in force from 2026-02-05** (SI 2026/82, reg 2(m), reg 2(z9)); text valid from 2026-11-09 | Chapter V changes: the data protection test (arts 45A-45C, 46(1A)) |
| Triple Point Technology Inc v PTT Public Co Ltd [2021] UKSC 29 | | judgment read | carve-out from a cap for "negligence" at [68] (Lady Arden); the court did not agree on every issue |
| Goodlife Foods Ltd v Hall Fire Protection Ltd [2018] EWCA Civ 1371 | | judgment read | limitation clause held reasonable between commercial parties of broadly equal bargaining power; insurance a critical factor |
| Cavendish Square Holding BV v Makdessi [2015] UKSC 67 | | judgment read | at [32], the penalty test (legitimate interest); relevant to service credits |

**Not verified.** (1) Watford Electronics Ltd v Sanderson CFL Ltd [2001] EWCA Civ 317 and HIH Casualty and General Insurance Ltd v Chase Manhattan Bank [2003] UKHL 6: Find Case Law returned 404 for both; they are not cited in the templates. Do not cite either until checked on BAILII, Westlaw or Lexis. (2) The titles and versions of the ICO's International Data Transfer Agreement and Addendum were not checked on the regulator's site; they are named only. (3) Whether any other Chapter V commencement or transitional provision applies to a particular transfer, and the content of the regulations approving transfers under art 45A, were not checked. (4) Later treatment of the cases (citator) was not checked. (5) The Loan Market Association's recommended forms were not consulted. (6) Section 233B's exceptions (and the Schedule listing excluded suppliers) were not read in full.
