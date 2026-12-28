"""The inside of what came down: nothing here was built."""

import math
import random

import stone
from shapes import group
from stone import bank, plain, rock, rough_look, tube


def _meat(period=128.0):
    return rough_look("meat", ["#1c060c", "#4a1820", "#80363c", "#b07064"], 12, period, 1.0, rough=0.28, low=0.3, high=0.68)


def _gut(period=128.0):
    return rough_look("gut", ["#0c0410", "#2c1030", "#542444", "#844858"], 16, period, 1.0, cracks=13, rough=0.35, low=0.2, high=0.68)


def _bone():
    return rough_look("bone", ["#2c2018", "#6c5a44", "#a8987c", "#ccc4a4"], 9, 0, 0.6, rough=0.4)


def _bead():
    return plain("bead", "#a8c038", 0.2, glow=0.7)


def _ground(left, right, period, rise=0.0, seed=1):
    bank(_meat(period), left, right, 0, height=18, rough=4, size=16, period=period, seed=seed, rise=rise, rounded=9)
    with group(shift=(0, 5, 0)):
        bank(_gut(period), left, right, -7, height=80, rough=9, size=18, period=period, seed=seed + 2, rise=rise)
    chance = random.Random(seed)
    for i in range(int((right - left) / 15)):
        x = left + chance.random() * (right - left)
        foot = rise * (x - left)
        for shift in (-period, 0, period) if period else (0,):
            if i % 3:
                tube(_meat(period), [(x + shift, -22, foot - 7), (x + shift + 4, -26, foot - 19), (x + shift - 3, -24, foot - 36)], 2.8, 0.7)
            else:
                rock(_bead(), (2.2, 1.6, 2.2), (x + shift, -25, foot - 11 - i % 4 * 3), i, 0.1, 2)


def meat():
    _ground(-70, 200, 128)


def meatleft():
    _ground(0, 60, 0, seed=3)
    for i, z in enumerate((-9, -20, -33, -47)):
        rock(_gut(0), (6 + i, 10, 8), (4, -14, z), i + 20)


def meatright():
    _ground(-60, 0, 0, seed=4)
    for i, z in enumerate((-9, -20, -33, -47)):
        rock(_gut(0), (6 + i, 10, 8), (-4, -14, z), i + 30)


def meatup():
    with group(shift=(0, 0, -12)):
        _ground(-24, 88, 0, 0.5, 6)


def meatdown():
    with group(shift=(0, 0, 12)):
        _ground(-24, 88, 0, -0.5, 6)


def rib():
    """A bone that one can walk on."""
    for shift in (-48, 0, 48):
        tube(_bone(), [(-6 + shift, 0, -4), (12 + shift, 0, -5), (30 + shift, 0, -5), (54 + shift, 0, -4)], 5.4)
        rock(_bone(), (7, 8, 6.4), (shift, 0, -5), 2, 0.15)
        tube(_meat(48), [(8 + shift, -6, -4), (17 + shift, -7, -13), (28 + shift, -6, -13), (40 + shift, -6, -5)], 1.8)
        tube(_meat(48), [(20 + shift, -6, -12), (22 + shift, -6, -22)], 1.4, 0.4)


def spikes():
    chance = random.Random(2)
    for i in range(16):
        x, high = i * 4 + 2, chance.uniform(11, 20)
        for shift in (-64, 0, 64):
            tube(_bone(), [(x + shift, chance.uniform(-12, 4), -6), (x + shift + 1, -6, high * 0.5), (x + shift + 3 * (-1) ** i, -7, high)], 2.6, 0.2)
    bank(_gut(64), -70, 140, -3, height=40, rough=4, size=14, period=64)


def sac():
    meat = _meat(0)
    rock(meat, (17, 13, 22), (24, 0, 25), 3, 0.12)
    rock(plain("sacglow", "#c07038", 0.25, glow=0.6), (10, 6, 13), (22, -9, 25), 4, 0.1)
    rock(plain("inside", "#2c0c10", 0.5), (4.4, 3, 7), (22, -14.4, 24), 5, 0.4)
    for i in range(6):
        angle = math.pi * (0.1 + 0.16 * i)
        tube(meat, [(24 + 20 * math.cos(angle * 2), -2, 0), (24 + 17 * math.cos(angle), -13, 22), (24, -4, 50)], 1.8, 1.0)


def arch():
    """The ribs of something that died here before."""
    for x, y, size in ((22, 8, 0.8), (54, 0, 1.0), (88, 6, 0.86)):
        tube(_bone(), [(x - 12, y, -4), (x - 20 * size, y - 4, 40 * size), (x - 4, y - 4, 84 * size), (x + 17 * size, y, 104 * size)], 5.6 * size, 1.6)
    tube(_bone(), [(-8, 4, 88), (40, 2, 100), (80, 2, 96), (120, 4, 90)], 5)
    for i in range(8):
        rock(_bone(), (6.5, 7, 6), (2 + i * 15, 2, 92 + 7 * math.sin(i * 0.5)), i, 0.2)


def sinew():
    """A strand from the ceiling to the floor, which goes on above and below."""
    for x, thick, phase in ((12, 6, 0), (30, 8.5, 2), (41, 4, 4)):
        points = [(x + 4 * math.sin(z / 64 * math.tau + phase), 0, -z) for z in range(-64, 136, 8)]
        tube(_gut(0) if thick > 8 else _meat(0), points, thick)
    for z in (10, 42):
        rock(_bead(), (2.4, 2, 2.4), (30, -9, -z), z, 0.1, 2)


def bones():
    bone = _bone()
    rock(bone, (9, 8, 8), (16, -4, 9), 1, 0.15)
    for x in (13, 21):
        rock(plain("deep", "#080206", 0.9), (2.2, 2, 2.4), (x, -11, 10), 1, 0.1, 2)
    for a, b in (((28, -6, 3), (50, -8, 6)), ((32, 0, 9), (48, -6, 2)), ((4, -14, 2), (26, -14, 3))):
        tube(bone, [a, b], 2.0)
        for end in (a, b):
            rock(bone, 2.8, end, 1, 0.1, 2)


def _cave(colors, veins, seed):
    chance = random.Random(seed)
    wall = rough_look("cavern", colors, 34, 512, 1.0, cracks=30, rough=0.4, low=0.22, high=0.72)
    for i in range(70):
        x, z = chance.uniform(0, 512), chance.uniform(-20, 230)
        for shift in (-512, 0, 512):
            rock(wall, (chance.uniform(30, 52), 24, chance.uniform(20, 40)), (x + shift, 220, z), i, 0.35, 3)
    for i in range(13):
        x, thick = i * 40 + chance.uniform(-12, 12), chance.uniform(5, 13)
        for shift in (-512, 0, 512):
            points = [(x + shift + 12 * math.sin(i + k * 0.9), 130 - thick * 3, 220 - k * 32) for k in range(9)]
            tube(wall, points, thick * 1.2, thick)
    return chance, veins


def nestfar():
    """A cavern that breathes: `behind.rv` lets it sway."""
    stone.haze(-30, 330, "#5c2c40")
    chance, _ = _cave(["#0c040c", "#2c1020", "#582838", "#88504c"], True, 3)
    for i in range(26):
        x, z = chance.uniform(0, 512), chance.uniform(10, 200)
        for shift in (-512, 0, 512):
            rock(_bead(), (4, 3, 4), (x + shift, 150, z), i, 0.1, 2)
    box_floor()


def hivefar():
    """Rows of cells, and something waits in each."""
    stone.haze(-30, 330, "#3c2c50")
    chance, _ = _cave(["#08040e", "#201430", "#40284c", "#704c60"], True, 5)
    shell = rough_look("shell", ["#100818", "#34203c", "#64404c"], 9, 512, 0.8, rough=0.3)
    glow = plain("cellglow", "#c87830", 0.3, glow=0.9)
    for row in range(5):
        for i in range(16):
            x, z = i * 32 + row % 2 * 16, 26 + row * 38
            if chance.random() < 0.3:
                continue
            for shift in (-512, 0, 512):
                rock(shell, (17, 10, 19), (x + shift, 150, z), i, 0.12, 3)
                rock(glow if (i * 7 + row) % 4 else plain("empty", "#0c040c", 0.8), (9, 5, 11), (x + shift, 141, z), row, 0.12, 3)
                rock(plain("inmate", "#200c14", 0.6), (4, 3, 6), (x + shift + 1, 136, z - 1), i, 0.4, 3)
    box_floor()


def box_floor():
    floor = rough_look("deepfloor", ["#0a0408", "#241018", "#48202c"], 18, 512, 1.0, rough=0.4)
    bank(floor, -560, 1070, -14, depth=360, height=60, rough=8, size=40, period=512, step=6)


def build(name, _):
    globals()[name]()
