---
name: weight-space-programming
description: "Propose, evaluate, apply and withdraw declared edits to a model's weights with the wsp Rust crates: a revision registry, paired before/after evidence bound to both model hashes, per-owner corrections that withdraw exactly, an evidence-route policy and an offline gated routing-head loop. Use for 'owned edit', 'withdraw this correction', 'did the edit regress anything', 'fit a routing head from routing errors' or planning a reviewable weight experiment. Not for identifying or diffing model files (selvedge), GPU fine-tuning or GGUF export (unsloth) or general PyTorch training (pytorch-ml)."
license: MIT
status: foundation
related_skills: [selvedge, unsloth, system-one, pytorch-ml, visioncraft]
---

# Weight-space programming

Weight-space programming treats a change to a model's weights as a **declared, reviewed, reversible edit**: someone states what should change, a candidate is built, the same cases are run before and after, a person approves a specific hash, and the change can later be withdrawn without disturbing anyone else's.

The `wsp-*` crates are a small laboratory for that lifecycle. They work on a small dense model held in a SQLite registry, where exact withdrawal can be proved exhaustively. They do **not** edit a language-model checkpoint. Real weight files are the `selvedge` skill's subject, and fitting a real adapter is the `unsloth` skill's.

| Question | Use |
|---|---|
| Which bytes is this model file, what changed between two files, who approved the one being served? | `selvedge` |
| How do I fine-tune a model or export a GGUF? | `unsloth` |
| How should an edit be proposed, evidenced, approved and withdrawn, and does the method hold on a model small enough to check exactly? | this skill |

## Before you start

1. Find the checkout: a directory holding `crates/wsp-cli`. The crates are not on crates.io, so the skill needs that checkout and a Rust toolchain with cargo (or prebuilt `wsp-cli` and `wsp-route` on PATH). Ask the user where it is if it is not obvious. The repository is private, so its absence is a blocker to report, not something to work around by rewriting the tools.
2. Build and test from its root. The root workspace and Selvedge build separately.

```sh
cargo test --workspace --locked
cargo build --release --locked -p wsp-cli -p wsp-route
```

3. Read the repository's own `README.md` and `lab/README.md` for the current state. They are the authority; this skill is the method and the command shapes.

## The edit lifecycle (`wsp-cli`)

Every command takes the registry database first. Use a fresh directory for each independent registry.

```sh
wsp-cli <db> init '<owners-json-array>' <ceiling>          # revision 0
wsp-cli <db> show [REV]                                    # head, or a historical revision
wsp-cli <db> export REV                                    # the model's canonical JSON
wsp-cli <db> preview REV '<action-json>'                   # the candidate, nothing written
wsp-cli <db> evaluate REV '<action-json>' <cases.json>     # paired evidence, nothing written
wsp-cli <db> apply OP REVIEWER REV '<action-json>' APPROVED_HASH
```

An action is `{"set":{"owner":"<name>", ...}}` to declare an owner's correction or `{"withdraw":"<name>"}` to remove it.

Work in this order and do not skip a step:

1. **Preview** the action against the revision it was prepared for.
2. **Evaluate** it on a case file. The receipt binds the case sequence and both model hashes and counts cases as fixed, regressed, correct in both or wrong in both. Choose cases that sit on both sides of the intended change and include an owner the edit should not affect. A case file addresses owners by **index in the order given to `init`**, not by name, so a reference panel written for another owner order silently tests the wrong owner. Check the indices against `show` before evaluating, and read a regression on an owner the edit should not touch as an index mismatch first. A handful of boundary cases is a narrow check; say how many cases there were.
3. **Show the evidence to the person approving.** `apply` takes the candidate hash they agreed to. Ask for it or have them confirm the value you display. Never read it out of the evidence file and pass it straight through; that removes the review the hash exists to bind.
4. **Apply** with an operation identifier. If nobody is available to confirm, stop here: give the exact `apply` line with the full hash and say plainly that nothing has been committed. The same identifier with identical arguments returns the original revision, so a retry after a timeout is safe. A reused identifier with different inputs, a stale revision or a mismatched hash is refused; re-read the head and prepare again.
5. **Withdraw** through the same preview, evaluate and apply steps. A second owner's later declaration survives the first owner's withdrawal. Earlier revisions stay inspectable.

The reviewer name is a label the operator typed. Nothing is signed. Say so whenever you report who approved a change.

## Evidence routing (`wsp-route`)

Often the cheaper fix is to change what a fixed model is shown rather than its weights. `wsp-route` fits a policy that picks a route for a question (answer directly, load a skill, or query a knowledge graph), and can execute it.

```sh
wsp-route fit <panel.json> <responses.jsonl> > policy.json
wsp-route select policy.json '<question>' [--family graph|procedure|direct]
wsp-route ask policy.json '<question>' [--family ...] --skill <path/to/SKILL.md> ...
wsp-route relation '<subject>' <edge>
```

`fit` and `select` run offline. `ask` and `relation` call a model and a graph service, whose addresses come from `WSP_LOOM_URL`, `WSP_MODEL_URL` and `WSP_MODEL`. Check where those point before running `ask`: the question text is sent there.

Run this comparison before proposing any weight edit. An edit is worth its review cost only where the best evidence-only arrangement still fails.

## Offline routing-head loop (`wsp-dream`)

`wsp-dream` fits a small routing head from labelled past routing errors and offers each candidate to a paired development gate: old and new are scored on the same prompts, the candidate needs a positive paired margin, and a net loss on any single route vetoes it. A rejected candidate leaves the accepted weights as they were.

```sh
cargo run --locked -p wsp-dream -- <graph-questions.jsonl> <skill-routing-cases.json>
```

This is where the estate's skill selector and this toolkit meet: the second input is a labelled skill-routing case file of the kind the `system-one` skill's routing evaluation uses. Three rules when using it for that:

- The head chooses between three routes (load a skill, answer directly, query the graph). It does not choose between individual skills, so it cannot separate two skills that are confused with each other; that needs a description edit, and comes first.
- Ask for the labelled error log before planning. Small samples settle little: the repository's `research/measurement.md` gives the paired-test power for a given number of cases, and a few dozen pairs will usually come out inconclusive.
- Run the loop yourself and report your own numbers with the input files' hashes. Figures quoted in a README may be from an earlier run.
- Keep a confirmation split the loop never sees, and report the retained baseline's score on it beside any candidate's.
- A retained baseline is a result. Report "the gate rejected every candidate" plainly instead of loosening the gate.
- Compare three arms on the same cases: the current router, an edited skill description alone, and the weight update alone. A description edit is usually the smaller change and is reviewed as text.

## What you may and may not conclude

| Result | It means | It does not mean |
|---|---|---|
| The receipt shows fixed cases and no regressions | On those cases, the candidate did better and no worse. | The edit is safe on cases nobody supplied. |
| Withdrawal restores the expected bytes | In this small model, the other owners' edits are untouched. | The same holds for an adapter fitted to a language model. |
| The gate retained the baseline | No candidate beat it under the stated margin. | That weight edits cannot help; only that these did not. |

Never describe a result from the small laboratory model as a result about a served language model.

## Taking an edit to a real model

No command in this workspace does that. The route, when the work reaches that point, runs through the other two skills:

1. Record the base file with `selvedge` before anything else.
2. Fit the adapter in the `unsloth` sidecar, with the job's script, dataset and seed recorded.
3. Make a manifest of the result, diff it against the base, attach a receipt, and promote it through the Selvedge ledger with a person's approval of the root.

Report two things separately. First, what exists today: `selvedge` manifests, diffs, receipts and the ledger; the `unsloth` sidecar where the host runs one; and nothing that automates the three steps end to end or carries an owned edit into a checkpoint. Second, which steps were actually carried out in this piece of work and which were not. A plan that stops at step 2 has produced an unrecorded candidate.
