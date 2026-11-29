# homeassistant-sidecar — Home Assistant Core (optional, TOML-gated, default-off)

Build context for `docker-compose.homeassistant.yml`. Upstream
`ghcr.io/home-assistant/home-assistant` plus one baked custom integration
(`skye-harris/hass_local_openai_llm`, domain `local_openai`, pinned by tag and
tarball SHA-256) and the [`hass-tenants`](https://github.com/DreamLab-AI/hass-tenants)
crate from crates.io, whose `boot` command projects tenant directories into
`/config` and then starts Home Assistant. Full documentation: [`docs/user/homeassistant.md`](../docs/user/homeassistant.md);
decision: ADR-2223.

```
homeassistant-sidecar/
├── Dockerfile        upstream image + pinned integration + `cargo install hass-tenants` (pinned version)
└── tenants/          default (empty) tenants mount; real tenants live in their own repos
```

## What lives where

The tenant contract (names, link rules, what is copied rather than linked), the
boot projection, the health check and their tests live in the `hass-tenants`
repository, not here. Agentbox holds the switch (`[home_assistant]`), the compose
file, this image recipe and `./agentbox.sh homeassistant`. To move to a new
release of the crate, set `HOMEASSISTANT_TENANTS_VERSION` (or change the default
in the compose file and the Dockerfile) and run `./agentbox.sh homeassistant rebuild`.

Inside the container the settings are `HASS_TENANTS_*` (see the crate's README);
the compose file maps the `HOMEASSISTANT_LLM_*` deployment values onto
`HASS_TENANTS_LLM_*`. Log lines from the boot step start `hass-tenants:`.

`./agentbox.sh homeassistant validate` runs the crate's checker against the
mounted tenants. The summary table is in
[`docs/user/homeassistant.md`](../docs/user/homeassistant.md); the contract of
record is `docs/contract.md` in the crate.
