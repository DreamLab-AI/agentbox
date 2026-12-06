# Convert a raster image to editable SVG

The local GPU sidecar exposes `AgentboxUnlimitedSVG` as an output node.
Connect both LoadImage outputs to preserve transparency when compositing onto
white. The model fits each image onto a square grey canvas at 2048 pixels.
The output is a generated drawing and can approximate fine detail and text.

From a writable job directory with a source PNG, use the returned upload name
in the API graph. The client fetches the SVG and verifies its SHA-256.

```bash
skill=/opt/agentbox/skills/comfyui
endpoint=${COMFYUI_URL:-http://comfyui:8188}
name=$(curl -fsS -F image=@source.png "$endpoint/upload/image" | jq -er .name)
jq --arg name "$name" '.source.inputs.image = $name' "$skill/workflows/image-to-svg.api.json" > graph.json
python3 "$skill/scripts/comfy_client.py" --url "$endpoint" submit graph.json --receipt svg-job.json
python3 "$skill/scripts/comfy_client.py" resume svg-job.json --timeout 1800
python3 "$skill/scripts/comfy_client.py" download svg-job.json --outdir result
```

On a fresh sidecar, provision the pinned model and its Python files into the
persistent models volume from the host checkout:

```bash
docker compose -f docker-compose.comfyui.yml run --rm model-provision --profile unlimited-svg --models-dir /opt/ComfyUI/models
```

Inference runs offline in a dedicated Python environment. The model and inference
recipe are distributed by Baidu under MIT. [Upstream repository](https://github.com/baidu/Unlimited-SVG)
