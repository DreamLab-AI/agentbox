# Generation tier: local by default, cloud by written authorisation

Speech, music and footage are generated locally unless a production carries an
explicit authorisation to use a cloud provider. Discovering that a provider
exists, or that a key is set, is never permission to upload or to spend.

## Local

| Need | Local route |
|---|---|
| Narration | Pocket speech service (`pocket-tts:8000`), CPU |
| Music bed | ComfyUI music workflow (comfyui skill, music reference), or a user-supplied licensed track |
| Hero footage | ComfyUI video profiles (comfyui skill, video reference) |
| Motion from a real capture | ComfyUI image-to-video. This stays local without exception: a capture of a private application is private data |
| Stills, upscaling | ComfyUI image and upscale profiles |

## Cloud

A cloud provider runs only when the production root holds
`cloud-authorisation.json`, written on the operator's instruction for that
production:

```json
{"schema": "cloud-authorisation/1", "provider": "fal",
 "data_classes": ["narration_text", "music_prompt"],
 "spend_cap_usd": 5.0, "authorised_by": "operator", "date": "2026-11-29"}
```

- **What may leave:** narration text, a music prompt, a visual prompt written
  from scratch. Only the classes the authorisation lists.
- **What never leaves:** source code, screenshots, captures, or any file input.
  A cloud request carrying a file is refused by the tool, whatever the
  authorisation says.
- **Spend is capped.** Each call's cost is added to a ledger; a call that would
  pass the cap is refused.
- **Keys** are read from the provider's environment variable at call time. A
  missing key blocks the dependent step; it is not something to work around.
- The scaffolded providers are ElevenLabs (speech) and fal (speech, music). Their
  request builders have been tested against a fake transport only: treat the
  first authorised call as a qualification run and record what the provider
  actually returned.

The estate's privacy filter covers adapter payloads, not media requests. The
tool's own refusals are the control here, so do not call a provider's API by any
other path.

## One cache and one receipt for both tiers

Every generated file, local or cloud, is keyed by a hash of its request: the
provider, the model and its version or weight hashes, the parameters and seed,
the bytes of every input file, and the text or prompt. Hashing input bytes
matters for local work too: a changed screenshot uploaded under the same
filename is a different request.

- Look the key up before submitting anything. A hit re-verifies the stored
  output's hash and costs nothing.
- Each request appends one line to `generation-receipt.jsonl`: request hash,
  provider, model, tier, hit or miss, cost, GPU seconds, output hash and data
  classes.
- The run reports its miss count. That is the bill: money for cloud, GPU minutes
  for local.

Model identity is part of the key, so requalify after a model, node pack or
service change; an earlier acceptance does not carry over.
