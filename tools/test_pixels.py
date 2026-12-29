"""Tests of what becomes of a painted picture, without asking anybody for one.

    python tools/test_pixels.py
"""

import base64
import http.client
import io
import pathlib
import sys
import tempfile
import unittest
from unittest import mock

import numpy as np
from PIL import Image, ImageFilter

TOOLS = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(TOOLS / "pixel_forge"), str(TOOLS / "emberfall_art")]

import colour  # noqa: E402
import finish  # noqa: E402
import grid  # noqa: E402
import ground  # noqa: E402
import make  # noqa: E402
import nano  # noqa: E402
import palettes as emberfall  # noqa: E402
import pieces  # noqa: E402
import recipe  # noqa: E402
import sheet  # noqa: E402
import tidy  # noqa: E402
from colors import COLORS  # noqa: E402
from faults import Fault  # noqa: E402
from likeness import opened, walk  # noqa: E402

RECIPE = TOOLS / "pixel_forge" / "recipes" / "emberfall.toml"
LANDING = TOOLS / "pixel_forge" / "recipes" / "hard_landing.toml"
# The beginning of a picture in a recipe that is right so far.
LIKE = '[[picture]]\nname = "x"\nlike = ["gfx/heroes.png#0"]\n'
GFX = TOOLS.parent / "examples" / "emberfall" / "gfx"


def as_painted(dots, pitch, seed=1):
    """A sprite as the model would hand it over: large, off the grid, a little soft and noisy."""
    high, wide = dots.shape[:2]
    y = np.minimum((np.arange(round(high * pitch)) / pitch).astype(int), high - 1)
    x = np.minimum((np.arange(round(wide * pitch)) / pitch).astype(int), wide - 1)
    soft = Image.fromarray(dots[y][:, x], "RGBA").filter(ImageFilter.GaussianBlur(0.7))
    out = np.array(soft).astype(int)
    out[..., :3] += np.random.default_rng(seed).integers(-5, 6, out[..., :3].shape)
    return Image.fromarray(out.clip(0, 255).astype(np.uint8), "RGBA")


def written(text):
    """A recipe with the text of a picture, read."""
    with tempfile.TemporaryDirectory() as folder:
        path = pathlib.Path(folder) / "recipe.toml"
        path.write_text('project = "examples/emberfall"\nstyle = "s"\n' + text, encoding="utf-8")
        return recipe.read(path)


class Pixels(unittest.TestCase):
    def test_a_sprite_comes_back_from_squares_of_any_size(self):
        hero = walk(GFX / "heroes.png", 0)
        colors = [tuple(int(v) for v in c) for c in np.unique(hero[hero[..., 3] > 0][:, :3], axis=0)]
        for pitch in (15.3, 18.96, 24.33):
            with self.subTest(pitch=pitch):
                small, found, _ = grid.pixels(as_painted(hero, pitch), 72)
                self.assertAlmostEqual(found, pitch, delta=0.1)
                self.assertEqual(small.shape, hero.shape)
                fitted = colour.fit(small, [colors])
                np.testing.assert_array_equal(fitted[..., 3], hero[..., 3])
                np.testing.assert_array_equal(fitted[hero[..., 3] > 0], hero[hero[..., 3] > 0])

    def test_a_picture_without_pixels_is_a_fault(self):
        with self.assertRaises(Fault):
            grid.pixels(Image.new("RGBA", (300, 300), (9, 9, 9, 255)), 24)


class Colours(unittest.TestCase):
    def test_a_blue_between_two_stays_blue(self):
        people = [COLORS[n] for n in emberfall.PEOPLE.split()]
        cloth = np.full((8, 8, 4), (48, 80, 168, 255), np.uint8)
        self.assertIn(tuple(colour.fit(cloth, [people])[0, 0, :3]), [COLORS["blue"], COLORS["navy"]])

    def test_a_palette_of_its_own_fits_a_console(self):
        rng = np.random.default_rng(2)
        dots = np.dstack([rng.integers(0, 256, (24, 24, 3)), np.full((24, 24), 255)]).astype(np.uint8)
        own = colour.own_palette(dots)
        self.assertLessEqual(len(own), 15)
        self.assertEqual(len({colour.on_mega_drive(c) for c in own}), len(own))


class Frames(unittest.TestCase):
    def test_a_walk_keeps_its_bob(self):
        part = np.full((4, 4, 4), 255, np.uint8)
        frames = sheet.walked([part, part], [(3, 2), (5, 2)], 8, 8)
        tops = [int(np.nonzero(f[..., 3].any(axis=1))[0][0]) for f in frames]
        self.assertEqual(tops, [2, 4])

    def test_what_is_too_large_or_missing_is_a_fault(self):
        with self.assertRaises(Fault):
            sheet.stood([np.zeros((40, 8, 4), np.uint8)], 24, 32)
        with self.assertRaises(Fault):
            sheet.cut(np.zeros((32, 24, 4), np.uint8), 1, 1)

    def test_figures_that_touch_are_parted(self):
        for name in ("heroes", "village_folk"):
            for row in range(3):
                with self.subTest(name=name, row=row):
                    whole = walk(GFX / f"{name}.png", row)
                    frames = sheet.walked(*sheet.cut(whole, 3, 3), 24, 32)
                    np.testing.assert_array_equal(sheet.laid(frames, 3), whole)

    def test_crumbs_go_and_eyes_stay(self):
        dots = np.zeros((16, 16, 4), np.uint8)
        dots[4:12, 4:12] = (252, 206, 160, 255)
        dots[6, 6] = (18, 12, 24, 255)
        dots[0, 0] = 255
        out = tidy.without_noise(tidy.without_crumbs(dots))
        self.assertEqual(out[0, 0, 3], 0)
        self.assertEqual(tuple(out[6, 6]), (18, 12, 24, 255))


class Ground(unittest.TestCase):
    def test_pieces_of_a_border_meet(self):
        upper, lower = (np.full((16, 16, 4), v, np.uint8) for v in (200, 50))
        for rough in (True, False):
            out = ground.border([upper] * 4, [lower] * 4, [(1, 2, 3)], 1, rough)
            cell = lambda x, y: out[y * 16 : y * 16 + 16, x * 16 : x * 16 + 16]
            # The upper side goes on in itself, and in the bay that has it at its right.
            for left, right in ((cell(0, 0), cell(1, 0)), (cell(1, 0), cell(1, 0)), (cell(1, 0), cell(2, 0)), (cell(1, 2), cell(1, 2))):
                step = (left[:, -1] == right[:, 0]).all(axis=1)
                self.assertGreaterEqual(step.sum(), 14)

    def test_variants_have_one_rim(self):
        rng = np.random.default_rng(3)
        area = np.dstack([rng.integers(0, 2, (56, 56)) * 90 + 60] * 3 + [np.full((56, 56), 255)]).astype(np.uint8)
        tiles = ground.variants(area)
        self.assertEqual(len(tiles), 4)
        for tile in tiles[1:]:
            np.testing.assert_array_equal(tile[:2], tiles[0][:2])
            np.testing.assert_array_equal(tile[:, -2:], tiles[0][:, -2:])


class Answers(unittest.TestCase):
    def test_answers_without_a_picture_are_faults(self):
        image = lambda data: {"steps": [{"type": "model_output", "content": [{"type": "image", "data": data}]}]}
        for answer in (None, [], {}, {"steps": 3}, {"steps": [None, {"type": "model_output"}]}, image(7), image("%%%")):
            with self.subTest(answer=answer), self.assertRaises(Fault):
                nano.picture_in(answer)
        with self.assertRaises(Fault):
            nano.opened(b"no picture")
        self.assertEqual(nano.picture_in(image(base64.b64encode(b"x").decode())), b"x")


    def test_a_connection_that_breaks_off_is_a_fault(self):
        with mock.patch.dict("os.environ", {nano.KEY: "k"}), mock.patch("urllib.request.urlopen") as reply:
            reply.return_value.__enter__.return_value.read.side_effect = http.client.IncompleteRead(b"")
            with self.assertRaises(Fault):
                nano.send({})

    def test_a_key_is_read_from_a_file_of_windows(self):
        with tempfile.TemporaryDirectory() as folder, mock.patch.dict("os.environ", {nano.KEY: ""}):
            root = pathlib.Path(folder)
            with mock.patch.object(nano, "ROOT", root):
                (root / ".env").write_text(f"{nano.KEY}=abc", encoding="utf-8-sig")
                self.assertEqual(nano.key(), "abc")
                (root / ".env").write_text(f"{nano.KEY}=abc", encoding="utf-16")
                with self.assertRaises(Fault):
                    nano.key()


class Pieces(unittest.TestCase):
    """Pieces that are painted over a template, on which a level stands."""

    part = recipe.Part("crate", (8, 8), (16, 16))

    def template(self):
        dots = np.zeros((40, 48, 4), np.uint8)
        dots[10:24, 9:23] = (90, 60, 30, 255)
        return dots

    def test_what_the_model_moved_comes_back_to_its_place(self):
        template = self.template()
        for right, down in ((0, 0), (3, -2), (-4, 5)):
            with self.subTest(right=right, down=down):
                found = pieces.cut(pieces.moved(template, right, down), [self.part], template)
                np.testing.assert_array_equal(found["crate"], template[8:24, 8:24])

    def test_something_else_than_the_template_is_a_fault(self):
        template = self.template()
        other = np.zeros_like(template)
        other[10:24, 9:12] = 255
        for painted in (other, np.zeros_like(template)):
            with self.assertRaises(Fault):
                pieces.cut(painted, [self.part], template)

    def test_a_strip_goes_on_in_itself(self):
        rng = np.random.default_rng(5)
        ground = np.dstack([rng.integers(0, 256, (20, 32, 3)), np.full((20, 32), 255)]).astype(np.uint8)
        # Painted over more than one period, with another shade where it begins.
        dots = np.hstack([ground, ground[:, :12]])
        dots[:, :3, :3] = 0
        np.testing.assert_array_equal(pieces.repeating(dots, 32), ground)

    def test_a_strip_without_a_template_gets_its_edge_where_it_belongs(self):
        strip = recipe.Part("sand", (0, 0), (48, 16), 32, 4)
        dots = np.zeros((40, 48, 4), np.uint8)
        dots[13:] = (90, 60, 30, 255)
        dots[13] = (200, 160, 90, 255)
        # Grass above the edge is no edge.
        dots[11:13, 20:23] = (0, 160, 0, 255)
        found = pieces.cut_free(dots, [strip])["sand"]
        self.assertEqual(found.shape, (16, 32, 4))
        self.assertTrue((found[4] == (200, 160, 90, 255)).all())
        self.assertFalse(found[:2, :, 3].any())
        self.assertTrue(found[2:4, :, 3].any())
        holes = dots.copy()
        holes[20, 5] = 0
        for bad in (np.zeros_like(dots), holes, dots[:20]):
            with self.assertRaises(Fault):
                pieces.cut_free(bad, [strip])

    def test_a_thing_without_a_template_stands_on_its_last_row(self):
        parts = [recipe.Part("isle", (0, 0), (24, 16)), recipe.Part("ship", (24, 0), (24, 16))]
        dots = np.zeros((24, 48, 4), np.uint8)
        dots[3:9, 4:14] = dots[5:12, 28:40] = 255
        found = pieces.cut_free(dots, parts)
        for name, high, wide in (("isle", 6, 10), ("ship", 7, 12)):
            self.assertEqual(found[name].shape, (16, 24, 4))
            self.assertEqual((found[name][..., 3] > 0).sum(), high * wide)
            self.assertTrue(found[name][-1, :, 3].any())
        large = dots.copy()
        large[2:22, 28:40] = 255
        for bad in (np.zeros_like(dots), large):
            with self.assertRaises(Fault):
                pieces.cut_free(bad, parts)

    def test_a_picture_without_a_template_is_asked_for_without_one(self):
        wishes = recipe.read(LANDING)[2]
        for name in ("coast_sand", "coast_sea", "coast_clouds", "coast_horizon"):
            self.assertIsNone(wishes[name].template)
        self.assertIsNotNone(wishes["coast_things"].template)

    def test_only_finished_art_is_shown_with_what_has_no_template(self):
        project, style, wishes = recipe.read(LANDING)
        asked = []
        with mock.patch.object(nano, "question", lambda text, pictures, *_: asked.append((text, pictures)) or {}), \
                mock.patch.object(nano, "place", lambda *_: LANDING), mock.patch.object(nano, "ask", side_effect=Fault("no answer")):
            for name in ("coast_sand", "hero_design", "hero_body"):
                with self.assertRaises(Fault):
                    make.painted(wishes[name], style, project)
        (sand, shown), (_, none), (body, charted) = asked
        self.assertNotIn("TEMPLATE", sand)
        self.assertEqual([len(shown), len(none), len(charted)], [1, 0, 2])
        self.assertIn("POSE CHART", body)

    def test_poses_stay_in_their_order_and_place(self):
        text = ('[palettes]\na = ["#000000", "#ffffff"]\n[[picture]]\nname = "x"\nkind = "poses"\nwhat = "w"\npalettes = ["a"]\n'
                'folder = "f"\ncanvas = [64, 48]\nframe = [16, 16]\ncolumns = 2\nrows = 1\nposes = ["one", "two"]')
        wish = written(text)[2]["x"]
        self.assertEqual([part.at for part in wish.parts], [(8, 16), (40, 16)])
        chart = np.zeros((48, 64, 4), np.uint8)
        chart[20:32, 12:20] = chart[18:32, 44:50] = 255
        with mock.patch.object(finish, "template", lambda _: chart):
            (path, sheet_), = make.outputs(wish, pieces.moved(chart, 2, -1), None).items()
        self.assertEqual((path.name, make.targets(wish, None)), ("x.png", [path]))
        np.testing.assert_array_equal(sheet_, np.hstack([chart[16:32, 8:24], chart[16:32, 40:56]]))
        for old, new in (("frame = [16, 16]", "frame = [40, 16]"), ("columns = 2", "columns = 1"), ('poses = ["one", "two"]', "poses = []"),
                         ("frame = [16, 16]", ""), ('palettes = ["a"]', ""), ('folder = "f"', 'folder = "../f"'), ("[64, 48]", "[640, 48]")):
            with self.subTest(new=new), self.assertRaises(Fault):
                written(text.replace(old, new))

    def test_a_scene_fills_its_part_with_one_palette_for_each_tile(self):
        text = ('[palettes]\na = ["#000000", "#ffffff"]\nb = ["#ce3434", "#345774"]\n[[picture]]\nname = "x"\nkind = "scene"\nwhat = "w"\n'
                'palettes = ["a", "b"]\nfolder = "f"\ncanvas = [320, 180]\nat = [8, 4]\nsize = [16, 8]')
        wish = written(text)[2]["x"]
        painted = np.full((180, 320, 4), 255, np.uint8)
        painted[:, 16:, :3] = (200, 60, 50)
        (_, dots), = make.outputs(wish, painted, None).items()
        self.assertEqual(dots.shape, (8, 16, 4))
        self.assertEqual([tuple(dots[0, x, :3]) for x in (0, 8)], [(255, 255, 255), (206, 52, 52)])
        holed = painted.copy()
        holed[6, 10] = 0
        for bad in (holed, painted[:10]):
            with self.assertRaises(Fault):
                make.outputs(wish, bad, None)
        for old, new in (("[16, 8]", "[16, 9]"), ("[8, 4]", "[312, 4]"), ('["a", "b"]', "[]"), ("[320, 180]", "[400, 225]")):
            with self.subTest(new=new), self.assertRaises(Fault):
                written(text.replace(old, new))

    def test_a_picture_that_the_model_has_shrunk_is_refused(self):
        # It has the size that was asked for, but its pixels were blended when it was made smaller.
        project, style, wishes = recipe.read(LANDING)
        wish = wishes["dropview"]
        rng = np.random.default_rng(4)
        dots = np.full((180, 320, 4), 255, np.uint8)
        dots[..., :3] = rng.integers(0, 256, (180, 320, 3))
        with mock.patch.object(nano, "question", lambda *_: {}), mock.patch.object(nano, "place", lambda *_: LANDING), \
                mock.patch("sys.stdout", io.StringIO()):
            with mock.patch.object(nano, "ask", lambda *_: Image.fromarray(dots, "RGBA")), self.assertRaisesRegex(Fault, "shrunk"):
                make.painted(wish, style, project)
            with mock.patch.object(nano, "ask", lambda *_: as_painted(dots, 8.5)):
                self.assertEqual(make.painted(wish, style, project).shape, dots.shape)

    def test_layers_are_not_taken_for_squares(self):
        # The edges of layers of three rows are much stronger than those of the pixels.
        rng = np.random.default_rng(2)
        ground = np.full((48, 60, 4), 255, np.uint8)
        ground[..., :3] = rng.integers(100, 130, (48, 60, 3))
        ground[..., :3] += (np.arange(48) // 3 % 2 * 120).astype(np.uint8)[:, None, None]
        small, _, _ = grid.pixels(as_painted(ground, 10.62), 60)
        self.assertEqual(small.shape, ground.shape)

    def test_mistakes_in_pieces_are_faults(self):
        good = ('[palettes]\na = ["#000000"]\n[[picture]]\nname = "x"\nkind = "pieces"\nwhat = "w"\npalettes = ["a"]\nfolder = "f"\n'
                'canvas = [64, 48]\npieces = [{ name = "p", at = [0, 0], size = [40, 32], repeats = 32, what = "w" }]')
        self.assertEqual(written(good)[2]["x"].parts[0].repeats, 32)
        for old, new in (("at = [0, 0]", "at = [30, 0]"), ("at = [0, 0]", "at = [-1, 0]"), ("at = [0, 0]", 'at = ["0", 0]'),
                         ("repeats = 32", "repeats = 40"), ("repeats = 32", "repeats = 8"), ("repeats = 32", "repeats = -1"),
                         ('name = "p"', 'name = "../p"'), ("canvas = [64, 48]", "canvas = [640, 480]"),
                         ('palettes = ["a"]\n', ""), ('folder = "f"\n', ""), ('folder = "f"', 'folder = "../f"'),
                         ("pieces = [{", "pieces = [3, {"), ("repeats = 32", "repeats = 32, top = 4"),
                         ('what = "w"\n', 'what = "w"\nscratch = 1\n')):
            with self.subTest(new=new), self.assertRaises(Fault):
                written(good.replace(old, new))
        free = good.replace('what = "w"\n', 'what = "w"\nscratch = true\n', 1)
        self.assertEqual(written(free.replace("repeats = 32", "repeats = 32, top = 4"))[2]["x"].parts[0].top, 4)
        for old, new in (("repeats = 32", "repeats = 32, top = 32"), ("repeats = 32", "repeats = 32, top = -1"), ("repeats = 32", "top = 4"),
                         ("pieces = [{", 'pieces = [{ name = "q", at = [40, 0], size = [8, 8], what = "w" }, {')):
            with self.subTest(new=new), self.assertRaises(Fault):
                written(free.replace(old, new))

    def test_the_pieces_of_the_coast_are_what_the_recipe_makes(self):
        project, _, wishes = recipe.read(LANDING)
        for name, wish in wishes.items():
            source = opened(TOOLS / "pixel_forge" / "sources" / "hard_landing" / f"{name}.png")
            for path, dots in make.outputs(wish, source, project).items():
                with self.subTest(path=path.name):
                    np.testing.assert_array_equal(dots, opened(path))


class Work(unittest.TestCase):
    """The whole tool, in a game of its own, with somebody else who paints."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = pathlib.Path(folder.name)
        self.source, self.target = self.root / "sources" / "r" / "tinker.png", self.root / "gfx" / "tinker.png"
        self.good = opened(TOOLS / "pixel_forge" / "sources" / "emberfall" / "tinker.png")
        wishes = {"tinker": recipe.read(RECIPE)[2]["tinker"]}
        for one in (mock.patch.object(make, "HERE", self.root), mock.patch.object(nano, "ROOT", self.root),
                    mock.patch.object(make.preview, "KEPT", self.root), mock.patch("sys.stdout", io.StringIO()),
                    mock.patch.object(recipe, "read", lambda path: (self.root, "s", wishes))):
            one.start()
            self.addCleanup(one.stop)

    def work(self, painted=None, replace=False):
        with mock.patch.object(make, "painted", lambda *_: painted):
            make.work("r.toml", ["tinker"], painted is not None, replace)

    def test_a_game_without_pictures_gets_its_first(self):
        self.work(self.good)
        self.assertTrue(self.target.is_file())

    def test_folders_that_are_not_there_yet_are_made(self):
        deep = self.root / "new" / "deep"
        with mock.patch.object(make, "outputs", lambda *_: {deep / "tinker.png": self.good}):
            self.work(self.good)
        np.testing.assert_array_equal(opened(deep / "tinker.png"), self.good)

    def test_a_bad_take_leaves_the_good_one(self):
        self.work(self.good)
        bad = self.good.copy()
        bad[:32, :24] = 0
        with self.assertRaises(Fault):
            self.work(bad)
        np.testing.assert_array_equal(opened(self.source), self.good)

    def test_what_was_drawn_by_hand_stays(self):
        self.work(self.good)
        self.work()
        drawn = opened(self.target)
        drawn[16, 12] = (1, 2, 3, 255)
        Image.fromarray(drawn, "RGBA").save(self.target)
        for painted in (None, self.good):
            with self.assertRaises(Fault):
                self.work(painted)
        np.testing.assert_array_equal(opened(self.target), drawn)
        self.work(replace=True)
        self.assertFalse(np.array_equal(opened(self.target), drawn))


class Recipes(unittest.TestCase):
    def test_mistakes_are_faults(self):
        for text in (
            '[palettes]\na = ["red"]',
            '[palettes]\na = ["#000000", "#010101"]',
            "[palettes]\na = [" + ", ".join(f'"#{i * 16:02x}0000"' for i in range(16)) + "]",
            "picture = [1]",
            '[[picture]]\nname = "../x"\nkind = "walk"\nwhat = "w"',
            '[[picture]]\nname = "x"\nkind = "song"\nwhat = "w"',
            '[[picture]]\nname = "x"\nkind = "walk"\nwhat = "w"',
            LIKE + 'kind = "walk"\nwhat = "w"\npalettes = ["none"]',
            LIKE + 'kind = "props"\nwhat = ["w"]\nframe = [256, 256]\ncolumns = 2\nrows = 2',
            LIKE + 'kind = "props"\nwhat = ["w"]\nframe = [7, 8]\ncolumns = 1\nrows = 1',
            LIKE + 'kind = "ground"\nwhat = ["w"]\npalettes = []',
            "not toml",
        ):
            with self.subTest(text=text), self.assertRaises(Fault):
                written(text)
        self.assertIn("x", written(LIKE + 'kind = "walk"\nwhat = "w"')[2])

    def test_a_border_has_room_in_one_palette(self):
        shades = lambda first: [f"#{red:02x}{first}{blue}" for red in (0, 87, 144, 206) for blue in ("00", "90")]
        text = (f"[palettes]\na = {shades('00')}\nb = {shades('90')}\n" + LIKE + 'kind = "ground"\nwhat = ["1", "2", "3", "4"]\n'
                'palettes = ["a", "b", "a", "b"]\nborders = [{ upper = %d, lower = 0, edge = ["#000000"] }]')
        self.assertEqual(len(written(text % 2)[2]["x"].borders), 1)
        with self.assertRaises(Fault):
            written(text % 1)

    def test_a_damaged_picture_is_a_fault(self):
        with tempfile.TemporaryDirectory() as folder:
            path = pathlib.Path(folder) / "x.png"
            path.write_bytes(b"no picture")
            with self.assertRaises(Fault):
                opened(path)

    def test_the_palettes_are_those_of_emberfall(self):
        import tomllib
        table = tomllib.loads(RECIPE.read_text(encoding="utf-8"))["palettes"]
        whole = {name: {"#%02x%02x%02x" % COLORS[c] for c in getattr(emberfall, name.upper()).split()} for name in ("people", "land", "town")}
        for name, colors in whole.items():
            self.assertEqual(set(table[name]), colors)
        for name in ("grass", "earth", "water", "cobble"):
            self.assertTrue(any(set(table[name]) <= whole[one] for one in ("land", "town")), name)

    def test_the_pictures_of_the_game_are_what_the_recipe_makes(self):
        _, _, wishes = recipe.read(RECIPE)
        for name, wish in wishes.items():
            with self.subTest(name=name):
                small = np.array(Image.open(TOOLS / "pixel_forge" / "sources" / "emberfall" / f"{name}.png").convert("RGBA"))
                np.testing.assert_array_equal(make.made(wish, small), np.array(Image.open(GFX / f"{name}.png").convert("RGBA")))

    def test_every_tile_fits_one_palette(self):
        sets = [{COLORS[c] for c in p.split()} for p in (emberfall.PEOPLE, emberfall.LAND, emberfall.TOWN)]
        for name in recipe.read(RECIPE)[2]:
            dots = np.array(Image.open(GFX / f"{name}.png").convert("RGBA"))
            for y in range(0, dots.shape[0], 8):
                for x in range(0, dots.shape[1], 8):
                    tile = dots[y : y + 8, x : x + 8].reshape(-1, 4)
                    used = {tuple(int(v) for v in d[:3]) for d in tile if d[3]}
                    self.assertTrue(any(used <= colors for colors in sets), f"{name} at {x}, {y}")


if __name__ == "__main__":
    unittest.main()
