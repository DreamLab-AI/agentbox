# Dream engine — nightly evidence-gated repo evolution

The dream engine is agentbox's "dream machine": an overnight batch that picks one nominated repository, has an LLM propose and justify one evolution against **real evaluator evidence**, records an ACCEPT / REJECT / INCONCLUSIVE verdict in that repo's ledger, and remembers the decisive ones. It runs when `[dream_machine].enabled = true` in `agentbox.toml`.

## Context in one paragraph

Left to itself, an LLM asked to "improve this repo" hallucinates plausible-sounding changes it never ran. The dream engine removes the hallucination surface by splitting the work across two planes: the **control plane** (this container) compiles a deterministic prompt and orchestrates; the **execution plane** (an SSH-reachable annexe host — the connected node on the dreamlab estate, [ADR-052](../archive/adr/ADR-052-dream-machine-hp-annexe.md)) actually clones, builds, and runs the target repo's own evaluators. The evaluator receipts are appended to the prompt, so the model reasons over output it did not invent. A verdict is parsed deterministically, a ledger row is appended in the target repo, and a tamper-evident witness binds the report to the exact commit it judged. It is the Rust rewrite of `scripts/dream-machine-nightly.mjs`; the `.mjs` orchestrator is now the legacy fallback (see [below](#legacy-mjs-fallback)).

**Licence boundary (ADR-2141).** The judgement and the loop mechanism are a standalone permissive repository, [`DreamLab-AI/dream-engine`](https://github.com/DreamLab-AI/dream-engine) (MIT OR Apache-2.0; crates `pairwise-gate`, `failure-fingerprint`, `dream-gate`, `dream-core`, plus the `dream-cli`). It replaces the earlier TypeScript fork, which is renamed `DreamLab-AI/dream-machine` and archived. `services/dream-engine` here is the AGPL-3.0-only adapter that wires those crates to the estate (Z.AI/Loom, the annexe, RuVector, the forum, `zone_crypto`). The crates are published on crates.io at 0.1.0, and the adapter pins `dream-core = "=0.1.0"` and `dream-gate = "=0.1.0"` from the registry. The image rebuild that bakes them in is pending.

The engine holds **zero estate credentials on the annexe host**: it is a pull-nothing, push-work model. The control plane opens an outbound SSH session, ships a `git archive` of HEAD, runs commands, reads stdout back. The annexe never calls into agentbox, never holds an API key, and never sees the RuVector database. Secrets (the Z.AI key, the Postgres conninfo) live only in the control-plane process environment.

## Why an optional, host-specific feature?

`[dream_machine]` gates both the Nix package set and the supervisor block, following the general rule in [CLAUDE.md](../../CLAUDE.md): optional features are byte-identical-when-off. With `enabled = false`, `lib/dream-engine.nix` is never imported, the `dream-engine` binary is not in the image, and no `[program:dream-engine]` block is generated — the manifest and image outputs are unchanged. It is also host-specific: it needs an SSH-reachable annexe host and an LLM endpoint, so the shipped `setup/agentbox.default.toml` carries the section commented out. The live estate manifest enables it.

## Architecture

```mermaid
flowchart LR
    subgraph CP["Control plane — agentbox container"]
        DISC["discover repos<br/>(dream.config.json)"]
        COMP["compile deterministic prompt"]
        LLM["LLM call<br/>Z.AI GLM / Loom"]
        VERD["parse verdict"]
        PERSIST["ledger row + witness<br/>+ RuVector store"]
    end
    subgraph EP["Execution plane — annexe host (SSH)"]
        BUILD["clone HEAD + build"]
        EVAL["run repo's own evaluators"]
    end
    DISC --> COMP --> BUILD
    BUILD --> EVAL
    EVAL -->|"receipts appended to prompt"| LLM
    LLM --> VERD --> PERSIST
```

* **Control plane** (`services/dream-engine`, this container): discovery, prompt compilation, LLM dispatch, verdict parsing, ledger/witness/memory persistence.
* **Execution plane** (annexe host, over SSH): `git archive` of HEAD is shipped and extracted remotely (uncommitted changes are deliberately excluded so the witness commit always matches the evaluated tree), then the build step and each evaluator run inside the annexe working dir. Remote commands are wrapped in `bash -lc` because the annexe login shell is fish.

## Nominating a repo — `dream.config.json`

Any repository under the workspace root is nominated by dropping a `dream.config.json` marker in its root. Discovery is a single-level scan of the workspace directory; nominated repos are processed in sorted order and tonight's repo is picked by day-of-year rotation (or forced with `--target`).

| Field | Type | Meaning |
|---|---|---|
| `repo` | string (required) | Human name of the repo, e.g. `"DreamLab-AI/agentbox"`. |
| `slots` | array (required) | Rotating focus areas. Each is `{ "deep": "<theme>", "scan": ["<area>", …] }`. Tonight's slot = `dayInt % slots.length`. |
| `bonusModuli` | map | `{ "<modulus>": "<extra dive>" }`. A dive fires when `dayInt % modulus == 0` — periodic deep passes layered on the daily slot. |
| `buildStep` | object | `{ "cmd": "<build command>", "degradeOnWasmFailure": false }`. Run on the annexe before evaluators. |
| `annexeInclude` | array | Sibling workspace repos this repo's build/evaluators need — e.g. a crate with a Cargo `path = "../<sibling>"` dep on another repo. Each is archived from its own HEAD and extracted on the annexe at its **real depth under the workspace**: the target at `remote_dir/<its canonical path relative to the workspace root>` (`project/agentbox`, resolved through the `workspace/agentbox` symlink) and each sibling likewise (`nostr-rust-forum`), so a `../../../../<sibling>` path-dep climbs to `remote_dir/` exactly as it climbs to the workspace root locally ([ADR-060](../archive/adr/ADR-060-dream-annexe-path-dependencies.md); depth law added 2026-09-07 after the sovereign-mesh gate was found vacuous — the target had sat one level too shallow and cargo looked for the siblings one directory *above* the night dir). Empty/absent ⇒ unchanged. Shipping siblings only helps if an evaluator actually builds against them. |
| `evaluatorEntrypoints` | map | `{ "<name>": "<command>" }`. Each is run on the annexe; its stdout tail becomes evidence. **This is the load-bearing field** — see [evaluator liveness](#evaluator-liveness-the-1-failure-mode). |
| `competitors` | array | Named comparators the prompt asks the model to beat. |
| `adrConvention` | string | ADR numbering convention (default `"4-digit"`). |
| `extraDisciplines` | array | Extra review lenses folded into the prompt. |
| `ledgerPath` | string | Where the ledger row is appended, relative to the repo (default `docs/dream-cycle/LEDGER.md`). |
| `branchPrefix` | string | Branch namespace for proposed work (default `dream/`). |
| `autoMerge` | bool | **Recommend `false`.** Accepted findings are evidence for a human to act on, not an instruction to merge unattended. |

Only `repo` and a non-empty `slots` (each with a non-empty `deep`) are validated; everything else defaults.

## Nightly pipeline

One cycle (`run_cycle`) is a fixed sequence:

1. **Discover** nominated repos under the workspace.
2. **Select** tonight's repo — `--target` override, else day rotation.
3. **Load + compile** — read `dream.config.json`, pick tonight's slot + bonus dives, compile the deterministic prompt.
4. **Dispatch** — `git archive HEAD` → SCP to the annexe → extract → run `buildStep` then each evaluator; capture stdout.
5. **Evidence** — append the build-output tail and each evaluator's output tail to the prompt, so the model reasons over receipts, not imagination.
5c. **Tree-read** (ADR-2114) — a bounded side-channel call names the source files tonight's hypothesis needs; the engine validates each path and reads it from the **dispatched commit** (`git show <commit>:<path>`), then appends a `## Source (from <commit>)` section. The model has no shell: without this it was asked for a diff against code it had never seen.
6. **LLM call** — Z.AI GLM by default, Loom fallback. A failed call degrades to an `INCONCLUSIVE` night rather than aborting. If the report declares ACCEPT with no ```dream-patch block, one **repair pass** asks for the diff alone (or `NO-PATCH: <reason>`); its outcome is receipted in `<night>/repair.json`.
7. **Verdict + finding** — parse the verdict, sanitise a one-line finding for the ledger cell.
8. **Witness** — bind the report to the repo's current commit.
9. **Persist report** locally under the artefact dir.
10. **Ledger row** — append to the repo's `ledgerPath`. The two human columns are left empty; only a recorded human review fills them, on a later night (see [Human review columns](#human-review-columns)).

Between steps 6 and 8 two things now happen that the old engine did not do. The protected-path guard (ADR-2141) checks the patch before any git command, build or evaluator runs, and the candidate tree's `dream.config.json` digest is compared with the frozen one. Every night that reaches the gate also leaves a replay capture (`replay.json`, `decision.json`, `candidate.patch`) in the artefact directory, so the decision can be re-judged later with the same protected set (`replay verify` in the permissive `dream-cli`). Draft PRs stay human-merged; the permissive core has an automerge option, default off, which this adapter does not enable.

**Ledger row contract.** Later nights read the ledger as memory, so a false or malformed row misleads them. Every row the engine appends is checked first against the row contract of the archived TypeScript fork (`DreamLab-AI/dream-machine`, `packages/ledger/src/rowContract.ts`), mirrored in Rust by `dream_gate::verdict::finding_violations` and `dream_core::ledger::row_violations`: the finding is a ≤80-char result (UTF-16 length), never a pointer ("see report") or the frozen hypothesis ("Given …", also behind a `VETOED:` prefix); the verdict is in the ledger vocabulary; an ACCEPT row tracks a PR and a witness; prior-night fates are `#N:FATE` tokens. A failing row is repaired, with a warning, and never fails the night: its finding becomes a line stating what happened (the gate summary, or the BLOCKED-ENV / HANDOFF line). The finding cell itself prefers the row the report proposes for **tonight** (bare or in backticks); rows quoted from earlier nights are ignored. A vetoed ACCEPT keeps a compliant finding behind one `VETOED:` prefix, or records the gate's result instead. Draft-PR titles take the head of the finding, clipped on a word boundary to 60 chars.
11. **RuVector store** — significant findings only; fail-open (a memory failure never fails the night).

`--dry-run` stops after step 3 (compile + select only; no dispatch, no LLM).

## Verdict semantics + significance bar

Two parses run over the LLM's free-form markdown, and they answer different questions.

The **lenient** parse (`verdict::parse_verdict`) supplies the ledger's finding text. A strict priority order ensures a stray keyword in the body can never override an explicit trailing `VERDICT:` line (a false positive that bit us in production — it has a regression test).

The **strict** parse (`verdict::parse_verdict_strict`) is the only reading *acceptance* consults (ADR-2024). It requires a bare, unambiguous `VERDICT: <TOKEN>` line: trailing prose, conflicting declarations, unknown tokens and a missing line are all typed errors, and an error can never reach ACCEPT. Prose archaeology is fine for a table cell; it is not fine for promoting code.

Five outcomes:

| Verdict | Meaning | Persistence | Dry streak |
|---|---|---|---|
| `ACCEPT` | The experiment is justified by the evidence. | Ledger row **and** RuVector (importance 0.9). | resets |
| `REJECT` | The experiment is refuted by the evidence. | Ledger row **and** RuVector (0.7) — a refutation is as valuable as an acceptance. | counts (ADR-2141; it used to reset) |
| `INCONCLUSIVE` | Hypothesis tested, evidence insufficient (or a degraded LLM night). | Ledger row **and** RuVector (0.4) — the operational lessons (evaluator traps, false positives) are worth recalling. | counts |
| `BLOCKED-ENV` | Hypothesis **untested** — the connected node was unreachable, full or unwritable, the pre-flight probe found the annexe checkout missing/empty twice, a required evaluator could not run, or a candidate patch would not apply. No LLM call in the pre-flight case. | Ledger row + operator inbox alert only — a broken harness is state, not knowledge. | neither counts nor resets |
| `HANDOFF` | Nomination **refused before scheduling** — tonight's deep has no usable evaluator (empty map, no evaluator covering the deep, an all-advisory roster, a non-probative or empty command, a script absent from the tree, a darwin entrypoint without `--sandbox mock\|agent`). No clone, no build, no evaluator, no LLM call. | Ledger row + an operator *question* in the dream inbox: which evaluator should decide this deep? | neither counts nor resets |

**Operator rows.** When a human appends a row by hand (deep `operator-handoff`, witness `operator`), use verdict `OPERATOR` and evaluated `n/a`. The dry-streak counter (`dream_core::streak`) only reacts to `INCONCLUSIVE` and `REJECT` (count) and `ACCEPT` (reset) — any other token is neutral, so operator bookkeeping never parks or revives a repo by accident. On 2026-09-07 an operator row written as `INCONCLUSIVE` took the host project's streak from 2 to 4 before it was caught; the TypeScript fork's row contract (`packages/ledger/src/rowContract.ts`) accepts `OPERATOR`, `BLOCKED-ENV` and `HANDOFF` for the same reason.

Splitting "untestable (environment)" out of INCONCLUSIVE is load-bearing: environment faults no longer park healthy repos via the dry streak, and they surface to the operator (dream inbox) instead of masquerading as evidence. The 2026-08-21 `PIN-DRIFT-KITREF` false positive — empty greps in a vanished cwd graded as drift — is the canonical failure this prevents.

### Self-healing & operator loop (2026-08-21)

- **Singleton lock** — the engine binds `127.0.0.1:49172`; a second instance exits instead of racing the shared the connected node annexe (the 2026-08-20/21 double-loop corruption class). One-shots require stopping the loop first.
- **Node-health gate** — before the run journal counts an attempt, the annexe must take a probe write and have at least 10 GiB free (`dispatch::annexe_health`). An unreachable or full node is `BLOCKED-ENV` for the night with an inbox alert, and the experiment keeps its retry budget. The write is the real test: on 2026-09-26 HP's fully allocated btrfs volume showed 31 GB free in `df` while every file creation failed with ENOSPC, and loom's run was abandoned after two attempts that never reached the model.
- **Pre-flight probe** — after `clone_to_hp`, the checkout must exist and be non-empty; one re-provision retry, then `BLOCKED-ENV`.
- **Unique annexe dirs** — remote night dirs carry a `-r<run_id>` suffix. The run id is deterministic, so two attempts at the same experiment share one workspace while two different experiments never collide — and the name survives a restart, which a pid could not.
- **Carry-over** — the previous night's `Next steps` / `Biggest uncertainty` / `Main lesson` lines and any answered operator questions are appended to the next compiled prompt, so nights compound.
- **Decisions (governance panel, ADR-2115)** — report "Human action recommended" items and night-health anomalies queue in `workspace/.agentbox/dream-inbox.json` (the engine's working copy) and are published as kind-31402 cases on JunkieJarvis's `dream-machine` panel at the end of each night. The operator decides on the forum governance page (Approve / Reject / Amend per case, "Acknowledge all alerts" for the panel); the engine ingests the admin-signed kind-31403 decisions at the start of the next night and carry-over reads them. The `dream-inbox-surface.cjs` hook only reminds sessions how many cases wait; `scripts/dream-inbox.mjs answer` is break-glass.
- **Night health** — `workspace/.agentbox/dream-last-night.json` records one outcome per scheduled repo plus the nominated, standby (manual marker or dry-streak parked) and cap-deferred roster; zero-eligible nights and FAILED/BLOCKED-ENV outcomes raise alerts.
- **Harvest** — `scripts/dream-harvest.mjs` (weekly): verdict counts, streaks, pending-ACCEPT review list, env-fault rate.

## The acceptance path (ADR-2024, 2026-09-05)

> **Where the code lives (ADR-2141).** The pieces below are no longer in `services/dream-engine/src`. The pure judgement (`manifest`, `receipts`, `gate`, `verdict`, `witness`, the protected-path `guard`, config validation) is the `dream-gate` crate, and the loop mechanism (`readiness`, `runstate`, `candidate`, `persist`, `ledger`, `source`, `context`, `compile`, `roster`, `sweep`, `streak`, `runner`) is `dream-core`, both permissive and in the standalone dream-engine repository; the `.rs` names in the list are their modules there. This crate is the AGPL-3.0 adapter (it links `nostr-bbs-core`, and `zone_crypto` is never published): `engine.rs` composes the night, `estate.rs` supplies every estate default, `candidate_flow.rs` is the only caller of `dream_core::candidate::run` (so `guard::check` runs before any patch is applied), `policy.rs` builds the night's single protected-path policy (adding `services/dream-engine` when the target is this engine's own source), and `LlmAdapter`, `SshRunner`, `RuVectorSink` and the inbox/journal notifiers implement the seams. Behaviour that changed with the move: a protected-path patch is a REJECT, config drift under the night is BLOCKED-ENV, the dry streak counts REJECT, and a repeating harness failure raises `HarnessStuck`. The per-test ledger is [dream-engine-extraction-ledger.md](dream-engine-extraction-ledger.md). The two crates are registry dependencies pinned `=0.1.0` in `Cargo.toml`; `Cargo.lock` carries their registry checksums, so `lib/dream-engine.nix` needs no `outputHashes`.

Evaluation used to run entirely *before* the model wrote its patch, so the diff it emitted was never itself tested, and a report could carry evaluator failure text and an `ACCEPT` label at once. The acceptance path now composes six pieces, each a small pure module with its own tests:

1. **Evaluator-readiness admission** (`readiness.rs`) — before anything is scheduled, the config and the checked-out tree are inspected: does an evaluator cover tonight's deep, is any of them required, is the command probative, does its script exist? An unusable nomination is refused with `HANDOFF`. Static only: nothing is executed.
2. **Frozen experiment manifest** (`manifest.rs`) — written atomically to `<night>/manifest.json` **before any model call**: baseline revision *and* tree hash, evaluator identities with `sha256(command)`, the `dream.config.json` digest, the intended model identity, and the `run_id`. The run id is a pure function of those inputs, so a restart recomputes it; a moved baseline archives the superseded manifest rather than overwriting it.
3. **Durable run journal** (`runstate.rs`) — `<night>/run-state.json` records the phase after every transition. A completed night is skipped rather than repeated, an interrupted one resumes from its recorded phase with the attempt counted, and an exhausted one is abandoned with an operator alert instead of looping.
4. **Typed receipts** (`runner.rs`, `receipts.rs`) — every evaluator run yields exit code, both streams verbatim, duration and a classified outcome (`Passed`, `Failed`, `ExplicitFail`, `Blocked`, `TimedOut`, `Silent`, `Missing`), persisted raw under `<night>/receipts/{baseline,candidate}/`. Execution goes through an `EvaluatorRunner` seam, so the whole path is exercisable offline.
5. **Candidate rerun** (`candidate.rs`) — on a strict `ACCEPT`, the emitted `dream-patch` (or the repair pass's) is applied on an isolated git worktree **at the dispatched commit**, its tree hash recorded in `<night>/candidate.json`, and the required evaluators re-run **against that tree**. `git apply` is tried plain, then `--recount`, then `--recount --ignore-whitespace`, then `--3way` when the diff names real blob ids; a final failure carries the last strategy's stderr into the `DidNotApply` detail. The operator's working tree is never touched.
6. **The deterministic gate** (`gate.rs`) — a pure function of manifest, strict verdict, candidate state and candidate receipts, recorded in `<night>/gate.json`. A required evaluator that is missing, silent, blocked, timed out, non-zero or explicitly failing vetoes `ACCEPT` regardless of report text.

| Veto class | Cause | Verdict |
|---|---|---|
| harness | required evaluator missing / silent / blocked / timed out; patch would not apply | `BLOCKED-ENV` |
| evidence | required evaluator exited non-zero, or declared `FAIL` | `REJECT` |
| unproven | `ACCEPT` with no candidate patch; unreadable verdict line | `INCONCLUSIVE` |

### Tree-read and the single-completion contract (ADR-2114, 2026-09-25)

The nightly model is one chat completion with no tools. The prompt used to be written for an agent — run the evaluators, build the candidate, publish a gist, append the ledger — while the model saw receipts and no source. Between 2026-09-07 and 2026-09-21 twelve nights ended with an ACCEPT carrying no ```dream-patch block and two with a patch that would not apply; the INCONCLUSIVE streaks then parked every repo on standby (zero-eligible nights from 2026-09-22). Three changes close it:

1. **Source section** (`source.rs`): planner-named files plus paths the evidence itself mentions, validated (relative, no `..`, tracked at the commit, outside the secret denylist — `.env*`, `*secret*`, `*credential*`, key and keystore files), read at the dispatched commit, clipped head+tail with an explicit elision marker, and receipted in `<night>/source.json`.
2. **Honest prompt** (`compile.rs`): the model is told what the engine has done and will do; it analyses, freezes a hypothesis, writes the diff and proposes a ledger row. It is never asked to run, publish or persist anything, and an ACCEPT without a diff is stated to be vetoed.
3. **Repair pass**: one follow-up completion for an ACCEPT that still omits the diff.

| Variable | Default | Effect |
|---|---|---|
| `DREAM_SOURCE_READ` | on | `0` disables tree-read (the night runs as before) |
| `DREAM_SOURCE_MAX_FILES` | 12 | files inlined per night |
| `DREAM_SOURCE_BUDGET` | 60000 | total bytes of source text |
| `DREAM_SOURCE_FILE_CAP` | 16000 | bytes per file before head+tail clipping |
| `DREAM_SOURCE_INDEX_CAP` | 24000 | chars of tracked-path index shown to the source planner |

A draft PR is opened **only** when the gate upholds the ACCEPT; a vetoed candidate's branch is deleted, so no unverified diff is left looking promotable. The human merge is unchanged — the gate can only refuse an acceptance, never grant a merge. (The only other merger is an operator-delegated agent sweep, ADR-2197, and its merges carry a comment saying no human review is recorded.)

### Declaring evaluators

`evaluatorEntrypoints` values accept the historical bare string or an object:

```json
"evaluatorEntrypoints": {
  "tests": "cd services/dream-engine && cargo test 2>&1 | tail -15",
  "lint":  { "cmd": "npx eslint .", "required": false },
  "hooks": { "cmd": "bash scripts/hooks.sh", "deeps": ["hooks-pipeline"], "timeoutSecs": 600 }
}
```

Every command runs under `bash -o pipefail -c` (both the SSH and the local runner), so `cargo build 2>&1 | tail -12` reports cargo's exit code, not `tail`'s. Before 2026-09-07 the pipe masked a cargo manifest-resolution abort into `outcome=PASSED exit=0` for six consecutive nights, which made the REQUIRED `sovereign-mesh-bridge` gate vacuous; tail your output freely, the receipt still carries the producer's status.

A bare string reads **fail-closed**: `required: true`, every deep, a 1800 s budget. That is deliberate — an evaluator a repo bothered to declare is one the night is expected to honour — but it does mean every declared evaluator can veto. Mark genuinely advisory ones (`required: false`) explicitly. Load-time validation rejects an empty command, a zero timeout, and a `deeps` entry naming no declared slot.

### Fair roster scheduling

Discovery is alphabetical and the night is capped at `max_repos_per_night`, which used to mean the tail of the roster never dreamed. Selection now orders eligible repos least-recently-dreamed first (then fewest runs, then name) using `workspace/.agentbox/dream-roster.json`, so the cap rotates through the whole roster. A turn is a turn: a `BLOCKED-ENV`, `HANDOFF` or failed night still registers, or a repo with a broken harness would monopolise the schedule. The state is on disk, so a restart does not reset the rotation.

## Witness recipe

Every ledger row carries a compact witness that makes the chain tamper-evident. The binding is a double SHA-256:

```text
witness = sha256_hex( sha256_hex(report) ++ commit )
```

where `++` is ASCII concatenation of the 64-char lowercase report hash and the normalised (trimmed, lowercased, 7–64 hex) commit. A single changed byte in either the report or the commit yields a different witness; the ledger shows the first 12 characters. If the commit is missing or malformed the witness is recorded as `BLOCKED` rather than a bogus hash.

## Evaluator liveness — the #1 failure mode

**Silent no-op evaluators are the single biggest historical failure of the dream machine.** An evaluator that always emits the same output regardless of the code under test gives the LLM constant "evidence", so the night silently no-ops: it produces verdicts that look real but are surface-independent. Two concrete incidents:

* **redblue, night 1** — an evaluator entrypoint that classified as a silent no-op, producing identical output on every run.
* **darwin, ADR-099 (upstream `@metaharness/darwin`)** — a `@metaharness/darwin` entrypoint invoked with the default `--sandbox real`, which is *documented surface-independent*: it emits the same result regardless of the code under test.

The discipline is a hard criterion: **every evaluator entrypoint must provably produce surface-dependent output** — output that changes when the code under test changes. Two ways to satisfy it:

* Wire a real measurement. A `criterion`-style benchmark whose numbers move with the code is surface-dependent by construction.
* For `@metaharness/darwin` entrypoints, **always pass `--sandbox mock` or `--sandbox agent`** — never the default `real`. The `mock`/`agent` sandboxes route the evaluation through the actual code path; `real` is surface-independent and no-ops.

A quick self-check for any entrypoint you add to `evaluatorEntrypoints`: run it against two different commits and confirm the output differs. If it does not, it is a no-op and the night is worthless.

## Operations

**Today (pre-rebuild):** run the loop by hand in a tmux tab —

```bash
dream-engine --loop --agentbox-toml /etc/agentbox.toml
```

**After the next rebuild:** the `[program:dream-engine]` supervisor block runs the loop as a supervised background service (priority 230, background batch tier). `--loop` runs at most one cycle per UTC night inside `window_start..window_end` and exits cleanly if `enabled = false`.

**Manual runs:**

```bash
dream-engine --once                       # one cycle now, ignoring the window
dream-engine --dry-run                     # compile + select only; no dispatch, no LLM
dream-engine --once --target <repo>        # force a specific nominated repo
dream-engine --once --workspace <path> --artefact-dir <path>
dream-engine review import reviews.jsonl --dry-run   # validate human reviews; write nothing
```

### The artefact directory is durable

Night artefacts are written under `workspace/dream-artefacts/<date>-<repo>/` (the default; `[dream_machine].artefact_dir` or `--artefact-dir` overrides it): `report.md`, `manifest.json`, `receipts/`, `gate.json`, `decision.json`, `replay.json`, `candidate.patch` when there is one, and `review.json` once a person has reviewed the night. Fleet files (`failures-*.json`, `harvest-*.md`) sit beside the night folders. The fallback tmux launcher's loop log is written to `workspace/.agentbox/dream-loop.log`, never into this directory, which is committed nightly.

**Nothing may prune this directory** — no tmp cleaner, retention job, disk-space sweep or agent tidy-up. A ledger row is bound to its folder by its witness, `sha256(sha256(report) ‖ baseline revision)`: once the folder is gone the row can no longer be checked, the decision can no longer be replayed, and a human review of that night can no longer be recorded, because the importer refuses any review it cannot match to a witness recomputed from the folder. The directory used to live under `workspace/.tmp`, the container's `TMPDIR`: scratch space that any tool or agent may clear, and no place for evidence. Nights before 2026-10-06 no longer exist. The old path is kept as a symlink to the new one so older binaries keep writing to the durable directory; do not remove it until no running binary predates this default.

**Un-migrated deployments.** supervisord passes no `--artefact-dir`, so a rebuilt engine on a host whose nights are still in the legacy `workspace/.tmp/dream-annexe-artefacts` would otherwise start from an empty directory and could rerun a night. At start-up, and again each time the nightly window opens, the engine checks: if the resolved artefact directory holds no `<date>-<repo>` folder while the legacy directory exists, is not the same directory (for example a symlink to it), and does hold night folders, it runs no night. It logs an error and raises one inbox `alert` (repo `archive`) naming both paths and the migration, `mkdir -p <new> && mv -n <legacy>/[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]-* <new>/`, which also works when the new directory is already an archive checkout. A one-shot `--once` exits 1; the loop keeps running and resumes by itself once the folders are moved.

**The directory is the checkout of a private archive repository.** At the end of every night, after the last cycle and before the governance panel is published, the engine archives it (`services/dream-engine/src/archive.rs`):

- It acts only when the directory is the top of its own git work tree and has a remote. A plain directory, a subdirectory of another repository, or a work tree without a remote is left untouched.
- It first makes sure the checkout's `.gitignore` holds `.lock`, `*.lock`, `*.tmp*` and `loop.log` (the night and ledger locks, atomic-write temporaries, and any loop log), appending only the missing lines and never rewriting the rest, and stops tracking a `loop.log` committed before that line existed. It then stages everything (`git add -A`), commits only when something is staged, with the message `dream night <date>: artefacts of <n> repositories`, and pushes to the branch's upstream, or with no upstream to the single remote under the current branch name. The remote is whatever the checkout has; nothing in this repository names it.
- It never force-pushes. A failed commit or push is logged, journalled and raised as an inbox `alert` (repo `archive`), which tonight's governance publish carries to the panel; the night is never aborted. A commit whose push failed stays local and is pushed by the next successful night; a push rejected because the remote moved on needs the operator to reconcile the checkout by hand.
- Every git call is non-interactive (`GIT_TERMINAL_PROMPT=0`) and time-limited, so a credential prompt or a hung network cannot stall the night. The push runs SSH in batch mode (`ssh -o BatchMode=yes`) only when nothing else chooses the SSH command: a `GIT_SSH_COMMAND` or `GIT_SSH` in the environment, or a `core.sshCommand` the checkout (or account) configures, such as a deploy-key command, is used as is. The commit identity follows [Commit identity](#commit-identity).

Review records (`review.json`) are therefore committed to the private archive with the rest of the night, which is intended: the archive is where reviews are kept.

### Commit identity

The engine commits in three places: candidate worktrees (inside `dream-core`), ledger rows, and the artefact archive. The container account has no global git identity, so a checkout without its own identity failed with `Author identity unknown`, which lost the ledger commit and, worse, made a candidate "not apply" and turned an ACCEPT into BLOCKED-ENV.

`[dream_machine].git_author_name` and `git_author_email` set a **fallback** identity, never an override: the estate deliberately gives checkouts their own identities, and those always win.

- The archive commit resolves the archive checkout's effective `user.name` and `user.email` first, and passes the fallback (`-c user.name=… -c user.email=…`) to that one invocation only when either is empty.
- Commits made through `dream-core` (candidate worktrees, and ledger rows and review fills, which use its `commit_ledger`) take no identity argument. For those, the engine writes a small git configuration file at start-up (`~/.cache/dream-engine/fallback-identity-<hash>.gitconfig`, named by its content). It sets the fallback `[user]` first and then includes the account's real configuration (the inherited `GIT_CONFIG_GLOBAL`, else `~/.config/git/config` and `~/.gitconfig`), and the engine points `GIT_CONFIG_GLOBAL` at it. git reads repository configuration after account configuration, and the account's own files after the fallback, so the fallback only fills an identity nothing else provides. This is a process-wide layer below the repository's settings, not a literal per-invocation flag, because it is the only way to reach dream-core's commits. Because the archive's per-repository check also reads through that layer, a repository that sets only one of the two keys gets the other from the fallback in every commit. A repository that sets a key to an empty value outranks the layer. Its archive commit gets the full fallback pair, but its dream-core commits fail as they would without the engine.
- Unset, the engine logs a warning naming the two keys at start-up, and a commit that fails in a repository with no identity says which keys to set.

## Human review columns

The ledger's `Reviewer` and `Review-minutes` columns record the human side of a night. They are filled **only from an explicit record of a human review**, and otherwise stay empty. They are never derived from a pull request's merge event: agents in this estate open and merge pull requests under the operator's own forge account, so `merged_by` cannot tell a person from an agent, and open-to-merge time is queueing time, not review time. Recording either would present agent decisions as human review. (`dream_core::ledger::review_from_merge` exists upstream; this adapter does not call it.)

**The record.** One review per night, stored as `review.json` in the night's artefact folder (`services/dream-engine/src/review.rs`, schema 1):

| Field | Meaning |
|---|---|
| `schema` | `1`. |
| `night_id` | `<date>-<repo>`; must equal the folder name. |
| `repo`, `date` | Repository directory name (not the forge slug) and night date. |
| `witness` | The night's full 64-character witness, recomputed at import. |
| `reviewer` | Who reviewed (name, login or DID); at most 64 characters, no `\|`. |
| `verdict` | `approve`, `reject`, `needs-changes` or `cannot-judge`. |
| `reason` | One line, at most 240 characters. |
| `confidence` | 1 (guess) to 5 (certain). |
| `active_seconds` | Seconds of active review measured by the tool, or `null` if unmeasured. |
| `decided_at` | RFC 3339; not before the night it reviews. |
| `blind_to_gate` | Whether the reviewer decided without seeing the gate's verdict. |
| `tool` | What produced the review, e.g. `review-desk/1`. |

Unknown fields are refused, so a typo cannot pass silently. A night holds one record: re-importing an identical record is a no-op, and a different one is refused until the existing file is moved aside.

**Import.** `dream-engine review import <file.jsonl> [--dry-run]` (`-` reads standard input) takes one JSON object per line, carrying `repo`, `date`, `witness` (the full witness or a prefix of at least 12 hex characters, so the ledger's short witness is enough) and the review fields above. Each line is validated against its night folder — the witness is recomputed from `report.md` and the frozen manifest's `baseline_revision` — and a missing folder, missing report, malformed field or witness mismatch refuses that line with its line number and the reason, without stopping the others. Accepted lines are written atomically as `review.json` and backfilled straight away. A line whose record was written but whose ledger fill then failed (the ledger stayed locked past the wait, or could not be written) is reported as `review recorded, ledger fill pending`, not as refused: the record stands and the next backfill fills the row. The command exits 1 if any line was refused, else 3 if any fill is pending, else 0. `--dry-run` validates and reports what would be written and filled, and writes nothing. The import (and `review backfill`) refuses to run while a night is in progress, detected by the night-in-progress lock `<artefact_dir>/.night-running.lock` that the loop holds for each night; `--force-during-night` overrides that, and is safe, because ledger edits still wait for the ledger lock.

```jsonl
{"repo":"demo-repo","date":"2026-11-01","witness":"3f1c9a07d2e4","reviewer":"reviewer-a","verdict":"needs-changes","reason":"right idea; the test does not exercise the fix","confidence":4,"active_seconds":300,"decided_at":"2026-11-02T09:30:00Z","blind_to_gate":true,"tool":"review-desk/1"}
```

**Backfill.** Every night starts by running the backfill over all night folders holding a `review.json`, so records written by any tool are picked up; `dream-engine review backfill [--dry-run]` runs the same step by hand. Each record is re-validated exactly as the importer validates (schema, fields, folder name, recomputed witness); a refused record is logged and never fails the night. For a valid record the backfill edits the reviewed repository's ledger (its `ledgerPath`, read from the configuration frozen in the night folder):

- The target row is the single row whose `Date` is the night date and whose `Witness` is the 12-character short witness. No match, or more than one, changes nothing.
- Only the two human cells change, and only when both are empty, so the backfill is idempotent and never overwrites a cell. Every other byte of the file, including escaped `\|` in other cells and line endings, is preserved. The reviewer is escaped as the ledger writer escapes every cell.
- `Review-minutes` is the active seconds rounded to the nearest whole minute (30 s rounds up, so a measured 29 s is `0` and 90 s is `2`). An absent or zero duration leaves the cell empty; a zero is never fabricated. A record without a duration still fills `Reviewer`.
- Rows written at the legacy ten-column width are left alone and never widened; every surviving night folder postdates the twelve-column writer, so no review can match one. When the filled row sits under a legacy ten-column header, the header and divider gain `Reviewer | Review-minutes` so a markdown renderer shows the cells; legacy rows beneath keep their width, which the ledger reader accepts.
- After a fill the ledger file alone is committed locally on the default branch (never pushed), and only when the repository directory is the top of its own git work tree.

**The ledger lock.** An import, the night-start backfill and the engine's own row append all rewrite the whole ledger file, so each takes one advisory lock per ledger (`services/dream-engine/src/ledger_io.rs`). The lock file is `dream-ledger.lock` in the git directory of the work tree holding the symlink-resolved ledger, or a hidden `.<ledger>.lock` beside a ledger outside any repository. The writer re-reads the ledger inside the lock and writes it durably. The night's row goes through dream-core's `append_row` followed by an `fsync`. A fill is replaced crash-safely: temporary file, `fsync`, rename, directory `fsync`. Either way a symlinked ledger is written through and the link kept. The writer then commits through dream-core's `commit_ledger` and only then releases the lock, so two commits never collide on `index.lock`. A writer waits at most five minutes. After that a fill reports `ledger fill pending` (the record stays and the next backfill retries), and the engine's append fails with an error naming the lock file. dream-core's commit is not time-limited, so a git hung under the lock shows up as waiters giving up with that error.

### How the manifest reaches the binary

The binary reads the `[dream_machine]` table (window, the connected node host, annexe dir, model names) from the file passed to `--agentbox-toml`. The image materialises the full manifest at the stable path `/etc/agentbox.toml`, which is what the supervisor block passes. The `environment=` line adds only the Nix-known LLM selection (`DREAM_LLM_PROVIDER`, `ZAI_MODEL`, `LOOM_URL`, `LOOM_MODEL`) so the provider is visible in the supervisor block; secrets are inherited from the entrypoint environment, never written into generated text.

### Environment variables

| Variable | Purpose | Source |
|---|---|---|
| `ZAI_ANTHROPIC_API_KEY` | Z.AI credential (GLM via the Anthropic Messages API). **Secret.** | Entrypoint env — never in the manifest or supervisor block. |
| `DREAM_LLM_PROVIDER` | `zai` (default) or `loom`. Overrides `[dream_machine].llm_provider`. | Supervisor block / shell. |
| `ZAI_URL`, `ZAI_MODEL` | Z.AI endpoint + model override. | Supervisor block / shell. |
| `LOOM_URL`, `LOOM_MODEL` | Loom façade endpoint + model override. | Supervisor block / shell. |
| `RUVECTOR_PG_HOST` / `_PORT` / `_DATABASE` / `_USER` | Memory Postgres address (defaults: the compose service). No password and no DSN: the engine reads the password from the 0600 file below. | Container env. |
| `RUVECTOR_PG_PASSWORD_FILE` | Path of the one password file (default `/run/secrets/ruvector-pg/password`). A missing file fails the store closed, naming the path. | Container env. |
| `XINFERENCE_URL` | Embedding endpoint (default `http://${EMBEDDINGS_HOST}`). | Container env. |
| `RUST_LOG` | Log filter (default `info`). | Supervisor block / shell. |
| `DREAM_SOURCE_*` | Tree-read knobs — see [Tree-read](#tree-read-and-the-single-completion-contract-adr-2114-2026-09-25). | Supervisor block / shell. |

## Roster & standby pruning

Every **eligible** nominated repo dreams **every night**, serially, capped at `max_repos_per_night` (default 5 — cycles run 2–8 minutes, so five fit the window comfortably). Eligibility is read from each repo's own ledger: a repo whose dry streak reaches `prune_dry_streak` (default 5) goes to *standby* and is skipped, with the reason logged. The design intent (rule changed by [ADR-2141](../adr/ADR-2141-extract-the-dream-engine-core-into-a-standalone-permissive-repo.md); the engine used to reset the streak on REJECT, contradicting its own comment):

- **A refuted hypothesis is still no progress.** REJECT and INCONCLUSIVE nights advance the streak; only an ACCEPT resets it. BLOCKED-ENV and HANDOFF neither advance nor reset it, so a broken harness never parks a healthy repo.
- **A stalled harness is announced, not parked.** The same environment failures recurring unchanged on consecutive BLOCKED-ENV nights raise a `HarnessStuck` inbox alert (`dream_core::streak`, failure fingerprints in `failures-<repo>-<hash>.json` in the artefact directory).
- **Standby is reversible, never destructive.** The nomination file and ledger stay untouched. A forced `dream-engine --once --target <repo>` still runs it; an ACCEPT revives it automatically. Fixing the harness gap that caused the streak is the usual revival path.
- Repos beyond the cap are skipped with a warning (alphabetical order); trim the roster rather than living with a permanent skip.

## Nightly digest and the governance panel

After each `run_night` the engine (`src/governance.rs`, `src/digest.rs`; fail-open; `DREAM_GOVERNANCE=0` pauses panel publishing and answer ingestion, `DREAM_DIGEST=0` pauses the digest — independent switches) does two things as **JunkieJarvis** (`JUNKIEJARVIS_PRIVKEY_HEX` from agentbox `.env`), NIP-42 authenticated on the live forum relay:

1. **Publishes decisions** to the governance panel: one kind-31400 panel (`d` = `dream-machine`) and one kind-31402 case per open inbox item (`d` = `dream-<item id>`, `a` = `31400:<jarvis>:dream-machine`). The relay admits these only from keys in its `agent_registry`, so JunkieJarvis must be registered there. At the start of the next night the engine reads the admin-signed kind-31403 decisions back and resolves the items (approve → answered; for an alert, acknowledged; reject → answered with the reason; amend → answered with the operator's text; delegate → stays open).
2. **Posts the digest** as a kind-42 topic root in the dreamlab zone's **chat with agents** section, composed from the night-health record rather than ledger verdicts alone. Every outcome is stated — ACCEPT/REJECT, INCONCLUSIVE, BLOCKED-ENV, HANDOFF, FAILED — and a night with nothing eligible lists the parked roster. (The retired `scripts/dream-night-digest.mjs` counted only ACCEPT/REJECT/INCONCLUSIVE rows and reported "No dream cycles ran tonight" from 14 to 25 September 2026 while repos were failing dispatch or all parked.) It ends with the number of decisions waiting and a link to the panel.

**Encrypted dreamlab zone (forum ADR-2016, `src/zone_crypto.rs`).** When `ENCRYPTION_ENABLED` is exactly `true` and the digest section's zone (`zone4-chat-with-agents` → `zone4` by the kit's section resolver) is `"encrypted": true` in `ZONE_CONFIG`, the relay refuses plaintext there, so the digest is NIP-44 v2 encrypted (`nostr_bbs_core::nip44`) to the latest zone-key epoch JunkieJarvis holds and tagged `["zk", zone, epoch, zone pubkey]`. With no key it is **not posted** (never plaintext): the status reads `digest: skipped — no zone key …`, lands in `dream-last-night.json` as `digest`, and raises an inbox alert that reaches the governance panel. Both settings are read from the environment, else the agentbox `.env` (same lookup as the JS agent). Keys come from the 0600 key file `$WORKSPACE/.agentbox/zone-keys.json` (override `ZONE_KEYS_FILE`; never in git), written by the JunkieJarvis agent when an admin grants it the zone key — format `{"version":1,"owner":"<JunkieJarvis pubkey>","keys":[{"zone","epoch","secret","pubkey","granted_by","received_at"}]}`; a file owned by another identity is ignored.

**Sealed originals (forum ADR-2017, readers only).** Plaintext history written before a zone was encrypted is migrated by the kit's `nostr-bbs-zone-migrate` into *sealed originals*: an admin-signed kind-42 tagged `["e", <channel>, "", "root"]`, the usual `zk` tag and `["sealed", <original id>, "1"]`, whose `created_at` equals the original's and whose NIP-44 v2 content (migrator key × zone key) is the **original signed event** as JSON with exactly the seven NIP-01 fields (wire format owner: `nostr_bbs_core::sealed`). The JS readers open them in `management-api/lib/zone-keys.js` `readOutcome`: after decryption the inner event must be kind 42, pass nostr-tools `verifyEvent` (id + BIP-340 signature), match the `sealed` tag's id, carry no `zk` tag, sit in the outer event's channel and share its `created_at`; any failure is `failed`, never partially trusted. Success returns `{ type: 'decrypted', text, sealed: <inner event> }` (for every other outcome the `sealed` property is absent), and both callers — the JunkieJarvis channel path and `scripts/dream-forum-suggestions.mjs` — take author, id, `created_at` and reply tags from `out.sealed || ev`, so restored history is attributed to its real author, never the migrator; the nightly tenant also dedupes a plaintext original against its sealed copy by id until the purge. The sealed envelope exposes only the channel e-tag, so a sealed thread post is found by channel, not by `#e`/`ids` queries on the original id. The Rust digest (`src/zone_crypto.rs`) only writes and has no read path, so it needs no change.

Governance shape (operator decision, 2026-08-15): **the digest is visibility, not approval**. Authority stays native — git gates code changes (a dream ACCEPT stages a branch/PR; a human merges), and the 31402/31403 forum broker gate governs boundary-crossing proposals (ontology, shared infra). ACCEPT deliberately triggers no automation: it is an evidence verdict, and keying permissions off it would create a verdict-inflation incentive. An operator-delegated agent sweep (`/dream sweep`, ADR-2197) may merge dream PRs on non-live repos, but that is an agent session acting on its own reading of the change under delegation, not engine automation: the engine still merges nothing, and ACCEPT confers no permission.

- **Style**: plain English — firm conclusions first, then inconclusive nights, then repos the harness could not evaluate, a reliability note, cap-deferred repos, the decisions line and the standing "nothing merges without a human" footer.
- **Delivery is verified, not assumed**: the CF worker relay has been observed OK'ing an event and never persisting it. The engine reads its own event back by id and republishes once; it reports `published+verified` or `NOT VERIFIED` honestly.
- Routing overrides: `DREAM_RELAY` (legacy `DREAM_DIGEST_RELAY`), `DREAM_DIGEST_CHANNEL`, `DREAM_DIGEST_SECTION`, `DREAM_GOVERNANCE_URL`; key file `AGENTBOX_ENV_FILE`; inbox file `DREAM_INBOX_PATH`; zone encryption `ENCRYPTION_ENABLED`, `ZONE_CONFIG`, `ZONE_KEYS_FILE`.
- Manual: `dream-engine digest [--date YYYY-MM-DD] [--dry-run]`, `dream-engine governance publish|ingest [--dry-run]`, or `/dream digest`.

## the connected node hygiene & VRAM runbook

**Annexe cleanup is automatic.** Each successful cycle removes its own night dir on the connected node (`rm -rf <annexe>/<date>-<repo>`) once the report, ledger row, witness, and memory write are all control-plane side; failed cycles keep the dir for debugging. A retention sweep before the node-health gate removes any night dir older than 3 days, so debug leftovers cannot accumulate either. Nothing on the connected node is a source of truth — every dir under the annexe is disposable at any time.

**Freeing VRAM for GPU work on the connected node.** The `loom-model` container (Qwen4-35B-A3B) holds ~45 GB across both Quadro RTX 6000s while running. To run GPU code on the connected node:

```bash
ssh ${CONNECTED_NODE_SSH} "bash -lc 'docker stop loom-model'"   # frees VRAM (~2 min to stop)
# ... run GPU workload ...
ssh ${CONNECTED_NODE_SSH} "bash -lc 'docker start loom-model'"  # model reload takes a few minutes
```

Use `docker stop`, **not** `docker pause` — pause freezes the processes but leaves VRAM allocated. While `loom-model` is down:

- The `loom` façade stays up and degrades gracefully (`/health` reports `backend_reachable: false`).
- Dream cycles on the default `zai` provider are unaffected.
- The darwin `ruvllm` mutator **silently no-ops** (returns parent code unchanged) — a darwin receipt whose variants are all byte-identical to baseline during a VRAM window is this, not a defect. Prefer scheduling GPU work outside the nightly window (01:00–05:00 UTC).

Verify state before and after: `nvidia-smi --query-gpu=memory.used,memory.total --format=csv,noheader`.

## Legacy `.mjs` fallback

`scripts/dream-machine-nightly.mjs` is the original Node orchestrator. It takes no ledger lock (its `appendLedgerRow` rewrites the ledger whole), so never run it alongside the engine or a `review import`. It is retained as a manual fallback and rollback path only — the supervised, first-party path is the Rust `dream-engine` binary. Reach for the `.mjs` script only if the binary is unavailable; new behaviour lands in the crate.

## Related

* [ADR-052 — the connected node annexe execution plane](../archive/adr/ADR-052-dream-machine-hp-annexe.md)
* [ADR-2114 — candidate diffs are written against engine-read source](../adr/ADR-2114-dream-candidate-diffs-against-engine-read-source.md)
* [Architecture overview](architecture.md) — manifest → flake → image → runtime
* `lib/dream-engine.nix` — the buildRustPackage derivation
* `services/dream-engine/` — the AGPL-3.0 adapter crate (hermetic tests; the moved ones are accounted for in the [extraction ledger](dream-engine-extraction-ledger.md))
* [ADR-2141 — extract the dream engine core into a standalone permissive repo](../adr/ADR-2141-extract-the-dream-engine-core-into-a-standalone-permissive-repo.md)
* [`DreamLab-AI/dream-engine`](https://github.com/DreamLab-AI/dream-engine) — the permissive core (`docs/concepts.md`, ADR-DE-001 to 006); consumed from crates.io at `=0.1.0`
