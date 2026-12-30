"""What the street and its houses are made of, for Blender's Python."""

import random

from grounds import PIECE, under
from kit import Model, look
from props import BLUE, GREEN, RED, WHITE, YELLOW

HIGH = 24.0
DARK = (0.03, 0.03, 0.035)
BRICKS, CREAM, SKYBLUE = (0.50, 0.17, 0.09), (0.80, 0.68, 0.46), (0.36, 0.52, 0.60)


# ---- What one drives on ----

def _asphalt(line=False, stripes=False):
    model = Model(64, sheet=True)
    model.deep = 1.0
    model.box(look("tar", (0.15, 0.15, 0.17), 1.0, 0.5, 1.2, dark=0.7), (16, 16, 0.1), (0, 0, 0.05), bevel=0, only="fine")
    chance = random.Random(4)
    for i in range(420):
        shade = chance.uniform(0.75, 1.5)
        size = chance.uniform(0.05, 0.12)
        model.box(look(f"grit{round(shade * 5)}", tuple(c * shade for c in (0.17, 0.17, 0.19)), 0.9), (size * 2, size * 2, 0.05),
                  (chance.uniform(-4, 4), chance.uniform(-4, 4), 0.09), (0, 0, chance.uniform(0, 90)), 0, only="fine")
    paint = look("paint", (0.72, 0.71, 0.66), 0.8, 0.5, 3, dark=0.5)
    if line:
        model.box(paint, (4.6, 0.8, 0.05), (0, 0, 0.12), bevel=0, only="fine")
    if stripes:
        for y in (-3, 1):
            model.box(paint, (9, 2.0, 0.05), (0, y, 0.12), bevel=0, only="fine")
    model.lying(PIECE, PIECE)
    return model


def _slabs(name, color, side, seed, joints):
    """Square stones in rows, each a little different."""
    model = Model(64, sheet=True)
    model.deep = 1.0
    under(model, joints, f"{name}-joints")
    chance = random.Random(seed)
    count = round(PIECE / side)
    shades = [[chance.uniform(0.82, 1.12) for _ in range(count)] for _ in range(count)]
    for x in range(-1, count + 1):
        for y in range(-1, count + 1):
            shade = shades[x % count][y % count]
            model.box(look(f"{name}{x % count}{y % count}", tuple(c * shade for c in color), 0.9, 0.3, 1.5, dark=0.75),
                      (side - 0.14, side - 0.14, 0.2), ((x + 0.5) * side - 4, (y + 0.5) * side - 4, 0), bevel=0.05, only="fine")
    model.lying(PIECE, PIECE)
    return model


# ---- The houses ----

def _front(color, name, bricks=False):
    """A piece of a house of two floors, with a window in the upper one."""
    model = Model(192, wide=64, sheet=True)
    model.box(look(name, color, 0.95, 0.2, 1, dark=0.8), (12, 0.1, HIGH + 1), (0, 0.05, HIGH / 2), bevel=0, only="fine")
    if bricks:
        for row in range(48):
            for i in range(-1, 5):
                shade = 0.8 + (row * 7 + (i % 4) * 5) % 9 / 20
                model.box(look(f"{name}{round(shade * 20)}", tuple(c * shade for c in color), 0.9), (1.9, 0.12, 0.44), (i * 2 - 3 + row % 2, 0, row * 0.5 + 0.25), bevel=0, only="fine")
    white = look("white", WHITE)
    model.box(white, (12, 0.5, 0.7), (0, 0, 14.0), bevel=0.05, only="fine")
    model.box(white, (12, 0.6, 1.0), (0, 0, HIGH - 0.5), bevel=0.05, only="fine")
    model.box(white, (4.6, 0.36, 6.4), (0, 0, 18.7), bevel=0.05, only="fine")
    model.box(look("room", (0.06, 0.10, 0.15), 0.2), (3.8, 0.36, 5.6), (0, -0.05, 18.7), bevel=0, only="fine")
    model.box(look("shine", (0.40, 0.56, 0.66)), (0.8, 0.02, 4.0), (-0.4, -0.26, 19.0), (0, 24, 0), 0, only="fine")
    for x, z, wide, high in ((0, 18.7, 0.25, 5.6), (0, 19.6, 3.8, 0.25)):
        model.box(white, (wide, 0.3, high), (x, -0.15, z), bevel=0, only="fine")
    model.upright(PIECE, 0, HIGH)
    return model


def town_brick():
    model = _front(BRICKS, "fronts-b", True)
    model.box(look("white", WHITE), (4.6, 0.36, 7.0), (0, 0, 7.6), bevel=0.05, only="fine")
    model.box(look("room", (0.06, 0.10, 0.15), 0.2), (3.8, 0.36, 6.2), (0, -0.05, 7.6), bevel=0, only="fine")
    model.box(look("white", WHITE), (0.25, 0.3, 6.2), (0, -0.15, 7.6), bevel=0, only="fine")
    model.box(look("white", WHITE), (3.8, 0.3, 0.25), (0, -0.15, 8.4), bevel=0, only="fine")
    model.box(look("sill", GREEN), (5.0, 0.7, 0.9), (0, -0.3, 3.9), bevel=0.08, only="fine")
    model.leaves(look("petal", (0.90, 0.10, 0.25)), 80, (2.4, 0.35, 0.5), 0.24, (0, -0.5, 4.7), 2)
    return model


def town_door():
    model = _front(SKYBLUE, "fronts-s")
    model.box(look("white", WHITE), (5.6, 0.36, 12.2), (0, 0, 6.1), bevel=0.05, only="fine")
    model.box(look("door-r", (0.42, 0.05, 0.05), 0.4), (4.6, 0.36, 10.2), (0, -0.06, 5.1), bevel=0.04, only="fine")
    model.box(look("lit", (0.95, 0.72, 0.30)), (4.6, 0.3, 1.3), (0, -0.1, 11.1), bevel=0, only="fine")
    for z, high in ((2.8, 3.4), (7.4, 4.0)):
        for x in (-1.05, 1.05):
            model.box(look("door-d", (0.30, 0.03, 0.03), 0.4), (1.5, 0.2, high), (x, -0.2, z), bevel=0.04, only="fine")
    model.lump(look("brass", (0.95, 0.52, 0.06), 0.4), (0.25, 0.2, 0.25), (1.8, -0.35, 5.0), only="fine")
    return model


def town_shutter():
    """A door for cars, on which somebody has painted."""
    model = _front((0.55, 0.53, 0.48), "fronts-g")
    for i in range(20):
        model.box(look("shutter", (0.42, 0.46, 0.48), 0.6), (7.0, 0.3, 0.52), (0, -0.05, 0.3 + i * 0.56), (12, 0, 0), 0, only="fine")
    for i, (name, color) in enumerate((("spray-p", (0.85, 0.10, 0.45)), ("spray-b", (0.05, 0.50, 0.80)), ("spray-y", YELLOW))):
        model.lump(look(name, color), (1.3, 0.3, 1.7 - i * 0.2), (-2.0 + i * 1.9, -0.25, 5.0 + i % 2), only="fine")
        model.lump(look("dark", DARK), (0.35, 0.34, 0.7), (-2.0 + i * 1.9, -0.32, 5.2 + i % 2), only="fine")
    return model


def _shop(awning, inside):
    model = _front(CREAM, "fronts-c")
    frame = look("shopfront", tuple(c * 0.55 for c in awning), 0.4)
    model.box(frame, (12, 0.4, 13.0), (0, 0, 6.5), bevel=0, only="fine")
    model.box(look("shop-in", (0.50, 0.36, 0.17)), (7.0, 0.4, 7.2), (0, -0.05, 6.0), bevel=0, only="fine")
    inside(model)
    for i in range(-1, 9):
        color = ("aw", awning) if i % 2 else ("white", WHITE)
        name = f"{color[0]}{round(awning[0] * 100)}" if i % 2 else color[0]
        model.box(look(name, color[1], 0.9), (1.0, 0.3, 2.6), (i - 3.5, -0.6, 11.0), (24, 0, 0), 0, only="fine")
        model.lump(look(name, color[1], 0.9), (0.5, 0.2, 0.55), (i - 3.5, -1.1, 9.7), only="fine")
    model.deep = 2.0
    return model


def _bread(model):
    for row in range(3):
        model.box(look("shelf", (0.30, 0.15, 0.06)), (7.0, 0.5, 0.25), (0, -0.2, 2.8 + row * 2.2), bevel=0, only="fine")
        for i in range(5):
            model.lump(look(f"loaf{(i + row) % 2}", ((0.70, 0.38, 0.12), (0.52, 0.24, 0.07))[(i + row) % 2]), (0.62, 0.3, 0.55), (-2.7 + i * 1.35, -0.35, 3.4 + row * 2.2), only="fine")


def _books(model):
    chance = random.Random(7)
    colors = (("red", RED), ("blue", BLUE), ("green", GREEN), ("yellow", YELLOW), ("white", WHITE))
    for row in range(3):
        model.box(look("shelf", (0.30, 0.15, 0.06)), (7.0, 0.5, 0.25), (0, -0.2, 2.8 + row * 2.2), bevel=0, only="fine")
        for i in range(13):
            model.box(look(*chance.choice(colors)), (0.42, 0.3, chance.uniform(1.2, 1.8)), (-3.1 + i * 0.52, -0.3, 3.7 + row * 2.2), bevel=0, only="fine")


def _flowers(model):
    chance = random.Random(8)
    for i in range(44):
        name, color = chance.choice((("red", RED), ("yellow", YELLOW), ("pink", (0.85, 0.25, 0.45)), ("white", WHITE), ("violet", (0.35, 0.10, 0.60))))
        x, z = chance.uniform(-3.2, 3.2), chance.uniform(3.6, 8.6)
        model.lump(look("leaf-f", (0.10, 0.32, 0.06)), (0.6, 0.15, 0.6), (x, -0.25, z - 0.3), only="fine", detail=2)
        model.lump(look(name, color), (0.4, 0.2, 0.4), (x, -0.45, z), only="fine", detail=2)
    for x in (-2.3, 0, 2.3):
        model.rod(look("zinc", (0.45, 0.50, 0.52), 0.4), 0.8, 1.0, 1.9, (x, -0.2, 2.2), only="fine")


def hoarding():
    """Boards around a place where they build: what is behind them is the town."""
    model = Model(48, wide=64, sheet=True)
    for i in range(-1, 5):
        model.box(look(f"ply{i % 2}", ((0.66, 0.46, 0.22), (0.58, 0.40, 0.19))[i % 2], 0.9, 0.5, 2, (1, 1, 6), 0.7), (1.94, 0.2, 6.2), (i * 2 - 3, 0, 3.0), bevel=0.02, only="fine")
    for i in range(-1, 5):
        model.box(look(("red", "white")[i % 2], (RED, WHITE)[i % 2]), (1.98, 0.3, 1.1), (i * 2 - 3, -0.05, 4.6), bevel=0, only="fine")
    model.upright(PIECE, 0, 6.0)
    return model


MODELS = {make.__name__: make for make in (
    town_brick, town_door, town_shutter, hoarding)}
MODELS |= {"asphalt": _asphalt, "asphalt_line": lambda: _asphalt(line=True), "zebra": lambda: _asphalt(stripes=True),
           "pavement": lambda: _slabs("paving", (0.46, 0.43, 0.38), 4.0, 1, (0.20, 0.19, 0.17)),
           "cobbles": lambda: _slabs("cobble", (0.34, 0.31, 0.29), 1.0, 2, (0.10, 0.10, 0.08)),
           "shop_bakery": lambda: _shop((0.75, 0.08, 0.05), _bread), "shop_books": lambda: _shop((0.05, 0.30, 0.20), _books),
           "shop_flowers": lambda: _shop((0.40, 0.12, 0.50), _flowers)}
