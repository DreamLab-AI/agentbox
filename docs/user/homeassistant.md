# Home Assistant — optional sidecar with a directory tenant contract

## What it is

Upstream open-source Home Assistant Core (`home-assistant/core`, the
`ghcr.io/home-assistant/home-assistant` image) as its own optional compose
sidecar. It is **not** part of the agentbox image: it has its own compose file
(`docker-compose.homeassistant.yml`) and Dockerfile (`homeassistant-sidecar/`),
so enabling, upgrading or removing it never needs an agentbox rebuild
(apply-class `live`). Off by default. Decision record: ADR-2223.

Other repositories plug their own Home Assistant content in through a
read-only **tenants directory** (below). Home Assistant never gets a write path
to a system that already has a guarded controller.

## Enabling it

1. In `agentbox.toml`, set `[home_assistant].enabled = true` (and, for a local
   model, `[home_assistant.llm].enabled = true`).
2. Put deployment values in the gitignored `.env`, never in tracked files:

   | Variable | Meaning | Default |
   |---|---|---|
   | `HOMEASSISTANT_BIND` | Host address the port is published on. Set a LAN address to publish on the LAN. | `127.0.0.1` |
   | `HOMEASSISTANT_PORT` | Published host port. | `8123` |
   | `HOMEASSISTANT_VERSION` | Upstream image tag. | `2026.11.3` |
   | `HOMEASSISTANT_TZ` | Container time zone. | `Europe/London` |
   | `HOMEASSISTANT_TENANTS_DIR` | Host path mounted read-only at `/tenants`. | `./homeassistant-sidecar/tenants` |
   | `HOMEASSISTANT_LLM_ENABLED` / `_BASE_URL` / `_MODEL` / `_MAX_TOKENS` | Local model scaffold. | off / empty / empty / `1536` |

   **Precedence:** a variable already in the environment wins, then `.env`,
   then the value in `[home_assistant]` in `agentbox.toml`. `./agentbox.sh
   homeassistant up` exports the TOML value only for a variable neither of the
   first two sets. (`HOMEASSISTANT_TENANTS_DIR` has no TOML key: it is a
   deployment path.)
3. From the host shell: `./agentbox.sh homeassistant up`. It refuses unless
   `[home_assistant].enabled = true`. First boot takes a minute or two, then
   open `http://<bind>:<port>` and create the owner account.

Commands: `up | down | restart | logs | status | health | validate | rebuild | shell`.
`down` never removes the config volume. After a change to `.env` or
`agentbox.toml`, run `up` again (it recreates the container); `restart` alone
does not re-read them.

## The tenant contract

The contract is implemented and tested by the
[`hass-tenants`](https://github.com/DreamLab-AI/hass-tenants) crate (contract
version 1; its `docs/contract.md` is the specification). The image installs a
pinned release from crates.io. This section is a summary for tenant authors.

`/tenants` is a **read-only** mount of `HOMEASSISTANT_TENANTS_DIR`. Each
immediate sub-directory whose name matches `^[a-z][a-z0-9_]*$` is a tenant
(`hass_tenants` and `agentbox` are reserved). Any other directory name is logged and skipped;
plain files at the top level are ignored. The projection runs on every start.

| Tenant path | Becomes | Rules |
|---|---|---|
| `<t>/packages/<stem>.yaml` | `/config/packages/<t>_<stem>.yaml` (symlink) | `<stem>` must match `^[a-z0-9_]+$`, else logged and skipped. The combined name `<t>_<stem>` must also be a Home Assistant slug: no `__` and no trailing `_` (so a stem may not start with `_` or end with `_`, and a tenant name may not end with `_` if it has packages), else logged and skipped. One invalid package name would otherwise invalidate every package. Loaded by `packages: !include_dir_named packages`. |
| `<t>/www/` | `/config/www/<t>/` (a **copy**, marked `.hass-tenants-managed`) | Served at `/local/<t>/`. A copy, not a symlink, because Home Assistant's static route returns 404 for a symlink that resolves outside `/config/www`. Refreshed from the mount on every start. A link inside `www/` is followed only when it stays inside the tenant's own directory. |
| `<t>/custom_components/<domain>/` | `/config/custom_components/<domain>` (symlink) | `<domain>` must match `^[a-z0-9_]+$`. On a name clash (baked component, another tenant, a real directory) it is logged and skipped. |
| `<t>/secrets/`, `<t>/state/` | not linked | Tenant packages and components read them in place at `/tenants/<t>/secrets/...` and `/tenants/<t>/state/...`. Because the mount is read-only, state a tenant must write goes elsewhere. |

Updating contents: package YAML and custom component files are symlinks into
the mount, so a tenant can change file contents without a container restart
(Home Assistant still needs a YAML reload, or a restart for a component). Adding
or removing a tenant or a file, and any change under `www/`, needs
`./agentbox.sh homeassistant restart`.

Safety rules the projection keeps:

- Only symlinks whose target starts with `/tenants/` or `/opt/hass-tenants/`
  (and `www` copies carrying the marker file) are ever removed. A real file or
  directory you add yourself, such as a HACS install, is never touched.
- It fails open: a bad tenant is logged and skipped and Home Assistant still
  starts. Read the log with `./agentbox.sh homeassistant logs`
  (lines start `hass-tenants:`). Check a tenant before a restart with
  `./agentbox.sh homeassistant validate`.
- Secrets are mounted at run time only. They are never baked into an image
  layer or committed.

Writes to real-world systems: a tenant exposes read-only sensors to Home
Assistant. Anything that changes a heating system, a lock or similar goes
through that tenant's own guarded controller, not through a Home Assistant
service call (ADR-2223).

## Local language model

Set in `.env` (the values are deployment details, so they stay out of the
tracked TOML):

```
HOMEASSISTANT_LLM_ENABLED=true
HOMEASSISTANT_LLM_BASE_URL=<OpenAI-compatible /v1 root>
HOMEASSISTANT_LLM_MODEL=<model id>
```

Reasoning models need `HOMEASSISTANT_LLM_MAX_TOKENS` of at least 1536 (the
default). Two things result:

1. **A service.** The boot step writes `/config/packages/hass_tenants_llm.yaml`
   (regenerated every start, removed when disabled) defining
   `rest_command.local_llm_chat`. Call it from a script or automation with
   `prompt` and optional `system`; it POSTs a chat completion to
   `<base_url>/chat/completions` with a 120 s timeout. Use `response_variable`
   to read the reply. A base URL or model containing `{`, `}` or unusual
   characters is refused with a log line rather than written.
2. **A conversation agent.** Home Assistant cannot configure conversation
   agents from YAML. The image bakes `skye-harris/hass_local_openai_llm`
   (1.16.0, domain `local_openai`); add it in the UI:
   1. Settings, Devices & services, Add integration, **Local OpenAI LLM**: enter
      the same base URL as `HOMEASSISTANT_LLM_BASE_URL` (an API key only if the
      server wants one).
   2. On the new entry, choose **Add conversation agent** and enter the same
      model id.
   3. Settings, Voice assistants: pick that agent for an assistant.

The integration's Python requirements are pinned by Home Assistant itself
(`openai`) or baked into the image (`demoji`), so no network is needed at boot.

## Networking limits (bridge mode)

The sidecar sits on `visionclaw_network` with bridge networking, with no
privileged mode, no host networking and no device mounts. Consequences:

- mDNS, SSDP and other multicast discovery do not cross the bridge, so
  zero-configuration discovery of LAN devices will not find anything. Add
  devices by address.
- USB radios (Zigbee, Z-Wave dongles) are not available.
- `host.docker.internal` resolves to the host for reaching host services.

Moving to host networking or device mounts is a recorded future decision
(ADR-2223), not something to bolt on to the compose file ad hoc.

## Backup

All Home Assistant state is in the named volume `agentbox-homeassistant-config`
(`/config`). Use Home Assistant's own backup (Settings, System, Backups) and/or
copy the volume while the container is stopped:

```
docker run --rm -v agentbox-homeassistant-config:/config:ro -v "$PWD":/out alpine \
  tar -czf /out/homeassistant-config.tgz -C /config .
```

Tenant content lives in the tenants' own repositories, not in the volume.

## Upgrading

Bump `[home_assistant].version` (or `HOMEASSISTANT_VERSION` in `.env`), then
`./agentbox.sh homeassistant rebuild`. Take a backup first: Home Assistant does
not support downgrades of an upgraded `/config`. The baked integration is
pinned separately in `homeassistant-sidecar/Dockerfile` (tag and tarball
SHA-256).
