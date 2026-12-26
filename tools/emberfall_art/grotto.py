"""The models of the cave, for Blender's Python: see `yard.py`."""

import math
import random

from ground import rock, worn
from solids import box, cone, lump, material

ROCK = (0.27, 0.165, 0.215)
GLASS = (0.17, 0.50, 0.86)


def rough(tone=1.0):
    return material(f"rock{tone}", tuple(c * tone for c in ROCK), 0.9)


def shard(at, high, thick, lean=0.0, bow=0.0):
    """A crystal with six faces and a point; it leans to the east, or to the south."""
    look = material("glass", GLASS, 0.15)
    turn = (bow, lean, 0)
    cone(look, thick * 0.8, thick, high * 0.68, at, turn, sides=6)
    a, b = math.radians(lean), math.radians(bow)
    top = high * 0.68
    cone(look, thick, 0.1, high * 0.32,
         (at[0] + top * math.sin(a), at[1] - top * math.sin(b) * math.cos(a), at[2] + top * math.cos(a) * math.cos(b)), turn, sides=6)


def cluster():
    """Crystals as high as somebody, between stones."""
    for x, y, high, thick, lean, bow in ((0, 7, 36, 5.6, 2, 0), (-7, 6, 24, 4.0, -18, 0), (7.4, 6, 22, 4.0, 18, 0),
                                         (-3.4, 2, 15, 3.2, -8, 14), (5, 1.4, 13, 3.0, 12, 14)):
        shard((x, y, 0), high, thick, lean, bow)
    for i, (x, y, r) in enumerate(((-11, 3, 3.4), (-6, 0, 2.8), (1, -0.6, 2.8), (8.6, 0.4, 3.0), (12, 4, 3.2))):
        lump(rough(1.2), (r, r, r * 0.8), (x, y, 1), 0.12, i, 1, smooth=False)


def altar():
    """A table of stone with a hollow for the ember, and old signs that glow."""
    pale, look = rough(1.9), rough(1.3)
    box(look, (42, 18, 5), (0, 9, 2.5), bevel=1.0)
    box(look, (33, 13, 14), (0, 9, 11), bevel=0.8)
    box(pale, (44, 19, 5.4), (0, 9, 20.4), bevel=1.2)
    cone(material("dark", (0.012, 0.007, 0.02)), 7.6, 7.6, 1.0, (0, 9, 22.6))
    glow = material("rune", (0.25, 0.68, 0.95), 0.4)
    for x in (-10, 0, 10):
        box(glow, (4.4, 1, 4.4), (x, 2.2, 11.4), (0, 45, 0), bevel=0)
        box(look, (2.0, 1.4, 2.0), (x, 1.8, 11.4), (0, 45, 0), bevel=0)


def stairs():
    """Steps that lead up into the daylight, between two blocks."""
    for i in range(4):
        box(rough(0.7 + i * 0.1), (26, 6.4, 5 + i * 5), (0, 3.2 + i * 6, 2.5 + i * 2.5), bevel=0.2)
        box(rough(1.6 + i * 0.25), (26, 7, 1.6), (0, 3.0 + i * 6, 5 + i * 5), bevel=0.3)
    for side in (-1, 1):
        for i in range(3):
            lump(rough(1.0), (4.0, 5.0, 5 + i * 3), (side * 14, 4 + i * 7, 4 + i * 3), 0.10, i, 2, smooth=False)


def pebbles():
    for i, (x, y, r) in enumerate(((-3, 1, 3.0), (2.4, -1, 2.2), (3.8, 4, 1.8), (-1.4, -2.4, 1.4))):
        lump(rough(1.5), (r, r, r * 0.8), (x, y, 0.6), 0.10, i, 1, smooth=False)


def sprouts():
    """Young crystals."""
    for x, y, high, thick, lean in ((-2.6, 1, 8, 1.8, -14), (1.4, 2, 10, 2.0, 6), (3.6, -1, 6, 1.6, 20)):
        shard((x, y, 0), high, thick, lean)


def caps():
    """Mushrooms that glow a little."""
    stalk, cap = rough(2.4), material("rune", (0.25, 0.68, 0.95), 0.4)
    for x, y, high, wide in ((-2.4, 1, 6, 3.4), (3.0, 0, 4, 2.6)):
        cone(stalk, 1.1, 1.0, high, (x, y, 0), sides=10)
        lump(cap, (wide, wide, wide * 0.6), (x, y, high))


THINGS = {make.__name__: make for make in (cluster, altar, stairs, pebbles, sprouts, caps)}


# ---- Surfaces ----

def cliff():
    """A wall of the cave, 48 high: large stones that repeat after 32 pixels, under an
    edge that has some light."""
    box(rough(0.12), (200, 2, 80), (0, 9, 0), bevel=0)
    chance = random.Random(75)
    rows = ((-26, 7.0, 0.5), (-15, 8.0, 0.8), (-3, 8.4, 1.0), (9, 7.6, 1.25), (18.6, 6.0, 1.5))
    for row, (z, r, tone) in enumerate(rows):
        for i in range(2):
            x, wide, seed = i * 16 + (8 if row % 2 else 0) + chance.uniform(-2, 2), chance.uniform(9.0, 10.6), chance.randrange(99)
            for again in range(-2, 3):
                lump(rough(tone * (1 + 0.12 * (i - 0.5))), (wide, 9, r), (x + again * 32, 4, z), 0.12, seed, 2, smooth=False)
    for again in range(-8, 8):
        box(rough(2.1), (7.6, 8, 5), (again * 8 + 4, 0, 26.6), bevel=1.4)


SURFACES = {"cliff": cliff, "worn": worn, "rim": rock}
