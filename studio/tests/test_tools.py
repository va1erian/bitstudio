"""The tools of the workers: what they run, and what they refuse."""

import json
import pathlib
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

from studio import repo, settings, tools
from studio.tests import fakes

ROOT = settings.HERE.parent


class Asking(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = pathlib.Path(folder.name)
        self.tools = tools.Tools("no-such-rivet", self.folder)
        self.ran = []

    def remember(self, command):
        self.ran.append(command[1:])
        return {"type": "text", "text": "exit code 0"}

    def ask(self, name, **given):
        line = json.dumps({"id": 1, "method": "tools/call",
                           "params": {"name": name, "arguments": given}})
        return tools.answer(self.tools, line)["result"]

    def test_the_words_of_a_play(self):
        self.tools._run = self.remember
        self.ask("rivet", command="play", target="snes", script="smoke", shots=[30, 9])
        shot = self.folder / "shots"
        self.assertEqual(self.ran, [[
            "test", ".", "--target", "snes", "--frames", "31", "--script", "play/smoke.keys",
            "--shot", f"30:{shot / 'snes_30.png'}", "--shot", f"9:{shot / 'snes_9.png'}"]])

    def test_what_fits_no_pattern_runs_nothing(self):
        self.tools._run = self.remember
        wrong = [
            {"command": "new"}, {}, {"command": ["check"]},
            {"command": "build", "target": "../x"},
            {"command": "test", "filter": "--target"}, {"command": "test", "filter": "a\0"}, {"command": "test", "watch": ["--shot"]},
            {"command": "test", "watch": "score"},
            {"command": "play", "script": "../../secret"}, {"command": "play", "shots": ["1:C:/x"]},
            {"command": "play", "shots": [-1]}, {"command": "play", "frames": True},
            {"command": "play", "frames": 10 ** 9}, {"command": "play", "shots": [1] * 9},
        ]
        for given in wrong:
            with self.subTest(given=given):
                self.assertTrue(self.ask("rivet", **given)["isError"])
        self.assertTrue(self.ask("px", names=["../hero"])["isError"])
        self.assertTrue(self.ask("bash", command="whoami")["isError"])
        self.assertEqual(self.ran, [])

    def test_what_was_made_of_a_deleted_drawing_goes_too(self):
        fakes.write(self.folder, dict.fromkeys((
            "gfx/a.png", "maps/a_up.map", "maps/a_own.map", "art/a_own.lay", "maps/ab.map",
            "maps/c.map", "gfx/c.png"), "x"))
        for name in ("a.px", "c.lay"):
            (self.folder / "art" / name).write_text("")
        tools.sweep(self.folder)
        left = {path.name for path in self.folder.rglob("*.*")}
        self.assertEqual(left, {"a_own.map", "a_own.lay", "ab.map", "c.png"})

    def test_empty_files_are_deleted(self):
        for name in ("art/a.lay", "reference/b.md", "art/c.px"):
            (self.folder / name).parent.mkdir(exist_ok=True)
            (self.folder / name).write_text("x" if "c" in name[4:5] else "")
        self.tools._run = self.remember
        self.ask("px")
        left = {path.name for path in self.folder.rglob("*.*")}
        self.assertEqual(left, {"b.md", "c.px"})

    def test_whatever_goes_wrong_is_answered_to_whoever_asked(self):
        with mock.patch.object(self.tools, "call", side_effect=ValueError("embedded null")):
            self.assertTrue(self.ask("rivet", command="check")["isError"])
        with mock.patch.object(self.tools, "call", side_effect=TypeError("odd")):
            line = '{"id": 7, "method": "tools/call", "params": {"name": "px"}}'
            self.assertEqual(tools.answer(self.tools, line)["id"], 7)

    def test_a_missing_program_is_an_answer(self):
        self.assertTrue(self.ask("rivet", command="check")["isError"])

    def test_nonsense_is_refused_and_the_server_goes_on(self):
        lines = ["{", "[]", "7", '{"id": 1}', '{"id": 2, "method": "no"}', '{"method": "note"}',
                 '{"id": 3, "method": "tools/call", "params": {"name": "px", "arguments": 5}}',
                 '{"id": 4, "method": "tools/call", "params": []}',
                 '{"id": 5, "method": "tools/list"}']
        done = subprocess.run(
            [sys.executable, "-P", str(settings.HERE / "tools.py"), "rivet", str(self.folder)],
            input="\n".join(lines).encode(), capture_output=True, check=True, timeout=60)
        said = [json.loads(line) for line in done.stdout.splitlines()]
        self.assertEqual(said[-1]["id"], 5)
        self.assertEqual([tool["name"] for tool in said[-1]["result"]["tools"]], ["rivet", "px"])
        self.assertEqual(done.stderr, b"")


class Really(unittest.TestCase):
    def test_a_play_shows_its_pictures(self):
        rivet = settings.rivet_program()
        with tempfile.TemporaryDirectory() as folder:
            project = pathlib.Path(folder) / "bricks"
            shutil.copytree(ROOT / "examples" / "bricks", project,
                            ignore=shutil.ignore_patterns("build"))
            said = tools.Tools(str(rivet), project).call(
                "rivet", {"command": "play", "target": "md", "shots": [60, 90]})
            self.assertIn("exit code 0", said[0]["text"])
            self.assertEqual([part["type"] for part in said], ["text", "text", "image"])
            self.assertTrue((project / "shots" / "md_60.png").is_file())

    def test_a_worker_can_count_late_frames(self):
        with tempfile.TemporaryDirectory() as folder:
            project = pathlib.Path(folder) / "game"
            shutil.copytree(repo.START, project)
            own = tools.Tools(str(settings.rivet_program()), project)
            own.call("px", {})
            said = own.call("rivet", {"command": "pace"})[0]["text"]
            self.assertIn("md: 0 of 120 frames late", said)
            (project / "play" / "smoke.keys").unlink()
            with self.assertRaisesRegex(tools.Wrong, "there is no play/smoke.keys"):
                own.call("rivet", {"command": "pace"})


if __name__ == "__main__":
    unittest.main()
