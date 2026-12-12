# Configuration reference

Every key in [`agentbox.toml`](../../agentbox.toml). This is the single source of truth — the Nix flake reads it, the compose generator reads it, the validator enforces it.

## Why this file exists

Instead of editing Dockerfiles, compose YAML, supervisor configs and CLI flags separately, Agentbox puts the entire build-and-runtime surface into one TOML manifest. Change a key, re-validate, rebuild if needed; everything downstream follows. Full product spec: [PRD-001](../archive/prd/PRD-001-capabilities-and-adapters.md).

**What it solves**

- Config drift between the image, the compose file and the runtime env.
- "Which file do I edit to turn off the desktop?" — one answer, always.
- Invalid combinations caught before a 10-minute Nix build (validator error codes `E001`–`E025`).

```mermaid
flowchart TB
    TOML["agentbox.toml<br/>(single manifest)"]
    TOML -->|"read by"| NIX["flake.nix<br/>image composition"]
    TOML -->|"read by"| COMP["compose generator<br/>docker-compose.yml"]
    TOML -->|"read by"| SUP["supervisord generator"]
    TOML -->|"enforced by"| VAL["agentbox-config-validate.js<br/>30 semantic rules"]
    TOML -->|"read at boot by"| API["management-api<br/>adapter resolver"]
    VAL -->|"E001..E031"| ERR["Errors block build"]
    VAL -->|"W021, W030"| WARN["Warnings advise"]
```

After editing, run `agentbox config validate` before `agentbox.sh up`. The validator catches 30 classes of misconfiguration (E001-E031 + W021 + W030, E009 reserved) before `nix build` attempts.

---

## `[core]`

```toml
[core]
orchestration = "ruflo-v3"       # Agent orchestrator. Currently only ruflo-v3 is wired.
vector_db = "ruvector-embedded"  # Local retrieval engine. Currently only ruvector-embedded.
```

## `[mesh]`

```toml
[mesh]
mode = "standalone"              # "standalone" (local fallbacks) | "client" (federate with host mesh)
peer_relays = []                 # Required when mode="client". WebSocket URLs of peer relays.
```

## `[adapters]`

Five slots. Each resolves to one of three implementation classes. An `adapter` is the pluggable-backend pattern from [ADR-005](../archive/adr/ADR-005-pluggable-adapter-architecture.md) — every integration that touches durable state goes through one of these slots, so you can run everything locally, federate with a host mesh, or turn the slot off entirely without changing agent code.

```mermaid
graph LR
    subgraph slots["Five adapter slots"]
        B["beads"]
        P["pods"]
        M["memory"]
        E["events"]
        O["orchestrator"]
    end
    subgraph classes["Implementation classes"]
        L["local-*<br/>self-contained"]
        X["external<br/>federated"]
        OFF["off<br/>disabled"]
    end
    B --- L
    B --- X
    B --- OFF
    P --- L
    P --- X
    P --- OFF
    M --- L
    M --- X
    M --- OFF
    E --- L
    E --- X
    E --- OFF
    O --- L
    O --- X
    O --- OFF
```

```toml
[adapters]
beads        = "local-sqlite"          # local-sqlite | external | off
pods         = "local-solid-rs"        # local-solid-rs | external | off
memory       = "external-pg"           # embedded-ruvector | external-pg | off
events       = "local-jsonl"           # local-jsonl | external | off
orchestrator = "local-process-manager" # local-process-manager | stdio-bridge | off
```

`beads = "local-sqlite"` is the shipped default since [PRD-021](../archive/prd/PRD-021-interaction-surface-consolidation.md) activated the work-ledger slot: every Agent of Empires session boundary maps to a durable beads epic (session create → `createEpic`, task/turn units → `createChild`/`claim`, session end → `close`), exposed over `/v1/beads` and each id minted through `lib/uris.js`. Selecting the beads implementation is resolved at Nix image composition, so a change here is **rebuild-class** (see [`[interaction_plane]`](#interaction_plane) and the rebuild table). Set it back to `off` to disable the ledger and its route.

`pods = "local-solid-rs"` is the only first-party implementation. It runs the
[`solid-pod-rs`](https://github.com/DreamLab-AI/solid-pod-rs) Rust Solid
Protocol 0.11 server described in [ADR-010](../archive/adr/ADR-010-rust-solid-pod-adoption.md).
See [solid-pod.md](solid-pod.md) for the operator guide and
`[integrations.solid_pod_rs]` below for the per-feature knobs. The legacy
`local-jss` Python stub was removed 2026-04-25; old manifests carrying it
fail schema validation with E016 (unknown enum value).

Validator rules:
- **E001**: `"external"` requires `federation.mode = "client"` + `federation.external_url`.
- **E002**: `memory = "external-pg"` requires `[integrations.ruvector_external].conninfo`.
- **E003**: `orchestrator = "stdio-bridge"` must not bind an HTTP port.
- **E033**: `integrations.solid_pod_rs.enable_dpop_cache = true` requires `enable_oidc = true`.

Full adapter contract: [ADR-005](../archive/adr/ADR-005-pluggable-adapter-architecture.md).

## `[gpu]`

```toml
[gpu]
backend = "local-cuda"    # none | ollama-rocm | ollama-cuda | local-cuda
```

| Backend | When to use |
|---|---|
| `none` | CPU-only, or macOS/Windows hosts (Metal can't reach the container) |
| `ollama-rocm` | AMD GPU with ROCm drivers, or Vulkan fallback |
| `ollama-cuda` | NVIDIA GPU with `nvidia-container-toolkit` |
| `local-cuda` | NVIDIA with CUDA toolchain baked into the image (required for `gaussian_splatting`) |

Validator rule **E006**: `gaussian_splatting = true` requires `backend = "local-cuda"`.

## `[privacy_filter]`

Local PII redaction sidecar (openai/privacy-filter, 1.5B MoE, Apache-2.0).
Gated at setup time — only offered when a GPU is detected or the host has
≥ 4 cores and ≥ 6 GB of free memory.

```mermaid
flowchart LR
    REQ["Agent request"] --> PF{"Privacy filter<br/>:9092"}
    PF -->|"strict"| REDACT["Redact PII<br/>(fail-closed: reject on outage)"]
    PF -->|"soft"| SOFT["Redact PII<br/>(fail-open: pass original on outage)"]
    PF -->|"off"| PASS["Pass through"]
    REDACT --> ADAPTER["Adapter slot"]
    SOFT --> ADAPTER
    PASS --> ADAPTER
```

```toml
[privacy_filter]
enabled = true
mode    = "local-cpu"           # off | local-gpu | local-cpu
port    = 9092                  # loopback-only
dtype   = "bf16"                # bf16 | f32 | q4
model   = "openai/privacy-filter"

[privacy_filter.policy]
pods         = "strict"         # strict | soft | off
memory       = "strict"
events       = "soft"
beads        = "soft"
orchestrator = "off"
inbound      = "soft"
outbound     = "soft"

[privacy_filter.entities]
enabled = []                    # empty = all eight classes
```

Validator rules:
- **E022**: `enabled = true` requires `mode ∈ {local-gpu, local-cpu}`.
- **E023**: `mode = "local-gpu"` requires `gpu.backend != "none"`.
- **E024**: `dtype = "q4"` requires `mode = "local-cpu"`.
- **E025**: `port` must not collide with `observability.metrics_port`.

Full routing contract: [ADR-008](../archive/adr/ADR-008-privacy-filter-routing.md).
Novice-friendly walkthrough: [privacy-filter.md](privacy-filter.md).

## `[desktop]`

```toml
[desktop]
enabled = true
stack = "x11-openbox"         # hyprland-wayland | x11-openbox
resolution = "1920x1080"
webgpu = true
```

When enabled, exposes port 5901 for VNC. Browser automation is handled exclusively by the external browsercontainer sidecar — no local chromium/playwright/agent-browser in the image. The `[security.exceptions.desktop]` block must be active (see below).

## `[observability]`

Drives the entire metrics/tracing/logging chain. One manifest key → compose ports → container env → Prometheus/OTLP endpoints.

```toml
[observability]
metrics_port = 9091
otlp_endpoint = ""            # e.g. "http://otel-collector:4317"; empty = tracing disabled
log_level = "info"            # trace | debug | info | warn | error
```

## `[providers.<name>]`

Per-provider gates. Only enabled providers' env vars are required at boot.

```toml
[providers.anthropic]
enabled = true
env_var = "ANTHROPIC_API_KEY"
optional_env_vars = []

[providers.openai]
enabled = true
env_var = "OPENAI_API_KEY"
optional_env_vars = ["OPENAI_BASE_URL"]
```

Supported out of the box: `anthropic`, `openai`, `gemini`, `deepseek`, `perplexity`, `openrouter`, `context7`, `brave`, `github`, `zai`, `ollama`.

Gemini / Antigravity (verified 2026-11-12): create a key in
[Google AI Studio](https://aistudio.google.com/apikey), then add it privately to
`.env` as `GEMINI_API_KEY`. Keep `GOOGLE_API_KEY` and `GOOGLE_GEMINI_API_KEY`
equal to it for other bundled Gemini clients. Never commit or paste the key.
The default `[providers.gemini]` uses `auth_mode = "api_key"`; boot sets
`modelProvider = "gemini"` in the CLI's ephemeral settings for both interactive
and consultant homes, preserving other settings and never writing the key.
Antigravity does not load dotenv itself: Compose must recreate Agentbox to
pick up changed environment values. CLI 1.5.7 and the consultant/session model
`gemini-4-hydrogen` are pinned. Consultants also select the API provider per call
and register Hydrogen through `customModelsConfig`: 1.5.7's built-in model list
does not yet include it. The tested model URI is
`gemini-api://models/gemini-4-hydrogen` with native tool formatting; this version
forwards the URI remainder as the SDK model name, so the full base-URL form
currently shown in Google's settings docs returns 404. Recheck on CLI upgrades.
Under `api_key`, consultants use `--settings` rather than a prior interactive login.
The running manifest sets `auth_mode = "oauth"` (ADR-2214): sign in once with
`agy` (choose Google OAuth, then paste back the code the sign-in page shows).
The token lives on the `agentbox-antigravity-state` volume at `/home/devuser/.gemini`,
so it survives restarts. Boot then removes the API provider projection, and the
consultant passes no key and copies the token into its own home. `GEMINI_API_KEY`
stays set for other Gemini clients. API usage is separate from subscription quota.
See [Google's authentication guide](https://antigravity.google/docs/install?tab=cli)
and [Hydrogen announcement](https://blog.google/innovation-and-ai/models-and-research/gemini-models/introducing-gemini-4-hydrogen/).

The `ollama` provider routes local LLM traffic to the host's ollama endpoint (or an optional sidecar). It is enabled in the default manifest so `OPENAI_BASE_URL` can be pointed at `http://host.docker.internal:11434` without extra config:

```toml
[providers.ollama]
enabled = true
sidecar = false    # set true to bring up an ollama container alongside agentbox
```

Validator rules **E017/E018**: enabled provider's env var must be present and not a placeholder.

Add a new provider: see [providers.md](providers.md).

## `[skills.*]`

Feature flags for the 96-skill catalogue. Only enabled skills contribute to the image.

```toml
[skills.browser]
agent_browser = true    # on by default in the shipped manifest
# All browser automation routes through the external browsercontainer sidecar.
# There is no local chromium/playwright in the image — agent_browser
# dispatches to the sidecar's chrome-devtools-mcp; qe-browser checks use the
# agentic-qe MCP tools. Neither bundles a browser.
# MCP SSE: http://browsercontainer:8931/sse (chrome-devtools-mcp 40+ tools)
# CDP: browsercontainer:9222 | VNC: :5903
# Start: agentbox.sh browsercontainer up
sidecar_mcp_url = "http://browsercontainer:8931/sse"
sidecar_cdp_host = "browsercontainer"
sidecar_cdp_port = 9222

[skills.media]
ffmpeg = true
imagemagick = true
comfyui_builtin = false    # Install ComfyUI inside the container
# [integrations.comfyui_external] — mutually exclusive with comfyui_builtin (E007)

[skills.spatial_and_3d]
blender = true
blender_local = true       # false = sidecar-first: do not bake the in-container Blender binary (ADR-2142)
qgis = true               # MCP proxy to gui-tools-service
qgis_local = false        # omit local QGIS/PyQt/QtWebEngine; absent = true for compatibility
gaussian_splatting = false    # Requires [gpu].backend = "local-cuda" (E006)

[skills.data_science]
pytorch = true
jupyter = true

[skills.docs]
latex = true
mermaid = true
report_builder = true

[skills.ontology]
enabled = true    # vault OWL2 DL ontology skills; visionclaw_api_url set via [skills.ontology]
```

With `mermaid = true`, Agentbox installs `pele-render` (the pinned Pele renderer,
Mermaid 12.1 grammar, in-process, no browser) and an `mmdc` compatibility shim
onto it for existing skills and validators (ADR-2154, superseding ADR-2152).
No Chromium, Puppeteer or sidecar is involved.

## `[toolchains]`

Which agent CLIs are in the image.

```toml
[toolchains]
claude        = true
claude_code   = true
ruflo         = true
claude_flow   = true
agentic_qe    = true
nagual_qe     = true     # Nagual QE test framework
codebase_memory = true
deepsec       = true     # vercel-labs deepsec vulnerability reviewer (ADR-2033); policy in [security.deepsec]
rust          = true
antigravity_cli = true   # Google Antigravity CLI (agy)
codex         = true     # OpenAI Codex Rust CLI
bend          = true     # Bend 2 language toolchain (ADR-2191)
code_server   = true     # Web IDE on port 8080
cuda          = true     # CUDA toolchain (requires [gpu].backend = "local-cuda")
```

Validator rule **E019**: `cuda = true` requires `gpu.backend = "local-cuda"`.

`bend = true` bakes the pinned [Bend 2](https://bend-lang.com) release
(`lib/bend.nix`, ADR-2191). Run `bend guide` before writing Bend code.

| Command | What it needs here |
|---|---|
| `bend file.bend` | nothing more: checks, then runs `main` |
| `bend file.bend -o file` | clang, which the launcher supplies |
| `bend file.bend --verdict` | the BendTT kernel baked into the image; no Lean |
| a `!` (GPU) call | `cuda = true`; otherwise it runs on the CPU |
| an `import` from the hub | network; packages cache in `$WORKSPACE/.bend/lib` |

`bend update` is refused (the version is pinned; bump `lib/bend.nix` and
rebuild) and `bend login` cannot store its token, because the home directory is
read-only. Programs that open a window or play audio need X11 and ALSA
development libraries the image does not carry. The launcher turns off Bend's
daily version check; set `BEND_NO_TELEMETRY=` (empty) to allow it.

`ruflo_console = true` bakes the `/ruflo` cockpit into Claude Code. In the
normal tmux tabs, use `./agentbox.sh shell` to preserve the local terminal's
`TERM` and `COLORTERM` across Docker and attach in UTF-8 mode. Reattach and open a new tab after changing
those capabilities. The console draws animated Unicode/Braille cells with
24-bit colour; it does not require an image protocol. Its memory pane uses
Agentbox's governed sidecar wrapper (ADR-2123), not an upstream local store.

## `[consultants]` and `[consultants.<name>]`

Five named-consultant MCP servers that expose external LLMs as explicit
second opinions (PRD-005 / ADR-011). Full operator guide, calling
conventions, and audit trail: [consultants.md](consultants.md).

```toml
[consultants]
enabled             = true   # master gate (E036)
intelligence_signal = true   # write ADR-043 QualitySignal files for the SONA learning loop

[consultants.zai]
enabled          = true
model            = "glm-5.3"
reasoning_effort = "high"   # NEW field: low | medium | high — deep-thinking depth
home             = "/home/devuser/.zai"
timeout_ms       = 180000
```

`reasoning_effort` plumbs through `agentbox-manifest provision-stacks` to
`AGENTBOX_ZAI_REASONING_EFFORT`, passed as an env var to the `consultant-zai`
MCP, which maps it in `zai/server.js` to Claude Code's `MAX_THINKING_TOKENS`
(`low` = 4096, `medium` = 10000, `high` = 31999). The Z.AI subscription
endpoint (`api.z.ai/api/paas/v4`) then translates that thinking-token
budget into GLM's own `reasoning_effort` parameter. Leave unset to fall back
to the endpoint default. Note: ZCode (`zcode.z.ai`) is Z.AI's own desktop/web
IDE, not a CLI — it is not part of this integration path.

## `[model_routing]` and `[model_routing.routes]`

One per-activity Claude/Codex routing policy, projected at every boot into
agentic-qe's on-disk per-agent overrides ([ADR-041](../archive/adr/ADR-041-model-routing-one-policy-many-projections.md);
requires agentic-qe ≥ 3.13.1, upstream issue #568). Both wizards expose the
gates; the routes render schema-driven in the browser wizard.

```toml
[model_routing]
enabled             = true
primary_host        = "claude"       # which host LEADS (absence severity follows leadership)
aqe_agent_overrides = true           # project routes into .agentic-qe/llm-config.json every boot
dual_run            = false          # EXPERIMENTAL — leave off (ruflo #2766 pins local SQLite)
aqe_llm_provider    = "claude-code"  # AQE_LLM_PROVIDER for unrouted fleet work ($0 subscription)
aqe_fallback_chain  = "claude-code,codex"

[model_routing.routes]
architecture   = "claude:claude-fable-5-1"
implementation = "codex:gpt-6-astra -> claude:claude-fable-5-1"   # optional cross-vendor escalation rung
# … 12 activities total; models are soft defaults — tune freely
```

The written `.agentic-qe/llm-config.json` files are **managed artefacts**
(stamped `_managedBy`): the projector replaces the managed keys
(`agentOverrides`, `defaultProvider`, `fallbackChain`) at every boot and
preserves everything else. Edit the manifest, never the JSON. API keys are
never written to the file (agentic-qe's own loader also strips them).

## `[model_routing.neural]` — the metaharness router console (ADR-2080)

The baked ruflo closure carries `@metaharness/router` (k-NN / kernel-ridge, optional
FastGRNN) but the npm tarball ships none of its artefacts and ruflo's own task
embedder imports a package the closure lacks, so the cost-optimal path never fires
by itself. This gate vendors the pinned artefacts
([`config/model-router/artefacts.json`](../../config/model-router/artefacts.json))
and exposes the router as a dedicated session-plane seed, `router`, whose console embeds
each task offline, picks the cheapest OpenRouter model above the quality bar,
executes it and prints a labelled receipt. **Public, open-source work only** — the
console refuses any other privacy tier and drops to dry-run when `AGENTBOX_EGRESS=0`.

```toml
[model_routing.neural]
enabled                   = true
provider                  = "openrouter"   # or "anthropic" (Claude tiers only)
quality_bar               = 0.50           # 0.25 always-cheapest … 0.70 quality-strict
cost_ceiling_usd_per_mtok = 0              # 0 = off; 5 = cheap+mid only; 20 = no Sonnet/Opus
privacy_tier              = "public"       # the only accepted value
trajectory                = true           # DRACO rows for ruflo's promotion-gate analyser
assets_dir                = "/opt/agentbox/model-router"
```

Apply class **rebuild** for the baked artefacts (boot for the env). Before a rebuild:

```
./agentbox.sh model-router fetch                        # hash-verified fallback dir
./agentbox.sh model-router route "write a jest test for parseUrn" --dry-run
```

Receipts, bandit state and trajectories live in `$WORKSPACE/.agentbox/model-router-state/`.
Details: [`config/model-router/README.md`](../../config/model-router/README.md).

## `[project_tracking]`

Helm-grade project tracking re-expressed on the sovereign substrate — no new
URN kind, no new port, no new adapter slot ([PRD-017](../archive/prd/PRD-017-sovereign-project-tracking.md) / [ADR-035](../archive/adr/ADR-035-project-tracking-telemetry-and-nostr-kind.md) / [DDD-015](../archive/ddd/DDD-015-project-tracking-domain.md)). Every tracked git
repo under `scan_dirs` becomes a `urn:agentbox:thing:<scope>:project-<sha256-12>`;
scans and primers ride the existing events/memory adapter slots.

```toml
[project_tracking]
enabled             = true
scan_dirs           = ["/projects", "/home/devuser/workspace/project"]
scan_interval_hours = 6        # 0 = on-demand only (no scheduler)
github_enrichment   = false    # pulls issues + stars via GITHUB_TOKEN — one external hop
primer_model        = "glm-5.3"
primer_on_scan      = false    # auto-generate AI primers for new projects during a scan
nostr_publish       = true     # publish kind-30841 digests to the operator's did:nostr
metrics             = true     # agentbox_project_* gauges on the port-bound /metrics
```

`enabled = false` makes `/v1/projects` return 503 and disables every scan,
metric, and publish path. `github_enrichment` and primer generation are the
only external hops and are independently gated (a GitHub token and a Z.AI/GLM
key respectively).

## `[interaction_plane]`

ADR-2153 replaces AoE with the owned `agentbox-sessions` daemon. `enabled` gates
both the package set and supervisor and requires a rebuild. The daemon reconciles
`[[interaction_plane.session_seeds]]` from the running manifest; tool/model argv
is governed by `config/session-plane/launch.json`. It listens only on a unix
socket (0660, ab-sessions, SO_PEERCRED ACL). Window 8 runs its interactive picker.

```toml
[interaction_plane]
enabled = true
proxy_auth = "nip98"
proxy_port = 9096

[[interaction_plane.session_seeds]]
slug = "codex"
tool = "codex"
worktree = true

[interaction_plane.coordinator]
slug = "tab0"
target = "agentbox:0"
```

Sessions bind a did:nostr, session URN, beads epic and scoped memory namespace
through management-api. Worktree sessions live under ~/workspace/wt/aoe-<slug>;
the legacy path prefix is retained. Only abs_<slug> sessions with the ownership
marker are reconciled, and dirty worktrees prevent recreation. Provider profiles
are provisioned by scripts/session-provision.mjs. OpenRouter and Z.AI use isolated
Claude profiles with hard-fail redirect wrappers. Codex, antigravity, deepseek,
loom-raw and the public-only router complete the roster.

The proxy keeps explicitly named operator routes. There is no default upstream,
no :9095 listener, and no web session board. The legacy aoe-profiles volume stays
mounted unused for recovery and unchanged-mount activation.

## `[integrations.<name>]`

Optional external endpoints for federated deployments.

```toml
[integrations.ruvector_external]
enabled  = true
conninfo = "postgresql://ruvector@ruvector-postgres:5432/ruvector"   # no password: it lives only in the 0600 file RUVECTOR_PG_PASSWORD_FILE

# PRD-018 / ADR-036 D6 — retrieval upgrades. All six are TRUE in the shipped
# manifest (rolled out 2026-07-05). A manifest with all six false is
# byte-identical to the pre-PRD-018 product: pure `<=>` vector search, no
# typed metadata, no learning, no ops.
hybrid_search      = true   # memory_hybrid_search: fuses vector score + PG full-text
typed_metadata     = true   # honour importance/tags/memory_type/ttl on memory_store
evidence_refs      = false  # ADR-2201: evidence references on memory_store, resolved at write time
read_counts        = false  # ADR-2201: count reads in the memory_reads side table
metadata_gin       = true   # GIN index on metadata jsonb for tag @> retrieval
health_tool        = true   # memory_health read-only diagnostics
episodic_ttl_sweep = true   # honour TTL, sweep expired episodic entries
memory_orient      = true   # memory_orient OODA cold-start bundle
# ADR-2082 — swarm/agent/task/coordination tools behind mcp__claude-flow__*
orchestration_proxy = true                               # one filtered `ruflo mcp start` child per session
orchestration_tools = "swarm,agent,task,coordination"    # CLAUDE_FLOW_MCP_TOOLS categories/names (ruflo #2726)

[integrations.comfyui_external]
enabled = false
url = "http://comfyui:8188"
ws_url = "ws://comfyui:8188/ws"
```

Each retrieval gate mirrors into the `RUVECTOR_*` env of the governed
`ruvector-mcp.cjs` server — the legacy 20 tools plus `memory_hybrid_search`,
`memory_orient`, `memory_health`, and `memory_sweep_episodic` (24 total).

`orchestration_proxy` (ADR-2082) makes the same server forward `swarm_init`,
`agent_spawn`, `task_*`, `coordination_*` (and any other category you name in
`orchestration_tools`) to a single `ruflo mcp start` child per Claude session,
so the `mcp__claude-flow__*` names the agent templates use resolve to real
implementations. `memory_*`, `agentdb_*`, `embeddings_*` and `hooks_*` are never
forwarded, whatever the filter says. If ruflo is missing the server falls back to
its honest `unimplemented` stubs; memory is unaffected. Each extra category costs
schema tokens in every session (~185 per tool), so widen it deliberately. Gate off
⇒ the 26-tool list above, byte-identical. Apply class: boot.
See [PRD-018](../archive/prd/PRD-018-ruvector-native-memory-and-learning.md)
/ [ADR-036](../archive/adr/ADR-036-ruvector-capability-adoption-and-learning-loop.md).

## `[memory_learning]`

The trajectory-recording learning loop (PRD-018 Phase 1-2 / ADR-036 D1/D3).
The agentbox-owned hook (`config/hooks/trajectory-recorder.cjs`) records real
`(state, action, outcome, duration)` tuples on `PreToolUse`/`PostToolUse(Bash)`/
`SubagentStop`; effectiveness is aggregated (Wilson lower-bound + recency
decay) onto the existing memory slot — no new adapter slot, no new table.

```toml
[memory_learning]
enabled                = true    # master gate for the learning loop
record_trajectories    = true    # producer: hook writes trajectories/trajectory_steps
aggregate_min_samples  = 20      # Wilson-bound sample floor before an aggregate influences retrieval
recency_half_life_days = 14      # recency half-life for aggregation and the hybrid recency term
feed_retrieval         = false   # consumer: effectiveness aggregates re-rank memory_search
feed_routing           = false   # consumer: aggregates surface as advisory [INTELLIGENCE] hints
sona_enabled           = false   # ADOPT-LATER, reserved
relevance_feedback     = false   # ADOPT-LATER, reserved
```

The producer (`record_trajectories`) is live in the shipped manifest; the two
consumers (`feed_retrieval`, `feed_routing`) stay off until the trajectory
corpus clears `aggregate_min_samples` — enabling a consumer ahead of its
producer is validator rule **W066**.

## `[memory_hygiene]`

One-shot data-hygiene operations against the ruvector-postgres store
(PRD-018 Phase 2 / ADR-036 D5), run via `./agentbox.sh ruvector <op>` (see
[agentbox-cli.md](agentbox-cli.md)). Every op is dry-run unless its flag here
is `true` **and** you pass `--yes`; an absent block or a `false` flag is
fail-closed.

```toml
[memory_hygiene]
allow_namespace_repair   = false  # non-dry-run repair-namespaces
allow_embedding_backfill = false  # non-dry-run backfill-embeddings
allow_legacy_archival    = false  # non-dry-run archive-legacy
```

All three flags read `false` in the shipped manifest — not because the ops
are still pending, but because they already ran (2026-07-05) and were reset
to fail-closed afterwards: 178,238 rows un-swapped (`repair-namespaces`), 36
NULL-embedding rows backfilled via Xinference `bge-small-en-v1.5`
(`backfill-embeddings`), and 2,014,173 frozen legacy rows archived then
deleted (`archive-legacy`). Recovery archives from that run live under
`backups/ruvector-sidecar/`.

## `[linked_data]` and `[linked_data.viewer]`

Eleven JSON-LD federation surfaces ([PRD-006](../archive/prd/PRD-006-linked-data-interfaces.md) / [ADR-012](../archive/adr/ADR-012-jsonld-federation-grammar.md)) plus an optional JSON-LD-aware
browser at `/lo/*` (S12). Full walkthrough: [linked-data.md](linked-data.md)
(surfaces) and [browser.md](browser.md) (viewer).

```toml
[linked_data]
enabled = true   # master gate for all eleven surfaces

[linked_data.viewer]
mode        = "local-linkedobjects"   # off | local-linkedobjects | external
expose_port = true                    # reach /lo/* from outside the host
```

The shipped manifest enables both the surfaces and the viewer by default; a
from-scratch manifest that omits these keys falls back to `enabled = false`
/ `mode = "off"` (viewer code-default is off). Full field list:
[browser.md](browser.md#configuration-reference).

## `[sovereign_mesh]`

Nostr identity + Solid pod + pure-Nostr mobile agent bridge.

The phone↔agent path is pure Nostr (it replaced the retired Telegram/CTM
mirror). An Android Nostr client (Amethyst + Amber signer) talks to the
embedded relay; the phone holds its OWN key plus a NIP-26 delegation signed
by `[sovereign_mesh.operator]`, so no private key is ever shipped to the
device. Inbound NIP-59 gift wraps (kind 1059) are unwrapped by the Rust
bridge (`services/nostr-pod-bridge`) and persisted to the pod inbox. The
durable record of a conversation is a kind-30840 session-summary event
dual-written to the relay and the pod — not a chat transcript.

```mermaid
flowchart TB
    subgraph agentbox["Agentbox"]
        ID["Nostr identity<br/>(npub/nsec)"]
        RELAY["Embedded relay<br/>:7777"]
        BRIDGE["nostr-pod-bridge"]
        POD["solid-pod-rs<br/>:8484"]
    end
    PHONE["Android<br/>(Amethyst + Amber)"] -->|"NIP-59 gift wrap (1059)"| RELAY
    EXT["External agents<br/>/ humans"] -->|"NIP-98 signed events"| RELAY
    RELAY -->|"accepted events"| BRIDGE
    BRIDGE -->|"persist to inbox"| POD
    BRIDGE -->|"kind-30840 summary"| POD
    ID -->|"signs outbound"| RELAY
    RELAY -->|"fanout"| EXT
```

```toml
[sovereign_mesh]
enabled = true
solid_pod = true
nostr_bridge = true
https_bridge = true
publish_agent_events = true
```

See [sovereign-mesh (developer)](../developer/sovereign-mesh.md) for internals.

### `[sovereign_mesh.relay]`

Embedded Nostr relay for external-agent messaging. Gives external humans
and agents a signed, audited path to internal agents; every accepted
event is persisted to the pod mailbox. Specified by
[PRD-004](../archive/prd/PRD-004-external-agent-messaging.md) /
[ADR-009](../archive/adr/ADR-009-embedded-nostr-relay.md) /
[DDD-003](../archive/ddd/DDD-003-sovereign-messaging-domain.md).

```toml
[sovereign_mesh.relay]
enabled          = true
implementation   = "nostr-rs-relay"   # nostr-rs-relay | rnostr | external | off
port             = 7777
bind             = "127.0.0.1"
expose           = false
data_dir         = "/var/lib/nostr-relay"
ingress_policy   = "allowlist"        # allowlist | signed-only | open
allowed_pubkeys  = []
allowed_kinds    = [1, 1059, 30078, 27235, 31400, 31401, 31402, 31403, 31404, 31405, 38000, 38100, 38200, 38201, 38300, 38301, 38302, 38303, 38304, 38305]
pod_bridge       = true
external_fanout  = "bidirectional"    # bidirectional | publish-only | subscribe-only | off
max_event_bytes  = 131072
messages_per_sec = 5
retention_days   = 30
allow_nip04      = false
info_description = "Agentbox sovereign relay"
info_contact     = ""
```

Validator rules:
- **E026**: `enabled=true` requires `sovereign_mesh.enabled` or `sovereign_mesh.solid_pod`.
- **E027**: `implementation="external"` requires `mesh.mode="client"` + `mesh.peer_relays`.
- **E028**: `port` must not collide with RESERVED_PORTS or other services.
- **E029**: `bind="0.0.0.0"` + `expose=false` is a wiring error.
- **W030**: `ingress_policy="open"` is a warning (relay accepts writes from anyone).
- **E031**: `allow_nip04=true` — legacy DMs leak metadata; prefer NIP-17.

When `enabled=true`, also add:

```toml
[security.exceptions.nostr-relay]
writable_volumes = ["nostr-relay-data:/var/lib/nostr-relay"]
reason = "nostr-rs-relay SQLite journal and WAL require a writable durable path"
```

Novice-friendly walkthrough: [nostr-relay.md](nostr-relay.md).

### Sovereign mesh & mirror — environment variables

Some sovereign-mesh behaviour is wired through environment variables (set in
`.env`) rather than `agentbox.toml`. Defaults are baked at build time; override
only when needed. See `.env.example` for the same names with safe defaults.

| Variable | Description |
|----------|-------------|
| `AGENTBOX_LIVE_MIRROR` | `0` disables the per-turn Nostr live mirror (`config/hooks/nostr-live-mirror.cjs`). |
| `AGENTBOX_MIRROR_CHILD` | `0` falls back to operator self-DM; otherwise a derived child key is used. |
| `AGENTBOX_MIRROR_KEY_TAG` | HMAC tag for child-key derivation; bump to rotate the mirror identity. |
| `AGENTBOX_MIRROR_RECIPIENT_PUBKEY` | Hex pubkey receiving the per-turn live-mirror DMs. Unset = silent no-op. |
| `AGENTBOX_BRIDGE_RECIPIENT_PUBKEY` | Hex pubkey receiving the SessionEnd digest (pod bridge). |
| `AGENTBOX_PUBKEY` | Operator hex pubkey; fallback mirror recipient when set. |
| `AGENTBOX_ADMIN_PUBKEY` | Operator/admin hex pubkey for relay and bridge auth. |
| `AGENTBOX_ALLOWED_PUBKEYS` | Comma-separated hex pubkeys allowed to write to the embedded relay. |
| `AGENTBOX_RELAY_BIND` | `address:port` the embedded nostr-rs-relay binds to (default `127.0.0.1:7777`). |
| `NOSTR_MIRROR_RELAY` | Mirror relay WebSocket URL (override for testing). |
| `BC20_URN_MAPPING_PATH` | Path to the durable BC20 `UrnMapping` store. |
| `MANAGEMENT_API_URL` | Base URL agent runners use to reach management-api (default `http://127.0.0.1:9090`). |

## `[networking]`

```toml
[networking]
tailscale     = true    # VPN tunnel enabled; see security note in agentbox.toml
hostname      = "agentbox"
host_gateway  = false   # gate for the host.docker.internal alias
```

### `[networking].tailscale`

Currently `true` in the default manifest. Enabling it adds the `[security.exceptions.tailscale]` block (`NET_ADMIN` cap) and triggers the W021 audit gate. The SECURITY WARNING in `agentbox.toml` applies: Tailscale bypasses the did:nostr identity boundary. For production deployments that need stricter isolation, prefer the did:nostr + NIP-98 auth path and set `tailscale = false`.

### `[networking].host_gateway`

Default `false` (commit `2341480c`). When `true`, the generated compose adds:

```yaml
extra_hosts:
  - "host.docker.internal:host-gateway"
```

This alias lets the container reach services running on the Docker host by name. It is required when pointing `OPENAI_BASE_URL` at a host-side ollama instance (`http://host.docker.internal:11434/v1`). When `false`, `OPENAI_BASE_URL` should point at a Docker-network-resolvable name instead (`http://ollama:11434/v1` if the ollama sidecar is enabled).

Air-gapped and hardened deployments should keep this `false` — the alias punches a named route from the container network to the host network stack.

## `[sovereign_mesh.operator]` — identity configuration

The operator pubkey belongs in per-deployment configuration, not in the shared `agentbox.toml`. Move it to `.env` or `agentbox.local.toml` (which the flake overlay picks up if present):

```toml
# agentbox.local.toml — per-deployment, not committed
[sovereign_mesh.operator]
pubkey_hex = "your-64-char-hex-pubkey"
```

Or pass it as an env var:

```sh
AGENTBOX_NPUB=npub1...   # bech32 form; the entrypoint converts to hex
```

Leaving `pubkey_hex` in a checked-in `agentbox.toml` ties the repo to a specific operator identity. Anyone forking and running gets the same allowlisted pubkey, which allowlists the fork operator's generated signing key against the original identity. The private key must never appear in the manifest — pass it via `AGENTBOX_PRIVKEY_HEX` env var or use NIP-07/NIP-46 remote signing.

## CPU and memory limits

Resource limits belong in `.env`, not hardcoded in `docker-compose.override.yml`. Add to `.env`:

```sh
AGENTBOX_CPU_LIMIT=4      # compose deploy.resources.limits.cpus
AGENTBOX_MEM_LIMIT=8G     # compose deploy.resources.limits.memory
AGENTBOX_CPU_RESERVE=1    # compose deploy.resources.reservations.cpus
AGENTBOX_MEM_RESERVE=2G   # compose deploy.resources.reservations.memory
```

Reference these from `docker-compose.override.yml`:

```yaml
services:
  agentbox:
    deploy:
      resources:
        limits:
          cpus: '${AGENTBOX_CPU_LIMIT:-4}'
          memory: '${AGENTBOX_MEM_LIMIT:-8G}'
        reservations:
          cpus: '${AGENTBOX_CPU_RESERVE:-1}'
          memory: '${AGENTBOX_MEM_RESERVE:-2G}'
```

See `.env.example` in the repo root for all tunable vars with safe defaults.

## `agentbox.sh` subcommands

### `migrate-workspace`

One-shot migration from the legacy `multi-agent-docker_workspace` external volume to an agentbox-owned named volume. Run this before decommissioning MAD:

```sh
./agentbox.sh migrate-workspace                     # interactive
./agentbox.sh migrate-workspace --force             # skip confirmation
./agentbox.sh migrate-workspace --source multi-agent-docker_workspace --target agentbox-workspace
```

What it does:
1. Verifies the source volume exists.
2. Creates the target volume.
3. Stops the agentbox container (so the source isn't mid-write).
4. Rsyncs all content incrementally using `instrumentisto/rsync-ssh:alpine`.
5. Patches `docker-compose.override.yml` to reference the new volume and renames the `mad-workspace` alias to `agentbox-workspace`.
6. Prints next steps (diff, restart, verify, then `docker volume rm` the old volume once confirmed).

### `preflight`

Validates the local environment before `up`. Catches W021 gate failures, missing host bind paths, and compose merge errors:

```sh
./agentbox.sh preflight
```

Checks performed:
- `docker compose config` succeeds (compose merges cleanly).
- `nix build .#compose --no-link` succeeds (W021 audit gate satisfied).
- Host bind target paths exist (`~/.claude/.credentials.json`, `~/.config/claude`,
  configured project path).
- External volumes are present on the Docker daemon; a missing
  `agentbox-claude-home` fails preflight with the command that creates it.

Run `preflight` before `up` whenever you change `agentbox.toml`, the override file, or `.env`.

## `[security]` and `[security.exceptions.<feature>]`

Hardening baseline is applied unconditionally. Feature-specific privilege expansions are manifest-declared.

### `[security].role_isolation` — role service accounts (ADR-2122)

```toml
[security]
role_isolation = false   # rebuild-class (devuser's sudo drop is baked); keep off until the rehearsal passes
```

On, the boot does the following:

- It keeps `/run/secrets` root-owned and copies each role's secrets into
  `/run/secrets/<role>/` (directory `0500`, files `0400`, owned by the role).
- It writes the 11 ROLE-class variables to files and unsets them from PID 1. The
  classes are in `config/custody/env-classes.json`; `TAILSCALE_AUTHKEY` goes to
  root only.
- It renders `identity.env` with public values only.
- It execs `/etc/supervisord.roles.conf`. In that config `nostr-relay` and
  `serve-identity` (the identity port) run as `ab-identity`, and `nostr-gateway`,
  `nip98-proxy` and the sidestr producers and faucets run as their own roles.
- devuser's Docker CLI moves to the GET-only `/run/docker-ro.sock`, so
  `docker exec` from inside the container stops working.

The roles, uids and secret mapping live in `config/role-accounts.json`. Off, the
boot is today's. Problems are logged with `ROLE-ISOLATION-` markers and recorded
in `/run/secrets/role-isolation.state`. None of them stops the boot.

The flag is rebuild-class: devuser's sudo route is removed at build time from the
build-time flag, so turning it on needs `./agentbox.sh rebuild` with the flag set. A
restart alone applies the secrets, scrub and supervisor pick but leaves
`degraded:devuser-sudo`. Several pieces are not on the branch yet (at-rest
custody, the W3b consumer cutover, the producer state move), so with the flag on
some programs fail closed. Follow
[Turning on role_isolation](../developer/role-isolation-runbook.md), and keep the
flag off until its rehearsal passes.

### VisionCraft and Agentic QE (ADR-2165)

VisionCraft is the portable quality method and evidence CLI. The separately
pinned upstream `agentic-qe` package supplies direct `aqe mcp` tools when
`[toolchains].agentic_qe = true`. Boot registers these in both Claude and Codex,
repairs stale commands, and removes them when disabled or unavailable. Jev routes
quality work to the VisionCraft skill, whose AQE guidance selects the appropriate
direct tool; Ruflo remains coordination rather than a substitute executor.

This adoption uses ephemeral AQE task state, disables periodic workers and clears
AQE embedder endpoint/token settings. The image omits its optional transformer
package. Upstream learning logic still runs; the in-memory flag alone does not
turn that off. Durable lessons use Agentbox's governed memory MCP. Boot does not
run `aqe init` or install a separate template fleet. The source flag takes effect
only after the requested image rebuild and subsequent MCP session reload.

### `[security.deepsec]` — the VisionCraft Security gate (ADR-2033)

Runtime policy for `scripts/visioncraft-deepsec-gate.sh`. The host Rust command
`agentbox-manifest deepsec-gate` projects this table and environment overrides,
then replaces itself with `visioncraft deepsec`. The pinned portable CLI owns
execution, bounded output and receipt validation; Deepsec is baked separately
by `[toolchains].deepsec = true`.

```toml
[security.deepsec]
enabled = true
agent = "claude"          # claude | codex | pi (pi only with model_auth = "custom")
model_auth = "local"      # local = the logged-in claude/codex CLI, no key | direct | custom
model = ""                # empty = deepsec's default for the agent
thinking_level = "high"   # minimal | low | medium | high | xhigh
fail_on = "HIGH"          # CRITICAL | HIGH | MEDIUM | HIGH_BUG | BUG | LOW
max_duration = "45m"      # positive decimal/integer s/m/h/d; one total deadline
max_output_bytes = 16777216 # subprocess output cap; overflow is inconclusive
batch_size = 5
concurrency = 2
ai_provider = ""          # direct: anthropic | openai; custom: label
ai_api_key_env = ""       # NAME of the env var holding a key — never the key
ai_base_url = ""          # custom: OpenAI-compatible base URL (e.g. the Loom, http://loom:8080/v1)
```

Validator: `E070` enabled without `[toolchains].deepsec`; `E071` route/toolchain pairing
(`local`+`claude` needs `claude_code`, `local`+`codex` needs `codex`, `direct` needs
`ai_provider` and `ai_api_key_env`, `custom` needs `pi`, `ai_api_key_env`, `ai_base_url`);
`E072` a credential value in `ai_api_key_env`; `W070` baked but not enabled. Any key can be
overridden per run with `DEEPSEC_GATE_<KEY>`. Exit `78` from the gate means SKIPPED, not
passed. Apply-class: `[toolchains].deepsec` is rebuild; `[security.deepsec]` is read live.

An explicitly configured `AGENTBOX_CONFIG` must exist and parse. A typo, unreadable
file or invalid typed override refuses the run with exit 78. Only an absent default
`/etc/agentbox.toml` permits generic defaults. The host adapter reserves
`--policy-json`; ordinary explicit gate flags override the projected policy.
Credential values stay in the inherited environment, while policy JSON carries
credential names. The adapter forwards argv and stdin literally, including
`--files-from -`, without shell evaluation or temporary policy files.

VisionCraft's deterministic tools and portable skill are always baked beside
Sealmap. `config/visioncraft-source.json` pins one upstream release for the binary,
skill and lockfile. Run `agentbox-manifest visioncraft-source-check --root .` in
the checkout (or `--root /opt/agentbox` after rebuilding) to verify the snapshot.
Changes to the portable method belong upstream; a local edited copy fails CI and
the image build. A source merge does not update an already running image.

### Supervisord user model (commit `2341480c`)

Supervisord runs as PID 1 root. Long-running supervised services drop to `devuser` (uid 1000) via per-program `user=devuser` directives. Root is needed at boot only for: tmpfs dir creation, SETUID/SETGID capability use for supervisord privilege drop (ADR-027 amendment), TLS cert generation, and `chown -R 1000:1000` on runtime directories. After those one-shot operations complete, no agent-facing process runs as root.

The `user: "1000:1000"` compose field is absent from the generated service block. `no-new-privileges:true` remains the baseline security option.

### `[security].audit_acknowledged` — W021 gate

When any active exception widens the attack surface beyond the baseline (non-empty `cap_add`, raw `devices`, or `seccomp=unconfined`), the flake compose generator fails closed at `nix build .#compose` time unless you set:

```toml
[security]
audit_acknowledged = true
```

Review the residual attack surface before setting this to `true`. The current default manifest has NET_ADMIN (Tailscale userspace tun) as the widening cap. The former SYS_ADMIN (Chromium sandbox) was removed when the playwright exception was dropped. The `agentbox.sh preflight` command checks the W021 gate before `up`:

```sh
./agentbox.sh preflight   # validates W021, override paths, compose merge
```

### Chromium sandbox

The `[security.exceptions.playwright]` block has been removed from the manifest. There is no local Chromium/Playwright in the image — the NNP exception is no longer needed. Browser automation runs in the external `browsercontainer` sidecar which manages its own sandbox. See `agentbox.sh browsercontainer up` and `agentbox/CLAUDE.md §Browser Container`.

### Override surface contract

The base compose (`docker-compose.yml`) owns: image, ports, healthcheck, `security_opt`, `cap_drop`, `cap_add`, `read_only`, `tmpfs`, base volumes, base environment, `depends_on`. Do not duplicate these in `docker-compose.override.yml`.

The override owns: `env_file`, supplementary env vars (API keys, host-specific endpoints), bind mounts to host paths, network attachments, deploy resource limits, `shm_size`. Use the override for per-deployment customisation:

```yaml
# docker-compose.override.yml — operator-owned, not committed to the product repo
services:
  agentbox:
    env_file: .env
    environment:
      - ANTHROPIC_API_KEY=${ANTHROPIC_API_KEY}
      - COMFYUI_API_ENDPOINT=http://comfyui:8188
    volumes:
      - agentbox-claude-home:/home/devuser/.claude
      - ${HOME}/.claude:/var/lib/agentbox/host-claude:rw
    deploy:
      resources:
        limits:
          cpus: '${AGENTBOX_CPU_LIMIT:-4}'
          memory: '${AGENTBOX_MEM_LIMIT:-8G}'
    networks:
      - visionclaw_network
```

### `~/.claude` — container-owned volume, credential-only host bind (ADR-2118)

`~/.claude` inside the container is the `agentbox-claude-home` named volume: history, sessions, plugins and the settings the entrypoint projects. Nothing in it is read from the host. Create and seed it once with `./agentbox.sh migrate-claude-home`, which copies live state from the host's `~/.claude`, leaves out what the container now owns (`CLAUDE.md`, projected from `config/instructions/`) and debris (settings and `.claude.json` backups), rewrites host paths in the plugin registry, and never modifies the host directory. Host-side Claude Code keeps its own `~/.claude`, including its own `CLAUDE.md`.

The host's `~/.claude` is still bound, at `/var/lib/agentbox/host-claude`, for one reason: Claude Code's OAuth refresh tokens rotate, so a refresh on one side invalidates the other's token unless both copies converge. The supervised `claude-cred-sync` program (`agentbox-manifest cred-sync`) polls both `.credentials.json` files and merges them per token record, keeping the later `expiresAt`, so a Claude refresh on one side and an MCP login on the other both survive. It exits and stays stopped when the bind is absent.

Residual attack surface: the bind is writable, so a compromised in-container tool could still modify the host's `.claude` (for example its hooks) and re-enter the host on the next host-side session. What changed is that the container no longer depends on anything in that tree except the credential file, so the bind could be narrowed further (a dedicated host credential directory) without breaking agentbox.

### Codex login

All Agentbox tabs share the login in `agentbox-codex-home`. The host login
stays separate. A bind mount on `auth.json` pins the old file after a host
refresh and blocks atomic replacement inside Docker. Treat volume backups
as secrets because they now include credentials.

For an existing file bind, save active work and recreate only Agentbox using
the [mount migration procedure](../adr/ADR-2147-retain-codex-session-state.md#existing-container-migration)
with the updated image and override. Skip the tmpfs archive steps if you
already have the named volume. Restarting the same container keeps its mounts.
The updated entrypoint clears the empty root-owned file Docker can leave
behind. If reusing an older image, after recreation run this once as
`devuser` inside Agentbox to clear only that placeholder.

```sh
find "$HOME/.codex/auth.json" -maxdepth 0 -type f -uid 0 -empty -delete
```

Sign in once as `devuser` inside Agentbox and check the interactive CLI too.

```sh
codex login --device-auth
codex login status
codex
```

```toml
[security]
# baseline is implicit: supervisord root PID 1, per-program user=devuser,
# read_only true, cap_drop [ALL],
# tmpfs [/tmp, /run, /var/run, /var/log, /var/log/supervisor],
# security_opt [no-new-privileges:true, seccomp=./config/seccomp-agentbox.json].

# W021 gate: set to true after reviewing residual surface (see above).
audit_acknowledged = true

[security.exceptions.desktop]
tmpfs = ["/tmp/.X11-unix", "/run/user/1000"]

[security.exceptions.gpu-rocm]
devices = ["/dev/kfd", "/dev/dri"]

[security.exceptions.gpu-cuda]
runtime = "nvidia"
device_requests = [{driver = "nvidia", count = -1, capabilities = [["gpu"]]}]

[security.exceptions.gaussian-splatting]
inherits = ["gpu-cuda"]

# [security.exceptions.playwright] removed — no local chromium in image.
# Browser sandbox runs in the external browsercontainer sidecar.

[security.exceptions.code-server]
writable_volumes = ["codeserver-config:/home/devuser/.local/share/code-server"]

[security.exceptions.nostr-relay]
writable_volumes = ["nostr-relay-data:/var/lib/nostr-relay"]
```

Validator rules **E020/W021**:
- E020: exception declared but feature not enabled → error.
- W021: exception widens attack surface (cap_add / devices / seccomp=unconfined) but `audit_acknowledged` is missing → flake build fails closed.

Full hardening spec: [ADR-007](../archive/adr/ADR-007-runtime-contract-and-container-hardening.md).

---

## Live validation

```sh
agentbox config validate           # full pass
agentbox config validate --quiet   # exit-code only, suitable for pre-commit
```

The validator runs in three places:
1. The setup wizard (`scripts/start-agentbox.sh`) — browser UI or legacy TUI.
2. `flake.nix` at build-time (`builtins.fromTOML` + assertions).
3. CI (`.github/workflows/contract-tests.yml`) on every PR.

## What changes require a rebuild?

| Change | Rebuild needed? |
|---|---|
| `[adapters]` slot swap | Yes for `beads` (implementation resolved at image composition); other slots re-resolve on container restart |
| `[memory].admin_access_mode` change | Yes — baked into `MEMORY_ADMIN_ACCESS_MODE` at build time |
| `[interaction_plane].enabled` flip | Yes — adds/removes the session-plane binary and supervisor together (ADR-2153) |
| `[observability]` tweak | No — env vars re-read on restart |
| `[providers.*]` add/enable | No — boot-time env check only |
| Adding/removing a `[skills.*]` or `[toolchains]` | Yes — image contents change |
| `[gpu].backend` change | Yes — device mounts and packages change |
| `[security.exceptions]` change | Yes — compose output changes |
| `[privacy_filter]` enable/disable | Yes — adds the sidecar python env + supervisor block |
| `[privacy_filter.policy.*]` tweak | No — middleware re-reads env on restart |

When in doubt: `./agentbox.sh rebuild`.

## tmpfs Mounts

The container runs with `read_only: true` on its root filesystem. All paths that require writes at runtime are provided as in-memory tmpfs mounts. The compose generator derives the complete list from `flake.nix` — it is the authoritative source; do not add tmpfs entries manually to `docker-compose.override.yml`.

### Baseline mounts (always present)

| Path | Size | Purpose |
|---|---|---|
| `/tmp` | 256 MB | General-purpose temp space |
| `/run` | 64 MB | Runtime PID files and Unix sockets |
| `/var/run` | 16 MB | Legacy runtime alias |
| `/var/log` | 128 MB | Supervisord and service log files |
| `/var/log/supervisor` | 64 MB | Supervisord program logs |
| `/var/lib/https-bridge` | 8 MB | Ephemeral self-signed TLS certs (regenerated at boot) |
| `/home/devuser/.cache` | 256 MB | XDG cache — starship, npm, pip, HuggingFace, etc. |
| `/home/devuser/.local` | 128 MB | XDG data home — zoxide, fzf, atuin, pipx, npm globals |
| `/home/devuser/.config` | 64 MB | XDG config home — git, gh, kube, and other CLI config |
| `/home/devuser/.claude-flow` | 64 MB | Claude Flow / Ruflo plugin config (regenerated at boot) |
| `/home/devuser/.antigravity` | 256 MB | Antigravity CLI model cache and session state |
| `/var/cache` | 512 MB | Ruflo plugin git sparse-clone cache |
| `/usr/local/bin` | 8 MB | Writable, exec-allowed bin for runtime-provisioned wrappers/MCP shims — no setuid binaries |
| `/app/mcp-logs` | 100 MB | MCP server log output |

**Total baseline: ~2.43 GB.**

### Feature-exception mounts

Feature exceptions declared under `[security.exceptions.*]` in `agentbox.toml` can contribute additional tmpfs paths. For example, `[security.exceptions.desktop]` adds `/tmp/.X11-unix` and `/run/user/1000` for the VNC desktop. The compose generator merges and deduplicates all paths before writing the final `tmpfs:` block.

Persistent state (RuVector, Solid pod storage, sovereign identities, code-server config) uses named Docker volumes, not tmpfs, so it survives container restarts.
