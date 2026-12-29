"""The seam to OpenCode, with a program in its place that behaves badly."""

import concurrent.futures
import dataclasses
import json
import pathlib
import sys
import tempfile
import threading
import time
import unittest
from unittest import mock

from studio import processes, roles, settings, worker
from studio.tests import fakes

PROGRAM = '''
import json, pathlib, sys, time
prompt = sys.stdin.buffer.read().decode("utf-8")
notes = pathlib.Path("notes.txt")
notes.write_text((notes.read_text() if notes.exists() else "") + ascii((sys.argv[1:], prompt)) + "\\n")
def tell(kind, **part):
    print(json.dumps({"type": kind, "sessionID": "ses_1", "part": part}), flush=True)
print("no json at all")
tell("step_finish", cost=0.25, tokens={"total": 10})
if "sleep" in prompt:
    time.sleep(60)
if "fail" in prompt:
    print("it is broken", file=sys.stderr)
    sys.exit(3)
tell("text", text="done")
if "ponder" in prompt:
    tell("step_finish", reason="length")
'''


class Fake(worker.OpenCode):
    """Starts the program above."""

    def _command(self, job, session):
        return [sys.executable, str(job.home / "program.py"), session]


class Turns(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = pathlib.Path(folder.name)
        (self.folder / "home").mkdir()
        (self.folder / "home" / "program.py").write_text(PROGRAM, "utf-8")
        for name in ("studio.settings.opencode_program", "studio.processes.agents"):
            patch = mock.patch(name, return_value=0)
            patch.start()
            self.addCleanup(patch.stop)

    def work(self, prompt, stop=None, **limits):
        chosen = settings.Settings(self.folder, {"default": "m"},
                                   dataclasses.replace(fakes.LIMITS, **limits))
        job = worker.Job("art", prompt, self.folder, self.folder / "home", ["art/*.px"],
                         stop or threading.Event())
        return Fake(chosen).work(job, lambda _: None)

    def test_a_good_turn(self):
        turn = self.work("--help me \u00e9\n\"now\"")
        self.assertEqual((turn.text, turn.session, turn.cost, turn.problem),
                         ("done", "ses_1", 0.25, ""))
        self.assertIn(ascii("--help me \u00e9\n\"now\""), (self.folder / "notes.txt").read_text())

    def test_a_silent_model_is_asked_to_go_on_in_its_session(self):
        turn = self.work("sleep", silent_seconds=1)
        self.assertEqual((turn.text, turn.problem), ("done", ""))
        self.assertEqual(turn.cost, 0.5)
        second = (self.folder / "notes.txt").read_text().splitlines()[1]
        self.assertIn("ses_1", second)
        self.assertIn(worker.GO_ON, second)

    def test_a_model_that_thinks_too_long_is_asked_for_small_steps(self):
        turn = self.work("ponder")
        self.assertEqual((turn.text, turn.problem), ("done", ""))
        self.assertIn(worker.SMALL_STEPS[:40], (self.folder / "notes.txt").read_text())

    def test_a_full_conversation_is_told(self):
        turn = worker.Turn()
        error = {"type": "error", "error": {"data": {"message": "Too many images were provided"}}}
        worker.understand(json.dumps(error).encode(), turn, lambda text: None)
        self.assertTrue(turn.full)

    def test_a_model_that_opencode_does_not_list_is_described(self):
        for name, facts in settings.load().unlisted.items():
            provider, model = name.split("/", 1)
            config = roles.config(roles.ROLES["art"], [], [], {name: facts})
            told = config["provider"][provider]["models"][model]
            self.assertEqual(told["cost"]["cache_read"], facts["cached"])
        with self.assertRaises(settings.SettingsError):
            settings._unlisted({"a/b": {"input": 1}})

    def test_the_wait_for_a_free_place_is_no_work(self):
        with mock.patch("studio.processes.agents", side_effect=[9, 0]):
            self.assertEqual(self.work("x", turn_minutes=0.06).problem, "")

    def test_whoever_waits_for_a_free_place_can_be_stopped(self):
        jobs = [worker.Job("art", "x", self.folder, self.folder / name, [], threading.Event())
                for name in ("one", "two")]
        workers = Fake(settings.Settings(self.folder, {"default": "m"}, fakes.LIMITS))
        with mock.patch("studio.processes.agents", return_value=9), \
                concurrent.futures.ThreadPoolExecutor() as pool:
            one = pool.submit(workers.work, jobs[0], lambda _: None)
            time.sleep(1)
            two = pool.submit(workers.work, jobs[1], lambda _: None)
            time.sleep(1)
            jobs[1].stop.set()
            try:
                self.assertEqual(two.result(timeout=5).problem, "stopped")
                self.assertFalse(one.done())
            finally:
                jobs[0].stop.set()

    def test_failing_stopping_and_taking_too_long(self):
        self.assertIn("ended with 3: it is broken", self.work("fail").problem)
        self.assertEqual(self.work("sleep", turn_minutes=0.02).problem, "it took too long")
        stop = threading.Event()
        threading.Timer(1, stop.set).start()
        began = time.monotonic()
        self.assertEqual(self.work("sleep", stop).problem, "stopped")
        self.assertLess(time.monotonic() - began, 20)

    def test_a_worker_cannot_change_its_rules_and_gets_its_skills(self):
        self.work("x")
        config = self.folder / "home" / "config" / "opencode"
        rules = json.loads((config / "opencode.json").read_text("utf-8"))["permission"]
        self.assertEqual((rules["*"], rules["external_directory"]), ("deny", "deny"))
        self.assertNotIn("bash", rules)
        self.assertEqual(rules["edit"], {"*": "deny", "art/*.px": "allow"})
        self.assertEqual({path.name for path in (config / "skills").iterdir()},
                         set(roles.ROLES["art"].skills))

    def test_strange_events_are_no_accident(self):
        heard = []
        for line in (b"", b"[]", b"3", b'{"type":"text"}', b'{"type":"tool_use","part":{"tool":1}}',
                     b'{"type":"step_finish","part":{"cost":"x"}}', b"\xff\xfe"):
            worker.understand(line, worker.Turn(), heard.append)
        self.assertEqual(len(heard), 7)

    def test_the_environment_holds_nothing_of_the_person(self):
        with mock.patch.dict("os.environ", {"GH_TOKEN": "x", "FIREWORKS_API_KEY": "y"}):
            env = processes.environment(self.folder / "home")
        self.assertNotIn("GH_TOKEN", env)
        self.assertEqual(env["FIREWORKS_API_KEY"], "y")
        self.assertTrue(env["HOME"].startswith(str(self.folder)))


if __name__ == "__main__":
    unittest.main()
