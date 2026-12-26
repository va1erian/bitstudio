"""The models of the open land, for Blender's Python: see `yard.py`. A step on this map is
a long way, so mountains, a hamlet and a wood are small."""

import math
import random

import numpy as np

from solids import box, cone, gable, lump, material
from studio import lay_mesh
from yard import LEAVES, PLASTER, TILES, stone, wood

EARTH, SNOW = np.array((0.33, 0.18, 0.095)), np.array((0.95, 0.93, 0.88))


def leaves(tones=(0.5, 1.0, 1.45)):
    return [material(f"leaves{i}", tuple(c * k for c in LEAVES), 0.7) for i, k in enumerate(tones)]


def crown():
    """The top of a tree of a deep wood, two cells wide. No trunk is seen."""
    leaf = leaves()
    for i, (x, y, z, r, tone) in enumerate((
        (-8, 6, 6, 8, 0), (8, 6, 6, 8, 0), (0, 4, 8, 11, 0), (-7.4, 5, 11, 7, 1), (7.2, 5, 10, 6.8, 1),
        (0, 2, 12, 8.4, 1), (0, 8, 17, 7.6, 1), (-4, 4, 17, 5, 2), (3.4, 3, 14, 4.4, 2), (-8, 3, 13, 3.6, 2))):
        lump(leaf[tone], (r, r, r * 0.86), (x, y, z), 0.03, i)


def sapling():
    """The top of a small tree, for a cell without a neighbour."""
    leaf = leaves()
    for i, (x, y, z, r, tone) in enumerate(((0, 6, 6, 8.4, 0), (-3, 6, 10, 6, 1), (3.4, 6, 9, 5.6, 1), (-2, 5, 13, 4, 2))):
        lump(leaf[tone], (r, r, r * 0.86), (x, y, z), 0.03, i)


def fir():
    """A fir with four tiers of branches."""
    cone(material("bark", (0.20, 0.085, 0.035)), 3, 2.6, 9, (0, 0, 0), sides=10)
    look = [material(f"needles{i}", color, 0.8) for i, color in enumerate(((0.012, 0.10, 0.06), (0.03, 0.20, 0.055)))]
    for tier, (z, r, high) in enumerate(((6, 12.0, 16), (16, 10.0, 15), (26, 7.6, 13), (35, 5.2, 13))):
        cone(look[tier % 2], r, 1.0, high, (0, 0, z), sides=40)
        # Boughs hang all around.
        for i in range(9):
            angle = math.tau * (i + tier / 2) / 9
            lump(look[tier % 2], (r * 0.27, r * 0.27, r * 0.20), (r * 0.86 * math.cos(angle), r * 0.86 * math.sin(angle), z + 0.8))


def mount(radius, high, seed, color, snow=2.0, steep=0.9):
    """A mountain with ridges, whose foot in the south is on the origin. It is white
    above `snow`, as a part of its height."""
    turn, far = np.meshgrid(np.linspace(0, math.tau, 97), np.linspace(0, 1, 34))
    chance = np.random.default_rng(seed)
    ridges = sum(chance.uniform(0.5, 1) * np.cos(k * turn + far * chance.uniform(-1, 1) + chance.uniform(0, math.tau)) / 2
                 for k in (4, 7, 11))
    reach = radius * (1 + 0.05 * ridges)
    x, y = reach * far * np.cos(turn), reach * far * np.sin(turn)
    up = high * (1 - far ** steep) * (1 + 0.55 * ridges * far * (1.4 - far)) + 0.05 * high * ridges * (1 - far) * far * 4
    line = snow + 0.10 * np.cos(turn * 7 + seed)
    white = (up / high > line)[..., None]
    paint = np.where(white, SNOW, np.array(color) * (1 + 0.45 * ridges[..., None]))
    lay_mesh(x, y + radius, up, paint)


def peak():
    mount(23, 52, 41, EARTH, 0.62)


def peak_other():
    mount(23, 48, 47, EARTH * 0.94, 0.64)


def crag():
    """A lower mountain at the edge of the others."""
    mount(18, 35, 44, EARTH, 0.68)


def hill():
    """A round hill, which one can walk over."""
    lump(material("turf", (0.10, 0.33, 0.045), 0.9), (13, 9, 11), (0, 9, 0), 0.02, 3)


def cave_mouth():
    """A gate of rock around the dark."""
    look, dark = material("earth", tuple(EARTH), 0.9), material("dark", (0.03, 0.015, 0.012))
    chance = random.Random(6)
    lump(look, (18, 12, 32), (0, 14, 2), 0.05, 5, 3, smooth=False)
    box(dark, (15, 2, 15), (0, 1.6, 7.5), bevel=0)
    cone(dark, 7.5, 7.5, 2, (0, 2.6, 15), (90, 0, 0))
    for i in range(9):
        angle = math.pi * i / 8
        size = chance.uniform(4.0, 5.0)
        lump(look, (size, 4.4, size), (10.6 * math.cos(angle), 1, 14 + 9.6 * math.sin(angle)), 0.12, i, 2, smooth=False)
    for side in (-1, 1):
        for z, size in ((3, 5.4), (10, 4.8)):
            lump(look, (size, 4.8, 4.8), (side * 11.4, 0.6, z), 0.12, z, 2, smooth=False)


def cottage(x, y, wide, high):
    """A house of the hamlet."""
    box(material("plaster", PLASTER, 0.9), (wide - 5, 14, high), (x, y + 7, high / 2), bevel=0.3)
    gable(material("tiles0", TILES, 0.5), wide, 22, 13, (x, y + 7, high - 1), 2.6, courses=3)
    glow = material("glow", (1.0, 0.27, 0.06), 0.3)
    for side in (-1, 1):
        box(glow, (3.4, 1, 4), (x + side * wide * 0.2, y - 0.4, high * 0.5), bevel=0)


def hamlet():
    """Emberfall seen from the road, with its gate in front."""
    cottage(0, 25, 26, 17)
    cottage(-18, 12, 25, 15)
    cottage(18, 12, 25, 15)
    timber, rail = wood(), material("rail", (0.55, 0.32, 0.12), 0.7)
    for i in range(-7, 8):
        if abs(i) > 1:
            cone(rail, 2.2, 2.0, 9, (i * 4.3, 0, 0), sides=10)
            cone(rail, 2.0, 0.2, 3.4, (i * 4.3, 0, 9), sides=10)
    for side in (-1, 1):
        box(timber, (4, 4, 19), (side * 7.4, 0, 9.5), bevel=0.6)
    box(timber, (22, 4.4, 4), (0, 0, 19), bevel=0.6)
    lump(material("glow", (1.0, 0.27, 0.06), 0.3), (2.2, 1.4, 2.2), (0, -2.6, 19))


def shrine():
    """Four pillars and a roof around a light, on two steps."""
    base, edge = stone(), material("edge", (0.55, 0.52, 0.52), 0.7)
    for inset, z in ((0, 0), (2, 3)):
        box(edge, (38 - inset * 2, 22 - inset * 2, 3), (0, 11, z + 1.5), bevel=0.5)
    box(material("dark", (0.03, 0.015, 0.012)), (26, 1, 22), (0, 17, 16), bevel=0)
    for x in (-14, -7, 7, 14):
        cone(edge, 2.4, 2.1, 20, (x, 4.4, 6), sides=16)
        for z in (7, 25.4):
            box(edge, (6, 6, 1.8), (x, 4.4, z), bevel=0.4)
    box(edge, (37, 19, 3.6), (0, 11, 28), bevel=0.5)
    box(edge, (39, 19, 9), (0, 11, 34), top=(0.05, 1), bevel=0.3)
    box(base, (25, 1, 5), (0, 1.2, 33), top=(0.05, 1), bevel=0)
    for name, color, size, front in (("ember", (0.62, 0.05, 0.02), 1, 12), ("fire", (1.0, 0.35, 0.03), 0.72, 9),
                                     ("bright", (1.0, 0.75, 0.25), 0.42, 6)):
        look = material(name, color, 0.9)
        cone(look, 5.6 * size, 0.2, 17 * size, (0, front, 7), sides=20)


def bridge():
    """Two cells of planks between two rails. They are alike."""
    plank, rail = material("rail", (0.55, 0.32, 0.12), 0.7), wood()
    for i in range(-8, 8):
        box(plank, (3.5, 20, 2), (i * 4 + 2, 0, 0), bevel=0.4)
    for y in (-10.4, 11.4):
        box(rail, (64, 2, 2), (0, y, 5), bevel=0.4)
        for i in range(-4, 4):
            box(rail, (3, 3, 8), (i * 8 + 4, y, 2), bevel=0.4)


THINGS = {make.__name__: make for make in (crown, sapling, fir, peak, peak_other, crag, hill, cave_mouth, hamlet, shrine)}
SURFACES = {"bridge": bridge}
