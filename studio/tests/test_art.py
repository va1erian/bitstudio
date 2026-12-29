"""Pictures and maps from text: what they become, and that nothing in them can break px."""

import pathlib
import random
import sys
import tempfile
import unittest

from studio import settings
from studio.tests import fakes

sys.path.insert(0, str(settings.HERE / "art"))

import px
import sheet

HERO = "size 8 8\ncolours\nr #ff0000\nk #000010\nframe a\n"


class Art(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.project = pathlib.Path(folder.name)
        self.studio = px.Studio(self.project)

    def draw(self, name, text):
        fakes.write(self.project, {f"art/{name}": text})
        return self.studio.draw(self.project / "art" / name)

    def wrong(self, name, text):
        with self.assertRaises(sheet.PxError) as caught:
            self.draw(name, text)
        return caught.exception.line, str(caught.exception)

    def read(self, text):
        return sheet.Reader(text, self.studio.palette).read()

    def test_rows_and_shapes_make_a_picture(self):
        rows = "\n".join(["r......."] + ["........"] * 7)
        frame = self.read(f"{HERO}{rows}\n> rect 4 4 2 2 r\n> outline k\n").frames["a"]
        self.assertEqual(frame.getpixel((0, 0)), (255, 0, 0, 255))
        self.assertEqual(frame.getpixel((1, 0)), (0, 0, 16, 255))
        self.assertEqual(frame.getpixel((4, 3)), (0, 0, 16, 255))
        self.assertEqual(frame.getpixel((7, 7))[3], 0)

    def test_a_row_may_look_like_a_word_of_the_language(self):
        text = "size 8 8\ncolours\ns #000001\ni #000002\nz #000003\ne #000004\nframe a\n"
        self.assertEqual(len(self.read(text + "sizesize\n" * 8).frames), 1)

    def test_mistakes_have_a_line(self):
        self.assertEqual(self.wrong("a.px", HERO + "> rect 1 2 r\n"),
                         (6, "it is written `> rect X Y W H C`"))
        self.assertEqual(self.wrong("a.px", HERO + "rrr\n")[0], 6)
        self.assertEqual(self.wrong("a.px", HERO + "r.......\n")[0], 5)
        self.assertEqual(self.wrong("a.px", "size 12 8\nframe a\n")[0], 1)
        self.assertEqual(self.wrong("a.px", "size 8 8\npalette ../../x\nframe a\n")[0], 2)
        fakes.write(self.project, {"art/bad.pal": "r #ff0000\nr #00ff00\n"})
        line, said = self.wrong("a.px", "size 8 8\npalette bad\nframe a\n")
        self.assertEqual(line, 2)
        self.assertTrue(said.startswith("bad.pal:2:"), said)

    def test_an_image_has_fifteen_colours_and_a_sheet_of_tiles_sixty(self):
        letters = "abcdefghijklmnop"
        colours = "".join(f"{c} #0000{n * 8 + 8:02x}\n" for n, c in enumerate(letters))
        dots = "".join(f"> rect {n % 8} {n // 8} 1 1 {c}\n" for n, c in enumerate(letters))
        self.assertIn("16", self.wrong("a.px", f"size 8 8\ncolours\n{colours}frame a\n{dots}")[1])
        self.read(f"size 8 8\ntiles\ncolours\n{colours}frame a\n{dots}")

    def test_a_layout_finds_frames_by_name_in_any_row_of_the_sheet(self):
        frames = "".join(f"frame f{n}\n" for n in range(3))
        fakes.write(self.project, {"art/land.px": f"size 16 16\ncolumns 2\n{frames}"})
        self.draw("one.lay", "sheet land\n. empty\n# f2\no f1 thing coin 8 -4 kind=2\nrows\n.o\n##\n")
        lines = (self.project / "maps/one.map").read_text("utf-8").splitlines()
        self.assertEqual(lines[0], "map 4 4")
        cells = [line.split() for line in lines[2:6]]
        self.assertEqual(cells[0], [".", ".", "2", "3"])
        self.assertEqual(cells[2], ["8", "9", "8", "9"])
        self.assertEqual(cells[3], ["12", "13", "12", "13"])
        self.assertEqual(lines[6], "thing coin 24 -4 kind=2")

    def test_paintings_become_maps(self):
        said = self.draw("sky.px", "size 16 16\npaintings\ncolours\nr #ff0000\nk #000010\n"
                         "frame day\n> rect 0 0 8 16 r\n> rect 0 0 1 1 k\n"
                         "frame night\n> rect 8 8 8 8 r\n> rect 15 15 1 1 k\n")
        self.assertIn("2 different tiles", said)
        maps = [(self.project / "maps" / f"sky_{name}.map").read_text("utf-8").split("\n")
                for name in ("day", "night")]
        self.assertEqual(maps[0][:4], ["map 2 2", "# tiles gfx/sky.png", "  0   .", "  4   ."])
        self.assertEqual(maps[1][2:4], ["  .   .", "  .   7"])

    def test_a_picture_is_no_larger_than_rivet_takes(self):
        frames = "".join(f"frame f{n}\n" for n in range(16))
        self.assertEqual(self.read(f"size 256 224\n{frames}").picture().size, (1024, 896))
        self.assertIn("1024x1120", self.wrong("a.px", f"size 256 224\n{frames}frame z\n")[1])

    def test_nonsense_is_an_error_and_nothing_else(self):
        chance = random.Random(1)
        good = [fakes.example("rivet-art", "px"), fakes.example("rivet-art", "lay")]
        fakes.write(self.project, {"art/main.pal": "r #ff0000\nR #800000\ny #ffff00\nk #000000\n",
                                   "art/land.px": "size 16 16\nframe grass\n"})
        words = ["-1", "99999999", "none", "#", ">", "size", "frame", "\u00e9", "0", "> copy a", ""]
        for turn in range(600):
            lines = [line.split(" ") for line in good[turn % 2].split("\n")]
            for _ in range(chance.randint(1, 3)):
                line = chance.choice(lines)
                line[chance.randrange(len(line))] = chance.choice(words)
            text = "\n".join(" ".join(line) for line in lines)
            try:
                self.draw(("a.px", "a.lay")[turn % 2], text)
            except sheet.PxError:
                pass


if __name__ == "__main__":
    unittest.main()
