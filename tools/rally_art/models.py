"""The models of the rally: what stands in the scenery, the car and its dust."""

import math
import random

from solids import box, cone, gable, lump, material, wedge, wheel


def house():
    wall = material("plaster", (0.80, 0.66, 0.44))
    roof = material("slate", (0.07, 0.20, 0.42), 0.45)
    wood = material("door", (0.22, 0.09, 0.03))
    glass = material("window", (0.03, 0.07, 0.12), 0.15)
    white = material("frame", (0.85, 0.82, 0.72))
    box(wall, (40, 28, 20), (0, 0, 10))
    wedge(wall, 39, 28, 13, (0, 0, 20))
    gable(roof, 45, 34, 15, (0, 0, 18), courses=4)
    box(wall, (6, 6, 16), (11, 5, 34))
    box(wood, (7.5, 7.5, 2), (11, 5, 42.5))
    box(wood, (8, 2, 13), (-1, -14, 6.5))
    for x in (-13, 12):
        box(white, (10, 1.6, 10), (x, -14, 11))
        box(glass, (7.5, 1.6, 7.5), (x, -14.6, 11), bevel=0.1)
    box(material("stone", (0.32, 0.30, 0.27)), (12, 5, 2), (-1, -16, 1))


def barn():
    red = material("barn", (0.50, 0.045, 0.025))
    roof = material("tin", (0.42, 0.44, 0.46), 0.35, 0.3)
    white = material("frame", (0.85, 0.82, 0.72))
    dark = material("dark", (0.05, 0.02, 0.015))
    box(red, (46, 36, 20), (0, 0, 10))
    wedge(red, 45, 36, 18, (0, 0, 20))
    gable(roof, 51, 41, 20, (0, 0, 18), ribs=7)
    for x in range(-18, 19, 9):
        box(dark, (0.8, 0.8, 19), (x, -18.1, 10), bevel=0)
    box(white, (18, 1.6, 17), (0, -18, 8.5))
    box(red, (15, 1.8, 14.5), (0, -18.4, 7.5), bevel=0.2)
    for turn in (44, -44):
        box(white, (19, 1.8, 1.8), (0, -19.2, 7.5), (0, turn, 0), bevel=0.2)
    cone(roof, 3.5, 3.5, 5, (0, 0, 38))
    cone(red, 5, 0.3, 5, (0, 0, 43))


def tower():
    wood = material("post", (0.30, 0.14, 0.05))
    tank = material("tank", (0.62, 0.30, 0.10), 0.5)
    band = material("band", (0.16, 0.15, 0.15), 0.35, 0.6)
    roof = material("slate", (0.07, 0.20, 0.42), 0.45)
    for x in (-1, 1):
        for y in (-1, 1):
            cone(wood, 1.3, 1.3, 42, (9 * x, 9 * y, 0), (4 * y, -4 * x, 0), 8)
    for z in (12, 26):
        for way in (-1, 1):
            box(wood, (18, 1.5, 1.5), (0, 8.5 * way, z), bevel=0.2)
            box(wood, (1.5, 18, 1.5), (8.5 * way, 0, z), bevel=0.2)
    cone(wood, 14, 14, 2, (0, 0, 40))
    cone(tank, 12, 12, 22, (0, 0, 42), sides=32)
    for z in (45, 52, 59):
        cone(band, 12.4, 12.4, 1.2, (0, 0, z), sides=32)
    cone(roof, 14, 0.5, 10, (0, 0, 64), sides=32)


def pine():
    cone(material("bark", (0.16, 0.07, 0.025)), 2.6, 2.2, 10, (0, 0, 0), sides=10)
    leaf = material("needles", (0.02, 0.13, 0.055), 0.7)
    chance = random.Random(4)
    for low, high, z, tall in ((14, 4, 7, 16), (11.5, 3, 17, 15), (8.5, 0.3, 27, 19)):
        tier = cone(leaf, low, high, tall, (0, 0, z), (0, 0, chance.uniform(0, 60)), 11)
        for v in tier.data.vertices:
            if v.co.z < 0.01:
                v.co *= chance.uniform(0.82, 1.1)


def oak():
    cone(material("bark", (0.16, 0.07, 0.025)), 3.6, 2.4, 18, (0, 0, 0), sides=10)
    leaf = material("leaves", (0.62, 0.20, 0.03), 0.7)
    spots = ((0, 0, 30, 14), (-9, -3, 24, 9.5), (9, -2, 25, 10), (2, -8, 23, 9), (1, 7, 27, 10),
             (-5, 2, 37, 8.5), (6, -1, 37, 8))
    for i, (x, y, z, r) in enumerate(spots):
        lump(leaf, (r, r, r * 0.85), (x, y, z), 0.09, i, smooth=False, detail=2)


def rocks():
    stone = material("boulder", (0.30, 0.27, 0.24), 0.8)
    for i, (x, y, r) in enumerate(((-4, 2, 11), (8, -2, 7.5), (-12, -5, 4.5), (1, -8, 3.5))):
        lump(stone, (r * 1.1, r, r * 1.1), (x, y, r * 0.35), 0.1, i + 7, detail=1, smooth=False)


def hay():
    straw = material("straw", (0.70, 0.43, 0.09), 0.9)
    ring = material("ring", (0.36, 0.19, 0.03), 0.9)
    wheel(straw, 8, 13, (0, 0, 8), 1.0)
    for r in (5.6, 2.6):
        wheel(ring, r, 13.3, (0, 0, 8), 0.1)
        wheel(straw, r - 1, 13.6, (0, 0, 8), 0.1)


PAINTS = {"red": (0.68, 0.012, 0.02), "blue": (0.02, 0.13, 0.62), "yellow": (0.95, 0.42, 0.0),
          "black": (0.03, 0.03, 0.035), "white": (0.86, 0.84, 0.78), "violet": (0.30, 0.03, 0.50)}


def stripes(white):
    """Ada and Diego have them along the roof and the bonnet."""
    box(white, (8.2, 2.6, 1.5), (-3.1, 0, 13.1), bevel=0.2)
    box(white, (7, 2.6, 2.4), (7.2, 0, 8.8), bevel=0.4, top=(0.7, 1), shift=-1)


def bull_bar(white):
    """Bruno's, with two horns: he is not made to go around anybody."""
    bone = material("bone", (0.90, 0.80, 0.55), 0.5)
    for side in (-1, 1):
        cone(bone, 1.7, 0.3, 7, (1.5, side * 3, 13), (-68 * side, 0, 0), 10)
    box(white, (1.8, 10, 2.4), (11.7, 0, 7.4), bevel=0.4)


def scarf(white):
    """Clara's, out of the window and over the roof."""
    wool = material("wool", (0.62, 0.012, 0.02), 0.9)
    box(wool, (2.8, 10, 1.6), (-0.5, 0, 13.6), bevel=0.4)
    box(wool, (8, 2.6, 1.4), (-6, 3.4, 13.6), (0, 0, -14), bevel=0.4)


def gramophone(white):
    """Emma's horn, which looks ahead."""
    brass = material("brass", (0.95, 0.42, 0.02), 0.3)
    cone(brass, 1, 4.6, 7, (-5, 0, 14), (0, 62, 0), 16)


def mattress(white):
    """Frank's, as one never knows."""
    cloth = material("cloth", (0.86, 0.84, 0.78), 0.9)
    seam = material("seam", (0.10, 0.30, 0.65), 0.9)
    box(cloth, (9.5, 9.4, 2.8), (-3.6, 0, 14.4), bevel=1)
    for x in (-6, -1.2):
        box(seam, (1.4, 9.7, 3), (x, 0, 14.4), bevel=0.4)


# What each car has on its roof, so that nobody has to go by the colour alone.
LOADS = {"red": stripes, "yellow": stripes, "black": bull_bar, "white": scarf, "violet": gramophone,
         "blue": mattress}


def car(color: str):
    """A little buggy, heading east."""
    paint = material(f"paint-{color}", PAINTS[color], 0.22)
    white = material("stripe", (0.90, 0.88, 0.80), 0.3)
    rubber = material("rubber", (0.018, 0.018, 0.022), 0.6)
    hub = material("hub", (0.60, 0.60, 0.62), 0.3, 0.3)
    glass = material("glass", (0.02, 0.07, 0.13), 0.1)
    lamp = material("lamp", (1.0, 0.75, 0.25), 0.3)
    box(rubber, (21, 9, 3), (0, 0, 3.5))
    box(paint, (24, 11, 4.4), (0, 0, 6.2), bevel=1.6, top=(0.94, 0.9))
    box(paint, (8, 10, 2.2), (7, 0, 8.6), bevel=0.9, top=(0.7, 0.85), shift=-1)
    box(glass, (12.5, 9.4, 4.6), (-2.5, 0, 10.2), bevel=0.8, top=(0.66, 0.84), shift=-0.6)
    box(paint, (8, 8, 1.4), (-3.1, 0, 13), bevel=0.6)
    LOADS[color](white)
    for x in (-7.2, 7.4):
        for side in (-1, 1):
            wheel(rubber, 4.1, 3.6, (x, side * 5.8, 4.1), 0.7)
            wheel(hub, 1.9, 0.6, (x, side * 7.6, 4.1), 0.1)
    box(white, (2.6, 12.5, 1), (-11.4, 0, 12), bevel=0.3)
    for side in (-1, 1):
        box(rubber, (1.4, 1, 4), (-11, side * 4, 9.8), bevel=0.1)
        lump(lamp, (1.3, 1.6, 1.4), (11.6, side * 3.6, 6.8), detail=2)
        box(material("rear", (0.35, 0.0, 0.0)), (0.8, 2.4, 1.4), (-12, side * 3.6, 7), bevel=0.1)


def dust(age: float):
    """A puff, from 0, dense and small, to 1, wide and torn."""
    cloud = material("dust", (0.62, 0.45, 0.27), 1.0)
    chance = random.Random(3)
    for i in range(9):
        turn = i * 2.4
        far = (1.5 + 4.2 * age) * math.sqrt(i / 8)
        size = (3.4 + 0.6 * age) * (1 - 0.62 * age * chance.random())
        lump(cloud, (size, size, size), (far * math.cos(turn), far * math.sin(turn) * 1.1,
                                         2.5 + 4 * age * chance.random()), detail=2)


THINGS = {"house": house, "barn": barn, "tower": tower, "pine": pine, "oak": oak,
          "rocks": rocks, "hay": hay}
