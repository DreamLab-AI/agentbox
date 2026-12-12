# Job script templates

Three scripts, each submitted as its own job. They were checked against the source of `unsloth==2026.12.7` and `unsloth_zoo==2026.12.6`, **not run**. Lines marked `# UNVERIFIED` could not be established without executing them. `trl` (0.18.2 to 1.19.0) and `transformers` (4.52.4 to 5.18.0) float inside Unsloth's allowed range, so run the signature check first and write against what it prints.

The runner gives every job these environment variables:

| Variable | Meaning |
|---|---|
| `UNSLOTH_JOB_DIR` | Result directory. Everything named with `--require` is relative to it. Everything under it is hashed into the manifest, so keep scratch and 16-bit merges elsewhere |
| `UNSLOTH_JOB_ID` | The job identifier |
| `UNSLOTH_ROOT` | Root of the job tree; staged inputs and earlier jobs' results (`jobs/<id>/result/...`) are under it |
| `UNSLOTH_SEED` | The seed given to `submit --seed` |
| `UNSLOTH_PARAMS` | The JSON object given to `--params-json` |
| `UNSLOTH_MODELS_DIR` | Volume for scratch and for models worth keeping between jobs |

The sidecar image also disables experiment trackers (`WANDB_MODE=disabled`) and Hugging Face telemetry. Scripts must still never call `push_to_hub`, and set `report_to="none"`.

## 1. Signature check (seconds, loads no model)

```python
"""Print the pinned versions and the signatures the other scripts depend on."""
import importlib.metadata as md, inspect, json, os

from unsloth import FastLanguageModel  # unsloth first: its __init__ changes behaviour when transformers is already imported
import unsloth.save as save
from trl import SFTConfig, SFTTrainer

out = {"versions": {p: md.version(p) for p in ("unsloth", "unsloth_zoo", "torch", "transformers", "peft", "trl")}}
out["from_pretrained"] = str(inspect.signature(FastLanguageModel.from_pretrained))
out["get_peft_model"] = str(inspect.signature(FastLanguageModel.get_peft_model))
out["save_pretrained_gguf"] = str(inspect.signature(save.unsloth_save_pretrained_gguf))
out["SFTConfig_fields"] = sorted(inspect.signature(SFTConfig.__init__).parameters)
out["SFTTrainer"] = str(inspect.signature(SFTTrainer.__init__))
path = os.path.join(os.environ["UNSLOTH_JOB_DIR"], "signatures.json")
with open(path, "w") as f:
    json.dump(out, f, indent=1)
print(json.dumps(out, indent=1))
```

Submit with `--kind adhoc --require signatures.json`. The names above exist in the pinned wheel (`unsloth/save.py`: `unsloth_save_pretrained_gguf`); the model gets `save_pretrained_gguf` bound to it by `patch_saving_functions`.

## 2. Fine-tune (LoRA on a 4-bit base)

```python
"""LoRA fine-tune. Settings come from UNSLOTH_PARAMS; nothing is hard-coded."""
import inspect, json, os, random

P = json.loads(os.environ["UNSLOTH_PARAMS"])
SEED = int(os.environ["UNSLOTH_SEED"])
OUT = os.environ["UNSLOTH_JOB_DIR"]
ROOT = os.environ["UNSLOTH_ROOT"]
SCRATCH = os.path.join(os.environ["UNSLOTH_MODELS_DIR"], "scratch", os.environ["UNSLOTH_JOB_ID"])

from unsloth import FastLanguageModel  # before transformers and trl
import numpy as np, torch
from datasets import load_dataset
from trl import SFTTrainer, SFTConfig

random.seed(SEED); np.random.seed(SEED); torch.manual_seed(SEED); torch.cuda.manual_seed_all(SEED)

model, tokenizer = FastLanguageModel.from_pretrained(
    model_name=P["base"],
    revision=P.get("revision"),            # accepted (loader.py); a full commit, never a branch
    max_seq_length=P.get("max_seq_length", 2048),
    load_in_4bit=P.get("load_in_4bit", True),
    random_state=SEED,
)
model = FastLanguageModel.get_peft_model(
    model,
    r=P.get("r", 16),
    lora_alpha=P.get("lora_alpha", 16),
    lora_dropout=P.get("lora_dropout", 0.0),
    target_modules=P.get("target_modules", ["q_proj", "k_proj", "v_proj", "o_proj",
                                            "gate_proj", "up_proj", "down_proj"]),
    random_state=SEED,
)

data = load_dataset("json", data_files=os.path.join(ROOT, P["train_file"]), split="train")
if P.get("max_rows"):
    data = data.select(range(min(P["max_rows"], len(data))))

def to_text(row):  # rows are {"messages": [...]}; the model's own chat template is applied
    # UNVERIFIED: whether the template already adds a BOS token that the trainer adds again; check one row in the log.
    return {"text": tokenizer.apply_chat_template(row["messages"], tokenize=False)}
data = data.map(to_text)

cfg = dict(
    dataset_text_field="text",
    output_dir=SCRATCH,                     # not in the result: nothing here is a deliverable
    save_strategy="no",                     # no checkpoints; the adapter is saved explicitly below
    per_device_train_batch_size=P.get("batch_size", 2),
    gradient_accumulation_steps=P.get("grad_accum", 4),
    num_train_epochs=P.get("epochs", 1),
    max_steps=P.get("max_steps", -1),
    learning_rate=P.get("lr", 2e-4),
    logging_steps=10, seed=SEED,
    report_to="none",                       # no experiment tracker
    push_to_hub=False,                      # never upload
)
# trl renamed max_seq_length to max_length in later releases; the signature check shows which this image has.
fields = inspect.signature(SFTConfig.__init__).parameters
cfg["max_length" if "max_length" in fields else "max_seq_length"] = P.get("max_seq_length", 2048)

trainer = SFTTrainer(
    model=model, processing_class=tokenizer, train_dataset=data,   # UNVERIFIED for the resolved trl; older releases call it `tokenizer`
    args=SFTConfig(**cfg),
)
result = trainer.train()

adapter_dir = os.path.join(OUT, "adapter")
model.save_pretrained(adapter_dir)          # PEFT writes adapter_model.safetensors and adapter_config.json
tokenizer.save_pretrained(adapter_dir)
with open(os.path.join(OUT, "run.json"), "w") as f:
    json.dump({"params": P, "seed": SEED, "rows": len(data),
               "train_loss": result.training_loss, "steps": result.global_step}, f, indent=1)
```

Submit with `--kind finetune --seed N --input <train file> --require adapter/adapter_model.safetensors --require run.json --params-json '{"base":...,"train_file":"inbox/train.jsonl",...}'`.

## 3. Export to GGUF

```python
"""Load the adapter on its base, merge, and write one quantised GGUF into the result."""
import glob, json, os, shutil

P = json.loads(os.environ["UNSLOTH_PARAMS"])
OUT = os.environ["UNSLOTH_JOB_DIR"]
ROOT = os.environ["UNSLOTH_ROOT"]
SCRATCH = os.path.join(os.environ["UNSLOTH_MODELS_DIR"], "scratch", os.environ["UNSLOTH_JOB_ID"])
QUANT = P.get("quantization", "q4_k_m")      # q4_k_m, q5_k_m, q8_0, f16, ... (full list in unsloth/save.py)

from unsloth import FastLanguageModel

# UNVERIFIED: that this load resolves the adapter's recorded base and returns a PEFT model. The loader probes
# PeftConfig for an adapter directory (models/loader.py) and the export then merges (save.py), but the base named in
# adapter_config.json must be reachable: cached, or downloaded (so omit --offline unless it is cached).
# UNVERIFIED: a 4-bit base name (…-bnb-4bit) may be refused for a 16-bit merge; if so, train from the 16-bit repository.
model, tokenizer = FastLanguageModel.from_pretrained(
    model_name=os.path.join(ROOT, P["adapter_dir"]),   # e.g. jobs/<fine-tune id>/result/adapter
    max_seq_length=P.get("max_seq_length", 2048),
    load_in_4bit=False,
)
merge_dir = os.path.join(SCRATCH, "merged")
# The library writes the 16-bit merge into merge_dir and the GGUF into a SIBLING, f"{merge_dir}_gguf" (save.py,
# _gguf_output_directory), named "<model name>.<QUANT upper>.gguf". Never pass push_to_hub.
model.save_pretrained_gguf(merge_dir, tokenizer, quantization_method=QUANT)

found = sorted(glob.glob(os.path.join(f"{merge_dir}_gguf", "*.gguf")))
if len(found) != 1:  # a multi-file export would be ambiguous: stop and read the log
    raise SystemExit(f"expected exactly one GGUF, found {found}")
os.makedirs(os.path.join(OUT, "gguf"), exist_ok=True)
final = os.path.join(OUT, "gguf", P["output_name"])   # e.g. "my-model.Q4_K_M.gguf", chosen by the caller
shutil.move(found[0], final)
shutil.rmtree(SCRATCH, ignore_errors=True)            # the merge is large and not a deliverable
with open(os.path.join(OUT, "run.json"), "w") as f:
    json.dump({"params": P, "gguf": os.path.basename(final), "bytes": os.path.getsize(final)}, f, indent=1)
print("wrote", final)
```

Submit with `--kind export --require run.json --require gguf/<output_name> --params-json '{"adapter_dir":"jobs/<id>/result/adapter","quantization":"q4_k_m","output_name":"<name>.gguf"}'`. A requested method that is not in the library's list fails inside the job; the list is in the docstring of `unsloth_save_pretrained_gguf`.

If the log shows llama.cpp being installed, or an error that automatic installation was declined, the baked converter was not recognised: stop and report it.

## Dataset format

One JSON object per line, each with a `messages` list in the usual role and content form:

```json
{"messages": [{"role": "user", "content": "..."}, {"role": "assistant", "content": "..."}]}
```

Keep a held-out file the fine-tune job never receives as an input, and score base and result on it.
