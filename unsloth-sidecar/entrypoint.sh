#!/usr/bin/env bash
# Prepare the confined job tree, then run the job runner in the foreground.
set -euo pipefail
ROOT="${UNSLOTH_RUNNER_ROOT:-/exchange/unsloth}"
mkdir -p "$ROOT/inbox" "$ROOT/jobs" "${UNSLOTH_MODELS_DIR:-/models}" \
         "$HOME" "${HF_HOME:-/hf-cache/hf}" "${TRITON_CACHE_DIR:-/hf-cache/triton}" \
         "${TORCHINDUCTOR_CACHE_DIR:-/hf-cache/inductor}"
exec /opt/unsloth-venv/bin/python /opt/unsloth-runner/unsloth_runner.py
