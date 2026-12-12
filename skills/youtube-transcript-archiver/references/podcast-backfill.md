# Podcast backfill workflow (`podcast-bulk-ingest` binary)

Reference for the `youtube-transcript-archiver` skill: the one-off backfill of a YouTube podcast series into structured markdown files
with extracted source tables. Produces the raw material that the weekly
`podcast-knowledge-ingest` skill processes into ontology entries. Backfill only
downloads and enriches; domain bootstrapping of the ontology is not part of it.

Implemented as the `podcast-bulk-ingest` Rust binary — one of three binaries
in [`services/podcast-ingest`](../../../services/podcast-ingest) (crate
`podcast-ingest`, module `bulk::*`), porting the retired `bulk_ingest.py`.
CLI flags mirror the original `argparse` definition exactly; on-disk file
formats (`.ingest-state.json`, `.enrichment/*.json`, the markdown transcript
shape) are unchanged.

## What it does

1. **Download**: Fetches all episodes in a date window from a YouTube channel
   via yt-dlp. One markdown file per episode: title, date, duration, link,
   show notes, extracted links, full auto-generated transcript.

2. **Source extraction**: Regex NLP pass over each transcript to find named
   publications, research firms, company announcements, quotes, and social
   posts. Outputs per-episode JSON to `.enrichment/`.

3. **Enrichment**: Resolves source URLs via Perplexity search. Downloads
   significant reports/papers to `assets/`. Inserts `## Sources Mentioned`
   tables into each markdown file.

4. **Marking**: Sets `ingest-status:: downloaded` on line 1 of each file,
   signalling to the weekly skill that this file exists but has not been
   processed for ontology integration.

## Usage

```bash
podcast-bulk-ingest <channel> [options]
```

### Arguments

| Arg | Default | Description |
|-----|---------|-------------|
| `channel` | required | YouTube channel URL, @handle, or playlist URL |
| `--months` | 6 | Months of history to download |
| `--output-dir` | `./transcripts` | Output directory |
| `--date-start` | computed | Override start date (YYYYMMDD) |
| `--date-end` | computed | Override end date (YYYYMMDD) |
| `--enrich` | flag | Run source extraction + URL resolution |
| `--assets` | flag | Download referenced reports/papers |
| `--max-episodes` | unlimited | Cap number of episodes to download |
| `--old-streak` | 15 | Consecutive old episodes before early exit |

### Examples

```bash
# Backfill 9 months of AI Daily Brief with enrichment
podcast-bulk-ingest @TheAIDailyBrief --months 9 --output-dir "$VAULT_TRANSCRIPTS" --enrich --assets

# Just transcripts for a different podcast, last 3 months
podcast-bulk-ingest @lexfridman --months 3 --output-dir lexfridman

# Specific date window
podcast-bulk-ingest @TheAIDailyBrief --date-start 20251118 --date-end 20260818 --enrich
```

## Output structure

```
output-dir/
├── episode-title-slug.md          # ingest-status:: downloaded on line 1
├── assets/
│   ├── report-name.pdf
│   └── blog-post.html
├── .enrichment/
│   ├── episode-slug.json          # per-episode extracted sources
│   ├── all_sources.json           # flat list for dedup
│   ├── unique_sources.json        # deduplicated source index
│   ├── resolved_urls.json         # Perplexity-resolved URLs
│   └── extraction_summary.json   # stats
└── .ingest-state.json             # video ID → status map
```

## Markdown format

```markdown
ingest-status:: downloaded
# Episode Title

- **Date**: 2026-08-18
- **Duration**: 29:13
- **YouTube**: https://www.youtube.com/watch?v=xxxxx

## Show Notes
...

## Links
...

## Sources Mentioned

| Source | Type | Context | URL |
|--------|------|---------|-----|
...

## Transcript
...
```

## Relationship to other skills

- **podcast-bulk-ingest** (this workflow): One-off historical backfill. Produces
  markdown files marked `ingest-status:: downloaded`.
- **podcast-knowledge-ingest** (weekly cron): Processes files marked `downloaded`,
  extracts assertions, integrates into ontology, marks files `processed`.
- **youtube-transcript-archiver** (the skill this file belongs to): Interactive
  agent-triggered variant. Same download logic, different orchestration.

## Design decisions

- **`--dump-json` over `--print`**: YouTube descriptions contain newlines that
  corrupt line-based metadata extraction. JSON output is reliable.
- **SRT subtitle cleanup**: Strip timestamps, sequence numbers, HTML tags,
  deduplicate consecutive identical lines.
- **Streak-based early exit**: Flat playlist API returns no date ordering.
  15 consecutive old episodes triggers stop (configurable via `--old-streak`).
- **State file**: `.ingest-state.json` tracks video IDs independently of
  markdown files, enabling fast delta detection on re-runs.
- **Ingest-status marker**: Line 1 of each markdown. Values: `downloaded`
  (bulk ingest done), `pending` (weekly ingest queued), `processed:DATE:N`
  (N assertions extracted on DATE), `skipped` (no extractable assertions).

## Prerequisites

- `podcast-bulk-ingest` (services/podcast-ingest) and `yt-dlp` resolvable on
  PATH — the binary shells out to the `yt-dlp` console script directly (no
  Python interpreter or `PYTHONPATH` involved on this binary's side any more)
- For enrichment: Perplexity MCP tools (`perplexity_search`)
- For asset downloads: `curl` or `wget`
