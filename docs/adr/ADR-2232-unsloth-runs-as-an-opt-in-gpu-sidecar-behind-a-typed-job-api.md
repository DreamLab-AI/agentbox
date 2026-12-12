---
id: ADR-2232
title: Unsloth runs as an opt-in GPU sidecar behind a typed job API
date: 2026-12-12
decision_status: proposed
implementation_status: partial
activation_status: inactive
supersedes: []
superseded_by: []
verified_commit:
verified_paths: []
owner: jjohare
review_trigger: the first host build of unsloth-sidecar and the first executed LoRA and GGUF export job; any unsloth, unsloth_zoo, torch or llama.cpp pin change; the owner turning skills.data_science.unsloth on; a finding of network egress during export
repo: agentbox
domain: BASELINE-container
relates: [ADR-2149, ADR-2148, ADR-2142]
guard: [tests/config/unsloth-sidecar.test.cjs, tests/unsloth/test_runner.py]
---

# ADR-2232 — Unsloth runs as an opt-in GPU sidecar behind a typed job API

## Context
Fine-tuning a model with LoRA and exporting it to GGUF needs torch on CUDA, Triton, a compiler and a built llama.cpp, none of which belong in the Nix image. The Isaac Sim sidecar (ADR-2149) already solved the same shape: a GPU container, a typed job API instead of `docker exec` (which role isolation denies), a pinned GPU, and results on the shared exchange volume. Unsloth's core is Apache-2.0; its Studio UI is AGPL-3.0 and ships inside the same wheel. The documentation does not say whether export downloads or compiles llama.cpp at run time, whether anything phones home, or how to run offline, so those were read from the pinned source rather than assumed.

## Decision
1. **Sidecar.** `docker-compose.unsloth.yml`, service and hostname `unsloth`, no `ports:`, one internal port `9891`, `cap_drop: [ALL]`, `no-new-privileges`, no Docker socket. Started by hand (`./agentbox.sh unsloth up`); not part of the Nix image. Operations, the job API and the egress findings are in `docs/developer/unsloth.md`.
2. **GPU and token fail closed.** `UNSLOTH_GPU_UUID` is required with no `all` default. `UNSLOTH_RUNNER_TOKEN` is a bearer token; the runner refuses everything except `/healthz` while it is unset. `HF_TOKEN` is runtime-only and never baked.
3. **State.** Jobs are confined to `unsloth/` in the existing exchange volume. Hugging Face and compiler caches live in `unsloth-hf-cache`, produced weights in `unsloth-models`. Submission is refused when *any* of the three volumes is below the floor (default 50 GiB), not only the exchange volume.
4. **Control.** A stdlib-only Python runner with the Isaac runner's job model: idempotent submit, `queued/running/succeeded/failed/cancelled/lost`, per-job process-group cancel, a manifest written only after required outputs validate, pid plus `/proc` start time, one job at a time. Scripts and inputs must be regular files under the job tree: absolute paths, `..`, NUL bytes and symbolic links are refused at submission and again at launch, and a script that changed in between does not run. `/healthz` also reports free VRAM of the pinned GPU. The job environment omits the runner token.
5. **Egress.** llama.cpp (the `unslothai` fork, pinned to a tag whose commit is verified) is built at image build time, so GGUF export needs no compiler and no network. Unsloth skips its own install when `llama-quantize` and `convert_hf_to_gguf.py` are present at `UNSLOTH_LLAMA_CPP_PATH` and the folder is a recognised source checkout (`src/`, `ggml/`, `common/`), so the whole tree is kept and asserted at build; `UNSLOTH_LLAMA_CPP_OFFLINE=1` plus `UNSLOTH_LLAMA_CPP_SCRIPTS_DIR` stop converter fetches from GitHub, and `UNSLOTH_AUTO_INSTALL=0` makes any needed install an error rather than a download. Model download from Hugging Face stays on by default with `HF_HUB_DISABLE_TELEMETRY=1` and `DO_NOT_TRACK=1`; a job opts into offline mode with `offline: true`, which sets the three Hugging Face offline variables for that job only.
6. **No Studio.** The `studio` extra is never installed, and the AGPL `studio/` tree and the `unsloth` console script that launches it are deleted from the image; jobs use the Python API.
7. **Gate.** `[skills.data_science].unsloth` (default `false`) makes the `unsloth` skill routable. It does not add a package. The router reads the baked manifest, so the gate is rebuild-class; the sidecar lifecycle is live-class and independent of the gate.
8. **Pins (read 2026-12-12).** unsloth 2026.12.7 and unsloth_zoo 2026.12.6 (wheels verified by sha256), torch 2.11.0 and torchvision 0.26.0 (cu128 index), `nvidia/cuda:12.8.1-cudnn-devel-ubuntu24.04` by digest, llama.cpp `b13146-mix-b2e591c`.

## Consequences
- **Jobs are trusted code, not sandboxed.** They run as the runner's uid, can read its environment (the token included, via `/proc`), and can write any job's state files; removing the token from the job environment and validating outputs are hygiene, not isolation. Launch re-hashes the script and inputs and runs a private copy with `python -P` to stop accidental or planted shadowing, not a hostile job.
- Adds a heavy opt-in image built only from the host shell. A fine-tuning job is trusted Python with the container's file access, like an Isaac or Blender script; the control plane is reachable by any container on `visionclaw_network`. This is an accepted internal boundary, not a public API.
- Shares the exchange volume with Blender, ComfyUI and Isaac Sim; subpath mounting is a follow-up.
- `unsloth_zoo` is LGPL-3.0-or-later and is used unmodified as a pip dependency. Deleting `studio/` from the wheel means `unsloth` CLI chat and inference commands do not work in this image by design.
- GPU contention with other sidecars is the operator's to arbitrate; `healthz` shows free VRAM but nothing enforces exclusion.
- Only unsloth, unsloth_zoo, torch, torchvision, pip, the base image and llama.cpp are pinned. Transitive dependencies (transformers, trl, peft, xformers, bitsandbytes and the rest) float at build time and the PyTorch `--extra-index-url` is shared with PyPI; see `docs/developer/unsloth.md`, "Floating".
- A Hugging Face model download is the one intended network egress. "No telemetry in the libraries" rests on a source search, not a network capture.

## Verification
Executed 2026-12-12 without an image or GPU: `tests/unsloth/test_runner.py` (34 cases: lifecycle, idempotency, queueing, cancel, `lost`, confinement, per-volume floor, VRAM, offline option, bearer gate), `tests/unsloth/unsloth-job.test.cjs` (the client against the real runner), `tests/config/unsloth-sidecar.test.cjs` (compose, Dockerfile, registration), and the extended `tests/config/sidecar-skill-gates.test.cjs` and `tests/browsercontainer/exchange-compose.test.cjs`.

**Not yet verified, hence `partial`/`inactive`:** the image build, every pin's resolution together (`pip check` under torch 2.11.0), the CMake options against that llama.cpp revision, that `check_llama_cpp` accepts the baked tree, the absence of network egress during export, free VRAM from a real card, and any actual training or export. The first `./agentbox.sh unsloth up` and one executed LoRA-then-GGUF job is that verification. The Nix for `lib/selvedge.nix`, added in the same change, is unevaluated.
