"""The coast where everything begins, on a grey morning after a night of shelling: sand, basalt,
concrete, and what is left of two armies."""

import math
import random

import stone
from shapes import group
from solids import box, cone, wheel
from stone import bank, blades, plain, rock, rough_look, tube

WAYS = (-64, 0, 64)


def _sand(period=128.0):
    return rough_look("sand", ["#2c2a2e", "#4a4038", "#7c6848", "#a48c60"], 16, period, 0.8, low=0.32, high=0.66)


def _basalt(period=128.0):
    return rough_look("basalt", ["#101418", "#262c34", "#464c50", "#6c6a62"], 22, period, 1.0, cracks=15, low=0.18, high=0.62)


def _concrete(period=64.0):
    return rough_look("concrete", ["#26282a", "#4c4c4a", "#74726a", "#8c887c"], 26, period, 0.35, low=0.30, high=0.62)


def _ground(left, right, period, rise=0.0, seed=1):
    """Sand on rock: the rock comes out of it further down."""
    bank(_sand(period), left, right, 0, height=20, rough=2.2, period=period, seed=seed, rise=rise, rounded=8)
    with group(shift=(0, 5, 0)):
        bank(_basalt(period), left, right, -7, height=80, rough=9, size=26, period=period, seed=seed + 2, rise=rise)
    chance = random.Random(seed)
    for i in range(int((right - left) / 18)):
        x = left + chance.uniform(0, 1) * (right - left)
        size = chance.uniform(1.6, 4.4)
        for shift in (-period, 0, period) if period else (0,):
            rock(_basalt(period), (size * 1.3, size, size), (x + shift, -22 - size * 0.5, rise * (x - left) - chance.uniform(2, 9)), i)


def sand():
    _ground(-70, 200, 128)
    grass = plain("grass", "#5c6440", 0.9)
    for x, seed in ((22, 1), (58, 2), (104, 3)):
        blades(grass, x - 7, x + 7, 0, -20, 8, 26, seed, 2, period=128)


def sandleft():
    _ground(0, 60, 0, seed=3)
    with group(shift=(1.5, 8, -4)):
        bank(_basalt(), 0, 8, 0, height=80, rough=6, size=18)
    for i, z in enumerate((-10, -20, -32, -46)):
        rock(_basalt(), (6 + i, 10, 8), (4, -14, z), i + 20)


def sandright():
    _ground(-60, 0, 0, seed=4)
    for i, z in enumerate((-10, -20, -32, -46)):
        rock(_basalt(), (6 + i, 10, 8), (-4, -14, z), i + 30)


def sandup():
    with group(shift=(0, 0, 0)):
        _slope(0.5)


def sanddown():
    _slope(-0.5)


def _slope(rise):
    """Ground that goes up or down by half of its length, from the origin on."""
    left, right = -24, 88
    with group(shift=(0, 0, rise * left)):
        _ground(left, right, 0, rise, 6)
    for x, seed in ((14, 4), (46, 5)):
        blades(plain("grass", "#5c6440", 0.9), x - 6, x + 6, rise * x, -20, 7, 20, seed, 2)


def _slabs(left, right, period):
    look = _concrete(period)
    for x in range(left, right, 32):
        box(look, (31.2, 44, 9), (x + 16, 0, -4.5), bevel=1.0)
        for row, z in enumerate((-20, -42, -64, -86)):
            box(look, (31.0, 36, 21.4), (x + (16 if row % 2 else 0) + 8, 2, z), bevel=1.2)
    steel = plain("rust", "#6c4630", 0.7, 0.4, worn=0.8, period=period)
    box(steel, (right - left, 1.4, 1.6), ((left + right) / 2, -22.6, -3.0), bevel=0.3)


def wall():
    _slabs(-64, 160, 64)
    stains = rough_look("stain", ["#141618", "#2a2a28"], 9, 64)
    for x in (18, 52):
        for shift in WAYS:
            box(stains, (3.5, 1, 12), (x + shift, -21.0, -16), bevel=0.4, top=(0.6, 1))


def wallleft():
    _slabs(0, 64, 0)


def wallright():
    _slabs(-64, 0, 0)


def pier():
    wood = rough_look("wood", ["#1e1814", "#40342a", "#6a5844", "#8a7860"], 7, 48, 0.8)
    for i in range(-3, 20):
        box(wood, (7.0, 40, 3.0), (i * 8 + 4, 0, -1.5 + 0.35 * math.sin(i * 2.7 * math.pi / 3)), (0, 0, 0), 0.5)
    for z in (-6.5,):
        box(wood, (200, 3, 5), (24, -15, z), bevel=0.5)
        box(wood, (200, 3, 5), (24, 15, z), bevel=0.5)
    for shift in (-48, 0, 48):
        cone(wood, 2.8, 3.2, 60, (8 + shift, -15, -64))
        tube(plain("rope", "#7c7058", 0.9), [(8 + shift, -18, -8), (20 + shift, -19, -13), (34 + shift, -18, -13), (56 + shift, -18, -8)], 0.8)


def bags():
    cloth = rough_look("sack", ["#2c281e", "#5a5038", "#84785a"], 9, 0, 0.5)
    chance = random.Random(3)
    for row, (count, left) in enumerate(((4, 6), (3, 12), (2, 18))):
        for i in range(count):
            for y in (-8, 6):
                at = (left + i * 12 + chance.uniform(-0.8, 0.8), y, 3.6 + row * 6.2)
                box(cloth, (13, 13, 7.0), at, (0, chance.uniform(-5, 5), chance.uniform(-7, 7)), 3.0)


def crate():
    wood = rough_look("planks", ["#1c1a12", "#3e3c28", "#5e5c3c"], 8, 0, 0.6)
    edge = rough_look("edges", ["#26241a", "#504c34", "#767050"], 8, 0, 0.6)
    box(wood, (27, 27, 27), (16, 0, 14), bevel=0.6)
    for z in (2.4, 25.6):
        box(edge, (30, 30, 4.4), (16, 0, z), bevel=0.8)
    for x in (3.4, 28.6):
        box(edge, (4.4, 30, 26), (x, 0, 14), bevel=0.8)
    box(edge, (33, 2, 3.6), (16, -14, 14), (0, 40, 0), 0.4)


def bunker():
    look = _concrete(0)
    box(look, (92, 40, 46), (48, 4, 22), bevel=3, top=(0.92, 0.9))
    box(look, (96, 46, 8), (48, 2, 46), bevel=2)
    dark = plain("slot", "#060708", 0.9)
    box(dark, (52, 8, 7), (48, -18, 30), bevel=0.5)
    box(look, (60, 6, 3), (48, -21, 36), bevel=0.8)
    for i in range(5):
        rock(_basalt(0), (6, 5, 4), (6 + i * 21, -20, 1), i)
    hole = rough_look("burnt", ["#0c0c0c", "#2a2624"], 6)
    rock(hole, (7, 3, 6), (18, -18, 14), 9)


def palm():
    bark = rough_look("bark", ["#1a1612", "#40362a", "#6a5a46"], 5, 0, 1.0)
    top = (10, 0, 74)
    tube(bark, [(0, 0, -2), (2, 0, 24), (3, 0, 50), top], 4.2, 2.6)
    chance = random.Random(5)
    for shade, turn in (("#2c3820", 0), ("#46522c", 0.35), ("#5e6438", 0.7)):
        look = plain(f"leaf{shade}", shade, 0.7)
        for i in range(6):
            angle = i * math.tau / 6 + turn
            out = chance.uniform(27, 36)
            way = (math.cos(angle), math.sin(angle))
            droop = chance.uniform(10, 24)
            spine = [(top[0] + way[0] * out * t, way[1] * out * t, top[2] + 11 * math.sin(t * math.pi * 0.9) - droop * t * t) for t in (0, 0.3, 0.6, 0.8, 1)]
            tube(look, spine, 1.1, 0.3)
            for t in range(2, 16):
                part = t / 16
                x, y = top[0] + way[0] * out * part, way[1] * out * part
                z = top[2] + 11 * math.sin(part * math.pi * 0.9) - droop * part * part
                long = 11 * math.sin(part * math.pi) + 2
                for side in (-1, 1):
                    tip = (x + way[0] * 4 - way[1] * side * long * 0.6, y + way[1] * 4 + way[0] * side * long * 0.6, z - long * 0.75)
                    tube(look, [(x, y, z), tip], 1.0, 0.2, 4)


def stump():
    bark = rough_look("char", ["#0c0a0a", "#241e1a", "#4a3e34"], 5, 0, 1.0)
    tube(bark, [(0, 0, -2), (1, 0, 16), (4, 0, 34)], 4.6, 3.4)
    for x, z in ((2, 40), (5, 42), (6.5, 38)):
        cone(bark, 1.6, 0.1, z - 30, (x, 0, 30))
    rock(bark, (8, 7, 3), (0, 0, 0), 2)


def wreck():
    """A landing craft that did not make it."""
    hull = plain("hull", "#4c5450", 0.6, 0.4, worn=0.9)
    rust = plain("rusty", "#5a3a28", 0.8, 0.3, worn=0.9)
    with group(about=(56, 0, 0), turn=(0, 9, 0)):
        box(hull, (100, 38, 26), (54, 4, 14), bevel=3, top=(1.06, 1.0))
        box(rust, (104, 42, 4), (54, 4, 28), bevel=1)
        box(hull, (24, 26, 20), (22, 6, 40), bevel=2, top=(0.86, 0.9))
        box(plain("glass", "#101820", 0.2), (18, 2, 6), (22, -7.4, 43), bevel=0.4)
        cone(rust, 1.0, 0.8, 22, (14, 6, 50))
        for i in range(6):
            wheel(rust, 3.6, 3, (36 + i * 12, -17, 12))
        box(rust, (5, 36, 34), (112, 4, 16), (0, 38, 0), 1)
    rock(rough_look("burnt2", ["#080808", "#1e1a18"], 6), (12, 4, 8), (74, -15, 14), 4)
    for i, x in enumerate((8, 40, 90)):
        rock(_sand(0), (16, 8, 6), (x, -17, 0), i)


def hedgehog():
    steel = plain("beam", "#5a4438", 0.7, 0.4, worn=0.8)
    for turn in ((0, 45, 20), (0, -45, -20), (48, 0, 45)):
        box(steel, (40, 4, 4), (0, 0, 13), turn, 0.4)
        box(steel, (40, 6.4, 1.4), (0, 0, 13), turn, 0.3)


def wire():
    steel = plain("wire", "#76706a", 0.5, 0.6)
    points = []
    for i in range(0, 120):
        turn = i / 9 * math.tau
        points.append((-4 + i * 0.62, 6 * math.cos(turn), 9 + 9 * math.sin(turn)))
    tube(steel, points, 0.55)
    for x in (6, 34, 60):
        box(plain("beam", "#5a4438", 0.7, 0.4, worn=0.8), (2, 2, 22), (x, 0, 10), (0, 8, 0), 0.3)


def drums():
    for i, (x, y, color) in enumerate(((8, 4, "#5a2c20"), (24, 2, "#40483a"), (15, -9, "#6a5430"))):
        look = plain(f"drum{i}", color, 0.5, 0.4, worn=0.9)
        cone(look, 7.4, 7.4, 24, (x, y, 0), bevel=0.8)
        for z in (8, 16):
            cone(look, 7.9, 7.9, 1.2, (x, y, z))


# ---- Behind it ----

def _peaks(spots, seed):
    """Mountains of few large, flat faces: far away there are too few colours for anything smaller.
    They repeat after 512 pixels."""
    look = plain("far", "#808080", 1.0)
    chance = random.Random(seed)
    for x, wide, high in spots:
        lean, turn = chance.uniform(-0.15, 0.15) * wide, chance.uniform(0, 70)
        for shift in (-512, 0, 512):
            mountain = cone(look, wide, wide * 0.10, high, (x + shift + lean, 0, -2), (0, 0, turn), sides=7)
            mountain.scale.y = 0.5


def ridge():
    """Mountains behind the coast, which are hardly more than a shape."""
    _peaks(((40, 90, 46), (128, 70, 33), (236, 74, 24), (330, 60, 18), (412, 84, 34), (482, 66, 50)), 3)


def cliffs():
    """The two ends of the bay, with a stack of rock in the water before each."""
    _peaks(((8, 52, 50), (54, 44, 36), (92, 30, 20), (128, 14, 11), (398, 12, 17), (440, 34, 25), (482, 46, 42)), 8)


def fleet():
    """What fires at the beach."""
    hull = plain("ship", "#808080", 0.6)
    for x, y, size in ((268, -20, 1.0), (366, 10, 0.6), (180, 10, 0.5)):
        with group(shift=(x, y, -1), size=size):
            box(hull, (118, 16, 13), (0, 0, 5), bevel=1, top=(1.14, 1.3))
            for w, z, shift in ((50, 15, -6), (30, 24, -10), (13, 35, -8)):
                box(hull, (w, 10, 11), (shift, 0, z), bevel=0.8)
            cone(hull, 1.4, 0.5, 26, (-8, 0, 37))
            box(hull, (9, 3, 3), (-8, 0, 47), bevel=0.6)
            for gun in (32, 46, -38):
                box(hull, (13, 9, 7), (gun, 0, 14), bevel=1)
                tube(hull, [(gun, 0, 16), (gun + (19 if gun > 0 else -19), 0, 21)], 1.2)


def clouds():
    """Smoke and clouds, which repeat after 256 pixels."""
    look = plain("cloud", "#c0c0c0", 1.0)
    chance = random.Random(5)
    for x, z, size in ((50, 2, 1.0), (128, -12, 0.8), (200, 8, 1.2)):
        for i in range(34):
            out = chance.uniform(-1, 1)
            ball = size * (15 - 9 * abs(out)) * chance.uniform(0.7, 1.15)
            for shift in (-256, 0, 256):
                rock(look, (ball * 1.9, ball, ball * 0.8), (x + shift + out * 62 * size, chance.uniform(-12, 12), z + ball * 0.55 * chance.uniform(0.3, 1.1)), i, 0.30)


def build(name, _):
    globals()[name]()
