---
title: Agentbox Container Baseline
doc_id: AB-BASELINE
version: 0.5.24
status: draft-for-ratification
verified_commit: 
changelog:
  - "0.5.24 (2026-12-12): ADR-2232 (proposed, partial, inactive). New opt-in unsloth sidecar (docker-compose.unsloth.yml, unsloth-sidecar/, ./agentbox.sh unsloth): GPU pinned by a required UNSLOTH_GPU_UUID, bearer-token job API on unsloth:9891 with no published port, jobs confined to unsloth/ in the gui-tools exchange volume, llama.cpp built at image build time, no Studio. New gate [skills.data_science].unsloth (default off, rebuild-class) offers the skill only. flake.nix adds selvedge (lib/selvedge.nix, pinned v0.1.1) to skillToolPackages. The Nix and the image are unbuilt. Invariants unchanged."
  - "0.5.23 (2026-11-29): ADR-2224 and ADR-2225 (both proposed, partial, staged). ADR-2224: optional `music` download profile (ACE-Step 1.5 XL turbo, MIT) and a narration-bed graph on core ComfyUI nodes; no image, port or gate change. ADR-2225: explainer and walkthrough videos are built by seven Rust binaries in skills/video-production/runtime (journey-record, explainer-narrate, programme-mix, explainer-captions, explainer-compose, render-gate, generation-cache), replacing the codebase-video Python scripts; journeys are recorded only through the browser sidecar's DevTools, in an isolated browser context with off-origin requests refused; cloud generation is scaffold behind a written authorisation and has never been called. No service, port, mount or manifest gate is added; the runtime is built in place, not baked. 0.5.22 is reserved for the glTF and Home Assistant change in flight."
  - "0.5.22 (2026-11-28): [skills.spatial_and_3d] gltf_optimise (rebuild class, on) bakes @gltf-transform/cli 4.5.1 (npm tarball + committed lock, sharp pruned to the glibc build) and nixpkgs ktx-tools 4.4.2 for glTF web optimisation (meshopt, Draco, KTX2, WebP). No new service, port, mount or adapter."
  - "0.5.21 (2026-11-24): ADR-2218 (proposed, partial, inactive). Upstream SystemScape adds two-row campus layout with parent-district subagent anchoring, lifted bounded collector caps (2,048 files / 25,000 records) plus Antigravity transcript discovery and model/token stats, sculpted continuous telemetry ridges with crest rims, telemetry.jsonl warm-start and 6h/24h/7d windows, time-slice scrubbing, auto-range, ridge spotlighting, multi-host compare, horizon bloom, and colour themes. No new port, mount, adapter, secret, or supervised program; inactive in Agentbox until lib/systemscape.nix is bumped and rebuilt."
  - "0.5.20 (2026-11-20): ADR-2208 adds pinned offline artex-defense to the existing MetaHarness rebuild gate. Ruflo already includes aidefence; no second gateway, interception hook, listener or state adapter is enabled. Local learned-memory injection remains disabled and new retention features default off."
  - "0.5.19 (2026-11-20): ADR-2207 (accepted, complete, inactive until the sidecar rebuild). browsercontainer is one Chrome on one fixed 16:9 display (BROWSER_DISPLAY_SIZE, openbox); the gui-tools-exchange volume (pinned name agentbox_gui-tools-exchange) is also mounted in agentbox at /home/devuser/exchange, the sidecar's path, with /home/devuser/gui-tools kept; DevTools answers by name on 9223 behind a Host allow-list; the bridge gains /display and /record (POSTs refuse any Origin) and /health returns 503 when Chrome is down; the boot-time browser-gpu registration accepts 200 or 503. No new published port or supervised agentbox program."
  - "0.5.18 (2026-11-18): ADR-2203 (proposed, partial, staged). New read-only mount ./config/systemscape:/etc/agentbox/systemscape (tracked example + gitignored local/hosts.toml); the entrypoint links local/hosts.toml to ~/.config/systemscape/hosts.toml when present. New invariant below. Inert until the SystemScape pin moves to 0.4.0; no new port, adapter, gate or supervised program."
  - "0.5.17 (2026-11-11): ADR-2193 (accepted, complete, staged for rebuild). PID 1 starts through `supervisordLauncher` (flake.nix), which runs the supervisor module with pythonRuntimeEnv's interpreter. nixpkgs' `supervisord` wrapper prepended the bare interpreter to PATH and every supervised process inherited it, so `python3` in agent shells had no site-packages. New invariant: in a supervised process the first python3 on PATH is pythonRuntimeEnv. The entrypoint exec line is unchanged."
  - "0.5.16 (2026-11-10): ADR-2191 (accepted, partial, staged). [toolchains].bend (rebuild class, on) bakes the pinned Bend 2 release from lib/bend.nix: the checker/compiler with only its ELF interpreter rewritten, a BendTT kernel built at image-build time with the exact Lean release Bend names (Lean is not in the image), and a launcher that pins the kernel, turns the version check off, caches hub packages under $WORKSPACE/.bend/lib and refuses bend update."
  - "0.5.15 (2026-11-05): ADR-2177 (accepted, partial, staged). [skills.spatial_and_3d] supersplat (rebuild class, on) builds the pinned SuperSplat editor and splat-transform CLI; [program:supersplat] serves $WORKSPACE/splats/share read-only on 0.0.0.0:8795 (docker network only, sanctioned listener), and the browser sidecar treats http://agentbox:8795 as secure."
  - "0.5.14 (2026-11-04): ADR-2175 (accepted, partial, staged). Image-to-splat adds a pinned SplatKit dataset stage to the ComfyUI sidecar (build arg SPLATKIT=1): splat_pipeline.py drives pano, geometry, preview and dataset jobs from pinned API graphs; an agentbox_video export node lets the client fetch the hash-checked COLMAP dataset over /view; weights come only from the splat-pano and splat-dataset profiles; training stays in LichtFeld behind its existing gate. No new port, mount or adapter."
  - "0.5.13 (2026-10-29): ADR-2153 is live: owned session daemon replaces AoE, :9095 and the board; profile volume retained unused for recovery. Cold boot and provider limits are recorded in the ADR."
  - "0.5.12 (2026-10-29): ADR-2154 (accepted, partial, staged; supersedes ADR-2152). Mermaid renders in the image with a pinned Pele 1.12.0 (`pele-render`, with `mmdc` kept as a compatibility shim); browsercontainer no longer carries mermaid-cli or `/render-mermaid`. No new port, adapter or sidecar; browsercontainer change lands at its next rebuild."
  - "0.5.11 (2026-10-28): ADR-2153 (proposed, none, inactive). Agent of Empires (aoe-serve, the aoe flake input, the aoe-profiles volume, scripts/aoe-*) is to be replaced by services/agentbox-sessions: a tmux-backed daemon that reconciles [[interaction_plane.session_seeds]] at boot and on a timer, recreates dead, blocked or drifted sessions unless their worktree is dirty, keeps worktrees under ~/workspace/wt/aoe-<slug>, and serves list/create/send/status on a unix socket. The launch contract (config/session-plane/launch.json) is verified by tests/cli/session-launch-contract.test.mjs. Scaffolded `loom` seed dropped. Services table and invariants unchanged until cut-over."
  - "0.5.10 (2026-10-27): ADR-2152 (proposed, partial, staged). Mermaid rendering moves to browsercontainer's separate headless Chromium; Agentbox carries only the mmdc sidecar client, eliminating a third browser from the Nix closure. Agentbox and browsercontainer activation remain separate."
  - "0.5.9 (2026-10-26): ADR-2082 amendment. Ruflo plugin source pins an inspected main commit with security and ruRE, aligned with the published 3.63.1 CLI closure. The running manifest enables ruflo-rure and advertises the rure MCP category through the existing governed proxy; protected memory and hook prefixes remain denied. Staged pending image build and activation."
  - "0.5.8 (2026-10-23): ADR-2150 (proposed, partial, staged). Media-sidecar clients reconcile after an observation timeout, never resubmit blindly, and cancel only per job or report cancellation unsupported; no provider-global interrupt on a shared instance. Added under Proposed invariants until ADR-2150 is accepted, with one known divergence: Blender and ComfyUI cancellation are confirmed at request level, not at termination (the live ComfyUI build honours prompt-scoped interrupt)."
  - "0.5.7 (2026-10-23): CVE-009. Replace the affected nixpkgs nss-cacert output with the hash-pinned 20 October Mozilla extract and force Node onto that OpenSSL bundle; the post-build gate requires curl and Node to reject both eMudhra incident chains. Source-only change, staged for an owner-run rebuild."
  - "0.5.6 (2026-10-11): ADR-2137. Host-side Nix SBOM/OpenVEX evidence follows actual shipped layer paths; preparation and image CI retain reports outside the runtime image, with immutable-digest online scans. No runtime service, adapter, port or manifest capability is added. Rollout staged for the next rebuild."
  - "0.5.5 (2026-10-06): ADR-2132. Non-overlapping image layers, non-disruptive prepare and separate Agentbox-only activation; no automatic cleanup. Host registry cache is loopback-only and outside the runtime adapter spine."
  - "0.5.4 (2026-10-06): ADR-2131. New gated supervised program diagram-review-cron (supercronic over skills/sealmap-review/crontab, shipped on, rebuild-class under [diagram_review].enabled). It holds no secret file and takes no ADR-2122 role. The Invariants compliance surface is unchanged."
  - "0.5.3 (2026-10-03): custody X-1 step 1 (ADR-2122, staged). Under [security].role_isolation (boot-class, default off), role programs run under ab-* uids from /etc/supervisord.roles.conf, secrets sit in the root-owned /run/secrets/<role>/, and devuser's Docker CLI is GET-only. New programs serve-identity and docker-read-proxy (EXITED while off). The sidecar gains podkey-loader. The sidestr producer runs the Nix bake of upstream-pins in both modes."
  - "0.5.2 (2026-10-01): CLI, JavaScript and Rust dependency refresh. Fastify 5 compatibility preserves NIP-98 host ports, redirects, WebSocket callbacks, CORS methods and metrics. Stale cargo binaries are quarantined with numbered recovery copies. No data-volume or memory-geometry migration."
  - "0.5.1 (2026-09-30): Supervised interim testnet producer, Pages mirror and standalone sidestr-agent faucet under rebuild-class sidechain gates; catalogue now 79 entries. Native node, bridge and proposed settlement invariants remain deferred."
  - "0.5.0 (2026-09-29): ADR-2118. Two new invariants: the global and workspace instruction tiers are generated every boot from config/instructions/ (tracked public layer + gitignored local/ estate layer, mounted read-only, never baked), and ~/.claude is a container-owned volume sharing only .credentials.json with the host via [program:claude-cred-sync]. New open item for the partial rollout (connected node, ~/.config/claude, Q43, profiles). CATALOGUE count corrected to 78 (was stale at 60)."
  - "0.4.3 (2026-09-26): Privacy-filter Python environment uses the flake-locked nixpkgs Transformers 5.17.0 with Tokenizers 0.23.2. Retired the incompatible Transformers 5.6.2 override; added an import gate for transformers.models.openai_privacy_filter. No runtime architecture or invariant changes."
  - "0.4.2 (2026-09-23): ADR-2117 (proposed): the owner's private USD unit of account for his agents runs on new testnet chains only, is issued and held only inside his estate (never a real stablecoin, never user-facing), and fills ADR-2102's parked bridge-rule checks for that experiment. Proposed section only; the Invariants compliance surface is unchanged."
  - "0.4.1 (2026-09-23) — ADR-2112: the five sidestr-* crates moved with history to github.com/DreamLab-AI/sidestr-rs (AGPL-3.0-only, on crates.io) and their CI with them; crates/sidestr/ is a pointer README. The settlement section now says agentbox hosts the chain instance (config/sidechain/), not the crates. Proposed section only; the Invariants compliance surface is unchanged."
  - "0.4.0 (2026-09-21): PROPOSED, not ratified. ADR-2096/2098/2099/2102/2103 (PRD-024 sovereign settlement): the [sidechain] manifest block and its validated parent/header_profile enums, the sidestr-node and sidestr-producer supervised programs plus the isolated sidestr-bridge, loopback :9097 behind the nip98-proxy /chain/ upstream, the crates/sidestr workspace and its licensing posture, rust-bitcoin accepted estate-wide and the k256-only posture retired, and three proposed invariants (chain is truth, no sixth adapter slot, byte-identical-when-off). Recorded in a clearly marked proposed section; the Invariants compliance surface above is unchanged."
  - "0.3.2 (2026-09-06): Remediation — 2026-09-05 section: ADR-2057/2061/2062/2063/2064/2065/2066/2068/2069/2070/2072 and proposed 2071/2073–2078, the ADR-2018 recall diagnosis, landed in 796d85fcf — re-verified at "
  - "0.3.1 (2026-09-05) — ADR-2063: agentbox-mcp hub waits for /run/agentbox/mcp-hub.json (no FATAL on the priority race) and the entrypoint nudges it after projection; aoe-profiles volume persists AoE session records across restarts; the seeder carries the seed model on native-agent overrides and reaps only its own clean, unreferenced, commit-free orphan worktrees (fail-closed on a pathless session)."
  - "0.3.0 (2026-09-05) — Phase 2 remediation sweep (ADR-2035/2036/2037/2039/2040, plus ADR-2055 routed from ab-learning-capabilities). The supervised-services table now cites `[program:<name>]` instead of line numbers, which had drifted by differing offsets. Corrected: opf-router is the privacy-filter redaction sidecar on 127.0.0.1:9092 (not an OpenAI facade on :8084); ruvector pins 0.3.0 (not 0.2.25); the CATALOGUE holds 60 entries = 13 surfaces + 47 modules (not 14 + ~35); skills/mcp.json holds 28 servers (not 30). Adapter boot probe rewritten: per-slot deadlines, quarantine-before-replace, four readiness states. Dispatch is two wrap layers; JSON-LD encoding is a gated route-level stage. The ADR-2008 and ADR-2032 qualifications are marked resolved with evidence."
  - "0.2.2 (2026-09-04) — ADR-2032: process-signalling tools (ruflo-daemon-gc, token-audit) identify daemons by argv boundaries against a launcher allowlist, fail closed on unknown launchers, and reject out-of-range registry PIDs; telemetry-data volume backs /var/lib/agentbox/telemetry; Codex ships as the full codex-package archive so codex-code-mode-host sits beside codex."
  - "0.2.1 (2026-09-02) — ADR-2028 amendment: `[vault].working` (second vault root, exported as VAULT_WORKING_ROOT/VAULT_WORKING_PAGES) and `[vault].transcripts` (podcast transcript store outside both vaults, VAULT_TRANSCRIPTS) for the sibling-vault corpus layout of jjohare/visionGraph; podcast-knowledge-ingest reads only these."
  - "0.2.0 (2026-09-02) — ADR-2028/2029: [vault] manifest section is the single corpus path authority (entrypoint exports VAULT_ROOT/VAULT_PAGES/VAULT_FORMAT/VAULT_TUI; system-manifest reports the resolved vault as two entries, vault=boot and vault-tui=rebuild); tmux window 9 \"Notes\" row added."
  - "0.1.1 (2026-08-31) — correct AoE :9095 to --auth token (live at 73540faa0, was mis-stated as --auth none/staged); boot-probe non-orchestrator failure sets health 'degraded' (impl→off), not 'off'."
sources:
  - agentbox/flake.nix
  - agentbox/lib/gpu-wrap.nix
  - agentbox/management-api/lib/system-manifest.js
  - agentbox/config/entrypoint-unified.sh
  - agentbox/schema/agentbox.toml.schema.json
  - agentbox/scripts/ci/check-no-logseq-paths.sh
  - agentbox/management-api/adapters/index.js
  - agentbox/management-api/adapters/base.js
  - agentbox/management-api/adapters/contract-versions.js
  - agentbox/management-api/server.js
  - agentbox/skills/mcp.json
  - agentbox/scripts/project-mcp-servers.mjs
  - agentbox/schema/agentbox.toml.schema.json
  - agentbox/docs/reference/adr/ADR-005-pluggable-adapter-architecture.md
date: 2026-08-31
---

# Agentbox Container Baseline

## Purpose

Ground-truth description of how the agentbox container is composed and what runs inside it: the Nix image, the supervised process set, the five-slot adapter spine and its validation policy, the GPU wrappers, the compose sidecars, the manifest gate catalogue, and the MCP projection. Read the code, not the legacy ADRs, when they disagree.

## Current State

### Build: one Nix flake

The image is composed entirely by `flake.nix` (4,684 lines). `agentbox.toml` is the *running* configuration, not a template — the flake evaluator reads it at build time to decide the package set and generates the supervisord text inline. Feature gates map to Nix conditionals (`lib.optionalString`), so flipping most gates changes the image and needs `./agentbox.sh rebuild`, not a restart. This is the apply-class distinction the manifest surface encodes (`system-manifest.js:27-31`): `live` (read at op time), `boot` (entrypoint reconciles each restart), `rebuild` (changes Nix composition).

`ruvector` is always in the package set (`ruvectorPkg` in `flake.nix`), pinned as an exact-semver Nix npm closure (`ruvector-0.3.3`, `lib/npm-cli.nix`); everything else is gated. Node is `nodejs_22` throughout. While nixpkgs and Node still carry the affected eMudhra roots, the image replaces `pkgs.cacert` with the hash-pinned 20 October Mozilla extract and sets `NODE_OPTIONS=--use-openssl-ca`, making curl and Node share the corrected `SSL_CERT_FILE`. A candidate is not releasable until `scripts/emudhra-trust-gate.sh` rejects both incident chains through both clients. (ADR-2039: the version was `0.2.25` when this paragraph was written; the `nix-prefetch-url` comment immediately above the pin still names the old tarball.)

### Remote media control planes (ADR-2148)

Blender's existing socket and background-job bridge share the GUI sidecar with
its pinned DCC-MCP gateway at internal port 9881, gated by `DCC_MCP_ENABLED`.
No new host port is published. The ComfyUI MCP adapter is baked for either
builtin ComfyUI or an enabled external ComfyUI integration. Image builds carry
pinned code and model manifests; model provisioning runs independently into the
retained model volume with runtime credentials, resumable transfers and hash
verification. See [media preparation](developer/media-model-preparation.md).

Blender release parity (ADR-2142, 5.3 amendment): `lib/blender-release.json` pins the official
5.3.0 Linux x64 archive for both the sidecar installer and optional local Nix
package. Other platforms keep native nixpkgs Blender. The GUI explicitly uses
OpenGL for VirtualGL. Live sidecar GPU/API/control-plane checks passed; image
builds and standalone Nix packaging verification remain pending. DLSS requires
a newer host NVIDIA driver. See [Blender configuration](user/blender.md).

Image-to-splat (ADR-2175, staged until the host rebuild): the ComfyUI sidecar
bakes a pinned SplatKit dataset stage (`SPLATKIT=1`). `splat_pipeline.py` drives
pano, geometry, preview and dataset jobs from pinned API graphs, and an
`agentbox_video` export node lets the client fetch the hash-checked COLMAP
dataset over `/view` with no new mounts. Weights come only from the
`splat-pano` and `splat-dataset` profiles, and training stays in LichtFeld
behind its existing gate.

SuperSplat (ADR-2177, staged until the host rebuild): `[skills.spatial_and_3d]
supersplat` builds the pinned SuperSplat editor and puts `splat-transform` on
PATH. `[program:supersplat]` serves `$WORKSPACE/splats/share` read-only on
`0.0.0.0:8795`, never published, and mirrors the editor into its `editor/`
folder at start. Agents open `http://agentbox:8795/editor/?load=/<name>/<file>`
in the browser sidecar (WebGPU only) and drive it through its event bus.

glTF web optimisation (staged until the host rebuild): `[skills.spatial_and_3d]
gltf_optimise` puts the pinned `gltf-transform` CLI (`lib/gltf-transform.nix`)
and KTX-Software's `ktx`/`toktx` (nixpkgs `ktx-tools`) on PATH. No service, port
or mount. The CLI's KTX2 commands find `ktx` through its wrapper's PATH.

Bend (ADR-2191, staged until the host rebuild): `[toolchains].bend` puts the
pinned Bend 2 `bend` on PATH from `lib/bend.nix`. The upstream executable keeps
its layout and has only its ELF interpreter rewritten, because rewriting more
breaks it. `bend --verdict` uses a BendTT kernel compiled at image-build time
with the exact Lean release Bend names, so Lean is not in the image and nothing
is written under the read-only home. Native builds use clang, GPU calls use the
`[toolchains].cuda` toolkit when present, hub packages cache under
`$WORKSPACE/.bend/lib`, and `bend update` and `bend login` do not work here.

### Supervised services (real `[program:*]` blocks in flake.nix)

Supervisord runs as PID 1 root; every long-running program drops to `user=devuser`, with one exception. Under `[security].role_isolation = true` (ADR-2122; boot-class, default off, staged until its rehearsal passes), the entrypoint execs `/etc/supervisord.roles.conf`. That config is derived from this one and differs only in `user=` and `environment=`. In it `nostr-relay` and `serve-identity` run as `ab-identity`, `nostr-gateway` as `ab-gateway`, `nip98-proxy` as `ab-ingress`, and each sidestr producer and faucet as its chain's role (`config/role-accounts.json`). Enumerated from the generated supervisor text:

| Program | Role | Port (bind) |
|---|---|---|
| `management-api` | Fastify control plane; `AGENTBOX_REQUIRED_FOR_READINESS` | `$MANAGEMENT_API_PORT` (4000) |
| `bootstrap` / `bootstrap-seal` | boot reconcile + one-shot readiness seal writing `/run/agentbox/bootstrap.done` | — |
| `agentbox-sessions` | Owned manifest-reconciled session plane (ADR-2153) | unix socket, 0660, ab-sessions, SO_PEERCRED ACL |
| `nip98-proxy` | named NIP-98 operator routes, including `/mgmt/*`; no default upstream | `:9096` (LAN-published) |
| `tab0-bridge` | voice/nostr meta-controller for tmux window 0 | `:8971` |
| `tmux-autostart` | primary operator terminal surface; window 0 is the tab0-bridge target, window 9 **"Notes"** is the vault TUI | — |
| └ window 9 "Notes" | Rune markdown TUI opened at `$VAULT_ROOT` when `[vault].tui = "rune"` and the binary is present; otherwise prints the same rebuild notice the Sessions window uses (ADR-2029) | — |
| `solid-pod` | solid-pod-rs sovereign storage, NIP-98 | `127.0.0.1:8484` |
| `https-bridge` | pod HTTPS bridge | — |
| `nostr-relay` | sovereign relay | `7777` (gated expose) |
| `nostr-gateway` | nostr gateway | — |
| `serve-identity` | identity port (ADR-2122, W3): named signing operations on `/run/secrets/ab-identity-port/identity.sock`, authorised by `SO_PEERCRED` uid; exits 0 (`EXITED`) while `role_isolation` is off | unix socket |
| `docker-read-proxy` | GET-only Docker proxy for devuser under `role_isolation` (W0); starts as root, drops to 65534; exits 0 while off | `/run/docker-ro.sock` |
| `opf-router` | privacy-filter redaction sidecar (legacy ADR-008), gate `[privacy_filter]` | `127.0.0.1:9092` |
| `ruvector-aggregate-sweep` / `ruvector-pattern-distill` | memory sweep + distil loops | — |
| `ontology-condense-scheduler` | ontology condensation | — |
| `dream-engine` | ADR-052 nightly repo evolution (boot-class gate); AGPL-3.0 adapter over the permissive dream-core and dream-gate crates (ADR-2141) | — |
| `jupyter-lab` | notebook surface (gated) | `127.0.0.1:8888` |
| `code-server` | web VS Code (gated) | `0.0.0.0:8080` |
| `comfyui-builtin` | image workflows (gated) | `127.0.0.1:8188` |
| `qgis-mcp` / `blender-mcp` / `imagemagick-mcp` | GPU/media MCP servers (gated) | `9877`, `9876`, — |
| `supersplat` | SuperSplat editor + share, static-web-server (gated, ADR-2177; sanctioned docker-network listener) | `0.0.0.0:8795` |
| `xvnc` / `x11vnc` / `wayvnc` / `xorg-nvidia` / `hyprland` / `i3wm` / `xwayland-session` | desktop stack (gated `desktop.enabled`) | `127.0.0.1:5901` |
| `tailscaled` / `tailscale-up` | mesh networking (gated) | — |
| `podcast-cron` / `forum-backup-cron` | scheduled jobs | — |
| `diagram-review-cron` | GLM triage and review of diagram corpora, cross-vendor Codex audit behind an interval, change and USD-cap gate (gated `[diagram_review]`, shipped on, rebuild-class; ADR-2131). Its crontab is rendered at boot into `/run/agentbox`; the program holds no secret file | — |
| `sidestr-producer` / `sidestr-mirror` / `sidestr-faucet` | sidestr:dreamlab chain, Pages mirror, DREAM faucet (gated `[sidechain]`, rebuild-class). The producer runs the read-only Nix bake of `config/sidechain/upstream-pins` (`/opt/agentbox/sidestr/upstream`), never a workspace checkout unless `SIDESTR_ALLOW_UNPINNED=1` | `127.0.0.1:3450` |

QGIS's `qgis` gate keeps the proxy to the GUI sidecar; `qgis_local` independently
controls the optional in-image QGIS/PyQt/QtWebEngine packages. The checked-in
configuration is sidecar-only (`qgis = true`, `qgis_local = false`). Core CAD
remains enabled with OrcaSlicer (`cad_print`) off. PDF visual review uses the
browser sidecar plus Poppler rasterisation, not a local `diff-pdf` GUI.

Readiness (`server.js:508`) requires `bootstrap.done`, `adapters:healthy`, and `paths:accessible`; `bootstrap-seal` is a one-shot at `priority=99` — if it times out `/ready` stays 503.

### Adapter spine — five slots, three classes, four validation stages

The durable-state spine is the five-slot adapter pattern (legacy ADR-005): slots `beads, pods, memory, events, orchestrator` (`adapters/index.js:17`, `system-manifest.js:267`). Each resolves at boot to one of three implementation classes — a local class (`local-*`/`embedded-*`), a federated class (`external`/`external-pg`/`stdio-bridge`), or `off`. Every dispatch is wrapped observability → privacy redaction (`instrumentAdapter`, `index.js:131`; `wrapDispatch`, `observability/metrics.js:125`). JSON-LD encoding is **not** a third wrap layer: it is a per-surface, manifest-gated stage invoked by the owning route, whose ordering is enforced by the privacy marker rather than by position (ADR-2036).

The reviewer flag stands: ADR-005 conflates four *separate* validation stages that live in different code and fire at different times. The actual policy:

1. **Static schema validation** — `schema/agentbox.toml.schema.json` + `scripts/agentbox-config-validate.js` reject a malformed manifest before build; ADR-005 `W0xx` warnings flag dead policy (e.g. `W041`, ADR-005:128). Stage output: a valid gate set. Runs at edit/build time.
2. **Boot probe** — `connectAdapters` (`adapters/lifecycle.js:217`, wired from `server.js:1241-1242`) connects each slot under **its own deadline**, not one aggregate budget (`DEFAULT_CONNECT_TIMEOUT_MS = 10000`, `lifecycle.js:70`; overridable per slot via `[adapters] connect_timeout_ms`). A timeout is a connect failure identical in consequence to a rejection. A failed adapter is **quarantined before** any replacement is attempted (`lifecycle.js:274`) — every dispatch method becomes an `AdapterQuarantined` thrower (503), so a late-settling connect can never become live. Each slot ends in one of four states — `off | ready | disabled | unavailable` (`lifecycle.js:55-66`) — collapsed to the legacy `healthy | degraded | off` vocabulary by `toLegacyHealth` (`:324`) for `/health`, with the full record on `app.adapterReadiness` (`server.js:1257`). A replacement that cannot be built leaves the slot quarantined and `unavailable` rather than leaving the broken original wired (`:292-299`). **`orchestrator` is the sole fail-closed slot** (`FAIL_CLOSED_SLOTS`, `:73`) and is fatal on rejection, timeout and quarantine alike (`:276-281`, `:303-309`). Runs once per boot. (ADR-2035.)
3. **Conformance** — one contract suite per concern under `tests/contract/*.contract.spec.js` (memory, pods, events, beads, orchestrator, …) asserts all three implementation classes behave identically. Runs in CI, not at boot.
4. **SLO** — per-slot p95 latency / throughput / error-rate targets (ADR-005:157-161) surfaced as the `agentbox_adapter_health` gauge ∈ {0,1,2} and `agentbox_adapter_dispatch_total` / `_duration_seconds` on `/metrics`. `agentbox.sh health` exits non-zero when any slot in the `/health` payload's `adapters` map is neither `healthy` nor `off`, or when `degraded_count > 0` (`agentbox.sh:1129-1140`, `:1179`). It reads that payload, not the Prometheus gauge (ADR-2037). Runs continuously.

Contract versions are pinned per slot (`contract-versions.js`): beads `1.1.0`, pods/memory/events/orchestrator `1.0.0`.

### GPU wrappers — CUDA yes, Vulkan no

Nix binaries carry absolute nix-store RUNPATHs and never search `/usr/lib`, which is exactly where the nvidia-container-toolkit injects the host userspace driver (`libcuda.so.1`, `libGLX_nvidia`, …). Unwrapped, every Nix GPU binary fails to `dlopen` libcuda and silently falls back to CPU (`lib/gpu-wrap.nix:8-16`). The fix is nixGL-class: `wrapGpuBins` / `wrapGpuBinsAll` `symlinkJoin`-wrap the named bins with `--suffix LD_LIBRARY_PATH` appending `/usr/lib:/usr/lib/x86_64-linux-gnu:/run/opengl-driver/lib`, plus `__GLX_VENDOR_LIBRARY_NAME=nvidia`, EGL/Vulkan ICD defaults (`gpu-wrap.nix:46-66`). `--suffix` not `--prefix` keeps Nix's own libstdc++/libc authoritative to avoid ABI shadowing.

Applied only when `gpu.backend == "local-cuda"` (`flake.nix:170`); on `backend=none` packages pass through unwrapped. Wrapped targets (`flake.nix:976-996`): ffmpeg (`ffmpeg`/`ffprobe`/`ffplay`), qgis, blender, and all 3DGS/gaussian-splatting tools (`wrapGpuAll`, since colmap/lichtfeld bin names aren't pinned). Produces `-gpuwrapped` derivations, drop-in for the originals. Proven live 2026-08-31 on RTX A6000 + 2×RTX 6000 Ada (`gpu-wrap.nix:28-30`).

**CUDA host compiler (`local-cuda`, rebuild-class):** the image puts an `nvcc` wrapper first on `PATH` (also `$CUDA_PATH/bin/nvcc`, stable `/opt/agentbox/bin/nvcc`) that adds `-ccbin <gcc14>/bin/gcc` and `-I$CUDA_PATH/include` before the real nvcc, because build scripts such as `visionclaw-gpu`'s `build.rs` spawn plain `nvcc` and CUDA 12.9 supports GCC <= 14 while the system gcc is newer; `NVCC_CCBIN`/`CUDAHOSTCXX` override it and gcc14 is not on `PATH` (`lib/gpu-backend.nix`, gate `tests/config/nvcc-wrapper.test.sh`).

**Limitation:** the wrapper delivers CUDA compute; it is a *library-path* fix, not a Vulkan/GLX presentation fix. Interactive GL/Vulkan display goes through the FHS gui-tools sidecar under `vglrun`, not the wrapped Nix bins — the nixGL-class approach resolves the driver `.so` but does not give a Nix binary a working windowing/Vulkan-WSI surface.

### Sidecars (compose, own lifecycle)

Not supervised inside the box — external compose services on `visionclaw_network`, managed via `./agentbox.sh <name>`:

- **browsercontainer** — GPU Chrome, chrome-devtools-mcp at `:8931/sse` (`system-manifest.js:154`, apply-class `live`). It no longer renders Mermaid: Agentbox renders in-process with Pele (ADR-2154, superseding ADR-2152). `[program:podkey-loader]` loads the pinned Podkey extension over CDP once per Chrome process. Its vault, holding K_browser, persists on the `browsercontainer-profile` volume; the owner mints and unlocks it (`./agentbox.sh browsercontainer podkey status|pubkey|unlock`, `browsercontainer/README.md`). One Chrome on one fixed 16:9 display; files pass through `/home/devuser/exchange`, mounted at that path in agentbox too; DevTools by name at `browsercontainer:9223` (Host allow-list); `/health` is 503 when Chrome is down (ADR-2207).
- **gui-tools-service** — FHS GPU sidecar for BlenderMCP `:9876` and QGIS `:9877` under `vglrun` (`:157`).
- **isaac-sim** — opt-in headless Isaac Sim physics sidecar (ADR-2149): no published port, control API on `isaac-sim:9890` (container network), GPU pinned by `ISAAC_SIM_GPU_UUID`, results on the gui-tools exchange volume under `isaac/`, apply-class `live`. Health is four levels; only smoke jobs that succeeded raise the last three. Staged until its first pinned-image smoke run. See [Isaac Sim operations](developer/isaac-sim.md).
- **unsloth** — opt-in LoRA fine-tuning and GGUF export sidecar (ADR-2232): no published port, control API on `unsloth:9891` (container network, bearer `UNSLOTH_RUNNER_TOKEN`, fails closed), GPU pinned by a required `UNSLOTH_GPU_UUID` (no `all` default), jobs confined to `unsloth/` in the gui-tools exchange volume, separate `unsloth-hf-cache` and `unsloth-models` volumes, llama.cpp built at image build time, no Studio. `[skills.data_science].unsloth` (default off, rebuild-class) only offers the skill. `./agentbox.sh unsloth`; operations in `docs/developer/unsloth.md`. Unbuilt until a host build.
- **homeassistant** — optional Home Assistant Core sidecar (ADR-2223), TOML-gated by `[home_assistant].enabled`, its own compose file, bridge network, config on the `agentbox-homeassistant-config` volume; other repositories plug in through a read-only tenants directory (`docs/user/homeassistant.md`); apply-class `live`, not part of the image.
- **voice-console** — ADR-044 Caddy origin `:8444`, Unmute voice loop + approvals; external build context (`:160`).
- **ruvector-postgres** — mandatory memory store sidecar (ADR-015); compose block generated in `flake.nix:2200`, `db ruvector`, health-gated. `ruvector-mcp.cjs` fails closed, no sql.js fallback.
- **xr-runtime** — Godot 4 XR consumer, downstream of the box (referenced by role; not a supervised program here).

### Manifest gates + system-manifest catalogue

`[toolchains].metaharness` also includes the pinned offline `artex-defense`
evidence-replay CLI (ADR-2208). It writes operator-requested receipts, never
applies a real quarantine, and starts no gateway or interception service.
Ruflo's included aidefence library does not by itself screen every ingress.

`GET /v1/system` (ADR-039) serves the live view. `management-api/lib/system-manifest.js` holds a hand-authored `CATALOGUE` of 79 entries — 13 surfaces + 66 modules (ADR-2039; recounted 2026-09-30); the *catalogue* is documentation-as-data but the *state* of each entry is introspected from the parsed `agentbox.toml` at request time (`stateOf`, `:232`), so state can never drift from the manifest even if the catalogue does. Each entry carries a `gate` (dotted toml path, section gates resolve via `.enabled`), a `service` (supervisor program / sidecar), and an honest `apply_class`. The five adapter slots are emitted as `core` layer with their resolved `impl` + `contract_version` (`:267`).

#### `[vault]` — the authored-corpus path authority (ADR-2028)

`[vault]` is a top-level manifest section and the **single** path authority for
the authored knowledge corpus: `root` (absolute vault root), `pages` (relative,
default `.`: pages sit at the vault root), `format` (`obsidian` only; the `logseq-legacy` read-tolerance value was withdrawn 2026-09-22)
and `tui` (`rune` | `none`, ADR-2029). It is schema-validated
(`schema/agentbox.toml.schema.json`, `root` required).

The current corpus tools consume Obsidian-compatible Markdown with YAML
frontmatter. The source tree no longer packages the retired `ontology-tools`
parser/writer; corpus validation, links and builds use `ontomark`; proposals use `vault propose`.
Web-summary accepts `obsidian`, `plain`, and (for summaries) `markdown`, and
rejects obsolete format aliases. ADR-2119 records the removal. Existing images
retain their baked executables until rebuilt; source removal is not deployment.

`config/entrypoint-unified.sh` resolves it once — before any consumer runs, via
the hoisted `_ab_toml_val` reader — and exports `VAULT_ROOT`, `VAULT_PAGES`
(= `root/pages`), `VAULT_FORMAT` and `VAULT_TUI`. Supervised programs inherit
them from PID 1; tmux windows and interactive shells pick them up from the
Phase-8 runtime-env file (`/run/agentbox/runtime-env.sh`, sourced by
`/etc/profile.d` for bash and `conf.d` for fish). The pre-vault
`ONTOLOGY_PAGES_DIR` variable and its `AGENTBOX_VAULT_LEGACY_PATHS` opt-in are
removed: consumers derive their paths from `VAULT_*` alone.

The section is catalogued as **two** entries, because its keys have genuinely
different apply classes and one entry claiming `boot` for both would tell an
operator that flipping `tui = "rune"` and restarting gets them the Rune TUI —
it does not (ADR-039 honesty rule, triggered by ADR-2020's review_trigger for a
new optional manifest block):

| Entry | Gate | Apply class | Why |
|---|---|---|---|
| `vault` | `vault.format` | `boot` | `root`/`pages`/`format` are read once by the entrypoint at container start |
| `vault-tui` | `vault.tui` | `rebuild` | `tui` decides the Nix package set (ADR-2029); `none` → `rune` needs `./agentbox.sh rebuild` |

`stateOf` treats a mode string of `off` **or** `none` as off, so the vanilla
default (`tui = "none"`) reports `vault-tui` as `off`, not `on`.
`buildSystemView` also emits a top-level `vault` block with the resolved
`root`/`pages`/`format`/`tui` plus the `VAULT_ROOT` this process actually
booted with, so `/v1/system` and the doctor can show drift between the manifest
and the running container.

Absent `[vault]` is **fail-loud, not fail-quiet**: the boot prints
`[vault] disabled — no [vault] in agentbox.toml`, the ontology PUSH-cache
refresh is skipped, and every corpus consumer (`ontology-local.js`,
`ontology-index-build.js`, the condensation scheduler and refresh, the
page-writing skills) disables itself with one clear line rather than indexing a
stale or empty tree. `scripts/ci/check-no-logseq-paths.sh` fails the build on
any re-introduced hard-coded corpus path outside `docs/archive/` and
`docs/adr/`.

### MCP projection (skills/mcp.json)

`skills/mcp.json` (v2.0.0) is a 28-server registry (ADR-2039) and the *source of truth*; `scripts/project-mcp-servers.mjs` is the projector that upserts entries into `.mcp.json` at boot. Three ownership classes (`x-agentbox-managed-by`): **projector** (9 servers — gate-evaluated against boot env, `x-agentbox-requires` presence-checked, `${VAR}` expanded, reconciled not appended — a server whose gate/requires now fail is *removed*); **bespoke** (3 — claude-flow, browser-gpu, perplexity — hand-written entrypoint blocks, never touched; the claude-flow block is the governed ruvector-mcp server, which forwards only the configured `swarm,agent,rure` categories to one filtered `ruflo mcp start` child per session behind `[integrations.ruvector_external].orchestration_proxy`, memory_* never forwarded); **reference** (16 — skill-local or npx network-installer servers, documented but not auto-projected). This closes audit MCP-1/MCP-2 (the registry previously had no runtime consumer; codebase-memory was manifest-ON yet registered nowhere).

### Resource envelope and resident overhead paths (ADR-2034)

`agentbox.toml [resources]` is the container envelope: `flake.nix`
`agentboxResources` emits `deploy` limits/reservations (incl. the nvidia device
reservation), `cpuset`, `cpu_shares`, `pids_limit` and `shm_size` into the
generated compose, and `[resources.tmpfs]` sizes `/run`, `/tmp`, `~/.npm`,
`~/.cache`. `docker-compose.override.yml` carries no limits. Three resident
programs replace per-session/per-call overhead: `[program:agentbox-mcp-hub]`
(`agentbox-mcp hub`, loopback `:9720`, serves the `[resources.mcp_hub].servers`
list once for every session; `agentbox-manifest mcp-hub-project` rewrites those
`.mcp.json` entries to `type: http` at the end of the boot MCP sequence and keeps
the stdio definitions in `$WORKSPACE/.mcp-hub-servers.json`; a hub whose
projection never arrives exits after 120 s naming the projection and the gate,
and `startsecs=130`/`startretries=2` park it FATAL rather than restart it
forever — ADR-2104),
`[program:agentbox-hook-drain]` (folds the `/run/agentbox/hooks` spools written
by `agentbox-hook event` — the shim the boot `agentbox-hook reconcile` installs
into every project's `.claude/settings.json` in place of the ruflo/aqe CLI hooks
— into `/var/lib/agentbox/events/hooks`), and `[program:teammate-gc]` (idle
agent-team teammates, ADR-2032 identity rules). Background programs run under
`nice -n [resources.services].nice`. Catalogue: `resources-envelope` (boot),
`mcp-hub`, `hook-shim`, `teammate-gc` (rebuild).

## Known divergences & open items

- **ADR-2153:** the session plane uses the peer-authorised unix socket; AoE and :9095 are retired. The legacy profile volume is retained unused for mount-stable recovery.
- **Adapter contract versions are stale placeholders** — pods/memory/events/orchestrator all `1.0.0` despite live churn; a breaking change would need a MAJOR bump that has not happened. Raised by the estate review 2026-09-05; a version field that looks meaningful and is not must either be bumped under a stated policy or recorded as intentionally frozen. Open.
- **Static-schema stage is advisory** — `agentbox-config-validate.js` + `W0xx` warnings do not hard-fail the build for dead-policy warnings; only structural schema violations reject.
- **Resolved — ADR-2040 (2026-09-05).** `code-server` bound `0.0.0.0:8080` with `--auth none`, and `jupyter-lab` bound `0.0.0.0:8888` with an empty `--IdentityProvider.token=`. A loopback *publish* only constrains host→container, so both were reachable unauthenticated by every peer on `visionclaw_network`. Both now authenticate with a credential minted at boot; the listener-side CI gate remains open work.
- **GPU wrapper is CUDA-only by design** — no Nix-binary Vulkan/GLX presentation path; interactive 3D depends on the FHS gui-tools sidecar. Not a bug, but a hard capability boundary.
- **Legacy ADR-005 conflates the four validation stages** into "contract tests"; this document separates them because they live in different files and fire at different lifecycle points (see Current State). ADR-2005's dispatch-ordering claim is superseded by ADR-2036.
- **Sovereign settlement remains partial (PRD-024, ADR-2096/2098/2099/2102/2103).** `[sidechain].enabled` now gates the interim JS `sidestr-producer`; child gates `mirror` and `faucet` enable `sidestr-mirror` and `sidestr-faucet`. The faucet bakes the standalone AGPL `sidestr-agent` from a pinned upstream revision, never into a permissive crate (ADR-2112). This operates the existing sealed testnet chain in `config/sidechain/`. No `sidestr-node`, `sidestr-bridge` or `:9097` bind is implemented. The broader design and three candidate invariants in [Sovereign settlement (PROPOSED)](#sovereign-settlement--proposed-2026-09-21) remain outside the compliance surface pending ratification.
- **`~/.claude` ownership (ADR-2118) — partially rolled out.** The gateway override mounts the container-owned `agentbox-claude-home` volume plus a credential-only host bind; the connected-node overlay (`docker-compose.hp.yml`) that still bound the host's whole `~/.claude` was retired with the node (ADR-2140), so this rollout no longer has a second target. The credential bind remains writable (Q20 residual: a compromised in-container tool can still edit the host's `.claude`). `~/.config/claude` is still a host bind and the workspace still rides the legacy external MAD volume (Q43). Stack profiles (`$WORKSPACE/profiles/*/.claude`) receive neither the global tier nor credentials. Open.
- Setup wizard exits after saving (`system-manifest.js:47`); operations use the voice/operator console and terminal session picker — legacy docs describing pseudo-user isolation (`gemini-user` etc.) are dead paths.
- **Media-sidecar cancellation is not yet confirmed per job** (ADR-2150): `skills/blender/tools/blender-job.js` writes its `cancelled` marker once SIGTERM is signalled, before termination is confirmed, so Blender cancellation is request-level. `skills/comfyui/mcp-server/server.js` `cancelJob` posts `/interrupt` with `prompt_id`; the pinned ComfyUI (v0.45.0, commit `989d93d0d968`; `post_interrupt` unchanged since `faa7e494f3a0`) interrupts only when that prompt is running, but the adapter reports success on acceptance, not confirmation, and a build that ignored `prompt_id` would make the call global. Verify the running version separately; a source pin does not activate an image.

## Native pod: forge and mirror (ADR-2145)

The native pod (`solid-pod-rs-server`, pinned at `v0.5.0-alpha.17`) is built with
`forge-full`: a git forge under `/forge`, a NIP-34 publisher, forge-held anchoring
and a kind-30618 mirror, all started at boot and inert until the
`[integrations.solid_pod_rs.forge]` block and the root `.env` name relays and
follow entries. `open_edit` and `allow_mainnet` are false and stay opt-in. The pod
runs behind the tunnel with `--trust-proxy` and `--public-base-url`. Staged until
the image is rebuilt.

## Image vulnerability evidence (ADR-2137)

Each image variant exposes `securityEvidence`, enumerating the store paths
shipped in its `nix2container` layers. Host preparation and CI use a pinned
`security-tools` environment to generate CycloneDX/SPDX SBOMs and OpenVEX
outside the image. Reports are scoped to the image subject and exact versioned
subcomponent PURLs; a false or unknown rule condition withdraws the statement.
Online scans retain raw and filtered Grype findings, and Trivy remains an
independent gate. Host kernels, mounts and sidecars are outside this assessment.
This build/report path adds no runtime daemon, adapter slot, port or feature
gate. See [the VEX guide](developer/vex.md).

## Invariants (must not silently change)

- Image preparation never stops/recreates the running runtime or sidecars, attaches runtime data to a candidate smoke container, or runs garbage collection. Activation is a separate operation using merged Compose and a verified candidate receipt; the host build registry is loopback-only (ADR-2132).
- Mermaid renders only with the pinned Pele (`pele-render`; `mmdc` is a shim onto it): no browser, Puppeteer or sidecar is in the render path, and the artifact probe parses a trivial diagram (ADR-2154).
- Five adapter slots, three implementation classes, one contract per slot — no client-only or standalone-only durable-state feature (ADR-005, CLAUDE.md).
- Every adapter dispatch wrapped observability → privacy redaction, in that order (`index.js:131`, `observability/metrics.js:125`). JSON-LD encoding is a per-surface gated stage invoked by the owning route, and its ordering is enforced by the privacy marker via `assertPrivacyFilterApplied` — not by wrap position (ADR-2036).
- Orchestrator connect failure is FATAL — on rejection, timeout and quarantine alike; other slots are quarantined and then swapped to the `off` impl, or left `unavailable` if that replacement cannot be built (`adapters/lifecycle.js:73`, `:274`, `:276-281`, `:292-299`) (ADR-2035).
- Supervisord is PID 1 root; no agent-facing process runs as root after bootstrap.
- In a supervised process the first `python3` on `PATH` is `pythonRuntimeEnv` (ADR-2193): PID 1 is started by the `supervisordLauncher` script, never by nixpkgs' `supervisord` wrapper, which prepends the bare interpreter. Gate: `tests/config/python-runtime-path.test.sh`.
- The session plane has no TCP listener; :9096 retains named NIP-98 operator routes and rejects unknown routes (ADR-2153).
- GPU wrapping applies only when `gpu.backend == "local-cuda"`; `--suffix` (never `--prefix`) on `LD_LIBRARY_PATH`.
- Manifest state is always introspected from `agentbox.toml`, never hard-coded in the catalogue (`system-manifest.js:11`).
- Adding a gate means gating both the Nix package set and the supervisor block, plus a `system-manifest.js` catalogue entry with an honest apply-class.
- A supervised program that depends on a file the bootstrap program writes later waits for it with a bounded timeout, then exits loudly naming the projection and its manifest gate; its supervisor block sets `startsecs` above that wait so the exit is a failed START and the program parks FATAL rather than restarting forever (ADR-2063 as amended by ADR-2104, `services/agentbox-mcp/src/hub/mod.rs` `wait_for_config`, `flake.nix` `[program:agentbox-mcp-hub]`); session reconciliation only mutates owned sessions and protects uncommitted work (ADR-2153).
- `/run/agentbox/bootstrap.done` is written only after every projection the manifest promises exists; a promised projection that never arrives is `BootstrapProjectionMissing` naming the gate and the path, no sentinel, and `/ready` stays 503 (ADR-2104, `config/seal-bootstrap.sh` `_check_projections`, `tests/config/boot-projection-contract.test.sh`).
- An MCP server is a disposable adapter over a crate that owns the capability, never the control surface; a new MCP server needs a reason a library plus CLI cannot meet, stated in the change (ADR-2104).
- Any tool that signals a process decides identity on argv elements against a known launcher allowlist and fails closed; joined-string matching is prohibited (ADR-2032, `services/agentbox-ops/src/procs.rs:23`).
- Resource limits live only in `agentbox.toml [resources]` and the generated compose; `docker-compose.override.yml` never carries `deploy` limits or `shm_size` (ADR-2034).
- The MCP hub binds loopback only (`services/agentbox-mcp/src/hub/config.rs` `is_loopback_bind`, refused otherwise) and is never published; `[resources.mcp_hub].servers` never lists a server with per-session state (claude-flow, code-interpreter, aci-shell, codebase-memory, agentic-qe) (ADR-2034).
- No project settings file invokes a CLI (`ruflo`, `claude-flow`, `aqe`, `agentic-qe`, `npx …`) on a per-tool-call hook; the boot `agentbox-hook reconcile` rewrites any that appear (ADR-2034).
- The global and workspace instruction tiers (`~/.claude/CLAUDE.md`, `~/workspace/AGENTS.md`, `~/workspace/CLAUDE.md`) are generated every boot from `config/instructions/` — a tracked public layer plus a gitignored `local/` estate layer, mounted read-only and never baked into the image — and live edits do not survive. Tracked layers carry no estate specifics (`tests/config/instructions-layers.test.sh`), and the global tier is written only when `~/.claude` is the container-owned volume, never into a host's own directory (ADR-2118, `services/agentbox-manifest/src/instructions.rs`).
- The SystemScape hosts file comes from `config/systemscape/` — a tracked public example plus a gitignored `local/hosts.toml`, mounted read-only and never baked — and is linked to `~/.config/systemscape/hosts.toml` at boot only when present; the System pane never names it on its command line, and tracked files carry no estate specifics (ADR-2203, `tests/config/systemscape-hosts-layer.test.sh`).
- `~/.claude` is container-owned; the only state shared with the host is `.credentials.json`, converged both ways by `[program:claude-cred-sync]` with a per-token merge that keeps the later `expiresAt` (ADR-2118, `services/agentbox-manifest/src/cred_sync.rs`).
- `[vault].root` is the only default corpus path; no consumer hard-codes one, and an absent `[vault]` disables consumers loudly rather than falling back to a literal (ADR-2028, `project/docs/VAULT-corpus-format.md` Invariant 3, gated by `scripts/ci/check-no-logseq-paths.sh`).

## Change process

This is a living document. On any change to the flake package set, supervisor blocks, adapter spine, GPU wrappers, or MCP registry: update this file in the same change, re-run `git rev-parse --short HEAD` into `verified_commit`, bump `version`, and re-verify every `file:line` citation still resolves. Legacy ADR-005/039/PRD-001 are cited as evidence only — when code and ADR disagree, the code wins and the divergence is recorded above.

## Runtime boundary qualification — 2026-09-04

Profile isolation routes configuration under one OS user; it is not an OS access boundary. ADR-2007 is partial because the current wrapper host assertion is substring-based and accepts wrong-host fixtures. Exact endpoint validation remains required.

See the [estate review](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/runtime-egress-and-profiles.md) for isolated probes and current source scope. No live provider call, relay send or custody change is certified here.

## Configuration projection qualification — 2026-09-04

Desired manifest state, built image, projected target and loaded process configuration require separate receipts. **Resolved — ADR-2039 (2026-09-05).** Both defects are closed by the ADR-2008 closeout: an ownership ledger removes owned names that are no longer projector-managed (`scripts/project-mcp-servers.mjs:33-39`), and malformed input now exits non-zero with the previous target retained byte-for-byte (`:46-49`, exit codes `:71-74`). Original 2026-09-04 text: ADR-2008 is partial: the current-name reconciliation loop cannot remove deleted registry definitions and unreadable input leaves stale state with exit zero. ADR-2003 requires complete build identity beyond TOML; ADR-2031 remains staged pending its recorded Nix/boot acceptance. The [estate configuration review](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/configuration-projection.md) records isolated fixtures and remaining recovery requirements.

## Adapter acceptance qualification — 2026-09-04

**Resolved — ADR-2035 and ADR-2036 (2026-09-05).** The lifecycle half is closed: there is no aggregate timeout, so explicit failure and timeout no longer have different outcomes — each slot races its own deadline and both outcomes quarantine the adapter (`adapters/lifecycle.js:256`, `:274`); a replacement that fails leaves the slot `unavailable` rather than leaving the broken original wired (`:292-299`). The middleware half is closed by correction rather than by code: encoding IS a separate caller action, deliberately, and the doc's three-layer claim was the error (ADR-2036). Original 2026-09-04 text: ADR-2004/2005 are partial for broad lifecycle and middleware guarantees. Require per-method coverage, schema preservation and lifecycle fault receipts. The [estate dispatch review](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/adapter-dispatch.md) records actual isolated wrapper probes and source-only lifecycle findings.

## Vault compatibility and Notes qualification — 2026-09-04

ADR-2028 was partial for universal disablement: the no-vault resolver cleared VAULT_PAGES but retained a legacy ONTOLOGY_PAGES_DIR override, which consumers preferred. **Resolved 2026-10-31:** the override and its `AGENTBOX_VAULT_LEGACY_PATHS` opt-in are removed; paths derive from `VAULT_*` alone. The Notes script selects by binary presence, not VAULT_TUI, and can use a retained workspace binary or workspace-root fallback. ADR-2029 keeps its historical/staged evidence; usable editing and recovery need their own receipt. See the [estate vault review](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/authored-vault-transition.md#runtime-path-overrides-and-notes-launch).

## Process lifecycle qualification — 2026-09-04

**Resolved — ADR-2039 (2026-09-05).** Hermes Stop no longer uses PID existence: `daemon_stop_with` verifies the recorded `(pid, argv, starttime)` identity immediately before signalling (`services/agentbox-ops/src/hermes/mod.rs:575`) and again while polling for observed exit (`:596`), and reports delivery separately from confirmed exit (`:434-435`). Original 2026-09-04 text: ADR-2032 is partial for its all-signalling-tools rule: ruflo argv checks are implemented, while Hermes Stop uses PID existence only. Registry precedence, process-instance binding and observed shutdown remain distinct obligations. The [process review](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/process-lifecycle.md) records four passing native helper tests; no live signalling or recovery certification is implied.

## GPU scope and evidence qualification — 2026-09-04

ADR-2006's graphics review trigger has been reached: current wrappers include GLX/EGL/Vulkan defaults alongside CUDA library-path configuration. Its historical complete/live CUDA evidence does not establish current presentation or ABI behaviour. CLI wrapper operations and supervisor environment assignments need separate effective-state checks. The existing backend test skips without Nix and its source calls the former dispatch interface. [Source review and acceptance](https://github.com/DreamLab-AI/VisionFlow/blob/main/docs/estate-review/rendered-state.md#gpu-packaging-and-runtime-boundary) keep compute, presentation and sidecar paths distinct.

## Remediation — 2026-09-05

One line per ADR that amended this document in the Phase 2 remediation pass.

- **ADR-2035** — Adapter connect uses a per-slot deadline and quarantines a failed adapter before
  replacing it. Rewrote §Adapter spine stage 2 and the orchestrator Invariant; closed the lifecycle
  half of "Adapter acceptance qualification — 2026-09-04".
- **ADR-2036** — The dispatch wrap is two layers; JSON-LD encoding is a gated surface that enforces
  its own ordering. Supersedes ADR-2005. Rewrote the dispatch sentence in §Adapter spine and the
  dispatch-order Invariant; closed the middleware half of the same qualification.
- **ADR-2037** — `agentbox.sh health` derives failure from the `adapters` map and `degraded_count`
  that `/health` actually emits, so its non-zero exit is reachable. Corrected §Adapter spine stage 4.
- **ADR-2039** — This document cites `[program:<name>]`, not line numbers. Stripped the stale line
  refs from the supervised-services table, corrected the `opf-router` row (privacy-filter redaction
  sidecar on `127.0.0.1:9092`, not an OpenAI façade on `:8084` — routed from ab-learning-capabilities
  ADR-2055), corrected the `ruvector` pin to `0.3.0`, the catalogue census to 13 surfaces + 47
  modules, and the MCP registry to 28 servers; marked the ADR-2008 and ADR-2032 qualifications
  resolved with evidence and appended re-verification sections to both records.
- **ADR-2040** — No supervised program offers an unauthenticated listener on a bridge-reachable
  interface. Replaced the `code-server` divergence bullet; the listener-side CI gate stays open.
- **ADR-2072** — The briefing workflow VisionClaw already called now has a server: `/v1/briefs`,
  `/v1/briefs/:id/execute` and `/v1/briefs/:id/debrief` in `management-api/routes/briefing.js`,
  writing through the pods and beads slots, minting via `lib/uris.js`, and gating the execute step
  through the same ADR-2041 action pipeline as `POST /v1/tasks`; staged until the next rebuild.

## Sovereign settlement — PROPOSED, 2026-09-21

**`decision_status: proposed`. Nothing in this section is built, gated or running.** It records
what [PRD-024](proposals/sovereign-settlement.md) and ADR-2096, ADR-2098, ADR-2099, ADR-2102 and
ADR-2103 would add to the container baseline, so the governing document moves in the same change
as the records. The Invariants section above is deliberately untouched: the three candidate
invariants at the end of this section join it only on ratification.

### `[sidechain]` — the settlement manifest block (ADR-2103)

A new gated manifest section, fail-closed by default on the `spend-policy` precedent. The two
consequential keys are the parent network and the header family, because both are inputs to the
chain document's `genesisHash` and therefore bound on-seal:

| Key | Values | Notes |
|---|---|---|
| `enabled` | bool, default `false` | gates the node, the rail and every wallet route |
| `chain` | string | the root chain name, `sidestr:dreamlab` at P1 |
| `parent` | **validated enum** `btc:testnet4-blake2b \| btc:mainnet-blake2b \| btc:testnet4 \| btc:mainnet` | default follows upstream (`btc:testnet4-blake2b`) so the live gitmark chain and its tooling are reusable on day one |
| `header_profile` | **validated enum** `knots-blake2b-v2 \| sha256d` | decides which header codec the validator must parse |
| `mirror_url`, `relays` | string, list | chain relays, never the `[sovereign_mesh.relay]` allowlist relay |
| `custody` | honest label, `federation-k-of-n` | the root is custodial and says so (ADR-2096 D6) |
| `cash_out` | bool, default `false` | P21 |
| `[sidechain.signer]` | `enabled`, `threshold` (k), `signers` (x-only hex) | only on federated instances holding a key |
| `[sidechain.bridge]` | `enabled` (default `false`), `assets` | the `rgb-lib` process boundary (ADR-2102) |

The first seal took `tbtc4` (ADR-2103, first-seal subsection). The amendment of 2026-09-30 proposes
the estate's next chain beside `txbt4`, following upstream, once a Knots BLAKE2b testnet4 node runs
beside the stock testnet4 node; `sidestr:dreamlab` and DREAM stay on `tbtc4`.

`services/agentbox-manifest` validates both enums **by name at boot and hard-fails an unknown
value**, never soft-defaults (the failure mode to avoid is solid-pod-rs `mrc20.rs:474-487`, where
any non-`"mainnet"` string including a typo silently yields a testnet address). It also refuses to
change `parent` or `header_profile` against an on-disk chain document that already has a genesis,
warns by name on a mixed pairing, and projects the validated values into the chain document, both
program environments and the rail config so no consumer re-derives them. The same block is exposed
by all four onboarding surfaces (projector `sidechain show`, TUI pick-lists rather than free text,
stack provisioning with no per-profile override, first-run question with mainnet options shown but
disabled and the gate named).

**Private owner USD unit (ADR-2117, proposed).** `[sidechain.bridge]` stays off on the root
chain. The experiment runs on new testnet chains (never `sidestr:dreamlab`, which is sealed
without `rules`), private relays and a private mirror by default, and wraps only an owner-issued,
labelled, valueless USD unit held by the owner's own keys; it never locks a real USD₮ or USDC and
external or user-facing use needs a new ADR. Its `bridge` rule invariants (replay-keyed records,
authority-coin mints, `circulating + pending = minted − released` on every block, release after
`FINALISE_BLOCK`) are in the record.

**Honest apply classes** for the `system-manifest.js` catalogue, following the `payments` rows and
the ADR-039 honesty rule:

| Entry | Gate | Apply class | Why |
|---|---|---|---|
| `sidestr` | `payments.sidestr` | **`rebuild`** | bakes the node and producer binaries into the Nix closure; changing the header family changes what the validator binary must parse |
| `sidestr-bridge` | `sidechain.bridge` | **`rebuild`** | bakes `sidestr-bridge` and its confined `rgb-lib` closure |
| `sidestr-signer` | `sidechain.signer` | **`boot`** | key presence, threshold and relay list are configuration the entrypoint reconciles |

Calling the first two `boot` would be dishonest, which ADR-039 forbids.

### Supervised programs and the one new port (ADR-2098, ADR-2102)

| Program | Role | Port (bind) | Gate |
|---|---|---|---|
| `sidestr-node` | chain validator and mirror; serves block files, `chain.json` with `pegs` **populated**, and `pegouts.json` | `127.0.0.1:9097` | `[sidechain].enabled` |
| `sidestr-producer` | block producer; upstream JS `siding` at P0 to P2, the Rust producer from P3 | — | `[sidechain.signer].enabled` |
| `sidestr-bridge` | isolated `rgb-lib` custodian for wrapped assets; talks to the producer over the same Nostr and HTTP surfaces any client uses | — | `[sidechain.bridge].enabled` |

Chain traffic never runs inside `nostr-pod-bridge`: that binary holds the identity key and is the
ADR-2065 sole writer of `pods/<npub>/events/inbox/`, and consensus validation needs its own
restart, resource and failure semantics. `:9097` binds loopback per the ADR-2013 rule and reaches
the LAN only as a new upstream under the nip98-proxy at `/chain/`, joining `/mgmt/` on the existing
multi-upstream sovereign ingress, so the ten-entry `SANCTIONED` publish list does not grow.

A mirror that serves `pegs: []` (the shape every `chain.json` bundled upstream carries) leaves no
cold validator able to replay genesis, because `open()` rebuilds genesis deterministically from
`chain.pegs`. Serving populated `pegs` is a correctness requirement on whoever writes the mirror.

### The sidestr crates and the licensing posture (ADR-2096, ADR-2112)

sidestr-rs — Rust port of Melvin Carvalho's sidestr sidechains, AGPL-3.0-only: the economic engine for did:nostr agents. A did:nostr key is a sidechain wallet.

The crates were built in this repository under `crates/sidestr/` and on 2026-09-23 moved with
their history to [dreamlab-AI/sidestr-rs](https://github.com/DreamLab-AI/sidestr-rs), which now
carries their source, CI and releases (ADR-2112); `crates/sidestr/README.md` is a pointer.
Agentbox hosts the **chain instance**, not the crates. The split by what is reusable is:

- **Published, `AGPL-3.0-only`, attributed derivatives of upstream `siding`** (`publish = true`,
  case by case; ADR-2106, owner decision 2026-09-22, amending ADR-2096's permissive clean-room
  posture): `sidestr-header`, `sidestr-core` (chain document, block and transaction validation,
  overlay rules, records codec), `sidestr-nostr` (kinds and event codecs, its own NIP-01
  structs), `sidestr-wallet` (folds, coin selection, key-path spends), and `sidestr-round`
  (the level-2 consensus round and its `cosign` binary). Ported from the upstream
  code and tests with attribution to Melvin Carvalho's `siding`, the ported commit named in each
  README and crate-level rustdoc; consumed from crates.io by other estate repositories, which
  become AGPL-3.0 in effect and say so; the future `sidestr-node` here takes them the same way.
  Never under `services/`, so ADR-2030's permissive default is untouched; no permissive crate
  on a crates.io path links them.
- **Internal** (`publish = false`; planned, not yet written): `sidestr-producer`, `sidestr-bridge`,
  `sidestr-mcp`.
- **The AGPL boundary is a process boundary, not a crate feature.** The upstream JS `siding` runs
  only as the container-internal `[program:sidestr-producer]` until the Rust producer validates the
  same 1,000-block range to the same tip hash, and is never linked by a published crate. The same
  rule confines `rgb-lib`: no published crate's dependency graph may contain `rgb-lib`, `rgb-core`
  or AluVM (ADR-2102 D3).
- **`rust-bitcoin` and `secp256k1` are accepted estate-wide, and the k256-only posture is
  retired** (host ADR-124 §2.2, solid-pod-rs `bitcoin_tx.rs:24`). Schnorr signing becomes
  libsecp256k1 BIP-340 verified against the published vectors; `bitcoin_tx.rs` and `mrc20.rs` port
  to `rust-bitcoin` with golden fixtures byte-identical. This is the house crypto rule finally
  applied to the one place that hand-rolled a sighash.

`sidestr-core` deliberately does **not** implement the `pool` or `desk` overlays, and RGB never
enters as an in-chain VM. The `evm` overlay is admitted since the ADR-2096 amendment of
2026-09-26: it executes inside a sidestr chain on that chain's sats, so it is not a second rail.
It lives in its own crate (`sidestr-evm`, on `revm`), and `sidestr-core` only gains the hooks
that let a follower register it.

### Proposed invariants (NOT yet part of the compliance surface)

On ratification these move into [Invariants](#invariants-must-not-silently-change) verbatim. Until
then they are candidates, and no gate, test or review may cite them as binding.

- **PROPOSED — media-sidecar clients never resubmit blindly and never interrupt a shared instance (ADR-2150).**
  Media-sidecar clients reconcile after an observation timeout and never resubmit blindly;
  cancellation is job-scoped or reported unsupported; no client issues a provider-global interrupt
  on a shared instance. Known divergence until ratified: Blender and ComfyUI report cancellation at
  request level, not at confirmed termination.
- **PROPOSED — the chain is the ledger of record (ADR-2099).** A `did:nostr` balance is a fold over
  chain UTXOs, never a stored number; every existing sats ledger (solid-pod-rs `WebLedger`, the
  forum D1 adapter, the host's `FsPaymentStore`) is a derived, height-stamped view with a staleness
  bound that is an error rather than a slightly old number. No code path may spend, credit, debit or
  gate on a view without resolving to the chain. The only credit is a peg-in claim and the only
  debit is a chain spend: `credit`/`debit` leave the public API and the TXO stand-in deposit path is
  deleted, not left default-off.
- **PROPOSED — settlement consumes an existing adapter slot; there is no sixth (ADR-2096, ADR-2100).**
  The five slots stay `beads, pods, memory, events, orchestrator`. The durable spend budget rides
  the `memory` slot on the ADR-2085 precedent that a new capability is a consumer of durable state,
  not a new class of it, and the privacy filter (ADR-2036) classifies the financial state it carries.
- **PROPOSED — byte-identical-when-off (ADR-2077 rule applied to the new gates).** With
  `[sidechain].enabled = false` the generated supervisor text, the projected `.mcp.json` and
  the runtime environment are byte-identical to a build without the block: no program, no port, no
  chain relay connection and no trace of the rail in `pay402`'s result set.

### Vocabulary

Until `AnchorConfirmer` is green against `sidestr-node`, the words for this construction are
**anchor**, **peg**, **claim** and **marker**. "Single-use seal" is not used in code, documents or
interfaces, and a vocabulary lint enforces it over `docs/` here and over the crates in
sidestr-rs (ADR-2099 D6,
host ADR-124 §2.3).

### Recorded divergence between the records and the plan

ADR-2103 and ADR-2098 place the settlement configuration at **`[sidechain]`**, which is what
this section documents. `S/PLAN-integration.md` §6.1 revision 2 proposes pulling it up to a
top-level **`[sidechain]`** block, on the argument that the chain is the substrate under payments,
provenance anchoring and session budgets rather than a payment rail. The ADR ledger is the
ratifying artefact, so the records win here; the ratification review of PRD-024 should settle the
name once, because it changes every gate path, catalogue row and projector citation above.

### Codex daemon packages (ADR-2120)

Codex's copied daemon executables live on the disk-backed
`agentbox-codex-packages` volume at `/home/devuser/.codex/packages`, owned by
UID/GID 1000. The parent `/home/devuser/.codex` is the disk-backed
`agentbox-codex-home` volume (ADR-2147), retaining transcripts, archived
sessions, history, session indexes, SQLite state and the Agentbox login.
Codex replaces `auth.json` inside that volume. The host login stays separate. Claude uses `agentbox-claude-home` in the standard
override; routed Claude profiles persist under the workspace volume.
Antigravity's state dir `/home/devuser/.gemini` is the disk-backed
`agentbox-antigravity-state` volume (ADR-2214), so its Google OAuth token,
the standing sign-in under `[providers.gemini].auth_mode = "oauth"`, survives
restarts. The consultant copies that token into its tmpfs home and never
writes the persisted file.
Local image builds refresh and validate generated Compose before building, so
`./agentbox.sh rebuild` applies changes to mounts as well as image contents.


## Proposed shared ontology workspace extension — 2026-10-11

[Shared workspace proposal](adr/ADR-2136-pin-the-shared-ontology-toolchain.md) is proposed, unimplemented and inactive. Build the immutable corpus tool from an independent pinned workspace, with package verification and runtime activation recorded separately. Existing accepted invariants and running behaviour are unchanged. OCR and document ingestion are outside this scope.
