# Delivering sources

Loaded from `citation-audit/SKILL.md`. Every authority on the pull list must arrive in `<matter>/sources/` as a file before Round 1. The script never fetches from memory and never invents a source. Respect each source's reuse terms; where they forbid automated retrieval, the person downloads and the script matches.

## UK legal

Use the `uk-legal` fetcher, which reads `work/citations.json` and fills `sources/` and the manifest (titles, URLs, licence, extent, amendments not yet applied):

```bash
node skills/uk-legal/scripts/uk-sources.mjs fetch <matter> [--as-at YYYY-MM-DD] [--jurisdiction ew|s|ni]
```

- **legislation.gov.uk** (Open Government Licence v3.0): consolidated text of the named provision; `--as-at` fetches the version in force on a date, for a document written then.
- **Find Case Law** (The National Archives, Open Justice Licence): one judgment per neutral citation, by its URI. Reading and downloading judgments is free; programmatic bulk searching across the records is "computational analysis" and needs TNA's separate (free) licence. So the fetcher never searches, fetches only what the document cites, and stops at `--max-judgments` (default 40).
- **Everything else goes to `pull-list-manual.txt`**: law-report citations with no neutral citation, Scottish and Northern Irish judgments (not on Find Case Law), and anything Find Case Law does not hold. BAILII blocks automated clients; Westlaw and Lexis are subscriptions. The person downloads those into `sources/`.

## US legal

Westlaw bulk retrieval, as in the original Verity workflow: hand the person `pull-list.txt` (bare reporter cites, one per line) with the retrieval page linked beside it, then unpack the download into `sources/` and count-check. Westlaw returns whatever opinion occupies that volume and page, so a filename that does not match the cited case name is itself a Round 1 finding. CourtListener (via `web-researcher` legal search) is an alternative for opinions it holds; check its terms for bulk use.

## Academic

Resolve DOIs and references with `web-researcher` (`verify_citation`, `paper_fulltext`, `archive_source`), then save the full text of each source into `sources/`, named so the citation key's words appear in the filename (`doi-10-1038-s41586-020-2649-2.txt`). A paywalled source the person cannot supply stays RED as unverifiable: never substitute an abstract for the full text when checking a quotation.

## Web pages

Scrape each cited URL (`web-researcher scrape_page`, or the `browser` skill for script-rendered pages) and save the text; archive it (`archive_source`) so the audit can be reproduced after the page changes. Record the retrieval date in the manifest entry.

## Code and repositories

A citation of the form `path:line` at a revision: deliver `git show <rev>:<path>` into `sources/` with the revision in the filename. `diagrams-as-code` already gates code citations at a declared revision; use this audit for prose that quotes code or logs.

## Manifest fields

`work/manifest.json` → `entries[<citation key>]`:

| Field | Use |
|---|---|
| `file` | filename in `sources/` |
| `title` | the source's own title: Round 1 compares it with the cited name |
| `url`, `retrieved`, `licence` | provenance, shown in the report |
| `extent`, `extentWarning`, `unappliedEffects`, `currencyNote` | legislation flags (Round 1) |
| `note` | why a source could not be delivered |
