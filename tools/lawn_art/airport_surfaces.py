"""What the hall of the airport and its field are made of, for Blender's Python."""

import math
import random

from grounds import PIECE, strip, under
from kit import Model, look
from office_models import DARK
from props import BLUE, GREEN, ORANGE, RED, WHITE, YELLOW

HIGH = 24.0
TEAL = (0.03, 0.34, 0.36)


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
    terrazzo, air_carpet, blue_lines, air_shop, air_gate, air_glass, mesh_fence, girder, sky_field)}
MODELS |= {"concrete": _concrete, "concrete_line": lambda: _concrete(line=True), "air_wall": _panel}
