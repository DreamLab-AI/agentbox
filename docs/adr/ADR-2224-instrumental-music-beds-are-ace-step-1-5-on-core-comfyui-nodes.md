---
id: ADR-2224
title: Instrumental music beds are ACE-Step 1.5 XL turbo on core ComfyUI nodes, provisioned by a pinned profile
date: 2026-11-29
decision_status: proposed
implementation_status: partial
activation_status: staged
supersedes: []
superseded_by: []
verified_commit:
verified_paths: [skills/comfyui/scripts/download_video_models.py, skills/comfyui/scripts/comfy_client.py, skills/comfyui/workflows/ace-step-1.5-narration-bed.api.json, skills/comfyui/manifests/music.json, skills/comfyui/references/music-models.md]
owner: jjohare
review_trigger: ComfyUI pin bump that touches comfy_extras/nodes_ace.py; Comfy-Org/ACE-Step-1.5 file change; ACE-Step licence or model-card change; a measured bed with audible vocals or drums; MiniMax Music 3 relicensing; any proposal to add an audio node pack
repo: agentbox
domain: BASELINE-container
relates: [ADR-2148, ADR-2163, ADR-2175]
evidence_class:
acceptance_boundary: music profile provisioned and --verify-only PASS, probe --manifest music.json PASS on the production sidecar, one 30 s and one 180 s bed generated, downloaded and measured with ffprobe, VRAM peak recorded, and a listening check finds no vocals or drums
---

# ADR-2224 — Instrumental music beds are ACE-Step 1.5 XL turbo on core ComfyUI nodes

## Context
- The explainer-video pipeline needs a local instrumental bed (30–180 s, no vocals, soft even dynamics) under narration. `programme-mix` (Rust) loops, crossfades and levels it, so the model only has to produce a clean instrumental.
- The estate rejects ambiguous licences. Generated output must be usable commercially.
- The ComfyUI sidecar pins ComfyUI `989d93d0` (2026-11-10). It already ships native ACE-Step 1.5, MiniMax Music 3, YuE2 and Stable Audio nodes.

## Decision
1. **Model.** ACE-Step 1.5 XL turbo, from the Comfy-Org repack `Comfy-Org/ACE-Step-1.5` at `371bb168`: the DiT, the 0.6B text encoder, the 4B LM planner and the VAE. Weights are MIT, and the encoder is Apache-2.0. The model cards (read 2026-11-29) state "Generated music can be used for commercial purposes."
2. **No image change.** The graph uses only core nodes at the pinned revision (`TextEncodeAceStepAudio1.5`, `EmptyAceStep1.5LatentAudio`, `DualCLIPLoader type=ace`, `SaveAudio`). No node pack and no Python dependency are added.
3. **Weights.** A new optional `music` profile in `download_video_models.py` has revision-pinned URLs, exact sizes and sha256 values taken from the Hugging Face paths-info API and cross-checked against the resolve endpoint's linked size and etag. It totals 19,882,894,104 bytes and is excluded from the default campaign.
4. **Agent contract.** `workflows/ace-step-1.5-narration-bed.api.json` exposes three parameter nodes (`PARAM duration_s`, `PARAM seed`, `PARAM prompt`). One duration feeds both the LM plan and the latent length, and one seed feeds both the LM and the sampler. The lyrics are fixed to `[Instrumental]`, the documented instrumental control. Turbo settings follow the Comfy template. Output is lossless FLAC at 48 kHz (upstream VAE `sampling_rate: 48000`, `comfy/sd.py:729-730`). `manifests/music.json` makes `probe` BLOCKED until the profile is present. `comfy_client.py download` now fetches `audio` outputs.
5. **Duration is a hint.** It is measured with ffprobe on the output, never trusted.

## Alternatives
- **MiniMax Music 3** (native) is the runner-up on quality. Its Community License requires displaying "MiniMax-Music3" on the UI of a commercial product (§3.1), requires authorisation above USD 20M revenue (§3.2) and imposes safeguard duties (§4). For a video deliverable, the UI-display duty is ambiguous, so it is rejected for now. Both Comfy repack cards (ACE and MiniMax) are tagged apache-2.0; for ACE that is harmless, because upstream MIT and the card's output statement bind.
- **Stable Audio Open 1.0 / small**: revenue-capped community licence and a 47 s / 11 s cap.
- **YuE2**: CC-BY-NC-4.0.
- **ACE-Step 1.5 XL SFT** (50 steps, cfg 7) is the in-family fallback if the turbo beds prove noisy. It would add a 9–10 GB file.

## Consequences
- The models volume grows by about 19.9 GB. VRAM is documented at 24 GB or more for XL plus the 4B LM, so the model fits one 48 GB card alongside nothing else heavy. Use `safe-free` between stages.
- The image currently baked carries the old downloader. Until the next sidecar rebuild, provisioning copies the current script into the container.

## Verification
Partial, staged. Established in this change: downloader and client suites pass (77 tests), `skills/lint-skills.sh` is clean, and every node class and input in the graph exists in the pinned ComfyUI source. All four URLs returned the pinned commit, size and sha256 in their headers. Not established: provisioning, live `/object_info`, any generation, VRAM, output length or listening quality.
