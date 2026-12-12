"""Lifecycle and confinement tests for the Unsloth sidecar job runner, run with a stub interpreter (no GPU, no image).

    python3 -I tests/unsloth/test_runner.py -v

They cover the runner's own contract (ADR-2232): confined script paths, idempotent submit, queueing
under a concurrency cap, manifest-only-after-validation, per-job cancel, honest `lost` after restart,
the free-space floor on every volume, the offline option, and the bearer gate. They do not, and cannot,
show that Unsloth trains or exports anything; that needs the built image and a GPU.
"""
import importlib.util
import json
import os
import sys
import tempfile
import threading
import time
import unittest
import urllib.error
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
RUNNER = os.path.join(HERE, "..", "..", "unsloth-sidecar", "runner", "unsloth_runner.py")
ENV_KEYS = ("UNSLOTH_RUNNER_ROOT", "UNSLOTH_PYTHON", "UNSLOTH_MIN_FREE_GIB", "UNSLOTH_RUNNER_VERSIONS",
            "UNSLOTH_MODELS_DIR", "HF_HOME", "UNSLOTH_MAX_CONCURRENT", "UNSLOTH_GPU_UUID",
            "NVIDIA_VISIBLE_DEVICES", "UNSLOTH_RUNNER_TOKEN")


def load(root, **env):
    for k in ENV_KEYS:
        os.environ.pop(k, None)
    os.environ.update({"UNSLOTH_RUNNER_ROOT": os.path.join(root, "exchange"), "UNSLOTH_PYTHON": sys.executable,
                       "UNSLOTH_MIN_FREE_GIB": "0", "UNSLOTH_RUNNER_VERSIONS": os.path.join(root, "v.json"),
                       "UNSLOTH_MODELS_DIR": os.path.join(root, "models"), "HF_HOME": os.path.join(root, "hf"),
                       **{k: str(v) for k, v in env.items()}})
    spec = importlib.util.spec_from_file_location("unsloth_runner_under_test", RUNNER)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


def wait_for(mod, jid, states, timeout=15):
    end = time.time() + timeout
    while time.time() < end:
        s, _ = mod.job_state(jid)
        if s in states:
            return s
        time.sleep(0.05)
    raise AssertionError(f"{jid} stuck in {mod.job_state(jid)[0]}, wanted {states}")


def clean_env():
    for k in ENV_KEYS:
        os.environ.pop(k, None)


class RunnerTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.base = self.tmp.name
        self.root = os.path.join(self.base, "exchange")
        os.makedirs(os.path.join(self.root, "inbox"))

    def tearDown(self):
        self.tmp.cleanup()
        clean_env()

    def script(self, name, body):
        path = os.path.join(self.root, "inbox", name)
        with open(path, "w") as fh:
            fh.write(body)
        return f"inbox/{name}"

    def test_success_writes_manifest_only_after_validation(self):
        r = load(self.base)
        s = self.script("ok.py", "import os;open(os.path.join(os.environ['UNSLOTH_JOB_DIR'],'adapter.json'),'w').write('{}')")
        status, body = r.submit({"script": s, "required_outputs": ["adapter.json"], "kind": "lora"})
        self.assertEqual(status, 202)
        wait_for(r, body["id"], {"succeeded"})
        with open(os.path.join(r.job_dir(body["id"]), "manifest.json")) as fh:
            manifest = json.load(fh)
        self.assertEqual(manifest["artefacts"][0]["name"], "adapter.json")
        self.assertEqual(len(manifest["artefacts"][0]["sha256"]), 64)

    def test_missing_required_output_fails_without_manifest(self):
        r = load(self.base)
        _, body = r.submit({"script": self.script("noout.py", "pass"), "required_outputs": ["model.gguf"]})
        wait_for(r, body["id"], {"failed"})
        self.assertFalse(os.path.exists(os.path.join(r.job_dir(body["id"]), "manifest.json")))
        self.assertIn("missing", r.describe(body["id"])["failure"])

    def test_empty_required_output_is_a_failure(self):
        r = load(self.base)
        s = self.script("empty.py", "import os;open(os.path.join(os.environ['UNSLOTH_JOB_DIR'],'m.gguf'),'w').close()")
        _, body = r.submit({"script": s, "required_outputs": ["m.gguf"]})
        wait_for(r, body["id"], {"failed"})

    def test_gpu_provenance_survives_nvidia_environment_rewrite(self):
        r = load(self.base, UNSLOTH_GPU_UUID="GPU-selected", NVIDIA_VISIBLE_DEVICES="void")
        self.assertEqual(r.capabilities()["assigned_gpu"], "GPU-selected")
        _, body = r.submit({"script": self.script("gpu.py", "pass")})
        wait_for(r, body["id"], {"succeeded"})
        self.assertEqual(r.read_job(body["id"])["gpu"], "GPU-selected")

    def test_job_environment_hides_the_runner_token_and_sets_job_variables(self):
        r = load(self.base, UNSLOTH_RUNNER_TOKEN="secret-token-for-test")
        body = ("import json,os\nd=os.environ['UNSLOTH_JOB_DIR']\n"
                "open(d+'/env.json','w').write(json.dumps({k:v for k,v in os.environ.items() if k.startswith(('UNSLOTH','HF_HUB'))}))\n")
        _, job = r.submit({"script": self.script("env.py", body), "required_outputs": ["env.json"],
                           "params": {"rank": 16}, "seed": 5})
        wait_for(r, job["id"], {"succeeded"})
        with open(os.path.join(r.job_dir(job["id"]), "result", "env.json")) as fh:
            seen = json.load(fh)
        self.assertNotIn("UNSLOTH_RUNNER_TOKEN", seen)
        self.assertEqual(json.loads(seen["UNSLOTH_PARAMS"]), {"rank": 16})
        self.assertEqual(seen["UNSLOTH_SEED"], "5")
        self.assertEqual(seen["UNSLOTH_MODELS_DIR"], os.path.join(self.base, "models"))
        self.assertNotIn("HF_HUB_OFFLINE", seen, "online by default")

    def test_offline_option_sets_the_hugging_face_switches_for_that_job_only(self):
        r = load(self.base)
        body = ("import json,os\nd=os.environ['UNSLOTH_JOB_DIR']\n"
                "open(d+'/env.json','w').write(json.dumps({k:os.environ.get(k) for k in ('HF_HUB_OFFLINE','TRANSFORMERS_OFFLINE','HF_DATASETS_OFFLINE')}))\n")
        s = self.script("offline.py", body)
        _, off = r.submit({"script": s, "required_outputs": ["env.json"], "offline": True})
        wait_for(r, off["id"], {"succeeded"})
        with open(os.path.join(r.job_dir(off["id"]), "result", "env.json")) as fh:
            self.assertEqual(set(json.load(fh).values()), {"1"})
        _, on = r.submit({"script": s, "required_outputs": ["env.json"]})
        self.assertNotEqual(on["id"], off["id"], "offline is part of the idempotency key")
        wait_for(r, on["id"], {"succeeded"})
        with open(os.path.join(r.job_dir(on["id"]), "result", "env.json")) as fh:
            self.assertEqual(set(json.load(fh).values()), {None})
        self.assertEqual(r.submit({"script": s, "offline": "yes"})[0], 400)

    def test_local_finalisation_never_appears_lost(self):
        r = load(self.base)
        entered, release = threading.Event(), threading.Event()
        original = r.finalise

        def delayed(jid, code):
            entered.set()
            release.wait(5)
            original(jid, code)
        r.finalise = delayed
        _, body = r.submit({"script": self.script("finalise.py", "pass")})
        try:
            self.assertTrue(entered.wait(3))
            self.assertEqual(r.job_state(body["id"])[0], "running")
        finally:
            release.set()
        wait_for(r, body["id"], {"succeeded"})

    def test_verbose_job_rotates_logs_and_retains_latest_output(self):
        r = load(self.base)
        r.MAX_LOG_BYTES = 65536
        s = self.script("verbose.py", "import sys\nsys.stdout.write('x' * (5 * 65536) + '\\nFINAL-MARKER\\n')\n")
        _, body = r.submit({"script": s})
        wait_for(r, body["id"], {"succeeded"})
        d = r.job_dir(body["id"])
        for name in ("job.log", "job.log.1"):
            self.assertLessEqual(os.path.getsize(os.path.join(d, name)), r.MAX_LOG_BYTES)
        with open(os.path.join(d, "job.log"), "rb") as fh:
            self.assertTrue(fh.read().endswith(b"FINAL-MARKER\n"))

    def test_small_log_messages_are_visible_while_the_job_runs(self):
        r = load(self.base)
        _, body = r.submit({"script": self.script("progress.py", "import time\nprint('READY', flush=True)\ntime.sleep(30)\n")})
        try:
            deadline, text = time.time() + 3, ""
            while time.time() < deadline:
                text = r.safe_read(os.path.join(r.job_dir(body["id"]), "job.log")) or ""
                if "READY" in text:
                    break
                time.sleep(0.05)
            self.assertIn("READY", text)
            self.assertEqual(r.job_state(body["id"])[0], "running")
        finally:
            r.cancel(body["id"])

    def test_idempotent_submit_returns_same_job(self):
        r = load(self.base)
        s = self.script("same.py", "pass")
        _, a = r.submit({"script": s, "seed": 7})
        status, b = r.submit({"script": s, "seed": 7})
        self.assertEqual((status, b["id"], b["duplicate"]), (200, a["id"], True))
        _, c = r.submit({"script": s, "seed": 8})
        self.assertNotEqual(c["id"], a["id"])
        status, d = r.submit({"script": s, "seed": 7, "rerun": True})
        self.assertEqual(status, 202)
        self.assertNotEqual(d["id"], a["id"])

    def test_concurrency_cap_queues_second_job(self):
        r = load(self.base, UNSLOTH_MAX_CONCURRENT=1)
        slow = self.script("slow.py", "import time;time.sleep(30)")
        _, a = r.submit({"script": slow, "seed": 1})
        _, b = r.submit({"script": slow, "seed": 2})
        wait_for(r, a["id"], {"running"})
        self.assertEqual(r.job_state(b["id"])[0], "queued")
        r.cancel(a["id"])
        wait_for(r, b["id"], {"running"})
        r.cancel(b["id"])

    def test_default_concurrency_is_one(self):
        self.assertEqual(load(self.base).MAX_CONCURRENT, 1)

    def test_cancel_touches_only_the_addressed_job(self):
        r = load(self.base, UNSLOTH_MAX_CONCURRENT=2)
        slow = self.script("slow2.py", "import time;time.sleep(30)")
        _, a = r.submit({"script": slow, "seed": 1})
        _, b = r.submit({"script": slow, "seed": 2})
        wait_for(r, a["id"], {"running"})
        wait_for(r, b["id"], {"running"})
        r.cancel(a["id"])
        self.assertEqual(r.job_state(a["id"])[0], "cancelled")
        self.assertEqual(r.job_state(b["id"])[0], "running")
        self.assertTrue(os.path.exists(os.path.join(r.job_dir(a["id"]), "job.json")), "receipt preserved")
        r.cancel(b["id"])

    def test_restart_reports_interrupted_job_as_lost_and_never_reruns(self):
        r = load(self.base)
        _, a = r.submit({"script": self.script("orphan.py", "pass")})
        wait_for(r, a["id"], {"failed", "succeeded"})
        d = r.job_dir(a["id"])
        os.remove(os.path.join(d, "exit_code"))  # simulate a kill before completion was recorded
        with open(os.path.join(d, "pid"), "w") as fh:
            fh.write("999999 1")  # a pid whose start time cannot match
        r2 = load(self.base)
        r2.reconcile()
        self.assertEqual(r2.job_state(a["id"])[0], "lost")
        self.assertIn("not resubmitted", r2.describe(a["id"])["failure"])


class ConfinementTest(unittest.TestCase):
    """Script and input paths stay inside <root>; nothing outside it is ever read or executed."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.base = self.tmp.name
        self.root = os.path.join(self.base, "exchange")
        os.makedirs(os.path.join(self.root, "inbox"))
        self.outside = os.path.join(self.base, "outside.py")
        with open(self.outside, "w") as fh:
            fh.write("print('escaped')\n")
        self.r = load(self.base)

    def tearDown(self):
        self.tmp.cleanup()
        clean_env()

    def refused(self, spec, fragment=None):
        status, body = self.r.submit(spec)
        self.assertEqual(status, 400, body)
        if fragment:
            self.assertIn(fragment, body["error"])
        self.assertEqual(self.r.list_ids(), [], "a refused submission creates no job")

    def write(self, rel, text="pass\n"):
        with open(os.path.join(self.root, rel), "w") as fh:
            fh.write(text)

    def test_parent_traversal_and_absolute_paths_refused(self):
        self.refused({"script": "../outside.py"}, "escapes")
        self.refused({"script": "inbox/../../outside.py"}, "escapes")
        self.refused({"script": self.outside}, "escapes")
        self.refused({"script": "/etc/passwd"}, "escapes")
        self.refused({"script": "inbox/ok.py\x00.txt"}, "NUL")

    def test_symlinked_script_refused(self):
        os.symlink(self.outside, os.path.join(self.root, "inbox", "link.py"))
        self.refused({"script": "inbox/link.py"}, "symbolic link")

    def test_script_through_a_symlinked_directory_refused(self):
        os.symlink(self.base, os.path.join(self.root, "inbox", "up"))
        self.refused({"script": "inbox/up/outside.py"}, "symbolic link")

    def test_inputs_are_confined_too(self):
        self.write("inbox/ok.py")
        os.symlink(self.outside, os.path.join(self.root, "inbox", "data.jsonl"))
        self.refused({"script": "inbox/ok.py", "inputs": ["inbox/data.jsonl"]}, "symbolic link")
        self.refused({"script": "inbox/ok.py", "inputs": ["../outside.py"]}, "escapes")
        self.refused({"script": "inbox/ok.py", "inputs": ["inbox/missing.jsonl"]}, "not found")

    def test_required_output_escape_refused(self):
        self.write("inbox/ok.py")
        self.refused({"script": "inbox/ok.py", "required_outputs": ["../x"]}, "escapes")
        self.refused({"script": "inbox/ok.py", "required_outputs": ["/x"]}, "escapes")

    def test_only_python_files_outside_jobs_are_runnable(self):
        self.write("inbox/run.sh", "echo hi\n")
        self.refused({"script": "inbox/run.sh"}, ".py")
        os.makedirs(os.path.join(self.root, "jobs", "other"))
        self.write("jobs/other/x.py")
        self.refused({"script": "jobs/other/x.py"}, "jobs/")

    def test_malformed_requests_are_400_not_500(self):
        for spec in ({}, {"script": 5}, {"script": "inbox/a.py", "args": "x"}, {"script": "inbox/a.py", "args": [1]},
                     {"script": "inbox/a.py", "seed": "1"}, {"script": "inbox/a.py", "params": []},
                     {"script": "inbox/a.py", "min_free_gib": -1}, {"script": "inbox/a.py", "args": ["a"] * 65},
                     {"script": "inbox/a.py", "idempotency_key": "../x"}, ["not", "an", "object"]):
            self.assertEqual(self.r.submit(spec)[0], 400, spec)

    def test_launch_refuses_a_script_swapped_after_submission(self):
        self.write("inbox/swap.py")
        r = load(self.base, UNSLOTH_MAX_CONCURRENT=0)  # nothing starts, so the job stays queued
        status, body = r.submit({"script": "inbox/swap.py"})
        self.assertEqual(status, 202)
        self.assertEqual(r.job_state(body["id"])[0], "queued")
        self.write("inbox/swap.py", "print('swapped')\n")
        r.launch(body["id"])
        self.assertEqual(r.job_state(body["id"])[0], "failed")
        self.assertIn("changed after submission", r.describe(body["id"])["failure"])


class StrayDirectoryTest(unittest.TestCase):
    """A directory under jobs/ without a regular job.json is not a job and must never stall the runner."""

    def tearDown(self):
        clean_env()

    def test_a_stray_directory_neither_crashes_reconcile_nor_blocks_submission(self):
        with tempfile.TemporaryDirectory() as tmp:
            os.makedirs(os.path.join(tmp, "exchange", "inbox"))
            os.makedirs(os.path.join(tmp, "exchange", "jobs", "stray", "result"))   # crash before job.json
            os.makedirs(os.path.join(tmp, "exchange", "jobs", "linked"))
            os.symlink("/etc/hostname", os.path.join(tmp, "exchange", "jobs", "linked", "job.json"))
            with open(os.path.join(tmp, "exchange", "inbox", "ok.py"), "w") as fh:
                fh.write("print('fine')\n")
            r = load(tmp)
            r.reconcile()
            self.assertEqual(r.list_ids(), [])
            status, body = r.submit({"script": "inbox/ok.py"})
            self.assertEqual(status, 202)
            wait_for(r, body["id"], {"succeeded"})
            self.assertEqual(r.list_ids(), [body["id"]])
            self.assertTrue(all(j is not None for j in [r.describe(i) for i in r.list_ids()]))


class ReviewFixesTest(unittest.TestCase):
    """Cross-vendor review findings 2 to 5 (stalls, symlinked outputs, cancel race, launch-time floor)."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.base = self.tmp.name
        self.root = os.path.join(self.base, "exchange")
        os.makedirs(os.path.join(self.root, "inbox"))

    def tearDown(self):
        self.tmp.cleanup()
        clean_env()

    def script(self, name, body):
        with open(os.path.join(self.root, "inbox", name), "w") as fh:
            fh.write(body)
        return f"inbox/{name}"

    def test_required_output_through_a_symlinked_directory_fails(self):
        r = load(self.base)
        outside = os.path.join(self.base, "outside")
        os.makedirs(outside)
        with open(os.path.join(outside, "passwd"), "w") as fh:
            fh.write("data")
        s = self.script("link.py", "import os\nos.symlink(%r, os.path.join(os.environ['UNSLOTH_JOB_DIR'], 'out'))\n" % outside)
        _, body = r.submit({"script": s, "required_outputs": ["out/passwd"]})
        wait_for(r, body["id"], {"failed"})
        self.assertFalse(os.path.exists(os.path.join(r.job_dir(body["id"]), "manifest.json")))

    def test_non_numeric_exit_code_is_a_failure_not_a_crash(self):
        r = load(self.base)
        _, body = r.submit({"script": self.script("ok.py", "pass")})
        wait_for(r, body["id"], {"succeeded"})
        with open(os.path.join(r.job_dir(body["id"]), "exit_code"), "w") as fh:
            fh.write("garbage")
        self.assertEqual(r.job_state(body["id"])[0], "failed")
        r.reconcile()  # must not raise
        self.assertEqual(r.submit({"script": self.script("ok2.py", "print(2)")})[0], 202)

    def test_unopenable_log_fails_the_job_instead_of_stalling_the_queue(self):
        r = load(self.base, UNSLOTH_MAX_CONCURRENT=0)
        _, body = r.submit({"script": self.script("a.py", "pass")})
        os.symlink("/etc/hostname", os.path.join(r.job_dir(body["id"]), "job.log"))  # O_NOFOLLOW refuses it
        r.launch(body["id"])
        self.assertEqual(r.job_state(body["id"])[0], "failed")
        self.assertIn("log", r.describe(body["id"])["failure"])

    def test_finalise_without_a_receipt_neither_raises_nor_skips_scheduling(self):
        r = load(self.base)
        r.finalise("nosuchjob", 0)  # no job.json: must not raise TypeError
        calls = []
        r.schedule = lambda: calls.append(1)

        class Proc:
            def wait(self):
                return 0

        class Reader:
            def join(self, timeout=None):
                pass
        os.makedirs(os.path.join(r.jobs_dir(), "ghost"))
        r.reap("ghost", Proc(), Reader())
        self.assertEqual(calls, [1], "the queue is still scheduled")

    def test_cancel_during_a_launch_in_progress_leaves_no_live_process(self):
        r = load(self.base, UNSLOTH_MAX_CONCURRENT=0)
        _, body = r.submit({"script": self.script("slow.py", "import time;time.sleep(30)")})
        jid = body["id"]
        original = r.read_job
        entered, proceed = threading.Event(), threading.Event()

        def slow_read(j):
            job = original(j)
            if threading.current_thread().name == "launcher":
                entered.set()
                proceed.wait(5)
            return job
        r.read_job = slow_read
        t = threading.Thread(target=lambda: r.launch(jid), name="launcher")
        t.start()
        self.assertTrue(entered.wait(3))
        result = []
        c = threading.Thread(target=lambda: result.append(r.cancel(jid)))
        c.start()
        time.sleep(0.3)
        self.assertTrue(c.is_alive(), "cancel waits for the launch instead of racing it")
        proceed.set()
        t.join(5)
        c.join(15)
        self.assertEqual(r.job_state(jid)[0], "cancelled")
        pid_raw = r.safe_read(os.path.join(r.job_dir(jid), "pid"))
        pid, start = pid_raw.split()
        self.assertNotEqual(r.proc_starttime(int(pid)), start, "the started process was killed by the cancel")

    def test_a_job_cancelled_before_launch_never_starts(self):
        r = load(self.base, UNSLOTH_MAX_CONCURRENT=0)
        _, body = r.submit({"script": self.script("never.py", "pass")})
        r.cancel(body["id"])
        r.launch(body["id"])
        self.assertFalse(os.path.exists(os.path.join(r.job_dir(body["id"]), "pid")))
        self.assertEqual(r.job_state(body["id"])[0], "cancelled")

    def test_a_queued_job_is_refused_at_launch_when_the_disk_has_filled(self):
        r = load(self.base, UNSLOTH_MAX_CONCURRENT=0)
        _, body = r.submit({"script": self.script("a.py", "pass")})
        r.MIN_FREE_GIB = 50.0
        r.free_gib = lambda path: 1.0
        r.launch(body["id"])
        self.assertEqual(r.job_state(body["id"])[0], "failed")
        self.assertIn("insufficient free storage", r.describe(body["id"])["failure"])
        self.assertFalse(os.path.exists(os.path.join(r.job_dir(body["id"]), "pid")))


class ReviewTwoTest(unittest.TestCase):
    """Second review: malformed state, ./jobs bypass, signal kills, private script copy, input re-hash."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.base = self.tmp.name
        self.root = os.path.join(self.base, "exchange")
        os.makedirs(os.path.join(self.root, "inbox"))

    def tearDown(self):
        self.tmp.cleanup()
        clean_env()

    def script(self, name, body):
        with open(os.path.join(self.root, "inbox", name), "w") as fh:
            fh.write(body)
        return f"inbox/{name}"

    def seed(self, name, receipt=None, **files):
        d = os.path.join(self.root, "jobs", name)
        os.makedirs(os.path.join(d, "result"))
        with open(os.path.join(d, "job.json"), "w") as fh:
            fh.write(receipt if receipt is not None else "{}")
        for fname, text in files.items():
            with open(os.path.join(d, fname), "w") as fh:
                fh.write(text)
        return d

    def test_malformed_job_state_never_stops_the_runner_serving(self):
        self.seed("empty-receipt")                                         # {}: KeyError at launch
        self.seed("junk-pid", receipt='{"submitted_at": "x"}', pid="abc 1")
        self.seed("junk-numbers", receipt=json.dumps({"script": "inbox/ok.py", "script_sha256": "0" * 64,
                                                     "min_free_gib": "lots", "submitted_at": "yesterday", "args": []}))
        self.seed("no-sha", receipt=json.dumps({"script": "inbox/ok.py", "args": [], "seed": 0, "params": {}}))
        self.seed("list-receipt", receipt="[1, 2]")
        r = load(self.base)
        self.script("ok.py", "print('fine')")
        r.reconcile()                                                      # must not raise
        for name in ("empty-receipt", "junk-numbers", "no-sha"):
            self.assertEqual(r.job_state(name)[0], "failed", name)
            self.assertTrue(r.describe(name)["failure"], name)
        self.assertEqual(r.job_state("junk-pid")[0], "lost")
        status, body = r.submit({"script": "inbox/ok.py"})                 # other jobs still run
        self.assertEqual(status, 202)
        wait_for(r, body["id"], {"succeeded"})
        self.assertTrue(isinstance(r.list_ids(), list))
        r.capabilities()
        r.healthz()

    def test_main_serves_even_if_reconcile_raises(self):
        r = load(self.base)

        def boom():
            raise RuntimeError("reconcile exploded")
        r.reconcile = boom

        class Stop(Exception):
            pass

        class Srv:
            def __init__(self, *a):
                pass

            def serve_forever(self):
                raise Stop()
        r.ThreadingHTTPServer = Srv
        with self.assertRaises(Stop):  # reached serve_forever
            r.main()

    def test_dot_slash_jobs_paths_are_refused_at_submit_and_launch(self):
        os.makedirs(os.path.join(self.root, "jobs", "other", "result"))
        with open(os.path.join(self.root, "jobs", "other", "result", "x.py"), "w") as fh:
            fh.write("pass\n")
        r = load(self.base, UNSLOTH_MAX_CONCURRENT=0)
        for rel in ("./jobs/other/result/x.py", "inbox/./../jobs/other/result/x.py", "jobs/other/result/x.py"):
            self.assertEqual(r.submit({"script": rel})[0], 400, rel)
        # a receipt written by another party that names such a script is refused at launch
        self.seed("forged", receipt=json.dumps({
            "script": "./jobs/other/result/x.py", "script_sha256": r.sha256_file(os.path.join(self.root, "jobs", "other", "result", "x.py")),
            "args": [], "seed": 0, "params": {}, "inputs": {}, "min_free_gib": 0, "submitted_at": 1,
            "required_outputs": [], "versions": {}, "offline": False, "gpu": None}))
        r.launch("forged")
        self.assertEqual(r.job_state("forged")[0], "failed")
        self.assertIn("jobs", r.describe("forged")["failure"])

    def test_a_signal_killed_job_says_so(self):
        r = load(self.base)
        _, body = r.submit({"script": self.script("kill.py", "import os,signal\nos.kill(os.getpid(), signal.SIGKILL)\n")})
        wait_for(r, body["id"], {"failed"})
        d = r.describe(body["id"])
        self.assertEqual(d["exit_code"], -9)
        self.assertIn("SIGKILL", d["failure"])
        self.assertIn("out of memory", d["failure"])

    def test_the_script_runs_as_a_private_copy_so_the_inbox_is_not_on_sys_path(self):
        r = load(self.base)
        with open(os.path.join(self.root, "inbox", "json.py"), "w") as fh:  # would shadow the stdlib module
            fh.write("SHADOW = True\n")
        s = self.script("train.py", "import json, os, sys\nassert not hasattr(json, 'SHADOW'), 'inbox shadowed json'\n"
                                    "open(os.path.join(os.environ['UNSLOTH_JOB_DIR'],'p.txt'),'w').write(os.path.basename(sys.argv[0]))\n")
        _, body = r.submit({"script": s, "required_outputs": ["p.txt"]})
        wait_for(r, body["id"], {"succeeded", "failed"})
        self.assertEqual(r.job_state(body["id"])[0], "succeeded", r.safe_read(os.path.join(r.job_dir(body["id"]), "job.log")))

    def test_inputs_are_rehashed_at_launch(self):
        r = load(self.base, UNSLOTH_MAX_CONCURRENT=0)
        with open(os.path.join(self.root, "inbox", "data.jsonl"), "w") as fh:
            fh.write("one\n")
        _, body = r.submit({"script": self.script("a.py", "pass"), "inputs": ["inbox/data.jsonl"]})
        with open(os.path.join(self.root, "inbox", "data.jsonl"), "w") as fh:
            fh.write("two\n")
        r.launch(body["id"])
        self.assertEqual(r.job_state(body["id"])[0], "failed")
        self.assertIn("changed after submission", r.describe(body["id"])["failure"])


class StorageTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        os.makedirs(os.path.join(self.tmp.name, "exchange", "inbox"))
        with open(os.path.join(self.tmp.name, "exchange", "inbox", "x.py"), "w") as fh:
            fh.write("pass\n")

    def tearDown(self):
        self.tmp.cleanup()
        clean_env()

    def test_insufficient_storage_rejected_and_names_every_volume(self):
        r = load(self.tmp.name, UNSLOTH_MIN_FREE_GIB=10**9)
        status, body = r.submit({"script": "inbox/x.py"})
        self.assertEqual(status, 507)
        self.assertEqual(set(body["volumes"]), {"exchange", "models", "hf_cache"})

    def test_the_floor_applies_to_each_volume_not_just_the_exchange(self):
        r = load(self.tmp.name)
        r.MIN_FREE_GIB = 50.0
        r.free_gib = lambda path: 5.0 if path == r.HF_HOME else 500.0
        status, body = r.submit({"script": "inbox/x.py"})
        self.assertEqual((status, set(body["volumes"])), (507, {"hf_cache"}))
        r.free_gib = lambda path: 5.0 if path == r.MODELS_DIR else 500.0
        status, body = r.submit({"script": "inbox/x.py"})
        self.assertEqual((status, set(body["volumes"])), (507, {"models"}))
        r.free_gib = lambda path: 500.0
        self.assertEqual(r.submit({"script": "inbox/x.py"})[0], 202)

    def test_a_per_request_floor_can_only_raise_the_default(self):
        r = load(self.tmp.name)
        self.assertEqual(r.submit({"script": "inbox/x.py", "min_free_gib": 10**9})[0], 507)

    def test_an_unmeasurable_volume_fails_closed(self):
        r = load(self.tmp.name)

        def broken(path):
            raise OSError(5, "I/O error")
        r.free_gib = broken
        status, body = r.submit({"script": "inbox/x.py"})
        self.assertEqual(status, 507)
        self.assertTrue(all(v["free_gib"] is None for v in body["volumes"].values()))


class VramTest(unittest.TestCase):
    def tearDown(self):
        clean_env()

    def test_vram_comes_from_the_pinned_gpu_only(self):
        with tempfile.TemporaryDirectory() as tmp:
            r = load(tmp, UNSLOTH_GPU_UUID="GPU-1234-abcd")
            calls = []

            class Done:
                stdout = "24576, 20000, 4576\n"

            def fake_run(cmd, **kw):
                calls.append(cmd)
                return Done()
            r.subprocess.run = fake_run
            self.assertEqual(r.vram(), {"total_mib": 24576, "free_mib": 20000, "used_mib": 4576})
            self.assertEqual(calls[0][1:3], ["-i", "GPU-1234-abcd"])
            self.assertEqual(r.healthz()["vram"]["free_mib"], 20000)

    def test_a_hostile_gpu_value_is_never_passed_to_nvidia_smi(self):
        with tempfile.TemporaryDirectory() as tmp:
            r = load(tmp, UNSLOTH_GPU_UUID="--query-gpu=name;whoami")
            r.subprocess.run = lambda *a, **k: self.fail("nvidia-smi must not run")
            self.assertIsNone(r.vram())
            self.assertEqual(r.gpu_inventory(), [])

    def test_no_nvidia_smi_means_null_not_an_error(self):
        with tempfile.TemporaryDirectory() as tmp:
            r = load(tmp, UNSLOTH_GPU_UUID="GPU-1234")

            def missing(*a, **k):
                raise FileNotFoundError("nvidia-smi")
            r.subprocess.run = missing
            self.assertIsNone(r.vram())
            self.assertTrue(r.healthz()["ok"])


class AuthTest(unittest.TestCase):
    """Bearer-token gate on the control plane. Fails closed when no token is configured."""

    TOKEN = "unit-test-token-not-a-secret"

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.r = load(self.tmp.name)

    def tearDown(self):
        self.tmp.cleanup()
        clean_env()

    def test_pure_check(self):
        self.assertEqual(self.r.authorise("Bearer " + self.TOKEN, self.TOKEN), (True, None))
        self.assertEqual(self.r.authorise(None, self.TOKEN)[0], False)
        self.assertEqual(self.r.authorise("Bearer wrong", self.TOKEN)[0], False)
        self.assertEqual(self.r.authorise("Basic " + self.TOKEN, self.TOKEN)[0], False)
        self.assertEqual(self.r.authorise("Bearer é", self.TOKEN)[0], False)  # non-ASCII must not raise
        for tok in ("", None):
            self.assertEqual(self.r.authorise("Bearer " + self.TOKEN, tok)[0], False)
            self.assertEqual(self.r.authorise("Bearer ", tok)[0], False)
            self.assertEqual(self.r.authorise(None, tok)[0], False)

    def test_token_read_from_environment(self):
        self.assertEqual(self.r.RUNNER_TOKEN, "")
        self.assertEqual(load(self.tmp.name, UNSLOTH_RUNNER_TOKEN="  " + self.TOKEN + "  ").RUNNER_TOKEN, self.TOKEN)

    def serve(self, token):
        self.r.RUNNER_TOKEN = token
        srv = self.r.ThreadingHTTPServer(("127.0.0.1", 0), self.r.Handler)
        threading.Thread(target=srv.serve_forever, daemon=True).start()
        self.addCleanup(srv.server_close)
        self.addCleanup(srv.shutdown)
        return "http://127.0.0.1:%d" % srv.server_address[1]

    def request(self, base, method, path, auth=None, body=None, content_type="application/json"):
        headers = {"content-type": content_type}
        if auth is not None:
            headers["authorization"] = auth
        req = urllib.request.Request(base + path, method=method, headers=headers,
                                     data=json.dumps(body).encode() if body is not None else None)
        try:
            with urllib.request.urlopen(req, timeout=10) as res:
                return res.status, json.loads(res.read())
        except urllib.error.HTTPError as e:
            return e.code, json.loads(e.read())

    def test_http_gate(self):
        base = self.serve(self.TOKEN)
        auth = "Bearer " + self.TOKEN
        spec = {"script": "../nope.py"}  # reaches submit() and is refused there with 400, proving auth passed
        self.assertEqual(self.request(base, "POST", "/v1/jobs", body=spec)[0], 401)
        self.assertEqual(self.request(base, "POST", "/v1/jobs", "Bearer wrong", spec)[0], 401)
        self.assertEqual(self.request(base, "GET", "/v1/jobs")[0], 401)
        self.assertEqual(self.request(base, "GET", "/v1/capabilities")[0], 401)
        self.assertEqual(self.request(base, "GET", "/v1/jobs/x")[0], 401)
        self.assertEqual(self.request(base, "POST", "/v1/jobs", auth, spec)[0], 400)
        self.assertEqual(self.request(base, "GET", "/v1/jobs", auth)[0], 200)
        self.assertEqual(self.request(base, "GET", "/v1/jobs/nope", auth)[0], 404)
        # a text/plain POST is a CORS "simple request": refused even with the token
        self.assertEqual(self.request(base, "POST", "/v1/jobs", auth, spec, content_type="text/plain")[0], 400)
        health = self.request(base, "GET", "/healthz")
        self.assertEqual(health[0], 200)
        self.assertEqual(set(health[1]), {"ok", "token_configured", "vram"})

    def test_http_job_round_trip(self):
        base = self.serve(self.TOKEN)
        auth = "Bearer " + self.TOKEN
        root = self.r.ROOT
        os.makedirs(os.path.join(root, "inbox"), exist_ok=True)
        with open(os.path.join(root, "inbox", "hello.py"), "w") as fh:
            fh.write("import os\nprint('hello-from-job')\nopen(os.environ['UNSLOTH_JOB_DIR']+'/out.json','w').write('{}')\n")
        status, job = self.request(base, "POST", "/v1/jobs", auth,
                                   {"script": "inbox/hello.py", "required_outputs": ["out.json"]})
        self.assertEqual(status, 202)
        wait_for(self.r, job["id"], {"succeeded"})
        self.assertEqual(self.request(base, "GET", f"/v1/jobs/{job['id']}", auth)[1]["state"], "succeeded")
        log = self.request(base, "GET", f"/v1/jobs/{job['id']}/log?lines=5", auth)[1]
        self.assertIn("hello-from-job", log["lines"])
        arte = self.request(base, "GET", f"/v1/jobs/{job['id']}/artefacts", auth)[1]
        self.assertTrue(arte["complete"])
        self.assertEqual(arte["artefacts"][0]["name"], "out.json")
        self.assertEqual(self.request(base, "POST", f"/v1/jobs/{job['id']}/cancel", auth)[1]["note"], "already terminal")
        self.assertEqual([j["id"] for j in self.request(base, "GET", "/v1/jobs", auth)[1]["jobs"]], [job["id"]])

    def test_http_fails_closed_when_unset(self):
        for token in ("", None):
            base = self.serve(token)
            for auth in (None, "Bearer ", "Bearer anything"):
                status, body = self.request(base, "POST", "/v1/jobs", auth, {"script": "x.py"})
                self.assertEqual(status, 503)
                self.assertIn("UNSLOTH_RUNNER_TOKEN", body["error"])
            self.assertEqual(self.request(base, "GET", "/healthz")[1]["token_configured"], False)


if __name__ == "__main__":
    unittest.main()
