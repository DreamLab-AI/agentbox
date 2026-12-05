# UK legal review checklists: corporate and finance document types

Adapted from mike-workflows (MIT, https://github.com/open-legal-products/mike-workflows): guarantee-agreement-review, shareholder-agreement-review, credit-agreement-review and corporate-approvals-review by Open Legal Products; bpo-agreement-review by Polina Chtchelok; design-partner-review by Victor Wang. The upstream workflows are jurisdiction-neutral; the England and Wales adaptation, the authorities and the notes below are new. Upstream's design-partner Word template and redline workflow are not carried over (redlines route through the `docx` skill; see `SKILL.md`).

This checklist supports a qualified lawyer's review and does not replace it. Every authority below was looked up on 2026-12-04 (see the appendix). Re-check currency with `uk-sources.mjs lookup` before relying on a provision. Where a proposition is textbook law for which no authority was retrieved, the text says "textbook, unverified"; do not cite it until you have read a source.

Contents: 1 Guarantee and indemnity · 2 Shareholders' agreement · 3 Facility agreement · 4 Outsourcing / BPO agreement · 5 Design partner agreement · 6 Corporate approvals · Appendix.

Use these ratings in a review table, as defined in `contract-review.md` (output format): Low (standard), Medium (manageable negotiation point), High (material legal, commercial or enforceability concern), Critical (may block signing). Start each summary with the rating and cite the clause.

---

## 1. Guarantee and indemnity

**Scope.** A guarantee, a guarantee and indemnity, or a standalone indemnity given in support of another's obligations (loan, lease, supply, performance). Bonds and letters of credit are demand instruments with different rules and are out of scope.

**Ask first.**
- Who is the client: guarantor or beneficiary (lender, landlord, supplier)?
- Is the guarantor a company, an individual, or an individual connected with the borrower (spouse, partner, director)? Is any of it consumer lending?
- Executed as a deed or under hand? Signed physically or electronically, and by whom?
- Is the underlying obligation within the Consumer Credit Act 1974 (a regulated agreement)?

### Checklist

| Point | General | Guarantor | Beneficiary |
|---|---|---|---|
| Parties and capacity | Correct names and company numbers; guarantor's capacity and authority (section 6 below); who the beneficiary is, including agents and security trustees | Confirm the guarantee is within the guarantor's powers and corporate benefit is documented | Obtain board and shareholder approvals, and certified authorities |
| Guaranteed obligations | Payment, performance, interest, costs, future advances; all-monies or specific facility | Resist all-monies and future advances beyond the intended transaction | Cover refinancings, increases and costs of enforcement |
| Guarantee or indemnity | Is liability secondary (follows the principal's) or primary (independent)? Look for "principal debtor" and indemnity wording | Resist the indemnity limb: it removes the defences available to a guarantor | Keep an indemnity limb and a principal-debtor clause as a fallback if the guarantee fails |
| Statute of Frauds writing requirement | A promise to answer for the debt, default or miscarriage of another is unenforceable unless the agreement or a memorandum is in writing signed by the party to be charged or a person lawfully authorised (Statute of Frauds 1677, s 4) | Check the signature, and whether a signed document exists at all | Obtain a signed document, ideally a deed; treat auto-generated email signatures with care |
| Cap and limits | Monetary cap, currency, interest, time limit, exclusions | Seek a cap, a long-stop date and exclusion of amendments not agreed | Cap must cover principal, interest and costs |
| Demand mechanics | Trigger, notice, evidence, conclusive certificate, payment time | Resist "on first demand without proof" and conclusive certificates | Prompt payment on demand, certificate conclusive absent manifest error |
| Co-extensiveness and defences | A guarantor's liability is generally co-extensive with the principal's; check set-off, counterclaim, limitation and set-aside | Preserve defences available to the principal | Waive them in terms; add indemnity and principal-debtor wording |
| Amendment, indulgence and discharge | Variation of the underlying contract without the guarantor's consent can discharge a guarantor unless the guarantee says otherwise; look for the anti-discharge ("indulgence") clause | Limit consent in advance to variations within the original scope; require notice | Wide consent to amendments, time, waivers, releases and new facilities, but see the note on scope below |
| Continuing security and reinstatement | Continuing security; reinstatement if a payment is avoided in insolvency | Time-limit reinstatement | Keep reinstatement and a discharge only on a clean release |
| Subrogation and subordination | Guarantor's rights against the principal until paid in full | Preserve subrogation and contribution once paid in full | Defer guarantor claims; no competition with the beneficiary |
| Representations and covenants | Capacity, solvency, no conflicts, sanctions, anti-bribery, information | Avoid repeating solvency statements | Add financial information and notification covenants |
| Costs, tax, gross-up | Enforcement costs, withholding, indemnities | Reasonable and proven costs only | Full recovery and gross-up |
| Assignment | Assignment of the benefit to successors | Consent for transfers to unrelated parties | Free assignment to financiers and successors |
| Execution formalities | Deed or simple contract; witnessing; electronic signature | Check the guarantor is not bound by an unsigned or unwitnessed draft | Section 6 execution rows; consideration issues if not a deed (textbook, unverified) |
| Law and forum | England and Wales law, forum, process agent | Seek the guarantor's home courts only if material | English law, exclusive English courts with asymmetric option |

Also check: drafting consistency (defined terms, names, cross-references, schedules); whether the guarantee relies on a conflicting entire agreement or non-reliance clause; whether security for the guarantee needs registration (section 6).

### England and Wales

- **Statute of Frauds 1677, s 4** (act reference aep/Cha2/29/3, section IV): no action upon "any speciall promise to answere for the debt default or miscarriages of another person" unless the agreement, or a memorandum or note of it, is "in Writeing and signed by the partie to be charged therewith or some other person thereunto by him lawfully authorized". Extent E+W; version valid from 2003-12-26; the revised text records that s 4 is excluded in relation to financial collateral arrangements by the Financial Collateral Arrangements (No.2) Regulations 2003 (SI 2003/3226), reg 4(1). The `uk-sources.mjs lookup` title match does not resolve this Act, so it was checked by direct fetch of the section's data.xml (see the appendix).
- **Single document is not required.** *Golden Ocean Group Ltd v Salgaocar Mining Industries Pvt Ltd* [2012] EWCA Civ 265 (as numbered in the Find Case Law text): the Statute "contains no express indication that the agreement in writing required to satisfy its terms must be in one or even a limited number of documents" ([21]); the appeal was dismissed, so a guarantee can be found in a signed series of communications. Do not rely on it where the signed series is incomplete.
- **Email signatures.** *Mehta v J Pereira Fernandes SA* [2006] EWHC 813 (Ch): an email can in principle be a s 4 note or memorandum, but an email address inserted automatically by the sender's system was not a signature ([29], [31]). Electronic Communications Act 2000, s 7 makes an electronic signature admissible as evidence of authenticity or integrity; it does not settle whether a given mark is a signature for s 4.
- **Variation and anti-discharge clause.** The beneficiary's amendment and "indulgence" clause is tested for scope. In *Triodos Bank NV v Dobbs* [2005] EWCA Civ 630 (as numbered in the Find Case Law text), the guarantee authorised the bank to agree "any amendment, variation, waiver or release" without reference to the guarantor (clause 2.4.1); the Court of Appeal allowed the guarantor's appeal against summary judgment, and one of the later loan agreements, which went "well beyond a rescheduling", was held outside the guarantee ([8], [13], [33]). It is a construction case, not a freestanding rule: read the clause against the original scope. Estoppel by convention was left for trial ([27]).
- **No oral modification.** *Rock Advertising Ltd v MWB Business Exchange Centres Ltd* [2018] UKSC 24: a "no oral modification" clause deprived the alleged oral variation of effect ([19], [20]). Relevant where a guarantee or the underlying contract requires variations in signed writing.
- **Consumer credit security.** Consumer Credit Act 1974, s 105: a security provided in relation to a regulated agreement must be expressed in writing, in prescribed form, and a copy of the executed agreement given to the surety; if the security instrument is improperly executed it "is enforceable against the surety on an order of the court only" (s 105(7)); a dismissed application leads to s 106 (ineffective securities, treated as never having effect). Section 113 prevents the security being enforced to the creditor's greater benefit than the debtor could be made to meet. Check whether the underlying agreement is regulated before anything else.
- **Consumer unfair terms.** Consumer Rights Act 2015, s 62: an unfair term of a consumer contract is not binding on the consumer. Whether an individual guarantor of a business borrowing is a "consumer", and a guarantee a "consumer contract", is a fact-specific question that was not researched; treat as an open point.
- **Reinstatement and clawback.** Insolvency Act 1986, ss 238 (transactions at an undervalue) and 239 (preferences) are the usual source of clawback risk behind reinstatement clauses (relevant time and defences not checked).
- **Limitation.** Limitation Act 1980, ss 5 and 8: six years for a simple contract, twelve for a specialty (deed).
- **Penalty and demand clauses.** Fixed sums on default are tested by *Cavendish Square Holding BV v Makdessi* [2015] UKSC 67 at [32] (a secondary obligation imposing a detriment out of all proportion to any legitimate interest in enforcing the primary obligation).
- **Individual guarantors and undue influence** (a spouse or partner guaranteeing the other's or a company's debts): the leading authority is *Royal Bank of Scotland plc v Etridge (No 2)* [2001] UKHL 44; **unverified**: Find Case Law returned a 404 for it, so retrieve it from BAILII or a subscription service before citing, and do not describe the bank's duties from memory.
- **Textbook, unverified.** The distinction between a guarantee (secondary, co-extensive) and an indemnity (primary, independent of the validity of the underlying obligation); the rule that s 4 applies to guarantees and not to true indemnities; the rule that material variation without consent discharges a guarantor (traditionally attributed to *Holme v Brunskill* (1878) 3 QBD 495, a law report not on Find Case Law). None of these was retrieved.

### Scotland and Northern Ireland

- Scots law of cautionary obligations is different (written form is governed by Scottish statute, not the 1677 Act, which shows extent E+W). The Consumer Credit Act 1974 extends UK-wide. Take local advice.

---

## 2. Shareholders' agreement

**Scope.** A private-company shareholders' agreement (investment, joint venture, founder or management), usually alongside articles of association. A listed or public company's relationship agreement is out of scope.

**Ask first.**
- Who is the client: the majority or controlling holder, or a minority (investor, founder, manager)?
- Which documents are in the package: current articles, previous amendments, cap table, register of members, the subscription agreement, any side letters?
- Is the company private? Does it have more than one class of shares?
- Is any shareholder an employee or director (leaver terms, restrictive covenants)?

### Checklist

| Point | General | Majority | Minority |
|---|---|---|---|
| Parties and cap table | Every shareholder is a party; names and numbers match the register of members; fully diluted position; options and convertibles | Bind all holders, including future ones, via a deed of adherence | Check the table against the register; confirm nothing is hidden in side letters |
| Relationship with the articles | The agreement binds only its parties; the articles bind the company and all members (Companies Act 2006, s 33). Check for conflict, and an articles-prevail clause under which the parties undertake to vote to amend | Put the key economics in the articles so that new holders are bound | Insist that key protections are mirrored in the articles; check entrenchment (s 22) |
| Share classes and class rights | Votes, dividends, preferences, conversion; variation of class rights (s 630) | Avoid class consents that become a veto over ordinary decisions | Check hidden preferences and disproportionate voting |
| Board and governance | Board size, appointment rights, observers, quorum, casting vote, committees | Quorum should not give the minority a block | Appointment right per holding threshold; the right is subject to s 168 (shareholders can remove a director by ordinary resolution notwithstanding any agreement): bind holders to vote accordingly |
| Reserved matters | List, thresholds, who consents, consequences of breach; interaction with directors' duties (s 171, s 173(2)(a)) | Narrow list; materiality thresholds; deemed consent after a period | Meaningful veto list; breach consequences (injunction, damages, leaver treatment) |
| Pre-emption on new shares | Statutory pre-emption on allotment of equity securities (s 561) unless excluded by a private company's articles (s 567) or disapplied (ss 569 to 571); contractual pre-emption; allotment authority (s 551); offer period (s 562, at least 14 days) | Disapplication and carve-outs for employee options and group issues | Pre-emption on all new issues, short carve-outs, anti-dilution |
| Transfer restrictions | Lock-in, permitted transfers, board consent over transfers, ROFR | Freedom to restructure and exit | No majority exit leaving the minority trapped |
| Drag-along | Threshold, minimum price, form of consideration, warranties and liability cap, long-stop, power of attorney | Low threshold, simple mechanics | Higher threshold, price floor, warranty liability limited to proceeds, no restrictive covenants imposed on drag |
| Tag-along | Triggers, price parity, same terms | Narrow triggers | Tag on any change of control and on sales by the majority |
| Anti-dilution | Ratchets, weighted average, carve-outs | Avoid ratchets | Weighted-average protection at least |
| Dividends and distributions | Policy, preferential dividends, reserved approval | Discretion | Preferential return and minimum distributions |
| Exit and liquidity | IPO, sale, redemption, put and call options, waterfall | Control of timing | Long-stop and exit rights |
| Deadlock | Definition, escalation, mediation, shoot-out, put and call, winding up | Avoid minority leverage | Real route out; avoid majority-favoured shoot-out |
| Good leaver and bad leaver | Definitions (dismissal for cause, resignation, death, incapacity), price (fair value, cost, nominal), time-based vesting, who determines | Strong bad-leaver call at low price | Narrow bad leaver; fair value on ordinary exits; independent valuation |
| Restrictive covenants | Non-compete, non-solicit, non-dealing: scope, duration, who is bound, whether tied to sale of shares or to employment | Protect the business broadly but defensibly | Narrow scope, short periods, severable |
| Information rights and conflicts | Accounts, budgets, inspection, related-party transactions, directors' conflicts (ss 175, 177, 182) | Limit sensitive information | Regular management information and approval of related-party dealings |
| Filing and execution | The agreement is not itself filed, but a special or unanimous resolution or agreement that amends the constitution must be filed within 15 days (ss 29, 30) | Make the filing a condition | Confirm every relevant resolution was passed and filed |
| Law and forum | Law, courts or arbitration, interim relief, specific performance | Speed and cost | Access to injunction and to unfair prejudice relief (s 994) |

Also check: drafting consistency (share class names, defined terms, cross-references, schedules); bad-leaver price against the penalty rule (see below); tax and employment-status consequences of leaver provisions (outside this checklist).

### England and Wales

- **Constitution as a contract.** Companies Act 2006, s 33: the constitution binds the company and its members as if covenants. Section 17 defines the constitution as the articles plus resolutions and agreements to which Chapter 3 applies (s 29). A shareholders' agreement is a separate contract among its parties; terms that need to bind the company or later holders belong in the articles.
- **Altering the articles and entrenchment.** Section 21: articles may be amended by special resolution (75% under s 283). Section 22 allows entrenched provisions that can be amended only on conditions stricter than a special resolution. Remember that a shareholders' agreement can bind the parties to vote but cannot, by itself, restrict the statutory power.
- **Filing.** Sections 29 and 30: a copy of every resolution or agreement to which Chapter 3 applies must be forwarded to the registrar within 15 days; failure is an offence by the company and every officer in default.
- **Removal of directors.** Section 168(1): a company may by ordinary resolution at a meeting remove a director "notwithstanding anything in any agreement between it and him". Board appointment rights in a shareholders' agreement therefore operate through voting undertakings, not through any bar on removal.
- **Directors' duties and reserved matters.** Section 171 (act within powers; exercise powers for their proper purpose) and s 173(2)(a): the duty to exercise independent judgment is not infringed by acting "in accordance with an agreement duly entered into by the company that restricts the future exercise of discretion by its directors". A reserved-matters clause binds the company only if the company is a party or the articles reflect it; nominee directors still owe the s 172 and s 175 duties to the company. On proper purposes see *Eclairs Group Ltd v JKX Oil & Gas plc* [2015] UKSC 71 ([14], [37]: the proper-purpose rule is stated in s 171(b) and governs the exercise of directors' fiduciary powers).
- **Pre-emption.** Section 561(1): a company must not allot equity securities unless it has first offered them to existing ordinary shareholders pro rata. Section 567 allows a private company's articles to exclude sections 561 and 562 generally or for particular allotments; section 568 covers articles that confer a corresponding right; section 569 allows a private company with only one class of shares to give the directors power by the articles or a special resolution to allot as if s 561 did not apply; sections 570 and 571 disapply by directors acting under a general authorisation or by special resolution. Directors need authority to allot (s 551). The offer must remain open for at least 14 days (s 562(5)). Pre-emption on transfers is purely contractual or in the articles, not statutory. The interaction of a shareholders' agreement with a company's articles was analysed in *McKillen v Misland (Cyprus) Investments Ltd* [2013] EWCA Civ 781, where the court found a breach of a transfer-restriction article whose purpose was "plain" ([25]) and held the shareholders' agreement good-faith clause gave no additional support to the claim ([54]).
- **Unfair prejudice.** Section 994: a member may petition on the ground that the company's affairs are conducted in a manner unfairly prejudicial to the members' interests. Check whether the agreement contains buy-out and valuation provisions that would be the court's likely benchmark; the leading authority on the relationship between agreement and petition is *O'Neill v Phillips*; its citation was not retrieved and it is **unverified**.
- **Leaver pricing and penalties.** A bad-leaver price set at less than market value is tested as a secondary obligation: *Cavendish Square Holding BV v Makdessi* [2015] UKSC 67 at [32]. Whether a compulsory transfer on leaving is a primary obligation (outside the penalty rule) or a secondary one is a construction question; read the clause rather than rely on the label.
- **Restrictive covenants.** Restraints are tested for a legitimate interest and reasonableness; where a covenant is partly unenforceable, severance is possible only if the offending words can be removed without adding to or modifying what remains: *Tillman v Egon Zehnder Ltd* [2019] UKSC 32 ([85]). Covenants given by a seller of shares are scrutinised less strictly than employment covenants, a textbook proposition **unverified**: *Quantum Actuarial LLP v Quantum Advisory Ltd* [2021] EWCA Civ 1872 returned a 404 from Find Case Law and was not read. Do not rely on the sale-of-business distinction without reading a source.
- **Third-party rights.** Contracts (Rights of Third Parties) Act 1999, s 1: a non-party may enforce a term that purports to confer a benefit on it unless the contract shows a contrary intention. Decide deliberately whether the company or affiliates can enforce.
- **Limitation.** Limitation Act 1980, ss 5 and 8 (six years simple contract, twelve years deed).

### Scotland and Northern Ireland

- The Companies Act 2006 extends UK-wide (the provisions above show extent E+W+S+N.I.), but the law of contract, restrictive covenants and remedies is different in Scotland and Northern Ireland, and Scotland has its own third-party rights statute (see `review-checklists.md`). Take local advice.

---

## 3. Facility agreement (loan market style)

**Scope.** A term or revolving facility agreement on LMA-style terms (the Loan Market Association's recommended forms are a trade-body template, not a primary source, and were not retrieved; the structure below follows the upstream credit-agreement checklist), including bilateral and syndicated loans.

**Ask first.**
- Is the client the borrower, a guarantor, or a lender (or agent)? Is this a leveraged, investment-grade or real-estate facility?
- Is the borrower an individual or a sole trader (consumer credit regulation: section 1 note)? Is the facility regulated?
- Which documents are in the package: term sheet, intercreditor agreement, security documents, fee letters, guarantees, hedging?
- Are any parties in a sanctions-sensitive sector or jurisdiction?

### Checklist

| Point | General | Borrower | Lender |
|---|---|---|---|
| Parties and roles | Borrowers, guarantors, agent, security agent, arrangers, original lenders; capacity and authority (section 6) | Restrict who the "obligors" are; limit group liability | Full group guarantee coverage; guarantor coverage test |
| Facilities and purpose | Tranches, availability periods, currency, accordion, purpose | Flexible purpose; no restriction on use for group working capital | Purpose clause that prevents leakage; know-your-customer conditions |
| Conditions precedent | Corporate approvals, legal opinions, security, fees | Few and objective; no lender discretion | Comprehensive CP list, with satisfaction in the lender's discretion |
| Interest, fees and default interest | Reference rate, margin, floors, fallbacks; commitment, arrangement and agency fees; default interest | Fall-back rate mechanics; no double-counting; default interest on overdue sums only | Fallback and market-disruption terms; step-up on default |
| Repayment and prepayment | Scheduled and bullet repayment, voluntary and mandatory prepayment, make-whole, cash sweep | Short notice for voluntary prepayment; no fee outside a defined period | Prepayment premium; mandatory prepayment on disposal, insurance and change of control |
| Representations | Status, powers, binding obligations, no default, litigation, accounts, no MAC; repetition | Knowledge and materiality qualifiers; repeat only on drawdown | Wide, repeated representations; no general materiality |
| Information undertakings | Accounts, compliance certificates, budgets, notices | Reasonable timetable; confidentiality | Prompt, with access rights |
| Financial covenants | Metrics, definitions (EBITDA adjustments), testing dates, cure rights, headroom | Headroom, equity cure, accurate definitions | Tight definitions; early warning |
| General undertakings | Negative pledge, disposals, financial indebtedness, restricted payments, acquisitions | Baskets and carve-outs; ordinary-course exceptions | Few baskets |
| Events of default | Non-payment, breach, misrepresentation, cross-default, insolvency, creditors' process, MAC, repudiation | Grace and remedy periods; materiality; cross-default to payment default over a threshold, not cross-acceleration | No grace on payment; cross-default; MAC; unlawfulness |
| Material adverse change | Definition and the event-of-default trigger; who decides; objective test | Narrow, objective, tied to ability to repay | Wide; reference to business, assets and condition as well as ability to pay |
| Security and guarantees | Security package, perfection, post-completion steps, release on repayment or disposal | Exclude assets outside the deal; automatic release | Registered fixed and floating charges; guarantee coverage |
| Transfers and assignments | Lender transfers, consents, white and blacklists; borrower's transfer prohibited | Consent for transfers to competitors and distressed funds; cap on increased costs | Free transfers; a borrower consent right limited to non-default periods |
| Change of control | Definition, consequences | Narrow definition; cure | Broad definition with mandatory prepayment |
| Costs, tax, increased costs | Gross-up, tax indemnity, increased costs, enforcement costs | Mitigation duty on lender; exclusions | Full gross-up and indemnities |
| Sanctions and anti-corruption | Representations and undertakings; use of proceeds; information | Knowledge qualifiers; carve-out for obligations unlawful for a lender (blocking issues) | Wide coverage, repeating representations, termination right |
| Data protection and confidentiality | Disclosure to prospective lenders and rating agencies; personal data | Confidentiality undertaking by lenders | Free disclosure to assignees |
| Law and enforcement | English law, courts, process agent; interim relief | Seek a convenient forum | Exclusive English courts for borrower, non-exclusive for lenders |

Also check: drafting consistency (definitions of Group, Obligor, Financial Indebtedness, EBITDA; cross-references; schedules); whether the agreement is a deed or simple contract; whether any guarantee, indemnity or security granted by a company to support a purchase of that company's shares triggers the financial assistance prohibition (section 6).

### England and Wales

- **MAC clauses.** *Grupo Hotelero Urvasco SA v Carey Value Added SL* [2013] EWHC 1039 (Comm) (as numbered in the Find Case Law text): the court construed MAC representation clauses in a loan agreement and a credit agreement and held that "[u]nless the adverse change in its financial condition significantly affects the borrower's ability to perform its obligations, and in particular its ability to repay the loan, it is not a material change" ([357]); the lender seeking to show a MAC "should show an adverse change over the period in question" by reference to financial information, normally ([364]); on the facts the lender proved a material adverse change in the financial condition of the guarantor (GU) but not that a representation to that effect was made, and did not prove one for the borrower (GHU) or Urvasco Ltd, so its MAC case failed ([558]). The loan agreement there was subject to Spanish law; the judge noted that no difference was suggested between Spanish and English law on the point ([345]). Treat it as persuasive on construction, not as a rule that fixes the meaning of any particular clause.
- **Charges: registration.** Companies Act 2006, s 859A: a company's charge must be delivered for registration within 21 days beginning with the day after creation; s 859H: where the documents are not delivered in time, the charge is void so far as it confers security on the company's property against a liquidator, an administrator and a creditor of the company. Check the position for every English-company security document.
- **Insolvency-triggered termination.** Insolvency Act 1986, s 233B(3): a provision of a contract for the supply of goods or services to a company ceases to have effect when the company becomes subject to a relevant insolvency procedure, to the extent that the contract or supply would terminate, or the supplier would be entitled to terminate or do any other thing, because of that; Schedule 4ZZA ("Protection of supplies under section 233B: exclusions") contains exclusions, including for essential supplies; its other exclusions were not read, so whether a facility agreement or any other contract falls within one needs checking against the Schedule.
- **Unlawful sanctions.** Sanctions and Anti-Money Laundering Act 2018, s 1: the power to make sanctions regulations. The substantive restrictions sit in the regime-specific regulations (not looked up); identify the regimes engaged by the borrower group, counterparties and use of proceeds. Bribery Act 2010, s 7: a commercial organisation is guilty of an offence if a person associated with it bribes another intending to obtain or retain business for it (defence of adequate procedures, not checked).
- **Penalty and default interest.** *Cavendish Square Holding BV v Makdessi* [2015] UKSC 67 at [32]; default interest and prepayment premia are tested as secondary obligations.
- **Consumer credit.** A facility to an individual borrower, or guaranteed or secured by an individual, may be a regulated agreement; Consumer Credit Act 1974, ss 105, 106 and 113 (see section 1).
- **Third parties and agents.** Contracts (Rights of Third Parties) Act 1999, s 1 (finance parties, agents and the security agent often rely on it).
- **Limitation.** Limitation Act 1980, ss 5 and 8.
- **Not retrieved.** The LMA recommended forms; the FCA and PRA regulatory regimes for lenders; the Companies Act 2006, s 859A statutory exceptions (read the full section).

### Scotland and Northern Ireland

- Security over Scottish assets and Scottish-law governed obligations follow different law. The charge registration provisions above are UK-wide for the extent shown, but practice differs. Take local advice.

---

## 4. Outsourcing / BPO agreement

**Scope.** Business process outsourcing, IT outsourcing and managed services, including transition in, transformation and exit. Pure SaaS (see `review-checklists.md` section 2) is a lighter variant.

**Ask first.**
- Is the client customer or supplier? Is the customer a regulated firm (financial services, insurance, utilities)? Is it a public body?
- Which staff, assets and contracts move? Are any employees in scope of TUPE?
- Which personal data will the supplier process, and where?
- Which documents are in the package: master agreement, schedules (services, service levels, charges, governance, exit, data, security), order forms, TUPE schedule?

### Checklist

| Point | General | Customer | Supplier |
|---|---|---|---|
| Scope and definitions | Services, service recipients, locations, assets, included and excluded services, dependencies | Services described by outcome; "in-scope" catch-all for services that are reasonably incidental | Closed list; dependencies and assumptions; change control for anything else |
| Transition and transformation | Plan, milestones, acceptance, relief, remedies for delay | Milestone payments tied to acceptance; delay damages | Customer dependencies and delay relief |
| Service levels and service credits | KPIs, measurement, reporting, credits, caps, earn-back, chronic failure termination | Meaningful credits; credits not the sole remedy; termination for repeated failure | Credits as the exclusive remedy up to a cap; excuse events |
| Business continuity and correction | Disaster recovery, correction plan, root-cause analysis | Obligation to correct and recover at supplier's cost | Reasonable plan; customer cooperation |
| Step-in | Trigger, scope, duration, cost, relationship to termination | Step-in on material failure and regulatory trigger; supplier bears cost | Last resort, time-limited, customer takes responsibility for its operation |
| Governance and change control | Meetings, escalation, contract manager, change procedure, benchmarking | Benchmarking rights; supplier absorbs unavoidable change | Cost recovery for out-of-scope change |
| Charges and payment | Fixed, variable, indexation, taxes, invoicing, disputes, set-off | Transparent charges; no unilateral increase; set-off | Prompt payment; interest; suspension right on non-payment |
| Staff: TUPE on entry | Whether the transfer is a relevant transfer (business transfer or service provision change); employee liability information; indemnities for pre-transfer liabilities | Supplier indemnity for liabilities relating to employees not transferring or inherited; warranties as to the list | Customer indemnity for pre-transfer liabilities and for staff who object or are not assigned |
| Staff: TUPE on exit | Same on re-tender or in-sourcing; the exit regime; obligation to provide information; indemnity from supplier for its period of employment | Indemnity for liabilities arising before the exit date; supplier not to change terms; information to the replacement | Customer or successor indemnity for post-exit liabilities and for staff assigned later |
| Assets and licences | Transfer, ownership, licences, third-party consents | Ownership of bespoke assets; transfer on exit at book value or nil | Licensing terms; third-party consents are customer's risk |
| Intellectual property | Background, foreground, licences, third-party software, open source | Customer owns deliverables and data; licence to supplier tools for the term and exit | Supplier retains tools; limited licence |
| Data protection and security | Controller/processor allocation; processing terms; international transfers; security standards; audit; incident notification | Processor clauses, audit and security standards, breach notification, regulated-firm requirements | Responsibility limited to instructions; clear customer-side responsibilities |
| Liability | Cap base and amount, super-caps (data, IP indemnity), excluded losses, carve-outs | Cap that reflects exposure; data breach super-cap; no exclusion for wilful default | Mutual cap; exclude indirect loss, loss of profit; cap on credits |
| Indemnities | IP infringement, data protection, TUPE, tax | Supplier IP and data indemnities | Narrow triggers, defence control |
| Termination and suspension | For cause, convenience, insolvency, change of control, partial termination, regulatory | Convenience right; partial termination; no supplier suspension | Early termination fees; payment for work done |
| Exit management | Exit plan, assistance, step-down, data return, knowledge transfer, charges | Detailed plan agreed at the outset and kept current; continued service during exit | Charges for exit; defined scope |
| Insolvency | Supplier insolvency; customer insolvency (Insolvency Act 1986, s 233B) | Escrow, step-in, direct agreements | Do not rely on customer-insolvency termination triggers (s 233B) |
| Subcontractors | Approval, flow-down, responsibility | Approval and flow-down; supplier liable | Free subcontracting with responsibility |
| Audit and compliance | Customer audit, regulator audit, records, anti-bribery, modern slavery | Regulator access and audit; compliance warranties | Reasonable notice and frequency |
| Boilerplate and law | Force majeure, notices, assignment, entire agreement, law and forum | Narrow force majeure; tailored dispute escalation | Standard |

Also check: consistency across schedules (definitions of services, service levels, charges, exit); that credits and liability caps interact as intended; the order of precedence among documents.

### England and Wales

- **TUPE.** Transfer of Undertakings (Protection of Employment) Regulations 2006, reg 3(1): the Regulations apply to a business transfer and to a "service provision change", which includes activities ceasing to be carried out by a client and carried out instead by a contractor (reg 3(1)(b)(i)), by a subsequent contractor (reg 3(1)(b)(ii)), or taken back in-house by the client (reg 3(1)(b)(iii)); the conditions in reg 3(3) must be satisfied (not read in full here). So TUPE can apply on entry, on re-tender and on exit. Reg 4: a relevant transfer does not terminate the contract of employment of a person employed by the transferor and assigned to the organised grouping, unless the employee objects (reg 4(7)). Reg 7: dismissal because of the transfer. Reg 11: the transferor must notify the transferee of the employee liability information. Reg 13: the employer must inform, and in the case of measures consult, appropriate representatives of affected employees long enough before the transfer; reg 15: complaint to an employment tribunal for failure to inform or consult. Extent: UK-wide; valid date shown in the appendix. The Employment Rights Act 2025 is being commenced in stages: check its commencement for any employment changes affecting transfers (not looked up here).
- **Data protection.** UK GDPR, Article 28 (the controller shall use only processors providing sufficient guarantees to implement appropriate technical and organisational measures; contract content is set by the rest of the Article, not read in full here), Article 32 (security of processing) and Article 33 (notification of a personal data breach). International transfers: the Chapter V text has been rewritten by the Data (Use and Access) Act 2025: Article 44 is shown as omitted in the lookup output and the general principle for transfers now appears in Article 44A; check Article 46 (appropriate safeguards) for the mechanism used. See `review-checklists.md` section 3 for the DPA checklist.
- **Insolvency.** Insolvency Act 1986, s 233B(3) (see section 3); extent E+W+S; Schedule 4ZZA contains exclusions that were not read. A supplier to an insolvent customer should not rely on insolvency termination triggers without checking the exclusions.
- **Limitation of liability.** Unfair Contract Terms Act 1977, s 3 (liability arising in contract where one party deals on the other's written standard terms of business); Consumer Rights Act 2015, s 62 for consumer contracts. A negotiated bespoke outsourcing is less likely to be "standard terms", but a supplier's standard schedule may be; check.
- **Penalties.** Service credits and termination payments are tested under *Cavendish Square Holding BV v Makdessi* [2015] UKSC 67 at [32]; service credits framed as a price adjustment, not a payment on breach, sit outside the penalty rule on a construction analysis (textbook, unverified).
- **Bribery and sanctions flow-down.** Bribery Act 2010, s 7; Sanctions and Anti-Money Laundering Act 2018, s 1.
- **Regulated customers (named only, not retrieved, unverified).** If the customer is an FCA-authorised firm, the FCA Handbook outsourcing rules (SYSC 8, and the operational resilience and critical third-party arrangements) will impose mandatory contract terms (audit and access, termination, sub-outsourcing, business continuity). For a PRA-authorised firm see the PRA's outsourcing and third-party risk management supervisory statement (SS2/21). These are named from general knowledge: fetch the current text from the regulator before advising, and treat the mandatory-term list as unknown until you have.
- **Public customers.** If the customer is a contracting authority, procurement law (the Procurement Act 2023) may constrain modification, exit and term; not researched.

### Scotland and Northern Ireland

- TUPE and UK GDPR apply UK-wide (extent E+W+S+N.I. in the lookups). Section 233B shows extent E+W+S (not Northern Ireland). Contract law, limitation and remedies differ in Scotland and Northern Ireland. Take local advice.

---

## 5. Design partner agreement

**Scope.** An early-access or co-design agreement between a vendor (provider) and a customer (design partner), usually pre-commercial, covering access, feedback, feature commitments, confidentiality, data, IP, publicity and conversion to a paid contract. Not for a pure trial or evaluation with no meaningful co-design obligations, nor for a normal commercial subscription.

**Ask first.**
- Is the client the provider or the design partner? Whose paper? How early is the product?
- Is the arrangement really a design partnership, or a pilot, services engagement or joint development in disguise?
- Is there a separate NDA, DPA or order form? Reconcile them.
- Is the design partner a regulated entity, a public body, or in a sector with security requirements?

### Checklist

| Point | General | Partner (customer) | Provider (vendor) |
|---|---|---|---|
| Characterisation | Design partner, pilot, paid services, joint development? Label vs substance | Check that no unpaid labour or commitment is hidden | Avoid commitments that make it a services contract |
| Access and permitted use | Product, environment, users, production use, support, availability, third-party dependencies | Clear access, security and support; production use only if agreed | No SLA or warranty; access may be suspended |
| Partner obligations | Testing, meetings, feedback cadence, personnel, data contributions, references | Realistic, with remedies only for wilful default | Minimum feedback commitment; cooperation |
| Provider obligations and features | Onboarding, roadmap, feature commitments, dates, acceptance, updates | Firm commitments or termination rights if not delivered | Aspirational roadmap language; no commitment |
| Fees | Free or paid; discount; credits; taxes | Credits and refunds on conversion | Fees for any professional services |
| Term, termination and wind-down | Duration, extension, convenience and cause, suspension, return and deletion | Notice and cure; wind-down period; return of data | Early termination if product changes |
| Commercial conversion | Optional or mandatory conversion, pricing, discounts, exclusivity, minimums | Option but no obligation; fixed pricing and discounts | Conversion commitment or reasonable price on conversion |
| Confidentiality | Definition, marking, exclusions, compelled disclosure, residuals, term, relationship with any NDA | Roadmap and partner data protected; no residuals clause | Protect product and roadmap; permit use of feedback |
| Data, security and DPA | Categories, ownership, instructions, aggregation and de-identification, AI and model training, incidents, subprocessors, transfers | No training on partner data without consent; security measures | Right to use usage data and de-identified aggregates |
| Intellectual property and feedback | Background IP, product and improvements, custom features, feedback licence or assignment, joint IP | Feedback licence (not assignment); ownership of partner data and any bespoke work | Own all product improvements; broad feedback licence or assignment |
| Publicity and references | Private references vs public name and logo, case studies, press | Prior approval for each use | Reference right; logo licence |
| Warranties and disclaimers | As-is, authority, rights in contributed material, legal compliance, non-infringement | Basic authority and compliance warranties by provider | As-is, no performance warranty |
| Liability and indemnity | Cap, exclusions, super-caps, indemnities, insurance | Provider liability for data breach and IP infringement | Low cap, exclusion of indirect loss, no IP indemnity for beta |
| Exclusivity and restrictions | Exclusivity, MFN, non-compete, non-solicit | Avoid exclusivity and non-compete | Seek exclusivity or MFN |
| General terms | Assignment, change of control, subcontracting, notices, law and forum, modification, third-party rights | Standard | Standard |

Also check: that no commitment sits only in an order form, a roadmap link or a URL; drafting consistency.

### England and Wales

- **Written assignment of intellectual property.** An assignment of copyright must be in writing signed by or on behalf of the assignor: Copyright, Designs and Patents Act 1988, s 90(3) ("An assignment of copyright is not effective unless it is in writing signed by or on behalf of the assignor"; s 11 deals with first ownership). An assignment of a patent or any right in it is void unless in writing signed by or on behalf of the assignor: Patents Act 1977, s 30(6). A feedback clause that "assigns" feedback needs a proper written, signed assignment; a licence is usually safer for the partner.
- **Standard terms.** Unfair Contract Terms Act 1977, s 3: where one party deals on the other's written standard terms of business, the other cannot (subject to reasonableness) by reference to a contract term exclude or restrict liability for its own breach, or claim to be entitled to render a substantially different performance or no performance. "As is" and no-warranty clauses in a vendor's standard design-partner paper may be caught.
- **Misrepresentation.** Misrepresentation Act 1967, s 2(1): where a person has entered into a contract after a misrepresentation by another party and suffered loss, the maker is liable in damages as if the misrepresentation had been fraudulent, unless he proves he had reasonable ground to believe, and did believe up to the time the contract was made, that the facts represented were true. Check that roadmap statements and demos are covered by an appropriate non-reliance clause (s 3 of the Act, not looked up, restricts exclusion clauses) and are not drafted as promises.
- **No oral modification.** *Rock Advertising Ltd v MWB Business Exchange Centres Ltd* [2018] UKSC 24 ([19], [20]): a variation clause requiring writing is effective, so an informal variation of a design-partner commitment (for example a verbal promise of a feature) may be ineffective, and a provider's informal promise may bind or not depending on the clause.
- **Restrictive terms.** Exclusivity, non-compete and non-solicit terms are tested for legitimate interest and reasonableness: *Tillman v Egon Zehnder Ltd* [2019] UKSC 32 ([85], severance).
- **Data and AI.** UK GDPR Articles 28 and 32 where the provider processes the partner's personal data; see section 4 for the Chapter V rewrite. A training-on-customer-data permission is a separate decision from the processing terms.
- **Penalty.** *Cavendish Square Holding BV v Makdessi* [2015] UKSC 67 at [32] for fixed fees on early termination or failed conversion.
- **Third-party rights.** Contracts (Rights of Third Parties) Act 1999, s 1.

### Scotland and Northern Ireland

- The Copyright, Designs and Patents Act 1988 and the Patents Act 1977 are UK-wide in extent (the patent section shows E+W+N.I.; check Scotland separately). Contract law, formalities and remedies differ in Scotland. Take local advice.

---

## 6. Corporate approvals

**Scope.** Whether a company's approvals for a transaction (guarantee, loan, security, share issue, sale, related-party deal) appear complete and consistent with its records. This is a records review: it does not conclude that an approval is valid unless the records are before you. If records are missing, say so and say how that limits the review.

**Ask first.**
- Which company is acting (acting entity), and who is relying (lender, buyer, counterparty)?
- Which records are available: certificate of incorporation (and name changes), current articles and any amendments, register of directors, register of members and PSC register, board minutes and resolutions, written resolutions of members, shareholders' agreement, power of attorney, specimen signatures, Companies House filings and charges register?
- Is the company private or public? A member of a group?

### Checklist

| Point | General | Company (acting) | Counterparty relying |
|---|---|---|---|
| Identity and status | Name, number, registered office, status, no strike-off or dissolution; matches the contract and the registry | Correct execution name; correct incorporation details | Search the registry; check name changes |
| Capacity and constitution | Articles do not prevent the transaction; objects, borrowing and guarantee limits; entrenchment; any limits derived from members' resolutions or a shareholders' agreement | Check the articles first, especially any reserved matters | Do not rely on s 40 if put on notice or not acting in good faith |
| Board authority | Who decided; quorum; notice; conflicts; casting vote; delegation to a committee or officer | Minute shows the decision to enter and authorise signing | Certified minutes or a written resolution; delegated authority matrix |
| Directors' duties | Act within powers and for proper purposes; promote the company's success; independent judgment; care, skill and diligence; avoid conflicts; no third-party benefits; declare interests (Companies Act 2006, ss 171 to 177) | Record the reasons, particularly for upstream and cross-stream guarantees | Check solvency and benefit evidence where relevant |
| Conflicts and declarations | Proposed transactions (s 177, before the company enters), existing transactions (s 182, as soon as reasonably practicable); authorisation of a conflict situation (s 175), counting of quorum and votes (s 175(6)) | Minutes show declarations; the interested director does not count in the quorum or vote where required | Obtain the declarations or the records of them |
| Members' approval: substantial property transactions | Section 190 and the thresholds in s 191 (above 10% of asset value and over £5,000, or above £100,000); consequences (s 195); affirmation (s 196) | Obtain the resolution or make the arrangement conditional on it | Check the asset value test; check s 195 exposure |
| Members' approval: loans and quasi-loans | Loans to directors (s 197) require members' approval with the memorandum under s 197(3); quasi-loans and loans to connected persons and credit transactions for public companies and associated companies (ss 198, 200, 201); consequences (s 213) | Check whether a guarantee or security in connection with a loan to a director is caught | Obtain the memorandum and resolution |
| Financial assistance | Prohibited for a public company, or a subsidiary of a public company, in connection with acquisition of shares in that public company (s 678) and for a public company assisting acquisition of shares in its private holding company (s 679); exceptions (s 681); that the old general prohibition on private-company assistance no longer applies is textbook, unverified | Identify the acquirer and the target; identify liabilities incurred to acquire | Check the structure; ask whether any target or subsidiary is a public company |
| Members' approval: other | Special resolution for amendments to articles (s 21, s 283); ordinary resolution (s 282); written resolutions of a private company (s 288); class consents; shareholders' agreement approvals | Check the correct majority, class and notice | Check the resolution and the registry filings |
| Share issues and pre-emption | Authority to allot (s 551); pre-emption and disapplication (ss 561, 567, 569 to 571) | Evidence of authority and disapplication | Check authority before relying on shares issued |
| Execution formalities | A document is executed by a company by two authorised signatories, or by one director in the presence of a witness who attests the signature (s 44(2)); a deed must be executed and delivered (s 46); instrument must make clear on its face that it is intended as a deed (Law of Property (Miscellaneous Provisions) Act 1989, s 1(2)) | Use the right signature block; witness details; delivery | Check blocks match the constitution and the records; check counterparts and electronic signatures |
| Attorneys and delegates | Power of attorney; scope; execution as a deed; authority for the attorney to sign in own name (Powers of Attorney Act 1971, s 7) | Certified copy and specimen signature | Verify the power and the donor's capacity |
| Director identity verification | An individual must not act as a director unless identity is verified (s 167M); offence | Check status of each signing director | Ask for evidence where the signatory is a director |
| Charges and registration | Registration of the charge within 21 days (s 859A) and consequences of failure (s 859H) | Prepare and file particulars on time | Condition subsequent: confirm registration |
| Filings and post-completion | Resolutions affecting the constitution (s 29, s 30: 15 days), new articles, allotment returns, confirmation statements | Diary the filings | Obtain evidence of filing |
| Ratification and informal approval | Ratification of directors' conduct (s 239); informal unanimous assent by members (the Duomatic principle) | Use only where genuinely needed and recorded | Do not rely on informal approval without evidence |

Rate each row Low, Medium, High or Critical in the review table. Absence of a required approval, or of evidence of one, is at least High.

### England and Wales

- **Directors' power to bind.** Companies Act 2006, s 40: in favour of a person dealing with a company in good faith, the power of the directors to bind the company, or authorise others to do so, is deemed free of any limitation under the constitution; the person dealing with the company need not enquire, is presumed to act in good faith, and is not in bad faith merely by knowing that an act is beyond the directors' powers. Section 39: validity of an act is not called into question for lack of capacity. Section 41: where s 40 is relied on and the parties include a director of the company or its holding company, or a person connected with them, the transaction is voidable at the instance of the company. So s 40 is a protection for the counterparty, not a licence to skip the approvals, and it does not cover related-party deals.
- **Duties.** Sections 171 to 177: the seven duties codified in Part 10 Chapter 2 (the proper-purpose duty is s 171(b)); section 173(2)(a) permits acting in accordance with an agreement duly entered into by the company that restricts the future exercise of discretion. Section 175: avoid conflicts; the duty does not apply to a conflict arising in relation to a transaction or arrangement with the company (s 175(3)), which is dealt with by ss 177 and 182; authorisation by the directors under s 175(4) and (5) is effective only if the quorum is met without the interested directors and the matter was agreed without their votes counted or would have been had they not been counted (s 175(6)). Section 177(4): any declaration must be made before the company enters into the transaction; s 177(6): a director need not declare an interest in specified cases (not likely to give rise to a conflict; other directors already aware; service contract terms already considered). Section 182(4): as soon as reasonably practicable; failure does not affect the underlying duty to make the declaration. Section 184 governs notice in writing.
- **Substantial property transactions.** Section 190(1): the company may not enter into an arrangement under which a director (or one of its holding company's directors) or a connected person acquires from, or sells to, the company a substantial non-cash asset unless the arrangement is approved by a resolution of the members or is conditional on approval; a company is not subject to liability for the failure itself (s 190(3)); no approval is needed from members of a body corporate that is not a UK-registered company or is a wholly owned subsidiary (s 190(4)). Section 195: the arrangement is voidable at the instance of the company, with the exceptions listed; section 196: affirmation within a reasonable period.
- **Loans.** Section 197(1): a company may not make a loan to a director of it or its holding company, or give a guarantee or security in connection with such a loan, without members' approval; s 197(3) requires a memorandum of the nature of the transaction, the amount and purpose, and the extent of the company's liability, to be made available to members before the resolution; s 213: the transaction is voidable at the company's instance unless the exceptions apply and the directors and others may be liable to account. The extra restrictions in ss 198, 200 and 201 (quasi-loans, loans to connected persons, credit transactions) apply to public companies and companies associated with a public company, as the lookup shows. Exceptions in the later sections of Chapter 4 (for example for small amounts or expenditure on company business) were not read.
- **Financial assistance.** Section 678(1): where a person is acquiring or proposing to acquire shares in a public company, it is not lawful for that company, or a subsidiary of it, to give financial assistance directly or indirectly for the purpose of the acquisition before or at the same time as it takes place; s 678(3) extends this to assistance to reduce or discharge a liability incurred for the acquisition. Section 678(2) provides the principal-purpose and larger-purpose exceptions. Section 679 is the corresponding prohibition for assistance given by a public company for acquisition of shares in its private holding company. Section 681 sets unconditional exceptions. These apply to public companies and their subsidiaries and, in the case of s 679, to the public company giving assistance: that Chapter 2 prohibits assistance only by public companies (and their subsidiaries) is the effect of the text read; that the old general prohibition on private-company assistance was repealed is textbook, unverified. Always identify whether the target, or any company in the chain, is public.
- **Resolutions.** Section 282 (ordinary resolution, simple majority), s 283 (special resolution, 75%), s 288 (written resolutions are for private companies only). Section 29 and 30: resolutions and agreements affecting the constitution must be filed within 15 days.
- **Deeds and execution.** Companies Act 2006, s 44: a document is executed by a company by affixing the common seal or by signature of two authorised signatories (every director, and in a private company with a secretary or a public company, the secretary), or by a director in the presence of a witness who attests the signature (s 44(2)); a document so signed and expressed to be executed by the company has the same effect as one executed under seal (s 44(4)); in favour of a purchaser in good faith for valuable consideration, a document purporting to be signed in accordance with s 44(2) is deemed duly executed (s 44(5)); a person signing for more than one company must sign separately in each capacity (s 44(6)). Section 46: a document is validly executed by a company as a deed if it is duly executed and delivered as a deed, and is presumed delivered on execution unless a contrary intention is proved. Law of Property (Miscellaneous Provisions) Act 1989, s 1(2): an instrument is not a deed unless it makes clear on its face that it is intended to be a deed and is validly executed as one. Section 43 deals with company contracts generally. Powers of Attorney Act 1971, s 7: an individual attorney may execute instruments with his own signature by the authority of the donor.
- **Electronic execution.** Electronic Communications Act 2000, s 7 on admissibility of electronic signatures. Whether and how a deed may be executed electronically, and virtual witnessing, depends on practice not retrieved here (the Law Commission's report on electronic execution was not read); flag to the supervising lawyer.
- **Charges.** Companies Act 2006, ss 859A and 859H (see section 3).
- **Case on proper purposes.** *Eclairs Group Ltd v JKX Oil & Gas plc* [2015] UKSC 71 ([14], [37]). The case concerned directors' use of a statutory power to restrict shareholders' rights (restriction notices); read the whole judgment before applying it to a different power.
- **Informal approval and ratification (not retrieved).** The Duomatic principle (unanimous informal assent of the members who would be entitled to vote) is textbook law, but no authority was retrieved: *Re Duomatic Ltd* [1969] 2 Ch 365 is **unverified** (pre-neutral-citation law report; not on Find Case Law). *EIC Services Ltd v Phipps* [2004] EWCA Civ 1069 was retrieved and read for the point, but its text as delivered does not discuss Duomatic, so it is not cited for it. Section 239 deals with ratification by the company of conduct amounting to negligence, default, breach of duty or breach of trust, and requires the votes of the director concerned and connected persons to be disregarded (text not read in full).

### Scotland and Northern Ireland

- The Companies Act 2006 extends UK-wide for all provisions above, but execution formalities differ in Scotland (the Requirements of Writing (Scotland) Act 1995, not looked up). The 1989 Act shows extent E+W; the Powers of Attorney Act 1971 shows E+W. Take local advice.

---

## Authorities checked on 2026-12-04

All checked on 2026-12-04. "Lookup" means `node skills/uk-legal/scripts/uk-sources.mjs lookup` (or its `fetchProvision` and `fetchJudgment` functions run in a batch to save the full text); the lookup reports title, extent, the date from which the text is valid ("valid"), status, whether a provision is prospective or repealed, and the count of unapplied effects. Statutes show status "revised" and no unapplied effects unless stated.

**Statutes and regulations**

- Statute of Frauds 1677, s 4 (aep/Cha2/29/3, section IV): the title lookup failed ("no exact title match", for "Statute of Frauds 1677", "Statute of Frauds" and "Statute of Frauds (1677)"); read by direct fetch of https://www.legislation.gov.uk/aep/Cha2/29/3/section/IV/data.xml (document title "Statute of Frauds (1677)", status revised, extent E+W, valid from 2003-12-26; the text records the partial repeals by the Law Reform (Enforcement of Contracts) Act 1954 and notes that s 4 is excluded by SI 2003/3226, reg 4(1)). Not delivered through the lookup tool.
- Financial Collateral Arrangements (No.2) Regulations 2003 (SI 2003/3226), reg 4: valid 2024-01-04, extent E+W+S+N.I.: https://www.legislation.gov.uk/uksi/2003/3226/regulation/4
- Companies Act 2006 (extent E+W+S+N.I., valid 2026-11-27, no unapplied effects), ss 17, 21, 22, 29, 30, 33, 39, 40, 41, 43, 44, 46, 167M, 168, 171, 172, 173, 174, 175, 176, 177, 180, 182, 184, 190, 191, 195, 196, 197, 198, 200, 201, 213, 239, 282, 283, 288, 551, 561, 562, 567, 568, 569, 570, 571, 630, 677, 678, 679, 681, 859A, 859H, 994: https://www.legislation.gov.uk/ukpga/2006/46/section/175 (and /section/{n}). Sections 180, 239, 630, 677, 681, 859A (exceptions), 994 and 172 to 174, 176 were looked up for existence and heading only; their text was not read in full.
- Law of Property (Miscellaneous Provisions) Act 1989, s 1: valid 2010-06-30, extent E+W: https://www.legislation.gov.uk/ukpga/1989/34/section/1
- Powers of Attorney Act 1971, s 7: valid 2023-11-18, extent E+W: https://www.legislation.gov.uk/ukpga/1971/27/section/7
- Electronic Communications Act 2000, s 7: valid 2016-07-22, extent E+W+S+N.I.: https://www.legislation.gov.uk/ukpga/2000/7/section/7
- Consumer Credit Act 1974, ss 105, 106, 113: valid 2026-09-30, extent E+W+S+N.I.: https://www.legislation.gov.uk/ukpga/1974/39/section/105 (and /section/106, /section/113)
- Consumer Rights Act 2015, s 62: valid 2026-10-29, extent E+W+S+N.I.: https://www.legislation.gov.uk/ukpga/2015/15/section/62
- Insolvency Act 1986, ss 233B, 238, 239 and Schedule 4ZZA: valid 2026-10-01; s 233B extent E+W+S, ss 238 and 239 extent E+W, Sch 4ZZA extent E+W+S+N.I.: https://www.legislation.gov.uk/ukpga/1986/45/section/233B (and /section/238, /section/239, /schedule/4ZZA)
- Contracts (Rights of Third Parties) Act 1999, s 1: valid 2014-04-22, extent E+W+N.I.: https://www.legislation.gov.uk/ukpga/1999/31/section/1
- Misrepresentation Act 1967, s 2: valid 2015-10-01, extent E+W; one unapplied effect on s 2(4) (words substituted by SI 2025/381, not yet in force): https://www.legislation.gov.uk/ukpga/1967/7/section/2
- Unfair Contract Terms Act 1977, s 3: valid 2016-10-01, extent E+W+N.I.: https://www.legislation.gov.uk/ukpga/1977/50/section/3
- Sanctions and Anti-Money Laundering Act 2018, s 1: valid 2026-10-15, extent E+W+S+N.I.: https://www.legislation.gov.uk/ukpga/2018/13/section/1
- Bribery Act 2010, s 7: valid 2024-01-15, extent E+W+S+N.I.: https://www.legislation.gov.uk/ukpga/2010/23/section/7
- Limitation Act 1980, ss 5, 8: valid 2026-06-29, extent E+W: https://www.legislation.gov.uk/ukpga/1980/58/section/5 (and /section/8)
- Copyright, Designs and Patents Act 1988, ss 11, 90: valid 2026-07-15, extent E+W+S+N.I.: https://www.legislation.gov.uk/ukpga/1988/48/section/90 (and /section/11)
- Patents Act 1977, s 30: valid 2025-01-01, extent E+W+N.I.: https://www.legislation.gov.uk/ukpga/1977/37/section/30
- Transfer of Undertakings (Protection of Employment) Regulations 2006, regs 3, 4, 7, 11, 13, 15: valid 2026-10-05, extent E+W+S+N.I.: https://www.legislation.gov.uk/uksi/2006/246/regulation/3 (and the other regulations)
- UK GDPR (Regulation (EU) 2016/679 as retained), Articles 28, 32, 33, 44A, 46: valid 2026-09-30, extent E+W+S+N.I.; Article 44 returns omitted text (". . .") because it was rewritten by the Data (Use and Access) Act 2025: https://www.legislation.gov.uk/eur/2016/679/article/28 (and the other articles)

**Cases** (delivered from Find Case Law by `fetchJudgment`; paragraph numbers are as they appear in the Find Case Law text)

- Golden Ocean Group Ltd v Salgaocar Mining Industries PVT Ltd & Anor [2012] EWCA Civ 265 (9 March 2012): 115 paragraphs.
- Mehta v J Pereira Fernandes SA [2006] EWHC 813 (Ch) (7 April 2006): 34 paragraphs.
- Triodos Bank NV v Dobbs [2005] EWCA Civ 630 (24 May 2005): 48 paragraphs (the order is numbered [1] to [4] ahead of the judgments).
- Rock Advertising Limited v MWB Business Exchange Centres Limited [2018] UKSC 24 (16 May 2018): 33 paragraphs.
- Grupo Hotelero Urvasco SA v Carey Value Added SL & Anor [2013] EWHC 1039 (Comm) (26 April 2013): 961 paragraphs in the tool's count, with a contents list that repeats numbers; the MAC passages are at [357] and [364].
- McKillen v Misland (Cyprus) Investments Ltd & Ors [2013] EWCA Civ 781 (3 July 2013): 199 paragraphs.
- Eclairs Group Ltd v JKX Oil & Gas plc [2015] UKSC 71 (2 December 2015): 60 paragraphs.
- Tillman v Egon Zehnder Ltd [2019] UKSC 32 (3 July 2019): 93 paragraphs.
- Cavendish Square Holding BV v Talal El Makdessi [2015] UKSC 67 (4 November 2015): 320 paragraphs.
- EIC Services Ltd & Anor v Phipps & Ors [2004] EWCA Civ 1069 (30 July 2004): delivered and read for the Duomatic point; not cited for it.

**Unverified (named in the text; not delivered)**

- Royal Bank of Scotland plc v Etridge (No 2) [2001] UKHL 44: Find Case Law 404.
- Actionstrength Ltd v International Glass Engineering [2003] UKHL 17 (not named in the text above; Find Case Law 404, recorded to avoid repeating the attempt).
- Shah v Shah [2001] EWCA Civ 527 (deed witnessing; not named in the text): Find Case Law 404.
- Quantum Actuarial LLP v Quantum Advisory Ltd [2021] EWCA Civ 1872: Find Case Law 404.
- Concord Trust v Law Debenture Trust Corp plc [2005] UKHL 27 (events of default; not named in the text): Find Case Law 404.
- Holme v Brunskill (1878) 3 QBD 495; Re Duomatic Ltd [1969] 2 Ch 365: law reports not retrieved; O'Neill v Phillips: citation not retrieved. Named only as leads.
- FCA Handbook SYSC 8 and PRA SS2/21: not fetched.
- Loan Market Association recommended forms: not fetched.
- Restrictive Trade Practices Act 1976 (lookup attempt failed; not relevant; not cited).

**Citation audit (skill `citation-audit`, profile `uk`, run 2026-12-04; Rounds 1 and 2 run straight through, the per-round gates collapsed).** Sources were delivered with `uk-sources.mjs fetch`. Round 1 (existence): 33 authorities passed, 10 returned amendment-not-yet-applied flags (AMBER: statutes with unapplied amendments, noted in the lookup output, none affecting a cited provision as far as read), and 8 were RED because they could not be delivered: the unverified authorities listed above (the five Find Case Law 404s, the pre-neutral-citation law report, the Restrictive Trade Practices Act lookup that found no Act of that title, and the retained EU Regulation, which is not a "UK primary source" to the fetcher but was verified by lookup under its title "UK GDPR"). Round 2 (quotations): 3 RED and 8 AMBER. The RED rows are the two Statute of Frauds quotations (the fetcher cannot resolve that Act; the quotations were matched by hand against the section's data.xml, see above) and one Schedule heading; the AMBER rows are attribution artefacts (the matcher tied a quotation to a neighbouring citation; each was confirmed verbatim in the source the text names, namely the Companies Act 2006, the Consumer Credit Act 1974, the Copyright, Designs and Patents Act 1988, *Golden Ocean*, *Triodos* and *Grupo Hotelero*). Round 3 (characterisations) was not run: the pinpoints were taken from the judgments' text as numbered in Find Case Law and read as described, but a human has not ruled on each "held that" sentence.

**Pinpoints.** The citation-audit extractor did not tie any "at [n]" pinpoint to a quotation (it reported zero pinpoints), so every judgment pinpoint in this file was checked by a script that finds the cited passage in the delivered Find Case Law text and prints the enclosing paragraph marker: all agree with the text (*Golden Ocean* [21]; *Triodos* [1], [8], [13], [27], [30], [33]; *Mehta* [29], [31]; *Rock Advertising* [19], [20]; *Eclairs* [14], [37]; *McKillen* [25], [54]; *Tillman* [85]; *Makdessi* [32]; *Grupo Hotelero* [345], [357], [364], [558]). In *Triodos* the judgments of the three Lords Justices are numbered in one running sequence after the order ([1] to [4]); in *Golden Ocean* the judgment quotes the first-instance judge's numbered passages, so the markers are not strictly increasing in places; the pinpoints cited above were taken from passages in the Court of Appeal's own running text.
