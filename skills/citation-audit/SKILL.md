---
name: citation-audit
description: "Audits the citations in a finished document someone else wrote (a brief, skeleton argument, advice, report, paper or AI draft) against the sources themselves: does each authority exist, is each quotation verbatim, does each pinpoint fall inside the source, is each characterisation fair. Sources are delivered to disk and quotations matched by script, never checked from model memory; a person rules only on the exception queue, round by round. Use before signing, filing, publishing or relying on any document whose citations have not been mechanically verified, or when asked to check for hallucinated cases or quotes. Not for writing your own cited brief (deep-research), checking that a reference exists (web-researcher verify_citation) or UK legal review generally (uk-legal)."
license: MIT
compatibility: "Claude Code and Codex. Node >= 18; pandoc and pdftotext (both baked) convert .docx and .pdf. The matcher shares its text normaliser with deep-research/scripts/research-gates.mjs."
section: Legal and Document Verification
metadata:
  upstream: "https://github.com/open-legal-products/mike-workflows/tree/main/assistant-workflows/verity-the-hallucination-audit"
  upstream_author: "Lee Czocher (Verity: the Hallucination Audit, MIT)"
  adaptation: "Domain-neutral port with an executable matcher; the Westlaw retrieval step generalised to any delivered source set."
related_skills:
  - uk-legal
  - deep-research
  - web-researcher
  - prose-sanitiser
triggers:
  - hallucination audit
  - check the citations
  - fabricated cases
  - verify quotations
  - cite check
---

# Citation audit

Check a document's citations against the sources: existence, quotation, pinpoint, characterisation. Not style, voice or argument. Adapted from Lee Czocher's *Verity: the Hallucination Audit* (mike-workflows, MIT), generalised beyond US filings and given an executable matcher.

⛔ **Ground truth is delivered, not remembered.** Never confirm a citation or a quotation from model knowledge: that is the failure this audit exists to catch. Deliver the sources to disk, match by script (exact, then normalised, then fuzzy), and spend judgment only on the exceptions.

It is a discipline, not a delegation: the pipeline narrows and organises; the person who signs resolves. It does not replace reading the authorities relied on.

## The tool

```bash
CA="node skills/citation-audit/scripts/citation-audit.mjs"   # /opt/agentbox/skills/... in the image
$CA init    <matter> --document <file.docx|pdf|md|txt>
$CA extract <matter> --profile uk|us|generic   # citations + quotations → work/, pull-list.txt
#   …deliver sources into <matter>/sources/ (see references/source-delivery.md)…
$CA deliver <matter>                           # convert, map, count-check against the pull list
$CA match   <matter>                           # Round 1 + Round 2 findings → work/findings.json
$CA rule    <matter> <id> flag|research|pass --principle "…"
$CA report  <matter> --round 1|2|3 [--scope <label>]
```

`<matter>` holds `document.*`, `sources/`, `work/` (JSON state the reader never opens) and the deliverable `audit-r<N>-<scope>-v<k>.md`, the only file they need. Exit 1 from `deliver` or `match` means findings, not failure.

## Rounds

Strictly sequential, ordered by cost: name checks are nearly free and catch the worst errors before a single quotation is matched against an authority that does not exist. Detail and edge cases: [references/rounds.md](references/rounds.md).

0. **Intake.** `init`, `extract`. Citations come from body *and* footnotes (body-only cites are the classic gap). Hand over `pull-list.txt`: bare keys, one per line. Deliver the sources, then `deliver`: **every requested authority must be accounted for** before Round 1. A silent retrieval miss surfaces here, not in Round 2.
1. **Existence.** `match`, then `report --round 1`. The delivered source's own title against the cited name: a mismatch is itself the finding. Undelivered authorities are RED until supplied. Legislation also carries extent and amendments not yet applied to the published text.
2. **Quotations.** `report --round 2`. Each quotation is matched against its attributed source after normalising quotes, dashes, line-break hyphens and star pagination. Ellipses and brackets are honoured as marked alterations, matched in order. ⚠ A low score triggers a search of the whole delivered corpus before anything is flagged: a real quote under the wrong authority is a proofing note, and keeping that apart keeps the red rows credible. Tiers: **1** not found anywhere or source missing; **2** unmarked alteration (removed qualifiers such as *not*, *only*, *ordinarily*, *may* are named); **3** proofing noise or misattribution. Pinpoints beyond the source's last paragraph are flagged here.
3. **Characterisations.** `report --round 3` assembles the queue: each *held that / see / cf.* sentence with its authority. Screen binary facts first (disposition, pinpoint in range, party posture), then the judgment queue.

⛔ **No recommendations in the judgment queue.** One item at a time: the source's own words, the text as filed, a terse statement of the gap. Rulings are `flag`, `research` or `pass`; there is no grey option, because the queue *is* the grey zone. `rule` records each ruling with the principle stated; consult `work/rulings.jsonl` before escalating a later item, and never ask the same pattern twice. Severity scales with the signal: *held that* claims more than *cf.*

Bring the script's exceptions to the person in batches of about five.

## Gates

A round closes only when its report has been regenerated **and** the person has approved going on. Do not start next-round work, even cheap extraction, before the gate clears, even if the round found nothing: each round's output is the next round's input. If told to run straight through, confirm once and skip the stops; the per-round report versions are not waivable.

## Deliverable

`report` regenerates the document from `work/` every time, **never from chat recall**, writes a new versioned file (never overwrites), sorts rows by severity (RED, AMBER, pass) and refuses to write if any row fails to trace to a working-file entry or a section count disagrees with the state on disk. The chat record and the on-disk record are parallel checkpoint trails; either should survive the loss of the other.

After Round 3, present the final report with a compact findings summary: counts per tier, the RED rows by name, and what remains marked for research.

## Out of scope

Style, voice and argument; replacement-authority research; whether the law cited is good law beyond what the delivered source shows. For UK documents, `uk-legal` delivers the sources and owns the substantive review; for argument-level stress tests use its verification workflows.

## References

- [references/rounds.md](references/rounds.md): per-round procedure, matcher behaviour, thresholds, edge cases.
- [references/source-delivery.md](references/source-delivery.md): how to deliver sources by domain (UK legal, US legal, academic, web, code) and their reuse terms.
