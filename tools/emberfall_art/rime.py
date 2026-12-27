"""What stands in the Frostmark at the scale of its people, for Blender's Python: see
`frost.py`, whose snow and stone this uses, and `wayside.py`, whose models are here again in
the cold.
"""

import math
import random

import crags
import streets
import wayside
from frost import DARK, ROCK, SNOW, recolored, snow
from solids import box, cone, lump, material
from yard import stone, wood


def in_the_cold(build, module):
    """A model of rock in the colour of the rock here, which it takes from `module.EARTH`."""
    def make():
        warm = module.EARTH
        module.EARTH = ROCK * 0.92
        build()
        module.EARTH = warm
    return make


def cold_scarp():
    """The cliff of `crags.py` with snow on its edge, that hangs over here and there."""
    in_the_cold(crags.scarp, crags)()
    for again in range(-3, 4):
        box(snow(), (32, 12, 7), (again * 32, 1, 20.4), bevel=2.4)
        for i, (x, r) in enumerate(((3, 4.4), (12, 3.2), (19, 5.0), (27, 3.6))):
            lump(snow(), (r, 3.0, r * 0.9), (again * 32 + x, -5, 16.4), 0.04, i, 3)


def cold_bowl():
    """A bowl for a fire that is full of snow."""
    wayside.bowl()
    lump(snow(), (8.0, 8.0, 3.6), (0, 6, 24), 0.03, 5)


def ice_rock():
    """A block that has frozen into the ice, as wide as a cell: who slides is stopped by it."""
    look, pale = material("ice", (0.42, 0.74, 0.92), 0.4), material("rime", (0.62, 0.84, 0.97), 0.5)
    lump(look, (9.4, 8.0, 12), (0, 6, 3), 0.13, 3, 1, smooth=False)
    lump(pale, (5.0, 5.4, 7), (4.4, 2.4, 2), 0.13, 9, 1, smooth=False)
    lump(snow(), (7.0, 6.0, 4.0), (-0.6, 6.4, 13), 0.06, 4, 3)


def sledge():
    """Vail's sledge, half in a drift: high runners, a box, and a red blanket in it."""
    timber, red = material("gilt", (0.36, 0.17, 0.075), 0.6), material("red", (0.42, 0.030, 0.035), 0.8)
    for y in (0, 13):
        cone(timber, 1.4, 1.4, 44, (-20, y, 4), (0, 90, 0), sides=10)
        for i in range(6):
            angle = math.radians(i * 30)
            box(timber, (5.4, 2.6, 2.6), (24 + 7 * math.sin(angle), y, 11 - 7 * math.cos(angle)), (0, -i * 30, 0), bevel=0.4)
        for x in (-14, 0, 14):
            box(timber, (2.2, 2.2, 9), (x, y, 8), bevel=0.3)
    box(timber, (38, 15, 3), (-1, 6.5, 13), bevel=0.6)
    box(timber, (38, 2, 11), (-1, -0.6, 18), bevel=0.8)
    box(timber, (3, 15, 18), (-20, 6.5, 21), bevel=0.8)
    for i, (x, high) in enumerate(((-13, 5), (-5, 7), (4, 6), (12, 4))):
        lump(red, (6.4, 7.6, high), (x, 7, 20), 0.12, i, 3)
    box(red, (11, 1.4, 12), (3, -2.0, 18), bevel=0.6)
    for x, y, r in ((-24, 2, 11), (-15, -3, 7), (-28, 12, 9), (17, -4, 5)):
        lump(snow(), (r, r * 0.8, r * 0.75), (x, y, 1), 0.04, int(r), 3)


def watch():
    """The watchtower: five cells wide, open to the sky on its right, with a dark door and a
    bowl on top in which no beacon burns."""
    base, edge, dark = material("wall", (0.27, 0.28, 0.35), 0.8), material("edge", (0.40, 0.42, 0.50), 0.8), material("dark", DARK)
    around, wide, course = 26, 35, 8.4
    chance = random.Random(5)
    for row in range(15):
        # The wall is higher at its left: this many stones of a row are still there.
        whole = around if row < 7 else around - (row - 6) * 2
        for i in range(whole):
            angle = math.pi * 0.42 + math.tau * (i + row % 2 / 2) / around
            look = edge if chance.random() < 0.22 else base
            out = wide + chance.uniform(-0.5, 0.7)
            box(look, (6.4, 8.0, course - 0.5), (out * math.cos(angle), wide + 2 + out * math.sin(angle), (row + 0.5) * course),
                (0, 0, math.degrees(angle)), bevel=1.0)
    cone(dark, wide - 4, wide - 4, 46, (0, wide + 2, 0), sides=32)
    # The door, two cells high, between two posts.
    box(dark, (17, 6, 27), (0, 1.0, 13.5), bevel=0)
    for side in (-1, 1):
        box(edge, (5.4, 7, 29), (side * 11, 0, 14.5), bevel=1.0)
    box(edge, (30, 8, 6), (0, -0.4, 31), bevel=1.2)
    for z in (62, 88):
        box(dark, (5, 4, 11), (-17, 6.4, z), bevel=0)
    # What is left of the stair inside.
    for i in range(6):
        box(edge, (12, 8, 3), (4 + i * 3.2, wide + 8 + i * 2, 50 + i * 5.0), (0, 0, -20), bevel=0.6)
    cone(edge, 7, 14, 9, (-14, wide + 10, 124), sides=20)
    cone(dark, 12, 12, 1.2, (-14, wide + 10, 133), sides=20)
    for x, y, r in ((36, -4, 7), (47, 4, 5), (30, -11, 4), (-43, 2, 6)):
        lump(base, (r, r, r * 0.8), (x, y, 1.6), 0.14, int(x), 1, smooth=False)
        lump(snow(), (r * 0.9, r * 0.9, r * 0.42), (x, y + 0.4, r * 0.9), 0.05, 1)
    for x, y, z, r in ((-25, 12, 122, 9), (-33, 30, 124, 8), (22, 8, 62, 8), (-40, 1, 0, 9), (14, 3, 72, 6)):
        lump(snow(), (r, r * 0.8, r * 0.34), (x, y, z), 0.05, int(z), 3)


THINGS = {
    **{make.__name__: make for make in (cold_bowl, ice_rock, sledge, watch)},
    "cold_lamp": recolored(streets.lamp, glow=DARK),
}
SURFACES = {
    "cold_scarp": cold_scarp,
    "cold_flight": in_the_cold(crags.flight, crags),
    "cold_sheer": in_the_cold(wayside.sheer, crags),
}
