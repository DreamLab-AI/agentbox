---
id: ADR-2088
title: JunkieJarvis grills the author before acting on an unclear forum item
date: 2026-09-15
decision_status: accepted
implementation_status: complete
activation_status: live
supersedes: []
superseded_by: []
verified_commit: 8cf7572b1537b1893ae0acac731f2c562710dc95
verified_paths: [management-api/lib/junkiejarvis-clarify.js, management-api/lib/junkiejarvis-agent.js, management-api/lib/jj-items.js, management-api/lib/jj-investigator.js, management-api/lib/jj-escalate.js, management-api/lib/jj-governance.js, tests/sovereign/jj-investigator.test.js, tests/sovereign/jj-approval.node-test.js, management-api/server.js, scripts/dream-forum-suggestions.mjs, scripts/run-junkiejarvis.cjs, tests/sovereign/junkiejarvis-clarify.test.js, tests/sovereign/junkiejarvis-dm-send.test.js, tests/sovereign/dream-forum-suggestions-jj-gate.test.js]
owner: jjohare
review_trigger: any change to the clarity signals, MIN_SPECIFICITY, the 7-day expiry, or the forum-suggestions ingest path; any change to the investigator sandbox (snapshot, OpenCode permissions, child environment), the probe allow-list, or the escalation approval rule, including who may approve, the admin lookup, and what a governance card may carry
repo: agentbox
---

# ADR-2088 — JunkieJarvis grills the author before acting on an unclear forum item

## Scoped rebuild verification — 2026-12-03

Reviewed through `f571a7d63eb30e35f6e06b75ead542e6bc98caab`: `management-api/lib/junkiejarvis-agent.js`.
The delta limits the endpoint gate to tracked/non-ignored source (historical
build checkouts and backup data stay untouched), fails closed on Git errors,
redacts malformed provider endpoints, and corrects a faucet-runner comment.
Five gate regressions, 87 mocked forum-agent tests, the manifest crate suite,
45 agent and 25 supervisor checks, custody and skill lint pass. Effective
Compose relay values are v2; a WebSocket handshake succeeds without sending
an event. The faucet CLI supports asset/units flags; no test grant is issued.
No port, role, memory geometry, key, grant policy or activation invariant is
changed by these fixes. Existing status axes and acceptance limits remain;
this source check does not claim live activation or an end-to-end payout.

## Scoped forum-v2 relay verification — 2026-12-01

Reviewed the governed delta through `9588fda5997abaf3224c73428852fa9c5860b363`: `management-api/lib/junkiejarvis-agent.js`, `scripts/dream-forum-suggestions.mjs`. The change repoints every forum consumer from the retired v1 workers to the v2 workers (`forum_relay_url`, `forum_auth_api`, the governance and poker relay values, code defaults, identity-port relay allow-lists), adds the `check-no-v1-forum-endpoints` invariant and corrects the JunkieJarvis start-up log's brain label. Nothing this record governs (ADR-2088 — JunkieJarvis grills the author before acting on an unclear forum item) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped source check — 2026-11-14

Reviewed at `0b97c79c2a2cab3a72e165a8110fc89392611014`. Only server.js changed, in a Swagger description and the session-boundary registration comment. The clarity assessment, reply matching, expiry, DM construction and forum-ingest registration are unchanged. This source review sent no DM and made no forum-ledger change; existing acceptance limits are retained.


## Scoped source re-verification — 2026-11-03

Forum and Jarvis use purpose-bound custody under isolation, retaining
clarification and reply-author matching. Calendar creation refuses active
encrypted zones and uses request-scoped IDs. W3b delegation, quotas and
content-policy gaps remain open.

Evidence: [rebuild verification receipt](../estate-closeout/adr-reverification-2026-11-03.md).
This verifies the scoped source amendment, not new whole-record runtime
acceptance. Decision, implementation and activation statuses are unchanged.

## Context

The nightly forum-suggestions tenant (`scripts/dream-forum-suggestions.mjs`) mines the
community feature-suggestions thread, triages each new post with GLM-5.3, queues the
verdict as a dream-cycle handoff and replies in-thread as JunkieJarvis.

Every post got triaged, however thin. "it's broken, please fix" produced a confident
verdict, a ledger row and a public reply — all of it a guess at what the member meant.
The triage brain cannot ask a question; it can only decide. So an under-specified item
either consumed an engineering night on the wrong thing or was rejected for vagueness the
member was never given the chance to fix.

## Decision

**An item whose actionable detail is unclear is never acted on.** Before triage, the
post passes `assessClarity` in `management-api/lib/junkiejarvis-clarify.js`. It fails
when any of four deterministic signals is absent: reproduction steps (required only of
something that reads as a defect report), a named surface or platform, an unambiguous
target, or a composite specificity score at or above `MIN_SPECIFICITY`. No model is
consulted — the gate must give the same verdict for the same text, every night.

**A failing item earns a DM, not a verdict.** JunkieJarvis sends the author 1–3
concrete questions — one per missing signal, in the fixed priority order repro → target →
surface → specificity — as a NIP-17 DM gift-wrapped per NIP-59.

**The item is parked, visibly.** It is recorded as `awaiting-clarification` in the
tenant's state file with the question set, the author's pubkey and the DM's event id, and
a matching row lands in `docs/dream-cycle/FORUM-SUGGESTIONS.md` so a human reading the
ledger sees what was asked and why nothing happened.

**It resumes only on a reply from that pubkey.** An inbound gift wrap is matched to a
parked item by author, plus either an e-tag reference to the clarification DM or a
timestamp after it; the oldest parked item wins when an author has several. The reply is
appended to the original text and **the same clarity check is re-run**. Replying is not a
free pass: a waffly reply leaves the item unclear.

**One DM per item, ever.** An item that has been asked once is never asked again, whatever
its status. A member is grilled, not nagged.

**Seven days of silence expires the item to `stale`.** A stale item is neither acted on
nor re-asked, and a late reply cannot revive it.

**Gift-wrapped DMs are built in exactly one place — on this surface.**
`sendGiftWrappedDm` was lifted out of `JunkieJarvisAgent._sendDm` (which now delegates to
it) and exported, with `unwrapDmRumor` as its mirror. The tenant reuses both. No
cryptography was written here: `nip59.wrapEvent`/`unwrapEvent` from `nostr-tools` do the
sealing, as before. This is deliberately a claim about the JunkieJarvis surface only —
`per-user-agent.js`, `nostr-live-mirror.cjs` and the nostr-gateway each still hold their
own `nip59` call site, and consolidating them is work this ADR does not do.

**Gated by `[sovereign_mesh].junkiejarvis_clarify_before_acting`, default `true`**, with
`JUNKIEJARVIS_CLARIFY_BEFORE_ACTING` as the runtime override per the mesh convention
(ADR-030). It is a flat key inside the existing section, not a `[junkiejarvis]` table:
`agentbox.toml` is read by a line-based parser with no inline tables
(`management-api/adapters/manifest-loader.js`), and a top-level table would repeat the
gate-key misalignment ADR-028 had to correct.

**Scope: the ingest path only.** The agent's live DM and kind-42 mention paths answer
freely, unchanged. Interrogating someone mid-conversation would be the wrong behaviour;
this gate exists because the *nightly* path acts without a human in the loop.

## Consequences

- Throughput drops on purpose. A thread of one-line suggestions now produces DMs and
  parked rows instead of handoffs. That is the point: the ledger stops carrying rows
  nobody can act on.
- The gate is heuristic and will be wrong at the margin. A terse but perfectly clear
  suggestion can draw a question, and a verbose vague one can slip through. The failure
  mode was chosen deliberately: a needless question costs a member ten seconds, a wrong
  action costs an engineering night. The signals are four small named predicates with
  table tests, so tuning is a reviewable edit rather than prompt archaeology.
- The tenant now reads inbound gift wraps addressed to JunkieJarvis on every run. This
  is an authenticated read on the existing bridge with the existing key — no new door —
  but it does mean the nightly job decrypts DMs it did not previously look at. Wraps that
  match no parked item are discarded without inspection beyond the match.
- `MIN_SPECIFICITY = 0.45`, `MAX_QUESTIONS = 3` and the 7-day expiry are numbers, not
  principles. They are named exported constants, asserted directly by tests.
- A member who never replies gets no outcome at all — no reply in-thread, no rejection.
  Silence in, silence out. If that proves unkind in practice, the honest fix is a
  `stale` in-thread notice, which this ADR does not ship.

## Verification

Against the uncommitted working tree, with `jest` from `management-api/`:

- `junkiejarvis-clarify.test.js` — `assessClarity — table`: ten labelled cases covering a
  vague one-liner, a pronoun-only target, repro-without-surface, surface-without-repro, a
  complete bug report, a clear feature suggestion, an over-terse suggestion, empty and
  whitespace-only content, and long rambling with no concrete anchor.
- `is deterministic — same input, same output` and `never throws on malformed input`
  (null, undefined, `{}`, non-string content, a bare string) — the gate is total.
- `MIN_SPECIFICITY is the documented threshold` — the floor asserted on both sides.
- `question order follows the fixed priority repro > target > surface > specificity` and
  `is deduplicated and stable`.
- `rate limit: one clarification DM per item` — a second `openClarification` leaves
  `dmCount` at 1 and the original DM event id in place.
- `expireStale flips to stale exactly after 7 days, not before`, and
  `applyReply on an expired item does not resume it`.
- `matchReplyToPending` — by pubkey, by e-tag from an older clock, rejecting a different
  pubkey, rejecting a pre-DM reply, rejecting clarified/stale items, and
  `picks the OLDEST matching pending item when the author has several`.
- `clarify-before-acting lifecycle` — the whole sequence: unclear → DM → parked → reply →
  clear → actionable; `silence for 7 days ends in stale, never in action`; and
  `a reply that is still vague does not unlock action`.
- `junkiejarvis-dm-send.test.js` — `wraps a kind-14 rumor p-tagged to the recipient and
  publishes it raw` (the wrap is published with a pass-through signer, never re-signed),
  `fails open: a publish error returns null rather than throwing`, and the four refusal
  cases; plus `unwrapDmRumor` returning the rumor and failing open to null.
- `junkiejarvis-agent.test.js` passes unchanged, which is the evidence that lifting
  `_sendDm` into `sendGiftWrappedDm` preserved the agent's DM behaviour.

`activation_status: staged` (2026-10-02) — the nightly tenant runs and the gate holds every unclear
post, but no author is grilled while `[sovereign_mesh].junkiejarvis = false`: the DM leg waits
for JunkieJarvis to be switched on (owner decision 2026-10-02, Q10; see the Disposition). The
checkout now sets `junkiejarvis = true` (R1); the running box reads the manifest baked into
`/etc/agentbox.toml`, so the DM leg goes live at the next image rebuild.

## Disposition — 2026-10-02

- **Suitability:** fits
- **Priority:** P1 — this cycle (settle the proposed-ADR census, TODO "Proposed decision records")
- **Why:** The gate is in effect even though `activation_status` says otherwise. The dream engine runs `scripts/dream-forum-suggestions.mjs` (`services/dream-engine/src/engine.rs:328`), the clarify gate defaults on (`agentbox.toml:64`), and `docs/dream-cycle/FORUM-SUGGESTIONS.md` carries four `awaiting-clarification` rows (`f818f07ec` 2026-09-25, `12532c7b2` 2026-10-01). `[sovereign_mesh].junkiejarvis = false` (`agentbox.toml:51`) switches off the live agent, not the nightly tenant, so the record's statement that "the forum agent and its nightly tenant are not live" is overtaken.
- **Next:** Ready to accept on those ledger rows. Correct `activation_status` from `inactive` to `live` when it is accepted. **Accepted — owner decision 2026-10-02, Q8**, but `activation_status` is set to `staged`, not `live`: the ledger rows above were the Q10 bug, and once it was fixed no author is grilled while `junkiejarvis = false` (the hold leg runs nightly; the DM leg waits for JunkieJarvis).
- **Bug fixed — owner decision 2026-10-02, Q10:** the four DMs above were not intended. They were sent because the container env carries `JUNKIEJARVIS_ENABLED=true`, and the tenant honoured only the clarify gate, never the JunkieJarvis gate. The live agent's start rule (`management-api/server.js:1399-1405`) is "env beats manifest", so it started too ("junkiejarvis: started", 2026-10-02 14:57Z). The tenant now asks `junkiejarvisEnabled()` (`management-api/lib/junkiejarvis-clarify.js`) before any clarifying DM. That reads ADR-030 D2's "requires both" as: an explicit `junkiejarvis = false` wins over the env, `true` can be vetoed by `JUNKIEJARVIS_ENABLED=false`, and with the key absent the env decides. With the gate off, an unclear post is **held**: no DM, no ledger row, not parked, not marked replied, so it is asked once JunkieJarvis is on. Test first: `tests/sovereign/dream-forum-suggestions-jj-gate.test.js` runs the real script against stub relay and signer modules; it was red (DM sent with `junkiejarvis = false`) before the fix. The engine runs the script from the checkout (`services/dream-engine/src/engine.rs:326-328`), so the fix needs no rebuild. Still open: the tenant's public in-thread replies and the live agent itself still follow the env, and changing them is a separate decision.
- **Manifest is the only switch — owner decision 2026-10-02, R1:** `junkiejarvis = false` was wrong; `agentbox.toml` now sets `junkiejarvis = true`, and the `JUNKIEJARVIS_ENABLED` override is gone. `junkiejarvisEnabled(manifest)` (`management-api/lib/junkiejarvis-clarify.js`) is `[sovereign_mesh].junkiejarvis === true` and reads no env; `management-api/server.js` uses it for the live agent, `startJunkieJarvis({ manifest })` (`management-api/lib/junkiejarvis-agent.js`) checks it instead of the env, `scripts/run-junkiejarvis.cjs` loads the manifest rather than forcing the env on, and `.env.example` no longer lists the variable. This closes half of the "still open" item above: the live agent and the tenant's clarifying DMs both follow the manifest. The tenant's public in-thread replies were never gated by JunkieJarvis at all (they read neither the env nor the manifest; `scripts/dream-forum-suggestions.mjs` checks `jjOn` only before a DM); gating them is still a separate decision. It replaces archived ADR-030 D2's "env var is the runtime override" for JunkieJarvis (the archive is frozen, so the record is amended here). Tests first: the manifest-decides, env-ignored cases in `tests/sovereign/junkiejarvis-clarify.test.js`, `tests/sovereign/junkiejarvis-agent.test.js` and `tests/sovereign/dream-forum-suggestions-jj-gate.test.js` were red before the change. Effect needs an image rebuild: `/etc/agentbox.toml` and management-api are baked into the Nix store; until then the running agent still starts from the host `.env`'s `JUNKIEJARVIS_ENABLED=true` and the tenant still holds DMs on the baked `false`.

## Re-verification — 2026-10-02 (`66425f9bd07206fe6e8f7215625ece1aa7e31eb8`)

Tripped by `management-api/server.js`, whose change is one added mount block for
`routes/chain.js` (`/v1/chain/info`, ADR-2098 amendment) after the URI resolver. No line of the
JunkieJarvis start path changed; it moved down by thirteen lines (`junkiejarvisEnabled(manifest)`
is now at `management-api/server.js:1410-1411`). `tests/sovereign/` under jest (56 suites, 854
passed, 3 skipped), including the three JunkieJarvis suites this record governs, pass at this
commit. Decision and status unchanged.

## Re-verification — 2026-10-02 (`6db0ffc8df1e708047c210353f730d1f0427553d`)

Tripped by ADR-2097 (the sidestr payment rail). `management-api/server.js` registers `routes/chain-payments` after the chain identity route; no hook, auth-skip entry or existing route changes. Nothing this record governs is touched, and the decision holds unchanged.
Re-verified by `git diff 66425f9bd..6db0ffc8d -- <verified_paths>`; no re-implementation was needed.

## Re-verification — 2026-10-02 (`e434a7a596a3a0518c51b7da107d6e0831891910`)

Tripped by the sidechain health and witness change. `management-api/server.js` changes only in `GET /ready`. It now probes each enabled sidestr chain's tip age and lists a stale one under a non-blocking `degraded` array (ADR-2103 interim receipt amendment). The JunkieJarvis wiring and the clarify path are unchanged. The three governed JunkieJarvis suites pass (70/70 within the 99-test jest run). Decision and status unchanged.

## Re-verification — 2026-10-03 (`275e12356319a9630846656580d497d53de3d38c`)

Tripped by custody X-1 step 1, W2 (`custody/w2-env-scrub`: `0965a9c8c`, `042115499`, `275e12356`; bypass 3, ROLE secrets out of PID 1's environment). `management-api/lib/junkiejarvis-agent.js` (`readPrivHex`) and `scripts/dream-forum-suggestions.mjs` read the JunkieJarvis key through the ROLE-secret loader. Flag off: the same read (the jj-gate suite passes 3/3, the agent and dm-send suites unchanged). **Consequence under the flag with W1:** the key file is `ab-identity` 0400, so the devuser agent finds no key and does not start (fail closed) until it signs through the identity port (`forum_event`, W3b). The grill-before-acting behaviour is untouched. The decision holds.
Re-verified by `git diff e434a7a59..275e12356 -- <verified_paths>`. No re-implementation was needed. The image is unverified until the owner's rebuild.

### Re-verification — 2026-10-03 (ruflo memory governed, 1fc26c786)

`275e12356..1fc26c786`: one governed change, `management-api/lib/junkiejarvis-agent.js` (`658085870`): the inner-rumor dedup becomes `rumor.id && this._dedup(rumor.id)`, so a rumor sealed without an `id` (the nostr-bbs kit before its rumor-id fix seals the bare unsigned template) is no longer counted as already seen; the wrap-id dedup still bounds replays. Before this, every such DM was dropped before the clarify gate saw it; now it reaches `_handleDm` and the grill-before-acting path like any other. The other seven governed paths did not move. The decision — grill the author before acting on an unclear item — is not altered; it now applies to kit-sent DMs that previously never arrived. The clarify, dm-send and jj-gate suites pass under Jest (3 suites, 70 tests) at HEAD. Re-verified by `git diff 275e12356..1fc26c786 -- <verified_paths>`.

## Disposition — 2026-10-17 (ledger is the second record of "asked once")

- **Observed:** the tenant's state file (`$WORKSPACE/.agentbox/dream-forum-suggestions.json`) was reset on 2026-10-12. With `repliedEventIds` and `clarify.pending` empty, nights 10-13..10-17 re-asked 29 already-triaged items, 8 per night, breaking "one DM per item, ever".
- **Fix:** `scripts/dream-forum-suggestions.mjs` now reads `docs/dream-cycle/FORUM-SUGGESTIONS.md` (`ledgerKnownIds`) and treats every event with a row — any decision — as handled before the state file is consulted. The only exception is an item parked with a reply in hand (`clarified`), which proceeds as before. Regression: `tests/sovereign/dream-forum-suggestions-jj-gate.test.js` (6/6).
- **State repair:** the 29 erroneous parked entries were set to `stale` by the operator so a late reply cannot revive them.
- **Still open:** what reset the file. Nothing in the repository writes that path except the tenant; the 10-12 ab-p6 landing (#24) and 10-13 HP overlay retirement (#26) are the nearest changes. Status fields unchanged.



## Re-verification — 2026-10-21

The identity addition accepts signed epoch tickets against an explicit group binding and store owner, subscribes to the optional inbox recipient, and authenticates the seal before routing. Key material never reaches the model; all 47 zone-key tests pass. Proxy authentication and clarification matching are unchanged. Manifest validation, the 95 catalogue gates, 45 agent-reconciliation checks and 25 role-supervisor checks pass. This is source verification; image activation and live checks remain separate deployment evidence.

## Close-out 2026-10-30 — staged → live

The DM leg was waiting for the rebuilt image to bake `junkiejarvis = true`. On the running image:
- `grep -n '^junkiejarvis' /etc/agentbox.toml` → `50:junkiejarvis = true`; `:63 junkiejarvis_clarify_before_acting = true`.
- `/var/log/management-api.log`, 2026-10-30T14:22:47Z (pid 446): `junkiejarvis: started` (provider ollama), `junkiejarvis watching — gift-wrapped DMs (#p) + kind-42 mentions`, `junkiejarvis published kind-0 profile`.
- `management-api/lib/junkiejarvis-clarify.js` and `junkiejarvis-agent.js` in the image are byte-identical to `e786197ccb9f56c638d4b0181e77f33ab38b7db9`.
No clarifying DM was triggered for this close-out; the gate logic is covered by the tests above.

## Re-verification — 2026-10-31 (`1e41b64b624af97cf49771d08da82fbf3743acbd`)

Tripped by the W8 ADR-sprint changes. Governed-path delta since `161392193`: `management-api/server.js` changes only the `routes/system` registration, which now passes a fail-open `execution.snapshot` (ADR-2041). No key, table or code path this record decides is touched, so the decision and status axes are unchanged. Judged from the diff (re-runnable: `git diff 161392193..1e41b64b6 -- management-api/lib/junkiejarvis-clarify.js management-api/lib/junkiejarvis-agent.js management-api/server.js scripts/dream-forum-suggestions.mjs scripts/run-junkiejarvis.cjs tests/sovereign/junkiejarvis-clarify.test.js tests/sovereign/junkiejarvis-dm-send.test.js tests/sovereign/dream-forum-suggestions-jj-gate.test.js`; re-run at integration and the summary above matches it), not by re-running this record's own acceptance checks.

## Re-verification — 2026-11-01 (ADR-2164 amendment)

Governed path `management-api/server.js` changed since `1e41b64b6`: one line, `agentEvents.trajectory: 'POST /v1/agent-events/trajectory'` added to the route index (`git diff 1e41b64b6..e1893e236 -- management-api/server.js` is that single insertion). This record's decision does not concern the route index. Decision unchanged; `verified_commit` bumped.

## Re-verification — 2026-11-01 (`3d717c40f`)

Governed path `management-api/server.js` changed since `e1893e236` by four lines only: the `failureReasons` import, and the `adapter_failures` field in the `/health` response schema and payload (ADR-2164 amendment 3, `git diff e1893e236..3d717c40f -- management-api/server.js`). This record's decision does not concern `/health`. Decision unchanged; `verified_commit` bumped.

## Re-verification — 2026-11-01 (`4f3bd5325`)

Governed-path delta since `3d717c40f`: `management-api/server.js`: `/health` publishes a fixed failure class in `adapter_failures` and the configured path in the new `adapter_failure_files`, not raw error text (ADR-2164 amendment 4). This record's decision does not concern these changes. Decision unchanged; `verified_commit` bumped. Re-run: `git diff 3d717c40f..4f3bd5325 -- management-api/server.js`.

Re-verified 2026-11-11 at `0ed05167b` (ADR-2196, removal of the dead `skills.browser.playwright` switch). Governed-path delta since `c7c2f76b9`: `management-api/server.js` removes the `browserPlaywright` case. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator, manifest catalogue, configuration jest (301), agentbox-manifest cargo tests (235), skill lint (124). The flake edits are two whole-line deletions, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-17 at 8c895455a: `management-api/server.js` builds the elevation publisher at route mount and reports it under `components` on `/ready`; this record makes no claim about it.

## Re-verification — 2026-11-23 at `06c2f701130aa94edf24a20f9f86de2131a0bcf4`

Governed delta since `8c895455a`: `management-api/server.js`. `management-api/server.js` changes in two places: `trustProxy` is narrowed from `true` to `'127.0.0.1,::1'` (`:91`) and the rate limiter takes `keyGenerator: require('./lib/rate-limit-key').rateLimitKey` (`:210`). Lines after `:90` sit two lower and after `:210` five lower than at `8db362bc5`. No route mount, hook or schema in the file changes. The clarity assessment, expiry, forum-suggestions ingest and the JunkieJarvis start rule are outside these hunks.

Judged from `git diff 8c895455a..06c2f7011 -- management-api/server.js`, read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Re-verification — 2026-12-03 at `9ca80a8e7` (DM delivery is checked)

Governed delta since `f571a7d63`: `management-api/lib/junkiejarvis-agent.js` and `tests/sovereign/junkiejarvis-dm-send.test.js`.
- **The envelope is unchanged.** `sendGiftWrappedDm` builds the wrap exactly as before.
- **What counts as sent changed.** When the bridge has `publishSigned`, it now publishes the wrap through it and returns null unless at least one relay answered `["OK", id, true]`. A bridge without it keeps the unchecked `publish`.
- **Why:** a relay that refuses kind 1059 for a non-member recipient used to count as success. The tenant's existing null branch ("clarification DM failed … leaving for next night") now runs when no relay keeps the DM, which is what this record's lifecycle intends: an undelivered DM must not park an item as awaiting clarification.
- **The one-site claim has widened.** `per-user-agent.js` now delegates to the shared envelope, so the sentence above saying it still holds its own wrap is out of date for that file. It still holds for `nostr-live-mirror.cjs` and the nostr-gateway.
- **Tests:** three new cases in `junkiejarvis-dm-send.test.js`:
  - every relay refuses → null;
  - one relay accepts → the wrap;
  - a throwing results hook does not fail an accepted DM.

  `junkiejarvis-agent`, `-clarify`, `-dm-send`, `per-user-agent` and `dream-forum-suggestions-jj-gate` pass: 5 suites, 194 tests.
- **Status:** the Decision and status axes are unchanged.

## Amendment — 2026-12-04: live problem reports are investigated, not only grilled (`7903ea59b`, `ae5a6a9d4`)

The nightly gate above still governs the forum-suggestions tenant unchanged. This amendment adds a second, live path for problem reports made to JunkieJarvis directly (an @-mention or a DM), decided with the operator on 2026-12-04.

**Decision.**
- **Gate.** `[sovereign_mesh].junkiejarvis_investigate` (flat key, fails closed; `true` in this deployment, `false` in the default template).
- **Opening an item.** When the brain judges a message to be a problem report, it emits `{"tool":"investigate",…}`. JunkieJarvis acks with the item id and opens an item in `$WORKSPACE/.agentbox/jj-items.json` (0600; `lib/jj-items.js`).
- **Who investigates.** A read-only OpenCode agent on the Loom (`lib/jj-investigator.js`):
  - its model id is read from `/v1/models` at run time, so it follows a model swap;
  - it works one item at a time, since the GPUs are shared;
  - it has a 15-minute hard timeout, enforced by killing the process group.
- **Sandbox.** bubblewrap cannot run in this container, so the boundary is opencode's own permissions plus what the snapshot contains:
  - **The snapshot:** `git archive HEAD` of the website, the forum kit and the agentbox, which holds tracked files only. Every symlink is removed and asserted absent before each run.
  - **Permissions:** `"*": "deny"`; only read, grep, glob and list are allowed, and `external_directory` is denied.
  - **Environment:** the child gets its own HOME and an explicit eight-variable environment, so no inherited secret, global config, skill or `AGENTS.md` reaches it.
- **How the boundary was checked.** Probed on 2026-12-04 with a canary file:
  - **Refused:** an absolute read, a `../` read, and grep, glob and list of absolute paths outside the snapshot, each with `external_directory`.
  - **Followed:** a symlink inside the snapshot, hence the strip.
- **Probes.** The agent has no shell and no network. It may ask JunkieJarvis for allow-listed probes, for up to two rounds:
  - an HTTPS GET to `dreamlab-ai.com` or `*.solitary-paper-764d.workers.dev`;
  - a clamped relay query, whose zone posts JunkieJarvis decrypts where it holds the key.
- **Finishing.** Each round is capped at 20 tool steps. A round that ends without a verdict gets one tool-free turn on the same OpenCode session asking for the verdict alone.
  - OpenCode's undo snapshot is off: on the ~400 MB tree it stalled past the client's socket timeout.
  - Claude Code compatibility is off (`OPENCODE_DISABLE_CLAUDE_CODE=1`): OpenCode otherwise read skills from the real home directory despite the separate HOME.
  - Each round's event stream is kept under `<root>/logs/` (0600).
- **Grounding.** The model invents tool output, so an `answer` must cite `path:line` that resolves inside the snapshot, or it is downgraded to an escalation. A timeout or an unparsable verdict fails, and a failure escalates.
- **Clarification.** The investigator may ask the reporter 1–3 questions in the thread or by DM, at its discretion. A report made by DM is always asked by DM.
  - **This replaces the one-DM rule for this path.** After 3 rounds the item escalates instead.
  - **Thread replies resume the item without an @-mention:** JunkieJarvis subscribes to `#e: [topic]` while the item waits.
- **Escalation.**
  - **The request.** The operator key (beema, `bfcf20d4…`; `JJ_ESCALATION_PUBKEY` overrides) receives a DM with the frozen brief, its SHA-256 and a statement that approving sends the quoted zone text to Anthropic.
  - **The approval.** Only `approve <id> <hash prefix ≥ 8>` counts, and only when the rumor author and the seal author are both that key. A signer that does not report the seal author fails closed. Approval is single-use and expires after 24 hours; `reject <id>` closes the item.
  - **What runs.** `lib/jj-escalate.js` runs `claude -p` over exactly the frozen brief, inside fixed operating rules: worktrees under `~/workspace/wt/`, tests before merge, never print secrets, and stop for anything beyond code, configuration, merge and deploy. The operator chose to let it merge and deploy.
  - **Declines.** A report beginning `DECLINED:` goes to the operator unchanged and is never retried.
- **Zone scoping.** Each item records the encrypted zone its report was posted in (`keyZone`, from the `zk` tag). Relay probes and the thread context decrypt only that zone; every other zone reads as redacted. A DM or plaintext item decrypts nothing. Without this, a Friends member could have had Family or Business posts quoted back into their thread.
- **Restart recovery.** On start, items left `investigating` are re-queued. `escalated` items whose Claude session died with the process are closed as failed, with a DM to the operator.
- **Threading fix.** Replies now tag the forum topic as their `reply` parent, as members' replies do. They used to tag the triggering message.
- **Ontology fix.** On forum surfaces, an ontology snapshot in answer to a non-lookup message is treated as the brain being down. `callLlm` keeps the snapshot as the website chat's escape lane.

**Consequences.**
- **Data leaves only on approval.** Zone content reaches Anthropic only after the operator approves a brief that states that it will.
- **The investigator cannot change anything.** A wrong answer can still mislead a member, but grounding limits answers to cited code.
- **Activation needs a rebuild.** `management-api` runs from the Nix store, so nothing here is live until the operator rebuilds the agentbox.

**Verification.**
- `tests/sovereign/jj-investigator.test.js`: 41 tests covering the ledger, a real temporary git snapshot, config and environment shape, verdict grounding, the probe allow-list, orchestration, the escalation prompt, approval with and without a verified seal, DECLINED pass-through and topic threading.
- `tests/sovereign/` passes: 79 suites. `jj-investigator.test.js` has 46 tests, including zone-scoped decryption and restart recovery.
- **`tests/sovereign/jj-approval.node-test.js`** (in `npm run test:node`) proves approval over real NIP-17 crypto:
  - `signerFromHex` has no `unwrapAny`, and `zoneKeys.unwrapAny` reports the sealer;
  - a real wrap from the escalation key approves;
  - one from any other key does not.
- **The escalation command was smoke-tested live.** `claude -p … --output-format json --permission-mode bypassPermissions` from `~/workspace` returns one JSON array of messages ending in `{type:"result"}`. `resultText` reads that shape, and an older single object.
- **The chat entry point was checked on qwen4.** `callLlm` with JunkieJarvis's own brain settings put the `investigate` directive on line 1 for a preview complaint and answered a plain question directly, in 1–2 s, with no reasoning leaked.
- **The snapshot was scanned for key-shaped strings.** Hits are public NIP-19 test vectors, doc examples and redaction-test dummies only.
- **End to end on the Loom (`qwen4-35b-a3b`), 2026-12-04.** The real investigator was run on Flapface's 2026-12-03 preview report.
  - **The first rounds:** the first two runs timed out (the undo snapshot, then unbounded reading). After the fixes above it finished in 168 s.
  - **What it did:** 34 tool calls, then the finalise turn, which returned four HTTPS probes. JunkieJarvis ran them, and a second round followed.
  - **The verdict:** clarify by DM. Its six citations all resolve, and the cited settings line was spot-checked.
  - **The conclusion:** the preview service is healthy and both sites are allow-listed, so the stale-app-shell or preview-switch questions follow. This matches the operator-side diagnosis of 2026-12-03.
- `node scripts/adr-index-gen.js docs/adr --check` passes.

## Amendment — 2026-12-04 (b): approval via governance panel, any admin (`42b506d15`, `8cf7572b1`)

Approval authority for the deploy-capable escalation changes, so it is recorded here. Decided by the operator on 2026-12-04.

**Decision.**
- **Who may approve.** Any forum admin, not only beema. "Admin" means a FRESH `GET /api/check-whitelist?pubkey=` on the forum relay (`FORUM_RELAY_URL`) answering `isAdmin: true` at decision time. There is no cache for decisions. A timeout (5 s), network error, non-2xx, non-JSON or non-boolean answer is "not admin". Delegated `reviewer`s, whom the relay lets write 31403, fail this check and are ignored.
- **The panel.** JunkieJarvis publishes a 31400, `d=jj-escalations`, titled "Member problem escalations", with the actions approve, reject and amend (`lib/jj-governance.js`, built with `agent-control-surface`).
- **The card.** Each item awaiting approval gets one 31402 with `d=<item id>`, `a=31400:<jj>:jj-escalations`, `priority`/`risk-tier` `high`, and a fixed `title` "Member problem escalation jj-xxxxxx". It carries nothing derived from member text: only the item id, the zone's public display name, the brief's sha256, the risk tier and a fixed instruction line saying the brief is private and that decision text is public. Governance kinds are served to any socket and have no scoping field, which is why.
- **Reading the brief.** Admins read it by DM: `brief jj-xxxxxx`. JunkieJarvis checks that the sealer is the rumor author, then runs the admin lookup (a 60-second cache is allowed here only), then replies over NIP-17 with the frozen brief and its hash. A non-admin gets the same fixed refusal whether or not the item exists. beema still receives the brief proactively.
- **Accepting a 31403.** It counts only when all of these hold:
  - the signature verifies, checked on a clone, because nostr-tools caches a verified flag on the event object;
  - it is not signed by JunkieJarvis's own key;
  - its `d` is the item's;
  - its plain `e` is exactly the 31402 id recorded for the item, so a republished card does not inherit old approvals;
  - the action is approve, reject or amend (an amend needs a non-empty `diff` of at most 4,000 characters);
  - the admin lookup passes.
- **Ordering.** Decisions are handled one at a time, and the first valid one wins (`approve` stays single-use). After a restart, the stored backlog is read and applied oldest first, and the live subscription is held back until it has been. Because 31403 is replaceable per signer per `d`, the backlog holds only each admin's latest decision. A conflicting decision that arrives after the Claude session has started is DMed to beema once and not acted on. The approver's pubkey, npub, channel (`panel` or `dm`) and 31403 id are recorded in the ledger.
- **Amend.** An amend is an approval with an amendment. The frozen brief becomes `brief + "\n\nOperator amendment (<npub>):\n" + diff`. It is re-hashed, the original hash is kept in `originalBriefHash`, and Claude receives exactly the amended text. The prompt names the approver and the channel.
- **Reject.** On either path, a reject now closes the item as `declined`. The reporter is told, on their own surface, in fixed words that quote nothing. Before this amendment, reject marked the item `failed` and told only beema.
- **DM fallback.** `approve jj-xxxxxx <hash ≥ 8 hex>` and `reject jj-xxxxxx` are accepted from any verified admin, under the same sealer check and fresh lookup, and the hash is still required. When someone other than beema decides, beema is copied.
- **Withdrawal.** The card is withdrawn with a kind 5 carrying `e`, `a` and `k`. This happens on resolve, decline, failure and expiry, including the hourly `expire()` and an expiry found inside `approve()`. Restart recovery withdraws the cards of orphaned escalations, publishes a card for any item that is waiting without one, and re-subscribes to 31403 for live cards without republishing them, since republishing would change their ids.
- **Degradation.** Panel, card and withdrawal writes go only to the forum relay entry among `NOSTR_RELAYS`, through `publishSigned`. A card is recorded only after the relay answers OK. Any refusal (relay, signer or configuration) is logged at warn once, and beema's request DM then says the card could not be published. The DM path is unaffected.

**Consequences.**
- **A relay outage now blocks beema too.** Fail-closed applies uniformly: while check-whitelist cannot answer, no one can approve, reject or read a brief. This is deliberate.
- **More people can start a deploy-capable session.** That authority now extends to every forum admin, as the relay records them at decision time. Removing an admin removes it on their next decision.
- **Decision text is public.** Each card says so. An admin who quotes member posts in a reason or amendment publishes them.
- **Panel writes are refused today: JunkieJarvis is not in `agent_registry`.** The relay admits 31400/31402 only from active registry rows (`nip_handlers.rs:1440-1447`). The public `GET /api/agents/disclosure` lists `junkiejarvis` with `registered: false`, which is a config ingress entry merged in at read time, not a D1 row (`agent_disclosure.rs`). Until an admin registers it (a NIP-98 `POST /api/governance/agents/register` to the auth worker, or the forum's agent roster), the panel path stays dormant and approvals continue by DM. The registration is a stored-data change and needs the operator's word.
- **No panel under identity-port mode.** The identity-port ACL grants 31400/31402/5 only to an `agent_governance` key that signs nothing else (`acl.rs`). JunkieJarvis's key signs DMs and channel posts, so under `role_isolation` the signer refuses those kinds, and the panel degrades the same way.
- **Activation needs a rebuild.** Nothing here is live until the operator rebuilds the agentbox.

**Verification.**
- `tests/sovereign/jj-investigator.test.js` has 71 tests. The new ones cover:
  - the builders, including a serialisation test showing that neither the brief, the title, any stored turn, nor the reporter, topic or channel ids appear in the card;
  - the binding, signature and outcome rules;
  - the fail-closed lookup and its uncached decisions;
  - amend hashing and reject;
  - degradation, logged once;
  - approve, amend and reject on the panel;
  - non-admin, reviewer, failed-lookup, self-signed, forged and stale-card decisions;
  - first-wins ordering and the conflict note;
  - backlog ordering, with the live watch held until the backlog is applied;
  - DM approval by any admin, and `brief` for admins and non-admins;
  - expiry and recovery withdrawal.
- `tests/sovereign/jj-approval.node-test.js` has 11 tests over real crypto: real Schnorr-signed 31403s (admin, non-admin key, self-signed, wrong `e`, tampered after verification, stale republish, amend), and real NIP-17 `approve` and `brief` from a non-beema admin and from a stranger.
- `governance-producer-contract.node-test.mjs` checks the panel and the card against `contracts/governance/v1`.
- `tests/sovereign/` passes: 79 suites, 1,346 tests. `npm run test:node` passes: 336, with 8 todo known violations, none new.

