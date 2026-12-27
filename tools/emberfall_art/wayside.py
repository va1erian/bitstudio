"""The models of the green land at the scale of its people, for Blender's Python: what stands
beside the roads between Emberfall, the cave and the sea. See `yard.py` and `crags.py`."""

import math
import random

import numpy as np

from crags import dark, earth, hut, rail
from land import EARTH
from solids import box, cone, lump, material
from space import CELL, SQUASH
from studio import lay_mesh
from streets import ROW, cloth, mortar, stones
from yard import LEAVES, blades, stone, wood

PALE = (0.86, 0.84, 0.78)
# How far north a cell goes, and how high a cliff of two cells is.
DEEP, CLIFF = CELL / SQUASH, 40


def edge():
    return material("edge", (0.55, 0.52, 0.52), 0.7)


def moss(tone=1.0):
    return material(f"moss{tone}", tuple(c * tone for c in LEAVES), 0.9)


def recolored(build, **colors):
    """A model in other colours: a material keeps the colour that it is first made with."""
    def make():
        for name, color in colors.items():
            material(name, color, 0.85)
        build()
    return make


# ---- Beside the road ----

def bowl():
    """A bowl of stone on a post, with cold coals. Every road has some of them."""
    cone(edge(), 7.4, 6.8, 3, (0, 6, 0), sides=16)
    cone(stone(), 4.2, 3.4, 13, (0, 6, 3), sides=16)
    cone(stone(), 4.0, 9.4, 6, (0, 6, 15), sides=20)
    cone(edge(), 9.8, 9.8, 2.6, (0, 6, 20.4), sides=20)
    coal = material("coal", (0.05, 0.03, 0.045))
    cone(coal, 7.6, 7.6, 1, (0, 6, 22.4), sides=20)
    for i in range(6):
        lump(coal, (2.2, 2.2, 2.0), (4.4 * math.cos(i * 1.05), 6 + 4.4 * math.sin(i * 1.05), 23.6), 0.2, i, 1, smooth=False)


def fern():
    """What grows below trees."""
    look = material("fern", (0.075, 0.30, 0.05), 0.9)
    for x, y, high in ((-4, 2, 9), (3.6, 4, 8), (0.4, -4, 9)):
        blades(look, [(x + d, y) for d in (-2.4, -0.8, 0.8, 2.4)], high)


def rocks():
    """A stack of rock on the shore, three cells wide, which hides what is behind it."""
    for i, (x, y, r, high) in enumerate(((-2, 13, 17, 27), (11, 8, 11, 16), (-15, 7, 9, 13), (3, 3, 8, 8))):
        lump(earth(0.9 + 0.16 * i), (r, r * 0.8, high), (x, y, high * 0.42), 0.13, 11 + i, 2, smooth=False)
    lump(moss(0.8), (9, 7, 3.4), (-3, 14, 36), 0.12, 3, 2)


# ---- The toll bridge ----

def causeway():
    """The front of a bridge of stone, eight cells wide and as high as a cliff, with its
    parapet: the river comes out of the arch in its middle."""
    look = stones()
    box(mortar(), (128, 3, CLIFF + 8), (0, 4, CLIFF / 2 + 4), bevel=0)
    for row in range(CLIFF // ROW + 1):
        for i in range(-5, 5):
            left, right = i * 16 + (8 if row % 2 else 0), i * 16 + 16 + (8 if row % 2 else 0)
            left, right = max(left, -64), min(right, 64)
            if right > left:
                box(look[row % 2], (right - left - 0.9, 4, ROW - 0.9), ((left + right) / 2, 1, row * ROW + 4), bevel=1.0)
    for step in range(20):
        up = (step + 0.5) / 20
        box(dark(), (54 * math.sqrt(1 - max(0.0, up * 1.8 - 0.8) ** 2), 4, 2), (0, -0.6, up * 36), bevel=0)
    for i in range(13):
        angle = math.pi * i / 12
        box(edge(), (6.8, 6, 6.2), (27 * math.cos(angle), -1, 17 + 21 * math.sin(angle)), (0, -math.degrees(angle), 0), bevel=1.0)
    # The parapet, one stone for each cell.
    for i in range(-4, 4):
        box(edge(), (15.2, 6, 5), (i * 16 + 8, 1, CLIFF + 10), bevel=1.0)


def parapet():
    """The low wall at the far side of the bridge, eight cells wide."""
    for i in range(-4, 4):
        box(stones()[1], (15.2, 5, 9), (i * 16 + 8, 2, 4.5), bevel=0.8)
        box(edge(), (15.2, 6, 4.4), (i * 16 + 8, 2, 11), bevel=1.0)


# ---- The cave ----

def cave_gate():
    """The way into the cave, in a cliff: rock around the dark, six cells wide, and what is
    left of a chain on both sides."""
    chance = random.Random(6)
    box(dark(), (36, 3, 44), (0, 1.6, 22), bevel=0)
    cone(dark(), 18, 18, 3, (0, 3.0, 44), (90, 0, 0), sides=32)
    for i in range(15):
        angle = math.pi * i / 14
        size = chance.uniform(8.4, 10.4)
        lump(earth(0.95 + 0.5 * math.sin(angle)), (size, 8, size), (25 * math.cos(angle), 2, 40 + 24 * math.sin(angle)), 0.13, i, 2, smooth=False)
    for side in (-1, 1):
        for z, size in ((4, 11.5), (17, 10.5), (30, 10)):
            lump(earth(0.8 + z / 70), (size, 9, 9.4), (side * 27, 1, z), 0.13, z, 2, smooth=False)
        iron = material("hoop", (0.22, 0.21, 0.27), 0.4, 0.4)
        for link in range(6):
            box(iron, (3.4, 2, 4.8) if link % 2 else (1.8, 2, 4.8), (side * (19 + link * 0.6), -7, 34 - link * 4.4), bevel=0.8)
        cone(iron, 3.2, 3.2, 3, (side * 20, -5, 36), (90, 0, 0), sides=14)
    for x, y, r in ((-34, -5, 6), (33, -4, 5), (22, -9, 3.4)):
        lump(earth(1.1), (r, r, r * 0.8), (x, y, 1), 0.14, int(r * 7), 2, smooth=False)


def kiln():
    """The heap of a charcoal burner: turf over wood that glows inside."""
    turn, far = np.meshgrid(np.linspace(0, math.tau, 49), np.linspace(0, 1, 20))
    up = 26 * np.sqrt(1 - far ** 2)
    lay_mesh(24 * far * np.cos(turn), 16 + 17 * far * np.sin(turn), up, np.broadcast_to(EARTH * 0.62, (*far.shape, 3)))
    for i in range(16):
        turn, up = i * 2.4, 0.25 + 0.7 * (i / 16)
        r = 22 * math.cos(up * math.pi / 2)
        lump(earth(0.8 + 0.25 * (i % 3)), (6, 5, 3.4), (r * math.cos(turn), 16 + r * 0.78 * math.sin(turn), 3 + 23 * math.sin(up * math.pi / 2)), 0.14, i, 2, smooth=False)
    glow = material("glow", (1.0, 0.27, 0.06), 0.3)
    for x, z in ((-13, 7), (-4, 5), (5, 5), (13, 7)):
        lump(dark(), (3.4, 2, 3.0), (x, 0.4 + abs(x) * 0.18, z), detail=2)
        lump(glow, (2.2, 2, 1.9), (x, -0.9 + abs(x) * 0.18, z), detail=2)
    cone(dark(), 4.6, 4.0, 4, (0, 16, 26), sides=14)
    for i in range(3):
        cone(wood(), 1.8, 1.8, 26, (24 + i * 2, 4 + i * 5, 0), (-30, -24, 0), sides=8)


# ---- The old shrine ----

def shaft(high, seed):
    """A pillar on its foot, worn and overgrown."""
    box(edge(), (16, 16, 4), (0, 8, 2), bevel=0.8)
    cone(edge(), 6.4, 5.6, high, (0, 8, 4), sides=20)
    # Grooves, and letters that nobody can read from here.
    for x in (-3.4, 0, 3.4):
        box(stone(), (0.9, 2, high - 8), (x, 2.4 + abs(x) * 0.34, 4 + high / 2), bevel=0)
    chance = random.Random(seed)
    for i in range(7):
        up = i * 4.6
        lump(moss(0.7 if i % 2 else 1.1), (2.8, 2.2, 2.6), (-4.6 + chance.uniform(-1.4, 2.4), 2.6, 5 + up * high / 44), 0.1, i, 2)


def wick_pillar():
    """One of the pillars of Wick that still stand, four cells high."""
    shaft(56, 2)
    box(edge(), (17, 16, 4), (0, 8, 62), bevel=0.8)
    box(stone(), (14, 13, 4), (0, 8, 58.6), bevel=0.8)


def wick_stump():
    """One that broke halfway."""
    shaft(24, 5)
    lump(edge(), (6.0, 5.6, 3.6), (0.6, 8, 28), 0.16, 4, 2, smooth=False)
    lump(stone(), (4.0, 3.6, 3.2), (9.4, 1.4, 1.8), 0.14, 7, 2, smooth=False)


def wick_fallen():
    """One that lies in the grass in three pieces, three cells long."""
    for x, long, turn in ((-22, 15, 4), (-5, 15, -3), (13, 11, 9)):
        cone(edge(), 5.8, 5.6, long, (x, 6 + turn * 0.3, 5.4), (0, 90, turn), sides=20)
        cone(stone(), 4.4, 4.4, 0.8, (x + long, 6 + turn * 0.45, 5.4), (0, 90, turn), sides=20)
    for x in (-14, 2):
        lump(moss(), (4, 3, 2.4), (x, 5, 10.4), 0.1, int(x), 2)


def flame_shrine():
    """The old shrine: a stone with a niche on two steps. A flame is in it, and over that a
    white hand is painted."""
    for wide, deep, z in ((50, 30, 0), (42, 25, 4)):
        box(edge(), (wide, deep, 4), (0, deep / 2, z + 2), bevel=0.8)
    box(stone(), (34, 13, 40), (0, 13, 28), bevel=1.6)
    cone(stone(), 17, 17, 13, (0, 19.5, 47), (90, 0, 0), sides=32, bevel=1.0)
    cone(edge(), 18.4, 18.4, 5, (0, 21, 47), (90, 0, 0), sides=32, bevel=0.8)
    # The niche glows at its edge, where the paint ends.
    warm = material("glow", (1.0, 0.27, 0.06), 0.3)
    box(warm, (24, 1.2, 26), (0, 6.4, 25), bevel=0)
    cone(warm, 12, 12, 1.2, (0, 7.0, 38), (90, 0, 0), sides=28)
    box(material("soot", (0.10, 0.045, 0.05), 0.9), (21, 1.2, 25), (0, 5.8, 25), bevel=0)
    cone(material("soot", (0.10, 0.045, 0.05), 0.9), 10.4, 10.4, 1.2, (0, 6.4, 38), (90, 0, 0), sides=28)
    white = material("paint", PALE, 0.9)
    lump(white, (5.8, 1.2, 6.4), (0, 5, 23.6), detail=3)
    for x, high, lean in ((-4.4, 9, -13), (-1.5, 11.4, -4), (1.6, 11, 4), (4.4, 8.6, 13)):
        box(white, (2.5, 1.4, high), (x * 1.25, 5, 29 + high * 0.42), (0, lean, 0), bevel=0.8)
    box(white, (2.6, 1.4, 8), (8.0, 5, 24.4), (0, 48, 0), bevel=0.8)
    for x, z in ((-15, 9), (14, 9), (-13, 50), (10, 57)):
        lump(moss(0.8), (5, 4, 3.4), (x, 7, z), 0.12, z, 2)


# ---- The landing ----

def hull(long, wide, high):
    """The hull of the king's boat: strakes that rise towards both ends, and a rail of gold."""
    look = [material("strake0", (0.36, 0.16, 0.055), 0.6), material("strake1", (0.23, 0.095, 0.038), 0.6)]
    gold = material("brass", (0.9, 0.6, 0.12), 0.3, 0.3)
    parts = 28
    for row in range(5):
        for i in range(parts):
            along = (i + 0.5) / parts * 2 - 1
            x = along * long * (0.84 + row * 0.04)
            y = -wide * math.sqrt(max(0.0, 1 - along ** 4)) * (0.62 + row * 0.095)
            rise = 13 * abs(along) ** 3
            box(look[row % 2] if row < 4 else gold, (long * 2.05 / parts, 2.4, high / 5 + 0.5 if row < 4 else 2.2),
                (x, y, (row + 0.5) * high / 5 + rise), (0, -math.degrees(math.atan(39 * along * abs(along) / long)), 0), bevel=0.3)
    for i in range(parts):
        along = (i + 0.5) / parts * 2 - 1
        box(look[1], (long * 2 / parts, 2.4, 6), (along * long, wide * math.sqrt(max(0.0, 1 - along ** 4)), high + 13 * abs(along) ** 3 - 3), bevel=0.3)
    box(material("bilge", (0.09, 0.040, 0.028), 0.9), (long * 1.70, wide * 1.7, 2), (0, 0, high * 0.72), bevel=0)


def kings_boat():
    """The king's boat at her place: three benches, a mast with its sail furled, a flame on
    that, and a lamp at the bow."""
    long, wide, high = 58, 17, 17
    hull(long, wide, high)
    for x in (-30, -14, 20):
        box(rail(), (6, wide * 1.8, 2.4), (x, 0, high - 1), bevel=0.4)
    cone(wood(), 2.4, 1.7, 88, (4, 0, 8), sides=14)
    cone(rail(), 1.5, 1.5, 62, (-27, -2, 70), (0, 90, 0), sides=10)
    linen, red = material("linen", (0.88, 0.84, 0.72), 0.9), cloth()
    for i in range(9):
        lump(red if i in (3, 4, 5) else linen, (4.2, 3.6, 5.2 + (i % 2) * 0.7), (i * 6.6 - 22.4, -3.4, 65.4), 0.05, i, 2)
    # Ropes to both ends.
    rope = material("rope", (0.75, 0.52, 0.26))
    for end in (-52, 54):
        run, drop = end - 4, 62
        cone(rope, 0.55, 0.55, math.hypot(run, drop), (4, 0, 92), (0, 180 - math.degrees(math.atan2(run, drop)), 0), sides=6)
    for i in range(5):
        box(red, (3.6, 1, 7 - i * 1.1), (6.6 + i * 3.2, 0, 92.5 + math.sin(i * 1.3)), bevel=0.2)
    box(material("glow", (1.0, 0.27, 0.06), 0.3), (6, 6, 8), (-51, 0, 41), bevel=0.8)
    iron = material("hoop", (0.22, 0.21, 0.27), 0.4, 0.4)
    cone(iron, 5.4, 1.0, 4.4, (-51, 0, 45), sides=4)
    cone(iron, 1.4, 1.4, 14, (-51, 0, 26), sides=8)


THINGS = {make.__name__: make for make in (bowl, fern, rocks, causeway, parapet, cave_gate, kiln, wick_pillar, wick_stump,
                                           wick_fallen, flame_shrine, kings_boat)}
THINGS["burner_hut"] = recolored(hut, snow=(0.10, 0.27, 0.045), shingle=(0.24, 0.17, 0.06))


# ---- Surfaces ----

def sheer():
    """The rock of a cliff that goes on above and below: stones that repeat after two cells
    in both directions."""
    box(earth(0.16), (200, 2, 160), (0, 9, 0), bevel=0)
    chance = random.Random(17)
    step = 2 * CELL / math.sqrt(1 - SQUASH ** 2) / 4
    for row in range(4):
        for i in range(3):
            x = (i + (0.5 if row % 2 else 0.1)) * 32 / 3 + chance.uniform(-1.4, 1.4)
            wide, seed, tone = chance.uniform(6.2, 7.6), chance.randrange(99), chance.uniform(0.62, 0.92)
            for across in range(-2, 3):
                for up in range(-2, 3):
                    lump(earth(tone), (wide, 8, 7.2), (x + across * 32, 4, (row + up * 4) * step), 0.13, seed, 2, smooth=False)


def jetty():
    """Planks two cells wide that lead south over the water, between posts."""
    for i in range(-10, 10):
        box(rail(), (29, DEEP / 4 - 0.8, 2), (0, (i + 0.5) * DEEP / 4, 2), bevel=0.4)
    for i in range(-3, 4):
        for side in (-1, 1):
            cone(wood(), 2.0, 2.0, 9, (side * 14, i * DEEP + 8, 1), sides=10)


def paving():
    """Old flags with grass between them, which repeat after two cells."""
    box(material("turf", (0.045, 0.155, 0.045), 0.9), (200, 300, 2), (0, 0, -1.4), bevel=0)
    chance, worn = random.Random(23), material("worn", (0.42, 0.39, 0.38), 0.9)
    deep = 2 * DEEP / 3
    for row in range(3):
        for i in range(2):
            wide = 14.4 + chance.uniform(-1.6, 0.6)
            tone = chance.choice((stone(), worn, worn))
            for across in range(-3, 4):
                for down in range(-3, 4):
                    box(tone, (wide - 0.6, deep - 3.4, 2), (i * 16 + (8 if row % 2 else 0) + across * 32, (row + 0.5 + down * 3) * deep, -0.4), bevel=0.8)


def cobbles():
    """What one walks on over the bridge: the same in each cell."""
    box(mortar(), (200, 300, 2), (0, 0, -1.2), bevel=0)
    for row in range(-9, 9):
        for i in range(-9, 9):
            box((edge(), stones()[0])[(row + i) % 2], (7.2, DEEP / 2 - 1.0, 2), (i * 8 + (4 if row % 2 else 0), (row + 0.5) * DEEP / 2, 0), bevel=1.2)


def plank():
    """The plank from the pier to a boat."""
    for y in (-4, 0, 4):
        box(rail(), (22, 3.6, 2), (0, y, 4), bevel=0.4)
    for x in (-7, 0, 7):
        box(wood(), (1.8, 12, 1), (x, 0, 5.4), bevel=0.2)


THINGS["plank"] = plank
SURFACES = {make.__name__: make for make in (sheer, jetty, paving, cobbles)}
