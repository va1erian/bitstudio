"""Tests that painting a map again keeps what was placed in it in the editor, and that a map is
not painted with a ground that was rendered for an older plan.

Needs `pip install numpy pillow`, as tools/emberfall_art does.

    python tools/test_maps.py
"""

import pathlib
import sys
import tempfile
import unittest
from unittest import mock

TOOLS = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(TOOLS), str(TOOLS / "clay"), str(TOOLS / "emberfall_art")]

import areas
import draw_coast
import levels
import plans
import swatch

# A map as the editor saves it, with `# snap` below the `map` line. A test of
# rivet-assets holds it to that form.
EDITED = (TOOLS / "fixtures" / "edited.map").read_text("utf-8")
ROWS = "1 . . .\n. . . 2\n"
PLACED = EDITED.split(ROWS)[1]


def without_tiles(text):
    """A map without the comment that names its tiles, which may stand on either side of `map`."""
    return [line for line in text.split("\n") if not line.startswith("# tiles ")]


class RepaintedMaps(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.maps = pathlib.Path(directory.name)
        self.path = self.maps / "world.map"

    def test_emberfall_keeps_things_margin_and_grid(self):
        self.path.write_text(EDITED, "utf-8", newline="\n")
        with mock.patch.object(areas, "MAPS", self.maps):
            areas.write_map("world", "world", 4, 2, {(0, 1): 7, (1, 2): 8})
        self.assertEqual(
            self.path.read_text("utf-8"),
            "# Emberfall. Painted by tools/emberfall_art.\n# tiles gfx/world.png\n"
            "map 4 2\n# snap 16\n. 7 . .\n. . 8 .\n" + PLACED,
        )

    def test_copper_coast_keeps_things_grid_and_its_cells(self):
        committed = sorted((draw_coast.ROOT / "maps").glob("*.map"))
        (self.maps / "maps").mkdir()
        placed = {}
        for path in committed:
            text = path.read_text("utf-8")
            size = next(line for line in text.split("\n") if line.startswith("map "))
            # As if the editor had put a grid and a thing into it.
            if "# snap" not in text:
                text = text.replace(f"{size}\n", f"{size}\n# snap 16\n")
            placed[path.name] = text + "thing door 0 0\n"
            (self.maps / "maps" / path.name).write_text(placed[path.name], "utf-8", newline="\n")
        with mock.patch.object(draw_coast, "ROOT", self.maps):
            draw_coast.main()
        for name, text in placed.items():
            drawn = (self.maps / "maps" / name).read_text("utf-8")
            self.assertEqual(without_tiles(drawn), without_tiles(text), name)

    def test_the_grid_is_found_on_either_side_of_the_map_line(self):
        for before in ("# snap 16\nmap 4 2\n", "map 4 2\n# snap 16\n", "#snap 16\nmap 4 2\n"):
            with self.subTest(before=before):
                self.path.write_text(before + ROWS + PLACED, "utf-8", newline="\n")
                levels.write(self.path, [], [[".", "."]])
                kept = before.replace("map 4 2\n", "").strip()
                self.assertEqual(self.path.read_text("utf-8"), f"map 2 1\n{kept}\n. .\n{PLACED}")

    def test_other_comments_are_not_the_grid(self):
        said = "# snap to the edge\nmap 4 2\n. . . .\n# snap 8\n. . . .\n"
        self.path.write_text(said, "utf-8", newline="\n")
        levels.write(self.path, [], [["."]])
        self.assertEqual(self.path.read_text("utf-8"), "map 1 1\n.\n")


class Blocks(unittest.TestCase):
    """A thing of several cells that is not drawn leaves cells that nobody can walk into."""

    def test_blocks_of_one_letter_that_touch_are_all_found(self):
        plan = plans.layout("TTT...\nTTT...\n..TTT.\n..TTT.")
        self.assertEqual(list(plans.corners(plan, "T", 3, 2)), [(0, 0), (2, 2)])

    def test_cells_that_make_no_block_are_refused(self):
        with self.assertRaises(ValueError):
            list(plans.corners(plans.layout("TTT.\nTT.."), "T", 3, 2))


class Grounds(unittest.TestCase):
    def test_a_ground_that_is_older_than_its_plan_is_refused(self):
        with tempfile.TemporaryDirectory() as directory:
            renders = pathlib.Path(directory)
            with self.assertRaises(SystemExit):
                swatch.demand("slag_ground", renders)
            swatch.note("slag_ground", renders)
            swatch.demand("slag_ground", renders)
            plans, meanings = swatch.KINDS["slag"]
            with mock.patch.dict(swatch.KINDS, {"slag": (plans[:1], meanings)}), self.assertRaises(SystemExit):
                swatch.demand("slag_ground", renders)


if __name__ == "__main__":
    unittest.main()
