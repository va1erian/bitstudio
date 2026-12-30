"""What stands in the airport and on its field, for Blender's Python, and what the hall is made of."""

import math
import random

from grounds import PIECE, strip, under
from kit import Model, look
from office_models import DARK, STEEL
from props import BLUE, GREEN, ORANGE, RED, WHITE, YELLOW

HIGH = 24.0
NAVY, TEAL, SKIN = (0.03, 0.08, 0.26), (0.03, 0.34, 0.36), (0.82, 0.83, 0.84)


def _screen_text(model, at, wide, rows, color, turn=0, step=0.5, seed=1):
    """Lines of something that nobody can read."""
    chance = random.Random(seed)
    for i in range(rows):
        long = wide * chance.uniform(0.5, 1)
        model.box(look(*color), (long, 0.06, step * 0.45), (at[0] - (wide - long) / 2, at[1], at[2] - i * step), (0, 0, turn), 0, only="fine")


# ---- In the hall ----

def case_kerb():
    """Two suitcases that lie in a row, as a kerb."""
    model = Model(32, wide=128)
    for x, name, color in ((-1.5, "red", RED), (1.5, "teal", TEAL)):
        model.box(look(name, color, 0.5), (2.94, 1.4, 0.7), (x, 0, 0.36), bevel=0.12, only="fine")
        for dx in (-0.8, 0.8):
            model.box(look("strap", (0.80, 0.62, 0.30)), (0.22, 1.46, 0.74), (x + dx, 0, 0.36), bevel=0.02, only="fine")
        model.box(look("dark", DARK), (0.8, 1.6, 0.16), (x, 0, 0.45), bevel=0.03, only="fine")
    model.box(look("red", RED), (6.0, 1.4, 0.7), (0, 0, 0.35), only="few")
    return model


def belt():
    """What keeps people in a row: a belt between two posts."""
    model = Model(64, wide=128)
    steel = look("steel", STEEL, 0.3)
    for x in (-2.85, 2.85):
        model.rod(steel, 0.75, 0.65, 0.25, (x, 0, 0), sides=6)
        model.rod(steel, 0.17, 0.17, 3.2, (x, 0, 0.2), sides=4)
    for z in (1.5, 2.85):
        model.box(look("belt", BLUE, 0.8), (5.6, 0.12, 0.55), (0, 0, z), bevel=0)
        for i in range(5):
            model.box(look("white", WHITE), (0.5, 0.16, 0.14), (i * 1.1 - 2.2, 0, z), (0, 40, 0), 0, only="fine")
    return model


def suitcases():
    """Three that stand together."""
    model = Model(64, wide=128)
    for x, wide, high, deep, name, color in ((-1.5, 1.7, 3.0, 1.5, "blue", BLUE), (0.15, 1.5, 2.3, 1.7, "orange", ORANGE), (1.65, 1.4, 3.3, 1.4, "violet", (0.30, 0.06, 0.42))):
        shell = look(name, color, 0.45)
        model.box(shell, (wide, deep, high), (x, 0, high / 2 + 0.15), bevel=0.16)
        for i in range(4):
            for y in (-deep / 2, deep / 2):
                model.box(look(f"{name}-d", tuple(c * 0.6 for c in color)), (0.12, 0.08, high * 0.8), (x + (i - 1.5) * wide * 0.22, y, high / 2 + 0.15), bevel=0.02, only="fine")
        model.box(look("dark", DARK), (wide * 0.5, 0.16, 0.9), (x, 0.3, high + 0.4), bevel=0.04, only="fine")
        for dx in (-0.45, 0.45):
            model.lump(look("dark", DARK), (0.16, 0.2, 0.2), (x + dx, -0.4, 0.16), only="fine", detail=2)
    return model


def bag():
    """A small one, which flies."""
    model = Model(32, wide=64)
    model.box(look("bag", (0.90, 0.30, 0.42), 0.5), (0.95, 0.5, 1.05), (0, 0, 0.6), bevel=0.1)
    model.box(look("dark", DARK), (0.4, 0.1, 0.4), (0, 0, 1.25), bevel=0.02)
    for x in (-0.25, 0, 0.25):
        model.box(look("bag-d", (0.55, 0.12, 0.22)), (0.06, 0.54, 0.8), (x, 0, 0.6), bevel=0, only="fine")
    return model


def check_in():
    """A counter with a scale beside it, seen from the north."""
    model = Model(128)
    model.box(look("counter", (0.62, 0.64, 0.66), 0.5), (5.0, 3.0, 5.6), (-1.4, 0, 2.8), bevel=0.08)
    model.box(look("counter-top", NAVY, 0.4), (5.3, 3.6, 0.4), (-1.4, 0, 5.8), bevel=0.06)
    model.box(look("teal", TEAL, 0.5), (4.6, 0.1, 3.6), (-1.4, 1.52, 2.8), bevel=0.04, only="fine")
    model.box(look("white", WHITE), (2.4, 0.1, 0.8), (-1.4, 1.6, 3.6), bevel=0, only="fine")
    model.box(look("steel", STEEL, 0.3), (2.7, 4.2, 1.0), (2.6, 0, 0.5), bevel=0.05)
    model.box(look("dark", DARK), (2.2, 4.0, 0.1), (2.6, 0, 1.02), bevel=0, only="fine")
    model.box(look("dark", DARK, 0.4), (7.6, 0.35, 2.6), (0, -1.2, 11.0), bevel=0.05)
    model.box(look("steel", STEEL), (0.35, 0.35, 10.0), (3.4, -1.2, 5.0), bevel=0)
    model.box(look("blue-s", (0.04, 0.18, 0.55)), (7.2, 0.1, 2.2), (0, -1.0, 11.0), bevel=0, only="fine")
    _screen_text(model, (0.4, -0.92, 11.7), 5.0, 3, ("yellow", YELLOW), step=0.6)
    return model


def carousel():
    """Where bags go around until somebody knows them."""
    model = Model(128, wide=256)
    steel, rubber = look("steel", STEEL, 0.3), look("rubber-b", (0.05, 0.05, 0.055), 0.8)
    model.box(steel, (24, 8.6, 1.4), (0, 0, 0.7), bevel=0.1)
    model.box(rubber, (23.4, 8.0, 0.2), (0, 0, 1.42), bevel=0.02, only="fine")
    for i in range(20):
        for y in (-2.9, 2.9):
            model.box(look("seam", (0.14, 0.14, 0.15)), (0.12, 2.2, 0.05), (i * 1.2 - 11.4, y, 1.54), (0, 0, 14), 0, only="fine")
    model.box(steel, (17, 2.6, 2.6), (0, 0, 2.4), top=(0.98, 0.4), bevel=0.1)
    for x, y, turn, name, color in ((-8, -2.8, 10, "red", RED), (-2, 2.8, -14, "blue", BLUE), (5, -2.7, 24, "green", GREEN), (9.4, 2.6, 5, "orange", ORANGE)):
        model.box(look(name, color, 0.5), (3.2, 2.0, 1.2), (x, y, 2.1), (0, 0, turn), 0.15)
        model.box(look("dark", DARK), (0.9, 2.2, 0.2), (x, y, 2.2), (0, 0, turn), 0.03, only="fine")
    return model


def scanner():
    """It looks into bags. They come out on a belt."""
    model = Model(128)
    shell = look("shell-s", (0.66, 0.68, 0.70), 0.5)
    model.box(look("steel", STEEL, 0.3), (4.0, 15, 0.5), (0, 0, 3.0), bevel=0.05)
    model.box(look("dark", DARK), (3.4, 14.8, 0.1), (0, 0, 3.27), bevel=0, only="fine")
    for y in (-6.4, 6.4):
        model.box(look("steel", STEEL, 0.3), (3.6, 0.5, 2.8), (0, y, 1.4), bevel=0.03)
    model.box(shell, (6.2, 7.4, 8.4), (0, 0, 4.2), bevel=0.25)
    for y, side in ((-3.72, -1), (3.72, 1)):
        model.box(look("dark", DARK), (3.4, 0.1, 3.2), (0, y, 4.9), bevel=0.02, only="fine")
        for i in range(6):
            model.box(look("flap", (0.16, 0.17, 0.18)), (0.5, 0.12, 3.0), (i * 0.56 - 1.4, y + side * 0.02, 4.8), bevel=0.02, only="fine")
        model.box(look("warn", YELLOW), (2.4, 0.12, 0.7), (0, y, 7.4), bevel=0.02, only="fine")
    for x in (-3.12, 3.12):
        model.box(look("teal", TEAL), (0.1, 6.4, 2.0), (x, 0, 5.8), bevel=0, only="fine")
    model.box(look("orange", ORANGE, 0.5), (2.2, 2.0, 1.4), (0.2, -5.6, 4.0), (0, 0, 12), 0.15)
    return model


def arch():
    """The gate that beeps, over the road."""
    model = Model(128)
    shell = look("shell-s", (0.66, 0.68, 0.70), 0.5)
    for x in (-6.6, 6.6):
        model.box(shell, (1.1, 3.0, 9.4), (x, 0, 4.7), bevel=0.12)
        for z in (2.0, 4.0, 6.0):
            for y in (-1.52, 1.52):
                model.box(look("lamp-r", (0.95, 0.08, 0.04)), (0.4, 0.1, 1.2), (x, y, z), bevel=0.02, only="fine")
    model.box(shell, (14.4, 3.0, 2.0), (0, 0, 10.2), bevel=0.12)
    for y in (-1.52, 1.52):
        model.box(look("lamp-go", (0.05, 0.85, 0.2)), (5.0, 0.1, 0.9), (0, y, 10.2), bevel=0.02, only="fine")
    return model


def seats():
    """Four in a row, without arms if one is lucky."""
    model = Model(64, wide=128)
    steel = look("steel", STEEL, 0.3)
    for i in range(4):
        x, color = i * 2.4 - 3.6, look("seat-n", NAVY, 0.6)
        model.box(color, (2.15, 2.2, 0.35), (x, 0, 2.4), bevel=0.1, only="fine")
        model.box(color, (2.15, 0.35, 2.4), (x, 1.1, 3.8), (-10, 0, 0), 0.1, only="fine")
    model.box(look("seat-n", NAVY), (9.4, 2.2, 0.35), (0, 0, 2.4), only="few")
    model.box(look("seat-n", NAVY), (9.4, 0.35, 2.4), (0, 1.1, 3.8), (-10, 0, 0), only="few")
    for x in (-3.4, 3.4):
        model.box(steel, (0.35, 2.4, 2.3), (x, 0, 1.15), bevel=0.04)
    model.box(steel, (9.0, 0.35, 0.35), (0, 0, 2.05), bevel=0.02, only="fine")
    return model


def trolley():
    model = Model(64)
    steel = look("steel", STEEL, 0.3)
    model.box(steel, (2.6, 4.4, 0.25), (0, 0.2, 0.9), bevel=0.04)
    for x in (-1.15, 1.15):
        model.box(steel, (0.2, 0.25, 4.6), (x, -2.0, 2.9), (12, 0, 0), 0.03)
        model.wheel(look("dark", DARK), 0.45, 0.3, (x, 1.8, 0.45), 6)
        model.wheel(look("dark", DARK), 0.45, 0.3, (x, -1.5, 0.45), 6, only="fine")
    model.box(look("red", RED), (2.7, 0.35, 0.35), (0, -2.5, 5.1), bevel=0.06)
    model.box(look("teal", TEAL, 0.5), (2.0, 3.0, 1.5), (0, 0.5, 1.8), bevel=0.15)
    model.box(look("orange", ORANGE, 0.5), (1.7, 2.4, 1.1), (0.1, 0.3, 3.1), (0, 0, 8), 0.15)
    return model


def ticket():
    model = Model(32, wide=64, sheet=True, clear=True)
    model.box(look("white", WHITE), (3.4, 1.5, 0.02), (0, 0, 0.03), (0, 0, 8), 0, only="fine")
    model.box(look("blue", BLUE), (3.4, 0.35, 0.02), (-0.08, 0.55, 0.05), (0, 0, 8), 0, only="fine")
    for i in range(3):
        model.box(look("ink", DARK), (1.5 - i * 0.3, 0.14, 0.02), (-0.7, 0.05 - i * 0.28, 0.06), (0, 0, 8), 0, only="fine")
    for i in range(5):
        model.box(look("ink", DARK), (0.1, 0.6, 0.02), (0.9 + i * 0.16, -0.15, 0.06), (0, 0, 8), 0, only="fine")
    z = 0.05
    model.quad((-1.9, -1.05, z), (1.9, -1.05, z), (1.9, 1.05, z), (-1.9, 1.05, z))
    return model


def neck_pillow():
    model = Model(32, wide=64)
    for i in range(9):
        a = math.radians(-50 + i * 35)
        model.lump(look("fluff", (0.25, 0.55, 0.62), 0.95), (0.5, 0.5, 0.42), (0.85 * math.cos(a), 0.85 * math.sin(a), 0.42), only="fine")
    model.rod(look("fluff", (0.25, 0.55, 0.62)), 1.3, 1.1, 0.75, (0, 0, 0), sides=7, only="few")
    return model


def toy_plane():
    """Somebody small has lost it."""
    model = Model(32, wide=64, joined=True)
    red = look("red", RED, 0.5)
    model.box(red, (0.7, 3.4, 0.7), (0, 0, 0.75), bevel=0.2, top=(0.8, 0.9))
    model.box(look("yellow", YELLOW), (4.2, 0.9, 0.2), (0, 0.4, 0.85), bevel=0.06)
    model.box(look("yellow", YELLOW), (1.6, 0.6, 0.18), (0, -1.4, 0.95), bevel=0.04)
    model.box(red, (0.18, 0.7, 0.9), (0, -1.4, 1.4), bevel=0.04, top=(1, 0.6))
    return model


def departures():
    """The board over the road, which says that all is late."""
    model = Model(128, wide=256)
    for x in (-7.4, 7.4):
        model.box(look("steel", STEEL, 0.3), (0.5, 0.5, 15.0), (x, 0, 7.5), bevel=0.05)
    model.box(look("dark", DARK, 0.4), (15.4, 0.8, 6.4), (0, 0, 11.8), bevel=0.08)
    for y, turn in ((-0.42, 0), (0.42, 180)):
        side = -1 if turn else 1
        model.box(look("blue-s", (0.04, 0.18, 0.55)), (14.6, 0.06, 0.9), (0, y, 14.2), bevel=0, only="fine")
        for row in range(6):
            z = 13.1 - row * 0.8
            for x, wide, name, color in ((-5.8, 1.6, "yellow", YELLOW), (-1.8, 4.2 - row % 3 * 0.8, "white", WHITE), (3.2, 1.0, "white", WHITE),
                                         (5.8, 2.2, *(("lamp-r", (0.95, 0.08, 0.04)) if row % 3 else ("lamp-go", (0.05, 0.85, 0.2))))):
                model.box(look(name, color), (wide, 0.08, 0.36), (x * side, y, z), bevel=0, only="fine")
    return model


def windsock():
    """A pole of the start."""
    model = Model(64)
    model.rod(look("white", WHITE), 0.22, 0.18, 9.6, (0, 0, 0), sides=5)
    for i in range(4):
        model.rod(look(("orange", "white")[i % 2], (ORANGE, WHITE)[i % 2]), 0.75 - i * 0.1, 0.65 - i * 0.1, 0.8, (-0.2 - i * 0.8, 0, 9.4 - i * 0.12), (0, -96, 0), only="fine")
    model.rod(look("orange", ORANGE), 0.8, 0.35, 3.2, (-0.2, 0, 9.4), (0, -98, 0), sides=6, only="few")
    model.rod(look("stone", (0.45, 0.44, 0.41), 0.9, 0.4), 1.0, 0.8, 0.8, (0, 0, 0), sides=6)
    return model


def ramp_belt():
    """A belt for bags that goes up, as wide as the road."""
    long, wide, high = 7.5, 9.4, 1.9
    model = Model(128)
    lean, side = math.degrees(math.atan2(high, long)), math.hypot(long, high)
    model.box(look("rubber-b", (0.06, 0.06, 0.065), 0.8), (wide - 1.2, side, 0.2), (0, 0, high / 2 - 0.1), (lean, 0, 0), 0, only="fine")
    for x in (-wide / 2 + 0.35, wide / 2 - 0.35):
        model.box(look("steel", STEEL, 0.3), (0.7, side, 0.26), (x, 0, high / 2 - 0.1), (lean, 0, 0), 0.04, only="fine")
    for x in (-2.0, 2.0):
        for y in (-1.6, 0.6):
            for way in (-1, 1):
                model.box(look("yellow", YELLOW), (0.42, 2.2, 0.03), (x + way * 0.66, y, high / 2 + y / long * high + 0.03), (lean, 0, way * 38), 0, only="fine")
    model.box(look("teal", TEAL), (wide, 0.4, high), (0, long / 2 - 0.2, high / 2 - 0.1), bevel=0.03, only="fine")
    w, l = wide / 2, long / 2
    a, b, c, d, e, f = (-w, -l, 0), (w, -l, 0), (w, l, high), (-w, l, high), (w, l, 0), (-w, l, 0)
    for corners in ((a, b, c, d), (d, c, e, f), (b, e, c), (a, d, f)):
        model.few.faces.new([model.few.verts.new(corner) for corner in corners])
    return model


# ---- On the field ----

def plane():
    """A small one for forty people, which is large enough for a road below it. Its nose is to the west."""
    model = Model(256, wide=256)
    white, blue = look("skin", SKIN, 0.4), look("stripe-b", BLUE, 0.4)
    dark, steel = look("dark", DARK, 0.5), look("steel", STEEL, 0.3)
    high, around = 17.0, 6.0
    model.wheel(white, around, 62, (3, 0, high), 10)
    # The nose and the tail.
    model.rod(white, around, 1.8, 12, (-28, 0, high), (0, -90, 0), 10)
    model.rod(white, around, 1.0, 22, (34, 0, high), (0, 84, 0), 10)
    for side in (-1, 1):
        model.box(blue, (62, 0.2, 1.4), (3, side * 6.0, high - 0.9), bevel=0, only="fine")
        for i in range(20):
            model.box(dark, (1.2, 0.2, 1.7), (i * 2.8 - 24, side * 5.95, high + 1.5), bevel=0.1, only="fine")
        model.box(dark, (3.2, 0.3, 2.0), (-31.5, side * 3.7, high + 2.2), (0, 0, side * 22), 0.05, only="fine")
        # Wings, whose tips lie back, with an engine each and a leg below.
        model.box(white, (12, 24, 0.9), (7, side * 14, high - 3.0), top=(0.9, 1.0))
        model.wheel(blue, 2.2, 9, (3, side * 14, high - 4.0), 7)
        model.wheel(dark, 1.7, 9.1, (3, side * 14, high - 4.0), only="fine")
        model.box(steel, (0.9, 0.9, 9.0), (6, side * 11.3, 7.5))
        model.wheel(dark, 0.1, 0.1, (6, side * 11.3, 1.7), only="fine")
        for dy in (-0.75, 0.75):
            model.rod(look("tyre", DARK, 0.9), 1.9, 1.9, 1.0, (6, side * 11.3 + dy + 0.5, 1.9), (90, 0, 0), 8)
        model.box(white, (7, 11, 0.7), (50, side * 6.5, high + 3.0))
    model.box(blue, (11, 0.9, 13), (48, 0, high + 8.5), top=(0.6, 1), shift=3.0)
    model.box(steel, (0.9, 0.9, 9.0), (-28, 0, 7.5))
    model.rod(look("tyre", DARK, 0.9), 1.7, 1.7, 1.4, (-28, 0.7, 1.7), (90, 0, 0), 8)
    return model


def tug():
    model = Model(64, wide=128)
    paint = look("tug", (0.95, 0.62, 0.02), 0.5)
    model.box(paint, (6.0, 9.4, 2.4), (0, 0, 2.2), bevel=0.2)
    model.box(paint, (5.4, 2.6, 1.6), (0, 3.2, 4.0), bevel=0.2)
    model.box(look("dark", DARK), (3.0, 2.2, 1.0), (0, -1.2, 3.8), bevel=0.1)
    model.box(look("dark", DARK), (3.0, 0.5, 2.0), (0, -2.6, 4.8), bevel=0.1)
    for x in (-2.95, 2.95):
        for y in (-3.0, 3.0):
            model.wheel(look("tyre", DARK, 0.9), 1.4, 0.9, (x, y, 1.4), 8, bevel=0.1)
            model.wheel(look("steel", STEEL), 0.7, 0.96, (x, y, 1.4), only="fine")
    return model


def baggage_cart():
    model = Model(128)
    model.box(look("steel", STEEL, 0.4), (6.0, 9.6, 0.5), (0, 0, 1.9), bevel=0.05)
    model.box(look("cart-roof", (0.10, 0.28, 0.55)), (6.2, 9.8, 0.4), (0, 0, 7.6), bevel=0.05)
    for x in (-2.8, 2.8):
        for y in (-4.5, 4.5):
            model.box(look("steel", STEEL), (0.3, 0.3, 5.4), (x, y, 4.8), bevel=0)
        for y in (-3.0, 3.0):
            model.wheel(look("tyre", DARK, 0.9), 0.95, 0.6, (x, y, 0.95), 7)
    colors = (("red", RED), ("teal", TEAL), ("orange", ORANGE), ("violet", (0.30, 0.06, 0.42)), ("green", GREEN), ("blue", BLUE))
    for i in range(6):
        model.box(look(*colors[i], 0.5), (4.6, 2.6, 1.5), (0.1 * (i % 3 - 1), (i % 3 - 1) * 2.9, 2.9 + i // 3 * 1.6), (0, 0, i * 5 - 10), 0.15, only="fine")
    model.box(look("red", RED), (4.8, 8.6, 3.0), (0, 0, 3.6), only="few")
    return model


def fuel():
    model = Model(128, wide=256)
    tank = look("tank", (0.78, 0.80, 0.80), 0.35)
    model.box(look("dark", DARK), (6.4, 20, 0.9), (0, 0, 2.4), bevel=0.05)
    model.rod(tank, 3.4, 3.4, 13.0, (0, 3.2, 6.2), (90, 0, 0), sides=8, bevel=0.2)
    model.box(look("fuel", (0.80, 0.06, 0.04), 0.5), (7.0, 5.6, 7.2), (0, 7.0, 6.0), bevel=0.3, top=(0.92, 0.85))
    model.box(look("glass", (0.05, 0.14, 0.20), 0.1), (6.7, 5.7, 2.4), (0, 7.1, 7.6), bevel=0.1, only="fine", top=(0.95, 0.9))
    for x in (-3.42, 3.42):
        model.box(look("fuel", (0.80, 0.06, 0.04)), (0.1, 12.4, 0.9), (x, -3.3, 6.2), bevel=0, only="fine")
    for x in (-3.0, 3.0):
        for y in (-7.4, -4.0, 6.6):
            model.wheel(look("tyre", DARK, 0.9), 1.8, 1.2, (x, y, 1.8), 8, bevel=0.15)
            model.wheel(look("steel", STEEL), 0.9, 1.26, (x, y, 1.8), only="fine")
    return model


def stairs():
    model = Model(64)
    white = look("white", WHITE, 0.5)
    for i in range(8):
        model.box(look("steel", STEEL, 0.4), (5.6, 0.9, 0.3), (0, i * 0.8 - 2.8, 1.4 + i * 0.95), bevel=0.02, only="fine")
    model.box(look("steel", STEEL), (5.6, 8.4, 0.5), (0, 0, 4.9), (50, 0, 0), only="few")
    for x in (-3.0, 3.0):
        model.box(white, (0.3, 9.6, 1.9), (x, 0, 6.0), (50, 0, 0), 0.03)
        model.box(look("steel", STEEL), (0.4, 0.4, 8.0), (x, 2.8, 4.0), bevel=0)
    model.box(look("dark", DARK), (6.0, 6.0, 0.8), (0, 0, 0.7), bevel=0.05)
    return model


def chocks():
    """Yellow wedges, that keep a plane where it is."""
    model = Model(32, wide=128)
    for x in (-1.15, 1.15):
        model.box(look("yellow", YELLOW, 0.6), (2.2, 1.6, 1.3), (x, 0, 0.65), bevel=0.05, top=(1, 0.35), only="fine")
        for i in range(3):
            model.box(look("dark", DARK), (0.3, 1.66, 1.32), (x + (i - 1) * 0.7, 0, 0.65), top=(1, 0.36), bevel=0, only="fine")
    model.box(look("yellow", YELLOW), (4.6, 1.6, 1.3), (0, 0, 0.65), top=(1, 0.35), only="few")
    return model


def field_lamp():
    model = Model(128, wide=64)
    model.rod(look("steel", STEEL, 0.3), 0.6, 0.3, 26, (0, 0, 0), sides=5)
    model.box(look("steel", STEEL), (6.0, 0.8, 2.4), (0, 0, 26.0), bevel=0.05)
    for x in (-2, 0, 2):
        for y in (-0.42, 0.42):
            model.lump(look("lamp-w", (1.0, 0.9, 0.6)), (0.8, 0.1, 0.9), (x, y, 26.0), only="fine")
    return model


# ---- Floors and walls ----

def terrazzo():
    """Stone that shines, in plates."""
    model = Model(64, sheet=True)
    model.deep = 1.0
    under(model, (0.42, 0.40, 0.36), "joints")
    chance = random.Random(4)
    for x in range(-1, 3):
        for y in range(-1, 3):
            shade = (1.0, 0.92)[(x + y) % 2]
            model.box(look(f"plate{(x + y) % 2}", tuple(c * shade for c in (0.66, 0.63, 0.57)), 0.6, 0.15, 1), (3.92, 3.92, 0.1), (x * 4 - 2, y * 4 - 2, 0), bevel=0, only="fine")
    for i in range(150):
        name, color = (("chip-d", (0.40, 0.36, 0.33)), ("chip-w", (0.80, 0.78, 0.72)))[i % 2]
        model.box(look(name, color), (0.13, 0.13, 0.02), (chance.uniform(-3.8, 3.8), chance.uniform(-3.8, 3.8), 0.06), (0, 0, chance.uniform(0, 90)), 0, only="fine")
    model.lying(PIECE, PIECE)
    return model


def air_carpet():
    """That of the waiting room, with a pattern nobody would have at home."""
    model = Model(64, sheet=True)
    model.deep = 1.0
    model.box(look("pile-n", (0.05, 0.10, 0.26), 1.0, 0.5, 6, dark=0.7), (16, 16, 0.1), (0, 0, 0), bevel=0, only="fine")
    for x in range(-1, 5):
        for y in range(-1, 5):
            name, color = (("pile-t", (0.05, 0.32, 0.36)), ("pile-o", (0.60, 0.24, 0.06)))[(x + y) % 2]
            model.box(look(name, color, 1.0), (0.7, 0.7, 0.02), (x * 2 - 3, y * 2 - 3, 0.06), (0, 0, 45), 0, only="fine")
    model.lying(PIECE, PIECE)
    return model


def _concrete(line=False):
    model = Model(64, sheet=True)
    model.deep = 1.0
    under(model, (0.24, 0.24, 0.23), "joints")
    model.box(look("concrete", (0.48, 0.47, 0.44), 0.95, 0.35, 0.8, dark=0.75), (7.9, 7.9, 0.1), (0, 0, 0), bevel=0, only="fine")
    if line:
        model.box(look("yellow", YELLOW, 0.8), (9, 0.6, 0.05), (0, 0, 0.05), bevel=0, only="fine")
    model.lying(PIECE, PIECE)
    return model


def blue_lines():
    """The road through the hall: two lines of blue tape."""
    model = Model(64, sheet=True, clear=True)
    for x in (-4.0, 4.0):
        strip(model, look("tape-b", (0.02, 0.22, 0.75), 0.6), lambda y: x - 0.27, lambda y: x + 0.27)
    model.lying(9, PIECE)
    return model


def _panel(color=(0.72, 0.74, 0.74)):
    model = Model(192, wide=64, sheet=True)
    for row in range(5):
        model.box(look("panel", color, 0.5, 0.1, 1), (7.9, 0.1, 4.7), (0, 0.05, row * 4.8 + 2.4), bevel=0.03, only="fine")
        for x in (-8, 8):
            model.box(look("panel", color), (7.9, 0.1, 4.7), (x, 0.05, row * 4.8 + 2.4), bevel=0.03, only="fine")
    model.box(look("joints", (0.30, 0.31, 0.32)), (12, 0.1, HIGH + 1), (0, 0.12, HIGH / 2), bevel=0, only="fine")
    model.box(look("teal", TEAL), (12, 0.2, 1.6), (0, 0, 0.8), bevel=0, only="fine")
    model.box(look("stripe-b", BLUE), (12, 0.2, 0.7), (0, 0, 14.6), bevel=0, only="fine")
    model.upright(PIECE, 0, HIGH)
    return model


def air_shop():
    """It sells what one could have brought: bottles and large bars of chocolate."""
    model = _panel()
    model.box(look("shop-in", (0.95, 0.80, 0.52)), (7.2, 0.3, 10.4), (0, -0.05, 5.4), bevel=0, only="fine")
    model.box(look("sign-v", (0.40, 0.04, 0.36)), (8.4, 0.5, 2.4), (0, -0.2, 11.9), bevel=0, only="fine")
    model.box(look("white", WHITE), (5.2, 0.6, 0.8), (0, -0.2, 11.9), bevel=0, only="fine")
    chance = random.Random(3)
    colors = (("red", RED), ("yellow", YELLOW), ("green", GREEN), ("violet", (0.30, 0.06, 0.42)), ("blue", BLUE), ("orange", ORANGE))
    for row in range(4):
        model.box(look("dark", DARK), (7.2, 0.6, 0.25), (0, -0.2, 1.4 + row * 2.3), bevel=0, only="fine")
        for i in range(9):
            model.box(look(*chance.choice(colors)), (0.55, 0.3, chance.uniform(1.0, 1.7)), (i * 0.78 - 3.1, -0.3, 2.3 + row * 2.3), bevel=0.05, only="fine")
    model.deep = 1.5
    return model


def air_gate():
    """A door to a plane, with its number."""
    model = _panel()
    model.box(look("dark", DARK), (6.0, 0.3, 11.2), (0, 0, 5.6), bevel=0, only="fine")
    for x in (-1.45, 1.45):
        model.box(look("door-g", (0.30, 0.42, 0.48), 0.3), (2.7, 0.3, 10.6), (x, -0.05, 5.4), bevel=0.03, only="fine")
        model.box(look("shine", (0.55, 0.68, 0.74)), (0.5, 0.05, 8.0), (x, -0.22, 5.6), (0, 12, 0), 0, only="fine")
    model.box(look("yellow", YELLOW), (6.4, 0.4, 3.2), (0, -0.1, 17.6), bevel=0.03, only="fine")
    for x, wide in ((-1.6, 0.6), (0.6, 1.9)):
        model.box(look("dark", DARK), (wide, 0.5, 2.0), (x, -0.1, 17.6), bevel=0, only="fine")
    model.box(look("yellow", YELLOW), (0.8, 0.6, 1.0), (0.6, -0.1, 17.6), bevel=0, only="fine")
    return model


def air_glass():
    """Windows as high as the hall: one looks through all of it but the frames."""
    model = Model(192, wide=64, sheet=True, clear=True)
    steel = look("frame-a", (0.34, 0.38, 0.42), 0.4)
    for x in (-4, 4):
        model.box(steel, (0.8, 0.3, HIGH + 1), (x, 0, HIGH / 2), bevel=0, only="fine")
    for z, high in ((0.5, 1.0), (8.0, 0.5), (16.0, 0.5), (23.5, 1.0)):
        model.box(steel, (12, 0.3, high), (0, 0, z), bevel=0, only="fine")
    for i in range(3):
        model.box(look("shine", (0.80, 0.88, 0.92)), (0.2, 0.05, 4.0), (-1.4 + i * 0.7, 0, 11.5 + i * 0.5), (0, 26, 0), 0, only="fine")
    model.upright(PIECE, 0, HIGH)
    model.deep = 0.8
    return model


def mesh_fence():
    """Wire between posts, through which one sees the hills."""
    model = Model(64, wide=64, sheet=True, clear=True)
    wire = look("wire", (0.42, 0.45, 0.46), 0.5)
    model.box(wire, (0.4, 0.3, 8.0), (0, 0, 4.0), bevel=0, only="fine")
    for z in (0.3, 7.6):
        model.box(wire, (12, 0.2, 0.35), (0, 0, z), bevel=0, only="fine")
    for i in range(-8, 9):
        for way in (-1, 1):
            model.box(wire, (0.17, 0.1, 13), (i * 1.6, 0, 4.0), (0, way * 45, 0), 0, only="fine")
    model.upright(PIECE, 0, 8.0)
    model.deep = 0.8
    return model


def girder():
    """A piece of what carries the roof, 16 long."""
    model = Model(32, wide=128, sheet=True, clear=True)
    white = look("white", WHITE, 0.5)
    for z in (0.3, 2.7):
        model.box(white, (20, 0.3, 0.6), (0, 0, z), bevel=0, only="fine")
    for i in range(-5, 6):
        model.box(white, (0.4, 0.2, 3.4), (i * 2.0, 0, 1.5), (0, 40 if i % 2 else -40, 0), 0, only="fine")
    model.upright(16, 0, 3.0)
    return model


def sky_field():
    """A third of what is around the field: grass, hills and a tower. 32 units wide."""
    model = Model(64, wide=256, sheet=True)
    chance = random.Random(12)
    for i in range(16):
        part = i / 15
        color = tuple(low + (high - low) * part ** 0.7 for low, high in zip((0.62, 0.78, 0.86), (0.08, 0.28, 0.70)))
        model.box(look(f"air{i}", color), (60, 0.1, 0.51), (0, 6, (i + 0.5) / 2), bevel=0, only="fine")
    for x, z, size in ((-11, 5.0, 1.1), (-2, 6.2, 0.7), (7, 4.4, 0.9), (13, 6.2, 0.6)):
        for i in range(9):
            r = size * chance.uniform(0.45, 0.95)
            at = x + chance.uniform(-2.6, 2.6) * size, 3, z + chance.uniform(-0.1, 0.6) * size
            for dx in (-32, 0, 32):
                if abs(at[0] + dx) < 20:
                    model.lump(look("cloud", (0.95, 0.95, 0.95)), (r * 1.6, 0.6, r * 0.7), (at[0] + dx, *at[1:]), only="fine")
    for i in range(16):
        x, r = i * 2 - 16, 2.4 + 0.9 * math.sin(i * 2.4)
        for dx in (-32, 0, 32):
            if abs(x + dx) < 22:
                model.lump(look(f"hill{i % 3}", ((0.20, 0.34, 0.36), (0.16, 0.30, 0.24), (0.24, 0.38, 0.30))[i % 3]), (3.0, 0.5, r * 0.8), (x + dx, 2, 0.4), only="fine")
    model.box(look("grass-f", (0.22, 0.42, 0.10)), (60, 0.3, 1.0), (0, 0.8, 0.5), bevel=0, only="fine")
    model.box(look("tower", (0.80, 0.80, 0.78)), (0.7, 0.3, 3.6), (-6, 0.5, 2.0), bevel=0.02, only="fine")
    model.box(look("tower-g", (0.06, 0.16, 0.22)), (1.7, 0.4, 0.7), (-6, 0.5, 4.0), top=(1.2, 1), bevel=0.02, only="fine")
    model.box(look("tower", (0.80, 0.80, 0.78)), (2.2, 0.4, 0.25), (-6, 0.5, 4.5), bevel=0.02, only="fine")
    for x in (4, 7.4, 10.8):
        model.lump(look("hangar", (0.60, 0.62, 0.64)), (1.6, 0.3, 1.3), (x, 0.5, 1.0), only="fine")
        model.box(look("tower-g", (0.06, 0.16, 0.22)), (2.0, 0.4, 0.9), (x, 0.3, 1.4), bevel=0, only="fine")
    model.upright(32, 0, 8)
    model.deep, model.gain = 4.0, 1.25
    return model


MODELS = {make.__name__: make for make in (
    case_kerb, belt, suitcases, bag, check_in, carousel, scanner, arch, seats, trolley, ticket, neck_pillow, toy_plane, departures, windsock,
    ramp_belt, plane, tug, baggage_cart, fuel, stairs, chocks, field_lamp, terrazzo, air_carpet, blue_lines, air_shop, air_gate, air_glass,
    mesh_fence, girder, sky_field)}
MODELS |= {"concrete": _concrete, "concrete_line": lambda: _concrete(line=True), "air_wall": _panel}
