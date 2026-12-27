"""Checks what a drift is worth on the rally's roads, with the search of
`tools/rally_art/lap.py` and the numbers of the game, and what the co-driver says.

Needs `pip install numpy pillow`.

    python tools/test_laps.py
"""

import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent / "rally_art"))

import codriver  # noqa: E402
import lap  # noqa: E402
import novice  # noqa: E402
import pace  # noqa: E402
import roads  # noqa: E402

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
        track, at = lap.tracks()["furrow"]
        with_drifts, without = (lap.search(track, at, drifts) for drifts in (True, False))
        self.assertLess(with_drifts.steps, without.steps * 0.95)
        self.assertGreater(with_drifts.sideways, 0.15)

    def test_nobody_has_to_be_good_at_it(self):
        for name, (track, at) in lap.tracks().items():
            with self.subTest(track=name):
                drifts, grips = (novice.drive(track, at, drifts) for drifts in (True, False))
                self.assertLess(max(drifts.laps), min(grips.laps) * 0.9)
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
        said = [group.said for group in codriver.groups(roads.passages(ground), set())]
        self.assertEqual(said, [codriver.HALF + 1 + left, codriver.ZIGZAG + 1,
                                codriver.QUARTER + 1 + left, codriver.QUARTER + 1 + left])

    def test_a_road_that_ends_is_refused(self):
        with self.assertRaises(SystemExit):
            roads.passages(roads.world(("start we grass",)))


if __name__ == "__main__":
    unittest.main()
