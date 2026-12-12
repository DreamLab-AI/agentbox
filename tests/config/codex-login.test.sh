#!/usr/bin/env bash
# Run the shipped CLI offline in a disposable container with no host credentials.
set -euo pipefail
cd "$(dirname "$0")/../.."
image=${1:-$(docker inspect --format '{{.Image}}' agentbox)}
{
  echo 'set -euo pipefail'
  sed -n '/^run_as_devuser() {/,/^}/p' config/entrypoint-unified.sh
  echo 'clean_placeholder() {'
  sed -n '/^_codex_auth=/,/^fi$/p' config/entrypoint-unified.sh
  echo '}'
  cat <<'PROBE'
auth=/home/devuser/.codex/auth.json
mkdir -p "$CODEX_HOME"
chown 1000:1000 "$CODEX_HOME"
echo retained > "$auth"
clean_placeholder
test "$(cat "$auth")" = retained
: > "$auth"
clean_placeholder
test ! -e "$auth"
echo dummy-offline-only | run_as_devuser codex login --with-api-key
test "$(stat -c '%u %a' "$auth")" = '1000 600'
clean_placeholder
run_as_devuser codex login status >/dev/null 2>&1
run_as_devuser mv "$auth" "$auth.tmp"
run_as_devuser cp "$auth.tmp" "$auth"
run_as_devuser mv -f "$auth.tmp" "$auth"
run_as_devuser codex login status >/dev/null 2>&1
echo 'PASS: Codex placeholder cleanup, login and atomic replacement'
PROBE
} | docker run --rm -i --network none --user 0:0 --entrypoint /bin/bash "$image" -s
