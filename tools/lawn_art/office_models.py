"""What stands in the office, for Blender's Python, and what its rooms are made of."""

import math
import random

from grounds import PIECE, strip, under
from kit import Model, look
from props import BLUE, GREEN, ORANGE, RED, WHITE, YELLOW, leaf, wood

HIGH = 14.0
GRAY, DARK, STEEL = (0.42, 0.42, 0.42), (0.03, 0.03, 0.035), (0.55, 0.56, 0.58)
BEECH = (0.62, 0.40, 0.20)
PINK = (0.85, 0.30, 0.36)


# ---- Things on the floor ----

def pencils():
    """One pencil as long as a car and a half, as a kerb."""
    model = Model(16, wide=128)
    yellow = look("yellow", YELLOW, 0.4)
    model.rod(yellow, 0.36, 0.36, 4.6, (-2.0, 0, 0.36), (0, 90, 0), 6, only="fine")
    model.rod(wood("tip", (0.80, 0.55, 0.30)), 0.36, 0.08, 0.8, (-2.0, 0, 0.36), (0, -90, 0), 12, only="fine")
    model.rod(look("lead", DARK), 0.12, 0.02, 0.25, (-2.65, 0, 0.36), (0, -90, 0), only="fine")
    model.rod(look("steel", STEEL, 0.3), 0.38, 0.38, 0.35, (2.4, 0, 0.36), (0, 90, 0), only="fine")
    model.rod(look("pink", PINK, 0.9), 0.36, 0.33, 0.45, (2.7, 0, 0.36), (0, 90, 0), only="fine", bevel=0.05)
    model.box(yellow, (5.7, 0.62, 0.62), (0.1, 0, 0.36), only="few", bevel=0)
    return model


def binders():
    """A row of folders."""
    model = Model(64, wide=128)
    colors = (("red", RED), ("blue", BLUE), ("green", GREEN), ("yellow", YELLOW), ("white", WHITE), ("blue", BLUE))
    for i, (name, color) in enumerate(colors):
        x = (i - 2.5) * 0.84
        model.box(look(f"folder-{name}", color, 0.5), (0.8, 1.9, 2.2), (x, 0, 1.1), bevel=0.04, only="fine")
        for y in (-0.96, 0.96):
            model.box(look("white", WHITE), (0.5, 0.05, 0.9), (x, y, 1.45), bevel=0.01, only="fine")
            model.rod(look("hole", DARK), 0.14, 0.14, 0.06, (x, y + 0.03, 0.5), (90, 0, 0), only="fine")
            for line in range(3):
                model.box(look("ink", (0.2, 0.2, 0.25)), (0.34, 0.07, 0.05), (x, y, 1.7 - line * 0.2), bevel=0, only="fine")
    model.box(look("folder-red", RED), (5.04, 1.9, 2.2), (0, 0, 1.1), only="few")
    return model


def archive():
    """A box of paper on another one."""
    model = Model(64)
    card = look("card", (0.55, 0.36, 0.19), 0.95, 0.3, 2)
    for i, (x, turn) in enumerate(((0, 0), (0.1, 5))):
        z = i * 1.8
        model.box(card, (3.4, 2.7, 1.75), (x, 0, z + 0.9), (0, 0, turn), 0.05)
        model.box(look("lid", (0.80, 0.78, 0.72), 0.9), (3.5, 2.8, 0.5), (x, 0, z + 1.6), (0, 0, turn), 0.05, only="fine")
        for y in (-1.38, 1.38):
            model.box(look("ink", DARK), (0.9, 0.06, 0.28), (x, y, z + 1.0), (0, 0, turn), 0.03, only="fine")
    return model


def desk():
    model = Model(128)
    top = wood("beech", BEECH, 0)
    gray = look("gray", GRAY, 0.6)
    model.box(top, (9.2, 4.6, 0.25), (0, 0, 4.1), bevel=0.05)
    model.box(gray, (0.25, 4.0, 4.0), (-4.4, 0, 2.0), bevel=0.03)
    model.box(gray, (2.4, 4.0, 4.0), (3.3, 0, 2.0), bevel=0.04)
    for z in (0.8, 2.1, 3.3):
        model.box(look("drawer", (0.55, 0.55, 0.56)), (2.1, 0.1, 1.05), (3.3, -2.02, z), bevel=0.03, only="fine")
        model.box(look("dark", DARK), (0.8, 0.1, 0.1), (3.3, -2.12, z + 0.25), bevel=0.01, only="fine")
    model.box(gray, (6.4, 0.2, 2.2), (-1.1, 1.7, 2.9))
    # The computer, whose screen looks to the chair.
    model.box(look("dark", DARK, 0.4), (3.6, 0.25, 2.2), (-0.6, 0.9, 6.0), bevel=0.04)
    model.box(look("glow", (0.10, 0.35, 0.60), 0.2), (3.3, 0.06, 1.9), (-0.6, 0.76, 6.0), bevel=0, only="fine")
    for i in range(4):
        model.box(look("window", (0.75, 0.85, 0.9)), (1.4 + 0.5 * (i % 2), 0.05, 0.14), (-1.0, 0.72, 6.6 - i * 0.36), bevel=0, only="fine")
    model.box(look("dark", DARK), (0.5, 0.5, 0.8), (-0.6, 1.0, 4.6), only="few")
    model.box(look("dark", DARK), (0.4, 0.3, 0.9), (-0.6, 1.0, 4.6), only="fine")
    model.box(look("keys", (0.70, 0.70, 0.68)), (2.6, 0.8, 0.14), (-0.6, -1.0, 4.3), bevel=0.03, only="fine")
    model.box(look("white", WHITE), (1.3, 1.7, 0.12), (2.6, -0.6, 4.28), (0, 0, 12), 0, only="fine")
    return model


def chair():
    model = Model(64)
    cloth, black = look("seat", (0.05, 0.20, 0.42), 0.95, 0.3, 3), look("dark", DARK, 0.5)
    for turn in range(0, 360, 72):
        a = math.radians(turn)
        model.box(black, (1.5, 0.22, 0.2), (0.75 * math.cos(a), 0.75 * math.sin(a), 0.42), (0, 0, turn), 0.03, only="fine")
        model.lump(black, (0.2, 0.2, 0.22), (1.4 * math.cos(a), 1.4 * math.sin(a), 0.2), only="fine", detail=2)
    model.rod(black, 1.5, 0.3, 0.6, (0, 0, 0), sides=5, only="few")
    model.rod(black, 0.18, 0.18, 2.0, (0, 0, 0.5), sides=4)
    model.box(cloth, (2.5, 2.4, 0.45), (0, 0, 2.7), bevel=0.15)
    model.box(cloth, (2.2, 0.35, 2.4), (0, -1.2, 4.4), (6, 0, 0), 0.14)
    model.box(black, (0.3, 0.2, 1.4), (0, -1.3, 3.1), only="fine")
    return model


def plant():
    model = Model(64)
    model.rod(look("tub", (0.75, 0.74, 0.70), 0.5), 0.85, 1.1, 1.9, (0, 0, 0), sides=6, bevel=0.04)
    model.lump(leaf(), (1.5, 1.5, 2.0), (0, 0, 3.8), 0.1, 3, only="few")
    chance = random.Random(4)
    for i in range(38):
        a, up = chance.uniform(0, math.tau), chance.uniform(2.0, 5.4)
        far = 1.35 * math.sin((up - 1.6) / 4.2 * math.pi) + 0.2
        shade = chance.uniform(0.6, 1.3)
        model.lump(look(f"frond{round(shade * 5)}", (0.10 * shade, 0.34 * shade, 0.07 * shade)), (0.75, 0.3, 0.1),
                   (far * math.cos(a), far * math.sin(a), up), detail=2, only="fine")
    model.lump(leaf(), (1.2, 1.2, 1.8), (0, 0, 3.6), 0.1, 5, only="fine")
    return model


def cabinet():
    model = Model(64)
    model.box(look("cabinet", (0.36, 0.42, 0.40), 0.5), (3.2, 4.2, 7.2), (0, 0, 3.6), bevel=0.06)
    for i in range(4):
        model.box(look("drawer-c", (0.44, 0.50, 0.48), 0.5), (2.9, 0.1, 1.6), (0, 2.1, 1.0 + i * 1.75), bevel=0.04, only="fine")
        model.box(look("steel", STEEL, 0.3), (1.1, 0.14, 0.18), (0, 2.2, 1.1 + i * 1.75), bevel=0.02, only="fine")
        model.box(look("white", WHITE), (0.8, 0.1, 0.3), (0, 2.18, 1.5 + i * 1.75), bevel=0, only="fine")
    return model


def copier():
    model = Model(64)
    shell, dark = look("shell", (0.74, 0.73, 0.68), 0.5), look("dark", DARK, 0.4)
    model.box(shell, (6.0, 5.0, 4.6), (0, 0, 2.3), bevel=0.12)
    model.box(look("shell-b", (0.40, 0.42, 0.46)), (6.0, 5.0, 0.9), (0, 0, 5.0), bevel=0.1)
    model.box(dark, (4.0, 0.1, 0.5), (-0.6, -2.5, 4.0), bevel=0, only="fine")
    for z in (0.9, 2.1, 3.1):
        model.box(look("shell-c", (0.62, 0.61, 0.57)), (5.4, 0.1, 0.9), (0, -2.52, z), bevel=0.03, only="fine")
    model.box(look("glow", (0.10, 0.45, 0.62)), (1.3, 0.8, 0.1), (2.0, -1.9, 5.5), bevel=0.02, only="fine")
    model.box(look("white", WHITE), (2.2, 2.6, 0.12), (-1.2, 0, 5.5), (0, 0, 7), 0, only="fine")
    return model


def cooler():
    model = Model(64)
    model.box(look("shell", (0.80, 0.80, 0.78), 0.5), (2.2, 2.2, 5.0), (0, 0, 2.5), bevel=0.12)
    model.rod(look("water", (0.10, 0.42, 0.70), 0.2, 0.5, 1.4, dark=1.7), 0.95, 0.95, 2.4, (0, 0, 5.1), sides=7, bevel=0.2)
    model.box(look("dark", DARK), (1.4, 0.1, 1.2), (0, -1.1, 3.6), bevel=0.04, only="fine")
    for x, name, color in ((-0.35, "red", RED), (0.35, "blue", BLUE)):
        model.box(look(name, color), (0.26, 0.2, 0.3), (x, -1.2, 3.9), bevel=0.03, only="fine")
    return model


def basket():
    model = Model(32, wide=64)
    model.rod(look("mesh", (0.10, 0.10, 0.11), 0.6), 0.6, 0.78, 1.5, (0, 0, 0), sides=6)
    for i in range(4):
        a = i * 1.7
        model.lump(look("white", WHITE), (0.36, 0.36, 0.32), (0.3 * math.cos(a), 0.3 * math.sin(a), 1.55), 0.25, i, detail=2, only="fine")
    for z in (0.3, 0.7, 1.1):
        model.rod(look("wire", (0.35, 0.35, 0.36)), 0.70 + z * 0.09, 0.70 + z * 0.09, 0.08, (0, 0, z), only="fine")
    return model


def long_table():
    """The table of those who meet. One drives below it."""
    model = Model(128)
    top = wood("walnut", (0.30, 0.15, 0.07), 0)
    model.box(top, (36, 16.6, 0.5), (0, 0, 5.4), bevel=0.15)
    for x in (-14, 0, 14):
        for y in (-7.2, 7.2):
            model.box(look("steel", STEEL, 0.3), (1.0, 1.0, 5.2), (x, y, 2.6), bevel=0.08)
    for i in range(6):
        model.box(look("white", WHITE), (1.7, 1.3, 0.05), (-14 + i * 5.6, -5 + i % 2 * 10, 5.68), (0, 0, i * 23), 0, only="fine")
    return model


def screen():
    """The numbers of last month, at the wall."""
    model = Model(64, wide=128)
    model.box(look("dark", DARK), (13, 0.4, 7.4), (0, 0, 7.4), bevel=0.05)
    model.box(look("slide", (0.72, 0.80, 0.86)), (12.4, 0.1, 6.8), (0, -0.2, 7.4), bevel=0, only="fine")
    for i, high in enumerate((1.4, 2.2, 1.9, 3.1, 4.2)):
        model.box(look(f"bar{i % 2}", (BLUE, ORANGE)[i % 2]), (1.2, 0.1, high), (-4 + i * 2, -0.27, 4.8 + high / 2), bevel=0, only="fine")
    model.box(look("ink", DARK), (6, 0.1, 0.4), (-2, -0.27, 10.1), bevel=0, only="fine")
    return model


def counter():
    model = Model(64)
    model.box(look("cupboard", (0.72, 0.74, 0.70), 0.6), (8.0, 3.9, 4.6), (0, 0, 2.3), bevel=0.03)
    model.box(look("stone", (0.12, 0.12, 0.13), 0.4, 0.5, 6, dark=2.4), (8.0, 4.3, 0.4), (0, 0, 4.8), bevel=0.04)
    for x in (-2, 2):
        model.box(look("cupboard-in", (0.80, 0.82, 0.78)), (3.6, 0.1, 3.8), (x, -1.96, 2.4), bevel=0.05, only="fine")
        model.box(look("steel", STEEL, 0.3), (0.16, 0.16, 1.0), (x + 1.3 * (1 if x < 0 else -1), -2.06, 3.4), bevel=0.02, only="fine")
    model.box(look("steel", STEEL, 0.3), (2.6, 2.4, 0.1), (1.6, 0, 5.0), bevel=0.04, only="fine")
    model.box(look("basin", (0.16, 0.17, 0.18)), (2.1, 1.9, 0.1), (1.6, 0, 5.03), bevel=0.04, only="fine")
    return model


def fridge():
    model = Model(64)
    model.box(look("fridge", (0.84, 0.84, 0.80), 0.4), (4.8, 4.6, 10.4), (0, 0, 5.2), bevel=0.15)
    model.box(look("dark", DARK), (4.6, 0.1, 0.12), (0, -2.3, 6.9), bevel=0, only="fine")
    for z in (5.4, 8.2):
        model.box(look("steel", STEEL, 0.3), (0.2, 0.3, 1.9), (-1.9, -2.4, z), bevel=0.05, only="fine")
    for i, (name, color) in enumerate((("red", RED), ("yellow", YELLOW), ("green", GREEN), ("blue", BLUE))):
        model.box(look(name, color), (0.5, 0.1, 0.5), (0.2 + i % 2 * 1.1, -2.33, 8.8 - i * 0.6), (0, i * 17, 0), 0.02, only="fine")
    return model


def round_table():
    model = Model(64)
    model.rod(look("white", WHITE), 3.0, 3.0, 0.3, (0, 0, 4.0), sides=8, bevel=0.06)
    model.rod(look("steel", STEEL, 0.3), 0.3, 0.3, 4.0, (0, 0, 0), sides=5)
    model.rod(look("steel", STEEL, 0.3), 1.5, 1.2, 0.2, (0, 0, 0), sides=6)
    model.rod(look("mug-r", RED), 0.4, 0.4, 0.8, (1.2, 0.8, 4.3), only="fine")
    return model


def rack():
    """Computers over each other, with lamps that say that all is well."""
    model = Model(64)
    model.box(look("rack", (0.035, 0.04, 0.05), 0.4), (4.0, 6.0, 11.0), (0, 0, 5.5), bevel=0.05)
    chance = random.Random(3)
    for y, way in ((-3.0, -1), (3.0, 1)):
        for i in range(12):
            z = 0.8 + i * 0.86
            model.box(look("unit", (0.11, 0.12, 0.14), 0.4), (3.6, 0.14, 0.7), (0, y, z), bevel=0.02, only="fine")
            for x in range(6):
                name, color = chance.choice((("lamp-g", (0.05, 0.95, 0.15)), ("lamp-g", (0.05, 0.95, 0.15)), ("lamp-b", (0.1, 0.5, 1.0)), ("lamp-o", ORANGE)))
                if chance.random() < 0.6:
                    model.box(look(name, color), (0.3, 0.1, 0.26), (-1.4 + x * 0.55, y + way * 0.06, z), bevel=0, only="fine")
    return model


def papers():
    """Sheets that somebody has dropped."""
    model = Model(32, wide=64, sheet=True, clear=True)
    for x, y, turn in ((-1.3, 0.3, 14), (0.2, -0.3, -20), (1.5, 0.3, 40)):
        model.box(look("white", WHITE), (1.15, 1.6, 0.02), (x, y, 0.03 + (turn + 20) / 2000), (0, 0, turn), 0, only="fine")
        for line in range(5):
            model.box(look("ink", (0.25, 0.25, 0.32)), (0.8, 0.08, 0.01), (x - (line - 2) * 0.25 * math.sin(math.radians(-turn)), y + (line - 2) * 0.25 * math.cos(math.radians(turn)), 0.08), (0, 0, turn), 0, only="fine")
    z = 0.06
    model.quad((-2.4, -1.2, z), (2.4, -1.2, z), (2.4, 1.2, z), (-2.4, 1.2, z))
    return model


def mug():
    model = Model(32, wide=64)
    model.rod(look("mug", (0.05, 0.30, 0.36), 0.4), 0.42, 0.46, 0.95, (0, 0, 0), sides=7, bevel=0.03)
    model.rod(look("coffee", (0.05, 0.02, 0.01)), 0.38, 0.38, 0.02, (0, 0, 0.94), only="fine")
    model.box(look("mug", (0.05, 0.30, 0.36)), (0.35, 0.14, 0.55), (0.58, 0, 0.5), bevel=0.02)
    model.rod(look("white", WHITE), 0.46, 0.47, 0.25, (0, 0, 0.4), only="fine")
    return model


def cup():
    """A paper cup, which flies far."""
    model = Model(32, wide=64)
    model.rod(look("paper", WHITE), 0.30, 0.42, 1.0, (0, 0, 0), sides=7)
    model.rod(look("sleeve", (0.50, 0.28, 0.12)), 0.35, 0.40, 0.42, (0, 0, 0.3), only="fine")
    model.rod(look("lid", (0.12, 0.10, 0.09)), 0.44, 0.40, 0.14, (0, 0, 1.0), sides=7)
    return model


def stapler():
    model = Model(32, wide=64)
    red = look("red", RED, 0.4)
    model.box(look("dark", DARK), (0.7, 2.8, 0.25), (0, 0, 0.13), bevel=0.04)
    model.box(red, (0.62, 2.7, 0.45), (0, 0, 0.75), (-10, 0, 0), 0.12)
    model.box(look("steel", STEEL, 0.3), (0.5, 2.4, 0.2), (0, 0, 0.5), (-8, 0, 0), only="fine")
    return model


def tape():
    model = Model(32, wide=64)
    model.rod(look("tape", (0.75, 0.55, 0.20), 0.4), 0.95, 0.95, 0.6, (0, 0, 0), sides=8, bevel=0.03)
    model.rod(look("core", (0.80, 0.76, 0.66)), 0.62, 0.62, 0.01, (0, 0, 0.6), only="fine")
    model.rod(look("hole", (0.01, 0.01, 0.01)), 0.5, 0.5, 0.012, (0, 0, 0.602), only="fine")
    return model


def note():
    """A yellow note with an arrow to the right, on a pencil. It is mirrored for the other way."""
    model = Model(32, wide=64)
    model.box(look("note", (0.95, 0.80, 0.15)), (2.6, 0.12, 2.3), (0, 0, 2.2), bevel=0.0)
    ink = look("ink", (0.05, 0.08, 0.35))
    model.box(ink, (1.5, 0.06, 0.26), (-0.1, -0.06, 2.2), only="fine", bevel=0)
    for way in (-1, 1):
        model.box(ink, (0.85, 0.06, 0.26), (0.45, -0.06, 2.2 + way * 0.27), (0, way * 42, 0), 0, only="fine")
    model.rod(look("red", RED), 0.13, 0.13, 1.2, (0, 0.08, 0), sides=4)
    return model


def ruler():
    """A pole of the start: a ruler that stands in a lump of clay."""
    model = Model(128, wide=64)
    model.box(wood("beech", (0.72, 0.50, 0.24), 2), (1.4, 0.25, 9.0), (0, 0, 4.9), bevel=0.03)
    for i in range(24):
        for y in (-0.13, 0.13):
            model.box(look("ink", DARK), (0.6 if i % 4 == 0 else 0.3, 0.04, 0.07), (-0.5 + (0.15 if i % 4 == 0 else 0), y, 0.9 + i * 0.35), bevel=0, only="fine")
    model.lump(look("putty", (0.10, 0.42, 0.50), 0.9), (1.3, 1.3, 0.8), (0, 0, 0.3), 0.06, 2)
    return model


def ramp_binder():
    """A folder that lies open on books, as wide as the road."""
    long, wide, high = 7.0, 9.4, 1.7
    model = Model(128)
    lean, side = math.degrees(math.atan2(high, long)), math.hypot(long, high)
    model.box(look("folder-red", RED, 0.5), (wide, side, 0.2), (0, 0, high / 2 - 0.1), (lean, 0, 0), 0.05, only="fine")
    for x in (-1.7, 1.7):
        for way in (-1, 1):
            model.box(look("white", WHITE), (0.5, 2.6, 0.03), (x + way * 0.75, 0.3, high / 2 + 0.3 / long * high + 0.02), (lean, 0, way * 38), 0, only="fine")
    for i, (name, color) in enumerate((("book-b", (0.05, 0.16, 0.42)), ("book-g", (0.06, 0.30, 0.16)), ("book-o", (0.65, 0.26, 0.05)))):
        model.box(look(name, color), (8.6 - i * 0.5, 2.2, 0.44), (i * 0.2 - 0.2, long / 2 - 1.2, 0.24 + i * 0.47), bevel=0.06, only="fine")
        model.box(look("pages", (0.80, 0.76, 0.64)), (8.7 - i * 0.5, 2.0, 0.28), (i * 0.2 - 0.2, long / 2 - 1.2, 0.24 + i * 0.47), bevel=0.02, only="fine")
    w, l = wide / 2, long / 2
    a, b, c, d, e, f = (-w, -l, 0), (w, -l, 0), (w, l, high), (-w, l, high), (w, l, 0), (-w, l, 0)
    for corners in ((a, b, c, d), (d, c, e, f), (b, e, c), (a, d, f)):
        model.few.faces.new([model.few.verts.new(corner) for corner in corners])
    return model


# ---- Floors, walls and the ceiling ----

def _carpet(color, seed):
    model = Model(64, sheet=True)
    chance = random.Random(seed)
    for x in range(-1, 3):
        for y in range(-1, 3):
            shade = (1.0, 0.86)[(x + y) % 2]
            along = (1, 7, 1) if (x + y) % 2 else (7, 1, 1)
            model.box(look(f"pile{seed}{(x + y) % 2}", tuple(c * shade for c in color), 1.0, 0.7, 7, along, 0.66),
                      (3.98, 3.98, 0.1), (x * 4 - 2, y * 4 - 2, 0), bevel=0, only="fine")
    for _ in range(26):
        dot = look(f"fleck{seed}", tuple(min(1, c * 1.35) for c in color))
        model.box(dot, (0.12, 0.12, 0.02), (chance.uniform(-3.8, 3.8), chance.uniform(-3.8, 3.8), 0.06), bevel=0, only="fine")
    model.lying(PIECE, PIECE)
    return model


def lino():
    """The floor of the kitchen."""
    model = Model(64, sheet=True)
    for x in range(-1, 5):
        for y in range(-1, 5):
            name, color = (("tile-w", (0.72, 0.70, 0.62)), ("tile-g", (0.20, 0.42, 0.40)))[(x + y) % 2]
            model.box(look(name, color, 0.5, 0.25, 1.5, dark=0.8), (1.94, 1.94, 0.1), (x * 2 - 3, y * 2 - 3, 0), bevel=0.02, only="fine")
    under(model, (0.25, 0.24, 0.22), "joints")
    model.lying(PIECE, PIECE)
    return model


def raised():
    """Plates with holes, for the air of the computers."""
    model = Model(64, sheet=True)
    under(model, (0.05, 0.05, 0.06), "joints")
    for x in range(-1, 3):
        for y in range(-1, 3):
            model.box(look("plate", (0.40, 0.43, 0.47), 0.5, 0.2, 1), (3.9, 3.9, 0.1), (x * 4 - 2, y * 4 - 2, 0), bevel=0.03, only="fine")
    for x in range(6):
        for y in range(6):
            model.rod(look("hole", (0.02, 0.02, 0.02)), 0.17, 0.17, 0.02, (-3.5 + x * 0.6, -3.5 + y * 0.6, 0.05), only="fine")
            model.rod(look("hole", (0.02, 0.02, 0.02)), 0.17, 0.17, 0.02, (0.5 + x * 0.6, 0.5 + y * 0.6, 0.05), only="fine")
    model.lying(PIECE, PIECE)
    return model


def tape_lines():
    """The road: two lines of yellow tape, stuck by hand."""
    model = Model(64, sheet=True, clear=True)
    tape = look("tape-y", (0.95, 0.68, 0.05), 0.7)
    chance = random.Random(3)
    for x in (-4.0, 4.0):
        off = [chance.uniform(-0.05, 0.05) for _ in range(8)]
        strip(model, tape, lambda y: x - 0.27 + off[int(y + 6) % 8], lambda y: x + 0.27 + off[int(y + 6) % 8])
    model.lying(9, PIECE)
    return model


def office_ceiling():
    """Plates, and a lamp in the middle, for 16 units. It is turned over by `rooms.py`."""
    model = Model(64, sheet=True)
    for x in range(-1, 5):
        for y in range(-1, 5):
            model.box(look("panel", (0.66, 0.66, 0.63), 0.9), (3.86, 3.86, 0.1), (x * 4 - 6, y * 4 - 6, 0), bevel=0.02, only="fine")
    under(model, (0.30, 0.30, 0.29), "joints")
    model.box(look("frame", (0.45, 0.45, 0.45)), (4.0, 8.0, 0.1), (2, 0, 0.05), bevel=0, only="fine")
    model.box(look("tube", (1.0, 1.0, 0.96)), (3.5, 7.5, 0.1), (2, 0, 0.08), bevel=0, only="fine")
    model.lying(16, 16)
    model.gain = 1.25
    return model


def _plaster(color=(0.80, 0.72, 0.54)):
    model = Model(112, wide=64, sheet=True)
    model.box(look("plaster", color, 0.95, 0.12, 0.8), (12, 0.1, HIGH + 1), (0, 0.05, HIGH / 2), bevel=0, only="fine")
    model.box(look("skirting", (0.16, 0.20, 0.26)), (12, 0.2, 1.1), (0, -0.02, 0.55), bevel=0, only="fine")
    model.upright(PIECE, 0, HIGH)
    return model


def office_window():
    """The town at dusk between blinds."""
    model = _plaster()
    model.box(look("white", WHITE), (6.6, 0.3, 7.6), (0, 0, 8.2), bevel=0.03, only="fine")
    for i in range(8):
        part = i / 7
        color = tuple(a + (b - a) * part for a, b in zip((0.85, 0.62, 0.40), (0.20, 0.38, 0.62)))
        model.box(look(f"dusk{i}", color), (6.0, 0.1, 0.9), (0, -0.14, 5.1 + i * 0.88), bevel=0, only="fine")
    chance = random.Random(8)
    for i in range(6):
        high = chance.uniform(1.2, 3.6)
        model.box(look(f"tower{i % 2}", ((0.14, 0.17, 0.26), (0.20, 0.22, 0.32))[i % 2]), (1.1, 0.06, high), (-2.5 + i, -0.2, 4.7 + high / 2), bevel=0, only="fine")
        for n in range(round(high * 2)):
            model.box(look("lit", (1.0, 0.8, 0.35)), (0.2, 0.04, 0.2), (-2.7 + i + n % 2 * 0.42, -0.25, 5.0 + n * 0.45), bevel=0, only="fine")
    for i in range(7):
        model.box(look("blind", (0.80, 0.80, 0.76)), (6.2, 0.3, 0.16), (0, -0.3, 11.7 - i * 0.36), (25, 0, 0), 0, only="fine")
    model.box(look("white", WHITE), (0.25, 0.3, 7.2), (0, -0.2, 8.2), bevel=0, only="fine")
    return model


def office_board():
    """Cork with notes on it."""
    model = _plaster()
    model.box(wood("beech", BEECH, 0), (6.8, 0.3, 5.4), (0, 0, 7.4), bevel=0.04, only="fine")
    model.box(look("cork", (0.52, 0.31, 0.13), 1.0, 0.6, 7), (6.3, 0.3, 4.9), (0, -0.06, 7.4), bevel=0, only="fine")
    chance = random.Random(11)
    colors = (("white", WHITE), ("note", (0.95, 0.80, 0.15)), ("pink", PINK), ("sky-b", (0.25, 0.60, 0.80)))
    for i in range(9):
        name, color = colors[i % 4]
        model.box(look(name, color), (1.3, 0.05, 1.3 + i % 2 * 0.4), (-2.2 + i % 3 * 2.1, -0.25, 9.0 - i // 3 * 1.6), (0, chance.uniform(-9, 9), 0), 0, only="fine")
    return model


def office_door():
    model = _plaster()
    model.box(look("frame", (0.45, 0.45, 0.45)), (5.4, 0.3, 11.4), (0, 0, 5.7), bevel=0.04, only="fine")
    model.box(wood("beech", BEECH, 2), (4.8, 0.3, 11.0), (0, -0.05, 5.5), bevel=0.03, only="fine")
    model.box(look("steel", STEEL, 0.3), (0.8, 0.3, 0.25), (1.7, -0.25, 5.4), bevel=0.05, only="fine")
    model.box(look("exit", (0.05, 0.50, 0.20)), (3.0, 0.3, 1.0), (0, -0.05, 12.5), bevel=0.03, only="fine")
    model.box(look("white", WHITE), (1.8, 0.1, 0.3), (0, -0.24, 12.5), bevel=0, only="fine")
    return model


def sky_city():
    """A third of what is around the town: 32 units wide, and as high as one looks up."""
    model = Model(64, wide=256, sheet=True)
    chance = random.Random(12)
    for i in range(16):
        part = i / 15
        color = tuple(low + (high - low) * part ** 0.7 for low, high in zip((0.80, 0.74, 0.62), (0.16, 0.36, 0.66)))
        model.box(look(f"air{i}", color), (60, 0.1, 0.51), (0, 6, (i + 0.5) / 2), bevel=0, only="fine")
    for row, (shade, tall) in enumerate(((1.35, 4.4), (0.8, 3.0))):
        for i in range(14):
            x, high, wide = -16 + (i + 0.5) * 32 / 14, tall * chance.uniform(0.5, 1.0), chance.uniform(1.8, 2.6)
            color = tuple(c * shade * chance.uniform(0.85, 1.1) for c in ((0.34, 0.30, 0.32), (0.26, 0.30, 0.36), (0.40, 0.28, 0.22))[i % 3])
            for dx in (-32, 0, 32):
                if abs(x + dx) < 19:
                    model.box(look(f"block{row}{i}", color), (wide, 0.5, high), (x + dx, 3 - row, high / 2), bevel=0, only="fine")
                    for n in range(int(high * 2.4) * 3):
                        model.box(look(f"pane{row}", (0.62, 0.60, 0.50) if row else (0.52, 0.55, 0.60)), (0.24, 0.1, 0.2),
                                  (x + dx + (n % 3 - 1) * wide * 0.3, 2.7 - row, 0.4 + n // 3 * 0.42), bevel=0, only="fine")
    model.upright(32, 0, 8)
    model.deep, model.gain = 4.0, 1.25
    return model


MODELS = {make.__name__: make for make in (
    pencils, binders, archive, desk, chair, plant, cabinet, copier, cooler, basket, long_table, screen, counter, fridge, round_table,
    rack, papers, mug, cup, stapler, tape, note, ruler, ramp_binder, lino, raised, tape_lines, office_ceiling, office_window,
    office_board, office_door, sky_city)}
MODELS |= {"carpet": lambda: _carpet((0.13, 0.20, 0.30), 1), "carpet_red": lambda: _carpet((0.36, 0.10, 0.09), 2),
           "office_wall": _plaster}
