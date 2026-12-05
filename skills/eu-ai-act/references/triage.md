# EU AI Act triage: eight determinations and a triage card

Adapted from `eu-ai-act-triage` in the eu-ai-governance-pack of open-legal-products/mike-workflows (MIT; Wieslaw Mazur / MateMatic Solutions; upstream commit 20bed204ce9ef07e1bc2df0b16b35ee8ad997fb1 in the clone consulted). The finnish-law-pack skills `ai-system-classification`, `ai-act-obligations` and `ai-act-compliance` (Aku Nikkola, MIT) were consulted for structure only. This file is distributed under MIT (see the skill's `LICENSE`). Changes: territorial scope for a UK business added as its own determination; every article, date and threshold re-read on 2026-12-04 against the consolidated text, CELEX 02024R1689-20260727; several upstream statements corrected as noted; the upstream's `[check in EUR-Lex]` and `[TO VERIFY]` tags replaced by the single tag `unverified`.

This supports a qualified lawyer or compliance lead and does not replace one. It is triage, not a conformity assessment and not a legal opinion. The agent registers, notifies and signs nothing.

Principle: a short ordered chain in which each determination closes or opens the next, ending in a card a human can approve, reject or escalate.

## Step 0: provision verification (mandatory, before any citation)

1. Read every provision you will cite in the consolidated text: `eu-sources.mjs lookup 02024R1689-20260727 --article N`, or curl the CELLAR resource (`curl -sL -A 'agentbox-eu-sources/1.0' -H 'Accept: application/xhtml+xml' -H 'Accept-Language: eng' http://publications.europa.eu/resource/celex/02024R1689-20260727`). EUR-Lex's own website blocks automated clients; CELLAR does not.
2. In the consolidated text `▼M1` marks a passage inserted or replaced by Regulation (EU) 2026/1744 (the Digital Omnibus on AI, OJ L 1744, 24.7.2026; CELEX 32026R1744); `▼B` marks the original text. On 2026-12-04 the Publications Office listed one amending act of 32024R1689 (32026R1744) and two consolidated versions (`02024R1689-20240712`, `02024R1689-20260727`). Four corrigenda are listed (32024R1689R(01) to R(04)); whether the 20260727 consolidation incorporates all of them was not checked and is unverified. Re-run the check when the matter date is later than 2026-12-04.
3. The consolidated text carries this caveat, quoted exactly: 'This text is meant purely as a documentation tool and has no legal effect. The Union's institutions do not assume any liability for its contents. The authentic versions of the relevant acts, including their preambles, are those published in the Official Journal of the European Union and available in EUR-Lex.' For a citation that carries weight, say so and cite the Official Journal act as well (Regulation (EU) 2024/1689, OJ L, 2024/1689, 12.7.2024; Regulation (EU) 2026/1744, OJ L 1744, 24.7.2026).
4. Reuse. EUR-Lex's legal notice (`eur-lex.europa.eu/content/legal-notice/legal-notice.html`) and the ELI page for Decision 2011/833/EU returned HTTP 202 with an empty body on 2026-12-04, so the notice itself could not be read. Commission Decision 2011/833/EU of 12 December 2011 on the reuse of Commission documents was fetched through CELLAR instead: article 4 makes documents available for reuse for commercial or non-commercial purposes, free of charge and without individual application; article 6(1) provides for reuse 'without restrictions or, where appropriate, an open licence or disclaimer'; article 6(2) says conditions 'may include' acknowledging the source, not distorting the original meaning and non-liability of the Commission. That EUR-Lex legal texts fall within the Decision is stated in the task brief, not established by a fetch, and whether the Decision has since been amended was not checked: both are unverified. Practical rule: quote what the work needs, acknowledge the source (for example 'Source: EUR-Lex, Publications Office of the European Union, consolidated text CELEX 02024R1689-20260727'), never alter a quotation, and note that only the Official Journal text is authentic.
5. Guidelines and codes (non-binding; they state the Commission's interpretation). Status as read from the Commission's Shaping Europe's digital future pages on 2026-12-04:
   - Guidelines on the AI system definition (published 6 February 2025).
   - Guidelines on prohibited AI practices (published 4 February 2025).
   - Guidelines on the scope of obligations for providers of general-purpose AI models (published 18 July 2025); General-Purpose AI Code of Practice (published 10 July 2025; the page says the Commission and the AI Board confirmed it is an adequate voluntary tool).
   - Guidelines on the implementation of the transparency obligations in Article 50 (published 20 July 2026); Code of Practice on Transparency of AI-generated Content (the page says the Commission and the AI Board confirmed adequacy).
   - Guidelines on high-risk classification under Article 6(5): the statutory deadline was 2 February 2026 (AI Act, art 6(5)). The dedicated page describes the guidelines as draft, with a targeted consultation open until 23 July 2026 and adoption to follow; a news page (last updated 31 July 2026) lists 'Guidelines for providers and deployers of AI high-risk systems' among guidelines already published. The two conflict. Treat the high-risk guidelines as unverified as to final status, and fetch the current document before citing it.
   - Listed as in preparation on that news page: guidelines on the practical application of high-risk obligations, a fundamental rights impact assessment template, value-chain responsibilities, substantial modification, post-market monitoring template, simplified quality-management elements for SMEs and SMCs, and joint Commission and EDPB guidelines on the AI Act and data protection. A serious-incident reporting template and guidance are listed as published; not fetched, so unverified.
   - Implementing acts under the Act found by CELLAR query: Commission Implementing Regulation (EU) 2025/454 (scientific panel), (EU) 2026/1755 (detailed arrangements for certain Commission proceedings, 20 July 2026) and (EU) 2026/2487 (AI regulatory sandboxes, 10 November 2026). The query was not exhaustive; delegated acts were not checked.

Every article, paragraph, point or annex number on the card must have been read in this session. A provision not read is `unverified`.

## Step 1: is it an AI system (AI Act, art 3(1))

Check each limb of the definition separately. Article 3(1): 'a machine-based system that is designed to operate with varying levels of autonomy and that may exhibit adaptiveness after deployment, and that, for explicit or implicit objectives, infers, from the input it receives, how to generate outputs such as predictions, content, recommendations, or decisions that can influence physical or virtual environments'.

Limbs: machine-based; designed to operate with varying levels of autonomy; may exhibit adaptiveness after deployment (a 'may', not a requirement); for explicit or implicit objectives; infers from input how to generate outputs; outputs that can influence physical or virtual environments. The Commission's guidelines on the definition (Step 0, item 5) address borderline cases such as classical rule-based software; read the document before applying it.

Result: YES, NO or BORDERLINE. On NO, triage ends but the reasoning and register entry stay.

Related definitions to hold: general-purpose AI system (art 3(66)), general-purpose AI model (art 3(63)), intended purpose (art 3(12)), reasonably foreseeable misuse (art 3(13)).

## Step 2: prohibited practices (AI Act, art 5)

Tick every point; a suspicion on any point means stop and escalate to the responsible lawyer. Article 5(1), first subparagraph, as amended:

- (a) subliminal techniques beyond a person's consciousness, or purposefully manipulative or deceptive techniques, materially distorting behaviour and causing or reasonably likely to cause significant harm.
- (b) exploitation of vulnerabilities due to age, disability or a specific social or economic situation, with the same distorting effect and harm.
- (ba) AI that generates or manipulates realistic images, videos, audio or similar material of an identifiable natural person's intimate parts, or of an identifiable natural person engaged in sexually explicit activities, without that person's freely-given, specific, informed, unambiguous and explicit consent.
- (bb) AI that generates or manipulates material or performance within the meaning of Article 2, points (c) and (e), of Directive 2011/93/EU, except where a 'without right' defence applies under national law.
- (c) social scoring over a period of time leading to detrimental or unfavourable treatment in unrelated contexts, or unjustified or disproportionate treatment.
- (d) risk assessments predicting that a person will commit a criminal offence based solely on profiling or personality traits (with the carve-out for supporting human assessment based on objective and verifiable facts).
- (e) creating or expanding facial recognition databases through untargeted scraping of facial images from the internet or CCTV.
- (f) inferring emotions in the workplace and education institutions, except for medical or safety reasons.
- (g) biometric categorisation deducing race, political opinions, trade union membership, religious or philosophical beliefs, sex life or sexual orientation (with the carve-outs in the text).
- (h) real-time remote biometric identification in publicly accessible spaces for law enforcement, subject to the narrow exceptions and the safeguards in art 5(2) to (7).

Points (ba) and (bb) are the Omnibus additions (the upstream described (bb) loosely as child abuse material; the text refers to Directive 2011/93/EU, art 2, points (c) and (e), and carries the national-law 'without right' exception). They are cut back by art 5(1a): for placing on the market or putting into service, only where generation or manipulation is the intended purpose, or where the design, training, architecture, capabilities or user-facing functionalities make it a reasonably foreseeable and reproducible outcome without significant technical modification and there are no reasonable and adequate technical safety measures reliably preventing it and correcting observed or reported misuse; for use, only where the deployer uses the system for that purpose. Article 5(1b): manipulation that does not increase the exposure of depicted intimate parts or alter the nature of depicted sexually explicit activities is not manipulation for point (ba).

Dates (AI Act, art 113, third paragraph, point (a)): points (a), (b) and (c) to (h) apply from 2 February 2025; points (ba) and (bb) and paragraphs 1a and 1b from 2 December 2026. Penalty: art 99(3), up to EUR 35 000 000 or, for an undertaking, up to 7 % of total worldwide annual turnover for the preceding financial year, whichever is higher. Article 5(8): the article does not affect prohibitions that apply where a practice infringes other Union law.

## Step 3: high-risk (AI Act, art 6; Annexes I and III)

Two routes.

**Route A, art 6(1) and Annex I.** Both conditions: (a) the system is intended to be used as a safety component of a product, or is itself a product, covered by the Union harmonisation legislation in Annex I; and (b) that product is required to undergo a third-party conformity assessment for placing on the market or putting into service under that legislation. As amended:
- Art 3(14) narrows 'safety component' to a component that fulfils a safety function or whose failure or malfunctioning endangers the health and safety of persons or property.
- Art 6(1a): systems solely used for non-safety related aspects of user assistance, performance optimisation, service efficiency, automation, convenience or quality control are not safety components. Art 6(1b): but a system whose failure or malfunctioning would endanger health and safety is.
- Art 6(1c): a product needing third-party assessment solely for risks other than health and safety (for example radio spectrum or electromagnetic interference not affecting health and safety) does not meet art 6(1)(b).
- Annex I, Section A, point 1 (Directive 2006/42/EC on machinery in the 2024 original) is deleted; Regulation (EU) 2023/1230 on machinery is added to Section B as point 21. For high-risk systems related to Section B legislation only art 6(1), art 60a and arts 102 to 112 apply, and arts 57 to 59 only so far as the requirements have been integrated in that legislation (art 2(2)). Art 2(13) allows limitation of arts 9 to 15 and 17 to 25 for art 6(1) systems where Section A legislation gives equivalent or higher protection, with delegated acts due by 2 August 2027.

**Route B, art 6(2) and Annex III.** The areas, as headed in Annex III: 1 biometrics (remote biometric identification, biometric categorisation by sensitive attributes, emotion recognition; verification is carved out); 2 critical infrastructure (safety components in critical digital infrastructure, road traffic, water, gas, heating, electricity); 3 education and vocational training; 4 employment, workers' management and access to self-employment (recruitment and selection; decisions on terms, promotion, termination, task allocation, monitoring); 5 access to essential private and public services and benefits ((a) public benefits eligibility, (b) creditworthiness and credit scores except fraud detection, (c) life and health insurance risk assessment and pricing, (d) emergency calls and dispatch); 6 law enforcement; 7 migration, asylum and border control; 8 administration of justice and democratic processes. Read the point and letter in the text; use of the heading alone is not enough.

**The art 6(3) derogation.** An Annex III system is not high-risk where it does not pose a significant risk of harm to the health, safety or fundamental rights of natural persons, including by not materially influencing the outcome of decision making, and any of these is met: (a) it performs a narrow procedural task; (b) it improves the result of a previously completed human activity; (c) it detects decision-making patterns or deviations from prior patterns and is not meant to replace or influence the previously completed human assessment without proper human review; (d) it performs a preparatory task to an assessment relevant to the Annex III use cases. Exception to the derogation: a system that performs profiling of natural persons is always high-risk. Using the derogation requires the provider to document the assessment before placing on the market or putting into service (art 6(4)) and to register the system under art 49(2). The Commission may add, change or delete the conditions by delegated act (art 6(6) and (7)).

Dates: art 113, third paragraph, point (c): Chapter III Sections 1, 2 and 3, 'with the exception of Article 6(5)', apply from 2 December 2027 for systems classified under art 6(2) and Annex III, and from 2 August 2028 for systems classified under art 6(1) and Annex I. In the 2024 original, art 113(c) said only that art 6(1) and the corresponding obligations apply from 2 August 2027, so Annex III systems were on the general date, 2 August 2026; both dates have moved. Article 111(2) (legacy systems): operators of high-risk systems placed on the market or put into service before the Chapter III date are caught only if the design is significantly changed after that date, except that providers and deployers of systems intended for use by public authorities must take the necessary steps to comply by 2 August 2030. Article 111(1): components of the Annex X large-scale IT systems placed on the market or put into service before 2 August 2027 must comply by 31 December 2030.

Result: HIGH-RISK (route and Annex point), NOT HIGH-RISK (with the art 6(3) condition and documentation duty), or UNCLEAR. A high-risk or unclear result escalates to the responsible lawyer for a full analysis.

## Step 4: general-purpose AI (Chapter V, arts 51 to 56)

- Is the organisation a provider of a general-purpose AI model (art 3(63): significant generality, competent at a wide range of distinct tasks, integrable into a variety of downstream systems, excluding models used for research, development or prototyping before placing on the market), or does it integrate someone else's model into its own system and so act as a downstream provider (art 3(68))?
- Systemic risk (art 51(1)): high-impact capabilities evaluated with appropriate tools and benchmarks, or a Commission decision under Annex XIII. Presumption (art 51(2)): cumulative training computation greater than 10^25 floating-point operations. Notification to the Commission within two weeks of meeting the condition (art 52(1)); the provider may argue exceptionally that the model presents no systemic risk (art 52(2) and (3)); the Commission may designate (art 52(4)) and keeps a published list (art 52(6)).
- All GPAI providers (art 53(1)): technical documentation to Annex XI; information for downstream providers to Annex XII; a copyright policy including honouring reservations of rights under Article 4(3) of Directive (EU) 2019/790; a public training-content summary on the AI Office template. Open-source models are excused points (a) and (b) only, and never where systemic risk exists (art 53(2)).
- Systemic-risk providers add (art 55(1)): model evaluation including adversarial testing; systemic-risk assessment and mitigation; serious-incident tracking and reporting to the AI Office; cybersecurity of the model and infrastructure.
- A provider established in a third country, which includes a UK model provider, must by written mandate appoint an authorised representative established in the Union before placing a GPAI model on the Union market (art 54(1)), save for qualifying open-source models without systemic risk (art 54(6)).
- Codes of practice (art 56) may be relied on until a harmonised standard is published (arts 53(4), 55(2)). Status of the GPAI Code of Practice: Step 0, item 5.
- Dates: Chapter V from 2 August 2025 (art 113(b)). Models placed on the market before 2 August 2025 must comply by 2 August 2027 (art 111(3)). Fines on GPAI providers under art 101 (up to 3 % of annual total worldwide turnover or EUR 15 000 000, whichever is higher) apply from the general date, 2 August 2026, because art 113(b) excepts art 101.
- Enforcement: the AI Office is exclusively competent for AI systems based on GPAI models where model and system are developed by the same provider or the same undertaking (with exceptions), and for systems integrated into very large online platforms or search engines (art 75(1) as replaced); see `obligations.md` for arts 75a to 75d.

Typical result for a business that builds on a third-party model: deployer or downstream provider of a system, not a model provider; but test Step 6 (art 25) before settling that.

## Step 5: transparency (Chapter IV, art 50)

- Art 50(1): providers must design systems intended to interact directly with natural persons so they are informed they are interacting with AI, unless obvious to a reasonably well-informed, observant and circumspect person.
- Art 50(2): providers of systems, including general-purpose AI systems, generating synthetic audio, image, video or text must mark outputs in a machine-readable format and make them detectable as artificially generated or manipulated, with effective, interoperable, robust and reliable technical solutions so far as technically feasible. Not where the system performs an assistive function for standard editing or does not substantially alter the input or its semantics.
- Art 50(3): deployers of emotion recognition or biometric categorisation systems must inform the persons exposed and process personal data in accordance with the GDPR and related instruments.
- Art 50(4): deployers must disclose deep fakes (art 3(60)); for evidently artistic, creative, satirical or fictional works the duty is limited to disclosure that does not hamper display or enjoyment. Deployers publishing AI-generated or manipulated text to inform the public on matters of public interest must disclose it, unless the text underwent human review or editorial control and a person holds editorial responsibility.
- Art 50(5): information at the latest at the time of first interaction or exposure, in a clear and distinguishable manner, meeting accessibility requirements. Art 50(7) (as replaced) provides for codes of practice and a Commission implementing act if a code is inadequate.
- Penalty: art 99(4)(g) (up to EUR 15 000 000 or 3 %).
- Dates: Chapter IV is not named in art 113(a) to (d), so it falls on the general date, 2 August 2026; APPLYING at 2026-12-04. Art 111(4): providers of synthetic-content systems already on the market before 2 August 2026 must comply with art 50(2) by 2 December 2026; that date has passed, so on 2026-12-04 the grace period has ended. Guidelines and code: Step 0, item 5.

## Step 6: operator role (art 3(3) to (8); art 25)

Definitions: provider (art 3(3)), deployer (art 3(4)), authorised representative (art 3(5), a person in the Union holding a written mandate), importer (art 3(6), a person in the Union placing on the market a system bearing the name or trademark of a person established in a third country), distributor (art 3(7)), operator (art 3(8), the umbrella term including the product manufacturer). A product manufacturer placing a system on the market with its product under its own name or trademark is within art 2(1)(e); for high-risk safety components of Section A products it is treated as the provider (art 25(3)).

Re-characterisation (art 25(1)): any distributor, importer, deployer or other third party is treated as the provider of a high-risk system, with the art 16 obligations, where it: (a) puts its name or trademark on a high-risk system already on the market or in service, without prejudice to contractual allocation of obligations; (b) makes a substantial modification (art 3(23)) to a high-risk system such that it remains high-risk; or (c) modifies the intended purpose of a system, including a general-purpose AI system, not classified as high-risk, so that it becomes high-risk under art 6. As replaced, art 25(2): the initial provider is then no longer the provider of that specific system, but must closely cooperate, supply information, reasonably expected technical access and assistance (technical documentation, known limitations and failure modes, targeted technical access for testing and validation), unless it clearly specified that the system is not to be changed into a high-risk system. Art 25(4) (replaced): the provider of a high-risk system and a third party supplying a system, model, tools, services, components or processes integrated in it must specify by written agreement the information, capabilities, technical access and assistance needed, based on the generally acknowledged state of the art (not for free and open-source offerings made accessible to the public, other than GPAI models).

The trap to test: a product built on someone else's model and sold under the organisation's own name, or repurposed into an Annex III use. The role decides most of the obligation map, so settle it before stating obligations. Contractual allocation does not displace art 25(1)(b) and (c).

## Step 7: territorial scope for a UK business (art 2)

The Act contains no UK-specific rule. A UK organisation is a 'third country' operator. Article 2(1) applies the Act to:
- (a) providers placing AI systems on the market or putting them into service in the Union, or placing GPAI models on the Union market, irrespective of where established;
- (b) deployers established or located in the Union;
- (c) providers and deployers established or located in a third country 'where the output produced by the AI system is used in the Union';
- (d) importers and distributors; (e) product manufacturers placing a system with their product under their own name; (f) authorised representatives of non-Union providers; (g) affected persons located in the Union.

Questions to put to the facts: Is the system placed on the Union market (first making available, art 3(9)) or put into service in the Union (art 3(11)), by whom, and under whose name? Does an EU entity import or distribute it? Is the output used in the Union, for example a UK system scoring EU applicants, or a UK deployer whose output informs a decision about a person in the Union? Which Union persons are affected? The article text does not define 'output used in the Union'. Recital 22 (read in the 2024 original text, which the consolidation does not update) speaks of providers and deployers established in a third country 'to the extent the output produced by those systems is intended to be used in the Union' and gives the example of a Union operator contracting an activity to a third-country operator whose output comes back to the Union; recitals are an aid, not the operative text. How regulators will apply 'used in the Union' to borderline cases is unverified.

Consequences for a non-EU provider: an authorised representative established in the Union must be appointed by written mandate before high-risk systems are made available on the Union market (art 22(1)), and before a GPAI model is placed on the Union market (art 54(1)); an importer in the Union carries art 23 duties and must check the provider has appointed that representative (art 23(1)(d)).

Exclusions to check (art 2): national security, defence and military purposes (2(3)); third-country public authorities under international cooperation agreements (2(4)); scientific research and development (2(6)); research, testing or development before placing on the market or putting into service, but not testing in real-world conditions (2(8)); purely personal non-professional use by natural persons (2(10)); free and open-source licensed systems, unless placed on the market or put into service as high-risk or falling under art 5 or 50 (2(12)). Art 2(7) (as replaced): the Act does not affect the GDPR, Regulation (EU) 2018/1725, Directive 2002/58/EC or Directive (EU) 2016/680, without prejudice to arts 4a and 59.

Northern Ireland and any UK-EU agreement bearing on the Act: not researched, unverified; route to `uk-legal`. UK domestic law (UK GDPR, Data Protection Act 2018, and UK regulators' guidance) is a separate layer for `uk-legal`.

Result: IN SCOPE (limb), OUT OF SCOPE (with the reason and the exclusion relied on), or UNCLEAR. An out-of-scope determination rests only on provisions read in this session.

## Step 8: obligation map and dates

Compute each status against the triage date. As at 2026-12-04 (all from art 113 as amended, art 111 as amended, and the Omnibus entry into force):

| Provision | Date | Status at 2026-12-04 |
|---|---|---|
| Chapter I (arts 1 to 4a), including AI literacy | 2 February 2025 (art 113, third paragraph, (a)). The Omnibus replaced art 4 and inserted art 4a; it entered into force on the third day after publication (Regulation (EU) 2026/1744, art 4), and with publication on 24.7.2026 that is 27 July 2026 (computed; the Commission page agrees, but it is not the authentic text) | APPLYING |
| Chapter II (art 5), other than the points below | 2 February 2025 ((a)) | APPLYING |
| Art 5(1)(ba), (bb), 5(1a), 5(1b) | 2 December 2026 ((a)) | APPLYING (from 2 December 2026) |
| Chapter III Section 4, arts 28 to 39 (notified bodies) | 2 August 2025 ((b)) | APPLYING |
| Chapter V, arts 51 to 56 (GPAI) | 2 August 2025 ((b)) | APPLYING; legacy models: 2 August 2027 (art 111(3)), FUTURE |
| Chapter VII, arts 64 to 70, and art 78 | 2 August 2025 ((b)) | APPLYING |
| Chapter XII, arts 99 to 101 (penalties) | 2 August 2025 ((b)), except art 101 | arts 99, 100 APPLYING; art 101 on the general date |
| Arts 102 to 110 | 27 July 2026 ((d)) | APPLYING |
| General date: everything not named in (a) to (d), including Chapter IV (art 50), Chapter VI (arts 57 to 63), Chapter VIII (art 71), Chapter IX (arts 72 to 94), Chapter X (arts 95, 96), Chapter XI (arts 97, 98), art 101, art 6(5) and Chapter III Section 5 (arts 40 to 49) on a literal reading | 2 August 2026 (art 113, second paragraph) | APPLYING; but see the Section 5 note below |
| Art 111(4): synthetic-content systems already on the market before 2 August 2026 must comply with art 50(2) | 2 December 2026 | deadline PASSED |
| Chapter III Sections 1, 2, 3 (arts 6 to 27), other than art 6(5), for Annex III systems under art 6(2) | 2 December 2027 ((c)(i)) | FUTURE |
| Chapter III Sections 1, 2, 3, other than art 6(5), for Annex I systems under art 6(1) | 2 August 2028 ((c)(ii)) | FUTURE |
| Art 111(2): public-authority high-risk systems on the market before the Chapter III date | by 2 August 2030 | FUTURE |
| Art 111(1): Annex X large-scale IT systems placed before 2 August 2027 | 31 December 2030 | FUTURE |
| Art 57(1): at least one national sandbox operational | 2 August 2027 | FUTURE |
| Art 2(13): delegated acts on limiting obligations for Section A products | by 2 August 2027 | FUTURE |
| Art 96(1)(g): guidelines on Section A complementarity | by 1 August 2027 | FUTURE |
| Art 72(3): Commission guidance and template on the post-market monitoring plan | by 2 September 2027 | FUTURE |

Notes on the table. (1) Art 113 does not name Chapter III Section 5 (arts 40 to 49: standards, conformity assessment, certificates, registration) in point (c), which lists Sections 1, 2 and 3 only. A literal reading puts arts 43 to 49, including art 49 registration, on the general date, 2 August 2026, although they concern high-risk systems whose Section 2 requirements apply only from 2027 and 2028. How the Commission and authorities read this tension is unverified; do not tell a client that registration is already due without flagging it. (2) Art 6(5) is excluded from point (c); on a literal reading it is on the general date and its own deadline for guidelines was 2 February 2026. (3) Art 49(1) registration excludes Annex III point 2 systems, which are registered nationally (art 49(5)). (4) The upstream pack said Chapter III dates 'moved from 2 August 2026' (Annex III) and '2 August 2027' (Annex I); the 2024 original of art 113 was read and confirms both prior dates.

FRIA signal (art 27(1)): before deploying a high-risk system referred to in art 6(2), except Annex III point 2 systems, a fundamental rights impact assessment is required of deployers that are bodies governed by public law or private entities providing public services, and of deployers of the Annex III point 5(b) (creditworthiness and credit scores) and 5(c) (life and health insurance risk assessment and pricing) systems. The skill signals this and flags the DPIA overlap (art 27(4)); it does not perform the assessment. See `obligations.md`.

Build the map: role (Step 6) and class (Steps 2 to 5) fix the chapters and articles; dates fix the status. List arts by role in `obligations.md`.

## Step 9: the triage card

One block per system. Statuses computed against the triage date.

```
EU AI ACT TRIAGE CARD (draft for human approval)
System: <name, version, intended purpose (art 3(12))>      Organisation and role claimed: <...>
Triage date: <YYYY-MM-DD>   Prepared by: <agent/session>   Reviewing lawyer: <name or blank>
Verified against: consolidated text CELEX 02024R1689-20260727, read <date>; amending act 32026R1744.
Later amendments checked: <yes/no, date, method>.

1 AI system (art 3(1))        YES / NO / BORDERLINE   Basis: <limbs>          Read: yes/unverified
2 Prohibited (art 5)          NONE FOUND / SUSPECTED  Points ticked: <...>    Read: yes/unverified
3 High-risk (art 6)           YES (route, Annex point) / NO (art 6(3) limb, documented) / UNCLEAR   Read: ...
4 GPAI (arts 51-56)           MODEL PROVIDER / DOWNSTREAM / NO   Systemic risk: yes/no/presumed (10^25)   Read: ...
5 Transparency (art 50)       paragraphs engaged: <...>                       Read: ...
6 Role (arts 3, 25)           provider / deployer / importer / distributor / manufacturer / authorised rep;
                              art 25 re-characterisation risk: <limb or none>
7 Territorial scope (art 2)   limb: <2(1)(a)-(g)> / OUT (reason) / UNCLEAR     Authorised rep needed: yes/no
8 Applicable chapters, date, status at triage date:
    <chapter/article>  <date>  APPLYING / FUTURE / PASSED
FRIA (art 27): REQUIRED / NOT REQUIRED / NEEDS ANALYSIS  Trigger: <...>   DPIA overlap: <UK GDPR art 35 / EU GDPR art 35>
Gaps: <facts not established>
Next steps: register entry; <escalations>; <evidence to collect>
Escalation (mandatory to the responsible lawyer, immediately): suspected prohibited practice; high-risk; GPAI model provider; scope UNCLEAR on facts that matter.
Verification summary: provisions read <n>, unverified <n>. "Does not apply" rests on unverified provisions: NEVER.
```

Human gate: the card is a draft classification. The responsible lawyer reviews and approves it before it enters a register as a position the organisation relies on. Nothing is registered, notified or sent by the agent.

## Appendix: Provisions checked on 2026-12-04 against CELEX 02024R1689-20260727

Read in the consolidated text (and where stated in the 2024 original, CELEX 32024R1689, or the amending act, CELEX 32026R1744):

- Art 2(1) to (13); art 3(1) to (14), (23), (49), (60), (63), (66), (68) and the other definitions of art 3 quoted above; arts 4, 4a; art 5(1), (1a), (1b), (2) to (8); art 6(1) to (8); art 7; art 22(1), (3); art 23(1); art 25(1) to (5); art 27(1) to (5); arts 49(1) to (5); art 50(1) to (7); arts 51 to 56; art 57(1); art 60a; art 72(3); art 75(1), 75a to 75d; art 96(1); art 97(2); art 99(1) to (6a); art 101(1); art 111(1) to (4); art 112 (heading and first paragraphs); art 113; Annex I (Sections A and B); Annex III (points 1 to 8); Annex VIII (Section B points 6 to 9 in the original).
- 2024 original: art 4 (former wording), art 113 (former dates), Annex I Section A point 1 (Directive 2006/42/EC), Annex VIII Section B points 7 and 9, recital 22.
- Omnibus: Regulation (EU) 2026/1744, arts 1 to 4 (all 43 points of art 1 read; summary in `obligations.md`).
- Commission Decision 2011/833/EU, arts 2 to 9 (via CELLAR, CELEX 32011D0833).
- Commission pages (Shaping Europe's digital future): AI Act page; definition guidelines page; prohibited-practices guidelines page; GPAI scope guidelines page; GPAI Code of Practice page; Article 50 guidelines page; Code of Practice on Transparency of AI-generated Content page; high-risk guidelines page; implementation news page of 4 December 2025 (last updated 31 July 2026).
- CELLAR queries: amending acts of 32024R1689; CELEX identifiers beginning 02024R1689 and 32024R1689; acts based on 32024R1689 (implementing acts 2025/454, 2026/1755, 2026/2487 read to title).
- Unverified: the content of the Commission guidelines themselves (only their pages and status were read); final status of the high-risk guidelines; whether the 20260727 consolidation incorporates corrigenda R(01) to R(04); that EUR-Lex legal texts fall within Decision 2011/833/EU, and the Decision's current text; delegated acts adopted under the Act; the EUR-Lex legal notice (HTTP 202, empty body); how authorities read 'output used in the Union', Chapter III Section 5 timing and Northern Ireland.
