"""The models of Oster, the town of iron, and of the Slag Road, for Blender's Python: see
`yard.py`, whose house is here again in brick and rust."""

import functools
import math
import random

import numpy as np

import yard
from frost import recolored, snow
from ground import craggy, lay, lit, mixed, near, step, swatches, waves
from solids import box, cone, lump, material, wheel
from space import CELL, SQUASH
from studio import lay_mesh
from swatch import CREST, ROAD, WATER

GLOW = (1.0, 0.24, 0.035)
CINDER = np.array((0.052, 0.040, 0.044))
RUST, BRICK, IRON = (0.33, 0.075, 0.030), (0.30, 0.105, 0.065), (0.115, 0.125, 0.19)


def iron(tone=1.0):
    return material(f"iron{tone:.2f}", tuple(c * tone for c in IRON), 0.45)


def brick(tone=1.0):
    return material(f"brick{tone:.2f}", tuple(c * tone for c in BRICK), 0.9)


def rust(tone=1.0):
    return material(f"rust{tone:.2f}", tuple(c * tone for c in RUST), 0.8)


def cinder(tone=1.0):
    return material(f"cinder{tone:.2f}", tuple(CINDER * tone), 0.95)


def glow():
    return material("glow", GLOW, 0.3)


def spark():
    return material("spark", (1.0, 0.62, 0.20), 0.3)


def dark():
    return material("dark", (0.012, 0.009, 0.014))


def rail_wood():
    return material("rail", (0.36, 0.19, 0.085), 0.8)


# ---- The ground ----

def cinders(area):
    """Snow that is grey with soot, roads of trodden cinders, black rock and the sea."""
    cells, x, y = swatches(area)
    rough, fine = waves(x, y, 5, 1, 2), waves(x, y, 6, 2, 4)
    road = step(near(cells == ROAD, x, y) + 0.05 * fine)
    sea = step(near(cells == WATER, x, y) + 0.04 * fine, 12)
    color = lit((0.62, 0.70, 0.83), 1 + 0.10 * rough + 0.10 * fine)
    soot = np.clip(waves(x, y, 13, 2, 4) - 0.55, 0, 0.45) * 1.6
    color = mixed(color, np.array((0.25, 0.28, 0.40)), soot)
    stones = np.clip(waves(x, y, 12, 2, 4) - 0.50, 0, 0.5) * 2
    trodden = mixed(lit(CINDER * 1.7, 1 + 0.35 * rough + 0.25 * fine), np.array((0.27, 0.22, 0.20)), stones)
    color = mixed(color, trodden, road)
    bend = 1.1 * np.sin(math.tau * x / CELL) + 0.5 * np.sin(2 * math.tau * x / CELL + 1)
    ripples = np.clip(np.sin(2 * math.tau * y / CELL + bend), 0.55, 1) ** 2 - 0.3
    water = lit((0.006, 0.040, 0.150), 1 + 1.8 * ripples)
    rim, bank = np.exp(-((sea - 0.84) / 0.07) ** 2), np.exp(-((sea - 0.40) / 0.24) ** 2)
    color = mixed(color, np.array((0.045, 0.035, 0.045)), bank * 0.85)
    color = np.where(sea[..., None] > 0.7, mixed(water, np.array((0.50, 0.66, 0.86)), rim), color)
    height = (0.9 * rough + 0.4 * fine) * (1 - road) - 2.2 * road + 1.6 * np.exp(-((road - 0.25) / 0.16) ** 2)
    height = height * (1 - sea) - 5.0 * sea
    height, color = slaggy(near(cells == CREST, x, y), x, y, height, color)
    lay(cells, x, y, height, color)


def slaggy(share, x, y, height, color):
    """The rock of `craggy`, as black as what the furnaces leave."""
    up, stone = craggy(share, x, y, height, color)
    rock = step(share + 0.10 * waves(x, y, 83, 2, 4), 16)[..., None]
    grey = stone.mean(-1, keepdims=True) * np.array((1.05, 0.90, 1.0)) * 0.80
    return up, stone * (1 - rock) + grey * rock


# ---- Slag ----

def heap(wide, deep, high, seed, hot):
    """A mound of black slag; where it is `hot`, last year's fire is seen in its cracks."""
    chance = random.Random(seed)
    lump(cinder(0.7), (wide, deep, high), (0, deep, 0), 0.05, seed, 4)
    rows = 5
    for row in range(rows):
        up = (row + 0.5) / rows
        across = wide * math.sqrt(1 - up ** 2)
        count = max(3, int(across / 4.6))
        for i in range(count):
            x = ((i + 0.5 + chance.uniform(-0.25, 0.25)) / count * 2 - 1) * across * 0.92
            y = deep - deep * math.sqrt(max(0.0, 1 - up ** 2 - (x / wide) ** 2)) + 1.0
            r = chance.uniform(3.0, 4.6)
            lump(cinder(chance.uniform(0.8, 2.1)), (r, r, r * 0.74), (x, y, up * high * 0.96), 0.16, chance.randrange(99), 2, smooth=False)
            if chance.random() < hot:
                lump(glow() if chance.random() < 0.7 else spark(), (r * 0.72, 2.0, r * 0.36), (x + r * 0.7, y - r * 0.5, up * high * 0.96 - r * 0.5), detail=2)
    for i in range(4):
        lump(snow(), (chance.uniform(3.5, 6), 4, 1.6), (chance.uniform(-0.4, 0.4) * wide, deep * 0.9, high * chance.uniform(0.78, 0.92)), 0.08, i, 2)


def slag_heap():
    heap(23, 15, 24, 3, 0.16)


def slag_fire():
    """The great heap at the road, on which one can warm one's hands."""
    heap(31, 17, 33, 8, 0.62)


def clinker():
    """A few pieces that have rolled away."""
    for i, (x, y, r) in enumerate(((-3, 1, 3.2), (2.6, -1, 2.4), (3.8, 4, 2.0))):
        lump(cinder(1.5), (r, r, r * 0.8), (x, y, 0.8), 0.14, i, 1, smooth=False)


def old_wall():
    """What is left of the wall of a house, five cells long, with a window that has nothing
    behind it, and marks that somebody has scratched into it."""
    chance = random.Random(31)
    for row, reach in enumerate((40, 40, 38, 33, 24)):
        for i in range(-5, 5):
            x = i * 8 + (4 if row % 2 else 0) + 2
            if abs(x) > reach or (row in (2, 3) and 14 < x < 25):
                continue
            box(brick(chance.uniform(0.75, 1.35)), (7.4, 8, 5.4), (x, 4, 3 + row * 5.8), bevel=0.7)
    for i in range(11):
        box(snow(), (0.9, 0.5, 4.2 if i % 5 != 4 else 5.0), (-26 + i * 2.6, -0.2, 14), (0, 38 if i % 5 == 4 else 0, 0), bevel=0)
    for x, wide in ((-22, 9), (-4, 8), (30, 6)):
        lump(snow(), (wide, 4.4, 2.0), (x, 4.6, 25 if x < 0 else 20), 0.05, wide, 2)


# ---- The town ----

HOUSE = dict(tiles0=(0.095, 0.10, 0.155), tiles1=(0.17, 0.085, 0.065), plaster=BRICK, timber=(0.085, 0.080, 0.115),
             door=(0.15, 0.13, 0.17), leaves=(0.05, 0.04, 0.045), bloom=(0.62, 0.70, 0.83), stone=(0.16, 0.15, 0.18))


def furnace():
    """A furnace of brick, four cells wide, with a mouth that still glows."""
    box(brick(0.8), (58, 34, 28), (0, 18, 14), bevel=1.0)
    for row in range(5):
        for i in range(-4, 4):
            x = i * 8 + (4 if row % 2 else 0)
            for side in (-1, 1):
                if 11 < abs(x) and abs(x) < 29:
                    box(brick(1.0 + 0.25 * ((i + row) % 3)), (7.2, 2, 4.8), (x, 0.4, 3 + row * 5.6), bevel=0.5)
    for i in range(9):
        angle = math.pi * i / 8
        box(iron(1.5), (4.8, 4, 4.8), (12.4 * math.cos(angle), -0.4, 9 + 11.4 * math.sin(angle)), (0, -math.degrees(angle), 0), bevel=0.8)
    for side in (-1, 1):
        box(iron(1.5), (4.8, 4, 10), (side * 12.4, -0.4, 5), bevel=0.8)
    cone(dark(), 10, 10, 2, (0, 0.4, 9), (90, 0, 0))
    box(dark(), (20, 1.4, 9), (0, 0, 4.5), bevel=0)
    for x, z, r in ((-5, 4, 4.0), (0, 5.6, 5.4), (5.4, 4, 4.0)):
        lump(glow(), (r, 1.6, r), (x, -0.6, z), detail=3)
        lump(spark(), (r * 0.5, 1.6, r * 0.5), (x, -1.4, z - 1), detail=2)
    box(iron(1.1), (62, 38, 3), (0, 18, 29), bevel=0.8)
    lump(snow(), (9, 6, 2.6), (-20, 14, 31), 0.05, 3, 2)
    lump(snow(), (6, 5, 2.2), (22, 16, 31), 0.05, 4, 2)
    # The stack, with bands of iron.
    for i in range(4):
        cone(brick(1.1 - 0.12 * (i % 2)), 11 - i * 1.1, 10.2 - i * 1.1, 13, (0, 22, 30 + i * 13), sides=24)
        cone(iron(1.4), 11.4 - i * 1.1, 11.4 - i * 1.1, 2.2, (0, 22, 30 + i * 13), sides=24)
    cone(iron(1.6), 9.0, 9.0, 3, (0, 22, 81), sides=24)
    cone(dark(), 6.4, 6.4, 0.8, (0, 22, 84), sides=20)


def headframe():
    """The winding tower over the pit, eight cells wide, with two wheels. Its right half is its
    left one again."""
    beam = functools.partial(box, iron(1.5))
    for side in (-1, 1):
        for y in (2, 30):
            beam((5, 5, 96), (side * 30, y, 47), (0, -side * 12, 0), bevel=0.6)
        for z, half in ((26, 36), (52, 30), (76, 25)):
            beam((half * 2, 4, 4), (0, 0, z), bevel=0.5)
        for z, half, lean in ((39, 33, 40), (64, 27, 40)):
            box(rust(1.3), (3.4, 3, 48), (0, 0.6, z), (0, side * (90 - lean) * 0.9, 0), bevel=0.4)
        wheel(iron(1.9), 13, 3, (side * 13, 4, 101))
        wheel(dark(), 10, 3.6, (side * 13, 3.6, 101))
        for turn in range(4):
            box(rust(1.6), (20, 1.6, 1.8), (side * 13, 1.4, 101), (0, turn * 45 + 10, 0), bevel=0)
        wheel(iron(2.0), 2.6, 6, (side * 13, 2.6, 101))
        lump(snow(), (8, 4, 2), (side * 13, 6, 114.6), 0.05, 2, 2)
    box(iron(1.2), (62, 34, 4), (0, 16, 87), bevel=0.6)


def iron_lamp():
    """A lamp on a post of iron, whose light has frozen to a point."""
    cone(iron(1.3), 3.4, 2.6, 4, (0, 4, 0), sides=12)
    cone(iron(1.6), 1.5, 1.3, 32, (0, 4, 4), sides=10)
    box(iron(1.7), (9, 7, 1.8), (0, 4, 29), bevel=0.4)
    box(glow(), (5.4, 4.6, 8), (0, 3.4, 34), bevel=0.8)
    lump(spark(), (1.8, 1.6, 2.6), (0, 0.9, 34), detail=2)
    cone(iron(1.6), 5.4, 0.8, 4, (0, 4, 38.4), (0, 0, 45), sides=4)
    lump(snow(), (3.2, 2.6, 1.4), (-0.6, 4, 41), 0.04, 1, 2)
    for x, long in ((-3.4, 6), (0.2, 8), (3.2, 5)):
        cone(snow(), 0.3, 1.0, long, (x, 0.6, 28.4 - long), sides=8)


def ore_cart():
    """A cart of iron on four wheels, full of ore."""
    for x in (-7, 7):
        wheel(iron(1.8), 4.2, 2.4, (x, -0.6, 4))
        wheel(rust(1.6), 1.8, 3.2, (x, -1.0, 4))
    box(iron(1.35), (22, 14, 12), (0, 7, 12), bevel=0.8, top=(1.18, 1.1))
    box(iron(2.0), (27, 1.6, 2.2), (0, -0.8, 17.4), bevel=0.4)
    for x in (-8, 0, 8):
        box(rust(1.5), (1.8, 1.4, 11), (x, -0.8, 12), bevel=0.3)
    chance = random.Random(4)
    for i in range(12):
        r = chance.uniform(2.6, 4.0)
        lump(material("ore", (0.42, 0.17, 0.10), 0.7) if i % 3 else cinder(3.0), (r, r, r), (chance.uniform(-9, 9), chance.uniform(2, 12), 18 + chance.uniform(0, 2.4)), 0.2, i, 1, smooth=False)


def ingots():
    """Bars of iron that nobody has come for, below the snow."""
    for row, count in enumerate((3, 2, 1)):
        for i in range(count):
            box(iron(1.7 + 0.35 * ((i + row) % 2)), (7.2, 16, 5), ((i - (count - 1) / 2) * 7.8, 8, 2.6 + row * 5.0), bevel=0.8, top=(0.78, 0.94))
    lump(snow(), (4.0, 6, 1.8), (0, 9, 15.6), 0.05, 1, 2)
    lump(snow(), (3.4, 6, 1.4), (-8, 9, 10.4), 0.05, 2, 2)


THINGS = {
    **{make.__name__: make for make in (slag_heap, slag_fire, clinker, old_wall, furnace, headframe, iron_lamp, ore_cart, ingots)},
    "iron_house": recolored(yard.house, **HOUSE), "iron_chimney": recolored(yard.chimney, stone=(0.16, 0.13, 0.15)),
}


# ---- Surfaces ----

def melt():
    """Slag that runs from a furnace, and is still red below its skin."""
    x, y = np.meshgrid(np.arange(-40, 40, 1 / 1.5), np.arange(-40, 40, 1 / 1.5))
    vein = waves(x, y, 44, 1, 3)
    hot = np.clip(1.35 - np.abs(vein) * 5.0, 0, 1)
    color = mixed(lit(CINDER * 1.3, 1 + 0.4 * waves(x, y, 45, 2, 4)), np.array((0.85, 0.12, 0.022)), np.clip(hot * 1.5, 0, 1))
    color = mixed(color, np.array((1.0, 0.56, 0.16)), np.clip(hot * 2.4 - 1.35, 0, 1))
    lay_mesh(x, -y / SQUASH, -1.6 * hot, color)


SURFACES = {"slag_ground": functools.partial(cinders, "slag"), "melt": melt}
