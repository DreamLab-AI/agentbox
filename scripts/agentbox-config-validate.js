#!/usr/bin/env node
/**
 * agentbox config validate
 * Validates agentbox.toml against the JSON Schema and the active semantic rules.
 * Exit 0 = clean (warnings allowed). Non-zero = errors. Each E/W code on its
 * own stderr line: "E### message".
 *
 * Active rule families:
 *   E001-E010, E013, E016
 *                           adapter + federation coherence (ADR-005)
 *   E017-E018, W040         provider credentials + OAuth deferral
 *   W012                    federation-mode advisory (was E012; recategorised)
 *   E019                    CUDA toolchain gate (ADR-007)
 *   E020, E021              security.exceptions coherence (E021 was W021)
 *   E022-E025, W041         privacy filter middleware (ADR-008)
 *   E026-E030, W030, W031, W039
 *                           embedded Nostr relay + pod-inbox bridge (ADR-009)
 *   E033                    solid-pod-rs first-class pod server (ADR-010)
 *   E035-E037, W038         consultant tier (ADR-011 / PRD-005)
 *   E040-E049, W047, W048   linked-data interchange (ADR-012 / PRD-006 / DDD-004)
 *   E050-E054, W053         linked-data viewer slot S12 (ADR-013-related)
 *   E055-E057, W058         multi-tenant did:nostr pods (ADR-017 / PRD-007)
 *   E059-E062, W063         git-versioned pods (JSS #471, solid-pod-rs alpha.12)
 *   E042, E043, W042, W044, W045
 *                           code-interpreter MCP (ADR-018 / PRD-008)
 *   E044, W043              experiential skill learning (ADR-019 / PRD-008)
 *   E050-E052, W050-W052    ACI MCP + tree-search (ADR-020 / PRD-008)
 *   E-PAY1, E-PAY2, E-PAY3, W-PAY1
 *                           payments.consumer spend-policy coherence
 *   E-PAY5, E-PAY6          payments.sidestr rail (ADR-2097, amended 2026-10-02)
 *   E066/W066/E067          memory-learning consumer-ahead-of-producer (ADR-2017)
 *                           coherence (PRD-018 / ADR-036 D6)
 *
 * Reserved / retired codes (do not reuse):
 *   E009                    superseded by E017
 *   E011                    retired 2026-04-25 — duplicated by AJV
 *                           additionalProperties:false; replacement idea is
 *                           to consume nix build .#skills artefact
 *   E015, W034              retired 2026-04-25 with the local-jss legacy stub
 *   E032, E034              reserved
 */

'use strict';

const fs = require('fs');
const path = require('path');

// Three runtime deps from the repo's top-level package.json. When the
// validator is invoked bare (`node scripts/agentbox-config-validate.js`)
// without `npm ci` having run first, these requires throw MODULE_NOT_FOUND
// and the user gets a confusing stack trace. Print an actionable bootstrap
// hint and exit 2 (distinct from validation-failure exit 1 and clean
// exit 0). The wrapper at scripts/agentbox-config-validate.sh handles the
// bootstrap automatically.
let TOML, Ajv, addFormats;
try {
  TOML       = require('@iarna/toml');
  Ajv        = require('ajv/dist/2020');
  addFormats = require('ajv-formats');
} catch (err) {
  if (err.code === 'MODULE_NOT_FOUND') {
    const repoRoot = path.resolve(__dirname, '..');
    const args = process.argv.slice(2).join(' ');
    process.stderr.write(`
agentbox-config-validate: missing Node deps (@iarna/toml, ajv, ajv-formats).

  Quick fix — use the wrapper (auto-bootstraps on first run):
    ./scripts/agentbox-config-validate.sh ${args}

  Or install deps manually from the repo root:
    cd ${repoRoot} && npm ci

  Original error: ${err.message}
`);
    process.exit(2);
  }
  throw err;
}

// ─── paths ────────────────────────────────────────────────────────────────────
const manifestPath = process.argv[2] || path.join(process.cwd(), 'agentbox.toml');
const schemaPath = path.join(__dirname, '..', 'schema', 'agentbox.toml.schema.json');

// ─── helpers ──────────────────────────────────────────────────────────────────
function emit(code, message) {
  process.stderr.write(`${code} ${message}\n`);
}

function allAdapterValues(adapters) {
  if (!adapters || typeof adapters !== 'object') return [];
  return Object.values(adapters);
}

function isOff(val) {
  return val === 'off' || val === undefined || val === null;
}

// ─── load manifest ────────────────────────────────────────────────────────────
let raw;
try {
  raw = fs.readFileSync(manifestPath, 'utf8');
} catch (err) {
  emit('E000', `Cannot read manifest at ${manifestPath}: ${err.message}`);
  process.exit(1);
}

let manifest;
try {
  manifest = TOML.parse(raw);
} catch (err) {
  emit('E000', `TOML parse error in ${manifestPath}: ${err.message}`);
  process.exit(1);
}

// ─── load schema ──────────────────────────────────────────────────────────────
let schema;
try {
  schema = JSON.parse(fs.readFileSync(schemaPath, 'utf8'));
} catch (err) {
  emit('E000', `Cannot load schema at ${schemaPath}: ${err.message}`);
  process.exit(1);
}

// ─── JSON Schema validation (enforces E016 UnknownManifestKey) ────────────────
const ajv = new Ajv({ allErrors: true });
addFormats(ajv);
const validate = ajv.compile(schema);
const schemaValid = validate(manifest);

let errors = [];
// Advisory warnings — emitted to stderr but DO NOT cause a non-zero exit.
// Used for direction signals (e.g. W030 open-policy nudge) that
// document operator intent without blocking validation. Renamed E-codes
// (W021→E021, E012→W012, E031→W031, E038→W038) reflect blocking vs
// advisory semantics matching the validator's actual exit-code behaviour.
let warnings = [];

if (!schemaValid) {
  for (const err of validate.errors) {
    const loc = err.instancePath || '/';
    if (err.keyword === 'additionalProperties') {
      errors.push({ code: 'E016', message: `UnknownManifestKey: unknown key "${err.params.additionalProperty}" at ${loc}` });
    } else {
      errors.push({ code: 'E016', message: `UnknownManifestKey: schema violation at ${loc}: ${err.message}` });
    }
  }
}

// ─── semantic rules (see header docstring for the active code surface) ───────
const adapters = manifest.adapters || {};
const federation = manifest.federation || {};
const integrations = manifest.integrations || {};
const skills = manifest.skills || {};
const gpu = manifest.gpu || {};
const desktop = manifest.desktop || {};
const observability = manifest.observability || {};
const sovereignMesh = manifest.sovereign_mesh || {};
const providers = manifest.providers || {};

// E001: any adapter set to "external" requires federation.mode="client" and
//       federation.external_url (or the relevant integrations section) populated.
{
  const externalAdapters = Object.entries(adapters).filter(([, v]) => v === 'external').map(([k]) => k);
  for (const slot of externalAdapters) {
    if (federation.mode !== 'client' || !federation.external_url) {
      errors.push({
        code: 'E001',
        message: `E001: adapter "${slot}" is "external" but federation.mode is not "client" or federation.external_url is empty`
      });
    }
  }
}

// E002: adapters.memory="external-pg" requires integrations.ruvector_external.conninfo to be non-empty.
if (adapters.memory === 'external-pg') {
  const conninfo = integrations.ruvector_external && integrations.ruvector_external.conninfo;
  if (!conninfo || conninfo.trim() === '') {
    errors.push({
      code: 'E002',
      message: 'E002: adapters.memory is "external-pg" but integrations.ruvector_external.conninfo is missing or empty'
    });
  }
}

// E003: adapters.orchestrator="stdio-bridge" — compose MUST NOT also bind a port for the orchestrator adapter.
// Validated here as a static manifest check: if orchestrator=stdio-bridge AND
// integrations.external_orchestrator.protocol is "http", that is a port-bind conflict.
if (adapters.orchestrator === 'stdio-bridge') {
  const extOrch = integrations.external_orchestrator || {};
  if (extOrch.enabled === true && extOrch.protocol === 'http') {
    errors.push({
      code: 'E003',
      message: 'E003: adapters.orchestrator is "stdio-bridge" but integrations.external_orchestrator.protocol is "http"; compose MUST NOT bind a port for the orchestrator adapter when using stdio-bridge'
    });
  }
}

// E004: all-"off" is legal only if federation.mode="standalone" (warning printed on startup here as an error hint).
{
  const adapterValues = Object.values(adapters);
  const allOff = adapterValues.length > 0 && adapterValues.every(v => v === 'off');
  if (allOff && federation.mode !== 'standalone') {
    errors.push({
      code: 'E004',
      message: 'E004: all adapters are "off" but federation.mode is not "standalone"; all-off profile MUST declare federation.mode="standalone"'
    });
  }
}

// E005: adapters.events="external" requires integrations.external_events with at least one of url, relay_urls, mcp_endpoint.
if (adapters.events === 'external') {
  const extEv = integrations.external_events || {};
  const hasEndpoint = !!(extEv.url || (Array.isArray(extEv.relay_urls) && extEv.relay_urls.length > 0) || extEv.mcp_endpoint);
  if (!hasEndpoint) {
    errors.push({
      code: 'E005',
      message: 'E005: adapters.events is "external" but integrations.external_events is missing or has no url, relay_urls, or mcp_endpoint'
    });
  }
}

// E006: skills.spatial_and_3d.gaussian_splatting=true requires gpu.backend="local-cuda".
if (skills.spatial_and_3d && skills.spatial_and_3d.gaussian_splatting === true) {
  if (gpu.backend !== 'local-cuda') {
    errors.push({
      code: 'E006',
      message: `E006: skills.spatial_and_3d.gaussian_splatting is true but gpu.backend is "${gpu.backend || 'unset'}" (must be "local-cuda")`
    });
  }
}

// E007: skills.media.comfyui_builtin and integrations.comfyui_external.enabled MUST NOT both be true.
{
  const builtinOn = skills.media && skills.media.comfyui_builtin === true;
  const externalOn = integrations.comfyui_external && integrations.comfyui_external.enabled === true;
  if (builtinOn && externalOn) {
    errors.push({
      code: 'E007',
      message: 'E007: skills.media.comfyui_builtin and integrations.comfyui_external.enabled are mutually exclusive — enable only one'
    });
  }
}

// E008: gpu.backend="local-cuda" on aarch64 raises an error.
// Detect arch from process.arch ('arm64' maps to aarch64).
if (gpu.backend === 'local-cuda') {
  const arch = process.arch;
  if (arch === 'arm64' || arch === 'aarch64') {
    errors.push({
      code: 'E008',
      message: `E008: gpu.backend is "local-cuda" but host arch is ${arch}; local-cuda is x86_64 only`
    });
  }
}

// E009: reserved — previously used for provider env-var check; superseded by E017.

// E017: every enabled providers.<name> section MUST have its env_var present in the environment.
// E018: an enabled provider's env_var value must not be a placeholder literal.
// W040: auth_mode = "oauth" is only honoured for providers whose CLI ships an OAuth flow.
const PLACEHOLDER_RE = /^(change[-_]?this|your[-_]?key[-_]?here|sk[-_]?xxx+|AKIA[A-Z0-9]{12}EXAMPLE|<[^>]+>|PLACEHOLDER|TODO)$/i;
// gemini: the Antigravity CLI's Google sign-in persists on a named volume (ADR-2214).
const OAUTH_CAPABLE_PROVIDERS = new Set(['anthropic', 'gemini', 'openai', 'zai']);

for (const [name, provConf] of Object.entries(providers)) {
  if (!provConf || provConf.enabled !== true) continue;

  // env_var is optional for providers like ollama that don't need an API key.
  // Skip credential checks entirely when env_var is not declared.
  const envVar = provConf.env_var;
  if (!envVar) continue;
  const envValue = process.env[envVar];
  const authMode = provConf.auth_mode || 'api_key';

  // W040 — oauth requested on a provider whose CLI has no in-container OAuth
  // flow. The setting is silently ignored at runtime (the CLI will still need
  // the env var) and E017 will still fire below if env_var is unset, so this
  // is purely an advisory that the auth_mode value is dead config.
  if (authMode === 'oauth' && !OAUTH_CAPABLE_PROVIDERS.has(name)) {
    warnings.push({
      code: 'W040',
      message: `W040: provider "${name}" has auth_mode="oauth" but no in-container OAuth CLI is wired up; the setting is ignored and ${envVar} still needs to be set (E017 will fire if it isn't). Supported oauth providers: ${[...OAUTH_CAPABLE_PROVIDERS].sort().join(', ')}.`
    });
  }

  const honourOAuth = authMode === 'oauth' && OAUTH_CAPABLE_PROVIDERS.has(name);

  // E017 — must be set (non-empty), unless oauth defers credentials to runtime CLI login.
  // Demoted to warning: env vars are deployment-specific and unavailable in CI.
  if (!envValue) {
    if (!honourOAuth) {
      warnings.push({
        code: 'W017',
        message: `W017: provider "${name}" is enabled but env var "${envVar}" is not set (set auth_mode="oauth" if this provider's CLI handles login itself)`
      });
    }
  } else if (PLACEHOLDER_RE.test(envValue.trim())) {
    // E018 — value looks like a placeholder. The previous `.env.example`
    // carve-out tested the manifest filename (which is always agentbox.toml,
    // not .env.example) and never matched, so it's been dropped — placeholder
    // env vars always trip E018 now.
    errors.push({
      code: 'E018',
      message: `E018: provider "${name}" env var "${envVar}" contains a placeholder value — replace it with a real credential`
    });
  }
}

// E010: desktop.enabled=true forbids any profile marked headless_only=true.
// Profile files are read from $WORKSPACE/profiles/*/profile.toml when desktop is enabled.
// ADR-2066: the literal /workspace is retired; the root follows $WORKSPACE and
// falls back to /home/devuser/workspace (same rule as nostr-bridge loadSigner).
if (desktop.enabled === true) {
  const profilesRoot = path.join(process.env.WORKSPACE || '/home/devuser/workspace', 'profiles');
  if (fs.existsSync(profilesRoot)) {
    let profileDirs = [];
    try {
      profileDirs = fs.readdirSync(profilesRoot);
    } catch (_) {}
    for (const pd of profileDirs) {
      const pfile = path.join(profilesRoot, pd, 'profile.toml');
      if (fs.existsSync(pfile)) {
        try {
          const pconf = TOML.parse(fs.readFileSync(pfile, 'utf8'));
          if (pconf.headless_only === true) {
            errors.push({
              code: 'E010',
              message: `E010: desktop.enabled is true but profile "${pd}" is marked headless_only=true`
            });
          }
        } catch (_) {}
      }
    }
  }
}

// E011 retired 2026-04-25.
// Was: every enabled skill must resolve to a known skill in the corpus.
// Unreachable in practice: the schema already declares every skill key
// under skills.* with `additionalProperties: false`, so AJV E016 catches
// unknown skill keys before this semantic block runs. The hardcoded
// KNOWN_SKILLS snapshot also drifted from the actual skills corpus over
// time, producing false positives for newly-added skills. Replacement
// idea: have the rule consume `nix build .#skills` artefact at validate
// time. Until that lands, retire the rule rather than ship a dead check.

// W012: federation.mode="client" with any local-* adapter is legitimate for
// graceful-degrade testing but worth flagging. Recategorised from E012 to
// W012 in 2026-04-25 — the docstring always called this a warning, but the
// rule was pushing to errors[] and forcing a non-zero exit which made every
// federated negative test cascade noise.
if (federation.mode === 'client') {
  const localAdapters = Object.entries(adapters).filter(([, v]) => typeof v === 'string' && v.startsWith('local-')).map(([k]) => k);
  if (localAdapters.length > 0) {
    warnings.push({
      code: 'W012',
      message: `W012: federation.mode is "client" but adapter(s) [${localAdapters.join(', ')}] use local-* implementation; allowed for graceful-degrade testing but flagged`
    });
  }
}

// E013: observability.metrics_port MUST NOT collide with other known ports.
// Labels match what supervisorctl status / docker ps would print, so the
// collision message names what the operator will actually find listening.
const RESERVED_PORTS = {
  5901: 'desktop VNC (x11vnc)',
  8080: 'code-server',
  8484: 'solid-pod-rs',
  9090: 'management-api'
};
if (observability.metrics_port !== undefined) {
  const mp = observability.metrics_port;
  if (RESERVED_PORTS[mp]) {
    errors.push({
      code: 'E013',
      message: `E013: observability.metrics_port ${mp} collides with ${RESERVED_PORTS[mp]}`
    });
  }
}

// E014 retired — `sovereign_mesh.telegram_mirror` and its CTM_BOT_TOKEN /
// CTM_TELEGRAM_CHAT_ID env vars were removed when the Telegram mirror was
// replaced by the pure-Nostr mobile bridge (embedded relay + nostr-pod-bridge).
// The mobile path carries no deployment-specific secret in the manifest.

// E015 retired — `sovereign_mesh.jss_rust_backend` was a placeholder for a
// `jss-rust` Nix flake input that was never declared. The Rust pod adoption
// landed as solid-pod-rs (ADR-010) instead, wired through lib/solid-pod-rs.nix.
// The schema property is gone; the field is silently ignored if old manifests
// still contain it (caught by E016 at the schema layer).

// ─── E035-E038: consultant-tier coherence (ADR-011 / PRD-005) ─────────────────
//
// E035 — every consultants.<name>.enabled=true requires the matching
//        providers.<provider>.enabled=true (so the credential env var is
//        present at boot per E017).
// E036 — any consultants.<name>.enabled=true requires consultants.enabled=true
//        (master gate); avoids accidentally shipping a consultant in the
//        image while the dispatcher is off.
// E037 — consultants.codex requires toolchains.codex;
//        consultants.antigravity requires toolchains.antigravity_cli;
//        consultants.zai requires toolchains.claude (the claude-zai wrapper
//        is bundled with that toolchain — without it `claude-zai` isn't on
//        PATH inside the container).
//        consultants.{perplexity,deepseek} talk over raw HTTP and have no
//        toolchain gate.
// W038 — intelligence_signal needs a writable target dir at runtime.
{
  const consultants = manifest.consultants || {};
  const consultantToProvider = {
    codex:         'openai',
    antigravity:   'gemini',
    zai:           'zai',
    perplexity:    'perplexity',
    deepseek:      'deepseek',
  };
  const consultantToToolchain = {
    codex:        'codex',
    antigravity:  'antigravity_cli',
    zai:          'claude',
  };
  const tcCfg = manifest.toolchains || {};

  const subConsultants = ['codex', 'antigravity', 'zai', 'perplexity', 'deepseek'];
  let anySubEnabled = false;

  for (const sub of subConsultants) {
    const c = consultants[sub] || {};
    if (c.enabled !== true) continue;
    anySubEnabled = true;

    // E035 — provider gate
    const providerName = consultantToProvider[sub];
    const provCfg = (providers[providerName] || {});
    if (provCfg.enabled !== true) {
      errors.push({
        code: 'E035',
        message: `E035: consultants.${sub}.enabled=true requires providers.${providerName}.enabled=true (so the env var is present at boot — see E017)`
      });
    }

    // E037 — toolchain gate (only for the CLI-spawning consultants)
    const tcName = consultantToToolchain[sub];
    if (tcName && tcCfg[tcName] !== true) {
      errors.push({
        code: 'E037',
        message: `E037: consultants.${sub}.enabled=true requires toolchains.${tcName}=true (the binary that consultants.${sub} spawns)`
      });
    }
  }

  // E036 — master-gate coherence
  if (anySubEnabled && consultants.enabled !== true) {
    errors.push({
      code: 'E036',
      message: 'E036: at least one consultants.<name>.enabled=true but consultants.enabled=false (set the master gate first)'
    });
  }

  // W038 — intelligence_signal needs a writable target dir. Degraded-runtime
  // condition rather than a config error: the image still builds, the
  // consultants still answer, only the SONA-feedback signals get dropped.
  // Recategorised from E038 to W038 in 2026-04-25.
  if (consultants.intelligence_signal === true && consultants.enabled === true) {
    if (!process.env.AGENTBOX_INTELLIGENCE_DIR && !process.env.WORKSPACE) {
      warnings.push({
        code: 'W038',
        message: 'W038: consultants.intelligence_signal=true but neither AGENTBOX_INTELLIGENCE_DIR (preferred) nor WORKSPACE is set; signal files will be silently dropped at runtime'
      });
    }
  }
}

// ─── E032-E033: solid-pod-rs first-class pod server (ADR-010) ─────────────────
//
// E032 — adapters.pods="local-solid-rs" requires the filesystem backend to
//        have a writable path. Emitted as E021-style exception-missing error
//        when [security.exceptions.solid-pod-rs] is absent.
// E033 — integrations.solid_pod_rs.enable_dpop_cache=true requires
//        enable_oidc=true (DPoP is OIDC-only).
// (W034, the local-jss deprecation warning, was retired 2026-04-25 along
//  with the legacy stub; the schema enum no longer accepts local-jss.)
{
  const pods = (manifest.adapters || {}).pods;
  const sp   = (manifest.integrations || {}).solid_pod_rs || {};

  if (pods === 'local-solid-rs') {
    // E032 is handled structurally by the E021 exception-coherence check
    // (isFeatureActive('solid-pod-rs') returns true when pods=local-solid-rs,
    // so the validator will emit E021 if the exception block is missing).
    if (sp.enable_dpop_cache === true && sp.enable_oidc !== true) {
      errors.push({
        code: 'E033',
        message: 'E033: integrations.solid_pod_rs.enable_dpop_cache=true requires enable_oidc=true (DPoP is OIDC-only)'
      });
    }
  }

  // local-jss was removed 2026-04-25; the schema enum no longer accepts it,
  // so the AJV schema check raises E016 on any legacy manifest before this
  // semantic block runs. Nothing to do here.
}

// ─── E026-E031 / W030: embedded Nostr relay coherence (ADR-009) ───────────────
//
// E026 — sovereign_mesh.relay.enabled=true requires sovereign_mesh.enabled=true
//        OR sovereign_mesh.solid_pod=true (pod bridging needs one of them).
// E027 — implementation="external" requires federation.mode="client" and
//        federation.external_url populated.
// E028 — port must not collide with RESERVED_PORTS, observability.metrics_port,
//        or privacy_filter.port.
// E029 — bind="0.0.0.0" without expose=true is a wiring error (bound inside
//        container, unreachable from host — silent hole).
// W030 — ingress_policy="open" raises a warning (always correctable, never
//        silent) — exits non-zero per project convention for all W-codes.
// E031 — allow_nip04=true raises a warning (prefer NIP-17 sealed DMs).
{
  const relay = (sovereignMesh.relay) || {};
  if (relay.enabled === true) {
    if (sovereignMesh.enabled !== true && sovereignMesh.solid_pod !== true) {
      errors.push({
        code: 'E026',
        message: 'E026: sovereign_mesh.relay.enabled=true requires sovereign_mesh.enabled=true or sovereign_mesh.solid_pod=true'
      });
    }

    const impl = relay.implementation || 'nostr-rs-relay';
    if (impl === 'external') {
      if (federation.mode !== 'client' || !federation.external_url) {
        errors.push({
          code: 'E027',
          message: 'E027: sovereign_mesh.relay.implementation="external" requires federation.mode="client" and federation.external_url'
        });
      }
    }

    const relayPort = relay.port;
    const pfPort = (manifest.privacy_filter || {}).port;
    const spPort = ((manifest.integrations || {}).solid_pod_rs || {}).port;
    if (relayPort !== undefined) {
      if (RESERVED_PORTS[relayPort]) {
        errors.push({
          code: 'E028',
          message: `E028: sovereign_mesh.relay.port ${relayPort} collides with ${RESERVED_PORTS[relayPort]}`
        });
      }
      if (observability.metrics_port !== undefined && relayPort === observability.metrics_port) {
        errors.push({
          code: 'E028',
          message: `E028: sovereign_mesh.relay.port ${relayPort} collides with observability.metrics_port`
        });
      }
      if (pfPort !== undefined && relayPort === pfPort) {
        errors.push({
          code: 'E028',
          message: `E028: sovereign_mesh.relay.port ${relayPort} collides with privacy_filter.port`
        });
      }
      if (spPort !== undefined && relayPort === spPort) {
        errors.push({
          code: 'E028',
          message: `E028: sovereign_mesh.relay.port ${relayPort} collides with integrations.solid_pod_rs.port`
        });
      }
    }

    if (relay.bind === '0.0.0.0' && relay.expose !== true) {
      errors.push({
        code: 'E029',
        message: 'E029: sovereign_mesh.relay.bind="0.0.0.0" without expose=true — bound inside container but unreachable from host'
      });
    }

    // W030 escalates to E030 when the relay is wide-open AND federation is
    // bidirectional — the combination is an unbounded ingress path that the
    // operator probably didn't intend (added 2026-04-25; closes a gap noted
    // by the QE audit).
    const fanout = relay.external_fanout;
    if (relay.ingress_policy === 'open' && fanout === 'bidirectional') {
      errors.push({
        code: 'E030',
        message: 'E030: sovereign_mesh.relay.ingress_policy="open" combined with external_fanout="bidirectional" creates an unbounded ingress path; tighten ingress_policy to "allowlist" or "signed-only"'
      });
    } else if (relay.ingress_policy === 'open') {
      warnings.push({
        code: 'W030',
        message: 'W030: sovereign_mesh.relay.ingress_policy="open" — relay will accept writes from any client; prefer "allowlist" or "signed-only"'
      });
    }

    // W039: allowlist with an empty allowed_pubkeys is the ADR-2012 DENY-ALL
    // policy, not a soft default. There is NO local-npub fallback in either
    // backend — the earlier wording described behaviour no code implements:
    //   * embedded pod_bridge — publisher admission runs at the relay boundary,
    //     so every remote author is refused with a NIP-20 `blocked:` OK before
    //     the event is stored, broadcast or acknowledged, and nothing reaches
    //     the pod inbox. The agent's own locally-signed egress (session
    //     summaries, project digests) is unaffected: it is not a remote
    //     publisher and is persisted to the pod directly.
    //   * standalone nostr-rs-relay — the generated config emits an explicit
    //     empty `pubkey_whitelist`, which rejects EVERY author including the
    //     local key.
    // Still a warning, not an error: deny-all is a legitimate posture for a
    // relay with no peers yet. It is flagged because it is far more often a
    // half-finished switch to allowlist than a deliberate lockdown.
    if (relay.ingress_policy === 'allowlist'
        && (!Array.isArray(relay.allowed_pubkeys) || relay.allowed_pubkeys.length === 0)) {
      warnings.push({
        code: 'W039',
        message: 'W039: sovereign_mesh.relay.ingress_policy="allowlist" with an empty allowed_pubkeys is DENY-ALL (ADR-2012) — every remote publisher is rejected at the relay boundary and nothing reaches the pod inbox; there is no local-npub fallback (the standalone nostr-rs-relay backend rejects the local key too, while the embedded bridge still publishes its own egress). Populate allowed_pubkeys, or set ingress_policy="signed-only" to accept any validly signed author'
      });
    }

    if (relay.allow_nip04 === true) {
      warnings.push({
        code: 'W031',
        message: 'W031: sovereign_mesh.relay.allow_nip04=true — NIP-04 legacy DMs leak metadata; prefer NIP-17 sealed gift-wrap (kind 1059) where possible'
      });
    }
  }
}

// ─── E079: scheduled diagram review (ADR-2131) ───────────────────────────────
//
// E079 — a repo is not an absolute path, or a cron expression is not five fields. The
//        wrapper would fall back to the default schedule, so a typo would silently run
//        on a schedule nobody chose. An empty repos list is valid: it means auto-discover
//        under $WORKSPACE, so enabled with no repos is not a warning.
{
  const dr = manifest.diagram_review || {};
  const repos = Array.isArray(dr.repos) ? dr.repos : [];
  const badRepos = repos.filter((r) => typeof r !== 'string' || !r.startsWith('/'));
  if (badRepos.length) {
    errors.push({
      code: 'E079',
      message: `E079: [diagram_review].repos must be absolute paths (or empty to auto-discover); offending: ${badRepos.map((r) => JSON.stringify(String(r).slice(0, 40))).join(', ')}`,
    });
  }
  for (const key of ['glm_triage_cron', 'glm_review_cron']) {
    if (dr[key] !== undefined && !(typeof dr[key] === 'string' && /^[0-9A-Za-z*/,?-]+( [0-9A-Za-z*/,?-]+){4}$/.test(dr[key]))) {
      errors.push({ code: 'E079', message: `E079: [diagram_review].${key} must be a five-field cron expression (got ${JSON.stringify(dr[key])})` });
    }
  }
}

// ─── E080 + W077: idle Cargo target sweeper (ADR-2138) ───────────────────────
//
// E080 — roots or exclude holds a non-absolute path. The sweeper drops it silently, so a
//        relative root would mean the sweep quietly covers less than the operator wrote.
// W077 — enabled=true with roots overlapping nothing it may touch: a root that is itself
//        excluded, so every pass is a no-op.
{
  const tg = (manifest.resources || {}).target_gc || {};
  for (const key of ['roots', 'exclude']) {
    const list = Array.isArray(tg[key]) ? tg[key] : [];
    const bad = list.filter((p) => typeof p !== 'string' || !p.startsWith('/'));
    if (bad.length) {
      errors.push({
        code: 'E080',
        message: `E080: [resources.target_gc].${key} must be absolute paths; offending: ${bad.map((p) => JSON.stringify(String(p).slice(0, 40))).join(', ')}`,
      });
    }
  }
  const roots = Array.isArray(tg.roots) ? tg.roots.filter((p) => typeof p === 'string') : [];
  const excl = Array.isArray(tg.exclude) ? tg.exclude.filter((p) => typeof p === 'string') : [];
  const under = (p, base) => p === base || p.startsWith(base.replace(/\/$/, '') + '/');
  if (tg.enabled === true && roots.length > 0 && roots.every((r) => excl.some((x) => under(r, x)))) {
    warnings.push({
      code: 'W077',
      message: '[resources.target_gc].enabled is true but every root is excluded — [program:target-gc] will never remove anything',
    });
  }
}

// ─── E078 + W075: forum governance → corpus (ADR-2109) ───────────────────────
//
// E078 — [sovereign_mesh.forum_governance].relay_url, when set, must be a
//        ws:// or wss:// URL, and every signer must be a 64-char lowercase hex
//        pubkey. The roster is the whole authority model for a corpus write; a
//        malformed entry is dropped at runtime, so a typo would silently
//        narrow (or empty) it.
// W075 — exactly one of relay_url / signers is set: the forum subscription
//        stays off. (signers alone still admits matching decisions arriving on
//        the loopback relay; relay_url alone admits nothing.)
{
  const fg = sovereignMesh.forum_governance || {};
  const relayUrl = typeof fg.relay_url === 'string' ? fg.relay_url.trim() : '';
  const signers = Array.isArray(fg.signers) ? fg.signers : [];
  if (relayUrl && !/^wss?:\/\/\S+$/.test(relayUrl)) {
    errors.push({
      code: 'E078',
      message: `E078: [sovereign_mesh.forum_governance].relay_url must be a ws:// or wss:// URL (got ${JSON.stringify(fg.relay_url)})`,
    });
  }
  const bad = signers.filter((k) => typeof k !== 'string' || !/^[0-9a-f]{64}$/.test(k));
  if (bad.length) {
    errors.push({
      code: 'E078',
      message: `E078: [sovereign_mesh.forum_governance].signers must be 64-char lowercase hex pubkeys (npub is not accepted); offending: ${bad.map((k) => JSON.stringify(String(k).slice(0, 20))).join(', ')}`,
    });
  }
  if (Boolean(relayUrl) !== (signers.length > 0)) {
    warnings.push({
      code: 'W075',
      message: `W075: [sovereign_mesh.forum_governance] has ${relayUrl ? 'a relay_url but no signers' : 'signers but no relay_url'} — the forum governance subscription stays off until both are set`,
    });
  }
}

// ─── E065 + W065: mobile bridge egress (session-summary phone mirror) ────────
//
// E065 — [sovereign_mesh.mobile_bridge].enabled=true requires the embedded relay
//        to be on AND to accept kind 30840. The egress path signs a kind-30840
//        session-summary and dual-writes it to the pod *and* publishes it to the
//        relay for the live phone view; if the relay is off or 30840 is not in
//        allowed_kinds the publish is silently rejected at ingest.
// W065 — mobile_bridge.enabled=true without an operator pubkey: the phone has no
//        NIP-26 delegator, so the operator must add the device pubkey to
//        relay.allowed_pubkeys directly for inbound to work.
{
  const mb = (sovereignMesh.mobile_bridge) || {};
  if (mb.enabled === true) {
    const relay = sovereignMesh.relay || {};
    const kinds = Array.isArray(relay.allowed_kinds) ? relay.allowed_kinds : [];
    if (relay.enabled !== true || !kinds.includes(30840)) {
      errors.push({
        code: 'E065',
        message: 'E065: [sovereign_mesh.mobile_bridge].enabled=true requires sovereign_mesh.relay.enabled=true and 30840 in sovereign_mesh.relay.allowed_kinds (the kind-30840 session-summary is dual-written to the pod and published to the relay)'
      });
    }
    const operatorPubkey = (sovereignMesh.operator && sovereignMesh.operator.pubkey_hex) || '';
    if (!operatorPubkey
        && (!Array.isArray(relay.allowed_pubkeys) || relay.allowed_pubkeys.length === 0)) {
      warnings.push({
        code: 'W065',
        message: 'W065: [sovereign_mesh.mobile_bridge].enabled=true without [sovereign_mesh.operator].pubkey_hex — the phone has no NIP-26 delegator; add the device pubkey to sovereign_mesh.relay.allowed_pubkeys for inbound to work'
      });
    }
  }
}

// ─── E055-E057 + W058: multi-tenant did:nostr pods (ADR-017 / PRD-007) ───────
//
// Note: the original ADR-017 draft reserved E034-E036+W037 but those codes are
// already taken by the consultants block (see lines 391-404). Next free
// contiguous slot is E055/E056/E057+W058 (E054 is the highest used code).
//
// E055 — [sovereign_mesh.multi_user].enabled=true requires sovereign_mesh.solid_pod=true.
//        Per-user pods are stored in solid-pod-rs trees; without the pod
//        backend there is nothing to multi-tenant.
// E056 — provisioning_policy="invite-only" requires invite_kind to be a valid
//        Nostr event kind (0 ≤ kind ≤ 65535). Default 30910.
// E057 — provisioning_policy="open" requires max_users > 0. Open signup
//        without a cap is an unbounded resource sink.
// W058 — provisioning_policy="open" raises a warning: any successfully
//        AUTH'd pubkey gets a pod (homelab / open-signup mode). Operators
//        should prefer "invite-only" until PRD-008 quota work lands.
{
  const mu = (sovereignMesh.multi_user) || {};
  if (mu.enabled === true) {
    if (sovereignMesh.solid_pod !== true) {
      errors.push({
        code: 'E055',
        message: 'E055: [sovereign_mesh.multi_user].enabled=true requires sovereign_mesh.solid_pod=true (per-user pods need the pod backend)'
      });
    }

    const policy = mu.provisioning_policy || 'closed';
    if (policy !== 'closed' && policy !== 'invite-only' && policy !== 'open') {
      errors.push({
        code: 'E056',
        message: `E056: [sovereign_mesh.multi_user].provisioning_policy="${policy}" is not a recognised value (expected closed | invite-only | open)`
      });
    }

    if (policy === 'invite-only') {
      const inviteKind = mu.invite_kind;
      const validKind = Number.isInteger(inviteKind) && inviteKind >= 0 && inviteKind <= 65535;
      if (!validKind) {
        errors.push({
          code: 'E056',
          message: `E056: [sovereign_mesh.multi_user].provisioning_policy="invite-only" requires invite_kind to be a valid Nostr kind (integer in 0..65535); got ${JSON.stringify(inviteKind)}`
        });
      }
    }

    if (policy === 'open') {
      const cap = mu.max_users;
      if (!Number.isInteger(cap) || cap <= 0) {
        errors.push({
          code: 'E057',
          message: `E057: [sovereign_mesh.multi_user].provisioning_policy="open" requires max_users > 0 (open signup without a cap is an unbounded sink); got ${JSON.stringify(cap)}`
        });
      }
      warnings.push({
        code: 'W058',
        message: 'W058: [sovereign_mesh.multi_user].provisioning_policy="open" — any successfully-AUTH\'d pubkey gets a pod; prefer "invite-only" until PRD-008 per-user quotas land'
      });
    }
  }
}

// ─── E059-E062 + W063: [sovereign_mesh.git] coherence (JSS #471, alpha.12) ───
//
// E059 — git.enabled=true requires sovereign_mesh.solid_pod=true (git repos live
//         inside pod directories; no pod backend means no pod directory to init).
// E060 — git.enabled=true requires the git binary to be reachable; checked by
//         testing git --version at startup. This is a static warning only —
//         the validator cannot spawn subprocesses, so the rule emits W063
//         instead of E060 when git presence cannot be verified at validate time.
// E061 — git.http_route_prefix must start with "/" if set.
// E062 — git.max_push_mb must be a positive integer if set.
// W063 — git.enabled=true but git binary may not be present in the container.
//
// Next free: E064.
{
  const sgit = (manifest.sovereign_mesh || {}).git || {};
  const smesh = manifest.sovereign_mesh || {};

  if (sgit.enabled === true) {
    // E059: solid_pod must be active.
    if (!smesh.solid_pod) {
      errors.push({
        code: 'E059',
        message: 'E059: [sovereign_mesh.git].enabled=true requires sovereign_mesh.solid_pod=true (git repos live inside pod directories)'
      });
    }

    // E061: http_route_prefix must start with "/".
    const prefix = sgit.http_route_prefix;
    if (prefix !== undefined && (typeof prefix !== 'string' || !prefix.startsWith('/'))) {
      errors.push({
        code: 'E061',
        message: `E061: [sovereign_mesh.git].http_route_prefix must start with "/" if set; got ${JSON.stringify(prefix)}`
      });
    }

    // E062: max_push_mb must be a positive integer if set.
    const maxPush = sgit.max_push_mb;
    if (maxPush !== undefined && (!Number.isInteger(maxPush) || maxPush <= 0)) {
      errors.push({
        code: 'E062',
        message: `E062: [sovereign_mesh.git].max_push_mb must be a positive integer if set; got ${JSON.stringify(maxPush)}`
      });
    }

    // W063: git binary presence advisory (cannot verify at validate time).
    warnings.push({
      code: 'W063',
      message: 'W063: [sovereign_mesh.git].enabled=true — ensure the git binary and git-http-backend CGI are installed in the container (alpha.12 auto-init uses tokio::process::Command)'
    });
  }
}

// ─── E022-E025: privacy filter coherence (ADR-008) ────────────────────────────
//
// E022 — privacy_filter.enabled=true requires mode != "off".
// E023 — privacy_filter.mode="local-gpu" requires gpu.backend != "none".
// E024 — privacy_filter.dtype="q4" requires mode="local-cpu".
// E025 — privacy_filter.port must not collide with RESERVED_PORTS or
//        observability.metrics_port.
{
  const pf = manifest.privacy_filter || {};
  if (pf.enabled === true) {
    const explicitMode = pf.mode;
    const mode = explicitMode || "off";
    if (mode === "off") {
      const cause = explicitMode === undefined
        ? 'mode is unset (defaults to "off")'
        : 'mode="off"';
      errors.push({
        code: 'E022',
        message: `E022: privacy_filter.enabled=true but ${cause} — set privacy_filter.mode to "local-gpu" or "local-cpu"`
      });
    }
    if (mode === 'local-gpu' && (gpu.backend === undefined || gpu.backend === 'none')) {
      errors.push({
        code: 'E023',
        message: `E023: privacy_filter.mode="local-gpu" requires gpu.backend != "none" (got "${gpu.backend || 'unset'}")`
      });
    }
    if ((pf.dtype || 'bf16') === 'q4' && mode !== 'local-cpu') {
      errors.push({
        code: 'E024',
        message: `E024: privacy_filter.dtype="q4" requires mode="local-cpu" (got "${mode}")`
      });
    }
    const pfPort = pf.port;
    const spPortPf = ((manifest.integrations || {}).solid_pod_rs || {}).port;
    if (pfPort !== undefined) {
      if (RESERVED_PORTS[pfPort]) {
        errors.push({
          code: 'E025',
          message: `E025: privacy_filter.port ${pfPort} collides with ${RESERVED_PORTS[pfPort]}`
        });
      }
      if (observability.metrics_port !== undefined && pfPort === observability.metrics_port) {
        errors.push({
          code: 'E025',
          message: `E025: privacy_filter.port ${pfPort} collides with observability.metrics_port`
        });
      }
      if (spPortPf !== undefined && pfPort === spPortPf) {
        errors.push({
          code: 'E025',
          message: `E025: privacy_filter.port ${pfPort} collides with integrations.solid_pod_rs.port`
        });
      }
    }
  }

  // W041 — dead-config check. privacy_filter.policy.<slot> declares fail-open
  // / fail-closed semantics that only matter when the filter is actually
  // running. If enabled=false but any policy slot carries a non-default value,
  // the operator probably forgot the master gate.
  if (pf.enabled !== true && pf.policy && typeof pf.policy === 'object') {
    const nonDefault = Object.entries(pf.policy)
      .filter(([_, v]) => typeof v === 'string' && v !== 'off')
      .map(([slot]) => slot);
    if (nonDefault.length > 0) {
      warnings.push({
        code: 'W041',
        message: `W041: privacy_filter.enabled is false but policy slot(s) [${nonDefault.join(', ')}] declare non-default values; the policy is dead config until you set privacy_filter.enabled=true`
      });
    }
  }
}

// E019: [toolchains].cuda=true requires [gpu].backend="local-cuda"
// Having a CUDA toolchain without a CUDA-capable GPU backend is a misconfiguration
// that would produce a broken image (CUDA libraries present but no GPU access path).
{
  const toolchains = manifest.toolchains || {};
  if (toolchains.cuda === true) {
    if (gpu.backend !== 'local-cuda') {
      errors.push({
        code: 'E019',
        message: `E019 [toolchains.cuda]=true requires [gpu.backend]="local-cuda"`
      });
    }
  }
}

// ─── E020 / E021: security exception coherence ────────────────────────────────
//
// Each [security.exceptions.<name>] key must correspond to an enabled feature
// gate (E020 error when the feature is OFF but an exception block is present).
//
// E021 is the inverse: a feature that has a known exception mapping is enabled
// but no exception block is declared — the hardened baseline may be inadequate.
// Renamed from W021 in 2026-04-25 to match the blocking semantic; W021 was
// always pushed to errors[] but the W-prefix mislabelled it as advisory.
//
// Authoritative feature→exception mapping table:
//   exception name        │ feature is active when
//   ──────────────────────┼────────────────────────────────────────────────────
//   desktop               │ desktop.enabled === true
//   gpu-rocm              │ gpu.backend === "ollama-rocm"
//   gpu-cuda              │ gpu.backend === "ollama-cuda" OR "local-cuda"
//   gaussian-splatting    │ skills.spatial_and_3d.gaussian_splatting === true
//   code-server           │ toolchains.code_server === true

const toolchains = manifest.toolchains || {};

function isFeatureActive(exceptionName) {
  switch (exceptionName) {
    case 'desktop':
      return desktop.enabled === true;
    case 'gpu-rocm':
      return gpu.backend === 'ollama-rocm';
    case 'gpu-cuda':
      return gpu.backend === 'ollama-cuda' || gpu.backend === 'local-cuda';
    case 'gaussian-splatting':
      return !!(skills.spatial_and_3d && skills.spatial_and_3d.gaussian_splatting === true);
    case 'code-server':
      return toolchains.code_server === true;
    case 'nostr-relay':
      return !!(sovereignMesh.relay && sovereignMesh.relay.enabled === true);
    case 'solid-pod-rs':
      return (manifest.adapters || {}).pods === 'local-solid-rs';
    case 'tailscale':
      return !!((manifest.networking || {}).tailscale === true);
    case 'consultants':
      return !!(manifest.consultants && manifest.consultants.enabled === true);
    default:
      return false;
  }
}

// Known exception names with documented feature gates (for W021).
const KNOWN_EXCEPTION_FEATURE_GATES = new Set([
  'desktop',
  'gpu-rocm',
  'gpu-cuda',
  'gaussian-splatting',
  'code-server',
  'nostr-relay',
  'solid-pod-rs',
  'tailscale',
  'consultants'
]);

const security = manifest.security || {};
const securityExceptions = (security.exceptions && typeof security.exceptions === 'object')
  ? security.exceptions
  : {};

// E020: declared exception block but corresponding feature not enabled.
for (const exceptionName of Object.keys(securityExceptions)) {
  if (!isFeatureActive(exceptionName)) {
    errors.push({
      code: 'E020',
      message: `E020: [security.exceptions.${exceptionName}] is declared but the corresponding feature gate is not enabled — remove the block or enable the feature`
    });
  }
}

// E021: feature enabled but documented exception block is missing.
// Emitted as an error (non-zero exit) because the hardened baseline may be
// silently broken at runtime without the exception delta applied.
for (const exceptionName of KNOWN_EXCEPTION_FEATURE_GATES) {
  if (isFeatureActive(exceptionName) && !securityExceptions[exceptionName]) {
    errors.push({
      code: 'E021',
      message: `E021: feature corresponding to [security.exceptions.${exceptionName}] is enabled but no exception block is declared — the hardened baseline may be inadequate for this feature`
    });
  }
}

// E016 is handled by AJV schema validation above (additionalProperties: false at every section).
// E017 and E018 are handled in the providers loop above.

// ─── Linked-data interchange (PRD-006 / ADR-012 / DDD-004) ───────────────────
//
// Rules E040–E049 enforce coherence of the [linked_data] section. The master
// gate [linked_data].enabled is off by default; surfaces are off until the
// operator opts in. Each rule has a matching contract test under
// tests/contract/linked-data/.

const linkedData = manifest.linked_data || {};
const ldEnabled = linkedData.enabled === true;
const ldGates = {
  pods:                  linkedData.pods                  || 'off',
  events:                linkedData.events                || 'off',
  credentials:           linkedData.credentials           || 'off',
  did_documents:         linkedData.did_documents         || 'off',
  provenance:            linkedData.provenance            || 'off',
  capability_descriptors: linkedData.capability_descriptors || 'off',
  skill_metadata:        linkedData.skill_metadata        || 'off',
  payments:              linkedData.payments              || 'off',
  memory_catalogue:      linkedData.memory_catalogue      || 'off',
  architecture_docs:     linkedData.architecture_docs     || 'off',
  http_meta:             linkedData.http_meta             || 'off',
};
const ldUserTouchingSurfaces = ['pods', 'events', 'provenance', 'payments'];
// `adapters` is already declared earlier in this file for the ADR-005
// validations; reuse it here rather than redeclaring.

// E040: any per-surface gate set on/emit requires master gate enabled.
for (const [surfaceKey, value] of Object.entries(ldGates)) {
  if (!ldEnabled && value !== 'off') {
    errors.push({
      code: 'E040',
      message: `E040: [linked_data].${surfaceKey} = "${value}" requires [linked_data].enabled = true (master gate)`,
    });
  }
}

if (ldEnabled) {
  // E041: pods surface requires the pods adapter to be local-solid-rs or external.
  if (ldGates.pods !== 'off') {
    if (adapters.pods !== 'local-solid-rs' && adapters.pods !== 'external') {
      errors.push({
        code: 'E041',
        message: `E041: [linked_data].pods = "${ldGates.pods}" requires adapters.pods ∈ {local-solid-rs, external} (got ${adapters.pods || 'unset'})`,
      });
    }
  }

  // E042: events surface requires the embedded relay (or external relay reach).
  if (ldGates.events !== 'off') {
    const relay = sovereignMesh.relay || {};
    if (relay.enabled !== true) {
      errors.push({
        code: 'E042',
        message: `E042: [linked_data].events = "${ldGates.events}" requires [sovereign_mesh.relay].enabled = true (the encoder reads from the relay's pod-bridge channel)`,
      });
    }
  }

  // E043: credentials and payments require JCS canonicalisation.
  const canon = linkedData.canonicalisation || 'jcs';
  if ((ldGates.credentials !== 'off' || ldGates.payments !== 'off') && canon !== 'jcs') {
    errors.push({
      code: 'E043',
      message: `E043: [linked_data].canonicalisation must be "jcs" when credentials or payments surface is enabled (got "${canon}")`,
    });
  }

  // E044: did_documents requires a Solid pod (the well-known is served via solid-pod-rs).
  if (ldGates.did_documents !== 'off') {
    if (sovereignMesh.solid_pod !== true) {
      errors.push({
        code: 'E044',
        message: `E044: [linked_data].did_documents = "${ldGates.did_documents}" requires sovereign_mesh.solid_pod = true (the DID Document is served via solid-pod-rs)`,
      });
    }
  }

  // E045: every operator-supplied context override must be a non-empty IRI.
  // Real catalogue-presence verification is a Nix-eval-time check; this is
  // the cheap manifest-level sanity check.
  const contextAliases = linkedData.contexts || {};
  for (const [prefix, iri] of Object.entries(contextAliases)) {
    if (typeof iri !== 'string' || iri.length === 0) {
      errors.push({
        code: 'E045',
        message: `E045: [linked_data.contexts].${prefix} must be a non-empty IRI`,
      });
    }
  }

  // E046: context_cache_mode = "off" requires every user-touching surface to be off.
  if (linkedData.context_cache_mode === 'off') {
    for (const surfaceKey of ldUserTouchingSurfaces) {
      if (ldGates[surfaceKey] !== 'off') {
        errors.push({
          code: 'E046',
          message: `E046: [linked_data].context_cache_mode = "off" is not allowed when [linked_data].${surfaceKey} = "${ldGates[surfaceKey]}" — runtime contexts must be cached`,
        });
        break;
      }
    }
  }

  // W047: fail-open + pods is dangerous (advisory).
  if (linkedData.unknown_context_policy === 'fail-open' && ldGates.pods === 'on') {
    warnings.push({
      code: 'W047',
      message: `W047: [linked_data].unknown_context_policy = "fail-open" with pods = "on" lets unverified context documents reach the pod read path; consider fail-closed`,
    });
  }

  // W048: linked-data on without privacy filter where user-touching surfaces are enabled.
  const pf = manifest.privacy_filter || {};
  if (pf.enabled !== true) {
    const anyUserTouching = ldUserTouchingSurfaces.some((s) => ldGates[s] !== 'off');
    if (anyUserTouching) {
      warnings.push({
        code: 'W048',
        message: `W048: [linked_data].enabled = true with user-touching surfaces (pods/events/provenance/payments) but [privacy_filter].enabled = false; redaction will not run before encoding`,
      });
    }
  }

  // E048: privacy_handoff.order must be "after" if declared.
  const ph = linkedData.privacy_handoff || {};
  if (ph.order !== undefined && ph.order !== 'after') {
    errors.push({
      code: 'E048',
      message: `E048: [linked_data.privacy_handoff].order must be "after" (the order is fixed in code; this manifest key is documentation only)`,
    });
  }

  // ── Viewer slot (S12, PRD-006 §15) ──────────────────────────────────────
  const viewer = (linkedData.viewer || {});
  const viewerMode = viewer.mode || 'off';

  // E050: viewer.mode != off requires master gate enabled (already covered
  // implicitly because viewer is under [linked_data], but we surface the
  // dependency explicitly to make operator errors more readable).
  if (viewerMode !== 'off' && !ldEnabled) {
    errors.push({
      code: 'E050',
      message: `E050: [linked_data.viewer].mode = "${viewerMode}" requires [linked_data].enabled = true`,
    });
  }

  // E051: external mode requires external_url.
  if (viewerMode === 'external' && !viewer.external_url) {
    errors.push({
      code: 'E051',
      message: 'E051: [linked_data.viewer].mode = "external" requires [linked_data.viewer].external_url',
    });
  }

  // E052: sri_hash, when present, must look like an SRI.
  if (viewer.sri_hash && !/^sha(256|384|512)-[A-Za-z0-9+/]+={0,2}$/.test(viewer.sri_hash)) {
    errors.push({
      code: 'E052',
      message: `E052: [linked_data.viewer].sri_hash must be sha-{256|384|512}-<base64>; got "${viewer.sri_hash}"`,
    });
  }

  // W053: any user-touching surface enabled but viewer off — operators
  // produce JSON-LD nobody can read interactively.
  if (viewerMode === 'off') {
    const anyUserTouching = ldUserTouchingSurfaces.some((s) => ldGates[s] !== 'off');
    if (anyUserTouching) {
      warnings.push({
        code: 'W053',
        message: 'W053: linked-data surfaces are emitting JSON-LD but [linked_data.viewer].mode = "off"; consider mode = "local-linkedobjects" for an interactive viewer at /lo/*',
      });
    }
  }

  // E054: mount_path must not collide with existing routes.
  if (viewer.mount_path) {
    const reserved = ['/v1', '/livez', '/ready', '/health', '/metrics', '/agent-events', '/comfyui', '/tasks'];
    if (reserved.some((r) => viewer.mount_path === r || viewer.mount_path.startsWith(r + '/'))) {
      errors.push({
        code: 'E054',
        message: `E054: [linked_data.viewer].mount_path = "${viewer.mount_path}" collides with a reserved management-api route prefix`,
      });
    }
  }

  // E049: did.method = "nostr" requires the did-nostr Cargo feature.
  // The feature is on by default in lib/solid-pod-rs.nix; we only check the
  // manifest's enable_did_nostr toggle here.
  const didCfg = linkedData.did || {};
  if (ldGates.did_documents !== 'off' && (didCfg.method || 'nostr') === 'nostr') {
    const sp = (manifest.integrations || {}).solid_pod_rs || {};
    if (sp.enable_did_nostr === false) {
      errors.push({
        code: 'E049',
        message: `E049: [linked_data].did_documents requires [integrations.solid_pod_rs].enable_did_nostr = true (the did-nostr resolver Cargo feature)`,
      });
    }
  }
}

// ─── E042/E043/W042/W044/W045: code-interpreter MCP (ADR-018 / PRD-008) ─────
//
// E042 — allow_pip_install=true requires pip_allowlist to be non-empty.
// E043 — enabled=true requires jupyter_client available (advisory — cannot
//         spawn subprocess; emit as W043 at validate time, promote to E043
//         at image build via `nix build .#pythonEnvCodeInterpreter` check).
// W042 — max_memory_mb < 128 warns that scientific packages need ≥200 MB.
// W044 — idle_timeout_s < 300 warns that short timeouts interrupt workflows.
// W045 — allow_pip_install=true without non-empty pip_allowlist is caught by
//         E042 as an error; W045 is the softer advisory when allow_pip_install
//         is false and pip_allowlist is populated (dead config, not an error).
{
  const ciCfg = (manifest.skills || {}).code_interpreter || {};
  if (ciCfg.enabled) {
    // E042
    if (ciCfg.allow_pip_install === true) {
      const allowlist = ciCfg.pip_allowlist;
      if (!Array.isArray(allowlist) || allowlist.length === 0) {
        errors.push({
          code: 'E042',
          message: 'E042: [skills.code_interpreter].allow_pip_install=true requires pip_allowlist to be a non-empty array (ADR-018 §Package install policy)',
        });
      }
    }
    // W042
    const maxMem = ciCfg.max_memory_mb;
    if (typeof maxMem === 'number' && maxMem < 128) {
      warnings.push({
        code: 'W042',
        message: `W042: [skills.code_interpreter].max_memory_mb=${maxMem} is very low; pandas, scipy, and matplotlib typically require ≥200 MB to import`,
      });
    }
    // W044
    const idleTimeout = ciCfg.idle_timeout_s;
    if (typeof idleTimeout === 'number' && idleTimeout < 300) {
      warnings.push({
        code: 'W044',
        message: `W044: [skills.code_interpreter].idle_timeout_s=${idleTimeout} is below 300 s; very short idle timeouts may interrupt long-running data workflows`,
      });
    }
    // W045 — pip_allowlist populated but allow_pip_install is off (dead config)
    if (!ciCfg.allow_pip_install) {
      const allowlist = ciCfg.pip_allowlist;
      if (Array.isArray(allowlist) && allowlist.length > 0) {
        warnings.push({
          code: 'W045',
          message: 'W045: [skills.code_interpreter].pip_allowlist is populated but allow_pip_install=false; the allowlist is dead config until allow_pip_install is set to true',
        });
      }
    }
  }
}

// ─── E044 / W043: experiential skill learning (ADR-019 / PRD-008) ────────────
//
// E044 — voyager_skill_library.enabled=true requires code_interpreter.enabled=true
//         (VerificationGate depends on KernelSession from kernel MCP).
// W043 — expel_lesson_extraction.enabled=true without code_interpreter is
//         accepted (lesson distillation does not require a KernelSession) but
//         noted: lesson quality for code tasks is lower without ExecutionTrace.
{
  const ciEnabled = !!((manifest.skills || {}).code_interpreter || {}).enabled;
  const voyagerEnabled = !!((manifest.skills || {}).voyager_skill_library || {}).enabled;
  const expelEnabled = !!((manifest.features || {}).expel_lesson_extraction || {}).enabled;

  if (voyagerEnabled && !ciEnabled) {
    errors.push({
      code: 'E044',
      message: 'E044: [skills.voyager_skill_library].enabled=true requires [skills.code_interpreter].enabled=true (VerificationGate depends on KernelSession — ADR-019 §Architecture)',
    });
  }
  if (expelEnabled && !ciEnabled) {
    warnings.push({
      code: 'W043',
      message: 'W043: [features.expel_lesson_extraction].enabled=true without [skills.code_interpreter].enabled=true is accepted but lesson quality for code tasks is lower without ExecutionTrace grounding (ADR-019 §Manifest gates)',
    });
  }
}

// ─── E070-E072 / W070: deepsec Security gate (ADR-2033) ──────────────────────
//
// E070 — [security.deepsec].enabled=true requires [toolchains].deepsec=true
//         (the gate script needs the baked `deepsec` CLI on PATH).
// E071 — model route pairing: model_auth=local + agent=claude requires
//         toolchains.claude_code; local + codex requires toolchains.codex;
//         local + pi is invalid; direct requires ai_provider anthropic|openai
//         and a non-empty ai_api_key_env; custom requires agent=pi,
//         ai_api_key_env and ai_base_url.
// E072 — ai_api_key_env must be an env-var NAME (schema pattern) and must not
//         look like a credential value.
// W070 — [toolchains].deepsec=true while [security.deepsec].enabled=false:
//         the binary is baked but the gate reports SKIPPED (78) on every run.
{
  const tc = manifest.toolchains || {};
  const ds = (manifest.security || {}).deepsec || {};
  const baked = tc.deepsec === true;
  if (ds.enabled === true) {
    if (!baked) {
      errors.push({
        code: 'E070',
        message: 'E070: [security.deepsec].enabled=true requires [toolchains].deepsec=true (the gate script executes the baked `deepsec` CLI — ADR-2033)',
      });
    }
    const agent = ds.agent || 'claude';
    const auth = ds.model_auth || 'local';
    const keyEnv = ds.ai_api_key_env || '';
    if (auth === 'local') {
      if (agent === 'claude' && tc.claude_code !== true) {
        errors.push({ code: 'E071', message: 'E071: [security.deepsec] model_auth="local" with agent="claude" requires [toolchains].claude_code=true (the logged-in `claude` CLI is the credential — ADR-2033)' });
      } else if (agent === 'codex' && tc.codex !== true) {
        errors.push({ code: 'E071', message: 'E071: [security.deepsec] model_auth="local" with agent="codex" requires [toolchains].codex=true (ADR-2033)' });
      } else if (agent === 'pi') {
        errors.push({ code: 'E071', message: 'E071: [security.deepsec] model_auth="local" supports agent="claude"|"codex" only; use model_auth="custom" for pi (ADR-2033)' });
      }
    } else if (auth === 'direct') {
      if (!['anthropic', 'openai'].includes(ds.ai_provider || '')) {
        errors.push({ code: 'E071', message: 'E071: [security.deepsec] model_auth="direct" requires ai_provider="anthropic"|"openai" (ADR-2033)' });
      }
      if (!keyEnv) {
        errors.push({ code: 'E071', message: 'E071: [security.deepsec] model_auth="direct" requires ai_api_key_env (the NAME of the env var holding the key — ADR-2033)' });
      }
    } else if (auth === 'custom') {
      if (agent !== 'pi' || !keyEnv || !ds.ai_base_url) {
        errors.push({ code: 'E071', message: 'E071: [security.deepsec] model_auth="custom" requires agent="pi", ai_api_key_env and ai_base_url (OpenAI-compatible endpoint such as the Loom façade — ADR-2033)' });
      }
    }
    if (keyEnv && /^(sk-|vck_|key-|[A-Za-z0-9+/=_-]{40,})$/.test(keyEnv)) {
      errors.push({ code: 'E072', message: 'E072: [security.deepsec].ai_api_key_env looks like a credential VALUE; it must be the NAME of an environment variable (ADR-2033 — never store secrets in the manifest)' });
    }
  } else if (baked) {
    warnings.push({
      code: 'W070',
      message: 'W070: [toolchains].deepsec=true bakes the deepsec CLI but [security.deepsec].enabled is not true — the visioncraft Security gate will exit 78 (SKIPPED) on every run (ADR-2033)',
    });
  }
}

// ─── E073 / W071: live skill router (ADR-2091, egress per ADR-2090) ──────────
//
// E073 — [skills.routing].router must be "jev" or "table"; any other value is
//         a typo that would silently land on the fallback and look like a
//         working router with a permanently slow judge.
// W071 — router="jev" with no TYPESAFE_API_KEY in the validating environment:
//         legal (the router fails open to the table on every turn) but the
//         operator asked for a judge and will not get one. Advisory only —
//         CI validates without the key by design.
{
  const rt = (manifest.skills || {}).routing || {};
  if (rt.router !== undefined && rt.router !== 'jev' && rt.router !== 'table') {
    errors.push({
      code: 'E073',
      message: `E073: [skills.routing].router must be "jev" or "table" (got "${rt.router}") — ADR-2091`,
    });
  }
  // ADR-2094: with the sovereign façade enabled the judge is LOCAL, so a
  // missing TYPESAFE_API_KEY is not a defect — warning about it would train
  // the operator to ignore W071 exactly when it still matters.
  // ADR-2139: likewise behind the proxy — the vendor key lives there (W076 names it).
  const ssoOn = Boolean(((manifest.features || {}).sovereign_system_one || {}).enabled)
    || Boolean((manifest.system_one || {}).enabled);
  if (rt.router === 'jev' && !ssoOn && !process.env.TYPESAFE_API_KEY) {
    warnings.push({
      code: 'W071',
      message: 'W071: [skills.routing].router="jev" but TYPESAFE_API_KEY is not set in this environment — the router will fail open to the routing table on every turn until the key is provided in .env (ADR-2091)',
    });
  }
}

// ─── E083: the per-project routing bypass (ADR-2090) ─────────────────────────
//
// E083 — [skills.routing].bypass_projects must be a list of absolute paths with no
//         whitespace, quotes, commas, colons or '#',
//         and no '[' or ']'. The list is projected as a PATH-style env value inlined
//         into a shell command, and a relative or malformed entry would silently fail to
//         protect the project it names. Brackets are forbidden because the shell
//         projector (entrypoint `_ab_toml_array`) and the JS fallback end a multi-line
//         array at the first ']' and strip '[': "/srv/p[1]" would project as "/srv/p1"
//         and silently drop every later entry (a privacy gate that fails open).
{
  const rt = (manifest.skills || {}).routing || {};
  if (rt.bypass_projects !== undefined) {
    const bad = !Array.isArray(rt.bypass_projects)
      ? [rt.bypass_projects]
      : rt.bypass_projects.filter((p) => typeof p !== 'string' || !/^\/[^\s'",:#\[\]]*$/.test(p));
    if (bad.length) {
      errors.push({
        code: 'E083',
        message: `E083: [skills.routing].bypass_projects must be a list of absolute paths without whitespace, quotes, commas, colons, brackets or '#'; offending: ${bad.map((p) => JSON.stringify(String(p).slice(0, 40))).join(', ')} — ADR-2090`,
      });
    }
  }
}
// ─── E084: the hook's candidate scope (ADR-2192) ────────────────────────────
//
// E084 — [skills.routing].scope must be "registered" or "all". The boot projects
//         only "all"; a typo would silently leave the hook on the registered set
//         while the manifest claims the whole tree.
{
  const rt = (manifest.skills || {}).routing || {};
  if (rt.scope !== undefined && rt.scope !== 'registered' && rt.scope !== 'all') {
    errors.push({
      code: 'E084',
      message: `E084: [skills.routing].scope must be "registered" or "all" (got ${JSON.stringify(rt.scope)}) — ADR-2192`,
    });
  }
}

// ─── E076 / W074: the local routing cascade and the judge's latency budget ───
// (ADR-2095 addendum 2026-09-23)
//
// E076 — [skills.routing].cascade must be a boolean and cascade_cutoff a number
//         in [0, 1]: it is a relative margin (s1-s2)/s1. Anything else would
//         silently fall back to the default cutoff and misreport the gate.
// W074 — the sovereign façade on the openjev engine with timeout_ms < 6000:
//         openjev's measured p50 is 4.9 s, so nearly every judge call from the
//         hook times out and fails open to no injection. The cascade answers
//         about half the turns locally, but the other half still need the budget.
{
  const rt = (manifest.skills || {}).routing || {};
  if (rt.cascade !== undefined && typeof rt.cascade !== 'boolean') {
    errors.push({
      code: 'E076',
      message: `E076: [skills.routing].cascade must be true or false (got ${JSON.stringify(rt.cascade)}) — ADR-2095`,
    });
  }
  if (rt.cascade_cutoff !== undefined
      && !(typeof rt.cascade_cutoff === 'number' && rt.cascade_cutoff >= 0 && rt.cascade_cutoff <= 1)) {
    errors.push({
      code: 'E076',
      message: `E076: [skills.routing].cascade_cutoff must be a number in [0, 1] (got ${JSON.stringify(rt.cascade_cutoff)}) — it is a relative margin (s1-s2)/s1 (ADR-2095)`,
    });
  }
  const sso = (manifest.features || {}).sovereign_system_one || {};
  const timeout = typeof rt.timeout_ms === 'number' ? rt.timeout_ms : 4000;
  // The judge is the openjev façade either directly (ADR-2094 gate) or behind the vendor-slot
  // proxy on the laya backend (ADR-2139), whose façade engine is the same key.
  const slot = manifest.system_one || {};
  const viaSlot = slot.enabled === true && (slot.backend === 'laya' || slot.backend === undefined);
  if (rt.router === 'jev' && (sso.enabled || viaSlot) && sso.engine === 'openjev' && timeout < 6000) {
    warnings.push({
      code: 'W074',
      message: `W074: [skills.routing].timeout_ms=${timeout} but the routing judge is the local openjev engine (measured p50 4.9 s) — most hook calls will time out and inject nothing; raise timeout_ms to >= 6000${rt.cascade ? '' : ' and consider cascade = true'} (ADR-2095)`,
    });
  }
}

// ─── E085: the routing confidence floor (ADR-2090 amendment) ─────────────────
//
// E085 — [skills.routing].min_confidence must be a number in [0, 1]; 0 is off. The value is
//         fitted to one judge's score scale, so an out-of-range value would silently floor
//         every pick (above 1) or mean nothing (below 0).
{
  const rt = (manifest.skills || {}).routing || {};
  if (rt.min_confidence !== undefined
      && !(typeof rt.min_confidence === 'number' && rt.min_confidence >= 0 && rt.min_confidence <= 1)) {
    errors.push({
      code: 'E085',
      message: `E085: [skills.routing].min_confidence must be a number in [0, 1] (got ${JSON.stringify(rt.min_confidence)}); 0 turns the floor off — ADR-2090 amendment`,
    });
  }
}

// ─── E077: routing teacher labels (ADR-2110, proposed) ───────────────────────
//
// E077 — [skills.routing].label_log must be a boolean, and label_embeddings_url must
//         resolve to a LAN or loopback host: the recorder embeds the user's prompt,
//         so a public embeddings endpoint would be egress of every prompt — exactly
//         what the label store exists to avoid. The hook refuses such a URL too.
{
  const rt = (manifest.skills || {}).routing || {};
  if (rt.label_log !== undefined && typeof rt.label_log !== 'boolean') {
    errors.push({
      code: 'E077',
      message: `E077: [skills.routing].label_log must be true or false (got ${JSON.stringify(rt.label_log)}) — ADR-2110`,
    });
  }
  if (rt.label_embeddings_url !== undefined && !isLocalEndpoint(String(rt.label_embeddings_url))) {
    errors.push({
      code: 'E077',
      message: `E077: [skills.routing].label_embeddings_url must be a LAN or loopback endpoint (got "${rt.label_embeddings_url}") — embedding a prompt off-LAN is prompt egress (ADR-2110)`,
    });
  }
}

// ─── E074 / W072: Jev compaction with fact rails (ADR-2093) ────────
//
// E074 — [features.jev_compaction].taint_tools must keep the email gateway
//         prefix: the email carve-out is the standing operator condition on
//         the egress decision, not a tunable.
// W072 — enabled=true with no TYPESAFE_API_KEY in the validating environment:
//         legal (factrail compacts on local fact rails, or hands over to the
//         built-in summary when fallback = "summary") but the operator asked for
//         Jev and will not get it. Advisory; CI has no key.
{
  const jc = (manifest.features || {}).jev_compaction || {};
  if (jc.enabled) {
    const tools = String(jc.taint_tools ?? 'mcp__email-gateway__');
    if (!tools.split(',').map((s) => s.trim()).includes('mcp__email-gateway__')) {
      errors.push({
        code: 'E074',
        message: 'E074: [features.jev_compaction].taint_tools must include "mcp__email-gateway__" — email never leaves to the compaction judge (ADR-2093 operator condition)',
      });
    }
    // Same reasoning as W071: the façade supplies the judge locally (ADR-2094).
    if (!process.env.TYPESAFE_API_KEY
        && !((manifest.features || {}).sovereign_system_one || {}).enabled
        && !(manifest.system_one || {}).enabled) {
      warnings.push({
        code: 'W072',
        message: `W072: [features.jev_compaction].enabled=true but TYPESAFE_API_KEY is not set in this environment — every compaction will run without Jev (${jc.fallback === 'summary' ? 'the built-in summary' : 'local fact rails'}) until the key is provided in .env (ADR-2093)`,
      });
    }
  }
}

// ─── E075 / W073: Sovereign System One façade (ADR-2094) ─────────────────────
//
// E075 — [features.sovereign_system_one].endpoint must resolve to a LAN or
//         loopback host. The façade has no cloud fallback by decision, and a
//         public endpoint here would quietly restore the egress ADR-2094 exists
//         to remove — while the operator believes the backend is local. This is
//         a sanity check on the manifest, NOT the locality proof: the email
//         fence keys off an explicit `backendLocal` boolean the caller passes
//         from resolved config, never off a URL string (ADR-2094 §5).
// W073 — enabled=true: both Jev consumers are repointed at the local façade, so
//         TYPESAFE_API_KEY is no longer on the path. Advisory, so the change of
//         backend is visible in the same place the egress warnings were.
//
// Deliberately NOT implemented here: a "sidecar unreachable" probe. Every other
// check in this file is a pure function of the manifest and the environment;
// opening a socket would make CI depend on a GPU host being up and would turn a
// config validator into a monitor. Reachability is `./agentbox.sh systemone
// health`, which is where an operator can act on it.
{
  const sso = (manifest.features || {}).sovereign_system_one || {};
  if (sso.enabled) {
    const endpoint = String(sso.endpoint ?? '');
    if (!isLocalEndpoint(endpoint)) {
      errors.push({
        code: 'E075',
        message: `E075: [features.sovereign_system_one].endpoint must be a LAN or loopback URL (got "${endpoint}") — the façade never forwards off-LAN and has no cloud fallback (ADR-2094 §4)`,
      });
    }
    warnings.push({
      code: 'W073',
      message: `W073: [features.sovereign_system_one].enabled=true — the skill router and Jev compaction are projected at ${endpoint || '<unset endpoint>'} (model "${sso.model ?? 'laya-typed-decisions'}"); TYPESAFE_API_KEY is no longer on the path. Verify the sidecar with ./agentbox.sh systemone health (ADR-2094)`,
    });
  }
}

/**
 * True when a URL's host is loopback, an RFC1918/CGNAT/link-local address, a
 * `.local`/`.internal` name, or a dotless hostname (a Docker service name such
 * as `systemone`). Anything else — including every public DNS name — is off-LAN
 * as far as this manifest is concerned.
 */
function isLocalEndpoint(endpoint) {
  let url;
  try {
    url = new URL(endpoint);
  } catch {
    return false;
  }
  if (url.protocol !== 'http:' && url.protocol !== 'https:') return false;
  const host = url.hostname.replace(/^\[|\]$/g, '').toLowerCase();
  if (host === 'localhost' || host === '::1' || host.startsWith('127.')) return true;
  if (host.endsWith('.local') || host.endsWith('.internal')) return true;
  const v4 = host.match(/^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/);
  if (v4) {
    const [a, b] = [Number(v4[1]), Number(v4[2])];
    if (a === 10) return true;
    if (a === 192 && b === 168) return true;
    if (a === 172 && b >= 16 && b <= 31) return true;
    if (a === 100 && b >= 64 && b <= 127) return true; // CGNAT (Tailscale et al)
    if (a === 169 && b === 254) return true;           // link-local
    return false;
  }
  if (host.startsWith('fc') || host.startsWith('fd') || host.startsWith('fe80:')) return true;
  return !host.includes('.'); // a Docker/compose service name
}

// ─── E080 / E081 / W076: System One vendor slot (ADR-2139) ───────────────────
//
// E080 — [system_one].enabled=true with a selection the proxy could not serve:
//         `backend` not a key of [system_one.backends]; `bind` off loopback (every
//         local process could otherwise spend the vendor keys); a backend declared
//         local=true that carries a key_env or an off-LAN url; a backend declared
//         local=false whose url is not https or whose key_env is empty. All
//         backends are checked, not just the active one, because the projection
//         file carries the whole map and a live switch may select any of them.
function tomlSourceDeclaresFloatBudget(src) {
  return String(src).split('\n').some((line) => {
    const code = line.replace(/#.*$/, '');
    return /\bstate_budget_tokens\s*=\s*[+-]?[0-9_]+(\.[0-9_]*|[eE][+-]?[0-9_]+)/.test(code);
  });
}
// E082 — a backend's `state_budget_tokens` (ADR-2139 Decision 5) is not a non-negative
//         integer (a TOML float such as 73000.0 included). 0 / absent = undeclared; the projector refuses the slot otherwise.
// E081 — [system_one].enabled and [features.sovereign_system_one].enabled both
//         true: two projectors would race for the same consumers. The façade is
//         reached through the proxy as the `laya` backend instead.
// W076 — the active vendor, its locality and which key it needs; W071/W072 stand
//         down because the proxy, not the consumer, holds the vendor key — but
//         the consumers' own key GATES still apply (skill-route and factrail idle
//         without TYPESAFE_API_KEY or FACTRAIL_API_KEY in the environment, even
//         though the key never reaches the vendor; the proxy drops it).
{
  const so = manifest.system_one || {};
  if (so.enabled) {
    const backends = so.backends && typeof so.backends === 'object' ? so.backends : {};
    const names = Object.keys(backends);
    const active = String(so.backend ?? '');
    const bind = String(so.bind ?? '127.0.0.1:8094');
    const bindHost = bind.replace(/^\[|\]:\d+$|:\d+$/g, '').toLowerCase();
    if (!names.includes(active)) {
      errors.push({ code: 'E080', message: `E080: [system_one].backend="${active}" is not one of [system_one.backends] (${names.join(', ') || 'none declared'}) — the proxy cannot start (ADR-2139)` });
    }
    const loopback = bindHost === 'localhost' || bindHost === '::1' || bindHost.startsWith('127.');
    // network = true admits the IPv4 wildcard or an RFC 1918 address (never published;
    // ADR-2139 amendment 2026-10-30). Mirrors the proxy's and projector's is_network_bind.
    const privateNet = /^(0\.0\.0\.0|10\.\d+\.\d+\.\d+|192\.168\.\d+\.\d+|172\.(1[6-9]|2\d|3[01])\.\d+\.\d+)$/.test(bindHost);
    if (!loopback && !(so.network === true && privateNet)) {
      errors.push({ code: 'E080', message: so.network === true
        ? `E080: [system_one].bind="${bind}" with network = true must be 0.0.0.0 or an RFC 1918 address — never a public interface (ADR-2139)`
        : `E080: [system_one].bind="${bind}" must be loopback — the proxy spends the vendor keys for whoever can reach it; declare network = true to serve the private docker network (ADR-2139)` });
    }
    for (const name of names) {
      const b = backends[name] || {};
      const url = String(b.url ?? '');
      const keyEnv = String(b.key_env ?? '');
      // @iarna/toml parses 73000.0 to the JS number 73000, so float-ness is invisible
      // on the parsed tree; the projector (serde_json is_u64) refuses it, so check the source.
      const budgetIsFloat = tomlSourceDeclaresFloatBudget(raw);
      if (b.state_budget_tokens !== undefined && (budgetIsFloat || !(Number.isInteger(b.state_budget_tokens) && b.state_budget_tokens >= 0))) {
        errors.push({ code: 'E082', message: `E082: [system_one.backends.${name}].state_budget_tokens must be a non-negative integer (got ${JSON.stringify(b.state_budget_tokens)}) — the projector refuses the whole slot otherwise (ADR-2139 Decision 5)` });
      }
      if (b.local === true) {
        if (keyEnv) errors.push({ code: 'E080', message: `E080: [system_one.backends.${name}] is local=true but names key_env="${keyEnv}" — local backends are keyless; a key only ever goes to its paired cloud host (ADR-2139)` });
        if (!isLocalEndpoint(url)) errors.push({ code: 'E080', message: `E080: [system_one.backends.${name}] is local=true but url "${url}" is not a LAN/loopback host (ADR-2094 §5)` });
      } else {
        if (!url.startsWith('https://')) errors.push({ code: 'E080', message: `E080: [system_one.backends.${name}] is a cloud backend but url "${url}" is not https — a key would travel in clear (ADR-2139)` });
        if (!keyEnv) errors.push({ code: 'E080', message: `E080: [system_one.backends.${name}] is a cloud backend with no key_env — the proxy refuses to call a vendor keyless (ADR-2139)` });
      }
    }
    if (((manifest.features || {}).sovereign_system_one || {}).enabled) {
      errors.push({ code: 'E081', message: 'E081: [system_one].enabled and [features.sovereign_system_one].enabled are both true — one projector per consumer set; reach the façade through the proxy as the `laya` backend and set the façade gate false (ADR-2139)' });
    }
    if (so.local_backend !== undefined) {
      const local = backends[so.local_backend];
      if (!local || local.local !== true || local.key_env || !isLocalEndpoint(local.url || '')) {
        errors.push({ code: 'E080', message: 'E080: system_one.local_backend must name a keyless declared-local LAN backend' });
      }
    }
    for (const [name, value] of Object.entries(so.consumers || {})) {
      if (typeof value !== 'boolean') errors.push({ code: 'E080', message: `E080: system_one.consumers.${name} must be boolean` });
    }
    const a = backends[active] || {};
    warnings.push({ code: 'W076', message: `W076: [system_one] active backend "${active}" (${a.model ?? '?'}, ${a.local === true ? 'LOCAL — email-tainted sessions are judged here' : `cloud via ${a.key_env || '<no key>'}`}) behind the proxy at ${bind}; switch with ./agentbox.sh systemone backend <name> (ADR-2139)` });
  }
}

// ─── E050-E052 / W050-W052: ACI MCP + tree-search (ADR-020 / PRD-008) ───────
//
// E050 — aci_shell.enabled=true requires code_interpreter.enabled=true
//         (aci.run_tests routes through the kernel MCP).
// E051 — aci_shell.test_command_allowlist must be non-empty when enabled.
// E052 — tree_search_coder.enabled=true requires code_interpreter.enabled=true.
// W050 — aci_shell.max_view_lines > 200 defeats the agent-tuned affordance.
// W051 — tree_search_coder.max_candidates > 5 scales token spend linearly.
// W052 — tree_search_coder.spend_cap_usd absent (or zero) is a hard error
//         advisory; the tree-search skill has no default-unlimited mode.
{
  const ciEnabled = !!((manifest.skills || {}).code_interpreter || {}).enabled;
  const aciCfg = (manifest.skills || {}).aci_shell || {};
  const tsCfg = (manifest.skills || {}).tree_search_coder || {};

  if (aciCfg.enabled) {
    // E050
    if (!ciEnabled) {
      errors.push({
        code: 'E050',
        message: 'E050: [skills.aci_shell].enabled=true requires [skills.code_interpreter].enabled=true (aci.run_tests routes through the kernel MCP — ADR-020)',
      });
    }
    // E051
    const allowlist = aciCfg.test_command_allowlist;
    if (!Array.isArray(allowlist) || allowlist.length === 0) {
      errors.push({
        code: 'E051',
        message: 'E051: [skills.aci_shell].test_command_allowlist must be a non-empty array when aci_shell is enabled (ADR-020 §Manifest gates)',
      });
    }
    // W050
    const maxLines = aciCfg.max_view_lines;
    if (typeof maxLines === 'number' && maxLines > 200) {
      warnings.push({
        code: 'W050',
        message: `W050: [skills.aci_shell].max_view_lines=${maxLines} exceeds 200; values above 150 defeat the bounded-affordance intent of the SWE-agent ACI pattern (ADR-020 §Validator)`,
      });
    }
  }

  if (tsCfg.enabled) {
    // E052
    if (!ciEnabled) {
      errors.push({
        code: 'E052',
        message: 'E052: [skills.tree_search_coder].enabled=true requires [skills.code_interpreter].enabled=true (branch scoring requires kernel execution — ADR-020)',
      });
    }
    // W051
    const maxCandidates = tsCfg.max_candidates;
    if (typeof maxCandidates === 'number' && maxCandidates > 5) {
      warnings.push({
        code: 'W051',
        message: `W051: [skills.tree_search_coder].max_candidates=${maxCandidates} > 5; token spend scales linearly with N (ADR-020 §Manifest gates)`,
      });
    }
    // W052 — spend_cap_usd must be explicit and positive
    const spendCap = tsCfg.spend_cap_usd;
    if (typeof spendCap !== 'number' || spendCap <= 0) {
      warnings.push({
        code: 'W052',
        message: `W052: [skills.tree_search_coder].spend_cap_usd must be a positive number; got ${JSON.stringify(spendCap)}. There is no default-unlimited mode for tree-search (ADR-020 §Manifest gates)`,
      });
    }
  }
}

// ─── E-PAY1/E-PAY2/E-PAY3/W-PAY1: payments.consumer spend-policy coherence ───
//
// E-PAY1 — payments.consumer.enabled=true requires max_sats_per_call to be set.
//           The spend-policy middleware hard-fails without it (policy-invalid).
// E-PAY2 — payments.consumer.daily_budget_sats, when set, must be >= max_sats_per_call.
//           A budget smaller than a single call cap makes every call over the
//           cap immediately hit the daily limit — the two values are incoherent.
// W-PAY1 — payments.broadcast.well_known=true while broadcast.enabled=false is
//           dead config: the /.well-known/payments.json handler is never mounted.
// E-PAY3 — skills.payment_router.enabled=true requires payments.consumer.enabled=true.
//           The payment-router skill routes through spend-policy; without the
//           consumer block being enabled every call is rejected with 402
//           consumer-payments-disabled, making the skill non-functional.
{
  const paymentsCfg  = manifest.payments  || {};
  const consumerCfg  = paymentsCfg.consumer  || {};
  const broadcastCfg = paymentsCfg.broadcast || {};
  const paymentRouterSkill = (manifest.skills || {}).payment_router || {};

  // E-PAY1
  if (consumerCfg.enabled === true) {
    const maxSatsPerCall = consumerCfg.max_sats_per_call;
    if (typeof maxSatsPerCall !== 'number' || !Number.isFinite(maxSatsPerCall) || maxSatsPerCall < 1) {
      errors.push({
        code: 'E-PAY1',
        message: 'E-PAY1: payments.consumer.enabled=true requires max_sats_per_call to be set to a positive integer (the spend-policy middleware fails closed without it)'
      });
    }

    // E-PAY2 — only checked when max_sats_per_call is itself valid
    const dailyBudget = consumerCfg.daily_budget_sats;
    if (
      typeof maxSatsPerCall === 'number' && Number.isFinite(maxSatsPerCall) && maxSatsPerCall >= 1 &&
      typeof dailyBudget === 'number' && Number.isFinite(dailyBudget) && dailyBudget >= 1 &&
      dailyBudget < maxSatsPerCall
    ) {
      errors.push({
        code: 'E-PAY2',
        message: `E-PAY2: payments.consumer.daily_budget_sats (${dailyBudget}) is less than max_sats_per_call (${maxSatsPerCall}); a daily budget smaller than the per-call cap makes all calls over the cap immediately exceed the budget`
      });
    }
  }

  // W-PAY1
  if (broadcastCfg.well_known === true && broadcastCfg.enabled !== true) {
    warnings.push({
      code: 'W-PAY1',
      message: 'W-PAY1: payments.broadcast.well_known=true but payments.broadcast.enabled=false — the /.well-known/payments.json endpoint is never mounted; set broadcast.enabled=true or remove the well_known flag'
    });
  }

  // E-PAY3
  if (paymentRouterSkill.enabled === true && consumerCfg.enabled !== true) {
    errors.push({
      code: 'E-PAY3',
      message: 'E-PAY3: skills.payment_router.enabled=true requires payments.consumer.enabled=true (the payment-router skill gates all calls through spend-policy; without consumer enabled every call is rejected 402)'
    });
  }
}

// ─── E-PAY5/E-PAY6: payments.sidestr rail (ADR-2097, amended 2026-10-02) ─────
//
// E-PAY5 — payments.sidestr.enabled=true requires chain_id to be compiled into
//           management-api/lib/pay402.js SIDESTR_CHAINS. That table holds only
//           testnet-parent chains (asserted at load), so this is also the
//           config-time half of the no-mainnet value-leak guard.
// E-PAY6 — payments.sidestr.max_sats_per_day, when set, must be >=
//           max_sats_per_payment (the E-PAY2 incoherence, on the rail).
{
  const sidestrCfg = (manifest.payments || {}).sidestr || {};
  if (sidestrCfg.enabled === true) {
    let compiled = null;
    try {
      compiled = require(path.join(__dirname, '..', 'management-api', 'lib', 'pay402.js')).SIDESTR_CHAINS;
    } catch (err) {
      errors.push({ code: 'E-PAY5', message: `E-PAY5: could not load the compiled sidestr chain table (management-api/lib/pay402.js): ${err.message}` });
    }
    if (compiled && !Object.prototype.hasOwnProperty.call(compiled, sidestrCfg.chain_id)) {
      errors.push({
        code: 'E-PAY5',
        message: `E-PAY5: payments.sidestr.chain_id "${sidestrCfg.chain_id}" is not compiled into pay402.js SIDESTR_CHAINS (compiled: ${Object.keys(compiled).join(', ')}); a chain is a reviewed code change, never config alone`
      });
    }
    const perPayment = sidestrCfg.max_sats_per_payment;
    const perDay = sidestrCfg.max_sats_per_day;
    if (Number.isInteger(perPayment) && Number.isInteger(perDay) && perDay < perPayment) {
      errors.push({
        code: 'E-PAY6',
        message: `E-PAY6: payments.sidestr.max_sats_per_day (${perDay}) is less than max_sats_per_payment (${perPayment})`
      });
    }
  }
}

// ─── W066: memory-learning consumer-ahead-of-producer coherence (ADR-036 D6) ─
//
// W066 — [memory_learning].feed_retrieval or feed_routing = true while
//         record_trajectories = false is a consumer-ahead-of-producer
//         misconfiguration: the effectiveness aggregates those consumers read are
//         produced by the trajectory-recording hook, so with the producer off the
//         consumers have no corpus and stay inert. Advisory (ADR-036 D6
//         consequence note), never blocking — the loop is fail-open by design.
{
  const ml = manifest.memory_learning || {};
  const consumersOn = ml.feed_retrieval === true || ml.feed_routing === true;
  const which = [
    ml.feed_retrieval === true ? 'feed_retrieval' : null,
    ml.feed_routing === true ? 'feed_routing' : null,
  ].filter(Boolean).join(' and ');

  // ADR-2017 closeout (2026-09-05): the chosen invariant is a QUALIFIED
  // RETAINED CORPUS — a consumer may run behind a stopped producer only when an
  // operator has explicitly accepted the corpus it will read. So the diagnostic
  // splits in two:
  //
  //   E066 (blocking)  consumer on, producer off, corpus NOT accepted. This is
  //                    the state the estate review reproduced: nobody has
  //                    decided the aggregates are fit to use, yet they move
  //                    scores. Previously this passed as an advisory warning.
  //   W066 (advisory)  consumer on, producer off, corpus explicitly accepted.
  //                    Legitimate reuse, but it must stay visible: the corpus
  //                    ages and nothing is replenishing it.
  //
  // A consumer behind an OFF master gate is E067 — the master is the outer
  // boundary, and an accepted corpus does not reopen it.
  if (consumersOn && ml.enabled !== true) {
    errors.push({
      code: 'E067',
      message: `E067: [memory_learning].${which} = true while enabled = false — a learning consumer is enabled behind an off master gate. The master gate is the outer boundary: set enabled = true, or turn the consumer off (ADR-2017)`,
    });
  }

  if (consumersOn && ml.record_trajectories !== true) {
    const accepted = typeof ml.retained_corpus_accepted === 'string' && ml.retained_corpus_accepted.trim() !== '';
    if (!accepted) {
      errors.push({
        code: 'E066',
        message: `E066: [memory_learning].${which} = true while record_trajectories = false and no retained_corpus_accepted receipt is declared — a consumer would score against a corpus nobody has accepted (ADR-2017 producer-before-consumer). Either enable record_trajectories, turn the consumer off, or declare retained_corpus_accepted = "<receipt id>" to reuse the retained corpus deliberately (the runtime additionally rejects a corpus older than [memory_learning].retained_corpus_max_age_days)`,
      });
    } else {
      warnings.push({
        code: 'W066',
        message: `W066: [memory_learning].${which} = true while record_trajectories = false — running a consumer off the RETAINED corpus accepted as "${ml.retained_corpus_accepted}". This is permitted (ADR-2017), but nothing is replenishing that corpus: it ages out at [memory_learning].retained_corpus_max_age_days (default 30) and the runtime will then withhold the effect`,
      });
    }
  }
}

// ─── E-SKILL1: skill-count drift (RES-d / ADR-037 D8) ─────────────────────────
//
// Run the skill-count source-of-truth check in the same pass as the manifest
// validator (ADR-037 D8: "run in the same pass as scripts/agentbox-config-
// validate.js"). skills/*/SKILL.md is the single source; a headline count claim
// in README.md or SKILL-DIRECTORY.md that diverges from it is a blocking error.
// The check module is fail-soft on its own infrastructure errors (e.g. an
// absent skills/ dir in a minimal deployment) so it degrades to advisory rather
// than crashing the manifest validator.
{
  try {
    const { checkSkillCount } = require('./skill-count-check');
    const skillReport = checkSkillCount({ repoRoot: path.resolve(__dirname, '..') });
    for (const d of skillReport.divergences) {
      errors.push({
        code: 'E-SKILL1',
        message: `E-SKILL1: skill-count drift — ${d.doc}:${d.line} states ${d.stated}${d.kind === 'floor' ? '+' : ''} skills but skills/*/SKILL.md counts ${skillReport.count} (RES-d single source of truth; run scripts/skill-count-check.js)`,
      });
    }
  } catch (err) {
    warnings.push({
      code: 'W067',
      message: `W067: skill-count check could not run (${err.message}) — RES-d gate skipped this pass (ADR-037 D8)`,
    });
  }
}

// ─── output ───────────────────────────────────────────────────────────────────
// Warnings (W-codes) are always printed to stderr — they are direction
// signals and do not affect the exit code. Errors (E-codes) cause exit 1.
for (const { code, message } of warnings) {
  emit(code, message);
}

if (errors.length === 0) {
  const suffix = warnings.length > 0 ? ` (${warnings.length} advisory warning${warnings.length === 1 ? '' : 's'})` : '';
  process.stdout.write(`agentbox manifest valid: ${manifestPath}${suffix}\n`);
  process.exit(0);
} else {
  for (const { code, message } of errors) {
    emit(code, message);
  }
  process.exit(1);
}
