---
id: ADR-2226
title: Repair compaction transcripts so resume keeps the history
date: 2026-11-30
decision_status: accepted
implementation_status: partial
activation_status: live
supersedes: []
superseded_by: []
verified_commit: 1e192d592fb639bf6581c7c69d91d0dd6603a58d
verified_paths: [config/hooks/lib/transcript-repair.cjs, config/hooks/transcript-repair.cjs, config/entrypoint-unified.sh, config/registered-hooks.txt, services/agentbox-manifest/src/stacks.rs, tests/config/transcript-repair.test.mjs, services/agentbox-manifest/tests/golden/stacks.claude-core.settings.json, docs/reference/claude-context/runtime-files.md]
owner: operator
review_trigger: Claude Code fixes how a function-hook session.compact install persists replayed rows, or factrail repins past 0.1.3
repo: agentbox
evidence_class: source+test+runtime+deployment
acceptance_boundary: Activation witnessed read-only on 2026-12-02 in the running image sha256 6aae0777 (contents = main 0fd2b5c6c), observations in the Activation witness section and docs/estate-closeout/2026-12-02/activation.md. Not claimed - None. Source is not re-verified past verified_commit.
guard: [tests/config/transcript-repair.test.mjs]
---

# ADR-2226 — Repair compaction transcripts so resume keeps the history

## Activation witness — 2026-12-02

Observed read-only in the running image `sha256:6aae0777…` (contents = main `0fd2b5c6c`), container started 2026-12-01T10:07:09Z: The baked `transcript-repair.cjs` and its lib are byte-identical to `0fd2b5c6c`, all three hooks (Stop, SessionEnd, PostCompact) are registered, and PostCompact repairs ran on 2026-12-02 (`remaining=0 unpatchable=0`). Not claimed: None. `verified_commit` is unchanged; this is runtime evidence, not a source re-verification. Probe and verbatim output: [`docs/estate-closeout/2026-12-02/activation.md`](../estate-closeout/2026-12-02/activation.md).

## Context
- Resuming a session printed "Earlier messages in this session weren't loaded" in most sessions. It is not cosmetic: the resumed chain starts at an orphan, so the summary and every kept message ahead of it are dropped.
- Cause (Claude Code 2.1.332, measured on 319 transcripts): when a function hook (factrail, ADR-2121; earlier jev-compaction, ADR-2093) installs a compaction, Claude Code writes `compact_boundary` and replays the kept history as new rows with fresh uuids. Replayed `tool_result` rows keep the `parentUuid` and `sourceToolAssistantUUID` of the original assistant row, which now sits before the boundary. The loader flags the first such row as cut off.
- Native `/compact` writes `preservedSegment` and never shows the fault (87 of 87 clean). Every boundary without it did (189 of 189).
- factrail's own fallback (`builtin` on error, deadline, no-headroom) was never exercised: 567 of 567 logged decisions were `ok`. The fault is in successful installs, so that fallback cannot prevent it.

## Decision
- `config/hooks/transcript-repair.cjs` (library `lib/transcript-repair.cjs`) repairs a transcript in place. For each row whose parent is missing from its segment it finds the replayed copy of that parent (fingerprint of type, message id, content signature, timestamp; then the `tool_use_id` of the call; then the nearest earlier row, flagged `approx`) and rewrites the 36-character uuid.
- The patch is the same length, byte-level, never re-serialises JSON, touches only complete lines, and re-checks the old bytes before each write. Both UUIDs must have the canonical hexadecimal shape, not merely the right character count. Planned replacements are journalled and fsynced under `~/.claude/transcript-repair/undo/` before mutation; a journal failure leaves the transcript unchanged. `undo` checks the current bytes before reversing each entry, including intents made stale by a concurrent owner. It is idempotent and safe against a live session's appends (no rename, so no orphaned append handle).
- Registered for `PostCompact` (a detached worker, three passes over ~20 s, since the rows land asynchronously), `Stop` (a detached worker that acts only when a boundary was appended since the last pass, so a large transcript never holds a turn) and `SessionEnd` (inline), in the root settings and in every profile (`stacks.rs`). Boot runs `sweep --days 45` in the background. Off: `AGENTBOX_TRANSCRIPT_REPAIR=0`. The hook is silent on stdout and fails open.
- It is Node, not Rust, deliberately: factrail's Rust crate is a pinned upstream commit (rev, hash, lockfile), so a `factrail repair` subcommand needs a push to that repository first. Port it there when the pin next moves.
- Transcripts over 768 MB are skipped and reported by the hook and the boot sweep; `AGENTBOX_TRANSCRIPT_REPAIR_MAX_MB` raises the guard for a manual `repair` (run with a larger Node heap).

## Consequences
- Existing histories resume with their summary and kept messages intact once the boot sweep (or `sweep`) has run. A resume is repaired only if one of the passes has run first: a session killed before `PostCompact`'s worker finishes is caught at the next boot sweep or `SessionEnd`.
- Claude Code's own non-append rewrites could revert a patch; the next pass re-applies it.
- Not done, and needs an upstream change: a true "fall back to the native compactor" circuit breaker. factrail's switch is a global plugin-store key, not per session, and writing it from outside would race Claude Code's in-memory copy. The upstream fix (remap `parentUuid` when persisting a function-hook install, or write `preservedSegment`) makes this ADR redundant.

## Verification
- `node --test tests/config/transcript-repair.test.mjs`: 11 tests (stale parent, idempotence and undo, malformed replacement UUID rejection, unwritable-journal refusal, `tool_use_id` fallback, approx fallback, torn lines, native compaction clean, hook silence and off switch, detached Stop worker, Stop gate). Malformed-UUID and unwritable-journal fixtures were red before the safety guards and green afterwards. Security Invariants runs this suite.
- Real transcript copy resumed with `claude -p --resume` before and after repair: before, history began at "[Orphaned tool result removed due to conversation resume]"; after, at the genuine first user message. Leaf walk reached 63 of 554 rows before and 553 of 554 after.
- Estate sweep, 45 days: 318 transcripts repaired (316 by the sweep, 65,678 uuid patches; the two over the size guard, 1.0 GB and 0.9 GB, by a manual `repair`), 0 rows still cut off, a second pass clean. All but 3 parents resolved by fingerprint or `tool_use_id`; 3 used the nearest-row fallback.
- A 244 MB session with 20 boundaries, repaired mostly through `tool_use_id`, resumed from the true start of its last segment.
- Leaf-walk coverage after repair is 0.80 to 1.00. The rows off the chain are tool results whose parent carries their call and has another child, the shape parallel tool calls have natively (unrepaired native transcripts: 0.96 to 0.97). About three rows per low-coverage file do not fit that shape and are unexplained.
- Not yet verified: the registered hooks firing inside a rebuilt image.

## Scoped VNC-credential re-verification — 2026-12-03

The diff to `1e192d592` (ADR-2040 follow-on, including the finite-input mint fix) touches this record's governed paths as follows. `config/entrypoint-unified.sh` gains one block after the jupyter-lab token, gated on `ENABLE_DESKTOP`, that mints the VNC credential 0600 under `~/.local/share/vnc`; no other boot phase, order or variable changes. `tests/config/vnc-credential.test.sh` (12 checks), `tests/security/check-listeners.test.mjs` (15) and the role-isolation supervisor and secrets-delivery contracts pass. Only this change was re-verified; existing decision, implementation and activation claims are retained, not promoted.
