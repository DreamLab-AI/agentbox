# Document-work workflows: redline reduction, issues list, comparison, key terms, proofread

Adapted from open-legal-products/mike-workflows: deal-redux (Lee Czocher, MIT), issues-list-draft, compare-documents and extract-key-terms (Open Legal Products, MIT), proofread (Anna Guo, MIT). The England and Wales adaptation is new.

These workflows support a qualified lawyer's work and do not replace it. Nothing is sent, signed or filed by the agent; every output is a working document for the responsible lawyer.

Principle: provide only the workflow-specific context, constraints and steps needed to produce a reliable result.

## Rules common to all five

- **Report, do not advise** unless the workflow says otherwise. Never present a finding as settled where you are unsure; say what is uncertain.
- **Do not invent** facts, clauses, parties, dates, amounts or obligations. Absent is "Not stated".
- **Locate everything.** Every row carries a clause, schedule, paragraph or page reference. A finding without an address cannot be checked.
- **Inspect the file, not just the text.** Where a document file is supplied, work from its underlying structure (tracked changes, comments, hyperlink targets, styles, fields) as well as the rendered text. If only pasted text is available, say so, and list the checks that could not be done.
- **Ask which party the user acts for** before any workflow that takes a side (issues list). Do not guess.
- **UK English** throughout the output: "organisation", "authorise", "licence" (noun), "judgement" only where the document uses it. Do not "correct" a document's own spelling; flag only inconsistency.
- **Privileged or personal data**: pseudonymise before sending anything to an external service.

## 1. Deal redux: redline to negotiating positions

A counterparty sends eighty-four edits. They contain six positions. Send back the six. Answering a generated redline with another redline doubles the volume that made it expensive; a position list costs one pass to produce and costs the other side a decision on every line.

The workflow does not detect AI authorship and does not argue it. A redline that collapses from 84 edits to 6 positions was overproduced, whoever made it.

**In**: a marked-up agreement with tracked changes and any comments.
**Out**: one page. A table of positions ranked by consequence, each with clause references and edit count, and an **empty response column**. Never fill that column, suggest a fill, or call a position reasonable, aggressive or market.

**Steps**
1. **Extract from the markup, not the rendered document.** Reading in order is what makes volume feel like substance. Pull every insertion, deletion, move and formatting-only change with author, timestamp and nearest numbered clause. Pull comments separately, each anchored to its text.
2. **Do not let a comment classify its own edit.** A comment is the counterparty's characterisation. Classify by what the edit does to the operative text.
3. **Classify every change into exactly one category.**
   1. Allocates risk: indemnity, limitation of liability, warranty, IP ownership, insurance, termination rights, exclusivity.
   2. Moves a number or period: caps, baskets, thresholds, term, notice, cure, survival.
   3. Changes a definition's scope: highest leverage and most missed, since one edit reaches every clause using the term.
   4. Flips directionality: one-way made mutual, or the reverse.
   5. Procedural: notices, governing law, jurisdiction, assignment, counterparts, order of precedence.
   6. Cosmetic: capitalisation, cross-references, renumbering, formatting. Formatting-only and paragraph-property-only changes always go here.
   Itemise categories 1-4. Count 5 and 6 and say so in one line.
4. **Cluster into positions.** A position is the smallest set of changes that must be accepted or rejected together; if accepting one and rejecting another leaves the document incoherent, they are one position. Mutual-conversion across twenty clauses is one position. Narrowing a definition plus its conforming changes is one position. Two unrelated cap reductions are two.
5. **Rank by consequence**, not document order or edit count. One word in the indemnity can outrank a forty-edit boilerplate conversion.
6. **Return one table.**

| Position | What it changes in the operative text | Clause refs | Edits | Effect if accepted | Response |
|---|---|---|---|---|---|

- Position: a neutral noun phrase, not a characterisation.
- Clause refs: on every row.
- Effect if accepted: one sentence on the effect on the operative text. Effect, not risk, not advice.
- Response: blank.

Then three lines only: the cosmetic and mechanical count; the number of comments not reproduced; authors and date range of the changes as recorded in the file. Quote a comment only where its words are themselves a position (a concession, instruction or commitment). Never paraphrase one into an argument.

7. **Conservation check.** Every tracked change lands in exactly one position or exactly one of the two counted buckets. Print the arithmetic on the face of the output:

> 84 changes · 6 positions consuming 53 · 31 cosmetic · 0 unaccounted

If "unaccounted" is not zero, the reduction is unfinished and does not go out. Speed is not the product; completeness at a smaller size is. (Where procedural changes are counted separately, show them as a fourth term so the sum still closes.)

8. **Report the ratio, do not argue it.** Put edits per position at the top (84 to 6). A measurement can be sent to a counterparty; an accusation cannot.

**Second round.** Rerun on the next markup and report what moved: positions conceded, repeated, newly raised. A position repeated unchanged after it was answered is the most useful line.

**Out of scope**: advice, fallback language, filling the response column, accusing anyone of using AI, reading the document in order. The workflow cannot see side letters, prior drafts or what was agreed on a call, and those change which position matters most; say so on the output.

## 2. Issues list draft

Open, unresolved or contentious points in the current draft, from the perspective of the party the user represents, material to that party's commercial and legal position.

**Steps**
1. Confirm which party is represented. If not stated, ask.
2. Read the whole agreement, including schedules and any order-of-precedence clause. List points requiring negotiation or resolution before signing; omit points that are acceptable.
3. Rate each: **Critical** (blocking; must be resolved before signing), **High** (material, needs negotiation), **Medium** (a concern, manageable), **Low** (minor, for consideration).
4. Order highest to lowest priority.
5. Add a final row, **Overall Negotiation Position**.

**Output**: a landscape Word document (`.docx`), returned as a file, containing exactly one table with exactly three columns in this order:

| Issue | Current Position | Proposed Change |
|---|---|---|

- Current Position begins with the rating, then the clause reference and what the clause does, for example "High - clause 14.2 contains no monetary cap on the represented party's total liability."
- Proposed Change is the specific amendment or position to seek, drafted from the represented party's side, concise and actionable.
- Rows, not prose.

**Checks before finalising**: three columns, headers exactly as above; every row has three cells; ordering by priority; no stray markdown, line breaks or placeholders unless the source has them; every clause reference exists in the draft.

**England and Wales prompts** (include only where the draft raises them): governing law and jurisdiction clauses consistent with each other; whether the draft is to be executed as a deed or under hand, and whether the execution block matches (witnessing for an individual, the correct formalities for a company); whether "Business Day" is defined by reference to days on which banks are open for general business in London, and whether notices, payment dates and cure periods use it consistently; entity names and registered numbers; notice addresses and service by email; liability cap and exclusions consistent with the indemnity and any "unlimited" carve-outs; assignment and change-of-control; third-party rights excluded or conferred deliberately; entire agreement and non-reliance wording; counterparts and electronic signature.

## 3. Compare documents

Compare any number of documents for a legal or business reviewer, on the provisions, terms, risks and commercial points that differ.

**Output**: a Markdown table with columns `Topic | <one column per document, headed by a short readable label> | Difference`, then **Key Takeaways** (no more than five bullets: the most important differences and follow-up actions).

**Topics, where present**: parties and roles; document date and effective date; term, expiry, renewal, extension; scope or deliverables; fees, pricing, payment terms, interest, currency; conditions precedent, approvals, consents, notices; representations, warranties, covenants, restrictions; confidentiality, IP, data protection, use rights; assignment, change of control, subcontracting; termination, suspension, cure periods, consequences; liability caps, indemnities, exclusions, insurance, remedies; governing law, jurisdiction, dispute resolution, service of process.

**Rules**
- Each document cell: the relevant term concisely, plus the best available location (clause, schedule, paragraph, page) inline.
- Difference cell: what diverges and its negotiation, legal, operational or commercial significance.
- A topic a document does not address: write **"Not stated"** in that cell. Never infer.
- If the documents are not comparable (for example a heads of terms and a lease), say why and give the closest useful comparison.
- Compare on substance, not wording: a differently worded but equivalent clause is "equivalent", not a difference. Say where the difference is only drafting.
- Where two versions of the same document are supplied, order the columns oldest to newest and add a row for any change in a defined term, since that alters every clause using it.
- England and Wales: compare the "Business Day" definition, the notice mechanics, the governing law and the courts given jurisdiction, and the execution formalities as separate rows; differences there are common and easily missed.

## 4. Extract key terms

The key legal, commercial and operational terms from the uploaded documents, as a lookup table.

**Output**: a concise Markdown table with exactly these columns:

| Term | Value | Location | Notes |
|---|---|---|---|

**Terms to extract, where available**: the same twelve groups as the comparison topics above, plus (add for England and Wales) the contracting entities' registered numbers and registered offices, the Business Day definition, the execution method, and whether the signature blocks are completed.

**Rules**
- **Location**: best available clause, schedule, page or paragraph. If unclear, describe where it appears as specifically as possible.
- **Notes**: ambiguity, missing information, conflicts between documents, and why the term matters.
- **Not found**: do not speculate. Include a row only where the absence is itself material, with "Not stated" in Value.
- Quote figures, periods and dates exactly as written, with the unit and currency; if the document gives words and figures that disagree, record both and flag it.
- Where several documents are supplied, one table with a Document label in Term (or a column added at the front) is acceptable; keep the four named columns first.
- Never invent facts, citations, clauses, parties, dates, amounts or obligations.

## 5. Proofread

A forensic audit of drafting quality, internal consistency and mechanical errors a lawyer should fix before circulation, signature or filing. The standard: a second reviewer should find nothing material you missed. Inconsistent numbering, stale cross-references, dead definitions, wrong dates and hidden hyperlinks do not show on one read; they need separate structured passes.

**Working principles**
- **Inspect the artefact, not just the text**: hyperlink targets against visible text, fonts, styles, comments, unaccepted tracked changes, document properties. If only plain text is available, say the hyperlink, font, revision, comment and metadata passes were not done.
- **Build reference maps first, then audit.**
  - Entity map: every name used for each party, with exact capitalisation, punctuation and spelling, and where each form appears.
  - Section and numbering map: every heading and number in order (gaps, jumps, duplicates, mixed levels); map any table of contents separately and compare.
  - Defined-terms map: where each term is defined and each later use (inconsistent case, capitalised but undefined, defined but never used).
- **One lens per pass.** Do not try to catch everything in one read.
- **Flag, do not silently fix.** Do not rewrite the document.
- **Errors, not preferences.** Flag a style choice only where it is internally inconsistent.

**Passes (each separate)**: definitions; cross-references (every clause, schedule or annex reference exists and points to the right place after drafting changes); internal consistency (conflicting terms, thresholds, notice periods, remedies, scope of a defined term); parties and entity names (suffixes such as "Limited" or "Ltd", registered numbers, capacities, addresses, signatory names, role labels); numbers, dates and calculations (words against figures, deadlines, interest, formulas, future-dated metadata); grammar and typos (truncated sentences, duplicated words, missing terminal punctuation); numbering (skipped, duplicate or out-of-sequence, mixed hierarchy markers, contents page agreement); formatting (heading case, hyphenation, hyperlink targets, font variance, leftover comments and tracked changes, whitespace).

**England and Wales checks to add**
- Execution block matches the method: a deed needs the right attestation wording for each signatory type; an agreement under hand does not need witnesses. Flag a document described as a deed whose blocks are for simple signature, and the reverse.
- "Business Day" is defined once, by reference to banks open in London, and every deadline that should use it does; "day", "working day" and "Business Day" are not used interchangeably.
- Cross-references to legislation, rules and other documents are internally consistent in form and in the version cited; do not verify the substance of an authority (that is for the fetcher and `citation-audit`).
- Party names, company numbers and registered offices consistent between parties clause, definitions, schedules and execution blocks.
- UK spelling used consistently; flag the single stray US form ("organization", "license" as a noun) only as an inconsistency.
- Dates in one format; "month" and "year" periods unambiguous; amounts with currency symbol and words matching figures.

**Paste-fingerprint heuristic.** When several anomalies cluster in one paragraph (a font change, a dead hyperlink, a different party name, a different jurisdiction, odd quotation marks), widen the review across that block. A cluster is a reason for closer inspection, not proof of origin.

**Severity** (by likely consequence, not by category)
- **Critical**: may materially change rights, obligations, parties, timing or enforceability: wrong legal entity, a notice link pointing to the wrong recipient, wrong operative date, numbering that breaks the cross-reference scheme. Do not downgrade because the visible difference is small.
- **High**: ambiguity, negotiation friction or implementation risk: a truncated sentence, a numerical conflict, a material dead definition, a grammatical defect that changes meaning.
- **Medium**: should be fixed; unlikely to change legal effect.
- **Low**: minor typo, punctuation or style.

**Output**: a Markdown table sorted Critical first, with exactly these columns:

| Severity | Category | Location | Issue | Recommended Fix |
|---|---|---|---|---|

Issue says what is wrong and why it matters. Recommended Fix gives a specific correction with concise replacement wording where useful, not a rewrite. Then **Summary of most critical issues**: the two to five items to fix first.

**Not errors**: consistent style choices you would not make (Oxford comma, list format); length or readability unless actually unclear; valid word choices; a top-level clause reference where that clause exists and is specific enough in context. When unsure whether something is an error or a preference, say so.

**Before finalising**: confirm each category was passed separately; contents page verified against headings; metadata pass done or its absence stated. If nothing material is found, give a single row saying so and state the review's limits.
