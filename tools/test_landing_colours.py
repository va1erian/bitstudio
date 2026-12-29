"""Tests of the finer colours of Hard Landing: that its pictures for a Super Nintendo and a PC go with those of a
Mega Drive, and how they are made.

    python tools/test_landing_colours.py
"""

import pathlib
import sys
import unittest

import numpy as np
from PIL import Image

TOOLS = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(TOOLS / "clay"), str(TOOLS / "landing_art")]

import fine  # noqa: E402
import inks  # noqa: E402
import make  # noqa: E402
import paintings  # noqa: E402
import quantize  # noqa: E402
import ways  # noqa: E402

GFX = make.GAME / "gfx"
# How far the two versions of a sheet may be from each other in Oklab, seen from afar. The largest is 0.050 for
# the view into the throat, whose dark places are grey on a Mega Drive.
APART = 0.06


def finer(name):
    return np.array(Image.open(GFX / f"{name}.{fine.MACHINES}.png").convert("RGBA"))


def colours(dots):
    """How many colours there are where something is."""
    return len(np.unique(dots[dots[..., 3] > 0], axis=0))


def tile_sheets():
    """The sheets of all places and views, each with how many palettes it may use."""
    for name, plan in ways.SCENERIES.items():
        far = f"{name}_at" if isinstance(plan, ways.Arena) else f"{name}_far"
        yield from zip((name, far), fine.PALETTES[type(plan)])
    for name in ways.VIEWS:
        yield from zip((f"{name}_near", f"{name}_far"), fine.VIEW_PALETTES)


class Pictures(unittest.TestCase):
    def test_all_but_the_marks_of_cells_and_the_font_have_a_finer_version(self):
        all_ = {path.name.split(".")[0] for path in GFX.glob("*.png")}
        named = {name for name, _ in tile_sheets()} | {name for names in fine.SPRITES for name in names}
        self.assertEqual(all_ - named, {"cells", "font"})
        self.assertEqual({path.name.split(".")[0] for path in GFX.glob(f"*.{fine.MACHINES}.png")}, named)

    def test_both_versions_show_the_same(self):
        for path in GFX.glob(f"*.{fine.MACHINES}.png"):
            name = path.name.split(".")[0]
            with self.subTest(name=name):
                before, after = fine.read(name), finer(name)
                np.testing.assert_array_equal(after[..., 3], before[..., 3])
                looks = [quantize.soft(fine.to_lab(fine.cut(each)[..., :3])) for each in (before, after)]
                solid = fine.cut(before)[..., 3] > 0
                self.assertLess(np.sqrt(((looks[0] - looks[1]) ** 2).sum(-1)[solid].mean()), APART)

    def test_they_fit_in_the_palettes(self):
        for name, palettes in tile_sheets():
            with self.subTest(name=name):
                self.assertLessEqual(max(colours(tile) for tile in fine.cut(finer(name))), quantize.ENTRIES)
                self.assertLessEqual(colours(finer(name)), palettes * quantize.ENTRIES)
        for names in fine.SPRITES:
            with self.subTest(names=names):
                every = np.concatenate([finer(name).reshape(-1, 4) for name in names])
                self.assertLessEqual(colours(every), quantize.ENTRIES)


class Making(unittest.TestCase):
    def test_paintings_in_full_colours_have_the_shape_of_the_others(self):
        for path in sorted(paintings.PAINTED.glob("*.png")):
            with self.subTest(name=path.stem), paintings.full_colours():
                few, full = paintings.reduced(path.stem), paintings.dots(path.stem)
                np.testing.assert_array_equal(full[..., 3], few[..., 3])
                self.assertGreater(colours(full), colours(few))
        self.assertFalse(paintings.in_full())

    def test_an_even_tile_is_what_its_places_have_in_common(self):
        shades = np.zeros((4, 8, 8, 3)) + np.linspace(0.2, 0.5, 4)[:, None, None, None]
        np.testing.assert_allclose(fine.typical(shades, True), np.full((8, 8, 3), 0.35))

    def test_another_tile_is_the_most_common_look(self):
        looks = np.zeros((5, 8, 8, 3)) + np.array([0.1, 0.4, 0.41, 0.42, 0.9])[:, None, None, None]
        np.testing.assert_array_equal(fine.typical(looks, False), looks[2])

    def test_a_ramp_goes_on_between_its_colours(self):
        mixed = inks.mixed([(0, 0, 0), (255, 255, 255)], np.array([-1.0, 0.0, 0.5, 1.0, 3.0]))
        self.assertEqual([mixed[0].tolist(), mixed[1].tolist(), mixed[4].tolist()], [[0] * 3, [0] * 3, [255] * 3])
        self.assertTrue(60 < mixed[2, 0] < 160)


if __name__ == "__main__":
    unittest.main()
