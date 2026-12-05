# Rounds: procedure and matcher behaviour

Loaded from `citation-audit/SKILL.md`. The script is `scripts/citation-audit.mjs`; its tests (`scripts/citation-audit.test.mjs`) pin each behaviour below.

## Round 0: intake

- `init` copies the document into the matter and converts it: `.docx` through pandoc to Markdown (footnotes survive as `[^n]` and are attributed), `.pdf` through pdftotext (a PDF without a text layer is refused: it needs OCR first), Markdown and text as-is.
- `extract --profile`:
  - `uk`: neutral citations (`[2015] UKSC 67`, `[2020] EWCA Civ 12`, `[2019] EWHC 1234 (Ch)`, Scottish and NI courts), law reports (`[2016] AC 1172`, `[2016] 1 WLR 1189`), and legislation (`section 2(1) of the X Act 1977`, `the X Act 1977, s 2`, `regulation 4 of the Y Regulations 1998`, `Article 28 UK GDPR`). A bare Act name with no provision is kept, so Round 1 still checks the Act exists.
  - `us`: reporter citations (`410 U.S. 113`, `F.3d`, `S. Ct.`, `F. Supp.`). The pull list is bare reporter cites, one per line: full Bluebook forms break bulk-retrieval parsers.
  - `generic`: DOIs and URLs (DOIs are extracted in every profile).
- Quotations: double-quoted, single-quoted (the usual UK form) and block quotes, six words or more. Shorter quotes are terms of art, not evidence.
- Attribution, in order: a footnote reference straight after the quote; the first citation after it in the same paragraph (cite-after-quote); `ibid`/`Id.` back to the last attributed authority; the last citation before it in the paragraph. Unattributed quotations are listed, not judged. Quotations of record documents (contracts, witness statements, exhibits) belong out of scope: say so in the report rather than flagging them.

`deliver` converts every file in `sources/`, maps a file to a citation when every word of the citation key appears in its name in any order (`uksc-2015-67.txt` carries `[2015] UKSC 67`), and lists what is still missing or unclaimed. Map anything else by editing `work/manifest.json` (`entries[key].file`, and `title` so Round 1 can compare names).

## Round 1: existence

For each citation: delivered or not; and whether the delivered source's own title carries the cited name (party-name token overlap ≥ 50 %, ignoring *Ltd*, *plc*, *Secretary of State* and the like). A mismatch means the authority at that citation is not the one named: RED, and the finding names both. Free signal to harvest here, listed with the row:

- legislation extent that excludes the jurisdiction the document is written for;
- amendments listed as not yet applied to the published text of that provision;
- prospective (not yet in force) or repealed provisions;
- table-of-authorities against body discrepancies: years, first pages, party names.

## Round 2: quotations

Matching, per quotation:

1. **Exact** after normalisation: smart quotes, dashes, soft hyphens, non-breaking spaces (shared normaliser from `deep-research`), plus words rejoined across a line-break hyphen and star-pagination markers (`*123`, `[*12]`) dropped. Case is preserved: a quote that changes case without a bracket is not verbatim.
2. **Segmented**: if the quotation carries ellipses or bracketed alterations, each segment of three or more words must appear in the source in order. Out of order is not a match.
3. **Fuzzy**: semi-global token alignment anchored on the quotation's rarest words. Similarity ≥ 0.97: *near-verbatim* (Tier 3). ≥ 0.75: *altered* (Tier 2) with the words the source has and the quote lacks, and any removed qualifier named. Adjust with `match --near` and `--altered`, and record why in the report scope.
4. **Corpus search** below 0.75: a match in another delivered source makes it *misattributed* (Tier 3, a proofing note). Nowhere: *not found* (Tier 1).

Pinpoints: a paragraph pinpoint (`at [45]`, `at para 45`) beyond the delivered judgment's last numbered paragraph is flagged (Tier 2). Page pinpoints are left to the person: page ranges are not reliable in converted text.

Present the Tier 1 and Tier 2 rows in batches of about five, with the source window and the quotation side by side. Record each ruling.

## Round 3: characterisations

`report --round 3` builds the queue from sentences with a signal (*held that*, *found that*, *see*, *see also*, *cf.*, *but see*, *applied in*, *distinguished in*) and at least one citation, weighted strong (held, decided, established), support (see) or weak (cf., contra). Court-year parentheticals are not characterisations.

Screen order:

1. **Headnote or summary screen**, where the source has one: no match against it earns the terminal label *no obvious match in the summary* and no further investigation. Diagnosis is a different job. Judgments on Find Case Law have no headnotes; skip to 2.
2. **Binary facts**: claimed disposition against the actual, pinpoint within range, party posture (claimant/defendant, appellant/respondent).
3. **Judgment queue**: everything that survives. One at a time, no recommendation: the source's own words, the text as filed, a one-line statement of the gap.

## Rulings and precedents

`rule <matter> <id> flag|research|pass --principle "…"` appends to `work/rulings.jsonl`; the next report shows the ruling beside its row. Before raising a new item, check whether a recorded principle already disposes of it; if it does, apply it and say which ruling you followed.

## Handoff

The final report must pass `report`'s own check (every row traces to a finding id; section counts equal the findings on disk). Then summarise: totals per tier, each RED row by authority, items marked for research, and any quotations left out of scope with the reason.
