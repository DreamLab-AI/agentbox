#!/bin/bash
# Probe: glTF web optimisation  (binaries: gltf-transform, ktx, toktx)
# Gate: skills.spatial_and_3d.gltf_optimise / ENABLE_GLTF_OPTIMISE

set -euo pipefail

if [ "${ENABLE_GLTF_OPTIMISE:-false}" != "true" ]; then
  echo "SKIP: ENABLE_GLTF_OPTIMISE not set"
  exit 77
fi

for bin in gltf-transform ktx toktx; do
  if ! command -v "$bin" &>/dev/null; then
    echo "FAIL: $bin not found in PATH"
    exit 1
  fi
done

if ! gltf-transform --version >/dev/null 2>&1; then
  echo "FAIL: gltf-transform --version exited non-zero"
  exit 1
fi

if ! ktx --version >/dev/null 2>&1; then
  echo "FAIL: ktx --version exited non-zero"
  exit 1
fi

# The KTX2 commands (etc1s/uastc) locate ktx with `command -v` on the PATH the
# wrapper sets, independent of the caller's PATH: check the wrapper carries it.
gt="$(readlink -f "$(command -v gltf-transform)")"
if ! grep -q -- '-ktx-tools-[^/]*/bin' "$gt"; then
  echo "FAIL: gltf-transform wrapper does not put ktx-tools on PATH ($gt)"
  exit 1
fi

echo "PASS: gltf-transform, ktx and toktx present"
exit 0
