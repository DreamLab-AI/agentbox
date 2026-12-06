---
name: comfyui
description: "Generate AI images and video with ComfyUI's node-based workflows (FLUX, Stable Diffusion, video models) on a local GPU or distributed Salad Cloud compute. Use when a task needs text-to-image, image-to-image, or text/image-to-video generation, a raster image redrawn as editable SVG (Unlimited-SVG), an instrumental music bed (text-to-music), an image or 360 panorama turned into a Gaussian-splat training dataset, ComfyUI workflow authoring, or scaling generation across GPUs."
depends_on_mcps:
  - comfyui
---

# ComfyUI Skill

Drive ComfyUI for AI image/video generation, node-based workflow authoring, and
distributed GPU compute via the Salad Cloud API. ComfyUI runs in an **external
Docker container** reached over the Docker network — you talk to it through its
HTTP API, never the local filesystem.

`agentbox.toml`'s `skills.media.comfyui_builtin = false` and this skill's
`mcp.json` entry `"x-agentbox-gate": "env:ENABLE_COMFYUI_EXTERNAL"` name the
same fact: ComfyUI is not baked into the image, it runs externally.

## Container architecture (read first)

ComfyUI runs in an EXTERNAL Docker container, not locally. When calling from Claude
Code (its own container), pick the endpoint that matches where you are:

| Scenario | Endpoint | Notes |
|----------|----------|-------|
| From Claude Code container | `http://comfyui:8188` | Docker network hostname |
| From host machine | `http://localhost:8188` | Port exposed to host |
| Container IP (fallback) | `http://172.18.0.X:8188` | Check with `ping comfyui` |

Networking rules that actually bite:
1. From inside the Claude Code container, `localhost:8188` will not reach ComfyUI —
   use the `comfyui` Docker hostname.
2. You cannot read the container filesystem; retrieve outputs via
   `/view?filename=...&type=output`, not filesystem paths.
3. The comfyui container's volume mounts (output/input/models under
   `/mnt/mldata/.../comfyui/...`) are host-accessible only, not from here.

### Check container status

From the Claude Code container, use the HTTP health check — this is the canonical
liveness probe and needs no Docker access:
```bash
ping -c1 comfyui  # Should show IP like 172.18.0.X
curl -s http://comfyui:8188/system_stats | jq '.devices[0].name'
```

> **Docker-daemon diagnostics (no `sudo`).** agentbox mounts the host Docker socket,
> so plain `docker` talks to the host daemon from inside the container. Do **not**
> prefix with `sudo` — it is blocked by `no-new-privileges` and will fail:
> ```bash
> docker ps --filter "name=comfyui"
> docker logs comfyui --tail 20
> ```
> Prefer the `comfyui:8188` HTTP check above; only fall back to these when the HTTP
> probe is inconclusive.

## Quick path

For raster-to-vector conversion, use the [Unlimited-SVG workflow](references/unlimited-svg.md).

To build or repair the local GPU service, follow
[`references/sidecar-operations.md`](references/sidecar-operations.md).

For resumable video jobs, use `scripts/comfy_client.py`; read
[`references/stopmotion-proof.md`](references/stopmotion-proof.md) for the Blender
endpoint and clay-LoRA comparison, and
[`references/agent-kit.md`](references/agent-kit.md) for graph validation and durable
submission receipts. Local video model setup and workflows are documented in
[`references/video-models.md`](references/video-models.md). For a complete explainer
of the current repository, start with `codebase-video`.

To turn a photo, a prompt or a 360° image into a Gaussian-splat dataset, use
`scripts/splat_pipeline.py` (pano → geometry → preview → dataset) and read
[`references/splatkit.md`](references/splatkit.md) first. To adapt a downloaded UI-format
workflow to the API, convert it with `scripts/ui_to_api.py --url <comfy>` and `validate` the
result before submitting.

For a new task, inspect live `/system_stats`, `/queue` and the relevant
`/object_info/<node>` schemas. Installed weights are discovered from loader
choices, never from a static table in this skill. The bundled FLUX example
requires separate provisioning and is not the current installed default.

Use native HTTP for uploads, durable submission/history and media retrieval;
WebSocket events provide responsive progress but do not establish completion.
The MCP adapter exposes schema discovery, queue/status, model listing and safe
idle-model unloading. It accepts API graphs rather than guessing a model from
an old convenience recipe. See [control planes](references/control-planes.md)
for the official Comfy MCP alternative and its remote-filesystem limitations.

For model preparation, `scripts/download_video_models.py --campaign core --plan`
reports shared components and storage without inference. The pinned manifest
includes FIBO2, Klein, LTX2.5 layout/style and H3 control, with larger comparisons
separate. Follow the [preparation guide](../../docs/developer/media-model-preparation.md)
for rebuilds and independent CPU-only provisioning.

## Capabilities

- Text-to-image (text2img) and image-to-image (img2img) generation
- Author and execute node-based workflows programmatically
- Video generation (AnimateDiff, CogVideoX, HunyuanVideo, LTX, Mochi, WAN, Cosmos)
- Manage models, LoRAs, checkpoints, VAEs
- Upscaling and post-processing
- Image or 360° panorama → COLMAP dataset for Gaussian-splat training (SplatKit, Wan 2.1 + Matrix-3D)
- Deploy to Salad Cloud for distributed GPU compute at scale

## When to use this skill

- Generate AI images from text descriptions or transform image-to-image
- Design ComfyUI workflows programmatically
- Batch-process generation tasks
- Use or fine-tune LoRA models with FLUX/SD
- Generate AI video from text or images
- Build a Gaussian-splat training dataset (a navigable 3D world) from one image
- Deploy image generation at scale across distributed GPUs

## When not to use

- 2D image manipulation (resize, crop, format convert) — use the **imagemagick** skill
- 3D modelling and scene creation — use the **blender** skill
- Video transcoding, editing, or audio extraction — use the **ffmpeg-processing** skill
- Diagrams, flowcharts, architecture visuals — use the **mermaid-diagrams** skill
- ML model training (classification, NLP, time series) — use **pytorch-ml**

## References

Detail lives in `references/` — pull the file that matches the task:

- [`references/flux2-quickstart.md`](references/flux2-quickstart.md) — full FLUX 2
  generate/monitor/download flow, one-liner, VRAM management, current model + node tables.
- [`references/api-and-parameters.md`](references/api-and-parameters.md) — local server
  operations, API endpoints, text2img parameter table, sampler/scheduler lists, output
  conversion, webhooks, error handling, directory layout.
- [`references/workflows.md`](references/workflows.md) — FLUX 2 and legacy FLUX 1 workflow
  JSON structures, supported image/video models, batch-generation Python.
- [`references/salad-cloud.md`](references/salad-cloud.md) — Salad SDK deployment, the full
  recipe catalog (image/video/LLM), hardware recommendations, benchmarks, performance notes.
- [`references/splatkit.md`](references/splatkit.md) — image/text/360° → splat dataset:
  `splat_pipeline.py` stages, camera-path judging, `splat-pano`/`splat-dataset` profiles,
  probe manifest, licences (ADR-2175).
- [`references/spede.md`](references/spede.md) — ComfyUI-SpEdE node pack (Gaussian-splat
  object remove/extract/replace): build gate, `spede`/`spede-replace` profiles, probe manifest,
  untested points.
- [`references/music-models.md`](references/music-models.md) — instrumental music beds
  (ACE-Step 1.5 XL turbo, core nodes): `music` profile, narration-bed graph, probe manifest,
  licence evidence, duration measurement, hand-off to `programme-mix` (ADR-2224).

Bundled runnable assets in this directory:
- `comfyui-generate` — FLUX 2 one-shot generator (quick path above), on PATH
  from the `agentbox-ops` crate.
- `anima_workflow.json` / `anima_import_workflow.json` — working sample animation
  workflow graphs, kept as reference structures for `generate.py`.
- `mcp-server/` — ComfyUI MCP server surface.

## Integration with other skills

- **imagemagick** — post-process generated images
- **ffmpeg-processing** — assemble/transcode generated video
- **blender** — 3D-to-2D workflows
- **supersplat** — clean a trained splat; **spark-scene** — view it (no splat trainer is baked: train the dataset with a COLMAP-reading trainer elsewhere)
- **pytorch-ml** — custom model training

## Related skills

- `art` for editorial illustration, infographics and comics via the Nano Banana image models; ComfyUI is the local-GPU FLUX/Stable Diffusion/video path.
