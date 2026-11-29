# H3 prompt structure and control video

Additions to [video models](video-models.md) and
[H3 compatibility](h3-compatibility.md), which already cover the weights, the
CUDA gate, frame range, I2V, R2V, input tags and the turbo LoRA. This file holds
only what they do not: the prompt structure and the Fun ControlNet route.

Source: the Mickmumpitz H3-VFX community guide, read 29 November 2026. **None of
it has been qualified in this estate.** Every number is a starting value. The
guide's workflows and node pack are not installed; the control weights
(`model_patches/minimax_h3_fun_controlnet_union_pruned_int8_convrot.safetensors`,
SDPose, Depth Anything 3) are in no download profile yet. The sidecar does offer
the nodes: `MiniMaxH3FunControlNetApply`, `Canny`, `SDPoseKeypointExtractor`,
`SAM3_VideoTrack` (checked against `/object_info` on 29 November 2026).

## Prompt structure for reference and edit shots

Six sections, always in this order:

1. `subject_definitions`: what each input is; define each once, with one job.
2. `summary`: one sentence about the edit.
3. `retention_analysis`: what stays and what changes, using `fully_preserved`,
   `partially_preserved`, `attribute_transfer`, `replaced`, `not_preserved`
   (`fully_copy` for pinned audio).
4. `detailed_description`: the shot, written out.
5. `overall_soundscape`: the sound, or `N/A`.
6. `non_diegetic_music`: the music, or `N/A`.

Rules:

- **Describe what is there. H3 has no negative prompt: "no X" tends to add X.**
- Write the look out; a bare subject tag carries no identity.
- Order events by the movements in the shot, not by seconds.
- Left and right mean frame-left and frame-right.
- Close with the look line, ending "…no on-screen text. The video runs frame for
  frame with `<Video 1>` through its final frame."
- Switching a reference off renumbers the pictures after it.

## Control video

Without a control or mask the result can drift behind the plate by a few frames.

| Control | Holds | Starting strength / end (% of steps) |
|---|---|---|
| Edges, whole plate | place and timing | 30 / 25 |
| Edges, a person | the figure's outline | 50 / 30 |
| Pose | the acting, frees the body | 100 / 100 (the guide's note also shows 70 / 60) |
| Depth | the room | 80 / 60 |

- Lower strength gives the model more freedom.
- A control video may come from a preprocessor or from Blender (a depth pass of
  a 3D layout), at the plate's framing and length.
- A black and white mask says where the shot may change. It is guidance, not a
  composite: black areas stay close to the plate but are not pixel-protected.
- With a control on, render at least 56 frames; shorter renders left the plate.
- Tracking dots on the background keep a camera move while the scene changes.

For an explainer, an edges control from a recorded journey is the route to a
stylised hero that keeps the interface's layout and timing. It stays local.
Generate with sound `N/A`; narration and bed come from the programme mix.

## Failure mode worth knowing

A missing model file stops the run after a few seconds with no video and no
error. Probe with a manifest before queueing.
