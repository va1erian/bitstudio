"""Renders the walls and floors of the Undergrounds. Blender runs this: see `make.py`.

Each is built once in full, with all its stones, and seen from straight before. A pattern
goes on over its edges, so it is built three times beside and above itself, and the one in
the middle is taken.

Arguments after `--`: the folder with Emberfall's tools, and the folder for the pictures.
"""

import math
import pathlib
import random
import sys

import bpy

TOOLS, OUT = (pathlib.Path(arg) for arg in sys.argv[sys.argv.index("--") + 1:][:2])
sys.path[:0] = [str(TOOLS / "clay")]

from solids import UNIT, box, cone, lump, material  # noqa: E402

# A pattern is this many of Blender's units wide and high; pictures have 4 samples a pixel.
SIDE = 4.0
SIZE = 256


def scene():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    made = bpy.context.scene
    made.render.engine = "CYCLES"
    made.cycles.samples, made.cycles.seed = 24, 1
    made.view_settings.view_transform = "Standard"
    made.render.resolution_x = made.render.resolution_y = SIZE
    made.world = bpy.data.worlds.new("sky")
    made.world.use_nodes = True
    sky = made.world.node_tree.nodes["Background"]
    sky.inputs["Color"].default_value, sky.inputs["Strength"].default_value = (0.8, 0.88, 1, 1), 0.75
    lamp = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
    lamp.data.energy, lamp.data.angle = 3.6, 0.15
    # From the upper left, as everything in Emberfall is lit.
    lamp.rotation_euler = (math.radians(-42), math.radians(-34), 0)
    made.collection.objects.link(lamp)
    data = bpy.data.cameras.new("camera")
    data.type, data.ortho_scale = "ORTHO", SIDE
    eye = bpy.data.objects.new("camera", data)
    eye.location = (0, 0, 30)
    made.collection.objects.link(eye)
    made.camera = eye
    return made


def tone(color, by):
    return tuple(min(1, max(0, part * by)) for part in color)


def block(name, color, wide, high, x, y, deep, dice, bevel=1.6, lean=2.0):
    """A stone of the pattern, and the same one in each copy of it."""
    by, turn = dice.uniform(0.78, 1.2), [dice.uniform(-lean, lean) for _ in range(3)]
    look = material(f"{name}{dice.random()}", tone(color, by), 0.85)
    for ax in (-1, 0, 1):
        for ay in (-1, 0, 1):
            at = ((x + ax * SIDE) * UNIT, (y + ay * SIDE) * UNIT, deep * UNIT)
            if abs(at[0]) < 3.2 * UNIT and abs(at[1]) < 3.2 * UNIT:
                box(look, (wide * UNIT, high * UNIT, 0.5 * UNIT), at, turn, bevel)


def ground(color):
    box(material("mortar", color, 1.0), (14 * UNIT, 14 * UNIT, 2), (0, 0, -3), bevel=0)


def courses(color, mortar, rows, columns, dice, gap=0.09, rough=0.05, bevel=1.6):
    """Rows of stones, each shifted against the last one."""
    ground(mortar)
    high, wide = SIDE / rows, SIDE / columns
    for row in range(rows):
        cuts = [column * wide + (row % 2) * wide / 2 + dice.uniform(-0.12, 0.12) * wide for column in range(columns)]
        cuts.append(cuts[0] + SIDE)
        for left, right in zip(cuts, cuts[1:]):
            block("stone", color, right - left - gap, high - gap, (left + right) / 2 - SIDE / 2,
                  (row + 0.5) * high - SIDE / 2, dice.uniform(-rough, rough), dice, bevel)


def slabs(color, mortar, plan, dice, gap=0.08, bevel=1.4, rough=0.03):
    """Flagstones of several sizes: `plan` has (x, y, wide, high) of each in a square of 4."""
    ground(mortar)
    for x, y, wide, high in plan:
        block("slab", color, wide - gap, high - gap, x + wide / 2 - 2, y + high / 2 - 2,
              dice.uniform(-rough, rough), dice, bevel, 1.0)


FLAGS = ((0, 0, 2, 2), (2, 0, 2, 1), (2, 1, 1, 1), (3, 1, 1, 2), (0, 2, 1, 2), (1, 2, 2, 1), (1, 3, 1, 1), (2, 3, 2, 1))
BIG = ((0, 0, 2, 2), (2, 0, 2, 2), (0, 2, 2, 2), (2, 2, 2, 2))


def moss(color, count, dice, low=0.0):
    look = material("moss", color, 1.0)
    for _ in range(count):
        x, y, size = dice.uniform(-2, 2), dice.uniform(-2, 2), dice.uniform(0.08, 0.26)
        for ax in (-1, 0, 1):
            for ay in (-1, 0, 1):
                lump(look, (size * UNIT, size * UNIT, 0.12 * UNIT), ((x + ax * SIDE) * UNIT, (y + ay * SIDE) * UNIT, 0.24 * UNIT + low),
                     rough=0.25, seed=int(x * 999), detail=2)


def rock(color, dice, count=26):
    """Broken rock: large lumps with few faces."""
    ground(tone(color, 0.3))
    for i in range(count):
        x, y = dice.uniform(-2, 2), dice.uniform(-2, 2)
        size, by = dice.uniform(0.45, 0.95), dice.uniform(0.75, 1.2)
        look = material(f"rock{i}", tone(color, by), 0.95)
        for ax in (-1, 0, 1):
            for ay in (-1, 0, 1):
                lump(look, (size * UNIT, size * 0.8 * UNIT, 0.42 * UNIT), ((x + ax * SIDE) * UNIT, (y + ay * SIDE) * UNIT, 0),
                     rough=0.16, seed=i, detail=2, smooth=False)


def planks(color, count, dice, nails=True):
    ground(tone(color, 0.15))
    wide = SIDE / count
    for i in range(count):
        block("plank", color, wide - 0.06, 6, (i + 0.5) * wide - 2, 0, 0, dice, 0.9, 0.0)
        # The grain, as thin dark grooves.
        for _ in range(3):
            x = (i + dice.uniform(0.15, 0.85)) * wide - 2
            box(material("grain", tone(color, 0.4), 1), (0.035 * UNIT, 14 * UNIT, 1), (x * UNIT, 0, 0.25 * UNIT), bevel=0)
        if nails:
            for y in (-1.6, 1.6):
                lump(material("nail", (0.35, 0.36, 0.42), 0.4, 0.8), (1.3, 1.3, 1.0), ((i + 0.5) * wide * UNIT - 2 * UNIT, y * UNIT, 0.27 * UNIT))


def cellar_wall(dice): courses((0.56, 0.30, 0.17), (0.16, 0.11, 0.09), 6, 3, dice)
def cellar_floor(dice): slabs((0.46, 0.38, 0.30), (0.12, 0.09, 0.07), FLAGS, dice)


def drowned_wall(dice):
    courses((0.24, 0.42, 0.42), (0.05, 0.10, 0.11), 4, 2, dice, 0.1, 0.07, 2.4)
    moss((0.16, 0.36, 0.07), 16, dice)


def drowned_floor(dice):
    slabs((0.28, 0.44, 0.42), (0.05, 0.11, 0.11), BIG, dice, 0.1, 2.0)
    moss((0.16, 0.36, 0.07), 9, dice)


def works_wall(dice):
    rock((0.40, 0.30, 0.27), dice)
    for x in (-2, 2):
        box(material("beam", (0.42, 0.22, 0.09), 0.9), (0.62 * UNIT, 14 * UNIT, 0.5 * UNIT), (x * UNIT, 0, 0.55 * UNIT), bevel=2)


def works_floor(dice):
    planks((0.44, 0.27, 0.14), 5, dice)


def ice_wall(dice):
    courses((0.52, 0.70, 0.90), (0.16, 0.28, 0.50), 3, 2, dice, 0.07, 0.04, 3.2)


def ice_floor(dice):
    slabs((0.62, 0.78, 0.92), (0.26, 0.42, 0.62), BIG, dice, 0.05, 2.6, 0.01)


def water(dice):
    """Rings of light on something dark: ripples that run into each other."""
    box(material("deep", (0.03, 0.17, 0.24), 0.5), (14 * UNIT, 14 * UNIT, 2), (0, 0, -3), bevel=0)
    look = material("ripple", (0.16, 0.52, 0.58), 0.4)
    for _ in range(26):
        x, y = dice.uniform(-2, 2), dice.uniform(-2, 2)
        wide = dice.uniform(0.25, 0.7)
        for ax in (-1, 0, 1):
            for ay in (-1, 0, 1):
                lump(look, (wide * UNIT, 0.07 * UNIT, 0.05 * UNIT), ((x + ax * SIDE) * UNIT, (y + ay * SIDE) * UNIT, 0))


def door(dice):
    """The door of a room: planks, two bands of iron, and a ring."""
    planks((0.50, 0.26, 0.10), 5, dice, nails=False)
    iron = material("iron", (0.30, 0.32, 0.40), 0.45, 0.7)
    for y in (-1.15, 1.15):
        box(iron, (4.2 * UNIT, 0.5 * UNIT, 0.3 * UNIT), (0, y * UNIT, 0.35 * UNIT), bevel=1.4)
        for x in (-1.6, -0.8, 0, 0.8, 1.6):
            lump(iron, (2.2, 2.2, 2.0), (x * UNIT, y * UNIT, 0.5 * UNIT))
    bpy.ops.mesh.primitive_torus_add(major_radius=0.42, minor_radius=0.1, location=(1.0, -0.1, 0.5))
    bpy.context.object.data.materials.append(material("brass", (0.9, 0.55, 0.1), 0.35, 0.8))


PATTERNS = (cellar_wall, cellar_floor, drowned_wall, drowned_floor, works_wall, works_floor, ice_wall, ice_floor, water, door)

OUT.mkdir(parents=True, exist_ok=True)
for number, make in enumerate(PATTERNS):
    made = scene()
    make(random.Random(number + 7))
    made.render.filepath = str(OUT / f"{make.__name__}.png")
    bpy.ops.render.render(write_still=True)
