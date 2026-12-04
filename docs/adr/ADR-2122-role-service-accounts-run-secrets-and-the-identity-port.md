---
id: ADR-2122
title: Role service accounts, /run/secrets, and the identity port
date: 2026-10-03
decision_status: proposed
implementation_status: partial
activation_status: inactive
supersedes: []
superseded_by: []
verified_commit: 9516b9cb30ead73da53f83f4848dd89c1e0d04e3
verified_paths: [config/role-accounts.json, services/agentbox-manifest/src/role_accounts.rs, services/agentbox-manifest/src/main.rs, lib/agentbox-manifest.nix, config/lib/role-custody.sh, config/entrypoint-unified.sh, flake.nix, docker-compose.yml, agentbox.toml, setup/agentbox.default.toml, schema/agentbox.toml.schema.json, management-api/lib/system-manifest.js, tests/config/role-isolation-supervisor.test.sh, tests/config/role-secrets-delivery.test.sh, tests/config/role-isolation-boot.test.sh, tests/config/fixtures/role-isolation/supervisord.conf, config/custody/env-classes.json, scripts/ci/env-secret-inventory.js, management-api/lib/role-secret.js, services/nostr-pod-bridge/src/role_secret.rs, services/nostr-pod-bridge/src/bootstrap.rs, tests/runtime-contract/RC-X1-06.sh, config/custody/identity-port-acl.json, services/nostr-pod-bridge/src/identity_port/mod.rs, services/nostr-pod-bridge/src/identity_port/server.rs, management-api/lib/pod-signer.js, scripts/activation/role-isolation-rehearsal.sh, scripts/activation/role-isolation-rehearsal.host.sh, tests/config/role-isolation-rehearsal.test.sh, tests/config/role-isolation-class.test.cjs, config/bake-devuser-privilege.sh, tests/runtime-contract/RC-X1-07.sh, tests/security/compose-role-env.test.mjs, docker-compose.override.yml, tests/config/role-custody-migrate.test.sh, config/sidechain/run-producer.sh, config/sidechain/run-faucet.sh, config/sidechain/mirror-sync.sh, config/lib/nip98-config.sh, config/nip98-proxy/config-path.mjs]
owner: jjohare
review_trigger: the role-isolation rehearsal (scripts/activation/role-isolation-rehearsal.sh) passing or failing on a rebuilt image; a new secret-bearing supervisor program; a new [sidechain.<name>] chain; a change to the host docker gid; the identity port's consumer cutover (W3b: JunkieJarvis, the mirror hook, the gateway, dream-engine); a change to config/custody/identity-port-acl.json
repo: agentbox
domain: SECURITY-profiles
lineage: ADR-2027 (secret custody; role accounts become its custodians, owner Q3), ADR-2101 (named operations only, no generic sign port), ADR-2078 (pods signer source moves to the port under the flag), ADR-2066 (pod signing key path), ADR-2064 (fail-closed signing preserved), ADR-2020 (gated, identical in effect when off), ADR-039 (apply classes)
---

# ADR-2122 — Role service accounts, /run/secrets, and the identity port

## Scoped supervisor re-verification — 2026-12-03

The `flake.nix` diff from `ec4d3face` changes only the aggregate-sweep and
pattern-distill programs from `autorestart=true` to `autorestart=unexpected`,
so their ADR-2228 gate-off exit 0 stays exited. Commands, users, secrets,
listeners and package gates are unchanged. The supervisor-isolation contract
passes 25 checks and the focused maintenance/endpoint/backfill tests pass 32.
Only these two clean-exit policies were re-verified here; existing decision,
implementation and activation claims are retained, not promoted.

## Scoped manifest re-verification — 2026-12-03

Compared with `263a41bce`, the parsed manifest changes only
`memory_learning.aggregate_sweep` and `pattern_distillation` from true to false
for the owner-approved ADR-2228 maintenance pause. All other manifest values
are identical; this record's mechanism and existing acceptance/activation claims
are unchanged. Schema validation and the temporary maintenance/endpoint/backfill
guards pass. This is source-scope evidence, not a new runtime acceptance event.

## Scoped rebuild verification — 2026-12-03

Reviewed through `f571a7d63eb30e35f6e06b75ead542e6bc98caab`: `config/sidechain/run-faucet.sh`.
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

## Scoped faucet-asset verification — 2026-12-01

Reviewed the governed delta through `fc10fcfe6c55087a48724524490a86d9bd097714`: `agentbox.toml`, `flake.nix`, `schema/agentbox.toml.schema.json`. `[sidechain.<name>]` gains `faucet_asset` and `faucet_units`, projected as `SIDESTR_FAUCET_ASSET` / `SIDESTR_FAUCET_UNITS` into that chain's faucet program (the schema declares both on `[sidechain.dreamlab-txbt4]`), and `sidestr:dreamlab-txbt4` now grants BLAKES7 beside its sats. Nothing this record governs (ole service accounts, /run/secrets, and the identity port) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped forum-v2 relay verification — 2026-12-01

Reviewed the governed delta through `9588fda5997abaf3224c73428852fa9c5860b363`: `agentbox.toml`, `config/custody/identity-port-acl.json`, `setup/agentbox.default.toml`. The change repoints every forum consumer from the retired v1 workers to the v2 workers (`forum_relay_url`, `forum_auth_api`, the governance and poker relay values, code defaults, identity-port relay allow-lists), adds the `check-no-v1-forum-endpoints` invariant and corrects the JunkieJarvis start-up log's brain label. The identity port's per-key relay allow-lists swap the v1 forum relay for the v2 one; which keys may sign, and for what, is unchanged. Nothing this record governs (Role service accounts, /run/secrets, and the identity port) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped transcript-repair verification — 2026-11-30

Reviewed the governed delta through `50984e97c676dfefc42b1314ca558192f173facd`: `config/custody/env-classes.json`, `config/entrypoint-unified.sh`.
The boot/profile changes add only the silent PostCompact, Stop and SessionEnd
repair hooks and a detached 45-day transcript sweep (ADR-2226). Typed UUID
validation and an fsynced write-ahead undo journal guard same-length edits;
journal failure leaves history untouched. Public repair switches/paths are
classified, the profile golden includes the three hooks, and CI runs the
11-case repair suite. The manifest crate tests, 45 agent reconciliation checks,
boot and supervisor contracts, custody inventory and port gates pass.
Existing adapters, model pins, memory geometry, role authority, published ports
and persistent mounts are unchanged. The native-compactor circuit breaker
remains an upstream limitation, not a claimed fix. Existing status axes and
unrelated acceptance limits remain; activation is not claimed by this source check.

## Scoped source and deployment checks — 2026-11-29

Reviewed the governed-path delta through `7b610b630f256ae673c3d950d04690781fdcdd2a`: `agentbox.toml`, `config/custody/env-classes.json`, `flake.nix`, `management-api/lib/system-manifest.js`, `schema/agentbox.toml.schema.json`, `setup/agentbox.default.toml`.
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


## Scoped cache-hash verification — 2026-11-27

The complete governed delta since the previous stamp is eight `npmDepsHash`
assignments in `flake.nix`, recomputed from the already-committed security
lockfiles using the pinned nixpkgs prefetch tool. No source, feature gate,
supervisor command, mount, credential or policy changes in this delta.
Factrail projection (8), migration/delivery tests (33), and setup/advisor checks
(26) pass. This verifies source alignment; deployment acceptance is separate.

## Scoped pin verification — 2026-11-26

Compared the governed delta since `c556773556095e0b7a6e5736f28f1c95acf39ce9`: `flake.nix`.
The flake changes only seven npm CLI version/lock/hash tuples; native agent
CLIs use official per-platform checksums. SystemScape pins the tested upstream
`7e5e842` source; its vendored Cargo.lock is unchanged byte-for-byte. The baseline
change only corrects and expands the pending SystemScape changelog entry.
No supervisor block, published port, mount, adapter, credential, feature gate
or memory-learning policy changes in this delta. Existing decision and status
axes are retained. CLI hash derivations, 301 Jest tests, 45 agent reconciliation
checks, no-mods/memory governance and the loopback gate pass; SystemScape has
189 passing tests and a passing terminal smoke. Image activation is not claimed.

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



## Scoped deployment review — 2026-11-16

Reviewed at `350772de92685339dfff117e66088d8adeb44bec`; governed changes since the prior stamp: `agentbox.toml`, `setup/agentbox.default.toml`. The reviewed rollout is limited to the journal/review integration, its Codex cron PATH and the operator-approved zero-budget audit hold. The guard refuses even a zero estimate; no model is called by its tests. Review/transport tests (83), journal tests (43) and cron checks (21) pass. Existing decision/status axes and unrelated acceptance limits remain. In particular, the Codex audit stays off until turn/spend confinement is implemented; this is not its activation receipt.


## Scoped source check — 2026-11-14

Reviewed at `0b97c79c2a2cab3a72e165a8110fc89392611014`. Custody classification removes retired AoE temporaries and adds the memory flags plus four verified non-secret names: ENABLE_ANTIGRAVITY_CLI, _AGY_AUTH_MODE, XDG_CACHE_HOME and the literal ELF ORIGIN token. Shared boot/manifest/flake/Compose changes do not alter role accounts or secret delivery. The Decision removes the retired AoE bearer-share claim. The 730-name inventory and 14 classification regressions already pass. This does not enable role_isolation or claim a new live custody rehearsal.


## Scoped source check — 2026-11-09

Shared composition changes add gated StatCraft (rebuild-class catalogue),
update pinned VisionCraft/dependency packages, and replace the bounded .local
tmpfs with a named volume. Nested OpenCode/code-server volumes retain their
identities. Codex remote startup stays manual; the removed feature flag is
not written. This does not widen listeners, authority or retrieval geometry.
The local-home migration fixture, 26 persistence/delivery tests, 25 supervisor
checks, 13 boot checks, manifest validation and port/listener gates pass.
See [local storage migration](../developer/local-home-storage.md). Runtime
acceptance remains separate; existing status axes and open limitations remain.

## Scoped source check — 2026-11-05

The only new shared-flake delta since the previous verification pins OpenSSH
10.6p2 and its upstream SHA-256 together, without changing listeners, mounts,
role mappings or this record's own feature gate. Upstream's 2026-11-05 release
adds the Linux musl/PAM-disabled password-auth workaround. This is a custom
package override: image VEX must not claim a stock nixpkgs OpenSSH build.
Runtime acceptance and all existing status limitations remain separate.

## Scoped source re-verification — 2026-11-03

Governance secret delivery/classification and purpose-bound custody are added.
Nix stages canonical test inputs. Supervisor and boot checks pass; role
isolation remains off pending its separate live rehearsal.

Evidence: [rebuild verification receipt](../estate-closeout/adr-reverification-2026-11-03.md).
This verifies the scoped source amendment, not new whole-record runtime
acceptance. Decision, implementation and activation statuses are unchanged.

## External review reconciliation — 2026-11-02

Scoped review at `eb570ca93`: `agentbox.toml:2543` still sets role_isolation=false. The external count of 37 DEVUSER_CLASS secrets is historical: `config/custody/env-classes.json` now classifies 36 names. A classification count does not prove those values are set in a running environment. ADR-2164's file-only RuVector credential amendment already supersedes the claim that every such credential is ambient. A read-only observation on 2026-11-02 found the mounted Docker socket mode 0666; this is deployment evidence for that mount only, not a new host-wide inventory. W3b and the flag-on rehearsal remain required before a cutover claim. The proposed external action to flip the flag is a follow-up requiring its existing acceptance procedure, not performed by this documentation update. No secret values were inspected.

This is a scoped assessment; existing whole-record verification fields are retained.

## Scoped packaging verification — 2026-11-02

The only governed delta since the previous verification stages the canonical
`agentbox.toml` in the isolated manifest-crate build and rewrites the new
routing test's relative include path in the build copy. No production Rust,
role mapping or supervisor behaviour changes; the 25 role-isolation supervisor
checks pass. Nix checks remain enabled. This is not a live isolation rehearsal.

## Scoped re-verification — 2026-10-31

Reviewed the governed-path delta since the previous verification: only the
operator user-cron gate, devuser supervisor block, rebuild-class catalogue entry
and its boolean schema registration changed. Existing capability, identity,
storage and network contracts are unchanged. Preflight, manifest validation,
25 role-isolation supervisor checks and the user-cron schema regression pass.
This does not promote any activation status or claim a live role-isolation rehearsal.

## Re-verification — 2026-10-30

The governed Rust files changed only through `c3a370c60` formatting. Reformatting
the previous sources reproduced the current bytes; the governed state before
that formatting commit matches this record's previous verification. Existing
claims and activation status are unchanged; this is not new runtime acceptance.

## Re-verification — 2026-10-29 at 3b498088e (ADR-2153 cutover)

Reviewed the governed-path diff from this record's previous verification to
`3b498088e5a35e78158a9eb8d6f0266996d31f82`. Shared manifest, schema, supervisor and bootstrap changes
are scoped to the owned session plane: AoE and its token consumers retire,
provider provisioning moves, and session status hooks are added. Other named
capability sections and their status axes retain their existing claims.
Validation: session-plane tests (44 unit, 15 integration), manifest projector
suite and Clippy for both crates, proxy selftest (zero failures/skips), hook
registration (12), role-supervisor isolation (25), boot projection (13), and
manifest catalogue/declared-state checks pass locally. This does not claim new
runtime acceptance of this record's unrelated capabilities.

## Context

Every secret in this container reaches every process. `.env` feeds PID 1's environment and
supervisord passes it to every child. The sovereign key sits in a devuser file at
`/run/secrets/nostr.key`. Producer keys, parent credentials and treasury keys are devuser-owned
on the secrets volume or the workspace bind. `/run/secrets` is a directory on a `/run` tmpfs
that devuser owns, so devuser can rename it. Same-uid enforcement in the colloquy publisher is
described in its own source as "discipline, not enforcement". The custody design for swarm
`custody-isolation-2026-10-03` (X-1 step 1) sets out why, with evidence, in its §1.

Three bypasses made any in-container boundary void. Workstream W0 closed them (branch
`custody/w0-bypasses`, tests RC-X1-01..05). It made the root boot `PATH` store-only and Stage B
one-shot, took devuser out of group root, and gated the Docker socket behind the flag with a
GET-only read proxy for devuser.

## Decision

One Unix account per secret-holding role, baked into the image, and one flag that switches the
supervised programs onto them at boot.

### 1. Accounts (design §2.2)

`config/role-accounts.json` is the single source. `flake.nix` appends its passwd and group lines
(`agentbox-manifest role-accounts passwd|group`). It also ships the table at
`/etc/agentbox/role-accounts.json`. Range 960–979. uid = gid. Each role has its own primary group
with **no members**. devuser joins no role group, and no role is in group root or devuser.
Home is `/run/secrets/<role>/home`. Shell is `/sbin/nologin`.

| Role | uid | Programs (isolated config) | Secrets delivered to `/run/secrets/<role>/` |
|---|---|---|---|
| `ab-identity` | 960 | `nostr-relay` | `nostr.key` ← `$AGENTBOX_BRIDGE_SK`; `AGENTBOX_PRIVKEY_HEX`, `AGENTBOX_NSEC`, `JUNKIEJARVIS_PRIVKEY_HEX`, `CONCIERGE_PRIVKEY_HEX` ← the same-named PID-1 variables |
| `ab-gateway` | 961 | `nostr-gateway` | none (signs through the port; the AoE bearer share retired in ADR-2153) |
| `ab-ingress` | 962 | `nip98-proxy` | `NIP98_PROXY_ALLOW_BEARER`, `NIP98_PROXY_SESSION_SECRET` ← PID-1 variables |
| `ab-spend` | 963 | — (Q6: W5 deferred) | none in step 1; account only |
| `ab-sidestr-dreamlab` | 964 | `sidestr-producer` | `signer.key` ← `secrets/sidestr-dreamlab.key`; `parent.credential` ← `secrets/sidestr-tbtc4.cookie` |
| `ab-faucet-dreamlab` | **966** | `sidestr-faucet` | `treasury.key` ← the program's `SIDESTR_FAUCET_KEY` (`[sidechain].faucet_key_file`) |
| `ab-sidestr-dreamlab-txbt4` | 967 | `sidestr-producer-dreamlab-txbt4` | `signer.key` ← `secrets/sidestr-dreamlab-txbt4.key`; `parent.credential` ← the program's `SIDESTR_PARENT_COOKIE` (`parent_credential_file`) |
| `ab-faucet-dreamlab-txbt4` | 968 | `sidestr-faucet-dreamlab-txbt4` | `treasury.key` ← the program's `SIDESTR_FAUCET_KEY` |
| `ab-poker-citizen` | 970 | `poker-citizen` | `house.key` ← the program's `POKER_CITIZEN_KEY_FILE` (`[poker_citizen].key_file`); added 2026-10-03, see the dated note |

**965 is reserved.** It is the host docker group that `docker-compose.override.yml` adds through
`group_add`. A role whose gid is 965 would be in the Docker socket's group, and the Docker daemon
is root on the host. The design's "per chain from 964 upwards" would have put
`ab-faucet-dreamlab` exactly there. The table validator refuses any reserved id, and a test
cross-checks every compose `group_add` gid.

management-api, dream-engine and the agent plane (agentbox-sessions, tmux) stay devuser, as the design's §1
inventory decides. JunkieJarvis is a key in `ab-identity`'s keyring, not an account.

### 2. Two supervisor configs, one flag (design §2.3, §3.1)

`/etc/supervisord.roles.conf` is a pure function of today's rendered `/etc/supervisord.conf`
(`agentbox-manifest role-accounts isolate`). In each role program it changes exactly two lines:

- `user=devuser` becomes `user=<role>`;
- `environment=` gains or rewrites `HOME`, `AGENTBOX_SECRETS_DIR` and each secret's path variable
  (`AGENTBOX_BRIDGE_SK_FILE`, `SIDESTR_KEY`, `SIDESTR_PARENT_COOKIE`, `SIDESTR_FAUCET_KEY`), all
  pointed at `/run/secrets/<role>/`.

A secret's at-rest source is the program's own `environment=` value when it sets the variable, so
manifest paths are never duplicated. The same run emits the delivery plan
`/etc/agentbox/role-secrets.tsv`. The build fails if a secret-bearing program has no role, if a
role program is not `user=devuser` today, or if a source is not a literal path.

`[security].role_isolation` (default `false`) was specified as **boot-class**; it is now catalogued **rebuild-class** (ER-9, see the sudo-route note below). Accounts, both configs, the plan
and the mount ship in every image, and the entrypoint picks at its final `exec`. The image that
first carries this change needs one rebuild.

### 3. Secret delivery (design §2.4)

`/run/secrets` is its own tmpfs (`mode=711,uid=0,gid=0,noexec,nosuid,nodev`) in both modes, so
devuser cannot rename it. With the flag on, the entrypoint's root phase does four things:

1. Keeps the mount `root:root 0711` and records `degraded:secrets-mount` if it is not a mount
   point.
2. Moves W0's Stage-B guard to `/run/secrets/.root-guard`. With the flag off the guard stays in
   `/tmp/.agentbox-root`, because the flag-off boot hands `/run/secrets` to devuser.
3. Just before `exec`, runs the plan (`config/lib/role-custody.sh`, `ab_role_secrets_deliver`):
   `<role>/` at `0500`, `<role>/home` at `0700`, each file at `0400`, all owned by the role.
   File sources are copied only if they are regular, non-symlinked and at most 64 KiB.
   Classified variables are written through the `printf` builtin and then **unset**, so
   supervisord never inherits them.
4. Writes `ok:` or `degraded:secrets-delivery` to `/run/secrets/role-isolation.state`.

Phase 5c writes no devuser `nostr.key`. No value is printed or put on argv. Every failure is
logged with a `ROLE-ISOLATION-` marker and the boot continues: a role whose secret is missing
fails closed under supervisord. An image that cannot honour the flag boots as flag-off and logs
`ROLE-ISOLATION-UNAVAILABLE`.

### 4. The identity port (design §2.5) — decided here, built by W3a

`nostr-pod-bridge`, running as `ab-identity`, becomes the only holder of the sovereign, operator,
per-agent DID and JunkieJarvis keys. It serves a unix socket under `/run/secrets/port/` that
authorises callers by `SO_PEERCRED` uid. It offers a closed set of named operations and never a
generic `sign(event)` (ADR-2101). The set W3 built, the socket's final location
(`/run/secrets/ab-identity-port/identity.sock`) and its group are recorded under
"The identity port as built (W3) — 2026-10-03" below. Each decision gets a
content-free receipt. The crypto stays in `nostr-bbs-core` and `k256`. No new key format, event
kind or published crate is introduced.

### Invariants

| Boundary | Invariant |
|---|---|
| `ab-identity` + port | No process other than `nostr-pod-bridge` holds the sovereign, operator, per-agent or JunkieJarvis secret. Every signature is a named, uid-admitted, receipted operation. |
| `ab-sidestr-<chain>` | A chain's signer key and parent credential are readable only by its producer. |
| `ab-faucet-<chain>`, `ab-spend` | Value-bearing keys are reachable only by the process that enforces the spend policy. |
| `ab-ingress` | The LAN-door break-glass credential cannot be lifted by a co-resident agent. |
| `/run/secrets` mount | Only root creates, replaces or renames secret paths after boot. |
| devuser ∉ {root, docker, any role} | devuser cannot reach a credential by becoming root, in the container or on the host. |
| devuser ∉ wheel, no sudoers grant (W10, 2026-10-03) | With the flag on at build, devuser is in neither wheel nor root and no sudoers line grants it `NOPASSWD`; an image built with the flag off and booted with it on reports `degraded:devuser-sudo`. |

## Acceptance

The decision is accepted when `scripts/activation/role-isolation-rehearsal.sh` (W6a, branch
`custody/w6a-rehearsal`) and its host half pass on a rebuilt image with the flag on, checks
(a)–(f) of design §4, and land their receipts as the scripts write them:
`docs/estate-closeout/x1-rehearsal-<UTC>.json` (container half) and
`docs/estate-closeout/x1-rehearsal-host-<UTC>.json` (host half), both against
`docs/estate-closeout/schema/x1-rehearsal.schema.json`. (Corrected 2026-10-03: this sentence
first named a dated subdirectory, which neither script writes.)
`degraded:docker-socket` and `degraded:secrets-*` are failures. `activation_status` moves only
on that receipt. Peer agent messages are not approval.

### 3a. The environment scrub (W2, bypass 3) — added 2026-10-03

compose `env_file` puts `.env` into PID 1 and supervisord hands its environment to every
child, so delivery to files is not enough on its own: the variables must also leave PID 1.
The ROLE set is a checked-in table, `config/custody/env-classes.json`. Every environment
variable name that the entrypoint, `config/lib/role-custody.sh`, `flake.nix`, the compose files,
management-api and the role-secret consumers read is in exactly one class:

- **ROLE (11):** `AGENTBOX_PRIVKEY_HEX`, `AGENTBOX_NSEC`, `AGENTBOX_BRIDGE_SK`,
  `OPERATOR_NOSTR_PRIVKEY`, `JUNKIEJARVIS_PRIVKEY_HEX`, `CONCIERGE_PRIVKEY_HEX`,
  `AGENTBOX_AGENT_PRIVKEY_HEX` and `AGENT_PRIVKEY_HEX` (all `ab-identity`);
  `NIP98_PROXY_ALLOW_BEARER` and `NIP98_PROXY_SESSION_SECRET` (`ab-ingress`);
  `TAILSCALE_AUTHKEY` (`root`).
- **DEVUSER_CLASS (35):** accepted exceptions, each with a reason. These are the Q8 provider
  and devuser credentials, `BRIDGE_TOKEN`, `MANAGEMENT_API_KEY` and `VAULT_NOSTR_SECRET`
  (a ROLE candidate for W3b).
- **NON_SECRET:** everything else. A credential-shaped name needs an exact entry.

`scripts/ci/env-secret-inventory.js --check` fails on any of the following:

- an unclassified name;
- a name in two classes;
- a secret-shaped name classified by pattern;
- drift between the ROLE set and the entrypoint's `_AB_ROLE_ENV_VARS`;
- drift from this record's `config/role-accounts.json`. Every `from_env` there is ROLE with the
  same role, and the four ROLE vars the plan lacks are listed as `w2_only`.

Under the flag, the entrypoint does three things:

1. **`_ab_role_env_capture` runs before the identity bootstrap.** Each ROLE variable present is
   written to `/run/secrets/<role>/<NAME>` at `0400` (the same artefact §3's plan writes). Its
   `<NAME>_FILE` is exported and the variable is unset. It runs this early because under the flag
   the bootstrap must not read a bare operator pin. §3's `env` rows then find these variables
   already unset and skip them.
2. **`identity.env` is public-only.** It carries no `AGENTBOX_NSEC` and no
   `AGENTBOX_BRIDGE_SK`. The bootstrap writes the relay key itself to
   `/run/secrets/ab-identity/nostr.key` (`create_new`, `0400`). The secret otherwise lives only
   in the identity file.
3. **`_ab_role_env_scrub` runs on the line before `exec`.** It unsets anything re-exported since
   and logs `ROLE-ISOLATION-LEAK <NAME>`.

Readers use one loader per language: `management-api/lib/role-secret.js`, re-exported by
`agent-identity.js`, and `nostr-pod-bridge::role_secret`. dream-engine's `load_signing_key`
keeps the same contract. The precedence is:

1. `<NAME>_FILE`;
2. `$AGENTBOX_SECRETS_DIR/<NAME>` (§2's isolated config);
3. the bare variable, only with the flag off.

Under the flag, a bare ROLE variable that is present at all is logged as `ROLE-ISOLATION-LEAK`
and ignored. Flag off, the environment handed to supervisord is byte-identical (RC-X1-06).
`tailscale-up` now gets `--authkey=file:<path>`, which closes the argv finding below.

## Status: what exists and what is owed

**Built (W0 + W1 + W3, staged, unverified in an image).**

- The three bypasses are closed (W0).
- The accounts, the mount, the derived isolated config and plan, the delivery and the flag
  wiring are in place (W1).
- The identity port and the pods signer's cutover to it (W3; see the dated section below).
- With the flag off the boot is today's. `tests/config/role-isolation-boot.test.sh` executes the
  real entrypoint blocks and shows `exec supervisord -c /etc/supervisord.conf`, no delivery and no
  state write.

**Owed before the flag may be turned on.** Under the flag today, role programs fail closed.

- ~~**W2 custody.** It locks the at-rest volumes, with an idempotent migrate/revert.~~ Built
  (W2b, `f93586b9e`; see the dated section below). It is unproven in an image. **The
  legacy copies stay readable to devuser by design (Q5)**: the workspace treasury keys and
  `zone-keys.json` remain on the bind until a manual purge.
- **W2 other items.**
  - ~~A public-only `identity.env`.~~ Done (§3a, `custody/w2-env-scrub`).
  - The aoe-share copy for `ab-gateway` and `ab-ingress`. Both still point at devuser's
    `serve.url`.
  - Ownership of the relay data dir `/var/lib/nostr-relay` for `ab-identity`.
  - The `role-exec` launcher: environment clear, store-only `PATH`, umask 077. It will change
    role programs' `command=` lines, and the drift test's allowed set must widen to `command=`
    explicitly when it lands.
- **W3b.** The rest of the consumer cutover: JunkieJarvis, the mirror hook, the gateway and
  dream-engine. The pods signer moved in W3.
- **Readers of the delivered files.**
  - ~~`nip98-proxy` reads `NIP98_PROXY_ALLOW_BEARER` and `NIP98_PROXY_SESSION_SECRET` from its
    environment only.~~ Done (§3a): it reads `$AGENTBOX_SECRETS_DIR/<NAME>` as `ab-ingress`.
    Recorded fact: the bearer is still the same value as `BRIDGE_TOKEN`, which stays
    devuser-class until the Q4 split (ADR-2027).
  - The gateway now reads the operator key file-only under the flag (§3a). As `ab-gateway`
    it holds no key by design, so it signs nothing until the identity port (W3a/W3b).
- ~~**W4.** The sidestr upstream baked from Nix, and the state moved off the workspace.~~ The
  bake is W5; the state move is built (W2b section below). The `ab-sidestr-read` group was not
  needed (deviation below).

### Deviations from the design, with reasons

- **The isolated config was first built as `supervisord.isolated.conf`**, per the lead's brief.
  At integration (2026-10-03) it was renamed to the design's `/etc/supervisord.roles.conf`, the
  name W6a's rehearsal probes (queen's disposition, design §13).
- **Role homes are under `/run/secrets/<role>/home`**, not `/var/lib/agentbox/home/<role>`.
  devuser owns `/var/lib/agentbox` (Phase 1 chowns it), so it could rename a home placed there.
- **uid 965 is skipped**, as described under §1.
- **There is no `role-exec` wrapper yet.** The contract that only `user=` and `environment=`
  differ is what makes this step reviewable.
- **The `ab-sidestr-read` and `ab-aoe-share` groups are not created.** Their consumers are W4
  and W2, and devuser joins no group in this step. W4 gives the mirror read access through
  devuser's own group instead: each chain's state dir is `ab-sidestr-<chain>:devuser 2750`, the
  precedent `/var/lib/agentbox/events/sign` set. No new group, and no new member of any group.
- **`identities/` is `root 0711` under the flag, not `0700`.** The pay402/Hitch spend keys live
  there (`management-api/lib/sidestr-spend-key.js`) and stay devuser-class until the spend port
  (Q6). devuser still cannot list the dir, and `agentbox-core.json` in it is `ab-identity 0400`.
  `secrets/` is `root 0700` as designed.
- **The catalogue apply class is `boot`, not `rebuild`.** The flag does not change the image's
  composition (ADR-039's definitions).

### Recorded facts

- `11ed64…` keeps read access to the forum's epoch-1 zone secrets. It cannot be undone. Re-sealing
  is a named follow-up (queen's disposition on Q16).
- `[program:tailscale-up]` passed `TAILSCALE_AUTHKEY` on argv (pre-existing, root program).
  Resolved by W2 (§3a). Under the flag the key is delivered root-only to
  `/run/secrets/root/TAILSCALE_AUTHKEY` and passed as `--authkey=file:<path>`, a form
  tailscale 1.102 documents. With the flag off the original branch runs unchanged.
- `[program:docker-read-proxy]` (W0) carries a TODO to move into this registry. It needs no
  account: it holds no secret and must start as root to join the socket's group before dropping to
  65534. The comment is left in the supervisor text so that today's config stays byte-identical,
  and it goes at the next edit of that block.

## The identity port as built (W3) — 2026-10-03

Folded in at integration from `custody/w3-identity-port` (`a44ea413f`, `9e87ae402`, `26fc543d2`,
`57ea350a9`). It narrows §4 and does not widen it.

- **Program.** `nostr-pod-bridge serve-identity`, `[program:serve-identity]` in today's config as
  `devuser`. With the flag off it prints one line and exits 0, like `docker-read-proxy`. With the
  flag on, `role-accounts isolate` runs it as `ab-identity`. `env -i` passes only the flag, the
  ACL path, the key dir (`AGENTBOX_SECRETS_DIR`, i.e. `/run/secrets/ab-identity`), the socket path
  and gid, and the receipt dir, so PID 1's inherited `.env` never reaches it.
- **Operations** (`acl.rs` `OPERATIONS`, closed): `pubkey`, `nip98` (URL-prefix allowlist),
  `sign_event` (granted kinds only), `forum_event`, `nip42_auth` (allowlisted relays) and
  `mirror_key`. Kinds 27235, 22242, 31400–31405 and 38414 cannot be granted through `sign_event`;
  the loader refuses such an ACL. Zone sealing is not an operation. `dm_unwrap` stays inside the
  relay process and is refused at the port.
- **Authorisation.** `config/custody/identity-port-acl.json`, keyed by `SO_PEERCRED` uid: devuser
  (1000) and `ab-gateway` (961). The socket's group only narrows who can connect.
- **Keys.** `core` is the file `AGENTBOX_PRIVKEY_HEX` and `junkiejarvis` is
  `JUNKIEJARVIS_PRIVKEY_HEX`, both in `/run/secrets/ab-identity/` as W1's plan writes them (byte
  for byte; the live-mirror child derives from the supplied hex, `src/mirror_key.rs`). W3 first
  named them `core.key` and `junkiejarvis.key` under `/run/secrets/identity/`. Integration kept
  W1's names because W2's readers resolve `$AGENTBOX_SECRETS_DIR/<VAR>`.
- **Socket.** `/run/secrets/ab-identity-port/identity.sock`, 0660, group `ab-identity-port` (969).
  The directory is `ab-identity:ab-identity-port 0750`. W1's delivery creates it from a `sockdir`
  plan row inside the root-owned secrets mount. `serve-identity` refuses a parent that is
  world-writable without the sticky bit, or one owned by neither root nor itself.
- **Receipts.** One content-free JSONL line per decision under `/var/lib/agentbox/events/sign/`
  (`ab-identity:devuser 2750`, from a `dir` plan row; the port cannot create it under the
  devuser-owned parent).
- **Consumer.** `management-api/lib/pod-signer.js` signs pods NIP-98 through `sign-request nip98`
  when the flag is on (or `sign_source = "identity-port"`). Then the port is the only source, and
  a refusal, an absent port or a failure to answer becomes `SigningUnavailable` before a byte is
  sent (ADR-2064 unchanged).

## Integration resolutions — 2026-10-03

Applied on `custody/integration` under the queen's dispositions (design §13). Each one is its
own commit with the reason.

- **One supervisor config name.** `/etc/supervisord.roles.conf` everywhere: the flake,
  `role_accounts.rs`, the entrypoint and W1's tests.
- **One role table.** The rehearsal (both halves) reads `/etc/agentbox/role-accounts.json` in
  this record's schema together with `role-secrets.tsv`. Its derived numbering is gone, because it
  put a faucet at 965, the host docker gid. A missing table, a missing plan or any role uid in
  `reserved_ids` exits 1.
- **The socket group comes from the table.** `config/role-accounts.json` gains `groups`
  (`ab-identity-port`, gid 969, members devuser, `ab-identity` and `ab-gateway`; the owner is a
  member because chgrp needs membership) and `dirs`. `isolate` exports
  `AGENTBOX_IDENTITY_SOCK_GID` to `ab-identity`'s programs, and the plan gains `sockdir` and `dir`
  rows. Role groups still have no members.
- **Deviation: the socket is not under `/run/agentbox`.** The disposition asked for a root-owned
  `/run/agentbox`. `/run` is a devuser-owned tmpfs, so devuser could rename a root-owned
  `/run/agentbox` away and plant a socket. That is the reason `/run/secrets` has its own mount
  (§"Deviations"). Root-owning it would also break `bootstrap-seal` (`bootstrap.done`, the
  `/ready` signal) and `teammate-gc` under the flag. The socket therefore sits inside the
  `/run/secrets` mount.

## Correction to the integration disposition: the socket's directory — 2026-10-03

The queen's integration disposition (design §13) placed the identity socket in a root-owned
`/run/agentbox`. That does not hold, because `/run` is devuser's. It is a tmpfs mounted
`uid=1000,gid=1000` (`docker-compose.yml:109`, `flake.nix:3533`). A non-root owner of a
directory can rename any entry in it, so devuser can move a root-owned `/run/agentbox` aside and
plant a directory with its own socket. Ownership of the entry does not matter; ownership of the
parent does. `/run/secrets` is safe for the same reason in reverse: it is its own tmpfs,
`uid=0,gid=0,mode=711` (`docker-compose.yml:110`, `flake.nix:3538`), so it is a mount point
devuser can neither rename nor write. The socket's directory, `/run/secrets/ab-identity-port`,
sits inside it. Root-owning `/run/agentbox` would also have broken two devuser writers under the
flag: `bootstrap-seal`, whose `/run/agentbox/bootstrap.done` is the `/ready` signal
(`config/seal-bootstrap.sh:15`), and `teammate-gc`.

The queen accepted the correction. The rehearsal now tests the property. In check (a), devuser
tries to rename the socket directory and to create an entry beside it, and both must be refused.
A directory that is renamed is moved straight back. `tests/config/role-isolation-rehearsal.test.sh`
case 17 puts the socket directory under a devuser-writable parent, the `/run/agentbox` case,
and shows (a) failing with the directory restored. The PASS fixture shows both attempts refused.

## Pointer: the browser sidecar's key (W9) — 2026-10-03

`custody/w9-sidecar-podkey` gives the Chrome sidecar Podkey, pinned by commit, run, artefact and
zip sha256 in `browsercontainer/podkey.pin`, and keeps the profile on the
`browsercontainer-profile` volume. The key Podkey holds is K_browser, the sidecar's identity in the G-5 split. It
lives in the sidecar, not in this container, so no role account here holds or delivers it, and
nothing in this record's table changes. The custody of that key and the pin's forward-only rule
are recorded in `browsercontainer/README.md` ("Podkey and the persistent profile").

## At-rest custody and the sidechain state move (W2b, W4) — 2026-10-03

Design 3.2–3.4 was not built when the docs pass ran, and check (a) of the rehearsal failed with
the flag on. It is built in `f93586b9e`.

- **The registry is derived from the role table, not listed by hand.** `role-accounts isolate`
  writes two extra row kinds into `role-secrets.tsv`. `atrest <role> <path> <legacy|->` is
  written for every resolved file secret and for each role's `at_rest` entries
  (`agentbox-core.json`; `zone-keys.json`, whose legacy copy is on the workspace).
  `atrestdir <path> <mode>` is written for `at_rest_dirs`. The validator requires every at-rest
  path to sit directly inside a declared dir, so the migrate step never re-owns a workspace file.
  The treasury keys' `source` is now the volume copy
  (`/var/lib/agentbox/secrets/sidestr-faucet-<chain>.key`), and the workspace path is its
  `legacy`. While a program's `environment=` still names the legacy path (flag-off config), the
  isolated plan reads the volume copy.
- **Migrate (flag on), `ab_custody_migrate`.** It runs after the `/run/secrets` prep and the
  volume-root chown, before `nostr-pod-bridge bootstrap`. For each row where the canonical copy
  is absent, it copies the legacy twin once: umask 077, fsync, size and in-memory byte compare,
  rename. It never touches or deletes the legacy copy. It refuses a canonical copy that is a
  symlink, hard-linked, empty or oversized, or that already existed on the first migration and
  differs from its legacy twin: such a copy is not re-owned and not delivered. Each accepted copy
  goes to its role at `0400`; `secrets/` becomes `root 0700` and `identities/` `root 0711`.
  Pre-flag owner and mode are recorded once in `secrets/.role-custody.modes` (root 0600, trusted
  only when root-owned). The names and statuses go to `/run/secrets/role-isolation.migrated`
  (0644, paths only). Every step is fail-open and counted.
- **Revert (flag off), `ab_custody_revert`.** It hands each recorded path back to devuser at its
  pre-flag mode, or to root when root owned it before. With no trusted record it changes
  nothing, so a volume that was never migrated keeps a byte-identical stat set.
- **W4 state.** A role's HOME is on the tmpfs, so the workspace defaults restarted the chain and
  emptied the faucet ledger on every boot. Under the flag the producer, mirror and faucet now
  default to `/var/lib/agentbox/events/sidestr/<chain>` and `faucet-<chain>/faucet.json`. These
  are `dirs` rows, owned by the role with group devuser 2750, and `seed` rows copy the workspace
  state into them once and never over newer state. With the flag off, the producer and faucet
  refuse to start (`CUSTODY-STATE-AHEAD`) when the custody copy has outgrown the workspace copy.
  That covers rollback after blocks or grants were made under the flag; design 3.4's "no data
  movement" does not hold for chain state.
- **Tests.** `tests/config/role-custody-migrate.test.sh` 31/31 (new). The rehearsal test goes from
  28 to 30: case 22 runs the real migrate, and given root ownership (a) passes every row. 22b shows
  (a) failing on the same volumes without it. Delivery 30, boot 22, supervisor 23, manifest
  cargo 121, RC-X1-01..07 green, env-secret-inventory PASS.

Still owed for a flag-on PASS (named, not built here): the W3b consumer cutover
(JunkieJarvis, the mirror hook, the gateway and dream-engine); the aoe-share copy for
`ab-gateway`/`ab-ingress`; the `/var/lib/nostr-relay` ownership for `ab-identity`; the
`role-exec` launcher; and the owner's rebuild with the rehearsal's host half. Under the flag,
devuser readers of `secrets/` lose it: `scripts/run-per-user-agent.cjs:125` (a management-key
fallback) and `scripts/sidechain/dell-txbt4-open-rpc.sh`, which writes there as an operator.

## Consequences

- The image gains 8 passwd and 9 group lines (8 role groups and `ab-identity-port`), `/etc/supervisord.roles.conf`,
  `/etc/agentbox/role-secrets.tsv`, `/etc/agentbox/role-accounts.json` and an 8 MiB tmpfs. With
  the flag off it behaves as before. In ADR-2020's terms, it is identical in effect but not
  identical in bytes. One thing changes in both modes: `/run/secrets` becomes a mount point that
  devuser cannot rename.
- A new chain or a new secret-bearing program cannot ship without a role. The build names the fix.
- Operators lose `cat`-level access to role secrets under the flag. Rotation and backup move to
  `docker exec -u 0` from the host shell.

## Verification

At `055c06ff6`. Nix cannot be evaluated in this container. Neither the image, the compose mount
nor a boot has been exercised.

- `cargo test` in `services/agentbox-manifest`: 161 passed, including 12 `role_accounts` tests.
- `tests/config/role-isolation-supervisor.test.sh` (20): on a real rendered config, the two
  configs differ only in the 7 role programs' `user=` and `environment=` lines (14 lines), and the
  31 other programs are byte-identical. No program names another role's secret path. No at-rest
  source or planted secret value survives. An unmapped secret-bearing program fails the build. The
  docker gid is reserved.
- `tests/config/role-secrets-delivery.test.sh` (26): the real plan against a scratch root. Owners
  come from a chown ledger because no root or user namespace is available. It checks modes,
  contents, the environment scrub, idempotence, hostile sources and hostile plan rows.
- `tests/config/role-isolation-boot.test.sh` (22): the entrypoint blocks executed with stubs for
  the flag off, the flag on, an unavailable image and a degraded mount. Two mutations of the gate
  were caught.
- W0's `RC-X1-01..05` (50 + 6), the five entrypoint-parsing suites,
  `scripts/ci/check-secret-not-in-env.sh`, `agentbox-config-validate.js` (both manifests) and
  `check-manifest-catalogue.js` pass.

**The owner's rebuild must show** (`./agentbox.sh rebuild`, host tab 6, then flag still off):

- `getent passwd ab-identity` gives `960`.
- `findmnt /run/secrets` is a tmpfs.
- `/etc/supervisord.roles.conf` and `/etc/agentbox/role-secrets.tsv` exist.
- `supervisorctl status` matches the pre-rebuild set.
- `/run/secrets` is `devuser 0700`, and `nostr.key` is present as before.

## Re-verification — 2026-10-03 (`275e12356319a9630846656580d497d53de3d38c`)

Tripped by custody W2 (`custody/w2-env-scrub`, rebased onto this record's branch). §3a above
records what it adds. The entrypoint's exec block now runs `_ab_role_env_scrub` between the
config pick and `exec`. `tests/config/role-isolation-boot.test.sh` stubs the scrub and
asserts deliver → pick → scrub → exec (22/22). `flake.nix` changes only `[program:tailscale-up]`
and a comment. The §3 plan, the accounts and the isolated config are untouched, and their suites
pass: `role-secrets-delivery` 26/26 and `role-isolation-supervisor` 20/20. The image is
unverified until the owner's rebuild.

## Re-verification — 2026-10-03 (`3b54129631067277f6363309b01cce485faa027a`, custody integration head)

Re-stamped once at the head of `custody/integration`, after W0, W1, W5, W3 (with W6a), W7a,
W8, W2 and W9 and the integration resolutions recorded above. Since W2's stamp (`275e12356`) the
governed paths changed only by the commits those sections describe:

- the config rename (`760ed01e4`);
- the single role table in the rehearsal (`860f58fa2`, `31aa27f7b`);
- `serve-identity`, the `ab-identity-port` group and the `sockdir`/`dir` plan rows (`b49c62249`);
- the socket-directory probe (`ab55fbf0e`);
- W3's port and pods consumer;
- W5's bake;
- the SC2174 fix (`3b5412963`).

Suites at this head:

| Suite | Result |
|---|---|
| agentbox-manifest cargo | 163 |
| nostr-pod-bridge cargo | 209 |
| role-isolation-supervisor | 23 |
| role-secrets-delivery | 30 |
| role-isolation-boot | 22 |
| role-isolation-rehearsal | 23 |
| RC-X1-01..06 | 14 + 16 + 3 + 17 + 6 + 30 |
| env-secret-inventory | PASS, node test 13 |
| management-api test:node | 232 pass, 2 skipped (W8's owner-pending keys), 0 fail |

`decision_status` stays `proposed` and `activation_status` stays `inactive` until the rehearsal
passes on the owner's rebuild with the flag on (§ Acceptance). Nix was not evaluated here.

## Re-verification — 2026-10-03 (`32cedf9925ff6de8112fb45e41de048106d0d710`, custody integration CI fix)

Tripped by `32cedf992`, the fix for the PR's clippy and statix failures. `flake.nix` changes by one line in the `[sidechain.*]` normaliser: `parent = c.parent;` becomes `inherit (c) parent;` (statix W04), which evaluates to the same attribute set. `services/agentbox-manifest/src/role_accounts.rs` changes for clippy only: the `check` summary now prints one line per created directory with its `purpose`, the insert sort uses `sort_by_key(Reverse)` (stable, so the rendered roles config is byte-identical), and a test drops a useless `format!`. No role, uid, group, directory, mode or plan row changes. The decision holds. Re-verified by `git log 3b5412963..32cedf992 -- <verified_paths>`.

## Gap fixes after the diagrams pass (W10) — 2026-10-03 (`dc91e092ab646b4a825805b8229602ac8b15bad3`)

The diagrams pass found four gaps. Each fix is its own commit on `custody/integration`, tests first.

1. **Compose (`248d36f15`).** `docker-compose.override.yml` passed `AGENTBOX_NSEC`, `AGENTBOX_PRIVKEY_HEX` and `TAILSCALE_AUTHKEY` through `environment:`, and `docker-compose.hp.yml` passed the first two. That was a second route into PID 1 beside `env_file: .env`, which already carries the values for the §3a scrub. Both routes are removed. `tests/security/compose-role-env.test.mjs` fails if any `docker-compose*.yml` names a ROLE-class variable under `environment:`. `TAILSCALE_AUTHKEY` (ROLE, holder root) was not in the brief; the gate caught it.
2. **Rehearsal check (d) (`e54bde59e`).** Since `860f58fa2`, (d) no longer read fields from the role table. It still took `enabled` only from whether the plan delivered rows, though, and never read `[sidechain].enabled` / `[sidechain.<name>].enabled`. `/etc/agentbox.toml` is a bind of the repo file, so it can drift from the image's build-time plan. Each producer row now carries `enabled` (from the manifest, where `[sidechain]` dominates) and `baked` (from the plan). (d) fails when the two disagree and names the rebuild. With no chain on, it records a pass. It passes against the shipped `agentbox.toml` sidechain tables. The committed receipt `x1-rehearsal-20261003T090708Z` predates both changes (commit `3cd561473`).
3. **CI (`e9f5cd6da`).** `invariants.yml` now runs RC-X1-01..05 beside -06. It also corrects its line-84 label, which claimed a contract-tests step that did not exist. `contract-tests.yml` gains that step (`tests/sovereign/role-secret.node-test.js`) and a `custody` job. The job rebuilds the `lib/nostr-pod-bridge.nix` layout at its pinned sibling revisions, then runs the whole `nostr-pod-bridge` crate (209), the node identity-port test against the built binary (any skip fails the step) and the rehearsal test.
4. **devuser's sudo route (`dc91e092a`).** This one cannot be expressed in the flake alone. `/etc` is baked into a read-only rootfs and the flag is boot-class. `flake.nix` now hands the build-time flag to `config/bake-devuser-privilege.sh`. Off, the output is byte-identical to before. On, devuser leaves the wheel and root member lists and gets no `sudoers.d` drop-in. In the entrypoint's W0 phase, `_ab_devuser_privilege_check` records `degraded:devuser-sudo` in `/run/secrets/role-isolation.state` and logs `ROLE-ISOLATION-DEGRADED devuser-sudo` naming the rebuild when the flag is on and the image was built off. This is fail loud, not fatal, like `docker-socket`, because `no-new-privileges:true` still neuters setuid. Rehearsal check (f) already refuses a sudo-capable devuser, so the flag cannot be signed off on such an image. Test: `tests/runtime-contract/RC-X1-07.sh`, 21/0.

Consequence for activation: **turning the flag on now needs a rebuild with the flag set**, not only a restart, if devuser is to lose sudo. Section 2's "boot-class" still holds for the configs, the scrub and the delivery. The boot reports the gap rather than hiding it.

Suites at `dc91e092a`: compose-role-env 16, role-isolation-rehearsal 28, RC-X1-01..07 14 + 16 + 3 + 17 + 6 + 30 + 21, role-isolation-boot 22, nostr-pod-bridge cargo 209, identity-port node 10, role-secret node 23, env-secret-inventory PASS (node test 13). `decision_status` and `activation_status` are unchanged. Nix was not evaluated in this container, and shellcheck was not run here.

## Re-verification — 2026-10-03 (`f93586b9e52fda0d0b367881e2d2ff3014509faf`, custody W2b/W4)

Tripped by `f93586b9e`, which this record's section above describes. Every governed path changed
only as listed there. `agentbox.toml` changes in its comment only, and
`config/custody/env-classes.json` adds the new lib's shell names to NON_SECRET. With the flag
off, the boot keeps today's statements apart from the revert step, a proven no-op on a volume
that was never migrated. `decision_status` stays `proposed` and `activation_status` stays
`inactive` until the rehearsal passes on the owner's rebuild. Re-verified by
`git log dc91e092a..f93586b9e -- <verified_paths>`.

## Re-verification — 2026-10-03 (`ad5d0b91a794ecfec40a5072de072ec86d63eaf2`, custody integration, after W2b-r)

Tripped by `ad5d0b91a`, a shellcheck-only change to `config/lib/role-custody.sh`: two unused `type` read targets in `_ab_rc_modes_trusted` and the migrate scan become `_`, and `AB_RC_REVERTED` (a documented output of `ab_custody_revert`) keeps an SC2034 disable with its reason. Migrate, revert, delivery and the plan format are unchanged; migrate 31, rehearsal 30, delivery 30, boot 22 and supervisor 23 pass. The decision holds. Re-verified by `git log f93586b9e..ad5d0b91a -- <verified_paths>`.

### Re-verification — 2026-10-03 (integration, CI portability)

`ad5d0b91a..5c787fedc` touches `scripts/activation/role-isolation-rehearsal.host.sh` only to add the test seam `HR_ASSUME_CONTAINER=1`, which forces the in-container refusal and cannot suppress it, plus two test fixtures (`5c787fedc`). Detection, the root check and every rehearsal row are unchanged; the decision holds. Re-verified by `git log ad5d0b91a..5c787fedc -- <verified_paths>`.

### Re-verification — 2026-10-03 (vaultSrc repin)

`5c787fedc..33cbb29e8` changes one governed line: `flake.nix` `vaultSrc` moves from VisionClaw `64512141b` to main `94dc0ff60` (`33cbb29e8`, PR #13; ADR-2108 records why). Its one consumer is `lib/vault.nix` (the vault CLI package, `flake.nix:781`); nothing this record governs (ADR-2122 — Role service accounts, /run/secrets, and the identity port) reads it. The decision holds. Re-verified by `git log 5c787fedc..33cbb29e8 -- <verified_paths>`.

### Re-verification — 2026-10-03 (poker house seat, PR #14)

`33cbb29e8..b41d9486c`: `agentbox.toml` gains `[poker_citizen]` (`enabled = true`, key and state under `sidestr/agents`, the forum relay, `daily_cap = 20000`) (`55b9fe9f6`); `flake.nix` bakes `nostr-bbs-poker-citizen` (`lib/poker-citizen.nix`) and a `[program:poker-citizen]` (`user=devuser`) only when `[sidechain].enabled` and `[poker_citizen].enabled`; it opens no listener: it dials the forum relay over `wss` and the local producer at `127.0.0.1:3450` (`55b9fe9f6`); the CATALOGUE gains `poker_citizen.enabled` (`apply_class: rebuild`) (`b41d9486c`); the schema declares the closed `[poker_citizen]` object (`b41d9486c`). Open gap, recorded rather than closed here: `poker-citizen` holds the house seat's signing key but is not in `secret_bearing_programs`, so with `[security].role_isolation` on it would still run as devuser and `isolate` would not refuse the build. The flag ships off, so nothing changes today; giving it a role (a uid, its key under `/run/secrets`) is the owner's follow-up before the flag is turned on. The decision holds. Re-verified by `git log 33cbb29e8..b41d9486c -- <verified_paths>`.

### Re-verification — 2026-10-03 (ab-poker-citizen role)

`b41d9486c..4ea3181b5` closes the gap the previous note recorded. `poker-citizen` is now in `secret_bearing_programs` and runs as `ab-poker-citizen` (uid 970, the next free after 969; 965 stays reserved) under the flag. `house.key` comes from the at-rest copy `/var/lib/agentbox/secrets/poker-citizen.key`, migrated once from the workspace key and delivered 0400 to `/run/secrets/ab-poker-citizen`. Its ledger is `/var/lib/agentbox/events/sidestr/poker-citizen` (`970:devuser 2750`, seeded once), with the faucet's flag-off rollback guard in `run-citizen.sh`. `[poker_citizen].state` is no longer pinned in `agentbox.toml`, so the role is not pointed at a workspace path it cannot write. `isolate` on the program's real shape gives `user=ab-poker-citizen` and `POKER_CITIZEN_KEY_FILE=/run/secrets/ab-poker-citizen/house.key`; role-custody-migrate covers the runner (33 cases). The flag still ships off. The decision holds and now covers every key-holding program. Re-verified by `git log b41d9486c..4ea3181b5 -- <verified_paths>`.

### Key variables need a role — 2026-10-03

`4ea3181b5..e3b06d688` closes the opt-in hole behind the poker-seat gap. `secret_bearing_programs` alone missed the first program added after this record landed. `role-accounts isolate` now also fails the build when a `user=devuser` program off that list has an environment naming a ROLE-class variable from `config/custody/env-classes.json` (or its `file_var` twin), or one ending `_PRIVKEY_HEX`, `_SK` or `_KEY_FILE`. Root and role programs are exempt. The flake passes `--env-classes`, and `isolate` runs in every image build whatever the flag, so a new key-holding program without a role cannot ship. Red first: against PR #14 before its role (`2de360fb1`), the rule fails on exactly `poker-citizen` / `POKER_CITIZEN_KEY_FILE`; with the role, all 43 programs in `flake.nix` pass. `role-isolation-supervisor` runs both on every CI run (25 cases); cargo 172. The house seat's `POKER_CITIZEN_KEY_FILE` is already the file form (a path `isolate` rewrites to `/run/secrets/ab-poker-citizen/house.key`, as for `SIDESTR_FAUCET_KEY`), so it has no bare-value twin. Re-verified by `git log 4ea3181b5..e3b06d688 -- <verified_paths>`.

### Re-verification — 2026-10-03 (ruflo 3.51.1, Claude Code 2.1.288)

`e3b06d688..daba195e5`: `flake.nix` changes only the `rufloPkg` pin: version 3.51.1, its lock (`config/npm-locks/ruflo-3.51.1.package-lock.json`) and both hashes (`daba195e5`), with the rationale comment. The ruflo closure's bins and extraBins aliases, every gate and every other derivation are unchanged. Nothing this record governs (ADR-2122 — Role service accounts, /run/secrets, and the identity port) changes meaning. The decision holds. Re-verified by `git log e3b06d688..daba195e5 -- <verified_paths>`. Nix was not evaluated here; the image is unverified until the host rebuild.

### Re-verification — 2026-10-03 (ruflo-console gate, `451823ca8`)

`daba195e5..451823ca8`: `agentbox.toml` adds `[toolchains].ruflo_console = false`; `env-classes.json` classifies the new boot locals `_RC_ON` and `_RC_MARKET` as NON_SECRET beside factrail's `_JC_*` (neither carries a secret or reaches a role); `config/entrypoint-unified.sh` adds the ruflo-console boot block after factrail's, and factrail's function-hook switch and `agentbox` marketplace removal also respect the new gate; with it off both behave as before; `flake.nix` adds the pinned `rufloConsole` input (ruflo v3.51.1, files-only), the `rufloConsolePlugins` bake (only the three mod directories) and its copy into the `agentbox` marketplace under `[toolchains].ruflo_console`, and lets that gate pull in the ruflo closure; `system-manifest.js` adds the rebuild-class `ruflo-console` catalogue entry; the schema declares `toolchains.ruflo_console` (boolean, default false). Nothing this record governs (ADR-2122 — Role service accounts, /run/secrets, and the identity port) changes meaning. The decision holds. Re-verified by `git log daba195e5..451823ca8 -- <verified_paths>`.

### Re-verification — 2026-10-03 (agentic-qe 3.14.7)

`451823ca8..d52d3eeb4`: `flake.nix` changes only the `agenticQePkg` pin: version 3.14.7, its lock and both hashes (`d52d3eeb4`), with the rationale comment. Nothing this record governs (ADR-2122 — Role service accounts, /run/secrets, and the identity port) changes meaning. The decision holds. Re-verified by `git log 451823ca8..d52d3eeb4 -- <verified_paths>`. Nix was not evaluated here; the image is unverified until the host rebuild.

### Re-verification — 2026-10-03 (wrangler 4.147.0)

`d52d3eeb4..341c8bd36`: `flake.nix` changes only the `wranglerPkg` pin: version 4.147.0, its lock and both hashes (`341c8bd36`), with the rationale comment. Nothing this record governs (ADR-2122 — Role service accounts, /run/secrets, and the identity port) changes meaning. The decision holds. Re-verified by `git log d52d3eeb4..341c8bd36 -- <verified_paths>`. Nix was not evaluated here; the image is unverified until the host rebuild.

### Re-verification — 2026-10-03 (mermaid-cli hold note)

`341c8bd36..cff75f7ea`: `flake.nix` changes only the comment above `mermaidCliPkg` (12.0.0 held, re-evaluation recorded); no pin, hash or gate changes (`cff75f7ea`). Nothing this record governs (ADR-2122 — Role service accounts, /run/secrets, and the identity port) changes meaning. The decision holds. Re-verified by `git log 341c8bd36..cff75f7ea -- <verified_paths>`. Nix was not evaluated here; the image is unverified until the host rebuild.

### Re-verification — 2026-10-03 (web-researcher hold note)

`cff75f7ea..09e6271e9`: `flake.nix` changes only a comment in `webResearcherMcpPkg` (v1.49.4 held: needs Go 1.27.1, beyond the pinned nixpkgs); no pin, hash or gate changes (`09e6271e9`). Nothing this record governs (ADR-2122 — Role service accounts, /run/secrets, and the identity port) changes meaning. The decision holds. Re-verified by `git log cff75f7ea..09e6271e9 -- <verified_paths>`. Nix was not evaluated here; the image is unverified until the host rebuild.

### Re-verification — 2026-10-03 (ruflo memory governed, 1fc26c786)

`09e6271e9..1fc26c786`: `config/role-accounts.json` adds `poker-citizen-*` and `poker-coach` to `secret_bearing_programs`, the roles `ab-poker-citizen-dreamlab-txbt4` (uid 971, `house.key` ← `POKER_CITIZEN_KEY_FILE`, at-rest source `/var/lib/agentbox/secrets/poker-citizen-dreamlab-txbt4.key`) and `ab-poker-coach` (uid 972, `coach.key` ← `POKER_COACH_KEY_FILE`; an identity only, no funds), and the BLAKES7 ledger dir `/var/lib/agentbox/events/sidestr/poker-citizen-dreamlab-txbt4` (`971:devuser 2750`, seeded once) (`bde96a334`, `18a85577c`). `flake.nix`: `34f322740` projects `[sidechain].faucet_units`/`faucet_sats` into `[program:sidestr-faucet]`'s environment; `aeca58df6` passes `SIDESTR_PEG_SCRIPT` to the per-chain producer; `bde96a334` adds the `pokerCitizenSeats` map and bakes `[program:poker-citizen-<name>]` per `[poker_citizen.<name>]` (the package gate now counts a seat); `18a85577c` bakes `[program:poker-coach]` under `[poker_coach]`; `b83e0e5d7` adds `findutils` to both producer PATHs; `012bf98f5` adds `rufloGovernedPkg` — `ruflo`/`claude-flow` wrappers that exec `mcp/servers/ruflo-memory-cli.cjs` for `memory` and otherwise run `rufloPkg` with `RUFLO_DAEMON_AUTOSTART=0`, `CLAUDE_FLOW_DISABLE_BRIDGE=1` and `CLAUDE_FLOW_MEMORY_PATH` under `~/.cache` as overridable defaults, `claude-flow-mcp` symlinked through unchanged — and swaps it for `rufloPkg` in the gated package list (ADR-2123). Both new programs are `user=devuser` with their key in the `_KEY_FILE` form, the shape `isolate` rewrites under the flag. `agentbox.toml`: `34f322740` adds `[sidechain].faucet_units = 1000`/`faucet_sats = 2000`; `29bff6d94`, `5241b28e7` and `aeca58df6` switch `[sidechain.dreamlab-txbt4]` on (`enabled = true`, `interval = 60`, `peg_script`); `bde96a334`/`f2dfc5bfa` add `[poker_citizen.dreamlab-txbt4]` (the BLAKES7 seat on `:3451`, `asset_id`); `18a85577c` adds `[poker_coach]`; `a2ffa05eb` moves `[toolchains].ruflo_console` beside `ruflo` and sets it `true`. `schema/agentbox.toml.schema.json` declares `faucet_units`/`faucet_sats`, `peg_script`, the `[poker_citizen.<name>]` sub-objects and `[poker_coach]` (`bde96a334`, `a2ffa05eb`, `18a85577c`). `management-api/lib/system-manifest.js` adds the rebuild-class catalogue entries `poker-citizen-dreamlab-txbt4` (requires `sidechain.dreamlab-txbt4.enabled`) and `poker-coach` (`bde96a334`, `18a85577c`). `lib/agentbox-manifest.nix` (`4645702a5`) copies `config/custody/env-classes.json` into the hermetic crate check and rewrites `role_accounts.rs`'s path to it, so the key-variable rule's test no longer reads outside the sandbox. `config/sidechain/run-producer.sh` passes `--peg-script` (`aeca58df6`): a public output script, not a secret. `config/entrypoint-unified.sh` changes in one place (`012bf98f5`): three exports in the runtime-env block after `RUFLO_DAEMON_AI_WORKERS` — `RUFLO_DAEMON_AUTOSTART` (default `0`), `CLAUDE_FLOW_DISABLE_BRIDGE` (default `1`) and `CLAUDE_FLOW_MEMORY_PATH` (default `/home/devuser/.cache/ruflo/memory`), each `${X:-default}` so an operator export wins (ADR-2123). `config/custody/env-classes.json` (`1fc26c786`) classifies those three switches NON_SECRET beside `RUFLO_DAEMON_AI_WORKERS` (paths and switches, no secret). The other new names (`SIDESTR_PEG_SCRIPT`, `SIDESTR_FAUCET_UNITS`/`_SATS`, `POKER_COACH_*`) are not in the table; `node scripts/ci/env-secret-inventory.js --check` passes at HEAD because none is credential-shaped and the two key paths are the `_KEY_FILE` form carried by a role. The decision holds and its `e3b06d688` rule is seen working: both key-holding programs arrived with a role in the same commits, so `isolate` has nothing to refuse. The role table in this record lists 970 as the last row; 971 and 972 are the two rows this note adds. `[security].role_isolation` still ships `false`. `isolate` was not run here. Re-verified by `git diff 09e6271e9..1fc26c786 -- <verified_paths>`. Nix was not evaluated here; the image is unverified until the host rebuild.

### Re-verification — 2026-10-03 (runtime-env path escape, 34f5e4254)

`1fc26c786..34f5e4254`: `config/entrypoint-unified.sh` changes one line in the runtime-env heredoc — `CLAUDE_FLOW_MEMORY_PATH` is escaped so it resolves in the sourcing shell (`$HOME/.cache/ruflo/memory`) instead of as a root-side `/home/devuser` literal (RC-X1-01, `34f5e4254`). No path, gate, projection or program this record governs changed. Nothing this record decides changed.

## Re-verification — 2026-10-07 at cca7ea3b151be3ea44907581d40271c714b07dd0

Most of the change since `34f5e4254` leaves the governed mechanism alone. `68a77b1bf`, `1afd80dd1`, `dfbcd69d9` and `57bbd3fad` only move the `flake.nix` `vaultSrc` pin, through `d33400fa6`, `f0ba2b2a5` and `7ff259ca3` to `f1147d915`. That pin is read only by `lib/vault.nix`, which `flake.nix` now imports at `:925` instead of `:781`. `7dadf61d7` replaces the four hand-listed `n2c.buildLayer` calls with `lib/image-layers.nix` (ADR-2132). `a98aba880` bakes `sealmapPkg`. In `agentbox.toml`, `b1e42f148` sets `label_log = false` and `e4e4f5fb6` sets `zai_max_tokens = 131072`; `a449138f2` changes one line there. `cc5f5dcc0`, `2bc789d33`, `09a024b12` and `feb608318` add `[diagram_review]` to the manifest, schema and CATALOGUE and add `[program:diagram-review-cron]` (`user=devuser`, `TZ="UTC"`). That program holds no secret file, so under this record it correctly takes no role. `4f09c96b2` adds `[ruvector].reader_role`/`hba_scram` to both manifests. `RUVECTOR_READER_PASSWORD` is read only by `scripts/ruvector-sidecar-update.sh`, outside the boot path, and is not projected into any supervisor block. `c25eee9b9` merges the ADR-2123 ruflo wrapper, the three runtime-env exports and their NON_SECRET classifications into the first-parent line; those were already re-verified at `1fc26c786`/`34f5e4254`. Three commits do touch the governed surface. `6e4e4a0f8` makes `run-faucet.sh` read the chain's parent from `chain.json` and serve BLAKE2b parents with `nostr-bbs-sidestr-admin`. The key still comes from `SIDESTR_FAUCET_KEY` and the role-isolation ledger path is unchanged, and the supervisor blocks change only `environment=` (PATH gains `nodejs_22` and `pokerCitizenPkg`), which is the only difference `isolate` permits, so `ab-faucet-*` custody holds. `afc8a0ed6` adds `AGENTBOX_FORUM_GOVERNANCE_RELAY`/`_SIGNERS` (a relay URL and pubkeys) to management-api's environment but classifies neither new reader in `config/custody/env-classes.json`. As a result `node scripts/ci/env-secret-inventory.js --check` fails at `cca7ea3b1` with `UNCLASSIFIED AGENTBOX_FORUM_GOVERNANCE_SIGNERS` (`management-api/adapters/orchestrator/local-process-manager.js:521`) and `UNCLASSIFIED SSH_AUTH_SOCK` (`management-api/lib/ontology-apply.js:771`), against PASS with 660 names at `34f5e4254`. `c8fd6f494` classifies both names, SIGNERS as NON_SECRET and SSH_AUTH_SOCK as DEVUSER_CLASS under the Q8 exception, since it grants use of the agent's keys. The gate then passes with 662 names (ROLE 11, DEVUSER_CLASS 36, NON_SECRET 615), and `tests/security/env-secret-inventory.node-test.js` gives 13 of 13. The stamp moves to that commit. At HEAD these suites pass: role-isolation-supervisor 25, role-secrets-delivery 30, role-isolation-boot 22 and role-custody-migrate 33. role-isolation-rehearsal shows 11 passed and 20 failed both here and at `34f5e4254`, because it needs the host and has no identity key. The `/run` and `/run/secrets` tmpfs lines moved in `flake.nix`, and `docker-compose.yml:109-110` are unchanged. The decision holds. The inventory gate is green again, and the two `flake.nix` citations are corrected.

## Amendment — 2026-10-13 at `044f1d689`: the env-class inventory gate went red and is green again

§3a says that every environment variable name the entrypoint, `config/lib/role-custody.sh`, `flake.nix`, the Compose files, management-api and the role-secret consumers read is in exactly one class. The 2026-10-07 re-verification closed with "The inventory gate is green again". At `218dc12c3` that no longer held: `node scripts/ci/env-secret-inventory.js --check` exited 1 with `FAIL (env-secret-inventory): 30 violation(s)`, all `UNCLASSIFIED`, and `tests/security/env-secret-inventory.node-test.js` gave 12/13. It had passed at `c8fd6f494` (662 names).

The 30 names, by the change that introduced them: 15 `_JK_*` boot locals from the ADR-2135 jev-checkpoints wiring; `AGENTBOX_PROXY_PEERS` from S-3; nine from the #24 System One proxy (`AGENTBOX_RUN_DIR`, `AGENTBOX_SYSTEM_ONE_BACKEND`, `AGENTBOX_SYSTEM_ONE_BACKEND_LOCAL`, `AGENTBOX_SYSTEM_ONE_PROXY`, `FACTRAIL_API_KEY`, `_SO_JSON`, `_SO_ON`, `_SO_PROJECTION`, `_SR_PROXY`); and five from #26 (`HP_LOOM_SYNC`, `LOOM_URL`, `LOOM_HP_HOST`, `_HPL_BIN`, `_HPL_STATE`). Five of the 30 were this week's own change, which is the case the gate exists for.

**Cleared by `044f1d689`.** 29 names are `NON_SECRET` (boot locals, paths, switches, URLs, a host name). `FACTRAIL_API_KEY` is credential-shaped, so it gets an exact `DEVUSER_CLASS` entry under Q8 like its sibling `SUBQ_API_KEY`: a provider key factrail reads as devuser, which the boot path only checks for presence to print a warning. `--check` now passes with 691 names (ROLE 11, DEVUSER_CLASS 37, NON_SECRET 643) and the node test is 13/13.

The decision was never falsified: the ROLE set is unchanged at 11, `_AB_ROLE_ENV_VARS` and `config/role-accounts.json` did not move, and no new supervisor program holds a ROLE-class variable. The Phase 5d(iii) HP reconcile runs as devuser through `run_as_devuser` and is passed only `VAULT_REPO`, `LOOM_URL` and `LOOM_HP_HOST`. Under the flag the ROLE variables were already captured and unset by `_ab_role_env_capture` before the reconcile launches, and no ROLE name is exported between the two. `[security].role_isolation` still ships `false`.

| Suite | Result |
|---|---|
| `role-isolation-supervisor` | 25/25 |
| `role-secrets-delivery` | 30/30 |
| `role-isolation-boot` | 22/22 |
| `role-custody-migrate` | 33/33 |
| `RC-X1-06` | 30/30 |
| `RC-X1-07` | 21/21 |
| `compose-role-env` | 15/15 |

`compose-role-env` was 16 at `dc91e092a`; it globs `docker-compose*.yml`, and one file fewer fits the deletion of `docker-compose.hp.yml`. The W10 note that the overlay once passed `AGENTBOX_NSEC` and `AGENTBOX_PRIVKEY_HEX` stays as history: the file is gone, so that route cannot return. `verified_paths` drops `docker-compose.hp.yml` and names no replacement (`compose-role-env` covers the remaining Compose files by glob).

Checked at `218dc12c3` by reading each claim against the code, not by the staleness diff alone. Stamped at `044f1d689`, which adds only the gate fixes in `config/custody/env-classes.json`, the `check-manifest-catalogue` baseline, `services/agentbox-vex`'s README and licence notice, a stale `agentbox.toml` comment, a stale `paths` example in the ontology-augment docs, and the grounding test's stub.

**Re-verified 2026-10-16 at `efa293b8799b`.** The only change to a governed path is the sidecar-first Blender work (ADR-2142): `agentbox.toml` gains `[skills.spatial_and_3d].blender_local = false`; `flake.nix` narrows one `lib.optionals` condition (`wrapGpuBin pkgs.blender` now needs `blender && blender_local`), adds one `ENABLE_BLENDER_LOCAL` env line and reworks a comment; `schema/agentbox.toml.schema.json` gains the `blender_local` boolean; `management-api/lib/system-manifest.js` gains a `blender-local` catalogue entry and a corrected `blender-mcp` summary. No supervisor text changes (the `blender-mcp` program block is untouched), so `/etc/supervisord.roles.conf` parity holds, and no secret-bearing program or role is added. The decision holds. Re-verified by `git diff <previous verified_commit>..efa293b8799b -- <verified_paths>`; no re-implementation was needed.

**Re-verified 2026-10-17 at `e8d59c23c`.** The only change on a governed path since the previous verification is the flat-vault pages default (agentbox `a2c6d5520`, ADR-2028 amendment; Ontomark ADR-OM-007): `[vault].pages = "."` in `agentbox.toml` and the default manifest, the schema default and description for that key, the entrypoint deriving `VAULT_PAGES`/`VAULT_WORKING_PAGES` from it, and the ontology skills' corpus-verb names (`ontomark find|retrieve|tree`). None of it touches this record's decision. Re-verified by `git diff efa293b87..e8d59c23c -- <verified_paths>`; no re-implementation was needed.

Re-verified 2026-10-17 against `f33c4fc030d199ce957f7ba274d428bc6475c159`: the governed-path delta from the flat-vault amendment is the DeepSeek model/default and MCP metadata refresh plus ownership reconciliation for the OpenCode state directory. The reviewed change preserves this record’s capability, identity, memory, vault and isolation invariants; status axes are unchanged.

### ER-9: the gate is rebuild-class

`management-api/lib/system-manifest.js` classified `role-isolation` as `boot`, but `config/bake-devuser-privilege.sh` takes the build-time flag (`roleIsolationBaked` in `flake.nix`) and, at 0, leaves devuser in `wheel` with `NOPASSWD: ALL` on a read-only rootfs. A boot-time flip alone therefore ends in `degraded:devuser-sudo`, so the honest class is `rebuild`. The CATALOGUE entry, `docs/user/configuration.md` and `tests/config/role-isolation-class.test.cjs` now say so. The configs, scrub and delivery are still read at boot; the class records the strictest step.

### ER-6: the identity port refuses the kinds dream-engine signs — decision pending (2026-10-18)

`NEVER_GRANTABLE_KINDS` in `services/nostr-pod-bridge/src/identity_port/acl.rs:71-73` is `27235, 22242, 31400-31405, 38414`, and the loader refuses any grant that names one (`acl.rs:267`). `services/dream-engine/src/governance.rs:9-10` has dream-engine publishing 31400 (panel) and 31402 (case) as JunkieJarvis. The W3b cutover therefore cannot move dream-engine onto the port as designed. Two closures, one to be chosen by the owner:

1. **Carve out agent-authored governance kinds under a distinct signer.** Add a non-human-decision key (say `junkiejarvis-agent`) whose ACL may be granted 31400 and 31402 only, with the human-decision kinds 31403-31405 and 38414 staying never-grantable for every key. The forum then distinguishes human from agent authorship by key, which is what the rationale gate (AC-VC-2, ER-7) needs anyway. Cost: a new key in the custody split, a forum allowlist entry, and the ACL schema gains a per-key exception list.
2. **Keep dream-engine on its own key file.** Nothing changes in the port; dream-engine stays one of the five key-file readers listed under X-1 (`nostr-gateway`, `JunkieJarvis`, `dream-forum-suggestions.mjs`, `nostr-live-mirror.cjs`, `dream-engine`), and W3b's scope is restated to exclude it. Cost: the same-UID boundary stays open for that key.

Option 1 is the one consistent with this record's purpose. Until the owner decides, W3b is blocked on this row and ER-9 (now closed: the gate is rebuild-class).

### ER-6 decided: option 1, an agent-governance signer (2026-10-18)

The owner chose option 1 above. The source half is in `services/nostr-pod-bridge/src/identity_port/acl.rs`:

- **The exception is two kinds wide.** `AGENT_GOVERNANCE_KINDS` is 31400 (panel) and 31402 (case), the kinds dream-engine signs in production; its 31403 appears only in tests, where it stands in for a human. 31401, 31403 to 31405 and 38414 stay never-grantable for every key, the agent key included.
- **It needs a marked key and one operation.** A key declared `"agent_governance": true` is the only kind that may be granted those two kinds, and only on `forum_event`. Such a key may not be granted any other operation, may not share a grant with an ordinary key, and may not be the `mirror_root`. An ordinary key is still refused both kinds on every operation.
- **The ACL loader is the gate.** The port checks a signing request only against its grant's kind list, so the loader's refusal is what keeps the boundary; the tests enumerate every refusal.
- **Nothing is live yet.** `config/custody/identity-port-acl.json` grants no agent key, because the key does not exist. The owner steps are: generate the key independently (never derived from `k_id`, ADR-2101 Decision 3) into the key directory, declare it in the ACL with a `forum_event` grant of 31400 and 31402 for dream-engine's uid, add its pubkey to the forum's governance allowlist, rebuild the image, and move dream-engine from its key file to the port (W3b).


Re-verified 2026-10-19 at `dfe78f0766e52ae6cfbae32c395e22c9590d6785`: Reviewed the rebuild-class catalogue correction and custody classification; the agent-governance exception is restricted to panel/case kinds on independently marked keys. The shipped ACL and role-isolation flag remain unchanged, so the consumer/key cutover remains inactive. Existing implementation and activation statuses are retained.

Re-verified 2026-10-19 at `52183d76fde866ab1f05aea524aeea33d8573c3f`: The reviewed flake delta adds the local-cuda-gated stable nvcc link, and the entrypoint/catalogue propagate and describe its scoped host compiler. Backend and wrapper gates pass (23 and 21 assertions); no ingress, role isolation, durable adapter, retrieval or subsystem gate is changed. Image evidence will be regenerated for the new layer closure. Existing status axes are retained.

Re-verified 2026-10-19 at `3acd4fa08f06e2c4543debd46f0ce51605033d3e`: the reviewed delta adds the collaboration and welfare floor (ADR-2144) — one new manifest key `[claude_code].floor`, a floor block and managed-path projection in the entrypoint's instructions and Codex-append sections, two `instructions-project` flags in `agentbox-manifest`, and `config/hooks/decline-recorder.cjs`. No ingress, role isolation, durable adapter, retrieval, skill-routing or compaction mechanism this record governs is changed; its gates pass unchanged. Existing status axes are retained.

Re-verified 2026-10-20 at `61f27d5b375f9838ef7b7334e3f984d0d4a9ea70`: reviewed the governed-path delta for the managed floor (ADR-2144) and alpha.17 forge/proxy launcher (ADR-2145). The schema and capability catalogue now register these settings, with boot-class floor projection and rebuild-class forge/proxy changes. Bridge path dependencies use the same alpha.17 source as the server; the independent core-only registry dependency retains its upstream pin. Claude Code 2.1.304 and Codex 0.163.0 retain the full upstream package resources. Manifest validation, all 94 catalogue gates, 37 targeted Node tests, 12 instruction-layer assertions and skill lint pass. No ingress publication, adapter dispatch, retrieval geometry, mount or role-isolation gate changes. Build and activation evidence is pending; existing status axes are retained.

Re-verified 2026-10-20 at `653b8b6387470eaa3be6c20e6dbd2208e538a985`: reviewed the merged activity-sink registration in the root entrypoint and profile projector, its default-off manifest gate, schema and boot-class catalogue entry. The hook remains inactive; no sink URL, token or new prompt egress is configured. The independent managed floor remains on. Claude Code 2.1.304 and Codex 0.163.0 change pinned CLI resources, not the Jev/factrail hook protocol; their existing replay mechanisms are unchanged. Activity-sink and hook-registration tests pass (50), the Rust projector suite passes (196), manifest validation and all 95 catalogue gates pass, and the generated egress register is in sync. No changed ingress binding, mount, role isolation, retrieval geometry or adapter dispatch. Build and activation checks remain pending. Existing status axes are retained.

Re-verified and deployed 2026-10-20 at `dd6ff7e065a9a2851f7cfa9fa8c71305ce2a8782`: the reviewed flake/Compose delta adds only a root-owned 1 MiB tmpfs at `/etc/claude-code` so boot can project the managed floor on the read-only rootfs. Live file is uid 0, mode 0644, agent-readable and agent-unwritable; the same floor is present in the 13,605-byte Codex instructions. Root and all eight Claude profiles each register the three decline events once. Native pod alpha.17 serves `/forge` (HTTP 200), with testnet policy and zero mirror follows/announce relays; activity sink remains off. Readiness has no degradation, 32 persistent mounts are unchanged, and the other 17 containers are unchanged (speech-to-text was separately rebuilt for its tested marker-ordering fix). The image SBOM/VEX evidence was regenerated for the shipped image; this does not claim an online vulnerability scan or cover the host and sidecars. Existing decision and status axes are retained unless the record explicitly states activation below.


## Re-verification — 2026-10-21

The manifest diff only selects minimal thinking and a 20-minute cap for the final deepsec sweep; feature gates, identity policy, corpus paths and memory geometry are unchanged. The composition diff refreshes locked package/source versions and the Go compiler for web-researcher. Supervisor blocks, ingress bindings, adapter dispatch and persistent mounts are unchanged. The generated Compose file is byte-identical. Manifest validation, the 95 catalogue gates, 45 agent-reconciliation checks and 25 role-supervisor checks pass. This is source verification; image activation and live checks remain separate deployment evidence.

Re-verified at `c8c20341c66feec751fe6234167c220c70fe2ffb`: the only governed code delta is the REUSE
Sphinx builder string correction. Both documentation outputs and all 872
enabled package tests pass; 23 runtime-delivery checks pass. Runtime
boundaries and activation status are unchanged.

Re-verified at `9173cdba6f0a84556bbd4c059db0a7e823aa7a2d`: the governed delta isolates Typepy 1.3.5
and fixes wrapper arguments for host-only sbomnix. Its dependency suites
pass (834 Typepy, 1682 SimpleSQLite), 23 delivery checks pass, and an actual
shipped-path smoke scan emits CycloneDX, SPDX and CSV. Runtime and activation
contracts remain unchanged.

## Re-verification — 2026-10-21 at 73bd631c0

Reviewed the committed change to the Codex home: the parent tmpfs becomes a
named volume; its package volume and credential bind remain independent. No
supervisor, ingress, toolchain, feature-gate, scanner or instruction-projector
code changes. Compose persistence and runtime-delivery checks pass (24 tests),
Compose refresh checks pass (3 tests), and role-supervisor checks pass (25 tests).
This mount migration is explicitly outside fast activation (ADR-2147).

## Re-verification — 2026-10-21 at 395380f71

Reviewed the committed remote-media change against this record. Nix changes
only the ComfyUI MCP dependency closure and its existing builtin/external gates;
`skills/mcp.json` changes only Blender's declared protocol. Blender's optional
local binary, proxy and background-job safety boundaries remain intact. No
identity, ingress, daemon role, instruction projection, persistent mount, scanner
or vendor-routing behavior changes. Media checks pass: 23 Node tests, 12 graph
client tests and 9 downloader tests. Runtime/Compose checks pass (27 tests),
role-supervisor checks pass (25), skills lint and loopback-port checks pass.
Sidecar image activation is tracked separately in the host deployment receipt.

Re-verified 2026-10-22 at `0382cc4b5e34f75a62184bf350f865533010dc52`: reviewed the delta adding an independent, opt-in Isaac Sim lifecycle and live-class service catalogue entry, the 130th routed skill, pinned regional ComfyUI nodes/model metadata, and Blender background Python failure propagation. Existing ingress, role isolation, instruction projection, durable adapters, retrieval geometry, System One selection and image evidence boundaries are unchanged. Isaac runner/contract (15), GPU picker, launcher selection, Blender bridge (19), role supervisor (25), skill lint and catalogue checks pass. Isaac vendor-image and fixture verification remains staged until executed.

**Re-verified 2026-10-23 at `96e5c286584b`.** The only change to a governed path since `0382cc4b5` is `config/custody/env-classes.json`: 25 names added to NON_SECRET by exact entry (forge relay and follow lists, zone group public keys and the `AGENTBOX_ZONE_INBOX_SK_FILE` path, isaac-sim and comfy compose switches and ids, and boot locals in `entrypoint-unified.sh`). None carries a secret value; the key file path follows the `AGENTBOX_BRIDGE_SK_FILE` precedent, so the key itself never enters the environment. No ROLE or DEVUSER_CLASS row changes and no supervisor text changes. The decision holds. `node scripts/ci/env-secret-inventory.js --check` passes apart from `MING_GPU`, which is read only by the untracked `docker-compose.speech-ming.yml`. Re-verified by `git diff 0382cc4b5..96e5c286584b -- config/custody/env-classes.json`.

**Re-verified 2026-10-23.** `tests/config/role-isolation-rehearsal.test.sh` case 18 hard-coded `dreamlab-txbt4` as off; the shipped `agentbox.toml` has it enabled, so on a first runner execution (d) correctly failed on that chain. The case now reads the shipped flag; case 19 still pins the enabled-but-unbaked verdict. The decision is unchanged, 31 of 31 cases pass, and the Contract tests run on GitHub is green.

**Re-verified 2026-10-23 (second pass).** `config/custody/env-classes.json` gained one exact NON_SECRET entry, `MING_GPU`, a GPU device index read by the experimental Ming speech compose file. No role, secret or class boundary moves; the decision is unchanged and the inventory gate passes with 718 names.

Re-verified 2026-10-23 at `951ada931e235ad45b61b2bef90b7e5c76f8d76c`: flake.nix delta touches no role-isolation code. Re-read at HEAD: `roleIsolationBaked = securityCfg.role_isolation or false` (flake.nix:3683), the identity-port supervisor program and its ACL wiring (flake.nix:2820-2831), `agentbox-manifest role-accounts isolate` (flake.nix:2823), and the shipped flag still off by default. NODE_OPTIONS is added to the image env only, not to role-scoped `env -i` programs. `bash tests/config/role-isolation-supervisor.test.sh` passes 25/25 and `node --test tests/security/compose-role-env.test.mjs` passes 16/16 in a detached worktree at HEAD. The rebuilt-image rehearsal named in the review trigger was not run.

### Re-verification — 2026-10-29 (ADR-2154 Pele renderer)

`21769a881..d1dd896f4`: `flake.nix` replaces the `mermaidSidecarCliPkg` shell wrapper with `lib/pele.nix` (`pele-render` and an `mmdc` shim, still gated by `[skills.docs].mermaid`) and puts the two commands in `npmCliGatedPackages` in its place; no other gate, pin or supervisor text changes. Nothing ADR-2122 governs changes meaning. The decision holds. Re-verified by reading `git diff 21769a881..d1dd896f4 -- flake.nix` (new hunks only). Nix was not evaluated here; the image is unverified until the host rebuild.


Re-verified 2026-10-29 at `00039efb1e4a70402df86ad19cf76894fe3b9a8f` for ADR-2155. Reviewed the typed-decision activation diff against this record: the changed manifest, bootstrap, catalogue or source-pin hunks do not alter its governing boundary. Existing status axes and runtime evidence limits are retained. No image or service activation is claimed.


Security follow-up re-verified 2026-10-29 at `7d8c3b2dfe165f4ab3f8a5e4f62b8294ea7b155d`: the changed hunks drop privilege before workspace credential writes, replace credentials atomically, reject typed-decision redirects and retain the timeout through response parsing. The stalled-body, planted-symlink and HTTP307 regressions pass. These strengthen the existing boundaries; status axes and activation limits are unchanged. The original Deepsec report remains BLOCK with a separate remediation receipt, not a claimed clean rescan.
## Addendum 2026-10-29: a socket group may be owned by devuser (ADR-2153)

The session plane (`services/agentbox-sessions`) runs as `devuser`, because it must own devuser's tmux server and it launches agents, which a role account never hosts. Its unix socket still has to be reachable by `ab-gateway` when `[security].role_isolation` is on, which needs a shared group. The validator required every group's `owner` to be a role, so a group with no role account could not be declared. It now accepts `devuser` as owner, with `devuser` required to be a member (chgrp needs it), no secret-env clash check (there is no role secret), and **no `/run/secrets/<group>` directory** in the delivery plan, since devuser owns `/run` and the socket lives at `/run/agentbox-sessions/`. The table gains `ab-sessions` (gid 973; members `devuser`, `ab-gateway`). Authorisation is unchanged in kind: `SO_PEERCRED` against `config/custody/session-plane-acl.json`, never the socket mode.

Verified at dcbdbeb8a: three validator tests (a devuser-owned group validates and gets no secrets directory; a devuser-owned group without devuser as a member is refused; the repository table declares `ab-sessions`), the full `agentbox-manifest` suite (155 unit tests and the integration suites), and `tests/config/role-isolation-supervisor.test.sh` (25 passed, including that every program naming a key variable has a role). The identity port's group, its `sockdir` plan line and its env export are unchanged.

Re-verified 2026-10-30 at `29a4b4939`: the agentbox.toml delta is three lines inside [system_one] only (bind 0.0.0.0:8094, network = true, local_only = []); this record's sections are untouched. The system-one proxy now listens on the private docker networks; it remains a devuser-run program holding the vendor keys, so the operator-accepted consequence (any container on those networks can spend the key) is recorded in ADR-2139's 2026-10-30 amendment, not a role-isolation change.

Re-verified 2026-10-30 at `cd3a29899`: the delta in schema/agentbox.toml.schema.json is [system_one] only (new `network` and `local_only` properties; `bind` admits 0.0.0.0/RFC 1918); management-api/lib/system-manifest.js gains one entry, `system-one-network`; scripts/agentbox-config-validate.js changes only the [system_one] E080 bind rule. This record's sections are untouched.

Re-verified 2026-10-30 at `68c48d1c3`: scripts/activation/role-isolation-rehearsal.sh now derives socket dirs only for groups owned by a role account, matching the plan (`agentbox-manifest role-accounts isolate` emits no sockdir for the devuser-owned ab-sessions group). The rehearsal test passes 31/31; it failed check (a) on every scenario since the session-plane group landed.

Re-verified 2026-10-30 at d0e9ca786: the only change to the governed paths is the new `[system_one].skill_list_at_least` key and its schema property (router runner-up listing, ADR-2091); no section this record governs changed.

Re-verified 2026-10-31 at `b65c3d4ed`. Governed paths changed: `agentbox.toml`: comments only: corpus verbs named as `ontomark`, flat-layout wording (`f4beec643`, `7aa9365d4`); `config/custody/env-classes.json`: two retired path variables, `ONTOLOGY_PAGES_DIR` and `AGENTBOX_VAULT_LEGACY_PATHS`, leave the `NON_SECRET` class now that nothing reads them (`eff6c29c1`), and `ONTOMARK_BIN`, the binary name `management-api/lib/ontology-apply.js` reads, joins it beside `VAULT_BIN` (`b65c3d4ed`); no secret or role class changed; `config/entrypoint-unified.sh`: the `ONTOLOGY_PAGES_DIR` / `AGENTBOX_VAULT_LEGACY_PATHS` override tier is removed (ADR-2028 re-verification), `ONTO_PAGES` reads `VAULT_PAGES`, and the Phase 5d skip line says "[vault] liveness gate" (`7aa9365d4`); `flake.nix`: the ontomark comment now names the verbs it owns (`4a07fbfb3`); `management-api/lib/system-manifest.js`: the `[vault].pages` fallback is `"."`, matching the schema default (`eff6c29c1`); `schema/agentbox.toml.schema.json`: the `[vault].working` description says pages sit at the working root (`f4beec643`). No section this record governs changed; the decision holds. Re-verified by `git diff 67ab0c541..b65c3d4ed -- <verified_paths>`; no re-implementation was needed. The image carries it at the next rebuild.

Re-verified 2026-10-31 at `9dadda3ed`. Governed paths changed: config/custody/env-classes.json gains one NON_SECRET name, RUVECTOR_HYBRID_FUSION; no role, secret or identity-port entry changed. No section of this record's decision changed; re-verified by `git diff b65c3d4ed..9dadda3ed -- <verified_paths>`.

## Re-verification — 2026-10-31 at `2fcb18f1d` (corpus ingest classification)

The only governed path changed since `b65c3d4ed` is `config/custody/env-classes.json` (`git diff b65c3d4ed..2fcb18f1d -- <verified_paths>`). Two changes: `RUVECTOR_ADMIN_WRITE` joins NON_SECRET by exact entry (a break-glass switch read by `scripts/corpus-memory-ingest.mjs`; it is `true` or absent, and carries no value worth protecting), and `scripts/corpus-memory-ingest.mjs` and `scripts/lib/ruvector-bulk.mjs` join `sources`, so the inventory now scans the new writer and the helpers it shares with `ruvnet-brain-ingest.mjs`. Every other name those files read (`RUVECTOR_PG_CONNINFO`, `XINFERENCE_ENDPOINT`, `EMBEDDING_MODEL`, `VAULT_PAGES`, `VAULT_WORKING_PAGES`, `VAULT_REPO`, `AGENTBOX_PG_NODE_PATH`) was already classified. No ROLE or DEVUSER_CLASS row moves and no supervisor text changes. The decision holds. `node scripts/ci/env-secret-inventory.js --check` passes with 715 names (ROLE 11, DEVUSER_CLASS 37, NON_SECRET 667) and `tests/security/env-secret-inventory.node-test.js` gives 13 of 13.

Re-verified 2026-10-31 at `8929bacac` (merge of the corpus-memory ingester). The two notes above were written on parallel branches; this merge combines them, so `config/custody/env-classes.json` now carries both `RUVECTOR_HYBRID_FUSION` and `RUVECTOR_ADMIN_WRITE` in NON_SECRET. No role, secret or identity-port entry changed; `env-secret-inventory --check` passes on the merge.

Re-verified 2026-10-31 at `97f298db5`: the only delta on this record's governed paths since the previous verification is the sprint-W7 additive work (ADR-2139 Decision 5 `state_budget_tokens`; ADR-2090 `bypass_projects`): new optional keys that default to today's behaviour, in agentbox.toml, config/entrypoint-unified.sh, management-api/lib/system-manifest.js, schema/agentbox.toml.schema.json, setup/agentbox.default.toml. None of it touches this record's decision. Re-verified by `git diff 753788564..97f298db5 -- <governed paths>`; status axes unchanged.

## Re-verification — 2026-10-31 (`1e41b64b624af97cf49771d08da82fbf3743acbd`)

Tripped by the W8 ADR-sprint changes. Governed-path delta since `753788564`: `agentbox.toml` gains only four `[model_routing.routes]` entries (`diagram-polish`, `diagram-narrative`, `diagram-synthesis`, `seal-review`) and a comment block (ADR-2130); `schema/agentbox.toml.schema.json` widens the `model_routing.routes` host pattern to `claude|codex|loom|zai` and adds those four keys (ADR-2130). No key, table or code path this record decides is touched, so the decision and status axes are unchanged. Judged from the diff (re-runnable: `git diff 753788564..1e41b64b6 -- config/role-accounts.json services/agentbox-manifest/src/role_accounts.rs services/agentbox-manifest/src/main.rs lib/agentbox-manifest.nix config/lib/role-custody.sh config/entrypoint-unified.sh flake.nix docker-compose.yml agentbox.toml setup/agentbox.default.toml schema/agentbox.toml.schema.json management-api/lib/system-manifest.js tests/config/role-isolation-supervisor.test.sh tests/config/role-secrets-delivery.test.sh tests/config/role-isolation-boot.test.sh tests/config/fixtures/role-isolation/supervisord.conf config/custody/env-classes.json scripts/ci/env-secret-inventory.js management-api/lib/role-secret.js services/nostr-pod-bridge/src/role_secret.rs services/nostr-pod-bridge/src/bootstrap.rs tests/runtime-contract/RC-X1-06.sh config/custody/identity-port-acl.json services/nostr-pod-bridge/src/identity_port/mod.rs services/nostr-pod-bridge/src/identity_port/server.rs management-api/lib/pod-signer.js scripts/activation/role-isolation-rehearsal.sh scripts/activation/role-isolation-rehearsal.host.sh tests/config/role-isolation-rehearsal.test.sh tests/config/role-isolation-class.test.cjs config/bake-devuser-privilege.sh tests/runtime-contract/RC-X1-07.sh tests/security/compose-role-env.test.mjs docker-compose.override.yml tests/config/role-custody-migrate.test.sh config/sidechain/run-producer.sh config/sidechain/run-faucet.sh config/sidechain/mirror-sync.sh`; re-run at integration and the summary above matches it), not by re-running this record's own acceptance checks.

Re-verified 2026-10-31 at `2f15c531b02b8f8393d68d29ce3491712bdd862c` (W7 and W8 integration, `adr-sprint/w78`). Governed-path delta since `97f298db5`: `agentbox.toml`: the four `[model_routing.routes]` diagram routes with their comment block (ADR-2130), and a wording fix on the `bypass_projects` comment (brackets forbidden, scoped to skill routing; ADR-2090); `config/entrypoint-unified.sh`: one line, the `system-one-project --format json` call no longer discards stderr, so a refused slot's reason reaches the boot log (zero bytes on the shipped manifest, checked; the call is still `|| true`, so boot behaviour is unchanged); `management-api/lib/system-manifest.js`: one summary string, the `bypass_projects` wording scoped to skill routing (ADR-2090); `schema/agentbox.toml.schema.json`: the `model_routing.routes` host pattern widened to `claude|codex|loom|zai` with four route keys (ADR-2130), and the `bypass_projects` item pattern forbidding `[` and `]` with its description scoped to skill routing (ADR-2090). Read from the diff and checked against the merged tree's gates (cargo, jest, validator); nothing it changes is a key, table or code path this record decides, so the decision and status axes are unchanged. Re-run: `git diff 97f298db5..2f15c531b -- agentbox.toml config/entrypoint-unified.sh management-api/lib/system-manifest.js schema/agentbox.toml.schema.json`.

## Re-verification — 2026-11-01 (ADR-2164 amendment)

Governed path `config/entrypoint-unified.sh` changed since `2f15c531b`: two hunks (`git diff 2f15c531b..e1893e236 -- config/entrypoint-unified.sh`), both inside the trajectory-recorder hook registration block (its comment, the removed `TRAJ_CONNINFO` input, the `pfx` prefix and the command join), which stops inlining the database conninfo and the learning gates into the registered command. Nothing else in the file changed in that range. This record's claims do not concern that block (matches for trajectory/TRAJ_/RUVECTOR_PG_CONNINFO in it: 1, none about the registration). Decision unchanged; `verified_commit` bumped.

## Re-verification — 2026-11-01 (`cc949bb79`)

Governed-path delta since `e1893e236` is the RuVector Postgres credential custody change (ADR-2164 amendment 2), nothing else:

- `agentbox.toml`: the two `conninfo` URLs drop the `@@RUVECTOR_PG_PASSWORD@@` placeholder password, with their comments.
- `config/custody/env-classes.json`: `RUVECTOR_PG_CONNINFO` and `_PG_PW_ESC` entries removed, `RUVECTOR_PG_PASSWORD` reworded, the parts and `RUVECTOR_PG_PASSWORD_FILE` classified `NON_SECRET`.
- `config/entrypoint-unified.sh`: adds `_ab_pg_credential_prepare` and the credential-scrub block, replaces every `RUVECTOR_PG_CONNINFO` site (`.mcp.json`, Codex, ingest command line, runtime-env export, routing-label hook command) with the parts and the password-file path, and removes the claude-flow template copy.
- `docker-compose.override.yml`: drops the injected `RUVECTOR_PG_CONNINFO`; `RUVECTOR_PG_PASSWORD` becomes required (`:?`, no default).
- `flake.nix`: removes the claude-flow config template (`claudeFlowConfigJson` and its `cp`) and the baked `RUVECTOR_PG_CONNINFO` image Env entry, and rewords one dream-engine supervisor comment.
- `setup/agentbox.default.toml`: the two `conninfo` URLs drop the `@@RUVECTOR_PG_PASSWORD@@` placeholder password, with their comments.

Nothing this record decides is changed; its status axes are unchanged. Re-run: `git diff e1893e236..cc949bb79 -- agentbox.toml config/custody/env-classes.json config/entrypoint-unified.sh docker-compose.override.yml flake.nix setup/agentbox.default.toml`.

**Specific to this record (ADR-2164 amendment 2).** The generic note above understates one thing: the change adds a devuser-owned directory, `/run/secrets/ruvector-pg/` (0700, file 0600), inside the `/run/secrets` mount, written by the entrypoint's `_ab_pg_credential_prepare` whether `role_isolation` is on or off. It is outside the role plan (`config/role-accounts.json`, `config/lib/role-custody.sh`): the RuVector password stays a devuser-class credential under the existing Q8 exception, and the exception's mechanism moves from "in devuser's environment" to "in one devuser file", so `RUVECTOR_PG_PASSWORD` is now unset from PID 1 before any child starts. `env-classes.json` drops `RUVECTOR_PG_CONNINFO` and `_PG_PW_ESC`, rewords `RUVECTOR_PG_PASSWORD`, and classifies the parts and `RUVECTOR_PG_PASSWORD_FILE` `NON_SECRET`. `ab_secrets_root_prepare` and the delivery plan do not sweep or reject the extra directory (read, not run); `scripts/activation/role-isolation-rehearsal.sh` was not re-run with it present.

Re-stamped again at `09067b095`: the one further change to `config/entrypoint-unified.sh` since `cc949bb79` extends the credential-scrub block so it also walks every `mcpServers` object in Claude Code's per-user state (`~/.claude/.claude.json`, `~/.claude.json`), where the resolved MCP config is cached. Nothing this record decides is changed. Re-run: `git diff cc949bb79..09067b095 -- config/entrypoint-unified.sh`.

## Re-verification — 2026-11-01 (`3d717c40f`)

Governed path `config/custody/env-classes.json` changed since `09067b095` by three lines: `TASK_ACTION_TOKEN_TTL_MS`, `_SR_BYPASS` and `_SR_BYPASS_EXPORT` added to `NON_SECRET` so the env-secret-inventory gate passes (`git diff 09067b095..3d717c40f -- config/custody/env-classes.json`). All three are durations or non-secret entrypoint locals; no role secret is reclassified. Decision unchanged; `verified_commit` bumped.

## Re-verification — 2026-11-01 (`4f3bd5325`)

Governed-path delta since `3d717c40f`: `config/entrypoint-unified.sh`: the credential-scrub block (`PGSCRUB_MARKER`) now also rewrites Claude Code's backups and the `*.pre-*`/`*.bak*` snapshots of the projected config, writes atomically (sibling temp file, fsync, rename) keeping owner and mode, and scopes its text rules to RuVector's own values (ADR-2164 amendment 4). This record's decision does not concern these changes. Decision unchanged; `verified_commit` bumped. Re-run: `git diff 3d717c40f..4f3bd5325 -- config/entrypoint-unified.sh`.
# W3b source readiness — 2026-11-03

The external-review repair adds the remaining isolation-aware consumers: JunkieJarvis, its nightly suggestions tenant, live mirror, gateway, and Dream governance/digest. With the boot flag on they request purpose-bound operations and never fall back to a local key reader on refusal. Flag-off compatibility retains the existing local paths. This is source readiness, not a flag-on or deployed custody result; this ADR's adoption statuses remain unchanged.

The closed port now admits bounded NIP-17 wrap/open, authenticated forum grant open, fixed kind-42 zone sealing, mirror self-wrap and a separate `governance_event`. These use maintained `nostr-bbs-core` NIP-44/NIP-59/signing primitives and the existing receipt-before-return boundary. Callers cannot supply a generic signing kind through DM/zone operations. Outer recipients must identify the held key exactly once; bodies are capped at 16 KiB. Mirror lookup is public-only: legacy `secret: true` ACLs now fail validation and must migrate to `mirror_wrap`.

The independently marked, optional `agent_governance` key can author 31400/31402 and its own kind-5 withdrawals, plus public-key lookup and allowlisted NIP-42 authentication. It cannot sign as JunkieJarvis or author human decisions (31401, 31403–31405, 38414). The same devuser UID holds both capabilities, so the dedicated operation enforces purpose/key selection rather than claiming isolation between same-UID callers. The gateway's fixed legacy child derivation stays inside custody; arbitrary caller-selected derivation tags remain refused under isolation.

Operator steps remain: independently provision `DREAM_GOVERNANCE_PRIVKEY_HEX` into identity-role delivery, admit its public identity and governance role at the forum, rebuild with matching pinned forum/Solid source and lockfiles, and run the full flag-on boot rehearsal. Browser key minting, historical secret purging, host Docker permissions and activation are separate outstanding custody boundaries. No key was minted, read from a live role secret, or changed by this repair.

Validation: bridge library 108 tests, Dream host 191 tests, 105 focused JavaScript regressions and four bounded-client Node tests passed during development; both Rust crates passed all-target Clippy with warnings denied. These source gates do not establish a live forum ceremony, receipt filesystem ownership or a rebuilt image. Exact fetched-source validation is required before the coordinated dependency pins are accepted.

The [external security review and keyed dispositions](../estate-closeout/w3b-security-review-2026-11-03.md) retain the original scanner BLOCK, dependency-based false-positive controls, bounded repairs and remaining authority/quota/content policies. The delivery amendment wires the optional governance secret through W1 and entrypoint capture. Calendar publication is refused while any configured encrypted zone is active because no encrypted NIP-52 metadata contract exists; new unencrypted creations use request-scoped canonical identifiers. No activation status changes follow from these source repairs.

Re-verified 2026-11-05 at `3beca506c` for ADR-2177: `[program:supersplat]` holds no secret and so needs no role; `tests/config/role-isolation-supervisor.test.sh` passes (25/25).

Re-verified 2026-11-10 at `062487bec` (PR #43, `dream-review-ledger`; ADR-2190). Governed-path delta since `e2b49adfc`: `schema/agentbox.toml.schema.json` gains three optional string properties in the `dream_machine` object (`git_author_name`, `git_author_email`, `artefact_dir`, `:2981-2992`); no other property, type or closure in the schema changes; `setup/agentbox.default.toml` gains the same three keys as commented examples in `[dream_machine]` (`:1513-1515`). The new keys carry a commit name, an email and a directory, none of them a secret, so no program joins `secret_bearing_programs` and no `/run/secrets/<role>/` mount changes. The decision and status axes are unchanged. Re-run: `git diff e2b49adfc..062487bec -- schema/agentbox.toml.schema.json setup/agentbox.default.toml`.

Re-verified 2026-11-10 at `69d4a8488` (PR #43 review fixes; ADR-2190). Governed-path delta since `062487bec`: `schema/agentbox.toml.schema.json` rewrites only the `description` strings of the three `dream_machine` keys added at `062487bec` (`git_author_name`, `git_author_email`, `artefact_dir`, `:2981-2992`): the identity becomes a fallback and the artefact directory notes the legacy-path guard; no property, type, default or closure changes; `setup/agentbox.default.toml` rewords the comments on the two commented-out identity keys (`:1513-1514`) to say "fallback"; no live key changes. The `[security]` role-isolation keys are untouched. The engine now writes a small fallback-identity git config under the running account's `~/.cache/dream-engine/` and points `GIT_CONFIG_GLOBAL` at it for its own process; it reads no role secret and touches nothing under `/run/secrets`. The decision and status axes are unchanged. Re-run: `git diff 062487bec..69d4a8488 -- schema/agentbox.toml.schema.json setup/agentbox.default.toml`.

Re-verified 2026-11-10 at `571c0ad43` (PR #45, ADR-2191, the Bend toolchain). Governed-path delta since `69d4a8488`: `agentbox.toml` gains `[toolchains].bend = true`; `flake.nix` gains `bendLib` and `bendPackages`, one `++ bendPackages` in `allPackages` and one in the `toolchains` layer group, and `ENABLE_BEND` in the image environment; `management-api/lib/system-manifest.js` gains the `bend` entry (rebuild class); `schema/agentbox.toml.schema.json` gains the boolean `toolchains.bend`. Every hunk is an addition apart from one re-wrapped line in the `toolchains` layer group. The change adds a gated language toolchain and no listener, published port, mount, volume, supervisor program, secret, identity, model route, vault path, registry entry or Nostr kind, and it alters no existing gate, so what this record decides is not touched. CI on that commit passed the flake evaluation on both architectures, config validation with the TUI round trip, the contract and adapter suites and the custody rehearsal. Re-run: `git diff 69d4a8488..571c0ad43 -- <verified_paths>`.

Re-verified 2026-11-11 at `237178730` (ADR-2192, ADR-2193, ADR-2194 at `04638a618`; ADR-2195 at this commit). Governed-path delta since `571c0ad43`: `agentbox.toml` gains `[skills.routing] scope = "all"` (ADR-2192) and `cad = false`, `cad_print = false` under `[skills.spatial_and_3d]` (ADR-2195); `config/custody/env-classes.json` classifies the two new entrypoint shell variables `_SR_SCOPE` and `_SR_SCOPE_EXPORT` as non-secret locals; `config/entrypoint-unified.sh` reads `[skills.routing].scope` and, only when it is `all`, adds `AGENTBOX_SKILL_ROUTE_SCOPE=all` to the routing hook command and to `runtime-env.sh` (which also gains one comment line); `flake.nix` gains `supervisordLauncher`, listed ahead of `pythonRuntimeEnv` in `pythonBasePackages` (ADR-2193: PID 1 is started by the runtime env's interpreter; the entrypoint's `exec supervisord` line is unchanged), `motionRenderPkg` in `skillToolPackages` (ADR-2194), and the CAD gate (ADR-2195): `cadLib`, `cadEnabled`, two gated additions to `spatialPackages`, a gated `[program:cad-engine]` block bound to `127.0.0.1:3245`, gated `/usr/share/fonts` links and `ENABLE_CAD` in the image environment; `management-api/lib/system-manifest.js` rewords the skill-router summary for the scope setting and gains the `cad` and `cad-print` entries (both `rebuild`); `schema/agentbox.toml.schema.json` gains the `scope` enum under `skills.routing` and the `cad` and `cad_print` booleans under `skills.spatial_and_3d`. **Review trigger considered** (a new secret-bearing supervisor program). `[program:cad-engine]` holds no secret, runs as `devuser`, and is gated off; it needs no role. `supervisordLauncher` changes which script the name `supervisord` resolves to, for both the plain and the roles configuration; the entrypoint lines that exec it are unchanged. `tests/config/role-isolation-supervisor.test.sh` (25), `role-isolation-boot.test.sh` (22), `role-secrets-delivery.test.sh`, `role-custody-migrate.test.sh` and `tests/runtime-contract/RC-X1-06.sh` (30) pass on this commit. The role-isolation rehearsal has not been run against an image carrying the launcher. Run on this commit in the container: the configuration jest suites (294 passed), `skill-lint`, `skill-count-check`, the manifest validator, the egress register check, the secret inventory, the crate licensing check, the role-isolation and runtime-contract shell tests, `python-runtime-path` and `cad-launcher`. The flake was NOT evaluated (no Nix in the container) and no image has been built from it. The decision and status axes are unchanged. Re-run: `git diff 571c0ad43..237178730 -- <verified_paths>`.

Re-verified 2026-11-11 at `1e7d1d2b2`. Governed-path delta since `237178730`: `agentbox.toml` only, where `[skills.spatial_and_3d]` `cad` and `cad_print` go from `false` to `true` (ADR-2195, operator's decision) and their comment is reworded. No other key changes. The gated additions this turns on are the ones the previous note describes as gated off: the CAD launcher, wheelhouse and Xvfb in `spatialPackages`, `[program:cad-engine]`, the `/usr/share/fonts` links and, for `cad_print`, OrcaSlicer. None has been evaluated or built. The manifest validator and `tests/config/cad-launcher.test.sh` (35) pass on this commit.

Re-verified 2026-11-11 at `a1d16473e` (skill-estate audit). Governed-path delta since `1e7d1d2b2`: `agentbox.toml` sets `[system_one.consumers].skill_intent = false` (it doubled each routed turn's input for a blind pick that was never adopted; identical picks on the 86 labelled cases at half the cost) and rewords one comment under `[skills.routing]` (the hook is registered with an 8 s timeout); no other key changes. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint and its self-test, skill-count, routing-table, the manifest validator, the router jest suites (104) and configuration jest (301), corpus and parity tests (the corpus's baked-versus-repo comparison fails in this container until the next rebuild carries the new descriptions; CI has no baked tree and skips it). The decision and status axes are unchanged.

Re-verified 2026-11-11 at `924f4282a` (ADR-2196). Governed-path delta since `a1d16473e`: `agentbox.toml` rewords the `[skills.routing].label_log` comment to record that EXP-B8 is over (the key was already `false`); no key changes; `config/entrypoint-unified.sh` drops the `_probe_closure` of the deleted openai-codex MCP server, which would have failed the boot under `ENABLE_CODEX`; `flake.nix` adds `semgrep`, `gitleaks`, `trivy` and `jujutsu` to the ungated `basePackages`; removes `codexMcpPkg`, its `npmServicePackages` entry and its copy into the openai-codex skill folder (the codex CLI, `toolchains.codex` and the codex-plugin-cc payload are unchanged); and gives `[program:podcast-cron]`'s `environment=` PATH util-linux and `vaultPackages` via `lib.makeBinPath`; `management-api/lib/system-manifest.js` drops the openai-codex MCP server from the codex toolchain summary. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (124), skill-count, routing-table, the manifest validator, router and configuration jest, the corpus test (its baked-versus-repo comparison fails in-container until the next rebuild), and the agentbox-manifest and podcast-ingest cargo tests. The Nix changes are not evaluated or built. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `0ed05167b` (ADR-2196, removal of the dead `skills.browser.playwright` switch). Governed-path delta since `924f4282a`: `agentbox.toml` removes `[skills.browser].playwright` and its comment (the key was `false` and drove no skill); `flake.nix` drops `playwright` from the security-exception filter and `ENABLE_PLAYWRIGHT` from the image environment (the playwright skill is gone and local browsers are forbidden here); `schema/agentbox.toml.schema.json` removes the `skills.browser.playwright` property and the `security.exceptions.playwright` block; `setup/agentbox.default.toml` removes the same key. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator, manifest catalogue, configuration jest (301), agentbox-manifest cargo tests (235), skill lint (124). The flake edits are two whole-line deletions, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `f475e0b8e` (ADR-2196, removal of the dead `skills.browser.qe_browser` switch). Governed-path delta since `0ed05167b`: `agentbox.toml` removes `[skills.browser].qe_browser`; `flake.nix` drops `ENABLE_QE_BROWSER` from the image environment (nothing read it); `schema/agentbox.toml.schema.json` removes the `skills.browser.qe_browser` property; `setup/agentbox.default.toml` removes the same key. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: the manifest validator (live and default manifests), manifest catalogue, configuration jest (301), the TUI non-interactive validation (5), agentbox-manifest cargo tests (235). The flake edit is one whole-line deletion, not evaluated. The decision and status axes are unchanged.

Re-verified 2026-11-11 at `2c4b365b4` (ADR-2196, second pass). Governed-path delta since `f475e0b8e`: `flake.nix` puts `torch-bin` and `torchvision-bin` inside `pythonRuntimeEnv` behind `[skills.data_science].pytorch` (replacing a bare, unimportable package), adds `openssl.bin`, `gdal`, `pngquant`, `bun` and `manim` to `basePackages`, `trunk`, `cargo-leptos`, `leptosfmt` and `rust-analyzer` to `wasmPackages`, `arnisPkg` (lib/arnis.nix, pinned v3.4.0) to `skillToolPackages`, and drops the lichtfeld comment from the GPU-wrap list. No published port, mount, secret, identity, route, vault path or registry entry changes, so what this record decides is not touched. Run on this commit: skill lint (123), skill-count, routing-table, manifest validator and catalogue, configuration jest (301), corpus and parity tests (the baked-versus-repo comparison fails in-container until the rebuild), system-one-eval. arnis's source hash was reproduced independently with scripts/nar-hash.py, which also reproduces the pinned StatCraft hash. The Nix is not evaluated or built. The decision and status axes are unchanged.

## Scoped source check — 2026-11-16

The only change to this record's governed paths since its previous `verified_commit` is `25f751250` plus `e188960d9` (a `flake.nix` PATH edit for the same leg) (the diagram-review audit leg: `[diagram_review]` keys `gemini_*` renamed `audit_*` with aliases, `producer_family` added, system-manifest and setup-seed text, a supervisor comment; ADR-2131 amendment of the same date). Checked mechanically: nothing else touched these paths in between. The change does not concern this record's decision, and its claims were not otherwise re-read. Decision and status axes are unchanged.

Re-verified 2026-11-17 at 8c895455a: `agentbox.toml` changes only inside `[system_one]` (`backend` `typesafe` to `laya`, `local_only` filled with eighteen consumers), and `flake.nix` vendors the governance contract module into the management-api and nostr-bridge packages and adds `AGENTBOX_RELAY_ALLOWED_PUBKEYS` to the management-api supervisor environment; this record makes no claim about it.

## Scoped SystemScape mount review — 2026-11-18

Reviewed at `de01d60a408b9eb057a3b6257aabd9f764671c94`; governed deltas: config/entrypoint-unified.sh, docker-compose.yml, flake.nix.
The reviewed source delta is limited to the read-only SystemScape settings mount
and its boot-time link, plus the 0.4.0 package pin and exact upstream lock.
No published port, credential, identity, role or adapter authority changes.
Package tests (49), hosts-layer checks (8), actual boot-block fixture and
persistent-volume checks passed. Production mount acceptance remains separate;
this scoped review does not re-audit unrelated history or promote status axes.

## Re-verification — 2026-11-20 at `9263a39761c0c69e651e77ec1c91be33f015a1b5`

Governed delta: `config/entrypoint-unified.sh` changed in one block: the browser-gpu registration probe (~:2248) now accepts HTTP 200 or 503 from `http://browsercontainer:8931/health` instead of `curl -f` (ADR-2207 D5), a net +2 lines, so every line after ~:2248 sits two lines lower. Nothing else in the file moved; `docker-compose.override.yml` mounts the exchange volume at `/home/devuser/exchange` as well as the kept `/home/devuser/gui-tools` alias, and pins the volume name (`GUI_TOOLS_EXCHANGE_VOLUME`, default `agentbox_gui-tools-exchange`) (ADR-2207 D2). The role-isolation block and the `/run/secrets/<role>` mounts are untouched, and no secret, role account or supervisor program changes. Claim still true. The Decision is unchanged and no claim of this record is falsified by the ADR-2207 sidecar refresh. Commands run: `git diff de01d60a4..9263a3976 -- config/role-accounts.json services/agentbox-manifest/src/role_accounts.rs services/agentbox-manifest/src/main.rs lib/agentbox-manifest.nix config/lib/role-custody.sh config/entrypoint-unified.sh flake.nix docker-compose.yml agentbox.toml setup/agentbox.default.toml schema/agentbox.toml.schema.json management-api/lib/system-manifest.js tests/config/role-isolation-supervisor.test.sh tests/config/role-secrets-delivery.test.sh tests/config/role-isolation-boot.test.sh tests/config/fixtures/role-isolation/supervisord.conf config/custody/env-classes.json scripts/ci/env-secret-inventory.js management-api/lib/role-secret.js services/nostr-pod-bridge/src/role_secret.rs services/nostr-pod-bridge/src/bootstrap.rs tests/runtime-contract/RC-X1-06.sh config/custody/identity-port-acl.json services/nostr-pod-bridge/src/identity_port/mod.rs services/nostr-pod-bridge/src/identity_port/server.rs management-api/lib/pod-signer.js scripts/activation/role-isolation-rehearsal.sh scripts/activation/role-isolation-rehearsal.host.sh tests/config/role-isolation-rehearsal.test.sh tests/config/role-isolation-class.test.cjs config/bake-devuser-privilege.sh tests/runtime-contract/RC-X1-07.sh tests/security/compose-role-env.test.mjs docker-compose.override.yml tests/config/role-custody-migrate.test.sh config/sidechain/run-producer.sh config/sidechain/run-faucet.sh config/sidechain/mirror-sync.sh`. Re-run the diff to reproduce.

## Re-verification — 2026-11-20 at `f6a87328266381a2f2f1bf6ddf7050ebd72eda49`

Governed delta: `config/custody/env-classes.json` gains two `NON_SECRET` exact names, `NIP98_PROXY_REQUIRE_CONFIG` and `NIP98_PROXY_REQUIRE_CONFIG_POLL_MS` (`:573-574`, between `NIP98_PROXY_PORT` and `NIP98_PROXY_ROUTES`); `config/entrypoint-unified.sh` has the W3-05 hunk at `:2336-2348` (net +6 lines; later citations sit six lower); `flake.nix` changes one line, `:3169`, adding `NIP98_PROXY_REQUIRE_CONFIG="1"` to the `nip98-proxy` supervisor `environment=`. The role table, secret files, identity port and ROLE set are untouched, and neither new name is a secret (a switch and a poll interval), so classifying them `NON_SECRET` is consistent with §3a. `scripts/ci/env-secret-inventory.js --check` is the gate for that table.

**Amendment (activation prerequisite, not verified at runtime; ownership and location superseded 2026-11-23, see the re-verification at the end of this record).** `nip98-proxy` is the `ab-ingress` role's program (`config/role-accounts.json:47-50`). The new proxy code treats `EACCES` on the config file like absence (`config/nip98-proxy/proxy.mjs:269-271`, naming "the ADR-2122 ab-ingress role"), and its poll tests readability, not existence (`:1093`). The projection writes that file `chown 1000:1000`, `chmod 600` (`config/lib/nip98-config.sh:33`) under `/home/devuser/workspace/.agentbox/`. With `[security].role_isolation = true` the proxy would run as uid 962, not 1000, so unless a grant outside this diff lets `ab-ingress` read the file, the door stays PENDING and refuses every identity. That is fail-closed and safe, but it is a prerequisite for activating role isolation for this program, and it was not checked here (`agentbox.toml:2613` keeps `role_isolation = false`, so nothing is affected today). Nothing in this record's Decision is falsified. Commands run: `git diff 2ebc3859c..f6a873282 -- config/role-accounts.json services/agentbox-manifest/src/role_accounts.rs services/agentbox-manifest/src/main.rs lib/agentbox-manifest.nix config/lib/role-custody.sh config/entrypoint-unified.sh flake.nix docker-compose.yml agentbox.toml setup/agentbox.default.toml schema/agentbox.toml.schema.json management-api/lib/system-manifest.js tests/config/role-isolation-supervisor.test.sh tests/config/role-secrets-delivery.test.sh tests/config/role-isolation-boot.test.sh tests/config/fixtures/role-isolation/supervisord.conf config/custody/env-classes.json scripts/ci/env-secret-inventory.js management-api/lib/role-secret.js services/nostr-pod-bridge/src/role_secret.rs services/nostr-pod-bridge/src/bootstrap.rs tests/runtime-contract/RC-X1-06.sh config/custody/identity-port-acl.json services/nostr-pod-bridge/src/identity_port/mod.rs services/nostr-pod-bridge/src/identity_port/server.rs management-api/lib/pod-signer.js scripts/activation/role-isolation-rehearsal.sh scripts/activation/role-isolation-rehearsal.host.sh tests/config/role-isolation-rehearsal.test.sh tests/config/role-isolation-class.test.cjs config/bake-devuser-privilege.sh tests/runtime-contract/RC-X1-07.sh tests/security/compose-role-env.test.mjs docker-compose.override.yml tests/config/role-custody-migrate.test.sh config/sidechain/run-producer.sh config/sidechain/run-faucet.sh config/sidechain/mirror-sync.sh`. Re-run the diff to reproduce.

## Re-verification — 2026-11-20 at `0913d5458837d8c4d1fa4b5b3e52b70e7975cb5a` (closeout branch)

Governed delta: `config/entrypoint-unified.sh` changed only in a comment block at `:2333-2339` above the nip98 projection (net +2 lines, so lines after `:2338` move by +2). No executable line changed. `docker-compose.yml` changed only in the R-025 header comment (`:5-10`), one line longer, so lines after `:10` move by +1 (the `"9096:9096"` line is now `:48`). No service, port, mount or environment value changed. `flake.nix` changed only in a comment in the generated compose file's header (R-025, the optional `claude-zai` sidecar, `:4164-4169`): comment text, one line longer, so `flake.nix` lines after `:4165` move by +1. No program, port, mount, environment value or derivation changes. `config/custody/env-classes.json` gains `ISAAC_RUNNER_TOKEN` as an exact DEVUSER_CLASS entry under the Q8 exception (the bearer token `isaac-job.js`, run as devuser, sends to the Isaac Sim runner; ADR-2149 note) and two NON_SECRET names, `HF_HUB_OFFLINE` and `LAYA_HF_HUB_OFFLINE`. The role table, secret files, identity port and ROLE set are untouched, and the class counts quoted in this record are already marked historical. Run: `node scripts/ci/env-secret-inventory.js --check` PASS (742 names read; ROLE 12, DEVUSER_CLASS 37, NON_SECRET 693). Citations in this record to lines after these points are as of their own commit and are not renumbered. Commands run on this commit: `git diff 6a73c5a73..0913d5458 -- <the paths above>` read in full; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified.

## Re-verification — 2026-11-21 at `aa6c38322068d21b39515feeecc128434612051e` (lost beema key)

Tripped by `fix/beema-key`. The governed delta is three hunks, the same in every record it trips: `agentbox.toml` and `setup/agentbox.default.toml` drop one allowlist entry, the operator's lost older beema key `cd37af94…`, and relabel `b41654017f…` as beema in two trailing comments; the manifest golden fixture drops the same entry. This record was read for any claim about those lines and makes none; its decision is untouched. Checked with `git diff origin/main..aa6c38322 -- agentbox.toml setup/agentbox.default.toml services/agentbox-manifest/tests/golden/live-agentbox.toml` and `cargo test` in `services/agentbox-manifest` (all pass).

## ADR-2214 drift check — 2026-11-22

Compared every governed path changed by `fc95b3877` (ADR-2214). Those changes
move `/home/devuser/.gemini` from a tmpfs to the named volume `agentbox-
antigravity-state`, set `[providers.gemini].auth_mode = "oauth"`, add `gemini`
to the OAuth-capable providers, export `AGENTBOX_ANTIGRAVITY_AUTH_MODE` to the
Antigravity consultant, and correct comments and docs. The new name is
classified non-secret alongside `_AGY_AUTH_MODE`. Role accounts and secret
delivery are unchanged. No value, authority, boundary or runtime behaviour
governed by this decision changes. This is source verification, not activation.

## Comment-drift check — 2026-11-23 at `469e55367`

Governed delta: `agentbox.toml` changed only in the comment above `[sidechain.dreamlab-txbt4]` (`:2042-2043`): "Off until the lead starts it" becomes "On since 2026-10-03", which matches `enabled = true` and the baked `autostart=true` producer, mirror and faucet programs. It is line-count neutral, so no `agentbox.toml:NNNN` citation moves, and no key or value changes. No decision, status axis or claim of this record is affected. Run: `git diff 59b1aca1c..469e55367 -- <governed paths>` read in full; the agentbox-manifest crate passes `cargo test` and `cargo clippy --all-targets -- -D warnings`, and `scripts/agentbox-config-validate.sh agentbox.toml` reports the manifest valid.

## Class-count note — 2026-11-23

The counts in the Decision's class list ("ROLE (11)", "DEVUSER_CLASS (35)") are as of the 2026-10-03 record and are historical; the list is not rewritten. At `469e55367` the registry `config/custody/env-classes.json` classifies **38** DEVUSER_CLASS names and **12** ROLE names (the twelfth is `DREAM_GOVERNANCE_PRIVKEY_HEX`, the ER-6 agent-governance signer). `node scripts/ci/env-secret-inventory.js --check` prints `PASS: 743 names read; ROLE 12, DEVUSER_CLASS 37, NON_SECRET 694`. Its DEVUSER_CLASS figure is 37, not 38, because it counts names that a scanned source reads: `SUBQ_API_KEY` is classified but no file in the registry's `sources` reads it. Check both numbers with `node -e 'const c=require("./config/custody/env-classes.json").classes;console.log(Object.keys(c.ROLE).length,Object.keys(c.DEVUSER_CLASS).length)'` (registry) and the `--check` line above (names read). A classification count does not prove a value is set in a running environment.

## Re-verification — 2026-11-23 at `8f3a1af18e1a2b290c26985358285bbe110a8ce4`

Governed delta since `469e55367`: `config/custody/env-classes.json`, `config/entrypoint-unified.sh`, `schema/agentbox.toml.schema.json`, `tests/config/fixtures/role-isolation/supervisord.conf`. In `config/entrypoint-unified.sh` the only hunk is in the `[interaction_plane.proxy]` projection (`:2343-2357`): the fallback branch, taken only when `config/lib/nip98-config.sh` is unreadable, now chowns a root-owned workspace `.agentbox` back to devuser first (`:2348-2350`), and a comment records that the fallback leaves the file `1000:1000 0600` so the door stays closed under role isolation (`:2353-2354`). Five lines added, so lines after `:2347` sit five lower than at `8db362bc5`. `schema/agentbox.toml.schema.json` gains the optional `adapters.connect_timeout_ms` property (ADR-2035: one integer, or a table of per-slot integers, each at least 1) at `:101-145`. It is additive, 45 lines, so lines after `:99` sit 45 lower than at `8db362bc5`; no existing property is changed or tightened. In `tests/config/fixtures/role-isolation/supervisord.conf` the `[program:nip98-proxy]` `environment=` (`:366`) now matches the shipped stanza: `NIP98_PROXY_REQUIRE_CONFIG="1"` is present and the retired AoE variables are gone. `config/custody/env-classes.json` gains `NIP98_TRUSTED_FORWARDED_PREFIXES` as an exact NON_SECRET name (`:585`; a list of route prefixes the management API accepts in `X-Forwarded-Prefix`, `management-api/lib/nip98-url.js:42`, not a credential); that change is the commit this record is stamped at. `node scripts/ci/env-secret-inventory.js --check` prints `PASS (env-secret-inventory): 743 names read; ROLE 12, DEVUSER_CLASS 37, NON_SECRET 694`. The role table, secret files, identity port and ROLE set are untouched. **Amendment (the 2026-11-20 activation-prerequisite note is superseded in part).** That note says the projection writes the config `chown 1000:1000`, `chmod 600` under `/home/devuser/workspace/.agentbox/`, so that under `[security].role_isolation` the proxy (uid 962) cannot read it and the door stays PENDING unless a grant outside the diff is added. Ownership and location changed. With the flag on and the `ab-ingress` account resolving (`config/lib/nip98-config.sh:22`, `ab_nip98_role_gid` `:116-121`) the projection stages root-only in `/run/secrets` (`:29`, `mktemp -d` at `:55`), the projector writes the staged file, `ab_nip98_own` sets mode 0440 and owner `root:ab-ingress` (`:156-161`), and one `mv -fT` renames it to `/run/secrets/ab-ingress/nip98-proxy-config.json` (`:78`). The role directory comes from `ab_nip98_role_dir_prepare` (function at `:135`): it refuses a symlinked or non-root-owned secrets root, a symlinked role directory, or a role directory owned by anyone but root or the role, and creates a missing one `root:ab-ingress 0750`. The proxy picks its path by uid (`config/nip98-proxy/config-path.mjs:22-33`, `proxy.mjs:254`): uid 1000 keeps the workspace path, any other uid reads only a file inside `$AGENTBOX_SECRETS_DIR`, which the role render injects (`services/agentbox-manifest/src/role_accounts.rs:1007`), so devuser cannot supply a file to the role. With the flag off the projection runs as devuser (`ab_nip98_as_devuser`, `:89-112`: `setpriv`, `env -i`, descriptors above 2 closed) so root never writes into the devuser-writable tree, and a root-owned `.agentbox` is chowned back first (`:41-44`). If the lib is unreadable, the entrypoint fallback still writes `1000:1000 0600` (`entrypoint-unified.sh:2353-2354`) and the door stays closed under isolation, by design. The prerequisite the earlier note named is therefore met in source; it is not exercised at runtime. `agentbox.toml:2615` keeps `role_isolation = false`, and no rebuilt image carries this change. Ran `bash tests/config/nip98-config-projection.test.sh` (37 passed, 0 failed), `node tests/config/nip98-boot-failclosed.test.mjs` (14 passed, 0 failed), `node --test tests/config/nip98-config-path.test.mjs` (1 passed). The earlier note's `nip98-config.sh:33`, `proxy.mjs:269-271` and `:1093` citations are as of that commit.

Judged from `git diff 469e55367..8f3a1af18 -- config/custody/env-classes.json config/entrypoint-unified.sh schema/agentbox.toml.schema.json tests/config/fixtures/role-isolation/supervisord.conf`, read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged. The claim corrected above is the only one affected; no other claim of this record is falsified. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Re-verification — 2026-11-23 (2) at `538c223973ee1aa1fb18a7521b5ea91d3e9535ac`

Governed delta since `8f3a1af18`: `agentbox.toml`, `flake.nix`, `schema/agentbox.toml.schema.json`, `setup/agentbox.default.toml`. The delta is the poker house seat's optional operator alert (`e59b51980`), plus the seat binary pin (`538c22397`, `lib/poker-citizen.nix`, not a path this record governs). `agentbox.toml` gains one commented-out `# alert_pubkey = ""` line under `[poker_citizen]` (`:2098`); no key or value changes, and lines after `:2095` sit one lower (`role_isolation = false` is now `:2616`, was `:2615`); `flake.nix` gains `pokerCitizenAlert` (`:473`) and the per-seat `alertPubkey` (`:489`), each `unplaceheld (… or "")`, and appends `POKER_CITIZEN_ALERT_PUBKEY` to the `[program:poker-citizen]` and `[program:poker-citizen-<name>]` environment lines only when the value is non-empty (`:3434`, `:3449`); lines after `:468` sit three lower and lines after `:486` four lower; `schema/agentbox.toml.schema.json` declares an optional `alert_pubkey` string (pattern `^([0-9a-fA-F]{64}|npub1[0-9a-z]+)?$`) on `[poker_citizen]` (`:4281`) and on `[poker_citizen.<name>]` (`:4311`); the per-seat object keeps `additionalProperties: false`; lines after `:4277` sit five lower and after `:4302` ten lower; `setup/agentbox.default.toml` gains the same commented-out `# alert_pubkey = ""` line (`:1894`); lines after `:1891` sit one lower. Every hunk is additive: one optional key under `[poker_citizen]` and `[poker_citizen.<name>]` and one environment projection; the seat opens no listener and adds no program, port, mount, volume or manifest gate. Nothing this record decides (Role service accounts, /run/secrets, and the identity port) reads `alert_pubkey` or `POKER_CITIZEN_ALERT_PUBKEY`. `POKER_CITIZEN_ALERT_PUBKEY` is a public key: it is not a ROLE-class name, nor does it end `_PRIVKEY_HEX`, `_SK` or `_KEY_FILE`, so `isolate`'s key-variable rule ("Key variables need a role") is not engaged, and both seat programs were already in `secret_bearing_programs` (`config/role-accounts.json:16-17`) and keep their `house.key` mapping (`:102-117`). `node scripts/ci/env-secret-inventory.js --check` still reports `PASS: 743 names read; ROLE 12, DEVUSER_CLASS 37, NON_SECRET 694`, so `config/custody/env-classes.json` needed no entry. Line corrections: `agentbox.toml:2615` and `:2613` in the 2026-11-20 and 2026-11-23 notes above are superseded; `role_isolation = false` is `agentbox.toml:2616` at this commit (it was `:2615` at `76ad253ae`; `:2613` was already off). Review trigger: not fired.

Judged from `git diff 8f3a1af18..538c22397 -- agentbox.toml flake.nix schema/agentbox.toml.schema.json setup/agentbox.default.toml`, the hunks read in full against this record's claims; `node scripts/adr-index-gen.js docs/adr --check`. The Decision and status axes are unchanged and no claim of this record is falsified beyond the line corrections above. Citations in this record to lines after the points above are as of their own commit and are not renumbered.

## Re-verification — 2026-11-25 at `baad4cdc100777f84f09edce22698fb9573858b9`

Governed delta since `9df9ce56d`: `agentbox.toml` only, one line. `d6b019afb` sets `[features.jev_compaction].cache_warm` from `"compact"` to `"off"` (`agentbox.toml:809`): an idle session near prompt-cache expiry is no longer compacted; threshold compaction (`compact_at_percent`, `compact_at_tokens`) and `enabled = true` (`:802`) are unchanged. The hunk is line-count neutral, so no `agentbox.toml:NNNN` citation moves.

This record (proposed) introduces role service accounts, `/run/secrets/<role>/` and the identity port behind `[security].role_isolation`. `role_isolation = false` is still at `agentbox.toml:2616`, and no role, secret or custody key moved. The pin was `9df9ce56d`, and the delta from it is the same single hunk. Claim still true.

Checked with `git diff 9df9ce56d..baad4cdc1 -- <verified_paths>` (the one hunk above), a search of this record for `cache_warm`, cache-warm, prompt-cache and idle-compaction claims (none), `scripts/agentbox-config-validate.sh agentbox.toml` (valid, 6 advisory warnings) and `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Re-verified — 2026-11-26 at `c556773556095e0b7a6e5736f28f1c95acf39ce9`

Governed delta since `baad4cdc1`: `config/custody/env-classes.json` gains six `NON_SECRET` exact names, `BONSAI_ALIAS`, `BONSAI_CTX`, `BONSAI_CUDA_ARCH`, `BONSAI_GPU`, `BONSAI_MODEL_DIR` and `BONSAI_MODEL_FILE`, after `AGENTBOX_SIDECAR_BIND`, and its `updated` date moves to 2026-11-26. They are the Bonsai sidecar's GPU index, build architecture, model path, file name, context size and model alias: none is a credential. `docker-compose.bonsai.yml` (`adf95e15a`) had read them unclassified since 2026-11-24, which `env-secret-inventory.js --check` reports as a failure; the ports gate failed first in CI and hid it. No ROLE or DEVUSER_CLASS name changed, so the role-secret claims of this record are untouched.

Checked with `git diff baad4cdc1..c55677355 -- config/custody/env-classes.json` read in full, `node scripts/ci/env-secret-inventory.js --check` (exit 0) and `node --test tests/security/env-secret-inventory.node-test.js` (14 pass). Decision and status axes unchanged.

## Re-verification — 2026-11-27 at `b8240a223a8d61a1aecd3df139f0636e3a9f42aa`

Governed delta since `0b8d2b188`: `agentbox.toml` only, one line. `b8240a223` sets `[features.jev_compaction].fallback` from `"rules"` to `"summary"` and extends that line's comment (`agentbox.toml:824`): a compaction that cannot get under the trigger now hands over to Claude Code's built-in summary instead of being installed. The same commit repins factrail to 0.1.3 in `lib/factrail.nix`, which is not a governed path of this record. The hunk is line-count neutral, so no `agentbox.toml:NNNN` citation moves.

This record decides: Role service accounts, /run/secrets, and the identity port. `fallback` under `[features.jev_compaction]` is read only by the factrail projection in `config/entrypoint-unified.sh`; nothing this record decides reads it, and this record makes no claim about the compaction fallback. Claim still true.

Checked with `git diff 0b8d2b188..b8240a223 -- <verified_paths>` (the one hunk above), a search of this record for claims about the compaction `fallback` (none), `scripts/agentbox-config-validate.sh agentbox.toml` (valid, 6 advisory warnings) and `node scripts/adr-index-gen.js docs/adr --check`. Decision and status axes unchanged.

## Scoped VNC-credential re-verification — 2026-12-03

The diff to `1e192d592` (ADR-2040 follow-on, including the finite-input mint fix) touches this record's governed paths as follows. `config/entrypoint-unified.sh` gains one block after the jupyter-lab token, gated on `ENABLE_DESKTOP`, that mints the VNC credential 0600 under `~/.local/share/vnc`; no other boot phase, order or variable changes. `flake.nix` changes only two supervisor command lines: `[program:xvnc]` swaps `-SecurityTypes None` for `-SecurityTypes VncAuth -PasswordFile /home/devuser/.local/share/vnc/passwd`, and `[program:x11vnc]` swaps `-nopw` for `-passwdfile /home/devuser/.local/share/vnc/password`. `tests/config/fixtures/role-isolation/supervisord.conf` mirrors the same `[program:xvnc]` flag change, so the rendered-config fixture keeps matching `flake.nix`; xvnc is not a role program and no `user=`, `environment=` or secret path changes. `tests/config/vnc-credential.test.sh` (12 checks), `tests/security/check-listeners.test.mjs` (15) and the role-isolation supervisor and secrets-delivery contracts pass. Only this change was re-verified; existing decision, implementation and activation claims are retained, not promoted.

The custody table change in `c869a17a1` adds three names only: `VNC_PASSWORD` as DEVUSER_CLASS under the Q8 exception (like `CODE_SERVER_PASSWORD`; the entrypoint writes it to a 0600 devuser file and unsets it), and `AGENTBOX_VNC_DIR` and `_VNC_DIR` as NON_SECRET paths. No ROLE entry, role file or plan row changes; `env-secret-inventory --check` passes (771 names).

## Scoped derived-writer resume verification — 2026-12-03

Reviewed the governed delta through `19d3a02451c316b3e96424c251f615ed752740f4`: `agentbox.toml`. `[memory_learning].aggregate_sweep` and `pattern_distillation` return from `false` to `true` now that the ADR-2228 vocabulary rewrite is applied, and the comment above them is replaced; no other key changes. Nothing this record governs (ADR-2122 — Role service accounts, /run/secrets, and the identity port) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped JunkieJarvis-investigation verification — 2026-12-04

Reviewed the governed delta through `7903ea59bcda09fa6bf8387434bc87baabd5913d`: `agentbox.toml` adds one flat key, `[sovereign_mesh].junkiejarvis_investigate = true`, with its comment, directly after `junkiejarvis_clarify_before_acting`; no other key changes; `schema/agentbox.toml.schema.json` adds the boolean property `sovereign_mesh.junkiejarvis_investigate`; no other property changes; `setup/agentbox.default.toml` adds `junkiejarvis_investigate = false` with its comment; no other key changes. The key gates the JunkieJarvis problem investigator (ADR-2088 amendment) and fails closed. Nothing this record governs (Role service accounts, /run/secrets, and the identity port) changes meaning; the decision holds. Activation is not claimed by this source check.

## Scoped env-classification verification — 2026-12-04

Reviewed the governed delta through `5b56277d432763d52052a3774dddd02a4920bbb3`: `config/custody/env-classes.json` adds five names to `NON_SECRET`, read by the JunkieJarvis investigator (ADR-2088 amendment): `JJ_ESCALATION_PUBKEY` (a public key), `JJ_INVESTIGATE_LOOM_BASE` (a URL) and `JJ_INVESTIGATE_REPOS`, `JJ_INVESTIGATE_ROOT`, `JJ_ITEMS_FILE` (paths). No ROLE or DEVUSER_CLASS entry, role file or file_var changes. `node scripts/ci/env-secret-inventory.js --check` passes (776 names) and its unit tests pass (14). The decision holds; activation is not claimed by this source check.

## Scoped qwen4 model-id verification — 2026-12-04

Reviewed the governed delta through `9516b9cb30ead73da53f83f4848dd89c1e0d04e3`: `agentbox.toml` changes three model ids from Qwen3.8 names to `qwen4-35b-a3b` (`[skills.ontology.condense].model`, the Loom rung of the `diagram-polish` route, `[poker_coach].model`); no key is added or removed; `setup/agentbox.default.toml` changes the commented `loom_model` example. The Loom now serves Qwen4-35B-A3B and its façade answers any model name, so these are naming changes behind the model-swap door. Nothing this record governs (Role service accounts, /run/secrets, and the identity port) changes meaning; the decision holds. Activation is not claimed by this source check.
