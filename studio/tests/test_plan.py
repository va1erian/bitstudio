"""Plans that cannot be followed are told so, whatever a model writes."""

import json
import pathlib
import tempfile
import unittest

from studio import plan
from studio.tests.fakes import task, tasks

CORE = task("core", ["src/*.rv", "art/*.px"], [])


class Plans(unittest.TestCase):
    def read(self, text, **options):
        with tempfile.TemporaryDirectory() as name:
            path = pathlib.Path(name) / "tasks.json"
            path.write_text(text, "utf-8")
            return plan.read(path, 4, **options)

    def wrong(self, *listed):
        with self.assertRaises(plan.PlanError) as caught:
            self.read(tasks(*listed))
        return str(caught.exception)

    def test_a_good_one(self):
        read = self.read(tasks(CORE, task("foes", ["src/foes.rv"], ["core"]),
                               task("hero", ["art/hero.px"], ["core"], "art")))
        self.assertEqual([one["status"] for one in read], ["waiting"] * 3)
        self.assertEqual(self.read('{"tasks": []}', first=None), [])

    def test_two_at_once_never_own_the_same_file(self):
        said = self.wrong(CORE, task("one", ["src/*.rv"], ["core"]),
                          task("two", ["src/foes.rv"], ["core"]))
        self.assertIn("one and two can run at once", said)
        self.read(tasks(CORE, task("one", ["src/*.rv"], ["core"]),
                        task("two", ["src/foes.rv"], ["one"])))

    def test_order(self):
        self.assertIn("wait for themselves", self.wrong(
            CORE, task("one", ["src/a.rv"], ["two"]), task("two", ["src/b.rv"], ["one"])))
        self.assertIn("not there: nobody", self.wrong(CORE, task("one", ["src/a.rv"], ["nobody"])))
        self.assertIn("after `core`", self.wrong(CORE, task("one", ["src/a.rv"], [])))
        self.assertIn("no task `core`", self.wrong(task("one", ["src/a.rv"], [])))

    def test_names_that_the_studio_needs_itself(self):
        for name in ("main", "designer", "play-reviewer", "playtest-1"):
            self.assertIn("is taken", self.wrong(CORE, task(name, ["src/a.rv"], ["core"])))

    def test_files_outside_of_the_project_cannot_be_owned(self):
        for file in ("../x.rv", "src/../../x.rv", "/etc/x.rv", "C:/x.rv", "opencode.json", "*",
                     "gfx/hero.png", "src/x.py", ".git/config"):
            self.assertIn("no task may own", self.wrong(task("core", [file], [])), file)

    def test_nonsense(self):
        for text in ("", "[]", "{}", '{"tasks": 3}', '{"tasks": [3]}', '{"tasks": [{"id": 3}]}',
                     json.dumps({"tasks": [CORE | {"files": "src/a.rv"}]}),
                     json.dumps({"tasks": [CORE | {"role": ["code"]}]}),
                     json.dumps({"tasks": [CORE] * 5})):
            with self.assertRaises(plan.PlanError, msg=text):
                self.read(text)

    def test_drawn_files_belong_to_who_owns_the_source(self):
        self.assertTrue(plan.owned(["art/hero.px"], "gfx/hero.png"))
        self.assertTrue(plan.owned(["art/*.lay"], "maps/one.map"))
        self.assertTrue(plan.owned(["art/sky.px"], "maps/sky_by_night.map"))
        self.assertFalse(plan.owned(["art/sk.px"], "maps/sky_by_night.map"))
        self.assertFalse(plan.owned(["art/hero.px"], "gfx/foe.png"))
        self.assertFalse(plan.owned(["src/*.rv"], "maps/one.map"))


if __name__ == "__main__":
    unittest.main()
