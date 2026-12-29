"""Tests of the finer colours of Emberfall: how renders become blends, how these are shared out to
palettes, and that the pictures that are there go with those of a Mega Drive.

    python tools/test_fine.py
"""

import pathlib
import sys
import unittest

import numpy as np

TOOLS = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(TOOLS / "clay"), str(TOOLS / "emberfall_art")]

import blends  # noqa: E402
import check  # noqa: E402
import fine  # noqa: E402
import quantize  # noqa: E402
from core import INDEX, ids  # noqa: E402

DAY, NIGHT = "g2", "moon-g2"


def tiles(count, lights=1, seed=1):
    """Tiles of smooth shades, each around a colour of its own."""
    chance = np.random.default_rng(seed)
    middle = chance.uniform((0.3, -0.1, -0.1), (0.8, 0.1, 0.1), (count, 1, lights, 3))
    dots = middle + chance.normal(0, 0.03, (count, 64, lights, 3))
    return quantize.Tiles(dots.reshape(-1, lights, 3), np.repeat(np.arange(count), 64), np.ones(count))


class Blends(unittest.TestCase):
    def test_without_a_book_there_is_a_dither(self):
        ramp = blends.ramp("g1 g2", np.array([0.5, 0.5]), np.array([-0.2, 0.2]))
        self.assertEqual(ramp.tolist(), ids("g1 g2").tolist())

    def test_a_blend_is_between_its_inks(self):
        with blends.book() as book:
            low, middle, high = book.lab(blends.ramp("g1 g3", np.array([0.0, 0.5, 1.0])))
        self.assertTrue(low[0] < middle[0] < high[0])
        self.assertTrue(np.allclose(low, blends.INKS_LAB[INDEX["g1"]]))
        self.assertIsNone(blends.opened())

    def test_a_blend_changes_with_its_inks(self):
        table = np.arange(len(blends.INKS_LAB))
        table[INDEX[DAY]] = INDEX[NIGHT]
        with blends.book() as book:
            half = blends.ramp(["ink", DAY], np.array([0.5]))
            other = blends.ramp(["ink", NIGHT], np.array([0.5]))
            for changed in (book.lab(half, table), book.lab(blends.changed(half, table))):
                self.assertTrue(np.allclose(changed, book.lab(other)))

    def test_a_mixture_keeps_what_weighs_most(self):
        with blends.book() as book:
            plain = ids("ink white")
            mixed = book.mixed(plain[:1], plain[1:], 0.25)
            ink, white = blends.INKS_LAB[plain]
            self.assertAlmostEqual(book.lab(mixed)[0, 0], 0.75 * ink[0] + 0.25 * white[0])


    def test_the_mean_has_what_is_common(self):
        with blends.book() as book:
            ink, white = ids("ink white")
            pictures = np.array([[ink, white], [ink, ink], [ink, white], [ink, white]])
            mean = book.lab(book.mean(pictures, [1, 1, 1, 1]))
            self.assertTrue(np.allclose(mean[0], blends.INKS_LAB[ink]))
            self.assertAlmostEqual(mean[1, 0], blends.INKS_LAB[[ink, white, white, white], 0].mean())
            often = book.lab(book.mean(pictures[:2], [3, 1]))
            self.assertAlmostEqual(often[1, 0], blends.INKS_LAB[[ink, white, white, white], 0].mean())

    def test_a_plain_tile_stays_plain(self):
        ink, white = ids("ink white")
        edge = np.full((8, 8), white)
        edge[:, 0] = ink
        looks = np.stack([edge, edge[:, ::-1], np.full((8, 8), white)])
        with blends.book() as book:
            plain = book.lab(fine.common(book, np.full((8, 8), white), looks, [1, 1, 2]))
            self.assertEqual(len(np.unique(plain.reshape(-1, 3), axis=0)), 1)
            other = book.lab(fine.common(book, edge, looks, [1, 1, 2]))
            self.assertGreater(len(np.unique(other.reshape(-1, 3), axis=0)), 1)

    def test_a_rare_look_is_not_seen_everywhere(self):
        ink, white = ids("ink white")
        now, stroke = np.full((8, 8), white), np.full((8, 8), white)
        stroke[:, 6] = ink
        looks = np.stack([now] * 20 + [stroke])
        with blends.book() as book:
            got = fine.usual(book, now, looks, np.array([1.0] * 20 + [0.0]))
        self.assertTrue((got == now).all())

    def test_a_plain_tile_keeps_its_grain(self):
        now = np.full((8, 8), ids("white")[0])
        with blends.book() as book:
            ripples = [book.between(["white", "ink"], np.tile(np.arange(8) / 150 + at / 900, (8, 1))) for at in range(4)]
            got = book.lab(fine.common(book, now, np.stack(ripples), [1, 1, 1, 1]))
        self.assertGreater(len(np.unique(np.round(got.reshape(-1, 3), 4), axis=0)), 4)

    def test_looks_of_the_same_colours_are_one(self):
        ink, white = ids("ink white")
        now = np.full((8, 8), white)
        with blends.book() as book:
            # Five places of one look, whose numbers are all others.
            shaded = [book.between(["white", "ink"], np.full((8, 8), 0.1)) for _ in range(5)]
            got = fine.usual(book, now, np.stack([now] * 15 + shaded), np.array([1.0] * 15 + [0.0] * 5))
            self.assertTrue(np.allclose(book.lab(got), book.lab(shaded[0])))


class Palettes(unittest.TestCase):
    def test_every_tile_has_the_colours_of_its_palette(self):
        some = tiles(30)
        found = quantize.palettes_for(some, 3, tries=2, rounds=4)
        numbers = quantize.painted(some, found)
        self.assertEqual([len(entries) for entries in found.entries], [quantize.ENTRIES] * 3)
        for tile, own in enumerate(found.of_tile):
            self.assertLessEqual(set(numbers[some.tile == tile]), set(found.entries[own]))
        off = quantize.to_lab(found.colors[numbers, 0]) - some.dots[:, 0]
        self.assertLess(np.sqrt((off ** 2).sum(1).mean()), 0.045)

    def test_no_two_colours_are_the_same_in_any_light(self):
        found = quantize.palettes_for(tiles(30, lights=2), 3, tries=1, rounds=2)
        for light in range(2):
            self.assertEqual(len(np.unique(found.colors[:, light], axis=0)), len(found.colors))
        dark = np.linspace((0.30, 0, 0), (0.31, 0, 0), 9)
        self.assertEqual(len({tuple(levels) for levels in quantize.apart(dark).tolist()}), 9)


def shaded(steps):
    """The kinds of tiles of a sheet with so many shades from dark to light, as `(kind, light, 8, 8, 3)`."""
    shade = np.linspace(0.3, 0.8, steps)[np.arange(64).reshape(1, 1, 8, 8) * steps // 64]
    return np.stack([shade, np.zeros_like(shade), np.zeros_like(shade)], -1)


class Sheets(unittest.TestCase):
    def test_a_flat_sheet_is_told(self):
        wanted, coarse = shaded(8), ids("ink white")
        kinds = np.tile(coarse, 32).reshape(1, 1, 8, 8)
        kinds[0, 0, 1::2] = kinds[0, 0, 1::2, ::-1]
        sheet = fine.Sheet("chest", (8, 8), np.zeros(1, int), np.zeros(1, int), kinds)
        mean = np.broadcast_to(blends.INKS_LAB[coarse].mean(0), wanted[:, 0].shape)
        flat = np.broadcast_to(blends.INKS_LAB[coarse[0]], mean.shape)
        self.assertTrue(fine.is_flat(sheet, mean, flat))
        self.assertFalse(fine.is_flat(sheet, mean, mean))


class Pictures(unittest.TestCase):
    def test_a_chest_has_light_and_shade(self):
        # Gold and wood, not one colour for each of them, and what is dark in it and around it.
        self.assertGreaterEqual(len(set(check.pixels("things.snes.pc").ravel().tolist()) - {0}), 7)

    def test_a_crown_is_not_the_colour_of_skin(self):
        # The first in the sheet is the king, of whom the crown is the upper part.
        crown = np.s_[:14, :24]
        gold = fine.read("castle_folk")[crown] == INDEX["gold"]
        shown = np.array(check.Image.open(check.GFX / "castle_folk.snes.pc.png").convert("RGB"))[crown][gold]
        # Some of it shines, and is pale.
        _, _, yellow = np.quantile(blends.inks.to_lab(blends.inks.to_linear(shown.astype(float))), 0.75, axis=0)
        self.assertGreater(yellow, 0.11)

    def test_the_finer_pictures_go_with_the_others(self):
        self.assertEqual(list(check.fine_ones()), [])


if __name__ == "__main__":
    unittest.main()
