---
id: ADR-2190
title: Dream ledger human cells come only from recorded reviews, and night artefacts are a durable, archived record
date: 2026-11-10
decision_status: accepted
implementation_status: complete
activation_status: staged
supersedes: []
superseded_by: []
verified_commit: 9516b9cb30ead73da53f83f4848dd89c1e0d04e3
verified_paths: [services/dream-engine/src/review.rs, services/dream-engine/src/archive.rs, services/dream-engine/src/ledger_io.rs, services/dream-engine/src/gitcmd.rs, services/dream-engine/src/records.rs, services/dream-engine/src/lib.rs, services/dream-engine/src/engine.rs, services/dream-engine/src/main.rs, services/dream-engine/src/config.rs, services/dream-engine/src/estate.rs, services/dream-engine/src/digest.rs, services/dream-engine/src/governance.rs, config/tmux-autostart.sh, schema/agentbox.toml.schema.json, setup/agentbox.default.toml]
owner: jjohare
review_trigger: a forge identity that separates agent merges from human merges (a dedicated agent account or signed human approvals), which would reopen merge events as review evidence; a review tool that authenticates its reviewer; any change that prunes, relocates or stops archiving the artefact directory; a dream-core release that changes the ledger row or the witness
repo: agentbox
domain: GOVERNANCE-capabilities
lineage: amends ADR-2087 (decision point 5, the source of the Reviewer and Review-minutes cells)
relates: [ADR-2087, ADR-2024, ADR-2071, ADR-2115, ADR-2141]
evidence_class: source+test
acceptance_boundary: "cargo test in services/dream-engine at 542031581 passes 255 unit tests (29 in review.rs, including interleaved append and fill under the ledger lock; 19 in archive.rs, some against a local bare remote; 7 in ledger_io.rs; 13 in estate.rs, including the migration guard), 11 and 3 doc tests. Not shown: a night run by the rebuilt image, a real import into a live ledger, or a push to the private archive repository. Those are the activation evidence. Until the image is rebuilt, the running loop takes no ledger lock."
---

# ADR-2190: Dream ledger human cells come only from recorded reviews, and night artefacts are a durable, archived record

## Scoped faucet-asset verification — 2026-12-01

Reviewed the governed delta through `fc10fcfe6c55087a48724524490a86d9bd097714`: `schema/agentbox.toml.schema.json`. The schema declares `faucet_asset` and `faucet_units` on `[sidechain.dreamlab-txbt4]` so that chain's faucet can grant BLAKES7 beside its sats. Nothing this record governs (ADR-2190: Dream ledger human cells come only from recorded reviews, and night artefacts are a durable, archived record) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped forum-v2 relay verification — 2026-12-01

Reviewed the governed delta through `9588fda5997abaf3224c73428852fa9c5860b363`: `setup/agentbox.default.toml`. The change repoints every forum consumer from the retired v1 workers to the v2 workers (`forum_relay_url`, `forum_auth_api`, the governance and poker relay values, code defaults, identity-port relay allow-lists), adds the `check-no-v1-forum-endpoints` invariant and corrects the JunkieJarvis start-up log's brain label. Nothing this record governs (ADR-2190: Dream ledger human cells come only from recorded reviews, and night artefacts are a durable, archived record) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped source and deployment checks — 2026-11-29

Reviewed the governed-path delta through `7b610b630f256ae673c3d950d04690781fdcdd2a`: `schema/agentbox.toml.schema.json`, `setup/agentbox.default.toml`.
Shared composition changes are limited to gated glTF tooling, Home Assistant
manifest/schema/catalogue and custody registration, and four npm CLI pin/lock/hash
tuples. The Home Assistant lifecycle is separate from Agentbox; its rebuild now
keeps the live service and cached layers until a successful build. Existing
Agentbox supervisor, role, adapter, mount, ingress and retrieval policies are
unchanged. Setup/schema, custody, 45 agent-registry checks, 25 supervisor
contracts, OAuth/persistence/ingress tests and Ruflo no-mods/memory guards pass.
The changed shared-file sections do not alter this record's governed behaviour.
Existing decision/status axes and unrelated acceptance limits are retained;
this scoped review does not claim a fresh whole-system rehearsal or a completed
real-codebase video/music acceptance run.


## Scoped consolidation check — 2026-11-22

Compared every governed path since the previous verification. The only changes
are the description of `user_cron.enabled` in the shared schema and, where
governed here, its explicit default-off setup seed. No existing value, authority,
privacy boundary or runtime implementation governed by this decision changes.
The setup drift suite passes 8/8. This is source verification, not activation.

## Scoped source verification — 2026-11-20

Reviewed the governed-path delta through `2ebc3859c77fce7996eb584d78a2b89c286d72c2` against the
[core-tool and browser source review](../estate-closeout/2026-11-20/core-tools-and-browser-source-review.md).
The change is limited to pinned tool packaging, the existing MetaHarness gate's
offline CLI, descriptive schema/catalogue text, bounded System-pane startup,
and honest classification of existing credentials. It changes no adapter,
listener, role authority, model policy or retrieval geometry. Existing decision,
implementation and activation axes and unrelated acceptance limits remain;
this is not a new whole-record runtime or role-isolation rehearsal.


## Scoped source check — 2026-11-18 (SystemScape 0.5)

Only the System pane's guarded `--record` argument changed among governed
paths since the prior stamp. The dream-engine fallback, review attribution,
ledger locking and durable archive paths are unchanged. Bash syntax and three
recorder-launcher cases pass. No night-run/private-archive acceptance is claimed;
existing staged status and all archive-retention requirements remain.


## Scoped deployment review — 2026-11-16

Reviewed at `350772de92685339dfff117e66088d8adeb44bec`; governed changes since the prior stamp: `setup/agentbox.default.toml`. The reviewed rollout is limited to the journal/review integration, its Codex cron PATH and the operator-approved zero-budget audit hold. The guard refuses even a zero estimate; no model is called by its tests. Review/transport tests (83), journal tests (43) and cron checks (21) pass. Existing decision/status axes and unrelated acceptance limits remain. In particular, the Codex audit stays off until turn/spend confinement is implemented; this is not its activation receipt.


## Scoped source check — 2026-11-15

At `e521b1136ba912f63a18b2f9eeffbb8489b672eb`, PR #49 changes only the
SystemScape display comment in `config/tmux-autostart.sh` among governed paths.
The executable script is byte-identical after stripping full-line comments and
blank lines; Bash syntax validation passes. Review attribution, ledger locking,
night artefact creation, archive retention and their sources are unchanged.
Staged activation and the original night-run/private-archive limitations remain;
this review neither fills human cells nor writes or prunes an archive.

## Scoped source check — 2026-11-14

Reviewed at `9ce9c2c2cd3be8e339139c7786657b5c3d158bc5`. Schema changes add memory-accounting/QGIS fields and the Hydrogen consultant option; template changes add disabled memory flags and complete session-plane migration. The dream_machine sections and all ledger/archive implementation paths are unchanged. The review-only provenance rule and durable artefact retention remain; no human review cells were inferred or archive content pruned.


## Context

- ADR-2087 point 5 gave every dream ledger row two human cells, `Reviewer` and `Review-minutes`, to be filled from the pull request's merge event (`merged_by`, and `merged_at − pr_opened_at`). Helpers were written on both sides: `dream_core::ledger::review_from_merge` and `management-api/lib/dream-ledger.js` `reviewFromMergeEvent`. Neither has a production caller, and the engine only ever wrote the cells empty. By the operator's count, about 350 rows carry empty human cells.
- A merge event cannot carry this measurement. In this estate, agents open and merge pull requests under the operator's own forge account, so `merged_by` cannot tell a person from an agent. Open-to-merge time is queueing time, not review time. Filling the cells from merges would turn the ledger's only measure of human attention into a record of agent activity attributed to the operator.
- Night artefacts (report, receipts, frozen manifest, gate decision) were written to `/home/devuser/workspace/.tmp/dream-annexe-artefacts` by default. That is a temporary path. Nights before 6 October 2026 were lost from it. A row's witness can be recomputed, and a review checked against the night it judges, only while that night's folder exists.
- The engine's own commits (candidate worktrees, ledger rows) used whatever identity each checkout had, and failed where a checkout had none. The estate deliberately gives checkouts their own identities, so a configured engine identity must not override them.
- The ledger is a whole-file read-modify-write in every writer: dream-core's `append_row`, and a review fill. A `review import` runs outside the loop's singleton lock, so without a lock an import that read the ledger before the night appended its row, and wrote after, would silently drop that row.

## Decision

The `Reviewer` and `Review-minutes` cells are filled only from an explicit record of a human review, never from a merge event. That record is the night's `review.json` (schema 1, `<artefact_dir>/<date>-<repo>/review.json`), written by `dream-engine review import` from JSON Lines or by any tool that writes the same shape. Each record is validated against its night folder: the witness is recomputed from `report.md` and the manifest's baseline revision, and a mismatch is refused. A backfill at the start of every night writes the reviewer and the measured active minutes into the one row with that date and short witness, only when both cells are empty. Every other byte of the ledger is preserved. Unmeasured minutes leave the cell empty. A record whose ledger fill fails after it was written is reported as `review recorded, ledger fill pending` (exit 3), not as refused. The record stands and the next backfill fills the row.

Every ledger writer serialises on one advisory lock per ledger. The writers are the night's row append, the night-start backfill, and `review import` / `review backfill`. The lock is `dream-ledger.lock` in the git directory of the work tree that holds the symlink-resolved ledger, or a hidden file beside a ledger outside any repository. Each writer holds the lock across a re-read of the ledger, its write and its commit. The ledger mechanism stays dream-core's (ADR-2141): the row is appended by `dream_core::ledger::append_row` followed by an `fsync`, and committed by `commit_ledger`. A fill is written by a crash-safe replace (temporary file, `fsync`, rename, directory `fsync`) through any symlink. The wait is bounded at five minutes, and a timeout names the lock file. `review import` and `review backfill` refuse to run while a night holds `<artefact_dir>/.night-running.lock`, unless given `--force-during-night`.

Night artefacts are durable control-plane state. The default directory is `/home/devuser/workspace/dream-artefacts`; `[dream_machine].artefact_dir` or `--artefact-dir` overrides it, and nothing may prune it. If that directory holds no night folder while the legacy `/home/devuser/workspace/.tmp/dream-annexe-artefacts` exists, is not the same directory, and does hold night folders, no night runs. One inbox alert names both paths and the one-line migration. When the directory is the checkout of a private archive repository with a remote, each night ends by archiving it, never forced. The engine appends any missing `.lock`, `*.lock`, `*.tmp*` or `loop.log` line to its `.gitignore`, then commits and pushes. The push runs SSH in batch mode only when neither the environment nor the checkout chooses an SSH command (`core.sshCommand`). A failure is fail-open, journalled as `archive.push` and raised as an inbox alert. The fallback tmux launcher logs outside the artefact directory.

`[dream_machine].git_author_name` / `git_author_email` set a fallback commit identity, never an override. The archive commit passes it to one invocation (`-c user.name`/`-c user.email`) only when the checkout's effective identity is empty. Commits through dream-core (candidate worktrees, ledger commits) take no identity argument. For them, the engine writes a git configuration file that sets the fallback and then includes the account's real configuration, and points `GIT_CONFIG_GLOBAL` at it. That is a process-wide layer that the account's and every repository's own identity outrank.

## Consequences

- **Amends ADR-2087 point 5.** The two cells and their meaning stay, but their source changes from the merge event to a recorded review. The rest of ADR-2087 is unaffected. `reviewFromMergeEvent` (management-api) is removed. `dream_core::ledger::review_from_merge` stays upstream, uncalled here, and must not be called without superseding this record.
- The existing ~350 empty rows stay empty unless someone records a review for a night whose folder survives. Rows from before 6 October 2026 cannot be filled, because their folders are gone and the backfill never widens a ten-column row. An empty cell continues to mean "no recorded review", not "zero minutes".
- The record is explicit but not authenticated. `reviewer` is free text supplied by the importing tool, and the witness check binds a review to a night, not to a person. Who may write `review.json` is therefore an operator and tool discipline, not something the engine can enforce. An authenticated review tool is a review trigger.
- `Review-minutes` now measures active review time reported by the tool (`active_seconds`, rounded to whole minutes), not elapsed time. Comparisons with any figure derived from merge timestamps are invalid.
- The artefact directory grows without bound. Storage is the cost of a checkable ledger. Pruning it would orphan every witness and is now a decision-level change.
- The night gains two journalled, fail-open side effects, `review.backfill` and `archive.push` (ADR-2071's Phase 2 count of side effects grows by two). A failed push reaches the governance panel the same night as a low-tier alert (ADR-2115). The human-merge gate (ADR-2024) is untouched. The archive push writes only the archive's own checkout. The backfill's ledger edit goes through the same `dream_core::ledger::commit_ledger` as the nightly row (`ledger_io::commit`, called at `records.rs:96` and `review.rs:850`), which makes a local commit of the ledger file only, on the default branch only, and never pushes. Candidates stay draft pull requests.
- dream-core's `commit_ledger` is not time-limited. A git that hangs under the ledger lock shows up as later writers giving up after five minutes with an error naming the lock file. A bounded commit belongs in a dream-core release; copying it here would duplicate a moved module (ADR-2141). The archive step's git calls are time-limited.
- The fallback identity is a process-wide git configuration layer, not literally per invocation for dream-core's commits. A repository that sets only one of `user.name` and `user.email` gets the other from the fallback. A repository that sets a key to an empty value outranks the layer, so its dream-core commits fail as they would without the engine.
- The ledger lock binds only processes that take it. The legacy `scripts/dream-machine-nightly.mjs` fallback rewrites the ledger without it, and so does a loop built before this change. Neither may run alongside a lock-taking engine or import.
- `config/tmux-autostart.sh`'s fallback session logs to `/home/devuser/workspace/.agentbox/dream-loop.log`, outside the archive. The archive step also untracks a `loop.log` committed before its `.gitignore` line existed. The fallback session ignores a configured `artefact_dir`.
- A deployment still on the legacy directory stops dreaming at the next start until its nights are moved. That is deliberate: dreaming from an empty directory loses the record and can rerun a night.
- The archive repository's name, organisation and remote are deliberately not in this public repository. The engine pushes to whatever remote the checkout has.

### Rejected alternative

Keep ADR-2087's merge-event rule and wire `review_from_merge` into the night. It lost because, under a shared operator account, it would fill all ~350 rows with plausible-looking data that measures nothing human. A filtered variant (count only merges outside agent sessions) was also rejected: the forge records no such distinction, and inferring it from session logs is a guess presented as a measurement.

## Verification

At `5420315819a50977c570ec6a6b11aaf6397759ee` (PR #43, `dream-review-ledger`, after the review fixes; the only change since `69d4a8488` is a test-only fix in `ledger_io.rs`, so the line references below hold at both):

- `engine.rs:1944-1953`: the row is written with empty human cells, and the reason is stated. `engine.rs:190` runs the backfill at night start, and `:510` defines it, on a blocking thread, with the fallback identity. `engine.rs:396` archives the night before the governance publish, and `:470` defines it.
- `records.rs:44-110`: the night's row is appended under the ledger lock through `dream_core::ledger::append_row` plus `fsync` (`:65-66`), and committed through `commit_ledger` before the lock is released (`:96-97`).
- `ledger_io.rs`: `lock_path` (`:124`), `LedgerLock` (`:176`), `NightRunning` and `night_in_progress` (`:220`, `:244`), `replace` (`:263`), `append_row` (`:311`) and `commit` (`:324`). 7 tests: the lock is in the git directory and shared through a symlink, a held lock times out naming its file, replace writes through a symlink, and the commit takes only the ledger and keeps the repository's identity.
- `review.rs`: `ReviewRecord` (`deny_unknown_fields`), witness recomputation (`night_witness`), and a locked fill (`:815-860`) that refuses non-empty cells and never widens ten-column rows. `LineResult::FillPending` is at `:1014`. 29 tests. Among them, a fill blocked on the night's lock keeps the row the night appends meanwhile; moving the read before the lock makes that test fail. An append blocked on a fill keeps the filled cells, and a busy ledger leaves the record and reports the fill pending.
- `archive.rs`: `ensure_gitignore` (`:305`), `batch_ssh_command` (`:342`), `GitIdentity::args_for` (`:87`), `fallback_layer` / `install_fallback_layer` (`:161`, `:189`), and `archive_night` (`:381`), never forced. 19 tests. A checkout's own identity is kept. A blank identity gets the fallback. With none configured, the error names the keys. The layer yields to account and repository identity. The `.gitignore` gains only missing lines. A tracked `loop.log` is never archived. A configured `core.sshCommand` runs instead of the batch default.
- `estate.rs:37`, `:44` and `:86`: the default and legacy directories, and `unmigrated_artefacts` (4 cases, and the migration line run against an archive checkout). `main.rs:471` applies the guard (`--once` exits 1; the loop alerts at start-up and holds nights at each window), `:486` holds the night lock, `:156` refuses review commands during a night, `:243` sets exit 3, and `:343` installs the identity layer.
- `schema/agentbox.toml.schema.json:2981-2992` declares the three keys (the identity is described as a fallback), and `setup/agentbox.default.toml:1513-1515` gives them as comments.
- `cargo test`: 255 + 11 + 3 doc tests passed, 0 failed. `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` and `cargo doc --no-deps` are clean.
- No caller of the merge-event rule. `git grep -n reviewFromMergeEvent` and `git grep -n review_from_merge` find no code, only documentation of the withdrawal and the historical evidence note `.claude/evidence/EXP-AC-006.evidence.md`. In the pinned `dream-core` 0.4.1 registry source, `review_from_merge` is defined (`src/ledger.rs:128`) and called only by its own tests.

Activation (`staged` → `live`) needs three things: a night run by the rebuilt image that pushes the artefact archive, one real `review import` that fills a ledger row, and the legacy directory migrated (or confirmed as a symlink) on the live host.

Re-verified 2026-11-10 at `571c0ad43` (PR #45, ADR-2191, the Bend toolchain). Governed-path delta since `542031581`: `schema/agentbox.toml.schema.json` gains the boolean `toolchains.bend`. Every hunk is an addition. The change adds a gated language toolchain and no listener, published port, mount, volume, supervisor program, secret, identity, model route, vault path, registry entry or Nostr kind, and it alters no existing gate, so what this record decides is not touched. CI on that commit passed the flake evaluation on both architectures, config validation with the TUI round trip, the contract and adapter suites and the custody rehearsal. Re-run: `git diff 542031581..571c0ad43 -- <verified_paths>`.

Re-verified 2026-11-11 at `237178730` (ADR-2192, ADR-2193, ADR-2194 at `04638a618`; ADR-2195 at this commit). Governed-path delta since `571c0ad43`: `schema/agentbox.toml.schema.json` gains the `scope` enum under `skills.routing` and the `cad` and `cad_print` booleans under `skills.spatial_and_3d`. The changes add a routing scope setting, a launcher for PID 1, one Rust skill tool and a gated-off CAD feature. They add no published port, mount, volume, secret, identity, model route, vault path, registry entry or Nostr kind, and alter no existing gate, so what this record decides is not touched. Run on this commit in the container: the configuration jest suites (294 passed), `skill-lint`, `skill-count-check`, the manifest validator, the egress register check, the secret inventory, the crate licensing check, the role-isolation and runtime-contract shell tests, `python-runtime-path` and `cad-launcher`. The flake was NOT evaluated (no Nix in the container) and no image has been built from it. The decision and status axes are unchanged. Re-run: `git diff 571c0ad43..237178730 -- <verified_paths>`.

Re-verified 2026-11-11 at `0ed05167b` (ADR-2196, removal of the dead `skills.browser.playwright` switch). Governed-path delta since `237178730`: `schema/agentbox.toml.schema.json` removes the `skills.browser.playwright` property and the `security.exceptions.playwright` block; `setup/agentbox.default.toml` removes the same key. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator, manifest catalogue, configuration jest (301), agentbox-manifest cargo tests (235), skill lint (124). The flake edits are two whole-line deletions, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `f475e0b8e` (ADR-2196, removal of the dead `skills.browser.qe_browser` switch). Governed-path delta since `0ed05167b`: `schema/agentbox.toml.schema.json` removes the `skills.browser.qe_browser` property; `setup/agentbox.default.toml` removes the same key. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator (live and default manifests), manifest catalogue, configuration jest (301), the TUI non-interactive validation (5), agentbox-manifest cargo tests (235). The flake edit is one whole-line deletion, not evaluated. The decision and status axes are unchanged.

## Scoped source check — 2026-11-16

The only change to this record's governed paths since its previous `verified_commit` is `25f751250` (the diagram-review audit leg: `[diagram_review]` keys `gemini_*` renamed `audit_*` with aliases, `producer_family` added, system-manifest and setup-seed text, a supervisor comment; ADR-2131 amendment of the same date). Checked mechanically: nothing else touched these paths in between. The change does not concern this record's decision, and its claims were not otherwise re-read. Decision and status axes are unchanged.

## Re-verification — 2026-11-21 at `aa6c38322068d21b39515feeecc128434612051e` (lost beema key)

Tripped by `fix/beema-key`. The governed delta is three hunks, the same in every record it trips: `agentbox.toml` and `setup/agentbox.default.toml` drop one allowlist entry, the operator's lost older beema key `cd37af94…`, and relabel `b41654017f…` as beema in two trailing comments; the manifest golden fixture drops the same entry. This record was read for any claim about those lines and makes none; its decision is untouched. Checked with `git diff origin/main..aa6c38322 -- agentbox.toml setup/agentbox.default.toml services/agentbox-manifest/tests/golden/live-agentbox.toml` and `cargo test` in `services/agentbox-manifest` (all pass).

## ADR-2214 drift check — 2026-11-22

Compared every governed path changed by `fc95b3877` (ADR-2214). Those changes
move `/home/devuser/.gemini` from a tmpfs to the named volume `agentbox-
antigravity-state`, set `[providers.gemini].auth_mode = "oauth"`, add `gemini`
to the OAuth-capable providers, export `AGENTBOX_ANTIGRAVITY_AUTH_MODE` to the
Antigravity consultant, and correct comments and docs. No value, authority,
boundary or runtime behaviour governed by this decision changes. This is source
verification, not activation.

Re-verified 2026-11-23 at `e31fe2f85` (`deps/dream-core-0.5.0`, the dream-core 0.5.0 adoption). Governed-path delta since `fc95b3877`: `services/dream-engine/src/engine.rs` only: the draft-PR step (`engine.rs:1868-1907`) sets `DraftPr::head_sha` to the branch tip read by `branch_tip` (`:2232`, `git rev-parse --verify refs/heads/<branch>^{commit}`), and a tip that cannot be read publishes nothing and takes the existing lost-PR alert. The ledger row and the witness are unchanged, and dream-core 0.5.0 changes neither `ledger.rs` nor the witness, so this record's review trigger is not met. Line references in Verification below `:1868` move by 26: the row with empty human cells is now `engine.rs:1970-1979`. `:190`, `:396`, `:470` and `:510` hold. The decision and status axes are unchanged. Re-run: `git diff fc95b3877..e31fe2f85 -- services/dream-engine/src/engine.rs`; `cargo test --locked` in `services/dream-engine` passes 256 + 11 + 3 at `e31fe2f85`.

## Re-verification — 2026-11-23 at `06c2f701130aa94edf24a20f9f86de2131a0bcf4`

Governed delta since `e31fe2f85`: `schema/agentbox.toml.schema.json`. `schema/agentbox.toml.schema.json` gains the optional `adapters.connect_timeout_ms` property (ADR-2035: one integer, or a table of per-slot integers, each at least 1) at `:101-145`. It is additive, 45 lines, so lines after `:99` sit 45 lower than at `8db362bc5`; no existing property is changed or tightened. **Citation correction.** The record cites `schema/agentbox.toml.schema.json:2981-2992` for the three `dream_machine` keys; after the 45-line insertion they are at `:3027-3038` (`git_author_name` `:3027`, `git_author_email` `:3031`, `artefact_dir` `:3035`). Their content is unchanged. The ledger, review and archive code this record governs is untouched.

Judged from `git diff e31fe2f85..06c2f7011 -- schema/agentbox.toml.schema.json`, read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged. The citation corrected above is the only one affected; no other claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Re-verification — 2026-11-23 (2) at `538c223973ee1aa1fb18a7521b5ea91d3e9535ac`

Governed delta since `06c2f7011`: `schema/agentbox.toml.schema.json`, `setup/agentbox.default.toml`. The delta is the poker house seat's optional operator alert (`e59b51980`), plus the seat binary pin (`538c22397`, `lib/poker-citizen.nix`, not a path this record governs). `schema/agentbox.toml.schema.json` declares an optional `alert_pubkey` string (pattern `^([0-9a-fA-F]{64}|npub1[0-9a-z]+)?$`) on `[poker_citizen]` (`:4281`) and on `[poker_citizen.<name>]` (`:4311`); the per-seat object keeps `additionalProperties: false`; lines after `:4277` sit five lower and after `:4302` ten lower; `setup/agentbox.default.toml` gains the same commented-out `# alert_pubkey = ""` line (`:1894`); lines after `:1891` sit one lower. Every hunk is additive: one optional key under `[poker_citizen]` and `[poker_citizen.<name>]` and one environment projection; the seat opens no listener and adds no program, port, mount, volume or manifest gate. Nothing this record decides (Dream ledger human cells come only from recorded reviews, and night artefacts are a durable, archived record) reads `alert_pubkey` or `POKER_CITIZEN_ALERT_PUBKEY`. Review trigger: not fired.

Judged from `git diff 06c2f7011..538c22397 -- schema/agentbox.toml.schema.json setup/agentbox.default.toml`, the hunks read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Scoped JunkieJarvis-investigation verification — 2026-12-04

Reviewed the governed delta through `7903ea59bcda09fa6bf8387434bc87baabd5913d`: `schema/agentbox.toml.schema.json` adds the boolean property `sovereign_mesh.junkiejarvis_investigate`; no other property changes; `setup/agentbox.default.toml` adds `junkiejarvis_investigate = false` with its comment; no other key changes. The key gates the JunkieJarvis problem investigator (ADR-2088 amendment) and fails closed. Nothing this record governs (Dream ledger human cells come only from recorded reviews, and night artefacts are a durable, archived record) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped qwen4 model-id verification — 2026-12-04

Reviewed the governed delta through `9516b9cb30ead73da53f83f4848dd89c1e0d04e3`: `services/dream-engine/src/config.rs` changes `default_loom_model()` to return `qwen4-35b-a3b`; `setup/agentbox.default.toml` changes the commented `loom_model` example. The Loom now serves Qwen4-35B-A3B and its façade answers any model name, so these are naming changes behind the model-swap door. Nothing this record governs (Dream ledger human cells come only from recorded reviews, and night artefacts are a durable, archived record) changes meaning; the decision holds. Activation is not claimed by this source check.
