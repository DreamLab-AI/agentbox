# UK data protection: UK GDPR, DPA 2018, PECR and the Data (Use and Access) Act 2025

Adapted from the **EU GDPR Pack** (pack id `eu-gdpr`, version 1.0.0), published by **MateMatic Solutions** (author Wieslaw Mazur; <https://matematicsolutions.com>; source <https://github.com/matematicsolutions/awesome-matematic-skills-en>), licence **MIT**, as distributed in the open-legal-products `mike-workflows` repository (MIT, Copyright (c) 2026 Mike). The workflows adapted here are `gdpr-dpia`, `gdpr-records-of-processing`, `gdpr-breach-notification`, `gdpr-data-subject-requests`, `contract-clause-checklist`, `legal-syllogism` and `legal-citation-extraction`. The step structure is kept; every legal rule, deadline, authority and form has been replaced with the law of the United Kingdom (UK GDPR, Data Protection Act 2018, PECR, Data (Use and Access) Act 2025), looked up on legislation.gov.uk on 2026-12-04. The upstream clause checklist rests on the CUAD taxonomy (CC BY 4.0, The Atticus Project) and the upstream citation workflow follows eyecite (BSD-2-Clause) as a design pattern only; neither is reproduced here.

This supports a qualified lawyer and does not replace one. The agent drafts, screens and checks; it never notifies the regulator, sends a response to a data subject, signs or files. England and Wales is the default; the provisions below extend to the whole of the United Kingdom (extent `E+W+S+N.I.` on every lookup), but court procedure, limitation and compensation claims differ in Scotland and Northern Ireland: take local advice.

Contents: 1 Scope and sources · 2 What the Data (Use and Access) Act 2025 changed · 3 Claims to correct · 4 Workflows · 5 Also the EU GDPR? · Appendices A to C.

---

## 1. Scope and sources

| Instrument | Where | Notes |
|---|---|---|
| UK GDPR | legislation.gov.uk `eur/2016/679`, revised text | Lookup title `UK GDPR`. The revised text on 2026-12-04 is valid from 2026-09-30 and already says "the Commission" for the regulator. |
| Data Protection Act 2018 (DPA 2018) | `ukpga/2018/12` | Supplements the UK GDPR (exemptions, offences, enforcement, complaints). Part 3 (law enforcement) and Part 4 (intelligence services) are outside this note. |
| Privacy and Electronic Communications (EC Directive) Regulations 2003 (PECR) | `uksi/2003/2426` | Cookies, direct marketing by electronic means, service-provider breach notification. Lookup title needs the exact form `The Privacy and Electronic Communications (EC Directive) Regulations 2003`. |
| Data (Use and Access) Act 2025 (DUAA 2025) | `ukpga/2025/18` (chapter 18, confirmed by lookup; Royal Assent 19 June 2025, from `ukm:EnactmentDate` in the Act's XML) | Amends the three instruments above. Staged commencement: section 2 and Appendix B. |

**Regulator.** The Information Commissioner's Office was the regulator under the DPA 2018. The office of Information Commissioner was abolished and its functions transferred to the **Information Commission** on 30 September 2026 (DUAA 2025, ss 117 to 119; SI 2026/1015, reg 2). Every UK GDPR provision this note cites already refers to "the Commission". The ICO pages fetched on 2026-12-04 still carry the ICO name and address (`ico.org.uk`); this note says "the ICO" for the regulator's published guidance and "the Commission" for the statutory body.

**ICO guidance is cited by name and URL, fetched on 2026-12-04, never recalled.** Several pages carry a banner that they are under review after the DUAA 2025, so treat ICO guidance as the regulator's reading, not as the law, and check the banner and the "last updated" line each time (the ones fetched are listed in Appendix C). Use the lookup tool for statute; use `web-researcher` or a direct fetch for ICO pages.

**Terminology: "assimilated law", not "retained EU law".** Retained EU Law (Revocation and Reform) Act 2023, s 5(1) (looked up; in force; valid from 2026-01-01) provides that "as regards all times after the end of 2023" retained EU law is known as "assimilated law", and retained direct EU legislation as "assimilated direct legislation". DPA 2018, s 3(10) defines the UK GDPR as Regulation (EU) 2016/679 "as it forms part of the law of England and Wales, Scotland and Northern Ireland by virtue of section 3 of the European Union (Withdrawal) Act 2018". So the UK GDPR is assimilated direct legislation (the classification as "direct" is my inference from s 3(10); the 2018 Act s 3 itself was not looked up). "Retained EU law" is the correct term only for times up to the end of 2023. In a document, write "the UK GDPR" and cite `UK GDPR, art 22A`.

**Citing.** `UK GDPR, art 22A(1)`; `Data Protection Act 2018, s 164A`; `Privacy and Electronic Communications (EC Directive) Regulations 2003, reg 6`; `Data (Use and Access) Act 2025, s 80`; `SI 2026/82, reg 2(j)`; short titles of commencement regulations in the form `Data (Use and Access) Act 2025 (Commencement No 6 and Transitional and Saving Provisions) Regulations 2026, SI 2026/82`.

**Lookup method.**

```bash
UK="node skills/uk-legal/scripts/uk-sources.mjs"
$UK lookup "UK GDPR" --article 22A
$UK lookup "Data Protection Act 2018" --section 164A
$UK lookup "Data (Use and Access) Act 2025" --section 80
$UK lookup "The Privacy and Electronic Communications (EC Directive) Regulations 2003" --regulation 6
```

The tool prints about 600 characters unless `--full` is given; read the whole provision with `--full` before quoting. Inserted articles (`--article 12A`) and the Annexes (`--annex 1`) are reachable through the tool.

---

## 2. What the Data (Use and Access) Act 2025 changed

**Position on 2026-12-04.** The Act's own revised page (valid 2026-11-09) carries commencement annotations for every provision. All of Part 5 (data protection and privacy) and Part 6 (the Information Commission) were in force on 2026-12-04. The latest commencement regulations on legislation.gov.uk (searched by title on 2026-12-04) are Commencement No 11, SI 2026/1272, made 3 December 2026, which brings only s 45 (digital verification services; outside this note) into force on 4 December 2026. Its explanatory note tabulates earlier commencement and confirms the dates below. If you are reading this after 2026-12-04, search for later commencement regulations.

| Change | Provision (looked up) | In force on 2026-12-04? | Date and instrument |
|---|---|---|---|
| Recognised legitimate interests | DUAA 2025, s 70 and Sch 4; UK GDPR, art 6(1)(ea), art 6(5) to (10), Annex 1; art 21(1) extended to "(ea)"; art 22B(4) | Yes | 5 February 2026: SI 2026/82, reg 2(c) and reg 2(z6); parts earlier "for specified purposes" under DUAA 2025, s 142(1)(2)(h) |
| Automated decision-making | DUAA 2025, s 80 and Sch 6; UK GDPR, arts 22A to 22D (art 22 is shown by the lookup as repealed) | Yes | 5 February 2026: SI 2026/82, reg 2(j), reg 2(z8); saving in reg 5 for decisions taken before that date |
| Scientific research, consent, safeguards | DUAA 2025, ss 67, 68, 86, 87; UK GDPR, art 4(2) to (7), arts 84A to 84D | Yes | 5 February 2026: SI 2026/82, reg 2(a), (b), (n), (o) |
| Compatible purposes | DUAA 2025, s 71 and Sch 5; UK GDPR, art 8A, Annex 2 | Yes | 5 February 2026: SI 2026/82, reg 2(d), reg 2(z7) |
| DSAR: reasonable and proportionate search | DUAA 2025, s 78; UK GDPR, art 15(1A) | Yes | Royal Assent, 19 June 2025 (s 142(2)(b)); s 78(5) treats it as in force from 1 January 2024 |
| DSAR: applicable time period and stop-the-clock | DUAA 2025, s 76; UK GDPR, arts 12(3), (4), (6), 12A | Yes | 5 February 2026: SI 2026/82, reg 2(h); requests received before that date are saved by reg 4 |
| DSAR: court procedure | DUAA 2025, s 104; DPA 2018, s 180A | Yes | 20 August 2025: SI 2025/904, reg 2(j) |
| International transfers: "data protection test" | DUAA 2025, s 85 and Schs 7, 9; UK GDPR, arts 44A, 45A to 45C, 46, 47A, 49 | Yes | 5 February 2026: SI 2026/82, reg 2(m), reg 2(z9), reg 2(z11) |
| Complaints to controllers | DUAA 2025, s 103 and Sch 10; DPA 2018, s 164A | Yes | 19 June 2026: SI 2026/82, reg 3(a), (b); controller duties apply only to complaints received on or after that date (reg 7) |
| PECR cookies and storage exemptions | DUAA 2025, s 112 and Sch 12; PECR, reg 6, Sch A1 | Yes | 5 February 2026: SI 2026/82, reg 2(w), reg 2(z13) |
| PECR charity soft opt-in | DUAA 2025, s 114; PECR, reg 22(3A) | Yes | 5 February 2026: SI 2026/82, reg 2(x) |
| PECR breach notification, 24 to 72 hours | DUAA 2025, s 111; PECR, reg 5A | Yes | 20 August 2025: SI 2025/904, reg 2(p) |
| PECR enforcement and raised fines | DUAA 2025, s 115 and Sch 13; PECR, reg 31, Sch 1 | Yes | 5 February 2026: SI 2026/82, reg 2(y), reg 2(z14); regs 8 to 11 transitional |
| Information Commission | DUAA 2025, ss 117 to 119 and Sch 14; DPA 2018, s 114A, Sch 12A | Yes | s 117 and Sch 14 on 20 August 2025 (SI 2025/904, reg 2(r), (z)) except s 117(4)(a); s 117(4)(a), ss 118 and 119 on 30 September 2026 (SI 2026/1015, reg 2) |

### 2.1 Recognised legitimate interests (UK GDPR, art 6(1)(ea), Annex 1)

Art 6(1)(ea) adds a lawful basis: "processing is necessary for the purposes of a recognised legitimate interest". Art 6(5): that is so "only if it meets a condition in Annex 1". The Secretary of State may amend Annex 1 by regulations (art 6(6) to (10)). The last sentence of art 6(1) now says that points (ea) and (f) "shall not apply to processing carried out by public authorities in the performance of their tasks".

Annex 1 as enacted (DUAA 2025, Sch 4) and as consolidated on 2026-12-04 (the Annex 1 page lists the same six headings) has these heads: (1) disclosure to another person who states they need the data for processing under art 6(1)(e) with a legal basis satisfying art 6(3); (2) national security, public security and defence; (3) and (4) responding to an emergency (as in Part 2 of the Civil Contingencies Act 2004); (5) detecting, investigating or preventing crime, or apprehending or prosecuting offenders; (6) to (8) safeguarding a vulnerable individual (under 18, or 18 or over and at risk). I found no "democratic engagement" head in the Annex; do not assert one.

Practical effect: for these purposes no legitimate interests balancing test is needed, but necessity still is, and a decision cannot be solely automated if it relies on art 6(1)(ea) (art 22B(4)). Art 6(11) (looked up) now lists direct marketing, intra-group transmission for internal administrative purposes and network and information security as examples of types of processing that may be necessary for a legitimate interest under art 6(1)(f); they are examples, and the art 6(1)(f) balancing test still applies. Right to object: art 21(1) now extends to processing under point (ea) (DUAA 2025, s 70(5), read in the Act). ICO guidance: *Legitimate interests* (updated 23 March 2026 for the DUAA 2025), <https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/lawful-basis/legitimate-interests/>.

### 2.2 Automated decision-making (UK GDPR, arts 22A to 22D)

Art 22 is repealed (lookup: repealed). The replacement:

- **Art 22A.** A decision is "based solely on automated processing" if there is "no meaningful human involvement in the taking of the decision" (art 22A(1)(a)); a "significant decision" is one that "produces a legal effect for the data subject" or "has a similarly significant effect" (art 22A(1)(b)); a person assessing human involvement "must consider, among other things, the extent to which the decision is reached by means of profiling" (art 22A(2)).
- **Art 22B (restrictions).** A significant decision based entirely or partly on special-category data (art 9(1)) may not be taken solely by automated processing unless the data subject gave explicit consent (art 22B(2)), or the decision is necessary for or required or authorised by law in relation to a contract and art 9(2)(g) applies (art 22B(3)). A significant solely automated decision may not rest on art 6(1)(ea) (art 22B(4)).
- **Art 22C (safeguards).** For any significant decision based solely on automated processing and based entirely or partly on personal data, the controller must ensure safeguards that provide information, enable representations, enable human intervention "on the part of the controller", and enable the data subject to contest the decision (art 22C(2)(a) to (d)).
- **Art 22D.** The Secretary of State may by regulations decide what counts as meaningful human involvement or a similarly significant effect, and add to the safeguards. Whether any regulations under art 22D have been made was not checked; look before advising.

What changed in substance: the EU model (a general prohibition on solely automated significant decisions, with three exceptions) is replaced by a permission with safeguards, and restrictions that bite only for special-category data and art 6(1)(ea). Fines for breaches of art 22B and 22C are at the higher maximum (UK GDPR, art 83(5)(ba)). Transitional: decisions taken before 5 February 2026 to which art 22(3) or DPA 2018, s 14 or 50(2) applied are saved (SI 2026/82, reg 5). ICO guidance: *Automated decision-making and profiling* is a consultation draft updated 31 March 2026, with the previous version retained as a PDF until finalised, <https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/individual-rights/automated-decision-making/>.

### 2.3 Scientific research, statistics and compatible purposes

- **Definitions (art 4(2) to (5), DUAA 2025, s 67).** Scientific research is "any research that can reasonably be described as scientific, whether publicly or privately funded and whether carried out as a commercial or non-commercial activity" (art 4(2)); it includes technological development and demonstration and fundamental and applied research (art 4(3)(a)); public health studies qualify only where conducted in the public interest (art 4(3)(b)). Historical research includes genealogical research (art 4(4)). Statistical purposes require aggregate output and no use in support of measures or decisions about a particular data subject (art 4(5)).
- **Consent (art 4(6) and (7), s 68).** Consent given to an "area of scientific research" counts if the purposes cannot be fully identified when consent is sought, seeking it is consistent with generally recognised ethical standards, and (so far as the purposes allow) the data subject can consent to only part.
- **Safeguards (arts 84A to 84D).** Processing for "RAS purposes" (research, archiving, statistics) must meet art 84B(1) (it consists of collection, or converts data into non-identifying form, or the purposes cannot otherwise be fulfilled) and be subject to appropriate safeguards (art 84B(2)). Arts 84C and 84D were not read in full.
- **Compatible purposes (art 8A, Annex 2, s 71, Sch 5).** Art 8A(2) lists factors for deciding whether a new purpose is compatible with the original; art 8A(3) treats a new purpose as compatible where (a) the data subject consents to a specified, explicit and legitimate new purpose, (b) it is RAS processing under art 84B, (c) it is for ensuring compliance with art 5(1), (d) it meets a condition in Annex 2, or (e) it is necessary to safeguard an objective in art 23(1)(c) to (j) and authorised by law. Where the data was collected on consent, art 8A(4) narrows this. Annex 2 heads: disclosure for art 6(1)(e) processing; disclosure for archiving in the public interest; public security; emergencies; crime; vital interests; safeguarding vulnerable individuals; taxation; legal obligations.

### 2.4 Subject access requests (UK GDPR, arts 12, 12A, 15; DPA 2018, s 180A)

- **Reasonable and proportionate search.** Art 15(1A): the data subject "is only entitled to such confirmation, personal data and other information as the controller is able to provide based on a reasonable and proportionate search". Section 78(5) treats the change as in force from 1 January 2024, so it applies to requests handled before the Act. DPA 2018, s 180A(4) stops a court requiring a search more extensive than that.
- **Time (art 12A).** One month "beginning with the relevant time", the latest of receipt of the request, receipt of information requested to confirm identity under art 12(6), and payment of any fee under art 12(5) (art 12A(1), (2)). Extension by two further months by notice, given within the first month with reasons, for complexity or the number of requests (art 12A(3), (4)). **Stop-the-clock** for art 15 requests only: where the controller reasonably requires further information to identify the information or processing activities, the period from the controller's request to the data subject's reply does not count (art 12A(5)); the example given is a controller holding a large amount of information about the person (art 12A(6)). Art 12(6)(b) now says expressly that the controller may delay dealing with the request until identity is confirmed. Months are counted under art 4A (periods of time) by reference to Art 3 of Regulation (EEC, Euratom) No 1182/71; that regulation was not fetched, so check month-end arithmetic against it.
- **Transitional.** The new time rules do not apply to a request received before 5 February 2026 (SI 2026/82, reg 4).
- **Court (s 180A).** In proceedings about whether a data subject is entitled to information, the court may inspect the information but may not order disclosure to the data subject before deciding the entitlement question in their favour.
- **Refusal and charging** (art 12(5)): "manifestly unfounded or excessive, in particular because of their repetitive character"; fee or refusal; "the controller shall bear the burden of demonstrating" it. Art 12(4) now requires the refusal reasons to mention the right to complain to the controller (DPA 2018, s 164A), to the Commission (s 165) and to seek a judicial remedy. DUAA 2025, s 94 gives the Commission itself an equivalent power for requests made to it.
- ICO guidance: *A guide to subject access* (updated 16 July 2026 for the DUAA 2025; says the one-month limit "pauses on the day you request it and resumes the day after you receive it"), <https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/subject-access-requests/a-guide-to-subject-access/>.

### 2.5 International transfers (UK GDPR, Chapter V as replaced)

Art 44A: a transfer may be made only if (a) approved by regulations under art 45A, (b) made subject to appropriate safeguards (art 46), or (c) made under a derogation (art 49); and not if it breaches restrictions in regulations under art 49A. **The data protection test** (art 45B(1); art 46(6) for safeguards): the protection in the destination is "not materially lower" than under the UK GDPR, Part 2 of the DPA 2018 and Parts 5 to 7 of that Act so far as relevant to general processing. For regulations the Secretary of State applies the test (art 45A(2)) and must monitor it (art 45C), publishing lists of approved and formerly approved countries (art 45C(4)). For safeguards the **exporter** "acting reasonably and proportionately" must consider that the test is met (art 46(1A)(a)(ii)), judged by all the circumstances including the nature and volume of the data (art 46(7)). Safeguard instruments (art 46(2)): binding corporate rules, standard data protection clauses specified by the Secretary of State by regulations (art 47A) or issued by the Commission under DPA 2018, s 119A, approved codes of conduct and certification, and public-body instruments.

**Transitional (Sch 9, Pt 2, paras 26 to 29).** Adequacy regulations in force under the former DPA 2018, s 17A are treated as made under art 45A (para 26). Transfers made under arrangements entered into before 5 February 2026 on pre-existing art 46(2) or (3) safeguards continue to be treated as made subject to appropriate safeguards if they would then have satisfied the earlier conditions (para 27). Standard clauses in force before commencement, including a document issued by the Information Commissioner under s 119A before commencement and not withdrawn, may be used with consequential edits (paras 28, 29). The ICO's IDTA and the Addendum to the EU SCCs are standard-clause documents under s 119A (the checklist in `review-checklists.md`, section 3, says the same); whether either has since been withdrawn or reissued was not checked on this pass. Which countries are currently approved: read the current regulations and the list published under art 45C(4); not looked up here. ICO guidance: *A brief guide to international transfers* (updated 15 January 2026), <https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/international-transfers/a-brief-guide-to-international-transfers/>.

### 2.6 Complaints (DPA 2018, ss 164A, 165)

Controllers must now facilitate complaints (s 164A(2), for example an electronic form), **acknowledge receipt within 30 days** beginning when it is received (s 164A(3)), and "without undue delay" take appropriate steps and tell the complainant the outcome (s 164A(4)), including enquiries and progress updates (s 164A(5)). Those duties (s 164A(3) and (4)) apply only to complaints received on or after 19 June 2026 (SI 2026/82, reg 7). Failure is a "fifth type" of failure for an enforcement notice (DPA 2018, s 149(5A)) and is subject to the **standard** maximum penalty, £8,700,000 or 2% of worldwide turnover (s 157(4A), (6)). Art 77 is omitted. The Secretary of State may require controllers to report complaint numbers (s 164B); whether regulations exist was not checked. Notices to data subjects (arts 13(2), 14(2), 15(1)(ea) and 12(4)) must mention the right to complain to the controller.

### 2.7 PECR: cookies, marketing, breaches and fines

- **Cookies and similar technologies.** Reg 6(1) now reads: "Subject to Schedule A1, a person must not store information, or gain access to information stored, in the terminal equipment of a subscriber or user". Schedule A1 (inserted 5 February 2026) disapplies reg 6(1) for: consent after clear and comprehensive information (para 2); technical storage or access solely for transmission of a communication (para 3); storage or access strictly necessary to provide an information society service the user requested, including security, fraud, fault detection, authentication and remembering selections (para 4); statistical collection solely to improve the service or website, where data is not shared except to help improve it, with clear information and a simple free means of objecting (para 5); website appearance and functionality preferences, with the same information and objection conditions (para 6); and emergency location (para 7). So analytics and appearance cookies can be used without prior consent if the Schedule A1 conditions are met; advertising and tracking cookies still need consent. ICO guidance: *Cookies and similar technologies*, which the fetched page says "is based on the previous version of the detailed cookies guidance" with a consultation on a revised version, <https://ico.org.uk/for-organisations/direct-marketing-and-privacy-and-electronic-communications/guide-to-pecr/cookies-and-similar-technologies/>.
- **Email marketing.** The soft opt-in in reg 22(3) is unchanged for commercial senders; reg 22(3A) (DUAA 2025, s 114) lets a **charity** send direct marketing by email where the sole purpose furthers its charitable purposes and it obtained the contact details when the recipient expressed interest in or offered support for those purposes, with a simple means of refusal at collection and in each message.
- **Breach notification by service providers.** Reg 5A(2): "without undue delay and, where feasible, not later than 72 hours after having become aware" (was 24 hours; DUAA 2025, s 111), to the Information Commission; reasons for delay if later (reg 5A(3A)).
- **Fines.** PECR enforcement now applies the DPA 2018 Part 6 penalty machinery, with penalty maxima by reference to DPA 2018, s 157 as modified by PECR, Sch 1, para 18: for breaches of regs 5, 6, 7, 8, 14, 19, 20, 21, 21A, 21B, 22, 23, 24 and 32B(4) and (5) the **higher maximum amount**, £17,500,000 or, for an undertaking, 4% of total annual worldwide turnover in the preceding financial year, whichever is higher (s 157(5)). It applies to acts or omissions on or after 5 February 2026; earlier breaches are enforced under the former regime (SI 2026/82, reg 11). The former maximum (said to be £500,000) was not verified: the 1998 Act provision no longer displays text and I did not locate the figure in the earlier PECR Schedule 1.

### 2.8 The Information Commission

DPA 2018, s 114A establishes "a body corporate called the Information Commission" with Schedule 12A; the office of Information Commissioner is abolished and its functions transferred (DUAA 2025, ss 118, 119) with effect from 30 September 2026; acts and things done by or in relation to the Commissioner are treated as done by or in relation to the Commission (SI 2026/1015, reg 3). DUAA 2025, Sch 14, para 2 makes the person holding the office of Information Commissioner the first chair (as described in the explanatory note to SI 2026/386, which also makes consequential amendments; its amendments to DUAA 2025, s 103, Sch 10 and DPA 2018, s 165 are shown by the lookup as not yet applied to the published text and are renamings only). This note does not describe the Commission's internal governance.

---

## 3. Claims to correct

### 3.1 "The Senior Responsible Individual replaces the Data Protection Officer" is wrong for the law in force

Looked up and read on 2026-12-04:

- **UK GDPR, art 37(1)** is unchanged in substance. It reads: "The controller and the processor shall designate a data protection officer in any case where: (a) the processing is carried out by a public authority or body, except for courts and tribunals acting in their judicial capacity; (b) the core activities ... require regular and systematic monitoring of data subjects on a large scale; or (c) the core activities ... consist of processing on a large scale of special categories of data ...". The only DUAA 2025 change anywhere in arts 37 to 39 is "and tribunals" in art 37(1)(a) (Sch 11, para 11). The lookup shows no unapplied effects.
- The full revised text of the DUAA 2025 (every section and schedule, valid 2026-11-09) contains **no occurrence of "senior responsible"**. The Act does not mention arts 30, 33, 34, 35, 36, 38 or 82, and mentions arts 27 and 37 only as eIDAS references (electronic signatures and seals) in an unrelated Part.
- The unamended duties therefore remain: a data protection officer where art 37 applies, with the tasks in the unamended arts 38 and 39 (arts 38 and 39 are in the revised text and the Act does not touch them); records of processing (art 30); DPIAs (art 35); and breach notification (arts 33, 34).

**Background (unverified).** The Senior Responsible Individual, the reworked records of processing duty and the "assessment of high risk processing" replacing the DPIA were, from memory, features of the earlier Data Protection and Digital Information Bill, which lapsed before the 2024 general election and was not enacted in that form. I could not fetch Bill text: `bills.parliament.uk` answered 403 (bot challenge). Treat the history as unverified; the enacted-law position above is verified. The enacted-law position is what any correction relies on: the DUAA 2025 does not create a Senior Responsible Individual and art 37 still requires a DPO where it applies.

### 3.2 "Complaints must go to the controller first" misstates the Act

Enacted: a controller **duty to handle** complaints (DPA 2018, s 164A, from 19 June 2026, for complaints received from that date). The data subject's right to complain to the Commission remains in s 165(2) (looked up and read: no provision requiring prior complaint to the controller). Do not tell a client that the Commission will refuse a complaint not first made to the controller; I found no such provision.

### 3.3 Other points

- Arts 30(5) (the under-250 exemption and its three exceptions), 33(1) (72 hours), 34 and 35(3) were not changed in substance: section 4 uses the current text.
- "The ICO can fine PECR breaches up to £17.5 million" is correct for acts on or after 5 February 2026 only (2.7).
- "UK GDPR fines up to £17.5 million or 4%": UK GDPR, art 83(5); art 83(4) (£8,700,000 or 2%) covers arts 8, 11, 25 to 39, 42 and 43, so the art 30, 33, 34, 35 and 37 duties sit in the lower tier.
- **Stale text in this skill.** `references/review-checklists.md`, section 3 (DPA), says the lookup shows the DUAA 2025 "as prospective". On 2026-12-04 it shows `prospective: false`, status `revised`, valid from 2026-11-09. It also says the Act "inserted DPA 2018 s 114A ... (DUAA s 117)": correct, and now in force. Update that note when the checklist is next edited (outside the scope of this file).

---

## 4. Workflows

Adapted from the EU GDPR Pack. Each workflow produces drafts and gaps; a human decides and sends.

### 4.1 DPIA (UK GDPR, arts 35 and 36)

*Authority.* UK GDPR, arts 35, 36; ICO guidance <https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/accountability-and-governance/data-protection-impact-assessments-dpias/> (banner: "under review" for the DUAA 2025; page updated 20 November 2026 only to remove references to the Brexit transition period) and its *When do we need to do a DPIA?* page.

**Step 1: is a DPIA required?** Art 35(1): where a type of processing, "taking into account the nature, scope, context and purposes", "is likely to result in a high risk to the rights and freedoms of natural persons", the controller must assess impact "prior to the processing". Screen three routes and record the verdict (required, recommended, not required) with a per-route reason:

1. **Art 35(3)** (mandatory): (a) systematic and extensive evaluation of personal aspects by automated processing, including profiling, on which decisions with legal or similarly significant effects are based; (b) large-scale processing of special-category (art 9(1)) or criminal offence (art 10) data; (c) large-scale systematic monitoring of a publicly accessible area.
2. **The ICO's list under art 35(4)**, which the ICO page presents as ten items (some require a DPIA automatically, others only in combination with the European Guidelines' criteria): innovative technology (including AI); denial of service (decisions about access to a product, service, opportunity or benefit based to any extent on automated decision-making or involving special-category data); large-scale profiling; biometrics; genetic data; data matching; invisible processing; tracking (geolocation or behaviour); targeting of children or other vulnerable individuals; risk of physical harm. The ICO also refers to the nine criteria in the Article 29 Working Party guidelines (WP248), with the rule of thumb that two or more usually indicates a DPIA.
3. **Controller judgement** where neither applies; if in doubt, do the DPIA (ICO).

Check the DUAA 2025 interactions before concluding: a significant solely automated decision (art 22A) engages the safeguards in art 22C, a DPIA is the natural place to record them; reliance on art 6(1)(ea) bars solely automated significant decisions (art 22B(4)); a transfer under art 46 needs the data protection test recorded. Art 35(10) disapplies art 35(1) to (7) where a general impact assessment under domestic law already covered processing under art 6(1)(c) or (e). The Commission may publish a list of operations needing no DPIA (art 35(5)); none was checked.

**Step 2: draft to art 35(7)** (minimum content): (a) systematic description of the processing and purposes, including the legitimate interest pursued where relied on; (b) necessity and proportionality against the purposes; (c) risk to rights and freedoms (likelihood and severity); (d) measures, safeguards and security, with residual risk. Record the data protection officer's advice where one is designated (art 35(2)), the views of data subjects where appropriate (art 35(9)) and compliance with approved codes (art 35(8)). Plan the review when the risk changes (art 35(11)).

**Step 3: prior consultation (art 36).** If the DPIA shows high risk absent mitigation, the controller must consult the Commission before processing (art 36(1)). The Commission has up to eight weeks from receipt to give written advice, extendable by six weeks (art 36(2)); art 36(3) lists what the request must contain. Draft the request; the controller files it.

**Output.** Screening verdict; DPIA draft in the four art 35(7) headings; consultation draft if triggered; open gaps.

### 4.2 Records of processing (UK GDPR, art 30)

*Authority.* UK GDPR, art 30; ICO *Documentation* guidance (banner: under review for the DUAA 2025), <https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/accountability-and-governance/documentation/>. The DUAA 2025 does not amend art 30.

**Controller register (art 30(1)(a) to (g)).** For each activity: name and contact details of the controller (and joint controller, representative, DPO); purposes; categories of data subjects and personal data; categories of recipients, including third-country recipients; third-country transfers with identification of the country and, for the second subparagraph of art 49(1), documentation of safeguards; erasure time limits "where possible"; a general description of security measures "where possible" (art 32(1) or DPA 2018, s 28(3)).

**Processor register (art 30(2)(a) to (d)).** Name and contact details of the processor(s) and each controller acted for (and representatives and DPO); categories of processing per controller; third-country transfers and safeguards documentation; security description "where possible".

**Form.** In writing, including electronic (art 30(3)); available to the Commission on request (art 30(4)).

**Test the under-250 exemption honestly (art 30(5)).** The duty does not apply to an enterprise or organisation employing fewer than 250 persons **unless** the processing is likely to result in a risk to data subjects' rights and freedoms, **or** is not occasional, **or** includes special-category (art 9(1)) or criminal offence (art 10) data. Any one removes the exemption. Regular employee or customer processing is "not occasional", so in practice the exemption rarely holds. Record the answer for each disqualifier.

**Cross-checks.** Flag any activity meeting art 35(3) or the ICO list for a DPIA (4.1); flag solely automated significant decisions (arts 22A to 22C); flag each lawful basis relied on, including art 6(1)(ea) and the Annex 1 head; flag processors without an art 28 contract and route it to the DPA checklist in [review-checklists.md](review-checklists.md) section 3.

**Output.** Draft register or gap report, activity by activity, with missing fields listed rather than guessed. A breach of art 30 carries the lower fine tier (art 83(4)(a)).

### 4.3 Personal data breach (UK GDPR, arts 33 and 34)

*Authority.* UK GDPR, arts 4(12), 33, 34; ICO *Personal data breaches: a guide*, <https://ico.org.uk/for-organisations/report-a-breach/personal-data-breach/personal-data-breaches-a-guide/>, and reporting page <https://ico.org.uk/for-organisations/report-a-breach/personal-data-breach/> (online form; "report early, update later"; notes guidance under review for the DUAA 2025). The DUAA 2025 does not amend arts 33 or 34.

1. **Is it a breach, and what type?** Art 4(12): "a breach of security leading to the accidental or unlawful destruction, loss, alteration, unauthorised disclosure of, or access to, personal data transmitted, stored or otherwise processed". Record confidentiality, integrity and availability limbs separately; more than one often applies.
2. **Awareness and clock.** Art 33(1): "without undue delay and, where feasible, not later than 72 hours after having become aware of it". The text has no working-day allowance; weekends count. Fix the awareness time from the incident log, state the 72-hour deadline as a date and time, and record who decided awareness and why (the ICO page points to the Article 29 Working Party guidance on when a controller "becomes aware"; read it, do not paraphrase it from memory).
3. **Risk assessment.** Notify the Commission "unless the personal data breach is unlikely to result in a risk to the rights and freedoms of natural persons" (art 33(1)). Assess nature and sensitivity of data, volume, ease of identification, severity of consequences, vulnerable individuals and number affected (ICO guide). Outcome: no risk, risk, or high risk. Record the reasoning either way; a "no risk" decision is itself a documented decision.
4. **Notify the ICO** (art 33(3)): nature of the breach with categories and approximate numbers of data subjects and records; DPO or other contact point; likely consequences; measures taken or proposed. Phased notification is allowed (art 33(4)). Late notification must give reasons (art 33(1), last sentence). Processors must tell the controller "without undue delay" (art 33(2)). A communications service provider also has its own duty under PECR reg 5A (72 hours, to the Commission).
5. **Notify individuals** if the breach "is likely to result in a high risk" (art 34(1)): clear and plain language covering art 33(3)(b) to (d) (art 34(2)). Exceptions (art 34(3)): data rendered unintelligible, for example by encryption; subsequent measures mean the high risk is no longer likely; disproportionate effort, in which case a public communication. The Commission may require communication (art 34(4)).
6. **Decision record (art 33(5)).** Document every breach: facts, effects and remedial action, notified or not. Output: classification, risk finding, deadline, draft ICO notification, draft data subject communication, register entry. The controller or DPO decides and submits.

Fines: arts 33 and 34 sit in the lower tier (art 83(4)(a): £8,700,000 or 2%).

### 4.4 Data subject access and other rights requests (UK GDPR, arts 12, 12A, 15 to 21, 22A to 22D)

*Authority.* UK GDPR, arts 12, 12A, 15, 16, 17, 18, 20, 21; DUAA 2025, ss 76, 78, 104; ICO *A guide to subject access* (2.4) and the SAR hub <https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/subject-access-requests/>.

**Step 0: identity, clock and fee.** Recognise the request in any form; the heading does not matter. Receipt starts the clock unless identity or a fee is outstanding. Where the controller has reasonable doubts about identity it may ask for more information and delay dealing with the request until identity is confirmed (art 12(6)); the clock then runs from receipt of that information (art 12A(2)(b)), so ask promptly and proportionately. Compute: **one month from the relevant time** (art 12A(1)); extension of two more months for complexity or number of requests, by notice within the first month stating reasons (art 12A(3), (4)); stop-the-clock for an art 15 request where reasonably needed to identify what is wanted (art 12A(5)), recorded from the day the question is sent to the day the answer arrives. A request received before 5 February 2026 follows the old rules (SI 2026/82, reg 4). Give exact dates in the register. No charge unless the request is manifestly unfounded or excessive (art 12(5)), where the controller may charge a reasonable fee or refuse and bears the burden.

**Step 1: classify the right.**

| Article | Right | Points |
|---|---|---|
| 15 | Access and copy | Confirmation, personal data and the art 15(1)(a) to (h) information, now including the right to complain to the controller (art 15(1)(ea)); only what a **reasonable and proportionate search** finds (art 15(1A)); copy (art 15(3)); others' rights (art 15(4)) |
| 16 | Rectification | Inaccurate or incomplete data |
| 17 | Erasure | Grounds against exceptions in the article |
| 18 | Restriction | A freeze in place of erasure |
| 20 | Portability | Basis and format conditions in the article |
| 21 | Objection | Now covers art 6(1)(ea) processing as well as (e) and (f); direct marketing objection as in the article |
| 22A to 22D | Automated decisions | Safeguards (information, representations, human intervention, contest) for significant solely automated decisions (art 22C); art 22 itself is repealed |

**Step 2: gates and refusals.** Exemptions are in the DPA 2018 Schedules 2 to 4 (not looked up here: look up the specific paragraph before relying on it). Every refusal or non-action states reasons without undue delay and within the applicable time period, and the right to complain to the controller (s 164A), to the Commission (s 165) and to seek a judicial remedy (art 12(4)). Where an art 15 request is poorly specified, ask for clarification (stop-the-clock) rather than refusing; a requester cannot be forced to narrow it (ICO guide).

**Step 3: draft and register.** Draft in clear and plain language (art 12(1)); retrieve the data from the systems that hold it, not from the records of processing; log receipt date, relevant time, any pause, deadline, extension notice date, outcome. The human verifies identity, applies exemptions, performs erasure or export, and sends.

### 4.5 Contract clause checklist

For a contract with data protection clauses, use the checklist for a data processing agreement in [review-checklists.md](review-checklists.md), section 3 (arts 28(3), 28(2) and (4), 33(2), 46, 82). Do not duplicate it here. After the 2025 Act, add to that review: (a) whether transfer clauses reflect the data protection test and a transfer assessment (2.5); (b) whether automated decision-making commitments reflect arts 22A to 22D (2.2); (c) whether complaint handling and breach notice periods match ss 164A and art 33. The upstream 41-category CUAD checklist is for contracts generally: see [contract-review.md](contract-review.md).

### 4.6 Legal syllogism

Use the method in [verification.md](verification.md) with this structure for data protection questions: **issue**; **major premise** (the rule, each element quoted from a provision looked up on legislation.gov.uk on the date of the matter, with `--as-at` for facts before 5 February 2026 and before 30 September 2026, and any ICO guidance named and fetched); **minor premise** (undisputed and contested facts, separated from characterisations); **application** element by element (satisfied, not satisfied, contested); **conclusion**; **weak links** (interpretation split, facts needing proof, silent assumptions). A DPIA or breach decision record often has the same form. Where the rule is a balancing test (art 6(1)(f), art 46(1A)(a)(ii)) mark it as balancing, not subsumption. Every rule in the syllogism comes from a delivered source; ICO guidance is not a rule.

### 4.7 Citation extraction

Run `citation-audit` (profile `uk`) over the finished document, with sources from `uk-sources.mjs fetch`. It extracts and checks statute and case citations. UK data protection documents also cite ICO guidance and Commission decisions, which the tool does not fetch: list each by title and URL and check it by hand, marking any you could not fetch as unverified.

---

## 5. Also the EU GDPR?

A UK business is also under Regulation (EU) 2016/679 where **art 3(2)** applies: processing of personal data of data subjects in the Union by a controller or processor not established in the Union, where the processing relates to "the offering of goods or services ... to such data subjects in the Union" or "the monitoring of their behaviour as far as their behaviour takes place within the Union". **Art 27(1)** then requires written designation of a representative in the Union, unless art 27(2) applies (processing that is occasional, not large-scale special-category or criminal-offence data and unlikely to result in risk; or a public authority). Both read from the CELLAR copy of CELEX 32016R0679 on 2026-12-04 (below). The UK GDPR contains mirror provisions (UK GDPR, art 3 and art 27, which requires a representative "in the United Kingdom"), both looked up.

The EU text and EU case law are **not** fetched from legislation.gov.uk. Fetch them from EUR-Lex or CELLAR (CELEX `32016R0679`); fetch them with the `eu-ai-act` skill's `eu-sources.mjs` (`lookup "EU GDPR" --article 3`), which reads the Publications Office (CELLAR) text and states which consolidation it read; the EUR-Lex website challenges automated clients. EU adequacy for the UK, EU standard contractual clauses, EDPB guidelines and one-stop-shop rules were not looked up; flag them and take EU-qualified advice. A transfer from the EU to the UK is an EU-law question; a transfer from the UK onward is a UK-law question (2.5).

---

## Appendix A: Authorities checked on 2026-12-04

Each row is a `uk-sources.mjs lookup` on 2026-12-04. "Valid" is the date from which the text shown is valid on legislation.gov.uk. Extent for every row is E+W+S+N.I. unless noted; "unapplied" is the number of unapplied amendments the tool reported.

| Provision | Lookup | Valid from | Status | Unapplied |
|---|---|---|---|---|
| UK GDPR, art 8 | `"UK GDPR" --article 8` | 2026-09-30 | in force | 0 |
| UK GDPR, art 10 | `"UK GDPR" --article 10` | 2026-09-30 | in force | 0 |
| UK GDPR, art 13 | `"UK GDPR" --article 13` | 2026-09-30 | in force | 0 |
| UK GDPR, art 14 | `"UK GDPR" --article 14` | 2026-09-30 | in force | 0 |
| UK GDPR, art 23 | `"UK GDPR" --article 23` | 2026-09-30 | in force | 0 |
| UK GDPR, art 28 | `"UK GDPR" --article 28` | 2026-09-30 | in force | 0 |
| UK GDPR, art 32 | `"UK GDPR" --article 32` | 2026-09-30 | in force | 0 |
| UK GDPR, art 38 | `"UK GDPR" --article 38` | 2026-09-30 | in force | 0 |
| UK GDPR, art 39 | `"UK GDPR" --article 39` | 2026-09-30 | in force | 0 |
| UK GDPR, art 49A | `"UK GDPR" --article 49A` | 2026-09-30 | in force | 0 |
| UK GDPR, art 77 | `"UK GDPR" --article 77` | 2026-09-30 | omitted (empty text; tool shows repealed false) | 0 |
| UK GDPR, art 84C | `"UK GDPR" --article 84C` | 2026-09-30 | in force | 0 |
| UK GDPR, art 84D | `"UK GDPR" --article 84D` | 2026-09-30 | in force | 0 |
| UK GDPR, art 5 | `"UK GDPR" --article 5` | 2026-09-30 | in force | 0 |
| UK GDPR, art 9 | `"UK GDPR" --article 9` | 2026-09-30 | in force | 0 |
| UK GDPR, art 16 | `"UK GDPR" --article 16` | 2026-09-30 | in force | 0 |
| UK GDPR, art 17 | `"UK GDPR" --article 17` | 2026-09-30 | in force | 0 |
| UK GDPR, art 18 | `"UK GDPR" --article 18` | 2026-09-30 | in force | 0 |
| UK GDPR, art 20 | `"UK GDPR" --article 20` | 2026-09-30 | in force | 0 |
| UK GDPR, art 3 | `"UK GDPR" --article 3` | 2026-09-30 | in force | 0 |
| UK GDPR, art 4 | `"UK GDPR" --article 4` | 2026-09-30 | in force | 0 |
| UK GDPR, art 4A | `"UK GDPR" --article 4A` | 2026-09-30 | in force | 0 |
| UK GDPR, art 6 | `"UK GDPR" --article 6` | 2026-09-30 | in force | 0 |
| UK GDPR, art 8A | `"UK GDPR" --article 8A` | 2026-09-30 | in force | 0 |
| UK GDPR, art 12 | `"UK GDPR" --article 12` | 2026-09-30 | in force | 0 |
| UK GDPR, art 12A | `"UK GDPR" --article 12A` | n/a | tool returned 404; fetched directly (see notes) | n/a |
| UK GDPR, art 15 | `"UK GDPR" --article 15` | 2026-09-30 | in force | 0 |
| UK GDPR, art 21 | `"UK GDPR" --article 21` | 2026-09-30 | in force | 0 |
| UK GDPR, art 22 | `"UK GDPR" --article 22` | 2026-09-30 | repealed or omitted | 0 |
| UK GDPR, art 22A | `"UK GDPR" --article 22A` | 2026-09-30 | in force | 0 |
| UK GDPR, art 22B | `"UK GDPR" --article 22B` | 2026-09-30 | in force | 0 |
| UK GDPR, art 22C | `"UK GDPR" --article 22C` | 2026-09-30 | in force | 0 |
| UK GDPR, art 22D | `"UK GDPR" --article 22D` | 2026-09-30 | in force | 0 |
| UK GDPR, art 27 | `"UK GDPR" --article 27` | 2026-09-30 | in force | 0 |
| UK GDPR, art 30 | `"UK GDPR" --article 30` | 2026-09-30 | in force | 0 |
| UK GDPR, art 33 | `"UK GDPR" --article 33` | 2026-09-30 | in force | 0 |
| UK GDPR, art 34 | `"UK GDPR" --article 34` | 2026-09-30 | in force | 0 |
| UK GDPR, art 35 | `"UK GDPR" --article 35` | 2026-09-30 | in force | 0 |
| UK GDPR, art 36 | `"UK GDPR" --article 36` | 2026-09-30 | in force | 0 |
| UK GDPR, art 37 | `"UK GDPR" --article 37` | 2026-09-30 | in force | 0 |
| UK GDPR, art 44A | `"UK GDPR" --article 44A` | 2026-09-30 | in force | 0 |
| UK GDPR, art 45A | `"UK GDPR" --article 45A` | 2026-09-30 | in force | 0 |
| UK GDPR, art 45B | `"UK GDPR" --article 45B` | 2026-09-30 | in force | 0 |
| UK GDPR, art 45C | `"UK GDPR" --article 45C` | 2026-09-30 | in force | 0 |
| UK GDPR, art 46 | `"UK GDPR" --article 46` | 2026-09-30 | in force | 0 |
| UK GDPR, art 47A | `"UK GDPR" --article 47A` | 2026-09-30 | in force | 0 |
| UK GDPR, art 49 | `"UK GDPR" --article 49` | 2026-09-30 | in force | 0 |
| UK GDPR, art 83 | `"UK GDPR" --article 83` | 2026-09-30 | in force | 0 |
| UK GDPR, art 84A | `"UK GDPR" --article 84A` | 2026-09-30 | in force | 0 |
| UK GDPR, art 84B | `"UK GDPR" --article 84B` | 2026-09-30 | in force | 0 |
| DPA 2018, s 3 | `"Data Protection Act 2018" --section 3` | 2026-09-30 | in force | 0 |
| DPA 2018, s 14 | `"Data Protection Act 2018" --section 14` | 2026-09-30 | in force | 0 |
| DPA 2018, s 17A | `"Data Protection Act 2018" --section 17A` | 2026-09-30 | repealed or omitted | 0 |
| DPA 2018, s 28 | `"Data Protection Act 2018" --section 28` | 2026-09-30 | in force | 0 |
| DPA 2018, s 50 | `"Data Protection Act 2018" --section 50` | 2026-09-30 | in force | 0 |
| DPA 2018, s 114 | `"Data Protection Act 2018" --section 114` | 2026-09-30 | repealed or omitted | 0 |
| DPA 2018, s 114A | `"Data Protection Act 2018" --section 114A` | 2026-09-30 | in force | 0 |
| DPA 2018, s 119A | `"Data Protection Act 2018" --section 119A` | 2026-09-30 | in force | 0 |
| DPA 2018, s 149 | `"Data Protection Act 2018" --section 149` | 2026-09-30 | in force | 0 |
| DPA 2018, s 155 | `"Data Protection Act 2018" --section 155` | 2026-09-30 | in force | 0 |
| DPA 2018, s 157 | `"Data Protection Act 2018" --section 157` | 2026-09-30 | in force | 0 |
| DPA 2018, s 164A | `"Data Protection Act 2018" --section 164A` | 2026-09-30 | in force | 0 |
| DPA 2018, s 164B | `"Data Protection Act 2018" --section 164B` | 2026-09-30 | in force | 0 |
| DPA 2018, s 165 | `"Data Protection Act 2018" --section 165` | 2026-09-30 | in force | 1 |
| DPA 2018, s 166 | `"Data Protection Act 2018" --section 166` | 2026-09-30 | in force | 0 |
| DPA 2018, s 180A | `"Data Protection Act 2018" --section 180A` | 2026-09-30 | in force | 0 |
| DUAA 2025, s 66 | `"Data (Use and Access) Act 2025" --section 66` | 2026-11-09 | in force | 0 |
| DUAA 2025, s 67 | `"Data (Use and Access) Act 2025" --section 67` | 2026-11-09 | in force | 0 |
| DUAA 2025, s 68 | `"Data (Use and Access) Act 2025" --section 68` | 2026-11-09 | in force | 0 |
| DUAA 2025, s 70 | `"Data (Use and Access) Act 2025" --section 70` | 2026-11-09 | in force | 0 |
| DUAA 2025, s 71 | `"Data (Use and Access) Act 2025" --section 71` | 2026-11-09 | in force | 0 |
| DUAA 2025, s 72 | `"Data (Use and Access) Act 2025" --section 72` | 2026-11-09 | in force | 0 |
| DUAA 2025, s 74 | `"Data (Use and Access) Act 2025" --section 74` | 2026-11-09 | in force | 0 |
| DUAA 2025, s 76 | `"Data (Use and Access) Act 2025" --section 76` | 2026-11-09 | in force | 0 |
| DUAA 2025, s 77 | `"Data (Use and Access) Act 2025" --section 77` | 2026-11-09 | in force | 0 |
| DUAA 2025, s 78 | `"Data (Use and Access) Act 2025" --section 78` | 2026-11-09 | in force | 0 |
| DUAA 2025, s 80 | `"Data (Use and Access) Act 2025" --section 80` | 2026-11-09 | in force | 0 |
| DUAA 2025, s 85 | `"Data (Use and Access) Act 2025" --section 85` | 2026-11-09 | in force | 0 |
| DUAA 2025, s 86 | `"Data (Use and Access) Act 2025" --section 86` | 2026-11-09 | in force | 0 |
| DUAA 2025, s 94 | `"Data (Use and Access) Act 2025" --section 94` | 2026-11-09 | in force | 0 |
| DUAA 2025, s 101 | `"Data (Use and Access) Act 2025" --section 101` | 2026-11-09 | in force | 0 |
| DUAA 2025, s 103 | `"Data (Use and Access) Act 2025" --section 103` | 2026-11-09 | in force | 4 |
| DUAA 2025, s 104 | `"Data (Use and Access) Act 2025" --section 104` | 2026-11-09 | in force | 0 |
| DUAA 2025, s 109 | `"Data (Use and Access) Act 2025" --section 109` | 2026-11-09 | in force | 0 |
| DUAA 2025, s 110 | `"Data (Use and Access) Act 2025" --section 110` | 2026-11-09 | in force | 0 |
| DUAA 2025, s 111 | `"Data (Use and Access) Act 2025" --section 111` | 2026-11-09 | in force | 0 |
| DUAA 2025, s 112 | `"Data (Use and Access) Act 2025" --section 112` | 2026-11-09 | in force | 0 |
| DUAA 2025, s 114 | `"Data (Use and Access) Act 2025" --section 114` | 2026-11-09 | in force | 0 |
| DUAA 2025, s 115 | `"Data (Use and Access) Act 2025" --section 115` | 2026-11-09 | in force | 0 |
| DUAA 2025, s 116 | `"Data (Use and Access) Act 2025" --section 116` | 2026-11-09 | in force | 0 |
| DUAA 2025, s 117 | `"Data (Use and Access) Act 2025" --section 117` | 2026-11-09 | in force | 0 |
| DUAA 2025, s 118 | `"Data (Use and Access) Act 2025" --section 118` | 2026-11-09 | in force | 0 |
| DUAA 2025, s 119 | `"Data (Use and Access) Act 2025" --section 119` | 2026-11-09 | in force | 0 |
| DUAA 2025, s 142 | `"Data (Use and Access) Act 2025" --section 142` | 2026-11-09 | in force | 0 |
| DUAA 2025, Sch 4 | `"Data (Use and Access) Act 2025" --schedule 4` | 2026-11-09 | in force | 0 |
| DUAA 2025, Sch 5 | `"Data (Use and Access) Act 2025" --schedule 5` | 2026-11-09 | in force | 0 |
| DUAA 2025, Sch 6 | `"Data (Use and Access) Act 2025" --schedule 6` | 2026-11-09 | in force | 0 |
| DUAA 2025, Sch 7 | `"Data (Use and Access) Act 2025" --schedule 7` | 2026-11-09 | in force | 0 |
| DUAA 2025, Sch 9 | `"Data (Use and Access) Act 2025" --schedule 9` | 2026-11-09 | in force | 0 |
| DUAA 2025, Sch 10 | `"Data (Use and Access) Act 2025" --schedule 10` | 2026-11-09 | in force | 15 |
| DUAA 2025, Sch 11 | `"Data (Use and Access) Act 2025" --schedule 11` | 2026-11-09 | in force | 0 |
| DUAA 2025, Sch 12 | `"Data (Use and Access) Act 2025" --schedule 12` | 2026-11-09 | in force | 0 |
| DUAA 2025, Sch 13 | `"Data (Use and Access) Act 2025" --schedule 13` | 2026-11-09 | in force | 0 |
| DUAA 2025, Sch 14 | `"Data (Use and Access) Act 2025" --schedule 14` | 2026-11-09 | in force | 0 |
| PECR 2003, reg 5A | `"The Privacy and Electronic Communications (EC Directive) Regulations 2003" --regulation 5A` | 2026-09-30 | in force | 0 |
| PECR 2003, reg 6 | `"The Privacy and Electronic Communications (EC Directive) Regulations 2003" --regulation 6` | 2026-09-30 | in force | 0 |
| PECR 2003, reg 22 | `"The Privacy and Electronic Communications (EC Directive) Regulations 2003" --regulation 22` | 2026-09-30 | in force | 0 |
| PECR 2003, reg 31 | `"The Privacy and Electronic Communications (EC Directive) Regulations 2003" --regulation 31` | 2026-09-30 | in force | 0 |
| PECR 2003, Sch A1 | `"The Privacy and Electronic Communications (EC Directive) Regulations 2003" --schedule A1` | 2026-09-30 | in force | 0 |
| PECR 2003, Sch 1 | `"The Privacy and Electronic Communications (EC Directive) Regulations 2003" --schedule 1` | 2026-09-30 | in force | 0 |
| REUL(RR)A 2023, s 5 | `"Retained EU Law (Revocation and Reform) Act 2023" --section 5` | 2026-01-01 | in force | 0 |
| UK GDPR, art 12A | direct fetch of `article/12A.` | 2026-09-30 | in force | n/a |
| UK GDPR, Annex 1 | direct fetch of `annex/1` | 2026-09-30 | in force | n/a |

**Notes on the lookups**

- UK GDPR art 22: lookup reports repealed (replaced by arts 22A to 22D). Art 77: text is empty (omitted by DUAA 2025, s 103(6)) although the tool shows `repealed: false`. DPA 2018, s 17A: repealed (transfers, replaced by UK GDPR art 45A; DUAA 2025, Sch 9).
- DPA 2018, s 114: lookup reports repealed (abolition of the office of Information Commissioner, DUAA 2025, s 118(4)); s 114A is the Commission.
- Unapplied effects (all from SI 2026/386, "The Data (Use and Access) Act 2025 (Consequential Amendments and Transitional Provision) Regulations 2026", reg 1(4) note: s 103 was fully in force before s 119): DUAA 2025, s 103 (four effects: subss (2), (3), (5), (6)); DUAA 2025, Sch 10 (fifteen effects, paras 2 to 7 and others); DPA 2018, s 165 (one effect: s 165(1)). They are word substitutions for the Commission, not changes of substance.
- UK GDPR art 12A: the tool returned 404; fetched directly at `https://www.legislation.gov.uk/eur/2016/679/article/12A./data.xml` (valid 2026-09-30).
- UK GDPR Annex 1: fetched directly at `https://www.legislation.gov.uk/eur/2016/679/annex/1/data.xml` (valid 2026-09-30); Annex 2 read from DUAA 2025, Sch 5.
- PECR text shown is valid from 2026-09-30; DUAA 2025 text from 2026-11-09. The UK GDPR and DPA 2018 revised texts are not later than 2026-09-30: a later amendment would not appear. No later amending instrument touching these provisions was seen in the commencement list.

## Appendix B: Commencement of DUAA 2025, Parts 5 and 6 (Act's own annotations)

Read from the commencement annotations on `https://www.legislation.gov.uk/ukpga/2025/18/data.xml` (valid 2026-11-09), cross-checked against the table in the explanatory note to SI 2026/1272 (made 3 December 2026) and SI 2026/1015. Sections 66 to 119 are all in force on 2026-12-04; none is prospective. Sections 138, 142 and 143 are listed for reference. "RA" is Royal Assent, 19 June 2025.

| Section | Commencement |
|---|---|
| 66 | s 66 in force at Royal Assent, see s. 142(2)(a) |
| 67 | s 67 in force at 5.2.2026 by S.I. 2026/82, reg. 2(a) |
| 68 | s 68 in force at 5.2.2026 by S.I. 2026/82, reg. 2(b) |
| 69 | s 69 in force at 19.8.2025, see s. 142(3)(a) |
| 70 | s 70 in force at Royal Assent for specified purposes, see s. 142(1)(2)(h); s 70 in force at 5.2.2026 in so far as not already in force by S.I. 2026/82, reg. 2(c) |
| 71 | s 71 in force at Royal Assent for specified purposes, see s. 142(1)(2)(h); s 71 in force at 5.2.2026 in so far as not already in force by S.I. 2026/82, reg. 2(d) |
| 72 | s 72 in force at Royal Assent for specified purposes, see s. 142(1)(2)(h); s 72(1)(2)(4)-(6)(8) in force at 20.8.2025 in so far as not already in force by S.I. 2025/904, reg. 2(b); s 72(3)(7) in force at 5.2.2026 in so far as not already in force by S.I. 2026/82, reg. 2(e); s 72(7) in force at 20.8.2025 for specified purposes by S.I. 2025/904, reg. 2(b) |
| 73 | s 73 in force at 5.2.2026 by S.I. 2026/82, reg. 2(f) |
| 74 | s 74 in force at Royal Assent for specified purposes, see s. 142(1)(2)(h); s 74 in force at 20.8.2025 in so far as not already in force by S.I. 2025/904, reg. 2(c) |
| 75 | s 75 in force at Royal Assent for specified purposes, see s. 142(1)(2)(h); s 75 in force at 5.2.2026 in so far as not already in force by S.I. 2026/82, reg. 2(g) |
| 76 | s 76 in force at 5.2.2026 by S.I. 2026/82, reg. 2(h) (with reg. 4) |
| 77 | s 77 in force at 5.2.2026 by S.I. 2026/82, reg. 2(i) |
| 78 | s 78 in force at Royal Assent, see s. 142(2)(b) |
| 79 | s 79 in force at 5.9.2025 by S.I. 2025/996, reg. 2(1)(a) (with reg. 3) |
| 80 | s 80 in force at Royal Assent for specified purposes, see s. 142(1)(2)(h); s 80 in force at 5.2.2026 in so far as not already in force by S.I. 2026/82, reg. 2(j) (with reg. 5) |
| 81 | s 81 in force at 5.2.2026 by S.I. 2026/82, reg. 2(k) |
| 82 | s 82 in force at 19.8.2025, see s. 142(3)(b) |
| 83 | s 83 in force at 5.2.2026 by S.I. 2026/82, reg. 2(l) |
| 84 | s 84 in force at 20.8.2025 by S.I. 2025/904, reg. 2(d) |
| 85 | s 85 in force at 5.2.2026 by S.I. 2026/82, reg. 2(m) |
| 86 | s 86 in force at Royal Assent for specified purposes, see s. 142(1)(2)(h); s 86 in force at 5.2.2026 in so far as not already in force by S.I. 2026/82, reg. 2(n) |
| 87 | s 87 in force at 5.2.2026 by S.I. 2026/82, reg. 2(o) |
| 88 | s 88 in force at 5.9.2025 by S.I. 2025/996, reg. 2(1)(b) (with reg. 4) |
| 89 | s 89 in force at Royal Assent for specified purposes, see s. 142(1)(2)(h); s 89 in force at 17.11.2025 in so far as not already in force by S.I. 2025/996, reg. 2(2)(a) |
| 90 | s 90 in force at 17.11.2025 by S.I. 2025/996, reg. 2(2)(b) |
| 91 | s 91 in force at 20.8.2025 by S.I. 2025/904, reg. 2(e) |
| 92 | s 92 in force at Royal Assent for specified purposes, see s. 142(1)(2)(h); s 92 in force at 20.8.2025 in so far as not already in force by S.I. 2025/904, reg. 2(f) |
| 93 | s 93 in force at Royal Assent for specified purposes, see s. 142(1)(2)(h); s 93 in force at 20.8.2025 in so far as not already in force by S.I. 2025/904, reg. 2(g) |
| 94 | s 94 in force at 5.2.2026 by S.I. 2026/82, reg. 2(p) |
| 95 | s 95 in force at 20.8.2025 by S.I. 2025/904, reg. 2(h) |
| 96 | s 96 in force at 19.8.2025, see s. 142(3)(c) |
| 97 | s 97 in force at 19.8.2025, see s. 142(3)(d) |
| 98 | s 98 in force at 5.2.2026 by S.I. 2026/82, reg. 2(q) |
| 99 | s 99 in force at 5.2.2026 by S.I. 2026/82, reg. 2(r) |
| 100 | s 100 in force at 5.2.2026 by S.I. 2026/82, reg. 2(s) |
| 101 | s 101 in force at 5.2.2026 by S.I. 2026/82, reg. 2(t) (with reg. 6) |
| 102 | s 102 in force at 20.8.2025 by S.I. 2025/904, reg. 2(i) |
| 103 | s 103 in force at Royal Assent for specified purposes, see s. 142(1)(2)(h); s 103 in force at 19.6.2026 in so far as not already in force by S.I. 2026/82, reg. 3(a) (with reg. 7) |
| 104 | s 104 in force at 20.8.2025 by S.I. 2025/904, reg. 2(j) |
| 105 | s 105 in force at 5.2.2026 by S.I. 2026/82, reg. 2(u) |
| 106 | s 106 in force at 20.8.2025 by S.I. 2025/904, reg. 2(k) |
| 107 | s 107 in force at Royal Assent for specified purposes, see s. 142(1)(2)(h); s 107 in force at 20.8.2025 in so far as not already in force by S.I. 2025/904, reg. 2(l) |
| 108 | s 108 in force at 20.8.2025 by S.I. 2025/904, reg. 2(m) |
| 109 | s 109 in force at 20.8.2025 by S.I. 2025/904, reg. 2(n) |
| 110 | s 110(1)(2)(c)(4)(5) in force at 20.8.2025 by S.I. 2025/904, reg. 2(o); s 110(2)(a)(b)(3) in force at 5.2.2026 by S.I. 2026/82, reg. 2(v) |
| 111 | s 111 in force at 20.8.2025 by S.I. 2025/904, reg. 2(p) |
| 112 | s 112 in force at Royal Assent for specified purposes, see s. 142(1)(2)(h); s 112 in force at 5.2.2026 in so far as not already in force by S.I. 2026/82, reg. 2(w) |
| 113 | s 113 in force at 20.8.2025 by S.I. 2025/904, reg. 2(q) |
| 114 | s 114 in force at 5.2.2026 by S.I. 2026/82, reg. 2(x) |
| 115 | s 115 in force at Royal Assent for specified purposes, see s. 142(1)(2)(h); s 115 in force at 5.2.2026 in so far as not already in force by S.I. 2026/82, reg. 2(y) (with regs. 8-11) |
| 116 | s 116 in force at 5.2.2026 by S.I. 2026/82, reg. 2(z) |
| 117 | s 117 (except s. 117(4)(a)) in force at 20.8.2025 by S.I. 2025/904, reg. 2(r); s 117(4)(a) in force at 30.9.2026 by S.I. 2026/1015, reg. 2(a) (with reg. 3) |
| 118 | s 118 in force at 30.9.2026 by S.I. 2026/1015, reg. 2(b) (with regs. 3, 4) |
| 119 | s 119 in force at 30.9.2026 by S.I. 2026/1015, reg. 2(c) (with reg. 3) |
| 138 | s 138 in force at 6.2.2026 by S.I. 2026/31, reg. 2 |
| 142 | s 142 in force at Royal Assent, see s. 142(2)(g) |
| 143 | s 143 in force at Royal Assent, see s. 142(2)(g) |
| Sch 4 | 5 February 2026 (SI 2026/82, reg 2(z6)) |
| Sch 5 | 5 February 2026 (reg 2(z7)) |
| Sch 6 | 5 February 2026 (reg 2(z8), with reg 5) |
| Sch 7 | 5 February 2026 (reg 2(z9)) |
| Sch 8 | 5 February 2026 (reg 2(z10)) |
| Sch 9 | 5 February 2026 (reg 2(z11)) |
| Sch 10 | 19 June 2026 (SI 2026/82, reg 3(b), with reg 7) |
| Sch 11 | 20 August 2025 (SI 2025/904, reg 2(y)) in part; 5 February 2026 (SI 2026/82, reg 2(z12)) in part; para 32 on 31 March 2026 (SI 2026/317) |
| Sch 12 | 5 February 2026 (reg 2(z13)) |
| Sch 13 | 5 February 2026 (reg 2(z14), with regs 8 to 11) |
| Sch 14 | 20 August 2025 (SI 2025/904, reg 2(z)) |

Commencement regulations in the sequence seen on legislation.gov.uk on 2026-12-04 (titles from the legislation.gov.uk search feed; instruments read in full are marked): SI 2025/904 (No 1); SI 2025/982 (No 2); SI 2025/996 (No 3 and Transitional and Saving Provisions); SI 2025/1213 (No 4); SI 2026/31 (No 5); SI 2026/82 (No 6 and Transitional and Saving Provisions; read in full); SI 2026/126 (Digital Economy Act 2017 (Commencement No 2) (Northern Ireland) and DUAA 2025 (Commencement No 7)); SI 2026/317 (Victims and Prisoners Act 2024 (Commencement No 10) and DUAA 2025 (Commencement No 8)); SI 2026/1015 (No 9 and Transitional and Saving Provisions; read in full); SI 2026/1167 (No 10); SI 2026/1272 (No 11; read in full). Also SI 2025 consequential and other amendments regulations (December 2025) and SI 2026/386 (Consequential Amendments and Transitional Provision; opening read).

## Appendix C: Other sources read

| Source | URL | Read on 2026-12-04 |
|---|---|---|
| Retained EU Law (Revocation and Reform) Act 2023, s 5 | <https://www.legislation.gov.uk/ukpga/2023/28/section/5> | lookup and page; not prospective; valid from 2026-01-01 |
| DUAA 2025, whole Act (revised XML) | <https://www.legislation.gov.uk/ukpga/2025/18/data.xml> | full text and commencement annotations; searched for "senior responsible" (no hits) |
| DUAA 2025, "More resources" | <https://www.legislation.gov.uk/ukpga/2025/18/resources> | read; did not list commencement orders (those were found via the SI search feed above) |
| SI 2026/82; SI 2026/1015; SI 2026/1272; SI 2026/386 | `https://www.legislation.gov.uk/uksi/<year>/<n>/made/data.xml` | read as described above |
| PECR, Sch 1 para 18; Sch A1; regs 5A, 6, 22, 31 | `https://www.legislation.gov.uk/uksi/2003/2426/...` | read in full |
| DPA 2018, ss 3, 114A, 119A, 157, 164A, 165, 180A (via DUAA s 104) | `https://www.legislation.gov.uk/ukpga/2018/12/...` | read in full |
| Regulation (EU) 2016/679, arts 3, 27 | `https://publications.europa.eu/resource/celex/32016R0679` (CELLAR) | read; EUR-Lex HTML blocked |
| ICO: DPIA guidance and *When do we need to do a DPIA?* | <https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/accountability-and-governance/data-protection-impact-assessments-dpias/when-do-we-need-to-do-a-dpia/> | fetched; ten-item list read; "under review" banner |
| ICO: Documentation | <https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/accountability-and-governance/documentation/> | fetched (index page only); "under review" banner |
| ICO: UK GDPR data breach reporting; Personal data breaches: a guide | <https://ico.org.uk/for-organisations/report-a-breach/personal-data-breach/> and `.../personal-data-breaches-a-guide/` | fetched; guide notes PECR 24 to 72 hours change, 20 August 2025 |
| ICO: A guide to subject access | <https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/subject-access-requests/a-guide-to-subject-access/> | fetched; updated 16 July 2026 |
| ICO: Legitimate interests | <https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/lawful-basis/legitimate-interests/> | fetched; updated 23 March 2026 |
| ICO: Automated decision-making and profiling | <https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/individual-rights/automated-decision-making/> | fetched (redirected from `.../automated-decision-making-and-profiling/`); consultation draft, 31 March 2026 |
| ICO: A brief guide to international transfers | <https://ico.org.uk/for-organisations/uk-gdpr-guidance-and-resources/international-transfers/a-brief-guide-to-international-transfers/> | fetched (redirected from `.../international-transfers-a-guide/`); 15 January 2026 |
| ICO: Cookies and similar technologies | <https://ico.org.uk/for-organisations/direct-marketing-and-privacy-and-electronic-communications/guide-to-pecr/cookies-and-similar-technologies/> | fetched; based on the previous guidance, consultation pending |
| Bills (earlier DPDI Bill text) | `bills.parliament.uk` | **not read**: 403; history unverified |
