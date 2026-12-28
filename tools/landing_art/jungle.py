"""The jungle behind the coast: wet earth, roots, dead trees, and what somebody built there long
before the army."""

import math
import random

import stone
from shapes import group
from solids import box
from stone import bank, blades, plain, rock, rough_look, tube


def _moss(period=128.0):
    return rough_look("moss", ["#0e140c", "#24301a", "#445028", "#6c7438"], 11, period, 0.9, low=0.32, high=0.68)


def _earth(period=128.0):
    return rough_look("earth", ["#0c0a08", "#241c14", "#443426", "#625038"], 18, period, 1.0, cracks=11, low=0.2, high=0.66)


def _bark(name="bark"):
    return rough_look(name, ["#0c0c0a", "#28261e", "#4a4434", "#6a6450"], 6, 0, 1.0)


def _ground(left, right, period, rise=0.0, seed=1):
    bank(_moss(period), left, right, 0, height=16, rough=3, period=period, seed=seed, rise=rise, rounded=7)
    with group(shift=(0, 5, 0)):
        bank(_earth(period), left, right, -5, height=80, rough=8, size=20, period=period, seed=seed + 2, rise=rise)
    chance = random.Random(seed)
    for i in range(int((right - left) / 22)):
        x = left + chance.random() * (right - left)
        foot = rise * (x - left)
        for shift in (-period, 0, period) if period else (0,):
            tube(_bark(), [(x + shift, -21, foot - 5), (x + shift + 6, -25, foot - 16), (x + shift + 2, -24, foot - 30), (x + shift + 9, -22, foot - 48)], 1.9, 0.5)


def _tufts(places, rise=0.0, period=0.0):
    for i, (x, color) in enumerate(places):
        blades(plain(f"tuft{color}", color, 0.8), x - 8, x + 8, rise * x, -20, 9, 26, i, 1.5, period=period)


def moss():
    _ground(-70, 200, 128)
    _tufts(((14, "#4c6428"), (44, "#38502c"), (76, "#5c6c30"), (112, "#38502c")), period=128)


def mossleft():
    _ground(0, 60, 0, seed=3)
    for i, z in enumerate((-9, -20, -33, -47)):
        rock(_earth(0), (6 + i, 10, 8), (4, -14, z), i + 20)
    _tufts(((8, "#4c6428"),))


def mossright():
    _ground(-60, 0, 0, seed=4)
    for i, z in enumerate((-9, -20, -33, -47)):
        rock(_earth(0), (6 + i, 10, 8), (-4, -14, z), i + 30)
    _tufts(((-10, "#4c6428"),))


def _slope(rise):
    with group(shift=(0, 0, rise * -24)):
        _ground(-24, 88, 0, rise, 6)
    _tufts(((14, "#4c6428"), (46, "#5c6c30")), rise)


def mossup():
    _slope(0.5)


def mossdown():
    _slope(-0.5)


def log():
    """A fallen tree that one walks on."""
    bark = rough_look("log", ["#12100c", "#32291e", "#5a4a36", "#7a6a50"], 8, 48, 1.0)
    tube(bark, [(x, 0, -9) for x in range(-60, 140, 20)], 9)
    for shift in (-48, 0, 48):
        for i, (x, y, z) in enumerate(((6, -5, -1), (20, 2, 0), (33, -4, -1), (44, 3, 0))):
            rock(_moss(48), (8, 7, 2.4), (x + shift, y, z), i)
        tube(_bark(), [(26 + shift, -8, -12), (28 + shift, -10, -18), (25 + shift, -9, -26)], 1.4, 0.4)


def trunk():
    """A piece of a tree, which goes on above and below."""
    bark = _bark("giant")
    for z in (0, 64, -64):
        for i in range(9):
            angle = math.pi + math.pi * i / 8
            x, y = 24 + 16 * math.cos(angle), 12 * math.sin(angle)
            tube(bark, [(x, y, z - 70), (x + 1.5 * math.sin(i), y, z - 38), (x, y, z - 6)], 4.4)
    tube(plain("creeper", "#3c4c24", 0.8), [(10 + 13 * math.sin(z / 64 * math.tau), -15, -z) for z in range(-32, 104, 8)], 1.6)


def roots():
    bark = _bark("giant")
    for i in range(9):
        out = (i - 4) * 9
        tube(bark, [(32 + out * 0.4, -4, 44), (32 + out * 0.6, -8, 24), (32 + out, -14, 7), (32 + out * 1.1, -20, -2)], 5.4, 2.2)
    _tufts(((8, "#38502c"), (54, "#4c6428")))


def fern():
    chance = random.Random(2)
    for i in range(11):
        angle = math.pi * (0.08 + 0.84 * i / 10)
        out = chance.uniform(20, 27)
        look = plain(f"frond{i % 3}", ("#2c4420", "#44602c", "#647838")[i % 3], 0.7)
        spine = [(24 + math.cos(angle) * out * t, -4 - i % 3 * 2, out * math.sin(angle) * t - 9 * t * t * abs(math.cos(angle))) for t in (0, 0.35, 0.7, 1)]
        tube(look, spine, 1.0, 0.3)
        for t in range(3, 14):
            part = t / 14
            x = 24 + math.cos(angle) * out * part
            z = out * math.sin(angle) * part - 9 * part * part * abs(math.cos(angle))
            long = 6.5 * math.sin(part * math.pi * 0.85) + 1
            for side in (-1, 1):
                tube(look, [(x, -5, z), (x + side * long * math.sin(angle), -7, z - side * long * math.cos(angle) - 1.5)], 0.9, 0.3, 4)


def vines():
    for i, (x, long) in enumerate(((5, 50), (13, 34), (21, 60), (30, 42), (38, 56), (44, 26))):
        look = plain(f"vine{i % 2}", ("#2c4020", "#48582c")[i % 2], 0.8)
        tube(look, [(x, 0, 4), (x + 2 * math.sin(i), 0, -long / 2), (x, 0, -long)], 1.1, 0.7)
        for z in range(4, long, 6):
            rock(look, (2.8, 1.5, 1.8), (x + (3 if z // 6 % 2 else -3), -1, -z), z, 0.2, 2)


def _old():
    return rough_look("old", ["#121610", "#30362c", "#56584a", "#767260"], 12, 0, 0.8, cracks=0, low=0.3, high=0.66)


def ruin():
    look = _old()
    for x, z, wide, high in ((12, 11, 23, 21), (36, 11, 23, 21), (24, 33, 46, 21)):
        box(look, (wide, 34, high), (x, 2, z), bevel=1.4)
    box(rough_look("carved", ["#080a08", "#1c2018"], 8), (20, 2, 9), (24, -15.4, 33), bevel=0.6)
    for i, (x, z) in enumerate(((4, 44), (20, 45), (40, 44))):
        rock(_moss(0), (9, 12, 3), (x, 0, z), i)
    tube(plain("creeper", "#3c4c24", 0.8), [(42, -16, 46), (44, -18, 30), (38, -18, 18), (42, -18, 2)], 1.4)


def idol():
    """A god with an open mouth, who has seen better days."""
    look = _old()
    box(look, (44, 32, 12), (24, 2, 6), bevel=1.5)
    box(look, (36, 28, 40), (24, 2, 32), bevel=4, top=(0.9, 0.9))
    box(look, (42, 30, 9), (24, 2, 57), bevel=2)
    box(look, (24, 24, 10), (24, 2, 65), bevel=3)
    dark = plain("deep", "#040504", 0.9)
    box(dark, (20, 6, 9), (24, -13, 22), bevel=2)
    for x in (15, 33):
        box(dark, (7, 6, 5), (x, -13, 41), (0, 12 if x < 24 else -12, 0), 1.4)
        rock(plain("glow", "#c86020", 0.4, glow=1.5), (1.8, 1.5, 1.5), (x, -15, 41), 1, 0.1, 2)
    for x in range(16, 34, 4):
        box(look, (2.6, 3, 4), (x, -16, 25), bevel=0.4)
    box(look, (7, 6, 12), (24, -14, 34), bevel=1.5, top=(0.6, 0.8))
    rock(_moss(0), (18, 14, 4), (20, 0, 69), 5)


def skull():
    bone = rough_look("bone", ["#2a261c", "#686048", "#a09870"], 7, 0, 0.6)
    rock(bone, (11, 8, 8), (15, -4, 9), 1, 0.12)
    dark = plain("deep", "#040504", 0.9)
    for x in (11, 20):
        rock(dark, (2.6, 2, 2.6), (x, -11.2, 9), 1, 0.1, 2)
    box(bone, (11, 6, 5), (16, -7, 2), bevel=1)


def swamp():
    water = rough_look("swampy", ["#060a08", "#141e14", "#2c3a22", "#4c5830"], 10, 64, 0.5, rough=0.25, low=0.34, high=0.7)
    bank(water, -70, 140, 0, height=60, rough=1, size=16, period=64)
    for x in (12, 40, 55):
        for shift in (-64, 0, 64):
            rock(_moss(64), (5, 4, 0.8), (x + shift, -10 + x % 7, 0.6), x, 0.2, 3)


def _forest(seed, colors, rows, leaves=True):
    """Trees behind trees: each row is farther away, and paler."""
    chance = random.Random(seed)
    for row, (y, count, thick) in enumerate(rows):
        look = rough_look(f"far{row}", colors, 12, 512, 0.8, low=0.25, high=0.75)
        for i in range(count):
            x = (i + chance.uniform(0.1, 0.9)) * 512 / count
            lean, wide = chance.uniform(-14, 14), thick * chance.uniform(0.6, 1.2)
            for shift in (-512, 0, 512):
                tube(look, [(x + shift, y, -60), (x + shift + lean * 0.3, y, 60), (x + shift + lean, y, 250)], wide * 1.3, wide)
                for k in range(3):
                    way = chance.choice((-1, 1)) if shift == -512 else (1 if (i + k) % 2 else -1)
                    z = 70 + 40 * k + i * 7 % 30
                    tube(look, [(x + shift + lean * 0.4, y, z), (x + shift + way * 22, y - 3, z + 16), (x + shift + way * 48, y - 4, z + 18)], wide * 0.4, 1)
        if leaves:
            for i in range(count * 5):
                x, z = chance.uniform(0, 512), 205 - row * 14 + chance.gauss(0, 15)
                size = chance.uniform(12, 24)
                for shift in (-512, 0, 512):
                    rock(look, (size, 8, size * 0.55), (x + shift, y - 6, z), i, 0.6, 3)


def junglefar():
    stone.haze(-20, 330, "#6c8068")
    _forest(4, ["#080c08", "#1c2818", "#38482c"], ((20, 5, 9), (110, 8, 6), (210, 12, 4)))
    floor = rough_look("floor", ["#0a0e0a", "#1e2a18", "#34402a"], 20, 512, 1.0)
    box(floor, (1600, 420, 8), (256, 200, -22), bevel=0)


def fallsfar():
    """Water that comes down between cliffs."""
    stone.haze(-40, 360, "#78888c")
    cliff = rough_look("cliffs", ["#0a0e10", "#20282a", "#404a46", "#5c6454"], 24, 512, 1.0, cracks=22, low=0.2, high=0.7)
    chance = random.Random(6)
    for x, wide in ((40, 70), (150, 40), (250, 36), (390, 60), (480, 50)):
        for z in range(-20, 260, 34):
            for shift in (-512, 0, 512):
                rock(cliff, (wide * chance.uniform(0.8, 1.05), 26, 30), (x + shift, 140, z), x + z, 0.4)
    water = rough_look("fall", ["#30484c", "#64807c", "#a4b4a8", "#d8dcc8"], 9, 512, 0.6, rough=0.4, low=0.34, high=0.62)
    for x, wide in ((100, 44), (204, 40), (318, 66)):
        for i in range(int(wide / 5)):
            tube(water, [(x - wide / 2 + i * 5, 148, 262), (x - wide / 2 + i * 5 + chance.uniform(-2, 2), 128, 180), (x - wide / 2 + i * 5, 122, -20)], 4.2)
        for i in range(12):
            rock(water, (12, 9, 7), (x + chance.uniform(-wide, wide) * 0.6, 100, -14 + chance.uniform(-3, 9)), i, 0.5)
    pool = rough_look("pool", ["#0c1618", "#24383a", "#54685c"], 16, 512, 0.8, rough=0.3)
    box(pool, (1600, 200, 4), (256, 20, -22), bevel=0)


def build(name, _):
    globals()[name]()
