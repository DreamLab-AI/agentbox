# In their own words: the deciding judges' published words (England and Wales)

Adapted from mike-workflows (MIT, https://github.com/open-legal-products/mike-workflows): in-their-own-words by Lee Czocher (MIT). The upstream workflow assembles, for a United States appellate bench, an appendix of each judge's own published statements on the principle a case turns on. This England and Wales adaptation re-maps it to the Court of Appeal, the Supreme Court and the High Court: judgments with paragraph pinpoints, the candour duty owed to the court, and sources on Find Case Law and judiciary.uk. The worked example in part 3 is new.

This supports a qualified lawyer and does not replace one. It assembles and checks quotations; it does not draft the argument and does not advise. Nothing in it is for filing until the responsible lawyer has cleared every flag.

Contents: 1 What it is for · 2 Method · 3 Worked example (illustration only) · 4 The candour duty · 5 Pull list for verification · Appendix.

---

## 1. What it is for

A court-facing appendix, one row per judge, setting out in the judge's own published words the principle the case turns on, so that the bench can see its own position gathered. It is for the occasion on which a court has defended, for litigants it instinctively protects, the very principle that a less sympathetic client now needs.

This is not a gotcha, and the tone is the instrument. The argument is that this court was right. Every cell must be readable aloud to the judge it names. The mirror persuades; the smirk forfeits it. The candour column is a feature, not a concession: an appendix that hides the counter-cases is dismantled at the hearing, and surfacing adverse authority is what makes the rest of each row credible.

## 2. Method

### Ask first, research after

Ask as a numbered list in one message, then wait.

1. **Court and case.** The court whose judges are the audience (Court of Appeal, Supreme Court, Divisional Court, High Court) and the matter this will be filed in.
2. **The principle.** The exact proposition each judge should be on record supporting: the sentence, not the area of law.
3. **The sympathetic litigants.** The parties this bench instinctively protects, in whose defence its strongest statements were probably made. Statements made for a litigant the court favoured are the hardest to impeach.
4. **Exclusions.** Any judge to omit (recused, retired, already favourable, not sitting).
5. **Hunting grounds.** The case types, tribunals and lectures where the principle surfaces; keystone authorities; whether published speeches (judiciary.uk) are in scope as well as judgments.
6. **Verification source.** Which authoritative source will verify (Find Case Law for judgments since 2001 for most courts, a subscription service for law reports and citators, BAILII downloaded by the user). If there is none, say so; every row ships flagged.
7. **Where the table goes.** A named location, or in the conversation with the filename to save under.

### Two phases, and the flag is load-bearing

**Phase one, scout.** Fast and wide, using open sources and the user's own databases. Find Case Law may be read one judgment per neutral citation; programmatic searching or bulk collection across a judge's judgments is "computational analysis" and needs The National Archives' separate licence, so do not loop a fetcher over search results. Every quotation from phase one carries an unverified flag and its URL. These are leads, not findings.

**Phase two, verification.** Against the authoritative source: deliver the judgment (`uk-sources.mjs fetch`), confirm the words verbatim and the pinpoint, check who authored and who joined, check the panel, and check good-law status and subsequent history in a citator (Westlaw or Lexis, which the user consults; the lookup tool shows none). The flag comes off one quotation at a time, only when a verified pinpoint replaces it. Run the finished appendix through the `citation-audit` skill (profile `uk`): Round 1 existence, Round 2 verbatim quotation and pinpoint range.

No quotation is attributed to a judge in a filing on a scout source alone. A misquoted judge is a fabricated citation with better manners, and it is caught the same way.

### The table

Three columns, landscape, one row per judge, most on-point first. Judges who gave a joint judgment share a row, so that coalitions are visible.

1. **Judge**: name and title as in the judgment, appointing office or status, and whether still sitting (verify; do not assume).
2. **In their own words**: bulleted exact quotations, one bullet per judgment or speech, each with year, neutral citation, paragraph pinpoint (OSCOLA: `[2025] EWHC 1383 (Admin) at [7]`), whether the judge authored or joined, and subsequent history.
3. **The candour file**: bulleted quotations and rulings cutting against a broad reading of column two, including anything the judge has said touching this case, party or issue. A dash where none exists.

### What travels with a quotation, every time

- **Authored or joined.** State which. An overclaimed join is impeachable and the other side will find it. In England and Wales a lead judgment with which others "agree" is a join; a joint judgment ("the judgment of the court") is authored by all its judges.
- **Subsequent history.** Reversal, vacatur, limitation or doubt is flagged even though the words remain the judge's. Pair a weakened holding with the surviving authority that preserves the principle.
- **Grenades.** Any case the other side can turn against a listed judge goes to the responsible lawyer for a strategy call, by name. It is never silently included and never silently dropped.

### Two cross-cutting sweeps, run apart from the per-judge collection

- Has this judge ever touched this case, party or issue? (feeds column three)
- What is the adverse authority, and what lineup will the other side use against the appendix itself?

### Collect, do not conjure

Phrase every sweep without presupposition: collect whatever exists, and "no results" is a valid answer. Never ask for a number of quotations per judge: a quota is an instruction to invent.

### The governing test

The chart must be self-evident from the quotations alone. If it needs argument prose to carry it, it is not ready to file. Nothing still flagged crosses into a filing.

---

## 3. Worked example (illustration only)

**This example demonstrates the format. It is not for filing: no client, case or hearing is attached, and the history of the decisions quoted was not checked in a citator (see the pull list).**

- **Audience and principle.** A court asked how to treat false authorities in a lawyer's document, whatever tool produced them. The sentence: *A lawyer who puts authorities before the court must check them against an authoritative source, and false citations are a serious matter for the court.*
- **The sympathetic litigant.** In the case quoted, the claimant was a homeless applicant for interim accommodation, represented by a law centre (the Divisional Court's own account at [32], [2025] EWHC 1383 (Admin)). The bench's strongest statement of the duty was made in a case where the lay client was the person the system exists to protect.
- **Source.** Both judgments delivered from Find Case Law by `uk-sources.mjs`; every quotation below was matched by `citation-audit` (see the appendix). The panel and authorship come from the judgments' own headings, which name the President of the King's Bench Division and Mr Justice Johnson, and from the opening statement at [1] that it is the judgment of the court. The President of the King's Bench Division's name appears in the 6 June 2025 Practice Note on judiciary.uk, signed by Dame Victoria Sharp as President of the King's Bench Division.

| Judge | In their own words | The candour file |
|---|---|---|
| **Dame Victoria Sharp, President of the King's Bench Division, and Johnson J.** Divisional Court; joint judgment ("the judgment of the court", [1]); both authored. Current status not verified. | • *R (Ayinde) v London Borough of Haringey* [2025] EWHC 1383 (Admin), 6 June 2025, at [7]: 'Those who use artificial intelligence to conduct legal research notwithstanding these risks have a professional duty therefore to check the accuracy of such research by reference to authoritative sources, before using it in the course of their professional work (to advise clients or before a court, for example).' <br> • [2025] EWHC 1383 (Admin) at [8]: 'This duty rests on lawyers who use artificial intelligence to conduct research themselves or rely on the work of others who have done so.' <br> • [2025] EWHC 1383 (Admin) at [29]: 'Where a lawyer places false citations before the court (whether because of the use of artificial intelligence without proper checks being made, or otherwise) that is likely to involve a breach of one or more of the regulatory requirements that we have set out above, and it is likely to be appropriate for the court to make a reference to the regulator.' <br> • [2025] EWHC 1383 (Admin) at [31]: 'However, the risks posed to the administration of justice if fake material is placed before a court are such that, save in exceptional circumstances, admonishment alone is unlikely to be a sufficient response.' <br> *Subsequent history: not checked.* | • [2025] EWHC 1383 (Admin) at [26], on contempt: 'As to the requisite state of knowledge, mere negligence as to the falsity of the material is insufficient.' <br> • [2025] EWHC 1383 (Admin) at [68]: 'In all the circumstances, we consider that the threshold for initiating contempt proceedings is met.' <br> • [2025] EWHC 1383 (Admin) at [69]: 'However, we have decided not to initiate contempt proceedings or to refer the case to the Law Officers.' and: 'This court’s decision not to initiate contempt proceedings in respect of Ms Forey is not a precedent.' |
| **Ritchie J.** High Court (Administrative Court), judgment of 30 April 2025 (amended under the slip rule on 12 May 2025). Sole judge. Current status not verified. | • *R (Ayinde) v London Borough of Haringey* [2025] EWHC 1040 (Admin), at [64]: 'It is wholly improper to put fake cases in a pleading.' <br> • [2025] EWHC 1040 (Admin) at [64]: 'I should say it is the responsibility of the legal team, including the solicitors, to see that the statement of facts and grounds are correct.' <br> • Adopted in part by the Divisional Court, [2025] EWHC 1383 (Admin) at [30]: 'In principle, and subject to any explanation, we agree with Ritchie J that placing false material before the court with the intention of the court treating it as genuine amounts to improper and unreasonable and negligent conduct.' <br> *Subsequent history: the Divisional Court's judgment (above) is the later decision in the same proceedings; further history not checked.* | • [2025] EWHC 1040 (Admin) at [65]: 'However, I am not in a position to determine whether she did use AI.' <br> • [2025] EWHC 1040 (Admin) at [65]: 'In relation to negligence I am unsure but I consider that it would fall into that category if Ms Forey obtained the text from AI and failed to check it.' <br> • The Divisional Court did not simply adopt this judge's finding of intention: [2025] EWHC 1383 (Admin) at [68] sets out two possible scenarios ('One is that Ms Forey deliberately included fake citations in her written work.') and, at [69], the court decided not to start contempt proceedings. |

**Grenades flagged for a strategy call (illustration).** (a) The Divisional Court's decision at [69] not to initiate contempt proceedings, which a lawyer in default will cite for leniency; it says in terms that the decision 'is not a precedent'. (b) In [2025] EWHC 1040 (Admin) at [65], Ritchie J found: 'I find as a fact that Ms Forey intentionally put these cases into her statement of facts and grounds, not caring whether they existed or not'. The Divisional Court did not adopt that finding as such and set out two possible scenarios at [68]; a lawyer attacking the appendix may rely on the difference, so do not describe the Divisional Court as endorsing the finding.

**What the example shows about the format.** Joint judgments collapse to one row, so the table cannot show "one judge, one view" where there is only one court judgment; the candour column carries the court's own refusal to go further than it did; and the history field stays flagged until a citator is run.

---

## 4. The candour duty

The appendix exists to help the court, and an advocate must not mislead it. The duties, as stated by the Divisional Court in *R (Ayinde) v London Borough of Haringey* [2025] EWHC 1383 (Admin) (which refers to the regulators' codes; the codes themselves were not fetched, and the SRA's `robots.txt` disallows its Handbook pages):

- In [2025] EWHC 1383 (Admin) at [19] the court recorded that barristers 'are under a duty not to knowingly or recklessly mislead or attempt to mislead the court or anyone else (Rules C3.1 and C9.1)'.
- In the same judgment at [22] it recorded that solicitors 'are under a duty not to mislead the court or others including by omission (Rule 1.4)' and 'are under a duty to draw the court’s attention to relevant cases and statutory provisions of which the lawyer is aware and which are likely to have a material effect on the outcome (Rule 2.7)'.
- A false quotation or a quotation that has been shortened so as to change its sense is a risk of the same kind as a false citation. Hence the checks in part 2: verbatim, in context, with the pinpoint, and with the authority that cuts the other way beside it.

Practical consequences for this workflow: the candour column is never emptied for tidiness; any adverse authority the lawyer is aware of is in the file even where the other side has not yet cited it; and the lawyer, not the tool, decides what goes before the court. The BSB Handbook's text on adverse authority was not fetched: **unverified**; read it on the BSB's site before relying on the characterisation in this paragraph.

---

## 5. Pull list for verification (ship with every draft)

For each row, in order:

1. Deliver the judgment: `uk-sources.mjs fetch <matter>` (or `lookup "[YYYY] COURT n"` for a first look). Judgments not on Find Case Law (some pre-2001, and most Scottish, Northern Irish and law-report-only citations) are downloaded by the user from BAILII or a subscription service and placed in `sources/`.
2. Confirm every quotation verbatim and every pinpoint falls inside the judgment; `citation-audit` Round 2 does this mechanically; the person rules on the exceptions.
3. Confirm authored or joined, and the panel, against the judgment's heading.
4. Run a citator for good-law status and subsequent history (Westlaw, Lexis or the equivalent). The lookup tool does not give this, and it was not run for the worked example.
5. Confirm each judge's current status (sitting, retired, elevated) from judiciary.uk.
6. Remove any row or bullet that is still flagged before anything is filed.

---

## Appendix: Authorities checked on 2026-12-04

Delivered from Find Case Law by `uk-sources.mjs` (look-up and `fetchJudgment`):

- *R (Ayinde) v London Borough of Haringey* [2025] EWHC 1383 (Admin), 6 June 2025: 83 paragraphs, court EWHC-KBD, Divisional Court, before the President of the King's Bench Division and Johnson J: https://caselaw.nationalarchives.gov.uk/ewhc/admin/2025/1383 (the judgment of the court, [1]).
- *R (Ayinde) v London Borough of Haringey* [2025] EWHC 1040 (Admin), 30 April 2025: 81 paragraphs, court EWHC-KBD-Admin, amended under CPR 40.12 on 12 May 2025: https://caselaw.nationalarchives.gov.uk/ewhc/admin/2025/1040

Read for the President's name: Practice Note: Commercial Court and London Circuit Commercial Court, 6 June 2025, judiciary.uk, signed by Dame Victoria Sharp as President of the King's Bench Division.

Citation-audit result (run 2026-12-04 over this file with sources delivered from Find Case Law): see the end of this appendix, added after the run.

Not checked: the subsequent history of either judgment in a citator; the regulators' codes (SRA Code of Conduct, BSB Handbook) themselves; the judges' current status.

**Citation audit (skill `citation-audit`, profile `uk`, run 2026-12-04; Rounds 1 and 2 run straight through, the per-round gates collapsed).** Round 1: both judgments delivered and exist, titles match, no RED. Round 2: 18 quotations extracted, 0 RED, 15 verbatim, 3 AMBER. The three AMBER rows are attribution artefacts: the matcher tied each quotation to the neighbouring citation, but each is a real quotation in *R (Ayinde) v London Borough of Haringey* [2025] EWHC 1383 (Admin), the judgment named in the text, and the paragraph pinpoints in the table fall inside that judgment's 83 paragraphs. A first run of the audit, before the quotation attributions were made explicit, flagged the same and two further quotations of the regulators' codes recorded in the judgment; those were reworded as reports of what the judgment says. Round 3 (characterisations) was not run: the "authored or joined", subsequent-history and good-law fields are flagged as unchecked in the table and the pull list, and the example is not for filing.

**Pinpoints.** The citation-audit extractor did not tie the paragraph pinpoints to the quotations (it reported zero pinpoints), so the pinpoints were checked by a script that finds each quotation in the delivered judgment and prints the enclosing paragraph marker. All agree: [2025] EWHC 1383 (Admin) at [1], [7], [8], [19], [22], [26], [29], [30], [31], [32], [68], [69]; [2025] EWHC 1040 (Admin) at [64], [65]. The range statement above (each pinpoint falls inside the judgment) is weaker than this check and is superseded by it.
