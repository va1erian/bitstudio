"""Where they looked at what they had found, until it looked back."""

import random

import stone
from solids import box, cone
from stone import plain, rock, rough_look, tube


def _flesh(period=0.0):
    return rough_look("flesh", ["#180408", "#4c1418", "#84343a", "#b06860"], 9, period, 0.9, rough=0.3, low=0.3, high=0.68)


def _white(period=64.0):
    return rough_look("enamel", ["#20282a", "#4c5a5a", "#76847e", "#98a498"], 22, period, 0.2, rough=0.35, low=0.28, high=0.62)


def _dark():
    return plain("gap", "#06090a", 0.8)


def _vein(points, thick):
    tube(_flesh(), points, thick, thick * 0.5)


def _floor(left, right, period):
    look = _white(period)
    for x in range(int(left), int(right), 32):
        box(look, (31, 44, 5), (x + 16, 0, -2.5), bevel=0.7)
        for z in (-17, -43, -69):
            box(look, (31, 36, 25), (x + 16, 2, z), bevel=1.2)
    box(plain("line", "#a86c20", 0.5, worn=0.6, period=period), (right - left, 1.6, 2), ((left + right) / 2, -22.6, -3), bevel=0.2)
    box(_dark(), (right - left, 2, 1.6), ((left + right) / 2, -20, -5.6), bevel=0.1)


def tiles():
    _floor(-64, 128, 64)
    vent = _dark()
    for shift in (-64, 0, 64):
        for z in (-14, -17, -20):
            box(vent, (17, 1.4, 1.4), (48 + shift, -16.4, z), bevel=0.2)


def tilesleft():
    _floor(0, 64, 0)


def tilesright():
    _floor(-64, 0, 0)


def growth():
    """What creeps over the floor from the deep."""
    chance = random.Random(4)
    flesh = _flesh(128)
    for i in range(34):
        x, size = chance.uniform(0, 128), chance.uniform(4, 11)
        for shift in (-128, 0, 128):
            rock(flesh, (size * 1.5, 7, size * 0.55), (x + shift, -21 + chance.uniform(0, 5) if shift else -20, -1 - i % 4 * 2.2), i, 0.3, 3)
    for i in range(9):
        x, long = 7 + i * 14, 10 + i * 7 % 13
        tube(flesh, [(x, -23, -2), (x + 3, -25, -long * 0.6), (x + 1, -24, -long - 4)], 3.0, 0.8)
    bead = plain("bead", "#a8b838", 0.2, glow=0.5)
    for i in range(7):
        rock(bead, (1.7, 1.5, 1.7), (9 + i * 18, -27, -2 - i % 3 * 3), i, 0.05, 2)


def _case(whole):
    steel = plain("frame", "#48524e", 0.4, 0.5, worn=0.7)
    for z in (0, 66):
        cone(steel, 18, 18, 8, (20, 0, z), bevel=1.5)
    inside = plain("fluid", "#2c5c44", 0.3, glow=0.35)
    if whole:
        cone(inside, 14.5, 14.5, 58, (20, 2, 8))
        body = _flesh()
        rock(body, (5.4, 5, 6.6), (20, -13, 48), 2, 0.2)
        rock(body, (6.5, 5, 11), (20, -12, 31), 3, 0.3)
        for side in (-1, 1):
            tube(body, [(20 + side * 5, -13, 38), (20 + side * 9, -14, 29), (20 + side * 5, -15, 24)], 1.9, 0.9)
            tube(body, [(20 + side * 3, -13, 23), (20 + side * 5, -14, 16), (20 + side * 2, -14, 10)], 2.2, 0.9)
        rock(plain("bead", "#a8b838", 0.2, glow=0.5), (1.3, 1, 1.3), (22, -17.6, 49), 1, 0.05, 2)
    else:
        box(_dark(), (27, 3, 58), (20, 8, 37), bevel=1)
        chance = random.Random(1)
        glass = plain("shard", "#6c9080", 0.1, 0.2)
        for i in range(8):
            box(glass, (4.6, 1, chance.uniform(6, 17)), (7 + i * 3.8, -10, 11), (0, chance.uniform(-12, 12), 0), 0.1, top=(0.1, 1))
            box(glass, (4.6, 1, chance.uniform(5, 13)), (7 + i * 3.8, -10, 62), (0, 180 + chance.uniform(-12, 12), 0), 0.1, top=(0.1, 1))
        _vein([(12, -8, 9), (16, -14, 6), (22, -17, 1), (30, -20, -1)], 3.4)
    for x in (4, 36):
        box(steel, (3.4, 4, 60), (x, -4, 37), bevel=0.8)


def tube_():
    _case(True)


def broken():
    _case(False)


def shelf():
    box(_white(48), (240, 36, 4), (24, 0, -2), bevel=0.8)
    box(plain("frame", "#48524e", 0.4, 0.5, worn=0.7), (240, 3, 5), (24, -16, -7), bevel=0.5)
    for shift in (-48, 0, 48):
        tube(plain("frame", "#48524e", 0.4, 0.5, worn=0.7), [(6 + shift, -14, -6), (12 + shift, -14, -14), (24 + shift, -14, -15)], 1.2)


def desk():
    look = _white(0)
    box(look, (60, 24, 5), (32, 0, 18), bevel=1)
    for x in (8, 56):
        box(look, (9, 20, 16), (x, 0, 8), bevel=1)
    box(_dark(), (17, 8, 13), (20, 4, 28), bevel=1.2)
    box(plain("lit", "#58c0a0", 0.3, glow=1.2), (13, 2, 9), (20, -0.6, 28.4), bevel=0.4)
    for x, color in ((38, "#6c8c38"), (45, "#a05030"), (52, "#58888c")):
        cone(plain(f"flask{x}", color, 0.2, glow=0.4), 3.2, 1.3, 9, (x, -2, 20.5))
    _vein([(60, -8, 22), (50, -13, 18), (44, -14, 8), (46, -14, -1)], 2.4)


def door():
    frame = plain("frame", "#48524e", 0.4, 0.5, worn=0.7)
    box(frame, (46, 16, 70), (24, 4, 35), bevel=2)
    for x in (15, 33):
        box(_white(0), (16, 4, 58), (x, -4, 31), bevel=1.2)
        for z in (14, 30, 46):
            box(plain("line", "#a86c20", 0.5, worn=0.6), (12, 1, 2), (x, -6.4, z), bevel=0.1)
    box(plain("alarm", "#e03020", 0.3, glow=2), (12, 3, 3.4), (24, -4, 65), bevel=0.8)


def drip():
    """Flesh that hangs from the ceiling."""
    chance = random.Random(7)
    flesh = _flesh(64)
    for i in range(22):
        x, size = chance.uniform(0, 64), chance.uniform(5, 11)
        for shift in (-64, 0, 64):
            rock(flesh, (size * 1.4, 8, size * 0.7), (x + shift, 0, -2 - i % 3 * 3), i, 0.3, 3)
    for i in range(8):
        x, long = 4 + i * 8, 14 + i * 11 % 27
        tube(flesh, [(x, -5, -6), (x + 2, -7, -long * 0.7), (x, -6, -long - 6)], 3.2, 0.5)


def lift():
    """The floor of a lift that goes down for a long time."""
    steel = rough_look("liftsteel", ["#101416", "#2c3434", "#4c5650"], 16, 0, 0.3, rough=0.4, metal=0.4)
    box(steel, (252, 44, 5), (128, 0, -2.5), bevel=1)
    box(steel, (252, 40, 18), (128, 2, -14), bevel=2)
    for x in range(6, 250, 16):
        box(plain("line", "#a86c20", 0.5, worn=0.6), (8, 1.6, 4), (x + 4, -19, -8), (0, 30, 0), 0.1)
        box(_dark(), (9, 2, 6), (x + 4, -18.2, -17), bevel=0.6)
    for x in (4, 252):
        box(plain("frame", "#48524e", 0.4, 0.5, worn=0.7), (8, 46, 27), (x, 0, -12), bevel=2)


def _panes(row_y, step, glow):
    frame = rough_look("farwall", ["#0c1214", "#1e2a2c", "#364442"], 26, 512, 0.4)
    for i in range(-4, 16):
        x = i * step
        box(frame, (step - 58, 20, 300), (x, row_y, 80), bevel=2)
        box(frame, (step, 20, 60), (x + step / 2, row_y, 200), bevel=2)
        box(frame, (step, 20, 60), (x + step / 2, row_y, 10), bevel=2)
        cone(glow, 13, 13, 90, (x + step / 2, row_y + 20, 50))
        rock(plain("shape", "#0c1410", 0.8), (7, 4, 22), (x + step / 2 + 2, row_y + 4, 92), i, 0.5)


def labfar():
    """Cases behind windows, row after row, each with somebody in it."""
    stone.haze(-20, 420, "#33504c")
    _panes(150, 128, plain("fluidfar", "#4c9068", 0.3, glow=0.8))
    chance = random.Random(9)
    floor = rough_look("farfloor", ["#080c0c", "#1a2424", "#303c3a"], 20, 512, 0.3)
    box(floor, (1600, 420, 8), (256, 160, -24), bevel=0)
    flesh = rough_look("farflesh", ["#14060a", "#3c1418", "#6c2c30"], 14, 512, 0.9, rough=0.4)
    for i in range(60):
        x, z = chance.uniform(0, 512), chance.choice((206, 200, -12)) + chance.uniform(-9, 9)
        for shift in (-512, 0, 512):
            rock(flesh, (chance.uniform(14, 30), 14, chance.uniform(5, 14)), (x + shift, 122, z), i, 0.4, 3)
    for i in range(9):
        x = i * 57 + 12
        for shift in (-512, 0, 512):
            tube(flesh, [(x + shift, 118, 214), (x + shift + 12, 116, 150), (x + shift - 6, 116, 80), (x + shift + 5, 112, -20)], 4.6 if i % 2 else 2.4, 1.8)


def shaftfar():
    """The wall of the shaft: it repeats after 256 pixels both ways."""
    stone.haze(-40, 120, "#28383a")
    wall = rough_look("shaft", ["#0a0e10", "#20282a", "#3c4644"], 20, 256, 0.6)
    frame = plain("frame", "#48524e", 0.4, 0.5, worn=0.7, period=256)
    for row in range(-2, 6):
        z = -row * 64 / stone.RISE
        for i in range(-2, 7):
            box(wall, (62, 10, 63), (i * 64 + 32, 40, z - 32), bevel=3)
            if (i + row) % 3 == 0:
                box(_dark(), (36, 6, 30), (i * 64 + 32, 34, z - 32), bevel=2)
        box(frame, (900, 8, 5), (128, 28, z), bevel=0.8)
    for x in (24, 152, 232):
        for shift in (-256, 0, 256):
            box(frame, (12, 12, 700), (x + shift, 20, -128), bevel=1)
    for row in range(-1, 5):
        z = (-row * 128 - 40) / stone.RISE
        for x in (92, 200):
            box(plain("lampfar", "#d8a048", 0.3, glow=1.8), (14, 4, 5), (x, 26, z), bevel=1)
        flesh = rough_look("farflesh", ["#14060a", "#3c1418", "#6c2c30"], 14, 256, 0.9, rough=0.4)
        for k in range(7):
            rock(flesh, (22, 10, 13), (104 + k * 8, 26, z - 30 - k * 5), k, 0.4, 3)


def build(name, _):
    {"tube": tube_}.get(name, globals()[name])()
