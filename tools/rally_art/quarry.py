"""The models of the quarry, for Blender's Python: what digs clay, and the clay."""

import random

from solids import box, cone, lump, material, wheel

# The layers of the clay, from below.
LAYERS = ((0.20, 0.045, 0.030), (0.56, 0.17, 0.05), (0.80, 0.52, 0.27), (0.42, 0.075, 0.04), (0.74, 0.30, 0.10))


def crane():
    paint = material("crane", (0.90, 0.42, 0.02), 0.45)
    dark = material("iron", (0.05, 0.045, 0.05), 0.5, 0.4)
    glass = material("window", (0.03, 0.10, 0.16), 0.15)
    white = material("frame", (0.85, 0.82, 0.72))
    for side in (-1, 1):
        box(dark, (30, 7, 7), (0, side * 9, 3.5), bevel=2.5)
        for x in (-10, 0, 10):
            wheel(paint, 2.2, 7.6, (x, side * 9, 3.5), 0.2)
    box(dark, (12, 12, 3), (0, 0, 8))
    box(paint, (28, 18, 12), (-3, 0, 15.5), bevel=1.2)
    box(dark, (7, 19, 7), (-15, 0, 14), bevel=1)
    box(paint, (10, 9, 9), (5, -5, 25), bevel=0.8)
    box(glass, (7, 9.6, 5.5), (5.6, -5, 25.5), bevel=0.2)
    box(white, (11, 10, 1.4), (5, -5, 30), bevel=0.3)
    # The arm, a lattice, and what hangs from it.
    lean = 38
    for side in (-1, 1):
        cone(paint, 1.5, 1.0, 50, (6, side * 3 + 3, 18), (0, lean, 0), 8)
    for i in range(1, 6):
        far = i * 8.2
        cone(paint, 0.8, 0.8, 7.6, (6 + far * 0.616, 6.6, 18 + far * 0.788), (90 + (14 if i % 2 else -14), 0, 0), 6)
    box(dark, (4, 8, 4), (37, 3, 58), bevel=1)
    cone(dark, 0.9, 0.9, 32, (38, 3, 26), sides=6)
    box(dark, (8, 7, 8), (38, 3, 23), bevel=1.6, top=(0.6, 0.8))


def shed():
    wall = material("tin", (0.30, 0.42, 0.44), 0.5, 0.2)
    rib = material("tin-dark", (0.16, 0.25, 0.28), 0.5, 0.2)
    rust = material("rust", (0.44, 0.13, 0.04), 0.7)
    dark = material("dark", (0.04, 0.025, 0.02))
    white = material("frame", (0.85, 0.82, 0.72))
    box(wall, (32, 22, 17), (0, 0, 8.5))
    for x in range(-13, 14, 5):
        box(rib, (1.4, 1, 17), (x, -11.2, 8.5), bevel=0.1)
    # A roof with one slope, to the camera.
    box(rust, (37, 28, 2), (0, 0, 20), (11, 0, 0), bevel=0.3)
    for x in range(-16, 17, 8):
        box(wall, (1.6, 28, 1.6), (x, 0, 21.5), (11, 0, 0), bevel=0.2)
    box(dark, (12, 2, 12), (-6, -11, 6), bevel=0.2)
    box(white, (14, 1.4, 2), (-6, -11.6, 12.6), bevel=0.2)
    box(white, (8, 1.4, 6), (9, -11.4, 9), bevel=0.2)
    box(dark, (6, 1.8, 4), (9, -11.6, 9), bevel=0.1)
    cone(rust, 4, 4, 9, (20.5, -5, 0), bevel=0.4)


def cut():
    """What is left standing where the clay was dug: all its layers on top of each other."""
    chance = random.Random(8)
    low = 0.0
    for i, (color, tall) in enumerate(zip(LAYERS, (7, 6, 5, 7, 6))):
        clay = material(f"clay{i}", color, 0.9)
        wide, deep = 54 - i * 5, 34 - i * 3.9
        box(clay, (wide, deep, tall + 0.4), (chance.uniform(-1, 1), i * 0.9, low + tall / 2),
            (0, 0, chance.uniform(-2.5, 2.5)), bevel=1.4, top=(0.96, 0.95))
        low += tall
    for x, y, r, i in ((-23, -15, 4, 1), (19, -17, 5, 3), (25, -10, 3, 2)):
        lump(material(f"clay{i}", LAYERS[i], 0.9), (r, r, r), (x, y, r * 0.4), 0.12, i, detail=1, smooth=False)


def boulder():
    for i, (x, y, r, layer) in enumerate(((-2, 1, 12, 2), (10, -4, 7, 1), (-12, -5, 5, 4))):
        lump(material(f"clay{layer}", LAYERS[layer], 0.9), (r * 1.1, r, r), (x, y, r * 0.4), 0.11, i + 3,
             detail=1, smooth=False)


def pylon():
    orange = material("pylon", (0.95, 0.20, 0.01), 0.4)
    white = material("frame", (0.85, 0.82, 0.72))
    box(orange, (15, 15, 2), (0, 0, 1), bevel=0.4)
    cone(orange, 5.6, 1.2, 21, (0, 0, 1.6), sides=20)
    cone(white, 4.5, 3.3, 5, (0, 0, 8), sides=20)


THINGS = {"crane": crane, "shed": shed, "cut": cut, "boulder": boulder, "cone": pylon}
