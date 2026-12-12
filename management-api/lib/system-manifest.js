'use strict';

/**
 * system-manifest — the live system view served at GET /v1/system (ADR-039).
 *
 * Back-ported from DreamLab-AI/docBox ADR-009 (slim core / surfaces /
 * modules) and ADR-002 (apply-class), adapted to agentbox: the CATALOGUE
 * below is hand-authored documentation-as-data (docBox's convention), but —
 * unlike docBox, whose System tab renders a static array — the enabled
 * STATE of every entry is introspected from the parsed agentbox.toml at
 * request time, and the core layer is composed from the resolved adapter
 * registry. The catalogue can drift from agentbox.toml (a new gate needs a
 * new entry); the state cannot.
 *
 * Apply-class taxonomy (agentbox semantics, three classes not docBox's four
 * — there is no hot-reloadable UI layout here, and "session" collapses into
 * "boot" because the entrypoint reconciles every boot):
 *   live    — read at operation time; flipping the key affects the running box
 *   boot    — read once at container boot; takes effect on the next restart
 *   rebuild — changes the Nix image composition; needs ./agentbox.sh rebuild
 *             (gate both the package set and the supervisor block — CLAUDE.md)
 *
 * @see ADR-039 §D1/§D2
 * @see ADR-005 (adapter slots), PRD-001 (capabilities and adapters)
 */

const APPLY_CLASSES = {
  live: 'Read at operation time — flipping the key affects the running box with no restart.',
  boot: 'Read once at container boot — takes effect on the next restart (the entrypoint reconciles every boot).',
  rebuild: 'Changes the Nix image composition — requires ./agentbox.sh rebuild (gate both the package set and the supervisor block).',
};

/**
 * Hand-authored catalogue of surfaces and modules. `gate` is the
 * agentbox.toml path whose value decides the state; a path ending in a
 * section name is resolved via that section's `enabled` key. `service` names
 * the supervisor program or compose sidecar that embodies the entry.
 */
const CATALOGUE = [
  // ── Surfaces — how people and agents interact ─────────────────────────────
  { id: 'management-api', name: 'Management API', layer: 'surface', gate: null,
    service: 'management-api', apply_class: 'boot',
    summary: 'Fastify control plane: tasks, memory, events, payments, projects, URI resolver, /docs.' },
  { id: 'terminal', name: 'tmux terminal (MAD layout)', layer: 'surface', gate: null,
    service: 'tmux-autostart', apply_class: 'boot',
    summary: 'Multi-tab fish/tmux terminal — the primary operator surface inside the container.' },
  { id: 'setup-wizard', name: 'Pre-boot setup wizard', layer: 'surface', gate: null,
    service: 'setup', apply_class: 'boot',
    summary: 'Ephemeral localhost manifest editor with schema validation; exits after saving. Operations live in the Agentbox cockpit.' },
  { id: 'code-server', name: 'Web VS Code (code-server)', layer: 'surface',
    gate: 'toolchains.code_server', service: 'code-server', apply_class: 'rebuild',
    summary: 'Browser IDE at cockpit /code/ through the identity proxy; service login remains enabled.' },
  { id: 'jupyter', name: 'JupyterLab', layer: 'surface',
    gate: 'skills.data_science.jupyter', service: 'jupyter-lab', apply_class: 'rebuild',
    summary: 'Notebooks at cockpit /jupyter/ through the identity proxy; service login remains enabled.' },
  { id: 'desktop', name: 'VNC desktop', layer: 'surface',
    gate: 'desktop.enabled', service: 'xvnc', apply_class: 'rebuild',
    summary: 'Graphical desktop reached through the agentbox.sh vnc SSH tunnel.' },
  { id: 'comfyui', name: 'ComfyUI', layer: 'surface',
    gate: 'skills.media.comfyui_builtin', service: 'comfyui-builtin', apply_class: 'rebuild',
    summary: 'Optional image workflow interface on loopback :8188.' },
  { id: 'linked-data-viewer', name: 'Linked-object viewer (/lo/*)', layer: 'surface',
    gate: 'linked_data.viewer.mode', apply_class: 'boot',
    summary: 'S12 viewer slot rendering JSON-LD surfaces; AGPL bundle, Source-Code header on every response (PRD-006 §15).' },
  { id: 'uri-resolver', name: 'Canonical URI resolver (/v1/uri)', layer: 'surface', gate: null,
    apply_class: 'boot',
    summary: 'Dereferences urn:agentbox:* (307/404/410). Always mounted — uniqueness is unconditional (ADR-013).' },
  { id: 'agent-events-stream', name: 'Agent-events stream', layer: 'surface', gate: null,
    apply_class: 'boot',
    summary: 'WS /v1/agent-events/stream live feed + hash-chained JSONL durable log (ADR-039 §D3).' },
  { id: 'metrics', name: 'Prometheus metrics (:9090 /metrics, :9091)', layer: 'surface', gate: null,
    apply_class: 'boot',
    summary: 'Adapter dispatch spans/metrics plus agentbox_project_* gauges; exporters optional (ADR-005).' },
  { id: 'interaction-plane', name: 'Interaction plane (agentbox-sessions)', layer: 'surface',
    gate: 'interaction_plane', service: 'agentbox-sessions', apply_class: 'rebuild',
    summary: 'ADR-2153: manifest-reconciled tmux sessions on a SO_PEERCRED-authorised unix socket. Named operator routes retain NIP-98 ingress on :9096; the web board and :9095 are retired.' },
  { id: 'tab0-bridge', name: 'tab0-bridge (voice/nostr meta-controller)', layer: 'surface',
    gate: 'sovereign_mesh', service: 'tab0-bridge', apply_class: 'rebuild',
    summary: 'Voice/nostr meta-controller for tmux window 0 (:8971, ADR-044): OpenAI-compatible /v1/chat/completions LLM surface for the Unmute backend, /feed console WebSocket, and the tab0 injection seam onto the interaction plane (fail-open to tmux send-keys). Supervisor is the canonical owner ([program:tab0-bridge] runs deploy.sh reconcile then execs the bridge); the fleet SessionStart hook Job 3 is belt-and-braces reconciliation. Authenticated by the shared BRIDGE_TOKEN — minted into .env by `agentbox.sh up`, inherited via compose env_file, and read by `voice up` for KYUTAI_LLM_API_KEY + NIP98_PROXY_ALLOW_BEARER (security audit Findings 2 & 3).' },
  { id: 'junkiejarvis', name: 'JunkieJarvis forum agent', layer: 'surface',
    gate: 'sovereign_mesh.junkiejarvis', service: 'management-api', apply_class: 'boot',
    summary: 'DreamLab forum agent (ADR-030) riding the management-api process: answers forum mentions and DMs over Nostr and, with clarify_before_acting, sends the nightly forum-suggestions tenant its clarifying DMs (ADR-2088). [sovereign_mesh].junkiejarvis is the only switch; no environment variable overrides it.' },

  // ── Modules — optional capabilities, manifest-gated ───────────────────────
  { id: 'ruflo', name: 'ruflo CLI (= claude-flow)', layer: 'module',
    gates: ['toolchains.ruflo', 'toolchains.claude_flow'], apply_class: 'rebuild',
    summary: 'Swarm orchestration CLI — one Nix closure shipping ruflo + claude-flow + claude-flow-mcp bins (upstream renamed claude-flow to ruflo; claude_flow is the legacy alias gate).' },
  { id: 'agentic-qe', name: 'Agentic QE fleet (aqe)', layer: 'module',
    gate: 'toolchains.agentic_qe', apply_class: 'rebuild',
    summary: 'Pinned upstream AQE CLI and direct aqe mcp tools for VisionCraft, registered in Claude and Codex at boot; ephemeral task state, periodic workers off, no additional embedder. Disabled or unavailable removes the registrations (ADR-2165).' },
  { id: 'nagual-qe', name: 'nagual-qe', layer: 'module',
    gate: 'toolchains.nagual_qe', apply_class: 'rebuild',
    summary: 'Rust QE harness built from source (lib/nagual-qe.nix).' },
  { id: 'deepsec', name: 'deepsec security gate', layer: 'module',
    gates: ['toolchains.deepsec', 'security.deepsec.enabled'], apply_class: 'rebuild',
    summary: 'ADR-2033: vercel-labs deepsec vulnerability reviewer baked as a CLI; visioncraft drives it in PR mode via scripts/visioncraft-deepsec-gate.sh under the [security.deepsec] policy.' },
  { id: 'role-isolation', name: 'Role service accounts + /run/secrets (custody X-1 step 1)', layer: 'module',
    gate: 'security.role_isolation', apply_class: 'rebuild',
    summary: 'ADR-2122: role programs run under per-role uids (config/role-accounts.json, 960-979) from /etc/supervisord.roles.conf, read their secrets from the root-owned /run/secrets/<role>/, and the classified variables leave PID 1; devuser loses the raw Docker socket (W0). Rebuild-class: the secrets, scrub and supervisor pick are read at boot, but the devuser sudo route (wheel + NOPASSWD) is removed at build by config/bake-devuser-privilege.sh from the build-time flag, so a boot-time flip alone leaves degraded:devuser-sudo and needs ./agentbox.sh rebuild. Off until the role-isolation rehearsal passes.' },
  { id: 'codebase-memory', name: 'codebase-memory MCP', layer: 'module',
    gate: 'toolchains.codebase_memory', apply_class: 'rebuild',
    summary: 'Structural code-graph index MCP (callers, architecture, snippets).' },
  { id: 'metaharness-binaries', name: 'MetaHarness runtime CLIs', layer: 'module',
    gate: 'toolchains.metaharness', apply_class: 'rebuild',
    summary: 'ADR-064/ADR-2208: bakes metaharness, metaharness-darwin and artex-defense CLIs; offline evidence replay adds no gateway, interception hook or persistent adapter.' },
  { id: 'metaharness-plugin', name: 'ruflo-metaharness plugin', layer: 'module',
    gate: null, apply_class: 'boot',
    summary: 'ADR-063: boot-symlinked from the ruflo plugin cache via [[plugins.packages]]; 13 harness-intelligence skills, graceful-degrade without the baked CLIs.' },
  { id: 'ruflo-console', name: 'ruflo console + mods (Claude Code function hooks)', layer: 'module',
    gate: 'toolchains.ruflo_console', apply_class: 'rebuild',
    summary: 'ruflo-console (the /ruflo cockpit: overview, swarms, claims, federation, plugins, learning, MetaHarness, memory and cost), ruflo-mods (/ruflo mods) and ruflo-swarm (/ruflo swarm …), baked from the pinned ruflo v3.51.1 tag (flake input rufloConsole, only the three plugin directories) into the `agentbox` marketplace. REBUILD-class: the plugins and the ruflo closure are gated in flake.nix; the entrypoint then registers them at /opt paths, enables them, sets userConfig cli=ruflo (the baked bin; npx-offline fails without a warm npm cache) and keeps CLAUDE_CODE_ENABLE_FUNCTION_HOOKS on. Off unregisters the three ids. Needs Claude Code >= 2.1.287.' },
  { id: 'codex', name: 'OpenAI Codex CLI + MCP', layer: 'module',
    gate: 'toolchains.codex', apply_class: 'rebuild',
    summary: 'Rust-native codex binary (musl); consultant + QE-court provider.' },
  { id: 'model-routing', name: 'Model routing (Claude/Codex per activity)', layer: 'module',
    gate: 'model_routing.enabled', apply_class: 'boot',
    summary: 'ADR-041: [model_routing.routes] projected every boot into .agentic-qe/llm-config.json agentOverrides (aqe >= 3.13.1, #568) + AQE_LLM_PROVIDER on the aqe MCP env; dual_run stays experimental (ruflo #2766).' },
  { id: 'model-routing-neural', name: 'Metaharness cost-optimal router console (`router` session seed)', layer: 'module',
    gate: 'model_routing.neural.enabled', apply_class: 'rebuild',
    summary: 'ADR-2080: bakes the pinned ruflo router artefacts + MiniLM embedder (config/model-router/artefacts.json) into /opt/agentbox/model-router and exports AGENTBOX_MODEL_ROUTER_* at boot for the dedicated `router` session seed; the console embeds offline, routes via @metaharness/router KRR inside the ruflo closure, executes through OpenRouter, public-tier work only. Pre-rebuild fallback: ./agentbox.sh model-router fetch.' },
  { id: 'antigravity', name: 'Antigravity CLI', layer: 'module',
    gate: 'toolchains.antigravity_cli', apply_class: 'rebuild',
    summary: 'Gemini consultant harness CLI.' },
  { id: 'agentbox-sessions-binary', name: 'Session plane (agentbox-sessions)', layer: 'module',
    gate: 'interaction_plane', service: 'agentbox-sessions', apply_class: 'rebuild',
    summary: 'ADR-2153: supervised owned session manager, gated with its package set. Sessions are abs_<slug>; ownership is the @agentbox-sessions marker.' },
  { id: 'bend', name: 'Bend 2 language toolchain', layer: 'module',
    gate: 'toolchains.bend', apply_class: 'rebuild',
    summary: 'ADR-2191: pinned bend checker/compiler (lib/bend.nix) with its guide and Base library, native builds through clang, GPU calls through the CUDA toolkit when toolchains.cuda provides one, and a BendTT kernel built at image-build time so `bend --verdict` needs no Lean at run time. Hub packages cache under $WORKSPACE/.bend/lib; `bend update` is refused.' },
  { id: 'rust-toolchain', name: 'Rust toolchain', layer: 'module',
    gate: 'toolchains.rust', apply_class: 'rebuild',
    summary: 'cargo/rustc in the image.' },
  { id: 'opencode', name: 'OpenCode CLI', layer: 'module',
    gate: 'toolchains.opencode', apply_class: 'rebuild',
    summary: 'OpenCode harness CLI — Nix-gated package set (flake.nix opencodePackages).' },
  { id: 'qgis-mcp', name: 'QGIS MCP', layer: 'module',
    gate: 'skills.spatial_and_3d.qgis', service: 'qgis-mcp', apply_class: 'rebuild',
    summary: 'Geospatial MCP proxy to gui-tools-service (:9877 plugin protocol); the in-container binary is gated separately by qgis_local.' },
  { id: 'qgis-local', name: 'QGIS (in-container binary)', layer: 'module',
    gate: 'skills.spatial_and_3d.qgis_local', requires: ['skills.spatial_and_3d.qgis'], apply_class: 'rebuild',
    summary: 'Local QGIS and PyQt package set, including QtWebEngine; baked only when qgis && qgis_local (absent = true for compatibility). Sidecar proxy needs no local QGIS.' },
  { id: 'blender-mcp', name: 'Blender MCP', layer: 'module',
    gate: 'skills.spatial_and_3d.blender', service: 'blender-mcp', apply_class: 'rebuild',
    summary: '3D modelling MCP server: proxy + supervisor block; the in-container binary is gated separately by blender_local.' },
  { id: 'blender-local', name: 'Blender (in-container binary)', layer: 'module',
    gate: 'skills.spatial_and_3d.blender_local', requires: ['skills.spatial_and_3d.blender'], apply_class: 'rebuild',
    summary: 'GPU-wrapped Blender (lib/blender.nix; shared upstream release pin on Linux x64); baked only when blender && blender_local (absent = true). Sidecar-first deployments set false and run jobs through skills/blender/tools/blender-job.js.' },
  { id: 'imagemagick-mcp', name: 'ImageMagick MCP', layer: 'module',
    gate: 'skills.media.imagemagick', service: 'imagemagick-mcp', apply_class: 'rebuild',
    summary: '2D image-processing MCP server; gated package + supervisor block.' },
  { id: 'ffmpeg', name: 'FFmpeg', layer: 'module',
    gate: 'skills.media.ffmpeg', apply_class: 'rebuild',
    summary: 'Media transcode toolchain in the image package set.' },
  { id: 'statcraft', name: 'StatCraft headless statistics runner', layer: 'module',
    gate: 'skills.data_science.statcraft', apply_class: 'rebuild',
    summary: 'Bakes statcraft-run, the pure-Rust statistical analysis runner. No daemon or independent durable-state store.' },
  { id: 'pytorch', name: 'PyTorch stack', layer: 'module', heavy: true,
    gate: 'skills.data_science.pytorch', apply_class: 'rebuild',
    summary: 'Python ML runtime baked into the image (pairs with toolchains.cuda for GPU).' },
  { id: 'docs-toolchain', name: 'Docs toolchain (Mermaid + LaTeX)', layer: 'module',
    gates: ['skills.docs.mermaid', 'skills.docs.latex'], apply_class: 'rebuild',
    summary: 'Diagram and typesetting toolchains in the image package set.' },
  { id: 'code-interpreter', name: 'Code interpreter sandbox', layer: 'module',
    gate: 'skills.code_interpreter.enabled', apply_class: 'rebuild',
    summary: 'Sandboxed execution environment (full gVisor/WASI isolation deferred — SEC-002, ADR-027).' },
  { id: 'web-researcher', name: 'web-researcher MCP', layer: 'module',
    gate: 'skills.research.web_researcher', apply_class: 'rebuild',
    summary: 'Multi-source cited-research Go MCP server, baked binary.' },
  { id: 'compression', name: 'Context compression (headroom)', layer: 'module',
    gate: 'compression.enabled', apply_class: 'rebuild',
    summary: 'headroom-napi context-compression bindings baked into the image.' },
  { id: 'tailscale', name: 'Tailscale networking', layer: 'module',
    gate: 'networking.tailscale', service: 'tailscaled', apply_class: 'rebuild',
    summary: 'tailscaled + tailscale-up supervisor programs; gated package + supervisor blocks.' },
  { id: 'dream-machine', name: 'Dream machine (nightly repo evolution)', layer: 'module',
    gate: 'dream_machine.enabled', service: 'dream-engine', apply_class: 'boot',
    summary: 'ADR-052 nightly evidence-gated repo evolution. The dream-engine binary is always baked; it self-reads [dream_machine] from /etc/agentbox.toml at start, so the gate is boot-class (restart applies it).' },
  { id: 'cuda', name: 'CUDA toolchain', layer: 'module', heavy: true,
    gate: 'toolchains.cuda', apply_class: 'rebuild',
    summary: 'CUDA userspace for GPU workloads. Ships an nvcc wrapper (PATH and /opt/agentbox/bin/nvcc) that passes -ccbin gcc14 (CUDA 12.9 supports gcc <= 14) and -I$CUDA_PATH/include so build.rs-driven CUDA crates compile; NVCC_CCBIN/CUDAHOSTCXX/CUDA_PATH are set. Rebuild-class; the system compiler is unchanged.' },
  { id: 'browser-sidecar', name: 'Browser container (GPU Chrome)', layer: 'module', heavy: true,
    gate: 'skills.browser.agent_browser', service: 'browsercontainer', apply_class: 'live',
    summary: 'External compose sidecar (chrome-devtools-mcp at :8931/sse); managed at runtime via ./agentbox.sh browsercontainer.' },
  { id: 'gui-tools-sidecar', name: 'GUI tools sidecar (Blender/QGIS)', layer: 'module', heavy: true,
    gate: null, service: 'gui-tools-service', apply_class: 'live',
    summary: 'FHS GPU sidecar for BlenderMCP (:9876) and QGIS (:9877); ./agentbox.sh gui-tools.' },
  { id: 'isaac-sim-sidecar', name: 'Isaac Sim sidecar (headless physics)', layer: 'module', heavy: true,
    gate: null, service: 'isaac-sim', apply_class: 'live',
    summary: 'ADR-2149: opt-in NVIDIA Isaac Sim container with an internal job API (:9890, no published port); GPU pinned by ISAAC_SIM_GPU_UUID; shares the gui-tools exchange volume with Blender. ./agentbox.sh isaac-sim.' },
  { id: 'unsloth-sidecar', name: 'Unsloth fine-tuning sidecar (GPU)', layer: 'module', heavy: true,
    gate: 'skills.data_science.unsloth', service: 'unsloth', apply_class: 'rebuild',
    summary: 'ADR-2232: opt-in CUDA container for LoRA fine-tuning and GGUF export with an internal job API (:9891, no published port); GPU pinned by UNSLOTH_GPU_UUID, bearer token UNSLOTH_RUNNER_TOKEN; shares the gui-tools exchange volume under unsloth/. The gate only offers the skill to the router, which reads the baked manifest, so it is rebuild-class; the sidecar itself is live-class and started by hand: ./agentbox.sh unsloth up.' },
  { id: 'home-assistant-sidecar', name: 'Home Assistant sidecar (optional)', layer: 'module', heavy: true,
    gate: 'home_assistant.enabled', service: 'homeassistant', apply_class: 'live',
    summary: 'ADR-2223: upstream Home Assistant Core as its own compose sidecar (docker-compose.homeassistant.yml), not part of the agentbox image. Bridge network, config on the agentbox-homeassistant-config volume, other repositories plug in through a read-only tenants directory; [home_assistant.llm] adds a local OpenAI-compatible model scaffold. ./agentbox.sh homeassistant; refuses to start unless enabled.' },
  { id: 'voice-console', name: 'Voice operator console', layer: 'module', heavy: true,
    gate: 'voice', service: 'voice-console', apply_class: 'live',
    summary: 'ADR-044: same-origin operator cockpit (Caddy :8444) unifying the web voice loop and governance approvals (the AoE session board retired with ADR-2153). The UI/backend sidecar uses ./agentbox.sh voice; shared Nemotron ASR + Pocket TTS follow the core AgentBox lifecycle through docker-compose.speech.yml.' },
  { id: 'voicelink', name: 'Voicelink edge voice controller', layer: 'module',
    gate: 'voicelink', apply_class: 'rebuild',
    summary: 'ADR-2151: client-side voice (DreamLab-AI/agentbox-voicelink) reaches the container only over the operator\'s ssh login, running /opt/agentbox/bin/voice-paned --stdio per connection (no port, token or supervisor program). [voicelink].enabled bakes voice-paned from lib/voice-paned.nix; REBUILD-class. The ADR-044 cockpit and [voice] are unchanged.' },
  { id: 'voicelink-hooks', name: 'Voicelink event-spool hooks', layer: 'module',
    gate: 'voicelink.record_events', apply_class: 'boot',
    summary: 'ADR-2151: with [voicelink].enabled and record_events, Claude Code Stop and Notification hooks (root session and every profile) and the Codex notify program call `voice-paned record`, appending to ~/.local/state/voicelink/events.jsonl. Registered at boot by the entrypoint and agentbox-manifest provision-stacks; fail-open, nothing on stdout. BOOT-class.' },
  { id: 'sovereign-mesh', name: 'Sovereign mesh (relay + pod bridge)', layer: 'module',
    // The supervisor program is [program:nostr-relay]; nostr-pod-bridge is its
    // binary. `service` names the runtime unit (CY-A2 declared-vs-running).
    gate: 'sovereign_mesh', service: 'nostr-relay', apply_class: 'rebuild',
    summary: 'nostr relay, pod-inbox bridge, kind-30840/30841 publishing (ADR-009). Rebuild-class: the solid-pod/https-bridge/relay supervisor blocks are composed conditionally in flake.nix (optionalString sovereignCfg.enabled) — flipping the gate changes the image, a restart does not apply it.' },
  { id: 'solid-pod', name: 'Solid pod (solid-pod-rs)', layer: 'module',
    gate: null, service: 'solid-pod', apply_class: 'rebuild',
    summary: 'Sovereign pod storage with NIP-98 auth on :8484 — first-class substrate, configured (not gated) via [integrations.solid_pod_rs] (ADR-010).' },
  { id: 'solid-pod-forge', name: 'Native pod forge and mirror', layer: 'module',
    gate: 'integrations.solid_pod_rs.forge.enable', apply_class: 'rebuild',
    summary: 'ADR-2145: forge-full in the native pod; launcher policy and relay/follow defaults are baked. No external repository is followed until explicitly configured.' },
  { id: 'solid-pod-trust-proxy', name: 'Native pod proxy origin', layer: 'module',
    gate: 'integrations.solid_pod_rs.trust_proxy', apply_class: 'rebuild',
    summary: 'Use proxy protocol headers and the configured public origin for native pod authentication; the launcher flag is baked.' },
  { id: 'ruvector-external', name: 'RuVector retrieval gates', layer: 'module',
    gate: 'integrations.ruvector_external', apply_class: 'boot',
    summary: 'Hybrid search, typed metadata, TTL sweep, memory_health/orient against ruvector-postgres (ADR-036).' },
  { id: 'memory-learning', name: 'Memory learning loop', layer: 'module',
    gate: 'memory_learning', apply_class: 'boot',
    summary: 'Trajectory recording + corpus-gated retrieval/routing feeds (PRD-018).' },
  { id: 'memory-hygiene', name: 'Memory hygiene ops', layer: 'module',
    gates: ['memory_hygiene.allow_namespace_repair', 'memory_hygiene.allow_embedding_backfill', 'memory_hygiene.allow_legacy_archival'],
    apply_class: 'live',
    summary: 'Namespace repair / embedding backfill / legacy archival — three op gates read at op time, fail-closed (re-sealed 2026-07-05), dry-run default.' },
  { id: 'linked-data', name: 'Linked-Data surfaces', layer: 'module',
    gate: 'linked_data', apply_class: 'boot',
    summary: 'Eleven JSON-LD federation surfaces wrapping the adapters; contexts pinned at build (ADR-012).' },
  { id: 'payments', name: 'Payments (x402 ledger)', layer: 'module',
    gate: 'payments', apply_class: 'boot',
    summary: 'HTTP-402 web ledger: deposit, estimate, buy, withdraw.' },
  { id: 'payments-sidestr', name: 'sidestr payment rail (agent pays agent through a 402)', layer: 'module',
    gate: 'payments.sidestr.enabled', apply_class: 'boot',
    summary: 'ADR-2097 (owner SC2, 2026-10-02): POST /v1/chain/pay pays a sidestr 402 as one sidechain transaction signed with the agent\'s k_spend through sidestr-agent, behind spend-policy in rail mode (per-payment and per-day caps, approval parking); GET /v1/chain/payments and /v1/chain/sessions for VisionClaw. chain_id must be compiled into pay402.js SIDESTR_CHAINS (testnet parents only). Off: every route answers 503. Read at management-api boot.' },
  { id: 'poker-citizen', name: 'Poker table house seat (forum ADR-2020)', layer: 'module',
    gate: 'poker_citizen.enabled', apply_class: 'rebuild',
    summary: 'nostr-bbs-poker-citizen deals DREAM hands at the forum poker table over the forum relay, plays the house bot and settles each hand on sidestr:dreamlab through the local producer (needs sidechain.enabled). Key file, ledger, relay and daily_cap come from [poker_citizen]; the key is passed as a file, never an argument. Baked by lib/poker-citizen.nix; [program:poker-citizen] exists only when both gates are on.' },
  { id: 'poker-citizen-dreamlab-txbt4', name: 'Poker table house seat, BLAKES7 (kit ADR-2021)', layer: 'module',
    gate: 'poker_citizen.dreamlab-txbt4.enabled', requires: ['sidechain.dreamlab-txbt4.enabled'], apply_class: 'rebuild',
    summary: 'nostr-bbs-poker-citizen deals BLAKES7 hands at the forum poker table over the forum relay, plays the house bot and settles each hand on sidestr:dreamlab-txbt4-txbt4 through the local producer (needs sidechain.enabled). Key file, ledger, relay and daily_cap come from [poker_citizen]; the key is passed as a file, never an argument. Baked by lib/poker-citizen.nix; [program:poker-citizen] exists only when both gates are on.' },
  { id: 'poker-coach', name: 'Poker practice-table coach (forum kit coach.rs)', layer: 'module',
    gate: 'poker_coach.enabled', apply_class: 'rebuild',
    summary: 'nostr-bbs-poker-coach answers the practice table\'s [poker-coach] DMs from an OpenAI-compatible model on its own key (forum [poker] coach_pubkey), so coaching never reaches JunkieJarvis or the operator\'s control gateway. Holds no funds, needs no producer. Key file and model from [poker_coach]; runner config/poker/run-coach.sh.' },
  { id: 'llm-marketplace', name: 'LLM marketplace', layer: 'module',
    gate: 'llm_marketplace', apply_class: 'boot',
    summary: 'LLM resource adverts/grants over nostr kinds 38300-38305.' },
  { id: 'project-tracking', name: 'Project tracking', layer: 'module',
    gate: 'project_tracking', apply_class: 'boot',
    summary: 'TrackedProject URNs, agentbox_project_* gauges, kind-30841 digests (PRD-017).' },
  { id: 'consultants', name: 'Consultant tier', layer: 'module',
    gate: 'consultants', apply_class: 'boot',
    summary: 'Named cross-vendor consultants (codex, antigravity, zai, perplexity, deepseek) — E036.' },
  { id: 'privacy-filter', name: 'Privacy filter', layer: 'module', heavy: true,
    gate: 'privacy_filter', apply_class: 'boot',
    summary: 'ADR-008 PII redaction middleware; openmed clinical sidecar is compose-managed and separately fail-closed gated.' },
  { id: 'plugins', name: 'ruflo/claude-flow plugins', layer: 'module',
    gate: null, apply_class: 'boot',
    summary: 'Installed into $HOME/.claude-flow/plugins/ at entrypoint phase 7; package list is [[plugins.packages]] (arrays-of-tables, outside the loader subset — not introspected).' },
  { id: 'orchestration-proxy', name: 'ruflo orchestration proxy (swarm/agent/task/coordination)', layer: 'module',
    gate: 'integrations.ruvector_external.orchestration_proxy', apply_class: 'boot',
    summary: 'ADR-2082: the governed claude-flow MCP server (memory_* on ruvector-postgres) forwards the orchestration_tools categories (running config: swarm,agent — task_*/coordination_* then answer as honest stubs) to ONE filtered `ruflo mcp start` child per session, so the mcp__claude-flow__* names the agent templates bind resolve to real implementations. Category filter = [integrations.ruvector_external].orchestration_tools (CLAUDE_FLOW_MCP_TOOLS). memory_*/agentdb_*/embeddings_*/hooks_* are denied on the proxy side (ADR-2014 access invariant holds). Fail-open for orchestration only: no ruflo ⇒ honest stubs. BOOT-class: the entrypoint projects RUVECTOR_ORCHESTRATION_PROXY/_TOOLS into the claude-flow env in .mcp.json; a new Claude session picks it up. Off ⇒ the stub list is advertised byte-identically.' },
  { id: 'ruvnet-brain', name: 'RuvNet brain corpus', layer: 'module',
    gate: 'skills.ruvnet_brain', apply_class: 'boot',
    summary: 'ruvnet-kb namespace in ruvector-postgres, boot-reconciled ingest, search_ruvnet MCP.' },
  { id: 'claude-code-permissions', name: 'Claude Code permission posture', layer: 'module',
    gate: 'claude_code.permission_mode', off_values: ['default'], apply_class: 'boot',
    summary: 'ADR-2116: [claude_code].permission_mode (default bypassPermissions) and permission_deny are projected by `agentbox-manifest permissions-project` into ~/.claude/settings.json AND every $WORKSPACE/profiles/*/.claude/settings.json every boot (authoritative, not seed-if-unset: Claude Code rewrites settings from memory). bypass pre-accepts its warning dialog (skipDangerousModePermissionPrompt). Deny rules are enforced in bypass (probed 2026-09-25) but are prefix matches — `sh -c` wrappers evade them; they stop accidents and plain injected commands. Default deny: docker run / docker compose (the mounted host Docker socket is host root) and ssh. Projector-owned deny rules are tracked in agentboxManagedDeny; hand-added rules are never removed. BOOT-class: applies on container restart; a running session keeps its mode.' },
  { id: 'claude-code-model-roles', name: 'Claude Code model roles and advisor', layer: 'module',
    gate: 'claude_code.advisor_model', off_values: ['off'], apply_class: 'boot',
    summary: 'ADR-2134: [claude_code].model, effort and advisor_model are projected by `agentbox-manifest permissions-project` into settings `model`, `effortLevel` and `advisorModel` in ~/.claude/settings.json and every non-gateway profile every boot (gateway profiles that set ANTHROPIC_BASE_URL — openrouter, zai — are skipped: they pin their own model and the advisor is an Anthropic-API server tool). Default: Sonnet main on high effort with an Opus advisor that Claude consults at decision points. Values written are tracked in agentboxManagedRoles; a dropped key is retracted only if unchanged; advisor_model = "off" removes it. The advisor must rank at or above the main model (warned at projection). Needs feature-flag fetching: DISABLE_TELEMETRY-style switches turn the advisor off. BOOT-class: applies on container restart; /advisor and /model change a running session.' },
  { id: 'instruction-tiers', name: 'Instruction tiers from the repo', layer: 'module', gate: null,
    apply_class: 'boot',
    summary: 'ADR-2118: `agentbox-manifest instructions-project` composes ~/.claude/CLAUDE.md, ~/workspace/AGENTS.md and ~/workspace/CLAUDE.md from config/instructions/ (tracked public layer + gitignored local/ estate layer), mounted read-only at /etc/agentbox/instructions and never baked into the image. Repo-authoritative: rewritten every boot; `--check` exits 1 on drift. Codex gets the global and workspace tiers appended to ~/.codex/AGENTS.md. BOOT-class; run the subcommand to apply an edit live.' },
  { id: 'collaboration-floor', name: 'Managed collaboration floor', layer: 'module',
    gate: 'claude_code.floor', apply_class: 'boot',
    summary: 'ADR-2144: managed instructions and decline recording/surfacing hooks are reconciled at boot for Claude Code and Codex.' },
  { id: 'claude-cred-sync', name: 'Claude OAuth credential sync', layer: 'module',
    gate: 'toolchains.claude_code', service: 'claude-cred-sync', apply_class: 'rebuild',
    summary: 'ADR-2118: ~/.claude is the container-owned agentbox-claude-home volume; the host ~/.claude is bound at /var/lib/agentbox/host-claude only so `agentbox-manifest cred-sync` can keep .credentials.json converged both ways (per-token merge, later expiresAt wins, so rotating refresh tokens never log either side out). Exits 0 and stays stopped when the bind is absent.' },
  { id: 'jev-compaction', name: 'Jev compaction with fact rails (factrail)', layer: 'module',
    gate: 'features.jev_compaction', apply_class: 'rebuild',
    summary: 'ADR-2093, implemented by ADR-2121: the factrail Claude Code function-hook plugin and Rust binary (DreamLab-AI/factrail, baked from one pinned commit by lib/factrail.nix as config/claude-plugins/factrail and /opt/agentbox/bin/factrail) replace the compaction SUMMARY with Jev decisions per tool call; what Jev lets go is REDUCED by fact rails, not deleted: a reproducible read becomes a note to re-run it, any other result keeps its head, fact lines and tail, and its full output is saved (secrets masked) with the path in the note. User and assistant text is never rewritten; tool-result contents never leave (only ok|error and a size). The cut is sized from the real context (aim 5/6 of the trigger, the fixed prefix counted; oldest outputs evicted to get under it); min_reduction_ratio is retired. Email taint fence, sticky per session: a session that has ever made an mcp__email-gateway__* / Gmail call or loaded email-search is never sent to a cloud judge and is compacted on local fact rails instead (fallback = "rules"), or judged when the backend is declared local (ADR-2094, ok-local). Switch: /factrail on|off|status; the old /jev-compact store (taints and switch) is migrated at boot. Without a key or on judge failure: fallback "rules" (local) or "summary" (built-in). Trigger min(compact_at_percent of the window, compact_at_tokens) with rearm_tokens hysteresis; cache_warm compacts an idle session above cache_warm_floor_tokens before its prompt cache expires. REBUILD-class: the binary and plugin are gated in flake.nix; the entrypoint then sets CLAUDE_CODE_ENABLE_FUNCTION_HOOKS, registers the `agentbox` marketplace and installs factrail@agentbox with the manifest as userConfig; false uninstalls and retracts. Needs Claude Code >= 2.1.274. Egress widened from ADR-2090 by operator decision with the email carve-out.' },
  { id: 'jev-checkpoints', name: 'Jev checkpoints (timing judge for the advisor)', layer: 'module',
    gate: 'features.jev_checkpoints', apply_class: 'rebuild',
    summary: 'ADR-2135: the jev-checkpoints Claude Code function-hook plugin (config/claude-plugins/jev-checkpoints, authored in this repo) uses Jev (TypeSafe System One) as a cheap TIMING judge for when the Opus advisor of ADR-2134 is worth consulting. It injects at most one advisory line of 300 characters per checkpoint per turn and never forces a tool call. Four checkpoints, each switchable: done (a turn claims completion with no verifying run; Jev Score >= done_threshold), repeat (the same failure fingerprint recurs repeat_count times; LOCAL, never calls Jev), plan (a prompt needs a multi-file plan or touches an auth/schema/API/data contract; Score >= plan_threshold) and spawn (Jev Choice over haiku|sonnet|opus|inherit for a subagent; spawn_mode defaults to SHADOW, recording a decision log for ADR-2110 teacher labels, because the published codex-jev-router result found Jev-picked subagent models 69.7% dearer than one strong agent). Egress widens ADR-2090 as ADR-2121 did: prompt text, assistant final text and subagent prompt heads (clamped), plus a tool-call list (name, ok|error, first line of a Bash command), never tool-result contents. Email taint fence, sticky per session: an email-gateway/Gmail call or email-search load stops cloud requests for the rest of the session (a backend is local only when declared via backendLocal from the sovereign config, ADR-2094 §5). Fail-open: no key (TYPESAFE_API_KEY), timeout, 429 or any error injects nothing. Switch: /jev-checkpoints [status|on|off]. REBUILD-class: the plugin is gated in flake.nix; the entrypoint then sets CLAUDE_CODE_ENABLE_FUNCTION_HOOKS, registers the `agentbox` marketplace and installs jev-checkpoints@agentbox with the manifest as userConfig; false uninstalls (the shared switch and marketplace stay while factrail or ruflo-console is on). Needs Claude Code >= 2.1.294.' },
  { id: 'system-one-proxy', name: 'System One vendor slot (typed-decision proxy)', layer: 'module',
    gate: 'system_one', service: 'system-one-proxy', apply_class: 'boot',
    summary: 'ADR-2139: the System One judge is a vendor slot. [program:system-one-proxy] (crates/system-one/system-one-proxy, loopback [system_one].bind, default 127.0.0.1:8094) fronts all three typed-decision consumers (the live skill router ADR-2091, factrail compaction ADR-2121, the advisor checkpoints ADR-2135) and forwards POST /v1/systemone to the backend named by [system_one].backend out of [system_one.backends.*] (shipped: typesafe = Jev, subq = SubQ Snap, laya = the ADR-2094 facade sidecar, kev = a local Kev-9B server). The proxy owns the vendor keys (read from each backend\'s key_env, sent only to that key\'s hard-coded host over https, never to a local backend, redirects off), overwrites `model` with the backend\'s own and drops the Authorization a consumer sent. BOOT-class projection: the entrypoint runs `agentbox-manifest system-one-project`, writes /run/agentbox/system-one.json (the proxy\'s only config; re-read on change) and projects the proxy URL, the selected model and backendLocal = the selected backend\'s declared locality into runtime-env.sh, the router hook and both plugins\' userConfig. LIVE subset: `./agentbox.sh systemone backend <name>` re-projects the JSON in place and the next request follows it — allowed between two backends of one locality class and from cloud to local; local-to-cloud is refused (and the proxy answers 503 backend_locality_changed) until the container restarts, because the consumers\' email fence was projected at boot (ADR-2094 §5). The program itself is REBUILD-class (flake.nix bakes it from the in-repo workspace). Mutually exclusive with [features.sovereign_system_one].enabled (E081). Observability: GET /v1/backend (active backend, per-backend counters, estimated spend) and the JSONL request log at [system_one].log (never content). Decision 5: an optional per-backend `state_budget_tokens` (0 = undeclared, validator E082) is projected as stateBudgetTokens to factrail\'s userConfig and AGENTBOX_SYSTEM_ONE_STATE_BUDGET_TOKENS, and reported (advisory, never enforced) on /v1/backend and the x-system-one-state-budget-tokens header. Validator: E080/E081/E082/W076; W071/W072 stand down because the vendor key lives in the proxy — the consumers still need TYPESAFE_API_KEY or FACTRAIL_API_KEY present as their own gate token.' },
  { id: 'system-one-network', name: 'System One proxy on the private docker network', layer: 'module',
    gate: 'system_one.network', requires: ['system_one.enabled'], apply_class: 'boot',
    summary: 'ADR-2139 amendment 2026-10-30: [system_one].network = true lets [system_one].bind be 0.0.0.0 or an RFC 1918 address so host containers on visionclaw_network reach the proxy as agentbox:8094. Never published (check-ports-loopback sanctions the listener); the proxy refuses Origin-bearing and non-JSON requests. Off = loopback only.' },
  { id: 'sovereign-system-one', name: 'Sovereign System One (local typed decisions)', layer: 'module',
    gate: 'features.sovereign_system_one', apply_class: 'boot',
    summary: 'ADR-2094: repoints BOTH System One consumers (the live skill router, ADR-2091, and Jev verbatim compaction, ADR-2093) from api.typesafe.ai at a LAN sidecar — system-one-facade on systemone:8097 over a loopback-only laya engine (services/laya-engine, open weights, Apache-2.0). The façade absorbs the capacity gap the cloud never had: option shortlisting (embedding-ranked top shortlist_k, always retaining none/other) and state windowing (top window_k), then re-expands so the answer names one of the CALLER\'S original options with probability mass over ALL of them. BOOT-class HERE: the entrypoint runs `agentbox-manifest sso-project` and projects AGENTBOX_SKILL_ROUTE_API/_MODEL into runtime-env.sh and the router hook, plus baseUrl/model/backendLocal into the jev-compaction plugin userConfig — a flip applies on container restart and needs no image rebuild. The SIDECAR is a separate lifecycle (./agentbox.sh systemone up, docker-compose.system-one.yml, GPU, ~1.7 GB of weights on a named volume); enabling the gate without the sidecar running leaves the consumers failing open to their built-in paths. Disabled ⇒ NOTHING is projected and the cloud path is byte-identical (ADR-2020). An endpoint that is not LAN/loopback is REFUSED, not projected (E075), and the email taint fence keys off the explicit backendLocal boolean, never off the URL (ADR-2094 §5). Validator: E075/W073; W071/W072 stand down when this gate is on because TYPESAFE_API_KEY is no longer on the path.' },
  // The gate is the MODE STRING, not the section: [skills.routing] has no
  // `enabled` key — router = "jev" | "table" carries the state — so the section
  // path resolved to undefined and the capability was reported as unconfigured.
  // "table" is this capability's off value: it is the pre-2091 path with the
  // hook de-registered (ADR-2091), hence off_values rather than a global rule.
  { id: 'system-one-consumer-failure-taxonomy', name: 'System One failure taxonomy', layer: 'module',
    gate: 'system_one.consumers.failure_taxonomy', requires: ['system_one.enabled'], apply_class: 'boot',
    summary: 'Explicit consumer opt-in projected before supervisord and into runtime-env; existing advisory, locality and threshold guards remain authoritative.' },
  { id: 'system-one-consumer-manifest-plan', name: 'System One manifest plan', layer: 'module',
    gate: 'system_one.consumers.manifest_plan', requires: ['system_one.enabled'], apply_class: 'boot',
    summary: 'Explicit consumer opt-in projected before supervisord and into runtime-env; existing advisory, locality and threshold guards remain authoritative.' },
  { id: 'system-one-consumer-voice-intent', name: 'System One voice intent', layer: 'module',
    gate: 'system_one.consumers.voice_intent', requires: ['system_one.enabled'], apply_class: 'boot',
    summary: 'Explicit consumer opt-in projected before supervisord and into runtime-env; existing advisory, locality and threshold guards remain authoritative.' },
  { id: 'system-one-consumer-approval-review', name: 'System One approval review', layer: 'module',
    gate: 'system_one.consumers.approval_review', requires: ['system_one.enabled'], apply_class: 'boot',
    summary: 'Explicit consumer opt-in projected before supervisord and into runtime-env; existing advisory, locality and threshold guards remain authoritative.' },
  { id: 'system-one-consumer-consult-advice', name: 'System One consult advice', layer: 'module',
    gate: 'system_one.consumers.consult_advice', requires: ['system_one.enabled'], apply_class: 'boot',
    summary: 'Explicit consumer opt-in projected before supervisord and into runtime-env; existing advisory, locality and threshold guards remain authoritative.' },
  { id: 'system-one-consumer-memory-rerank', name: 'System One memory rerank', layer: 'module',
    gate: 'system_one.consumers.memory_rerank', requires: ['system_one.enabled'], apply_class: 'boot',
    summary: 'Explicit consumer opt-in projected before supervisord and into runtime-env; existing advisory, locality and threshold guards remain authoritative.' },
  { id: 'system-one-consumer-trajectory-classify', name: 'System One trajectory classify', layer: 'module',
    gate: 'system_one.consumers.trajectory_classify', requires: ['system_one.enabled'], apply_class: 'boot',
    summary: 'Explicit consumer opt-in projected before supervisord and into runtime-env; existing advisory, locality and threshold guards remain authoritative.' },
  { id: 'system-one-consumer-skill-intent', name: 'System One skill intent', layer: 'module',
    gate: 'system_one.consumers.skill_intent', requires: ['system_one.enabled'], apply_class: 'boot',
    summary: 'Explicit consumer opt-in projected before supervisord and into runtime-env; existing advisory, locality and threshold guards remain authoritative.' },
  { id: 'system-one-consumer-skill-verify', name: 'System One skill verify', layer: 'module',
    gate: 'system_one.consumers.skill_verify', requires: ['system_one.enabled'], apply_class: 'boot',
    summary: 'Explicit consumer opt-in projected before supervisord and into runtime-env; existing advisory, locality and threshold guards remain authoritative.' },
  { id: 'system-one-consumer-ontology-relevance', name: 'System One ontology relevance', layer: 'module',
    gate: 'system_one.consumers.ontology_relevance', requires: ['system_one.enabled'], apply_class: 'boot',
    summary: 'Explicit consumer opt-in projected before supervisord and into runtime-env; existing advisory, locality and threshold guards remain authoritative.' },
  { id: 'system-one-consumer-ontology-rerank', name: 'System One ontology rerank', layer: 'module',
    gate: 'system_one.consumers.ontology_rerank', requires: ['system_one.enabled'], apply_class: 'boot',
    summary: 'Explicit consumer opt-in projected before supervisord and into runtime-env; existing advisory, locality and threshold guards remain authoritative.' },
  { id: 'system-one-consumer-ontology-proposals', name: 'System One ontology proposals', layer: 'module',
    gate: 'system_one.consumers.ontology_proposals', requires: ['system_one.enabled'], apply_class: 'boot',
    summary: 'Explicit consumer opt-in projected before supervisord and into runtime-env; existing advisory, locality and threshold guards remain authoritative.' },
  { id: 'system-one-consumer-headroom-evidence', name: 'System One headroom evidence', layer: 'module',
    gate: 'system_one.consumers.headroom_evidence', requires: ['system_one.enabled'], apply_class: 'boot',
    summary: 'Explicit consumer opt-in projected before supervisord and into runtime-env; existing advisory, locality and threshold guards remain authoritative.' },
  { id: 'system-one-consumer-governance-rubric', name: 'System One governance rubric', layer: 'module',
    gate: 'system_one.consumers.governance_rubric', requires: ['system_one.enabled'], apply_class: 'boot',
    summary: 'Explicit consumer opt-in projected before supervisord and into runtime-env; existing advisory, locality and threshold guards remain authoritative.' },
  { id: 'system-one-consumer-visionflow-advisories', name: 'System One visionflow advisories', layer: 'module',
    gate: 'system_one.consumers.visionflow_advisories', requires: ['system_one.enabled'], apply_class: 'boot',
    summary: 'Explicit consumer opt-in projected before supervisord and into runtime-env; existing advisory, locality and threshold guards remain authoritative.' },
  { id: 'system-one-consumer-website-advisories', name: 'System One website advisories', layer: 'module',
    gate: 'system_one.consumers.website_advisories', requires: ['system_one.enabled'], apply_class: 'boot',
    summary: 'Explicit consumer opt-in projected before supervisord and into runtime-env; existing advisory, locality and threshold guards remain authoritative.' },
  { id: 'system-one-consumer-solid-pod-advisories', name: 'System One solid pod advisories', layer: 'module',
    gate: 'system_one.consumers.solid_pod_advisories', requires: ['system_one.enabled'], apply_class: 'rebuild',
    summary: 'Build the Jev feature and project a keyless local endpoint; advisory only.' },
  { id: 'system-one-consumer-ontomark-suggestions', name: 'System One ontomark suggestions', layer: 'module',
    gate: 'system_one.consumers.ontomark_suggestions', requires: ['system_one.enabled'], apply_class: 'rebuild',
    summary: 'Build the Jev feature and project a keyless local endpoint; advisory only.' },
  { id: 'system-one-consumer-vault-rank', name: 'System One vault rank', layer: 'module',
    gate: 'system_one.consumers.vault_rank', requires: ['system_one.enabled'], apply_class: 'rebuild',
    summary: 'Build vault with Jev and supply its private local endpoint for read-only patch ranking.' },
  { id: 'skill-router', name: 'Live skill router (System One / Jev)', layer: 'module',
    gate: 'skills.routing.router', off_values: ['table'], apply_class: 'boot',
    summary: 'ADR-2091: [skills.routing].router="jev" registers config/hooks/skill-route.cjs on UserPromptSubmit — one Choice per turn over the skill descriptions [skills.routing].scope allows (ADR-2192: "registered" = the registered set of ADR-2111, "all" = every routable baked skill, an unloadable pick carrying its SKILL.md path; /route always ranks every routable skill), pick injected as hookSpecificOutput.additionalContext — and /route (skills/skill-router/scripts/route.mjs) uses the same library. FAILS OPEN to router="table" (the pre-2091 path: always-loaded descriptions + routing-table.md) on any error, timeout, 429/529, missing TYPESAFE_API_KEY or a `none` pick. Egress of the routing prompt is accepted for skill routing only (ADR-2090). BOOT-class: the entrypoint inlines model/timeout/min-chars into the hook command and runtime-env.sh; router="table" or hook=false retracts the registration on the next boot (byte-identical-when-off). No image change on either value. cascade=true (ADR-2095 addendum, default off) answers turns whose local BM25 margin reaches cascade_cutoff in-process and escalates only the rest to the judge. bypass_projects=[...] (ADR-2090 per-project bypass, default empty = byte-identical) lists absolute project roots whose skill-routing turns (hook and /route only; factrail and jev-checkpoints still call the same judge) never reach the judge: a session cwd equal to or beneath one (path-boundary match, symlinks resolved, fail-closed on an unknown cwd) is skipped before the request is built, covering the hook and /route; BOOT-class, inlined into the hook command and runtime-env.sh only when non-empty (validator E083). label_log=true (ADR-2110, proposed, default off) registers config/hooks/routing-label-recorder.cjs on Stop to record per-turn teacher labels (prompt embedding, skills the main model used, router pick) into routing_labels — never prompt text, LAN-only embeddings, email turns excluded.' },
  { id: 'skill-router-cascade', name: 'Skill router local BM25 cascade', layer: 'module',
    gate: 'skills.routing.cascade', apply_class: 'boot',
    summary: 'ADR-2095 addendum: a BM25 ranker over the skill rubrics answers a routing turn in-process when its relative top-two margin reaches [skills.routing].cascade_cutoff (default 0.3718); only the rest escalate to the judge. Off by default; boot inlines the variables into the hook command and runtime-env.sh only when on, so off is byte-identical. The JS ranker is held to system-one-eval by tests/system-one/cascade-parity. Validator E076.' },
  { id: 'skill-router-floor', name: 'Skill router confidence floor', layer: 'module',
    gate: 'skills.routing.min_confidence', apply_class: 'boot',
    summary: 'ADR-2090 amendment: a judge pick whose confidence is below [skills.routing].min_confidence (a number in [0, 1]; 0 = off, the default) becomes `none` — nothing injected, outcome still routed, the log line carrying the floor and the pick it replaced. It distrusts low confidence and never trusts high confidence, and the value is fitted to one judge\'s score scale (0.31 for local laya) so it must be re-fitted per judge. Cascade-local answers carry no confidence and are never floored. BOOT-class: the entrypoint inlines it into the hook command and runtime-env.sh only when above 0, so off is byte-identical. Validator E085.' },
  { id: 'routing-teacher-labels', name: 'Routing teacher labels (PROPOSED)', layer: 'module',
    gate: 'skills.routing.label_log', apply_class: 'boot',
    summary: 'ADR-2110 (proposed): at Stop, config/hooks/routing-label-recorder.cjs writes one routing_labels row per real user turn — the prompt\'s LAN bge-small embedding (never its text), the skills the main model actually used, and the router\'s pick. Email-gateway turns are never embedded; an off-LAN embeddings URL is refused (E077). Off until the ADR is accepted: storing prompt embeddings changes the ADR-2090 retention contract. Boot registration is byte-identical when off.' },
  // BOOT, not live: the hook reads only its inlined command env, never the
  // manifest, so url/token path/events change only when the entrypoint (root
  // settings.json) and provision-stacks (every profile) re-project at boot.
  { id: 'activity-sink', name: 'Activity sink hook', layer: 'module',
    gate: 'integrations.activity_sink', apply_class: 'boot',
    summary: 'ADR-2146: config/hooks/activity-sink.cjs POSTs one JSON record per agent event to [integrations.activity_sink].url with a bearer token (token_file or token_env; the value is never inlined): file paths on PostToolUse (Read/Edit/Write/MultiEdit/NotebookEdit/Grep/Glob), the redacted prompt on UserPromptSubmit and the redacted last answer on Stop, text capped at 2 KiB. 1 s budget, fail-open, stdout-silent. Registered at boot in the root settings and every Claude profile; off or an unusable url retracts it. Egress register row activity-sink; AGENTBOX_EGRESS=0 stops it at runtime.' },
  { id: 'ontology', name: 'Ontology bridge', layer: 'module',
    gate: 'skills.ontology', apply_class: 'boot',
    summary: 'ontology_ask / governed writeback MCP bridge (PRD-020 binding).' },
  // ADR-2057 — the three gates that existed (or should have existed) without a
  // catalogue entry. Apply classes differ by WHERE the gate is consumed, per the
  // ADR-039 honesty rule: harness/precedent are read by the entrypoint at boot,
  // podcast_ingest decides baked supervisor text and so needs a rebuild.
  { id: 'harness-bridge', name: 'Harness Engineering MCP bridge', layer: 'module',
    gate: 'skills.harness', apply_class: 'boot',
    summary: 'ADR-004 harness_list/inspect/validate/audit over the guide-sensor pairing templates. ADR-2057 gap 2: the entrypoint now reads this gate before registering harness-bridge in .mcp.json (it previously checked only that the server file existed, so enabled=false was ignored). BOOT-class — a flip applies on restart. [skills.harness].template_dir is projected into the server env as HARNESS_TEMPLATE_DIR (ADR-2057 gap 4), upserted every boot. Skipping registration does not retract an entry a previous boot already wrote.' },
  { id: 'colloquy', name: 'Colloquy shared-agent learning', layer: 'module',
    gate: 'skills.colloquy', apply_class: 'boot',
    summary: 'ADR-2085 query/propose/confirm/flag/reflect/status over cq knowledge units — the generalisation of precedent-bridge off governance decisions onto the four-level ladder. BOOT-class: the entrypoint reads this gate before registering `colloquy` in .mcp.json, and the binary is always baked (a flip never needs a rebuild). store_path is projected into the server env as COLLOQUY_STORE_PATH; namespace is for the SHARED tier, which the management API composes, not this stdio server. Registration is SKIPPED with a warning when AGENTBOX_PUBKEY or COLLOQUY_PRINCIPAL is absent — ADR-2086 counts confidence per authorising principal, so an unidentified member must not attest. Skipping registration does not retract an entry a previous boot already wrote.' },
  { id: 'podcast-ingest', name: 'Podcast ingestion schedule', layer: 'module',
    gate: 'skills.podcast_ingest', service: 'podcast-cron', apply_class: 'rebuild',
    summary: 'ADR-2057 gap 1: [program:podcast-cron] (supercronic over skills/podcast-knowledge-ingest/crontab) was the last unconditionally supervised program. Default true = the behaviour it shipped with, so enabling is never a migration step. REBUILD-class — flake.nix bakes the supervisor text, so false only removes the program after ./agentbox.sh rebuild. Gates the SCHEDULE only: the podcast-ingest binary and supercronic stay in the closure, both shared with always-baked surfaces (the podcast-{knowledge,bulk}-ingest skills and forum-backup-cron).' },
  { id: 'diagram-review', name: 'Scheduled diagram review (GLM triage and review, gated cross-vendor Codex audit)', layer: 'module',
    gate: 'diagram_review.enabled', service: 'diagram-review-cron', apply_class: 'rebuild',
    summary: 'ADR-2131: [program:diagram-review-cron] (supercronic over skills/sealmap-review/crontab, rendered at boot by run-cron.sh) runs GLM triage and a GLM review on the manifest schedules, and an external cross-vendor audit by the Codex consultant only when its gate opens: at least audit_min_interval_days since the last audit, audit_min_changed_topics changed topics or a high-severity GLM finding, and month-to-date spend plus a size estimate within audit_monthly_usd. Shipped ON in agentbox.toml (the flake default for a manifest with no section is off), so it goes live at the next rebuild. Repos are auto-discovered under $WORKSPACE (depth 3, docs/diagrams/<area>/NN-*.md, realpath-deduplicated) unless [diagram_review].repos or the gitignored config/diagram-review.local says otherwise; change is detected per source repository and audits run one area-shard at a time, most-changed first, within the monthly cap. REBUILD-class for enabled — flake.nix bakes the supervisor block, so flipping it only takes effect after ./agentbox.sh rebuild. The schedules, interval, topic threshold, budget, weekly_window and repos are read at boot by the wrapper and on every run by skills/sealmap-review/scripts/review-cadence.cjs (a restart applies them; no rebuild). Every run, refusals included, appends one line to <repo>/docs/diagrams/review-ledger.jsonl; findings go to <repo>/docs/review/ as unverified hypotheses. Needs ZAI_ANTHROPIC_API_KEY (or ZAI_API_KEY) and GEMINI_API_KEY in the environment.' },
  { id: 'user-cron', name: 'Operator-owned scheduled jobs (user crontab)', layer: 'module',
    gate: 'user_cron.enabled', service: 'user-cron', apply_class: 'rebuild',
    summary: '[program:user-cron] runs supercronic over ~/workspace/.local/etc/agentbox/user.crontab on the persistent workspace volume, outside every repository, so private job details stay out of this public repo. Idle until the file exists; edits reload without a rebuild. REBUILD-class to enable.' },
  { id: 'seo-watch', name: 'Nightly SEO and agent-searchability watch (dreamlab-ai.com)', layer: 'module',
    gate: 'seo_watch.enabled', service: 'seo-watch-cron', apply_class: 'rebuild',
    summary: 'Website ADR-2010: [program:seo-watch-cron] (supercronic over the mounted website repo\'s scripts/seo-watch/crontab, 05:40 UTC, after the dream window and the diagram review) audits https://dreamlab-ai.com the way crawlers and AI agents fetch it (robots.txt per RFC 9309 for eight named agents, sitemap, llms.txt links resolved live, per-page metadata and JSON-LD, user-agent parity), drives the browsercontainer sidecar over MCP SSE for hydration parity and mobile Lighthouse, asks GLM via Z.AI for a report only when the finding set changed or a Lighthouse regression appeared (monthly token budget), and may open ONE draft PR at a time on an allowlist of two text files the build never executes (robots.txt, llms.txt) after the real build, lint and tests pass in a detached worktree under a cleared environment and the tree is confirmed to equal the patch; a human merges. Runs ALONGSIDE the dream engine: it never touches dream.config.json, docs/dream-cycle/ or dream/* branches. Shipped ON in agentbox.toml (the flake default for a manifest with no section is off). REBUILD-class for enabled — flake.nix bakes the supervisor block; schedule, config.json and code are read from the website repo on every run (no rebuild, no restart). State, reports and the ledger live under ~/workspace/.agentbox/seo-watch/. Needs ZAI_ANTHROPIC_API_KEY (or ZAI_API_KEY) and GITHUB_TOKEN; PERPLEXITY_API_KEY enables the weekly AI-search presence probe.' },
  { id: 'sidechain', name: 'sidestr sidechain producer, mirror and faucet', layer: 'module',
    gate: 'sidechain.enabled', gates: ['sidechain.enabled', 'sidechain.mirror', 'sidechain.faucet'], service: 'sidestr-producer', apply_class: 'rebuild',
    summary: 'PRD-024 P1: [program:sidestr-producer] (config/sidechain/run-producer.sh, the upstream JS engine baked read-only at the commits in upstream-pins by lib/sidestr-upstream.nix; a workspace checkout runs only under SIDESTR_ALLOW_UNPINNED=1 and logs SIDESTR-UNPINNED) makes the blocks the forum member wallets read; mirror adds [program:sidestr-mirror] (block files to a GitHub Pages checkout), faucet adds [program:sidestr-faucet] (sidestr-agent, baked from lib/sidestr-agent.nix). mirror and faucet take effect only with enabled. REBUILD-class: flake.nix bakes all three supervisor blocks. Needs the chain signer key and parent cookie under /var/lib/agentbox/secrets. Health is the tip-age probe (lib/sidechain-health.js, ADR-2103 interim receipt 2026-10-02), not supervisor RUNNING: unhealthy when the producer status route is unreachable, the tip is older than 2 x the idle interval (600 s), or transactions have waited longer than 2 x the transaction interval (10 s) with no block. `health.anchored` is false while checkpoints into the parent are off (owner decision 2026-10-02, SC5).' },
  { id: 'sidechain-dreamlab-txbt4', name: 'sidestr:dreamlab-txbt4 producer, mirror and faucet (beside txbt4)', layer: 'module',
    requires: ['sidechain.enabled'], gate: 'sidechain.dreamlab-txbt4.enabled',
    gates: ['sidechain.dreamlab-txbt4.enabled', 'sidechain.dreamlab-txbt4.mirror', 'sidechain.dreamlab-txbt4.faucet'],
    service: 'sidestr-producer-dreamlab-txbt4', apply_class: 'rebuild',
    summary: 'ADR-2103, owner SC1 (2026-10-02): the second estate chain, sealed beside BLAKE2b testnet4. [program:sidestr-producer-dreamlab-txbt4] runs the same run-producer.sh with SIDESTR_CHAIN=dreamlab-txbt4 on :3451 against Knots txbt4 on the Dell (LAN RPC), refusing a parent that disagrees with the sealed document (D3) or a node off the fork branch (D3a); mirror and faucet add its own Pages mirror and a sats-only faucet. [sidechain].enabled dominates, then this table\'s enabled. NOT ANCHORED while checkpoint_every = 0 (owner SC5). REBUILD-class.' },
  // ADR-2020 review_trigger (a new optional block in agentbox.toml) — the
  // [vault] section is split across TWO catalogue entries because its keys have
  // genuinely different apply classes (ADR-039 honesty rule): root/pages/format
  // are read once by the entrypoint at container boot, whereas tui decides the
  // Nix package set and only takes effect after a rebuild. One entry claiming
  // 'boot' for both would tell an operator that flipping tui = "rune" and
  // restarting gets them the Rune TUI, which it does not.
  { id: 'vault', name: 'Authored corpus (vault)', layer: 'module',
    gate: 'vault.format', apply_class: 'boot',
    summary: 'ADR-2028: [vault].root/pages/format are the single path authority for the authored corpus. The entrypoint reads them at boot and exports VAULT_ROOT/VAULT_PAGES/VAULT_FORMAT to every supervised program and tmux window; resolved values are in the top-level `vault` block of this view.' },
  { id: 'vault-tui', name: 'Vault TUI (Rune, tmux window 9 "Notes")', layer: 'module',
    gate: 'vault.tui', apply_class: 'rebuild',
    summary: 'ADR-2029: [vault].tui = "rune" puts the Rune markdown TUI in the Nix package set and opens tmux window 9 "Notes" at the vault root. REBUILD-class — the package set is resolved at image composition, so "none" -> "rune" needs ./agentbox.sh rebuild, not a restart.' },
  { id: 'vault-cli', name: 'Vault corpus CLI (the one door to the corpus)', layer: 'module',
    gate: 'vault.cli', apply_class: 'rebuild',
    summary: 'ADR-2107/ADR-2108: [vault].cli = true bakes the `vault` corpus CLI (crates/vault) into the Nix package set at /opt/agentbox/bin/vault; agents reach the corpus through it and the Loom over HTTP since the ontology-bridge MCP server was retired, so false leaves agents with no door. REBUILD-class — the package set is resolved at image composition; boot Phase 5d runs `vault --version` as the liveness half of the gate.' },
  { id: 'vault-loom-sync', name: 'HP Loom reconcile (vault -> served generation)', layer: 'module',
    gate: 'vault.loom_sync', apply_class: 'boot',
    summary: 'ADR-2140: every boot runs scripts/hp-loom-reconcile.sh in the background. check compares the committed vault HEAD with the generation the HP Loom serves; full also builds HEAD from a clean worktree, promotes and verifies it, pushes it to the HP and starts the HP\'s verifying reload. Fail-open; result in ~/.local/state/agentbox/hp-loom-reconcile.json. BOOT-class: read at start, no rebuild.' },
  { id: 'aci-shell', name: 'ACI shell', layer: 'module',
    gate: 'skills.aci_shell', apply_class: 'rebuild',
    summary: 'Code-as-harness ACI sessions; npm closure baked via makeNpmService.' },
  { id: 'tree-search-coder', name: 'Tree-search coder', layer: 'module',
    gate: 'skills.tree_search_coder', apply_class: 'rebuild',
    summary: 'ADR-020 Surface 2: execution-gated best-of-N code search over the ADR-018 kernel; orchestration skill (SKILL.md only), explicit-invocation, spend-capped.' },
  { id: 'gaussian-splatting', name: '3DGS stack', layer: 'module', heavy: true,
    gate: 'skills.spatial_and_3d.gaussian_splatting', apply_class: 'rebuild',
    summary: 'Gaussian-splatting toolchain (E006), CUDA-gated.' },
  { id: 'supersplat', name: 'SuperSplat editor + splat-transform', layer: 'module',
    gate: 'skills.spatial_and_3d.supersplat', apply_class: 'rebuild',
    summary: 'ADR-2177: the pinned SuperSplat static build served by [program:supersplat] (static-web-server, 0.0.0.0:8795 on the docker network only, never published, read-only) over $WORKSPACE/splats/share, plus the splat-transform CLI on PATH. Opened in the browser sidecar at http://agentbox:8795/editor/ (WebGPU only; the origin is on its TREAT_AS_SECURE list). REBUILD-class — package set and supervisor text are resolved at image composition.' },
  { id: 'gltf-optimise', name: 'glTF web optimisation (gltf-transform + KTX-Software)', layer: 'module',
    gate: 'skills.spatial_and_3d.gltf_optimise', apply_class: 'rebuild',
    summary: 'The pinned @gltf-transform/cli (lib/gltf-transform.nix) and nixpkgs ktx-tools (ktx, toktx, ktxinfo) on PATH: meshopt/Draco geometry compression, KTX2 ETC1S/UASTC textures (gltf-transform finds ktx through its wrapper PATH), WebP and resize via the bundled sharp. No service, no port. REBUILD-class — package set resolved at image composition. Default false when absent.' },
  { id: 'cad', name: 'CAD engine (text-to-cad, pinned and offline)', layer: 'module',
    gate: 'skills.spatial_and_3d.cad', service: 'cad-engine', apply_class: 'rebuild',
    summary: "ADR-2195: text-to-cad's `cad` command (build123d/OpenCASCADE models, STEP/STL/3MF/GLB/DXF, manufacturability checks, drawings, netgen + CalculiX stress studies, KiCad boards, MuJoCo descriptions, Blender renders), pinned to config/cad/wheels.lock.json and run OFFLINE from a baked hash-verified wheelhouse (about 0.9 GB) by the /bin/cad launcher: telemetry and self-update off, setup/update/uninstall/plugin refused. Adds [program:cad-engine] (127.0.0.1:3245), Xvfb for snapshots and /usr/share/fonts. Skills: cad, cad-drawing, cad-fea, cad-robot, cad-pcb, cad-print, cad-render. REBUILD-class. Default false when absent." },
  { id: 'cad-print', name: 'OrcaSlicer for cad-print', layer: 'module',
    gate: 'skills.spatial_and_3d.cad_print', requires: ['skills.spatial_and_3d.cad'], apply_class: 'rebuild',
    summary: "ADR-2195: OrcaSlicer on PATH for the cad-print skill (headless slicing to G-code; no printer is ever contacted). Requires cad. REBUILD-class. Default false when absent." },
  // ADR-2034 — resource topology. The envelope is BOOT-class (the generated
  // compose is re-read on `up`), the resident paths are REBUILD-class (they
  // add supervised programs and binaries to the image).
  { id: 'resources-envelope', name: 'Container envelope (cpus/cpuset/pids/shm/tmpfs)', layer: 'module',
    gate: 'resources.envelope', apply_class: 'boot',
    summary: 'ADR-2034 §3: [resources] projected by flake.nix into the generated docker-compose.yml deploy block; the override carries no limits. Takes effect on compose re-up.' },
  { id: 'mcp-hub', name: 'Shared MCP hub (loopback :9720)', layer: 'module',
    gate: 'resources.mcp_hub.enabled', apply_class: 'rebuild',
    summary: 'ADR-2034 §2: agentbox-mcp hub runs each stateless MCP server once and serves every session over streamable HTTP; the entrypoint projects listed .mcp.json entries to type: http.' },
  { id: 'hook-shim', name: 'Resident hook shim + drain', layer: 'module',
    gate: 'resources.hooks.shim', apply_class: 'rebuild',
    summary: 'ADR-2034 §1: agentbox-hook replaces per-tool-call ruflo CLI boots with a <10 ms spool write; [program:agentbox-hook-drain] folds spools into the events volume.' },
  { id: 'teammate-gc', name: 'Idle teammate reaper', layer: 'module',
    gate: 'resources.session_hygiene.enabled', apply_class: 'rebuild',
    summary: 'ADR-2034: teammate-gc SIGTERMs agent-team teammates whose CPU counter has not advanced for idle_secs (pid-reuse guarded, ADR-2032); reap=false reports only.' },
  { id: 'target-gc', name: 'Idle Cargo target sweeper', layer: 'module',
    gate: 'resources.target_gc.enabled', service: 'target-gc', apply_class: 'rebuild',
    summary: 'ADR-2138: [program:target-gc] removes Cargo target/ directories that carry the Cargo marker, hold no build lock and have been idle for max_age_days; roots, exclude and age come from the baked [resources.target_gc].' },
];

/** Resolve a dotted gate path against the parsed manifest. */
function resolveGate(manifest, gatePath) {
  let cursor = manifest;
  for (const key of gatePath.split('.')) {
    if (cursor == null || typeof cursor !== 'object') return undefined;
    cursor = cursor[key];
  }
  // Section gates resolve through their `enabled` key.
  if (cursor != null && typeof cursor === 'object') {
    return cursor.enabled;
  }
  return cursor;
}

/** Map a gate value to a docBox-style module state word. */
function stateOf(manifest, entry) {
  // Required ancestor gates: every one must be on, or nothing under them runs
  // (e.g. [sidechain].enabled over each [sidechain.<name>] table).
  if (Array.isArray(entry.requires) && entry.requires.some((g) => resolveGate(manifest, g) !== true)) return 'off';
  // A parent gate dominates optional child gates (e.g. sidechain supervision).
  if (entry.gate && resolveGate(manifest, entry.gate) === false) return 'off';
  // Multi-gate entries (e.g. memory_hygiene's three op gates): any-true = on,
  // all-false = off, none present = available.
  if (Array.isArray(entry.gates)) {
    const values = entry.gates.map((g) => resolveGate(manifest, g));
    if (values.some((v) => v === true)) return 'on';
    if (values.some((v) => v === false)) return 'off';
    return 'available';
  }
  if (!entry.gate) return 'on'; // ungated surface/service: present when the image is
  const value = resolveGate(manifest, entry.gate);
  if (value === true) return 'on';
  if (value === false) return 'off';
  // Numeric gates (skill-router-floor: a threshold where 0 means off).
  if (typeof value === 'number') return value > 0 ? 'on' : 'off';
  // Mode-string gates (e.g. linked_data.viewer.mode, vault.tui): any mode other
  // than an explicit off-mode means the surface is active. Both spellings count
  // as off — "none" is the conventional disabled value for a mode string that
  // names a thing rather than a state (vault.tui = "rune" | "none").
  // A capability may name its own off modes (skill-router: "table"); 'off' and
  // 'none' are the conventional ones every mode gate gets for free.
  if (typeof value === 'string') {
    const offModes = new Set(['off', 'none', ...(Array.isArray(entry.off_values) ? entry.off_values : [])]);
    return offModes.has(value) ? 'off' : 'on';
  }
  return 'available'; // gate absent from the manifest — catalogued but unconfigured
}

/**
 * Compose the live system view.
 * @param {object} manifest - parsed agentbox.toml
 * @param {object} [adapters] - resolved adapter registry (slot -> BaseAdapter)
 * @param {object} [health] - live probe records keyed by catalogue id (e.g.
 *   `{ sidechain: <sidechain-health record> }`). A module with a probe carries
 *   it as `health`; the top-level `health` block lists every probed module and
 *   is `ok: false` when any of them is unhealthy. Supervisor RUNNING is never
 *   reported as health on its own (ADR-2103 interim receipt, 2026-10-02).
 */
function buildSystemView(manifest, adapters, health) {
  const core = [
    {
      id: 'manifest', name: 'agentbox.toml manifest', layer: 'core', state: 'core',
      summary: 'The running configuration — feature gates and toolchains; reconciled by the entrypoint every boot.',
    },
    {
      id: 'identity', name: 'Identity + URN minting', layer: 'core', state: 'core',
      summary: 'did:nostr identity and urn:agentbox:* grammar, minted only through lib/uris.js (ADR-013).',
    },
  ];
  const SLOTS = ['beads', 'pods', 'memory', 'events', 'orchestrator'];
  for (const slot of SLOTS) {
    const adapter = adapters ? adapters[slot] : null;
    core.push({
      id: `adapter-${slot}`, name: `Adapter slot: ${slot}`, layer: 'core', state: 'core',
      impl: adapter ? adapter.impl : 'unresolved',
      contract_version: adapter ? adapter.CONTRACT_VERSION : null,
      summary: 'Durable-state slot; every dispatch wrapped by observability → privacy redaction (ADR-2036). JSON-LD encoding is a per-surface gated stage invoked by the owning route, not a dispatch layer; its ordering is enforced by the privacy marker (ADR-012, DDD-004 §L08).',
    });
  }

  // ADR-2028 D5: report the RESOLVED vault so the management API and the doctor
  // can show drift between the manifest and what the running container is
  // actually indexing. `env_*` is what the entrypoint exported into this
  // process; a mismatch with `root`/`pages` means the manifest changed since
  // boot and the container needs a restart to pick it up.
  const vaultSection = manifest && typeof manifest.vault === 'object' ? manifest.vault : null;
  const vaultRoot = vaultSection && typeof vaultSection.root === 'string' ? vaultSection.root : null;
  // Pages sit at the vault root unless the manifest says otherwise (schema
  // default "."; the `pages/` subfolder was Logseq's layout).
  const vaultPagesRel = vaultSection && typeof vaultSection.pages === 'string' ? vaultSection.pages : '.';
  const vault = {
    enabled: Boolean(vaultRoot),
    root: vaultRoot,
    pages: vaultRoot
      ? (vaultPagesRel === '.' ? vaultRoot.replace(/\/+$/, '') : `${vaultRoot.replace(/\/+$/, '')}/${vaultPagesRel}`)
      : null,
    format: (vaultSection && vaultSection.format) || (vaultRoot ? 'obsidian' : null),
    tui: (vaultSection && vaultSection.tui) || (vaultRoot ? 'none' : null),
    // ADR-2028 amendment (2026-09-02): sibling vault roots + transcript store.
    working_root: (vaultSection && typeof vaultSection.working === 'string') ? vaultSection.working : null,
    working_pages: (vaultSection && typeof vaultSection.working === 'string') ? `${vaultSection.working.replace(/\/+$/, '')}/pages` : null,
    transcripts: (vaultSection && typeof vaultSection.transcripts === 'string') ? vaultSection.transcripts : null,
    env_working_pages: process.env.VAULT_WORKING_PAGES || null,
    env_transcripts: process.env.VAULT_TRANSCRIPTS || null,
    env_root: process.env.VAULT_ROOT || null,
    env_pages: process.env.VAULT_PAGES || null,
    drift: Boolean(vaultRoot) && Boolean(process.env.VAULT_ROOT) && process.env.VAULT_ROOT !== vaultRoot,
  };

  const surfaces = [];
  const modules = [];
  for (const entry of CATALOGUE) {
    const view = {
      id: entry.id,
      name: entry.name,
      layer: entry.layer,
      state: stateOf(manifest, entry),
      gate: entry.gate || (Array.isArray(entry.gates) ? entry.gates : null),
      apply_class: entry.apply_class,
      summary: entry.summary,
    };
    if (entry.service) view.service = entry.service;
    if (entry.heavy) view.heavy = true;
    if (health && health[entry.id]) view.health = health[entry.id];
    (entry.layer === 'surface' ? surfaces : modules).push(view);
  }

  const probed = modules.concat(surfaces).filter((m) => m.health);
  const unhealthy = probed.filter((m) => m.health.status !== 'healthy').map((m) => m.id);

  return {
    apply_classes: APPLY_CLASSES,
    core,
    vault,
    health: {
      ok: unhealthy.length === 0,
      probed: probed.map((m) => m.id),
      unhealthy,
    },
    surfaces,
    modules,
    counts: {
      core: core.length,
      surfaces_on: surfaces.filter((s) => s.state === 'on').length,
      surfaces: surfaces.length,
      modules_on: modules.filter((m) => m.state === 'on').length,
      modules: modules.length,
    },
  };
}

module.exports = { APPLY_CLASSES, CATALOGUE, buildSystemView, resolveGate };
