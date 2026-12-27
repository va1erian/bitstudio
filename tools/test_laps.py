"""Checks what a drift is worth on the rally's roads, with the search of
`tools/rally_art/lap.py` and the numbers of the game, and what the co-driver says, and
that roads go on from piece to piece.

Needs `pip install numpy pillow`.

    python tools/test_laps.py
"""

import math
import pathlib
import re
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent / "rally_art"))

import codriver  # noqa: E402
import lap  # noqa: E402
import novice  # noqa: E402
import pace  # noqa: E402
import pieces  # noqa: E402
import roads  # noqa: E402
import tracks  # noqa: E402

NOTHING = ("grass " * 8,) * 7
# A road around the world that never turns.
STRAIGHT = roads.world(("start " + "we " * 7, *NOTHING))
ON_ICE = tuple(("ice", (column, 0), "we") for column in range(1, 8))
# In the middle of the start's piece, behind the line.
AT = (40, 64)


class Drifts(unittest.TestCase):
    def fastest(self, features=(), drifts=True):
        track = lap.Track(STRAIGHT, roads.surfaces(STRAIGHT, features))
        # A choice every 4 frames, as somebody who weaves from side to side makes.
        return lap.search(track, AT, drifts, hold=2, beam=400, laps=2)

    def test_a_straight_pays_nothing(self):
        for features in ((), ON_ICE):
            with_drifts = self.fastest(features)
            without = self.fastest(features, drifts=False)
            self.assertGreaterEqual(with_drifts.steps, without.steps)

    def test_corners_do(self):
        track, at = lap.tracks()["world"]
        with_drifts, without = (lap.search(track, at, drifts) for drifts in (True, False))
        self.assertLess(with_drifts.steps, without.steps * 0.95)
        self.assertGreater(with_drifts.sideways, 0.15)

    def test_nobody_has_to_be_good_at_it(self):
        for name, (track, at) in lap.tracks().items():
            with self.subTest(track=name):
                drifts, grips = (novice.drive(track, at, drifts) for drifts in (True, False))
                # Less where the corners are wide, as on Long Drop.
                self.assertLess(max(drifts.laps), min(grips.laps) * 0.95)
                self.assertLess(drifts.grass, 0.05)


class Rivals(unittest.TestCase):
    def test_their_table_is_the_one_of_the_numbers_there_are(self):
        """Fails after a change to `handling.rv` or a road: `python tools/rally_art/pace.py`."""
        written = lap.numbers(lap.SOURCES / "paces.rv")
        speeds, lines = written["SPEEDS"], written["LINES"]
        for name, (track, at) in lap.tracks().items():
            with self.subTest(track=name):
                found_speeds, found_lines = pace.table(track, at)
                self.assertEqual(speeds[:track.stops].tolist(), found_speeds.tolist())
                self.assertEqual(lines[:track.stops].tolist(), found_lines.tolist())
                speeds, lines = speeds[track.stops:], lines[track.stops:]

    def test_a_half_circle_is_one_bend(self):
        ground = roads.world(("se we ws", "ne start wn"))
        self.assertEqual({abs(bend) for bend in pace.bends(ground)}, {0, 2})


class Signs(unittest.TestCase):
    def test_corners_that_follow_each_other_are_one_sign(self):
        ground = roads.world((
            "se    we    ws    grass",
            "ns    grass ne    ws",
            "ne    start we    wn",
        ))
        left = codriver.TO_LEFT
        said = [group.said for group in codriver.groups(ground)]
        self.assertEqual(said, [codriver.HALF + 1 + left, codriver.ZIGZAG + 1,
                                codriver.QUARTER + 1 + left, codriver.QUARTER + 1 + left])

    def test_a_slanted_road_has_slight_corners_and_a_wide_one_is_no_quarter(self):
        ground = roads.world((
            "se    start wEs   Ws%   grass",
            "ns    grass grass ne%   wS%",
            "ns    grass grass grass Nsw",
            "ns    grass grass grass nSw",
            "ne    we    we    wEn   WN",
        ))
        said = [group.said for group in codriver.groups(ground)]
        self.assertEqual(said, [codriver.SLIGHT + 1, codriver.SLIGHT + 1, codriver.WIDE + 1,
                                codriver.QUARTER + 1, codriver.QUARTER + 1])


class Roads(unittest.TestCase):
    def test_every_piece_is_one_that_is_drawn_or_that_in_a_mirror(self):
        kinds = {kind for track in tracks.ALL for row in track.ground for kind in row} - {"grass"}
        for kind in kinds:
            with self.subTest(kind=kind):
                name, *mirrored = pieces.drawn(kind)
                self.assertIn(name, pieces.DRAWN)
                across, down = (-1 if each else 1 for each in mirrored)
                for line, seen in zip(pieces.lines(kind, 8), pieces.lines(name, 8)):
                    seen = [(x * across, y * down) for x, y in seen]
                    if math.dist(line[0], seen[0]) > 1:
                        seen.reverse()
                    for one, other in zip(line, seen):
                        self.assertLess(math.dist(one, other), 0.01)

    def test_a_road_that_does_not_go_on_the_same_way_is_refused(self):
        # Slanted, where the next piece is not.
        with self.assertRaisesRegex(SystemExit, "does not fit"):
            roads.route(roads.world(("se start we ws", "ns grass grass ns", "ne we wEn wn")))

    def test_beside_a_road_that_bends_in_the_next_piece_is_that_piece(self):
        ground = roads.world(("grass " * 8,) * 2 + ("start we wEs Ws% " + "grass " * 4,) + ("grass " * 8,) * 5)
        _, owner = roads.nearest(ground)
        # On the inside of the bend, below the middle of the side between these two.
        side, below = 3 * 128, 2 * 128 + 64 + 30
        self.assertEqual([owner[below, side + x] for x in (-24, -6, 6)], [2 * 8 + 2, 2 * 8 + 3, 2 * 8 + 3])

    def test_the_cars_stand_at_the_start(self):
        """They are placed in the map, and do not move with a road that is laid out anew."""
        for track in tracks.ALL:
            with self.subTest(track=track.map):
                text = (lap.SOURCES.parent / f"maps/{track.map}.map").read_text("utf-8")
                x, y = re.search(r"^thing car (\d+) (\d+) number=0 ", text, re.M).groups()
                self.assertEqual((int(x), int(y)), track.starts)

    def test_a_road_that_ends_is_refused(self):
        with self.assertRaises(SystemExit):
            roads.passages(roads.world(("start we grass",)))


if __name__ == "__main__":
    unittest.main()
