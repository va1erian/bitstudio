"""A game from the wish to the cartridge, with workers that make mistakes."""

import dataclasses
import pathlib
import subprocess
import tempfile
import unittest
from unittest import mock

from PIL import Image

from studio import pipeline, repo, rivet, settings, store, worker
from studio.tests import fakes
from studio.tests.fakes import task, tasks

ALL = ["rivet.toml", "src/*.rv", "src/*.snd", "tests/*.rv", "art/*.px", "art/*.pal", "art/*.lay",
       "play/*.keys"]
BRIEF = {"design/brief.md": "# Brief: Beam\n"}
GRASS = {"art/land.px": "size 8 8\ncolours\ng #80c040\nframe grass\n> fill g\n"}


def designed():
    """The answers up to a design that waits for the person. The first design lacks a page."""
    lacking = fakes.pages(reviewed=False)
    lacking.pop("design/world.md")
    return {
        "designer": [{}, BRIEF, lacking, fakes.pages(reviewed=False), fakes.pages(reviewed=True)],
        "rules-reviewer": [{"design/review_rules.md": "# Review R\n"}],
        "play-reviewer": [{"design/review_play.md": "# Review P\n"}],
    }


class Pipeline(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory(ignore_cleanup_errors=True)
        self.addCleanup(folder.cleanup)
        self.folder = pathlib.Path(folder.name)

    def studio(self, workers, **limits):
        chosen = settings.Settings(self.folder, {"default": "m"},
                                   dataclasses.replace(fakes.LIMITS, **limits))
        return pipeline.Studio(chosen, workers, rivet.Rivet())

    def to_approval(self, studio):
        """Talks, and has the design written."""
        game = studio.create("A lighthouse, please!")
        name = game.get("name")
        studio.wait(name)
        with self.assertRaises(pipeline.NotNow):
            studio.go_on(name)  # there is no brief yet
        studio.say(name, "Ten minutes")
        studio.wait(name)
        studio.go_on(name)
        studio.wait(name)
        self.assertEqual((game.get("stage"), game.get("problem")), ("approval", ""))
        return game

    def test_from_the_wish_to_the_cartridge(self):
        broken = fakes.game() | {"src/ground.rv": "on start { gol(); }"}
        stranger = GRASS | {"src/main.rv": "nonsense", "stray.txt": "x"}
        plan = tasks(task("core", ALL, []), task("land", ["art/land.px"], ["core"], "art"),
                     task("rules", ["src/rules.rv"], ["core"]))
        full = lambda job: worker.Turn(problem="Too many images", full=True, session="s", cost=0.01)
        fix = tasks(task("land", ["art/land.px"], [], "art"))
        workers = fakes.Workers(designed() | {
            "planner": [{"plan/tasks.json": "{"}, {"plan/tasks.json": plan}],
            "core": [broken, fakes.game() | {"shots/pc_9.png": "a picture"}],
            "land": [stranger],
            "rules": [{}, full, {"src/rules.rv": "// The rules.\n"}],
            "playtest-1": [{"plan/fixes.json": fix, "design/playtest.md": "# Too dark\n"}],
            "mend1-land": [GRASS | {"art/land.px": GRASS["art/land.px"].replace("80c0", "90d0")}],
            "playtest-2": [{}, {"plan/fixes.json": tasks(), "design/playtest.md": "# Good\n"}],
        })
        studio = self.studio(workers)
        game = self.to_approval(studio)
        self.assertEqual(game.get("title"), "Beam")
        self.assertIn("world.md is not there", workers.prompts("designer")[3])
        studio.go_on(game.get("name"))
        studio.wait(game.get("name"))

        state = game.state()
        self.assertEqual((state["stage"], state["problem"]), ("done", ""))
        self.assertEqual({one["status"] for one in state["tasks"]}, {"done"})
        self.assertIn("there is no function `gol`", workers.prompts("core")[1])
        self.assertIn("not changed any", workers.prompts("rules")[1])
        self.assertEqual(len(list(game.folder.glob("shots/try-core/*.png"))), 1)
        self.assertEqual({one["problem"] for one in state["tasks"]}, {""})
        taken_over = [job for home, job in workers.jobs if home == "rules"][2]
        self.assertEqual(taken_over.session, "")
        self.assertIn("task in this game is `rules`", taken_over.prompt)
        self.assertIn("Somebody else has begun", taken_over.prompt)
        costs = {one["id"]: round(one["cost"], 2) for one in state["tasks"]}
        self.assertEqual(costs, {"core": 0.02, "land": 0.01, "rules": 0.03, "mend1-land": 0.01})
        self.assertEqual(len(workers.prompts("playtest-2")), 2)
        # What was not its own is undone, and the rest is there.
        self.assertEqual((game.repo / "src/main.rv").read_text("utf-8"),
                         fakes.game()["src/main.rv"])
        self.assertFalse((game.repo / "stray.txt").exists())
        self.assertIn("90d040", (game.repo / "art/land.px").read_text("utf-8"))
        self.assertEqual(repo.git(game.repo, "status", "--porcelain"), "")
        self.assertEqual(repo.git(game.repo, "branch", "--format=%(refname:short)"), "main")
        endings = {name.split(".")[-1] for name in state["release"]}
        self.assertLessEqual({"md", "sfc", "rvx"}, endings)
        self.assertTrue(all((game.folder / "shots" / shot["file"]).is_file()
                            for shot in state["shots"]))
        self.assertEqual((list((game.folder / "homes").iterdir()), state["sessions"]), ([], {}))
        self.assertAlmostEqual(state["cost"], 0.01 * len(workers.jobs))

    def test_a_task_that_fails_stops_only_what_waits_for_it_and_can_be_tried_again(self):
        plan = tasks(task("core", ALL, []), task("bad", ["src/bad.rv"], ["core"]),
                     task("last", ["src/last.rv"], ["bad"]),
                     task("land", ["art/land.px"], ["core"], "art"))
        wrong = {"src/bad.rv": "nonsense"}
        workers = fakes.Workers(designed() | {
            "planner": [{"plan/tasks.json": plan}], "core": [fakes.game()],
            "bad": [wrong, wrong, lambda job: worker.Turn(problem="the model fell silent"),
                    {"src/bad.rv": "// good\n"}],
            "last": [{"src/last.rv": "// last\n"}], "land": [GRASS],
            "playtest-1": [{"plan/fixes.json": tasks()}],
        })
        studio = self.studio(workers)
        game = self.to_approval(studio)
        studio.go_on(game.get("name"))
        studio.wait(game.get("name"))
        found = {one["id"]: one["status"] for one in game.get("tasks")}
        self.assertEqual(found, {"core": "done", "bad": "blocked", "last": "waiting",
                                 "land": "done"})
        self.assertIn("fell silent", game.get("problem"))

        # Also after the studio was closed.
        again = self.studio(workers)
        again.go_on(game.get("name"))
        again.wait(game.get("name"))
        self.assertEqual(again.store.game(game.get("name")).get("stage"), "done")

    def test_a_palette_reaches_all_pictures_and_accidents_can_be_tried_again(self):
        def accident(job):
            raise subprocess.TimeoutExpired("opencode", 30)

        plan = tasks(task("core", ALL, []), task("colours", ["art/main.pal"], ["core"], "art"))
        land = "size 8 8\npalette main\nframe grass\n> fill g\n"
        workers = fakes.Workers(designed() | {
            "planner": [{"plan/tasks.json": plan}],
            "core": [fakes.game() | {"art/main.pal": "g #40a040\n", "art/land.px": land}],
            "colours": [accident, {"art/main.pal": "g #4080c0\n"}, {}],
            "playtest-1": [{"plan/fixes.json": tasks()}],
        })
        studio = self.studio(workers)
        game = self.to_approval(studio)
        name = game.get("name")
        studio.go_on(name)
        studio.wait(name)
        self.assertIn("TimeoutExpired", game.get("problem"))
        with mock.patch.object(studio.rivet, "release", side_effect=PermissionError("in use")):
            studio.go_on(name)
            studio.wait(name)
        self.assertIn("is it open somewhere", game.get("problem"))
        studio.go_on(name)
        studio.wait(name)
        self.assertEqual((game.get("stage"), game.get("problem")), ("done", ""))
        repo.git(game.repo, "checkout", "-q", "HEAD", "--", ".")
        with Image.open(game.repo / "gfx" / "land.png") as picture:
            self.assertEqual(picture.convert("RGB").getpixel((0, 0)), (0x40, 0x80, 0xC0))

    def test_the_budget_and_the_person_can_end_it(self):
        workers = fakes.Workers(designed())
        workers.cost = 0.6
        studio = self.studio(workers)
        game = studio.create("A game")
        studio.wait(game.get("name"))
        studio.say(game.get("name"), "go")
        studio.wait(game.get("name"))
        studio.go_on(game.get("name"))
        studio.wait(game.get("name"))
        self.assertIn("all that studio.toml allows", game.get("problem"))
        self.assertEqual(len(workers.jobs), 2)

        def stopped(job):
            job.stop.set()
            return worker.Turn(problem="stopped")

        other = self.studio(fakes.Workers({"designer": [stopped, {}]}))
        game = other.create("Another game")
        other.wait(game.get("name"))
        self.assertEqual((game.get("problem"), game.get("busy")), ("Stopped.", False))
        other.say(game.get("name"), "go on")
        other.wait(game.get("name"))
        self.assertEqual(game.get("problem"), "")

    def test_a_design_goes_on_where_it_stood(self):
        answers = designed()
        late = [lambda job: worker.Turn(problem="it took too long")] * (fakes.LIMITS.rounds + 1)
        answers["play-reviewer"] = late + answers["play-reviewer"]
        workers = fakes.Workers(answers)
        studio = self.studio(workers)
        with self.assertRaisesRegex(AssertionError, "took too long"):
            self.to_approval(studio)
        name = studio.store.games()[0].get("name")
        studio.go_on(name)
        studio.wait(name)
        self.assertEqual(studio.store.game(name).get("stage"), "approval")
        self.assertEqual(len(workers.prompts("rules-reviewer")), 1)

    def test_the_person_changes_the_design(self):
        workers = fakes.Workers(designed())
        workers.answers["designer"].append({"design/world.md": "# W\n## Places\n"
                                            "## What stands in them\nA new place.\n"})
        studio = self.studio(workers)
        game = self.to_approval(studio)
        studio.say(game.get("name"), "One more place")
        studio.wait(game.get("name"))
        self.assertEqual((game.get("stage"), game.get("problem")), ("approval", ""))
        self.assertIn("One more place", workers.prompts("designer")[-1])

    def test_damaged_states_are_told(self):
        folder = self.folder / "broken"
        folder.mkdir()
        for text in ("{", "[]", '{"stage": "nowhere"}', '{"tasks": [{}]}'):
            (folder / "state.json").write_text(text, "utf-8")
            with self.assertRaises(store.StoreError, msg=text):
                store.Store(self.folder)


if __name__ == "__main__":
    unittest.main()
