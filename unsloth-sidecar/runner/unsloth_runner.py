#!/usr/bin/env python3
"""Unsloth sidecar job runner (ADR-2232).

A stdlib-only HTTP control plane that runs inside the unsloth sidecar, in the same shape as the
Isaac Sim runner (ADR-2149). It stays dependency-free on purpose: it must keep answering while a
job holds the GPU, and it must not share an import graph with torch or unsloth.

State model:

  <root>/jobs/<id>/{job.json,job.log,pid,exit_code,cancelled,manifest.json,failure.txt,result/}

  queued    job.json present, no pid file
  running   pid file "<pid> <starttime>" whose starttime still matches /proc
  succeeded exit_code 0 AND every required output validated (manifest.json written)
  failed    exit_code != 0, or exit 0 with a required output missing/empty
  cancelled `cancelled` marker present
  lost      pid recorded but the process is gone and no exit_code was written
            (sidecar restart, OOM kill). Never resubmitted automatically.

A pid is trusted only while its /proc start time matches, so a recycled pid after a restart is
never reported as running and never signalled.

Confinement: a job's script and inputs are paths relative to <root>. Absolute paths, `..`,
NUL bytes and any symbolic link on the way are refused at submission, and the script is resolved
again at launch. A script that resolves under jobs/ (by any spelling, `./jobs/...` included) is
refused at both points. At launch the script's bytes and every input are re-hashed against the
submission receipt; a mismatch fails the job. The script is then run from a private copy in the job
directory with `python -P`, so the staged inbox is not on sys.path and a sibling file cannot shadow
a library (consequently a script cannot import helper modules staged beside it).

What this is NOT: a sandbox. A job is trusted Python running as the runner's own uid. It can read
the runner's environment (including the bearer token, through /proc), write any job's state files
(`exit_code`, `manifest.json`, `cancelled`) and reach every volume the container mounts. Stripping
the token from the job's environment only keeps it out of logs and accidental use; a "succeeded"
manifest proves the validation ran, not that the script was well behaved. Isolation, if it is ever
needed, means a second uid or container for jobs.

Malformed state: any per-job problem (a receipt missing fields, junk pid or numbers, an unreadable
log) fails that one job (failure.txt, exit_code 126) and never prevents the runner serving.

Environment:
  UNSLOTH_RUNNER_ROOT       job tree (default /exchange/unsloth)
  UNSLOTH_RUNNER_BIND/PORT  listen address (default 0.0.0.0:9891; internal network only)
  UNSLOTH_RUNNER_TOKEN      required bearer token for every route except /healthz. Unset or empty
                            means every other request is refused (503); the value is never logged
                            and is removed from the environment passed to jobs.
  UNSLOTH_PYTHON            interpreter for job scripts (default /opt/unsloth-venv/bin/python)
  UNSLOTH_MAX_CONCURRENT    simultaneous jobs (default 1)
  UNSLOTH_MIN_FREE_GIB      refuse submission when any of the exchange root, the models directory or
                            the Hugging Face cache has less free space (default 50)
  UNSLOTH_MODELS_DIR        models volume (default /models)
  HF_HOME                   Hugging Face cache (default /hf-cache/hf)
  UNSLOTH_GPU_UUID          the one GPU this container is pinned to (also NVIDIA_VISIBLE_DEVICES)
  UNSLOTH_RUNNER_VERSIONS   JSON file with image revisions (default /etc/unsloth-versions.json)
"""
import hashlib
import hmac
import json
import os
import re
import shutil
import stat
import signal
import subprocess
import sys
import threading
import time
import uuid
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import parse_qs, urlparse

ROOT = os.environ.get("UNSLOTH_RUNNER_ROOT", "/exchange/unsloth")
RUNNER_TOKEN = os.environ.get("UNSLOTH_RUNNER_TOKEN", "").strip()
PYTHON = os.environ.get("UNSLOTH_PYTHON", "/opt/unsloth-venv/bin/python")
MAX_CONCURRENT = int(os.environ.get("UNSLOTH_MAX_CONCURRENT", "1"))
MIN_FREE_GIB = float(os.environ.get("UNSLOTH_MIN_FREE_GIB", "50"))
MODELS_DIR = os.environ.get("UNSLOTH_MODELS_DIR", "/models")
HF_HOME = os.environ.get("HF_HOME", "/hf-cache/hf")
VERSIONS_FILE = os.environ.get("UNSLOTH_RUNNER_VERSIONS", "/etc/unsloth-versions.json")
ASSIGNED_GPU = os.environ.get("UNSLOTH_GPU_UUID") or os.environ.get("NVIDIA_VISIBLE_DEVICES")
GPU_UUID_RE = re.compile(r"^(GPU|MIG)-[0-9A-Za-z-]{1,100}$")
JOB_ID_RE = re.compile(r"^[A-Za-z0-9][A-Za-z0-9._-]{0,63}$")
MAX_LOG_LINES = 2000
MAX_LOG_BYTES = 4 << 20  # current file plus one rotation: at most 8 MiB per job
MAX_ARGS = 64
MAX_ARG_LEN = 4096
TERMINAL = {"succeeded", "failed", "cancelled", "lost"}
# Switches a job gets when it is submitted with `offline: true`: no Hugging Face network access.
OFFLINE_ENV = {"HF_HUB_OFFLINE": "1", "TRANSFORMERS_OFFLINE": "1", "HF_DATASETS_OFFLINE": "1"}

_lock = threading.RLock()
_children = {}  # id -> Popen, for jobs this process launched


# ── filesystem helpers ────────────────────────────────────────────────────────
def jobs_dir():
    return os.path.join(ROOT, "jobs")


def job_dir(jid):
    if not JOB_ID_RE.match(jid):
        raise ValueError("invalid job id")
    return os.path.join(jobs_dir(), jid)


def safe_read(path, limit=1 << 20):
    """Read a state file refusing symlinks (the share is untrusted)."""
    try:
        fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW)
    except OSError:
        return None
    with os.fdopen(fd, "rb") as fh:
        return fh.read(limit).decode("utf-8", "replace")


def atomic_write(path, text):
    tmp = f"{path}.tmp.{os.getpid()}"
    fd = os.open(tmp, os.O_WRONLY | os.O_CREAT | os.O_TRUNC | os.O_NOFOLLOW, 0o644)
    with os.fdopen(fd, "w") as fh:
        fh.write(text)
        fh.flush()
        os.fsync(fh.fileno())
    os.replace(tmp, path)


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def resolve_under(base, rel):
    """Resolve `rel` under `base`, refusing escapes, NUL bytes and symlinks anywhere on the way."""
    if not isinstance(rel, str) or not rel or "\x00" in rel:
        raise ValueError("path must be a non-empty string without NUL")
    if os.path.isabs(rel) or ".." in rel.split("/"):
        raise ValueError(f"path escapes the share: {rel}")
    cur = os.path.realpath(base)
    full = os.path.join(cur, rel)
    probe = cur
    for part in rel.split("/"):
        if part in ("", "."):
            continue
        probe = os.path.join(probe, part)
        if os.path.islink(probe):
            raise ValueError(f"symbolic link refused: {rel}")
    real = os.path.realpath(full)
    if real != cur and not real.startswith(cur + os.sep):
        raise ValueError(f"path escapes the share: {rel}")
    return full


def proc_starttime(pid):
    """Field 22 of /proc/<pid>/stat, or None if the process is gone."""
    try:
        with open(f"/proc/{pid}/stat") as fh:
            stat = fh.read()
        return stat[stat.rindex(")") + 2:].split()[19]
    except (OSError, ValueError, IndexError):
        return None


def free_gib(path):
    return shutil.disk_usage(path).free / (1 << 30)


def storage_report():
    """Free space on every volume a job writes, keyed by role. Missing directories are created."""
    out = {}
    for role, path in (("exchange", ROOT), ("models", MODELS_DIR), ("hf_cache", HF_HOME)):
        try:
            os.makedirs(path, exist_ok=True)
            out[role] = {"path": path, "free_gib": round(free_gib(path), 1)}
        except OSError as exc:
            out[role] = {"path": path, "free_gib": None, "error": exc.strerror or str(exc)}
    return out


def below_floor(floor):
    """Roles whose volume has less than `floor` GiB free, or cannot be measured (fail closed)."""
    low = {}
    for role, info in storage_report().items():
        if info["free_gib"] is None or info["free_gib"] < floor:
            low[role] = info
    return low


# ── job state ─────────────────────────────────────────────────────────────────
def read_job(jid):
    raw = safe_read(os.path.join(job_dir(jid), "job.json"))
    try:
        job = json.loads(raw) if raw else None
    except ValueError:
        return None  # a corrupt receipt is not a job
    return job if isinstance(job, dict) else None


def job_state(jid):
    d = job_dir(jid)
    if safe_read(os.path.join(d, "cancelled")) is not None:
        return "cancelled", None
    code_raw = safe_read(os.path.join(d, "exit_code"))
    if code_raw is not None:
        try:
            code = int(code_raw.strip() or "1")
        except ValueError:
            code = 1  # a corrupt exit_code file is a failure, never a crash in reconcile
        if code != 0:
            return "failed", code
        return ("succeeded", 0) if safe_read(os.path.join(d, "manifest.json")) else ("failed", 0)
    pid_raw = safe_read(os.path.join(d, "pid"))
    if pid_raw is None:
        return "queued", None
    try:
        pid, start = pid_raw.split()
        pid = int(pid)
    except ValueError:
        return "lost", None
    if proc_starttime(pid) == start:
        return "running", None
    if jid in _children:
        return "running", None  # this runner still owns output draining/finalisation
    return "lost", None


def describe(jid):
    job = read_job(jid)
    if job is None:
        return None
    state, code = job_state(jid)
    out = {k: job.get(k) for k in ("id", "name", "kind", "submitted_at", "idempotency_key", "offline")}
    out.update(state=state, exit_code=code, receipt=f"jobs/{jid}/job.json")
    if state in ("failed", "lost") and safe_read(os.path.join(job_dir(jid), "failure.txt")):
        out["failure"] = safe_read(os.path.join(job_dir(jid), "failure.txt")).strip()
    return out


def under_jobs(path):
    """True when `path` resolves inside the jobs directory, whatever spelling named it."""
    jobs = os.path.realpath(jobs_dir())
    real = os.path.realpath(path)
    return os.path.commonpath([real, jobs]) == jobs


def is_job_dir(name):
    try:
        return stat.S_ISREG(os.lstat(os.path.join(jobs_dir(), name, "job.json")).st_mode)
    except OSError:
        return False


def list_ids():
    try:
        # Only a directory holding a regular job.json is a job. A stray or half-created directory
        # (a crash before the receipt was written, or another writer on the shared volume) would
        # otherwise read as `queued` forever and crash the scheduler.
        names = [n for n in os.listdir(jobs_dir()) if JOB_ID_RE.match(n) and is_job_dir(n)]
    except OSError:
        return []

    def key(n):
        try:
            j = read_job(n)
        except (ValueError, json.JSONDecodeError):
            j = None
        try:
            return float((j or {}).get("submitted_at", 0))
        except (TypeError, ValueError):
            return 0.0
    return sorted(names, key=key, reverse=True)


# ── GPU ───────────────────────────────────────────────────────────────────────
def vram():
    """Free and total VRAM (MiB) of the pinned GPU, or None when it cannot be read."""
    if not ASSIGNED_GPU or not GPU_UUID_RE.match(ASSIGNED_GPU):
        return None
    try:
        out = subprocess.run(
            ["nvidia-smi", "-i", ASSIGNED_GPU, "--query-gpu=memory.total,memory.free,memory.used",
             "--format=csv,noheader,nounits"],
            capture_output=True, text=True, timeout=5, check=True).stdout
        total, free, used = [int(p.strip()) for p in out.strip().splitlines()[0].split(",")]
    except (OSError, subprocess.SubprocessError, ValueError, IndexError):
        return None
    return {"total_mib": total, "free_mib": free, "used_mib": used}


def gpu_inventory():
    """Name and driver of the pinned GPU only; the container sees no other card."""
    if not ASSIGNED_GPU or not GPU_UUID_RE.match(ASSIGNED_GPU):
        return []
    try:
        out = subprocess.run(
            ["nvidia-smi", "-i", ASSIGNED_GPU, "--query-gpu=uuid,name,memory.total,driver_version",
             "--format=csv,noheader,nounits"],
            capture_output=True, text=True, timeout=10, check=True).stdout
    except (OSError, subprocess.SubprocessError):
        return []
    gpus = []
    for line in out.strip().splitlines():
        parts = [p.strip() for p in line.split(",")]
        if len(parts) == 4 and parts[2].isdigit():
            gpus.append({"uuid": parts[0], "name": parts[1], "memory_total_mib": int(parts[2]),
                         "driver": parts[3]})
    return gpus


# ── submission ────────────────────────────────────────────────────────────────
def idempotency_key(spec, script_hash, input_hashes):
    basis = json.dumps(
        {"script": script_hash, "inputs": input_hashes, "args": spec.get("args", []),
         "seed": spec.get("seed"), "params": spec.get("params", {}), "gpu": spec.get("gpu"),
         "offline": bool(spec.get("offline", False))},
        sort_keys=True,
    )
    return hashlib.sha256(basis.encode()).hexdigest()[:32]


def validate_spec(spec):
    """Return an error string, or None. Types are checked before any path is touched."""
    if not isinstance(spec, dict):
        return "request body must be a JSON object"
    if not isinstance(spec.get("script"), str) or not spec["script"]:
        return "missing field: script"
    for field in ("args", "inputs", "required_outputs"):
        val = spec.get(field, [])
        if not isinstance(val, list) or not all(isinstance(v, str) for v in val):
            return f"{field} must be a list of strings"
    if len(spec.get("args", [])) > MAX_ARGS or any(len(a) > MAX_ARG_LEN or "\x00" in a for a in spec.get("args", [])):
        return f"args: at most {MAX_ARGS} strings of at most {MAX_ARG_LEN} characters, no NUL"
    if not isinstance(spec.get("params", {}), dict):
        return "params must be an object"
    if not isinstance(spec.get("seed", 0), int) or isinstance(spec.get("seed", 0), bool):
        return "seed must be an integer"
    if "offline" in spec and not isinstance(spec["offline"], bool):
        return "offline must be a boolean"
    if "idempotency_key" in spec and not (isinstance(spec["idempotency_key"], str) and JOB_ID_RE.match(spec["idempotency_key"])):
        return "idempotency_key must be a short alphanumeric string"
    mf = spec.get("min_free_gib", 0)
    if isinstance(mf, bool) or not isinstance(mf, (int, float)) or mf < 0:
        return "min_free_gib must be a non-negative number"
    return None


def submit(spec):
    """Create a job from a spec; returns (http_status, body)."""
    problem = validate_spec(spec)
    if problem:
        return 400, {"error": problem}
    os.makedirs(jobs_dir(), exist_ok=True)
    floor = max(MIN_FREE_GIB, float(spec.get("min_free_gib", 0)))
    low = below_floor(floor)
    if low:
        return 507, {"error": "insufficient free storage", "required_gib": floor, "volumes": low}
    try:
        script = resolve_under(ROOT, spec["script"])
        if under_jobs(script):
            return 400, {"error": "scripts under jobs/ are refused"}
        if not spec["script"].endswith(".py"):
            return 400, {"error": "script must be a .py file"}
        if not os.path.isfile(script):
            return 400, {"error": f"script not found: {spec['script']}"}
        script_hash = sha256_file(script)
        inputs = {}
        for rel in spec.get("inputs", []):
            target = resolve_under(ROOT, rel)
            if not os.path.isfile(target):
                return 400, {"error": f"input not found or not a file: {rel}"}
            inputs[rel] = sha256_file(target)
    except (ValueError, OSError) as exc:
        return 400, {"error": str(exc)}
    for rel in spec.get("required_outputs", []):
        if os.path.isabs(rel) or ".." in rel.split("/") or "\x00" in rel or not rel:
            return 400, {"error": f"required output escapes the job: {rel}"}
    spec = {**spec, "gpu": spec.get("gpu") or ASSIGNED_GPU}
    key = spec.get("idempotency_key") or idempotency_key(spec, script_hash, inputs)
    with _lock:
        for existing in list_ids():
            job = read_job(existing) or {}
            if job.get("idempotency_key") == key and not spec.get("rerun"):
                return 200, {"duplicate": True, **describe(existing)}
        jid = spec.get("id") or time.strftime("%Y%m%d-%H%M%S-") + uuid.uuid4().hex[:6]
        if not isinstance(jid, str) or not JOB_ID_RE.match(jid):
            return 400, {"error": "invalid job id"}
        d = job_dir(jid)
        if os.path.exists(d):
            return 409, {"error": "job id exists", "id": jid}
        os.makedirs(os.path.join(d, "result"))
        versions = json.loads(safe_read(VERSIONS_FILE) or "{}")
        job = {
            "id": jid, "name": str(spec.get("name", jid))[:200], "kind": str(spec.get("kind", "adhoc"))[:64],
            "submitted_at": time.time(), "idempotency_key": key,
            "script": spec["script"], "script_sha256": script_hash,
            "inputs": inputs, "args": spec.get("args", []), "params": spec.get("params", {}),
            "seed": spec.get("seed", 0), "gpu": spec["gpu"], "offline": bool(spec.get("offline", False)),
            "required_outputs": spec.get("required_outputs", []), "min_free_gib": floor,
            "versions": versions, "result_dir": f"jobs/{jid}/result",
        }
        atomic_write(os.path.join(d, "job.json"), json.dumps(job, indent=2))
    schedule()
    return 202, describe(jid)


def running_count():
    return sum(1 for i in list_ids() if job_state(i)[0] == "running")


def schedule():
    """Start queued jobs, oldest first, up to MAX_CONCURRENT."""
    with _lock:
        queued = [i for i in reversed(list_ids()) if job_state(i)[0] == "queued"]
        for jid in queued:
            if running_count() >= MAX_CONCURRENT:
                return
            try:
                launch(jid)
            except Exception as exc:  # never let one job stop the queue
                fail_job(job_dir(jid), f"launch refused: {type(exc).__name__}: {exc}")


def job_environment(job, jid, d):
    """The environment a job script sees: the container's, minus the runner token, plus job variables."""
    env = {k: v for k, v in os.environ.items() if k != "UNSLOTH_RUNNER_TOKEN"}
    env.update(UNSLOTH_JOB_DIR=os.path.join(d, "result"), UNSLOTH_JOB_ID=jid, UNSLOTH_ROOT=ROOT,
               UNSLOTH_SEED=str(job["seed"]), UNSLOTH_PARAMS=json.dumps(job["params"]),
               UNSLOTH_MODELS_DIR=MODELS_DIR)
    if job.get("offline"):
        env.update(OFFLINE_ENV)
    return env


def launch(jid):
    # Held across the whole start so cancel() cannot interleave between the checks and the pid write.
    with _lock:
        _launch_locked(jid)


def fail_job(d, reason, code="126"):
    """Record a terminal failure for one job. Never raises: a broken job must not take the runner with it."""
    try:
        atomic_write(os.path.join(d, "failure.txt"), reason)
        atomic_write(os.path.join(d, "exit_code"), code)
    except OSError:
        pass


def _launch_locked(jid):
    d = job_dir(jid)
    try:
        _start(jid, d)
    except Exception as exc:  # malformed receipt or state: fail this job, keep serving
        fail_job(d, f"launch refused: malformed job state ({type(exc).__name__}: {exc})")


def _start(jid, d):
    job = read_job(jid)
    if job is None or job_state(jid)[0] != "queued":
        return  # not a job, or cancelled/started since it was chosen
    low = below_floor(max(MIN_FREE_GIB, float(job.get("min_free_gib", 0) or 0)))
    if low:
        fail_job(d, f"insufficient free storage at launch (the volume filled while queued): {json.dumps(low)}", "125")
        return
    try:
        # Resolved again at launch: the share is writable by others between submission and start.
        script = resolve_under(ROOT, job["script"])
        if under_jobs(script):
            raise ValueError("scripts under jobs/ are refused")
        fd = os.open(script, os.O_RDONLY | os.O_NOFOLLOW)
        with os.fdopen(fd, "rb") as fh:
            code = fh.read()
        if hashlib.sha256(code).hexdigest() != job["script_sha256"]:
            raise ValueError("script changed after submission")
        for rel, digest in job.get("inputs", {}).items():
            if sha256_file(resolve_under(ROOT, rel)) != digest:
                raise ValueError(f"input changed after submission: {rel}")
        # Run a private copy, hashed from the very bytes read above, so nothing can swap it afterwards.
        private = os.path.join(d, "job_script.py")
        pfd = os.open(private, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, 0o600)
        with os.fdopen(pfd, "wb") as out:
            out.write(code)
    except (ValueError, OSError) as exc:
        fail_job(d, f"launch refused: {exc}")
        return
    try:
        log = os.open(os.path.join(d, "job.log"), os.O_WRONLY | os.O_CREAT | os.O_APPEND | os.O_NOFOLLOW, 0o644)
    except OSError as exc:
        fail_job(d, f"launch failed: cannot open job log: {exc}", "127")
        return
    try:
        proc = subprocess.Popen([PYTHON, "-P", private, *job["args"]], cwd=d, env=job_environment(job, jid, d),
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                stdin=subprocess.DEVNULL, start_new_session=True)
    except OSError as exc:
        os.close(log)
        fail_job(d, f"launch failed: {exc}", "127")
        return
    reader = threading.Thread(target=capture_log, args=(jid, proc.stdout, log), daemon=True)
    reader.start()
    start = proc_starttime(proc.pid) or "0"
    atomic_write(os.path.join(d, "pid"), f"{proc.pid} {start}")
    _children[jid] = proc
    threading.Thread(target=reap, args=(jid, proc, reader), daemon=True).start()


def capture_log(jid, stream, fd):
    """Drain child output without allowing a verbose trainer to fill the volume."""
    path = os.path.join(job_dir(jid), "job.log")
    output = os.fdopen(fd, "ab", buffering=0)
    size = os.fstat(fd).st_size
    try:
        with stream:
            while True:
                chunk = stream.read1(min(65536, MAX_LOG_BYTES))
                if not chunk:
                    break
                if size + len(chunk) > MAX_LOG_BYTES:
                    output.close()
                    os.replace(path, path + ".1")
                    fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_TRUNC | os.O_NOFOLLOW, 0o644)
                    output = os.fdopen(fd, "ab", buffering=0)
                    size = 0
                # FileIO may perform a partial write, so retain the unwritten suffix.
                remaining = memoryview(chunk)
                while remaining:
                    written = output.write(remaining)
                    remaining = remaining[written:]
                size += len(chunk)
    except OSError:
        # Closing the pipe makes a failed capture visible to a still-writing child.
        stream.close()
    finally:
        output.close()


def reap(jid, proc, reader):
    code = proc.wait()
    # Normally EOF drains immediately. A background descendant retaining stdout
    # must not prevent the foreground job from reaching a terminal state.
    reader.join(timeout=2)
    d = job_dir(jid)
    try:
        if safe_read(os.path.join(d, "cancelled")) is None:
            finalise(jid, code)
    except Exception:
        pass  # a vanished or corrupt job directory must never skip scheduling the queue
    finally:
        _children.pop(jid, None)
    schedule()


def finalise(jid, code):
    """Validate required outputs, then write the completion manifest (only on success)."""
    d = job_dir(jid)
    job = read_job(jid)
    if job is None:
        return
    result = os.path.join(d, "result")
    if code == 0:
        artefacts, missing = [], []
        for rel in job["required_outputs"]:
            try:
                p = resolve_under(result, rel)  # refuses a symlink on ANY component, not just the leaf
            except ValueError:
                missing.append(rel)
                continue
            if not os.path.isfile(p) or os.path.islink(p) or os.path.getsize(p) == 0:
                missing.append(rel)
        if missing:
            atomic_write(os.path.join(d, "failure.txt"), f"required outputs missing or empty: {missing}")
        else:
            for dirpath, _, files in os.walk(result):
                for name in sorted(files):
                    p = os.path.join(dirpath, name)
                    if os.path.islink(p):
                        continue
                    artefacts.append({"name": os.path.relpath(p, result), "size": os.path.getsize(p),
                                      "sha256": sha256_file(p), "type": guess_type(name)})
            atomic_write(os.path.join(d, "manifest.json"), json.dumps({
                "id": jid, "completed_at": time.time(), "script_sha256": job["script_sha256"],
                "inputs": job["inputs"], "seed": job["seed"], "gpu": job["gpu"], "offline": job["offline"],
                "versions": job["versions"], "artefacts": artefacts}, indent=2))
    if code < 0:
        try:
            name = signal.Signals(-code).name
        except ValueError:
            name = f"signal {-code}"
        hint = " (SIGKILL usually means out of memory)" if code == -signal.SIGKILL else ""
        atomic_write(os.path.join(d, "failure.txt"), f"killed by {name}{hint}")
    atomic_write(os.path.join(d, "exit_code"), str(code))


def guess_type(name):
    ext = os.path.splitext(name)[1].lower()
    return {".gguf": "gguf", ".safetensors": "safetensors", ".json": "json", ".jsonl": "jsonl",
            ".png": "image", ".log": "log", ".md": "text", ".txt": "text", ".csv": "csv",
            ".pt": "torch", ".bin": "binary"}.get(ext, "binary")


# ── cancel / reconcile ────────────────────────────────────────────────────────
def cancel(jid):
    d = job_dir(jid)
    with _lock:  # serialised with launch(): a job is either started before this check or never
        state, _ = job_state(jid)
        if state in TERMINAL:
            return 200, {"id": jid, "state": state, "note": "already terminal"}
        atomic_write(os.path.join(d, "cancelled"), str(time.time()))
    if state == "running":
        pid, start = safe_read(os.path.join(d, "pid")).split()
        pid = int(pid)
        if proc_starttime(pid) == start:
            # The job is its own session leader (start_new_session), so its pgid == its pid.
            # Signalling that group touches only this job's descendants.
            try:
                os.killpg(pid, signal.SIGTERM)
            except ProcessLookupError:
                pass
            deadline = time.time() + 8
            while time.time() < deadline and proc_starttime(pid) == start:
                time.sleep(0.2)
            if proc_starttime(pid) == start:
                try:
                    os.killpg(pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
    schedule()
    return 200, describe(jid)


def reconcile():
    """On start: running jobs whose process is gone become `lost`; queued jobs resume."""
    for jid in list_ids():
        state, _ = job_state(jid)
        if state == "lost":
            atomic_write(os.path.join(job_dir(jid), "failure.txt"),
                         "interrupted: process no longer exists (sidecar restart or kill); not resubmitted")
    schedule()


# ── capabilities / health ─────────────────────────────────────────────────────
def capabilities():
    versions = json.loads(safe_read(VERSIONS_FILE) or "{}")
    return {
        "versions": versions,
        "gpus": gpu_inventory(),
        "assigned_gpu": ASSIGNED_GPU,
        "vram": vram(),
        "storage": {"volumes": storage_report(), "min_free_gib": MIN_FREE_GIB},
        "concurrency": {"max": MAX_CONCURRENT, "running": running_count()},
        "paths": {"root": ROOT, "models": MODELS_DIR, "hf_cache": HF_HOME,
                  "client_hint": "agentbox mounts the same volume at /home/devuser/gui-tools; "
                                 "the job tree is its unsloth/ directory"},
        "interpreter": os.path.exists(PYTHON),
        "offline_switches": sorted(OFFLINE_ENV),
    }


def healthz():
    """Unauthenticated liveness plus free VRAM. No identifiers, paths or job data."""
    return {"ok": True, "token_configured": bool(RUNNER_TOKEN), "vram": vram()}


# ── HTTP ──────────────────────────────────────────────────────────────────────
def authorise(header, token):
    """Pure bearer check: (True, None) or (False, reason). An unset or empty token accepts nothing."""
    if not token:
        return False, "unconfigured"
    scheme, _, presented = (header or "").partition(" ")
    if scheme.lower() != "bearer" or not presented:
        return False, "missing"
    # compare bytes: compare_digest raises on non-ASCII str, and a header must never crash the handler
    if not hmac.compare_digest(presented.encode("utf-8", "replace"), token.encode("utf-8")):
        return False, "invalid"
    return True, None


class Handler(BaseHTTPRequestHandler):
    server_version = "unsloth-runner/1"

    def log_message(self, fmt, *args):  # quiet; the job log is the record
        pass

    def send(self, status, body):
        data = json.dumps(body).encode()
        self.send_response(status)
        self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def body(self):
        # Refuse CORS "simple" requests: a page elsewhere on the network can send text/plain
        # without a preflight, so JSON must be declared.
        if (self.headers.get("content-type") or "").split(";")[0].strip().lower() != "application/json":
            raise ValueError("content-type must be application/json")
        n = int(self.headers.get("content-length") or 0)
        if n > (1 << 20):
            raise ValueError("body too large")
        return json.loads(self.rfile.read(n) or b"{}")

    def route(self, method):
        url = urlparse(self.path)
        parts = [p for p in url.path.split("/") if p]
        q = parse_qs(url.query)
        try:
            if parts == ["healthz"] and method == "GET":
                return self.send(200, healthz())
            ok, why = authorise(self.headers.get("authorization"), RUNNER_TOKEN)
            if not ok:
                if why == "unconfigured":
                    return self.send(503, {"error": "runner token not configured: set UNSLOTH_RUNNER_TOKEN; all requests are refused"})
                return self.send(401, {"error": "bearer token required"})
            if parts == ["v1", "capabilities"] and method == "GET":
                return self.send(200, capabilities())
            if parts == ["v1", "jobs"]:
                if method == "GET":
                    return self.send(200, {"jobs": [describe(i) for i in list_ids()[:100]]})
                if method == "POST":
                    status, body = submit(self.body())
                    return self.send(status, body)
            if len(parts) >= 3 and parts[:2] == ["v1", "jobs"]:
                jid = parts[2]
                if not JOB_ID_RE.match(jid) or read_job(jid) is None:
                    return self.send(404, {"error": "unknown job", "id": jid})
                if len(parts) == 3 and method == "GET":
                    return self.send(200, {**describe(jid), "job": read_job(jid)})
                if parts[3:] == ["log"] and method == "GET":
                    n = max(1, min(int(q.get("lines", ["60"])[0]), MAX_LOG_LINES))
                    lines = (safe_read(os.path.join(job_dir(jid), "job.log"), 4 << 20) or "").splitlines()
                    return self.send(200, {"id": jid, "lines": lines[-n:], "total_lines": len(lines)})
                if parts[3:] == ["artefacts"] and method == "GET":
                    raw = safe_read(os.path.join(job_dir(jid), "manifest.json"))
                    state, _ = job_state(jid)
                    if raw is None:
                        return self.send(200, {"id": jid, "state": state, "complete": False, "artefacts": []})
                    m = json.loads(raw)
                    return self.send(200, {"id": jid, "state": state, "complete": True,
                                           "result_dir": f"jobs/{jid}/result", "artefacts": m["artefacts"]})
                if parts[3:] == ["cancel"] and method == "POST":
                    status, body = cancel(jid)
                    return self.send(status, body)
            return self.send(404, {"error": "not found"})
        except (ValueError, json.JSONDecodeError) as exc:
            return self.send(400, {"error": str(exc)})
        except Exception as exc:  # never let a handler bug take the control plane down
            return self.send(500, {"error": f"{type(exc).__name__}: {exc}"})

    def do_GET(self):
        self.route("GET")

    def do_POST(self):
        self.route("POST")


def main():
    os.makedirs(jobs_dir(), exist_ok=True)
    try:
        reconcile()
    except Exception as exc:  # serving the control plane matters more than tidying old state
        print(f"unsloth-runner: reconcile failed ({type(exc).__name__}: {exc}); serving anyway", file=sys.stderr, flush=True)
    bind = os.environ.get("UNSLOTH_RUNNER_BIND", "0.0.0.0")
    port = int(os.environ.get("UNSLOTH_RUNNER_PORT", "9891"))
    if not RUNNER_TOKEN:
        print("unsloth-runner: UNSLOTH_RUNNER_TOKEN is unset or empty; refusing every request except /healthz "
              "until it is set (fail closed)", file=sys.stderr, flush=True)
    if not ASSIGNED_GPU:
        print("unsloth-runner: no UNSLOTH_GPU_UUID; the compose file should have refused to start", file=sys.stderr, flush=True)
    srv = ThreadingHTTPServer((bind, port), Handler)
    print(f"unsloth-runner listening on {bind}:{port} root={ROOT} python={PYTHON}", flush=True)
    srv.serve_forever()


if __name__ == "__main__":
    sys.exit(main())
