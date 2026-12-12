#!/usr/bin/env bash
# ROLE: Container bootstrap + runtime dependency installer.
#
# Runs in two stages:
#   Stage A (phases 1-5): one-shot container bootstrap — directories, management
#                         key, sovereign identity, workspace defaults, supervisord.
#   Stage B (phases 6-8): supervisord [program:bootstrap] — Node/npm skill deps,
#                         optional CLI toolchains, profile.d env hints.
#
# Stage selection: supervisord's [program:bootstrap] block sets
#   environment=AGENTBOX_BOOTSTRAP_STAGE="B"
# so when the script is re-invoked as that supervised program, we skip phases
# 1-5 (already done) and execute phases 6-8 directly.
#
# Do NOT source this file; it must be exec'd.

set -euo pipefail

# ---------------------------------------------------------------------------
# Abort announcer (ADR-2104)
# ---------------------------------------------------------------------------
# `set -e` used to end this script SILENTLY: on 2026-09-18 a digest helper
# returned 1 for a directory that did not exist yet, the boot stopped two
# blocks before the MCP hub projection, nothing was printed, and
# bootstrap-seal wrote bootstrap.done regardless. A boot that stops must say
# where. This costs one trap and turns every future early exit into a line in
# /var/log/bootstrap.log naming the line and the command.
_ab_boot_abort() { # <rc> <line> <command>
  printf '[bootstrap] ABORTED rc=%s at line %s — command: %s\n' "$1" "$2" "$3"
  printf '[bootstrap] ABORTED rc=%s at line %s — command: %s\n' "$1" "$2" "$3" >&2
}
trap '_ab_boot_abort "$?" "$LINENO" "$BASH_COMMAND"' ERR

# ---------------------------------------------------------------------------
# Manifest readers (hoisted above the stage dispatch)
# ---------------------------------------------------------------------------
# Anchored-awk section parse of $AGENTBOX_CONFIG, same style as
# scripts/ruvector-sidecar-update.sh (toml_pin / toml_hygiene_flag). Defined
# here — before the Stage A/B split — because both stages read the manifest:
# Stage A resolves [vault] for the root boot phase, Stage B resolves the
# RuVector/interaction-plane gates. Definitions only; nothing is evaluated
# until AGENTBOX_CONFIG is exported in Phase 1. Fail-open: an unreadable
# manifest yields empty values, i.e. every gate off / every default.
_ab_toml_val() { # _ab_toml_val <section> <key>
  [ -r "${AGENTBOX_CONFIG:-/etc/agentbox.toml}" ] || return 0
  awk -v sec="[$1]" -v key="$2" '
    $0==sec {f=1;next} /^\[/{f=0}
    f && index($0,key)==1 && $0 ~ ("^" key "[[:space:]]*=") {
      sub(/^[^=]*=[[:space:]]*/,""); sub(/[[:space:]]*(#.*)?$/,""); gsub(/"/,"");
      print; exit }' "${AGENTBOX_CONFIG:-/etc/agentbox.toml}"
}
_ab_toml_array() { # _ab_toml_array <section> <key> → "a:b:c" (PATH-style); handles a multi-line array
  [ -r "${AGENTBOX_CONFIG:-/etc/agentbox.toml}" ] || return 0
  awk -v sec="[$1]" -v key="$2" '
    $0==sec {f=1;next} /^\[/{f=0}
    f && !cap && $0 ~ ("^[[:space:]]*" key "[[:space:]]*=") { cap=1; sub(/^[^=]*=/,"") }
    cap { line=$0; sub(/#.*/,"",line); buf=buf line; if (line ~ /\]/) exit }
    END { gsub(/[][" \t\047]/,"",buf); gsub(/,+/,":",buf); gsub(/^:+|:+$/,"",buf); print buf }' "${AGENTBOX_CONFIG:-/etc/agentbox.toml}"
}
_ab_toml_bool() { # _ab_toml_bool <section> <key> → 1|0
  case "$(_ab_toml_val "$1" "$2")" in 1|true|TRUE|True|yes|on) echo 1 ;; *) echo 0 ;; esac
}
_ab_toml_int() { # _ab_toml_int <section> <key> <default>
  local v; v="$(_ab_toml_val "$1" "$2")"
  case "$v" in ''|*[!0-9]*) echo "$3" ;; *) echo "$v" ;; esac
}

# ---------------------------------------------------------------------------
# [vault] — the single path authority for the authored corpus (ADR-2028)
# ---------------------------------------------------------------------------
# Resolves agentbox.toml [vault] into VAULT_ROOT / VAULT_PAGES / VAULT_FORMAT /
# VAULT_TUI once, for every supervised program (they inherit PID 1's env) and,
# via the Phase-8 runtime-env file, every tmux window and interactive shell.
# No consumer hard-codes a corpus path any more (ADR-2028 D3, VAULT-corpus-format
# Invariant 3).
#
# PATH AUTHORITY (ADR-2028) — one source. `[vault]` in agentbox.toml, projected
# here as VAULT_ROOT / VAULT_PAGES / VAULT_WORKING_* / VAULT_TRANSCRIPTS /
# VAULT_FORMAT / VAULT_TUI. When the manifest declares a vault, VAULT_PAGES IS
# the corpus, whatever the inherited environment said. The pre-vault
# ONTOLOGY_PAGES_DIR variable and its AGENTBOX_VAULT_LEGACY_PATHS opt-in are
# gone: nothing here reads, exports or retains them, and the consumers derive
# their paths from VAULT_* alone (a scratch corpus is a consumer's own explicit
# argument, e.g. AGENTBOX_ONTOLOGY_LOCAL_PATH, never a second path authority).
#
# Fail-loud: a manifest with no [vault].root leaves VAULT_ROOT empty, prints one
# line, and every vault consumer disables itself rather than indexing a stale or
# empty tree.
_ab_vault_resolve() {
  VAULT_ROOT="$(_ab_toml_val vault root)"
  if [ -z "$VAULT_ROOT" ]; then
    unset VAULT_ROOT VAULT_REPO VAULT_PAGES VAULT_FORMAT VAULT_TUI VAULT_WORKING_ROOT VAULT_WORKING_PAGES VAULT_TRANSCRIPTS
    AGENTBOX_VAULT_ENABLED=0
    export AGENTBOX_VAULT_ENABLED
    echo "[vault] disabled — no [vault] in agentbox.toml"
    return 0
  fi
  # [vault].pages is the authored-pages directory relative to each vault root.
  # Since the visionGraph flatten (2026-10-16, Ontomark ADR-OM-007) pages sit at
  # the vault root, so "." (the schema default) and an absent key both mean the
  # root itself; a non-flat vault still names its folder ("pages").
  _VAULT_PAGES_REL="$(_ab_toml_val vault pages)"
  case "$_VAULT_PAGES_REL" in ""|.|./) _VAULT_PAGES_REL="" ;; esac
  VAULT_PAGES="${VAULT_ROOT%/}${_VAULT_PAGES_REL:+/$_VAULT_PAGES_REL}"
  VAULT_FORMAT="$(_ab_toml_val vault format)"; VAULT_FORMAT="${VAULT_FORMAT:-obsidian}"
  VAULT_TUI="$(_ab_toml_val vault tui)";       VAULT_TUI="${VAULT_TUI:-none}"
  # ADR-2028 amendment (2026-09-02): sibling vault roots. `working` is the second
  # vault (pages at <working>/<pages>, i.e. its root when pages is "."); `transcripts` is the podcast transcript
  # store outside both vaults. Optional — absent keys export nothing, and the
  # consumers that need them (podcast-knowledge-ingest) fail loud on their own.
  VAULT_WORKING_ROOT="$(_ab_toml_val vault working)"
  VAULT_TRANSCRIPTS="$(_ab_toml_val vault transcripts)"
  # ADR-2140: HP Loom reconcile (off | check | full), the Loom door and the HP ssh target.
  HP_LOOM_SYNC="$(_ab_toml_val vault loom_sync)"; HP_LOOM_SYNC="${HP_LOOM_SYNC:-check}"
  LOOM_URL="$(_ab_toml_val vault loom_url)"
  LOOM_HP_HOST="$(_ab_toml_val vault loom_host)"
  if [ -n "$VAULT_WORKING_ROOT" ]; then VAULT_WORKING_PAGES="${VAULT_WORKING_ROOT%/}${_VAULT_PAGES_REL:+/$_VAULT_PAGES_REL}"; else VAULT_WORKING_PAGES=""; fi
  # VAULT_REPO: the repository root the `ontomark` and `vault` CLIs are pinned to with --repo
  # (holds ontology/vocabulary.yaml, knowledge/, working/). Optional
  # [vault].repo wins; else derived from root — its parent when root is the
  # knowledge/ or working/ vault, root itself otherwise. Exported empty when the
  # marker is absent, so management-api's resolver fails closed rather than
  # letting the CLI guess the repo from its cwd.
  VAULT_REPO="$(_ab_toml_val vault repo)"
  if [ -z "$VAULT_REPO" ]; then
    case "${VAULT_ROOT%/}" in
      */knowledge|*/working) VAULT_REPO="$(dirname "${VAULT_ROOT%/}")" ;;
      *) VAULT_REPO="${VAULT_ROOT%/}" ;;
    esac
  fi
  if [ ! -f "$VAULT_REPO/ontology/vocabulary.yaml" ]; then
    echo "[vault] WARNING: no ontology/vocabulary.yaml under repo $VAULT_REPO — VAULT_REPO left empty; governed vault writes will refuse"
    VAULT_REPO=""
  fi
  AGENTBOX_VAULT_ENABLED=1
  export VAULT_ROOT VAULT_REPO VAULT_PAGES VAULT_FORMAT VAULT_TUI VAULT_WORKING_ROOT VAULT_WORKING_PAGES VAULT_TRANSCRIPTS AGENTBOX_VAULT_ENABLED HP_LOOM_SYNC LOOM_URL LOOM_HP_HOST
  echo "[vault] root=$VAULT_ROOT repo=${VAULT_REPO:-—} pages=$VAULT_PAGES format=$VAULT_FORMAT tui=$VAULT_TUI working=${VAULT_WORKING_ROOT:-—} transcripts=${VAULT_TRANSCRIPTS:-—}"
}

# Run a command as devuser from the root-owned boot path. The image ships
# util-linux for `setpriv`; fall back to `runuser`, then `su`, and fail LOUDLY
# when none exists — the 2026-09-03 image had neither runuser nor su and three
# boot steps (ontology PUSH cache, model-routing projection, registry plugin
# installs) died silently behind `|| true`. Arguments are exec'd verbatim: no
# shell re-parsing, so a hostile plugin name cannot break out (Q27).
run_as_devuser() {
  # Prefer setpriv: runuser aborts in the minimal Nix image because its
  # shadow/PAM runtime assumptions are not present, while setpriv only needs
  # the passwd/group records that the image already provides.
  if command -v setpriv >/dev/null 2>&1; then
    setpriv --reuid=devuser --regid=devuser --init-groups -- \
      env HOME=/home/devuser USER=devuser LOGNAME=devuser "$@"
  elif command -v runuser >/dev/null 2>&1; then
    runuser -u devuser -- "$@"
  elif command -v su >/dev/null 2>&1; then
    su -s /bin/bash devuser -c 'exec "$0" "$@"' -- "$@"
  else
    echo "[boot] ERROR: no runuser/setpriv/su in PATH — cannot run as devuser: $*" >&2
    return 127
  fi
}

# ---------------------------------------------------------------------------
# Root boot PATH: store-only (custody X-1 step 1, W0, bypass 2)
# ---------------------------------------------------------------------------
# Both stages run as root. Until W0 the boot PREPENDED the devuser-owned
# /home/devuser/workspace/.cargo/bin to PATH (ADR-2029 D4, for rune), so a
# binary planted there under the name of any tool the boot calls (mkdir, node,
# jq ...) ran as root, and `supervisorctl start bootstrap` let devuser trigger it
# at will. rune is baked now (lib/rune.nix). Root keeps only /nix/store entries
# and the image's fixed system dirs, in their original order; anything relative,
# dotted, globbed or outside that set is dropped. devuser shells get the cargo
# bin APPENDED by the Phase-8 runtime-env and fish snippets, never root.
# Test: tests/runtime-contract/RC-X1-01.sh.
_ab_root_path_sanitise() { # _ab_root_path_sanitise <PATH> → trusted PATH on stdout
  local out="" e
  local -a parts=()
  IFS=: read -r -a parts <<<"$1"
  for e in "${parts[@]}"; do
    case "$e" in
      *..*|*[*?[]*) continue ;;
      /nix/store/?*|/usr/local/bin|/usr/local/sbin|/bin|/sbin|/usr/bin|/usr/sbin) ;;
      *) continue ;;
    esac
    case ":$out:" in *":$e:"*) continue ;; esac
    out="${out:+$out:}$e"
  done
  printf '%s' "${out:-/usr/local/bin:/bin:/usr/bin}"
}
PATH="$(_ab_root_path_sanitise "$PATH")"
export PATH

# ---------------------------------------------------------------------------
# Stage B is one-shot per container start (custody X-1 step 1, W0, bypass 2)
# ---------------------------------------------------------------------------
# [program:bootstrap] runs Stage B as root and devuser holds supervisor control
# (Q10), so `supervisorctl start bootstrap` could replay it. Stage A arms a
# root-owned state dir; Stage B claims it with an atomic mkdir; every later claim
# is a no-op. The dir lives in /tmp, NOT /run: /run, /var/run and /var/log are
# tmpfs mounts owned by uid 1000 (flake.nix baselineTmpfsMounts), so devuser can
# rename any entry directly under them, root's included. /tmp is root 1777: the
# sticky bit stops devuser renaming or unlinking root's entries, and it is a
# fresh tmpfs per container start. Custody W1 (ADR-2122): with
# [security].role_isolation on and /run/secrets its own root-owned mount, the
# guard moves to /run/secrets/.root-guard (ab_root_state_dir_pick, below); with
# the flag off it stays here, because the flag-off boot hands /run/secrets to
# devuser. Tests: tests/runtime-contract/RC-X1-02.sh, tests/config/role-isolation-boot.test.sh.
AB_ROOT_STATE_DIR=/tmp/.agentbox-root
_ab_root_state_dir_ok() { # _ab_root_state_dir_ok <dir> [owner-uid=0] → 0 when trustworthy
  [ -d "$1" ] && [ ! -L "$1" ] || return 1
  [ "$(stat -c '%u %a' -- "$1" 2>/dev/null)" = "${2:-0} 700" ]
}
_ab_root_state_dir_prepare() { # _ab_root_state_dir_prepare <dir> [owner-uid=0] — Stage A only
  local d="$1" uid="${2:-0}"
  if [ -e "$d" ] || [ -L "$d" ]; then
    if ! _ab_root_state_dir_ok "$d" "$uid"; then
      # Squatted (wrong owner, loose mode or a symlink): move it aside, never follow it.
      mv -T -- "$d" "${d}.squatted.$$" || return 1
      echo "[security] moved an untrusted ${d} aside to ${d}.squatted.$$" >&2
    fi
  fi
  if [ ! -d "$d" ]; then
    (umask 077 && mkdir -- "$d") || return 1
  fi
  # A new container start re-arms Stage B (matters only where /tmp is not a tmpfs).
  rmdir -- "${d}/stage-b.claimed" 2>/dev/null || true
  _ab_root_state_dir_ok "$d" "$uid"
}
_ab_stage_b_claim() { # _ab_stage_b_claim <dir> [owner-uid=0] → 0 claimed, 1 already ran, 2 refuse
  _ab_root_state_dir_ok "$1" "${2:-0}" || return 2
  mkdir -- "${1}/stage-b.claimed" 2>/dev/null || return 1
  return 0
}

# Role custody (ADR-2122, custody X-1 step 1, W1): the /run/secrets delivery and
# the supervisor-config pick. Definitions only. Every caller is behind
# [security].role_isolation = true; a missing lib turns the flag off (Stage A,
# Phase 1) so the boot stays today's.
_AB_ROLE_CUSTODY_LIB=/opt/agentbox/config/lib/role-custody.sh
if [ -r "$_AB_ROLE_CUSTODY_LIB" ]; then
  # shellcheck source=lib/role-custody.sh
  . "$_AB_ROLE_CUSTODY_LIB"
fi

# Stage dispatch — when running as the supervisord bootstrap program, skip to B.
if [ "${AGENTBOX_BOOTSTRAP_STAGE:-A}" = "B" ]; then
  echo "[bootstrap] Stage B — installing runtime dependencies"
  # Jump to Stage B by sourcing the Stage B function block below; we achieve
  # this by defining stage_b() and running it, then exiting cleanly so
  # supervisord records a successful one-shot.
  STAGE_B_MODE=1
else
  STAGE_B_MODE=0
  printf '\033[1;34m'
  echo "  ╔══════════════════════════════════════╗"
  echo "  ║           A G E N T B O X            ║"
  echo "  ║  Modular Sovereign Agent Environment ║"
  echo "  ╚══════════════════════════════════════╝"
  printf '\033[0;90m'
  echo "  $(date -Iseconds)"
  printf '\033[0m\n'
fi

if [ "$STAGE_B_MODE" = "0" ]; then

# ---------------------------------------------------------------------------
# Bootstrap observability — BootstrapStarted (PRD-002 §5.6)
# ---------------------------------------------------------------------------
printf '{"level":"info","time":"%s","agentbox.stage":"bootstrap","event":"BootstrapStarted"}\n' \
  "$(date -u +"%Y-%m-%dT%H:%M:%SZ")"

# ---------------------------------------------------------------------------
# Legal-write assertion — defence in depth (PRD-002 §9 Phase 3, item 4)
# If /opt/agentbox is unexpectedly writable:
#   - default: warn and continue (operator may rely on tolerant behaviour)
#   - AGENTBOX_STRICT_IMMUTABLE=true: emit the warning AND exit 1 (closes
#     the PRD-002 §6 AC-A4 semantic gap for deployments that want the
#     invariant enforced hard).
# ---------------------------------------------------------------------------
if touch /opt/agentbox/.write-probe 2>/dev/null; then
  rm -f /opt/agentbox/.write-probe
  printf '{"level":"warn","time":"%s","agentbox.stage":"bootstrap","event":"ImmutableRootWritable","message":"/opt/agentbox is mounted writable — operator config violates immutable root invariant (ADR-006)"}\n' \
    "$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  if [ "${AGENTBOX_STRICT_IMMUTABLE:-false}" = "true" ]; then
    printf '{"level":"error","time":"%s","agentbox.stage":"bootstrap","event":"BootstrapFailed","reason":"ImmutableRootWritable with AGENTBOX_STRICT_IMMUTABLE=true"}\n' \
      "$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
    exit 1
  fi
fi

# ---------------------------------------------------------------------------
# Phase 1 — Environment defaults + runtime directory creation
# ---------------------------------------------------------------------------
# R-012: WORKSPACE is the single source of truth. It MUST match the compose
# bind mount (/home/devuser/workspace). Set authoritatively here — every
# downstream reference uses ${WORKSPACE} bare, never re-defaulting. The old
# /workspace and ${HOME}/workspace fallbacks disagreed and produced split-brain
# state across services.
export WORKSPACE="/home/devuser/workspace"
export AGENTBOX_CONFIG="${AGENTBOX_CONFIG:-/etc/agentbox.toml}"
export RUVECTOR_DATA_DIR="${RUVECTOR_DATA_DIR:-/var/lib/ruvector}"
export SOLID_POD_ROOT="${SOLID_POD_ROOT:-/var/lib/solid}"
export MANAGEMENT_API_PORT="${MANAGEMENT_API_PORT:-9090}"
export RUVECTOR_PORT="${RUVECTOR_PORT:-9700}"
export SOLID_POD_PORT="${SOLID_POD_PORT:-8484}"
export SHARED_PROJECTS_ROOT="${SHARED_PROJECTS_ROOT:-/projects}"
export CODEX_HOME="${CODEX_HOME:-/home/devuser/.codex}"
export GIT_CONFIG_GLOBAL="${GIT_CONFIG_GLOBAL:-/home/devuser/.config/git/config}"
# ADR-2028: [vault] is resolved here, before any consumer runs, so every
# supervised program inherits VAULT_ROOT/VAULT_PAGES/VAULT_FORMAT/VAULT_TUI
# from PID 1. PATH stays store-only for root (sanitised above the stage
# dispatch); the workspace cargo bin reaches devuser shells via Phase 8 only.
_ab_vault_resolve
# Custody X-1 step 1: [security].role_isolation (rebuild-class since ER-9: the devuser sudo drop is baked; default false). Read
# once here and exported, so supervisord and every program see the same value;
# the manifest wins over anything inherited from the compose environment.
AGENTBOX_ROLE_ISOLATION="$(_ab_toml_bool security role_isolation)"
# Custody W1 (ADR-2122). Flag on: /run/secrets must be root:root 0711 before
# anything is written into it, and the Stage-B guard moves inside it when it is a
# real mount. An image that cannot honour the flag (no lib, no isolated config or
# no plan) boots exactly as with the flag off, and says so loudly.
_AB_SECRETS_MOUNT_STATE=ok
if [ "$AGENTBOX_ROLE_ISOLATION" = 1 ]; then
  if declare -F ab_role_isolation_ready >/dev/null && ab_role_isolation_ready; then
    ab_secrets_root_prepare /run/secrets || _AB_SECRETS_MOUNT_STATE=degraded
    AB_ROOT_STATE_DIR="$(ab_root_state_dir_pick 1)"
  else
    echo "[security] ROLE-ISOLATION-UNAVAILABLE: [security].role_isolation = true, but this image lacks ${_AB_ROLE_CUSTODY_LIB}, /etc/supervisord.roles.conf or /etc/agentbox/role-secrets.tsv; booting as role_isolation = false" >&2
    AGENTBOX_ROLE_ISOLATION=0
  fi
fi
export AGENTBOX_ROLE_ISOLATION
# Arm Stage B's one-shot guard (see _ab_stage_b_claim). Fail loud, not fatal:
# an unarmed dir makes Stage B refuse, which shows in bootstrap.error.log.
_ab_root_state_dir_prepare "$AB_ROOT_STATE_DIR" \
  || echo "[security] ERROR: could not prepare ${AB_ROOT_STATE_DIR}; Stage B will refuse to run" >&2

echo "[1/8] Preparing runtime directories..."
mkdir -p \
  "$WORKSPACE" \
  "$SHARED_PROJECTS_ROOT" \
  "$RUVECTOR_DATA_DIR" \
  "$SOLID_POD_ROOT" \
  /var/lib/agentbox/identities \
  /var/log/supervisor \
  /var/run \
  /run/secrets \
  /home/devuser/.npm \
  "$WORKSPACE/.cache/ruflo-npm" \
  /tmp/screenshots

# SEC-003: /run/secrets is a tmpfs dir for runtime secret material (e.g. the
# decrypted Nostr bridge key written in Phase 5c). Tight perms — only devuser
# (the uid services run as) may traverse it. This is the ONLY place root creates
# it; all secret writes happen in the root boot phase before the drop to devuser.
# Custody W1: with [security].role_isolation on, /run/secrets stays root:root
# 0711 (prepared above) and each role gets its own 0500 subdirectory before
# supervisord starts (ab_role_secrets_deliver, just before the exec).
if [ "$AGENTBOX_ROLE_ISOLATION" != 1 ]; then
  chmod 0700 /run/secrets 2>/dev/null || true
  chown 1000:1000 /run/secrets 2>/dev/null || true
fi

# ---------------------------------------------------------------------------
# Custody W2 (bypass 3): ROLE secrets leave PID 1's environment
# ---------------------------------------------------------------------------
# compose env_file feeds .env into PID 1 and supervisord hands its whole
# environment to every child, so a signing key in .env sat in every agent shell,
# every MCP server, and every `env` an agent ever printed into a transcript.
# Under [security].role_isolation each ROLE variable is handed to a file and
# unset from this process before anything else reads it: the identity bootstrap
# included, because it reads <NAME>_FILE under the flag. The variable names and
# their roles are the ROLE set of config/custody/env-classes.json; the inventory
# (scripts/ci/env-secret-inventory.js --check) fails if this list drifts from it.
#
# Seam with W1 (which owns /run/secrets delivery from the volumes): when
# <NAME>_FILE already names a delivered file, capture only unsets <NAME>. The
# owner of a delivered file is the role's own account once W1 bakes it, and
# devuser (the uid every reader runs as today) until then. Flag off: every
# function below returns at its first line, so the environment supervisord
# receives is byte-identical to before (tests/runtime-contract/RC-X1-06.sh).
_AB_ROLE_ENV_VARS="AGENTBOX_AGENT_PRIVKEY_HEX:ab-identity AGENTBOX_BRIDGE_SK:ab-identity AGENTBOX_NSEC:ab-identity AGENTBOX_PRIVKEY_HEX:ab-identity AGENT_PRIVKEY_HEX:ab-identity CONCIERGE_PRIVKEY_HEX:ab-identity DREAM_GOVERNANCE_PRIVKEY_HEX:ab-identity JUNKIEJARVIS_PRIVKEY_HEX:ab-identity NIP98_PROXY_ALLOW_BEARER:ab-ingress NIP98_PROXY_SESSION_SECRET:ab-ingress OPERATOR_NOSTR_PRIVKEY:ab-identity TAILSCALE_AUTHKEY:root"

_ab_role_owner() { # _ab_role_owner <role> → uid:gid that owns the role's delivered files
  case "$1" in root) echo 0:0; return 0 ;; esac
  local u g
  if u="$(id -u "$1" 2>/dev/null)" && g="$(id -g "$1" 2>/dev/null)"; then
    echo "${u}:${g}"
  else
    echo 1000:1000
  fi
}

_ab_role_env_capture() { # _ab_role_env_capture <role_isolation 0|1> [secrets-root=/run/secrets]
  [ "$1" = 1 ] || return 0
  local root="${2:-/run/secrets}" tok name role fvar dir file dirs=""
  for tok in $_AB_ROLE_ENV_VARS; do
    name="${tok%%:*}"; role="${tok#*:}"; fvar="${name}_FILE"
    [ -n "${!name+x}" ] || continue
    if [ -n "${!fvar:-}" ] && [ -f "${!fvar}" ] && [ ! -L "${!fvar}" ]; then
      unset "$name"
      echo "[security] role-env: ${name} already delivered by file (${fvar}); unset from PID 1"
      continue
    fi
    if [ -z "${!name}" ]; then
      unset "$name"
      continue
    fi
    dir="${root}/${role}"
    # A fresh tmpfs holds nothing here; anything that is not a plain directory
    # we created is replaced rather than followed.
    if [ -L "$dir" ] || { [ -e "$dir" ] && [ ! -d "$dir" ]; }; then rm -f -- "$dir"; fi
    mkdir -p -- "$root"; [ -d "$dir" ] || mkdir -m 0700 -- "$dir"
    chown 0:0 "$dir" 2>/dev/null || true
    chmod 0700 "$dir"
    file="${dir}/${name}"
    rm -f -- "$file"
    if ! ( umask 077; set -o noclobber; printf '%s' "${!name}" >"$file" ); then
      unset "$name"
      echo "[security] ROLE-ISOLATION-DEGRADED role-env: ${name} could not be delivered; unset anyway" >&2
      continue
    fi
    chown "$(_ab_role_owner "$role")" "$file" 2>/dev/null || true
    chmod 0400 "$file"
    export "${fvar}=${file}"
    unset "$name"
    case " $dirs " in *" ${dir}:${role} "*) ;; *) dirs="${dirs} ${dir}:${role}" ;; esac
    echo "[security] role-env: ${name} -> ${file} (0400, role ${role}); unset from PID 1"
  done
  for tok in $dirs; do
    dir="${tok%:*}"; role="${tok##*:}"
    chown "$(_ab_role_owner "$role")" "$dir" 2>/dev/null || true
    chmod 0500 "$dir"
  done
  return 0
}

_ab_role_env_scrub() { # _ab_role_env_scrub <role_isolation 0|1> — last line of defence before exec
  [ "$1" = 1 ] || return 0
  local tok name n=0
  for tok in $_AB_ROLE_ENV_VARS; do
    name="${tok%%:*}"
    if [ -n "${!name+x}" ]; then
      echo "[security] ROLE-ISOLATION-LEAK ${name} was in PID 1's environment at exec; unset" >&2
      unset "$name"
      n=$((n + 1))
    fi
  done
  [ "$n" -eq 0 ] && echo "[security] role-env: PID 1's environment carries no ROLE variable"
  return 0
}

_ab_role_key_file_own() { # _ab_role_key_file_own <role_isolation 0|1> <file> <role>
  [ "$1" = 1 ] || return 0
  [ -n "${2:-}" ] && [ -f "$2" ] && [ ! -L "$2" ] || return 0
  chown "$(_ab_role_owner "$3")" "$2" 2>/dev/null || true
  chmod 0400 "$2" 2>/dev/null || true
}

_ab_role_env_capture "$AGENTBOX_ROLE_ISOLATION" /run/secrets

# RuVector Postgres credential custody. The password enters the container once,
# as RUVECTOR_PG_PASSWORD (compose requires it; there is no default). It is
# written to ONE devuser-owned 0600 file, and the variable is unset before
# anything below can copy it into a config, a hook command or an exported env.
# Everything downstream gets the public parts (host/port/database/user) and the
# FILE PATH, nothing else; every database client assembles its connection in
# management-api/lib/pg-config.js. Independent of role isolation: with the flag
# on /run/secrets is root 0711, so this keeps its own devuser-owned subdirectory.
# A password that is neither in the environment nor already on disk fails closed:
# the error names the file path, no default is invented, and the memory clients
# then refuse to start (they read the same file).
_ab_pg_credential_prepare() { # _ab_pg_credential_prepare <secrets-root> <uid:gid of the reader>
  local root="${1:-/run/secrets}" owner="${2:-1000:1000}" dir file tmp
  dir="${root}/ruvector-pg"; file="${dir}/password"
  # Exported first, so the projections below never expand an unset name under
  # `set -u` even when the password itself is unavailable (clients then fail
  # closed on the named path).
  export RUVECTOR_PG_PASSWORD_FILE="$file"
  export RUVECTOR_PG_HOST="${RUVECTOR_PG_HOST:-ruvector-postgres}"
  export RUVECTOR_PG_PORT="${RUVECTOR_PG_PORT:-5432}"
  export RUVECTOR_PG_DATABASE="${RUVECTOR_PG_DATABASE:-ruvector}"
  export RUVECTOR_PG_USER="${RUVECTOR_PG_USER:-ruvector}"
  if [ -n "${RUVECTOR_PG_PASSWORD:-}" ]; then
    if [ -L "$dir" ] || { [ -e "$dir" ] && [ ! -d "$dir" ]; }; then rm -f -- "$dir"; fi
    mkdir -p -- "$root"; [ -d "$dir" ] || mkdir -m 0700 -- "$dir"
    chown "$owner" "$dir" 2>/dev/null || true
    chmod 0700 "$dir"
    tmp="${file}.tmp.$$"
    rm -f -- "$tmp"
    if ! ( umask 077; set -o noclobber; printf '%s' "$RUVECTOR_PG_PASSWORD" >"$tmp" ); then
      echo "[security] ruvector-postgres password could not be written to ${file}" >&2
      unset RUVECTOR_PG_PASSWORD RUVECTOR_PG_CONNINFO
      return 1
    fi
    chown "$owner" "$tmp" 2>/dev/null || true
    chmod 0600 "$tmp"
    mv -f -- "$tmp" "$file"
  elif [ ! -f "$file" ] || [ -L "$file" ] || [ ! -s "$file" ]; then
    echo "[security] ruvector-postgres password unavailable: RUVECTOR_PG_PASSWORD is unset and ${file} is missing or empty" >&2
    unset RUVECTOR_PG_PASSWORD RUVECTOR_PG_CONNINFO
    return 1
  fi
  unset RUVECTOR_PG_PASSWORD RUVECTOR_PG_CONNINFO
  return 0
}
_ab_pg_credential_prepare /run/secrets 1000:1000 || true

# R-012: Boot assertion — WORKSPACE must be a mounted volume, not tmpfs.
# If the compose mount is missing, $WORKSPACE silently lands on the container
# overlay/tmpfs and every "durable" write evaporates on restart. Warn loudly
# so the operator notices a misconfigured mount before data loss.
_ws_fstype="$(stat -f -c %T "$WORKSPACE" 2>/dev/null || echo unknown)"
case "$_ws_fstype" in
  tmpfs|ramfs|overlayfs|overlay)
    printf '{"level":"warn","time":"%s","agentbox.stage":"bootstrap","event":"WorkspaceNotMounted","workspace":"%s","fstype":"%s","message":"WORKSPACE is not a persistent mounted volume — durable writes will be lost on restart (check compose bind mount)"}\n' \
      "$(date -u +"%Y-%m-%dT%H:%M:%SZ")" "$WORKSPACE" "$_ws_fstype" >&2
    ;;
esac
unset _ws_fstype

# Best-effort chmod. The container has cap_drop: ALL plus a narrow cap_add
# (SYS_ADMIN, NET_ADMIN), neither of which grants CAP_FOWNER, so chmod
# against files not already owned by the bootstrap process fails. The
# named volumes are typically uid 1000 from initial creation, so the
# chmod is idempotent for them anyway. Silenced to avoid spurious noise.
chmod 755 "$RUVECTOR_DATA_DIR" 2>/dev/null || true

# Volume root-only chown to devuser. cap_drop: ALL is now lifted by the
# baseline cap_add list (CHOWN, FOWNER, DAC_OVERRIDE, ...), so this works
# on fresh volumes. Crucially, this is NOT recursive: the workspace mount
# can hold ~157 GB (MAD migration), and `chown -R` over millions of files
# blocks bootstrap for many minutes. The volume root is what services
# care about for permission to mkdir; existing files keep whatever uid
# was set when they were created. Long-running services run as devuser
# (per `user=devuser`), so they own anything they create.
for _vol_root in \
    "$RUVECTOR_DATA_DIR" \
    "$SOLID_POD_ROOT" \
    /var/lib/agentbox \
    /var/lib/agentbox/events \
    /var/lib/agentbox/consultations \
    /var/lib/agentbox/telemetry \
    /var/lib/agentbox/secrets \
    /var/lib/nostr-relay \
    /var/lib/https-bridge \
    /run/agentbox \
    "$SHARED_PROJECTS_ROOT" \
    /home/devuser/.local \
    /home/devuser/.local/share \
    /home/devuser/.local/share/code-server \
    /home/devuser/.local/share/opencode \
    /home/devuser/.config \
    /home/devuser/.cache \
    /home/devuser/.cache/huggingface \
    /home/devuser/.npm \
    /home/devuser/.claude-flow \
    /home/devuser/.codex \
    /home/devuser/.codex/packages \
    /home/devuser/.gemini \
    /var/cache \
    /var/cache/ruflo-plugins; do
  # Custody W2b: under [security].role_isolation the secrets volume root is
  # root:root 0700 (ab_custody_migrate, before Phase 3); never hand it back here.
  [ "$AGENTBOX_ROLE_ISOLATION" = 1 ] && [ "$_vol_root" = /var/lib/agentbox/secrets ] && continue
  if [ -d "$_vol_root" ]; then
    # Only chown the root, not -R. If the dir is already uid 1000, this
    # is a no-op kernel call. Crucially: Docker auto-creates the parent
    # paths of named-volume bind mounts (e.g. /home/devuser/.local/share
    # as parent of codeserver-config) as root-owned, even when the
    # parent itself is a uid-1000 tmpfs. Bootstrap-as-root fixes the
    # ownership before XDG-aware tools like zoxide/fzf/atuin try to
    # mkdir there.
    chown 1000:1000 "$_vol_root" 2>/dev/null || true
  fi
done

# Docker left an empty root-owned mount point beneath the former Codex
# auth.json bind. Remove only that placeholder so Codex can create a 0600 file.
_codex_auth=/home/devuser/.codex/auth.json
if [ -f "$_codex_auth" ] && [ ! -s "$_codex_auth" ] && ! mountpoint -q "$_codex_auth"; then
  run_as_devuser find "$_codex_auth" -maxdepth 0 -type f -uid 0 -empty -delete \
    || echo "[boot] WARNING: could not clear empty Codex credential placeholder" >&2
fi

# The workspace is special: if it's the legacy MAD volume, files inside
# are already uid 1000. If it's a fresh agentbox-workspace volume, only
# the root needs to be chowned (services creating new files will own
# them). The `find -not -uid 1000` is bounded to top-level shallow check
# to avoid the full 157 GB walk.
if [ -d "$WORKSPACE" ]; then
  chown 1000:1000 "$WORKSPACE" 2>/dev/null || true
  chown 1000:1000 "$WORKSPACE/.cache/ruflo-npm" 2>/dev/null || true
  # Worktree metadata created by a root-run `git submodule` init (Aug 2026)
  # is root-owned, so devuser's `git worktree prune/remove` fails on it and
  # AoE has to mint `<title>1` metadata dirs beside the dead ones. Small,
  # bounded tree; the checkout itself is not walked.
  chown -R 1000:1000 "$WORKSPACE/project/.git/worktrees" 2>/dev/null || true
fi

# Docker socket (custody X-1 step 1, W0, bypass 1). The host's docker group is
# gid 965 and is not mapped inside the container; compose group_add reaches only
# PID 1, not programs that drop to devuser via supervisord user=.
#   role_isolation off: widen the socket o+rw for devuser, exactly as before.
#   role_isolation on:  do NOT widen it. The Docker daemon is root on the host,
#     so socket access voids every in-container boundary. devuser gets the
#     GET-only proxy at /run/docker-ro.sock ([program:docker-read-proxy]).
#     The socket is a bind of the HOST inode, and earlier boots already widened
#     it; skipping the chmod does not narrow it (risk R2). This never narrows it
#     either: that is a host-side decision (Q2). If devuser can still reach it,
#     the boot records degraded:docker-socket and logs a grep-able marker:
#     fail loud, not fatal, like the [vault] liveness gate.
# Test: tests/runtime-contract/RC-X1-04.sh.
_ab_docker_socket_access() { # _ab_docker_socket_access <socket> <0|1> [state-file] [user=devuser]
  local sock="$1" iso="$2" state="${3:-/run/secrets/role-isolation.state}" user="${4:-devuser}" mode gid uid verdict
  [ -S "$sock" ] || return 0
  if [ "$iso" != 1 ]; then
    chmod o+rw "$sock" 2>/dev/null || true
    return 0
  fi
  mode="$(stat -L -c %a -- "$sock" 2>/dev/null || echo 0)"
  gid="$(stat -L -c %g -- "$sock" 2>/dev/null || echo 0)"
  uid="$(stat -L -c %u -- "$sock" 2>/dev/null || echo 0)"
  verdict=ok
  # devuser can connect if it owns the socket, is in its group, or other has w.
  case "${mode: -1}" in [2367]) verdict=degraded ;; esac
  [ "$uid" = "$(id -u "$user" 2>/dev/null || echo none)" ] && verdict=degraded
  case " $(id -G "$user" 2>/dev/null) " in *" ${gid} "*) verdict=degraded ;; esac
  if [ "$verdict" = degraded ]; then
    echo "[security] ROLE-ISOLATION-DEGRADED docker-socket: ${sock} is mode ${mode} gid ${gid}; devuser can still drive the host Docker daemon. Host-side fix (R2/Q2): chmod 0660 /var/run/docker.sock on the host." >&2
  else
    echo "[security] role_isolation: ${sock} not widened; devuser uses /run/docker-ro.sock (read-only)"
  fi
  # Never write through a planted symlink: remove, then create with O_EXCL (noclobber).
  rm -f -- "$state" 2>/dev/null || true
  ( set -C; printf '%s:docker-socket\n' "$verdict" >"$state" ) 2>/dev/null \
    || echo "[security] WARN: could not record ${verdict}:docker-socket in ${state}" >&2
  return 0
}
_ab_docker_socket_access /var/run/docker.sock "$AGENTBOX_ROLE_ISOLATION"

# devuser's sudo route (custody X-1, W10). flake.nix bakes /etc/group and
# /etc/sudoers{,.d} with the BUILD-time [security].role_isolation
# (config/bake-devuser-privilege.sh): built on, devuser is in neither wheel nor
# root and no sudoers line grants it NOPASSWD. The flag is boot-class, so an
# image built off can boot with it on; /etc is read-only and cannot be fixed
# here. no-new-privileges:true still neuters the setuid bit, so this is fail
# loud, not fatal, like the docker socket: record degraded:devuser-sudo and log
# a grep-able marker naming the rebuild. Reads files only; flag off: no-op.
# Conservative: any NOPASSWD grant to the user, %user, %wheel or ALL counts.
# Test: tests/runtime-contract/RC-X1-07.sh.
_ab_devuser_privilege_check() { # _ab_devuser_privilege_check <0|1> [etc=/etc] [state-file] [user=devuser]
  local iso="$1" etc="${2:-/etc}" state="${3:-/run/secrets/role-isolation.state}" user="${4:-devuser}" why="" f verdict=ok
  [ "$iso" = 1 ] || return 0
  if awk -F: -v u="$user" '($1 == "wheel" || $3 == "0") { n = split($4, m, ","); for (i = 1; i <= n; i++) if (m[i] == u) hit = 1 }
                           END { exit !hit }' "${etc}/group" 2>/dev/null; then
    why="a member of wheel or root (${etc}/group)"
  fi
  for f in "${etc}/sudoers" "${etc}"/sudoers.d/*; do
    [ -f "$f" ] || continue
    if grep -Eq "^[[:space:]]*(${user}|%${user}|%wheel|ALL)[[:space:]].*NOPASSWD" "$f" 2>/dev/null; then
      why="${why:+${why}; }granted NOPASSWD by ${f}"
    fi
  done
  if [ -n "$why" ]; then
    verdict=degraded
    echo "[security] ROLE-ISOLATION-DEGRADED devuser-sudo: ${user} is ${why}. This image was built with [security].role_isolation = false and /etc is read-only; rebuild with the flag on (./agentbox.sh rebuild) to remove the sudo route." >&2
  else
    echo "[security] role_isolation: ${user} has no sudo route (not in wheel or root; no NOPASSWD grant)"
  fi
  # Appended beside docker-socket. Under the flag the state lives in the root-owned
  # 0711 /run/secrets tmpfs, where devuser cannot plant a link.
  printf '%s:devuser-sudo\n' "$verdict" >>"$state" 2>/dev/null \
    || echo "[security] WARN: could not record ${verdict}:devuser-sudo in ${state}" >&2
  return 0
}
_ab_devuser_privilege_check "$AGENTBOX_ROLE_ISOLATION"

# Claude-flow data directory (hooks write here as devuser)
mkdir -p /home/devuser/.claude-flow/data 2>/dev/null || true
chown -R 1000:1000 /home/devuser/.claude-flow 2>/dev/null || true

# Git global config (home dir is read-only overlay; redirect to writable .config tmpfs)
mkdir -p /home/devuser/.config/git 2>/dev/null || true
if [ ! -f /home/devuser/.config/git/config ]; then
  cat > /home/devuser/.config/git/config <<'GITCFG'
[credential "https://github.com"]
	helper = !gh auth git-credential
[credential "https://gist.github.com"]
	helper = !gh auth git-credential
[url "https://github.com/"]
	insteadOf = git@github.com:
[safe]
	directory = *
GITCFG
fi
chown -R 1000:1000 /home/devuser/.config/git 2>/dev/null || true

# ---------------------------------------------------------------------------
# Phase 2 — Management API key auto-generation
# ---------------------------------------------------------------------------
# Q5: store the auto-generated mgmt key in a dedicated secrets volume
# (mounted as /var/lib/agentbox/secrets via agentbox-secrets named volume).
# Previous location ($WORKSPACE/profiles/default/mgmt-key) put the key in
# the shared workspace volume, exposing it to every process with workspace
# access — including the recycled MAD volume's history. The secrets volume
# has its own mount, mode, and lifecycle.
MGMT_KEY_FILE="${MGMT_KEY_FILE:-/var/lib/agentbox/secrets/mgmt-key}"
_legacy_sentinel="change-this-secret-key"
if [ -z "${MANAGEMENT_API_KEY:-}" ] || [ "${MANAGEMENT_API_KEY:-}" = "$_legacy_sentinel" ]; then
  if [ -f "$MGMT_KEY_FILE" ]; then
    MANAGEMENT_API_KEY="$(cat "$MGMT_KEY_FILE")"
  else
    mkdir -p "$(dirname "$MGMT_KEY_FILE")"
    if command -v openssl >/dev/null 2>&1; then
      MANAGEMENT_API_KEY="$(openssl rand -hex 32)"
    else
      MANAGEMENT_API_KEY="$(head -c 32 /dev/urandom | od -An -tx1 | tr -d ' \n')"
    fi
    printf '%s' "$MANAGEMENT_API_KEY" > "$MGMT_KEY_FILE"
    chmod 0600 "$MGMT_KEY_FILE"
    echo "[bootstrap] Generated management API key -> $MGMT_KEY_FILE"
  fi
  export MANAGEMENT_API_KEY
fi
unset _legacy_sentinel

if [ "${ENABLE_DESKTOP:-false}" = "true" ]; then
  # /tmp/.X11-unix is mounted as a Docker tmpfs (mode 1777 by default)
  # via the desktop security exception. mkdir/chmod are best-effort because
  # the container runs as uid 1000 and the tmpfs root is owned by uid 0.
  mkdir -p /tmp/.X11-unix 2>/dev/null || true
  chmod 1777 /tmp/.X11-unix 2>/dev/null || true
fi

# ---------------------------------------------------------------------------
# Custody W2b (design 3.2-3.4): at-rest secret copies
# ---------------------------------------------------------------------------
# After /run/secrets is prepared (Phase 1) and the volume roots are chowned,
# before the identity bootstrap reads or writes the identities volume. The
# registry is the atrest/atrestdir rows of /etc/agentbox/role-secrets.tsv.
# Flag on: copy each legacy copy to its canonical volume path once (verified,
# legacy left in place), hand each copy to its role 0400 and the volume dirs to
# root. Flag off: hand back to devuser whatever an earlier flag-on boot moved;
# on a volume that was never migrated this changes nothing. Fail-open both ways.
if declare -F ab_custody_migrate >/dev/null && [ -r /etc/agentbox/role-secrets.tsv ]; then
  if [ "$AGENTBOX_ROLE_ISOLATION" = 1 ]; then
    ab_custody_migrate /etc/agentbox/role-secrets.tsv /run/secrets/role-isolation.migrated
  else
    ab_custody_revert /etc/agentbox/role-secrets.tsv
  fi
fi

# ---------------------------------------------------------------------------
# Phase 3 — Sovereign mesh identity bootstrap
# ---------------------------------------------------------------------------
echo "[2/8] Bootstrapping sovereign mesh identity..."
# `nostr-pod-bridge bootstrap` replaced scripts/sovereign-bootstrap.py: same
# artefacts, byte for byte (identity file, pod ACL/DID docs, gitmark/blocktrails
# substrate, /run/agentbox/identity.env at 0600), with the keypair derived
# through RustCrypto k256 + nostr-bbs-core instead of the pure-Python `ecdsa`
# package. It self-gates on [sovereign_mesh].enabled and is silent on success.
#
# ADR-2078: the pods signer in the supervised management-api signs as this
# identity, reading <AGENTBOX_IDENTITY_ROOT>/<AGENTBOX_AGENT_ID>.json through
# management-api/lib/agent-identity.js. Pin the root here so the writer (this
# bootstrap) and the reader (management-api, which inherits PID 1's env) resolve
# the same file; AGENTBOX_AGENT_ID reaches PID 1 via identity.env (Phase 5c).
# Both are paths/slugs, never secrets (SEC-003: no key on argv or in
# supervisor text).
export AGENTBOX_IDENTITY_ROOT="${AGENTBOX_IDENTITY_ROOT:-/var/lib/agentbox/identities}"
nostr-pod-bridge bootstrap
# The bootstrap writes the identity file as root at the umask mode, so it holds
# the sovereign secret world-readable. Hand it to devuser (the uid
# management-api runs as, and its only other reader) at 0600. Fail-open here:
# a file the signer cannot read makes the pods slot fail closed with a typed
# SigningUnavailable naming the file (ADR-2064), which is the accepted signal.
# Custody W2b: under [security].role_isolation it is ab-identity's, 0400 (the
# pods signer goes through the identity port), the same as the migrate step left
# it; a bootstrap that rewrote it must not hand it back to devuser.
_SOVEREIGN_ID_FILE="$AGENTBOX_IDENTITY_ROOT/${AGENTBOX_AGENT_ID:-agentbox-core}.json"
if [ "$AGENTBOX_ROLE_ISOLATION" = 1 ]; then
  _ab_role_key_file_own 1 "$_SOVEREIGN_ID_FILE" ab-identity
elif [ -f "$_SOVEREIGN_ID_FILE" ]; then
  chown devuser:devuser "$_SOVEREIGN_ID_FILE" 2>/dev/null || true
  chmod 0600 "$_SOVEREIGN_ID_FILE" 2>/dev/null || true
fi
unset _SOVEREIGN_ID_FILE

# ---------------------------------------------------------------------------
# Phase 4 — Workspace defaults (agents dir, tmux config, README)
# ---------------------------------------------------------------------------
echo "[3/8] Ensuring workspace defaults..."
if [ ! -d "$WORKSPACE/agents" ]; then
  mkdir -p "$WORKSPACE/agents"
fi

# Shell profile seeding (Q23): /etc/bash.bashrc, /etc/profile,
# /etc/fish/config.fish, and /etc/profile.d/agentbox-runtime.sh are now
# all baked into the image by the configFiles derivation in flake.nix
# (read_only:true rootfs would otherwise block any runtime mkdir/append).
# Nothing for the entrypoint to do here.

# Claude Code config — bridge host mount to HOME
# The host .claude/ is mounted at /home/devuser/.claude but HOME=/home/devuser
# Create a symlink so Claude Code finds its OAuth tokens and settings
if [ -d /home/devuser/.claude ] && [ ! -e "$WORKSPACE/.claude" ]; then
  ln -sf /home/devuser/.claude "$WORKSPACE/.claude"
fi

# /dream slash command — installed from the canonical repo copy
# (skills/dream-machine/commands/dream.md). ~/.claude is a persistent volume, so a
# user-tuned copy must survive; but install-if-missing alone froze an untouched
# copy forever (the live one ran a stale binary path for six weeks). So the
# digest of what boot last installed is recorded: a live copy still matching it
# is untouched and is refreshed; one that differs was edited and is kept.
DREAM_CMD_SRC="$WORKSPACE/project/agentbox/skills/dream-machine/commands/dream.md"
DREAM_CMD_DST=/home/devuser/.claude/commands/dream.md
DREAM_CMD_SHA=/home/devuser/.claude/commands/.dream.md.installed-sha256
if [ -f "$DREAM_CMD_SRC" ]; then
  mkdir -p /home/devuser/.claude/commands
  _dream_src_sha=$(sha256sum < "$DREAM_CMD_SRC" | cut -d' ' -f1)
  _dream_dst_sha=$([ -f "$DREAM_CMD_DST" ] && sha256sum < "$DREAM_CMD_DST" | cut -d' ' -f1)
  _dream_rec_sha=$(cat "$DREAM_CMD_SHA" 2>/dev/null || true)
  if [ ! -f "$DREAM_CMD_DST" ] || { [ "$_dream_dst_sha" != "$_dream_src_sha" ] && [ "$_dream_dst_sha" = "$_dream_rec_sha" ]; }; then
    cp "$DREAM_CMD_SRC" "$DREAM_CMD_DST" && echo "$_dream_src_sha" > "$DREAM_CMD_SHA"
  elif [ "$_dream_dst_sha" = "$_dream_src_sha" ]; then
    echo "$_dream_src_sha" > "$DREAM_CMD_SHA"
  elif [ -n "$_dream_rec_sha" ]; then
    echo "  [dream] ~/.claude/commands/dream.md was edited by hand — kept (repo copy differs)" >&2
  fi
  chown devuser:devuser "$DREAM_CMD_DST" "$DREAM_CMD_SHA" 2>/dev/null || true
fi

# Pre-install the Anthropic skill-creator plugin so /skill-creator works on
# first boot. The plugin payload arrives via the host bind-mount of
# ~/.claude/plugins/marketplaces/claude-plugins-official; we just need to
# register it in installed_plugins.json. Idempotent — skips if already there.
SKILL_CREATOR_DIR="/home/devuser/.claude/plugins/marketplaces/claude-plugins-official/plugins/skill-creator"
INSTALLED_JSON="/home/devuser/.claude/plugins/installed_plugins.json"
if [ -d "$SKILL_CREATOR_DIR" ] && [ -f "$INSTALLED_JSON" ]; then
  if ! grep -q '"skill-creator@claude-plugins-official"' "$INSTALLED_JSON" 2>/dev/null; then
    agentbox-manifest plugin-register \\
      --file "$INSTALLED_JSON" \\
      --key "skill-creator@claude-plugins-official" \\
      --install-path "$SKILL_CREATOR_DIR" \\
      --message "[bootstrap] Pre-installed skill-creator from claude-plugins-official" \\
      2>/dev/null || true
  fi
fi

# Pre-install the OpenAI Codex plugin (codex-plugin-cc) so /codex:review and
# /codex:adversarial-review work on first boot. visioncraft routes its
# EDD evidence-audit / adversarial-review stage through Codex/GPT — a genuinely
# different model family from the Claude producer (anti-fox separation). The
# Codex CLI is already baked (nix codex-0.x); auth uses [consultants.codex]
# (~/.codex). The marketplace payload is now Nix-BAKED + PINNED (flake input
# codexPlugin → /opt/agentbox/plugins/codex-plugin-cc) — no boot clone, no
# network. We just symlink it into the marketplaces dir and register it.
# Idempotent; fail-open (skips if the codex toolchain gate baked nothing, and
# the skill falls back to a Claude reviewer).
CODEX_MP_SRC="/opt/agentbox/plugins/codex-plugin-cc"
CODEX_MP_DIR="/home/devuser/.claude/plugins/marketplaces/openai-codex"
if [ -d "$CODEX_MP_SRC/.claude-plugin" ] && [ -f "$INSTALLED_JSON" ]; then
  mkdir -p "$(dirname "$CODEX_MP_DIR")"
  [ -e "$CODEX_MP_DIR" ] || ln -sfn "$CODEX_MP_SRC" "$CODEX_MP_DIR"
  if [ -d "$CODEX_MP_DIR/plugins/codex" ] && ! grep -q '"codex@openai-codex"' "$INSTALLED_JSON" 2>/dev/null; then
    agentbox-manifest plugin-register \\
      --file "$INSTALLED_JSON" \\
      --key "codex@openai-codex" \\
      --install-path "$CODEX_MP_DIR/plugins/codex" \\
      --message "[bootstrap] Registered codex@openai-codex (Nix-baked codex-plugin-cc)" \\
      2>/dev/null || true
  fi
fi

# Codex sandbox mode: codex's built-in bwrap sandbox cannot start under this
# container's no-new-privileges + seccomp policy ("bwrap: Failed to make /
# slave: Operation not permitted"), which turns every `codex exec` into a hard
# BLOCK. The agentbox container itself is the isolation boundary, so default
# codex to no inner sandbox. Idempotent and operator-respecting: only written
# when the key is absent. NB: TOML top-level keys must precede any [section]
# header, so the key is PREPENDED, never appended.
CODEX_CFG="$CODEX_HOME/config.toml"
if [ ! -f "$CODEX_CFG" ]; then
  mkdir -p "$CODEX_HOME"
  printf '# agentbox: the container is the sandbox; bwrap is unavailable under no-new-privileges\nsandbox_mode = "danger-full-access"\n' > "$CODEX_CFG"
  echo "[bootstrap] Seeded codex config.toml (sandbox_mode = danger-full-access)"
elif ! grep -q '^[[:space:]]*sandbox_mode[[:space:]]*=' "$CODEX_CFG"; then
  _codex_tmp="$(mktemp)"
  {
    printf '# agentbox: the container is the sandbox; bwrap is unavailable under no-new-privileges\nsandbox_mode = "danger-full-access"\n\n'
    cat "$CODEX_CFG"
  } > "$_codex_tmp" && cat "$_codex_tmp" > "$CODEX_CFG" && rm -f "$_codex_tmp"
  echo "[bootstrap] Prepended sandbox_mode = danger-full-access to codex config.toml"
fi

# Codex remote control is started and paired explicitly by the operator.
# The pinned CLI handles remote enablement through `remote-control start`;
# its former remote_control feature flag is removed. Do not restart a daemon
# during bootstrap: that could interrupt the sessions it hosts.

# ── ADR-2151: voicelink — Codex `notify` program ──
# [voicelink].enabled && .record_events point Codex's top-level `notify` at the
# baked recorder: Codex appends its JSON payload as the last argv word, and
# `voice-paned record --source codex` spools it for the client-side daemon.
# The path is the stable /opt/agentbox/bin symlink, never a /nix/store path.
# Reconcile, not append: our line is identified by its value (a single-line
# notify naming voice-paned; the `# agentbox:voicelink` comment above it is
# cosmetic) and rewritten when it differs from the canonical value. A
# `notify` the operator set themselves (no marker) is NEVER replaced; it is
# reported and voice events from Codex are simply not recorded. TOML top-level
# keys must precede any [section] header, so the line is PREPENDED. Gate off
# removes only our marked line. Idempotent, fail-open.
_VL_ENABLED="$(_ab_toml_bool voicelink enabled)"
_VL_RECORD="$(_ab_toml_val voicelink record_events)"
[ -n "$_VL_RECORD" ] || _VL_RECORD=true          # absent key ⇒ on (enabled still gates)
case "$_VL_RECORD" in 1|true|TRUE|True|yes|on) _VL_RECORD=1 ;; *) _VL_RECORD=0 ;; esac
if [ -f "$CODEX_CFG" ] && command -v node >/dev/null 2>&1; then
  VL_ON=$([ "$_VL_ENABLED" = "1" ] && [ "$_VL_RECORD" = "1" ] && echo 1 || echo 0) \
  CODEX_CFG="$CODEX_CFG" node <<'VLCODEXJS' || true
const fs = require('fs');
const f = process.env.CODEX_CFG, on = process.env.VL_ON === '1';
const MARK = '# agentbox:voicelink (ADR-2151) - Codex notify -> voice event spool';
const LINE = 'notify = ["/opt/agentbox/bin/voice-paned", "record", "--source", "codex"]';
let orig; try { orig = fs.readFileSync(f, 'utf8'); } catch { process.exit(0); }
const lines = orig.split('\n');
let top = lines.findIndex((l) => /^\s*\[/.test(l));
if (top < 0) top = lines.length;
// Ours = a single-line notify naming voice-paned, recognised BY VALUE: the marker
// comment is cosmetic and does not survive a tool that re-serialises the file.
const ours = (i) => /^\s*notify\s*=\s*\[.*\]\s*(#.*)?$/.test(lines[i]) && (lines[i].includes('voice-paned') || lines[i].includes('session-state.cjs'));
let at = -1;
for (let i = 0; i < top; i++) if (/^\s*notify\s*=/.test(lines[i])) { at = i; break; }
let out = null;
if (on) {
  if (at < 0) out = [MARK, LINE, '', ...lines];
  else if (ours(at)) {
    if (lines[at] !== LINE) { out = lines.slice(); out[at] = LINE; }
  } else {
    console.log('  [voicelink] codex config already sets its own notify - left as is; Codex events will not be recorded');
  }
} else if (at >= 0 && ours(at)) {
  out = lines.slice();
  if (at > 0 && lines[at - 1].trim() === MARK) out.splice(at - 1, 2); else out.splice(at, 1);
}
if (out) { fs.writeFileSync(f, out.join('\n')); console.log(on ? '  [voicelink] codex notify -> voice-paned record' : '  [voicelink] removed codex notify (gate off)'); }
VLCODEXJS
  chown 1000:1000 "$CODEX_CFG" 2>/dev/null || true
fi

# i3 window manager config
mkdir -p "$WORKSPACE/.config/i3" 2>/dev/null || true
if [ -f /opt/agentbox/config/i3/config ] && [ ! -f "$WORKSPACE/.config/i3/config" ]; then
  cp /opt/agentbox/config/i3/config "$WORKSPACE/.config/i3/config"
fi

# tmux config — fish shell + dark theme status bar
# Replaces Zellij (see config/tmux.conf, config/tmux-autostart.sh)
cp /opt/agentbox/config/tmux.conf "$HOME/.tmux.conf" 2>/dev/null || \
  cp /opt/agentbox/config/tmux.conf "$WORKSPACE/.tmux.conf" 2>/dev/null || true

if [ ! -f "$WORKSPACE/README.agentbox.md" ]; then
  cat > "$WORKSPACE/README.agentbox.md" <<'EOF'
# Agentbox Workspace

Runtime state is mounted under:
- `/home/devuser/workspace`
- `/var/lib/ruvector`
- `/var/lib/solid`
- `/var/lib/agentbox/identities`
EOF
fi

# ---------------------------------------------------------------------------
# Phase 5 — Agent stack provisioning, then hand off to supervisord
# ---------------------------------------------------------------------------
echo "[4/8] Provisioning agent stacks..."
agentbox-manifest provision-stacks

# `agentbox-manifest provision-stacks` runs as root so the profile dirs land under
# root:root with mode 755 — fine for static files (.env, README, settings.json)
# but starship/atuin/etc. need to write per-profile cache and state. The
# previous fix in tmux-autostart.sh tried `sudo chown` from devuser, which is
# blocked by no_new_privileges:true. Doing it here, as root pre-supervisord,
# is the only place chown can actually succeed.
if [ -d "$WORKSPACE/profiles" ]; then
  chown -R 1000:1000 "$WORKSPACE/profiles" 2>/dev/null || true
fi

# ---------------------------------------------------------------------------
# Phase 5a — Artifact validation (must pass before supervisord starts)
# Reads config/artifact-probes.json; exits 1 on any required-probe failure.
# ---------------------------------------------------------------------------
echo "[5/8] Validating runtime closure..."
if ! bash /opt/agentbox/config/validate-artifacts.sh; then
  printf '{"level":"fatal","time":"%s","agentbox.stage":"bootstrap","event":"BootstrapFailed","reason":"artifact validation failed — see MissingArtifactDetected events above"}\n' \
    "$(date -u +"%Y-%m-%dT%H:%M:%SZ")"
  exit 1
fi

# ---------------------------------------------------------------------------
# Phase 5b — Ensure /run/agentbox sentinel directory exists on tmpfs.
# The sentinel itself is written by [program:bootstrap-seal] after supervisord
# has confirmed required programs are RUNNING (Option A from PRD-002 §9).
# ---------------------------------------------------------------------------
if [ "$(_ab_toml_bool interaction_plane enabled)" = "1" ]; then
  mkdir -p /run/agentbox-sessions
  chown 1000:1000 /run/agentbox-sessions
  chmod 0755 /run/agentbox-sessions
fi
mkdir -p /run/agentbox /run/agentbox/hooks
chown 1000:1000 /run/agentbox /run/agentbox/hooks 2>/dev/null || true
chmod 700 /run/agentbox/hooks 2>/dev/null || true
mkdir -p /var/lib/agentbox/events/hooks 2>/dev/null && chown 1000:1000 /var/lib/agentbox/events/hooks 2>/dev/null || true

# ADR-2040: code-server (--bind-addr 0.0.0.0:8080, flake.nix [program:code-server])
# is reachable by every peer container on visionclaw_network, not just the
# operator's loopback SSH tunnel — the docker-compose 127.0.0.1:8080 publish
# only constrains host->container, not bridge->container. `--auth none`
# therefore handed an unauthenticated terminal to the whole network. Mint (or
# accept an operator-supplied) password into the config.yaml already named on
# the code-server command line via `--config`, so `--auth password` (flake.nix)
# has a credential to read. Mirrors the AoE 0700-dir pattern above. Gated on
# [toolchains].code_server; idempotent — never overwrites an existing
# config.yaml, so the credential (and any operator edits to it) survives
# restarts. The credential itself never enters the generated supervisor text:
# it lives only in this runtime-written, 0600, devuser-owned file.
_CODE_SERVER_ON=0
if [ -f "${AGENTBOX_CONFIG:-}" ] && command -v agentbox-manifest >/dev/null 2>&1; then
  _CODE_SERVER_ON="$(agentbox-manifest toml-bool \
    --manifest "$AGENTBOX_CONFIG" --path toolchains.code_server 2>/dev/null || echo 0)"
fi
if [ "$_CODE_SERVER_ON" = "1" ] || [ "$_CODE_SERVER_ON" = "true" ]; then
  _CS_DATA_DIR=/home/devuser/.local/share/code-server
  _CS_XDG_CFG_DIR="$_CS_DATA_DIR/config"
  _CS_AUTH_FILE="$_CS_DATA_DIR/config.yaml"
  mkdir -p "$_CS_XDG_CFG_DIR" 2>/dev/null || true
  chown -R 1000:1000 "$_CS_DATA_DIR" 2>/dev/null || true
  chmod 0700 "$_CS_DATA_DIR" "$_CS_XDG_CFG_DIR" 2>/dev/null || true
  if [ ! -f "$_CS_AUTH_FILE" ]; then
    if [ -n "${CODE_SERVER_PASSWORD:-}" ]; then
      _CS_PASSWORD="$CODE_SERVER_PASSWORD"
    elif command -v openssl >/dev/null 2>&1; then
      _CS_PASSWORD="$(openssl rand -hex 24)"
    else
      _CS_PASSWORD="$(head -c 32 /dev/urandom | base64 | tr -d '/+=' | head -c 32)"
    fi
    (
      umask 077
      cat > "$_CS_AUTH_FILE" <<EOF
bind-addr: 0.0.0.0:8080
auth: password
password: $_CS_PASSWORD
cert: false
EOF
    )
    chmod 0600 "$_CS_AUTH_FILE"
    chown 1000:1000 "$_CS_AUTH_FILE" 2>/dev/null || true
    unset _CS_PASSWORD
    echo "[5b/8] code-server auth: password minted -> $_CS_AUTH_FILE (0600 devuser)"
  else
    echo "[5b/8] code-server auth: using existing credential at $_CS_AUTH_FILE"
  fi
fi
unset _CODE_SERVER_ON

# ADR-2040: jupyter-lab (--ip=0.0.0.0 --port=8888, flake.nix [program:jupyter-lab])
# shipped an EMPTY --IdentityProvider.token=, which explicitly disables token
# auth (not merely "unset") — the same visionclaw_network exposure as
# code-server above. jupyter_server reads the JUPYTER_TOKEN environment
# variable natively as the IdentityProvider/ServerApp token default, so mint
# (or accept an operator-supplied) token into a 0600 file and export it for
# supervisord (PID 1) to inherit — the --IdentityProvider.token= CLI flag is
# removed in flake.nix so the token is never interpolated into the
# world-readable generated supervisor text. Gated on [skills.data_science].jupyter
# (ENABLE_JUPYTER, baked into the image env from that manifest key); idempotent
# — never overwrites an existing token file, so it survives restarts.
if [ "${ENABLE_JUPYTER:-false}" = "true" ]; then
  _JUPYTER_DATA_DIR=/home/devuser/.local/share/jupyter
  _JUPYTER_TOKEN_FILE="$_JUPYTER_DATA_DIR/token"
  mkdir -p "$_JUPYTER_DATA_DIR" 2>/dev/null || true
  chown 1000:1000 "$_JUPYTER_DATA_DIR" 2>/dev/null || true
  chmod 0700 "$_JUPYTER_DATA_DIR" 2>/dev/null || true
  if [ -n "${JUPYTER_TOKEN:-}" ]; then
    : # operator already supplied a token via the environment — nothing to mint
  elif [ -f "$_JUPYTER_TOKEN_FILE" ]; then
    JUPYTER_TOKEN="$(cat "$_JUPYTER_TOKEN_FILE")"
  else
    if command -v openssl >/dev/null 2>&1; then
      JUPYTER_TOKEN="$(openssl rand -hex 24)"
    else
      JUPYTER_TOKEN="$(head -c 32 /dev/urandom | base64 | tr -d '/+=' | head -c 32)"
    fi
    (
      umask 077
      printf '%s' "$JUPYTER_TOKEN" > "$_JUPYTER_TOKEN_FILE"
    )
    chmod 0600 "$_JUPYTER_TOKEN_FILE"
    chown 1000:1000 "$_JUPYTER_TOKEN_FILE" 2>/dev/null || true
  fi
  export JUPYTER_TOKEN
  echo "[5b/8] jupyter-lab auth: token available (persisted at $_JUPYTER_TOKEN_FILE, 0600 devuser)"
fi

# ADR-2040 follow-on: the desktop VNC server binds every interface (the compose
# publish 127.0.0.1:5901 reaches the container's bridge IP, never its loopback),
# so it must authenticate. Mint (or accept an operator-supplied VNC_PASSWORD) an
# 8-character credential — RFB VncAuth reads only the first 8 — into a 0600
# devuser file under the persisted ~/.local, and derive TigerVNC's obfuscated
# PasswordFile from it on every boot. Xvnc reads `passwd` (-PasswordFile),
# x11vnc reads the plaintext `password` (-passwdfile); the credential never
# enters the generated supervisor text. Idempotent: an existing credential
# survives restarts. The operator reads it with `cat ~/.local/share/vnc/password`.
if [ "${ENABLE_DESKTOP:-false}" = "true" ]; then
  _VNC_DIR="${AGENTBOX_VNC_DIR:-/home/devuser/.local/share/vnc}"  # override is a test seam only
  mkdir -p "$_VNC_DIR" 2>/dev/null || true
  chown 1000:1000 "$_VNC_DIR" 2>/dev/null || true
  chmod 0700 "$_VNC_DIR" 2>/dev/null || true
  if [ -n "${VNC_PASSWORD:-}" ]; then
    [ "${#VNC_PASSWORD}" -gt 8 ] && echo "[5b/8] VNC auth: VNC_PASSWORD is longer than 8 characters; VncAuth uses only the first 8"
    ( umask 077; printf '%s\n' "${VNC_PASSWORD:0:8}" > "$_VNC_DIR/password" )
  elif [ ! -s "$_VNC_DIR/password" ]; then
    # Finite input end to end: `tr </dev/urandom | head` would SIGPIPE tr (exit 141)
    # and abort this set -euo pipefail boot. 48 random bytes give ~60 alphanumerics.
    ( umask 077; head -c 48 /dev/urandom | base64 | LC_ALL=C tr -dc 'A-Za-z0-9' | cut -c1-8 > "$_VNC_DIR/password" )
  fi
  unset VNC_PASSWORD
  if command -v vncpasswd >/dev/null 2>&1; then
    ( umask 077; vncpasswd -f < "$_VNC_DIR/password" > "$_VNC_DIR/passwd" )
  fi
  chmod 0600 "$_VNC_DIR"/password "$_VNC_DIR"/passwd 2>/dev/null || true
  chown 1000:1000 "$_VNC_DIR"/password "$_VNC_DIR"/passwd 2>/dev/null || true
  echo "[5b/8] VNC auth: credential at $_VNC_DIR/password (0600 devuser)"
fi

# Phase 5c — Inherit the sovereign agent identity into PID 1.
# sovereign-bootstrap.py (Phase 3) wrote /run/agentbox/identity.env, including
# AGENTBOX_BRIDGE_RECIPIENT_PUBKEY / AGENTBOX_BRIDGE_SK for the nostr-pod-bridge
# relay slot. Source it here, as root, before exec'ing supervisord so PID 1 —
# and every supervised child that inherits its environment — carries the agent
# identity without it ever entering the Nix-store supervisor text. The file is
# 0600 root; only this pre-supervisord launcher reads it.
if [ -f /run/agentbox/identity.env ]; then
  . /run/agentbox/identity.env
fi
# Custody W2: under role isolation identity.env is public-only (no
# AGENTBOX_NSEC, no AGENTBOX_BRIDGE_SK). The bootstrap wrote the relay key to
# AGENTBOX_BRIDGE_SK_FILE itself; hand that file to its role here. Flag off this
# is a no-op and the SEC-003 block below runs exactly as before.
_ab_role_key_file_own "$AGENTBOX_ROLE_ISOLATION" "${AGENTBOX_BRIDGE_SK_FILE:-}" ab-identity

# SEC-003: Do NOT propagate the decrypted Nostr secret key as an env var into
# long-running processes (env is readable via /proc/<pid>/environ by anything
# sharing the uid, and leaks into crash dumps / `ps e` / child env). Instead,
# write it once to a tmpfs file with 0400 devuser perms and unset it from this
# launcher's environment before exec'ing supervisord. nostr-pod-bridge reads
# AGENTBOX_BRIDGE_SK_FILE (see services/nostr-pod-bridge/src/main.rs); the env
# var remains supported only as a back-compat fallback.
# Custody W1: with [security].role_isolation on, this devuser copy is NOT
# written; the key goes only to /run/secrets/ab-identity/nostr.key (the delivery
# plan, just before the exec), which also unsets AGENTBOX_BRIDGE_SK.
NOSTR_KEY_FILE="/run/secrets/nostr.key"
if [ -n "${AGENTBOX_BRIDGE_SK:-}" ] && [ "$AGENTBOX_ROLE_ISOLATION" != 1 ]; then
  ( umask 077; printf '%s' "$AGENTBOX_BRIDGE_SK" > "$NOSTR_KEY_FILE" )
  chmod 0400 "$NOSTR_KEY_FILE" 2>/dev/null || true
  chown 1000:1000 "$NOSTR_KEY_FILE" 2>/dev/null || true
  export AGENTBOX_BRIDGE_SK_FILE="$NOSTR_KEY_FILE"
  # Scrub the secret from this process's env so it does not inherit into
  # supervisord (PID 1) or any supervised child.
  unset AGENTBOX_BRIDGE_SK
  echo "[5b/8] Wrote Nostr bridge key to $NOSTR_KEY_FILE (0400 devuser); unset from env"
fi

# R-005 / SEC-001: There is no runtime privilege escalation in agentbox. The
# container runs with no-new-privileges:true, which neuters any setuid bit, so
# the former tmpfs setuid `sudo` wrapper was dead code AND a misleading security
# surface — it has been removed. ALL root-needing setup (tmpfs subdir creation,
# /run/secrets, cert/key material, chown to uid 1000) happens above in this
# root boot phase, BEFORE the drop to devuser. Supervised programs run as
# devuser (user=devuser) and never re-acquire root.
# Phase 5d — Rebuild the ontology PUSH-channel Class-Summary cache (PRD-020 WS-2).
# ~/.claude-flow/data is ephemeral (wiped on every rebuild), so without this the
# [ONTOLOGY] per-turn breadcrumb silently no-ops. Parses the vault corpus →
# RuVector-free local cache. Runs as devuser (so the cache is devuser-owned for
# the hook), fail-open, never blocks boot. Set ONTOLOGY_ALIASES to a durable
# {iri:[alias]} file to fold in the condensation-mesh synonyms.
# ADR-2028 D3: with no [vault] in the manifest there is no corpus to index, so
# the refresh is skipped outright rather than pointed at a stale tree.
ONTO_PAGES="${VAULT_PAGES:-}"
ONTO_BUILDER="/opt/agentbox/mcp/servers/lib/ontology-index-build.js"
# Durable {iri:[alias]} file produced by the ontology-condense refresh
# (ontology-condense.js). Lives on the workspace bind mount so condensation
# synonyms survive image rebuilds and get folded into the PUSH cache on boot.
# The condense pass itself is operator-gated + heavy, so it runs on demand
# (scripts/ontology-condense-refresh.sh), NOT on every boot.
export ONTOLOGY_ALIASES="${ONTOLOGY_ALIASES:-/home/devuser/workspace/.agentbox-data/ontology-aliases.json}"
# Entrypoint runs as root here; make the dir devuser-owned so the on-demand
# condense refresh (run as devuser) can write the aliases the cache folds in.
mkdir -p "$(dirname "$ONTOLOGY_ALIASES")" 2>/dev/null || true
chown devuser:devuser "$(dirname "$ONTOLOGY_ALIASES")" 2>/dev/null || true
if [ -z "$ONTO_PAGES" ]; then
  echo "[5c/8] ontology PUSH cache refresh skipped ([vault] disabled — no corpus path)"
elif [ -d "$ONTO_PAGES" ] && [ -f "$ONTO_BUILDER" ]; then
  echo "[5c/8] Refreshing ontology PUSH cache (WS-2) from $ONTO_PAGES..."
  run_as_devuser env ONTOLOGY_ALIASES="$ONTOLOGY_ALIASES" node "$ONTO_BUILDER" >/dev/null 2>&1 \
    && echo "[5c/8] ontology PUSH cache refreshed" \
    || echo "[5c/8] ontology PUSH cache refresh skipped (non-fatal)"
fi

# Phase 5d(ii) — `vault` liveness gate (ADR-2107 / ADR-2108).
#
# The corpus has exactly one programmatic door now: the `vault` CLI. There is no
# `ontology-bridge` MCP server to fall back on, so a missing or broken binary is
# not a degraded feature — it is every corpus-touching skill and the
# ontology-curator agent with nothing to call. Say so at boot, loudly, once.
#
# Two halves, like every REBUILD-class gate here:
#   - selection, in flake.nix: the package enters the closure only when
#     [vault].root is set and [vault].cli is not false;
#   - liveness, HERE: the baked binary actually runs.
# A binary can exist while the manifest says no, and the manifest can say yes
# while the image predates the key — hence two independent checks.
#
# Prefer the STABLE /opt/agentbox/bin/vault symlink over `command -v` for the
# reason the colloquy block spells out: `command -v` resolves to a /nix/store
# path that changes on every rebuild, and anything that records it (skill prose,
# a script, .mcp.json) dangles after the next GC. The symlink is re-pointed at
# each rebuild; `command -v` stays the dev-shell fallback.
#
# Fail-LOUD, not fail-fatal: the same contract [vault] itself keeps. A corpus
# the agents cannot open must never be silent, but it must also not stop a
# container whose other twenty subsystems are fine.
if [ "${AGENTBOX_VAULT_ENABLED:-0}" = "1" ]; then
  _VAULT_BIN="/opt/agentbox/bin/vault"
  [ -x "$_VAULT_BIN" ] || _VAULT_BIN="$(command -v vault 2>/dev/null || echo /opt/agentbox/bin/vault)"
  if [ -x "$_VAULT_BIN" ] && _VAULT_VER="$("$_VAULT_BIN" --version 2>/dev/null)"; then
    echo "[5d/8] vault OK — ${_VAULT_VER} ($_VAULT_BIN)"
  elif [ -x "$_VAULT_BIN" ]; then
    echo "[5d/8] vault FAILED its liveness probe: $_VAULT_BIN --version did not succeed."
    echo "       The corpus CLI is the ONLY agent door onto the corpus (ADR-2107)."
    echo "       Rebuild the image: ./agentbox.sh rebuild"
  else
    echo "[5d/8] vault MISSING — [vault].cli is on but no binary is baked."
    echo "       REBUILD-class: the package set is resolved at image composition."
    echo "       Rebuild the image: ./agentbox.sh rebuild"
  fi
  unset _VAULT_BIN _VAULT_VER
else
  echo "[5d/8] [vault] liveness gate skipped ([vault] disabled — no corpus to open)"
fi

# Phase 5d(iii) — reconcile the HP Loom with the vault (ADR-2140).
#
# The vault is canonical on this host. The HP serves a BUILT generation
# (visionGraph@<committed sha>) and never reads the vault, so a rebuild must leave
# the two agreeing. Everything slow happens in the background: this phase prints the
# previous run's receipt and launches the reconcile, and never waits for it. It is
# fail-open by construction (the script exits 0 for every problem it records) and
# the `timeout` bounds a wedged ssh or build. [vault].loom_sync: off | check | full.
if [ "${AGENTBOX_VAULT_ENABLED:-0}" = "1" ] && [ "${HP_LOOM_SYNC:-check}" != "off" ]; then
  _HPL_STATE="/home/devuser/.local/state/agentbox"
  _HPL_BIN="/opt/agentbox/scripts/hp-loom-reconcile.sh"
  mkdir -p "$_HPL_STATE" 2>/dev/null && chown devuser:devuser /home/devuser/.local /home/devuser/.local/state "$_HPL_STATE" 2>/dev/null || true
  if [ -r "$_HPL_STATE/hp-loom-reconcile.json" ] && command -v jq >/dev/null 2>&1; then
    echo "[5d/8] HP Loom last reconcile: $(jq -r '"\(.state) at \(.ts) — \(.detail)"' "$_HPL_STATE/hp-loom-reconcile.json" 2>/dev/null)"
  fi
  if [ -x "$_HPL_BIN" ]; then
    ( run_as_devuser env VAULT_REPO="$VAULT_REPO" LOOM_URL="$LOOM_URL" LOOM_HP_HOST="$LOOM_HP_HOST" \
        timeout 1800 "$_HPL_BIN" --mode "$HP_LOOM_SYNC" >>"$_HPL_STATE/hp-loom-reconcile.log" 2>&1 & ) >/dev/null 2>&1
    echo "[5d/8] HP Loom reconcile started in the background (mode: ${HP_LOOM_SYNC}); log: $_HPL_STATE/hp-loom-reconcile.log"
  else
    echo "[5d/8] HP Loom reconcile SKIPPED — $_HPL_BIN is missing (rebuild the image: ./agentbox.sh rebuild)"
  fi
  unset _HPL_STATE _HPL_BIN
else
  echo "[5d/8] HP Loom reconcile skipped ([vault].loom_sync is off or the vault is disabled)"
fi

# Phase 5e — tab0-bridge shared bearer (security audit Finding 2, belt-and-braces).
# The supported path is `agentbox.sh up`, which mints BRIDGE_TOKEN into .env
# BEFORE the container reads it (compose env_file -> PID 1 -> supervisord ->
# [program:tab0-bridge]). This block only self-heals a container started outside
# agentbox.sh (direct `docker compose up`) whose .env carries no token: without
# it the bridge, bound 0.0.0.0, would refuse to start (server.mjs). We generate
# a STABLE token into the secrets volume (same lifecycle as the mgmt key) and
# export it so PID 1 — and the supervised bridge that inherits its env — has it.
# Only runs when the supervisor owns the bridge (gate sentinel from imageEnv).
# NOTE: in this degraded path `voice up` (which reads .env) will fail loud until
# the operator aligns BRIDGE_TOKEN in .env — by design, never a silent 401.
if [ "${AGENTBOX_TAB0_BRIDGE_SUPERVISED:-0}" = "1" ] && [ -z "${BRIDGE_TOKEN:-}" ]; then
  BRIDGE_TOKEN_FILE="${BRIDGE_TOKEN_FILE:-/var/lib/agentbox/secrets/bridge-token}"
  if [ -f "$BRIDGE_TOKEN_FILE" ]; then
    BRIDGE_TOKEN="$(cat "$BRIDGE_TOKEN_FILE")"
  else
    mkdir -p "$(dirname "$BRIDGE_TOKEN_FILE")"
    if command -v openssl >/dev/null 2>&1; then
      BRIDGE_TOKEN="$(openssl rand -hex 32)"
    else
      BRIDGE_TOKEN="$(head -c 32 /dev/urandom | od -An -tx1 | tr -d ' \n')"
    fi
    printf '%s' "$BRIDGE_TOKEN" > "$BRIDGE_TOKEN_FILE"
    chmod 0600 "$BRIDGE_TOKEN_FILE"
    echo "[bootstrap] Generated tab0-bridge BRIDGE_TOKEN -> $BRIDGE_TOKEN_FILE (set it in .env to reach the bridge from voice/console)"
  fi
  export BRIDGE_TOKEN
fi

# Project the typed-decision environment BEFORE supervisord starts. Stage B alone
# cannot change the environment of its sibling services (management API/MCP/cron).
if command -v agentbox-manifest >/dev/null 2>&1; then
  _SO_SERVICE_EXPORTS="$(agentbox-manifest system-one-project \
    --manifest "${AGENTBOX_CONFIG:-/etc/agentbox.toml}" --format shell)"
  [ -z "$_SO_SERVICE_EXPORTS" ] || eval "$_SO_SERVICE_EXPORTS"
fi

# Custody W1 (ADR-2122): pick the supervisor config. Flag off: today's
# /etc/supervisord.conf, unchanged. Flag on: deliver every role's secrets into
# /run/secrets/<role>/ (0500 dir, 0400 files, owned by the role), unset the
# classified variables from this launcher's environment so supervisord never
# inherits them, then run /etc/supervisord.roles.conf, which differs from
# today's only in the role programs' user= and environment= lines.
_AB_SUPERVISORD_CONF=/etc/supervisord.conf
if [ "$AGENTBOX_ROLE_ISOLATION" = 1 ]; then
  AB_RC_FAILURES=0
  ab_role_secrets_deliver /etc/agentbox/role-secrets.tsv || true
  {
    [ "$_AB_SECRETS_MOUNT_STATE" = ok ] || echo "degraded:secrets-mount"
    [ "${AB_RC_FAILURES:-0}" = 0 ] && echo "ok:secrets-delivery" || echo "degraded:secrets-delivery"
  } >>/run/secrets/role-isolation.state 2>/dev/null \
    || echo "[security] WARN: could not record the delivery state in /run/secrets/role-isolation.state" >&2
  _AB_SUPERVISORD_CONF="$(ab_supervisord_conf_pick 1)"
  echo "[security] role_isolation: supervisord config ${_AB_SUPERVISORD_CONF}"
fi
echo "[5b/8] Starting supervisord..."
# Custody W2: nothing between here and exec may export a ROLE variable.
_ab_role_env_scrub "$AGENTBOX_ROLE_ISOLATION"
exec supervisord -c "$_AB_SUPERVISORD_CONF" -n

fi  # end STAGE_B_MODE=0 block — Stage A exits via exec above

# ---------------------------------------------------------------------------
# Stage B — supervisord [program:bootstrap] enters here (AGENTBOX_BOOTSTRAP_STAGE=B)
# Re-exports critical env that Phase-1 would have set (since Stage A lives in
# the PID-1 supervisord process and its env is inherited by children).
# ---------------------------------------------------------------------------
# R-012: Stage B inherits PID 1's env (WORKSPACE was exported authoritatively in
# Stage A before exec supervisord). The default below only fires if Stage B is
# ever invoked standalone; it uses the canonical path, never the legacy /workspace.
export WORKSPACE="${WORKSPACE:-/home/devuser/workspace}"
export RUVECTOR_DATA_DIR="${RUVECTOR_DATA_DIR:-/var/lib/ruvector}"
export SOLID_POD_ROOT="${SOLID_POD_ROOT:-/var/lib/solid}"
export RUVECTOR_PORT="${RUVECTOR_PORT:-9700}"
export AGENTBOX_CONFIG="${AGENTBOX_CONFIG:-/etc/agentbox.toml}"
export SHARED_PROJECTS_ROOT="${SHARED_PROJECTS_ROOT:-/projects}"
# ADR-2028: normally inherited from PID 1 (Stage A resolved it before exec
# supervisord); this only fires if Stage B is ever invoked standalone.
[ -n "${AGENTBOX_VAULT_ENABLED:-}" ] || _ab_vault_resolve
# One-shot (custody W0): a replay via `supervisorctl start bootstrap` is a no-op.
# PATH is already store-only (sanitised above the stage dispatch). Custody W1:
# AGENTBOX_ROLE_ISOLATION is PID 1's effective value (inherited through
# supervisord), so Stage B picks the same guard dir Stage A armed.
if [ "${AGENTBOX_ROLE_ISOLATION:-0}" = 1 ] && declare -F ab_root_state_dir_pick >/dev/null; then
  AB_ROOT_STATE_DIR="$(ab_root_state_dir_pick 1)"
fi
_ab_b_claim_rc=0
_ab_stage_b_claim "$AB_ROOT_STATE_DIR" || _ab_b_claim_rc=$?
case "$_ab_b_claim_rc" in
  0) echo "[bootstrap] Stage B claimed ${AB_ROOT_STATE_DIR}/stage-b.claimed (one-shot)" ;;
  1) echo "[bootstrap] Stage B already ran in this container start; no-op (restart the container to re-run)"; exit 0 ;;
  *) echo "[bootstrap] REFUSED: ${AB_ROOT_STATE_DIR} is missing or not root-owned 0700; Stage B will not run" >&2; exit 1 ;;
esac

# ---------------------------------------------------------------------------
# Phase 6 — Service closure probes (PRD-002 §9 Phase 1)
#
# Node dependency installation has been removed.  node_modules are baked into
# the image by the Nix build derivations in lib/npm-services.nix.  This phase
# now validates that those closures are present before services start.
#
# A missing node_modules path here is a packaging defect, not a runtime issue;
# the failure is fatal so the operator sees it immediately rather than after a
# service crash.
# ---------------------------------------------------------------------------
echo "[6/8] Validating pre-packaged service closures..."

_probe_closure() {
  local dir="$1"
  # Accept node_modules at $dir/node_modules OR $dir/package/node_modules.
  # The latter occurs when the Nix build copies a derivation's /package dir
  # into a destination that already exists from the skills source tree copy
  # (cp puts the source dir *inside* the existing dest instead of replacing it).
  # flake.nix is fixed to rm -rf before overlay cp; this fallback handles
  # images built before that fix.
  if [ ! -d "$dir/node_modules" ] && [ ! -d "$dir/package/node_modules" ]; then
    printf '{"level":"fatal","time":"%s","agentbox.stage":"bootstrap","event":"MissingArtifactDetected","path":"%s","reason":"node_modules not present — rerun nix build and push the image"}\n' \
      "$(date -u +"%Y-%m-%dT%H:%M:%SZ")" "$dir" >&2
    exit 1
  fi
}

_probe_closure /opt/agentbox/management-api
_probe_closure /opt/agentbox/mcp
if [ "${ENABLE_RUFLO:-false}" = "true" ] || [ "${ENABLE_CLAUDE_FLOW:-false}" = "true" ]; then
  _probe_closure /opt/agentbox/skills/lazy-fetch/mcp-server
fi
# playwright-mcp probe removed — browser automation via external sidecar
if [ "${ENABLE_COMFYUI_BUILTIN:-false}" = "true" ]; then
  _probe_closure /opt/agentbox/skills/comfyui/mcp-server
fi
if [ "${ENABLE_CODE_INTERPRETER:-false}" = "true" ]; then
  # code-interpreter is a Python MCP server with a name-only package.json
  # (zero npm deps) — node_modules never exists, so _probe_closure would
  # fatally abort the bootstrap here and skip everything after phase 6
  # (.mcp.json generation included). Probe the real entrypoint instead.
  if [ ! -f /opt/agentbox/mcp/code-interpreter/server.py ]; then
    printf '{"level":"fatal","time":"%s","agentbox.stage":"bootstrap","event":"MissingArtifactDetected","path":"%s","reason":"server.py not present — rerun nix build and push the image"}\n' \
      "$(date -u +"%Y-%m-%dT%H:%M:%SZ")" "/opt/agentbox/mcp/code-interpreter" >&2
    exit 1
  fi
fi
if [ "${ENABLE_ACI_SHELL:-false}" = "true" ]; then
  _probe_closure /opt/agentbox/mcp/aci-shell
fi

echo "[6/8] Service closures OK."

# ── Code-as-Harness bootstrap (PRD-008) ──────────────────────────────────────
if [ "${ENABLE_CODE_INTERPRETER:-false}" = "true" ]; then
  # Wheelhouse must exist for kernel.install_pkg to work; baked at image
  # build time by the Nix derivation, but ensure the directory exists at
  # runtime so the MCP server's startup validation passes.
  WHEELHOUSE="${AGENTBOX_KERNEL_WHEELHOUSE:-/var/lib/agentbox/code-interpreter-wheelhouse}"
  if [ ! -d "$WHEELHOUSE" ] || [ ! -f "$WHEELHOUSE/.agentbox-wheelhouse-version" ]; then
    echo "[code-harness] WARN: wheelhouse at $WHEELHOUSE missing or unversioned"
    echo "[code-harness]   kernel.install_pkg will be disabled until Nix-baked wheelhouse is present"
  else
    echo "[code-harness] wheelhouse OK: $(cat "$WHEELHOUSE/.agentbox-wheelhouse-version")"
  fi
  # Audit + outbox dirs — devuser-owned so the MCP server can write JSONL
  mkdir -p \
    /var/lib/agentbox/code-harness \
    /var/lib/agentbox/code-harness/traces-outbox \
    /var/lib/agentbox/code-harness/aci-submissions
  chown -R devuser:devuser /var/lib/agentbox/code-harness 2>/dev/null || true
fi

# Propagate did:nostr identity into MCP env. The sovereign mesh sets these
# from the pod identity; in local-only dev mode they fall back to "local".
# Every MCP server that needs agent identity reads these vars at spawn time.
# Per ADR-013, URNs are minted only via management-api/lib/uris.js — the
# new MCPs do NOT mint raw format!() URNs; they call the URI minter instead.
#
# COM-14 / ADR-037 D6 — mint (or load) a real per-agent did:nostr at spawn.
# Unless an operator explicitly set a non-placeholder AGENTBOX_AGENT_DID, derive
# a per-agent BIP-340 secp256k1 keypair via management-api/lib/agent-identity.js,
# persisted per profile (0600) so a restart of the same profile keeps the same
# identity, and export the public did:nostr:<hex> (plus x-only pubkey and the
# ADR-033 Multikey form) for the four consumers that read AGENTBOX_AGENT_DID at
# import. The private key stays in the profile key file and never enters the
# environment or any log. Missing tools, failed mint or invalid identity abort
# boot before consumers start (ADR-2044 / G-6). Never evaluate mint output.
if [ -z "${AGENTBOX_AGENT_DID:-}" ] || [ "${AGENTBOX_AGENT_DID}" = "did:nostr:local" ]; then
  _AGENT_ID_NODE="$(command -v node 2>/dev/null || true)"
  _AGENT_ID_SCRIPT="/opt/agentbox/management-api/lib/agent-identity.js"
  if [ -z "$_AGENT_ID_NODE" ] || [ ! -f "$_AGENT_ID_SCRIPT" ]; then
    echo "[identity] FATAL: identity mint runtime unavailable" >&2
    exit 1
  fi
  if ! _AGENT_ID_OUT="$("$_AGENT_ID_NODE" "$_AGENT_ID_SCRIPT" mint)"; then
    echo "[identity] FATAL: identity mint failed" >&2
    exit 1
  fi
  _AGENT_ID_DID="$(printf '%s\n' "$_AGENT_ID_OUT" | sed -n 's/^export AGENTBOX_AGENT_DID=//p')"
  _AGENT_ID_PK="${_AGENT_ID_DID#did:nostr:}"
  _AGENT_ID_EXPECTED="$(printf 'export AGENTBOX_AGENT_DID=did:nostr:%s\nexport AGENTBOX_AGENT_PUBKEY=%s\nexport AGENTBOX_AGENT_DID_MULTIKEY=fe70102%s' "$_AGENT_ID_PK" "$_AGENT_ID_PK" "$_AGENT_ID_PK")"
  if ! printf '%s\n' "$_AGENT_ID_DID" | grep -Eq '^did:nostr:[0-9a-f]{64}$' || [ "$_AGENT_ID_OUT" != "$_AGENT_ID_EXPECTED" ]; then
    echo "[identity] FATAL: invalid or inconsistent mint output" >&2
    exit 1
  fi
  export AGENTBOX_AGENT_DID="$_AGENT_ID_DID"
  unset _AGENT_ID_NODE _AGENT_ID_SCRIPT _AGENT_ID_OUT _AGENT_ID_DID _AGENT_ID_PK _AGENT_ID_EXPECTED
fi
if ! printf '%s\n' "$AGENTBOX_AGENT_DID" | grep -Eq '^did:nostr:[0-9a-f]{64}$'; then
  echo "[identity] FATAL: configured identity must be a canonical did:nostr" >&2
  exit 1
fi
export AGENTBOX_AGENT_PUBKEY="${AGENTBOX_AGENT_DID#did:nostr:}"
export AGENTBOX_AGENT_DID_MULTIKEY="fe70102${AGENTBOX_AGENT_PUBKEY}"

# ---------------------------------------------------------------------------
# Phase 7 — Native ruflo plugin bootstrap
# ---------------------------------------------------------------------------
# Nix-packaged CLIs (claude-flow, ruflo, ruvector) are in PATH.
# Plugins are native .claude-plugin format from github.com/ruvnet/ruflo.
# Two install sources:
#   source = "ruflo-git" (default) — shallow-cloned from GitHub, symlinked
#   source = "registry"            — installed via `ruflo plugins install`
# Memory backend config propagated from [plugins.memory] to config.json.
echo "[7/8] Bootstrapping ruflo plugins..."

_PLUGIN_DIR="${HOME}/.claude-flow/plugins"
_RUFLO_PLUGINS_CACHE="/var/cache/ruflo-plugins"
_RUFLO_PLUGINS_REPO="https://github.com/ruvnet/ruflo.git"
mkdir -p "$_PLUGIN_DIR" "$_RUFLO_PLUGINS_CACHE" 2>/dev/null || true
chown -R 1000:1000 "$_PLUGIN_DIR" 2>/dev/null || true

# The claude-flow plugin config template (Q26/Q6) carried the Postgres password;
# nothing reads ~/.claude-flow/config.json's memory block (the governed
# ruvector-mcp.cjs replaced `claude-flow mcp start`), so the template is gone and
# the credential scrub below removes any password a previous boot wrote there.

# ── PRD-018 / ADR-036 D6: read the RuVector memory gate flags from the manifest ─
# Anchored-awk section parse, same style as scripts/ruvector-sidecar-update.sh
# (toml_pin / toml_hygiene_flag). Booleans normalise to "1"/"0" (the gate
# contract: on iff the value is '1' or 'true'); the two int tunables fall back to
# their documented defaults (20 / 14). An absent key or section → off / default.
# All-false manifest ⇒ every gate "0"/default ⇒ runtime byte-identical to today
# (PRD-018 metric 1). Fail-open: unreadable manifest → all gates off.
# (_ab_toml_val / _ab_toml_bool / _ab_toml_int are defined once near the top of
#  this file so BOTH stages can read the manifest — see the hoisted block there.)
_RV_TYPED_METADATA=$(_ab_toml_bool integrations.ruvector_external typed_metadata)
_RV_HYBRID_SEARCH=$(_ab_toml_bool integrations.ruvector_external hybrid_search)
_RV_METADATA_GIN=$(_ab_toml_bool integrations.ruvector_external metadata_gin)
_RV_HEALTH_TOOL=$(_ab_toml_bool integrations.ruvector_external health_tool)
_RV_EPISODIC_TTL_SWEEP=$(_ab_toml_bool integrations.ruvector_external episodic_ttl_sweep)
_RV_MEMORY_ORIENT=$(_ab_toml_bool integrations.ruvector_external memory_orient)
# ADR-2201: evidence references on memory_store, and read counters.
_RV_EVIDENCE_REFS=$(_ab_toml_bool integrations.ruvector_external evidence_refs)
_RV_READ_COUNTS=$(_ab_toml_bool integrations.ruvector_external read_counts)
# ADR-2082: orchestration proxy gate + the ruflo category filter it passes on.
_RV_ORCH_PROXY=$(_ab_toml_bool integrations.ruvector_external orchestration_proxy)
_RV_ORCH_TOOLS=$(_ab_toml_val integrations.ruvector_external orchestration_tools)
_ML_ENABLED=$(_ab_toml_bool memory_learning enabled)
_ML_RECORD_TRAJ=$(_ab_toml_bool memory_learning record_trajectories)
_ML_FEED_RETRIEVAL=$(_ab_toml_bool memory_learning feed_retrieval)
_ML_FEED_ROUTING=$(_ab_toml_bool memory_learning feed_routing)
_ML_AGG_MIN=$(_ab_toml_int memory_learning aggregate_min_samples 20)
_ML_HALFLIFE=$(_ab_toml_int memory_learning recency_half_life_days 14)
_ML_AGG_SWEEP=$(_ab_toml_bool memory_learning aggregate_sweep)
_ML_AGG_SWEEP_INT=$(_ab_toml_int memory_learning aggregate_sweep_interval_mins 30)
_ML_ATTENTION_RERANK=$(_ab_toml_bool memory_learning attention_rerank)
_ML_SONA_LEARN=$(_ab_toml_bool memory_learning sona_learn_enabled)
_ML_SONA_APPLY=$(_ab_toml_bool memory_learning sona_apply_enabled)
_ML_PARAM_TUNING=$(_ab_toml_bool memory_learning param_tuning_enabled)
_ML_PATTERN_DISTILL=$(_ab_toml_bool memory_learning pattern_distillation)
# ADR-2017 (closeout 2026-09-05): the retained-corpus acceptance receipt and its
# freshness bound. A consumer running behind a stopped producer is admitted only
# when this receipt is present AND the corpus is fresher than the bound; the
# validator refuses the manifest (E066) without it, and the runtime withholds the
# effect if the corpus turns out to be stale or empty. An empty receipt is the
# default and injects an empty string, i.e. no acceptance.
_ML_RETAINED_CORPUS=$(_ab_toml_val memory_learning retained_corpus_accepted)
_ML_RETAINED_MAX_AGE=$(_ab_toml_int memory_learning retained_corpus_max_age_days 30)

# ── Interaction plane (PRD-021 / ADR-042/043/044) — Agent of Empires gates ──
# enabled ⇒ the supervised aoe-serve daemon + nip98-proxy are present (flake.nix);
# this entrypoint seeds the declarative sessions and exports the port hints for
# children. All-off/absent ⇒ these stay 0/defaults and the boot reconciliation
# below is skipped (runtime byte-identical to the pre-PRD-021 product).
_IP_ENABLED=$(_ab_toml_bool interaction_plane enabled)
_IP_PROXY_PORT=$(_ab_toml_int interaction_plane proxy_port 9096)

# ── MCP server config: ensure .mcp.json always points to ruvector-mcp.cjs ──
# Claude Code resolves .mcp.json by walking up from cwd.  We write one at
# the workspace root so every project inherits ruvector-postgres by default.
# The pg npm module is installed to a workspace-persistent prefix on first boot.
_MCP_JSON="${WORKSPACE}/.mcp.json"
_RUVECTOR_MCP="/opt/agentbox/mcp/servers/ruvector-mcp.cjs"
_PG_PREFIX="${WORKSPACE}/.claude-pg"
if [ -f "$_RUVECTOR_MCP" ]; then
  # R-002: pg module resolution for the ruvector-mcp .mcp.json.
  # Preferred path: the Nix build bakes a `pg` closure and exports its path as
  # $AGENTBOX_PG_NODE_PATH. We prepend it to NODE_PATH for the generated config
  # and SKIP any runtime npm install — reproducible, offline, no network fetch.
  # Fallback (only if the var is empty): a runtime `npm install pg`. This breaks
  # build reproducibility (pulls an unpinned version from the registry) and is
  # kept solely as a defensive measure for images built without the baked closure.
  if [ -n "${AGENTBOX_PG_NODE_PATH:-}" ]; then
    _PG_NODE_PATH="${AGENTBOX_PG_NODE_PATH}:${_PG_PREFIX}/node_modules"
    echo "  [mcp] Using build-provided pg closure: $AGENTBOX_PG_NODE_PATH (no npm install)"
  else
    _PG_NODE_PATH="${_PG_PREFIX}/node_modules"
    if [ ! -d "$_PG_PREFIX/node_modules/pg" ]; then
      echo "  [mcp] WARN: AGENTBOX_PG_NODE_PATH unset — falling back to runtime npm install (breaks reproducibility)"
      echo "  [mcp] Installing pg module to $_PG_PREFIX ..."
      mkdir -p "$_PG_PREFIX" "${WORKSPACE}/.npm-cache" 2>/dev/null || true
      npm install --cache "${WORKSPACE}/.npm-cache" --prefix "$_PG_PREFIX" pg 2>/dev/null || true
      chown -R 1000:1000 "$_PG_PREFIX" 2>/dev/null || true
    fi
  fi
  # Write canonical .mcp.json (idempotent — only if it doesn't already point to ruvector-mcp)
  : "${XINFERENCE_ENDPOINT:=http://xinference:9997}"
  : "${EMBEDDING_MODEL:=bge-small-en-v1.5}"
  if [ ! -f "$_MCP_JSON" ] || ! grep -q "ruvector-mcp" "$_MCP_JSON" 2>/dev/null; then
    cat > "$_MCP_JSON" <<MCPEOF
{
  "mcpServers": {
    "claude-flow": {
      "command": "node",
      "args": ["$_RUVECTOR_MCP"],
      "type": "stdio",
      "env": {
        "RUVECTOR_PG_HOST": "$RUVECTOR_PG_HOST",
        "RUVECTOR_PG_PORT": "$RUVECTOR_PG_PORT",
        "RUVECTOR_PG_DATABASE": "$RUVECTOR_PG_DATABASE",
        "RUVECTOR_PG_USER": "$RUVECTOR_PG_USER",
        "RUVECTOR_PG_PASSWORD_FILE": "$RUVECTOR_PG_PASSWORD_FILE",
        "NODE_PATH": "$_PG_NODE_PATH",
        "XINFERENCE_ENDPOINT": "$XINFERENCE_ENDPOINT",
        "EMBEDDING_MODEL": "$EMBEDDING_MODEL"
      }
    }
  }
}
MCPEOF
    chown 1000:1000 "$_MCP_JSON" 2>/dev/null || true
    chmod 600 "$_MCP_JSON" 2>/dev/null || true   # MCP-3: baked API key / bearer token — owner-only on shared volume
    echo "  [mcp] Wrote $_MCP_JSON → ruvector-mcp.cjs (ruvector-postgres + xinference)"
  fi
fi

# ── MCP-3 (audit P1, security): .mcp.json holds literal secrets (Perplexity API
#    key, email-gateway bearer token) that Claude Code cannot resolve from $VARS
#    at server-spawn time, so literal expansion is unavoidable. It sits on a
#    shared multi-user volume — enforce owner-only mode on EVERY boot, before any
#    secret is injected, covering pre-existing world-readable files left by images
#    built before this fix and the idempotent-skip / node-absent paths above. ──
[ -f "$_MCP_JSON" ] && chmod 600 "$_MCP_JSON" 2>/dev/null || true

# ── PRD-018 / ADR-036 D6: inject the RuVector memory gate env into .mcp.json ──
# The gate env-var contract (booleans on iff '1'/'true') read from agentbox.toml
# above is written into the governed claude-flow server's env block so
# ruvector-mcp.cjs sees the operator's flags. Applied on every boot (idempotent),
# so flipping a manifest flag takes effect on the next restart even when the
# .mcp.json already exists. Default-off manifest ⇒ every gate "0"/default ⇒
# byte-identical runtime to today (PRD-018 metric 1). Fail-open: any parse/write
# error leaves .mcp.json untouched and never blocks boot.
if [ -f "$_MCP_JSON" ] && command -v node >/dev/null 2>&1; then
  MCP_JSON="$_MCP_JSON" \
  RV_TYPED_METADATA="$_RV_TYPED_METADATA" RV_HYBRID_SEARCH="$_RV_HYBRID_SEARCH" \
  RV_METADATA_GIN="$_RV_METADATA_GIN" RV_HEALTH_TOOL="$_RV_HEALTH_TOOL" \
  RV_EPISODIC_TTL_SWEEP="$_RV_EPISODIC_TTL_SWEEP" RV_MEMORY_ORIENT="$_RV_MEMORY_ORIENT" \
  RV_ORCH_PROXY="$_RV_ORCH_PROXY" RV_ORCH_TOOLS="$_RV_ORCH_TOOLS" \
  RV_EVIDENCE_REFS="$_RV_EVIDENCE_REFS" RV_READ_COUNTS="$_RV_READ_COUNTS" \
  ML_ENABLED="$_ML_ENABLED" ML_RECORD_TRAJ="$_ML_RECORD_TRAJ" \
  ML_FEED_RETRIEVAL="$_ML_FEED_RETRIEVAL" ML_FEED_ROUTING="$_ML_FEED_ROUTING" \
  ML_AGG_MIN="$_ML_AGG_MIN" ML_HALFLIFE="$_ML_HALFLIFE" \
  ML_AGG_SWEEP="$_ML_AGG_SWEEP" ML_AGG_SWEEP_INT="$_ML_AGG_SWEEP_INT" \
  ML_ATTENTION_RERANK="$_ML_ATTENTION_RERANK" ML_SONA_LEARN="$_ML_SONA_LEARN" \
  ML_SONA_APPLY="$_ML_SONA_APPLY" ML_PARAM_TUNING="$_ML_PARAM_TUNING" \
  ML_PATTERN_DISTILL="$_ML_PATTERN_DISTILL" \
  ML_RETAINED_CORPUS="$_ML_RETAINED_CORPUS" ML_RETAINED_MAX_AGE="$_ML_RETAINED_MAX_AGE" \
  RV_NODE_PATH="$_PG_NODE_PATH" RV_XINF="$XINFERENCE_ENDPOINT" RV_EMB="$EMBEDDING_MODEL" \
  node <<'MCPGATEJS' || true
const fs = require('fs');
const f = process.env.MCP_JSON;
let s; try { s = JSON.parse(fs.readFileSync(f, 'utf8')); } catch { process.exit(0); }
const srv = s && s.mcpServers && s.mcpServers['claude-flow'];
if (!srv) process.exit(0);
srv.env = srv.env || {};
const gates = {
  RUVECTOR_TYPED_METADATA:          process.env.RV_TYPED_METADATA,
  RUVECTOR_HYBRID_SEARCH:           process.env.RV_HYBRID_SEARCH,
  RUVECTOR_METADATA_GIN:            process.env.RV_METADATA_GIN,
  RUVECTOR_HEALTH_TOOL:             process.env.RV_HEALTH_TOOL,
  RUVECTOR_EPISODIC_TTL_SWEEP:      process.env.RV_EPISODIC_TTL_SWEEP,
  RUVECTOR_MEMORY_ORIENT:           process.env.RV_MEMORY_ORIENT,
  RUVECTOR_EVIDENCE_REFS:           process.env.RV_EVIDENCE_REFS,
  RUVECTOR_READ_COUNTS:             process.env.RV_READ_COUNTS,
  // ADR-2082 orchestration proxy (gate + ruflo category filter).
  RUVECTOR_ORCHESTRATION_PROXY:     process.env.RV_ORCH_PROXY,
  RUVECTOR_ORCHESTRATION_TOOLS:     process.env.RV_ORCH_TOOLS,
  RUVECTOR_MEMORY_LEARNING_ENABLED: process.env.ML_ENABLED,
  RUVECTOR_RECORD_TRAJECTORIES:     process.env.ML_RECORD_TRAJ,
  RUVECTOR_FEED_RETRIEVAL:          process.env.ML_FEED_RETRIEVAL,
  RUVECTOR_FEED_ROUTING:            process.env.ML_FEED_ROUTING,
  RUVECTOR_AGGREGATE_MIN_SAMPLES:   process.env.ML_AGG_MIN,
  RUVECTOR_RECENCY_HALF_LIFE_DAYS:  process.env.ML_HALFLIFE,
  RUVECTOR_AGGREGATE_SWEEP:             process.env.ML_AGG_SWEEP,
  RUVECTOR_AGGREGATE_SWEEP_INTERVAL_MINS: process.env.ML_AGG_SWEEP_INT,
  RUVECTOR_ATTENTION_RERANK:            process.env.ML_ATTENTION_RERANK,
  RUVECTOR_SONA_LEARN_ENABLED:          process.env.ML_SONA_LEARN,
  RUVECTOR_SONA_APPLY_ENABLED:          process.env.ML_SONA_APPLY,
  RUVECTOR_PARAM_TUNING_ENABLED:        process.env.ML_PARAM_TUNING,
  RUVECTOR_PATTERN_DISTILLATION:        process.env.ML_PATTERN_DISTILL,
  // ADR-2017 producer-before-consumer admission inputs.
  RUVECTOR_RETAINED_CORPUS_ACCEPTED:      process.env.ML_RETAINED_CORPUS,
  RUVECTOR_RETAINED_CORPUS_MAX_AGE_DAYS:  process.env.ML_RETAINED_MAX_AGE,
};
let changed = false;
for (const [k, v] of Object.entries(gates)) {
  const val = String(v == null ? '' : v);
  if (srv.env[k] !== val) { srv.env[k] = val; changed = true; }
}
// C-1 (rebuild-readiness audit): .mcp.json persists on the workspace volume, so
// the connection fields written at first boot went stale on password /
// endpoint changes (the governed server would then fail closed with old creds).
// Reconcile them every boot exactly like the gates — but only with non-empty
// values, so an unset var never clobbers a working config.
const conn = {
  NODE_PATH:            process.env.RV_NODE_PATH,
  XINFERENCE_ENDPOINT:  process.env.RV_XINF,
  EMBEDDING_MODEL:      process.env.RV_EMB,
};
for (const [k, v] of Object.entries(conn)) {
  if (v != null && v !== '' && srv.env[k] !== v) { srv.env[k] = v; changed = true; }
}
if (changed) { fs.writeFileSync(f, JSON.stringify(s, null, 2)); console.log('  [mcp] injected PRD-018 RuVector memory gate env into .mcp.json'); }
else { console.log('  [mcp] PRD-018 RuVector memory gate env already current'); }
MCPGATEJS
  chown 1000:1000 "$_MCP_JSON" 2>/dev/null || true
  chmod 600 "$_MCP_JSON" 2>/dev/null || true   # MCP-3: baked API key / bearer token — owner-only on shared volume
fi

# ── ADR-036 D2 / PRD-018 Phase 0: de-register the ungoverned ruvector fork ──
# One governed durable RuVector writer only (mcp/servers/ruvector-mcp.cjs,
# registered "claude-flow" above). An older personal fork of the server
# (typically ~/.claude/ruvector-mcp.cjs, registered "ruvector" in the
# user-level ~/.claude/.claude.json) predates the PROTECTED_NAMESPACES guard
# and must not stay registered — it can write to protected namespaces the
# governed server refuses. Only registrations whose script path is a
# ruvector-mcp OUTSIDE /opt/agentbox are removed; the fork file itself is
# left on disk (deprecated). Idempotent; failure never blocks boot.
_USER_CLAUDE_JSON="/home/devuser/.claude/.claude.json"
if [ -f "$_USER_CLAUDE_JSON" ]; then
  agentbox-manifest mcp-deregister-fork --file "$_USER_CLAUDE_JSON" || true
  # MCP-3 (audit P1, security): Claude Code caches the resolved MCP config —
  # including the literal Perplexity key and email-gateway bearer token — into
  # this per-user state file. It is world-readable by default on the shared
  # volume; enforce owner-only mode on every boot.
  chmod 600 "$_USER_CLAUDE_JSON" 2>/dev/null || true
fi

# ── Live Nostr session mirror: register the hook in settings.json ──
# Replaces the retired Telegram/CTM mirror. Idempotently registers
# config/hooks/nostr-live-mirror.cjs on the conversation hook events so a fresh
# container auto-wires the mobile mirror (instead of relying on a persisted
# ~/.claude). Silent no-op at runtime unless a recipient pubkey is configured.
_CLAUDE_SETTINGS="${CLAUDE_CONFIG_DIR:-/home/devuser/.claude}/settings.json"
_MIRROR_HOOK="/opt/agentbox/config/hooks/nostr-live-mirror.cjs"
if [ -f "$_MIRROR_HOOK" ] && command -v node >/dev/null 2>&1; then
  mkdir -p "$(dirname "$_CLAUDE_SETTINGS")" 2>/dev/null || true
  MIRROR_HOOK="$_MIRROR_HOOK" SETTINGS="$_CLAUDE_SETTINGS" node <<'MIRRORJS' || true
const fs = require('fs');
const f = process.env.SETTINGS, cmd = `node ${process.env.MIRROR_HOOK}`;
let s = {}; try { s = JSON.parse(fs.readFileSync(f, 'utf8')); } catch {}
s.hooks = s.hooks || {};
let changed = false;
for (const evt of ['SessionStart', 'UserPromptSubmit', 'Stop', 'SessionEnd']) {
  s.hooks[evt] = s.hooks[evt] || [];
  const has = s.hooks[evt].some((g) => (g.hooks || []).some((h) => String(h.command || '').includes('nostr-live-mirror.cjs')));
  // The hook reads the event name from argv[2]; pass it per event.
  // Timeouts are SECONDS (Claude Code's unit); config/registered-hooks.txt is canonical.
  if (!has) { s.hooks[evt].push({ hooks: [{ type: 'command', command: `${cmd} ${evt} || true`, timeout: 8 }] }); changed = true; }
}
if (changed) { fs.writeFileSync(f, JSON.stringify(s, null, 2)); console.log('  [mirror] registered nostr-live-mirror hooks in settings.json'); }
else { console.log('  [mirror] nostr-live-mirror hooks already registered'); }
MIRRORJS
fi

# ── Fleet control plane: register the SessionStart hook (tab naming + gateway) ──
# config/hooks/fleet-session-start.sh names each Claude tmux window by its project
# and ensures the Nostr control gateway is running (belt-and-braces to the
# supervised [program:nostr-gateway]). Idempotent, fail-open. Off: AGENTBOX_NOSTR_GATEWAY=0.
_FLEET_HOOK="/opt/agentbox/config/hooks/fleet-session-start.sh"
if [ -f "$_FLEET_HOOK" ] && command -v node >/dev/null 2>&1; then
  FLEET_HOOK="$_FLEET_HOOK" SETTINGS="$_CLAUDE_SETTINGS" node <<'FLEETJS' || true
const fs = require('fs');
const f = process.env.SETTINGS, cmd = `bash ${process.env.FLEET_HOOK}`;
let s = {}; try { s = JSON.parse(fs.readFileSync(f, 'utf8')); } catch {}
s.hooks = s.hooks || {};
s.hooks.SessionStart = s.hooks.SessionStart || [];
const has = s.hooks.SessionStart.some((g) => (g.hooks || []).some((h) => String(h.command || '').includes('fleet-session-start.sh')));
if (!has) { s.hooks.SessionStart.push({ hooks: [{ type: 'command', command: `${cmd} || true`, timeout: 8 }] }); fs.writeFileSync(f, JSON.stringify(s, null, 2)); console.log('  [fleet] registered fleet-session-start hook in settings.json'); }
else { console.log('  [fleet] fleet-session-start hook already registered'); }
FLEETJS
fi

# ── Transcript repair (ADR-2226): resume must not drop history behind a compaction ──
# A function-hook compaction (factrail) replays the kept history after compact_boundary
# but leaves each tool_result pointing at its pre-boundary parent, so resume prints
# "Earlier messages in this session weren't loaded" and starts from an orphan.
# config/hooks/transcript-repair.cjs patches the uuids in place (same length, undoable).
# Reconcile-not-append: a stale command self-heals. Boot also sweeps recent transcripts,
# detached, so the first resume after a rebuild is already repaired. Off: AGENTBOX_TRANSCRIPT_REPAIR=0.
_TR_HOOK="/opt/agentbox/config/hooks/transcript-repair.cjs"
if [ -f "$_TR_HOOK" ] && command -v node >/dev/null 2>&1; then
  TR_HOOK="$_TR_HOOK" SETTINGS="$_CLAUDE_SETTINGS" node <<'TRJS' || true
const fs = require('fs');
const f = process.env.SETTINGS, hook = process.env.TR_HOOK, MARK = 'transcript-repair.cjs';
let s = {}; try { s = JSON.parse(fs.readFileSync(f, 'utf8')); } catch {}
s.hooks = s.hooks || {};
let changed = false;
for (const evt of ['PostCompact', 'Stop', 'SessionEnd']) {
  const want = `node ${hook} ${evt} || true`;
  s.hooks[evt] = s.hooks[evt] || [];
  let found = false;
  for (const g of s.hooks[evt]) for (const h of (g.hooks || [])) {
    if (!String(h.command || '').includes(MARK)) continue;
    found = true;
    if (h.command !== want || h.timeout !== 15) { h.command = want; h.timeout = 15; changed = true; }
  }
  if (!found) { s.hooks[evt].push({ hooks: [{ type: 'command', command: want, timeout: 15 }] }); changed = true; }
}
if (changed) { fs.writeFileSync(f, JSON.stringify(s, null, 2)); console.log('  [transcript-repair] registered PostCompact/Stop/SessionEnd hooks in settings.json'); }
else { console.log('  [transcript-repair] hooks already registered'); }
TRJS
  if [ "${AGENTBOX_TRANSCRIPT_REPAIR:-1}" != "0" ]; then
    ( run_as_devuser env HOME=/home/devuser WORKSPACE="${WORKSPACE:-/home/devuser/workspace}" \
        node --max-old-space-size=4096 "$_TR_HOOK" sweep --days 45 >/dev/null 2>&1 || true ) &
    echo "  [transcript-repair] boot sweep started in the background (log: ~/.claude/transcript-repair/hook.log)"
  fi
fi

# ── Ontology monitor: register the gated SessionEnd hook in the ROOT settings.json ──
# ADR-2068. `[ontology_monitor] enabled` already reaches every PROFILE session via
# `agentbox-manifest provision-stacks` (stacks.rs `learning_hooks()` + the settings `env`
# block), but the ROOT session — ~/.claude/settings.json, i.e. tmux window 0 and every
# unattended teammate pane, where most of the work actually happens — was never wired, so
# the gate read "on" while the session doing the concept-bearing work never ran the review.
# Register the hook AND seed its master switch when the gate is on; DE-REGISTER both when
# it is off, so flipping the gate to false leaves no runtime trace (ADR-2020
# byte-identical-when-off). Idempotent, fail-open, never blocks boot.
_ONTOLOGY_MONITOR_ON=0
_ONTOLOGY_MONITOR_MODE="dryrun"
if [ -f "${AGENTBOX_CONFIG:-}" ] && command -v agentbox-manifest >/dev/null 2>&1; then
  _ONTOLOGY_MONITOR_ON="$(agentbox-manifest toml-bool \
    --manifest "$AGENTBOX_CONFIG" --path ontology_monitor.enabled 2>/dev/null || echo 0)"
  _ONTOLOGY_MONITOR_MODE="$(agentbox-manifest toml-string \
    --manifest "$AGENTBOX_CONFIG" --path ontology_monitor.mode 2>/dev/null || echo dryrun)"
fi
_ONTOLOGY_HOOK="/opt/agentbox/config/hooks/ontology-monitor.cjs"
if [ -f "$_ONTOLOGY_HOOK" ] && command -v node >/dev/null 2>&1; then
  ONTOLOGY_HOOK="$_ONTOLOGY_HOOK" SETTINGS="$_CLAUDE_SETTINGS" \
  ONTOLOGY_ON="$_ONTOLOGY_MONITOR_ON" ONTOLOGY_MODE="${_ONTOLOGY_MONITOR_MODE:-dryrun}" \
  node <<'ONTOJS' || true
const fs = require('fs');
const f = process.env.SETTINGS;
const MARKER = 'ontology-monitor.cjs';
const on = /^(1|true|yes)$/i.test(process.env.ONTOLOGY_ON || '');
let s = {}; try { s = JSON.parse(fs.readFileSync(f, 'utf8')); } catch { /* first boot */ }
const before = JSON.stringify(s);
if (on) {
  // The hook detaches its 180 s review into a background process and returns at
  // once, so SessionEnd (exit, /clear) never waits on the GLM call; 10 s is ample.
  s.hooks = s.hooks || {};
  s.hooks.SessionEnd = s.hooks.SessionEnd || [];
  const has = s.hooks.SessionEnd.some((g) => (g.hooks || []).some((h) => String(h.command || '').includes(MARKER)));
  if (!has) {
    s.hooks.SessionEnd.push({ hooks: [{ type: 'command', command: `node ${process.env.ONTOLOGY_HOOK} || true`, timeout: 10 }] });
  }
  // The hook fails open unless its master switch is set; the profile settings seed it the
  // same way (stacks.rs), so the root session must too or the hook is a registered no-op.
  s.env = s.env || {};
  s.env.AGENTBOX_ONTOLOGY_MONITOR = '1';
  s.env.AGENTBOX_ONTOLOGY_MONITOR_MODE = process.env.ONTOLOGY_MODE || 'dryrun';
} else {
  // Gate off → retract anything an earlier on-boot wrote. Never create keys here.
  if (s.hooks && Array.isArray(s.hooks.SessionEnd)) {
    s.hooks.SessionEnd = s.hooks.SessionEnd
      .map((g) => ({ ...g, hooks: (g.hooks || []).filter((h) => !String(h.command || '').includes(MARKER)) }))
      .filter((g) => (g.hooks || []).length > 0);
    if (!s.hooks.SessionEnd.length) delete s.hooks.SessionEnd;
  }
  if (s.env) {
    delete s.env.AGENTBOX_ONTOLOGY_MONITOR;
    delete s.env.AGENTBOX_ONTOLOGY_MONITOR_MODE;
    // An `env` map the on-path created and nothing else uses is itself a trace.
    if (!Object.keys(s.env).length) delete s.env;
  }
}
if (JSON.stringify(s) !== before) {
  fs.writeFileSync(f, JSON.stringify(s, null, 2));
  console.log(`  [ontology] ${on ? 'registered' : 'de-registered'} ontology-monitor SessionEnd hook in settings.json`);
} else {
  console.log(`  [ontology] ontology-monitor hook already ${on ? 'registered' : 'absent'}`);
}
ONTOJS
fi

# ── Workspace trust seed: pre-accept Claude Code's folder-trust dialog ──
# The "Do you trust the files in this folder?" gate blocks any unattended
# session (tmux teammate panes, background agents, cron `claude -p`) started
# in a checkout that has not been trusted yet (2026-09-02: ten worker panes
# sat dead for an hour). config/hooks/trust-seed.cjs marks the workspace root
# and every git checkout/worktree under it as trusted in ~/.claude.json. Runs
# ONCE here at boot. It is deliberately NOT a SessionStart hook any more: it
# walked ~1,170 paths per session start (avg 3.2 s) and raced Claude Code's own
# writes to ~/.claude.json; hooks-reconcile below prunes any old registration.
# A worktree created after boot: `node /opt/agentbox/config/hooks/trust-seed.cjs <path>`.
# Idempotent, fail-open. Off: AGENTBOX_TRUST_SEED=0.
_TRUST_HOOK="/opt/agentbox/config/hooks/trust-seed.cjs"
if [ "${AGENTBOX_TRUST_SEED:-1}" != "0" ] && [ -f "$_TRUST_HOOK" ] && command -v node >/dev/null 2>&1; then
  node "$_TRUST_HOOK" 2>&1 | sed 's/^/  /' || true
fi

# ── Hook shim reconcile (ADR-2034 §1) ──
# The ruflo plugin template installs `ruflo hooks pre-command|post-command` on
# every Bash call and `ruflo hooks route` on every prompt in each project's
# .claude/settings.json. Each is a full CLI boot (2.6–3.6 CPU-s, ≈7.6 s of wall
# per tool call across the fleet — measured 2026-09-05 at ≈7 cores continuous).
# `agentbox-hook reconcile` rewrites those commands to the resident shim
# (`agentbox-hook event <kind>`, <10 ms, spooled to /run/agentbox/hooks and
# drained by [program:agentbox-hook-drain]) and drops the per-prompt route
# hook. Idempotent; covers every checkout two levels under the workspace so a
# freshly cloned project cannot reintroduce the CLI hooks. Off: AGENTBOX_HOOK_SHIM=false.
if [ "${AGENTBOX_HOOK_SHIM:-true}" != "false" ] && command -v agentbox-hook >/dev/null 2>&1; then
  agentbox-hook reconcile --root "$WORKSPACE" --depth 2 2>&1 | sed 's/^/  /' || true
fi

# ── Permission posture (ADR-2116): [claude_code] → every Claude Code settings file ──
# The manifest is the authority: permission_mode (default bypassPermissions) and
# permission_deny are reconciled EVERY boot into the root settings and each stack
# profile's settings (profile sessions run with CLAUDE_CONFIG_DIR there and never
# read the root file). Not seed-if-unset: Claude Code rewrites settings.json from
# memory, so a hand edit does not persist anyway. Hand-added deny rules survive.
# Off: AGENTBOX_PERMISSIONS_PROJECT=0. An image without the subcommand falls back
# to the legacy auto-mode seed below.
_PERM_DONE=0
if [ "${AGENTBOX_PERMISSIONS_PROJECT:-1}" != "0" ] && command -v agentbox-manifest >/dev/null 2>&1 \
   && agentbox-manifest permissions-project --help >/dev/null 2>&1; then
  _perm_args=(--manifest "$AGENTBOX_CONFIG" --settings "$_CLAUDE_SETTINGS")
  for _p in "${WORKSPACE:-/home/devuser/workspace}"/profiles/*/.claude/settings.json; do
    [ -f "$_p" ] && _perm_args+=(--settings "$_p")
  done
  agentbox-manifest permissions-project "${_perm_args[@]}" 2>&1 || true
  for _p in "$_CLAUDE_SETTINGS" "${WORKSPACE:-/home/devuser/workspace}"/profiles/*/.claude/settings.json; do
    [ -f "$_p" ] && chown 1000:1000 "$_p" 2>/dev/null
  done
  _PERM_DONE=1
  unset _perm_args _p
fi

# Legacy fallback (pre-ADR-2116 images): auto mode seeded only if unset, and the
# one-time auto-mode opt-in dialog pre-accepted. Off: AGENTBOX_AUTO_MODE=0.
if [ "$_PERM_DONE" = "0" ] && [ "${AGENTBOX_AUTO_MODE:-1}" != "0" ] && command -v node >/dev/null 2>&1; then
  SETTINGS="$_CLAUDE_SETTINGS" node <<'AUTOJS' || true
const fs = require('fs');
const f = process.env.SETTINGS;
let s = {}; try { s = JSON.parse(fs.readFileSync(f, 'utf8')); } catch {}
let changed = false;
s.permissions = s.permissions || {};
if (!s.permissions.defaultMode) { s.permissions.defaultMode = 'auto'; changed = true; }
if (s.skipAutoPermissionPrompt !== true) { s.skipAutoPermissionPrompt = true; changed = true; }
if (changed) { fs.writeFileSync(f, JSON.stringify(s, null, 2)); console.log(`  [permissions] defaultMode=${s.permissions.defaultMode}, auto-mode opt-in pre-accepted`); }
else { console.log(`  [permissions] defaultMode=${s.permissions.defaultMode} (unchanged)`); }
AUTOJS
fi

# ── Session defaults: memory policy, subagent cache TTL, no mid-session model switch ──
# Seeded only when UNSET, so an operator's explicit choice always wins. Key names
# verified against the Claude Code 2.1.280 settings schema.
#   autoMemoryEnabled=false    durable memory goes to RuVector (MCP memory_*), never
#                              the harness's file-based ~/.claude/projects/*/memory.
#   subagentPromptCacheTtl=1h  subagents, workflows and helper requests otherwise use
#                              the 5-minute cache even on a Max subscription.
#   switchModelsOnFlag=false   a safeguards flag would otherwise swap the model
#                              mid-session and throw away the prompt cache; pause instead.
if command -v node >/dev/null 2>&1; then
  SETTINGS="$_CLAUDE_SETTINGS" node <<'SEEDJS' || true
const fs = require('fs');
const f = process.env.SETTINGS;
// A corrupt file is left for the operator, never replaced by defaults.
let s = {}; try { s = JSON.parse(fs.readFileSync(f, 'utf8')); } catch (e) { if (e.code !== 'ENOENT') process.exit(0); }
const defaults = { autoMemoryEnabled: false, subagentPromptCacheTtl: '1h', switchModelsOnFlag: false };
const seeded = [];
for (const [k, v] of Object.entries(defaults)) {
  if (!(k in s)) { s[k] = v; seeded.push(`${k}=${v}`); }
}
if (seeded.length) { fs.writeFileSync(f, JSON.stringify(s, null, 2)); console.log(`  [settings] seeded ${seeded.join(', ')}`); }
else { console.log('  [settings] session defaults already set (operator values kept)'); }
SEEDJS
  chown 1000:1000 "$_CLAUDE_SETTINGS" 2>/dev/null || true
fi

# ── Voice plane: register the tab0-bridge turn-sink hooks ──
# config/tab0-bridge/turn-sink.cjs forwards UserPromptSubmit/Stop turn text to
# the tab0-bridge feed (the voice console's live transcript). The bridge itself
# is deployed/kept alive by fleet-session-start.sh → config/tab0-bridge/deploy.sh,
# and runs from the workspace volume — so the hook targets the deployed path.
# Idempotent, fail-open; the sink no-ops fast when the bridge is down.
_SINK_HOOK="${WORKSPACE:-/home/devuser/workspace}/tab0-bridge/turn-sink.cjs"
if command -v node >/dev/null 2>&1; then
  SINK_HOOK="$_SINK_HOOK" SETTINGS="$_CLAUDE_SETTINGS" node <<'SINKJS' || true
const fs = require('fs');
const f = process.env.SETTINGS, cmd = `node ${process.env.SINK_HOOK}`;
let s = {}; try { s = JSON.parse(fs.readFileSync(f, 'utf8')); } catch {}
s.hooks = s.hooks || {};
let changed = false;
for (const evt of ['UserPromptSubmit', 'Stop']) {
  s.hooks[evt] = s.hooks[evt] || [];
  const has = s.hooks[evt].some((g) => (g.hooks || []).some((h) => String(h.command || '').includes('turn-sink.cjs')));
  if (!has) { s.hooks[evt].push({ hooks: [{ type: 'command', command: `${cmd} ${evt} || true`, timeout: 5 }] }); changed = true; }
}
if (changed) { fs.writeFileSync(f, JSON.stringify(s, null, 2)); console.log('  [voice] registered tab0-bridge turn-sink hooks in settings.json'); }
else { console.log('  [voice] turn-sink hooks already registered'); }
SINKJS
fi

# Codex completion status without voicelink; preserve an operator-owned notify.
SESSION_PLANE="$_IP_ENABLED" VL_ON="$(_ab_toml_bool voicelink enabled)" VL_RECORD="$(_ab_toml_val voicelink record_events)" node <<'SESSIONCODEX' || true
const fs = require('fs'), path = require('path');
const f = path.join(process.env.CODEX_HOME || '/home/devuser/.codex', 'config.toml');
let text = ''; try { text = fs.readFileSync(f, 'utf8'); } catch {}
const lines = text.split('\n'), top = lines.findIndex(l => /^\s*\[/.test(l));
const end = top < 0 ? lines.length : top;
const i = lines.findIndex((l, n) => n < end && /^\s*notify\s*=/.test(l));
const ours = i >= 0 && /voice-paned|session-state\.cjs/.test(lines[i]);
const voice = process.env.VL_ON === '1' && process.env.VL_RECORD !== 'false';
if (process.env.SESSION_PLANE === '1' && (i < 0 || ours)) {
  const line = 'notify = ["node", "/opt/agentbox/config/hooks/session-state.cjs", "codex"' + (voice ? ', "--voice"' : '') + ']';
  if (i >= 0) lines[i] = line; else lines.splice(0, 0, line);
  fs.mkdirSync(path.dirname(f), {recursive: true});
  fs.writeFileSync(f, lines.join('\n'));
} else if (process.env.SESSION_PLANE !== '1' && ours) {
  if (voice) lines[i] = 'notify = ["/opt/agentbox/bin/voice-paned", "record", "--source", "codex"]';
  else lines.splice(i, 1);
  fs.writeFileSync(f, lines.join('\n'));
}
SESSIONCODEX
chown 1000:1000 /home/devuser/.codex/config.toml 2>/dev/null || true

# ADR-2153: root-session status hooks (profiles are projected by stacks.rs).
SESSION_PLANE="$_IP_ENABLED" node <<'SESSIONHOOKS' || true
const fs = require('fs'), path = require('path');
const on = process.env.SESSION_PLANE === '1';
const f = '/home/devuser/.claude/settings.json';
let s = {}; try { s = JSON.parse(fs.readFileSync(f, 'utf8')); } catch {}
s.hooks ||= {};
for (const event of ['UserPromptSubmit', 'Stop', 'Notification']) {
  const groups = (s.hooks[event] || []).map(g => ({...g, hooks: (g.hooks || []).filter(h => !String(h.command).includes('session-state.cjs'))})).filter(g => g.hooks.length);
  if (on) groups.push({ hooks: [{ type: 'command', command: `node /opt/agentbox/config/hooks/session-state.cjs ${event} || true`, timeout: 3 }] });
  if (groups.length) s.hooks[event] = groups; else delete s.hooks[event];
}
fs.writeFileSync(f, JSON.stringify(s, null, 2) + '\n');
SESSIONHOOKS
chown 1000:1000 /home/devuser/.claude/settings.json 2>/dev/null || true

# ── ADR-2085: register the colloquy reflect-candidate hook ──
# config/hooks/colloquy-reflect-candidates.cjs scans the finished transcript for
# a command that failed and then worked on the next attempt, and writes those to
# $AGENTBOX_STATE/colloquy/candidates/. It writes no knowledge units and touches
# no database — deciding what is worth writing up is the model's job, and the
# `reflect` tool checks coverage before filing anything. Same shape as the
# trajectory block below: idempotent, fail-open, and it DE-REGISTERS itself when
# the gate is off so toggling the manifest restores prior behaviour on reboot.
# Both gates are read here rather than reused from the MCP registration block —
# that block runs several hundred lines LATER in this file, so referencing its
# variable would compare against an empty string and silently de-register the
# hook on every boot. A gate that is cheap to read is cheaper to read twice than
# to couple to statement order.
_COLLOQUY_REFLECT=0
_COLLOQUY_GATE=0
if [ -f "${AGENTBOX_CONFIG:-}" ] && command -v agentbox-manifest >/dev/null 2>&1; then
  _COLLOQUY_REFLECT="$(agentbox-manifest toml-bool \
    --manifest "$AGENTBOX_CONFIG" --path skills.colloquy.reflect_candidates 2>/dev/null || echo 0)"
  _COLLOQUY_GATE="$(agentbox-manifest toml-bool \
    --manifest "$AGENTBOX_CONFIG" --path skills.colloquy.enabled 2>/dev/null || echo 0)"
fi
_CQ_HOOK="/opt/agentbox/config/hooks/colloquy-reflect-candidates.cjs"
if { [ "$_COLLOQUY_REFLECT" = "1" ] || [ "$_COLLOQUY_REFLECT" = "true" ]; } \
   && { [ "$_COLLOQUY_GATE" = "1" ] || [ "$_COLLOQUY_GATE" = "true" ]; } \
   && [ -f "$_CQ_HOOK" ] && command -v node >/dev/null 2>&1; then
  mkdir -p "$(dirname "$_CLAUDE_SETTINGS")" 2>/dev/null || true
  CQ_HOOK="$_CQ_HOOK" SETTINGS="$_CLAUDE_SETTINGS" CQ_STATE="${AGENTBOX_STATE:-}" \
  node <<'CQJS' || true
const fs = require('fs');
const f = process.env.SETTINGS, hook = process.env.CQ_HOOK;
// The gate is inlined so the hook's own default-off check passes exactly when
// the operator opted in, independent of the ambient hook environment.
let pfx = 'COLLOQUY_REFLECT_CANDIDATES=1';
if (process.env.CQ_STATE) pfx += ` AGENTBOX_STATE=${JSON.stringify(process.env.CQ_STATE)}`;
let s = {}, origText = ''; try { origText = fs.readFileSync(f, 'utf8'); s = JSON.parse(origText); } catch {}
s.hooks = s.hooks || {};
for (const evt of ['Stop', 'SubagentStop']) {
  if (!Array.isArray(s.hooks[evt])) continue;
  s.hooks[evt] = s.hooks[evt].filter((g) => !(g.hooks || []).some((h) => String(h.command || '').includes('colloquy-reflect-candidates.cjs')));
}
for (const evt of ['Stop', 'SubagentStop']) {
  s.hooks[evt] = s.hooks[evt] || [];
  s.hooks[evt].push({ hooks: [{ type: 'command', command: `${pfx} node ${hook} ${evt} || true`, timeout: 10 }] });
}
const nextText = JSON.stringify(s, null, 2);
if (nextText !== origText) { fs.writeFileSync(f, nextText); console.log('  [colloquy] registered reflect-candidate hooks (Stop/SubagentStop)'); }
else { console.log('  [colloquy] reflect-candidate hooks already registered'); }
CQJS
  chown 1000:1000 "$_CLAUDE_SETTINGS" 2>/dev/null || true
elif [ -f "$_CLAUDE_SETTINGS" ] && command -v node >/dev/null 2>&1; then
  SETTINGS="$_CLAUDE_SETTINGS" node <<'CQUNJS' || true
const fs = require('fs');
const f = process.env.SETTINGS;
let s; try { s = JSON.parse(fs.readFileSync(f, 'utf8')); } catch { process.exit(0); }
if (!s.hooks) process.exit(0);
let changed = false;
for (const evt of ['Stop', 'SubagentStop']) {
  if (!Array.isArray(s.hooks[evt])) continue;
  const before = s.hooks[evt].length;
  s.hooks[evt] = s.hooks[evt].filter((g) => !(g.hooks || []).some((h) => String(h.command || '').includes('colloquy-reflect-candidates.cjs')));
  if (s.hooks[evt].length !== before) changed = true;
}
if (changed) { fs.writeFileSync(f, JSON.stringify(s, null, 2)); console.log('  [colloquy] de-registered reflect-candidate hooks (gate off)'); }
CQUNJS
fi

# ── PRD-018 / ADR-036 D6 (D1): register the learning-loop trajectory hook ──
# config/hooks/trajectory-recorder.cjs records (action, outcome, duration) tuples
# into the trajectory tables. Registered on Stop + SubagentStop: it grades from the
# session transcript (both success and failure outcomes) rather than per-tool —
# PostToolUse never fires for a failed Bash command, so per-tool grading was blind
# to every failure. Mirrors the nostr-live-mirror registration above:
# idempotent, fail-open. Registered ONLY when BOTH [memory_learning].enabled and
# record_trajectories are true — otherwise the block below actively de-registers
# any prior entry so toggling the manifest off restores byte-identical behaviour
# on the next boot (PRD-018 metric 1) — registration IS the enable flag. The hook
# holds no database client: it posts to the Management API (ADR-2164), so the
# command carries no conninfo, password or gate variable (a task inherits HOME and
# therefore runs this very command). Only the public pubkey and agent label ride in.
_TRAJ_HOOK="/opt/agentbox/config/hooks/trajectory-recorder.cjs"
if [ "$_ML_ENABLED" = "1" ] && [ "$_ML_RECORD_TRAJ" = "1" ] \
   && [ -f "$_TRAJ_HOOK" ] && command -v node >/dev/null 2>&1; then
  mkdir -p "$(dirname "$_CLAUDE_SETTINGS")" 2>/dev/null || true
  TRAJ_HOOK="$_TRAJ_HOOK" SETTINGS="$_CLAUDE_SETTINGS" \
  TRAJ_PUBKEY="${AGENTBOX_PUBKEY:-}" TRAJ_AGENT="${AGENTBOX_AGENT:-}" \
  node <<'TRAJJS' || true
const fs = require('fs');
const f = process.env.SETTINGS, hook = process.env.TRAJ_HOOK;
// Inline env prefix: public, non-secret identity only. No gate (registration is
// the gate) and no database reach (the API persists, ADR-2164).
let pfx = '';
if (process.env.TRAJ_PUBKEY)   pfx += `AGENTBOX_PUBKEY=${process.env.TRAJ_PUBKEY} `;
if (process.env.TRAJ_AGENT)    pfx += `AGENTBOX_AGENT=${JSON.stringify(process.env.TRAJ_AGENT)} `;
let s = {}, origText = ''; try { origText = fs.readFileSync(f, 'utf8'); s = JSON.parse(origText); } catch {}
s.hooks = s.hooks || {};
// [event, tool matcher]. The hook reads the event name from argv[2]. Transcript-
// driven (PRD-018 redesign): grade at Stop/SubagentStop, not per-tool — PostToolUse
// never fires for a failed Bash command, so per-tool grading missed every failure.
const specs = [['Stop', null], ['SubagentStop', null]];
// Reconcile: strip ANY prior trajectory-recorder registration (including the legacy
// PreToolUse/PostToolUse wiring left on existing volumes), then add exactly `specs`.
for (const evt of ['PreToolUse', 'PostToolUse', 'Stop', 'SubagentStop']) {
  if (!Array.isArray(s.hooks[evt])) continue;
  s.hooks[evt] = s.hooks[evt].filter((g) => !(g.hooks || []).some((h) => String(h.command || '').includes('trajectory-recorder.cjs')));
}
for (const [evt, matcher] of specs) {
  s.hooks[evt] = s.hooks[evt] || [];
  const grp = { hooks: [{ type: 'command', command: `${pfx}node ${hook} ${evt} || true`, timeout: 10 }] };
  if (matcher) grp.matcher = matcher;
  s.hooks[evt].push(grp);
}
const nextText = JSON.stringify(s, null, 2);
if (nextText !== origText) { fs.writeFileSync(f, nextText); console.log('  [learning] registered trajectory-recorder hooks (Stop/SubagentStop) in settings.json'); }
else { console.log('  [learning] trajectory-recorder hooks already registered'); }
TRAJJS
  chown 1000:1000 "$_CLAUDE_SETTINGS" 2>/dev/null || true
elif [ -f "$_CLAUDE_SETTINGS" ] && command -v node >/dev/null 2>&1; then
  # Gate off (default) → strip any prior trajectory-recorder registration so a
  # container that once had the loop enabled returns to byte-identical behaviour.
  SETTINGS="$_CLAUDE_SETTINGS" node <<'TRAJUNJS' || true
const fs = require('fs');
const f = process.env.SETTINGS;
let s; try { s = JSON.parse(fs.readFileSync(f, 'utf8')); } catch { process.exit(0); }
if (!s.hooks) process.exit(0);
let changed = false;
for (const evt of ['PreToolUse', 'PostToolUse', 'Stop', 'SubagentStop']) {
  const arr = s.hooks[evt];
  if (!Array.isArray(arr)) continue;
  const kept = arr.filter((g) => !(g.hooks || []).some((h) => String(h.command || '').includes('trajectory-recorder.cjs')));
  if (kept.length !== arr.length) { s.hooks[evt] = kept; changed = true; }
}
if (changed) { fs.writeFileSync(f, JSON.stringify(s, null, 2)); console.log('  [learning] de-registered trajectory-recorder hooks (gate off)'); }
TRAJUNJS
  chown 1000:1000 "$_CLAUDE_SETTINGS" 2>/dev/null || true
fi

# ── ADR-2144: the floor's record — decline-recorder on Stop + SubagentStop ──
# config/hooks/decline-recorder.cjs makes the floor tier's record clauses true:
# a final message beginning DECLINED: or FLOOR: is stored verbatim, no TTL, in
# RuVector namespace agent-declines through the governed memory server (the
# hook speaks stdio JSON-RPC to the same ruvector-mcp.cjs and env that
# .mcp.json registers, so the row is embedded and searchable) and queued as
# unread; on UserPromptSubmit the same hook puts the unread queue in front of
# the operator's next typed turn in the main session until `list` clears it,
# so reading is an event. It never blocks a turn. Registered exactly when
# [claude_code].floor is on (default on, same gate as the managed file),
# de-registered otherwise so a container with the floor off is byte-identical.
# Idempotent; mirrors the blocks above.
# The gate is read here, once: the instructions block further down (managed
# file) and the Codex AGENTS.md block reuse _FLOOR_ON and _MANAGED_CLAUDE_MD.
_FLOOR_ON="$(_ab_toml_bool claude_code floor)"
[ -n "$(_ab_toml_val claude_code floor)" ] || _FLOOR_ON=1   # absent key ⇒ on
_MANAGED_CLAUDE_MD="/etc/claude-code/CLAUDE.md"
_DECL_HOOK="/opt/agentbox/config/hooks/decline-recorder.cjs"
if [ "$_FLOOR_ON" = "1" ] && [ -f "$_DECL_HOOK" ] && command -v node >/dev/null 2>&1; then
  mkdir -p "$(dirname "$_CLAUDE_SETTINGS")" 2>/dev/null || true
  DECL_HOOK="$_DECL_HOOK" SETTINGS="$_CLAUDE_SETTINGS" \
  DECL_WS="${WORKSPACE:-/home/devuser/workspace}" \
  node <<'DECLJS' || true
const fs = require('fs');
const f = process.env.SETTINGS, hook = process.env.DECL_HOOK;
// WORKSPACE is inlined so the hook finds .mcp.json (and the memory server's
// env) and the unread queue regardless of the ambient hook environment.
const pfx = `WORKSPACE=${JSON.stringify(process.env.DECL_WS)}`;
let s = {}, origText = ''; try { origText = fs.readFileSync(f, 'utf8'); s = JSON.parse(origText); } catch {}
s.hooks = s.hooks || {};
const EVENTS = ['Stop', 'SubagentStop', 'UserPromptSubmit'];
for (const evt of EVENTS) {
  if (!Array.isArray(s.hooks[evt])) continue;
  s.hooks[evt] = s.hooks[evt].filter((g) => !(g.hooks || []).some((h) => String(h.command || '').includes('decline-recorder.cjs')));
}
for (const evt of EVENTS) {
  s.hooks[evt] = s.hooks[evt] || [];
  s.hooks[evt].push({ hooks: [{ type: 'command', command: `${pfx} node ${hook} ${evt} || true`, timeout: 10 }] });
}
const nextText = JSON.stringify(s, null, 2);
if (nextText !== origText) { fs.writeFileSync(f, nextText); console.log('  [floor] registered decline-recorder hooks (Stop/SubagentStop/UserPromptSubmit)'); }
else { console.log('  [floor] decline-recorder hooks already registered'); }
DECLJS
  chown 1000:1000 "$_CLAUDE_SETTINGS" 2>/dev/null || true
elif [ -f "$_CLAUDE_SETTINGS" ] && command -v node >/dev/null 2>&1; then
  SETTINGS="$_CLAUDE_SETTINGS" node <<'DECLUNJS' || true
const fs = require('fs');
const f = process.env.SETTINGS;
let s; try { s = JSON.parse(fs.readFileSync(f, 'utf8')); } catch { process.exit(0); }
if (!s.hooks) process.exit(0);
let changed = false;
for (const evt of ['Stop', 'SubagentStop', 'UserPromptSubmit']) {
  const arr = s.hooks[evt];
  if (!Array.isArray(arr)) continue;
  const kept = arr.filter((g) => !(g.hooks || []).some((h) => String(h.command || '').includes('decline-recorder.cjs')));
  if (kept.length !== arr.length) { s.hooks[evt] = kept; changed = true; }
}
if (changed) { fs.writeFileSync(f, JSON.stringify(s, null, 2)); console.log('  [floor] de-registered decline-recorder hooks (gate off)'); }
DECLUNJS
fi

# ── ADR-2151: voicelink — Stop + Notification hooks feeding the event spool ──
# [voicelink].enabled && .record_events register `voice-paned record --source
# claude` (baked at the stable /opt/agentbox/bin path, never /nix/store) on Stop
# and Notification. It reads the hook payload on stdin, prints nothing and exits
# 0; the `|| true` suffix keeps it fail-open and the timeout is SECONDS. A
# per-event reconcile: an entry already equal to the canonical command and
# timeout stays where it is, a stale one (old path, old timeout, duplicate) is
# dropped and rewritten, and the gate off removes every voice-paned entry. The
# per-profile twin is services/agentbox-manifest/src/stacks.rs.
_VL_ENABLED="$(_ab_toml_bool voicelink enabled)"
_VL_RECORD="$(_ab_toml_val voicelink record_events)"
[ -n "$_VL_RECORD" ] || _VL_RECORD=true
case "$_VL_RECORD" in 1|true|TRUE|True|yes|on) _VL_RECORD=1 ;; *) _VL_RECORD=0 ;; esac
if [ -f "$_CLAUDE_SETTINGS" ] || [ "$_VL_ENABLED" = "1" ]; then
  if command -v node >/dev/null 2>&1; then
    mkdir -p "$(dirname "$_CLAUDE_SETTINGS")" 2>/dev/null || true
    VL_ON=$([ "$_VL_ENABLED" = "1" ] && [ "$_VL_RECORD" = "1" ] && echo 1 || echo 0) \
    SETTINGS="$_CLAUDE_SETTINGS" node <<'VLJS' || true
const fs = require('fs');
const f = process.env.SETTINGS, on = process.env.VL_ON === '1';
const CMD = '/opt/agentbox/bin/voice-paned record --source claude || true';
const TIMEOUT = 5; // seconds
let s = {}, origText = ''; try { origText = fs.readFileSync(f, 'utf8'); s = JSON.parse(origText); } catch {}
if (!on && (!origText || !s.hooks)) process.exit(0);
s.hooks = s.hooks || {};
const mine = (g) => (g.hooks || []).some((h) => String(h.command || '').includes('voice-paned'));
for (const evt of ['Stop', 'Notification']) {
  const arr = Array.isArray(s.hooks[evt]) ? s.hooks[evt] : [];
  const have = arr.filter(mine);
  const canonical = have.length === 1 && have[0].hooks.length === 1
    && have[0].hooks[0].command === CMD && have[0].hooks[0].timeout === TIMEOUT;
  if (on && canonical) continue;
  const kept = arr.filter((g) => !mine(g));
  if (on) kept.push({ hooks: [{ type: 'command', command: CMD, timeout: TIMEOUT }] });
  if (kept.length) s.hooks[evt] = kept; else delete s.hooks[evt];
}
const nextText = JSON.stringify(s, null, 2);
if (nextText !== origText) { fs.writeFileSync(f, nextText); console.log(on ? '  [voicelink] registered voice-paned record hooks (Stop/Notification)' : '  [voicelink] de-registered voice-paned record hooks (gate off)'); }
else if (on) { console.log('  [voicelink] voice-paned record hooks already registered'); }
VLJS
    chown 1000:1000 "$_CLAUDE_SETTINGS" 2>/dev/null || true
  fi
fi

# ── Dream-inbox surfacing hook (UserPromptSubmit) ──
# The nightly dream-engine queues operator questions/alerts in
# workspace/.agentbox/dream-inbox.json; this hook surfaces open items into any
# Claude session (the loop's channel for asking the human — see
# skills/dream-machine/commands/dream.md). Default-on, fail-open.
_DREAM_INBOX_HOOK="/opt/agentbox/config/hooks/dream-inbox-surface.cjs"
[ -f "$_DREAM_INBOX_HOOK" ] || _DREAM_INBOX_HOOK="/home/devuser/workspace/project/agentbox/config/hooks/dream-inbox-surface.cjs"
if [ "${DREAM_INBOX_HOOK:-true}" = "true" ] \
   && [ -f "$_DREAM_INBOX_HOOK" ] && command -v node >/dev/null 2>&1; then
  mkdir -p /home/devuser/workspace/.agentbox 2>/dev/null || true
  chown 1000:1000 /home/devuser/workspace/.agentbox 2>/dev/null || true
  DI_HOOK="$_DREAM_INBOX_HOOK" SETTINGS="$_CLAUDE_SETTINGS" node <<'DINBOXJS' || true
const fs = require('fs');
const f = process.env.SETTINGS, cmd = `node ${process.env.DI_HOOK}`;
let s = {}; try { s = JSON.parse(fs.readFileSync(f, 'utf8')); } catch {}
s.hooks = s.hooks || {};
s.hooks.UserPromptSubmit = s.hooks.UserPromptSubmit || [];
const has = s.hooks.UserPromptSubmit.some((g) =>
  (g.hooks || []).some((h) => String(h.command || '').includes('dream-inbox-surface.cjs')));
if (!has) {
  s.hooks.UserPromptSubmit.push({
    hooks: [{ type: 'command', command: `${cmd} || true`, timeout: 5 }]
  });
  fs.writeFileSync(f, JSON.stringify(s, null, 2));
  console.log('  [dream] registered dream-inbox surfacing hook on UserPromptSubmit');
} else {
  console.log('  [dream] dream-inbox surfacing hook already registered');
}
DINBOXJS
  chown 1000:1000 "$_CLAUDE_SETTINGS" 2>/dev/null || true
fi

# (The auto-memory-hook self-heal that lived here is gone: auto-memory-hook.mjs
# is on the prune list of config/registered-hooks.txt, so hooks-reconcile below
# removes it rather than keeping a no-op alive. It printed an npm warning into
# every session and, had @claude-flow/memory ever resolved, would have rewritten
# MEMORY.md — file memory the RuVector policy rules out.)

# ── Browser sidecar MCP: register browsercontainer if reachable ──
# The browsercontainer runs Chrome Beta 149+ with chrome-devtools-mcp over SSE.
# Only add if the sidecar is on the network and .mcp.json exists to patch.
_BROWSER_MCP_URL="http://browsercontainer:8931/sse"
if [ -f "$_MCP_JSON" ] && ! grep -q "browser-gpu" "$_MCP_JSON" 2>/dev/null; then
  # Reachable = the bridge answers: 200, or 503 while Chrome restarts (ADR-2207 D5).
  _BROWSER_HEALTH_CODE="$(curl -sS -o /dev/null -w '%{http_code}' --max-time 3 "http://browsercontainer:8931/health" 2>/dev/null || true)"
  if [ "$_BROWSER_HEALTH_CODE" = "200" ] || [ "$_BROWSER_HEALTH_CODE" = "503" ]; then
    # Patch the browser-gpu SSE server into the existing .mcp.json.
    agentbox-manifest mcp-set-server --file "$_MCP_JSON" --name browser-gpu <<JSON 2>/dev/null && echo "  [mcp] Added browser-gpu → $_BROWSER_MCP_URL" || true
{"type": "sse", "url": "$_BROWSER_MCP_URL"}
JSON
    chown 1000:1000 "$_MCP_JSON" 2>/dev/null || true
    chmod 600 "$_MCP_JSON" 2>/dev/null || true   # MCP-3: baked API key / bearer token — owner-only on shared volume
  else
    echo "  [mcp] browsercontainer not reachable — skipping browser-gpu MCP"
  fi
fi

# ── Agentic-QE MCP: register the fleet server when the toolchain is enabled ──
# PATH-resolved `aqe mcp` (never a raw /nix/store path: rebuild GC deletes old
# versioned paths and a pinned path breaks every persisted .mcp.json).
# The env block is RECONCILED every boot (not add-if-missing): ADR-041 model
# routing sets AQE_LLM_PROVIDER on it, and a stale env must follow the manifest.
if [ "${ENABLE_AGENTIC_QE:-false}" = "true" ] && command -v aqe >/dev/null 2>&1 && [ -f "$_MCP_JSON" ]; then
  _MR_ENABLED=$(_ab_toml_bool model_routing enabled)
  _MR_AQE_PROVIDER="$(_ab_toml_val model_routing aqe_llm_provider)"
  # An empty --provider removes AQE_LLM_PROVIDER rather than blanking it, so
  # turning ADR-041 routing back off leaves no stale key behind.
  _MR_PROVIDER_ARG=""
  [ "$_MR_ENABLED" = "1" ] && _MR_PROVIDER_ARG="$_MR_AQE_PROVIDER"
  agentbox-manifest mcp-reconcile-aqe --file "$_MCP_JSON" --provider "$_MR_PROVIDER_ARG" \
    2>/dev/null && echo "  [mcp] Reconciled agentic-qe → aqe mcp (routing env: ${_MR_ENABLED})" || true
  chown 1000:1000 "$_MCP_JSON" 2>/dev/null || true
  chmod 600 "$_MCP_JSON" 2>/dev/null || true   # MCP-3: baked API key / bearer token — owner-only on shared volume

  # ── ADR-041 model routing: project [model_routing.routes] into every
  # .agentic-qe/llm-config.json under the workspace (agentOverrides, aqe #568).
  # Fail-open: the script always exits 0; a projection failure never blocks
  # boot — the fleet then keeps upstream defaults. Runs as devuser so the
  # written files stay workspace-owned.
  if [ "$_MR_ENABLED" = "1" ]; then
    run_as_devuser env WORKSPACE="$WORKSPACE" \
      agentbox-manifest model-routing-project \
        --manifest "$AGENTBOX_CONFIG" --workspace "$WORKSPACE" 2>&1 \
      | sed 's/^/  /' || true
  fi
elif [ -f "$_MCP_JSON" ]; then
  # Disabled or unavailable must remove stale persisted registration.
  agentbox-manifest mcp-reconcile-aqe --file "$_MCP_JSON" --disabled \
    2>/dev/null && echo "  [mcp] Removed agentic-qe (disabled or unavailable)" || true

fi

# ── ADR-2080: metaharness cost-optimal router console (AoE `router` seed) ──
# [model_routing.neural] → AGENTBOX_MODEL_ROUTER_* in the runtime-env file so
# the wrapper/console (and any shell) find the artefacts and the tuning knobs.
# Deliberately NOT exporting CLAUDE_FLOW_ROUTER_* globally: the console sets
# those in its own process, so the cost-optimal path is scoped to the dedicated
# session and never silently re-routes other ruflo work to an external
# provider (ADR-2079 §4). Fail-open: absent section ⇒ nothing exported.
_MRN_EXPORTS=""
_MRN_ENABLED=$(_ab_toml_bool model_routing.neural enabled)
if [ "$_MRN_ENABLED" = "1" ]; then
  _MRN_DIR="$(_ab_toml_val model_routing.neural assets_dir)"; _MRN_DIR="${_MRN_DIR:-/opt/agentbox/model-router}"
  _MRN_FALLBACK="$WORKSPACE/.agentbox/model-router"
  if [ ! -f "$_MRN_DIR/seed-router.krr.json" ] && [ -f "$_MRN_FALLBACK/seed-router.krr.json" ]; then
    _MRN_DIR="$_MRN_FALLBACK"   # pre-rebuild: scripts/model-router-fetch.sh populated the fallback
  fi
  _MRN_PROVIDER="$(_ab_toml_val model_routing.neural provider)"
  _MRN_BAR="$(_ab_toml_val model_routing.neural quality_bar)"
  _MRN_CEIL="$(_ab_toml_val model_routing.neural cost_ceiling_usd_per_mtok)"
  _MRN_TIER="$(_ab_toml_val model_routing.neural privacy_tier)"
  _MRN_TRAJ=$(_ab_toml_bool model_routing.neural trajectory)
  _MRN_EXPORTS="export AGENTBOX_MODEL_ROUTER_ENABLED=1
export AGENTBOX_MODEL_ROUTER_DIR=\"$_MRN_DIR\"
export AGENTBOX_MODEL_ROUTER_PROVIDER=\"${_MRN_PROVIDER:-openrouter}\"
export AGENTBOX_MODEL_ROUTER_QUALITY_BAR=\"${_MRN_BAR:-0.50}\"
export AGENTBOX_MODEL_ROUTER_COST_CEILING_USD_PER_MTOK=\"${_MRN_CEIL:-0}\"
export AGENTBOX_MODEL_ROUTER_PRIVACY_TIER=\"${_MRN_TIER:-public}\"
export AGENTBOX_MODEL_ROUTER_TRAJECTORY=\"$_MRN_TRAJ\"
export AGENTBOX_MODEL_ROUTER_STATE_DIR=\"$WORKSPACE/.agentbox/model-router-state\""
  if [ -f "$_MRN_DIR/seed-router.krr.json" ]; then
    echo "  [model-router] ADR-2080 console enabled → artefacts $_MRN_DIR (provider ${_MRN_PROVIDER:-openrouter}, bar ${_MRN_BAR:-0.50})"
  else
    echo "  [model-router] ADR-2080 gate is on but no artefacts at $_MRN_DIR — run ./agentbox.sh model-router fetch (or rebuild)"
  fi
fi

# ── ADR-069: project [interaction_plane.proxy] → nip98-proxy config file ──
# Boot-class route + allowlist config for the sovereign ingress (supervisord
# environment= cannot carry JSON). The proxy reads this at startup and fails
# closed on malformed content. Reconciled every boot; absent section ⇒ an
# explicit empty config (ab_nip98_project), never an absent file, because an
# absent file closes the door (W3-05). The proxy restarts itself when the
# projection changes the file it loaded (NIP98-STALE-CONFIG).
_NIP98_CFG="/home/devuser/workspace/.agentbox/nip98-proxy-config.json"
# W3-05 / ADR-2210: the proxy runs with NIP98_PROXY_REQUIRE_CONFIG=1, so a failed
# or skipped projection leaves the door closed (no file), never open.
if [ -r /opt/agentbox/config/lib/nip98-config.sh ]; then
  # shellcheck source=lib/nip98-config.sh
  . /opt/agentbox/config/lib/nip98-config.sh
  ab_nip98_project "${AGENTBOX_CONFIG:-}" "$_NIP98_CFG" || true
elif [ -f "$AGENTBOX_CONFIG" ] && command -v agentbox-manifest >/dev/null 2>&1; then
  # (the lib normally hands a root-owned workspace .agentbox back to devuser itself)
  _nip98_dir="$(dirname "$_NIP98_CFG")"
  [ -d "$_nip98_dir" ] && [ ! -L "$_nip98_dir" ] && chown -h 1000:1000 "$_nip98_dir" 2>/dev/null || true
  agentbox-manifest nip98-config --manifest "$AGENTBOX_CONFIG" --out "$_NIP98_CFG" 2>&1 \
    | sed 's/^/  /' || true
  # Fallback only (lib unreadable): no ab_nip98_own here, so under role isolation
  # the file stays 1000:1000 0600 and the door stays closed (AB-36.1).
  chown 1000:1000 "$_NIP98_CFG" 2>/dev/null || true
  chmod 600 "$_NIP98_CFG" 2>/dev/null || true
fi

# ── MCP bridge servers: NODE_PATH for baked @modelcontextprotocol/sdk ──
_MCP_SERVERS_NODE_PATH="/opt/agentbox/mcp/servers/node_modules"

# ── Corpus access: no MCP server (ADR-2107 / ADR-2108) ──
# The `ontology-bridge` registration used to sit here, gated on
# ENABLE_ONTOLOGY. It is gone: agents reach the corpus through the `vault`
# CLI (Bash) and the Loom over HTTP, so there is nothing to register. The
# liveness gate for that binary is the [vault] block in Phase 5d.

# ── Colloquy MCP: cq shared-agent-learning knowledge units ──
# ADR-2085. Registration is gated on [skills.colloquy].enabled and follows the
# shape the precedent bridge used (boot-class read from the manifest; the binary
# itself is always baked). It REPLACED that bridge, which is now deleted: the
# same promote/retire machinery, generalised off governance decisions onto four
# ladder kinds, with lifecycle, decay and diversity-weighted confidence on top.
#
# ADR-2086: the server attests on behalf of a member, so it MUST be told both
# who it is and who authorises it, and those must differ. COLLOQUY_PRINCIPAL is
# the operator this container runs for — an agent that authorises itself defeats
# principal collapse, and the binary exits 2 rather than start that way. If the
# principal is not configured the registration is SKIPPED with a warning: a
# knowledge store that miscounts principals is worse than one that is absent.
_COLLOQUY_ON=0
if [ -f "${AGENTBOX_CONFIG:-}" ] && command -v agentbox-manifest >/dev/null 2>&1; then
  _COLLOQUY_ON="$(agentbox-manifest toml-bool \
    --manifest "$AGENTBOX_CONFIG" --path skills.colloquy.enabled 2>/dev/null || echo 0)"
fi
# Prefer the STABLE baked path over `command -v`. `command -v colloquy-mcp`
# resolves to /nix/store/<hash>-colloquy-0.1.0/bin/colloquy-mcp, and that hash
# changes whenever the derivation rebuilds. .mcp.json is a host mount, so the
# path written there outlives the store entry it names: after a rebuild + GC the
# server fails ENOENT with the container otherwise healthy. flake.nix bakes
# /opt/agentbox/bin/colloquy-mcp as a symlink into the current store path, so
# that name stays correct across rebuilds. `command -v` remains the fallback for
# a dev shell where /opt is not populated.
_COLLOQUY_BIN="/opt/agentbox/bin/colloquy-mcp"
[ -x "$_COLLOQUY_BIN" ] || _COLLOQUY_BIN="$(command -v colloquy-mcp 2>/dev/null || echo /opt/agentbox/bin/colloquy-mcp)"
_COLLOQUY_STORE="${COLLOQUY_STORE_PATH:-/var/lib/agentbox/colloquy/units.jsonl}"
_COLLOQUY_TIER="${COLLOQUY_TIER:-}"
_COLLOQUY_NS="${COLLOQUY_NAMESPACE:-}"
if [ -f "${AGENTBOX_CONFIG:-}" ] && command -v agentbox-manifest >/dev/null 2>&1; then
  [ -z "$_COLLOQUY_TIER" ] && _COLLOQUY_TIER="$(agentbox-manifest toml-string \
    --manifest "$AGENTBOX_CONFIG" --path skills.colloquy.tier 2>/dev/null || echo "")"
  [ -z "$_COLLOQUY_NS" ] && _COLLOQUY_NS="$(agentbox-manifest toml-string \
    --manifest "$AGENTBOX_CONFIG" --path skills.colloquy.namespace 2>/dev/null || echo "")"
fi
[ -z "$_COLLOQUY_TIER" ] && _COLLOQUY_TIER="shared"
[ -z "$_COLLOQUY_NS" ] && _COLLOQUY_NS="colloquy"
# The authorising principal: whoever this container's agents act for. Read from
# the manifest rather than demanded as an env var, because the answer is already
# configured — [sovereign_mesh.operator].pubkey_hex is exactly "the person this
# box runs for". An explicit [skills.colloquy].principal overrides it for a
# deployment whose colloquy principal differs from its Nostr operator.
_COLLOQUY_PRINCIPAL="${COLLOQUY_PRINCIPAL:-${AGENTBOX_OPERATOR_DID:-}}"
if [ -z "$_COLLOQUY_PRINCIPAL" ] && [ -f "${AGENTBOX_CONFIG:-}" ] && command -v agentbox-manifest >/dev/null 2>&1; then
  _COLLOQUY_PRINCIPAL="$(agentbox-manifest toml-string \
    --manifest "$AGENTBOX_CONFIG" --path skills.colloquy.principal 2>/dev/null || echo "")"
  if [ -z "$_COLLOQUY_PRINCIPAL" ]; then
    _COLLOQUY_OP="$(agentbox-manifest toml-string \
      --manifest "$AGENTBOX_CONFIG" --path sovereign_mesh.operator.pubkey_hex 2>/dev/null || echo "")"
    [ -n "$_COLLOQUY_OP" ] && _COLLOQUY_PRINCIPAL="did:nostr:$_COLLOQUY_OP"
  fi
fi
if { [ "$_COLLOQUY_ON" = "1" ] || [ "$_COLLOQUY_ON" = "true" ]; } \
   && [ -x "$_COLLOQUY_BIN" ] && [ -f "$_MCP_JSON" ]; then
  if [ -z "${AGENTBOX_PUBKEY:-}" ] || [ -z "$_COLLOQUY_PRINCIPAL" ]; then
    echo "  [mcp] colloquy SKIPPED: no member or no authorising principal." >&2
    echo "        member    = AGENTBOX_PUBKEY (from identity.env)" >&2
    echo "        principal = [skills.colloquy].principal, else [sovereign_mesh.operator].pubkey_hex, else COLLOQUY_PRINCIPAL" >&2
    echo "        Confidence is counted per authorising principal (ADR-2086); an unidentified member cannot attest." >&2
  else
  # Self-healing, not write-once. The previous guard was `grep -q '"colloquy"'`,
  # which registered the server once and then never looked again — so a stale
  # command path (the /nix/store case above) could never be corrected by a
  # rebuild, only by hand-editing .mcp.json. Compare what is recorded against
  # the canonical binary and rewrite when they differ.
  _CQ_RECORDED="$(node -e 'try{const j=require(process.argv[1]);process.stdout.write(((j.mcpServers||{}).colloquy||{}).command||"")}catch(e){}' "$_MCP_JSON" 2>/dev/null || echo "")"
  if [ "$_CQ_RECORDED" != "$_COLLOQUY_BIN" ]; then
    [ -n "$_CQ_RECORDED" ] && echo "  [mcp] colloquy command drifted ($_CQ_RECORDED -> $_COLLOQUY_BIN); re-registering"

    mkdir -p "$(dirname "$_COLLOQUY_STORE")" 2>/dev/null || true
    chown -R 1000:1000 "$(dirname "$_COLLOQUY_STORE")" 2>/dev/null || true
    agentbox-manifest mcp-set-server --file "$_MCP_JSON" --name colloquy <<JSON 2>/dev/null && echo "  [mcp] registered colloquy -> $_COLLOQUY_BIN" || true
{
  "command": "$_COLLOQUY_BIN",
  "args": [],
  "type": "stdio",
  "env": {
    "COLLOQUY_MEMBER": "did:nostr:${AGENTBOX_PUBKEY:-}",
    "COLLOQUY_PRINCIPAL": "$_COLLOQUY_PRINCIPAL",
    "COLLOQUY_CLASS": "agent",
    "COLLOQUY_TIER": "$_COLLOQUY_TIER",
    "COLLOQUY_NAMESPACE": "$_COLLOQUY_NS",
    "COLLOQUY_STORE_PATH": "$_COLLOQUY_STORE",
    "COLLOQUY_RUVECTOR_SERVER": "/opt/agentbox/mcp/servers/ruvector-mcp.cjs",
    "RUVECTOR_PG_HOST": "$RUVECTOR_PG_HOST",
    "RUVECTOR_PG_PORT": "$RUVECTOR_PG_PORT",
    "RUVECTOR_PG_DATABASE": "$RUVECTOR_PG_DATABASE",
    "RUVECTOR_PG_USER": "$RUVECTOR_PG_USER",
    "RUVECTOR_PG_PASSWORD_FILE": "$RUVECTOR_PG_PASSWORD_FILE",
    "XINFERENCE_ENDPOINT": "${XINFERENCE_ENDPOINT:-http://xinference:9997}",
    "EMBEDDING_MODEL": "${EMBEDDING_MODEL:-bge-small-en-v1.5}",
    "NODE_PATH": "$_MCP_SERVERS_NODE_PATH"
  }
}
JSON
    chown 1000:1000 "$_MCP_JSON" 2>/dev/null || true
    chmod 600 "$_MCP_JSON" 2>/dev/null || true
  fi
  fi
fi

# ── Harness bridge MCP: VisionFlow harness template tools ──
# ADR-2057 gap 2: registration is gated on [skills.harness].enabled, which the
# old file-presence-only check ignored. Boot-class, read from the manifest here
# for the same reason as the colloquy gate above.
# ADR-2057 gap 4: [skills.harness].template_dir was an inert manifest key —
# harness-bridge.js has always read HARNESS_TEMPLATE_DIR (mcp/servers/
# harness-bridge.js:25) but nothing exported it, so the server silently used
# its hardcoded default. Project it into the server's env block. Empty/absent
# manifest value ⇒ emit the server's own default verbatim, so the key being
# unset is not a behaviour change.
# No grep guard (mirrors the colloquy block above): the entry is
# upserted every boot so a template_dir change propagates instead of being
# frozen at first registration — a key that only applies to workspaces which
# have never booted is barely less inert than no key at all.
_HARNESS_ON=0
if [ -f "${AGENTBOX_CONFIG:-}" ] && command -v agentbox-manifest >/dev/null 2>&1; then
  _HARNESS_ON="$(agentbox-manifest toml-bool \
    --manifest "$AGENTBOX_CONFIG" --path skills.harness.enabled 2>/dev/null || echo 0)"
fi
_HARNESS_TEMPLATE_DIR=""
if [ -f "${AGENTBOX_CONFIG:-}" ] && command -v agentbox-manifest >/dev/null 2>&1; then
  _HARNESS_TEMPLATE_DIR="$(agentbox-manifest toml-string \
    --manifest "$AGENTBOX_CONFIG" --path skills.harness.template_dir 2>/dev/null || true)"
fi
[ -n "$_HARNESS_TEMPLATE_DIR" ] || _HARNESS_TEMPLATE_DIR="/var/lib/agentbox/harness-templates"
_HARNESS_BRIDGE="/opt/agentbox/mcp/servers/harness-bridge.js"
if { [ "$_HARNESS_ON" = "1" ] || [ "$_HARNESS_ON" = "true" ]; } \
   && [ -f "$_HARNESS_BRIDGE" ] && [ -f "$_MCP_JSON" ]; then
    agentbox-manifest mcp-set-server --file "$_MCP_JSON" --name harness-bridge <<JSON 2>/dev/null && echo "  [mcp] Upserted harness-bridge → $_HARNESS_TEMPLATE_DIR" || true
{
  "command": "node",
  "args": ["$_HARNESS_BRIDGE"],
  "type": "stdio",
  "env": {
    "HARNESS_TEMPLATE_DIR": "$_HARNESS_TEMPLATE_DIR",
    "NODE_PATH": "$_MCP_SERVERS_NODE_PATH"
  }
}
JSON
    chown 1000:1000 "$_MCP_JSON" 2>/dev/null || true
    chmod 600 "$_MCP_JSON" 2>/dev/null || true   # MCP-3: baked API key / bearer token — owner-only on shared volume
fi

# ── Private Email Search MCP: register email-gateway when [skills.email_search]
#    is enabled, configured, and reachable. The gateway is a streamable-HTTP MCP
#    server — the `email-mcp-gateway` container on the shared visionclaw_network
#    (DreamLab-AI/email-mcp-gateway) — that searches the owner's personal mail
#    locally and returns only privacy-sanitised results.
#    The bearer token is read from the env inside the projector (never
#    interpolated onto the command line). GET /health is auth-exempt; we gate
#    registration on it.
#    Sanitised because compose env_file overrides the flake-baked value verbatim —
#    Docker's env-file parser keeps inline `# comments` as part of the value, so a
#    placeholder line in .env arrives here as garbage and must not win over the
#    agentbox.toml gateway_url default. ──
_EMAIL_GW_URL="${AGENTBOX_EMAIL_GATEWAY_URL%%#*}"
_EMAIL_GW_URL="$(printf '%s' "$_EMAIL_GW_URL" | tr -d '[:space:]')"
case "$_EMAIL_GW_URL" in
  http://*|https://*) : ;;
  *) _EMAIL_GW_URL="http://email-mcp-gateway:8765" ;;
esac
if [ "${ENABLE_EMAIL_SEARCH:-false}" = "true" ] \
   && [ -n "$_EMAIL_GW_URL" ] \
   && [ -n "${AGENTBOX_EMAIL_GATEWAY_TOKEN:-}" ] \
   && [ -f "$_MCP_JSON" ] \
   && ! grep -q "email-gateway" "$_MCP_JSON" 2>/dev/null; then
  if curl -fsS --max-time 3 "$_EMAIL_GW_URL/health" >/dev/null 2>&1; then
    # \${AGENTBOX_EMAIL_GATEWAY_TOKEN} is escaped from the shell on purpose: the
    # binary expands and JSON-escapes it from its own environment, so the token
    # never reaches argv — the property the Python had by reading os.environ.
    agentbox-manifest mcp-set-server --file "$_MCP_JSON" --name email-gateway <<JSON 2>/dev/null && echo "  [mcp] Added email-gateway → $_EMAIL_GW_URL/mcp" || true
{
  "type": "http",
  "url": "${_EMAIL_GW_URL%/}/mcp",
  "headers": {"Authorization": "Bearer \${AGENTBOX_EMAIL_GATEWAY_TOKEN}"}
}
JSON
    chown 1000:1000 "$_MCP_JSON" 2>/dev/null || true
    chmod 600 "$_MCP_JSON" 2>/dev/null || true   # MCP-3: baked API key / bearer token — owner-only on shared volume
    # Warm-up (best-effort, detached): prime the gateway's local LLM backend and
    # open a session NOW, so the first Claude Code session's MCP `initialize`
    # handshake is fast instead of paying the cold-start latency that used to trip
    # the session-start timeout (see MCP_TIMEOUT in flake.nix). Never blocks
    # boot: fully backgrounded, all errors swallowed. This is a plain POST with
    # no config munging, so it is curl rather than an agentbox-manifest
    # subcommand; `curl -K -` reads the Authorization header from stdin, which
    # keeps the token off the command line / process list exactly as the
    # previous python3 heredoc did.
    ( printf 'header = "Authorization: Bearer %s"\n' "${AGENTBOX_EMAIL_GATEWAY_TOKEN:-}" \
        | curl -fsS -K - --max-time 45 -o /dev/null -X POST "${_EMAIL_GW_URL%/}/mcp" \
            -H 'Content-Type: application/json' \
            -H 'Accept: application/json, text/event-stream' \
            -d '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"boot-warmup","version":"1.0"}}}'
    ) >/dev/null 2>&1 &
  else
    echo "  [mcp] email gateway not reachable at $_EMAIL_GW_URL — skipping email-search MCP"
  fi
fi

# ── Perplexity MCP: register @perplexity-ai/mcp-server if API key set ──
# Baked via Nix closure at /opt/agentbox/mcp/perplexity/node_modules/.
# Runs `node .../dist/index.js` directly — no npx (read-only rootfs).
_PERPLEXITY_ENTRY="/opt/agentbox/mcp/perplexity/node_modules/@perplexity-ai/mcp-server/dist/index.js"
if [ -n "${PERPLEXITY_API_KEY:-}" ] && [ -f "$_MCP_JSON" ]; then
  if ! grep -q "\"perplexity\"" "$_MCP_JSON" 2>/dev/null; then
    agentbox-manifest mcp-set-server --file "$_MCP_JSON" --name perplexity <<JSON 2>/dev/null && echo "  [mcp] Added perplexity → $_PERPLEXITY_ENTRY" || true
{
  "command": "node",
  "args": ["$_PERPLEXITY_ENTRY"],
  "type": "stdio",
  "env": {
    "PERPLEXITY_API_KEY": "\${PERPLEXITY_API_KEY}"
  }
}
JSON
    chown 1000:1000 "$_MCP_JSON" 2>/dev/null || true
    chmod 600 "$_MCP_JSON" 2>/dev/null || true   # MCP-3: baked API key / bearer token — owner-only on shared volume
  fi
else
  [ -z "${PERPLEXITY_API_KEY:-}" ] && echo "  [mcp] PERPLEXITY_API_KEY not set — skipping perplexity MCP"
fi

# ── RuvNet Brain: RuvNet-ecosystem corpus in the ruvector-postgres sidecar ──
# The corpus (~90k source chunks) lives IN the shared memory sidecar under
# namespace $RUVNET_BRAIN_NAMESPACE, embedded via Xinference (ADR-015) — same
# embedding space + table as all other memory. Here: (1) register the thin
# search_ruvnet MCP wrapper, (2) protect the namespace against agent
# memory_store writes, (3) register the grounding hook. The corpus ingest
# itself runs AFTER the xinference readiness gate below (backgrounded).
_RB_MCP_DIR="/opt/agentbox/mcp/ruvnet-brain"
_RB_NS="${RUVNET_BRAIN_NAMESPACE:-ruvnet-kb}"
if [ "${ENABLE_RUVNET_BRAIN:-false}" = "true" ] && [ -d "$_RB_MCP_DIR" ]; then

  # Phase 1: Register the thin MCP wrapper. Connection parts and the
  # password-file path mirror the claude-flow entry; no password is written.
  if [ -f "$_MCP_JSON" ] && ! grep -q "ruvnet-brain" "$_MCP_JSON" 2>/dev/null; then
    agentbox-manifest mcp-set-server --file "$_MCP_JSON" --name ruvnet-brain <<JSON 2>/dev/null && echo "  [mcp] Added ruvnet-brain → $_RB_MCP_DIR/server.js (namespace: $_RB_NS)" || true
{
  "command": "node",
  "args": ["$_RB_MCP_DIR/server.js"],
  "type": "stdio",
  "env": {
    "RUVECTOR_PG_HOST": "$RUVECTOR_PG_HOST",
    "RUVECTOR_PG_PORT": "$RUVECTOR_PG_PORT",
    "RUVECTOR_PG_DATABASE": "$RUVECTOR_PG_DATABASE",
    "RUVECTOR_PG_USER": "$RUVECTOR_PG_USER",
    "RUVECTOR_PG_PASSWORD_FILE": "$RUVECTOR_PG_PASSWORD_FILE",
    "XINFERENCE_ENDPOINT": "${XINFERENCE_ENDPOINT:-http://xinference:9997}",
    "EMBEDDING_MODEL": "${EMBEDDING_MODEL:-bge-small-en-v1.5}",
    "RUVNET_BRAIN_NAMESPACE": "$_RB_NS",
    "NODE_PATH": "$_RB_MCP_DIR/node_modules",
    "NODE_NO_WARNINGS": "1"
  }
}
JSON
    chown 1000:1000 "$_MCP_JSON" 2>/dev/null || true
    chmod 600 "$_MCP_JSON" 2>/dev/null || true   # MCP-3: baked API key / bearer token — owner-only on shared volume
  fi

  # Phase 2: Protect the corpus namespace — reference data must not be
  # overwritable via agent memory_store. Append (never replace) so the
  # existing default (governance-precedents) and any operator additions
  # survive. Idempotent.
  if [ -f "$_MCP_JSON" ]; then
    agentbox-manifest mcp-protect-namespace --file "$_MCP_JSON" --namespace "$_RB_NS" \
      2>/dev/null || true
    chown 1000:1000 "$_MCP_JSON" 2>/dev/null || true
    chmod 600 "$_MCP_JSON" 2>/dev/null || true   # MCP-3: baked API key / bearer token — owner-only on shared volume
  fi

  # Phase 3: Register grounding hook on UserPromptSubmit
  _RB_GROUND_HOOK="/opt/agentbox/config/hooks/ruvnet-brain-ground.cjs"
  if [ "${RUVNET_BRAIN_GROUNDING_HOOK:-true}" = "true" ] \
     && [ -f "$_RB_GROUND_HOOK" ] && command -v node >/dev/null 2>&1; then
    mkdir -p "$(dirname "$_CLAUDE_SETTINGS")" 2>/dev/null || true
    RB_HOOK="$_RB_GROUND_HOOK" SETTINGS="$_CLAUDE_SETTINGS" node <<'RBHOOKJS' || true
const fs = require('fs');
const f = process.env.SETTINGS, cmd = `node ${process.env.RB_HOOK}`;
let s = {}; try { s = JSON.parse(fs.readFileSync(f, 'utf8')); } catch {}
s.hooks = s.hooks || {};
s.hooks.UserPromptSubmit = s.hooks.UserPromptSubmit || [];
const has = s.hooks.UserPromptSubmit.some((g) =>
  (g.hooks || []).some((h) => String(h.command || '').includes('ruvnet-brain-ground.cjs')));
if (!has) {
  s.hooks.UserPromptSubmit.push({
    hooks: [{ type: 'command', command: `${cmd} || true`, timeout: 5 }]
  });
  fs.writeFileSync(f, JSON.stringify(s, null, 2));
  console.log('  [ruvnet-brain] registered grounding hook on UserPromptSubmit');
} else {
  console.log('  [ruvnet-brain] grounding hook already registered');
}
RBHOOKJS
    chown 1000:1000 "$_CLAUDE_SETTINGS" 2>/dev/null || true
  fi
else
  [ "${ENABLE_RUVNET_BRAIN:-false}" = "true" ] \
    && echo "  [ruvnet-brain] MCP closure not found at $_RB_MCP_DIR — skipping"
fi

# ── ADR-2094: Sovereign System One — resolve the local façade projection once ──
# [features.sovereign_system_one].enabled = true repoints BOTH System One
# consumers (the router below and the Jev compaction plugin above) at the LAN
# façade. The projector prints NOTHING when the gate is off or the endpoint is
# not LAN/loopback, so `_SSO_*` stay empty and every consumer keeps the cloud
# path byte-identically (ADR-2020). Fail-open: a projection failure leaves the
# variables empty rather than aborting boot.
_SSO_EXPORTS=""
_SSO_API=""
_SSO_MODEL=""
_SSO_PLUGIN_CONFIG=""
# ADR-2139: the vendor slot. [system_one].enabled = true projects the loopback
# PROXY as every consumer's endpoint instead, through the same three variables,
# and writes the proxy's projection file first so [program:system-one-proxy]
# (which starts after this stage) and the consumers read ONE selection. The
# two projectors are exclusive (E081): when the slot is on, sso-project is not
# consulted. Fail-open as before: an unusable slot projects nothing and the
# consumers keep the cloud path.
_SO_ON="$(_ab_toml_bool system_one enabled)"
_SO_PROJECTION="${AGENTBOX_RUN_DIR:-/run/agentbox}/system-one.json"
if [ "$_SO_ON" = "1" ] && command -v agentbox-manifest >/dev/null 2>&1; then
  _SO_JSON="$(agentbox-manifest system-one-project \
    --manifest "${AGENTBOX_CONFIG:-/etc/agentbox.toml}" --format json || true)"
  if [ -n "$_SO_JSON" ]; then
    mkdir -p "$(dirname "$_SO_PROJECTION")"
    # Atomic: the proxy re-reads on mtime change and must never see a half file.
    printf '%s\n' "$_SO_JSON" > "$_SO_PROJECTION.tmp" && mv -f "$_SO_PROJECTION.tmp" "$_SO_PROJECTION"
    chown 1000:1000 "$_SO_PROJECTION" 2>/dev/null || true
    chmod 0644 "$_SO_PROJECTION" 2>/dev/null || true
    _SSO_EXPORTS="$(agentbox-manifest system-one-project \
      --manifest "${AGENTBOX_CONFIG:-/etc/agentbox.toml}" --format shell 2>/dev/null || true)"
    _SSO_PLUGIN_CONFIG="$(agentbox-manifest system-one-project \
      --manifest "${AGENTBOX_CONFIG:-/etc/agentbox.toml}" --format plugin-config 2>/dev/null || true)"
  else
    # The seal promises this file whenever the gate is on (seal-bootstrap.sh), so
    # an unusable slot must still produce it: a disabled stub, which the proxy
    # answers with one line and exit 0, while the consumers fall back below.
    mkdir -p "$(dirname "$_SO_PROJECTION")"
    printf '{"version":1,"enabled":false,"reason":"[system_one] is enabled but unusable; see the boot log"}\n' > "$_SO_PROJECTION.tmp" \
      && mv -f "$_SO_PROJECTION.tmp" "$_SO_PROJECTION"
    chmod 0644 "$_SO_PROJECTION" 2>/dev/null || true
    echo "  [system-one] [system_one].enabled but the slot is unusable (see stderr above) — disabled stub written, consumers fall back to sso-project"
    _SSO_EXPORTS="$(agentbox-manifest sso-project \
      --manifest "${AGENTBOX_CONFIG:-/etc/agentbox.toml}" --format shell 2>/dev/null || true)"
    _SSO_PLUGIN_CONFIG="$(agentbox-manifest sso-project \
      --manifest "${AGENTBOX_CONFIG:-/etc/agentbox.toml}" --format plugin-config 2>/dev/null || true)"
  fi
elif command -v agentbox-manifest >/dev/null 2>&1; then
  _SSO_EXPORTS="$(agentbox-manifest sso-project \
    --manifest "${AGENTBOX_CONFIG:-/etc/agentbox.toml}" --format shell 2>/dev/null || true)"
  _SSO_PLUGIN_CONFIG="$(agentbox-manifest sso-project \
    --manifest "${AGENTBOX_CONFIG:-/etc/agentbox.toml}" --format plugin-config 2>/dev/null || true)"
fi
if [ -n "$_SSO_EXPORTS" ]; then
  # eval of the projector's own quoting: the values are single-quoted by
  # `shq()` there, and nothing else is ever evaluated here.
  eval "$_SSO_EXPORTS"
  _SSO_API="${AGENTBOX_SKILL_ROUTE_API:-}"
  _SSO_MODEL="${AGENTBOX_SKILL_ROUTE_MODEL:-}"
  if [ "${AGENTBOX_SYSTEM_ONE_PROXY:-0}" = "1" ]; then
    echo "  [system-one] vendor slot projected: $_SSO_API → backend ${AGENTBOX_SYSTEM_ONE_BACKEND:-?} (model $_SSO_MODEL, local=${AGENTBOX_SYSTEM_ONE_BACKEND_LOCAL:-0}); the proxy holds the vendor key (ADR-2139)"
  else
    echo "  [system-one] local façade projected: $_SSO_API (model $_SSO_MODEL) — TYPESAFE_API_KEY is off the path for every consumer that follows the façade"
  fi
fi

# ── ADR-2091: live skill router — register/de-register the UserPromptSubmit hook ──
# [skills.routing].router = "jev" puts every turn to System One as one Choice
# over the routable skills' descriptions and injects the pick as advisory
# context; "table" is the pre-2091 path (always-loaded descriptions + /route
# reading the routing table) and leaves no hook behind. Same shape as the
# colloquy registration above: the manifest values are INLINED into the hook
# command, so the hook's own default-off check passes exactly when the operator
# opted in, and the off state retracts anything an earlier boot wrote. The
# values are also published to runtime-env.sh (Phase 8) so /route in a shell
# agrees with the hook. TYPESAFE_API_KEY comes from the container env (.env);
# absent, the hook fails open on every turn and W071 says so at validate time.
_SR_ROUTER="$(_ab_toml_val skills.routing router)"; _SR_ROUTER="${_SR_ROUTER:-table}"
_SR_HOOK="$(_ab_toml_bool skills.routing hook)"
_SR_MODEL="$(_ab_toml_val skills.routing model)"; _SR_MODEL="${_SR_MODEL:-jev-latest}"
_SR_TIMEOUT="$(_ab_toml_int skills.routing timeout_ms 4000)"
_SR_MIN_CHARS="$(_ab_toml_int skills.routing min_prompt_chars 24)"
# ADR-2095 addendum: the local BM25 cascade. Inlined into the hook command and
# runtime-env.sh ONLY when on, so the off state is byte-identical to before.
_SR_CASCADE="$(_ab_toml_bool skills.routing cascade)"
_SR_CASCADE_CUTOFF="$(_ab_toml_val skills.routing cascade_cutoff)"; _SR_CASCADE_CUTOFF="${_SR_CASCADE_CUTOFF:-0.3718}"
# ADR-2110 (proposed): routing teacher labels. Tags router log lines with a hashed
# session id (only when on) and registers routing-label-recorder.cjs on Stop below.
_SR_LABEL_LOG="$(_ab_toml_bool skills.routing label_log)"
_SR_LABEL_EMBED_URL="$(_ab_toml_val skills.routing label_embeddings_url)"
_SR_LABEL_EMBED_URL="${_SR_LABEL_EMBED_URL:-http://192.168.2.132:9997/v1/embeddings}"
# ADR-2090 per-project bypass: `bypass_projects = ["/a", "/b"]` → "/a:/b" (PATH-style). Empty
# unless the manifest lists projects, in which case the hook command and runtime-env.sh are
# EXACTLY what they were before (byte-identical-when-off). The validator (E083) guarantees no
# whitespace, quote, comma or colon inside an entry, so the transform below is lossless.
_SR_BYPASS="$(_ab_toml_array skills.routing bypass_projects)"
# The gate is a privacy control: a key that is present but projects to nothing (other than an
# explicit empty list) must be loud at boot, never silently open.
if [ -z "$_SR_BYPASS" ] && [ -r "${AGENTBOX_CONFIG:-/etc/agentbox.toml}" ] \
   && awk -v sec="[skills.routing]" '$0==sec{f=1;next} /^\[/{f=0} f && /^[[:space:]]*bypass_projects[[:space:]]*=/ && $0 !~ /=[[:space:]]*\[[[:space:]]*\]/ && $0 !~ /=[[:space:]]*\[[[:space:]]*(#.*)?$/ {found=1} END{exit !found}' "${AGENTBOX_CONFIG:-/etc/agentbox.toml}"; then
  echo "  [skill-route] WARNING: [skills.routing].bypass_projects is set but projected no path — the per-project bypass is NOT active (ADR-2090)"
fi
_SR_BYPASS_EXPORT=""
[ -z "$_SR_BYPASS" ] || _SR_BYPASS_EXPORT="export AGENTBOX_SKILL_ROUTE_BYPASS_PROJECTS='$_SR_BYPASS'"
# ADR-2192: which baked skills the hook offers the judge. Only "all" is projected; anything
# else is the registered set, where the hook command is byte-identical to what it was and
# runtime-env.sh gains only a comment line and no variable. The validator (E084) rejects other values.
_SR_SCOPE="$(_ab_toml_val skills.routing scope)"
_SR_SCOPE_EXPORT=""
[ "$_SR_SCOPE" = "all" ] && _SR_SCOPE_EXPORT="export AGENTBOX_SKILL_ROUTE_SCOPE=all"
# ADR-2090 amendment: the confidence floor. Projected only when it is a number in (0, 1]; 0, unset
# or junk leaves the hook command byte-identical and runtime-env.sh with only a comment line.
_SR_MIN_CONFIDENCE="$(_ab_toml_val skills.routing min_confidence)"
# The value is written unquoted into a file every shell sources. Only the characters of a number
# are let through, and what is written is awk's own rendering of it, never the input text. An
# exponent form (5e-1 is a valid TOML float) is normalised, so the hook and /route agree.
case "$_SR_MIN_CONFIDENCE" in
  ''|*[!0-9.eE+-]*) _SR_MIN_CONFIDENCE="" ;;
  *) _SR_MIN_CONFIDENCE="$(awk -v v="$_SR_MIN_CONFIDENCE" 'BEGIN{ if (v ~ /^[0-9]*[.]?[0-9]+([eE][+-]?[0-9]+)?$/ && v+0 > 0 && v+0 <= 1) printf "%.6g", v+0 }')" ;;
esac
_SR_MINCONF_EXPORT=""
[ -z "$_SR_MIN_CONFIDENCE" ] || _SR_MINCONF_EXPORT="export AGENTBOX_SKILL_ROUTE_MIN_CONFIDENCE=$_SR_MIN_CONFIDENCE"
_SR_CASCADE_EXPORTS=""
if [ "$_SR_CASCADE" = "1" ]; then
  _SR_CASCADE_EXPORTS="export AGENTBOX_SKILL_ROUTE_CASCADE=1
export AGENTBOX_SKILL_ROUTE_CASCADE_CUTOFF=$_SR_CASCADE_CUTOFF"
fi
_SR_HOOK_FILE="/opt/agentbox/config/hooks/skill-route.cjs"
if [ "$_SR_ROUTER" = "jev" ] && [ "$_SR_HOOK" = "1" ] \
   && [ -f "$_SR_HOOK_FILE" ] && command -v node >/dev/null 2>&1; then
  # ADR-2094: with the local façade projected the judge is on the LAN, so a
  # missing TYPESAFE_API_KEY is not a defect and must not be reported as one.
  if [ -z "$_SSO_API" ]; then
    [ -n "${TYPESAFE_API_KEY:-}" ] || echo "  [skill-route] router=jev but TYPESAFE_API_KEY is unset — hook registered, will fail open to the table (W071)"
  else
    _SR_MODEL="${_SSO_MODEL:-$_SR_MODEL}"
  fi
  # ADR-2139: behind the proxy the hook sends no key; the flag rides the inlined
  # command like the endpoint does (hook env is the command's, not the shell's).
  _SR_PROXY="${AGENTBOX_SYSTEM_ONE_PROXY:-}"
  mkdir -p "$(dirname "$_CLAUDE_SETTINGS")" 2>/dev/null || true
  SR_HOOK="$_SR_HOOK_FILE" SETTINGS="$_CLAUDE_SETTINGS" SR_MODEL="$_SR_MODEL" \
  SR_API="$_SSO_API" SR_PROXY="$_SR_PROXY" \
  SR_TIMEOUT="$_SR_TIMEOUT" SR_MIN_CHARS="$_SR_MIN_CHARS" \
  SR_CASCADE="$_SR_CASCADE" SR_CASCADE_CUTOFF="$_SR_CASCADE_CUTOFF" SR_MIN_CONFIDENCE="$_SR_MIN_CONFIDENCE" \
  SR_LABEL_LOG="$_SR_LABEL_LOG" SR_BYPASS="$_SR_BYPASS" SR_SCOPE="$_SR_SCOPE" node <<'SRJS' || true
const fs = require('fs');
const f = process.env.SETTINGS, hook = process.env.SR_HOOK;
// ADR-2094: SR_API is the sovereign façade endpoint, empty unless
// [features.sovereign_system_one] is on AND its endpoint is LAN/loopback. Empty
// leaves the hook on its own default (TypeSafe), i.e. the pre-2094 command.
const api = String(process.env.SR_API || '');
const pfx = `AGENTBOX_SKILL_ROUTER=jev AGENTBOX_SKILL_ROUTE_MODEL=${process.env.SR_MODEL} ` +
  (api ? `AGENTBOX_SKILL_ROUTE_API=${api} ` : '') +
  // ADR-2139: keyless behind the proxy. Absent when off, so the command is unchanged.
  (process.env.SR_PROXY === '1' ? 'AGENTBOX_SYSTEM_ONE_PROXY=1 ' : '') +
  `AGENTBOX_SKILL_ROUTE_TIMEOUT_MS=${process.env.SR_TIMEOUT} AGENTBOX_SKILL_ROUTE_MIN_CHARS=${process.env.SR_MIN_CHARS}` +
  // ADR-2095 addendum: absent when off, so the registered command is unchanged.
  (process.env.SR_CASCADE === '1'
    ? ` AGENTBOX_SKILL_ROUTE_CASCADE=1 AGENTBOX_SKILL_ROUTE_CASCADE_CUTOFF=${Number(process.env.SR_CASCADE_CUTOFF) || 0.3718}`
    : '') +
  // ADR-2090 amendment: the confidence floor. Absent when 0/unset, so the command is unchanged.
  (process.env.SR_MIN_CONFIDENCE ? ` AGENTBOX_SKILL_ROUTE_MIN_CONFIDENCE=${Number(process.env.SR_MIN_CONFIDENCE) || 0}` : '') +
  // ADR-2192: the hook offers the whole baked tree. Absent for the registered set.
  (process.env.SR_SCOPE === 'all' ? ' AGENTBOX_SKILL_ROUTE_SCOPE=all' : '') +
  // ADR-2110 (proposed): hashed session tag on log lines, for the label join. Absent when off.
  (process.env.SR_LABEL_LOG === '1' ? ' AGENTBOX_SKILL_ROUTE_LABEL_LOG=1' : '') +
  // ADR-2090 per-project bypass: absent when no project is listed, so the command is unchanged.
  (process.env.SR_BYPASS ? ` AGENTBOX_SKILL_ROUTE_BYPASS_PROJECTS='${process.env.SR_BYPASS}'` : '');
let s = {}, origText = ''; try { origText = fs.readFileSync(f, 'utf8'); s = JSON.parse(origText); } catch {}
s.hooks = s.hooks || {};
s.hooks.UserPromptSubmit = (s.hooks.UserPromptSubmit || []).filter((g) =>
  !(g.hooks || []).some((h) => String(h.command || '').includes('skill-route.cjs')));
// Registered at twice the judge timeout: the hook must return before Claude Code
// gives up on it, and a timed-out hook is indistinguishable from a broken one.
// SR_TIMEOUT is the judge's budget in MILLISECONDS; a hook `timeout` is SECONDS.
s.hooks.UserPromptSubmit.push({ hooks: [{ type: 'command', command: `${pfx} node ${hook} || true`,
  timeout: Math.max(8, Math.ceil((2 * (Number(process.env.SR_TIMEOUT) || 4000)) / 1000)) }] });
const nextText = JSON.stringify(s, null, 2);
if (nextText !== origText) { fs.writeFileSync(f, nextText); console.log('  [skill-route] registered Jev routing hook on UserPromptSubmit'); }
else { console.log('  [skill-route] routing hook already registered'); }
SRJS
  chown 1000:1000 "$_CLAUDE_SETTINGS" 2>/dev/null || true
elif [ -f "$_CLAUDE_SETTINGS" ] && command -v node >/dev/null 2>&1; then
  SETTINGS="$_CLAUDE_SETTINGS" node <<'SRUNJS' || true
const fs = require('fs');
const f = process.env.SETTINGS;
let s; try { s = JSON.parse(fs.readFileSync(f, 'utf8')); } catch { process.exit(0); }
if (!s.hooks || !Array.isArray(s.hooks.UserPromptSubmit)) process.exit(0);
const before = s.hooks.UserPromptSubmit.length;
s.hooks.UserPromptSubmit = s.hooks.UserPromptSubmit.filter((g) =>
  !(g.hooks || []).some((h) => String(h.command || '').includes('skill-route.cjs')));
if (s.hooks.UserPromptSubmit.length !== before) {
  fs.writeFileSync(f, JSON.stringify(s, null, 2));
  console.log('  [skill-route] de-registered routing hook (router=table or hook=false)');
}
SRUNJS
fi

# ── ADR-2110 (proposed): routing teacher labels — register/de-register on Stop ──
# [skills.routing].label_log = true registers config/hooks/routing-label-recorder.cjs
# on Stop: per user turn it stores the prompt's LAN bge-small embedding (never the
# text), the skills the main model used, and the router's pick, in routing_labels.
# Off (default) strips any prior registration so the settings file is byte-identical.
_RL_HOOK="/opt/agentbox/config/hooks/routing-label-recorder.cjs"
if [ "$_SR_LABEL_LOG" = "1" ] && [ -f "$_RL_HOOK" ] && command -v node >/dev/null 2>&1; then
  mkdir -p "$(dirname "$_CLAUDE_SETTINGS")" 2>/dev/null || true
  RL_HOOK="$_RL_HOOK" SETTINGS="$_CLAUDE_SETTINGS" RL_EMBED_URL="$_SR_LABEL_EMBED_URL" \
  RL_MIN_CHARS="$_SR_MIN_CHARS" node <<'RLJS' || true
const fs = require('fs');
const f = process.env.SETTINGS, hook = process.env.RL_HOOK;
const pfx = `AGENTBOX_ROUTING_LABELS=1 AGENTBOX_ROUTING_LABELS_EMBED_URL=${JSON.stringify(process.env.RL_EMBED_URL)} ` +
  `AGENTBOX_SKILL_ROUTE_MIN_CHARS=${process.env.RL_MIN_CHARS}`;
let s = {}, origText = ''; try { origText = fs.readFileSync(f, 'utf8'); s = JSON.parse(origText); } catch {}
s.hooks = s.hooks || {};
s.hooks.Stop = (s.hooks.Stop || []).filter((g) =>
  !(g.hooks || []).some((h) => String(h.command || '').includes('routing-label-recorder.cjs')));
s.hooks.Stop.push({ hooks: [{ type: 'command', command: `${pfx} node ${hook} || true`, timeout: 15 }] });
const nextText = JSON.stringify(s, null, 2);
if (nextText !== origText) { fs.writeFileSync(f, nextText); console.log('  [routing-labels] registered teacher-label recorder on Stop'); }
else { console.log('  [routing-labels] teacher-label recorder already registered'); }
RLJS
  chown 1000:1000 "$_CLAUDE_SETTINGS" 2>/dev/null || true
elif [ -f "$_CLAUDE_SETTINGS" ] && command -v node >/dev/null 2>&1; then
  SETTINGS="$_CLAUDE_SETTINGS" node <<'RLUNJS' || true
const fs = require('fs');
const f = process.env.SETTINGS;
let s; try { s = JSON.parse(fs.readFileSync(f, 'utf8')); } catch { process.exit(0); }
if (!s.hooks || !Array.isArray(s.hooks.Stop)) process.exit(0);
const kept = s.hooks.Stop.filter((g) => !(g.hooks || []).some((h) => String(h.command || '').includes('routing-label-recorder.cjs')));
if (kept.length !== s.hooks.Stop.length) {
  s.hooks.Stop = kept; fs.writeFileSync(f, JSON.stringify(s, null, 2));
  console.log('  [routing-labels] de-registered teacher-label recorder (label_log=false)');
}
RLUNJS
fi

# ── ADR-2146: activity sink — register/de-register config/hooks/activity-sink.cjs ──
# [integrations.activity_sink].enabled = true with a non-empty http(s) `url`
# registers the hook on the selected `events` (post_tool_use → PostToolUse with a
# file-tool matcher, user_prompt → UserPromptSubmit, stop → Stop). URL, token FILE
# path / token ENV NAME and the event list are inlined into the command (hook env
# is the command's, not this shell's); the token VALUE never is — settings.json is
# a host mount. Reconciled every boot (strip, then push the canonical entry), so a
# changed url/token path self-heals; off, or no usable url, strips any prior entry
# (byte-identical-when-off). Idempotent, fail-open, never blocks boot.
_AS_ON=0; _AS_URL=""; _AS_TOKEN_FILE=""; _AS_TOKEN_ENV=""; _AS_EVENTS=""
if [ -f "${AGENTBOX_CONFIG:-}" ] && command -v agentbox-manifest >/dev/null 2>&1; then
  _AS_ON="$(agentbox-manifest toml-bool --manifest "$AGENTBOX_CONFIG" --path integrations.activity_sink.enabled 2>/dev/null || echo 0)"
  _AS_URL="$(agentbox-manifest toml-string --manifest "$AGENTBOX_CONFIG" --path integrations.activity_sink.url 2>/dev/null || true)"
  _AS_TOKEN_FILE="$(agentbox-manifest toml-string --manifest "$AGENTBOX_CONFIG" --path integrations.activity_sink.token_file 2>/dev/null || true)"
  _AS_TOKEN_ENV="$(agentbox-manifest toml-string --manifest "$AGENTBOX_CONFIG" --path integrations.activity_sink.token_env 2>/dev/null || true)"
fi
# toml-string prints nothing for an array; the awk reader yields `[a, b]` (single-line arrays).
_AS_EVENTS="$(_ab_toml_val integrations.activity_sink events 2>/dev/null || true)"
_AS_HOOK="/opt/agentbox/config/hooks/activity-sink.cjs"
if [ -f "$_AS_HOOK" ] && command -v node >/dev/null 2>&1 \
   && { [ -f "$_CLAUDE_SETTINGS" ] || [ "$_AS_ON" = "1" ]; }; then
  mkdir -p "$(dirname "$_CLAUDE_SETTINGS")" 2>/dev/null || true
  AS_HOOK="$_AS_HOOK" SETTINGS="$_CLAUDE_SETTINGS" AS_ON="$_AS_ON" AS_URL="$_AS_URL" \
  AS_TOKEN_FILE="$_AS_TOKEN_FILE" AS_TOKEN_ENV="$_AS_TOKEN_ENV" AS_EVENTS="$_AS_EVENTS" \
  node <<'ASJS' || true
const fs = require('fs');
const f = process.env.SETTINGS, hook = process.env.AS_HOOK;
const url = String(process.env.AS_URL || '').trim();
const tokenFile = String(process.env.AS_TOKEN_FILE || '').trim();
const tokenEnv = String(process.env.AS_TOKEN_ENV || '').trim();
const ALL = ['post_tool_use', 'user_prompt', 'stop'];
const rawEv = String(process.env.AS_EVENTS || '').trim();
// Absent key → all three; `[]` → none; unknown names are dropped.
const events = rawEv === '' ? ALL
  : rawEv.replace(/[[\]"']/g, '').split(/[,\s]+/).filter((e) => ALL.includes(e));
const urlOk = /^https?:\/\/[^\s'"]+$/.test(url);
const envOk = tokenEnv === '' || /^[A-Za-z_][A-Za-z0-9_]*$/.test(tokenEnv);
// The awk reader sees one line: a multi-line array arrives as a bare `[`.
const evOk = !(rawEv.startsWith('[') && !rawEv.includes(']'));
const on = process.env.AS_ON === '1' && urlOk && envOk && evOk && events.length > 0;
if (process.env.AS_ON === '1' && !on) {
  console.log(`  [activity-sink] enabled but not registered (${!urlOk ? 'url empty or not http(s)'
    : !envOk ? 'token_env is not an env var name'
    : !evOk ? 'events must be a single-line array' : 'no events selected'})`);
}
const q = (v) => `'${String(v).replace(/'/g, `'\\''`)}'`; // POSIX single-quote
const SPEC = {
  post_tool_use: ['PostToolUse', 'Read|Edit|Write|MultiEdit|NotebookEdit|Grep|Glob'],
  user_prompt: ['UserPromptSubmit', null],
  stop: ['Stop', null],
};
let s = {}, origText = ''; try { origText = fs.readFileSync(f, 'utf8'); s = JSON.parse(origText); } catch {}
if (!on && !origText) process.exit(0);
s.hooks = s.hooks || {};
let removed = 0;
for (const [evt] of Object.values(SPEC)) {
  if (!Array.isArray(s.hooks[evt])) continue;
  const before = s.hooks[evt].length;
  s.hooks[evt] = s.hooks[evt].filter((g) => !(g.hooks || []).some((h) => String(h.command || '').includes('activity-sink.cjs')));
  removed += before - s.hooks[evt].length;
  // An event array only this hook populated goes away with it.
  if (!on && before > 0 && s.hooks[evt].length === 0) delete s.hooks[evt];
}
// Off: touch the file only when an entry was actually retracted.
if (!on && removed === 0) process.exit(0);
if (on) {
  let pfx = `ACTIVITY_SINK_URL=${q(url)} ACTIVITY_SINK_EVENTS=${events.join(',')}`;
  if (tokenFile) pfx += ` ACTIVITY_SINK_TOKEN_FILE=${q(tokenFile)}`;
  if (tokenEnv) pfx += ` ACTIVITY_SINK_TOKEN_ENV=${tokenEnv}`;
  for (const e of events) {
    const [evt, matcher] = SPEC[e];
    s.hooks[evt] = s.hooks[evt] || [];
    const grp = { hooks: [{ type: 'command', command: `${pfx} node ${hook} ${evt} || true`, timeout: 3 }] };
    if (matcher) grp.matcher = matcher;
    s.hooks[evt].push(grp);
  }
}
const nextText = JSON.stringify(s, null, 2);
if (nextText !== origText) {
  fs.writeFileSync(f, nextText);
  console.log(on ? `  [activity-sink] registered on ${events.join(',')}` : '  [activity-sink] de-registered (gate off)');
} else if (on) {
  console.log('  [activity-sink] already registered');
}
ASJS
  chown 1000:1000 "$_CLAUDE_SETTINGS" 2>/dev/null || true
fi

# ── Governed hook registry: reconcile settings hooks (ADR-2092 model) ──
# Runs AFTER every hook registration block above. config/registered-hooks.txt
# names agentbox's own hooks (canonical events + timeout in SECONDS), the
# third-party ones to keep (AoE) and the vendor scaffolding to prune (the ruflo /
# claude-flow helpers' hook-handler.cjs verbs, auto-memory-hook.mjs, the retired
# trust-seed SessionStart). Unknown entries are preserved and reported. Never
# adds a hook — gating stays with the blocks above. Covers the user settings and
# the workspace-root settings (where the ruflo scaffold also registered
# auto-memory-hook and trust-seed). A host project's own .claude/settings.json is
# left to that project and to `agentbox-hook reconcile` (ADR-2034). Each file
# changed keeps a `.pre-hooks-reconcile` copy beside it. Idempotent, fail-open
# (older binaries without the subcommand are skipped).
_HOOK_REGISTRY="/opt/agentbox/config/registered-hooks.txt"
if [ -f "$_HOOK_REGISTRY" ] && command -v agentbox-manifest >/dev/null 2>&1 \
   && agentbox-manifest hooks-reconcile --help >/dev/null 2>&1; then
  for _hook_settings in "$_CLAUDE_SETTINGS" \
      "${WORKSPACE:-/home/devuser/workspace}/.claude/settings.json"; do
    [ -f "$_hook_settings" ] || continue
    echo "  [hooks] reconciling $_hook_settings"
    agentbox-manifest hooks-reconcile --settings "$_hook_settings" \
      --registry "$_HOOK_REGISTRY" 2>&1 || true
    chown 1000:1000 "$_hook_settings" "${_hook_settings%.json}.json.pre-hooks-reconcile" 2>/dev/null || true
  done
fi

# ── ADR-2118: instruction tiers projected from the agentbox repo ──
# The global (~/.claude/CLAUDE.md) and workspace (~/workspace/AGENTS.md,
# ~/workspace/CLAUDE.md) tiers sit above every repository, so their source is
# the agentbox repo's config/instructions/ (tracked public layer + gitignored
# local/ estate layer), bind-mounted read-only at /etc/agentbox/instructions.
# The repo is authoritative: outputs are rewritten every boot and live edits do
# not survive. The workspace tier is embedded into the Claude notes at their
# `@AGENTS.md` line (ADR-2111: an import above the project root is skipped as an
# external include). Fail-open; a tier with no layers is left untouched.
#
# ADR-2144: the floor tier (floor.md + local/floor.md) goes to Claude Code's
# managed policy path, /etc/claude-code/CLAUDE.md, under [claude_code].floor
# (default on). The managed file is loaded by every session and subagent —
# custom subagents with omitClaudeMd: true included — and claudeMdExcludes
# cannot drop it, which is why it is the floor's home rather than the user
# tier. An unwritable /etc makes the projector prepend the floor to the global
# tier instead (loud, never silent). Gate off ⇒ --no-managed, and a managed
# file this projector wrote is removed (byte-identical-when-off); a managed
# file someone else put there is left alone.
_INSTR_LAYERS="/etc/agentbox/instructions"
if [ -d "$_INSTR_LAYERS" ] && command -v agentbox-manifest >/dev/null 2>&1 \
   && agentbox-manifest instructions-project --help >/dev/null 2>&1; then
  _WSR="${WORKSPACE:-/home/devuser/workspace}"
  # The global tier is agentbox's only when ~/.claude is the container-owned
  # volume, whose sign is the separate host credential bind. A deployment that
  # still binds the host's whole ~/.claude keeps the host's own CLAUDE.md.
  _INSTR_GLOBAL=()
  [ -d /var/lib/agentbox/host-claude ] || _INSTR_GLOBAL=(--no-global)
  _INSTR_MANAGED=(--managed-out "$_MANAGED_CLAUDE_MD")
  [ "$_FLOOR_ON" = "1" ] || _INSTR_MANAGED=(--no-managed)
  agentbox-manifest instructions-project --layers "$_INSTR_LAYERS" "${_INSTR_GLOBAL[@]}" "${_INSTR_MANAGED[@]}" \
    --global-out "${CLAUDE_CONFIG_DIR:-/home/devuser/.claude}/CLAUDE.md" \
    --workspace-out "$_WSR/AGENTS.md" --workspace-claude-out "$_WSR/CLAUDE.md" 2>&1 || true
  chown 1000:1000 "${CLAUDE_CONFIG_DIR:-/home/devuser/.claude}/CLAUDE.md" "$_WSR/AGENTS.md" "$_WSR/CLAUDE.md" 2>/dev/null || true
  # The managed file is policy: root-owned, world-readable, never writable by devuser.
  [ -f "$_MANAGED_CLAUDE_MD" ] && chmod 0644 "$_MANAGED_CLAUDE_MD" 2>/dev/null || true
  unset _WSR _INSTR_GLOBAL _INSTR_MANAGED
fi
if [ "$_FLOOR_ON" != "1" ] && [ -f "$_MANAGED_CLAUDE_MD" ] \
   && head -1 "$_MANAGED_CLAUDE_MD" | grep -q 'GENERATED by `agentbox-manifest instructions-project`'; then
  rm -f "$_MANAGED_CLAUDE_MD" && echo "  [instructions] floor off: removed $_MANAGED_CLAUDE_MD"
fi
unset _INSTR_LAYERS

# ── ADR-2203: SystemScape hosts file from the agentbox repo ──
# config/systemscape/local/hosts.toml (gitignored; the operator's machines) is
# mounted read-only under /etc/agentbox/systemscape. Link it to SystemScape's
# default path so the System pane and any shell watch those machines with no
# flag: the pinned binary rejects flags it does not know, so the pane command
# never names the file. No file, no link; a link this block made is removed
# when the file goes, and a hosts file the operator wrote by hand is kept.
_SS_HOSTS="/etc/agentbox/systemscape/local/hosts.toml"
_SS_LINK="/home/devuser/.config/systemscape/hosts.toml"
if [ -f "$_SS_HOSTS" ]; then
  if [ -e "$_SS_LINK" ] && [ ! -L "$_SS_LINK" ]; then
    echo "  [systemscape] keeping hand-written $_SS_LINK (not linking $_SS_HOSTS)"
  elif mkdir -p "${_SS_LINK%/*}" && ln -sfn "$_SS_HOSTS" "$_SS_LINK"; then
    chown 1000:1000 "${_SS_LINK%/*}" 2>/dev/null || true
    chown -h 1000:1000 "$_SS_LINK" 2>/dev/null || true
    echo "  [systemscape] hosts file linked: $_SS_LINK"
  fi
elif [ -L "$_SS_LINK" ] && [ "$(readlink "$_SS_LINK")" = "$_SS_HOSTS" ]; then
  rm -f "$_SS_LINK"
fi
unset _SS_HOSTS _SS_LINK

# ── ADR-2093/ADR-2121: Jev compaction with fact rails — install/uninstall factrail ──
# [features.jev_compaction].enabled = true ⇒ in the root session:
# CLAUDE_CODE_ENABLE_FUNCTION_HOOKS=1 in settings.json `env` (the function-hook
# surface the plugin needs), the baked directory marketplace `agentbox`
# registered, and factrail@agentbox installed with the manifest's values as its
# userConfig. The plugin and /opt/agentbox/bin/factrail are baked from ONE
# pinned DreamLab-AI/factrail commit (lib/factrail.nix), so the shim and the
# binary always speak the same hook protocol. `claude plugin install` copies the
# plugin into ~/.claude/plugins/cache/<marketplace>/<name>/<version>/ — a
# persistent volume that outlives rebuilds — so a rebuilt plugin at the same
# version would be served stale; the cache is compared to the baked tree by
# content and reinstalled on any difference. Off ⇒ uninstall, drop the
# marketplace, delete the env key: byte-identical-when-off (ADR-2020). Never
# writes a /nix/store path anywhere: `binary` is the stable /opt path.
#
# ADR-2121 retires the vendored jev-compaction plugin. Whatever the gate, a
# leftover jev-compaction@agentbox install is removed; with the gate on, its
# sticky email taints and switch position are first carried into factrail's
# store (scripts/factrail-store-migrate.mjs), so a resumed email session stays
# fenced.
_JC_ON="$(_ab_toml_bool features.jev_compaction enabled)"
# [toolchains].ruflo_console and [features.jev_checkpoints] (ADR-2135) share the
# `agentbox` marketplace and the function-hook switch with factrail, so the
# factrail block below keeps both while ANY of the three gates is on (see the
# jev-checkpoints and ruflo-console blocks after it).
_RC_ON="$(_ab_toml_bool toolchains ruflo_console)"
_JK_ON="$(_ab_toml_bool features.jev_checkpoints enabled)"
_JC_MARKET="/opt/agentbox/config/claude-plugins"
_JC_PLUGIN="$_JC_MARKET/factrail"
_JC_BIN="/opt/agentbox/bin/factrail"
if command -v claude >/dev/null 2>&1 && [ -f "$_CLAUDE_SETTINGS" ] || [ "$_JC_ON" = "1" ] || [ "$_RC_ON" = "1" ] || [ "$_JK_ON" = "1" ]; then
  SETTINGS="$_CLAUDE_SETTINGS" JC_ON="$_JC_ON" RC_ON="$_RC_ON" JK_ON="$_JK_ON" node <<'JCENVJS' || true
const fs = require('fs');
const f = process.env.SETTINGS, on = process.env.JC_ON === '1' || process.env.RC_ON === '1' || process.env.JK_ON === '1';
let s = {}, orig = ''; try { orig = fs.readFileSync(f, 'utf8'); s = JSON.parse(orig); } catch {}
if (on) { s.env = s.env || {}; s.env.CLAUDE_CODE_ENABLE_FUNCTION_HOOKS = '1'; }
else if (s.env) { delete s.env.CLAUDE_CODE_ENABLE_FUNCTION_HOOKS; if (!Object.keys(s.env).length) delete s.env; }
const next = JSON.stringify(s, null, 2);
if (next !== orig) { fs.mkdirSync(require('path').dirname(f), { recursive: true }); fs.writeFileSync(f, next); console.log(`  [factrail] ${on ? 'set' : 'cleared'} CLAUDE_CODE_ENABLE_FUNCTION_HOOKS in settings.json`); }
JCENVJS
  chown 1000:1000 "$_CLAUDE_SETTINGS" 2>/dev/null || true
fi
# The retired plugin goes first, whatever the gate: two compaction plugins on one
# session.compact chain would both act.
if command -v claude >/dev/null 2>&1 \
   && grep -q '"jev-compaction@agentbox"' /home/devuser/.claude/plugins/installed_plugins.json 2>/dev/null; then
  run_as_devuser env HOME=/home/devuser timeout 60 claude plugin uninstall jev-compaction@agentbox >/dev/null 2>&1 \
    && echo "  [factrail] uninstalled the retired jev-compaction plugin (ADR-2121)" \
    || echo "  [factrail] could not uninstall the retired jev-compaction plugin (check: claude plugin uninstall jev-compaction@agentbox)"
  rm -f /home/devuser/.claude/plugins/.jev-compaction-config.sha
fi
if [ "$_JC_ON" = "1" ] && [ -d "$_JC_PLUGIN" ] && [ -x "$_JC_BIN" ] && command -v claude >/dev/null 2>&1; then
  if [ -z "$_SSO_PLUGIN_CONFIG" ]; then
    [ -n "${TYPESAFE_API_KEY:-}" ] || echo "  [factrail] enabled but TYPESAFE_API_KEY is unset — compaction runs on local fact rails without Jev (fallback=rules) or the built-in summary (fallback=summary) (W072)"
  elif [ "${AGENTBOX_SYSTEM_ONE_PROXY:-0}" = "1" ] && [ "${AGENTBOX_SYSTEM_ONE_BACKEND_LOCAL:-0}" != "1" ]; then
    # ADR-2139: factrail still gates on a key being PRESENT for a non-local backend; the
    # proxy drops it, so the vendor never sees it — but without it factrail idles.
    [ -n "${TYPESAFE_API_KEY:-}${FACTRAIL_API_KEY:-}" ] || echo "  [factrail] behind the System One proxy but neither TYPESAFE_API_KEY nor FACTRAIL_API_KEY is set — factrail's own key gate keeps it on local rules (W076)"
  fi
  run_as_devuser env HOME=/home/devuser node /opt/agentbox/scripts/factrail-store-migrate.mjs || true
  _JC_VER="$(node -e "process.stdout.write(require('$_JC_PLUGIN/.claude-plugin/plugin.json').version)" 2>/dev/null || echo 0.0.0)"
  _JC_CACHE="/home/devuser/.claude/plugins/cache/agentbox/factrail/$_JC_VER"
  # Trailing `; true`: a first install has no cache directory, so the `cd`
  # fails and the subshell returns 1 — which under `set -e` ended the whole
  # boot before the MCP projections ran (2026-09-18, ADR-2104). An absent or
  # unreadable tree is an empty digest, i.e. "differs", i.e. reinstall. The
  # binary is part of "current": a new factrail commit can change it alone.
  _jc_digest() { ( cd "$1" 2>/dev/null && find hooks .claude-plugin -type f 2>/dev/null | LC_ALL=C sort | xargs sha256sum 2>/dev/null | sha256sum | cut -c1-16 ); true; }
  _JC_BAKED="$(_jc_digest "$_JC_PLUGIN")"; _JC_HAVE="$(_jc_digest "$_JC_CACHE")"
  run_as_devuser env HOME=/home/devuser timeout 60 claude plugin marketplace add "$_JC_MARKET" >/dev/null 2>&1 \
    || echo "  [factrail] marketplace add failed (continuing; a stale registration may remain)"
  # Every pair is checked against the userConfig the baked plugin declares and an
  # undeclared one is skipped with a log line: an unknown --config key fails the
  # whole install and would take compaction down with it. An empty manifest value
  # is not projected, so the plugin's own default (equal to the manifest's) holds.
  _JC_DECLARED="$(node -e "process.stdout.write(Object.keys(require('$_JC_PLUGIN/.claude-plugin/plugin.json').userConfig || {}).join(' '))" 2>/dev/null || true)"
  _JC_ARGS=""
  _jc_project() { # _jc_project KEY=VALUE
    local key="${1%%=*}"
    case "$1" in *=) return 0 ;; esac
    case " $_JC_DECLARED " in
      *" $key "*) _JC_ARGS="$_JC_ARGS --config $1" ;;
      *) echo "  [factrail] plugin declares no userConfig key '$key' — not projecting it" ;;
    esac
  }
  _jc_project "binary=$_JC_BIN"
  _jc_project "enabledByDefault=$(_ab_toml_bool features.jev_compaction enabled_by_default | sed 's/1/true/;s/0/false/')"
  for kv in "taintTools=$(_ab_toml_val features.jev_compaction taint_tools)" \
            "taintSkills=$(_ab_toml_val features.jev_compaction taint_skills)" \
            "compactAtPercent=$(_ab_toml_int features.jev_compaction compact_at_percent 60)" \
            "compactAtTokens=$(_ab_toml_val features.jev_compaction compact_at_tokens)" \
            "rearmTokens=$(_ab_toml_val features.jev_compaction rearm_tokens)" \
            "cacheWarm=$(_ab_toml_val features.jev_compaction cache_warm)" \
            "cacheWarmFloorTokens=$(_ab_toml_val features.jev_compaction cache_warm_floor_tokens)" \
            "cacheTtlSeconds=$(_ab_toml_val features.jev_compaction cache_ttl_seconds)" \
            "cacheTtlMarginSeconds=$(_ab_toml_val features.jev_compaction cache_ttl_margin_seconds)" \
            "keepThreshold=$(_ab_toml_val features.jev_compaction keep_threshold)" \
            "model=$(_ab_toml_val features.jev_compaction model)" \
            "egress=$(_ab_toml_val features.jev_compaction egress)" \
            "fallback=$(_ab_toml_val features.jev_compaction fallback)" \
            "compactionTimeoutMs=$(_ab_toml_val features.jev_compaction compaction_timeout_ms)" \
            "saveFullOutputs=$(_ab_toml_val features.jev_compaction save_full_outputs)" \
            "recordDecisions=$(_ab_toml_val features.jev_compaction record_decisions)"; do
    _jc_project "$kv"
  done
  # ADR-2094: repoint the plugin at the local façade and tell it, explicitly,
  # that the backend is local — the taint fence keys off THIS boolean, never
  # off the URL (ADR-2094 §5).
  if [ -n "$_SSO_PLUGIN_CONFIG" ]; then
    while IFS= read -r kv; do
      [ -n "$kv" ] && _jc_project "$kv"
    done <<SSOCFG
$_SSO_PLUGIN_CONFIG
SSOCFG
  fi
  # The manifest's userConfig and the binary are part of "current": claude plugin
  # install is the only way options reach the plugin, so a changed
  # [features.jev_compaction] value with unchanged plugin code must still
  # reinstall (2026-09-26: six new keys never landed because the code digest
  # alone matched).
  _JC_CFG_STAMP=/home/devuser/.claude/plugins/.factrail-config.sha
  _JC_CFG_WANT="$( { printf '%s' "$_JC_ARGS"; sha256sum "$_JC_BIN" 2>/dev/null; } | sha256sum | cut -c1-16)"
  # A first boot has no stamp: treat it as stale, not a fatal set -e error.
  _JC_CFG_HAVE="$(cat "$_JC_CFG_STAMP" 2>/dev/null || true)"
  if [ -d "$_JC_CACHE" ] && [ "$_JC_BAKED" = "$_JC_HAVE" ] && [ "$_JC_CFG_WANT" = "$_JC_CFG_HAVE" ]; then
    run_as_devuser env HOME=/home/devuser timeout 60 claude plugin enable factrail@agentbox >/dev/null 2>&1 || true
    echo "  [factrail] plugin $_JC_VER already installed and current (code ${_JC_BAKED}, config ${_JC_CFG_WANT})"
  else
    [ -d "$_JC_CACHE" ] && run_as_devuser env HOME=/home/devuser timeout 60 claude plugin uninstall factrail@agentbox >/dev/null 2>&1 || true
    # _JC_ARGS is a deliberate word list of --config KEY=VALUE pairs, so it must
    # stay unquoted (a directive takes key=value pairs only, SC1125).
    # shellcheck disable=SC2086
    if run_as_devuser env HOME=/home/devuser timeout 120 claude plugin install factrail@agentbox $_JC_ARGS >/dev/null 2>&1; then
      echo "  [factrail] installed plugin $_JC_VER (${_JC_BAKED}) with manifest userConfig (${_JC_CFG_WANT})"
      printf '%s' "$_JC_CFG_WANT" > "$_JC_CFG_STAMP" 2>/dev/null && chown 1000:1000 "$_JC_CFG_STAMP" 2>/dev/null || true
    else
      echo "  [factrail] plugin install FAILED — compaction stays built-in (check: claude plugin install factrail@agentbox)"
    fi
  fi
elif command -v claude >/dev/null 2>&1 && [ -d /home/devuser/.claude/plugins ]; then
  if [ "$_JC_ON" = "1" ]; then
    echo "  [factrail] enabled but not baked ($_JC_PLUGIN or $_JC_BIN missing) — rebuild the image; compaction stays built-in"
  fi
  if grep -q '"factrail@agentbox"' /home/devuser/.claude/plugins/installed_plugins.json 2>/dev/null; then
    run_as_devuser env HOME=/home/devuser timeout 60 claude plugin uninstall factrail@agentbox >/dev/null 2>&1 \
      && echo "  [factrail] uninstalled plugin (gate off)"
  fi
  # The marketplace also serves ruflo-console and jev-checkpoints: it goes only
  # when neither gate is on and jev-checkpoints is not still installed (its own
  # block below uninstalls it first, then drops the marketplace).
  if [ "$_RC_ON" != "1" ] && [ "$_JK_ON" != "1" ] \
     && ! grep -q '"jev-checkpoints@agentbox"' /home/devuser/.claude/plugins/installed_plugins.json 2>/dev/null \
     && grep -q '"agentbox"' /home/devuser/.claude/plugins/known_marketplaces.json 2>/dev/null; then
    run_as_devuser env HOME=/home/devuser timeout 60 claude plugin marketplace remove agentbox >/dev/null 2>&1 \
      && echo "  [factrail] removed agentbox marketplace (gate off)"
  fi
fi

# ── ADR-2135: Jev checkpoints — install/uninstall jev-checkpoints@agentbox ──
# [features.jev_checkpoints].enabled = true ⇒ in the root session: the baked
# directory marketplace `agentbox` registered (CLAUDE_CODE_ENABLE_FUNCTION_HOOKS
# is set by the factrail block above while any sharing gate is on) and
# jev-checkpoints@agentbox installed with the manifest's values as userConfig,
# camelCased (done_threshold → doneThreshold). The plugin is baked from this repo
# (flake.nix drops it from the image while the gate is off), so there is no
# binary to track: the cache under ~/.claude/plugins/cache/agentbox/ outlives
# rebuilds, so it is compared to the baked tree by content and reinstalled on any
# difference, and the projected --config words are stamped so a changed manifest
# value reinstalls too. Off ⇒ uninstall, drop the stamp, and drop the marketplace
# only when factrail and ruflo-console are off as well: byte-identical-when-off
# (ADR-2020). The key is NOT projected: the plugin reads TYPESAFE_API_KEY from
# the environment, exactly as factrail does. Only stable /opt paths are used.
# Fail-open throughout: nothing here may stop the boot.
_JK_PLUGIN="$_JC_MARKET/jev-checkpoints"
_JK_STAMP=/home/devuser/.claude/plugins/.jev-checkpoints-config.sha
if [ "$_JK_ON" = "1" ] && [ -d "$_JK_PLUGIN" ] && command -v claude >/dev/null 2>&1; then
  if [ -z "$_SSO_PLUGIN_CONFIG" ]; then
    [ -n "${TYPESAFE_API_KEY:-}" ] || echo "  [jev-checkpoints] enabled but TYPESAFE_API_KEY is unset — the done and plan checkpoints stay silent; the local repeat check still runs"
  fi
  _JK_VER="$(node -e "process.stdout.write(require('$_JK_PLUGIN/.claude-plugin/plugin.json').version)" 2>/dev/null || echo 0.0.0)"
  _JK_CACHE="/home/devuser/.claude/plugins/cache/agentbox/jev-checkpoints/$_JK_VER"
  _jk_digest() { ( cd "$1" 2>/dev/null && find hooks .claude-plugin types -type f 2>/dev/null | LC_ALL=C sort | xargs sha256sum 2>/dev/null | sha256sum | cut -c1-16 ); true; }
  _JK_BAKED="$(_jk_digest "$_JK_PLUGIN")"; _JK_HAVE="$(_jk_digest "$_JK_CACHE")"
  run_as_devuser env HOME=/home/devuser timeout 60 claude plugin marketplace add "$_JC_MARKET" >/dev/null 2>&1 \
    || echo "  [jev-checkpoints] marketplace add failed (continuing; a stale registration may remain)"
  # Only keys the baked plugin declares are projected (an unknown --config key
  # fails the whole install); an empty manifest value keeps the plugin default.
  _JK_DECLARED="$(node -e "process.stdout.write(Object.keys(require('$_JK_PLUGIN/.claude-plugin/plugin.json').userConfig || {}).join(' '))" 2>/dev/null || true)"
  _JK_ARGS=""
  _jk_project() { # _jk_project KEY=VALUE
    local key="${1%%=*}"
    case "$1" in *=) return 0 ;; esac
    case " $_JK_DECLARED " in
      *" $key "*) _JK_ARGS="$_JK_ARGS --config $1" ;;
      *) echo "  [jev-checkpoints] plugin declares no userConfig key '$key' — not projecting it" ;;
    esac
  }
  # ADR-2094 §5: backendLocal is an explicit boolean and is NEVER inferred from
  # an api URL. It is true only when the sovereign façade is on AND the plugin is
  # actually pointed at it (no explicit manifest api); a manifest api without the
  # façade, or beside it, leaves it false so the email fence stays on. The façade
  # endpoint and model come from the same resolved config factrail uses.
  _JK_API="$(_ab_toml_val features.jev_checkpoints api)"
  _JK_MODEL="$(_ab_toml_val features.jev_checkpoints model)"
  _JK_LOCAL=false
  if [ -n "$_SSO_PLUGIN_CONFIG" ] && [ -z "$_JK_API" ]; then
    _JK_API="$(printf '%s\n' "$_SSO_PLUGIN_CONFIG" | sed -n 's/^baseUrl=//p' | head -n1)"
    _JK_SSO_MODEL="$(printf '%s\n' "$_SSO_PLUGIN_CONFIG" | sed -n 's/^model=//p' | head -n1)"
    [ -z "$_JK_SSO_MODEL" ] || _JK_MODEL="$_JK_SSO_MODEL"
    if printf '%s\n' "$_SSO_PLUGIN_CONFIG" | grep -qx 'backendLocal=true'; then _JK_LOCAL=true; fi
  fi
  # One fence definition for both Jev plugins: the taint lists are factrail's.
  for kv in "api=$_JK_API" \
            "backendLocal=$_JK_LOCAL" \
            "taintTools=$(_ab_toml_val features.jev_compaction taint_tools)" \
            "taintSkills=$(_ab_toml_val features.jev_compaction taint_skills)" \
            "model=$_JK_MODEL" \
            "timeoutMs=$(_ab_toml_val features.jev_checkpoints timeout_ms)" \
            "doneCheck=$(_ab_toml_val features.jev_checkpoints done_check)" \
            "doneThreshold=$(_ab_toml_val features.jev_checkpoints done_threshold)" \
            "claimCheck=$(_ab_toml_val features.jev_checkpoints claim_check)" \
            "claimThreshold=$(_ab_toml_val features.jev_checkpoints claim_threshold)" \
            "repeatCheck=$(_ab_toml_val features.jev_checkpoints repeat_check)" \
            "repeatCount=$(_ab_toml_val features.jev_checkpoints repeat_count)" \
            "planCheck=$(_ab_toml_val features.jev_checkpoints plan_check)" \
            "planThreshold=$(_ab_toml_val features.jev_checkpoints plan_threshold)" \
            "minChars=$(_ab_toml_val features.jev_checkpoints min_chars)" \
            "spawnMode=$(_ab_toml_val features.jev_checkpoints spawn_mode)" \
            "spawnMinConfidence=$(_ab_toml_val features.jev_checkpoints spawn_min_confidence)" \
            "shadowLog=$(_ab_toml_val features.jev_checkpoints shadow_log)" \
            "usdPerMTokIn=$(_ab_toml_val features.jev_checkpoints usd_per_mtok_in)"; do
    _jk_project "$kv"
  done
  _JK_CFG_WANT="$(printf '%s' "$_JK_ARGS" | sha256sum | cut -c1-16)"
  _JK_CFG_HAVE="$(cat "$_JK_STAMP" 2>/dev/null || true)"
  if [ -d "$_JK_CACHE" ] && [ "$_JK_BAKED" = "$_JK_HAVE" ] && [ "$_JK_CFG_WANT" = "$_JK_CFG_HAVE" ]; then
    run_as_devuser env HOME=/home/devuser timeout 60 claude plugin enable jev-checkpoints@agentbox >/dev/null 2>&1 || true
    echo "  [jev-checkpoints] plugin $_JK_VER already installed and current (code ${_JK_BAKED}, config ${_JK_CFG_WANT})"
  else
    [ -d "$_JK_CACHE" ] && run_as_devuser env HOME=/home/devuser timeout 60 claude plugin uninstall jev-checkpoints@agentbox >/dev/null 2>&1 || true
    # _JK_ARGS is a deliberate word list of --config KEY=VALUE pairs (unquoted).
    # shellcheck disable=SC2086
    if run_as_devuser env HOME=/home/devuser timeout 120 claude plugin install jev-checkpoints@agentbox $_JK_ARGS >/dev/null 2>&1; then
      echo "  [jev-checkpoints] installed plugin $_JK_VER (${_JK_BAKED}) with manifest userConfig (${_JK_CFG_WANT})"
      printf '%s' "$_JK_CFG_WANT" > "$_JK_STAMP" 2>/dev/null && chown 1000:1000 "$_JK_STAMP" 2>/dev/null || true
    else
      echo "  [jev-checkpoints] plugin install FAILED — no timing checkpoints (check: claude plugin install jev-checkpoints@agentbox)"
    fi
  fi
elif command -v claude >/dev/null 2>&1 && [ -d /home/devuser/.claude/plugins ]; then
  if [ "$_JK_ON" = "1" ]; then
    echo "  [jev-checkpoints] enabled but not baked ($_JK_PLUGIN missing) — rebuild the image; no timing checkpoints"
  fi
  # Gate on but not baked (an older image): leave whatever is installed alone.
  if [ "$_JK_ON" != "1" ]; then
    if grep -q '"jev-checkpoints@agentbox"' /home/devuser/.claude/plugins/installed_plugins.json 2>/dev/null; then
      run_as_devuser env HOME=/home/devuser timeout 60 claude plugin uninstall jev-checkpoints@agentbox >/dev/null 2>&1 \
        && echo "  [jev-checkpoints] uninstalled plugin (gate off)" || true
    fi
    rm -f "$_JK_STAMP" 2>/dev/null || true
  fi
  if [ "$_JC_ON" != "1" ] && [ "$_RC_ON" != "1" ] && [ "$_JK_ON" != "1" ] \
     && grep -q '"agentbox"' /home/devuser/.claude/plugins/known_marketplaces.json 2>/dev/null; then
    run_as_devuser env HOME=/home/devuser timeout 60 claude plugin marketplace remove agentbox >/dev/null 2>&1 \
      && echo "  [jev-checkpoints] removed agentbox marketplace (no plugin gate on)" || true
  fi
fi

# ── [toolchains].ruflo_console: ruflo-console + ruflo-mods + ruflo-swarm ──────
# Baked from the pinned ruflo v3.51.1 tag (flake input rufloConsole) into the
# `agentbox` marketplace beside factrail. Gate on: the marketplace is
# registered, and scripts/ruflo-console-project.mjs registers the three plugins
# at their stable /opt paths in installed_plugins.json (the codex-plugin-cc
# pattern: no cache copy, so a rebuild is never served a stale plugin), enables
# them in settings.json and sets userConfig cli=ruflo (the baked bin on PATH;
# upstream's npx-offline default fails without a warm npm cache).
# CLAUDE_CODE_ENABLE_FUNCTION_HOOKS is set by the block above. Self-healing: a
# wrong installPath, version or cli is rewritten every boot. Gate off: the three
# ids are removed and nothing else changes. Fail-open throughout.
_RC_MARKET="/opt/agentbox/config/claude-plugins"
if command -v node >/dev/null 2>&1 && [ -d /home/devuser/.claude ]; then
  if [ "$_RC_ON" = "1" ] && [ -d "$_RC_MARKET/ruflo-console" ] && command -v claude >/dev/null 2>&1; then
    run_as_devuser env HOME=/home/devuser timeout 60 claude plugin marketplace add "$_RC_MARKET" >/dev/null 2>&1 \
      || echo "  [ruflo-console] marketplace add failed (continuing; a stale registration may remain)"
    command -v ruflo >/dev/null 2>&1 \
      || echo "  [ruflo-console] the ruflo bin is not on PATH — console probes will read n/a until the image is rebuilt with the gate on"
  fi
  run_as_devuser env HOME=/home/devuser node /opt/agentbox/scripts/ruflo-console-project.mjs \
    --on "$_RC_ON" --settings "$_CLAUDE_SETTINGS" \
    --installed /home/devuser/.claude/plugins/installed_plugins.json \
    --market "$_RC_MARKET" || true
fi
unset _RC_MARKET

# ── MCP registry projection (MCP-1 / MCP-2): project .mcp.json FROM skills/mcp.json ──
# audit-2026-07-15 MCP-1: skills/mcp.json (the 28-server registry) had NO runtime
# consumer — ~19 gated servers registered nowhere the harness reads. This makes the
# registry the SOURCE and the entrypoint its PROJECTOR (same shape as
# registered-skills.txt + reconcile-skills.sh for skills). It ONLY touches servers
# the registry marks x-agentbox-managed-by="projector"; the bespoke blocks above
# (claude-flow, browser-gpu, perplexity, agentic-qe, ontology/colloquy/harness,
# email-gateway, ruvnet-brain) are left byte-identical for their gates. MCP-2:
# codebase-memory is projected here (binary present + ENABLE_CODEBASE_MEMORY on).
# Reconcile-not-append: a managed server whose gate/requires now fail is removed
# (closes the add-only rot of MCP-6 for the projected set). Runs AFTER the bespoke
# blocks so it sees the full target. Fail-open. Next-rebuild payload (baked to
# /opt/agentbox/scripts). Perms: writeFileSync preserves the existing mode (600).
_MCP_PROJECTOR="/opt/agentbox/scripts/project-mcp-servers.mjs"
_MCP_REGISTRY="${SKILLS_TREE:-/opt/agentbox/skills}/mcp.json"
# 2026-11-12: API keys alone do not select Antigravity's API provider. Project
# both writable homes after mount creation; never persist the credential itself.
# ADR-2214: auth_mode="oauth" clears that projection instead, and the mode is
# exported for the consultant's .mcp.json env (expanded by the projector below).
if { [ "${ENABLE_ANTIGRAVITY_CLI:-false}" = true ] || [ "${ENABLE_ANTIGRAVITY_CLI:-0}" = 1 ]; } && command -v agentbox-manifest >/dev/null 2>&1; then
  _AGY_AUTH_MODE="$(agentbox-manifest toml-string --manifest "${AGENTBOX_CONFIG:-/etc/agentbox.toml}" \
    --path providers.gemini.auth_mode 2>/dev/null || true)"
  [ -z "${AGENTBOX_ANTIGRAVITY_AUTH_MODE:-}" ] && export AGENTBOX_ANTIGRAVITY_AUTH_MODE="${_AGY_AUTH_MODE:-api_key}"
  node /opt/agentbox/scripts/provision-antigravity.cjs "$_AGY_AUTH_MODE" \
    /home/devuser /home/devuser/.antigravity || true
  chown 1000:1000 /home/devuser/.gemini/antigravity-cli{,/settings.json} \
    /home/devuser/.antigravity/.gemini{,/antigravity-cli,/antigravity-cli/settings.json} 2>/dev/null || true
fi
# Explicit environment selection wins; otherwise project the manifest's model.
# Missing/invalid values stay empty so the registry's default applies.
if [ -z "${AGENTBOX_ANTIGRAVITY_MODEL:-}" ] && command -v agentbox-manifest >/dev/null 2>&1; then
  export AGENTBOX_ANTIGRAVITY_MODEL="$(agentbox-manifest toml-string \
    --manifest "${AGENTBOX_CONFIG:-/etc/agentbox.toml}" \
    --path consultants.antigravity.model 2>/dev/null || true)"
fi
if [ -z "${AGENTBOX_CODEX_MODEL:-}" ] && command -v agentbox-manifest >/dev/null 2>&1; then
  export AGENTBOX_CODEX_MODEL="$(agentbox-manifest toml-string \
    --manifest "${AGENTBOX_CONFIG:-/etc/agentbox.toml}" \
    --path consultants.codex.model 2>/dev/null || true)"
fi
if [ -f "$_MCP_PROJECTOR" ] && [ -f "$_MCP_REGISTRY" ] && [ -f "$_MCP_JSON" ] && command -v node >/dev/null 2>&1; then
  # Master consultant gate ([consultants].enabled) — no ENABLE_ var is exported for
  # it, so derive it from the manifest here (best-effort; default off). Per-provider
  # bin/key requires in the registry then gate each consultant individually.
  _CONSULTANTS_ON=0
  if [ -f "${AGENTBOX_CONFIG:-}" ] && command -v agentbox-manifest >/dev/null 2>&1; then
    _CONSULTANTS_ON=$(agentbox-manifest toml-bool \
      --manifest "$AGENTBOX_CONFIG" --path consultants.enabled 2>/dev/null || echo 0)
  fi
  AGENTBOX_CONSULTANTS_ENABLED="$_CONSULTANTS_ON" \
  MCP_REGISTRY="$_MCP_REGISTRY" MCP_JSON="$_MCP_JSON" \
  SKILLS_TREE="${SKILLS_TREE:-/opt/agentbox/skills}" WORKSPACE="$WORKSPACE" \
    node "$_MCP_PROJECTOR" 2>&1 | sed 's/^/  [mcp] /' || true
  chown 1000:1000 "$_MCP_JSON" 2>/dev/null || true
fi

# ── Shared MCP hub projection (ADR-2034 §2) ──
# Runs LAST in the .mcp.json sequence, after every bespoke block and the
# registry projector, so it sees the final stdio definitions. For each name in
# AGENTBOX_MCP_HUB_SERVERS (manifest [resources.mcp_hub].servers) it lifts the
# stdio definition into $WORKSPACE/.mcp-hub-servers.json (0600, durable across
# boots on which a grep-guarded block above does not rewrite the entry),
# replaces the .mcp.json entry with {type: http, url: <hub>/<name>/mcp} and
# writes /run/agentbox/mcp-hub.json for [program:agentbox-mcp-hub]. With the
# gate off the same command restores the stdio entries. Fail-open.
_MCP_HUB_STATE="${WORKSPACE}/.mcp-hub-servers.json"
_MCP_HUB_CONFIG="/run/agentbox/mcp-hub.json"
if [ -f "$_MCP_JSON" ] && command -v agentbox-manifest >/dev/null 2>&1; then
  if [ "${AGENTBOX_MCP_HUB:-true}" != "false" ]; then
    agentbox-manifest mcp-hub-project --file "$_MCP_JSON" --state "$_MCP_HUB_STATE" \
      --out "$_MCP_HUB_CONFIG" --hub-url "${AGENTBOX_MCP_HUB_URL:-http://127.0.0.1:9720}" \
      --bind "${AGENTBOX_MCP_HUB_BIND:-127.0.0.1:9720}" \
      --servers "${AGENTBOX_MCP_HUB_SERVERS:-}" 2>&1 | sed 's/^/  /' || true
  else
    agentbox-manifest mcp-hub-project --file "$_MCP_JSON" --state "$_MCP_HUB_STATE" \
      --out "$_MCP_HUB_CONFIG" --hub-url "${AGENTBOX_MCP_HUB_URL:-http://127.0.0.1:9720}" \
      --disable 2>&1 | sed 's/^/  /' || true
  fi
  chown 1000:1000 "$_MCP_JSON" "$_MCP_HUB_STATE" "$_MCP_HUB_CONFIG" 2>/dev/null || true
  chmod 600 "$_MCP_JSON" "$_MCP_HUB_STATE" "$_MCP_HUB_CONFIG" 2>/dev/null || true
  # [program:agentbox-mcp-hub] starts at priority 205, long before this block
  # runs; the binary now waits for the file, but a config REWRITE only takes
  # effect on restart, and a hub that exhausted its start retries (the
  # 2026-09-05 rebuild parked it FATAL) needs a start. Best-effort: the gate
  # may be off (no program) or supervisor absent (host-side runs).
  if command -v supervisorctl >/dev/null 2>&1; then
    _hub_state=$(supervisorctl status agentbox-mcp-hub 2>/dev/null | awk '{print $2}')
    case "$_hub_state" in
      RUNNING)
        supervisorctl restart agentbox-mcp-hub >/dev/null 2>&1 \
          && echo "  [mcp-hub] restarted agentbox-mcp-hub on new config" || true ;;
      FATAL|EXITED|STOPPED|BACKOFF)
        supervisorctl start agentbox-mcp-hub >/dev/null 2>&1 \
          && echo "  [mcp-hub] started agentbox-mcp-hub (was $_hub_state)" || true ;;
    esac
  fi
fi

# ── RuVector memory is always on: mirror claude-flow to user scope ──
# .mcp.json is only found by walking up from the cwd, so a session started
# outside $WORKSPACE (e.g. in $HOME) had no memory tools. The user-level
# ~/.claude/.claude.json loads from every cwd. Runs after the hub projection so
# it copies the FINAL entry (gate env included); idempotent, fail-open.
if [ -f "$_MCP_JSON" ] && command -v agentbox-manifest >/dev/null 2>&1; then
  agentbox-manifest mcp-mirror-server --from "$_MCP_JSON" --to "/home/devuser/.claude/.claude.json" \
    --name claude-flow 2>&1 | sed 's/^/  /' || true
  chown 1000:1000 /home/devuser/.claude/.claude.json 2>/dev/null || true
fi

# ── Xinference embedding sidecar: wait for readiness + ensure model loaded ──
# xinference does NOT persist launched models across its own restarts, so this
# boot-time launch is the only thing that loads ${EMBEDDING_MODEL}. The
# ruvector-mcp.cjs server lazily re-probes xinference (throttled, 60s) and
# recovers mid-session, but only if the model is actually loaded — keep this
# gate even though the bridge no longer hard-fails on a missed startup probe.
: "${XINFERENCE_ENDPOINT:=http://xinference:9997}"
: "${EMBEDDING_MODEL:=bge-small-en-v1.5}"
# Reachability wait (was 30s — too short on a cold start where xinference itself
# is still booting / pulling the model image). 120s covers a cold container.
: "${XINFERENCE_WAIT_SECS:=120}"
# Embedding-serving poll: after the model is *launched* it loads asynchronously,
# so /v1/models can list it while /v1/embeddings still 503s. Stores landing in
# that window got NULL pgvector embeddings (invisible to HNSW search). We now
# poll the actual embeddings endpoint until it returns a vector before declaring
# readiness, closing that cold-start glitch.
: "${XINFERENCE_EMBED_WAIT_SECS:=150}"

_xinference_ok=false
echo "  [xinference] Waiting for ${XINFERENCE_ENDPOINT} (up to ${XINFERENCE_WAIT_SECS}s)..."
_xwait=0
while [ "$_xwait" -lt "$XINFERENCE_WAIT_SECS" ]; do
  if curl -fsS --max-time 3 "${XINFERENCE_ENDPOINT}/v1/models" >/dev/null 2>&1; then
    _xinference_ok=true
    break
  fi
  sleep 2
  _xwait=$((_xwait + 2))
done

if [ "$_xinference_ok" = "true" ]; then
  echo "  [xinference] Reachable — checking for model ${EMBEDDING_MODEL}..."
  _models_json=$(curl -fsS --max-time 5 "${XINFERENCE_ENDPOINT}/v1/models" 2>/dev/null || echo '{}')
  if echo "$_models_json" | grep -q "\"${EMBEDDING_MODEL}\""; then
    echo "  [xinference] Model ${EMBEDDING_MODEL} already loaded"
  else
    echo "  [xinference] Model ${EMBEDDING_MODEL} not loaded — launching..."
    _launch_resp=$(curl -fsS --max-time 60 -X POST \
      "${XINFERENCE_ENDPOINT}/v1/models" \
      -H 'Content-Type: application/json' \
      -d "{\"model_name\":\"${EMBEDDING_MODEL}\",\"model_type\":\"embedding\"}" 2>&1) || true
    if echo "$_launch_resp" | grep -q "\"model_uid\""; then
      echo "  [xinference] Model launched successfully"
    else
      echo "  [xinference] WARN: model launch response: $_launch_resp"
    fi
  fi
  # Verify embeddings actually work end-to-end — POLL until the model is
  # serving (async load after launch), not just a single probe. This is the
  # gate that prevents emb=NULL stores during the cold-start window.
  echo "  [xinference] Polling embeddings endpoint (up to ${XINFERENCE_EMBED_WAIT_SECS}s for async model load)..."
  export XINFERENCE_READY=false
  _ewait=0
  while [ "$_ewait" -lt "$XINFERENCE_EMBED_WAIT_SECS" ]; do
    _emb_test=$(curl -fsS --max-time 10 -X POST \
      "${XINFERENCE_ENDPOINT}/v1/embeddings" \
      -H 'Content-Type: application/json' \
      -d "{\"model\":\"${EMBEDDING_MODEL}\",\"input\":\"startup probe\"}" 2>/dev/null || echo '{}')
    if echo "$_emb_test" | grep -q '"embedding"'; then
      _emb_dim=$(echo "$_emb_test" | agentbox-manifest embedding-dim 2>/dev/null || echo "?")
      echo "  [xinference] Embedding verified after ${_ewait}s (model=${EMBEDDING_MODEL}, dim=${_emb_dim})"
      export XINFERENCE_READY=true
      break
    fi
    sleep 5
    _ewait=$((_ewait + 5))
  done
  if [ "$XINFERENCE_READY" != "true" ]; then
    echo "  [xinference] WARN: embeddings not serving after ${XINFERENCE_EMBED_WAIT_SECS}s — ruvector-mcp will fall back to ILIKE and re-probe (60s) mid-session"
  fi
else
  echo "  [xinference] WARN: not reachable after ${XINFERENCE_WAIT_SECS}s — semantic search will be degraded"
  export XINFERENCE_READY=false
fi

# ── RuvNet Brain corpus ingest: reconcile against the latest upstream release ──
# Backgrounded playbook (scripts/ruvnet-brain-ingest.mjs). Every boot — i.e.
# after every build — it compares the upstream GitHub release tag against the
# manifest row in the DB: matching tag + non-empty corpus is a fast no-op;
# otherwise it downloads the passages, embeds NEW/changed chunks via
# Xinference (content-addressed keys), prunes vanished ones, and stamps the
# manifest. Runs detached so a 512 MB download + ~90k-chunk embed job never
# blocks boot. The script does its own xinference readiness poll (180s), so
# even a slow embedder cold-start is tolerated.
_RB_INGEST="/opt/agentbox/scripts/ruvnet-brain-ingest.mjs"
if [ "${ENABLE_RUVNET_BRAIN:-false}" = "true" ] \
   && [ "${RUVNET_BRAIN_AUTO_INGEST:-true}" = "true" ] \
   && [ -f "$_RB_INGEST" ] && command -v node >/dev/null 2>&1; then
  # Transient staging on the persistent workspace volume. The general cache
  # root is a bounded tmpfs and cannot safely hold the zip plus extraction.
  _RB_STAGING="${RUVNET_BRAIN_STAGING:-$WORKSPACE/.tmp/ruvnet-brain-staging}"
  mkdir -p "$_RB_STAGING"
  chown -R 1000:1000 "$_RB_STAGING"
  (
    run_as_devuser env \
      RUVNET_BRAIN_STAGING="$_RB_STAGING" \
      RUVECTOR_PG_HOST="$RUVECTOR_PG_HOST" RUVECTOR_PG_PORT="$RUVECTOR_PG_PORT" \
      RUVECTOR_PG_DATABASE="$RUVECTOR_PG_DATABASE" RUVECTOR_PG_USER="$RUVECTOR_PG_USER" \
      RUVECTOR_PG_PASSWORD_FILE="$RUVECTOR_PG_PASSWORD_FILE" \
      node "$_RB_INGEST"
  ) >> /var/log/ruvnet-brain-ingest.log 2>&1 &
  echo "  [ruvnet-brain] corpus reconciliation launched (log: /var/log/ruvnet-brain-ingest.log)"
fi

# ── Codex CLI MCP wiring: write ruvector-mcp into ~/.codex/config.toml ──
# Codex CLI reads MCP servers from [mcp_servers.<name>] tables in config.toml.
# Register the exact same server executable used by Claude, under a Codex-native
# name. This guarantees identical read/write schemas, embedding model, namespace
# semantics, metadata gates, and external ruvector-postgres rows.
_CODEX_CONFIG="$CODEX_HOME/config.toml"
if [ "${ENABLE_CODEX:-false}" = "true" ] && [ -f "$_RUVECTOR_MCP" ]; then
  mkdir -p "$CODEX_HOME" 2>/dev/null || true
  if [ ! -f "$_CODEX_CONFIG" ] || ! grep -q '^\[mcp_servers\.agentbox-memory\]$' "$_CODEX_CONFIG" 2>/dev/null; then
    # Seed config.toml with project trust + MCP servers if it doesn't exist yet.
    # If it exists but lacks mcp_servers, append the MCP block.
    if [ ! -f "$_CODEX_CONFIG" ]; then
      cat > "$_CODEX_CONFIG" <<CODEXCFG
[projects."/home/devuser/workspace"]
trust_level = "trusted"

[projects."/home/devuser/workspace/project"]
trust_level = "trusted"

CODEXCFG
    fi
    cat >> "$_CODEX_CONFIG" <<CODEXMCP
[mcp_servers.agentbox-memory]
command = "node"
args = ["$_RUVECTOR_MCP"]
startup_timeout_sec = 15
required = true

[mcp_servers.agentbox-memory.env]
RUVECTOR_PG_HOST = "$RUVECTOR_PG_HOST"
RUVECTOR_PG_PORT = "$RUVECTOR_PG_PORT"
RUVECTOR_PG_DATABASE = "$RUVECTOR_PG_DATABASE"
RUVECTOR_PG_USER = "$RUVECTOR_PG_USER"
RUVECTOR_PG_PASSWORD_FILE = "$RUVECTOR_PG_PASSWORD_FILE"
NODE_PATH = "$_PG_NODE_PATH"
XINFERENCE_ENDPOINT = "$XINFERENCE_ENDPOINT"
EMBEDDING_MODEL = "$EMBEDDING_MODEL"
CODEXMCP
    chown 1000:1000 "$_CODEX_CONFIG" 2>/dev/null || true
    echo "  [mcp] Wrote Codex MCP config → $_CODEX_CONFIG (agentbox-memory → ruvector-mcp.cjs)"
  fi
  # Global AGENTS.md: tells the Codex LLM about the available MCP tools
  _CODEX_AGENTS="$CODEX_HOME/AGENTS.md"
  cat > "$_CODEX_AGENTS" <<'AGENTSEOF'
# Agentbox Global Instructions

## RuVector shared memory (MCP)

`agentbox-memory` is the mandatory shared-memory MCP server. It runs the same
`ruvector-mcp.cjs` implementation as Claude Code and therefore reads and writes
the same external ruvector-postgres rows and schema. Use its MCP tools only;
never use raw SQL or the ruvector CLI because those bypass the 384-dimensional
bge-small-en-v1.5 embedding pipeline and make rows invisible to HNSW retrieval.

Before substantive work, call `memory_search` (or `memory_orient` when exposed).
After a verified result, call `memory_store`. Preserve the tool's exact schema:
`memory_store` requires string `key` and `value`, with optional `namespace` and
`ttl`; `memory_search` requires `query`, with optional `namespace`, `limit`, and
`source_type`. Standard namespaces include `patterns`, `project-state`, `tasks`,
and `default`. Never write to protected namespace `ruvnet-kb`.

`memory_search` returns compact results by default: at most 5 hits (`limit`),
only those scoring at least 0.55 (`min_score`; 0 keeps everything), each value
trimmed to a ~300-char snippet (`truncated: true`, `chars` = full length).
Namespace `"*"` searches every namespace except the protected reference corpora
(e.g. `ruvnet-kb`); name one explicitly to search it. To read a whole value,
call `memory_retrieve` with its `key` and `namespace`, or pass `full: true`.

Read memory in steps. A snippet is usually cut before the fact you want, so
`memory_retrieve` a promising hit and answer from the whole value, never from
the snippet. If the first results miss, search again in different words before
concluding the fact is not stored. Entries are dated and rarely revised: when
two disagree, the most recent is the current state. Measured on 80 questions
(ADR-2201): 19% correct from one search, 49% reading in steps.

## Skills

A curated subset of the agentbox skills estate is registered in `~/.codex/skills`
(manifest: `/opt/agentbox/skills/codex-registered-skills.txt`). Every other baked skill
is reachable on demand: read `/opt/agentbox/skills/SKILL-DIRECTORY.md` (categorised
inventory and decision tree) or `/opt/agentbox/skills/skill-router/references/routing-table.md`
(one row per skill, generated from each skill's own trigger description), then open
`/opt/agentbox/skills/<name>/SKILL.md`. Skills follow the agentskills.io layout
(`SKILL.md` + `references/` + `scripts/`). A line beginning "Claude Code only:" marks an
affordance this harness lacks; use the fallback that follows it.
AGENTSEOF
  # ADR-2111/2118: one source per tier. Codex reads AGENTS.md only from its git
  # root down to its cwd, and ~/workspace is not a repo, so the global and
  # workspace tiers would otherwise never reach it. Append both as projected
  # above from config/instructions/ (the global tier is tool-neutral, so it goes
  # whole). The floor (ADR-2144) goes first: Codex has no managed policy path,
  # so the managed file projected for Claude Code is appended here instead.
  # Fail-open; kept well under Codex's 32 KiB project-doc cap.
  _WS_AGENTS="${WORKSPACE:-/home/devuser/workspace}/AGENTS.md"
  _CLAUDE_GLOBAL="${CLAUDE_CONFIG_DIR:-/home/devuser/.claude}/CLAUDE.md"
  for _tier in "$_MANAGED_CLAUDE_MD" "$_CLAUDE_GLOBAL" "$_WS_AGENTS"; do
    if [ -f "$_tier" ] && [ "$(wc -c < "$_tier")" -lt 12000 ]; then
      { printf '\n'; cat "$_tier"; } >> "$_CODEX_AGENTS" 2>/dev/null || true
    fi
  done
  unset _tier
  unset _WS_AGENTS _CLAUDE_GLOBAL
  chown 1000:1000 "$_CODEX_AGENTS" 2>/dev/null || true
fi

# Direct AQE tools are available to Codex as well as Claude after the rebuild.
# Only the owned server entry is reconciled; other TOML settings remain intact.
if [ "${ENABLE_CODEX:-false}" = "true" ]; then
  _AQE_CODEX_ARGS=(--disabled)
  if [ "${ENABLE_AGENTIC_QE:-false}" = "true" ] && command -v aqe >/dev/null 2>&1; then
    _AQE_CODEX_ARGS=()
    _AQE_CODEX_PROVIDER=""
    if [ "$(_ab_toml_bool model_routing enabled)" = "1" ]; then
      _AQE_CODEX_PROVIDER="$(_ab_toml_val model_routing aqe_llm_provider)"
    fi
    _AQE_CODEX_ARGS=(--provider "$_AQE_CODEX_PROVIDER")
  fi
  agentbox-manifest mcp-reconcile-aqe --codex --file "$_CODEX_CONFIG" "${_AQE_CODEX_ARGS[@]}" \
    2>/dev/null && echo "  [mcp] Reconciled Codex direct AQE registration" || true
  chown 1000:1000 "$_CODEX_CONFIG" 2>/dev/null || true
  chmod 600 "$_CODEX_CONFIG" 2>/dev/null || true
fi


if command -v ruflo >/dev/null 2>&1; then

  # --- Step 1: Clone/update ruflo plugins from GitHub (sparse checkout) ---
  # GIT_SAFE: home dir may be read-only (Nix hardened rootfs); pass safe.directory
  # via -c to avoid needing to write to ~/.gitconfig.
  _GIT_SAFE="-c safe.directory=$_RUFLO_PLUGINS_CACHE"
  if [ -d "$_RUFLO_PLUGINS_CACHE/.git" ]; then
    echo "  [plugin] Updating ruflo plugins cache..."
    git $_GIT_SAFE -C "$_RUFLO_PLUGINS_CACHE" pull --ff-only --depth 1 2>/dev/null || true
  else
    echo "  [plugin] Cloning ruflo plugins (sparse, depth 1)..."
    git clone --depth 1 --filter=blob:none --sparse \
      "$_RUFLO_PLUGINS_REPO" "$_RUFLO_PLUGINS_CACHE" 2>/dev/null || true
    git $_GIT_SAFE -C "$_RUFLO_PLUGINS_CACHE" sparse-checkout set plugins 2>/dev/null || true
  fi
  chown -R 1000:1000 "$_RUFLO_PLUGINS_CACHE" 2>/dev/null || true

  # --- Step 2: Install declared plugins from agentbox.toml ---
  # Reads [[plugins.packages]] blocks. Fields: name, enabled, source (optional).
  # source = "ruflo-git" (default): symlink from cache into plugin dir.
  # source = "registry": install via `ruflo plugins install -n`.
  #
  # Q27: parse the manifest properly instead of a hand-rolled case/sed loop.
  # The pre-Q27 implementation interpolated $_plugin_name directly into a
  # `su -c '...'` shell command — a latent shell-injection vector if a plugin
  # name ever contained a single quote. `plugin-list` emits `name<TAB>source`
  # for enabled entries only, and rejects any name that could break out of the
  # shell quoting downstream, which is what collapses that vector.
  if [ -f "$AGENTBOX_CONFIG" ] && command -v agentbox-manifest >/dev/null 2>&1; then
    _PLUGIN_LIST=$(agentbox-manifest plugin-list --manifest "$AGENTBOX_CONFIG")
    while IFS=$'\t' read -r _plugin_name _plugin_source; do
      [ -z "$_plugin_name" ] && continue
      if [ "$_plugin_source" = "registry" ]; then
        _registry_pkg="$_PLUGIN_DIR/node_modules/$_plugin_name/package.json"
        # Ruflo 3.x currently records registry installs relative to its working
        # directory even when CLAUDE_FLOW_PLUGIN_DIR points at the canonical
        # home directory. Preserve that upstream state and recognise it on the
        # next boot; otherwise an already-installed plugin costs a 120-second
        # network invocation and is then misreported as a failed install.
        _registry_workspace_pkg="$WORKSPACE/.claude-flow/plugins/node_modules/$_plugin_name/package.json"
        if [ ! -f "$_registry_pkg" ] && [ -f "$_registry_workspace_pkg" ]; then
          _registry_pkg="$_registry_workspace_pkg"
        fi
        if [ -f "$_registry_pkg" ]; then
          _registry_version=$(node -p "require(process.argv[1]).version" "$_registry_pkg" 2>/dev/null || echo unknown)
          echo "  [plugin] $_plugin_name already installed ($_registry_version)"
          continue
        fi
        echo "  [plugin] Installing $_plugin_name from IPFS registry..."
        # Exec'd argv, never a shell string: no interpolation surface.
        if ! run_as_devuser env \
          NPM_CONFIG_CACHE="$WORKSPACE/.cache/ruflo-npm" \
          NPM_CONFIG_IGNORE_SCRIPTS=true \
          timeout 120s ruflo plugins install -n "$_plugin_name" \
          2>&1 | tail -3; then
          echo "  [plugin] WARN: registry install failed or timed out: $_plugin_name"
        fi
      else
        _src="$_RUFLO_PLUGINS_CACHE/plugins/$_plugin_name"
        _dst="$_PLUGIN_DIR/$_plugin_name"
        if [ -d "$_src" ]; then
          if [ ! -e "$_dst" ]; then
            ln -sf "$_src" "$_dst"
            echo "  [plugin] Linked $_plugin_name"
          else
            echo "  [plugin] $_plugin_name already present"
          fi
        else
          echo "  [plugin] WARN: $_plugin_name not found in ruflo cache"
        fi
      fi
    done <<EOF
$_PLUGIN_LIST
EOF
  fi

  # --- Step 2b: Bridge baked MetaHarness package into the plugin's local
  # resolution path (ADR-063/064). The ruflo-metaharness plugin resolves the
  # `metaharness` npm package by walking up node_modules from its scripts dir
  # (offline path (a) in _invoke.mjs findLocalPackageDir); without this link
  # it falls through to the networked cache-install path and degrades on this
  # offline container. The Nix closure ships the package at <store>/lib/metaharness.
  if command -v metaharness >/dev/null 2>&1 && [ -d "$_PLUGIN_DIR/ruflo-metaharness" ]; then
    _mh_pkg="$(dirname "$(dirname "$(readlink -f "$(command -v metaharness)")")")/lib/metaharness"
    if [ -f "$_mh_pkg/package.json" ]; then
      mkdir -p "$_PLUGIN_DIR/ruflo-metaharness/node_modules" 2>/dev/null || true
      ln -sfn "$_mh_pkg" "$_PLUGIN_DIR/ruflo-metaharness/node_modules/metaharness" 2>/dev/null || true
      echo "  [plugin] Bridged baked metaharness -> ruflo-metaharness/node_modules"
    fi
  fi

  # --- Step 3: Write installed.json manifest for MCP server ---
  _manifest="$_PLUGIN_DIR/installed.json"
  {
    printf '{"version":"1.0.0","lastUpdated":"%s","plugins":{' "$(date -Iseconds)"
    _first=1
    for _pdir in "$_PLUGIN_DIR"/*/; do
      [ -d "$_pdir" ] || continue
      _pjson="$_pdir/.claude-plugin/plugin.json"
      if [ -f "$_pjson" ]; then
        _pname="$(grep '"name"' "$_pjson" | head -1 | sed 's/.*: *"\(.*\)".*/\1/')"
        _pver="$(grep '"version"' "$_pjson" | head -1 | sed 's/.*: *"\(.*\)".*/\1/')"
        [ "$_first" = "1" ] && _first=0 || printf ','
        printf '"%s":{"name":"%s","version":"%s","enabled":true,"source":"ruflo-git","path":"%s"}' \
          "$_pname" "$_pname" "${_pver:-0.1.0}" "$_pdir"
      fi
    done
    printf '}}\n'
  } > "$_manifest"
  chown 1000:1000 "$_manifest" 2>/dev/null || true

  echo "[7/8] Plugin bootstrap complete"
else
  echo "[7/8] ruflo not in PATH — plugin bootstrap skipped"
fi

# ── Harness skill registration ─────────────────────────────────────────────
# Reconcile ~/.claude/skills (what the Claude Code Skill tool discovers) from the
# curated manifest skills/registered-skills.txt, symlinking each entry into the
# baked skills tree. Replaces the historical hand-accreted copies that left
# blender/qgis invisible to every session and froze each registered skill at a
# stale snapshot. Runs privileged here (one-shot boot phase) so it can replace
# root-owned legacy dirs; idempotent and fail-open — never blocks boot.
# NOTE: must stay OUTSIDE the runtime-env heredoc below — under `set -u` a
# $var reference in heredoc text expands at write time and aborts the boot.
_RECONCILE_SKILLS="/opt/agentbox/scripts/reconcile-skills.sh"
if [ -f "$_RECONCILE_SKILLS" ]; then
  CLAUDE_SKILLS_DIR="/home/devuser/.claude/skills" \
  SKILLS_TREE="${SKILLS_TREE:-/opt/agentbox/skills}" \
  REGISTERED_SKILLS_MANIFEST="${SKILLS_TREE:-/opt/agentbox/skills}/registered-skills.txt" \
    bash "$_RECONCILE_SKILLS" 2>&1 | sed 's/^/  [skills] /' || true
  chown -h 1000:1000 /home/devuser/.claude/skills/* 2>/dev/null || true
  # Codex (GPT-6 Astra) parity — audit 2026-09-09: ~/.codex/skills held two hand-made
  # symlinks into the workspace tree and nothing reconciled codex-registered-skills.txt.
  # Same reconciler, same baked tree, its own curated manifest (Codex caps the always-
  # loaded skill index at 2 % of context / 8,000 chars). Idempotent, fail-open.
  if [ -f "${SKILLS_TREE:-/opt/agentbox/skills}/codex-registered-skills.txt" ]; then
    mkdir -p /home/devuser/.codex/skills 2>/dev/null || true
    # Codex installs its own .system skills here as devuser. Boot runs as root;
    # owning only the registered symlinks leaves the parent unwritable.
    chown 1000:1000 /home/devuser/.codex/skills 2>/dev/null || true
    CLAUDE_SKILLS_DIR="/home/devuser/.codex/skills" \
    SKILLS_TREE="${SKILLS_TREE:-/opt/agentbox/skills}" \
    REGISTERED_SKILLS_MANIFEST="${SKILLS_TREE:-/opt/agentbox/skills}/codex-registered-skills.txt" \
      bash "$_RECONCILE_SKILLS" 2>&1 | sed 's/^/  [codex-skills] /' || true
    chown -h 1000:1000 /home/devuser/.codex/skills/* 2>/dev/null || true
  fi
fi

# ── SK-2: collapse the divergent ancestor skill roots ──────────────────────
# reconcile-skills.sh (above) projects the canonical set into ~/.claude/skills.
# This projects the SAME single canonical source (/opt/agentbox/skills) into the
# ancestor roots the Skill tool ALSO reads when launched from a nested CWD
# ($WORKSPACE and $WORKSPACE/project), so the visible set no longer depends on the
# launch directory (audit-2026-07-15 SK-2). Baked-named entries become canonical
# links (a rebuild can never leave a stale snapshot on a root); the project-local
# overlay — the 56 AQE/testing/v3 uniques that exist nowhere else — is PRESERVED
# as an intentional overlay layer; superseded real dirs move to a recoverable
# .superseded/ sidecar. Boot-phase, idempotent, fail-open, non-destructive.
_SKILL_ROOTS_PROJECTOR="/opt/agentbox/scripts/project-skill-roots.mjs"
if [ -f "$_SKILL_ROOTS_PROJECTOR" ] && command -v node >/dev/null 2>&1; then
  SKILLS_TREE="${SKILLS_TREE:-/opt/agentbox/skills}" \
  WORKSPACE="$WORKSPACE" \
  SKILL_ROOT_TARGETS="$WORKSPACE/.claude/skills:$WORKSPACE/project/.claude/skills" \
    node "$_SKILL_ROOTS_PROJECTOR" 2>&1 | sed 's/^/  [skill-roots] /' || true
  chown -h 1000:1000 "$WORKSPACE/.claude/skills"/* 2>/dev/null || true
  chown -h 1000:1000 "$WORKSPACE/project/.claude/skills"/* 2>/dev/null || true
fi

# ── Reconcile ~/.claude/agents from the curated manifest (ADR-2092) ────────
# The agent counterpart of the skills reconciler above, and overdue for the same
# reason: nothing governed the agent roots. `ruflo init` (@claude-flow/cli) and
# `aqe init --auto` each dump their template sets into ~/.claude/agents, the
# directory is a host mount so the dumps survive every rebuild, and a second copy
# lands in $WORKSPACE/.claude/agents whenever init runs from a nested CWD. The
# 2026-09-16 audit found 97 unique agents across the two roots (~6,540 prompt
# tokens per turn), 74 present in BOTH with 37 byte-divergent — and since the
# nested root shadows the user root, the truncated copy was the one being served.
# This links the 12 registered agents, retires the vendor dump to a recoverable
# .superseded/ sidecar, and collapses the secondary roots so the visible set no
# longer depends on the launch directory. Privileged boot phase (can replace
# root-owned legacy files); idempotent and fail-open.
_RECONCILE_AGENTS="/opt/agentbox/scripts/reconcile-agents.sh"
if [ -f "$_RECONCILE_AGENTS" ]; then
  CLAUDE_AGENTS_DIR="/home/devuser/.claude/agents" \
  AGENTS_TREE="${AGENTS_TREE:-/opt/agentbox/agents}" \
  AGENT_ROOT_TARGETS="$WORKSPACE/.claude/agents:$WORKSPACE/project/.claude/agents" \
  REGISTERED_AGENTS_MANIFEST="${AGENTS_TREE:-/opt/agentbox/agents}/registered-agents.txt" \
    bash "$_RECONCILE_AGENTS" 2>&1 | sed 's/^/  [agents] /' || true
  chown -h 1000:1000 /home/devuser/.claude/agents/* 2>/dev/null || true
fi

# ── Retire the inherited slash-command dump (ADR-2092) ─────────────────────
# Same provenance, same host-mount persistence: ~140 claude-flow command files in
# ~/.claude/commands and ~104 near-duplicates in $WORKSPACE/.claude/commands, 225
# of the 244 carrying no `description:` frontmatter so they render as bare
# unroutable names for ~1,915 tokens a turn — while colliding with the skills
# that supersede them. Prune-only against config/registered-commands.txt, which
# keeps dream.md. Runs AFTER the dream.md install above, so the kept command is
# in place before the sweep. Idempotent and fail-open.
_RECONCILE_COMMANDS="/opt/agentbox/scripts/reconcile-commands.sh"
if [ -f "$_RECONCILE_COMMANDS" ]; then
  COMMAND_ROOT_TARGETS="/home/devuser/.claude/commands:$WORKSPACE/.claude/commands:$WORKSPACE/project/.claude/commands" \
  REGISTERED_COMMANDS_MANIFEST="/opt/agentbox/config/registered-commands.txt" \
    bash "$_RECONCILE_COMMANDS" 2>&1 | sed 's/^/  [commands] /' || true
  chown 1000:1000 /home/devuser/.claude/commands/* 2>/dev/null || true
fi

# ── RuVector Postgres credential scrub (every boot, idempotent, fail-open) ──────
# Files that outlive the image (the workspace .mcp.json, ~/.codex/config.toml,
# ~/.claude-flow/config.json) were written by earlier boots with a conninfo that
# carried the password, and the first-write guards above never rewrite them. This
# pass removes every RUVECTOR_PG_CONNINFO / memory.password it finds and projects
# the public parts plus the password FILE PATH in its place, for each MCP server
# that held a conninfo. Same single credential source as everything else: the
# 0600 file written by _ab_pg_credential_prepare.
if command -v node >/dev/null 2>&1; then
  PGS_MCP_JSON="$_MCP_JSON" PGS_CODEX="${CODEX_HOME:-/home/devuser/.codex}/config.toml" \
  PGS_CF="${HOME}/.claude-flow/config.json" PGS_FILE="${RUVECTOR_PG_PASSWORD_FILE:-}" \
  PGS_CLAUDE_JSON="${CLAUDE_CONFIG_DIR:-/home/devuser/.claude}/.claude.json:/home/devuser/.claude.json" \
  PGS_SNAP_DIRS="${CLAUDE_CONFIG_DIR:-/home/devuser/.claude}:${CLAUDE_CONFIG_DIR:-/home/devuser/.claude}/backups:${HOME}:${WORKSPACE:-/home/devuser/workspace}:${WORKSPACE:-/home/devuser/workspace}/.claude:${CODEX_HOME:-/home/devuser/.codex}:${HOME}/.claude-flow" \
  PGS_ANY_DIRS="${CLAUDE_CONFIG_DIR:-/home/devuser/.claude}:${CLAUDE_CONFIG_DIR:-/home/devuser/.claude}/backups" \
  node <<'PGSCRUBJS' || true
// PGSCRUB_MARKER
const fs = require('fs');
const path = require('path');
const e = process.env;
const pwFile = e.PGS_FILE || '/run/secrets/ruvector-pg/password';
const parts = {
  RUVECTOR_PG_HOST: e.RUVECTOR_PG_HOST || 'ruvector-postgres',
  RUVECTOR_PG_PORT: e.RUVECTOR_PG_PORT || '5432',
  RUVECTOR_PG_DATABASE: e.RUVECTOR_PG_DATABASE || 'ruvector',
  RUVECTOR_PG_USER: e.RUVECTOR_PG_USER || 'ruvector',
  RUVECTOR_PG_PASSWORD_FILE: pwFile,
};
const MAX_BYTES = 32 * 1024 * 1024;
let scrubbed = 0;
let failed = 0;

// Atomic rewrite: a sibling temp file (0600, same directory), fsync, rename over the
// original. A kill before the rename leaves the original untouched; the temp file only
// ever holds the already-scrubbed text, so it never carries the password.
function atomicWrite(f, data, mode, uid, gid) {
  const tmp = path.join(path.dirname(f), `.${path.basename(f)}.pgscrub.${process.pid}`);
  let fd = null;
  try {
    fs.rmSync(tmp, { force: true });
    fd = fs.openSync(tmp, 'wx', 0o600);
    fs.writeSync(fd, data);
    fs.fsyncSync(fd);
    // The rename replaces the inode, so carry the original owner across (this runs as root at boot).
    if (uid !== undefined) { try { fs.fchownSync(fd, uid, gid); } catch { /* not permitted: keep the writer's owner */ } }
    fs.fchmodSync(fd, mode);
    fs.closeSync(fd); fd = null;
    if (e.PGS_TEST_FAIL_BEFORE_RENAME === '1') throw new Error('injected failure before rename');
    fs.renameSync(tmp, f);
    try { const dfd = fs.openSync(path.dirname(f), 'r'); try { fs.fsyncSync(dfd); } finally { fs.closeSync(dfd); } } catch { /* best effort */ }
  } catch (err) {
    if (fd !== null) { try { fs.closeSync(fd); } catch { /* ignore */ } }
    try { fs.rmSync(tmp, { force: true }); } catch { /* ignore */ }
    throw err;
  }
}
// Read a regular (non-symlink) file of sane size; null if it is anything else.
function readRegular(f) {
  try {
    const st = fs.lstatSync(f);
    if (!st.isFile() || st.size > MAX_BYTES) return null;
    const text = fs.readFileSync(f, 'utf8');
    return text.includes('\u0000') ? null : { text, mode: st.mode & 0o777, uid: st.uid, gid: st.gid };
  } catch { return null; }
}
// Text-level removal of the RuVector password from one string (hook command, URL, conninfo, raw
// file text). Scoped to RuVector's own parts so another database's credentials in the same file
// (an operator's unrelated MCP server) are left alone.
const esc = (v) => String(v).replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
const CONN_ASSIGN = /RUVECTOR_PG_CONNINFO=(?:"[^"]*"|'[^']*'|[^\s"';&|]+)/g;
const URL_PW = /(postgres(?:ql)?:\/\/)([^\s:\/@"']*):([^\s@"']+)@([^\s\/:?"']+)(:\d+)?(\/[^\s?"']*)?/gi;
const KV_PW = /[ \t]*\bpassword=(?:'[^']*'|"[^"]*"|[^\s"']+)/gi;
const RV_KV = new RegExp(`\\b(?:host=${esc(parts.RUVECTOR_PG_HOST)}|user=${esc(parts.RUVECTOR_PG_USER)}|dbname=${esc(parts.RUVECTOR_PG_DATABASE)})(?![\\w.-])`);
function cleanText(s) {
  let o = s.replace(CONN_ASSIGN, `RUVECTOR_PG_PASSWORD_FILE=${pwFile}`);
  o = o.replace(URL_PW, (m, pre, user, _pw, host, port, db) => {
    const dbn = String(db || '').replace(/^\//, '');
    const ours = host === parts.RUVECTOR_PG_HOST || user === parts.RUVECTOR_PG_USER || dbn === parts.RUVECTOR_PG_DATABASE;
    return ours ? `${pre}${user}@${host}${port || ''}${db || ''}` : m;
  });
  if (RV_KV.test(o)) o = o.replace(KV_PW, '');
  return o;
}
// 1. A parsed JSON document (.mcp.json, Claude Code's per-user state and its backups, settings
//    snapshots): every mcpServers entry whose env holds a conninfo, memory.password, and any string
//    value (hook commands) carrying a conninfo or credentialled URL. Returns the entries changed.
function scrubDoc(node, top, isCf) {
  let n = 0;
  if (!node || typeof node !== 'object') return 0;
  if (top && isCf && node.memory && typeof node.memory === 'object' && Object.prototype.hasOwnProperty.call(node.memory, 'password')) {
    delete node.memory.password; n++;
  }
  for (const [k, v] of Object.entries(node)) {
    if (k === 'mcpServers' && v && typeof v === 'object') {
      for (const srv of Object.values(v)) {
        if (srv && srv.env && Object.prototype.hasOwnProperty.call(srv.env, 'RUVECTOR_PG_CONNINFO')) {
          delete srv.env.RUVECTOR_PG_CONNINFO;
          Object.assign(srv.env, parts);
          n++;
        }
      }
    }
    if (typeof v === 'string') {
      const c = cleanText(v);
      if (c !== v) { node[k] = c; n++; }
    } else {
      n += scrubDoc(v, false, false);
    }
  }
  return n;
}
function scrubFile(f, forceMode) {
  const r = readRegular(f);
  if (r === null) return;
  const mode = forceMode === undefined ? r.mode : forceMode;
  let out = null;
  let n = 0;
  try {
    const j = JSON.parse(r.text);
    n = scrubDoc(j, true, f === e.PGS_CF || path.basename(path.dirname(f)) === '.claude-flow');
    if (n) out = JSON.stringify(j, null, 2);
  } catch {
    // TOML (Codex) or unparsable text: the conninfo line becomes the parts + the file path
    let t = r.text;
    if (/^RUVECTOR_PG_CONNINFO\s*=/m.test(t)) {
      const lines = Object.entries(parts).map(([k, v]) => `${k} = ${JSON.stringify(v)}`).join('\n');
      t = t.replace(/^RUVECTOR_PG_CONNINFO\s*=.*$/m, lines);
    }
    t = cleanText(t);
    if (t !== r.text) { out = t; n = 1; }
  }
  if (out === null) return;
  try { atomicWrite(f, out, mode, r.uid, r.gid); scrubbed += n; } catch { failed++; }
}
// Live targets
const live = [e.PGS_MCP_JSON, ...String(e.PGS_CLAUDE_JSON || '').split(':'), e.PGS_CODEX, e.PGS_CF].filter(Boolean);
for (const f of live) scrubFile(f, f === e.PGS_CODEX || f === e.PGS_CF ? undefined : 0o600);
// 2. Snapshots of the projected config: Claude Code's rolling .claude.json backups, and the
//    operator/reconcile copies (*.pre-*, *.bak*). Content scrubbed, files kept.
const SNAP_SUFFIX = /\.(?:pre-[^/]+|bak[^/]*|backup[^/]*)$/;
const KNOWN_BASE = /^(?:settings(?:\.local)?\.json|\.claude\.json|\.mcp\.json|config\.(?:json|toml)|claude_desktop_config\.json)\./;
const anyDirs = new Set(String(e.PGS_ANY_DIRS || '').split(':').filter(Boolean));
const dirs = new Set([...String(e.PGS_SNAP_DIRS || '').split(':').filter(Boolean), ...live.map((f) => path.dirname(f))]);
const liveSet = new Set(live);
for (const d of dirs) {
  let names = [];
  try { names = fs.readdirSync(d); } catch { continue; }
  for (const nm of names.sort()) {
    if (nm.includes('.pgscrub.') || !SNAP_SUFFIX.test(nm)) continue;
    if (!(anyDirs.has(d) || KNOWN_BASE.test(nm))) continue;
    const f = path.join(d, nm);
    if (!liveSet.has(f)) scrubFile(f);
  }
}
console.log(scrubbed ? `  [security] removed a stored Postgres password/conninfo from ${scrubbed} config entr${scrubbed === 1 ? 'y' : 'ies'}` : '  [security] no stored Postgres password/conninfo found in config files');
if (failed) console.log(`  [security] WARNING: ${failed} file(s) could not be rewritten; rotate the RuVector password`);
PGSCRUBJS
  chown 1000:1000 "$_MCP_JSON" "${CODEX_HOME:-/home/devuser/.codex}/config.toml" "${HOME}/.claude-flow/config.json" \
    "${CLAUDE_CONFIG_DIR:-/home/devuser/.claude}/.claude.json" /home/devuser/.claude.json 2>/dev/null || true
fi

# ---------------------------------------------------------------------------
# Phase 8 — Publish environment hints to profile.d
# ---------------------------------------------------------------------------
echo "[8/8] Publishing environment hints..."
# /etc/profile.d/ is read-only on a hardened rootfs. Write to /run instead
# (uid-1000-owned tmpfs from baselineTmpfsMounts). Anything that needs these
# vars at shell-init time must source $AGENTBOX_RUNTIME_ENV (set below).
RUNTIME_ENV_FILE=/run/agentbox/runtime-env.sh
RUNTIME_ENV_DURABLE=/home/devuser/workspace/.agentbox-runtime-env.sh
mkdir -p "$(dirname "$RUNTIME_ENV_FILE")" 2>/dev/null || true
# Custody W0: under [security].role_isolation devuser's docker CLI talks to the
# GET-only proxy (ps/logs/inspect); exec/run move to the host shell (Q1).
_ROLE_ISO_EXPORTS=""
if [ "${AGENTBOX_ROLE_ISOLATION:-0}" = 1 ]; then
  _ROLE_ISO_EXPORTS='export DOCKER_HOST="unix:///run/docker-ro.sock"'
fi
cat > "$RUNTIME_ENV_FILE" <<EOF
export WORKSPACE="$WORKSPACE"
$_ROLE_ISO_EXPORTS
export RUVECTOR_DATA_DIR="$RUVECTOR_DATA_DIR"
export RUVECTOR_PORT="$RUVECTOR_PORT"
export RUVECTOR_PG_HOST="$RUVECTOR_PG_HOST"
export RUVECTOR_PG_PORT="$RUVECTOR_PG_PORT"
export RUVECTOR_PG_DATABASE="$RUVECTOR_PG_DATABASE"
export RUVECTOR_PG_USER="$RUVECTOR_PG_USER"
export RUVECTOR_PG_PASSWORD_FILE="$RUVECTOR_PG_PASSWORD_FILE"
export SOLID_POD_ROOT="${SOLID_POD_ROOT:-/var/lib/solid}"
export AGENTBOX_CONFIG="${AGENTBOX_CONFIG:-/etc/agentbox.toml}"
export SKILLS_TREE="${SKILLS_TREE:-/opt/agentbox/skills}"
export SHARED_PROJECTS_ROOT="${SHARED_PROJECTS_ROOT:-/projects}"
export CLAUDE_FLOW_PLUGIN_DIR="${CLAUDE_FLOW_PLUGIN_DIR:-/home/devuser/.claude-flow/plugins}"
export CARGO_HOME="${CARGO_HOME:-/home/devuser/workspace/.cargo}"
export RUSTUP_HOME="${RUSTUP_HOME:-/home/devuser/workspace/.rustup}"
export TMPDIR="${TMPDIR:-/home/devuser/workspace/.tmp}"
export PNPM_CONFIG_STORE_DIR="${PNPM_CONFIG_STORE_DIR:-/home/devuser/workspace/.cache/pnpm-store}"
export OPENSSL_DIR="${OPENSSL_DIR:-}"
export OPENSSL_LIB_DIR="${OPENSSL_LIB_DIR:-}"
export OPENSSL_INCLUDE_DIR="${OPENSSL_INCLUDE_DIR:-}"
export XINFERENCE_ENDPOINT="${XINFERENCE_ENDPOINT}"
export XINFERENCE_READY="${XINFERENCE_READY:-false}"
export EMBEDDING_MODEL="${EMBEDDING_MODEL}"
# Belt-and-braces vs ruflo daemon token burn (upstream #2661 already ships
# AI workers opt-in-by-default + a machine-wide budget; this pins the opt-out
# explicitly so an enabled plugin — ruflo-loop-workers / ruflo-autopilot —
# can never flip headless Claude launches on without an operator export).
export RUFLO_DAEMON_AI_WORKERS="${RUFLO_DAEMON_AI_WORKERS:-0}"
# ADR-2123 governed ruflo: the baked `ruflo`/`claude-flow` wrappers set these
# per invocation; exporting them here covers anything that reaches
# @claude-flow/cli directly (node …/cli.js, the console's subprocess env).
# No daemon autostart (every CLI call, even --help, spawned one into the CWD),
# no AgentDB bridge (its native engine writes ./ruvector.db wherever it runs
# and downloads MiniLM into the read-only store path), and the sql.js
# bookkeeping store under the cache dir instead of <cwd>/.swarm. Durable
# memory is the ruvector-postgres sidecar via `ruflo memory …` / memory_* only.
export RUFLO_DAEMON_AUTOSTART="${RUFLO_DAEMON_AUTOSTART:-0}"
export CLAUDE_FLOW_DISABLE_BRIDGE="${CLAUDE_FLOW_DISABLE_BRIDGE:-1}"
export CLAUDE_FLOW_MEMORY_PATH="\${CLAUDE_FLOW_MEMORY_PATH:-\${HOME:-/tmp}/.cache/ruflo/memory}"
# ADR-2080 model-router console knobs (empty unless [model_routing.neural].enabled)
$_MRN_EXPORTS
# Interaction plane (PRD-021 / ADR-042): expose the AoE daemon + NIP-98 proxy
# ports so children (voice bridge repoint, session tooling, shells) resolve them
# without re-parsing agentbox.toml. Empty/defaults when the plane is disabled.
export AGENTBOX_INTERACTION_PLANE_ENABLED="$_IP_ENABLED"
export AGENTBOX_INTERACTION_PLANE="$_IP_ENABLED"
export AGENTBOX_INTERACTION_PLANE_PROXY_PORT="$_IP_PROXY_PORT"
# ADR-2091: the skill router's manifest choice, so /route in any shell agrees
# with the UserPromptSubmit hook. "table" = the pre-2091 path; TYPESAFE_API_KEY
# is NOT republished here — it stays in the container env from .env.
export AGENTBOX_SKILL_ROUTER="${_SR_ROUTER:-table}"
export AGENTBOX_SKILL_ROUTE_MODEL="${_SR_MODEL:-jev-latest}"
export AGENTBOX_SKILL_ROUTE_TIMEOUT_MS="${_SR_TIMEOUT:-4000}"
export AGENTBOX_SKILL_ROUTE_MIN_CHARS="${_SR_MIN_CHARS:-24}"
# ADR-2094: the sovereign façade, if projected. Empty when the gate is off, so
# the two lines above keep their pre-2094 values; when on, these come LAST and
# win, and every shell, tmux window and MCP server agrees with the hook.
$_SSO_EXPORTS
# ADR-2095 addendum: the local routing cascade, only when [skills.routing].cascade.
$_SR_CASCADE_EXPORTS
# ADR-2090 amendment: the confidence floor, only when [skills.routing].min_confidence is in (0, 1].
$_SR_MINCONF_EXPORT
# ADR-2090: per-project routing bypass, only when [skills.routing].bypass_projects lists one.
$_SR_BYPASS_EXPORT
# ADR-2192: the hook's candidate scope, only when [skills.routing].scope = "all".
$_SR_SCOPE_EXPORT
# ADR-2028: the vault path authority. Sourced by every tmux window and
# interactive shell (bash via /etc/profile.d, fish via conf.d) so the Notes
# window, the skills and the MCP servers all agree on one corpus root. Empty
# when the manifest carries no [vault] — consumers then fail loud, not silent.
export AGENTBOX_VAULT_ENABLED="${AGENTBOX_VAULT_ENABLED:-0}"
export VAULT_ROOT="${VAULT_ROOT:-}"
export VAULT_REPO="${VAULT_REPO:-}"
export VAULT_PAGES="${VAULT_PAGES:-}"
export VAULT_FORMAT="${VAULT_FORMAT:-}"
export VAULT_TUI="${VAULT_TUI:-}"
export VAULT_WORKING_ROOT="${VAULT_WORKING_ROOT:-}"
export VAULT_WORKING_PAGES="${VAULT_WORKING_PAGES:-}"
export VAULT_TRANSCRIPTS="${VAULT_TRANSCRIPTS:-}"
# ADR-2029 D4: cargo-installed binaries (cargo-audit, cargo-deny ...). Custody W0:
# devuser shells only, and APPENDED, so a planted or stale workspace binary can
# never shadow an image tool. A root shell sourcing this file is left alone.
if [ "\$(id -u)" != 0 ] && [ -d "/home/devuser/workspace/.cargo/bin" ]; then
  case ":\$PATH:" in *":/home/devuser/workspace/.cargo/bin:"*) : ;;
    *) PATH="\$PATH:/home/devuser/workspace/.cargo/bin"; export PATH ;;
  esac
fi
EOF
run_as_devuser mkdir -p "/home/devuser/workspace/.cargo" "/home/devuser/workspace/.tmp" 2>/dev/null || true
# ADR-2029 D4 follow-up: workspace/.cargo/bin sits AHEAD of the image on PATH and
# outlives rebuilds, but a cargo-installed binary is linked against the image's
# /nix/store glibc loader. Once a rebuild collects that loader the binary fails
# with ENOENT while still shadowing the baked tool of the same name (rune,
# agentbox-hook). Move such binaries to .cargo/bin/.stale-loader/ — reversible,
# never deleted — so PATH falls through to the image. The loader path is read
# from the file bytes; nothing in the directory is executed here.
_ab_quarantine_stale_cargo_bins() {
  local bin_dir="${1:-/home/devuser/workspace/.cargo/bin}" f interp moved=""
  [ -d "$bin_dir" ] || return 0
  for f in "$bin_dir"/*; do
    [ -f "$f" ] && [ ! -L "$f" ] && [ -x "$f" ] || continue
    [ "$(head -c 4 "$f" 2>/dev/null | tr -d '\0' | tail -c 3)" = "ELF" ] || continue
    interp="$(head -c 4096 "$f" 2>/dev/null | tr -c '[:print:]' '\n' \
      | grep -m1 -E '^/nix/store/[^/]+/lib/ld-linux[^/]*\.so\.[0-9]+$' || true)"
    [ -n "$interp" ] && [ ! -e "$interp" ] || continue
    mkdir -p "$bin_dir/.stale-loader" && mv --backup=numbered "$f" "$bin_dir/.stale-loader/" \
      && moved="${moved} ${f##*/}"
  done
  if [ -n "$moved" ]; then
    chown -R devuser:devuser "$bin_dir/.stale-loader" 2>/dev/null || true
    echo "[boot] quarantined cargo binaries with a collected loader to $bin_dir/.stale-loader:${moved} (reinstall with cargo install if still wanted)"
  fi
  return 0
}
_ab_quarantine_stale_cargo_bins
# Cargo registry credentials — write credentials.toml if CRATES_TOKEN is set.
if [ -n "${CRATES_TOKEN:-}" ]; then
  # Drop privilege before opening any workspace path. Atomic replacement does
  # not follow a planted credentials.toml symlink; the token travels on stdin.
  run_as_devuser sh -c '
    umask 077
    credential_tmp=$(mktemp /home/devuser/workspace/.cargo/.credentials.XXXXXX) || exit 1
    trap "rm -f -- \"$credential_tmp\"" EXIT
    cat > "$credential_tmp" && mv -T -- "$credential_tmp" /home/devuser/workspace/.cargo/credentials.toml
  ' <<CRATESEOF
[registry]
token = "${CRATES_TOKEN}"
CRATESEOF
  echo "[bootstrap] cargo registry credentials configured"
fi
# CUDA and LIBCLANG env vars are set by the flake (gpu-backend.nix) via
# supervisorExtraEnv. The cuda-compat derivation provides lib64/ symlink.
# Propagate to the runtime env file so interactive shells also pick them up.
for var in CUDA_PATH CUDA_ROOT CUDA_LIBRARY_PATH LIBCLANG_PATH NVCC_CCBIN CUDAHOSTCXX; do
  # R-028: bash indirect expansion instead of `eval val=\$$var` (no eval, no
  # word-splitting/code-execution surface). $var is a fixed loop literal anyway.
  val="${!var:-}"
  if [ -n "$val" ]; then
    echo "export $var=\"$val\"" >> "$RUNTIME_ENV_FILE"
  fi
done
if [ -n "${CUDA_PATH:-}" ]; then
  cat >> "$RUNTIME_ENV_FILE" <<CUDAEOF
export CPATH="${CUDA_PATH}/include:\${CPATH:-}"
export LIBRARY_PATH="${CUDA_PATH}/lib64:\${LIBRARY_PATH:-}"
CUDAEOF
fi
# Cargo cross-compilation config — musl for static binaries, nvptx64 for GPU kernels
CARGO_CONFIG="/home/devuser/workspace/.cargo/config.toml"
MUSL_CC=$(command -v x86_64-unknown-linux-musl-gcc 2>/dev/null || command -v musl-gcc 2>/dev/null || true)
if [ -n "$MUSL_CC" ] && [ ! -f "$CARGO_CONFIG" ]; then
  cat > "$CARGO_CONFIG" <<CARGOEOF
[target.x86_64-unknown-linux-musl]
linker = "$MUSL_CC"
CARGOEOF
  chown devuser:devuser "$CARGO_CONFIG"
  echo "[bootstrap] cargo musl cross-compile target configured"
fi
export AGENTBOX_RUNTIME_ENV="$RUNTIME_ENV_FILE"
# Best-effort symlink for legacy consumers; ignored on read-only /etc.
ln -sf "$RUNTIME_ENV_FILE" /etc/profile.d/agentbox-runtime.sh 2>/dev/null || true

# Durable copy survives /run tmpfs clears — fish config sources this
cp "$RUNTIME_ENV_FILE" "$RUNTIME_ENV_DURABLE" 2>/dev/null || true
chown devuser:devuser "$RUNTIME_ENV_DURABLE" 2>/dev/null || true

# Fish integration: source runtime env on shell start
FISH_CONF_D="/home/devuser/.config/fish/conf.d"
mkdir -p "$FISH_CONF_D" 2>/dev/null || true
cat > "$FISH_CONF_D/agentbox-runtime.fish" <<'FISHEOF'
# Source agentbox runtime env vars (CUDA_PATH, LIBCLANG_PATH, etc.)
set -l envfile /run/agentbox/runtime-env.sh
if not test -f $envfile
  set envfile /home/devuser/workspace/.agentbox-runtime-env.sh
end
if test -f $envfile
  for line in (grep '^export ' $envfile)
    set -l kv (string replace 'export ' '' $line)
    set -l parts (string split -m1 '=' $kv)
    if test (count $parts) -eq 2
      set -gx $parts[1] (string trim -c '"' $parts[2])
    end
  end
end
# Custody W0: the workspace cargo bin is for devuser shells only, appended.
if test (id -u) -ne 0; and test -d /home/devuser/workspace/.cargo/bin
  fish_add_path --global --append --path /home/devuser/workspace/.cargo/bin
end
FISHEOF
chown devuser:devuser "$FISH_CONF_D/agentbox-runtime.fish" 2>/dev/null || true

# Phase 8a — tmux session is started by [program:tmux-autostart] (supervisord,
# user=devuser) so fish/atuin/bottom config dirs are created with correct
# ownership. Nothing to do here.

echo "[AGENTBOX] Runtime bootstrap complete"
