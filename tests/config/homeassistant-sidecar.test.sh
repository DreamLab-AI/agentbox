#!/bin/bash
# Static guard for the Home Assistant sidecar (ADR-2223). The tenant contract and the boot
# projection are tested in the hass-tenants crate; this checks what agentbox owns: that the
# image installs a pinned release of that crate and hands the container to it, and that the
# compose file keeps the tenants mount read-only and loopback-by-default.
set -u
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
DF="$ROOT/homeassistant-sidecar/Dockerfile"; DC="$ROOT/docker-compose.homeassistant.yml"
fail=0; ok(){ if eval "$2"; then echo "PASS $1"; else echo "FAIL $1"; fail=1; fi; }
df_ver="$(sed -n 's/^ARG HASS_TENANTS_VERSION=\(.*\)$/\1/p' "$DF")"
dc_ver="$(sed -n 's/.*HASS_TENANTS_VERSION: \${HOMEASSISTANT_TENANTS_VERSION:-\(.*\)}.*/\1/p' "$DC")"
ok "Dockerfile pins a hass-tenants release" '[[ "$df_ver" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]'
ok "compose default matches the Dockerfile pin" '[ -n "$dc_ver" ] && [ "$dc_ver" = "$df_ver" ]'
ok "crate installed from crates.io by version, locked" 'grep -q "cargo install hass-tenants --version \"\${HASS_TENANTS_VERSION}\" --locked" "$DF"'
ok "entry point is hass-tenants boot" 'grep -qx "ENTRYPOINT \[\"/usr/local/bin/hass-tenants\", \"boot\", \"--\"\]" "$DF"'
ok "health check is hass-tenants health" 'grep -q "test: \[\"CMD\", \"hass-tenants\", \"health\"\]" "$DC"'
ok "tenants mount is read-only" 'grep -q ":/tenants:ro$" "$DC"'
ok "published on loopback unless HOMEASSISTANT_BIND is set" 'grep -q "\"\${HOMEASSISTANT_BIND:-127.0.0.1}:\${HOMEASSISTANT_PORT:-8123}:8123\"" "$DC"'
ok "no privileged mode, host network or device mounts" '! grep -Eq "^\s*(privileged:|network_mode:|devices:)" "$DC"'
ok "integration tarball pinned by SHA-256" 'grep -Eq "^ARG LOCAL_OPENAI_SHA256=[0-9a-f]{64}$" "$DF" && grep -q "sha256sum -c" "$DF"'
ok "nothing copied from the build context (no secrets, no tenant content)" '! grep -E "^(COPY|ADD) " "$DF" | grep -qv -- "--from=tenants "'
ok "shell entry point is gone" '[ ! -e "$ROOT/homeassistant-sidecar/entrypoint.sh" ] && [ ! -e "$ROOT/homeassistant-sidecar/healthcheck.sh" ]'
rebuild_body="$(sed -n '/^cmd_homeassistant()/,/^# voice lifecycle/p' "$ROOT/agentbox.sh" | sed -n '/^        rebuild)/,/^            ;;/p')"
ok "rebuild preserves the live service until a cached build succeeds" '[[ "$rebuild_body" == *"cmd_homeassistant up"* ]] && ! printf "%s" "$rebuild_body" | grep -Eq "compose.*down|--no-cache"'
exit $fail
