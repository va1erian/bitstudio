"""What stands in the street, for Blender's Python."""

import math
import random

from kit import Model, look
from props import BLUE, ORANGE, RED, WHITE, YELLOW, leaf, wood

DARK, STEEL, IRON = (0.03, 0.03, 0.035), (0.55, 0.56, 0.58), (0.05, 0.07, 0.08)
BRICKS = (0.50, 0.17, 0.09)


# ---- Beside the road ----

def house_bricks():
    """A row of bricks, as a kerb."""
    model = Model(32, wide=128)
    chance = random.Random(3)
    for i in range(3):
        shade = chance.uniform(0.8, 1.15)
        model.box(look(f"brick{i}", tuple(c * shade for c in (0.62, 0.20, 0.10)), 0.9, 0.5, 3), (1.94, 0.95, 0.6), ((i - 1) * 2.0, chance.uniform(-0.05, 0.05), 0.3), bevel=0.05, only="fine")
        for x in (-0.5, 0, 0.5):
            model.rod(look("hole", (0.05, 0.02, 0.01)), 0.15, 0.15, 0.02, ((i - 1) * 2.0 + x, 0, 0.6), only="fine")
    model.box(look("brick0", BRICKS), (6.0, 1.0, 0.6), (0, 0, 0.3), only="few")
    return model


def kerbstone():
    model = Model(16, wide=128)
    stone = look("kerb", (0.55, 0.54, 0.50), 0.9, 0.4, 2, dark=0.7)
    for x in (-2.0, 2.0):
        model.box(stone, (3.9, 0.9, 0.5), (x, 0, 0.25), bevel=0.08, only="fine")
    model.box(stone, (8.0, 0.9, 0.5), (0, 0, 0.25), only="few")
    return model


def board():
    """What closes a road: red and white on two feet, with a lamp."""
    model = Model(64, wide=128)
    white, red = look("white", WHITE, 0.5), look("red", RED, 0.5)
    for z in (1.0, 2.4):
        model.box(white, (6.0, 0.22, 0.9), (0, 0, z), bevel=0.03)
        for i in range(4):
            for y in (-0.13, 0.13):
                model.box(red, (0.75, 0.04, 0.88), (i * 1.5 - 2.25, y, z), (0, 0, 0), 0, only="fine")
    for x in (-2.4, 2.4):
        model.box(look("dark", DARK), (0.3, 1.5, 0.25), (x, 0, 0.13), bevel=0.04)
        model.box(look("steel", STEEL), (0.25, 0.3, 2.9), (x, 0.0, 1.5), bevel=0.02, only="fine")
    model.lump(look("lamp", (1.0, 0.50, 0.05), 0.3), (0.45, 0.4, 0.5), (2.4, 0, 3.3), few=1)
    return model


def crate():
    """Oranges in one box, and an empty one below it."""
    model = Model(64)
    slat = wood("slat", (0.62, 0.42, 0.20), 0)
    for low in (0, 1.5):
        for z in (0.35, 0.95):
            for y in (-1.3, 1.3):
                model.box(slat, (3.4, 0.14, 0.46), (0, y, low + z), bevel=0.02, only="fine")
            for x in (-1.65, 1.65):
                model.box(wood("slat", (0.62, 0.42, 0.20), 1), (0.14, 2.7, 0.46), (x, 0, low + z), bevel=0.02, only="fine")
        model.box(look("inside", (0.10, 0.05, 0.02)), (3.2, 2.5, 1.1), (0, 0, low + 0.6), bevel=0, only="fine")
    for i in range(24):
        model.lump(look("orange", ORANGE, 0.6), (0.36, 0.36, 0.36), (-1.25 + i % 6 * 0.5, -0.8 + i // 6 * 0.53, 2.75), only="fine", detail=3)
    model.box(slat, (3.45, 2.75, 2.85), (0, 0, 1.42), only="few")
    return model


def sand():
    model = Model(64)
    heap = look("sand", (0.72, 0.50, 0.22), 1.0, 0.4, 2, dark=0.7)
    model.lump(heap, (4.6, 2.7, 2.6), (0, 0, 0), 0.05, 2)
    model.rod(wood("handle", (0.55, 0.34, 0.15), 2), 0.14, 0.14, 3.4, (1.2, -0.4, 2.0), (18, 22, 0), sides=4)
    model.box(look("red", RED), (1.1, 0.25, 0.25), (2.4, -1.4, 5.1), (18, 22, 0), 0.05)
    return model


def mixer():
    model = Model(64)
    orange = look("orange", ORANGE, 0.5, 0.4, 2)
    for side in (-1, 1):
        model.box(look("dark", DARK), (0.3, 3.4, 0.3), (side * 1.5, 0, 0.5), bevel=0.03)
        model.box(look("dark", DARK), (0.3, 0.4, 3.0), (side * 1.5, 0, 1.9), bevel=0.03)
    model.rod(orange, 1.0, 1.75, 1.6, (0, 0.7, 1.9), (32, 0, 0), sides=7)
    model.rod(orange, 1.75, 1.05, 1.6, (0, -0.15, 3.25), (32, 0, 0), sides=7)
    model.rod(look("hole", (0.02, 0.02, 0.02)), 0.9, 0.9, 0.05, (0, -1.0, 4.62), (32, 0, 0), only="fine")
    return model


def cable():
    """A reel."""
    model = Model(64)
    plank = wood("reel", (0.52, 0.34, 0.16), 0)
    for z in (0, 2.4):
        model.rod(plank, 2.1, 2.1, 0.35, (0, 0, z), sides=8, bevel=0.04)
    model.rod(look("cable", (0.04, 0.05, 0.06), 0.6), 1.5, 1.5, 2.1, (0, 0, 0.35), sides=7)
    model.rod(look("hole", (0.02, 0.02, 0.02)), 0.4, 0.4, 0.02, (0, 0, 2.75), only="fine")
    return model


def van():
    """A van for furniture, which has room for a road below it. Its front is to the north."""
    model = Model(128, wide=256)
    paint, trim = look("van", (0.10, 0.40, 0.36), 0.5), look("van-w", (0.86, 0.83, 0.72), 0.5)
    model.box(paint, (15.6, 27.0, 14.5), (0, -4.0, 12.4), bevel=0.2)
    for side in (-1, 1):
        model.box(trim, (0.1, 25.5, 3.4), (side * 7.8, -4.0, 14.2), bevel=0, only="fine")
        for i, wide in enumerate((3.0, 2.0, 3.6, 2.6, 3.2)):
            model.box(look("van-red", RED), (0.1, wide, 1.7), (side * 7.85, -14 + i * 4.8 + wide / 2, 14.2), bevel=0, only="fine")
    model.box(paint, (15.0, 7.0, 8.4), (0, 13.6, 9.4), bevel=0.3, top=(0.92, 0.8))
    model.box(look("glass", (0.05, 0.14, 0.20), 0.1), (13.6, 6.6, 3.4), (0, 14.0, 11.6), bevel=0.2, only="fine")
    model.box(look("dark", DARK), (14.4, 33.5, 0.7), (0, -0.7, 5.0), bevel=0.05)
    for y in (-17.6, 17.2):
        model.box(look("steel", STEEL, 0.3), (15.0, 0.5, 1.2), (0, y, 5.4), bevel=0.05, only="fine")
    for side in (-1, 1):
        for y in (-10, 11):
            model.wheel(look("tyre", DARK, 0.9), 2.7, 1.5, (side * 7.1, y, 2.7), 9, bevel=0.2)
            model.wheel(look("steel", STEEL, 0.3), 1.3, 1.6, (side * 7.1, y, 2.7), only="fine", bevel=0.05)
        model.lump(look("lamp-w", (1.0, 0.85, 0.45)), (0.9, 0.3, 0.9), (side * 5, 17.0, 6.8), only="fine")
    return model


def taxi():
    model = Model(128, wide=256, joined=True)
    paint = look("taxi", (0.92, 0.58, 0.03), 0.4)
    glass, chrome, black = look("glass", (0.05, 0.12, 0.18), 0.1), look("chrome", (0.60, 0.60, 0.58), 0.3), look("tyre", DARK)
    model.box(paint, (9.4, 24.0, 3.2), (0, 0, 3.0), bevel=0.5, top=(0.94, 0.97))
    model.box(glass, (8.6, 12.5, 3.0), (0, -1.0, 6.0), bevel=0.3, top=(0.82, 0.66))
    model.box(paint, (7.2, 8.4, 0.3), (0, -1.0, 7.5), bevel=0.12, only="fine")
    for y in (-4.6, -0.6, 3.6):
        model.box(paint, (8.3, 0.5, 2.9), (0, y, 6.0), bevel=0.1, top=(0.88, 1), only="fine")
    for i in range(16):
        for row in range(2):
            if (i + row) % 2:
                model.box(black, (9.5, 0.9, 0.5), (0, i * 0.9 - 6.8, 3.6 + row * 0.5), bevel=0, only="fine")
    model.box(look("sign", (0.95, 0.90, 0.60)), (3.0, 1.0, 1.0), (0, -1.0, 8.0), bevel=0.05)
    for y in (-12.0, 12.0):
        model.box(chrome, (9.6, 0.6, 0.7), (0, y, 1.9), bevel=0.15)
    for side in (-1, 1):
        for y in (-7.4, 7.6):
            model.wheel(look("arch", (0.01, 0.01, 0.01)), 2.1, 1.0, (side * 4.4, y, 1.75), only="fine")
            model.wheel(black, 1.75, 1.3, (side * 4.25, y, 1.7), 10, bevel=0.2)
            model.wheel(chrome, 0.95, 1.36, (side * 4.26, y, 1.7), only="fine", bevel=0.05)
        model.lump(look("lamp-w", (1.0, 0.85, 0.45)), (0.7, 0.3, 0.7), (side * 3.5, 12.0, 3.4), only="fine")
        model.box(look("rear", (0.75, 0.02, 0.02)), (1.4, 0.3, 0.8), (side * 3.5, -12.0, 3.6), only="fine")
    return model


# ---- On the pavement ----

def parasol():
    """With its table, which is as high as two cars."""
    model = Model(128)
    model.rod(look("steel", STEEL, 0.3), 0.15, 0.15, 12.0, (0, 0, 0), sides=4)
    model.rod(look("tablecloth", (0.80, 0.78, 0.72)), 2.3, 2.1, 0.3, (0, 0, 4.0), sides=8, bevel=0.05)
    model.rod(look("dark", DARK), 1.3, 0.4, 0.5, (0, 0, 0), sides=6)
    for i in range(8):
        a = math.radians(i * 45 + 22.5)
        color = (("awning-r", RED), ("white", WHITE))[i % 2]
        model.rod(look(*color), 2.3, 0.05, 2.1, (1.75 * math.cos(a), 1.75 * math.sin(a), 11.0), (0, 0, i * 45), 4, only="fine")
    model.rod(look("awning-r", RED), 5.0, 0.2, 2.6, (0, 0, 10.6), sides=8)
    return model


def bistro_chair():
    model = Model(64)
    frame, seat = look("iron", IRON, 0.5), wood("cane", (0.66, 0.40, 0.16), 0)
    for x in (-0.85, 0.85):
        for y in (-0.85, 0.85):
            model.box(frame, (0.18, 0.18, 2.6), (x, y, 1.3), bevel=0, only="fine")
        model.box(frame, (0.16, 1.9, 2.5), (x, 0, 1.3), only="few")
        model.box(frame, (0.18, 0.18, 2.6), (x, -0.9, 3.8), bevel=0, only="fine")
    model.box(seat, (2.0, 2.0, 0.3), (0, 0, 2.6), bevel=0.06)
    model.box(seat, (1.9, 0.25, 1.9), (0, -0.95, 4.2), (5, 0, 0), 0.08)
    return model


def menu():
    """A blackboard on the pavement."""
    model = Model(64, wide=128)
    for side in (-1, 1):
        model.box(wood("frame", (0.42, 0.22, 0.09), 0), (2.6, 0.16, 4.4), (0, side * 0.5, 2.15), (side * 13, 0, 0), 0.03)
        model.box(look("slate", (0.03, 0.05, 0.05)), (2.1, 0.06, 3.6), (0, side * 0.6, 2.25), (side * 13, 0, 0), 0, only="fine")
        for i in range(5):
            model.box(look("white", WHITE), (1.5 - i % 2 * 0.5, 0.05, 0.14), (-0.1, side * (0.62 + 0.11 - (i * 0.6) * -0.13), 3.6 - i * 0.6), (side * 13, 0, 0), 0, only="fine")
    return model


def kiosk():
    """It sells papers, and has not opened yet."""
    model = Model(128)
    green = look("kiosk", (0.04, 0.22, 0.16), 0.5)
    model.box(green, (10.0, 8.0, 9.6), (0, 0, 4.8), bevel=0.1)
    model.box(look("roof", (0.10, 0.12, 0.13)), (11.6, 9.6, 1.0), (0, 0, 10.0), bevel=0.15)
    model.box(look("roof", (0.10, 0.12, 0.13)), (8.0, 6.0, 1.6), (0, 0, 11.2), top=(0.3, 0.3))
    chance = random.Random(5)
    colors = (("red", RED), ("yellow", YELLOW), ("blue", BLUE), ("white", WHITE), ("orange", ORANGE))
    for turn, wide, deep in ((0, 10.0, 4.0), (180, 10.0, 4.0), (90, 8.0, 5.0), (270, 8.0, 5.0)):
        s, c = math.sin(math.radians(turn)), math.cos(math.radians(turn))
        count = round(wide / 1.5) - 1
        for i in range(count):
            for row in range(3):
                x, z = (i - (count - 1) / 2) * 1.5, 2.6 + row * 2.1
                at = (x * c + deep * s, x * s - deep * c, z)
                model.box(look(*chance.choice(colors)), (1.25, 0.12, 1.75), at, (0, 0, turn), 0, only="fine")
                model.box(look("ink", DARK), (0.9, 0.16, 0.25), (at[0], at[1], z + 0.55), (0, 0, turn), 0, only="fine")
    return model


def phone_box():
    model = Model(128, wide=64)
    red = look("phone", (0.70, 0.02, 0.02), 0.4)
    model.box(red, (4.6, 4.6, 12.0), (0, 0, 6.0), bevel=0.12)
    model.box(red, (4.9, 4.9, 1.2), (0, 0, 12.4), bevel=0.2, top=(0.8, 0.8))
    for turn in range(0, 360, 90):
        s, c = math.sin(math.radians(turn)), math.cos(math.radians(turn))
        model.box(look("white", WHITE), (3.6, 0.1, 0.7), (2.32 * s, -2.32 * c, 11.0), (0, 0, turn), 0, only="fine")
        for i in range(3):
            for row in range(7):
                x = (i - 1) * 1.1
                model.box(look("pane-b", (0.30, 0.46, 0.52), 0.1), (0.9, 0.1, 1.0), (x * c + 2.32 * s, x * s - 2.32 * c, 2.0 + row * 1.24), (0, 0, turn), 0, only="fine")
    return model


def letterbox():
    model = Model(64)
    yellow = look("post", (0.95, 0.62, 0.02), 0.5)
    model.box(yellow, (2.4, 2.0, 4.6), (0, 0, 4.3), bevel=0.2)
    model.box(look("dark", DARK), (0.6, 0.6, 2.0), (0, 0, 1.0), bevel=0.02)
    model.box(look("dark", DARK), (1.6, 0.1, 0.25), (0, -1.02, 5.7), bevel=0, only="fine")
    model.box(look("white", WHITE), (1.3, 0.1, 1.2), (0, -1.02, 4.2), bevel=0.02, only="fine")
    return model


def bench():
    model = Model(64, wide=128)
    slat = wood("bench", (0.45, 0.24, 0.09), 0)
    for y in (-0.8, 0.0, 0.8):
        model.box(slat, (7.4, 0.7, 0.2), (0, y, 2.5), bevel=0.04, only="fine")
    for z in (3.6, 4.5):
        model.box(slat, (7.4, 0.2, 0.75), (0, 1.35, z), (-8, 0, 0), 0.04, only="fine")
    model.box(slat, (7.4, 2.4, 0.25), (0, 0, 2.48), only="few")
    model.box(slat, (7.4, 0.22, 1.8), (0, 1.35, 4.05), (-8, 0, 0), only="few")
    for x in (-3, 3):
        model.box(look("iron", IRON, 0.5), (0.35, 2.4, 2.4), (x, 0, 1.2), bevel=0.05)
    return model


def street_tree():
    """A young one, in a frame of iron."""
    model = Model(128)
    model.gain = 1.8
    model.rod(look("bark", (0.24, 0.17, 0.11), 0.95, 0.7, 2, (1, 1, 5), 0.4), 0.6, 0.45, 9, (0, 0, 0), sides=5)
    model.rod(look("iron", IRON), 1.9, 1.9, 0.2, (0, 0, 0), sides=6)
    for i, (x, y, z, r) in enumerate(((0, 0, 13.5, 5.0), (-2.4, 1, 11, 3.4), (2.6, -1, 11.6, 3.4))):
        model.lump(leaf(), (r, r, r * 0.95), (x, y, z), 0.12, i, only="fine")
        if i == 0:
            model.lump(leaf(), (r + 0.6, r + 0.6, r * 1.1), (x, y, z - 0.6), 0, i, few=1, only="few")
        model.leaves(leaf("leaf-mid", (0.16, 0.36, 0.06)), 300, (r, r, r * 0.95), 0.7, (x, y, z), i)
        model.leaves(leaf("leaf-gold", (0.55, 0.50, 0.08)), 90, (r * 1.02, r * 1.02, r), 0.6, (x, y, z + 0.3), i + 9)
    return model


def lamp():
    model = Model(128, wide=64)
    iron = look("iron", IRON, 0.5)
    model.rod(iron, 0.35, 0.22, 19, (0, 0, 0), sides=5)
    model.rod(iron, 0.7, 0.45, 1.8, (0, 0, 0), sides=6)
    model.box(iron, (0.35, 5.0, 0.35), (0, -2.2, 19.0), (-6, 0, 0), 0.05)
    model.box(look("lamp-w", (1.0, 0.85, 0.45)), (1.0, 2.2, 0.5), (0, -4.6, 19.0), (-6, 0, 0), 0.08)
    return model


def no_entry():
    """A pole of the start: a sign of the town."""
    model = Model(64, wide=64)
    model.rod(look("steel", STEEL, 0.3), 0.18, 0.18, 9.2, (0, 0, 0), sides=5)
    for y, turn in ((-0.2, 90), (0.32, 90)):
        model.rod(look("red", RED, 0.4), 1.5, 1.5, 0.12, (0, y, 9.6), (turn, 0, 0), only="fine")
        model.box(look("white", WHITE), (2.0, 0.3, 0.5), (0, y - 0.05, 9.6), bevel=0, only="fine")
    model.rod(look("red", RED), 1.5, 1.5, 0.5, (0, 0.3, 9.6), (90, 0, 0), sides=8, only="few")
    model.rod(look("stone", (0.45, 0.44, 0.41), 0.9, 0.4), 1.0, 0.8, 0.8, (0, 0, 0), sides=6)
    return model


def hydrant():
    model = Model(64)
    red = look("hydrant", (0.75, 0.05, 0.02), 0.4)
    model.rod(red, 0.8, 0.8, 0.3, (0, 0, 0), sides=7)
    model.rod(red, 0.55, 0.55, 2.6, (0, 0, 0.3), sides=7, bevel=0.04)
    model.lump(red, (0.65, 0.65, 0.6), (0, 0, 2.9), few=1)
    model.rod(look("steel", STEEL, 0.3), 0.32, 0.32, 1.9, (-0.95, 0, 2.1), (0, 90, 0), sides=5)
    return model


def bollard():
    model = Model(32, wide=64)
    model.rod(look("bollard", IRON, 0.5), 0.5, 0.42, 4.4, (0, 0, 0), sides=6, bevel=0.05)
    model.lump(look("bollard", IRON), (0.55, 0.55, 0.45), (0, 0, 4.5), few=1)
    model.rod(look("white", WHITE), 0.5, 0.48, 0.7, (0, 0, 3.0), only="fine")
    return model


def skip():
    """Full of what somebody has torn down."""
    model = Model(128)
    paint = look("skip", (0.90, 0.52, 0.03), 0.6, 0.6, 1.5, dark=0.4)
    model.box(paint, (8.4, 11.0, 5.4), (0, 0, 2.9), bevel=0.1, top=(1.06, 1.35))
    for i in range(6):
        for side in (-1, 1):
            model.box(paint, (0.4, 0.4, 5.2), (side * 4.35, -5 + i * 2.0, 2.9), bevel=0.05, only="fine")
    chance = random.Random(6)
    for i in range(46):
        color = ((0.50, 0.18, 0.10), (0.55, 0.52, 0.46), (0.42, 0.26, 0.12))[i % 3]
        model.box(look(f"rubble{i % 3}", color, 0.95, 0.4), (chance.uniform(0.8, 2.6), chance.uniform(0.5, 1.2), 0.5),
                  (chance.uniform(-3.4, 3.4), chance.uniform(-5.8, 5.8), 5.6 + chance.uniform(-0.2, 0.7)), [chance.uniform(-25, 25) for _ in range(3)], 0.04, only="fine")
    model.lump(look("rubble0", BRICKS), (3.8, 6.4, 1.6), (0, 0, 5.2), 0, 0, only="few")
    return model


def pigeon():
    model = Model(32, wide=64, joined=True)
    gray = look("pigeon", (0.32, 0.35, 0.42), 0.8)
    model.lump(gray, (0.36, 0.72, 0.40), (0, 0, 0.75), few=1)
    model.lump(look("neck", (0.08, 0.26, 0.24), 0.4), (0.22, 0.24, 0.36), (0, 0.52, 1.15), few=1)
    model.lump(look("neck", (0.08, 0.26, 0.24)), (0.2, 0.24, 0.2), (0, 0.62, 1.45), only="fine")
    model.rod(look("beak", YELLOW), 0.07, 0.01, 0.2, (0, 0.82, 1.42), (-90, 0, 0), only="fine")
    model.box(look("tail", (0.12, 0.13, 0.17)), (0.4, 0.6, 0.12), (0, -0.85, 0.7), (12, 0, 0), 0.03)
    return model


def manhole():
    model = Model(32, wide=32, sheet=True, clear=True)
    model.rod(look("lid", (0.16, 0.16, 0.17), 0.6), 2.4, 2.4, 0.05, (0, 0, 0), only="fine")
    for i in range(5):
        for j in range(5):
            if math.hypot(i - 2, j - 2) < 2.5:
                model.box(look("knob", (0.30, 0.30, 0.31)), (0.5, 0.5, 0.05), ((i - 2) * 0.8, (j - 2) * 0.8, 0.07), (0, 0, 45), 0, only="fine")
    z = 0.04
    model.quad((-2.5, -2.5, z), (2.5, -2.5, z), (2.5, 2.5, z), (-2.5, 2.5, z))
    return model


def leaves():
    """Those that have fallen."""
    model = Model(32, wide=64, sheet=True, clear=True)
    chance = random.Random(9)
    for i in range(26):
        color = ((0.70, 0.42, 0.05), (0.60, 0.20, 0.04), (0.45, 0.42, 0.08))[i % 3]
        model.box(look(f"fallen{i % 3}", color), (0.62, 0.36, 0.02), (chance.gauss(0, 1.3), chance.gauss(0, 0.65), 0.05 + i * 0.001), (0, 0, chance.uniform(0, 180)), 0, only="fine")
    z = 0.05
    model.quad((-3.2, -1.6, z), (3.2, -1.6, z), (3.2, 1.6, z), (-3.2, 1.6, z))
    return model


MODELS = {make.__name__: make for make in (
    house_bricks, kerbstone, board, crate, sand, mixer, cable, van, taxi, parasol, bistro_chair, menu, kiosk, phone_box, letterbox, bench,
    street_tree, lamp, no_entry, hydrant, bollard, skip, pigeon, manhole, leaves)}
