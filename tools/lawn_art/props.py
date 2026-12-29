"""What stands around the road, for Blender's Python: things from a garden and a shed."""

import math
import random

from kit import Model, look

ORANGE, WHITE = (0.95, 0.22, 0.02), (0.88, 0.86, 0.80)
RED, YELLOW, BLUE, GREEN = (0.72, 0.03, 0.03), (0.95, 0.60, 0.03), (0.03, 0.20, 0.70), (0.05, 0.36, 0.10)


def wood(name="wood", color=(0.42, 0.24, 0.11), along=1):
    stretch = [1, 1, 1]
    stretch[along] = 9
    return look(f"{name}{along}", color, 0.8, 0.75, 5, tuple(stretch), 0.5)


def leaf(name="leaf", color=(0.08, 0.24, 0.04)):
    return look(name, color, 0.8, 0.8, 1.5, dark=0.45)


def pot():
    model = Model(64)
    clay = look("clay", (0.60, 0.20, 0.08), 0.9, 0.5, 2.5, dark=0.6)
    model.rod(clay, 0.55, 0.78, 1.2, (0, 0, 0), only="fine")
    model.rod(clay, 0.88, 0.88, 0.28, (0, 0, 1.12), only="fine", bevel=0.04)
    model.rod(clay, 0.55, 0.9, 1.4, (0, 0, 0), sides=6, only="few")
    model.lump(leaf(), (0.95, 0.95, 0.75), (0, 0, 1.75), 0.1, 3)
    model.leaves(leaf("leaf-light", (0.16, 0.38, 0.06)), 170, (1.0, 1.0, 0.8), 0.17, (0, 0, 1.75), 4)
    model.leaves(look("petal", (0.90, 0.10, 0.25)), 80, (1.06, 1.06, 0.88), 0.16, (0, 0, 1.8), 7)
    return model


def cone():
    model = Model(32, wide=64)
    model.box(look("orange", ORANGE, 0.6), (0.86, 0.86, 0.08), (0, 0, 0.04), bevel=0.02)
    model.rod(look("orange", ORANGE, 0.6), 0.33, 0.06, 1.05, (0, 0, 0.08), sides=6)
    model.rod(look("white", WHITE), 0.245, 0.17, 0.27, (0, 0, 0.44), only="fine")
    return model


def can():
    model = Model(32, wide=64)
    tin = look("tin", (0.55, 0.55, 0.56), 0.4)
    model.rod(tin, 0.33, 0.33, 0.72, (0, 0, 0), sides=7, bevel=0.02)
    model.rod(look("label", GREEN), 0.345, 0.345, 0.5, (0, 0, 0.11), only="fine")
    for turn in range(0, 360, 120):
        x, y = 0.3 * math.cos(math.radians(turn)), 0.3 * math.sin(math.radians(turn))
        model.lump(look("yellow", YELLOW), (0.12, 0.12, 0.15), (x, y, 0.36), only="fine")
    model.rod(look("inside", (0.2, 0.2, 0.2)), 0.27, 0.27, 0.02, (0, 0, 0.71), only="fine")
    return model


def tyres():
    model = Model(64)
    black = look("tyre", (0.035, 0.035, 0.04), 0.9, 0.5, 2, dark=2.2)
    for z, x in ((0, 0), (0.95, 0.12)):
        model.rod(black, 1.65, 1.65, 0.92, (x, 0, z), only="fine", bevel=0.22)
        for turn in range(0, 360, 12):
            a = math.radians(turn)
            model.box(black, (0.12, 0.16, 0.5), (x + 1.64 * math.cos(a), 1.64 * math.sin(a), z + 0.46), (0, 0, turn), 0.02, only="fine")
    model.rod(black, 1.65, 1.65, 1.87, (0.06, 0, 0), sides=7, only="few")
    model.rod(look("hole", (0.004, 0.004, 0.004)), 0.85, 0.85, 0.04, (0.12, 0, 1.86), only="fine")
    model.rod(look("white", WHITE), 1.3, 1.3, 0.01, (0.12, 0, 1.87), only="fine")
    model.rod(black, 1.16, 1.16, 0.012, (0.12, 0, 1.872), only="fine")
    model.rod(look("hole", (0.004, 0.004, 0.004)), 0.85, 0.85, 0.014, (0.12, 0, 1.874), only="fine")
    return model


def bale():
    model = Model(64)
    straw = look("straw", (0.75, 0.50, 0.13), 0.95, 0.8, 4, (8, 1, 1), 0.5)
    model.box(straw, (5.0, 2.5, 2.2), (0, 0, 1.1), bevel=0.14)
    chance = random.Random(5)
    for _ in range(420):
        x, y, z = chance.uniform(-2.5, 2.5), chance.uniform(-1.25, 1.25), chance.uniform(0, 2.2)
        side = chance.randrange(3)
        at = ((x, chance.choice((-1.27, 1.27)), z), (x, y, 2.21), (chance.choice((-2.51, 2.51)), y, z))[side]
        model.box(look(f"stalk{chance.randrange(3)}", (0.80 * chance.uniform(0.5, 1), 0.52 * chance.uniform(0.5, 1), 0.12)),
                  (chance.uniform(0.3, 0.8), 0.04, 0.04), at, [chance.uniform(-25, 25) for _ in range(3)], 0, only="fine")
    for x in (-1.3, 1.3):
        model.box(look("string", (0.60, 0.08, 0.04)), (0.09, 2.6, 2.28), (x, 0, 1.1), bevel=0.03, only="fine")
    return model


def gnome():
    model = Model(64, joined=True)
    model.box(look("boots", (0.10, 0.05, 0.03)), (1.1, 0.8, 0.4), (0, 0.06, 0.2), bevel=0.1, only="fine")
    model.rod(look("coat", BLUE), 0.68, 0.45, 1.15, (0, 0, 0.35), bevel=0.03, only="fine")
    model.rod(look("belt", (0.05, 0.03, 0.02)), 0.62, 0.60, 0.16, (0, 0, 0.75), only="fine")
    model.lump(look("skin", (0.80, 0.42, 0.26)), (0.42, 0.42, 0.42), (0, 0, 1.72), only="fine")
    model.lump(look("beard", WHITE, 0.9), (0.44, 0.34, 0.55), (0, 0.24, 1.42), only="fine")
    model.lump(look("skin", (0.80, 0.42, 0.26)), (0.12, 0.14, 0.12), (0, 0.45, 1.78), only="fine")
    for x in (-0.16, 0.16):
        model.lump(look("eye", (0.01, 0.01, 0.01)), (0.05, 0.05, 0.06), (x, 0.39, 1.88), only="fine")
    model.rod(look("hat", RED), 0.50, 0.03, 1.3, (0, -0.05, 1.92), (6, 0, 0), sides=5)
    for side in (-1, 1):
        model.rod(look("coat", BLUE), 0.17, 0.15, 0.75, (side * 0.5, 0.05, 1.35), (-30, side * 158, 0), only="fine")
    # A few faces for so small a one: the coat with the boots, and the head with the beard.
    model.rod(look("coat", BLUE), 0.66, 0.42, 1.5, (0, 0.03, 0), sides=6, only="few")
    model.rod(look("skin", (0.80, 0.42, 0.26)), 0.42, 0.42, 0.75, (0, 0.08, 1.25), sides=5, only="few")
    return model


def watering_can():
    model = Model(64)
    zinc = look("zinc", (0.10, 0.36, 0.30), 0.4, 0.4, 3, dark=0.7)
    model.rod(zinc, 0.85, 0.78, 1.7, (0, 0, 0), sides=8, bevel=0.04)
    model.rod(look("water-in", (0.02, 0.03, 0.03)), 0.6, 0.6, 0.02, (0, 0, 1.7), only="fine")
    model.rod(zinc, 0.18, 0.12, 1.9, (0, 0.6, 0.5), (-48, 0, 0), sides=4)
    model.rod(zinc, 0.16, 0.42, 0.3, (0, 1.95, 1.72), (-48, 0, 0), sides=6)
    for z, y, turn in ((2.25, -0.2, 90), (1.6, -1.15, 20)):
        model.box(zinc, (0.16, 0.14, 1.3), (0, y, z), (turn, 0, 0), 0.04)
    return model


def ball():
    model = Model(64, smooth=80)
    model.lump(look("white", WHITE), (0.62, 0.62, 0.62), (0, 0, 0))
    golden = (1 + 5 ** 0.5) / 2
    for a in (-1, 1):
        for b in (-golden, golden):
            for x, y, z in ((0, a, b), (a, b, 0), (b, 0, a)):
                far = 0.5 / math.hypot(1, golden)
                model.lump(look("black", (0.02, 0.02, 0.02)), (0.21, 0.21, 0.21), (x * far, y * far, z * far), only="fine")
    return model


def blocks():
    """A row of toy bricks, as a kerb."""
    model = Model(32, wide=128)
    colors = (("red", RED), ("white", WHITE)) * 2
    for i, (name, color) in enumerate(colors):
        x = (i - 1.5) * 1.5
        model.box(look(name, color, 0.4), (1.48, 1.0, 0.55), (x, 0, 0.275), bevel=0.04, only="fine")
        for dx in (-0.37, 0.37):
            for dy in (-0.25, 0.25):
                model.rod(look(name, color, 0.4), 0.17, 0.17, 0.1, (x + dx, dy, 0.55), only="fine")
    model.box(look("red", RED), (6.0, 1.0, 0.6), (0, 0, 0.3), only="few")
    return model


def ramp_model(long, wide, high):
    model = Model(128)
    lean = math.degrees(math.atan2(high, long))
    side = math.hypot(long, high)
    planks = 5
    for i in range(planks):
        x = (i + 0.5) * wide / planks - wide / 2
        model.box(wood(color=(0.52, 0.32, 0.15)), (wide / planks - 0.08, side, 0.16), (x, 0, high / 2 - 0.08), (lean, 0, 0), 0.03, only="fine")
    for y in (-0.25, 0.12, 0.42):
        for x in (-wide / 2 + 0.5, wide / 2 - 0.5):
            model.rod(look("nail", (0.3, 0.3, 0.3)), 0.07, 0.07, 0.04, (x, y * long, high / 2 + y * high), only="fine")
    for i in range(3):
        for z in range(math.ceil((high - 0.5) / 0.45)):
            top = min(high - 0.5, (z + 1) * 0.45)
            x = (i - 1) * (wide / 2 - 0.9)
            model.box(look("brick", (0.52, 0.13, 0.07), 0.9, 0.5), (1.5, 0.8, top - z * 0.45 - 0.05),
                      (x, long / 2 - 0.5, (z * 0.45 + top) / 2), (0, 0, z % 2 * 8), 0.03, only="fine")
    # Two stripes that say where to go.
    for x in (-1.2, 1.2):
        for way in (-1, 1):
            model.box(look("yellow", YELLOW), (0.36, 2.2, 0.03), (x + way * 0.62, 0.3, high / 2 + 0.3 / long * high + 0.02),
                      (lean, 0, way * 38), 0.0, only="fine")
    w, l = wide / 2, long / 2
    a, b, c, d, e, f = (-w, -l, 0), (w, -l, 0), (w, l, high), (-w, l, high), (w, l, 0), (-w, l, 0)
    for corners in ((a, b, c, d), (d, c, e, f), (b, e, c), (a, d, f)):
        model.few.faces.new([model.few.verts.new(corner) for corner in corners])
    return model


def table():
    model = Model(128)
    top = wood("pine", (0.55, 0.36, 0.19), 0)
    for y in range(5):
        model.box(top, (11.0, 1.0, 0.25), (0, (y - 2) * 1.08, 4.35), bevel=0.05, only="fine")
    model.box(top, (11.0, 5.3, 0.25), (0, 0, 4.35), only="few")
    for side in (-1, 1):
        model.box(top, (11.0, 1.5, 0.25), (0, side * 4.3, 2.4), bevel=0.05)
        for x in (-4.0, 4.0):
            model.box(wood("pine", (0.55, 0.36, 0.19), 2), (0.35, 0.55, 5.0), (x, side * 2.3, 2.15), (side * 24, 0, 0), bevel=0.04)
    for x in (-4.0, 4.0):
        model.box(top, (0.3, 9.6, 0.5), (x, 0, 2.1), bevel=0.04)
    return model


def bush():
    model = Model(64)
    model.lump(leaf(), (1.9, 1.9, 1.6), (0, 0, 1.2), 0.12, 2)
    model.leaves(leaf("leaf-mid", (0.13, 0.33, 0.06)), 460, (1.95, 1.95, 1.65), 0.24, (0, 0, 1.2), 5)
    model.leaves(leaf("leaf-light", (0.26, 0.50, 0.10)), 120, (2.0, 2.0, 1.7), 0.2, (0, 0, 1.3), 6)
    return model


def hedge():
    model = Model(64, wide=128)
    model.gain = 1.35
    model.box(leaf(), (8.0, 2.6, 5.6), (0, 0, 2.8), bevel=0.3)
    chance = random.Random(8)
    for i in range(1500):
        x, y, z = chance.uniform(-4, 4), chance.uniform(-1.3, 1.3), chance.uniform(0, 5.6)
        at = ((x, -1.33, z), (x, 1.33, z), (x, y, 5.63))[i % 3]
        green = (("leaf-mid", (0.13, 0.33, 0.06)), ("leaf-light", (0.24, 0.46, 0.09)))[chance.random() < 0.25]
        model.box(leaf(*green), (0.34, 0.3, 0.05), at, [chance.uniform(0, 180) for _ in range(3)], 0, only="fine")
    return model


def tree():
    model = Model(128)
    model.gain = 2.5
    model.rod(look("bark", (0.22, 0.13, 0.07), 0.95, 0.8, 1.5, (1, 1, 6), 0.4), 1.7, 1.1, 14, (0, 0, 0), sides=6)
    for i, (x, y, z, r) in enumerate(((0, 0, 19, 8.5), (-5, 2, 15.5, 6), (5, -2, 16.5, 6.5), (1, 4, 24, 5.5))):
        model.lump(leaf(), (r, r, r * 0.85), (x, y, z), 0.12, i, only="fine")
        # Three are enough to look like it, and one sees all seven trees from everywhere.
        if i != 2:
            model.lump(leaf(), (r, r, r * 0.85), (x, y, z), 0, i, few=1, only="few")
        model.leaves(leaf("leaf-mid", (0.13, 0.33, 0.06)), 420, (r, r, r * 0.85), 1.1, (x, y, z), i)
        model.leaves(leaf("leaf-light", (0.28, 0.52, 0.10)), 130, (r * 1.02, r * 1.02, r * 0.9), 0.9, (x, y, z + 0.6), i + 9)
    return model


def cabbage():
    model = Model(32, wide=64)
    model.lump(leaf("cabbage", (0.30, 0.52, 0.22)), (0.95, 0.95, 0.72), (0, 0, 0.5), 0.05, 1)
    model.leaves(leaf("cabbage-out", (0.16, 0.38, 0.14)), 44, (0.98, 0.98, 0.5), 0.5, (0, 0, 0.35), 2)
    return model


def pumpkin():
    model = Model(32, wide=64)
    model.lump(look("pumpkin", (0.90, 0.28, 0.02), 0.6), (1.0, 1.0, 0.8), (0, 0, 0.7), only="few")
    for turn in range(0, 360, 36):
        a = math.radians(turn)
        model.lump(look("pumpkin", (0.90, 0.28, 0.02), 0.6), (0.42, 0.42, 0.76), (0.6 * math.cos(a), 0.6 * math.sin(a), 0.7), only="fine")
    model.rod(leaf("stem", (0.12, 0.2, 0.05)), 0.14, 0.1, 0.4, (0, 0, 1.35), (12, 0, 0), only="fine")
    return model


def border():
    model = Model(16, wide=128)
    model.box(wood("oak", (0.34, 0.20, 0.10), 0), (8.0, 0.35, 0.9), (0, 0, 0.45), bevel=0.05)
    return model


def mushrooms():
    model = Model(32, wide=64)
    for x, y, r in ((0, 0, 0.6), (0.75, 0.3, 0.36), (-0.5, 0.55, 0.3)):
        model.rod(look("stalk", WHITE), r * 0.4, r * 0.3, r * 1.6, (x, y, 0), sides=3)
        model.rod(look("cap", RED), r * 1.1, r * 0.2, r * 0.8, (x, y, r * 1.4), sides=5)
        for turn in range(0, 360, 72):
            a = math.radians(turn)
            model.lump(look("white", WHITE), (r * 0.16,) * 3, (x + r * 0.7 * math.cos(a), y + r * 0.7 * math.sin(a), r * 1.75), only="fine")
    return model


MODELS = {"pot": pot, "cone": cone, "can": can, "tyres": tyres, "bale": bale, "gnome": gnome,
          "watering_can": watering_can, "ball": ball, "blocks": blocks, "table": table, "bush": bush,
          "hedge": hedge, "tree": tree, "cabbage": cabbage, "pumpkin": pumpkin, "border": border,
          "mushrooms": mushrooms}
ROUND = {"ball"}
