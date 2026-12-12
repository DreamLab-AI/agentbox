# Unsloth sidecar (ADR-2232). LoRA fine-tuning and GGUF export in their own CUDA container, isolated
# from the Nix image and from the other GPU sidecars. Mirrors the Isaac Sim sidecar (ADR-2149).
#
# Build from the HOST shell (bind paths resolve on the host):
#   ./agentbox.sh unsloth build
#
# Every pin below was read on 2026-12-12 and MUST be re-checked at build time
# (docs/developer/unsloth.md, "Pin verification"). Nothing here has been built yet.
#
# Base: nvidia/cuda 12.8.1 cudnn-devel, Ubuntu 24.04 (Python 3.12). The -devel flavour is kept
# because Triton and torch.compile JIT-compile kernels with gcc at run time. Digest = the
# multi-arch index digest returned by the Docker Hub registry for this tag.
ARG CUDA_IMAGE=nvidia/cuda:12.8.1-cudnn-devel-ubuntu24.04@sha256:24c8e3581ea6330038b0d374920721983312627f8adbfcf390bdb4b399d280ed
FROM ${CUDA_IMAGE}

# unsloth: Apache-2.0 core. unsloth_zoo: LGPL-3.0-or-later. Both wheels are verified by sha256
# (PyPI JSON digests) before installation, so a replaced upload fails the build.
ARG UNSLOTH_VERSION=2026.12.7
ARG UNSLOTH_SHA256=52d60598da89dc6f603b5092b9010481a62b7dcbb0489667c1ce3b02f85ddbd2
ARG UNSLOTH_ZOO_VERSION=2026.12.6
ARG UNSLOTH_ZOO_SHA256=15dee4ac7ec124eaa58d6ef0aea42a8f6ba25d90b7dd61d13a63dae9d4397639
# torch 2.11.0 is the newest torch the cu128 index carries (unsloth 2026.12.7 requires torch<2.15).
ARG TORCH_VERSION=2.11.0
ARG TORCHVISION_VERSION=0.26.0
# pip itself is pinned (PyPI latest on 2026-12-12). Transitive dependencies are NOT: see docs/developer/unsloth.md, "Floating".
ARG PIP_VERSION=26.3.1
ARG TORCH_INDEX=https://download.pytorch.org/whl/cu128
# llama.cpp: the unslothai fork (MIT), the one Unsloth's own converter logic targets. The tag is
# resolved to a commit, which is verified after checkout; the build fails if the tag has moved.
ARG LLAMA_CPP_REPO=https://github.com/unslothai/llama.cpp.git
ARG LLAMA_CPP_TAG=b13146-mix-b2e591c
ARG LLAMA_CPP_COMMIT=b9f8a2b11b3ce7fbc8e13e257ccc14fdcb101499

USER root
ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      python3 python3-venv python3-dev build-essential cmake git ca-certificates \
 && rm -rf /var/lib/apt/lists/*

# llama.cpp is built NOW so GGUF export needs neither a compiler run nor the network at run time.
# Unsloth's check_llama_cpp() looks for an executable `llama-quantize` and a `convert_hf_to_gguf.py`
# directly in the folder named by UNSLOTH_LLAMA_CPP_PATH (unsloth_zoo/llama_cpp.py, check_llama_cpp);
# when it finds both, unsloth/save.py skips its own install step. install_llama_cpp() also treats a
# folder lacking src/, ggml/ and common/ (and lacking its prebuilt marker file) as corrupt and wipes
# and re-clones it, so the whole source tree is kept (only .git and the build directory go) and the
# build asserts those directories. The tree stays root-owned and read-only to jobs. Only the quantiser
# is built: it is the one binary GGUF export needs. Static, CPU-only, no curl, no web UI.
RUN git clone --filter=blob:none --depth 1 --branch "${LLAMA_CPP_TAG}" "${LLAMA_CPP_REPO}" /opt/llama.cpp \
 && test "$(git -C /opt/llama.cpp rev-parse HEAD)" = "${LLAMA_CPP_COMMIT}" \
 && cmake -S /opt/llama.cpp -B /tmp/llama-build -DCMAKE_BUILD_TYPE=Release \
      -DBUILD_SHARED_LIBS=OFF -DGGML_CUDA=OFF -DGGML_NATIVE=OFF -DLLAMA_CURL=OFF \
      -DLLAMA_USE_PREBUILT_UI=OFF -DLLAMA_BUILD_UI=OFF \
      -DLLAMA_USE_PREBUILT_WEBUI=OFF -DLLAMA_BUILD_WEBUI=OFF \
      -DLLAMA_BUILD_TESTS=OFF -DLLAMA_BUILD_EXAMPLES=OFF -DLLAMA_BUILD_SERVER=OFF \
 && cmake --build /tmp/llama-build --target llama-quantize -j"$(nproc)" \
 && install -m 0755 /tmp/llama-build/bin/llama-quantize /opt/llama.cpp/llama-quantize \
 && rm -rf /tmp/llama-build /opt/llama.cpp/.git \
 && /opt/llama.cpp/llama-quantize --help 2>&1 | grep -qi usage \
 && test -f /opt/llama.cpp/convert_hf_to_gguf.py \
 && test -f /opt/llama.cpp/convert_lora_to_gguf.py \
 && test -d /opt/llama.cpp/src -a -d /opt/llama.cpp/ggml -a -d /opt/llama.cpp/common \
 && test -d /opt/llama.cpp/gguf-py \
 && chmod -R a+rX /opt/llama.cpp

# The runtime environment. torch comes from the CUDA 12.8 index and is pinned; unsloth and
# unsloth_zoo are installed from sha256-verified wheels (their dependencies resolve from PyPI at
# build time only). Never install the `studio` extra. `pip check` gates the layer.
RUN python3 -m venv /opt/unsloth-venv \
 && /opt/unsloth-venv/bin/pip install --no-cache-dir "pip==${PIP_VERSION}" \
 && /opt/unsloth-venv/bin/pip install --no-cache-dir --index-url "${TORCH_INDEX}" \
      "torch==${TORCH_VERSION}" "torchvision==${TORCHVISION_VERSION}" \
 && mkdir /tmp/wheels \
 && /opt/unsloth-venv/bin/pip download --no-cache-dir --no-deps -d /tmp/wheels \
      "unsloth==${UNSLOTH_VERSION}" "unsloth_zoo==${UNSLOTH_ZOO_VERSION}" \
 && printf '%s  /tmp/wheels/unsloth-%s-py3-none-any.whl\n%s  /tmp/wheels/unsloth_zoo-%s-py3-none-any.whl\n' \
      "${UNSLOTH_SHA256}" "${UNSLOTH_VERSION}" "${UNSLOTH_ZOO_SHA256}" "${UNSLOTH_ZOO_VERSION}" \
      | sha256sum -c - \
 && printf 'torch==%s\ntorchvision==%s\n' "${TORCH_VERSION}" "${TORCHVISION_VERSION}" > /tmp/constraints.txt \
 && /opt/unsloth-venv/bin/pip install --no-cache-dir -c /tmp/constraints.txt \
      --extra-index-url "${TORCH_INDEX}" /tmp/wheels/*.whl \
 && /opt/unsloth-venv/bin/pip check \
 && rm -rf /tmp/wheels /tmp/constraints.txt

# The unsloth wheel also ships the AGPL-3.0 Studio UI source and a CLI that launches it. Jobs use
# the Python API only, so neither is kept: no Studio code is present, importable or launchable.
RUN SP="$(/opt/unsloth-venv/bin/python -c 'import sysconfig;print(sysconfig.get_paths()["purelib"])')" \
 && rm -rf "${SP}/studio" /opt/unsloth-venv/bin/unsloth

# Volumes mounted here inherit this ownership, so the non-root runtime user can write them.
RUN mkdir -p /hf-cache/home /models /exchange \
 && chown -R 1000:1000 /hf-cache /models /exchange

COPY unsloth-sidecar/runner/unsloth_runner.py /opt/unsloth-runner/unsloth_runner.py
COPY unsloth-sidecar/entrypoint.sh unsloth-sidecar/healthcheck.sh /opt/unsloth-runner/

RUN printf '{"image":"nvidia/cuda","cuda_image":"%s","unsloth":"%s","unsloth_zoo":"%s","torch":"%s","torchvision":"%s","llama_cpp_tag":"%s","llama_cpp_commit":"%s","arch":"%s"}\n' \
      "${CUDA_IMAGE}" "${UNSLOTH_VERSION}" "${UNSLOTH_ZOO_VERSION}" "${TORCH_VERSION}" "${TORCHVISION_VERSION}" \
      "${LLAMA_CPP_TAG}" "${LLAMA_CPP_COMMIT}" "$(uname -m)" > /etc/unsloth-versions.json \
 && chmod 0755 /opt/unsloth-runner/*.sh

# Egress policy. Hugging Face telemetry and the generic DO_NOT_TRACK convention are off. Unsloth
# 2026.12.7 and unsloth_zoo 2026.12.6 contain no telemetry code (searched; docs/developer/unsloth.md),
# so these are belt and braces for the libraries underneath. UNSLOTH_LLAMA_CPP_OFFLINE stops
# unsloth_zoo fetching a converter or a llama.cpp release from GitHub: the baked tree is the only
# source. UNSLOTH_AUTO_INSTALL=0 turns any attempt to install llama.cpp, or to run a package manager,
# into an explicit error instead of a download (unsloth_zoo/llama_cpp.py, install_llama_cpp): if the
# baked tree is ever not recognised, an export fails loudly rather than reaching for the network.
# HF_HUB_OFFLINE is deliberately NOT set here: model download stays available, and a job
# turns the Hugging Face switches on with the runner's `offline` option. HF_TOKEN is never baked.
ENV HF_HUB_DISABLE_TELEMETRY=1 \
    DO_NOT_TRACK=1 \
    WANDB_MODE=disabled \
    WANDB_DISABLED=true \
    DISABLE_MLFLOW_INTEGRATION=TRUE \
    COMET_MODE=DISABLED \
    HF_HOME=/hf-cache/hf \
    HOME=/hf-cache/home \
    TRITON_CACHE_DIR=/hf-cache/triton \
    TORCHINDUCTOR_CACHE_DIR=/hf-cache/inductor \
    UNSLOTH_LLAMA_CPP_PATH=/opt/llama.cpp \
    UNSLOTH_LLAMA_CPP_SCRIPTS_DIR=/opt/llama.cpp \
    UNSLOTH_LLAMA_CPP_OFFLINE=1 \
    UNSLOTH_AUTO_INSTALL=0 \
    PYTHONUNBUFFERED=1 \
    PATH=/opt/unsloth-venv/bin:${PATH}
ENTRYPOINT []
CMD ["/opt/unsloth-runner/entrypoint.sh"]
