"""The scenes behind a fight, at the camp and of the title, from the renders of
`vistas.py`, `depths.py` and `night.py`.

They are 256 pixels wide and go round, because a Mega Drive shows 320. What the windows of
the game cover on every machine is left out; at the sides of that wider picture it is seen.
"""

from core import INDEX
from develop import drawn
from palettes import ASHEN, AURORA, BARE, EVENING, FIRE, GILDED, GLAZED, NIGHT, PEAKS, PIT, SALOON, SKY, STONE, WILDS, WOODS
from space import HORIZON
from thrift import saved

SCENES = {"meadow": EVENING, "woods": WOODS, "wilds": WILDS, "cavern": STONE, "lair": FIRE, "camp": NIGHT, "title": SKY,
          "peaks": PEAKS,
          "tundra": AURORA, "roofs": GLAZED, "gallery": PIT, "engine_hall": PIT, "shaft": PIT, "ballroom": SALOON,
          "still_street": BARE, "lantern_hall": GILDED, "her_side": ASHEN}
# What is covered: rows and columns. Beside her the windows close before the end.
FIGHT = slice(152, 216), slice(40, 216)
COVERED = {**dict.fromkeys(("meadow", "woods", "wilds", "cavern", "lair", "peaks", "tundra", "roofs", "gallery", "engine_hall",
                            "ballroom", "still_street", "lantern_hall"), FIGHT),
           "camp": (slice(0, 112), slice(32, 224))}


def scene(name):
    """A scene in the colours of its palette."""
    out, _ = drawn(name, [SCENES[name]], dither=0.05)
    if name in ("engine_hall", "her_side"):
        # The hole in the wall shows the backdrop, where the cold rises, or the sky.
        wall = out[:HORIZON]
        wall[wall == INDEX["ink"]] = 0
    if name in COVERED:
        out[COVERED[name]] = 0
    # Behind the cart nothing is covered, and there are its rails and letters too.
    return saved(out, 620) if name == "shaft" else out
