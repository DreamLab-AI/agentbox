# Litigation workflows: letter before claim, disclosure list, chronology, case premortem

Adapted from Andrew Bird's cpr-letter-drafter, disclosure-list, chronology-builder and pre-motion skills (lawvable/awesome-legal-skills). Their SKILL.md frontmatter declares MIT and their READMEs declare Apache-2.0; this file is distributed under Apache-2.0, whose terms satisfy both (see the skill's `LICENSE` and `LICENSE-APACHE-2.0`). Condensed to steps, formats and checks; every rule, protocol and period re-checked against the primary text (appendix) and several upstream statements corrected as noted in the text; case-law lists, emoji tagging, plugin install and host-workspace plumbing dropped.

These support a qualified lawyer's work and do not replace it. The agent sends, serves and files nothing; every output is a draft for the responsible solicitor, and nothing is certified or signed by the agent.

Principle: provide only the workflow-specific context, constraints and steps needed to produce a reliable result.

## Rules common to all four

- **Authorities are delivered, never recalled.** Statutes come from legislation.gov.uk and judgments from Find Case Law, through the uk-legal fetcher. Rules and protocols come from the live Civil Procedure Rules pages on justice.gov.uk. A reference you have not fetched is tagged `[VERIFY]` and is not relied on.
- **`citation-audit` before anything goes out.** Any authority cited in a letter of claim, skeleton argument or chronology note is checked by the `citation-audit` skill (existence, verbatim quotation, pinpoint) before the text leaves the lawyer's hands. A read-through is not a check.
- **Do not assert a period, figure or rule number you have not seen in the rule text.** This file quotes the rule number beside each period; if you extend it, do the same, and fetch the current text first (rules are amended; the date of the page matters).
- **Markers, not guesses**: `[SOLICITOR: confirm X]` for a fact or date the lawyer must settle; `[VERIFY]` for an authority not fetched; `[PRIVILEGE]` for a privilege question not yet decided by counsel.
- **Ask which party the user acts for and the forum** before drafting. Pseudonymise privileged or personal data before any external call.
- England and Wales only. Other jurisdictions are out of scope.
- For stress-testing a finished document (skeleton, opinion, statement of case) use `verification.md`; this file does not repeat it.

## 1. Letter before claim

### When to use
Before issuing a civil claim in England and Wales: the first open letter that starts the pre-action process. Not for a letter that is itself a Part 36 or settlement offer, and not for judicial review of a public body unless the judicial review protocol is chosen (below).

### Ask first
- Parties: full legal names; for a company the registered name and registered office (check Companies House); for an individual defendant, whether a sole trader.
- Cause of action (contract, tort, statute), the facts, the loss with a breakdown, and the remedy sought.
- Documents to enclose, and any the claimant wants from the defendant.
- Whether ADR is proposed, and who the defendant's insurer is, if known.
- When the cause of action accrued and whether limitation is close.

### Step 1: choose the framework
The Practice Direction on Pre-Action Conduct and Protocols (PD-PAC) applies where no pre-action protocol applies (para 2). Where one does, follow it (para 6). Choose from the protocol index; do not rely on this list for currency.

| Claim | Protocol (as titled on the index) |
|---|---|
| Debt owed by an individual, including a sole trader, to a business or public body | Pre-Action Protocol for Debt Claims. Not for business-to-business debts unless the debtor is a sole trader (para 1.1) |
| Professional negligence | Pre-Action Protocol for Professional Negligence |
| Personal injury | Pre-Action Protocol for Personal Injury Claims (low-value and portal routes have their own protocols: read the index) |
| Disrepair or hazards in rented housing | England: Pre-Action Protocol for Housing Conditions Claims (England). Wales: Pre-Action Protocol for Housing Disrepair Cases (Wales) |
| Construction and engineering | Pre-Action Protocol for Construction and Engineering Disputes (includes professional negligence claims against architects, engineers and quantity surveyors, para 1.1) |
| Defamation, misuse of private information, data protection, harassment by publication | Pre-action Protocol for Media and Communications Claims |
| Judicial review | Pre-Action Protocol for Judicial Review |
| Clinical negligence, disease and illness, possession by landlords or lenders, dilapidations, package travel | the matching protocol on the index |
| Anything else | PD-PAC |

Two upstream points corrected: the old "Defamation" and "Housing Disrepair" protocol names are not what the index now lists (the PD-PAC para 18 table still carries older names, so the index and the protocol itself control); and where two protocols could apply, say which was chosen and why.

### Step 2: limitation gate (never state a date as fact)
Compute an apparent date as something to confirm, using the ordinary periods only as a starting point:
- contract: six years from accrual (s 5); tort: six years (s 2); personal injury: three years from accrual or date of knowledge, if later (s 11(4)); negligence where facts relevant to the claim were not known at accrual: six years from accrual or three years from the starting date, if that is later (s 14A(4)), subject to the fifteen-year overriding limit (s 14B); defamation or malicious falsehood: one year (s 4A). All sections of the Limitation Act 1980.
- Check also: postponement for fraud, concealment or mistake (s 32), acknowledgment and part payment (s 29), date of knowledge (s 14), disability, and any contractual change.
- Output marker: `[SOLICITOR: confirm limitation date - primary period appears to expire [date]; accrual assumed as [event]; exceptions checked [list]; consider protective issue]`.
- The letter does not stop time running. PD-PAC para 17 says the pre-action steps do not alter the limitation periods and that, if proceedings are issued to meet a limitation date before the steps are complete, the parties should apply for a stay while they comply. If the date is near, say so to the lawyer first and draft nothing that assumes there is time.
- Judicial review has its own rule: the claim form must be filed promptly and in any event within 3 months of the grounds arising (CPR 54.5(1)); the time limits cannot be extended by agreement (54.5(2)). The judicial review protocol does not alter it.

### Step 3: apply the framework's timing and content
- **PD-PAC (default), para 6**: claimant's letter with concise details, the basis of the claim, a summary of the facts, what the claimant wants, and how any sum is calculated (6(a)). Defendant to respond within a reasonable time: 14 days in a straightforward case and no more than 3 months in a very complex one (6(b)), saying whether the claim is accepted and, if not, why, which facts and parts are disputed, and any counterclaim. Disclosure of key documents (6(c)). Experts: court permission is needed for expert evidence, and a single joint expert should be considered (para 7).
- **Debt Claims Protocol**: Letter of Claim before proceedings (para 3.1) with the Information Sheet and Reply Form (para 1.2 and Annex 1) and a statement of account. Debtor has 30 days from the date at the top of the letter (para 3.4). If the debtor seeks debt advice, do not start proceedings less than 30 days from receipt of the completed Reply Form or from providing requested documents, whichever is later (para 4.2).
- **Professional Negligence Protocol**: a Preliminary Notice is encouraged, not mandatory (para 5.1); acknowledgment within 21 days (5.4); then a detailed Letter of Claim (para 6) acknowledged within 21 days (7.1); the professional has three months from the Letter of Acknowledgment to respond (8.2); where possible, 14 days' written notice before proceedings are started (14.3). (Upstream described the preliminary notice as a required first step; it is not.)
- **Judicial Review Protocol**: defendants should normally respond within 14 days (para 20); do not issue before the reply date has passed unless the case is urgent (para 18); the protocol is not appropriate in very urgent cases (para 6).
- **Housing Conditions (England)**: landlord normally replies within 20 working days of receipt (para 6.2).
- **Construction and Engineering**: acknowledgment within 14 calendar days (8.1); letter of response within 28 days (8.5); claimant may commence if none is received in 28 days (8.6).
- **Personal Injury**: defendant replies within 21 calendar days of posting of the letter identifying the insurer (para 6.2).
- For any other protocol, read the paragraph on the response period before drafting; do not infer it.

### Step 4: draft
Open letter, in the form the protocol expects. Numbered sections:
1. Parties (full names; registered office for companies; your client's role).
2. Facts (numbered, chronological, each tied to an enclosed document).
3. The claim (for each cause of action: the basis, the elements, the facts applied; statute pleaded by section).
4. Loss and damage (heads, amounts, how calculated; interest basis stated, not invented).
5. Documents enclosed, and documents requested.
6. ADR: willingness to engage, preferred form, and a request for the defendant's response.
7. Response: period required (from the protocol or PD-PAC para 6(b)), what the response should address.
8. Costs: that the conduct of the parties, including compliance with PD-PAC or the protocol, is taken into account (CPR 44.2(5)(a)), and that the claimant reserves the right to make a Part 36 offer, which may be made before proceedings (CPR 36.7(1)), and a without prejudice save as to costs offer.

### Checks that make it reliable
- Protocol chosen and the choice stated; every period quoted has its paragraph number from the protocol text.
- Limitation marker present; no computed date asserted.
- Defendant correctly identified (registered name, not trading name); insurer notified where the protocol asks.
- Each enclosure exists and is referred to; each sum adds up; interest basis is stated.
- Sanctions for non-compliance are in the lawyer's mind, not in the letter as a threat: the court may stay proceedings for compliance, order costs, including on the indemnity basis, and adjust interest (PD-PAC paras 13 to 16).
- ADR: PD-PAC paras 8 to 11 and 14(c): silence or refusal may be treated as unreasonable, with costs consequences. On whether a court can stay for or order ADR, read the Court of Appeal judgment in Churchill v Merthyr Tydfil County Borough Council [2023] EWCA Civ 1416, delivered through the fetcher; do not state its holding from memory.
- Output for the lawyer, not the other side: a short cover note listing unresolved `[SOLICITOR: ...]` markers and the authorities for `citation-audit`.

### Does not do
Issue a claim, decide whether to issue protectively, certify compliance, give a limitation opinion, or send the letter.

## 2. Disclosure list

### When to use
To work out which disclosure regime governs, scope the search, and draft the list or the review document. The search is performed by people and systems outside the model.

### Ask first
Court and division; the pleadings or the list of issues; custodians; data sources (email, file shares, document management, chat and messaging apps, paper); date range; privilege positions; confidentiality and data-protection constraints on any transfer; whether the order has already been made.

### Step 1: choose the regime
| Proceedings | Regime |
|---|---|
| Business and Property Courts of England and Wales, as PD 57AD defines its scope (paras 1.1, 1.2) | Practice Direction 57AD. It displaces CPR Part 31 except the provisions of Part 31 set out in its Section II (para 1.8) |
| Excluded by PD 57AD para 1.4 unless the court orders otherwise: competition claims, public procurement claims, the Intellectual Property and Enterprise Court, the Admiralty Court, the Shorter and Flexible Trials Schemes, fixed or capped costs regimes, Part 8 claims (a party seeking disclosure in a Part 8 claim follows para 1.12) | CPR Part 31 or the court's directions |
| Other High Court proceedings and the County Court | CPR Part 31, which applies to all claims except the small claims track (31.1(2)) |
| Small claims track | Part 31 does not apply (27.2(1)(b)); the court gives directions (27.4) |
| Family proceedings | Not covered here |

State the regime, the paragraph that decides it, and any exclusion considered. Confirm the division with the lawyer: `[REGIME - confirm court and division]`. (Upstream listed "IP" generally and treated the PD 57AD certificate as signable only by the party; both are corrected here.) Less Complex Claims have a separate route (PD 57AD para 1.10, Appendix 5): Models A, B and D only (Appendix 5 para 10.1).

### Step 2A: CPR Part 31, standard disclosure
- A party discloses the documents it relies on, documents that adversely affect its case or another party's case or support another party's case, and documents a practice direction requires (31.6).
- Reasonable search; factors: number of documents, nature and complexity of the proceedings, ease and expense of retrieval, significance of any document likely to be found (31.7(2)). A category not searched on the ground of unreasonableness must be stated in the disclosure statement (31.7(3)).
- Duty limited to documents in the party's control: physical possession, a right to possession, or a right to inspect or take copies (31.8).
- One copy only, but a copy with a modification, marking or other feature on which the party relies or which affects the case is a separate document (31.9).
- The list (31.10): in the relevant practice form; identify documents in a convenient order and as concisely as possible; indicate documents for which inspection is withheld (right or duty to withhold) and documents no longer in control with what became of them; include a disclosure statement.
- Disclosure statement (31.10(5) to (7)): made by the party (or litigation friend), setting out the extent of the search, certifying understanding of the duty to disclose and that, to the best of the party's knowledge, the duty has been carried out; for an organisation it must identify the person making it and why that person is appropriate. The parties may agree in writing to disclose without a list or a statement (31.10(8)).
- Claiming a right or duty to withhold inspection: 31.19. Inadvertent inspection of a privileged document: 31.20. Failure to disclose: a party may not rely on the document without permission (31.21). Use of disclosed documents: 31.22 (see workflow 3). A false disclosure statement can found contempt proceedings (31.23).

### Step 2B: PD 57AD
- **Duties** (para 3): preserve relevant documents; disclose known adverse documents regardless of any order (3.1(2)); search responsibly; act honestly; avoid irrelevant documents. Legal representatives have parallel duties, including reviewing privilege claims (3.2). These are continuing (3.3).
- **Initial Disclosure** (para 5): with each statement of case, a list and copies of key documents relied on and key documents needed to understand the case to be met (5.1). Not required where agreed away (5.3(1), 5.8), ordered away (5.3(2)), or where a party concludes in good faith that it would involve more than about the larger of 1000 pages or 200 documents (5.3(3)). Adverse documents need not be given at this stage (5.4(3)).
- **Issues for Disclosure and the Disclosure Review Document** (paras 7 and 10): each party states within 28 days of the final statement of case whether it is likely to seek search-based Extended Disclosure (7.1); if so, the claimant serves a draft List of Issues for Disclosure within 42 days (7.2) with proposed Models (7.3); responses within 21 days of service (7.9); the parties discuss before the first case management conference (7.10). The Disclosure Review Document is how the scope is agreed (10.1). Section 2 (search proposals, with costs estimates and estimated document volumes) is completed only if Models C, D or E are sought and exchanged not later than 14 days before the conference (10.5); the single joint document is filed not later than 5 days before it (10.7); each party files and serves a signed Certificate of Compliance not less than two days before (10.8).
- **Models, per Issue** (para 8): there is no presumption that a party is entitled to search-based Extended Disclosure and no Model applies without the court's approval (8.2); use as few different Models as practical (8.3).
  - A: known adverse documents only.
  - B: key documents relied on and needed to understand the case, without limit as to quantity, plus known adverse documents; no search beyond what was done to advise or plead (Model B, sub-paragraph (2)).
  - C: particular documents or narrow classes, by request in Section 1B; broad "any or all documents relating to" wording must not be used (10.4).
  - D: documents likely to support or adversely affect a case on the Issue, by reasonable and proportionate search; narrative documents excluded unless ordered.
  - E: wide search including documents that may lead to a train of inquiry; ordered only in an exceptional case.
  Upstream said to default to Model C; the PD states no presumption, so propose the narrowest Model that fairly resolves each Issue, with reasons.
- **No Extended Disclosure ordered**: known adverse documents still go within 60 days of the first case management conference, with a Disclosure Certificate (9.2).
- **Complying with an order** (para 12): Disclosure Certificate substantially in Appendix 4 with a statement of truth that all known adverse documents have been disclosed (12.1(1)), the Extended Disclosure List of Documents unless dispensed with, and production. Non-producible documents are described with the circumstances (12.3). The certificate must identify the signatory and why that person is appropriate (12.4). A legal representative may sign if the significance has been explained to the client and written authority given (12.6): this corrects the upstream "party only" rule.

### Step 3: custodians, sources, search method
Table per Issue: custodian, source, date range, keywords or other automated searches, technology (technology-assisted review and de-duplication are disclosed in the review document), excluded sources with reasons. Name every source you cannot cover. Data-protection or cross-border constraints: `[VERIFY - transfer basis]`; do not state the lawful basis from memory.

### Step 4: privilege
Flag candidates by category (advice, litigation, without prejudice, common interest) and describe, do not reproduce, them. Counsel decides each call: `[PRIVILEGE - flagged, not reviewed]`. Redaction of privileged parts is a counsel decision.

### Output
- **Part 31**: the list as a table in the three parts the rule implies: documents for which inspection is not withheld; documents withheld, with the ground; documents no longer in control, with when and how they left. Then the disclosure statement wording, headed:
  > DRAFT, NOT AN EXECUTED STATEMENT. The search it describes must actually have been carried out. The party (or an appropriate person for an organisation) must adopt and sign it. Do not file as generated.
- **PD 57AD**: Initial Disclosure list (if due); draft List of Issues for Disclosure with Model, reasons and Model C requests; the sources table above; a costs and volume estimate if search-based Models are sought; a draft Disclosure Certificate under the same banner.
- Every entry traces to a document or source the user supplied. Never invent a document, custodian or source.

### Checks that make it reliable
Regime stated with its deciding paragraph and any exclusion; each Issue has a Model with a reason; each period has its paragraph; privilege candidates are described, not decided; the certificate or statement is scaffolding, not an executed document; the search was in fact performed before anyone signs.

### Does not do
Run the search, decide privilege, certify anything, or serve the list.

## 3. Chronology

### When to use
A source-attributed timeline from a disclosure bundle, witness statements, correspondence and public records, for a named side and case theory. Variants: working chronology (default), a statement-of-facts version, a witness-specific version.

### Ask first
Matter and the proceedings reference; the side (claimant or defendant); the case theory in one sentence; the pivot fact (the one event the case turns on); the sources and where they came from.

### Gate 1: implied undertaking (before reading any disclosed document)
CPR 31.22(1): a party to whom a document has been disclosed may use it only for the purpose of the proceedings in which it was disclosed, except where it has been read to or by the court or referred to at a public hearing (a), the court gives permission (b), or the disclosing party and the owner of the document agree (c). The court may restrict use even after public reference (31.22(2)). PD 57AD does not displace the rule: its Section II keeps 31.22.
- Confirm: do the sources come from disclosure, and in which proceedings? Is the chronology for those same proceedings?
- If the answer is a different matter, a commercial purpose or publication: stop. Do not extract until permission, agreement or public-hearing reference is established, and report to the lawyer.
- Put on the output header: `CPR 31.22: use restricted to the proceedings in which the documents were disclosed unless permitted, agreed or read in open court.`

### Gate 2: privilege posture (before extraction)
- A: all sources cleared by counsel: extract without flags.
- B: mixed or unscreened (default for a mailbox, dataroom or bundle with no review history): extract, tag each entry `priv: ok`, `priv: flag` or `priv: review`; the statement-of-facts version drops flagged entries by default.
- C: counsel has said to pause: screen first, extract nothing.
State the inferred posture on the header so counsel can override it. Pulling privileged content into a document that is later shared risks waiver; the posture is counsel's decision.

### Steps
1. Identify sources in this order: paths the user gave, the matter folder, declared sources. List any source you cannot read in Gaps; never skip silently.
2. Extract dated events: one line per event, `[date] [actor] [verb] [object or recipient] [content]`, usually one event per document.
3. De-duplicate: the same event in a calendar entry, an email and a meeting note is one entry with several sources.
4. Tag significance for the named side only. Claimant: **Key** (events establishing duty, breach, causation, loss, notice, or starting or stopping time in the claimant's favour), **Supportive** (helpful but open to challenge), **Background**. Defendant: **Key** (breaks causation, establishes limitation or an affirmative defence such as waiver, estoppel, release or contributory fault), **Supportive** (undermines the claimant's narrative), **Background**. Reserve Key for events that would move a fact-finder: if everything is Key, nothing is.
5. Attribute every entry: bundle or disclosure reference, file path or witness statement paragraph. Material from web search, model knowledge or an in-session statement is tagged `[web search - verify]`, `[model knowledge - verify]` or `[user provided]` and is not entered silently.
6. Contradictions between sources: both go in, flagged. Do not resolve them. Do not fill gaps from outside sources without asking.
7. Variants: statement of facts (Key and selected Supportive entries as numbered prose with references; privilege-flagged entries excluded); witness version (events where the named witness sends, receives, attends or is the subject).

### Output
Reviewer note (work product prepared in contemplation of litigation; litigation privilege asserted for counsel to confirm), the CPR 31.22 notice naming the proceedings, then:
- Header: matter, build date, case theory, pivot fact, side, privilege posture, source count, entry counts by tag, version.
- Timeline table: Date | Event | Tag | Privilege flag | Sources.
- Key events: for each, what happened, how it ties to the case theory, sources.
- Gaps: date ranges with no events, expected but missing events, unreadable sources.
- Rebuilds: read the prior version, rebuild from current sources, report new, changed and removed entries, bump the version, keep provenance and tags.

### Checks that make it reliable
Gate 1 and Gate 2 recorded before any extraction; no entry without a source; every outside-sourced entry tagged; counts on the header match the table; Key entries are few and each tied to the theory; contradictions flagged, not smoothed; the pivot fact appears and is sourced.

### Does not do
Resolve contradictions, decide privilege, decide what goes into a pleading, or share the chronology.

## 4. Case premortem

### When to use
Before issuing, before settlement discussions, before a funding pitch, or before taking a case: a case-level adversarial premortem that asks where the whole case loses. For stress-testing a finished document (a skeleton, opinion or statement of case), use `verification.md` instead. For a quick read use a single combined pass; for the full read run the four passes separately (in parallel sub-agents where the environment allows, otherwise in sequence).

### Ask first
Parties, forum and claim heads; brief chronology; evidence references (pointers, not re-uploaded material); the strongest version of the case as the lawyer sees it; the defence, pleaded or expected; whether any documents come from disclosure in other proceedings.

### Gate: permitted use
Same as chronology Gate 1 (CPR 31.22): if any documents were disclosed in other proceedings, stop until permission, agreement or public-hearing reference is established. If privilege posture is mixed, put `[PRIVILEGE FLAGGED]` on the brief and recommend counsel review before onward distribution.

### Steps
1. **Optimistic baseline**: the strongest version the evidence supports, as the foil for everything that follows.
2. **Evidence inspection**: document gaps and weak documents; one document contradicting another; chronology holes and dates that do not fit. Each finding gets a severity: `[EVIDENCE FLAG - H/M/L]`.
3. **Four adversarial passes**, each given the same frame: "It is trial date plus one year. This case has been lost. Walk back: what in your category caused the loss?" Each produces ranked failure scenarios.
4. **Synthesis**: diff the baseline against the findings and write the brief.

### The four attack angles
- **Procedural**: limitation expired or contested (see workflow 1 gate); non-compliance with PD-PAC or a protocol and its costs and stay consequences (PD-PAC paras 13 to 16); strike-out (CPR 3.4(2)) and summary judgment (CPR 24.3: no real prospect of succeeding and no other compelling reason for trial); costs exposure from conduct before and during proceedings (CPR 44.2(5)(a)); refusal of or silence on ADR (PD-PAC paras 11 and 14(c); Churchill, fetched, for the court's powers); service and jurisdiction defects (CPR Part 6); wrong disclosure regime (workflow 2).
- **Substantive**: each element of each cause of action unproved; causation gaps, factual and legal; failure to mitigate; affirmative defences; statutory or contractual bars (exclusions, caps, notice conditions, time bars in the contract). Name any statute or case only after fetching it.
- **Evidentiary**: privilege exposure and waiver risk; disclosure failures and adverse inferences; witness credibility, availability and inconsistency; hearsay: a party proposing to adduce hearsay in civil proceedings must give such notice as is reasonable and practicable (Civil Evidence Act 1995 s 2), and the court weighs hearsay by reliability (s 4); expert evidence needs the court's permission (CPR 35.4(1)), is restricted to what is reasonably required (35.1); authenticity and chain of custody of documents.
- **Strategic**: settlement leverage misjudged; cost against benefit and the client's objectives; reputational or regulatory exposure; information asymmetry; the other side's best alternative being stronger than assumed; funding and enforcement risk. A Part 36 offer can be made before issue (CPR 36.7(1)): consider its effect on posture, qualitatively.

### Output (one brief)
1. Reviewer note: work product, prepared in contemplation of litigation, privileged status for counsel to confirm.
2. Header: matter, date, depth (fast or thorough), privilege posture, **verdict: Steelman / Borderline / Strawman**.
3. **The one sentence**: "If we lose this, this will be why: [single sentence]."
4. Optimistic baseline.
5. Ranked failure scenarios, grouped Procedural / Substantive / Evidentiary / Strategic. Each: one paragraph, Severity (H/M/L), Likelihood (H/M/L), Mitigation.
6. Evidence inconsistencies (the step 2 flags).
7. Blind spots: what the baseline assumed resolved that the adversary found open.
8. Mitigations: one concrete action per scenario (strengthen evidence, amend, settle, withdraw, instruct differently).
9. Settlement-posture implications, qualitative only, no number: for example "several procedural failure modes rank H: settle harder than the baseline suggests; consider an offer before issue".

### Checks that make it reliable
Four angles all run (or the combined pass declared); every scenario has severity, likelihood and mitigation; the verdict is one of the three words and the sentence names one cause, not a list; rules cited have their rule number; authorities are fetched or tagged `[VERIFY]`; the brief ends with the open questions for counsel; and the lawyer is told this is a structured prompt for a conversation with counsel, not a counsel's opinion.

### Does not do
Predict the outcome, advise whether to sue, settle or withdraw, run during trial, or replace counsel's opinion.

## Verified rules and authorities

Checked on 2026-12-04. Procedure rules and protocols: page fetched from www.justice.gov.uk, title and the cited paragraph or rule number found in the text. Statutes and judgments: `uk-sources.mjs lookup`; periods in Limitation Act 1980 s 11(4) and s 14A(4) read from the legislation.gov.uk section text, since the script returns only a preview.

- Practice Direction - Pre-Action Conduct and Protocols (paras 2, 6, 7, 8 to 11, 13 to 17) - https://www.justice.gov.uk/courts/procedure-rules/civil/rules/pd_pre-action_conduct - 2026-12-04
- Pre-Action Protocols index (titles in the table above) - https://www.justice.gov.uk/courts/procedure-rules/civil/protocol - 2026-12-04
- Pre-Action Protocol for Debt Claims (paras 1.1, 1.2, 3.1, 3.4, 4.2) - https://www.justice.gov.uk/courts/procedure-rules/civil/pdf/protocols/debt-pap.pdf - 2026-12-04
- Pre-Action Protocol for Professional Negligence (paras 5.1, 5.4, 6, 7.1, 8.2, 14.3) - https://www.justice.gov.uk/courts/procedure-rules/civil/protocol/prot_neg - 2026-12-04
- Pre-Action Protocol for Judicial Review (paras 6, 18, 20) - https://www.justice.gov.uk/courts/procedure-rules/civil/protocol/prot_jrv - 2026-12-04
- Pre-Action Protocol for Housing Conditions Claims (England) (para 6.2) - https://www.justice.gov.uk/courts/procedure-rules/civil/protocol/prot_hou - 2026-12-04
- Pre-Action Protocol for Construction and Engineering Disputes (paras 1.1, 8.1, 8.5, 8.6) - https://www.justice.gov.uk/courts/procedure-rules/civil/protocol/prot_ced - 2026-12-04
- Pre-Action Protocol for Personal Injury Claims (para 6.2) - https://www.justice.gov.uk/courts/procedure-rules/civil/protocol/prot_pic - 2026-12-04
- Pre-action Protocol for Media and Communications Claims (scope para 1.1) - https://www.justice.gov.uk/courts/procedure-rules/civil/protocol/prot_def - 2026-12-04
- CPR Part 31 (31.1(2), 31.6 to 31.10, 31.19 to 31.23) - https://www.justice.gov.uk/courts/procedure-rules/civil/rules/part31 - 2026-12-04
- Practice Direction 57AD (paras 1.1 to 1.12, 3, 5, 7, 8, 9, 10, 12; Appendix 5 para 10.1) - https://www.justice.gov.uk/courts/procedure-rules/civil/rules/part-57a-business-and-property-courts/practice-direction-57ad-disclosure-in-the-business-and-property-courts - 2026-12-04
- CPR Part 27 (27.2(1)(b), 27.4) - https://www.justice.gov.uk/courts/procedure-rules/civil/rules/part27 - 2026-12-04
- CPR Part 3 (3.4(2)) - https://www.justice.gov.uk/courts/procedure-rules/civil/rules/part03 - 2026-12-04
- CPR Part 24 (24.3) - https://www.justice.gov.uk/courts/procedure-rules/civil/rules/part24 - 2026-12-04
- CPR Part 35 (35.1, 35.4(1)) - https://www.justice.gov.uk/courts/procedure-rules/civil/rules/part35 - 2026-12-04
- CPR Part 36 (36.7(1)) - https://www.justice.gov.uk/courts/procedure-rules/civil/rules/part36 - 2026-12-04
- CPR Part 44 (44.2(5)(a)) - https://www.justice.gov.uk/courts/procedure-rules/civil/rules/part-44-general-rules-about-costs - 2026-12-04
- CPR Part 54 (54.5(1), (2)) - https://www.justice.gov.uk/courts/procedure-rules/civil/rules/part54 - 2026-12-04
- CPR Part 6 (title only; no rule number relied on) - https://www.justice.gov.uk/courts/procedure-rules/civil/rules/part06 - 2026-12-04
- Limitation Act 1980 ss 2, 4A, 5, 11, 14, 14A, 14B, 29, 32 - https://www.legislation.gov.uk/ukpga/1980/58 - 2026-12-04
- Civil Evidence Act 1995 ss 2, 4 - https://www.legislation.gov.uk/ukpga/1995/38 - 2026-12-04
- Churchill v Merthyr Tydfil County Borough Council [2023] EWCA Civ 1416 (existence and the question presented only) - https://caselaw.nationalarchives.gov.uk/ewca/civ/2023/1416 - 2026-12-04
