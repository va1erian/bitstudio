"""The scenes behind a fight, at the camp and of the title, from the renders of
`vistas.py`, `depths.py` and `night.py`.

They are 256 pixels wide and go round, because a Mega Drive shows 320. What the windows of
the game cover on every machine is left out; at the sides of that wider picture it is seen.
"""

import numpy as np

from core import INDEX
from develop import drawn
from palettes import (ASHEN, AURORA, BARE, DAWN, EVENING, FIRE, GILDED, GLAZED, NIGHT, PEAKS, PIT, SALOON, SIEGE, SKY, STONE, WARMED,
                      WILDS, WOODS)
from space import HORIZON
from thrift import saved

SCENES = {"meadow": EVENING, "woods": WOODS, "wilds": WILDS, "cavern": STONE, "lair": FIRE, "camp": NIGHT, "title": SKY,
          "peaks": PEAKS,
          "tundra": AURORA, "roofs": GLAZED, "gallery": PIT, "engine_hall": PIT, "shaft": PIT, "ballroom": SALOON,
          "still_street": BARE, "lantern_hall": GILDED, "her_side": ASHEN, "her_light": WARMED, "siege": SIEGE, "dawn": DAWN,
          "summit": PEAKS}
# What is covered: rows and columns. Beside her the windows close before the end.
FIGHT = slice(152, 216), slice(40, 216)
COVERED = {**dict.fromkeys(("meadow", "woods", "wilds", "cavern", "lair", "peaks", "tundra", "roofs", "gallery", "engine_hall",
                            "ballroom", "still_street", "lantern_hall", "siege"), FIGHT),
           "camp": (slice(0, 112), slice(32, 224))}


SEEN_FROM_THE_TOP = slice(24, 184)

# Between the black of a night sky and its violet, the nearest colour is a dark green of the woods.
NIGHT_SKY = slice(0, 46)
SCREENS = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]])


def without_green(sky):
    """The same sky, which goes over from the one to the other in dots."""
    rows, columns = np.indices(sky.shape)
    violet = SCREENS[rows % 4, columns % 4] < (rows - 6) / 2
    return np.where(sky == INDEX["g0"], np.where(violet, INDEX["m1"], INDEX["n0"]), sky)


def scene(name):
    """A scene in the colours of its palette."""
    out, _ = drawn(name, [SCENES[name]], dither=0.05)
    if name in ("engine_hall", "her_side", "her_light"):
        # The hole in the wall shows the backdrop, where the cold rises, or the sky.
        wall = out[:HORIZON]
        wall[wall == INDEX["ink"]] = 0
    if name == "title":
        out[NIGHT_SKY] = without_green(out[NIGHT_SKY])
    if name in COVERED:
        out[COVERED[name]] = 0
    if name == "summit":
        # It is shown with a dark band above and below, as all pictures of the game have to fit
        # into the numbers of its tiles.
        return out[SEEN_FROM_THE_TOP]
    # Behind the cart nothing is covered, and there are its rails and letters too.
    return saved(out, 620) if name == "shaft" else out
