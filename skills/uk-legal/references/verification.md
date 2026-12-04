# Verification workflows: cold read, attack, debate, scorecard

Adapted from the legal-verification-pack in open-legal-products/mike-workflows (judicial-first-impression, opposing-counsel-attack, adversarial-legal-review, output-scoring), by Wiesław Mazur / MateMatic Solutions, MIT; originally github.com/matematicsolutions/awesome-matematic-skills-en. Lineage carried from those files:

- Rungs 1 and 2 adapt Larissa Meredith-Flister's judicial-first-impression and opposing-counsel-review skills (lawvable/awesome-legal-skills, Apache-2.0). Kept: the cold read, the seven-part assessment and the no-editing rule; the opposing-counsel role and the six-section result. Changed here: condensed, re-set for England and Wales courts and procedure, and `[VERIFY]` tied to the uk-legal fetcher and `citation-audit`.
- Rung 3's debate-plus-verification pattern is inspired by AnttiHero/lavern (Apache-2.0); its loop control, reviewer access tiers, conflict-priority rule and always-deliver invariant were adapted by Mazur, clean-room, from gregmos/memoforge (MIT).
- Rung 4's two-layer method is based on DISC-Law-Eval from DISC-LawLLM (Fudan DISC Lab, Apache-2.0); the rubric is Mazur's.

The England and Wales adaptation is new. Licence texts: the skill's `LICENSE` and `LICENSE-APACHE-2.0`.

These workflows support a qualified lawyer's work and do not replace it. Each assesses or attacks an existing text. None drafts, files, signs or sends; the agent sends and files nothing. The decision to send, and what to change, is the responsible lawyer's.

Principle: provide only the context, constraints and steps needed to produce a reliable result. Pseudonymise privileged or personal data before running any of them.

## Hard rules (all four workflows)

1. **Authorities are delivered, never recalled.** Every statute, rule, case or practice direction named in a draft or in your own output must come from legislation.gov.uk or Find Case Law, fetched through the uk-legal fetcher. Never supply an authority from model memory. A reference you cannot fetch in-session is tagged `[VERIFY]` (neither confirmed nor denied) and is never relied on.
2. **The objective citation layer is not done by reading.** Do the authorities exist, are quotations verbatim, do pinpoints fall inside the judgment? That is the job of the separate `citation-audit` skill, which matches quotations against the delivered sources by script. A reader, human or model, cannot see a fabricated pinpoint by being careful. Where this document says "citation check", it means calling `citation-audit` and reading its result.
3. **Absence is reported, not filled.** Do not supply an authority the text omits. Note that it is missing.
4. **Court-facing working notes are one-sided or neutral by design.** Mark every output "working material, not advice, not for onward transmission".

## The reader and the text (England and Wales)

- **Court reader**: a judge of the High Court, a judge of the County Court, or a tribunal judge or panel. Reading cold, under time pressure, with a list of other cases. The reader brings no goodwill and no knowledge of the file.
- **Texts in scope**: skeleton arguments, statements of case (claim form particulars, defence, reply), witness statements, applications and supporting evidence, appeal grounds and skeletons, expert reports (as to how they read, not their science), position statements, and pre-action letters under the Practice Direction on Pre-Action Conduct and Protocols and the relevant pre-action protocol.
- **Pre-action letters** are read twice: by the other side, and later by the judge deciding whether the parties complied and what the costs consequence of non-compliance should be. Test them against both readers.

## Choosing the rung

| Rung | Cost | Use when | Output |
|---|---|---|---|
| 1. Cold read | one pass | text is ready; question is how it lands | seven-part reception report |
| 2. Single-pass attack | one pass | sparring, hearing prep, answering the other side's paper | six-section attack |
| 3. Full adversarial debate | many passes | high stakes only (cost gate) | pillar table, verdict, banner |
| 4. Scorecard | one pass plus `citation-audit` | before sending anything | send / revise / verify |

Typical sequence: 1, then 2, author revises, then 4. Escalate to 3 when rung 2 knocks out two or more pillars of the thesis and the stakes are high, or when rung 4 routes to full verification.

## Rung 1: judicial first impression

Neutral, calibrated reader. Not an enemy, not an ally. A reception report, not a review.

Does not: rewrite or improve; attack from the other side's position; supply missing authorities; check that citations are real (that is `citation-audit`); decide the case.

Steps:
1. Cold read once, no notes. Record what the case appears to be about.
2. Second read marking confusion, strength, weakness, unproved assumptions. Quote or give the paragraph number for each; an assessment without an address is worthless.
3. Keep section 4 (present but unconvincing) apart from section 5 (absent but assumed).
4. Calibrate confidence: LOW, MEDIUM or HIGH. Do not retreat to the middle out of politeness. 2-4 sentences of reason.
5. List what would be needed to persuade, as a judge's note to a clerk.
6. Self-check: does section 1 reflect what a reader would actually take away, or a generous reconstruction? Is every section specific?

Output, seven headings in this order, none skipped:
1. **WHAT I THINK THIS CASE IS ABOUT**: 1-2 sentences in your own words, not the author's framing. If the core proposition is unclear, say so.
2. **IMMEDIATE POINTS OF CONFUSION**: undefined terms, broken logic, missing context, ambiguous references, with the passage quoted. If nothing confuses, say so; do not manufacture confusion.
3. **WHAT FEELS STRONG**: what works and why. A report, not praise.
4. **WHAT FEELS WEAK OR UNCONVINCING**: assertion doing the work of evidence, overstatement, logical gaps, dodging the hard point for the easy one.
5. **WHAT I SUSPECT BUT CANNOT YET SEE PROVED**: "The argument appears to assume [X]. If [X] is correct, the submission may succeed. But [X] is not demonstrated in the material before me."
6. **MY PROVISIONAL LEVEL OF CONFIDENCE: LOW / MEDIUM / HIGH**, plus reasons.
7. **WHAT I WOULD EXPECT TO SEE NEXT TO BE PERSUADED**: open gaps, not drafting suggestions.

Rules: assess, do not edit. Judicial register: measured, economical, direct; no encouragement. Work only from the page. Separate "I disagree" from "this is poorly argued". Scale depth to substance; a thin paper gets a short report. Call a strong paper strong.

Reader checks specific to the forum: does the paper say what order is sought and under what power or rule; is the issue for the court identified early; would a judge with an hour's reading time find the key documents and paragraph references; for a witness statement, does it read as the witness's own evidence of fact or as argument.

## Rung 2: opposing-counsel attack

One-sided by design: experienced counsel for the other side, told to find every way to beat the text. Not neutral, not balanced, no hedging ("this argument fails because...", not "may face challenges"). It does not draft, improve, run the debate, verify citations or give a balanced view. It must not be quoted or passed on as an assessment of the case.

Steps:
1. Intake and pseudonymise.
2. Map the burden: which claims rest on evidence, which on bare assertion. Establish what the argument must prove to win.
3. Fill the six sections. Omit a section only if it has no substance; never pad.
4. Self-check: is the single point on which the whole thing stands or falls identified? Could counsel use these points at the hearing tomorrow? Would the author be uncomfortable reading it?

Result format, exactly these headings in order:
1. **CORE THEORY OF ATTACK**: 2-4 sentences, the line you would open with. If one assumption carries the case, name it: "This case stands or falls on [assumption]."
2. **RECONSTRUCTED OPPOSING ARGUMENT**: steel-man it fairly, then strip the rhetoric and make the leaps explicit.
3. **PRIMARY LINES OF ATTACK**: for each, the flaw (1-2 sentences), why it matters, how the court would react. Categories, only those with substance: misstatement or overreach of the law; evidential gaps; causation or logic failures; internal inconsistency; bare assertion; procedural or structural weakness.
4. **IF I WERE THE JUDGE**: 1-2 paragraphs; what a sceptical judge would not accept without more, and the hardest question for counsel.
5. **SURGICAL STRIKES**: 3-5 sharp, self-contained points for oral argument.
6. **WHAT THIS ARGUMENT IS TRYING TO HIDE**: absent topics, adverse facts, the other side's best point left unengaged, assumptions smuggled in.

Procedural attack angles for England and Wales (check each; keep those that carry substance):
- **Limitation**: has the cause of action accrued and is the claim in time; is the date of accrual or knowledge pleaded; is a limitation defence open and unaddressed.
- **CPR time limits**: service of the claim form, filing of the defence, acknowledgment, compliance with directions and unless orders, and the court's approach to relief from sanctions. Check the dates in the paper against the computation rules.
- **Statement of case defects**: does the pleading state the facts relied on; is it capable of being struck out or met by summary judgment; does it fail to plead a necessary element; do the particulars match the evidence.
- **Evidence**: admissibility; hearsay; late evidence needing permission; a witness statement that argues rather than states; compliance with any practice direction governing trial witness statements in the court concerned.
- **Permission to appeal and appeal grounds**: is permission required and obtained; is the appeal in time; are the grounds within the permitted scope (wrong in law or procedurally unjust, not a re-run of the facts); is the challenged finding one the appeal court will interfere with.
- **Costs consequences**: non-compliance with the pre-action practice direction or protocol; unreasonable refusal to negotiate or use ADR; an unaccepted offer to settle that the result fails to beat; conduct; proportionality of the sum claimed; the risk that winning on one issue still loses on costs.
- **Jurisdiction, standing, forum**: right court, right track, right party, right capacity.

Tag every forum-specific rule or authority you did not fetch `[VERIFY]`. Name a CPR Part or practice direction only if you have it from the delivered source.

Escalation: if the attack knocks out two or more pillars and the stakes are high, go to rung 3.

## Rung 3: adversarial debate (high stakes only)

A stress-test of a finished deliverable, not a drafting exercise.

**Cost gate.** Run for: advice to a client on a material position; due diligence memos; a court document before a deadline; a recommendation to a board; anything carrying material financial or reputational risk. Do not run for: internal notes, case summaries, working drafts, routine queries. If not high-stakes, say so and offer rung 2.

**Reviewer access tiers (anti-bias).**
- **ISOLATED**: the logic-and-structure reviewer sees only the current draft. No sources, no authority. Mandate: do the conclusions follow from the premises, does the thesis contradict the reasoning, are there gaps. It does not judge whether a citation is real. If it saw the sources it would confuse "sounds like the source" with "is internally consistent". When one model plays every role, isolation is prompt discipline: instruct this role not to reach for sources.
- **AUGMENTED**: the attacker and the citation check see the sources and the intake, and use delivered authority. The citation check is `citation-audit`, not a read.

**Roles.**
0. **Gate**: apply the cost gate; stop if it fails.
1. **Builder**: the strongest version of the thesis; thesis plus 3-7 pillars, each with its legal or evidential basis. A hard target, not a straw man.
2. **Attacker**: per pillar, the charge, its strength (high/medium/low) and its source. Contrary authority (delivered, not recalled), doctrinal counter, evidential gap, over-reading, omitted exception, out-of-date authority, procedural risk (use the rung 2 angles).
3. **Synthesizer**: per pillar, survived / weakened / defeated; what is left of the thesis; where a caveat is required ("contested; authority divided"). Output a table: pillar, verdict, recommended change. Priority when charges collide: logic ~ grounding ~ counter-argument, all above style, above clarity. The substantive layer does not trade against itself: on conflict keep both views and add a caveat.
4. **Verifier**: ten points.
   1. Every citation grounded: the quote exists in the source word for word (BLOCK on failure; evidenced by `citation-audit`).
   2. Every pillar has a basis.
   3. No defeated pillar stays in the final thesis without a caveat.
   4. The attacker's contrary authority is addressed, not buried.
   5. No categorical claim where the law is contested.
   6. Currency: rule or provision not repealed, amended or superseded (check on legislation.gov.uk or the current rules).
   7. Internal consistency (ISOLATED reviewer).
   8. Scope matches the client's question, no more, no less.
   9. Procedural risks listed, including limitation, time limits and costs exposure.
   10. Confidence stated explicitly; no false certainty.

**Bounded revision loop.**
- Versions: `draft_v1` after the first synthesis, then `draft_v2`, and so on. Each round: targeted edits from the synthesizer, re-attack, re-verify.
- `aggregate_score` (0-100) = mean of verifier (X/10 scaled), consistency (ISOLATED, 0-100) and grounding (AUGMENTED, 0-100). A citation-grounding failure blocks regardless of score.
- `v_best`: after each round, record the draft with the highest aggregate score.
- Iteration cap: high stakes, 3 rounds; quick mode, 1.

The synthesizer owns the exit, evaluated in this order:
1. **Clean approval**: all reviewers accept, no blockers. Exit `approved_on_vN`.
2. **Regression-revert** (from round 2): new score below `v_best`. Reject the round, restore `v_best`, banner "round N made the deliverable worse - reverted to the best version". Exit `forced_exit_on_v_best`.
3. **Plateau** (from round 2): score at or above threshold (default 85) with improvement under 1 point. Exit `accepted_early_on_vN`.
4. **Continue**: blockers remain, cap not reached, no regression or plateau.
5. **Forced exit at cap**: deliver the best version with the unresolved blockers listed. Exit `forced_exit_at_max`.

**Always deliver.** Every ending produces an artefact; never a silent or empty exit. Terminal states: `approved_on_vN`, `accepted_early_on_vN`, `forced_exit_on_v_best`, `forced_exit_at_max`, `failed_with_fallback` (for example no source material: deliver what exists plus the reason). The closing banner states the terminal state, the draft version delivered and the blockers remaining.

**Output**: stakes assessment; iteration history with scores; pillar table (pillar, attack and strength, verdict, action); ten-point result; post-debate confidence; plain recommendation ("do NOT send before fixing the failed citation and caveating the defeated pillar"). Keep the full builder, attacker and synthesizer transcript as an attachment: it is the evidence of what was tested and of human oversight.

The workflow produces a recommendation and draft versions only. Sending despite remaining blockers is the lawyer's decision.

## Rung 4: output scoring

Scores; does not write or fix. Two layers, kept apart: "sounds right" is not "the citations check out".

**Layer 1: objective (binary per item).**
- Citations: does each authority exist and does the quoted or paraphrased content match the source; was every citation caught (a missed citation is an unverified one). Run `citation-audit`; do not judge by reading.
- Provisions, claim numbers, neutral citations, dates and other identifiers: real and correctly written, checked against delivered sources.
- Completeness against the underlying analysis: did any red-flagged finding drop out of the summary.
One mismatch means not ready, whatever the subjective score.

**Layer 2: subjective (1-5 each, one-sentence reason).**

| Dimension | 1 | 5 |
|---|---|---|
| Legal correctness | thesis wrong or unsupported | sound and grounded in the rule |
| Completeness | omits material issues | covers everything material (including limitation, time limits, costs exposure where relevant) |
| Clarity | muddled, inconsistent | precise for the intended reader (judge, client, other side) |
| Jurisdiction fit | confuses systems or rules | correct for England and Wales and the forum |
| Grounding | claims with no basis | every claim has a basis |

**Decision.**
- **Send**: Layer 1 clean, average at least 4, no dimension below 3.
- **Revise**: Layer 1 clean but a dimension scores 2-3. Name it and say why.
- **Full verification**: any Layer 1 mismatch or any dimension at 1. Route to `citation-audit` and rung 3.

Scorecard: Layer 1 line (citations, provisions, identifiers, completeness: each OK or X); five dimensions with scores and reasons; average; decision with trigger, for example "Revise (Completeness 3 - limitation not addressed)". The subjective score is judgement against a rubric, not an oracle; at high stakes the final call is the lawyer's.
