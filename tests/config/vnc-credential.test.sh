#!/usr/bin/env bash
# vnc-credential — the desktop VNC server authenticates (ADR-2040 follow-on).
#
# Runs the real "VNC auth" block of config/entrypoint-unified.sh against a
# temporary directory (AGENTBOX_VNC_DIR) and asserts:
#   1. with the desktop off, nothing is written
#   2. a fresh boot mints an 8-character alphanumeric credential, 0600, in a 0700 dir
#   3. a second boot keeps the same credential (idempotent)
#   4. an operator VNC_PASSWORD replaces it, truncated to the 8 characters VncAuth reads
#   5. where vncpasswd exists, the obfuscated PasswordFile is 8 bytes, 0600
#   6. the boot log never carries the credential
#   7. flake.nix: Xvnc uses VncAuth + PasswordFile, x11vnc uses -passwdfile, and
#      no supervised VNC server keeps -SecurityTypes None or -nopw
set -uo pipefail
cd "$(dirname "$0")/../.."
fails=0
_ok() { echo "ok   - $1"; }
_bad() { echo "FAIL - $1${2:+: $2}"; fails=$((fails + 1)); }

block="$(awk '/^# ADR-2040 follow-on: the desktop VNC server/{p=1} p{print} p&&/^fi$/{exit}' config/entrypoint-unified.sh)"
[ -n "$block" ] && _ok "found the VNC auth block" || { _bad "VNC auth block not found in entrypoint"; exit 1; }

T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
# boot <dir> [env...]: run the block under the entrypoint's own `set -euo pipefail`
# (a non-zero exit there aborts the whole boot), log in $T/log.
boot() {
  local d="$1" rc; shift
  env -i PATH="$PATH" AGENTBOX_VNC_DIR="$d" "$@" bash -euo pipefail -c "$block" >"$T/log" 2>&1; rc=$?
  [ "$rc" = 0 ] || _bad "block exits $rc under set -euo pipefail ($*)" "$(tail -2 "$T/log")"
}
mode() { stat -c '%a' "$1"; }

boot "$T/off" ENABLE_DESKTOP=false
[ ! -e "$T/off" ] && _ok "desktop off: nothing written" || _bad "desktop off wrote $T/off"

boot "$T/v" ENABLE_DESKTOP=true
pw1="$(cat "$T/v/password" 2>/dev/null)"
[[ "$pw1" =~ ^[A-Za-z0-9]{8}$ ]] && _ok "fresh boot mints 8 alphanumeric characters" || _bad "minted credential has the wrong shape" "length ${#pw1}"
[ "$(mode "$T/v/password")" = 600 ] && [ "$(mode "$T/v")" = 700 ] && _ok "credential 0600 in a 0700 dir" || _bad "modes" "$(mode "$T/v/password") / $(mode "$T/v")"
grep -qF "$pw1" "$T/log" && _bad "boot log carries the credential" || _ok "boot log does not carry the credential"

boot "$T/v" ENABLE_DESKTOP=true
[ "$(cat "$T/v/password")" = "$pw1" ] && _ok "second boot keeps the credential" || _bad "second boot changed the credential"

boot "$T/v" ENABLE_DESKTOP=true VNC_PASSWORD=abcdefghijk
[ "$(cat "$T/v/password")" = abcdefgh ] && _ok "VNC_PASSWORD replaces it, truncated to 8" || _bad "VNC_PASSWORD override" "$(cat "$T/v/password")"
grep -q 'longer than 8' "$T/log" && ! grep -q abcdefgh "$T/log" && _ok "truncation is reported without the value" || _bad "truncation report"

if command -v vncpasswd >/dev/null 2>&1; then
  [ "$(stat -c '%s' "$T/v/passwd")" = 8 ] && [ "$(mode "$T/v/passwd")" = 600 ] && _ok "obfuscated PasswordFile is 8 bytes, 0600" || _bad "PasswordFile" "$(stat -c '%s %a' "$T/v/passwd" 2>&1)"
else
  echo "skip - vncpasswd not on PATH (runner); PasswordFile not derived"
fi

grep -qE 'Xvnc :1 .*-SecurityTypes VncAuth -PasswordFile /home/devuser/\.local/share/vnc/passwd' flake.nix && _ok "flake: Xvnc uses VncAuth + PasswordFile" || _bad "flake: Xvnc auth flags"
grep -qE 'x11vnc -display :1 .*-passwdfile /home/devuser/\.local/share/vnc/password' flake.nix && _ok "flake: x11vnc uses -passwdfile" || _bad "flake: x11vnc auth flag"
grep -nE '^command=.*(Xvnc|x11vnc).*(-SecurityTypes None|-nopw)' flake.nix && _bad "flake: a supervised VNC server is still unauthenticated" || _ok "flake: no supervised Xvnc/x11vnc runs without a credential"

[ "$fails" = 0 ] && echo "VNC-CREDENTIAL-OK" || { echo "VNC-CREDENTIAL-FAIL ($fails)"; exit 1; }
