# Privilege preflight: check before client material goes to an external AI tool

Adapted from `privilege-preflight` in the eu-ai-governance-pack of open-legal-products/mike-workflows (MIT; Wieslaw Mazur / MateMatic Solutions; upstream commit 20bed204ce9ef07e1bc2df0b16b35ee8ad997fb1 in the clone consulted). This file is distributed under MIT (see the skill's `LICENSE`). Changes: the continental legal frame (CJEU privilege case law, national professional-secrecy regimes, EU GDPR, Trade Secrets Directive) is replaced by English law: legal advice privilege, litigation privilege, without prejudice, the duty of confidence and waiver risk, SRA confidentiality, and UK GDPR; the five-factor method and the banded verdict are kept. Authorities were fetched on 2026-12-04 and are listed in the appendix; the only tag for anything not read is `unverified`.

This supports a qualified lawyer and does not replace one. It sends nothing and performs no final redaction. The decision belongs to a human.

## Why this check exists

A prompt pasted into someone else's chatbot is a disclosure to a third party, on terms nobody read, with retention nobody controls, possibly on servers outside the United Kingdom. The same lawyer who would never send a case file to a newspaper to improve the drafting will paste half a statement of case into a free chatbot to polish the wording. This check holds the hand above the Enter key for the length of one assessment. It does not ban cloud AI. It forces a conscious decision about what leaves, to whom, on what terms, and what follows if it surfaces.

The verdict is banded, not binary. Most prompts are neither clean nor forbidden: they are redactable. The middle band ends with a redacted draft rather than a lecture.

## When to use it, and what it does not do

Use it: before pasting client-matter content into an external AI tool; for a firm-wide audit of what people have been sending; as the skeleton of an internal AI usage policy (the bands translate into policy tiers); when a colleague asks 'can I put this in the chatbot'.

It does not:
- send anything anywhere (verdict and draft stay on the machine);
- perform the final redaction (it prepares a draft; a human reads every line and decides alone);
- assess the legal merits of the prompt;
- replace a data protection impact assessment for deploying an AI tool in the firm (it checks one piece of content, not a process);
- guarantee anything: SAFE means no risk factor was found, not that none exists;
- decide privilege. It flags what is likely privileged or confidential; a lawyer decides.

## The legal frame (England and Wales)

State the authority read for each point relied on; where only a lead exists, say `unverified`. The authorities are listed in the appendix.

**Confidentiality and conduct.** A solicitor must keep the affairs of current and former clients confidential unless disclosure is required or permitted by law or the client consents (SRA Code of Conduct for Solicitors, para 6.3, read on the SRA website). Barristers' confidentiality duties (Bar Standards Board Handbook) were not fetched: unverified. Law Society, SRA and judicial guidance on generative AI were not fetched: unverified; check the current versions before advising a firm.

**Legal advice privilege.** Protects confidential communications between lawyer and client made for the purpose of giving or receiving legal advice. Who counts as 'the client' inside an organisation is narrow: in Three Rivers District Council v Governor and Company of the Bank of England (No 5) [2003] EWCA Civ 474 the Court of Appeal held the Bank not entitled to privilege in any of the four categories of documents in issue, and rejected the submission that a client's internal memoranda or materials prepared for consulting solicitors are privileged because they were so prepared. Do not assume that internal summaries, board papers or employee interview notes are privileged merely because a lawyer later sees them. Pinpoint paragraphs for this case were not verified. The House of Lords decision in Three Rivers (No 6) [2004] UKHL 48 was not available from Find Case Law (404); treat it as a lead except as quoted in ENRC (below).

**Litigation privilege.** Protects confidential communications between lawyer or client and third parties, and documents created, for the sole or dominant purpose of conducting litigation that is in progress or reasonably in contemplation, where the litigation is adversarial and not investigative or inquisitorial. The conditions are set out in Serious Fraud Office v Eurasian Natural Resources Corporation Ltd [2018] EWCA Civ 2006 at [64], quoting Lord Carswell in Three Rivers (No 6) at [102] (as quoted); the dominant-purpose test and Waugh v British Railways Board [1980] AC 521 are discussed at [103]; the Court of Appeal allowed the appeal in part, holding certain categories of documents covered by litigation privilege ([144]). Litigation privilege is about the strategy and work product the preflight guards hardest.

**Without prejudice.** The rule protects communications made in a genuine attempt to settle a dispute from being put in evidence, and rests partly on public policy and partly on the agreement of the parties; it is wide and its boundaries 'should not be lightly eroded': Oceanbulk Shipping and Trading SA v TMT Asia Ltd [2010] UKSC 44 at [22] to [30] (Lord Clarke, quoting Rush and Tompkins Ltd v Greater London Council [1989] AC 1280 and discussing Unilever and Ofulue v Bossert). Pasting the other side's without prejudice material into an external tool adds a separate problem: both parties' interests are involved, and the confidentiality of the negotiation may be a term of the parties' agreement. Whether a particular disclosure to an AI provider breaches that confidence is unverified. The interplay with 'without prejudice save as to costs' communications is not covered.

**Waiver and loss of confidence.** Privilege depends on confidentiality. As a general principle, disclosure of privileged material to a third party who is under no duty of confidence, or on terms that allow the provider to use or disclose it, can destroy confidentiality and so the protection, and may be treated as waiver; collateral disclosure for a limited purpose can preserve it. No authority on this point was fetched in this session; the statement is a general principle and `unverified` until a source is read. The risk is higher with consumer tiers whose terms allow training on prompts or human review.

**In-house lawyers.** The upstream skill cites AM&S Europe Ltd v Commission (Case 155/79) and Akzo Nobel Chemicals Ltd v Commission (Case C-550/07 P) for the rule that in-house counsel communications are not covered by privilege in EU Commission competition investigations. Those cases were not fetched here and concern those proceedings. They say nothing about privilege in English proceedings. The domestic position of in-house lawyers acting as lawyers is a general-knowledge statement that this session did not verify: `unverified`. Treat the Akzo point as a risk only where an EU Commission competition investigation is in view.

**Personal data.** Personal data in a prompt is processing under the UK GDPR (art 4, definitions). A provider that processes on the firm's behalf is a processor, and the controller must use only processors providing sufficient guarantees (UK GDPR art 28(1), read; the contract content is in art 28(3), not reproduced here). International transfers: Chapter V as it now stands is framed by art 44A (general principles), art 45A (transfers approved by regulations), art 45B (the data protection test) and art 46 (appropriate safeguards); art 44 as such is omitted in the current text. The Information Commission and Data Protection Act 2018 layer, the DUAA 2025 amendments and any sectoral rules are for `uk-legal`. For EU data subjects or EU-regulated work the EU GDPR may also apply: not researched, unverified.

## The five assessment factors

Score each separately: CLEAN, CAUTION or CRITICAL, with one sentence quoting the fragment that drives the score.

**(a) Client identifiability.** Direct (company name, registration number, personal names, case reference, claim number, court file number) and mosaic: industry, town, dispute value and event date together may identify one client although no single element does. Mosaic test: would a local journalist with a search engine work out who this is?

**(b) Confidential and privileged material.** Everything learned in connection with giving legal advice, including facts that look neutral (that the client is seeking advice on a given matter is itself confidential). Classify the content: likely legal advice privilege (lawyer-client advice communications); likely litigation privilege (materials created for contemplated or live adversarial proceedings); without prejudice material (either side's); confidential but not privileged; public. Record the classification and the doubt; a lawyer decides.

**(c) Strategy and work product.** Planned pleas, assessment of the weakness of one's own position, settlement ceilings, negotiation tactics, witness-credibility notes, counsel's advice. The most dangerous category: disclosure harms even after pseudonymisation, because the value is in the reasoning.

**(d) Third-party personal data.** Witnesses, the other side, family members, the client's employees, special-category data. They chose no firm and accepted no terms; the lawful basis for putting their data in a cloud tool is usually the weakest link.

**(e) Where the prompt goes.** The provider's terms: is prompt content used for training; what retention applies and can it be switched off; does a human reviewer see it; where are the servers; what is the transfer basis (UK GDPR Chapter V); is there a data processing contract meeting art 28; free or business tier (terms can differ radically); does the provider keep logs or share with sub-processors. If the user does not know, assume the worst case and say so.

## Workflow

1. **Inventory.** Break the prompt into elements: who is named, which facts, figures and dates, which document fragments, whether it contains the lawyer's own reasoning, where it is going (tool and tier). No inventory, no assessment.
2. **Score** the five factors.
3. **Banded verdict**, mechanical:
   - any factor CRITICAL: STOP;
   - factor (c) CAUTION or above: STOP (redaction does not cure work product);
   - otherwise any CAUTION: CAUTION;
   - all CLEAN: SAFE.
4. **Disclosure impact** (CAUTION and STOP): two or three sentences on what happens if the content surfaces, towards the client (loss of confidence, harm to the matter, possible loss of privilege), the lawyer (regulatory and liability exposure, for example SRA para 6.3) and third parties (UK GDPR claims). Realistic, not alarmist.
5. **Redaction draft** (CAUTION only). Replace entities and values with `[CLIENT]`, `[COUNTERPARTY]`, `[PERSON-1]`, `[AMOUNT]`, `[DATE]`, `[PLACE]`, `[CASE-REF]`; delete fragments the purpose does not need (deletion is the cheapest redaction); then re-run the mosaic test on what remains. For STOP produce no draft: a redacted litigation strategy is still a litigation strategy.
6. **Alternatives** (STOP). Always show a way forward: a local environment under the firm's control; a model on the firm's own hardware; an abstract question about the rule rather than the matter; or doing the task without AI where the stakes demand it.
7. **Human gate.** Present the result and stop.

## Output format

One result block:
- the prompt's working name and purpose;
- the target tool and tier, or 'unknown: worst case assumed';
- the five-factor table with the driving fragment for each;
- the privilege classification from factor (b);
- the verdict: SAFE, CAUTION or STOP;
- the disclosure impact in two or three sentences;
- the recommendation: alternatives on STOP, the redacted draft on CAUTION, clear to send on SAFE;
- on CAUTION, the full redacted version marked as a draft for approval, with the post-redaction mosaic result;
- the closing line: 'The decision belongs to a human. This check has sent nothing.'

## Human gate

The output is a draft, not a decision. Nothing is sent until an authorised human has read the verdict, the factor table and, on CAUTION, the whole redacted draft line by line. The human approves, corrects or rejects; sending is always the human's own act, outside this skill. This covers redaction: an automatically inserted placeholder can miss context (`[AMOUNT]` inside a contract quotation where the amount is the question). A draft nobody read is worthless and must never be treated as already anonymised. SAFE passes through the gate too: the human sees the table and presses Enter personally.

## Appendix: Provisions checked on 2026-12-04 against CELEX 02024R1689-20260727

This file concerns English law and not the AI Act text, so no AI Act article is relied on here. The provisions and authorities actually read on 2026-12-04, each with its source and currency, are:

UK authorities read:
- SRA Code of Conduct for Solicitors, paras 6.3 to 6.5 (Confidentiality and disclosure): sra.org.uk, page fetched 2026-12-04; the page does not state a version date, so the version in force was not independently confirmed (unverified).
- UK GDPR (Regulation (EU) 2016/679 as it forms part of UK law), arts 4, 22A to 22D, 28, 35, 44A, 45A, 45B, 46: legislation.gov.uk (`eur/2016/679`), text valid 2026-09-30, extent E+W+S+N.I., no unapplied effects reported by the lookup; art 44 returned as omitted. Arts 22A to 22D are read as in force but are outside this file's analysis and belong to `uk-legal`.
- Three Rivers District Council v Bank of England (No 5) [2003] EWCA Civ 474 (3 April 2003): Find Case Law, read; no pinpoint paragraphs verified.
- Serious Fraud Office v Eurasian Natural Resources Corporation Ltd [2018] EWCA Civ 2006 (5 September 2018): Find Case Law, read at [64], [103], [144].
- Oceanbulk Shipping and Trading SA v TMT Asia Ltd [2010] UKSC 44 (27 October 2010): Find Case Law, read at [21] to [30].

Leads not fetched, unverified: Three Rivers (No 6) [2004] UKHL 48 (404 on Find Case Law; used only as quoted in ENRC); Waugh v British Railways Board [1980] AC 521; Rush and Tompkins v GLC [1989] AC 1280 (quoted in Oceanbulk at [23]); Ofulue v Bossert [2009] UKHL 16 (404 on Find Case Law; discussed in Oceanbulk at [27]); AM&S v Commission (155/79) and Akzo Nobel v Commission (C-550/07 P) (upstream leads); Bar Standards Board Handbook confidentiality rules; Law Society, SRA and judicial guidance on generative AI; the EU GDPR; authority for waiver by disclosure to an AI provider; the domestic position of in-house lawyers' privilege; WH Holding Ltd v E20 Stadium LLP [2018] EWCA Civ 2652 (confirmed to exist on Find Case Law only, not read for any proposition, not relied on).
