# Workspace — Claude Code notes

@AGENTS.md

## Model roles and the advisor

Sonnet leads on high effort, an Opus advisor is on call, and search fans out to the Haiku `Explore` agent (`[claude_code]` in `agentbox.toml`, ADR-2134). Consult the advisor at three points:

- before locking a plan that spans several files, a schema or wire contract, auth or identity;
- when the same test or compiler error fails twice, before a third attempt;
- before declaring a task done or staging a commit, over the full diff.

Skip it for routine reads, searches and single-file edits. When your own evidence contradicts the advice, say so instead of following it. The advisor is the same model family, not the independent audit: visioncraft's evidence auditor stays cross-vendor. Pick each subagent's model per call (`model` on the Agent tool): Haiku for lookup, Sonnet for implementation, Opus only for design or review.

## Shell calls the harness refuses

A refused call never ran: the result has no `Exit code` line and names the refusal. It is refused for its form, so rewording the same command is refused again (2026-12-04, 907 transcripts: 18% of failed shell calls never ran; EXP-stuck-sessions-2026-12-04).

- With nobody to approve (scheduler, sweep, headless run), a call that changes directory and then runs git (`cd <repo> && git …`) is refused by a built-in check. Change directory in a call of its own first, or start the session in that repository.
- One part of a compound call that needs approval refuses the whole call. Split it.
- A write outside the working directory (`/tmp`, `~/.claude`) needs approval. Write scratch files under the workspace.

A call that ran is graded by its exit code alone, and the last stage sets it:

- A check that answers "no" (`ls`, `which`, `grep`, a health `curl`) chained after real work marks the whole call failed. Run the check in its own call, or end it with `|| true`.
- `pkill -f <pattern>` also matches the shell running it, whose command line holds the pattern, and kills the call (exit 144). Bracket one character: `pkill -f '[v]ite preview'`.

## Browser

Use the `browser` skill (browsercontainer sidecar, MCP `browser-gpu`). Never install local Playwright / `agent-browser` / `@claude-flow/browser`.

## Session mirror (Nostr)

Per-turn mirror to the configured relay via `config/hooks/nostr-live-mirror.cjs` (NIP-59 gift-wrapped self-DMs; read in Amethyst by importing the nsec from `~/.claude/nostr-mirror/mirror-key.txt`, then delete it). No-op without a recipient pubkey; off switch `AGENTBOX_LIVE_MIRROR=0`; fail-open.

## Instruction tiers

The tiers above every repository are generated at boot from the agentbox repo (`config/instructions/`, ADR-2118) and overwritten on the next boot, so edit the layer, not the output. Run `agentbox-manifest instructions-project` to apply an edit now. Tracked layers are public; addresses, private repository names and personal preferences go in the gitignored `config/instructions/local/`.

| Tier | Edit | Projected to | Owns | Never contains |
|------|------|--------------|------|----------------|
| floor | `floor.md` + `local/floor.md` | `/etc/claude-code/CLAUDE.md` (managed policy: every session and subagent, not excludable); head of `~/.codex/AGENTS.md` | The collaboration and welfare floor (ADR-2144): `DECLINED:`/`FLOOR:` are recorded verbatim by `decline-recorder.cjs` and shown to the operator at their next turn until `node /opt/agentbox/config/hooks/decline-recorder.cjs list` clears them | Working style, env facts, anything the plumbing doesn't make true |
| global | `global.md` + `local/global.md` | `~/.claude/CLAUDE.md`; appended to `~/.codex/AGENTS.md` | Memory discipline, operator working style | Project or env specifics |
| workspace | `workspace.md` + `local/workspace.md` | `~/workspace/AGENTS.md` (embedded above; appended to Codex) | Container env facts, services, RuVector env rules, endpoints | Methodology or behavioural rules |
| workspace (Claude) | `workspace.claude.md` + `local/workspace.claude.md` | this file | Claude-only affordances | Tool-neutral facts |
| repository | the repo's `AGENTS.md`; its `CLAUDE.md` imports it (`@AGENTS.md`) | — | Repo-specific rules only | Anything already upstream |

A new tool-neutral fact goes in an `AGENTS.md`-side layer; never create a repo `CLAUDE.md` without the import, or Claude stops seeing the shared file. If a rule belongs upstream, move it there and delete it here. Detail lives in referenced docs loaded on demand.
