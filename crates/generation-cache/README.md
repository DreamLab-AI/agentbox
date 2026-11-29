# generation-cache

A content-addressed cache and receipt ledger for files produced by generative models:
speech, music, images, video.

## The problem

Generators are often paid per call, not reproducible, or both. The same text sent twice to a
speech model can come back as two different takes. Once a take has been reviewed and
accepted, regenerating it costs money and can silently change what was approved.

`generation-cache` keys every generated file by the request that made it, keeps the first
complete take on disk, and records each generation call in an append-only JSONL ledger. The
cache means "keep the take that was reviewed", not "reproducible". The misses in the ledger
are the bill.

## The key

A request is hashed as SHA-256 over the canonical JSON (object keys sorted, no insignificant
whitespace) of:

```text
["generation-request/1", provider, {"model": model, "weights": [sha256...]},
 params, [sha256 of each input file's bytes...], text-or-null]
```

Everything that can change the output must go into the document:

- the provider;
- the model identity and version;
- the SHA-256 of local weight files;
- every parameter, including the seed;
- the hash of each input file's *bytes* (not its name), in the order the generator reads them;
- the text or prompt.

Anything left out is a way for two different outputs to share one key. The schema tag opens
the document, so a change of layout changes every key.

## On-disk layout

```text
<root>/cache/generation/<aa>/<hash>/
    <output files>
    complete.json
```

`<aa>` is the first two hex digits of the hash. `complete.json` is written last:

```json
{"schema": "generation-complete/1", "request_sha256": "<hash>",
 "request": <the request document>, "outputs": {"<name>": "<sha256>"}}
```

## Completeness and verification

- `store` writes the outputs and then `complete.json` into a hidden staging directory beside
  the entry. It then renames that directory into place, so a crash never leaves a
  complete-looking partial entry.
- `lookup` is a hit only when all of these hold:
  - `complete.json` parses and names this request;
  - its stored request document hashes to the key;
  - it lists at least one output;
  - every listed output exists with exactly the listed SHA-256.
- Any other entry is *stale*. It counts as a miss, and the next `store` replaces it.
- Output names are plain file names made of ASCII letters, digits, `.`, `_` and `-`. A name
  may not start with `.` and may not be `complete.json`.

Verification catches accidental damage, such as a truncated write, an edited output or a
missing file. It is not an integrity boundary against someone who can write to the cache:
they can rewrite an output and its digest together.

## Concurrency

The first complete take wins. When `store` finds a verified entry for the same request, it
discards its own outputs and returns the existing entry. That holds whether the entry was
already there or another writer's rename landed first. Writers in one process and across
processes use distinct staging directories.

Not guaranteed:

- Two concurrent misses for one request both call the generator and both pay. The cache
  decides which take is kept. It does not deduplicate the calls, and there is no lock.
- The `store` command appends a `miss` receipt line even when its own take was dropped,
  because the call was made. That line's `output_sha256` is the hash of the take that was
  kept.
- Replacing a *stale* entry is not atomic. If two writers find the same stale entry, the
  later one can remove the earlier one's fresh take and publish its own.

## Library example

```rust
use generation_cache::{Cache, Lookup, Request};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::env::temp_dir().join("generation-cache-example");
    std::fs::create_dir_all(&root)?;
    let cache = Cache::in_root(&root);

    let mut request = Request::new("pocket", "pocket-tts-1", json!({"voice": "alba", "seed": 1}));
    request.text = Some("Hello.".to_owned());

    if let Lookup::Hit(entry) = cache.lookup(&request)? {
        println!("reusing {}", entry.path("speech.wav").display());
    } else {
        let audio = b"RIFF....".to_vec(); // call the generator here, once
        let entry = cache.store(&request, &[("speech.wav", &audio)])?;
        println!("stored {}", entry.dir.display());
    }
    std::fs::remove_dir_all(&root)?; // the example's cache is temporary
    Ok(())
}
```

## Command line

```text
generation-cache [--root DIR] key    --provider P [--model M] [--params FILE] [--input FILE]...
                                     [--weight FILE-OR-SHA256]... [--text TEXT]
generation-cache [--root DIR] lookup (same request flags as key)
generation-cache [--root DIR] store  (same request flags) --output FILE... [--tier local|cloud]
                                     [--cost-usd N] [--gpu-seconds N] [--receipt FILE]
```

- **`key`** prints the request hash.
- **`lookup`** prints the root-relative entry directory and exits 0 on a verified hit. On a
  miss it exits 1 and prints `miss <hash>` (with the reason when the entry is stale) to
  standard error.
- **`store`** copies the `--output` files into the cache, verifies them, appends one receipt
  line and prints the entry directory.
  - The ledger is `<root>/generation-receipt.jsonl` unless `--receipt` names another file.
  - `--tier cloud` is refused. Cloud receipts are written by the tool that made the paid call.
- **Errors** exit 2.

The root is `--root DIR`, else `$GENERATION_ROOT`, else the current directory. It is
canonicalised. Every `FILE` is resolved under it: `..` and absolute paths outside the root
are refused. Printed paths are root-relative and `/`-separated. Give a weight kept outside
the root as its SHA-256.

## Receipt line

Each line of the ledger is one compact JSON object:

```json
{"request_sha256":"<64 hex>","provider":"pocket","model":"pocket-tts-1","tier":"local",
 "cache":"miss","cost_usd":0.0,"gpu_seconds":null,"output_sha256":"<64 hex>","data_classes":[]}
```

- `tier` is `local` or `cloud`, and `cache` is `hit` or `miss`.
- `output_sha256` is the hash of the first output by name.
- `data_classes` holds caller-defined labels for the data that left the machine.
- `ledger_spend` sums `cost_usd` over the cloud misses of one provider. A line that does not
  parse is an error, not zero spend.

## Licence

Apache-2.0. See [LICENSE](LICENSE).
