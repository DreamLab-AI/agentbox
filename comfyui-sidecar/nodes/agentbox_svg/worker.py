"""Offline adaptation of Baidu Unlimited-SVG's MIT-licensed infer_hf.py."""
from pathlib import Path
import re
import sys
from xml.etree import ElementTree

from PIL import Image, ImageOps
from safetensors import safe_open
from safetensors.torch import load_file
import torch
from transformers import AutoModel, AutoTokenizer


def convert(model_dir, work):
    with Image.open(work / "input.png") as image:
        prepared = ImageOps.pad(image, (2048, 2048), method=Image.Resampling.BICUBIC,
                                color=(127, 127, 127))
        prepared.save(work / "prepared.png")

    options = {"local_files_only": True, "trust_remote_code": True}
    tokenizer = AutoTokenizer.from_pretrained(model_dir, **options)
    shard, = model_dir.glob("model*.safetensors")
    with safe_open(shard, framework="pt", device="cpu") as weights:
        has_metadata = weights.metadata() is not None
    if not has_metadata:
        options["state_dict"] = load_file(shard)
    model = AutoModel.from_pretrained(
        model_dir, low_cpu_mem_usage=has_metadata, use_safetensors=True,
        torch_dtype=torch.bfloat16, attn_implementation="eager", **options,
    ).eval().cuda()
    original_generate = model.generate

    def generate(*args, **kwargs):
        kwargs.pop("temperature", None)
        kwargs.update(max_new_tokens=30000, no_repeat_ngram_size=0,
                      do_sample=False, repetition_penalty=1)
        return original_generate(*args, **kwargs)

    model.generate = generate
    with torch.inference_mode():
        raw = model.infer(tokenizer, prompt="<image> SVG:", image_file=str(work / "prepared.png"),
                          output_path=str(work), base_size=2048, image_size=2048,
                          crop_mode=False, eval_mode=True)
    match = re.search(r"<svg\b.*?</svg>", raw, re.DOTALL)
    if not match or ElementTree.fromstring(match.group()).tag.split("}")[-1] != "svg":
        raise ValueError("Model did not return a complete SVG")
    (work / "output.svg").write_text(match.group(), encoding="utf-8")


if __name__ == "__main__":
    convert(Path(sys.argv[1]), Path(sys.argv[2]))
