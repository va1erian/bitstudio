"""The models of the mine of Oster, for Blender's Python: see `grotto.py`, whose rock and
crystals are there too."""

import math

import numpy as np

from grotto import GLASS, ROCK, rough, shard
from ground import lay, lit, mixed, near, step, swatches, waves
from smelter import dark, glow, iron, rust, spark
from solids import box, cone, lump, material, wheel
from space import CELL
from swatch import WATER

TIMBER = (0.40, 0.20, 0.10)


def timber(tone=1.0):
    return material(f"beam{tone:.2f}", tuple(c * tone for c in TIMBER), 0.85)


def frozen(tone=1.0):
    return material(f"glass{tone:.2f}", tuple(min(1.0, c * tone) for c in GLASS), 0.25)


def rune():
    return material("rune", (0.35, 0.80, 1.0), 0.4)


def pit_prop():
    """An upright of timber below the roof, with a lamp on it."""
    box(timber(), (6, 6, 34), (0, 5, 17), bevel=0.8)
    box(timber(1.3), (15, 6, 5), (0, 5, 35), bevel=0.8)
    for side in (-1, 1):
        box(timber(0.8), (3.4, 4, 11), (side * 4.6, 5, 29), (0, side * 40, 0), bevel=0.5)
    box(iron(1.8), (5.6, 3, 1.4), (0, 0.8, 25), bevel=0.2)
    lump(glow(), (2.6, 2.2, 3.2), (0, 0.4, 21), detail=3)
    lump(spark(), (1.4, 1.6, 1.9), (0, -1.2, 21), detail=2)


def pit_cart():
    """The cart of the mine, with ice on its ore."""
    for x in (-7, 7):
        wheel(iron(2.0), 4.2, 2.4, (x, -0.6, 4))
    box(timber(0.9), (22, 14, 12), (0, 7, 12), bevel=0.8, top=(1.18, 1.1))
    for z in (8, 16.6):
        box(iron(2.2), (26 if z > 10 else 23, 1.6, 2.2), (0, -0.8, z), bevel=0.4)
    for i, (x, y) in enumerate(((-7, 6), (-1, 9), (5, 5), (8, 10), (-3, 3))):
        lump(rough(1.7), (4, 4, 4), (x, y, 18.4), 0.2, i, 1, smooth=False)
    for x, high, lean in ((-4, 9, -12), (1, 12, 6), (6, 8, 18)):
        shard((x, 7, 18), high, 2.4, lean)


def barrel_frozen():
    """A barrel of water that has burst."""
    for i, (radius, z) in enumerate(((6.6, 0), (7.6, 5), (7.6, 10), (6.6, 15))):
        cone(timber(0.9 + 0.2 * (i % 2)), radius, radius, 5, (0, 7, z), sides=18)
    for z in (4, 14):
        cone(iron(2.0), 8.0, 8.0, 1.8, (0, 7, z), sides=18)
    lump(frozen(2.0), (6.4, 6.4, 3.4), (0, 7, 20), 0.08, 3, 3)
    for x, long in ((-4, 9), (2, 13), (5, 7)):
        cone(frozen(2.2), 0.3, 1.6, long, (x, 0.2, 18 - long), sides=8)


def pipe(start, end, thick=4.0):
    """A pipe between two places, with a flange at each end."""
    a, b = np.array(start, float), np.array(end, float)
    way = b - a
    count = max(2, int(np.linalg.norm(way) / 3))
    for i in range(count + 1):
        at = a + way * i / count
        lump(iron(1.5), (thick, thick, thick), tuple(at), detail=2)
    for at in (a, b):
        lump(iron(2.2), (thick * 1.3,) * 3, tuple(at), detail=2)


def cold_engine():
    """The Cold Engine in its hall, six cells wide: a drum with a round window, behind which it
    is colder than anywhere, and pipes that go into the rock."""
    box(iron(0.9), (84, 40, 8), (0, 24, 4), bevel=1.2)
    box(iron(1.5), (88, 3, 2.4), (0, 3, 8), bevel=0.5)
    # The drum, with bands, and its window.
    cone(iron(1.3), 31, 31, 34, (0, 40, 42), (90, 0, 0), sides=40)
    for y, radius in ((5.6, 32.4), (20, 32.4)):
        cone(iron(2.1), radius, radius, 3, (0, y + 3, 42), (90, 0, 0), sides=40)
    cone(material("brass", (0.80, 0.42, 0.13), 0.4), 21, 21, 3, (0, 5, 42), (90, 0, 0), sides=40)
    cone(frozen(1.0), 17.6, 17.6, 2, (0, 3.4, 42), (90, 0, 0), sides=40)
    for radius, tone in ((12.6, 1.9), (7.4, 3.0)):
        cone(frozen(tone), radius, radius, 1.4, (0, 2.6 - tone * 0.5, 42), (90, 0, 0), sides=32)
    lump(rune(), (4.0, 1.6, 4.0), (0, 0.2, 42), detail=3)
    for i in range(12):
        angle = math.tau * i / 12
        lump(iron(2.6), (1.7, 1.6, 1.7), (26 * math.cos(angle), 3.6, 42 + 26 * math.sin(angle)), detail=2)
    for side in (-1, 1):
        pipe((side * 30, 26, 56), (side * 40, 26, 66), 4.4)
        pipe((side * 40, 26, 66), (side * 40, 26, 92), 4.4)
        pipe((side * 33, 10, 26), (side * 41, 6, 12), 3.8)
        for i, (x, long) in enumerate(((22, 15), (28, 10), (16, 9))):
            cone(frozen(2.2), 0.4, 2.0, long, (side * x, 3, 20 - long * 0.7 + i), sides=8)
    # The plate with the bill on it.
    box(material("paper", (0.90, 0.88, 0.80), 0.9), (9, 1, 11), (0, 1.4, 11.6), bevel=0.2)
    box(dark(), (6, 0.6, 1.0), (0, 0.6, 14), bevel=0)
    box(dark(), (6, 0.6, 1.0), (0, 0.6, 11.4), bevel=0)
    for x, y, high, lean in ((-44, 2, 17, -16), (-38, -1, 11, 8), (43, 2, 19, 14), (37, -2, 10, -8)):
        shard((x, y, 0), high, 4.2, lean)


THINGS = {make.__name__: make for make in (pit_prop, pit_cart, barrel_frozen, cold_engine)}


# ---- Surfaces ----

def pit_rails():
    """Rails from west to east over their sleepers, which repeat after a cell."""
    for i in range(-4, 5):
        box(timber(0.75), (6.0, 24, 2), (i * 16 - 4, 0, 1), bevel=0.4)
        box(timber(0.85), (6.0, 24, 2), (i * 16 + 4, 0, 1), bevel=0.4)
    for y in (-8, 8):
        box(iron(2.6), (160, 2.6, 3), (0, y, 3.4), bevel=0.4)


def pit_ice():
    """A lake of ice in the rock, with long cracks."""
    cells, x, y = swatches("ice")
    rough_, fine = waves(x, y, 31, 1, 2), waves(x, y, 32, 2, 4)
    lake = step(near(cells == WATER, x, y) - 0.12 + 0.05 * fine, 12)
    slant = np.sin(math.tau * (x + 2 * y) / CELL + 1.2 * np.sin(math.tau * y / CELL))
    glaze = lit((0.055, 0.22, 0.50), 1 + 0.18 * rough_) + 0.45 * np.clip(slant - 0.72, 0, 1)[..., None]
    rim = np.exp(-((lake - 0.80) / 0.12) ** 2)
    color = mixed(glaze, np.array((0.40, 0.80, 0.95)), rim)
    stone = lit(ROCK, (1 + 0.25 * fine + 0.1 * rough_) * 0.8)
    lay(cells, x, y, (1.6 * fine + 2.0 * rough_) * (1 - lake) - 3.0 * lake, np.where(lake[..., None] > 0.6, color, stone))


SURFACES = {"pit_rails": pit_rails, "pit_ice": pit_ice}
