# Contract review method

Loaded from `uk-legal/SKILL.md`. The method behind every contract review, in two modes: **checklist** (the built-in checklists in [review-checklists.md](review-checklists.md)) and **playbook** (the firm's or client's own negotiating positions). Adapted from Mike's playbook reviewer and the mike-workflows review skills (Open Legal Products, MIT).

This supports a qualified lawyer's review; it does not replace it. Nothing is sent to a counterparty by the agent.

## Before reviewing

1. **Who do we act for?** If the user has not said, ask. Every finding is written from that party's side; issues adverse only to the other side are left out unless they also create risk for ours.
2. **What kind of contract and relationship?** Business-to-business or with a consumer (the Consumer Rights Act 2015 regime replaces much of the Unfair Contract Terms Act 1977 for consumer contracts); employment; land.
3. **Governing law and jurisdiction clause.** If it is not England and Wales, say so at the top and limit the review to what does not depend on the governing law.
4. **Scope and posture** (playbook mode): full review or issues only; strict or permissive.
5. **Size.** If the contract or playbook is too long to review in one pass, say so and split by schedule or topic. Never silently truncate.

## Checklist mode

One Markdown table with exactly these columns, one row per material issue, and a final row **Overall Risk Rating**:

| Issue | Summary | Recommended Change |
|---|---|---|

- Start each Summary with a rating: **Low** standard or minimal concern; **Medium** manageable negotiation point; **High** material legal, commercial, operational or enforceability concern needing negotiation; **Critical** may block signing unless resolved. Include clause references.
- Recommended Change is drafted from our party's side, as clause language where possible.
- Also flag drafting errors that affect our party: inconsistent defined terms or entity names, broken cross-references, numbering, duplicated provisions, missing schedules, internal contradictions.
- Keep prose outside the table short.

## Playbook mode

### The playbook

A playbook is a set of rules, optionally grouped by topic. Firm-wide guidance is written as a rule too. Each rule has:

```yaml
- id: topic-1-rule-1
  concept: "Limitation of liability: overall cap"      # what to find
  scope: clause | agreement                             # where it lives
  required: true                                        # missing → missing_required
  standard: "Cap at 100% of annual fees"                # what we want
  fallbacks: ["Cap at 150% of annual fees", "…"]        # what we can live with, in order
  unacceptable: ["Uncapped supplier liability", "…"]    # what we must not accept
  samples: [{ kind: preferred|verbatim|accepted|unacceptable|illustrative, text: "…" }]
  conditions: "Only where the supplier processes personal data"
  guidance: "Reviewer notes"
  escalation: "Refer to the partner if the cap is below 100%"
  source: "Firm NDA guide, §4.2, table row 3"          # required for a compiled rule
```

**Compiling a firm's guide** (Word or PDF) into a playbook: read the headings, paragraphs and table cells, then write rules in this shape. **Every compiled rule must cite at least one real paragraph or table cell of the guide**; a rule that cannot be tied back to its source is not created, because it cannot be audited. Show the compiled rules to the user for correction before the first review. A hand-written rule carries no source and is marked as such.

Freeze the playbook used for each review (save the YAML beside the findings), so later edits to the playbook do not change what a past review was measured against.

### The review

- Apply **unacceptable** positions first.
- **Strict** posture: a clause that only meets a fallback still needs review. **Permissive**: a fallback may be acceptable, but say which fallback applied.
- Statuses, exactly one per rule:

| Status | When |
|---|---|
| `acceptable` | meets the standard (or, permissive, a named fallback) |
| `needs_review` | meets only a fallback (strict), or is unclear |
| `unacceptable` | hits an unacceptable position |
| `missing_required` | a required concept is absent |
| `not_applicable` | an optional concept is absent, or a condition is not met |
| `outside_scope` | the rule does not apply to this kind of contract |

- **Quote exact contract text** so it can be found in the document: no paraphrase, no tidying.
- `suggestedText` is a complete replacement for the quote; for `missing_required` it is the complete clause to insert, and `insertAfter` holds the exact final words (up to 200 characters) of the clause it should follow, or is left empty.
- No suggested edit for `acceptable`, `not_applicable` or `outside_scope`.
- Do not invent contract language or findings.
- **Issues-only** scope reports only `unacceptable`, `missing_required` and `needs_review`, and summarises the issues; it never lists what passed.
- Where the playbook refers to a supplementary document (a data protection policy, a clause bank), read it before deciding the rule it governs, and only the ones a rule needs.

Output JSON, then render it for the user as a table grouped by status with the suggested language as a redline:

```json
{"summary": "", "findings": [{"topicId": "topic-1", "ruleId": "topic-1-rule-1", "ruleName": "", "status": "needs_review", "quote": "", "location": "clause 12.1", "analysis": "", "suggestedText": "", "insertAfter": ""}]}
```

### The gate

Before showing a playbook review to the user, hold it to the contract:

```bash
node skills/uk-legal/scripts/review-findings.mjs <contract> <findings.json> --scope full|issues
```

It fails on any quote or `insertAfter` that is not verbatim contract text, an unknown status, a suggested edit on a finding that must not carry one, or a non-issue in an issues-only review. Fix the findings, not the check.

## Redlines

To return suggested language as tracked changes in the client's Word document, hand the findings to Claude Code's Anthropic `docx` skill (tracked changes, comments) where the harness offers it; it is not an estate skill and Codex does not have it, so otherwise deliver the redline table for the lawyer to apply. If the document has changed since the review read it, re-run the review against the new version before applying anything.

## Authorities in a review

Name a statute or case in a finding only after confirming it with the lookup tool ([authorities.md](authorities.md)). A finding that rests on a provision should cite it precisely (section and subsection) and say if the provision does not extend to the contract's jurisdiction or has amendments not yet in force.
