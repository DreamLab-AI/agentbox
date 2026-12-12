# Quick Start

Existing installation with work in progress? `./agentbox.sh prepare` builds and
imports a candidate without interruption. `./agentbox.sh activate` is the
separate, disruptive replacement step. Neither updates sidecars or prunes data.
See [incremental builds](../developer/incremental-builds.md); first-time stack
provisioning still uses the `up` workflow below.

QGIS access stays available through the GUI sidecar with `qgis_local = false`;
the default image omits local QGIS and OrcaSlicer. PDF visual comparison routes
through the browser skill instead of `diff-pdf`. See [configuration](configuration.md).

New to headless agent runtimes? Start with the [glossary](glossary.md) first.

This guide reflects the current Agentbox runtime.

With the standard override, first run `./agentbox.sh migrate-claude-home` and `./agentbox.sh preflight` before starting or rebuilding. This seeds the required external Claude-home volume without deleting host state. Edit instruction sources in `config/instructions/`, not generated runtime files; see [configuration](configuration.md) (ADR-2118).

## Why this exists

Agentbox is a self-contained Linux container that runs coding agents (Claude Code, Ruflo, Antigravity, Codex and friends) behind a single management API. Think of it as a shared workstation for agents: one image carries the CLIs, skills, MCP servers and durable-state adapters, and you drive it from your laptop, a remote VM, or a cloud provider. Compared to running agents directly on your machine, Agentbox keeps keys, state, skill trees and model endpoints behind one switchable configuration file.

```mermaid
graph TB
    subgraph host["Your host machine"]
        Laptop["Laptop / VM / Cloud"]
    end
    subgraph agentbox["Agentbox container"]
        API["Management API :9090"]
        subgraph agents["Agent CLIs"]
            CC[Claude Code]
            RF[Ruflo]
            GM[Antigravity]
            CX[Codex]
        end
        subgraph state["Durable state adapters"]
            BD[Beads]
            PD[Pods]
            MM[Memory]
            EV[Events]
            OR[Orchestrator]
        end
        SK[Skills corpus]
        MCP[MCP servers]
    end
    Laptop -->|"HTTP / docker exec"| API
    API --> agents
    API --> state
    agents --> SK
    agents --> MCP
```

**What it solves**

- Agents losing their memory, beads and pod state between sessions because each CLI stashes things in its own home directory.
- API keys leaking into shell history, Dockerfiles and git diffs instead of living in one `.env`.
- Boot cycles spending minutes downloading npm, pip and model weights every restart — Agentbox bakes them into the image.
- Swapping agent backends (local SQLite vs a federated host mesh) without rewriting orchestration code.
- Agent actions being invisible: when federated into a host mesh, agentbox emits a canonical `agent_action` signal over the bidirectional `/wss/agent-events` channel (ADR-014), so a host project can render each action as a live agent actor and feed user-interaction events back to the agents. Standalone, the same events stay local; nothing in this quickstart requires a host.

**When to skip this**: if you only need a single agent CLI on a single machine and are comfortable wiring its storage and keys by hand, running the CLI natively is simpler. Agentbox earns its keep once you want more than one agent, reproducible storage, or remote deployment.

## Recommended Path

Optional testnet sidechain supervision is disabled in setup defaults. Enabling
`[sidechain].enabled` (and its `mirror`/`faucet` child gates) requires a rebuild and existing
keys, upstream checkouts and persistent chain state; follow the
[sidechain prerequisites](../../config/sidechain/README.md) before enabling it.

Use the interactive launcher unless you specifically want to edit files by hand:

```bash
./scripts/start-agentbox.sh
```

The launcher opens a browser-based setup wizard (PRD-012 / ADR-024) that renders
every `agentbox.toml` section with schema-validated form controls — dropdowns,
toggles, text inputs — using the dreamlab glassmorphism design system. No
pre-installed dependencies required beyond Python 3 (for the local HTTP server).

![Setup Wizard](../images/setup-wizard-overview.png)
*Browser-based configuration wizard with sidebar navigation and live editing*

The wizard works in three tiers (ADR-024 D1):

1. **Full Rust binary** — if the pre-built `agentbox-setup` binary exists, it serves the frontend, proxies the management API, and handles secret containment server-side.
2. **Python HTTP server** — `start-agentbox.sh` copies `agentbox.toml` and the JSON schema alongside the frontend HTML and serves them via `python3 -m http.server`. The SPA auto-loads the co-located config.
3. **Pure browser** — open `setup/frontend/dist/index.html` directly. Load your TOML via drag-and-drop or file picker. Save via download.

Pass `--tui` to use the legacy terminal wizard (gum/whiptail) instead.

**Dual-mode UI.** The same interface has a Dashboard tab that connects to the
management API (port 9090) for real-time container monitoring once the stack is
running — service health, active tasks, agent events, adapter status, and quick
action launchers for Jupyter, Code Server, VNC, and more.

![Dashboard](../images/setup-dashboard.png)
*Operations dashboard with service grid and real-time status*

**Sections covered** — the wizard renders all top-level `agentbox.toml` sections
including Core, Federation, Adapters, GPU, Desktop, Observability, Providers,
Skills, Toolchains, Integrations, Security, Sovereign Mesh, Linked Data,
Identity, Limits, Backup, Payment, Code-as-Harness, and Marketplace. Each section
is driven by the JSON schema at `schema/agentbox.toml.schema.json` — adding a new
section to the schema automatically surfaces it in the wizard.

**Validate-only mode** (CI / pre-commit use):

```bash
./scripts/start-agentbox.sh --validate-only
```

Runs the validator against the existing `agentbox.toml` and exits with the validator's
exit code (0 = clean, 1 = errors). No TUI is opened.

## 1. Configure The Build

Manual path:

Edit [`agentbox.toml`](../../agentbox.toml) before building. This file is the single manifest: the Nix build reads it, the compose generator reads it, and the runtime validator enforces it. Every feature you see in the wizard maps to a key here.

Key sections:

- `[mesh]` — `mode = "standalone"` (default; the container is complete on its own) or `"client"` (federates with an external host mesh through adapter endpoints).
- `[adapters]` — one per durable-state slot (beads, pods, memory, events, orchestrator). An `adapter` is the pluggable-backend pattern from [ADR-005](../archive/adr/ADR-005-pluggable-adapter-architecture.md): each slot resolves to `local-*`, `external`, or `off`, so you can run fully self-hosted or delegate to a host-mesh without changing code.
- `[sovereign_mesh]` — Nostr identity + NIP-98 auth
- `[skills.*]` — 96-skill catalogue gates
- `[toolchains]` — core CLIs (claude, ruflo, claude_flow, agentic_qe, antigravity_cli, etc.)
- `[[plugins.packages]]` — selected Ruflo plugins; the running manifest enables `ruflo-rure` for static analysis. Its eight MCP tools are exposed through the existing governed `claude-flow` server by the `rure` selector in `[integrations.ruvector_external].orchestration_tools`; no second memory server is installed. Seven tools only read inputs; `rure_extract_asar` unpacks a capped archive into a new scratch directory.
- `[gpu]` — `none` (default, no ollama sidecar) | `ollama-rocm` (ROCm/Vulkan via `/dev/kfd`+`/dev/dri`) | `ollama-cuda` (NVIDIA container runtime, sidecar only) | `local-cuda` (CUDA baked into image; required for `gaussian_splatting`)
- `[desktop]` — TigerVNC Xvnc desktop (access via SSH tunnel to port 5901)
- `[observability]` — metrics port, OTLP endpoint, log level
- `[providers.*]` — per-provider API-key gates

Minimal example (standalone, local fallbacks for everything):

```toml
[mesh]
mode = "standalone"

[adapters]
beads = "local-sqlite"
pods = "local-solid-rs"                # only first-party impl (ADR-010); legacy local-jss removed 2026-04-25
memory = "embedded-ruvector"
events = "local-jsonl"
orchestrator = "local-process-manager"

[sovereign_mesh]
enabled = true

[skills.browser]
agent_browser = true   # browser automation routes to the external browsercontainer sidecar;
                        # playwright-in-image is deprecated and stays false

[toolchains]
claude = true
claude_code = true
ruflo = true
agentic_qe = true

[gpu]
backend = "none"
```

Federated example (drops into a host container mesh):

```toml
[mesh]
mode = "client"
peer_relays = ["wss://host-orchestrator:7070"]

[adapters]
beads = "external"
pods = "external"
memory = "external-pg"
events = "external"
orchestrator = "stdio-bridge"

[integrations.ruvector_external]
enabled = true
conninfo = "postgresql://ruvector@ruvector-postgres:5432/ruvector"
```

Always run `agentbox config validate` after editing — it checks semantic rules (e.g. `gaussian_splatting = true` requires `gpu.backend = "local-cuda"`) before the build.

### Ontology skill gate (prepared placeholder)

```toml
[skills.ontology]
enabled = false   # default — ontology-core + ontology-enrich are not loaded
```

Set `enabled = true` to load the `ontology-core` and `ontology-enrich` skills into the agent's skill surface. These skills target OWL2 DL TBox workflows over the vault corpus and are opt-in because they carry specific domain assumptions (vault frontmatter conventions, OWL2 DL reasoner tooling). When `enabled = false` (the default) neither skill is registered and no extra tooling is pulled into the image.

This gate is a **prepared placeholder** — the MCP server and associated tooling for ontology operations will be fleshed out in a future milestone. Enabling the flag now has no runtime effect beyond advertising the skills in the manifest; downstream agents that check the manifest before loading skills will respect it once the implementation lands.

### System One backend selection

`[system_one].enabled` bakes the typed-decision proxy; `[system_one].backend`
selects a named `[system_one.backends.<name>]` entry. Supply the selected cloud
provider's credential in `.env` (`SUBQ_API_KEY` or `TYPESAFE_API_KEY`). The vendor
slot and `[features.sovereign_system_one]` are mutually exclusive.

After deployment, `./agentbox.sh systemone backend` shows the active selection;
append a backend name to switch live. Switching from consumers booted with a
local backend to a cloud backend requires a rebuild/restart. A live switch also
updates the source manifest; rebuild to persist that selection in the image.
`./agentbox.sh systemone proxy` shows counters and bounded request metadata logs.
See [ADR-2139](../adr/ADR-2139-system-one-judge-as-a-vendor-slot.md).

### Skill routing on the local openjev engine (runbook)

The skill router dials the loopback proxy, and `[system_one].backend = "laya"` sends it to
the façade at `systemone:8097`. Which engine answers there is the façade's own setting, chosen
in `.env`, not in `agentbox.toml`. The route this runbook switches on is the BM25 cascade in
front of the openjev judge (ADR-2095 addendum): recorded 86.0% on the 86 cases against 88.4%
for openjev alone, with the hook budget raised to cover openjev's p50 of 4,937 ms. It is
zero-egress. It is not yet measured on the 205-case set, so measure it (step 6) before relying on it.

Run these on the HOST, in the agentbox checkout (never from inside the container):

1. The config is already in `agentbox.toml` with `cascade = false`, `timeout_ms = 4000` and `min_confidence = 0`;
   those two are flipped at step 5, never earlier, so the cascade is never in front of laya. Validate it:
   `node scripts/agentbox-config-validate.js agentbox.toml`. Nothing is running differently yet.
2. Add to `.env` (the engine selection is sticky only there; a command-line variable reverts to laya on the next `compose up`):
   ```
   SSO_ENGINE_URL=http://127.0.0.1:8099
   SSO_MODEL=openjev
   ```
3. Build and start the engine (first build is slow; the weights are about 8.5 GiB on the `openjev-models` volume).
   `up --force-recreate` recreates `systemone` too, because openjev shares its network namespace, so the façade is briefly down:
   ```
   C=docker-compose.system-one.yml
   docker compose --project-name agentbox -f $C --profile openjev up -d --build --force-recreate
   ```
4. Verify the façade is on openjev and healthy (the symptom of a silent revert is `laya-typed-decisions`):
   ```
   curl -s http://localhost:8097/health | jq '{status, model, engine, scores: .capabilities.scores_options_independently}'
   docker exec openjev curl -s http://127.0.0.1:8099/health | jq .
   ```
   Expect `model` `openjev`, `engine.status` `ok`, `engine.cpu_fallback` `false` and `scores` `true`
   (laya reads `false`). Do not use `./agentbox.sh systemone health` for this: it probes laya's loopback :8098 only.
5. Only now edit `agentbox.toml`: `[skills.routing] cascade = true`, `timeout_ms = 8000`, and `[features.sovereign_system_one].engine = "openjev"` (so W074 and the docs agree with what runs). Then restart the agentbox container (BOOT-class: the entrypoint re-inlines the cascade and the budget into the registered hook command and `runtime-env.sh`).
6. Measure, from inside the agentbox container, in a scratch directory, on the 205 cases and both halves:
   ```
   node scripts/skill-route-score.mjs --skills skills --cases tests/system-one/routing-cases.json --timeout-ms 12000 --out <dir>/openjev-run1.json -q
   ```
   Add `--cases` ranges `#0:86`, `#86:184`, `#184:205` for the sets. The scorer sends no cascade (it sets `AGENTBOX_SKILL_ROUTE_CASCADE=0`), so this measures openjev alone; for the cascade add an env wrapper, or read the hook log (`~/.claude/skill-route.jsonl`: `cascade` is `local` or `escalated`).

Revert if openjev alone scores below 76% of 205 on the 205-case set (the recorded 88.4% minus a margin for the larger, harder set; laya is at 54-55%), if the cascade route scores below 70%, or if the median hook time on escalated turns exceeds 6 s in the log. The recorded figures are 86.0% for the cascade and 88.4% alone on 86 cases.

Failure modes. If the config lands before the container is up, the façade is still on laya, so routing keeps working on laya with the cascade in front; nothing fails. If `.env` points at 8099 but openjev is down, the façade's engine calls fail: the proxy returns an error, the hook records `failed` (`http-5xx`, or `timeout` after 8 s) and injects nothing, and the turn proceeds on the always-loaded skill descriptions. Cascade-local answers still inject. Nothing blocks the turn.

Rollback: remove the two `.env` lines, `docker compose --project-name agentbox -f $C up -d --force-recreate systemone` (laya again), and in `agentbox.toml` set `[features.sovereign_system_one].engine` back to `"laya"`, `cascade = false` and `timeout_ms = 4000`, then restart the agentbox container. `docker compose ... --profile openjev down` stops openjev; the weights volume survives.

## 2. Build The Image

Agentbox is built with Nix (a reproducible package manager). The `flake.nix` file composes packages, skills and toolchains into a Docker image based on your manifest — no Dockerfile, no layer drift between rebuilds. `nix build .#runtime` produces a [nix2container](https://github.com/nlewo/nix2container) OCI manifest at `./result`; the runtime exposes a `copyToDockerDaemon` helper that loads the image into the local Docker daemon via skopeo (no intermediate tarball, no layer copies).

```mermaid
flowchart LR
    TOML["agentbox.toml"] --> FLAKE["flake.nix"]
    LOCK["flake.lock<br/>pinned inputs"] --> FLAKE
    FLAKE --> N2C["nix2container"]
    N2C --> OCI["OCI image<br/>at ./result"]
    OCI -->|"copyToDockerDaemon<br/>(skopeo)"| DAEMON["Local Docker daemon"]
    DAEMON --> RUN["docker compose up"]
```

```bash
nix build .#runtime
nix run .#runtime.copyToDockerDaemon
```

For updates, `prepare` and `rebuild` also create Nix-derived SBOMs and OpenVEX
reports alongside the candidate receipt. To generate these without importing
an image, run `./agentbox.sh security report --variant runtime`. To scan a
published image, use `./agentbox.sh security scan --image REPOSITORY@sha256:DIGEST`.
The scanner retains raw and VEX-filtered Grype findings; remaining high/critical
findings fail by default. Reports cover the image payload; host kernels, mounts
and sidecars need separate assessment. See [the VEX guide](../developer/vex.md).


Optional variants:

```bash
nix build .#desktop
nix build .#full
```

## 3. Configure Environment

Manual path:

```bash
cp .env.example .env
```

Provider API keys are gated by `[providers.*]` sections in `agentbox.toml`.
Only set the env vars for providers you have enabled — the validator (E017) will
warn at boot for any enabled provider whose env var is missing.

1. In `agentbox.toml`, set `enabled = true` for each provider you want:

   ```toml
   [providers.anthropic]
   enabled = true
   env_var = "ANTHROPIC_API_KEY"
   ```

2. In `.env`, fill in the corresponding value:

   ```
   ANTHROPIC_API_KEY=sk-ant-...
   ```

Infrastructure vars (always required regardless of providers):

- `MANAGEMENT_API_KEY` — API key for the management HTTP API
- `AGENTBOX_AGENT_ID` — stable identity label for this instance
- `NOSTR_RELAYS` — comma-separated Nostr relay URLs
- `WORKSPACE` — shared workspace mount path
- `SHARED_PROJECTS_ROOT` — shared projects mount path

For the full provider reference, optional overrides, and instructions for adding
new providers see [`docs/guides/providers.md`](providers.md).

## 4. Start The Stack

The preferred boot path uses `agentbox.sh up`, which starts the stack and blocks until the management API health endpoint responds (or times out after 60 s):

```bash
./agentbox.sh up
```

If you just rebuilt the Nix image and need to load it before starting:

```bash
./agentbox.sh up --build
```

Direct compose is also fine for simple cases, but you will need to poll health manually:

```bash
docker compose up -d
```

For a full dev-loop iteration (stop existing stack, rebuild image, restart):

```bash
./agentbox.sh rebuild
```

## 5. Verify Host-Level Container State

Use `agentbox.sh health` to get a per-service status summary:

```bash
./agentbox.sh health          # pretty-print; exits non-zero if any service is degraded
./agentbox.sh health --json   # raw JSON; always exits 0
```

Low-level Docker commands for deeper inspection:

```bash
docker compose ps
docker logs --tail 100 agentbox
docker inspect --format '{{json .State.Health}}' agentbox
```

If the container is using an older image or an older entrypoint, use `agentbox.sh rebuild` to rebuild and recreate it.

## 6. Verify Runtime Services

The runtime exposes a small set of HTTP endpoints for liveness, readiness and metrics. These replace the usual "did the container boot?" guesswork with concrete signals. `/ready` goes green only after every required programme reaches RUNNING and the `bootstrap-seal` sentinel writes `/run/agentbox/bootstrap.done` — see [ADR-006](../archive/adr/ADR-006-immutable-runtime-bootstrap.md) for the bootstrap contract.

```mermaid
graph TB
    subgraph container["Agentbox container"]
        SUP["supervisord (PID 1)"]
        API["management-api :9090"]
        SOLID["solid-pod-rs :8484"]
        MCP["MCP servers"]
        SEAL["bootstrap-seal"]
        MET["metrics :9091"]
    end
    SUP --> API
    SUP --> SOLID
    SUP --> MCP
    SUP --> SEAL
    API --> MET
    SEAL -->|"touches sentinel"| API
    HOST["Host (localhost only)"] -->|"127.0.0.1:9090"| API
    HOST -->|"127.0.0.1:9091"| MET
    HOST -->|"127.0.0.1:8484"| SOLID
```

From the host:

```bash
# Via SSH tunnel (ports are localhost-only on host)
curl http://localhost:9090/health
curl http://localhost:9090/v1/meta        # adapter contract versions + image hash
curl http://localhost:9091/metrics        # Prometheus — scrape this
curl http://localhost:8484/health         # solid-pod-rs
```

From inside the container:

```bash
docker exec agentbox supervisorctl status
docker exec agentbox tmux -V
docker exec -it agentbox tmux attach -t agentbox
docker exec agentbox ls -la /home/devuser/workspace/profiles
docker exec agentbox ls -la /projects
```

## 7. Remote Access & Security

Agentbox is headless; the operator reaches it from LAN devices. Two doors are published to the network, both identity-gated ([ADR-045](../archive/adr/ADR-045-sovereign-ingress-npub-front-door.md)):

| LAN door | What | Auth |
|---|---|---|
| `https://<host>:8444` | **Operator cockpit** (voice + approvals) — the primary human surface | one origin, one credential; self-signed TLS; named operator routes verified by NIP-98 |
| `http://<host>:9096` | **Sovereign ingress** — Named operator routes, `/mgmt/` → management-api | NIP-98 (kind-27235) signed requests; `NIP98_PROXY_ALLOW_BEARER` break-glass for browsers until NIP-07 signing lands |

The session daemon uses a local unix socket; :9095 and the web board are retired (ADR-2153).

```mermaid
graph LR
    subgraph laptop["Your Laptop"]
        VNC["TigerVNC Viewer<br/>localhost:5901"]
        BROWSER["Browser<br/>localhost:9090"]
        CLI["SSH Terminal"]
    end
    subgraph tunnel["SSH Tunnel (encrypted)"]
        T1["L5901:localhost:5901"]
        T2["L9090:localhost:9090"]
        T3["L8080:localhost:8080"]
    end
    subgraph host["Host Machine"]
        D5901["127.0.0.1:5901"]
        D9090["127.0.0.1:9090"]
        D8080["127.0.0.1:8080"]
    end
    subgraph agentbox["Agentbox Container"]
        XVNC[":5901 Xvnc"]
        API[":9090 Management API"]
        CODE[":8080 Code Server"]
    end
    VNC --> T1 --> D5901 --> XVNC
    BROWSER --> T2 --> D9090 --> API
    CLI --> T3 --> D8080 --> CODE
```

### Connect via SSH tunnel

Open all tunnels in one command:

```bash
ssh -L 5901:localhost:5901 \
    -L 9090:localhost:9090 \
    -L 8080:localhost:8080 \
    -L 8484:localhost:8484 \
    -N the gateway host@YOUR_HOST_IP
```

Or use the built-in helper:

```bash
./agentbox.sh all    # opens VNC + code-server + API + CDP tunnels
./agentbox.sh vnc    # VNC tunnel only
```

### VNC desktop

Once the tunnel is open, connect your VNC client to `localhost:5901`:

```bash
vncviewer localhost:5901          # TigerVNC
open vnc://localhost:5901         # macOS Screen Sharing
```

The desktop runs TigerVNC Xvnc with `-SecurityTypes None` (no VNC password) and `-localhost` (container-internal only). Security is provided by the SSH tunnel — no unauthenticated network access is possible.

### Port reference

| Service | Container Port | Host Binding | Access |
|---------|---------------|-------------|--------|
| Sovereign ingress (NIP-98) | 9096 | 0.0.0.0:9096 | **LAN**, NIP-98 / bearer break-glass (ADR-045) |
| Operator cockpit (voice+approvals) | 8444 | 0.0.0.0:8444 | **LAN**, TLS, one-credential origin (ADR-044) |
| Management API | 9090 | 127.0.0.1:9090 | SSH tunnel, NIP-98 auth — or LAN via ingress `/mgmt/` |
| VNC Desktop | 5901 | 127.0.0.1:5901 | SSH tunnel (agent action surface) |
| Code Server | 8080 | 127.0.0.1:8080 | SSH tunnel |
| Solid Pod | 8484 | 127.0.0.1:8484 | SSH tunnel, WAC auth |
| Agent Events | 9700 | 127.0.0.1:9700 | SSH tunnel |
| Prometheus | 9091 | 127.0.0.1:9091 | SSH tunnel |

Apart from the two identity-gated LAN doors above, ports are localhost-only on the host and reached through SSH authentication to the host machine. Cross-container calls are token-gated (WS auth is on by default and fails closed). The full default-secure posture — host-loopback publish, auth-default-on, no runtime privilege escalation, secrets in tmpfs files — is recorded in [ADR-027](../archive/adr/ADR-027-default-secure-posture.md).

## Compose File Generation

`docker-compose.yml` is **auto-generated** from `flake.nix` and `agentbox.toml`. Do not edit it by hand — changes will be overwritten the next time the compose output is regenerated, and hand-edits can desync the file from the manifest.

To regenerate it after changing `agentbox.toml`:

```bash
nix build .#compose && cp result/docker-compose.yml docker-compose.yml
```

The `compose` flake output is a pure text-generation pass — it does not build the container image, so it evaluates on any system Nix runs on (including macOS and Linux aarch64). The generated file is committed to the repo so that operators without Nix can still run the stack; treat it as a build artefact rather than a source file. Per-deployment customisation belongs in `docker-compose.override.yml`, which Docker Compose merges automatically.

## Environment Variables

Copy `.env.example` to `.env` and fill in your values before running `./agentbox.sh up`.

```bash
cp .env.example .env
```

### API Keys

| Variable | Required | Purpose |
|---|---|---|
| `ANTHROPIC_API_KEY` | Yes (for Claude) | Claude Code and the `claude` toolchain |
| `OPENAI_API_KEY` | Optional | Set to `ollama` to route through Ollama locally |
| `OPENAI_BASE_URL` | Optional | Ollama endpoint — `http://ollama:11434/v1` (sidecar) or `http://host.docker.internal:11434/v1` (host, requires `networking.host_gateway = true`) |
| `GOOGLE_GEMINI_API_KEY` | Optional | Gemini CLI and Gemini provider |
| `GITHUB_TOKEN` | Optional | `gh` CLI and GitHub MCP tools |
| `CRATES_TOKEN` | Optional | `cargo publish` for Rust ecosystem crates |

### Networking and Identity

| Variable | Purpose |
|---|---|
| `TAILSCALE_AUTHKEY` | Ephemeral auth key for Tailscale federation; leave blank to disable |
| `TAILSCALE_HOSTNAME` | MagicDNS name for this instance (default: `agentbox`) |
| `NOSTR_RELAYS` | Comma-separated Nostr relay URLs for the sovereign mesh |
| `AGENTBOX_NSEC` | Pre-generated bech32 `nsec1...` private key; leave blank to auto-generate at boot |
| `AGENTBOX_NPUB` | Operator bech32 pubkey; overrides `[sovereign_mesh.operator].pubkey_hex` in the manifest |
| `VISIONCLAW_API_URL` | Host project base URL for the memory-flash beacon; unset disables the beacon. Only the key + logical namespace + action verb leave the process (never the value), fail-open |
| `VISIONCLAW_MEMORY_FLASH_URL` | Overrides `VISIONCLAW_API_URL` for the beacon only |
| `VISIONCLAW_MEMORY_FLASH` | Set to `off` to force-disable the beacon even when a URL is present |
| `VISIONCLAW_MEMORY_FLASH_TIMEOUT_MS` | Abort a hung beacon POST after this many ms (default 1500) |

### Infrastructure

| Variable | Purpose |
|---|---|
| `MANAGEMENT_API_KEY` | Bearer token for the management HTTP API; auto-generated on first boot if empty |
| `RUVECTOR_PG_PASSWORD` | PostgreSQL password for the RuVector vector store (must match the `ruvector-postgres` container) |
| `AGENTBOX_AGENT_ID` | Stable identity label for this instance |

### Feature Configuration

| Variable | Purpose |
|---|---|
| `COMFYUI_API_ENDPOINT` | ComfyUI API URL reachable from inside the container |
| `AGENTBOX_CPU_LIMIT` / `AGENTBOX_MEM_LIMIT` | Docker deploy resource caps (referenced by `docker-compose.override.yml`) |
| `AGENTBOX_CPU_RESERVE` / `AGENTBOX_MEM_RESERVE` | Docker deploy reservations |

Run `./agentbox.sh preflight` after editing `.env` — it validates the compose merge and checks that required variables are present before the stack starts.

### Project tracking (PRD-017)

Tracks the git repositories the container hosts (workspace projects and host-mount checkouts) with status, 30-day commit activity, AI primers, and per-project Nostr digests. Enabled in the shipped manifest:

```toml
[project_tracking]
enabled             = true
scan_dirs           = ["/projects", "/home/devuser/workspace/project"]
scan_interval_hours = 6          # 0 = on-demand only
github_enrichment   = false      # set true (with GITHUB_TOKEN) to pull open issues + stars
primer_model        = "glm-5.3"  # needs a Z.AI/GLM key for primers/synopses
primer_on_scan      = false      # set true to auto-generate primers for new projects during a scan
nostr_publish       = true       # signs kind-30841 digests to your did:nostr
metrics             = true
```

`github_enrichment` and `primer_on_scan` stay off by default (the former needs a `GITHUB_TOKEN`, both are independently-gated external hops). Set `enabled = false` to disable the surface entirely — `/v1/projects` then returns `503` and no scan, metric, or Nostr publish runs.

With it enabled:

- **HTTP** — `curl -H "Authorization: Bearer $MANAGEMENT_API_KEY" http://127.0.0.1:9090/v1/projects` (also `/v1/projects/:id`, `/v1/projects/:id/activity`, `POST /v1/projects/scan`).
- **Telemetry** — the project status is on the existing metrics port: `curl -s http://127.0.0.1:9091/metrics | grep agentbox_project_` (no new port). Labels use the project slug, never the host path.
- **Phone / Nostr** — with `nostr_publish = true` and the mobile-bridge secrets set (see §7 / `[sovereign_mesh.mobile_bridge]`), each project's status is signed as an addressable **kind-30841** digest (sibling of the kind-30840 session summary) and dual-written to your pod + relay, readable in Amethyst under your `did:nostr`.

## 8. Inspect Provisioned Profiles

The runtime creates these profile roots:

- `/home/devuser/workspace/profiles/claude-core`
- `/home/devuser/workspace/profiles/ruflo-orchestrator`
- `/home/devuser/workspace/profiles/qe-fleet`
- `/home/devuser/workspace/profiles/nagual-qe`
- `/home/devuser/workspace/profiles/rust-builder`
- `/home/devuser/workspace/profiles/docs-latex`

Each one should expose:

- `.claude/settings.json`
- `.claude/skills -> /opt/agentbox/skills`
- `projects -> /projects`
- `workspace -> /home/devuser/workspace`

## 8b. Storage Paths

- RuVector: `/var/lib/ruvector`
- Solid-style pod storage: `/var/lib/solid`
- Sovereign identities: `/var/lib/agentbox/identities`
- Shared workspace: `/home/devuser/workspace`
- Shared external projects: `/projects`

## 9. Terminal Workflow

The container runs a tmux session (`agentbox`) with operator windows plus a single **Sessions** window for the interaction plane:

| Window | Name | Purpose |
|--------|------|---------|
| 0 | Claude | Primary development shell — the interaction-plane coordinator (voice/nostr target) |
| 1 | Agent | Agent execution workspace |
| 2 | Services | `supervisorctl status` |
| 3 | Build | Build/compile workspace |
| 4 | Logs | Management API logs (split pane) |
| 5 | System | SystemScape telemetry ridges (two-hour history, per-GPU) + `btm` process attribution companion |
| 6 | VNC | VNC connection info |
| 7 | Git | Project git status |
| 8 | Sessions | Owned session plane (`agentbox-sessions pick`) |
| 9 | Notes | Rune markdown TUI on the authored vault (ADR-2029) |

### The Sessions window

The interaction plane is `agentbox-sessions` (ADR-2153): a supervised tmux-backed
daemon reconciles `[[interaction_plane.session_seeds]]` through a unix socket
at `/run/agentbox-sessions/sessions.sock` (0660, `ab-sessions`, SO_PEERCRED ACL).
Sessions are `abs_<slug>` with `@agentbox-sessions=1`; `tab0` is the external
`agentbox:0` coordinator. Window 8 runs `agentbox-sessions pick`. Provider profiles
are reconciled by `scripts/session-provision.mjs`. AoE, its default upstream,
`:9095` and the web session board are retired. The NIP-98 proxy on `:9096` keeps
its named operator routes and returns 404 for unknown routes. Seed worktrees live at
`~/workspace/wt/abs-<slug>`; one found under the retired `aoe-` prefix is adopted in
place. The `aoe-profiles` volume was archived and dropped (2026-11-12); after the
rebuild that removes its mount, `docker volume rm agentbox-aoe-profiles` on the host.

Declare codex, antigravity, openrouter, zai, deepseek, loom-raw and router in
`agentbox.toml`. OpenRouter and Z.AI keep isolated Claude profiles and hard-fail
wrappers. An absent credential or sign-in is reported explicitly as blocked;
it is not evidence that a provider answered the acceptance prompt.

## Troubleshooting

### Docker is running but the container is unhealthy

Check whether the container is still an older image using the old keepalive-only supervisor config.

### `9090` health checks fail

The management API may not be running in the current container image, or the container may be older than the repo state.

### Profile directories are missing

Check the entrypoint and logs:

```bash
docker logs agentbox
docker exec agentbox ls -la /home/devuser/workspace
```

### Solid or RuVector paths do not exist

Verify the volumes are mounted and the entrypoint bootstrap ran successfully.

Run `codex login --device-auth` inside Agentbox as `devuser`. The
[Codex login](configuration.md#codex-login) and sessions persist in
`agentbox-codex-home` independently of the host. Existing tmpfs installations
need a [one-time migration](../adr/ADR-2147-retain-codex-session-state.md) before replacement.

With `toolchains.codex` enabled, sign in, then explicitly start remote control
and generate a short-lived mobile pairing code. The pinned CLI marks the old
`remote_control` feature flag removed; no feature toggle is required at boot:

```bash
codex remote-control start
codex remote-control pair
```

If the daemon was started without remote control, finish active Codex work,
then run `codex remote-control stop` before starting it again. Stopping the
daemon can interrupt sessions it hosts. Startup and pairing remain manual.

Media control-plane update: Blender retains its socket/background-job path and
adds an internal typed DCC-MCP gateway; external ComfyUI includes its MCP
dependencies. See [ADR-2148](../adr/ADR-2148-remote-media-control-planes.md).

For optional headless physics, choose a GPU with `./agentbox.sh isaac-sim gpu`,
then build/start with `./agentbox.sh isaac-sim up`. The internal job API shares
motion results with Blender. Container health does not prove physics execution;
follow [Isaac operations](../developer/isaac-sim.md) for the fixture checks.


System One consumer activation is staged under ADR-2155: explicit manifest
switches reach services before launch, with a separate keyless local route for
private data. See `docs/reference/system-one-activation.md` in the Agentbox
repository for rebuild requirements and the remaining deployment prerequisites.
