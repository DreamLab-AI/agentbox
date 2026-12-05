# Tabular review method

Adapted from the tabular review workflows in mike-workflows (MIT; Open Legal Products, https://github.com/open-legal-products/mike-workflows): nda, employment-agreement, commercial-lease, commercial-agreement, change-of-control, spa, shareholder-agreement, credit-agreement, supply-agreement, limited-partnership-agreement and e-discovery tabular reviews. Adapted for England and Wales on 2026-12-04: the cell contract, the JSON shape, the verification gate and the disclosure section are new, and the column sets in [columns/](columns/) are modified for English law. Upstream's licence and attribution are kept in `LICENSE`.

Loaded from `uk-legal/SKILL.md`. Use it when the user wants many documents read against the same questions: a data-room sweep, a lease portfolio, a bundle of supplier contracts, a change-of-control check across a customer base, or a first-pass disclosure review. For one contract against a checklist or playbook, use [contract-review.md](contract-review.md) instead.

This supports a qualified lawyer's review; it does not replace it. The table is a working document: it locates and quotes, and the lawyer decides what the text means. Nothing is sent, served or filed by the agent.

## What a tabular review is

One row per document, one column per question. Each column has a name, a format and a prompt, and the same prompt is applied to every document. The value of the method is that every answer sits next to the exact words that support it, so a reader can check any cell in seconds and compare a clause across a hundred documents.

## Intake

Settle these before reading a single document. Ask only for what the user has not said.

1. **Which documents.** The directory or file list, and whether they are the whole population or a sample. Record the file names exactly as they will appear in the table. Convert `.docx` and `.pdf` to text first (pandoc, pdftotext) and say so if a PDF yields little or no text: a scanned document cannot be quoted and is reported as unreadable, never guessed.
2. **Which column set.** One of the sets in [columns/](columns/): `nda`, `msa`, `commercial-agreement`, `supply-agreement`, `employment`, `commercial-lease`, `change-of-control`, `spa`, `shareholder-agreement`, `credit-agreement`, `limited-partnership`, `disclosure-review`. The user may add, drop or reword columns. A changed set is saved beside the review and is the set the review is checked against. A mixed population (leases and licences, say) is split into one review per document type, not forced into one table.
3. **Who we act for.** The columns are factual, but what matters to extract and how to read an ambiguity depends on the client: tenant or landlord, buyer or seller, lender or borrower, discloser or recipient. Record the client in the review header. For `disclosure-review`, also record the claim, the parties and the Issues for Disclosure (see the last section).
4. **Governing law.** The sets assume England and Wales. If a document is governed by another law, the Governing Law column records that, and any column that depends on English law is answered from the text only, with a note in the cell.
5. **Size.** If the documents or the column set are too large to read in one pass, split by batch of documents and say so. Never silently truncate a document: if only part of it was read, the row says which part.

## Reading rules

- **Each column applied to each document independently.** Never carry an answer from one document to another, and never fill a cell from what a similar document usually says. Two documents with different answers get different cells.
- **Read the whole document, including schedules, annexes and any amendment or variation that is in the bundle.** If a document is an amendment, say so in the Parties or Date cell and read the column against the amended text only where the original is also in the set.
- **Extract only what the document says.** No invented facts, parties, dates, rights, obligations or consequences. Do not resolve a gap by inference: if a lease says nothing on a break right, the cell is "Not found", not "no break right" (see the contract below).
- **Defined terms and cross-references.** Where the answer turns on a defined term or another clause, quote the operative words and name the clause that defines the term. A cell may carry several quotes.
- **Say where the document is internally inconsistent.** If clause 4.2 says 30 days and Schedule 1 says 60, quote both and say which the document says prevails, if it does.
- **Format.** Follow the column's `format`: `date` as written in the document plus an ISO date where unambiguous; `monetary_amount` with currency and whether VAT-exclusive if stated; `percentage` as stated; `yes_no` answers begin with `Yes` or `No`; `tag` answers use exactly one of the column's tags; `bulleted_list` as one item per line.

## The cell contract

Every cell of the table is exactly one of two things.

**Found.** The cell has an `answer` (concise, in the column's format), one or more `quotes` and a `clause`:

- each quote is **verbatim** text from **that document**, copied exactly (same spelling, punctuation and capitalisation), long enough to be identifiable and short enough to be checkable; never join passages with `…`, quote separate passages as separate quotes;
- `clause` is the clause, schedule or paragraph reference where the quoted text sits (`"cl 4.2"`, `"Sch 1, para 3"`), or `null` where the document has no numbering (an email, a letter);
- the answer must be supported by the quotes and say nothing the quotes do not. A paraphrase that goes beyond the quote is an inference and does not belong in the cell.

**Not found.** The cell has `status: "not_found"`, an `answer` of exactly `Not found`, an empty `quotes` array and `clause: null`. Use it when the document does not address the question. A "not found" cell carries no quotes by definition: a quote would be evidence that it was found. If the document positively excludes the thing (a clause that says there is no break right), that is a found cell and the exclusion is the quote.

Where the document addresses the question only partly or ambiguously, the cell is found, the answer says what is and is not stated, and the quotes show it. Do not use "not found" for a partial answer.

## The JSON a tabular review produces

```json
{
  "client": "Tenant (Example Retail Ltd)",
  "columnSet": "commercial-lease",
  "columns": [
    {"name": "Rent", "format": "monetary_amount", "prompt": "What is the passing rent ..."}
  ],
  "rows": [
    {
      "document": "lease-unit-4.docx",
      "cells": [
        {
          "column": "Rent",
          "answer": "GBP 48,000 a year, exclusive of VAT, payable quarterly in advance",
          "quotes": ["the yearly rent of £48,000 (exclusive of VAT)"],
          "clause": "cl 3.1",
          "status": "found"
        }
      ]
    }
  ]
}
```

The contract of the shape:

| Field | Rule |
|---|---|
| `columns` | non-empty array of `{name, format, prompt}`; names unique; `format` one of `text`, `date`, `monetary_amount`, `percentage`, `bulleted_list`, `yes_no`, `tag` |
| `rows` | one object per document; `document` is the file name exactly as it appears in the documents directory; one row per document, no duplicates |
| `rows[].cells` | exactly one cell per column, in any order, none missing, none for a column that is not in `columns` |
| `cell.column` | the column `name` |
| `cell.answer` | non-empty string |
| `cell.quotes` | array of strings; non-empty when `found`, empty when `not_found` |
| `cell.clause` | string or `null`; `null` when `not_found` |
| `cell.status` | `"found"` or `"not_found"` |

`client`, `columnSet` and any other top-level key are optional and ignored by the gate. A `tag` column's `tags` list may be carried in its column object; the gate does not check it, so check the answer against it yourself.

## The gate

Run the check before presenting the table:

```bash
node skills/uk-legal/scripts/tabular-findings.mjs <docs-dir> <review.json> [--columns <columns.yaml>]
```

It exits 0 when clean, 1 with a list of violations, 2 on unreadable input. It enforces:

1. every `document` names a file in `<docs-dir>` and is text-extractable; every file the review claims to have read is present;
2. every quote of a `found` cell appears **verbatim in its own document**, after the same whitespace and quotation-mark normalisation the other uk-legal gates use, and not merely in some other document of the set;
3. every column is answered for every row, and every cell belongs to a column of the review;
4. `not_found` cells carry no quotes, no clause and the answer `Not found`; `found` cells carry at least one quote and a non-empty answer;
5. the column set matches: `columns` names are unique and, with `--columns`, equal to the names, formats and order of the chosen YAML (so a column cannot be silently dropped or reworded).

The gate checks provenance, not truth. A verbatim quote can still be the wrong clause or be misread, and a `not_found` cell can still be wrong because the document does address the question in words the reader did not recognise. Spot-check `not_found` cells for the highest-risk columns (break rights, change of control, liability caps, termination) by searching the document yourself.

A violation is fixed by correcting the cell, never by loosening the quote. If a document cannot be quoted (an image-only PDF), its row is marked unreadable in the covering note and left out of the JSON.

## Output

1. **Excel (`.xlsx`).** Where Claude Code offers Anthropic's `xlsx` skill, use it to build the workbook. It is an Anthropic skill, not an estate skill, and Codex does not have it. Layout: sheet `Review` with one row per document and one column per question, each cell showing the answer, the clause reference and the quote in that order; sheet `Quotes` in long form (document, column, clause, quote) for filtering; sheet `Columns` holding the column names, formats and prompts used; sheet `Notes` with the client, the date, the document list, anything unreadable and any column changed from the set. Freeze the header row and the document column.
2. **Markdown table.** Where `xlsx` is not offered, or the user prefers it, a Markdown table with the same columns. Put answer and clause in the cell and the quotes in a numbered list beneath the table (a quote inside a table cell breaks on pipes and line breaks). Over about ten documents or eight columns, write the table to a `.md` file instead of the conversation.
3. **Always keep the JSON.** Save `review.json` beside whichever output the user receives: it is the auditable record and what the gate ran on.
4. **A covering note** of a few lines: what was reviewed, the column set, the gate result, unreadable documents, and the three or four rows or columns that most need a lawyer's attention (an unusual change-of-control trigger, a lease contracted out of the 1954 Act, a missing governing-law clause). Lead with what changes the user's decision.

Statements outside the table about what English law makes of a cell ("this break right is conditional, so check compliance") are legal analysis, not extraction: keep them out of the cells, mark them as analysis, and look up every authority first ([authorities.md](authorities.md)).

## Notes on specific column sets

- **Commercial lease.** Security of tenure is a question about two things: whether the tenancy is within Part 2 of the Landlord and Tenant Act 1954, and whether the parties have contracted out under section 38A (the provisions of sections 24 to 28 excluded for a term certain, or a surrender agreement). The cell quotes the lease's exclusion wording and the reference to any notice and declaration; it does not say whether the contracting-out procedure was completed, because that needs the documents outside the lease.
- **Employment.** The TUPE column records what the contract says about transfer, not whether a transfer has occurred. A contract of employment is read for the employer's name, which matters on a transfer.
- **Shareholder agreement and share purchase agreement.** Pre-emption columns distinguish the contractual provisions from the statutory right in section 561 of the Companies Act 2006 and any disapplication in the articles; the articles are a different document and are in the set only if supplied.
- **Limited partnership.** The columns for involvement of limited partners in management are read against the safe-harbour wording of the agreement; section 6 of the Limited Partnerships Act 1907 is the statutory background.
- **Data.** Where a document is a data processing agreement or a clause allocates processor obligations, the Data column records whether Article 28 UK GDPR terms appear. Whether they are sufficient is for [review-checklists.md](review-checklists.md) section 3.

## Use in disclosure and e-discovery

The `disclosure-review` set adapts upstream's e-discovery set to disclosure in England and Wales. It supports a first-pass review by lawyers: it organises documents and flags candidates. It does not make disclosure decisions, does not decide privilege, and is not a substitute for the disclosure statements and certificates that the rules require a person to sign.

- **Which regime.** In the Business and Property Courts, disclosure is governed by Practice Direction 57AD, which has applied to existing and new proceedings in those courts from 1 October 2022 (para 1.2). Save for the provisions of CPR Part 31 that PD 57AD sets out in its Section II, Part 31 and Practice Directions 31A and 31B do not apply to proceedings within it (para 1.8). Elsewhere, CPR Part 31 and its practice directions apply. Confirm in which court the claim is, and any order already made, before choosing the columns to rely on.
- **Issues for Disclosure.** PD 57AD organises disclosure around a List of Issues for Disclosure (para 7) and the Extended Disclosure Models A to E (para 8). Record the agreed or draft issues in the intake and use them in the `Relevance to Issues for Disclosure` column, which asks for the issue numbers or "None". A document relevant to no issue is not "irrelevant" in a final sense: the lawyer decides.
- **Known adverse documents.** A person who knows it is or may become a party to proceedings owes continuing duties, including disclosing known adverse documents (para 3.1(2)); "known adverse documents" are defined in para 2.8 as documents, other than privileged documents, of which a party is actually aware that are or were within its control and are adverse. The `Adverse Document Flag` column is a prompt to a lawyer, not a determination.
- **Privilege.** The columns separate legal advice privilege, litigation privilege and without prejudice, because the tests differ and a first-pass reviewer should record which applies and why. Do not treat the column as a decision: privilege is for the supervising solicitor. For litigation privilege, the case to read is Serious Fraud Office v Eurasian Natural Resources Corp Ltd [2018] EWCA Civ 2006 (the dominant-purpose test is discussed there; read the judgment, because this file does not state its holdings). For the identity of the client for legal advice privilege in an organisation, the case to read is Three Rivers District Council v Governor and Company of the Bank of England [2003] EWCA Civ 474. Both were retrieved from Find Case Law; neither has been checked in a citator (see the appendix).
- **Withholding and inadvertent production.** A person who wishes to claim a right or duty (other than public interest immunity) to withhold disclosure or production of a document must follow para 14; where a party inadvertently produces a privileged document, the recipient may use it only with the court's permission (para 19). Flag privilege candidates for withholding by the lawyer; never produce a document the table marks as privileged without a lawyer's decision.
- **Confidentiality and personal data.** The `Confidentiality` column records markings and sensitivity so that confidentiality and redaction can be considered (PD 57AD paras 15 and 16 deal with confidentiality and redaction; read them before applying). Where documents contain personal data, handle the review under the user's data protection obligations, and do not move the documents to a service outside the firm's approved environment.
- **Presentation.** For a disclosure list the useful outputs are the JSON, an `.xlsx` with a `Quotes` sheet, and a chronology built from the Date, Sender and Summary columns. Quote only what the document says; a summary that characterises a document in the client's favour is a legal conclusion and stays out of the cell.

I did not retrieve the text of CPR Part 31 rules for this file; the statements about Part 31 rest on PD 57AD paras 1.8 and its Section II only. Before relying on any rule reference here, read the current text on justice.gov.uk.

## Appendix: authorities checked on 2026-12-04

Retrieved with `scripts/uk-sources.mjs lookup` unless stated. "Unapplied" means amendments to that provision that legislation.gov.uk has not yet worked into the text.

| Authority | Returned | Used for |
|---|---|---|
| Landlord and Tenant Act 1954, s 38A | extent E+W; revised text valid from 2026-07-30; not prospective, not repealed; no unapplied effects. Text: persons who will be landlord and tenant of a term certain may agree that sections 24 to 28 are excluded; a tenancy may be surrendered on agreed terms | Commercial lease: security of tenure and contracting out |
| Landlord and Tenant Act 1954, s 24 | extent E+W; valid from 2026-07-30; in force; no unapplied effects. Text: a tenancy to which Part 2 applies does not end unless terminated under that Part | Commercial lease: continuation of tenancy |
| Landlord and Tenant Act 1954, s 30 | extent E+W; valid from 2026-07-30; in force; no unapplied effects. Text: grounds on which the landlord may oppose a new tenancy | Commercial lease: landlord's opposition grounds |
| Transfer of Undertakings (Protection of Employment) Regulations 2006 (SI 2006/246), reg 4 | extent E+W+S+N.I.; valid from 2026-10-05; in force; no unapplied effects. Text: effect of a relevant transfer on contracts of employment | Employment: TUPE column |
| Limited Partnerships Act 1907, s 6 | extent E+W+S+N.I.; valid from 2025-03-18; in force; no unapplied effects. Text: a limited partner shall not take part in the management of the business; liability if they do | Limited partnership: management and conduct |
| Companies Act 2006, s 561 | extent E+W+S+N.I.; valid from 2026-11-27; in force; no unapplied effects. Text: existing shareholders' right of pre-emption on allotment of equity securities | Shareholder agreement and SPA: pre-emption |
| Limited Partnerships Act 1907, s 6A | extent E+W+S+N.I.; valid from 2025-03-18; in force; no unapplied effects. Text: private fund limited partnerships, actions by limited partners not taken to be management for s 6(1) | Limited partnership column only (named, not construed) |
| Companies Act 2006, s 859A | extent E+W+S+N.I.; valid from 2026-11-27; in force; no unapplied effects. Text: registration of charges created by a company | Credit agreement: security column |
| Landlord and Tenant (Covenants) Act 1995, s 16 | extent E+W; valid from 2022-12-01; in force; no unapplied effects. Text: tenant guaranteeing performance of covenant by assignee (authorised guarantee agreements) | Commercial lease: guarantor column |
| Employment Rights Act 1996, s 86 | extent E+W+S; valid from 2026-10-30; in force; no unapplied effects. Text: minimum periods of notice | Employment: notice columns |
| Working Time Regulations 1998, regs 4, 13, 13A | extent E+W+S; valid from 2026-10-01; in force; no unapplied effects. Reg 4 maximum weekly working time; regs 13 and 13A annual leave, each opening with a paragraph A1 that splits leave years beginning before and from 1 April 2024 (reg 15B applies to some workers for later years and was not looked up) | Employment: hours and annual leave columns |
| Misrepresentation Act 1967, s 2 | extent E+W; valid from 2015-10-01; in force; one unapplied amendment, to s 2(4) only (substitution on commencement of regulations under a later Act's s 233) | SPA: non-reliance column |
| Contracts (Rights of Third Parties) Act 1999, s 1 | extent E+W+N.I.; valid from 2014-04-22; in force; no unapplied effects | Third party rights column |
| Late Payment of Commercial Debts (Interest) Act 1998, s 1 | extent E+W+S+N.I.; valid from 2025-02-24; in force; no unapplied effects. Text: implied term that qualifying debts carry statutory interest | Late payment column; the "substantial remedy" provisions elsewhere in the Act were not looked up and are not named in the columns |
| UK GDPR (Regulation (EU) 2016/679 as it forms part of UK law), art 28 | extent E+W+S+N.I.; valid from 2026-09-30; in force; no unapplied effects. Text: processor requirements | Data columns |
| Civil Procedure Rules 1998 (SI 1998/3132) | extent E+W; valid from 2026-10-26; in force. 50 unapplied effects listed, none affecting Part 31 or Part 57 (checked by search of the lookup output); the lookup returns the instrument, not the text of Part 31 | Existence and currency of the instrument only |
| PD 57AD, Disclosure in the Business and Property Courts (justice.gov.uk, retrieved by page fetch, not by `uk-sources.mjs`) | paras 1.2 (applies from 1 October 2022 to existing and new proceedings in the Business and Property Courts), 1.8 (Part 31 and PDs 31A and 31B do not apply save for Section II), 2.8 (known adverse documents), 3.1 (Disclosure Duties), 7 (Issues for Disclosure), 8 (Models), 10 (Disclosure Review Document), 14.1 (withholding), 19 (inadvertent production of privileged document) | Disclosure section |
| Serious Fraud Office v Eurasian Natural Resources Corp Ltd [2018] EWCA Civ 2006 | Find Case Law: Court of Appeal (Civil Division), 5 September 2018, 204 paragraphs; the judgment text discusses "dominant purpose" | Litigation privilege: read before relying |
| Three Rivers District Council v Governor and Company of the Bank of England [2003] EWCA Civ 474 | Find Case Law: Court of Appeal (Civil Division), 3 April 2003, 191 paragraphs | Legal advice privilege and the client: read before relying |

Not verified:

- **Three Rivers (No 6) [2004] UKHL 48.** `uk-sources.mjs lookup` returned 404; Find Case Law does not hold it under that identifier. It is the House of Lords decision usually cited with the Court of Appeal decision above, but it is not cited as authority in this file. Obtain it from BAILII or a subscription service.
- **CPR Part 31 text (rules 31.1 onwards) and PD 57AD paras 15 and 16.** Not read for this file; the pages exist on justice.gov.uk, and the specific rule content stated above is limited to what was read in PD 57AD.
- **Citator treatment of the two cases.** Neither has been checked for later appellate treatment; do so on Westlaw or Lexis before relying on either.
- **PD 57AD currency.** The page was retrieved on 2026-12-04; justice.gov.uk shows the current consolidated text, but this file did not check amendments made by later Practice Direction Update Notices.
