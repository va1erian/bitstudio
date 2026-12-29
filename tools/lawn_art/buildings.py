"""The house, the barn and what else is made of sheets, for Blender's Python.

A wall is a sheet of 8 units that goes on in the next one; `yard.py` puts them together.
"""

import math
import random

from kit import Model, look
from props import BLUE, GREEN, RED, WHITE, YELLOW, wood

# The height of walls up to the eaves, and how high a door of the barn is.
HOUSE_HIGH, BARN_HIGH, GATE_HIGH = 14.0, 13.0, 9.5
PIECE = 8.0
CREAM = (0.80, 0.70, 0.48)


def _siding(model, wide, low, high, color, name, step=0.95):
    """Boards that lie over each other, from edge to edge."""
    paint = look(name, color, 0.8, 0.35, 2.2, (6, 1, 1), 0.72)
    for i in range(math.ceil((high - low) / step)):
        model.box(paint, (wide + 2, 0.12, step), (0, 0.02, low + (i + 0.5) * step), (-5, 0, 0), 0.02, only="fine")


def _stones(model, wide, high):
    """The foot of the wall."""
    chance = random.Random(2)
    x = -wide / 2
    model.box(look("mortar", (0.30, 0.28, 0.25)), (wide + 2, 0.2, high), (0, 0, high / 2), only="fine")
    for i in range(4):
        long = wide / 4
        for row in range(2):
            shade = chance.uniform(0.7, 1.15)
            model.box(look(f"stone{i}{row}", tuple(c * shade for c in (0.42, 0.38, 0.34)), 0.9, 0.4),
                      (long - 0.12, 0.3, high / 2 - 0.1), (x + (i + 0.5) * long + (row % 2) * 0.4, -0.05, (row + 0.5) * high / 2), bevel=0.08, only="fine")


def wall():
    model = Model(112, wide=64, sheet=True)
    _siding(model, PIECE, 1.6, HOUSE_HIGH, CREAM, "cream")
    _stones(model, PIECE, 1.7)
    model.upright(PIECE, 0, HOUSE_HIGH)
    return model


def _pane(model, x, z, wide, high):
    white = look("white", WHITE)
    model.box(white, (wide + 0.9, 0.36, high + 0.9), (x, -0.05, z), bevel=0.06, only="fine")
    model.box(look("room", (0.05, 0.09, 0.13), 0.2), (wide, 0.3, high), (x, -0.12, z), bevel=0.02, only="fine")
    # A curtain on each side, and light in the upper corner.
    for side in (-1, 1):
        model.box(look("curtain", (0.62, 0.30, 0.22)), (wide * 0.2, 0.05, high), (x + side * wide * 0.39, -0.28, z), bevel=0.02, only="fine")
    model.box(look("shine", (0.36, 0.52, 0.62)), (wide * 0.18, 0.02, high * 0.7), (x - 0.1, -0.29, z + 0.3), (0, 28, 0), 0, only="fine")
    model.box(white, (0.22, 0.2, high), (x, -0.25, z), bevel=0.03, only="fine")
    model.box(white, (wide, 0.2, 0.22), (x, -0.25, z + high * 0.12), bevel=0.03, only="fine")


def wall_window():
    model = wall()
    _pane(model, 0, 8.4, 4.4, 5.2)
    model.box(look("sill", GREEN), (5.6, 0.7, 0.9), (0, -0.3, 4.9), bevel=0.08, only="fine")
    model.leaves(look("leaf-light", (0.24, 0.46, 0.09)), 120, (2.7, 0.3, 0.4), 0.22, (0, -0.4, 5.5), 1)
    model.leaves(look("petal", (0.90, 0.10, 0.25)), 60, (2.7, 0.35, 0.45), 0.2, (0, -0.5, 5.7), 2)
    return model


def wall_door():
    model = wall()
    model.box(look("white", WHITE), (5.4, 0.4, 11.6), (0, 0, 5.8), bevel=0.06, only="fine")
    model.box(look("door", (0.05, 0.22, 0.30), 0.5), (4.6, 0.4, 11.0), (0, -0.08, 5.5), bevel=0.06, only="fine")
    for x in (-1.05, 1.05):
        for z, high in ((2.9, 3.6), (8.2, 4.4)):
            model.box(look("door-in", (0.03, 0.14, 0.20), 0.5), (1.6, 0.2, high), (x, -0.22, z), bevel=0.05, only="fine")
    model.lump(look("brass", (0.95, 0.52, 0.06), 0.4), (0.22, 0.2, 0.22), (1.9, -0.4, 5.3), only="fine")
    model.box(look("flap", (0.95, 0.52, 0.06), 0.4), (1.4, 0.1, 0.3), (0, -0.34, 5.2), bevel=0.03, only="fine")
    return model


def shingles():
    """A piece of the roof, which is laid on its slope by `yard.py`."""
    model = Model(64, sheet=True)
    chance = random.Random(3)
    for row in range(9):
        for i in range(-1, 7):
            shade = chance.uniform(0.75, 1.2) if 0 <= i < 6 else 1
            wide = PIECE / 6
            slate = look(f"slate{round(shade * 8)}", tuple(c * shade for c in (0.33, 0.10, 0.06)), 0.8)
            model.box(slate, (wide - 0.1, 1.2, 0.1), ((i + 0.5 + row % 2 * 0.5) * wide - 4, (row - 0.5) * 1 - 3.5, 0.02),
                      (8, 0, 0), 0.03, only="fine")
    model.box(look("under-roof", (0.05, 0.02, 0.01)), (10, 10, 0.1), (0, 0, -0.12), only="fine")
    model.lying(PIECE, PIECE)
    return model


def boards(name, color, model=None, dark=0.5):
    """Upright boards, with gaps between them."""
    model = model or Model(96, wide=64, sheet=True)
    chance = random.Random(4)
    wide = PIECE / 7
    for i in range(-1, 8):
        shade = chance.uniform(0.82, 1.12) if 0 <= i < 7 else 1
        paint = look(f"{name}{round(shade * 10)}", tuple(c * shade for c in color), 0.85, 0.6, 2, (1, 1, 9), dark)
        model.box(paint, (wide - 0.07, 0.2, BARN_HIGH + 1), ((i + 0.5) * wide - 4, 0, BARN_HIGH / 2), bevel=0.03, only="fine")
    model.box(look("gap", (0.01, 0.005, 0.005)), (10, 0.1, BARN_HIGH + 1), (0, 0.1, BARN_HIGH / 2), only="fine")
    return model


def barn_wall():
    model = boards("barn", (0.46, 0.045, 0.03))
    model.box(look("white", WHITE), (10, 0.3, 0.7), (0, -0.06, BARN_HIGH - 0.35), bevel=0.04, only="fine")
    model.upright(PIECE, 0, BARN_HIGH)
    return model


def barn_inside():
    model = boards("old", (0.30, 0.17, 0.08))
    beam = wood("beam", (0.22, 0.12, 0.05), 2)
    model.box(beam, (0.7, 0.5, BARN_HIGH), (-3.6, -0.2, BARN_HIGH / 2), bevel=0.06, only="fine")
    for z in (3.8, 9.6):
        model.box(wood("beam", (0.22, 0.12, 0.05), 0), (10, 0.4, 0.6), (0, -0.15, z), bevel=0.05, only="fine")
    model.upright(PIECE, 0, BARN_HIGH)
    return model


def _gate(model, name, color):
    """A wall of 16 with a way through, 12 wide."""
    model.box(look(name, color, 0.85, 0.6, 2, (1, 1, 9), 0.5), (2.0, 0.3, BARN_HIGH), (-7, 0, BARN_HIGH / 2), bevel=0.02)
    model.box(look(name, color, 0.85, 0.6, 2, (1, 1, 9), 0.5), (2.0, 0.3, BARN_HIGH), (7, 0, BARN_HIGH / 2), bevel=0.02)
    model.box(look(name, color, 0.85, 0.6, 2, (1, 1, 9), 0.5), (12.0, 0.3, BARN_HIGH - GATE_HIGH), (0, 0, (BARN_HIGH + GATE_HIGH) / 2), bevel=0.02)
    white = look("white", WHITE)
    for y in (-0.17, 0.17):
        for x in (-5.7, 5.7):
            model.box(white, (0.6, 0.1, GATE_HIGH + 0.3), (x, y, GATE_HIGH / 2), bevel=0.03, only="fine")
        model.box(white, (12, 0.1, 0.6), (0, y, GATE_HIGH + 0.3), bevel=0.03, only="fine")
        for x in (-7, 7):
            model.box(white, (0.35, 0.1, BARN_HIGH), (x, y, BARN_HIGH / 2), bevel=0.02, only="fine")
    return model


def barn_gate():
    return _gate(Model(128), "barn8", (0.46, 0.045, 0.03))


def tin():
    model = Model(64, sheet=True)
    metal = look("tin-roof", (0.30, 0.33, 0.36), 0.5, 0.5, 1, (1, 5, 1), 0.65)
    for i in range(-1, 9):
        model.box(metal, (0.3, 10, 0.2), (i - 3.5, 0, 0.03), bevel=0.05, only="fine")
        model.box(metal, (0.75, 10, 0.06), (i - 3, 0, 0), bevel=0.02, only="fine")
    model.lying(PIECE, PIECE)
    return model


def rafters():
    """The roof from below. It is turned over by `yard.py`."""
    model = Model(64, sheet=True)
    chance = random.Random(6)
    for i in range(-1, 7):
        shade = chance.uniform(0.8, 1.1) if 0 <= i < 6 else 1
        model.box(look(f"lath{round(shade * 9)}", tuple(c * shade for c in (0.24, 0.13, 0.06)), 0.9, 0.5, 2, (9, 1, 1)),
                  (10, 1.25, 0.1), (0, (i + 0.5) * 8 / 6 - 4, 0), bevel=0.02, only="fine")
    model.box(wood("beam", (0.17, 0.09, 0.04), 1), (0.7, 10, 0.6), (0, 0, 0.25), bevel=0.04, only="fine")
    model.lying(PIECE, PIECE)
    return model


def fence():
    """Pickets with room between them, 16 wide."""
    model = Model(48, wide=128, sheet=True, clear=True)
    white = look("fence", (0.84, 0.83, 0.78), 0.8, 0.35, 2.5, (1, 1, 5), 0.7)
    for i in range(-1, 14):
        x = (i + 0.5) * 16 / 13 - 8
        model.box(white, (0.84, 0.14, 4.7), (x, 0, 2.35), bevel=0.03, only="fine")
        model.rod(white, 0.59, 0.02, 0.8, (x, 0.05, 4.7), (0, 0, 45), 4, only="fine")
    for z in (1.2, 3.7):
        model.box(white, (18, 0.16, 0.5), (0, 0.14, z), bevel=0.03, only="fine")
    model.upright(16, 0, 5.5)
    model.deep = 0.8
    return model


def pool():
    model = Model(128)
    for i, (name, color) in enumerate((("red", RED), ("yellow", YELLOW), ("blue", BLUE))):
        for turn in range(0, 360, 6):
            a = math.radians(turn)
            model.lump(look(name, color, 0.4), (0.42, 0.42, 0.34), (6.6 * math.cos(a), 6.6 * math.sin(a), 0.3 + i * 0.56), detail=2, only="fine")
    water = look("water", (0.05, 0.42, 0.62), 0.2, 0.8, 0.7, (1, 1, 1), 1.9)
    model.rod(water, 6.4, 6.4, 1.3, (0, 0, 0), only="fine")
    model.rod(water, 7.0, 7.0, 1.7, (0, 0, 0), sides=12, only="few")
    model.lump(look("duck", YELLOW), (0.9, 0.6, 0.55), (2, 1, 1.5), only="fine")
    model.deep = 0.7
    return model


def bin_():
    model = Model(64)
    green = look("bin", (0.03, 0.18, 0.12), 0.5)
    model.box(green, (3.0, 3.2, 5.2), (0, 0, 2.9), bevel=0.15, top=(1.12, 1.12))
    model.box(green, (3.7, 3.9, 0.4), (0, 0, 5.6), bevel=0.12)
    model.box(look("white", WHITE), (1.3, 0.1, 1.5), (0, -1.76, 3.6), bevel=0.03, only="fine")
    for x in (-1.3, 1.3):
        model.wheel(look("tyre", (0.035, 0.035, 0.04)), 0.6, 0.4, (x, 1.5, 0.6), 6)
    return model


def wagon():
    """The family's car, whose tyres are higher than those who race past it."""
    model = Model(128, wide=256, joined=True)
    paint = look("wagon", (0.10, 0.30, 0.42), 0.4)
    glass = look("glass", (0.05, 0.12, 0.18), 0.1)
    chrome, black = look("chrome", (0.60, 0.60, 0.58), 0.3), look("tyre", (0.035, 0.035, 0.04))
    model.box(paint, (9.6, 24.5, 3.2), (0, 0, 3.0), bevel=0.4, top=(0.95, 0.98))
    model.box(glass, (8.9, 15.5, 2.9), (0, -3.6, 6.0), bevel=0.3, top=(0.82, 0.80))
    model.box(paint, (7.4, 12.6, 0.3), (0, -3.6, 7.5), bevel=0.12, only="fine")
    for y in (-10.0, -4.6, 0.6):
        model.box(paint, (8.6, 0.5, 2.9), (0, y, 6.0), bevel=0.1, top=(0.9, 1), only="fine")
    model.box(wood("panel", (0.40, 0.20, 0.08), 1), (9.72, 19, 1.3), (0, -1.5, 2.9), bevel=0.05, only="fine")
    for y in (-12.3, 12.3):
        model.box(chrome, (9.8, 0.6, 0.7), (0, y, 1.9), bevel=0.15)
    for side in (-1, 1):
        for y in (-7.6, 7.6):
            model.wheel(look("arch", (0.01, 0.01, 0.01)), 2.1, 1.0, (side * 4.5, y, 1.75), only="fine")
            model.wheel(black, 1.75, 1.3, (side * 4.35, y, 1.7), 10, bevel=0.2)
            model.wheel(chrome, 0.95, 1.36, (side * 4.36, y, 1.7), only="fine", bevel=0.05)
        model.lump(look("lamp", (1.0, 0.85, 0.45)), (0.7, 0.3, 0.7), (side * 3.6, 12.2, 3.4), only="fine")
        model.box(look("rear", (0.75, 0.02, 0.02)), (0.8, 0.3, 1.5), (side * 4.0, -12.2, 3.4), only="fine")
    return model


def laundry():
    """Two sheets and a shirt on a line across the road, seen from both sides."""
    model = Model(64, wide=128)
    pole = wood("pole", (0.40, 0.26, 0.14), 2)
    for x in (-8.4, 8.4):
        model.rod(pole, 0.24, 0.2, 9.6, (x, 0, 0), sides=5)
    for x, wide, low, color, name in ((-4.4, 6.0, 4.9, (0.80, 0.80, 0.82), "sheet"), (1.2, 4.0, 5.6, (0.85, 0.42, 0.40), "shirt"),
                                      (5.4, 3.6, 5.1, (0.30, 0.50, 0.75), "towel")):
        model.cloth(look(name, color, 0.9), [(x - wide / 2, 0.1, low), (x + wide / 2, -0.1, low + 0.2),
                                             (x + wide / 2, 0, 9.2), (x - wide / 2, 0, 9.2)])
    return model


def sign():
    """An arrow to the right, on a stick. It is mirrored for the other way."""
    model = Model(32, wide=64)
    model.box(look("yellow", YELLOW), (3.2, 0.12, 1.5), (0, 0, 1.9), bevel=0.02)
    for x in (-0.95, 0.05, 1.05):
        for way in (-1, 1):
            model.box(look("black", (0.02, 0.02, 0.02)), (0.95, 0.06, 0.3), (x, -0.05, 1.9 + way * 0.28), (0, way * 45, 0), 0, only="fine")
    for x in (-1.1, 1.1):
        model.rod(wood("pole", (0.40, 0.26, 0.14), 2), 0.09, 0.09, 1.3, (x, 0.05, 0), sides=4)
    return model


def broom():
    """A pole of the start, with its bristles up."""
    model = Model(64, wide=64)
    model.rod(wood("pole", (0.40, 0.26, 0.14), 2), 0.2, 0.17, 8.6, (0, 0, 0), sides=5)
    model.box(look("red", RED), (2.4, 0.5, 0.5), (0, 0, 8.8), bevel=0.08)
    model.box(look("bristle", (0.75, 0.55, 0.16), 0.9, 0.8, 5, (1, 1, 8), 0.5), (2.6, 0.7, 1.1), (0, 0, 9.5), bevel=0.05, top=(1.15, 1.4))
    model.rod(look("clay", (0.60, 0.20, 0.08), 0.9, 0.5, 2.5, dark=0.6), 0.8, 0.95, 1.1, (0, 0, 0), sides=7)
    return model


def sky():
    """A third of what is around the garden: 32 units wide, and as high as one looks up."""
    model = Model(64, wide=256, sheet=True)
    chance = random.Random(12)
    for i in range(16):
        part = i / 15
        color = tuple(low + (high - low) * part ** 0.7 for low, high in zip((0.50, 0.66, 0.74), (0.10, 0.30, 0.66)))
        model.box(look(f"air{i}", color), (60, 0.1, 0.51), (0, 6, (i + 0.5) / 2), bevel=0, only="fine")

    def both(make, x):
        for dx in (-32, 0, 32):
            if abs(x + dx) < 20:
                make(x + dx)

    for x, z, size in ((-12, 4.6, 1.0), (-3, 5.9, 0.7), (6, 4.2, 1.2), (13, 6.0, 0.6)):
        for i in range(9):
            r = size * chance.uniform(0.45, 0.95)
            dx, dz = chance.uniform(-2.6, 2.6) * size, chance.uniform(-0.1, 0.7) * size
            both(lambda x, r=r, z=z + dz: model.lump(look("cloud", (0.95, 0.95, 0.95)), (r * 1.5, 0.6, r * 0.8), (x, 3, z), only="fine"), x + dx)
    for i in range(70):
        r, shade = chance.uniform(0.5, 1.15), chance.uniform(0.7, 1.2)
        both(lambda x, r=r, c=shade: model.lump(look(f"far{round(c * 6)}", (0.11 * c, 0.24 * c, 0.09 * c)), (r, 0.7, r * 1.1), (x, 1, 0.9 + r * 0.3), only="fine"),
             chance.uniform(-16, 16))
    for x, wide in ((-7, 3.0), (9.5, 2.4)):
        model.box(look("far-wall", (0.62, 0.52, 0.42)), (wide, 0.6, 1.4), (x, 0.6, 1.5), only="fine")
        model.box(look("far-roof", (0.40, 0.16, 0.12)), (wide * 1.15, 0.7, 0.8), (x, 0.6, 2.5), top=(0.6, 1), only="fine")
    model.upright(32, 0, 8)
    model.deep, model.gain = 4.0, 1.25
    return model


def kennel():
    model = Model(64, joined=True)
    model.box(look("kennel", (0.70, 0.55, 0.30), 0.8, 0.4, 2, (1, 6, 1), 0.6), (5, 6, 3.6), (0, 0, 1.8), bevel=0.06)
    model.box(look("dark", (0.01, 0.008, 0.006)), (2.2, 0.3, 2.6), (0, -3.0, 1.35), bevel=0.02, only="fine")
    for side in (-1, 1):
        model.box(look("red", RED), (3.9, 6.8, 0.3), (side * 1.55, 0, 4.5), (0, side * 35, 0), 0.06)
    model.box(look("kennel", (0.70, 0.55, 0.30)), (4.4, 5.8, 1.9), (0, 0, 4.4), top=(0.05, 1))
    return model


MODELS = {"wall": wall, "wall_window": wall_window, "wall_door": wall_door, "shingles": shingles,
          "barn_wall": barn_wall, "barn_inside": barn_inside, "barn_gate": barn_gate, "tin": tin,
          "rafters": rafters, "fence": fence, "pool": pool, "bin": bin_, "wagon": wagon,
          "laundry": laundry, "sign": sign, "kennel": kennel, "broom": broom, "sky": sky}
