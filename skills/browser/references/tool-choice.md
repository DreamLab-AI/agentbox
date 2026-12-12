# Choosing a browser tool

Decision table for which browser tool fits a task. The sidecar connection details are owned by [`../SKILL.md`](../SKILL.md); the full sidecar reference (connection, registration, management, environment) is [`sidecar.md`](sidecar.md).

## Quick path

- **Any browser automation** (WebGPU/WebGL tests, GPU rendering, console/network monitoring, performance traces, form automation, DOM inspection, accessibility snapshots) → **browsercontainer sidecar** via `http://browsercontainer:8931/sse`.
- **Raw CDP scripting** against live tabs → `chrome-cdp` skill (`cdp-sidecar.sh`).
- **AQE visual regression, accessibility and URL validation** → `qe-browser` skill.
- **PDF visual comparison** → the [PDF workflow](latex-diagram-workflows.md); use the existing sidecar, not local `diff-pdf`.

## When not to use a browser

- Fetching page content without interaction — use WebFetch, curl, or web-summary.
- API testing — use curl or httpx.
- Building UI components — use daisyui or ui-ux-pro-max-skill.

## Niche tools

| Tool | When still useful |
|------|-------------------|
| **Chrome CDP (cdp.mjs)** | Raw CDP to live tabs — especially sidecar via `cdp-sidecar.sh` |
| **qe-browser** | agentic-qe visual, accessibility, URL checks |
| **host-webserver-debug** | Docker-to-host HTTPS bridge |

## Decision tree

```
START: Browser task?
│
├─ "Read page, no interaction" → WebFetch / curl
│
├─ WebGPU / WebGL / GPU rendering?
│  └─ YES → browsercontainer sidecar
│     ├─ Agent/MCP integration → http://browsercontainer:8931/sse
│     ├─ Raw CDP scripting → cdp-sidecar.sh (chrome-cdp skill)
│     └─ Visual debugging → VNC :5903
│
├─ Standard page automation?
│  └─ browsercontainer sidecar (chrome-devtools-mcp via SSE)
│
├─ Attach to live logged-in tabs?
│  └─ Chrome CDP (cdp.mjs / cdp-sidecar.sh)
│
└─ AQE fleet injection scanning?
   └─ qe-browser
```
