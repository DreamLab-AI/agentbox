# UK legal review checklists by document type

Adapted from mike-workflows (MIT): nda-review, employment-agreement-review, commercial-lease-review by Open Legal Products; msa-review and dpa-review by Victor Wang. England and Wales adaptation and authorities are new.

This checklist supports a qualified lawyer's review and does not replace it. Every authority below was checked on 2026-12-04 (see the appendix). Re-check currency with `uk-sources.mjs lookup` before relying on a provision, especially where a note says "commencement".

Contents: 1 NDA · 2 Services agreement / MSA · 3 Data processing agreement · 4 Employment contract · 5 Commercial lease · Appendix.

---

## 1. Non-disclosure agreement

**Scope.** Mutual or one-way confidentiality agreement between businesses, or a business and an individual. Employee confidentiality terms also sit in section 4.

**Ask first.**
- Which party is the client: discloser, recipient, or both (mutual)?
- Is any party a consumer or an employee/worker? (Different regime; see below.)
- Is there consideration for a one-way NDA, or is it executed as a deed?
- Purpose of the disclosure (deal, financing, due diligence, product evaluation)?

### Checklist (General, plus the client's side)

| Point | General | Discloser | Recipient |
|---|---|---|---|
| Parties and structure | Correct legal names and company numbers; mutual vs one-way; affiliates; mismatched roles | Obligations bind affiliates that will receive information | Do not take on obligations for affiliates you cannot control |
| Purpose | Permitted purpose stated narrowly | Resist purpose wide enough to allow use beyond the deal | Purpose must cover evaluation, negotiation and any follow-on deal |
| Definition | Oral, visual, derived, pre-existing material, copies and notes; marking requirements | Avoid marking-only definitions; cover derived material | Resist "all information of any kind"; require reasonable identification |
| Exclusions | Public domain (not through breach), already known, independently developed, third-party receipt | Recipient bears the burden of proving an exclusion | Standard exclusions present; no impossible proof burden |
| Standard of care and use | Use only for the purpose; need-to-know; security standard | Standard at least equal to own and reasonable care; breach notification | Own-information standard; avoid strict liability |
| Permitted recipients | Affiliates, advisers, financiers, insurers; written equivalent duties | Limit categories; recipients must be bound | Include the advisers and financiers needed for the deal |
| Recipient liability | Responsibility for recipients' breach | Recipient liable for its recipients | Limit to recipients you chose; no uncapped liability for outsiders |
| Compelled disclosure | Law, regulator, court, listing rules; notice and cooperation | Prior notice, cooperation, disclose the minimum | Notice only where lawful and practicable; no duty to litigate |
| Term and survival | Agreement term vs confidentiality period; trade secrets | Long enough survival; trade secrets protected while secret | Fixed tail for non-trade-secret information |
| Return/destruction | Trigger, timing, certificate | Certify; cover copies and derived notes | Carve out archival, backup, legal and regulatory retention |
| Residuals | Unaided-memory clause present? | Resist or limit it (it undermines confidentiality) | Seek a narrow clause if staff will work on similar projects |
| Non-solicit / standstill / exclusivity | Hidden restrictive covenants; duration; covered persons | Add where commercially expected | Remove or time-limit; test as a restraint of trade |
| No warranty / no obligation | No-reliance and no duty to proceed | Add disclaimer of accuracy and completeness | Check it does not purport to exclude liability for fraud |
| Remedies | Injunction, damages, indemnity, liquidated damages | Acknowledge damages inadequate; injunctive relief | Resist automatic injunction, broad indemnity, fixed sums (penalty risk) |
| Assignment | Free assignment; change of control | Consent needed to assign | Permit transfer to affiliates and deal successors |
| Law and forum | England and Wales law; courts or arbitration; service address; third-party rights | Seek English courts and non-exclusive injunctive relief anywhere | Check overseas forum cost; prefer an exclusive English forum |

Also check: whistleblowing and victim carve-outs (below); no IP assigned or licensed beyond the purpose; personal data in the disclosed material (section 3); drafting consistency (defined terms, cross-references, names).

### England and Wales

- **Trade Secrets (Enforcement, etc.) Regulations 2018, reg 2**: statutory definition of "trade secret" (secret, commercial value because secret, reasonable steps to keep it secret). Security and handling duties in the NDA support the "reasonable steps" element.
- **Employment Rights Act 1996 s 43J**: a provision in an agreement between a worker and employer is void so far as it purports to preclude a protected disclosure. Any NDA with an individual worker needs a whistleblowing carve-out.
- **Victims and Prisoners Act 2024 s 17**: a provision is void so far as it purports to preclude the disclosures listed in s 17(2) by a victim (to law enforcement, a qualified lawyer, support services and others). Relevant to settlement and employment-linked NDAs. Check commencement and the unapplied-effects note in the lookup output.
- **Restraint of trade**: non-solicit, non-dealing or standstill terms are tested for legitimate interest and reasonableness. See **Tillman v Egon Zehnder Ltd [2019] UKSC 32** (severance only if the unenforceable words can be removed without adding to or modifying what remains; the court will not rewrite).
- **Penalties**: fixed sums on breach are tested by **Cavendish Square Holding BV v Makdessi [2015] UKSC 67**, para 32: a secondary obligation imposing a detriment out of all proportion to any legitimate interest in enforcing the primary obligation.
- **Contracts (Rights of Third Parties) Act 1999 s 1**: affiliates and advisers can enforce a term that purports to benefit them unless the contract shows a contrary intention (s 1(2)). Confine or exclude deliberately.
- **Limitation Act 1980 ss 5, 8**: six years for an action on a simple contract; twelve for a specialty (deed). Relevant to an NDA executed as a deed.

### Scotland and Northern Ireland

- Limitation in Scotland is prescription: **Prescription and Limitation (Scotland) Act 1973 s 6** (five-year negative prescription; extent S). The 1980 Act is England and Wales only.
- The 1999 third-party rights Act extends to England and Wales and Northern Ireland only (s 10(4)). Scotland has the **Contract (Third Party Rights) (Scotland) Act 2017**.
- Otherwise differs: take local advice (penalties and restraint of trade are not verified for these jurisdictions).

---

## 2. Services agreement / MSA (including SaaS plus services)

**Scope.** Business-to-business master services, customer or SaaS agreement, with order forms, SOWs, SLAs and any linked DPA. Not for drafting from scratch.

**Ask first.**
- Is the client customer or supplier? Whose paper? Negotiation stage, leverage, deal value?
- B2B or consumer? If any party deals as a consumer, stop and flag: Consumer Rights Act 2015 Part 2 and UCTA apply differently.
- SaaS only, professional services, or both? Which of order form, SOW, DPA, SLA, security exhibit, policies and URLs are in the package? Flag any that are missing.
- Is the counterparty a company at insolvency risk (termination triggers; see s 233B below)?

### Checklist

| Area | Customer | Supplier |
|---|---|---|
| Parties, documents, precedence | Identified versions only; negotiated documents beat URLs and policies | Same; stop customer PO terms overriding |
| Scope, SOWs, change control | Services and deliverables defined; dependencies; change process | Customer dependencies listed; relief for delay |
| Acceptance | Objective tests, time-limited, with cure; deemed acceptance only after a window | Deemed acceptance; payment not held for non-material defects |
| Intellectual property | Bespoke deliverables assigned in writing; licence to background IP; open-source disclosure | Reserve background IP and tools; licence not assignment; customer data stays the customer's |
| Data and AI/ML | Separate artifacts (inputs, outputs, usage data, embeddings) from uses (service, monitoring, improvement, training); silence is not permission | Define rights needed for inference and monitoring; avoid a blanket no-training clause that breaks the product |
| Privacy and security | Aligned with the DPA (section 3); specific security exhibit | Promise only what the platform does |
| Fees and payment | Dispute process; renewal price caps; set-off; suspension only for undisputed overdue sums after notice | Interest, suspension and collection rights; price-change right |
| Warranties and SLA | Measurable service levels; credits not the sole remedy for chronic failure | Credits as sole remedy; exclude beta; disclaimers |
| Indemnities | IP infringement indemnity with defence control and cure cascade | Narrow triggers; cap; exclude customer-caused claims |
| Liability | Cap base and amount; paid vs payable; super-caps; carve-outs (death or personal injury, fraud, data breach) | Mutual cap; exclude indirect loss and loss of profit |
| Term, renewal, exit | Renewal notice windows; convenience termination; data export; transition | Minimum term; early termination fees; wind-down period |
| Insolvency termination | Supplier-side triggers may be ineffective (s 233B) | Redraft triggers so they do not depend on customer insolvency alone |
| Assignment, subcontracting, change of control | Notice and consent; key personnel | Free subcontracting with responsibility; assignment within group |
| Insurance, publicity | Cover matches exposures; references revocable | Commit only to cover actually carried |
| Compliance (bribery, slavery, fraud) | Warranties, audit, flow-down | Realistic warranties; avoid absolute undertakings |
| Boilerplate | Notices, entire agreement, variation, force majeure, third-party rights, law and forum | Same |

Cross-document check: MSA against DPA (data use, security, incident, liability), SOW (scope, acceptance, IP), order form (term, fees, volumes) and SLA (credits, exclusions). State which document controls.

### England and Wales

- **Unfair Contract Terms Act 1977 (UCTA) Part I** (E+W+NI):
  - s 2(1): liability for death or personal injury resulting from negligence cannot be excluded or restricted; s 2(2): other negligence liability only so far as the term is reasonable.
  - s 3: applies where one party deals on the other's written standard terms; exclusions of liability for breach, and rights to render substantially different or no performance, must satisfy reasonableness (s 3(2)). Does not apply to consumer contract terms (s 3(3)).
  - s 11: reasonableness judged at the time of contracting (s 11(1)); for a cap at a sum, regard to resources and insurance (s 11(4)); the burden is on the party relying on the term (s 11(5)).
  - Sch 2 guidelines apply by their terms to ss 6, 7, 20 and 21 (s 11(2)), not to s 2 or s 3. Treat them as a useful guide to s 3, not a statutory checklist.
  - Effect: caps and exclusions in one party's standard terms can fail for unreasonableness; individually negotiated terms between comparable parties are more likely to stand.
- **Consumer Rights Act 2015 Part 2 (ss 61, 62)**: applies only to trader-consumer contracts; an unfair term is not binding on the consumer. Not engaged in B2B.
- **Supply of Goods and Services Act 1982 s 13**: implied term of reasonable care and skill where a service is supplied in the course of business. Check that exclusions of it meet UCTA.
- **Late Payment of Commercial Debts (Interest) Act 1998 ss 1, 2, 8**: implied statutory interest on qualifying B2B debts (s 2: both parties acting in the course of a business). Terms ousting or varying the right are void unless there is a substantial contractual remedy for late payment (s 8). Check late-payment clauses against s 8. The rate is set by order under s 6: check the current order.
- **Insolvency Act 1986 s 233B**: where a company customer enters a relevant insolvency procedure, a supplier's contractual right to terminate or alter supply because of that event ceases to have effect (s 233B(3)). The supplier may terminate only with the office-holder's or company's consent, or court permission for hardship (s 233B(5)), and cannot make payment of pre-insolvency charges a condition of continued supply (s 233B(7)). Exclusions are in Sch 4ZZA (s 233B(10)): check whether the supplier or supply is excluded.
- **Contracts (Rights of Third Parties) Act 1999 s 1**: group companies and users may enforce benefit terms unless the contract shows otherwise. Include or exclude expressly, and make sure the liability cap binds them (s 1(6)).
- **Copyright, Designs and Patents Act 1988 ss 11(1), 90(3), 87(2)**: the author (the supplier or its contractor) is first owner; an assignment is ineffective unless in writing signed by or on behalf of the assignor; moral rights need a signed written waiver. Without an assignment the customer may hold only a licence.
- **Limitation Act 1980 ss 5, 8**: six years for simple contract; twelve for a specialty. Check contractual claim-notice periods that shorten these.
- **Bribery Act 2010 s 7**: failure of a commercial organisation to prevent bribery by an associated person; defence of adequate procedures (s 7(2)). Compliance clauses and audit rights support the defence.
- **Modern Slavery Act 2015 s 54**: slavery and human trafficking statement for a supplier of goods or services above a turnover prescribed by regulations (check the current regulations); the section extends to the whole UK. Relevant to compliance warranties and supply-chain flow-down.
- **Economic Crime and Corporate Transparency Act 2023 ss 199, 201**: failure to prevent fraud by a "large organisation" (two or more of: turnover more than £36 million; balance sheet total more than £18 million; more than 250 employees: s 201(1)); defence of reasonable prevention procedures (s 199(4)). Check commencement and the unapplied-effects note. Relevant to fraud-prevention warranties and subcontractor controls.
- **Data protection**: UK GDPR Arts 28 and 82; see section 3.

### Scotland and Northern Ireland

- UCTA Part I covers England and Wales and Northern Ireland. Scotland is covered by Part II of the Act (**UCTA s 15 onwards**, "Amendment of law for Scotland"). The reasonableness mechanics are not verified here: take local advice.
- Third-party rights: Scotland has the 2017 Act (section 1); NI follows the 1999 Act.
- Limitation: Scotland uses the 1973 Act (five-year prescription, s 6). Take local advice for NI.
- Insolvency Act 1986 s 233B shows extent E+W+S+N.I. in the lookup output; how it operates alongside local insolvency procedures is not verified: take local advice.

---

## 3. Data processing agreement (UK GDPR)

**Scope.** Article 28 processor terms, schedules, transfer instruments and links to the underlying agreement. Not for drafting from scratch.

**Ask first.**
- Is the client controller, processor, sub-processor, independent controller or joint controller, per processing activity?
- UK GDPR only, or EU GDPR as well? (EU SCC analysis is out of scope here: flag it and take advice.)
- Data categories, special-category or high-risk data, locations, onward transfers. Is the paper original, a redline or an amendment?
- Missing: underlying agreement, annexes, sub-processor list, incorporated URLs?

### Checklist

| Topic | Controller | Processor |
|---|---|---|
| Roles and scope | Labels match reality; subject matter, duration, nature, purpose, data types and data subjects stated | Roles and purposes complete; do not accept controller duties |
| Instructions | Processing only on documented instructions, including on transfers | Defined service purposes; unlawful-instruction notice as required |
| Staff confidentiality | Authorised persons bound | Standard personnel confidentiality |
| Security | Specific measures in an annex; stable reference; no unilateral downgrade | Reports and certifications first; no absolute warranty |
| Sub-processors | List, advance notice, objection and remedy, flow-down, full liability for sub-processors | General authorisation, workable objection, no veto over infrastructure |
| Breach notification | Fixed outside period and content sufficient for its own notification | Operational trigger ("becoming aware"), rolling updates, no admissions |
| Assistance | Data subject requests, DPIA, regulator contact, Arts 32 to 36 | Scope and fees for assistance; reasonable timeframes |
| Audit | Reports plus targeted audit if evidence is insufficient; regulator access | Reports first; notice, frequency, confidentiality; no production testing |
| Return and deletion | Return or delete at controller's choice; certification; protected backups | Defined period; backup and legal-retention exceptions |
| International transfers | Mechanism identified for each exporter and importer; annexes completed | Mechanism covers onward transfers |
| AI/ML and derived data | Instruction basis for each use; no silent training; deletion reaches derived data | Distinguish monitoring and inference from product improvement |
| Liability and precedence | Cap proportionate to data sensitivity; DPA controls on personal-data conflicts | Within general cap or approved super-cap; no indemnity bypassing the cap |
| Term | Lasts as long as processing; survival | Same |

Escalate where special-category or other high-risk data is processed: a generic DPA may not be enough.

### England and Wales

- **UK GDPR Art 28(3)**: the contract must set out subject matter, duration, nature and purpose, data types and categories of data subjects, and the controller's obligations and rights, and must stipulate that the processor: processes only on documented instructions including on transfers (a); ensures staff confidentiality (b); takes Art 32 measures (c); respects the sub-processor conditions (d); assists with data subject requests (e) and Arts 32 to 36 (f); deletes or returns data at the controller's choice (g); and makes information and audits available (h). The contract must be in writing, including electronic form (Art 28(9)). A missing item is a legal-floor defect, not a negotiating point.
- **UK GDPR Art 28(2), (4)**: sub-processors need prior specific or general written authorisation; under general authorisation the processor must give notice of changes and a chance to object. The same obligations flow down and the first processor stays fully liable to the controller.
- **UK GDPR Art 28(10)**: a processor that determines purposes and means is treated as a controller for that processing. Test product-improvement and AI training rights against this.
- **UK GDPR Art 33(2)**: the processor must notify the controller of a personal data breach without undue delay after becoming aware. Controller notification to the regulator is Art 33(1).
- **UK GDPR Art 82**: compensation and liability between controllers and processors; relevant to cap and indemnity drafting.
- **UK GDPR Arts 45A and 46; Data Protection Act 2018 s 119A**: a restricted transfer needs an approval by regulations (Art 45A), an Art 46 safeguard, or another route. Under s 119A the Information Commission may issue standard data protection clauses. The ICO's International Data Transfer Agreement (IDTA) and the Addendum to the EU SCCs are listed on the regulator's website as the standard-clause instruments (checked 2026-12-04; confirm current versions before use). Do not accept an EU SCC set alone for a UK restricted transfer.
- **Data (Use and Access) Act 2025**: amends UK GDPR and DPA 2018, and **commences in stages**. Commencement of each provision is in [uk-gdpr.md](uk-gdpr.md), appendix B, and is re-checked by lookup at use. It inserted DPA 2018 s 114A establishing the Information Commission (DUAA s 117) and abolishes the office of Information Commissioner (s 118). Before stating the current position on any UK GDPR article or DPA section, run the lookup and read the currency note and unapplied effects.
- **Underlying agreement**: UCTA ss 3 and 11 (section 2) bear on data-protection liability caps in standard terms.

### Scotland and Northern Ireland

- The lookup shows UK GDPR and DPA 2018 provisions with extent E+W+S+N.I.
- Contract liability and limitation law differ (for example Scottish prescription, section 1): take local advice.

---

## 4. Employment contract

**Scope.** Contracts of employment (and, where flagged, worker contracts) for people working in England and Wales. If "contractor" or "consultant" looks like a mislabel, flag the status question.

**Ask first.**
- Is the client employer or employee? Is the individual an employee, worker or self-employed?
- Where does the person work (England and Wales, Scotland, Northern Ireland)? Fixed term? Seniority and pay level?
- Is it a standard contract, an offer letter, a director's service agreement or a settlement agreement?

### Checklist

| Point | Employer | Employee |
|---|---|---|
| Parties, role, start | Correct entity; role flexibility | Specific title and location; start date and continuity of service |
| Written statement | Statement of particulars given on time and complete | Check completeness; referenced policies exist |
| Probation and term | Probation and fixed-term mechanics clear | Long probation; extension rights; fixed-term end |
| Duties and hours | Flexibility to vary; exclusivity | Hours limit; travel limits; no unilateral job changes |
| Pay | Bonus discretion drafted to avoid entitlement | Bonus criteria, timing, limits on discretion; deductions clauses; overtime |
| Benefits | Right to withdraw or vary | Withdrawal only on notice; pension and insurance terms |
| Holiday and leave | Accrual, carry-over and pay on leaving clean | Not below statutory minimum; clear sick pay |
| Policies and handbook | Non-contractual status; variation right | Avoid contractual policies the employer can change unilaterally |
| Confidentiality | Covers trade secrets and business information after employment | Not overbroad or indefinite; whistleblowing carve-out |
| Intellectual property | Assignment of employment-made IP; further assurance; moral rights waiver | Personal projects outside scope; no unpaid post-employment assistance |
| Data protection and monitoring | Lawful basis and privacy notice for monitoring | No blanket consent clause; intrusive monitoring |
| Outside activities | Conflicts and disclosure | Passive investments and unrelated work permitted |
| Termination | Notice, payment in lieu, garden leave; summary dismissal grounds | Notice at least statutory; payment-in-lieu mechanics; no unfair forfeiture |
| Restrictive covenants | Narrow, time-limited, tied to a legitimate interest; layered covenants | Duration, geography, scope, enforceability, interaction with garden leave |
| Return of property | Return of devices and data | Personal-data carve-out; reasonable timing |
| Law and forum | England and Wales law; tribunal rights not excluded | Arbitration cannot oust statutory rights |

### England and Wales

- **Employment Rights Act 1996 (ERA) s 1**: a worker beginning employment must be given a written statement of particulars, not later than the beginning of the employment, with the core particulars in a single document (s 1(2)).
- **ERA s 86**: statutory minimum notice. Employer to employee, after one month's service: one week if under two years; one week per year from two to under twelve years; twelve weeks from twelve years. Employee to employer: not less than one week. Shorter contractual notice is overridden (s 86(3)); payment in lieu may be accepted; the right to terminate without notice for the other party's conduct is preserved (s 86(6)).
- **ERA s 108 and Employment Rights Act 2025 (2025 c. 36)**: s 108 sets the qualifying period for ordinary unfair dismissal; **ERA 2025 s 25** amends it. **Commencement is staged.** SI 2026/559 (Commencement No. 4) brings s 25 into force on 1 January 2027, with transitional provisions for dismissals before that date; other parts of the 2025 Act commence separately. For every ERA 1996 provision cited, run the lookup, read the currency note and unapplied effects, and check the commencement regulations. Do not state a qualifying period without doing so.
- **ERA s 43J**: terms are void so far as they preclude a protected disclosure. Check confidentiality and settlement clauses.
- **Working Time Regulations 1998 reg 4, reg 5**: average 48-hour weekly limit unless the worker has agreed in writing (reg 4(1)); the employer must keep records of those who opted out (reg 4(2)); an opt-out is terminable by the worker on not less than seven days' written notice unless the agreement sets a different period, which may not exceed three months (reg 5(2), (3)). Check the opt-out is voluntary, written and separable from the offer of the job.
- **WTR regs 13, 13A**: statutory annual leave and additional leave. Check the holiday clause against the current text, including the provisions for leave years beginning on or after 1 April 2024.
- **Copyright, Designs and Patents Act 1988 s 11(2)**: an employer is first owner of copyright in works made by an employee in the course of employment, subject to any agreement to the contrary. Contractors, consultants and non-employee directors need an express written assignment (s 90(3)); moral rights need a signed waiver (s 87(2)).
- **Patents Act 1977 ss 39, 40, 42**: employee inventions belong to the employer only in the cases in s 39(1), otherwise to the employee (s 39(2)); s 40 provides for compensation in specified cases; s 42 makes contract terms that diminish an employee's rights in inventions unenforceable against the employee to that extent. Do not rely on a blanket assignment of all inventions.
- **Restraint of trade**: **Tillman v Egon Zehnder Ltd [2019] UKSC 32**: a restraint must protect a legitimate interest; severance only if the offending words can be removed without adding to or modifying the remainder. Employer: tiered, short, specific covenants. Employee: negotiate scope and duration, and check garden-leave offset.
- **Penalties**: **Cavendish Square Holding BV v Makdessi [2015] UKSC 67**, para 32, for clawback and liquidated sums on breach.
- **Whistleblowing and victim disclosures**: ERA s 43J (above) and **Victims and Prisoners Act 2024 s 17** (section 1). Settlement agreements and NDAs must not preclude those disclosures.

### Scotland and Northern Ireland

- **Scotland**: ERA 1996 extends to England and Wales and Scotland (s 244); the lookup shows WTR 1998 extent E+W+S. Restraint-of-trade doctrine and forum are not verified for Scotland: take local advice.
- **Northern Ireland**: ERA 1996 does not extend to Northern Ireland (s 244(1)), and WTR 1998 shows no NI extent in the lookup. Differs: take local advice.

---

## 5. Commercial lease

**Scope.** Business premises leases, agreements for lease, assignments and renewals in England and Wales. Not residential tenancies.

**Ask first.**
- Is the client landlord or tenant? New letting, assignment, renewal or reversion? Length of term?
- Is the tenancy inside or outside Landlord and Tenant Act 1954 Part II? If contracted out, check the notice and declaration.
- Guarantor, rent deposit or other security? Agreement for lease with a lease to follow?
- Registered title, and is a plan included?

### Checklist

| Point | Landlord | Tenant |
|---|---|---|
| Parties, premises, plan | Correct entities; guarantor | Demise matches plan, title and intended use; rights over common parts |
| Term and start | Holding-over and renewal rights limited | Clear term; conditions precedent; no landlord-only start discretion |
| Rent and payments | Late-payment interest; rent-free as agreed | Rent-free and stepped rent in writing; reasonable default interest |
| Rent review | Upward-only; clear mechanism | Avoid upward-only or use cap and collar; fair assumptions and disregards; dispute process |
| Service charge | Wide recovery and sinking fund | Cap, exclusions, audit rights, capital items, reconciliation |
| Use | Broad permitted use | Use fits the business; no trading covenant; no veto on similar uses |
| Repair | Full repairing and yielding up | Limit by schedule of condition; exclude inherent defects and landlord's works |
| Alterations | Consent for structural works; reinstatement | Non-structural alterations without consent; limited reinstatement |
| Alienation | Qualified consent; authorised guarantee agreement; conditions | Assignment, underletting and group sharing rights; no absolute prohibition |
| Insurance and damage | Landlord insures and recovers premium | Rent suspension; termination after prolonged damage; no uninsured-risk exposure |
| Break rights | Strict conditions: notice, no arrears, vacant possession | Narrow conditions; cure periods; avoid a fragile vacant-possession test |
| Default and forfeiture | Re-entry; short cure | Notice and cure periods; relief |
| Compliance and environmental | Tenant bears compliance | Exclude landlord's works, pre-existing contamination and structure |
| Security and guarantees | Adequate guarantor or deposit | Step-down and release; guarantor limits |
| Rights reserved | Wide access and development rights | Limit entry and disruption; keep rights needed for use |
| End of term | Dilapidations; yielding up | Cap reinstatement; condition at start; schedule of condition |
| Law and dispute | England and Wales law; expert determination for rent review | Check forum, expert and arbitrator mechanisms |

### England and Wales

- **Landlord and Tenant Act 1954 Part II (ss 24, 30)**: on expiry a business tenancy continues (s 24) and the tenant may seek a new one unless the landlord establishes a ground in s 30. Security of tenure is a core priced term.
- **Landlord and Tenant Act 1954 s 38A**: parties may agree to exclude ss 24 to 28 for a term of years certain, but the agreement is void unless the landlord served the notice in the form in Schedule 1 to the Regulatory Reform (Business Tenancies) (England and Wales) Order 2003 and the Schedule 2 requirements are met (s 38A(3)). Surrender agreements follow s 38A(2), (4). Check the notice and declaration before relying on any contracting-out.
- **Landlord and Tenant Act 1927 s 19(1)(a), (1A)**: covenants against assigning, underletting, charging or parting with possession are deemed qualified: consent is not to be unreasonably withheld. For qualifying leases, the lease may specify circumstances and conditions in advance (s 19(1A)).
- **Landlord and Tenant Act 1988 s 1(3)**: where the covenant is qualified, the landlord owes a duty to give or refuse consent within a reasonable time and to serve written notice of its decision with conditions or reasons.
- **Landlord and Tenant (Covenants) Act 1995 s 16**: an authorised guarantee agreement is permitted only in the circumstances in s 16(3) (consent conditional on a guarantee) and within the limits of s 16(4). **s 17**: restriction on liability of a former tenant or guarantor for rent, service charge and similar sums; check its conditions and notice requirements.
- **Land Registration Act 2002 s 27(2)(b)(i)**: a lease for a term of more than seven years from the date of grant must be completed by registration. An agreement for lease needs signed written form: **Law of Property (Miscellaneous Provisions) Act 1989 s 2**.
- **Limitation Act 1980 ss 5, 8**: six years for simple contract; twelve for a specialty (a lease by deed). Check arrears and dilapidations claims against these.
- **Cavendish Square Holding BV v Makdessi [2015] UKSC 67**, para 32: liquidated sums, deposit forfeiture and break fees are tested for being out of all proportion to a legitimate interest.

### Scotland and Northern Ireland

- The 1954 Act and the 1927 Act both show extent E+W in the lookup, so they do not apply to Scotland or Northern Ireland. Differs: take local advice.
- Covenants, registration and formalities rules differ: take local advice.

---

## Verified authorities

All checked on 2026-12-04 using `uk-sources.mjs lookup` and, where the wording mattered, the provision's data.xml on legislation.gov.uk or the judgment on Find Case Law.

- Unfair Contract Terms Act 1977 ss 2, 3, 11, 15, Sch 2: https://www.legislation.gov.uk/ukpga/1977/50/section/11 (also /section/2, /section/3, /section/15, /schedule/2)
- Consumer Rights Act 2015 ss 61, 62: https://www.legislation.gov.uk/ukpga/2015/15/section/62 (and /section/61)
- Contracts (Rights of Third Parties) Act 1999 ss 1, 10: https://www.legislation.gov.uk/ukpga/1999/31/section/1 (and /section/10)
- Late Payment of Commercial Debts (Interest) Act 1998 ss 1, 2, 6, 8: https://www.legislation.gov.uk/ukpga/1998/20/section/8 (also /section/1, /section/2, /section/6)
- Insolvency Act 1986 s 233B: https://www.legislation.gov.uk/ukpga/1986/45/section/233B
- Limitation Act 1980 ss 5, 8: https://www.legislation.gov.uk/ukpga/1980/58/section/5 (and /section/8)
- Supply of Goods and Services Act 1982 s 13: https://www.legislation.gov.uk/ukpga/1982/29/section/13
- UK GDPR Arts 28, 33, 45A, 46, 82: https://www.legislation.gov.uk/eur/2016/679/article/28 (and /article/33, /article/45A, /article/46, /article/82)
- Data Protection Act 2018 s 119A: https://www.legislation.gov.uk/ukpga/2018/12/section/119A
- Data (Use and Access) Act 2025 (staged commencement) and ss 117, 118: https://www.legislation.gov.uk/ukpga/2025/18 (and /section/117, /section/118)
- ICO international transfers, appropriate safeguards (IDTA and Addendum): https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/international-transfers/appropriate-safeguards/
- Employment Rights Act 1996 ss 1, 43J, 86, 108, 244: https://www.legislation.gov.uk/ukpga/1996/18/section/86 (also /section/1, /section/43J, /section/108, /section/244)
- Employment Rights Act 2025 (2025 c. 36): https://www.legislation.gov.uk/ukpga/2025/36
- Employment Rights Act 2025 (Commencement No. 4 and Transitional and Saving Provisions) Regulations 2026, SI 2026/559: https://www.legislation.gov.uk/uksi/2026/559
- Working Time Regulations 1998 regs 4, 5, 13, 13A: https://www.legislation.gov.uk/uksi/1998/1833/regulation/4 (also /regulation/5, /regulation/13, /regulation/13A)
- Copyright, Designs and Patents Act 1988 ss 11, 87, 90: https://www.legislation.gov.uk/ukpga/1988/48/section/11 (also /section/87, /section/90)
- Patents Act 1977 ss 39, 40, 42: https://www.legislation.gov.uk/ukpga/1977/37/section/39 (also /section/40, /section/42)
- Tillman v Egon Zehnder Ltd [2019] UKSC 32 (3 July 2019): https://caselaw.nationalarchives.gov.uk/uksc/2019/32
- Cavendish Square Holding BV v Talal El Makdessi [2015] UKSC 67 (4 November 2015): https://caselaw.nationalarchives.gov.uk/uksc/2015/67
- Landlord and Tenant Act 1954 ss 24, 30, 38A: https://www.legislation.gov.uk/ukpga/Eliz2/2-3/56/section/38A (also /section/24, /section/30)
- Landlord and Tenant Act 1927 s 19: https://www.legislation.gov.uk/ukpga/Geo5/17-18/36/section/19
- Landlord and Tenant Act 1988 s 1: https://www.legislation.gov.uk/ukpga/1988/26/section/1
- Landlord and Tenant (Covenants) Act 1995 ss 16, 17: https://www.legislation.gov.uk/ukpga/1995/30/section/16 (and /section/17)
- Land Registration Act 2002 s 27: https://www.legislation.gov.uk/ukpga/2002/9/section/27
- Law of Property (Miscellaneous Provisions) Act 1989 s 2: https://www.legislation.gov.uk/ukpga/1989/34/section/2
- Bribery Act 2010 s 7: https://www.legislation.gov.uk/ukpga/2010/23/section/7
- Modern Slavery Act 2015 s 54: https://www.legislation.gov.uk/ukpga/2015/30/section/54
- Economic Crime and Corporate Transparency Act 2023 ss 199, 201: https://www.legislation.gov.uk/ukpga/2023/56/section/199 (and /section/201)
- Trade Secrets (Enforcement, etc.) Regulations 2018 reg 2: https://www.legislation.gov.uk/uksi/2018/597/regulation/2
- Victims and Prisoners Act 2024 s 17: https://www.legislation.gov.uk/ukpga/2024/21/section/17
- Prescription and Limitation (Scotland) Act 1973 s 6: https://www.legislation.gov.uk/ukpga/1973/52/section/6
- Contract (Third Party Rights) (Scotland) Act 2017 s 1: https://www.legislation.gov.uk/asp/2017/5/section/1
