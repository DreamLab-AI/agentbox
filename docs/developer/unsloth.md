# Unsloth sidecar: operations

Governing record: [ADR-2232](../adr/ADR-2232-unsloth-runs-as-an-opt-in-gpu-sidecar-behind-a-typed-job-api.md). Agent-facing usage: `skills/unsloth/`. The shape is the Isaac Sim sidecar's ([isaac-sim.md](isaac-sim.md)); read the differences below rather than assuming they match.

## What it is

An opt-in CUDA container for LoRA fine-tuning and GGUF export, driven by a small typed job API. Agentbox stays the control plane. Nothing is added to the Nix image; the manifest gate `[skills.data_science].unsloth` (default `false`) only makes the `unsloth` skill routable, and the router reads the baked manifest, so flipping it applies after a rebuild. The sidecar itself is live-class and started by hand.

| Item | Value |
|---|---|
| Service, container, hostname | `unsloth` (compose file `docker-compose.unsloth.yml`, image `agentbox-unsloth:local`) |
| Control plane | `http://unsloth:9891`, container network only, no published port |
| Logical host for clients | `UNSLOTH_HOST` (default `unsloth`), `UNSLOTH_PORT` (default `9891`) |
| GPU | required `UNSLOTH_GPU_UUID` from `nvidia-smi -L`; no `all` default |
| Token | `UNSLOTH_RUNNER_TOKEN`, bearer, required on every route except `/healthz` |
| Job tree | `unsloth/` inside the existing `agentbox_gui-tools-exchange` volume (agentbox: `/home/devuser/gui-tools/unsloth`) |
| Volumes | `unsloth-hf-cache` (`/hf-cache`: Hugging Face, Triton, inductor caches), `unsloth-models` (`/models`) |
| Concurrency | one job (`UNSLOTH_MAX_CONCURRENT`) |
| Free-space floor | 50 GiB (`UNSLOTH_MIN_FREE_GIB`) on the exchange, models **and** cache volumes |

## Bring-up (host shell only)

Host bind paths resolve on the host, so building from the agent container would bake stale code (`agentbox.sh` refuses). Free space first: the image holds torch, CUDA userspace and a built llama.cpp, and is large; do not prune other services' caches to make room.

Save these in this checkout's **gitignored `.env`**, mode `0600`; never commit or print a value:

```
UNSLOTH_GPU_UUID=GPU-...            # nvidia-smi -L
UNSLOTH_RUNNER_TOKEN=<openssl rand -hex 32>
HF_TOKEN=hf_...                     # optional, read-only, only for gated models
```

`UNSLOTH_RUNNER_TOKEN` is a private bearer secret for the job control plane, unrelated to the GPU or to Hugging Face. The same variable must reach wherever `unsloth-job.js` runs (the local `docker-compose.override.yml` passes `.env` to Agentbox through `env_file`, as it does for the Isaac token). It is not a build input: do not bake it into Nix, an image layer or `agentbox.toml`. Saving it prepares the next container creation; it does not change running process environments, so rotation means recreating the runner and the Agentbox clients together. The runner removes it from the environment it hands to jobs. `HF_TOKEN` likewise is runtime only; job scripts are trusted code and can read it.

```bash
./agentbox.sh unsloth build      # image only
./agentbox.sh unsloth up         # builds and starts on UNSLOTH_GPU_UUID
./agentbox.sh unsloth down       # stops and removes the container; volumes kept
```

Then, inside the agentbox container (the name `unsloth` resolves only on `visionclaw_network`):

```bash
./agentbox.sh unsloth health && ./agentbox.sh unsloth preflight
```

Roll back with `./agentbox.sh unsloth down`. `unsloth-hf-cache` can then be removed freely; `unsloth-models` holds produced weights and the exchange volume holds results, so neither is removed without the owner's say.

## Job API

Every request except `GET /healthz` needs `Authorization: Bearer <token>`. A missing or wrong token is `401`; an unconfigured runner answers `503` to everything but `/healthz`. `POST` bodies must be `application/json`.

| Method and path | Purpose |
|---|---|
| `GET /healthz` | open; `{ok, token_configured, vram: {total_mib, free_mib, used_mib} \| null}` for the pinned GPU |
| `GET /v1/capabilities` | versions, pinned GPU, VRAM, free space per volume, concurrency |
| `POST /v1/jobs` | submit; `202` new, `200` with `duplicate: true`, `400` invalid, `409` id exists, `507` low space |
| `GET /v1/jobs` | newest 100 jobs |
| `GET /v1/jobs/<id>` | state and receipt |
| `GET /v1/jobs/<id>/log?lines=N` | last N lines (max 2000) |
| `GET /v1/jobs/<id>/artefacts` | names, sizes, sha256 once validated |
| `POST /v1/jobs/<id>/cancel` | stops that job's process group only |

Submit fields: `script` (required, `.py`, relative to the job tree), `args` (≤64 strings), `inputs` (relative files, hashed), `required_outputs` (relative to the result directory), `kind`, `name`, `seed` (integer), `params` (object, passed as `UNSLOTH_PARAMS`), `offline` (boolean), `min_free_gib` (raises the floor, never lowers it), `rerun`, `id`, `idempotency_key`. Job environment: `UNSLOTH_JOB_DIR` (result directory), `UNSLOTH_JOB_ID`, `UNSLOTH_ROOT`, `UNSLOTH_SEED`, `UNSLOTH_PARAMS`, `UNSLOTH_MODELS_DIR`.

States: `queued`, `running`, `succeeded` (exit 0 **and** every required output present and non-empty, which is what writes the manifest), `failed`, `cancelled`, `lost` (the process vanished without an exit code, e.g. a restart; never resubmitted automatically).

Confinement: an absolute path, `..`, a NUL byte or any symbolic link on the way is refused for scripts and inputs, at submission and again at launch; a script under `jobs/` is refused; a script whose bytes changed between submission and launch does not run. This confines *which file runs*. The script itself is trusted Python with the container's file access, exactly as an Isaac or Blender job script is; the token authorises trusted-script submission, not a sandbox for untrusted code.

Launch hardening: the script's bytes and every `--input` are re-hashed against the submission receipt at launch (a change fails the job), the script is resolved again and refused if it lands under `jobs/` by any spelling, and it runs as a private copy with `python -P`, so the staged inbox is not on `sys.path`. A script therefore cannot import helper modules staged beside it: put everything in one file, or have it read data files by path from `UNSLOTH_ROOT`. A malformed receipt or junk state file fails that one job (`failure.txt`, exit code 126) and never stops the runner serving. A job killed by a signal is `failed` with a negative `exit_code` and a `failure` such as `killed by SIGKILL (SIGKILL usually means out of memory)`; `lost` is only for a runner that died.

**Not a sandbox.** A job runs as the runner's own uid. It can read the runner's environment (the bearer token is reachable through `/proc`), write any job's state files and reach every mounted volume. Stripping the token from the job environment keeps it out of logs, nothing more, and a `succeeded` manifest shows validation ran, not that the script behaved. Isolation would need a second uid or container for jobs.

Client exit codes: `status`, `tail`, `artefacts`, `cancel`, `list` and `submit` exit 1 on a refused or unknown request (401, 404, 503, 400); `wait` stops at once on any such response and exits 1; exit 3 means only that a job which is genuinely running was still running at the timeout; exit 2 means the sidecar was unreachable.

## Egress and offline behaviour (checked at the pin)

Read from the pinned wheels (`unsloth==2026.12.7`, `unsloth_zoo==2026.12.6`) by unpacking them without executing anything. Re-check on every version bump.

- **llama.cpp.** `unsloth/save.py:3136-3138` calls `check_llama_cpp()` and skips installation when it succeeds; only on failure does it call `install_llama_cpp()`. `check_llama_cpp` (`unsloth_zoo/llama_cpp.py:1054`) wants an executable `llama-quantize` and a `convert_hf_to_gguf.py` directly in the folder, which defaults to `~/.unsloth/llama.cpp` and is overridden by `UNSLOTH_LLAMA_CPP_PATH` (`:235-238`). `install_llama_cpp` (`:2572`) first judges the folder: it must have `src/`, `ggml/` and `common/`, or a `UNSLOTH_PREBUILT_INFO.json` marker, else it is "corrupted" and is wiped and re-cloned (`:2613-2623`); if the binaries then pass it returns the existing install without touching the network (`:2627-2631`). The LoRA-to-GGUF and legacy push paths (`save.py:7337`, `:7832`) call `install_llama_cpp(just_clone_repo=True)` and need `convert_lora_to_gguf.py` in the same folder. So the Dockerfile builds llama.cpp at image build time into `/opt/llama.cpp`, keeps the whole source tree (only `.git` and the build directory are removed, since neither is checked), asserts those directories and scripts, and sets `UNSLOTH_LLAMA_CPP_PATH`. Export then finds a recognised install and installs nothing.
- **Fail loudly, not online.** `UNSLOTH_AUTO_INSTALL=0` is set in the image: when an install would be needed, `install_llama_cpp` raises instead of downloading, cloning or running a package manager (`:2654-2660`, switch read at `:525-528`). A "llama.cpp is not installed and automatic installation was declined" error therefore means the baked tree was not recognised; fix the image, do not unset the switch.
- **Converter script.** Unless a local one is named, `unsloth_zoo` fetches `convert_hf_to_gguf.py` from GitHub. `UNSLOTH_LLAMA_CPP_SCRIPTS_DIR` names a local directory (`:330-361`), and `UNSLOTH_LLAMA_CPP_OFFLINE=1` (or `UNSLOTH_OFFLINE`) stops every such fetch (`:292-308`). The image sets both. `HF_HUB_OFFLINE` deliberately does **not** control this (`:296-300`), so it cannot be relied on to cut GitHub.
- **Telemetry.** No telemetry, analytics or phone-home code was found in `unsloth/`, `unsloth_zoo/` or `unsloth_cli/` (searched for telemetry, analytics, posthog, sentry, mixpanel, usage statistics and `DO_NOT_TRACK`; the only `unsloth.ai` URLs are documentation links and the Studio installer). The libraries underneath are covered by `HF_HUB_DISABLE_TELEMETRY=1` and `DO_NOT_TRACK=1`. Absence in a search is not proof; confirm on the first run with `docker exec unsloth ss -tnp` while a job runs, or the host's egress log.
- **Hugging Face.** Model and dataset download is on by default and is the one deliberate egress. Submit with `offline: true` to set `HF_HUB_OFFLINE`, `TRANSFORMERS_OFFLINE` and `HF_DATASETS_OFFLINE` for that job, after the model is in `/hf-cache` or `/models`. Unsloth itself sets `HF_HUB_DISABLE_XET=1` at import (`unsloth/import_fixes.py`), so downloads use plain HTTPS.
- **Studio.** The `unsloth` wheel ships the AGPL-3.0 Studio source (`studio/`) and a CLI that launches it. Jobs use the Python API only, so the Dockerfile deletes `studio/` and the `unsloth` console script after `pip check`. The `studio` extra is never installed. `unsloth_zoo` is LGPL-3.0-or-later and `llama.cpp` (the fork) is MIT; both are installed unmodified and referenced, not vendored.

## Pin verification (do before the first build)

Every pin was read on 2026-12-12 and is **unverified by a build**:

1. `docker buildx imagetools inspect nvidia/cuda:12.8.1-cudnn-devel-ubuntu24.04` must show the digest in `CUDA_IMAGE`.
2. `unsloth==2026.12.7` and `unsloth_zoo==2026.12.6`: the wheel sha256 values in the Dockerfile came from the PyPI JSON API; the build fails on a mismatch. Check both against the PyPI release pages.
3. `torch==2.11.0` and `torchvision==0.26.0` from `https://download.pytorch.org/whl/cu128`: the newest the `cu128` index carried; `unsloth` requires `torch<2.15`. `pip check` gates the layer. Check the host driver supports CUDA 12.8 (`nvidia-smi`).
4. `git ls-remote https://github.com/unslothai/llama.cpp refs/tags/b13146-mix-b2e591c` must equal `LLAMA_CPP_COMMIT` (`b9f8a2b11b3ce7fbc8e13e257ccc14fdcb101499`). The CMake option names (`LLAMA_BUILD_SERVER`, `LLAMA_CURL`, the UI switches) change between llama.cpp revisions; an unknown option is only a warning, so confirm `/opt/llama.cpp/llama-quantize --help` prints usage (the build asserts this).
5. After the first start, run a real export job and read `/etc/unsloth-versions.json` and `nvidia-smi` into the deployment evidence the ADR cites. A GGUF export that prints "Installing llama.cpp" in its log means the baked tree was not recognised: stop and read `check_llama_cpp`.

## Floating (not pinned) at build time

Pinned and verified: the CUDA base (digest), `unsloth`, `unsloth_zoo` (wheel sha256), `torch`, `torchvision`, `pip`, and llama.cpp (commit). **Not pinned:** every transitive dependency resolved from PyPI when the image is built, including `transformers` (4.52.4 to 5.18.0), `trl` (0.18.2 to 1.19.0), `peft`, `accelerate`, `datasets`, `xformers`, `bitsandbytes`, `triton` and the dependencies of those. The wheel install also passes `--extra-index-url` for the PyTorch index, so a name present on both indexes is resolved by version, not by index (dependency-confusion exposure, accepted for a build run by the owner on the host). Two builds on different days can differ. Record `pip freeze` from the built image with the first executed job (`/etc/unsloth-versions.json` holds only the top-level pins) and treat a hash-locked requirements file as the follow-up once a host build can produce one.

## What each failure means

| Symptom | Meaning |
|---|---|
| every request `503` | `UNSLOTH_RUNNER_TOKEN` is unset in the container; recreate it after saving the token |
| `401` from the client | the token the client holds differs from the runner's |
| submit `507` | one of the three volumes is below the floor (the body names which); free space, do not lower the floor |
| job `failed` with "insufficient free storage at launch" | a queued job found a volume below the floor when its turn came; free space and resubmit with `rerun` |
| job `failed`, negative `exit_code`, `failure` "killed by SIGKILL" | the process was killed, usually out of memory; lower batch size, sequence length or rank and resubmit with `rerun` |
| job `lost` | the runner itself restarted or died while the job ran; inspect the log, then deliberately resubmit with `rerun` |
| `wait` exits 3 | observation timeout only; the job continues |
| `healthz` `vram: null` | `nvidia-smi` failed or no GPU is visible; a job will fail too |

## Known limitations

Each job keeps at most 4 MiB in `job.log` and one 4 MiB rotation. The concurrency cap is per sidecar, not a lock shared with ComfyUI, Blender or Isaac Sim; the operator arbitrates GPU assignment, and `healthz` reports free VRAM so a caller can see whether another service holds the card. The exchange volume is shared with the other sidecars; least-privilege subpath mounting is a follow-up, as for Isaac. Nothing in this repository has run the image: training, export and the real VRAM figure are unproven until the first host build and job.
