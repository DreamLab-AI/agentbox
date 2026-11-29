---
id: ADR-2223
title: Home Assistant as an optional sidecar with a directory tenant contract
date: 2026-11-28
decision_status: proposed
implementation_status: partial
activation_status: inactive
supersedes: []
superseded_by: []
verified_commit:
verified_paths: []
owner: jjohare
review_trigger: a decision to move Home Assistant to host networking or device mounts, a second tenant with write needs, or a change in how Home Assistant resolves symlinks under /config/www
repo: agentbox
guard: [tests/config/homeassistant-sidecar.test.sh]
---

# ADR-2223 — Home Assistant as an optional sidecar with a directory tenant contract

## Context
The estate wants Home Assistant for dashboards and a local-model conversation agent, with content owned by other repositories (heating, for one). Those repositories must not need agentbox image changes, and a rebuild of agentbox must not be the way to add a dashboard. Some of the systems involved already have a guarded controller (leased, verified writes), which Home Assistant must not bypass.

## Decision
- **Separate compose file, not image content.** `docker-compose.homeassistant.yml` and `homeassistant-sidecar/` follow the existing optional-sidecar pattern (`./agentbox.sh homeassistant`). It is gated by `[home_assistant].enabled` (off in `setup/agentbox.default.toml`); `up` refuses unless enabled. Apply-class `live`; no flake or image change.
- **Bridge network first.** The container joins `visionclaw_network` with bridge networking, not privileged, no device mounts. mDNS/SSDP discovery and USB radios (Zigbee, Z-Wave) need host networking or device mounts; that switch is a recorded future decision, to be made on its own ADR, not added ad hoc.
- **The contract is a published crate, consumed by version.** The tenant contract, the boot projection, the health check and their tests are the `hass-tenants` crate (crates.io, repository DreamLab-AI/hass-tenants; contract version 1). The image build installs a pinned release with `cargo install --locked`; agentbox keeps only the switch, the compose file and the image recipe. This follows the estate rule that a generalisable component is broken out, published and consumed, not carried in-tree. A change to how an existing tenant is projected is a new contract version in that crate, not an edit here.
- **Tenants are read-only directories owned by their own repositories.** `/tenants` is a read-only mount; each sub-directory named `^[a-z][a-z0-9_]*$` is a tenant. Its `packages/*.yaml` and `custom_components/<domain>/` are symlinked into `/config`; its `www/` is copied (Home Assistant's static route returns 404 for a symlink resolving outside `/config/www`); `secrets/` and `state/` are read in place. Only symlinks into `/tenants/` or the baked tree, and marked `www` copies, are ever removed; a real file or directory is never deleted. The projection is fail-open.
- **Secrets at run time only.** Secrets arrive through the mount; they are never baked into an image layer or committed. Deployment values (LAN bind address, tenants path, model endpoint) live in the gitignored `.env`; `.env` and the environment win over `[home_assistant]`, which `agentbox.sh` exports only for unset variables.
- **No direct write path to guarded systems.** Home Assistant gets no write path to a system that already has a guarded controller. Tenants expose read-only sensors; writes go through the tenant's own controller.
- **Local model through the estate's OpenAI-compatible door.** `[home_assistant.llm]` generates `rest_command.local_llm_chat` against the configured OpenAI-compatible base URL, and the image bakes `skye-harris/hass_local_openai_llm` (pinned by tag and tarball SHA-256) for the conversation agent, which Home Assistant can only configure from the UI.

## Consequences
- Adding, upgrading or removing Home Assistant never rebuilds agentbox; upgrading is a `version` bump plus `rebuild`.
- A tenant's `www/` changes, and any added or removed tenant or file, need `./agentbox.sh homeassistant restart`.
- Zero-configuration discovery and USB radios are unavailable until the networking decision is taken.
- Home Assistant's config volume (`agentbox-homeassistant-config`) holds owner state and is never removed by `down`.
- Tenant authors build against `docs/contract.md` in the `hass-tenants` crate (summarised in `docs/user/homeassistant.md`) and can check a tenant with `hass-tenants validate`.
- Moving to a new crate release is a version bump (`HOMEASSISTANT_TENANTS_VERSION`) plus `rebuild`; the image build needs network access to crates.io and a Rust toolchain image.

## Verification
Evidence so far: the boot projection is covered by the `hass-tenants` crate's own suite (22 tests at 0.1.0, including upgrade clean-up from the earlier in-tree shell entry point); `tests/config/homeassistant-sidecar.test.sh` guards the pin, the entry point, the read-only mount and the loopback default; and the manifest, schema, catalogue and custody-inventory checks pass. Observed on one host on 2026-11-28: the image builds (crate installed from crates.io in a builder stage), the container reports healthy, a real tenant's packages, web files and component are projected and served, an in-place upgrade from the earlier shell entry point removed its links, web copy and generated package, and `rest_command.local_llm_chat` is registered. Not yet verified: the baked conversation-agent integration configured against a running model. `verified_commit` stays empty until this is committed.
