# Home Assistant sidecar (optional, TOML-gated, default-off).
#
# Upstream open-source Home Assistant Core image plus ONE baked custom
# integration for local OpenAI-compatible language models, and `hass-tenants`
# (crates.io, https://github.com/DreamLab-AI/hass-tenants), whose `boot` command
# is the entry point: it projects tenant directories into /config and then execs
# the upstream init. The tenant contract is specified and tested in that crate.
# Nothing here is part of the agentbox image: this is its own compose file
# (docker-compose.homeassistant.yml).
#
# Secrets are never baked: tenant secrets arrive through the read-only /tenants
# mount at run time.
ARG HA_VERSION=2026.11.3
ARG RUST_IMAGE=rust:1-alpine

# The published crate, built from crates.io against its own lockfile into a
# static musl binary. Only the toolchain image floats; the crate is pinned.
FROM ${RUST_IMAGE} AS tenants
ARG HASS_TENANTS_VERSION=0.1.0
RUN apk add --no-cache musl-dev \
    && cargo install hass-tenants --version "${HASS_TENANTS_VERSION}" --locked --root /out

FROM ghcr.io/home-assistant/home-assistant:${HA_VERSION}

# hass_local_openai_llm (skye-harris), pinned by tag and by tarball SHA-256.
# The integration domain (its directory under custom_components/) is `local_openai`;
# the build fails if the tarball's manifest.json says otherwise.
ARG LOCAL_OPENAI_VERSION=1.16.0
ARG LOCAL_OPENAI_SHA256=9d35313bc900ec812604e7190bd12261727dff5ca4c2ac42ef16546d7b1a6744
ARG LOCAL_OPENAI_DOMAIN=local_openai

# `uv` is already in the upstream image (UV_SYSTEM_PYTHON=true). demoji is the
# integration's only requirement not already pinned by Home Assistant itself
# (openai is pinned by Home Assistant Core), installed here so the integration
# loads on a first boot without network access.
RUN set -eu \
    && mkdir -p /opt/hass-tenants/custom_components /tmp/lo \
    && curl --silent --show-error --fail --location \
        --output /tmp/lo.tar.gz \
        "https://github.com/skye-harris/hass_local_openai_llm/archive/refs/tags/${LOCAL_OPENAI_VERSION}.tar.gz" \
    && echo "${LOCAL_OPENAI_SHA256}  /tmp/lo.tar.gz" | sha256sum -c - \
    && tar -xzf /tmp/lo.tar.gz -C /tmp/lo \
    && src="/tmp/lo/hass_local_openai_llm-${LOCAL_OPENAI_VERSION}/custom_components/${LOCAL_OPENAI_DOMAIN}" \
    && grep -q "\"domain\": \"${LOCAL_OPENAI_DOMAIN}\"" "${src}/manifest.json" \
    && cp -R "${src}" "/opt/hass-tenants/custom_components/${LOCAL_OPENAI_DOMAIN}" \
    && rm -rf /tmp/lo /tmp/lo.tar.gz \
    && uv pip install "demoji==1.1.0"

COPY --from=tenants /out/bin/hass-tenants /usr/local/bin/hass-tenants

# Upstream's own ENTRYPOINT is the s6-overlay `/init` (home-assistant/docker-base);
# `hass-tenants boot` does the projection and then execs it.
ENTRYPOINT ["/usr/local/bin/hass-tenants", "boot", "--"]
