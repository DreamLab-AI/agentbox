# AI Act obligations by role and risk class, and what the Digital Omnibus changed

Adapted from `eu-ai-act-triage` (eu-ai-governance-pack, MIT; Wieslaw Mazur / MateMatic Solutions, via open-legal-products/mike-workflows, commit 20bed204ce9ef07e1bc2df0b16b35ee8ad997fb1 in the clone consulted), with structure drawn from the finnish-law-pack skills `ai-act-obligations` and `ai-act-compliance` (Aku Nikkola, MIT; consulted for structure only). This file is distributed under MIT (see the skill's `LICENSE`). Changes: obligations compiled by role and class with article references re-read on 2026-12-04 against the consolidated text CELEX 02024R1689-20260727; a complete change list for Regulation (EU) 2026/1744 read from the amending act; UK-business framing added. The only tag for an unread provision is `unverified`.

This supports a qualified lawyer or compliance lead and does not replace one. The agent compiles and checks; a human decides, and nothing is registered, notified or filed by the agent. Establish role and class first ([triage.md](triage.md)), and compute every date against the matter date.

## 1. Role and class matrix

Dates for each block are in [triage.md](triage.md), step 8. Chapter III (high-risk) obligations apply from 2 December 2027 (Annex III, art 6(2)) or 2 August 2028 (Annex I, art 6(1)).

| Role and class | Core obligations (AI Act article) |
|---|---|
| Any provider or deployer of an AI system | AI literacy (art 4); no prohibited practice (art 5); transparency where art 50 is engaged |
| Provider of a high-risk system | Requirements: risk management (art 9), data and data governance (art 10), technical documentation (art 11, Annex IV), record-keeping (art 12), transparency and information to deployers (art 13), human oversight (art 14), accuracy, robustness and cybersecurity (art 15). Provider duties (art 16, points (a) to (l)): compliance with Section 2; name and contact address on the system or packaging; quality management system (art 17); documentation kept for 10 years after placing on the market or putting into service (art 18(1)); logs under its control (art 19); conformity assessment before placing on the market or putting into service (art 43); EU declaration of conformity (art 47); CE marking (art 48); registration under art 49(1); corrective actions and information (art 20); demonstrate conformity on a reasoned request; accessibility. Also cooperation (art 21); post-market monitoring (art 72); serious-incident reporting to the market surveillance authority of the Member State where the incident occurred (art 73(1)): immediately after a causal link is established or reasonably likely and in any event not later than 15 days after awareness (art 73(2)); not later than two days for a widespread infringement or a serious and irreversible disruption of critical infrastructure (art 73(3)); not later than 10 days after awareness where a person has died (art 73(4)) |
| Provider established outside the Union (a UK provider) of a high-risk system | All of the above, plus an authorised representative established in the Union appointed by written mandate before the system is made available on the Union market (art 22(1)); the representative verifies the declaration of conformity, technical documentation and conformity assessment, keeps documents for 10 years, cooperates with authorities and, where applicable, registers (art 22(3)) |
| Deployer of a high-risk system | Use in accordance with instructions for use; human oversight by competent, trained and authorised people (art 26(1), (2)); relevant, sufficiently representative input data where it controls input (art 26(4)); monitoring, informing the provider and authorities, suspending use where there is a risk (art 26(5)); logs kept for at least six months where under its control (art 26(6)); informing workers' representatives and affected workers before workplace use (art 26(7)); public-authority deployers register use and must not use unregistered systems (art 26(8), art 49(3)); use art 13 information for the DPIA (art 26(9)); inform natural persons subject to decisions or assisted decisions for Annex III systems (art 26(11)); cooperate with authorities (art 26(12)); FRIA where art 27 applies; right to explanation for affected persons (art 86) |
| Importer of a high-risk system | Verify conformity assessment, technical documentation, CE marking, declaration of conformity, instructions for use and the provider's authorised representative before placing on the market; do not place a non-conforming system; name and address on the system; storage and transport; keep certificate, instructions and declaration for 10 years; provide information on request; cooperate (art 23) |
| Distributor of a high-risk system | Verify CE marking, declaration of conformity and instructions, and that provider and importer complied with their duties, before making available; do not make available a non-conforming system; storage and transport; corrective action, withdrawal or recall; information on request; cooperate (art 24) |
| Product manufacturer (Annex I Section A product) | Treated as provider of the high-risk safety component where the system is placed on the market with the product under its name or trademark, or put into service under that name after the product is on the market (art 25(3)) |
| Re-characterised operator | Becomes provider with art 16 duties (art 25(1)); the initial provider ceases to be provider of that system and must cooperate (art 25(2), as replaced); written supply-chain agreements (art 25(4), as replaced; breach of art 25(2) and (4) carries fines under art 99(4)(da)) |
| Provider of a system with transparency risk | Art 50(1) (interaction), art 50(2) (machine-readable marking of synthetic output), art 50(5) (timing and accessibility) |
| Deployer with transparency duties | Art 50(3) (emotion recognition, biometric categorisation), art 50(4) (deep fakes; public-interest text), art 50(5) |
| Provider of a GPAI model | Art 53(1): Annex XI documentation, Annex XII downstream information, copyright policy, public training summary; art 53(3) cooperation; third-country providers appoint an authorised representative (art 54) |
| Provider of a GPAI model with systemic risk | Add art 55(1): evaluation and adversarial testing, systemic-risk assessment and mitigation, serious-incident reporting to the AI Office, cybersecurity; notification to the Commission within two weeks (art 52(1)); open-source relief unavailable (art 53(2), art 54(6)) |
| Provider that concludes an Annex III system is not high-risk | Document the assessment before placing on the market or putting into service (art 6(4)); register under art 49(2); provide the documentation to national competent authorities on request |

Penalty ceilings by block are in section 6.

## 2. AI literacy (AI Act, art 4)

Text as replaced by Regulation (EU) 2026/1744, art 1(5): 'Providers and deployers of AI systems shall take measures to support the development of AI literacy of their staff and other persons dealing with the operation and use of AI systems on their behalf, taking into account their technical knowledge, experience, education and training and the context the AI systems are to be used in, and considering the persons or groups of persons on whom the AI systems are to be used. This obligation does not require providers or deployers to guarantee any specific level of AI literacy of any individual.' The 2024 original read: 'Providers and deployers of AI systems shall take measures to ensure, to their best extent, a sufficient level of AI literacy of their staff and other persons dealing with the operation and use of AI systems on their behalf, …' The duty is now to take measures to support development, with no guaranteed level; the 'sufficient level' outcome has gone.

Art 4(2): the Commission and Member States support providers and deployers, in particular SMEs, and the Commission publishes practical examples on the single information platform referred to in art 62(3)(b). Art 4(3): the AI Board adopts recommendations. 'AI literacy' is defined in art 3(56). The duty applies to all providers and deployers within scope, whatever the risk class, and applied from 2 February 2025 as Chapter I; the replacement text took effect with the Omnibus (27 July 2026, computed). Art 4 is not listed in the art 99(4) fine categories; Member States set penalties for 'any infringement' under art 99(1), and what national rules say was not researched: unverified.

Practical evidence: a record of who uses which system, the role-based training or briefing given, dates, and review when systems or uses change.

## 3. FRIA (art 27) against DPIA

| Point | FRIA, AI Act art 27 | DPIA, GDPR art 35 |
|---|---|---|
| Who | Deployers of high-risk systems under art 6(2), except Annex III point 2 systems, that are bodies governed by public law or private entities providing public services; and deployers of Annex III point 5(b) (creditworthiness, credit scores) and 5(c) (life and health insurance risk assessment and pricing) systems | Controllers whose processing, in particular using new technologies, is likely to result in a high risk to the rights and freedoms of natural persons (text of UK GDPR art 35(1) read; the EU GDPR article is the one the AI Act cites and was not fetched) |
| When | Before deploying; applies to the first use; in similar cases the deployer may rely on earlier FRIAs or provider assessments; update when elements change (art 27(2)) | Before the processing |
| Content | (a) the processes in which the system is used; (b) period and frequency of use; (c) categories of persons and groups likely to be affected; (d) specific risks of harm to them, taking into account the provider's art 13 information; (e) human oversight measures; (f) measures if risks materialise, including internal governance and complaint mechanisms (art 27(1)) | Per the GDPR article (not reproduced here) |
| Authority | Notify the market surveillance authority of the results with the template (art 27(3)); exemption possible in the art 46(1) case | Prior consultation where required (UK GDPR art 36 / EU GDPR art 36; not read) |
| Link | If an obligation in art 27 is already met through a DPIA under art 35 of Regulation (EU) 2016/679 or art 27 of Directive (EU) 2016/680, the deployer may cross-refer to or include relevant parts of the DPIA (art 27(4), as replaced). The AI Office is to develop a questionnaire template, with cross-reference facility (art 27(5), as replaced) | Deployers use the provider's art 13 information for the DPIA (AI Act art 26(9)). Registration of public deployers records a summary of both (Annex VIII Section C points 4 and 5) |

For a UK business: the AI Act cross-refers to the EU GDPR. A UK DPIA under UK GDPR art 35 (current text valid 2026-09-30, extent E+W+S+N.I.) serves UK processing; whether and how it may be relied on as an EU DPIA or FRIA cross-reference is unverified. Route UK GDPR points, including automated decision-making under UK GDPR arts 22A to 22D, to `uk-legal`. The Commission's FRIA template guidelines are listed as in preparation (see triage.md step 0): unverified.

## 4. Registration (AI Act, art 49; Annex VIII)

- Art 49(1): before placing on the market or putting into service a high-risk Annex III system, other than Annex III point 2 systems, the provider or authorised representative registers itself and the system in the EU database (art 71). Annex III point 2 systems register at national level (art 49(5)).
- Art 49(2): the same duty for a provider that has concluded under art 6(3) that an Annex III system is not high-risk. Annex VIII Section B (information for art 49(2)) was shortened by the Omnibus: points 7 (short summary of the grounds for the not-high-risk conclusion) and 9 (Member States where placed on the market, put into service or made available) were deleted; points 6 (the art 6(3) condition relied on) and 8 (status) remain. The reasoning must still be documented under art 6(4) and provided to authorities on request.
- Art 49(3): deployers that are public authorities, Union bodies or persons acting on their behalf register themselves, select the system and register its use before putting into service or using a high-risk Annex III system (other than point 2). Art 26(8): they must not use an unregistered system.
- Art 49(4): systems in law enforcement, migration, asylum and border control (Annex III points 1, 6, 7) register in a secure non-public section with reduced information.
- Timing: art 49 sits in Chapter III Section 5, which art 113(c) does not name; see triage.md step 8, note (1). Do not tell a client registration is due or not due without that flag.
- Registration is performed by the provider or deployer, not by this skill.

## 5. Transparency, GPAI and the AI Office

Art 50 and arts 51 to 56 are summarised in [triage.md](triage.md), steps 4 and 5. Enforcement of GPAI-based systems and models, as inserted by the Omnibus:

- Art 75(1) (replaced): the AI Office is exclusively competent to supervise and enforce for AI systems based on GPAI models where the model and the system are developed by the same provider or by providers in the same undertaking (with exceptions: Annex I products; Annex III point 2; systems of law enforcement, border management authorities and financial institutions under art 74(6); Annex III point 8 on the administration of justice), and for AI systems that constitute or are integrated into a designated very large online platform or search engine. For deployers the competence applies only where they are also the provider or in the same undertaking.
- Art 75a: powers of a market surveillance authority, investigations, information requests by simple request or decision (with art 99(5) fines for incorrect information), remote and on-site inspections, orders for access and data retention, external experts; costs may be reclaimed from the operator.
- Art 75b: binding commitments. Art 75c: non-compliance decisions; fines under art 99(3) to (7) applied mutatis mutandis; periodic penalty payments to compel compliance of up to 5 % of average daily income or worldwide annual turnover in the preceding financial year per day; Court of Justice unlimited jurisdiction; five-year limitation periods. Art 75d: rights of defence, access to the file, publication of decisions naming the parties.

## 6. Penalties (AI Act, art 99; art 101; art 75c)

Member States lay down penalty rules, which may include administrative fines, warnings and non-monetary measures (art 99(1), as replaced); the penalties must be effective, proportionate and dissuasive and take SME and SMC interests into account.

| Infringement | Ceiling (whichever is higher for an undertaking, unless art 99(6) or (6a) applies) |
|---|---|
| Art 5 prohibited practices (art 99(3)) | EUR 35 000 000 or 7 % of total worldwide annual turnover for the preceding financial year |
| Operator and notified-body duties other than art 5 (art 99(4)): providers, art 16; authorised representatives, art 22; importers, art 23; distributors, art 24; providers and operators, art 25(2) and (4) (point (da), added); deployers, art 26; notified bodies, arts 31, 33(1), (3), (4), 34; transparency, art 50 | EUR 15 000 000 or 3 % |
| Incorrect, incomplete or misleading information to notified bodies or national competent authorities (art 99(5)) | EUR 7 500 000 or 1 % |
| GPAI providers (art 101(1)), by the Commission; infringement of the Act, failure to give information or access, failure to comply with a measure | EUR 15 000 000 or 3 % of annual total worldwide turnover, whichever is higher; applies from 2 August 2026 |
| SMEs including start-ups (art 99(6)) | each fine up to the percentage or amount, whichever is lower |
| SMCs (art 99(6a), added) | fines under paragraphs 4 and 5 only, whichever is lower; paragraph 3 (prohibitions) is not covered |

Factors: art 99(7), points (a) to (j), including nature, gravity and duration, number of affected persons, size and turnover, cooperation, intentional or negligent character, notification and mitigation. Public authorities: Member State rules (art 99(8)). Member States must notify the Commission of their penalty rules (art 99(2)) and report fines annually (art 99(11)). Which Member State rules exist and what authorities have done: not researched, unverified.

## 7. What the Digital Omnibus changed

Regulation (EU) 2026/1744 of 8 July 2026 (OJ L 1744, 24.7.2026) amends Regulations (EU) 2024/1689, (EU) 2018/1139 and (EU) 2023/1230. Article 4: it enters into force on the third day following publication in the Official Journal; with publication on 24.7.2026 that is 27 July 2026 (computed). Article 1 contains 43 numbered points; every one was read in the amending act.

| Omnibus art 1 point | AI Act provision | Change |
|---|---|---|
| (1) | Art 1(2)(g) | Innovation-support measures now focus on SMCs and SMEs, including start-ups |
| (2) | Art 2(2), (7) | (2): high-risk systems related to Annex I Section B legislation: only art 6(1), art 60a and arts 102 to 112 apply; arts 57 to 59 only so far as the requirements are integrated in that legislation. (7): data protection law unaffected, without prejudice to arts 4a and 59 |
| (3) | Art 2(13) added | Limitation of arts 9 to 15 and 17 to 25 for art 6(1) systems where Annex I Section A legislation gives equivalent or higher protection; delegated acts by 2 August 2027 |
| (4) | Art 3(14); (14a), (14b) inserted | Narrower 'safety component'; definitions of SME and SMC |
| (5) | Art 4 replaced | AI literacy: support, no guaranteed level (section 2) |
| (6) | Art 4a inserted | Exceptional processing of special-category data for bias detection and correction, with strict conditions; extended to other systems and deployers by art 4a(2), with no obligation to detect bias |
| (7) | Art 5(1)(ba), (bb); art 5(1a), (1b) | New prohibitions on non-consensual intimate-image and child-abuse-material generation or manipulation, limited as set out in art 5(1a), (1b); apply from 2 December 2026 |
| (8) | Art 6(1a), (1b), (1c) | Safety component carve-outs; third-party assessment solely for non-health-and-safety risks does not trigger art 6(1)(b) |
| (9) | Art 10(1), (5), (6) | (1) and (6) now refer to art 4a(1); (5) deleted (its bias-detection special-category processing is replaced by art 4a) |
| (10) | Art 11(1), second subparagraph | SMEs and SMCs may give Annex IV documentation in simplified manner; Commission simplified form |
| (11) | Art 17(2) | Quality management system proportionate to size, in particular for SMEs and SMCs |
| (12) | Art 25(2); art 25(4), first subparagraph | Initial provider ceases to be provider and must cooperate; written supply-chain agreements |
| (13) | Art 27(4), (5) | DPIA cross-reference and reuse in the FRIA; AI Office questionnaire template |
| (14) | Art 28(8), (9) added | Single application and unified assessment for notified bodies under Annex I Section A legislation; notifying authority for the procedure |
| (15) | Art 29(4) | Documents from other designations may support designation; single application documents |
| (16) | Art 30(2) | Notification by codes of Annex XIV; delegated acts to amend Annex XIV |
| (17) | Art 40(2) | Commission to request standardisation deliverables without undue delay, including for joint compliance with Annex I legislation |
| (18) | Art 42(3) added | High-risk systems within Regulation (EU) 2024/2847 where art 12(1) of that Regulation is met are deemed to comply with art 15 cybersecurity requirements |
| (19) | Art 43(3) | Conformity assessment for Annex I Section A systems follows the sectoral procedure, with the Section 2 requirements part of it; conditions on use of non-third-party options |
| (20) | Art 50(7) | Codes of practice on detecting, marking and labelling; Commission adequacy assessment and possible implementing act |
| (21) | Art 56(6) | Monitoring and evaluation of codes of practice; publication of adequacy assessment |
| (22) | Art 57(1), (3), (3a), (5), (9)(e), (10), (14) | National sandbox operational by 2 August 2027; EDPS sandbox for Union bodies; new Union-level sandbox by the AI Office for art 75(1) systems; SME and SMC priority; data protection authority involvement; cooperation |
| (23) | Art 58(1) | Implementing acts on sandbox arrangements, including governance and data protection authority supervision |
| (24) | Art 60(1), (2) | Real-world testing outside sandboxes for Annex III systems and Annex I Section A products |
| (25) | Art 60a inserted | Optional Member State real-world testing frameworks for Annex I Section B products |
| (26) | Art 63(1) | SMEs, including start-ups, without partner or linked enterprises may simplify certain quality-management elements (SMCs are not mentioned in this paragraph) |
| (27) | Art 64(3) added | Adequate resources for the AI Office |
| (28) | Art 69(2) | Fees for expert support from Member States |
| (29) | Art 70(8) | National authorities may advise, in particular SMEs, start-ups and SMCs |
| (30) | Art 72(3) | Post-market monitoring plan forms part of Annex IV documentation; Commission guidance and template by 2 September 2027 |
| (31) | Art 75 (heading, (1)); (1a) to (1e), (2a) inserted | AI Office exclusive competence; serious-incident reporting to the AI Office for those systems; cooperation duties; conformity assessment role; requests from market surveillance authorities |
| (32) | Arts 75a to 75d inserted | AI Office powers, commitments, fines and periodic penalty payments, safeguards (section 5) |
| (33) | Art 76(1), subparagraph added | Real-world testing under art 60a: references to authorities adapted |
| (34) | Art 77 (heading, (1)); (1a), (1b) inserted | Fundamental-rights authorities' access to documentation; cooperation with market surveillance authorities |
| (35) | Art 95(4) | Codes of conduct: account of SME and SMC needs |
| (36) | Art 96(1)(a), (g); second subparagraph | Guidelines on arts 25 and 26 added; new guidelines on complementarity with Annex I Section A legislation by 1 August 2027; SMC attention |
| (37) | Art 97(2), (3), (6) | Delegation of power: art 2(13) and art 30(2) for five years from 27 July 2026; revocation and objection periods |
| (38) | Art 99(1); (4)(da); (6a) | Penalty framework wording; fines for art 25(2) and (4); SMC cap |
| (39) | Art 111(2); (4) added | Legacy high-risk systems: 2 August 2030 for public-authority systems; art 50(2) grace to 2 December 2026 |
| (40) | Art 113, third paragraph, (a), (c), (d) | Prohibition dates; Chapter III dates of 2 December 2027 (Annex III) and 2 August 2028 (Annex I), art 6(5) excepted; arts 102 to 110 from 27 July 2026 |
| (41) | Annex I | Section A point 1 (Directive 2006/42/EC, machinery) deleted; Section B point 21 added (Regulation (EU) 2023/1230, machinery) |
| (42) | Annex VIII Section B | Points 7 and 9 deleted |
| (43) | Annex XIV added | Codes, categories and types of AI systems for notified-body designation |

Omnibus art 2 amends Regulation (EU) 2018/1139 (civil aviation): arts 27, 31, 32, 36, 39, 50 and 53 each gain a paragraph requiring the Chapter III Section 2 requirements to be taken into account when adopting implementing or delegated acts on AI safety components. Omnibus art 3 amends Regulation (EU) 2023/1230 (machinery): art 8 (delegated acts to add health and safety requirements for AI systems classified as high-risk by art 6(1), applying by 2 August 2028), art 20(10) (presumption of conformity for systems complying with harmonised standards or common specifications under arts 40 and 41 of the AI Act) and art 47 (delegation).

The consolidated text's preamble recitals are not updated to reflect the Omnibus; read the operative provisions.

## Appendix: Provisions checked on 2026-12-04 against CELEX 02024R1689-20260727

Read in the consolidated text: arts 2(2), 2(7), 2(13); art 3(56), (60), (63), (68); arts 4, 4a; art 5(1), (1a), (1b); art 6(1) to (4); arts 8 to 15 (titles); art 16 (all points); art 17 (opening, and the Omnibus replacement of para 2); arts 18 to 24 (opening paragraphs and those quoted); art 25(1) to (5); art 26(1) to (12); art 27(1) to (5); art 43(1) to (6); arts 47, 48, 49(1) to (5); art 50(1) to (7); arts 51 to 56; art 57(1); art 60a; arts 72, 73 (art 73(2) to (4) time limits only); art 75(1), 75a to 75d; art 86; art 95(1); art 96(1); art 97(2); art 99(1) to (11); art 101(1) to (6); art 111(1) to (4); art 113; Annex I; Annex III; Annex VIII Sections A to C.
Read in the 2024 original (CELEX 32024R1689): art 4; art 10(1) opening; art 113; Annex I Section A point 1; Annex VIII Section B points 6 to 9.
Read in the amending act (CELEX 32026R1744): arts 1 (points 1 to 43), 2, 3, 4. Points 10, 14, 15, 17, 19, 22, 24, 31, 34 and 37 were read in full or in their operative first paragraphs; the remaining sentences of long replacement paragraphs were not each compared word for word with the 2024 original, so the 'Change' column describes effect, not a redline.
Read in UK sources (legislation.gov.uk via `uk-sources.mjs`, valid 2026-09-30): UK GDPR arts 4, 22A to 22D, 35, 44A, 45A, 45B, 46.
Unverified: EU GDPR art 35 text and art 36 (UK GDPR counterparts read, EU articles not fetched); Member State penalty rules and authority designations; whether national law penalises art 4 breaches; the Commission's FRIA template; delegated acts adopted under the Act; whether a UK DPIA can be reused for FRIA or EU DPIA purposes.
