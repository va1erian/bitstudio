"""Tests of the sprites of Hard Landing that were painted: that the game has what `tools/landing_art` makes of
the paintings, and that nothing of them is cut off or in the wrong colours.

    python tools/test_landing.py
"""

import pathlib
import sys
import tomllib
import unittest

import numpy as np
from PIL import Image

TOOLS = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(TOOLS / "landing_art"), str(TOOLS / "clay")]

import actors  # noqa: E402
import blasts  # noqa: E402
import casts  # noqa: E402
import colors  # noqa: E402

GFX = TOOLS.parent / "examples/hard_landing/gfx"
RUN = 8


def frames(name, wide, high):
    """The pictures of a sheet of the game."""
    sheet = np.asarray(Image.open(GFX / f"{name}.png").convert("RGBA"))
    rows, columns = sheet.shape[0] // high, sheet.shape[1] // wide
    return sheet.reshape(rows, high, columns, wide, 4).swapaxes(1, 2).reshape(-1, high, wide, 4)


class Sprites(unittest.TestCase):
    def setUp(self):
        self.sheets = actors.sheets()

    def test_the_game_has_what_was_painted(self):
        for name, pictures in self.sheets.items():
            with self.subTest(name=name):
                high, wide = pictures[0].shape[:2]
                there = frames(name, wide, high)
                np.testing.assert_array_equal(there[:len(pictures)], np.array(pictures))
                self.assertFalse(there[len(pictures):].any())

    def test_the_letters_stand_in_their_medals(self):
        there = frames("cores", 16, 16)
        np.testing.assert_array_equal(there, np.array(blasts.cores()))
        for name, medal in zip(blasts.LETTERS, there, strict=True):
            glass = medal[5:10, 5:11]
            wanted = np.array([[dot == "w" for dot in row for _ in range(2)] for row in blasts.LETTERS[name]])
            np.testing.assert_array_equal((glass[..., :3] == 255).all(-1), wanted, name)

    def test_no_boot_is_cut_off(self):
        for number, legs in enumerate(self.sheets["legs"]):
            with self.subTest(number=number):
                self.assertFalse(legs[:, (0, -1), 3].any() or legs[-1, :, 3].any())
        for number, soldier in enumerate(self.sheets["soldier"][:6]):
            with self.subTest(soldier=number):
                # A round heel may touch the side, but not with a flat edge.
                self.assertLessEqual((soldier[:, 0, 3] > 0).sum(), 2)

    def test_no_two_steps_of_a_run_are_the_same(self):
        run = self.sheets["legs"][:RUN]
        for step, legs in enumerate(run):
            self.assertGreater((legs[..., 3] != run[(step + 1) % RUN][..., 3]).sum(), 40, step)

    def test_a_kick_and_the_wind_move_the_body_only_a_little(self):
        body = self.sheets["body"]
        self.assertEqual(len(body), actors.AIMS * actors.GUNS * 3)
        for number in range(0, len(body), 3):
            rest, kicked, windy = body[number:number + 3]
            waist = casts.WAISTS[number // 3 // actors.GUNS][1] - actors.WAIST
            with self.subTest(number=number):
                np.testing.assert_array_equal(kicked[waist:], rest[waist:])
                changed = (rest != windy).any(-1)
                self.assertTrue(0 < changed.sum() < 60)
                self.assertLess(np.flatnonzero(changed.any(0)).max(), actors.TAILS + 12)

    def test_the_recipe_paints_in_the_colours_of_the_sprites(self):
        recipe = tomllib.loads((TOOLS / "pixel_forge/recipes/hard_landing.toml").read_text(encoding="utf-8"))
        for name, palette in (("hero", colors.HERO), ("army", colors.ARMY)):
            self.assertEqual(set(recipe["palettes"][name]), {"#%02x%02x%02x" % color for color in palette.values()})


if __name__ == "__main__":
    unittest.main()
