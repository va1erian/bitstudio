"""The slowest moment of a game is found, and what only looks slow is not taken for it."""

import pathlib
import shutil
import tempfile
import unittest

from studio import pace, repo, rivet
from studio.tests import fakes

SCRIPT = "# shot 300 title\n320 1 start\n326 1 none\n# shot 500 play\n"


class Played(unittest.TestCase):
    """Games that are nothing but a rule for which frames show a new picture."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = pathlib.Path(folder.name)
        fakes.write(self.folder, {"play/smoke.keys": SCRIPT, "src/main.rv": "// nothing\n"})

    def worst(self, console, pc=lambda frame: False):
        """What is found if `console` and `pc` tell the frames that show the one before again."""
        def run(copy, *words):
            still = pc if words[words.index("--target") + 1] == "pc" else console
            for word, value in zip(words, words[1:]):
                if word == "--shot":
                    frame, name = value.split(":")
                    turn = sum(not still(each) for each in range(int(frame) + 1))
                    (copy / name).write_bytes(str(turn).encode())
            return 0, ""
        return pace.measure(run, self.folder, "md")

    def test_the_worst_moment_counts_and_not_the_last(self):
        worst = self.worst(lambda frame: 520 < frame < 640 and frame % 4 == 0)
        self.assertTrue(worst.slow)
        self.assertEqual(worst.late, 29)
        self.assertIn("holds right, then left, then right", worst.where())
        early = self.worst(lambda frame: 340 < frame < 460 and frame % 4 == 0)
        self.assertRegex(early.where(), r"^from frame 3\d\d of play/smoke.keys$")

    def test_to_load_is_not_to_be_late(self):
        worst = self.worst(lambda frame: 326 < frame < 380 or 700 < frame < 715)
        self.assertEqual((worst.slow, worst.late), (False, 0))

    def test_a_game_that_only_loads_is_slow(self):
        self.assertTrue(self.worst(lambda frame: frame > 600).slow)

    def test_long_turns_one_after_the_other_are_no_loads(self):
        worst = self.worst(lambda frame: 560 < frame < 610 and frame % 8 != 0)
        self.assertTrue(worst.slow)
        self.assertGreater(worst.late, 40)
        self.assertFalse(self.worst(lambda frame: 326 < frame < 342 and frame % 8 != 0).slow)

    def test_a_hidden_letter_is_no_slowness(self):
        def hidden(frame):
            return 400 < frame < 700 and frame % 8 != 0
        self.assertFalse(self.worst(hidden, hidden).slow)
        self.assertIsNone(self.worst(lambda _: True, lambda _: True))
        # What is slow elsewhere is found all the same.
        both = self.worst(lambda frame: hidden(frame) or frame > 900 and frame % 3 == 0, hidden)
        self.assertGreater(both.frame, 850)
        self.assertTrue(both.slow)


class Real(unittest.TestCase):
    def test_a_game_that_is_slow_only_while_one_steers_is_found(self):
        burn = """
            let mut burnt: fix = 0.0;
            system burn if mode == Mode::Play {
                if pad.left { for i in 0..400 { burnt = burnt / 1.5 + 2.0; } }
            }"""
        with tempfile.TemporaryDirectory() as name:
            folder = pathlib.Path(name) / "game"
            shutil.copytree(repo.START, folder)
            fakes.write(folder, {"src/burn.rv": burn})
            problems = rivet.Rivet().check(folder, folder / "shots").problems
            self.assertEqual([line.split(":")[0] for line in problems], ["md", "snes"])
            self.assertIn("left", problems[0])


if __name__ == "__main__":
    unittest.main()
