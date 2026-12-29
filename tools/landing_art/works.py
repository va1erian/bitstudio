"""The works in the mountain where the army made whatever it sent down to the coast."""

import random

import stone
from solids import box, cone, wheel
from stone import bank, plain, rock, rough_look, tube


def _steel(period=64.0):
    return rough_look("steel", ["#14161a", "#34363a", "#565654", "#78746a"], 18, period, 0.35, rough=0.45, metal=0.4, low=0.3, high=0.66)


def _rust(period=0.0):
    return plain("rust", "#7c4828", 0.7, 0.3, worn=0.8, period=period)


def _dark():
    return plain("gap", "#08080a", 0.8)


def _stripes(left, right, z, y=-22.6):
    yellow, black = plain("yellow", "#b88820", 0.6, worn=0.6), _dark()
    box(black, (right - left, 1.4, 4), ((left + right) / 2, y, z), bevel=0.2)
    for x in range(int(left), int(right), 8):
        box(yellow, (4, 1.8, 4), (x + 4, y - 0.2, z), (0, 30, 0), 0.1)


def _floor(left, right, period):
    look = _steel(period)
    middle, wide = (left + right) / 2, right - left
    box(look, (wide, 44, 4), (middle, 0, -2), bevel=0.8)
    for x in range(int(left), int(right), 8):
        box(_dark(), (1.6, 40, 0.8), (x + 4, 0, 0.1), bevel=0.1)
    _stripes(left, right, -5)
    box(_dark(), (wide, 30, 90), (middle, 6, -52), bevel=0)
    for x in range(int(left) // 32 * 32, int(right) + 1, 32):
        if period or left + 3 < x < right - 3:
            box(_rust(period), (6, 38, 90), (x, 0, -52), bevel=1)
        if period or left + 8 < x + 16 < right - 8:
            for k in range(3):
                box(look, (23, 8, 21), (x + 16, -9, -19 - k * 24), bevel=2)
                cone(_rust(period), 1.4, 1.0, 1.4, (x + 8, -13, -12 - k * 24), (90, 0, 0), 8)
                cone(_rust(period), 1.4, 1.0, 1.4, (x + 24, -13, -26 - k * 24), (90, 0, 0), 8)


def grate():
    _floor(-64, 128, 64)


def grateleft():
    _floor(0, 64, 0)


def grateright():
    _floor(-64, 0, 0)


def girder():
    look = _rust(48)
    box(_steel(48), (240, 36, 3), (24, 0, -1.5), bevel=0.4)
    for z in (-5, -19):
        box(look, (240, 4, 3.4), (24, -15, z), bevel=0.4)
    for shift in (-48, 0, 48, 96):
        for x, turn in ((12, 46), (36, -46)):
            box(look, (22, 3, 2.6), (x + shift, -15, -12), (0, turn, 0), 0.3)


def belt():
    """What stands on it goes to the left."""
    rubber = rough_look("rubber", ["#0c0c0e", "#1e1e20", "#34322e"], 6, 32, 0.4)
    box(rubber, (200, 38, 3), (16, 0, -1.5), bevel=0.4)
    for x in range(-64, 96, 8):
        box(plain("cleat", "#a07420", 0.6), (2, 38, 1), (x + 3, 0, 0.4), bevel=0.2)
    box(rubber, (200, 38, 3), (16, 0, -13), bevel=0.4)
    for x in range(-64, 96, 16):
        wheel(_steel(0), 4.4, 38, (x + 8, 0, -7.4))
        wheel(_rust(), 1.6, 40, (x + 8, 0, -7.4))


def tank():
    look = plain("vessel", "#66705c", 0.5, 0.4, worn=0.9)
    cone(look, 27, 27, 66, (32, 6, 8), bevel=3)
    rock(look, (27, 27, 10), (32, 6, 74), 0, 0.0)
    for z in (14, 40, 66):
        cone(_rust(), 28.4, 28.4, 3, (32, 6, z), bevel=0.5)
    _stripes(12, 52, 27, -22.4)
    glass = plain("melt", "#e06820", 0.3, glow=1.6)
    box(_dark(), (9, 4, 30), (32, -20.5, 53), bevel=1.5)
    box(glass, (5, 4, 22), (32, -21.5, 50), bevel=1)
    for x in (12, 52):
        box(_rust(), (5, 8, 12), (x, 0, 4), bevel=0.8)


def pipes():
    look, rust = plain("pipe", "#5c6058", 0.4, 0.5, worn=0.8, period=64), _rust(64)
    for z, thick, one in ((-10, 6, look), (-27, 4, rust), (-42, 7, look), (-57, 3, rust)):
        tube(one, [(x, 0, z) for x in range(-64, 160, 16)], thick)
        for shift in (-64, 0, 64):
            for x in (10, 44):
                wheel_at = (x + shift + z % 9, 0, z)
                part = cone(rust, thick * 1.25, thick * 1.25, 4, wheel_at, (0, 90, 0))
                part.location.x -= 2 / 16
    for shift in (-64, 0, 64):
        tube(look, [(28 + shift, -4, 20), (28 + shift, -5, -20), (28 + shift, -5, -90)], 3.4)


def press():
    """The end of a press that comes down, without its rod."""
    look = _steel(0)
    box(look, (18, 18, 40), (24, 0, -18), bevel=1)
    box(_rust(), (44, 34, 18), (24, 0, -46), bevel=1.5)
    _stripes(4, 44, -58, -17.6)
    box(look, (46, 36, 5), (24, 0, -58), bevel=1)


def acid():
    melt = rough_look("lava", ["#5c1404", "#b84008", "#f08c18", "#ffd868"], 11, 64, 0.5, rough=0.5, glow=1.3, low=0.34, high=0.68)
    bank(melt, -70, 140, 0, height=60, rough=1.5, size=16, period=64)


def console():
    look = plain("desk", "#4c5450", 0.5, 0.3, worn=0.8)
    box(look, (44, 22, 18), (24, 2, 9), bevel=1.5)
    box(look, (44, 10, 18), (24, 8, 26), (18, 0, 0), 1.5)
    for i, color in enumerate(("#38b090", "#c06018", "#38b090")):
        box(plain(f"screen{i}", color, 0.3, glow=1.1), (10, 2, 8), (10 + i * 14, 1.6, 28), (18, 0, 0), 0.6)
    for x in range(8, 42, 5):
        box(plain("key", "#a09a80", 0.6), (2.6, 3, 1), (x, -6, 18.4), bevel=0.2)


def crane():
    look = _rust()
    box(look, (96, 12, 5), (48, 0, -5), bevel=0.6)
    box(look, (96, 12, 3), (48, 0, -20), bevel=0.6)
    for x in range(4, 96, 12):
        box(look, (17, 3, 2.4), (x + 5, -5, -12), (0, 46 if x // 12 % 2 else -46, 0), 0.3)
    tube(_dark(), [(60, 0, -20), (60, 0, -42)], 1)
    tube(_steel(0), [(60, 0, -40), (66, 0, -45), (62, 0, -53), (55, 0, -48)], 2.2, 1.2)


def worksfar():
    """A hall that is larger than anybody needs, lit by what is melted in it."""
    stone.haze(20, 560, "#5c4038")
    wall = rough_look("hall", ["#0c0c10", "#22222a", "#3c3a3e"], 24, 512, 0.6)
    glow = plain("furnace", "#ff8428", 0.4, glow=2.2)
    chance = random.Random(5)
    box(wall, (1600, 20, 500), (256, 300, 100), bevel=0)
    for y, step in ((240, 128), (120, 256)):
        for i in range(-3, 12):
            x = i * step + 40
            box(wall, (16 if y == 240 else 26, 20, 400), (x, y, 100), bevel=1)
            box(wall, (step, 14, 9), (x + step / 2, y, 150), bevel=0.5)
            for k in range(4):
                box(wall, (step / 4 * 1.2, 5, 3), (x + step / 4 * (k + 0.5), y - 4, 166), (0, 40 if k % 2 else -40, 0), 0.3)
            box(wall, (step, 14, 7), (x + step / 2, y, 180), bevel=0.5)
    for x in (100, 356):
        for shift in (-512, 0, 512):
            cone(wall, 40, 34, 74, (x + shift, 210, -10))
            cone(wall, 14, 12, 200, (x + shift, 210, 60))
            box(glow, (26, 4, 16), (x + shift, 172, 16), bevel=3)
            box(wall, (30, 5, 3), (x + shift, 170, 17), bevel=0.5)
    for i in range(16):
        x, z = i * 32 + 8, chance.choice((96, 118, 200))
        for shift in (-512, 0, 512):
            box(glow if i % 3 else wall, (5, 3, 9), (x + shift, 288, z), bevel=0.5)
    for z, y in ((60, 180), (212, 150), (132, 200)):
        tube(wall, [(x, y, z) for x in range(-600, 1200, 60)], 6)
    floor = rough_look("ground", ["#08080a", "#1e1a1c", "#3c2c24"], 20, 512, 0.6)
    box(floor, (1600, 420, 8), (256, 180, -24), bevel=0)


def build(name, _):
    globals()[name]()
