#!/bin/sh
# check-no-v1-forum-endpoints.sh — Invariant: nothing live points at the retired
# v1 DreamLab forum workers.
#
# dreamlab-ai.com/community moved to the v2 workers (dreamlab-*-v2.solitary-paper-764d)
# in November 2026. The v1 relay stayed up for switch-back and kept answering
# "accepted" to writes, so a consumer still aimed at it looked healthy while
# nothing it posted reached a forum member (JunkieJarvis, the poker seats and the
# operator gateway all ran that way until 2026-12-01). This gate rejects the v1
# hostnames in live code, config and current docs.
#
# A v1 host is the bare worker name followed directly by ".solitary-paper-764d";
# the v2 names carry "-v2" before that suffix, so they never match.
#
# Exempt, because they are historical records that must keep quoting the old hosts:
#   docs/archive/                         — the frozen pre-consolidation corpus
#   docs/adr/                             — the immutable decision ledger
#   docs/dream-cycle/FORUM-SUGGESTIONS.md — generated log of past forum suggestions
#   scripts/experiments/                  — dated experiment harnesses (they read
#                                           FORUM_RELAY_URL first)
# Git-ignored data (including build checkouts, backups and private config) is
# not a live source input. Tracked files and non-ignored new source are checked.
set -eu

ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)"

status=0
raw="$(cd "$ROOT" && git grep --untracked --exclude-standard -n -I -E \
  'dreamlab-(nostr-relay|auth-api|pod-api|search-api|link-preview)\.solitary-paper-764d' \
  -- '*.js' '*.mjs' '*.cjs' '*.ts' '*.sh' '*.toml' '*.json' '*.md' '*.yaml' '*.yml' '*.nix' '*.rs' '*.py' '.env.example' \
  2>/dev/null)" || status=$?
if [ "$status" -gt 1 ]; then
  echo "FAIL (check-no-v1-forum-endpoints): Git source enumeration failed; run from a valid checkout" >&2
  exit 2
fi
matches="$(printf '%s' "$raw" | sed 's#^#./#' \
  | grep -v '^\./docs/archive/' \
  | grep -v '^\./docs/adr/' \
  | grep -v '^\./docs/dream-cycle/FORUM-SUGGESTIONS\.md:' \
  | grep -v '^\./scripts/experiments/' \
  | grep -v '^\./scripts/ci/check-no-v1-forum-endpoints\.sh:' \
  | grep -v '^\./\.claude/worktrees/' || true)"

count="$(printf '%s' "$matches" | grep -c . || true)"
count="${count:-0}"

if [ "$count" -ne 0 ]; then
  echo "FAIL (check-no-v1-forum-endpoints): $count reference(s) to a retired v1 forum worker." >&2
  printf '%s\n' "$matches" >&2
  echo "" >&2
  echo "  Use the v2 workers: wss://dreamlab-nostr-relay-v2.solitary-paper-764d.workers.dev," >&2
  echo "  https://dreamlab-{auth-api,pod-api,search-api,link-preview}-v2.solitary-paper-764d.workers.dev." >&2
  echo "  Prefer reading the relay from config (NOSTR_RELAYS / FORUM_RELAY_URL) over a literal." >&2
  exit 1
fi

echo "PASS (check-no-v1-forum-endpoints): no v1 forum worker hosts in live code, config or docs"
