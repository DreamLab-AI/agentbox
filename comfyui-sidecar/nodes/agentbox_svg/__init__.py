"""Queue a single raster-to-SVG conversion in the isolated inference environment."""
import hashlib
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
from uuid import uuid4

import folder_paths
from PIL import Image


class UnlimitedSVG:
    @classmethod
    def INPUT_TYPES(cls):
        return {"required": {"image": ("IMAGE",)}, "optional": {"mask": ("MASK",)}}

    RETURN_TYPES = ()
    FUNCTION = "convert"
    OUTPUT_NODE = True
    CATEGORY = "Agentbox/vector"

    def convert(self, image, mask=None):
        if len(image) != 1:
            raise ValueError("Unlimited-SVG requires one image per job")
        rgb = Image.fromarray(image[0].clamp(0, 1).mul(255).round().byte().cpu().numpy())
        # LoadImage supplies a zero 64x64 mask for opaque inputs.
        if mask is not None and mask.any():
            matte = Image.fromarray(mask[0].clamp(0, 1).mul(255).round().byte().cpu().numpy())
            rgb.paste("white", (0, 0, rgb.width, rgb.height), matte)

        output = Path(folder_paths.get_output_directory())
        filename = f"unlimited-svg-{uuid4().hex}.svg"
        with TemporaryDirectory(dir=output) as tmp:
            work = Path(tmp)
            rgb.save(work / "input.png")
            subprocess.run([
                "/opt/unlimited-svg/bin/python", str(Path(__file__).with_name("worker.py")),
                str(Path(folder_paths.models_dir) / "unlimited_svg"), str(work),
            ], check=True, env={**os.environ, "HF_HUB_OFFLINE": "1", "TRANSFORMERS_OFFLINE": "1"})
            svg = work / "output.svg"
            digest = hashlib.sha256(svg.read_bytes()).hexdigest()
            svg.replace(output / filename)
        return {"ui": {"files": [{"filename": filename, "subfolder": "", "type": "output",
                                  "sha256": digest}]}}


NODE_CLASS_MAPPINGS = {"AgentboxUnlimitedSVG": UnlimitedSVG}
NODE_DISPLAY_NAME_MAPPINGS = {"AgentboxUnlimitedSVG": "Unlimited-SVG (image to vector)"}
