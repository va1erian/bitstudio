"""Renders two larger pictures in the manner of Emberfall's scenes: the way down, and the
desk of the Return Office. Blender runs this: see `make.py`.

Arguments after `--`: the folder with Emberfall's tools, and the folder for the pictures.
"""

import math
import pathlib
import random
import sys

import bpy
from mathutils import Vector

HERE = pathlib.Path(__file__).resolve().parent
TOOLS, OUT = (pathlib.Path(arg) for arg in sys.argv[sys.argv.index("--") + 1:][:2])
sys.path[:0] = [str(HERE), str(TOOLS / "emberfall_art"), str(TOOLS / "clay")]

import rig  # noqa: E402
from inks import GLOWS, colours  # noqa: E402
from looks import LOOKS  # noqa: E402
from solids import UNIT, box, cone, lump, material  # noqa: E402

INKS = colours(LOOKS)


def painted(name):
    """A material in its true colour, where Emberfall's own renders use numbers."""
    look = material(name, INKS[name], 0.35 if name in ("steel", "gold", "eye") else 0.75)
    if name in GLOWS:
        surface = look.node_tree.nodes["Principled BSDF"]
        surface.inputs["Emission Color"].default_value = (*INKS[name], 1)
        surface.inputs["Emission Strength"].default_value = 3.0
    return look


rig.look = painted
# Heads are told apart for sprites only.
rig.headed = lambda made: made

import costumes  # noqa: E402, F401  (first, as `dress_low` and it import each other)
import dress_low  # noqa: E402
import hero  # noqa: E402


def scene(size, sky, strength):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    made = bpy.context.scene
    made.render.engine = "CYCLES"
    made.cycles.samples, made.cycles.use_denoising = 64, True
    made.view_settings.view_transform = "Standard"
    made.render.resolution_x, made.render.resolution_y = size
    made.world = bpy.data.worlds.new("sky")
    made.world.use_nodes = True
    back = made.world.node_tree.nodes["Background"]
    back.inputs["Color"].default_value, back.inputs["Strength"].default_value = (*sky, 1), strength
    return made


def eye(at, to, lens):
    data = bpy.data.cameras.new("camera")
    data.lens = lens
    camera = bpy.data.objects.new("camera", data)
    camera.location = Vector(at) / UNIT
    camera.rotation_euler = (Vector(at) - Vector(to)).to_track_quat("Z", "Y").to_euler()
    bpy.context.collection.objects.link(camera)
    bpy.context.scene.camera = camera


def glow(at, color, power, size=0.25):
    data = bpy.data.lights.new("lamp", "POINT")
    data.energy, data.color, data.shadow_soft_size = power, color, size
    lamp = bpy.data.objects.new("lamp", data)
    lamp.location = Vector(at) / UNIT
    bpy.context.collection.objects.link(lamp)


def masonry(color, wide, high, y, dice, hole=None, stone=(15, 8)):
    """A wall of stones that stands at `y`; `hole(x, z)` tells where there is none."""
    rows, columns = int(high / stone[1]), int(wide / stone[0]) + 1
    for row in range(rows):
        for column in range(columns):
            x = (column + (row % 2) / 2) * stone[0] - wide / 2
            z = (row + 0.5) * stone[1]
            if hole and hole(x, z):
                continue
            by = dice.uniform(0.7, 1.25)
            look = material(f"stone{row}-{column}-{y}", tuple(c * by for c in color), 0.9)
            box(look, (stone[0] - 0.7, 10, stone[1] - 0.7), (x, y + dice.uniform(-0.8, 0.8), z),
                [dice.uniform(-1.5, 1.5) for _ in range(3)], 1.0)


def way_down():
    """The mercenary on the stairs below Emberfall, with the lantern ahead."""
    made = scene((640, 480), (0.05, 0.09, 0.22), 0.55)
    dice = random.Random(3)
    for step in range(16):
        z, y = -step * 5.0, 46 + step * 11.0
        for column in range(7):
            by = dice.uniform(0.75, 1.2)
            look = material(f"step{step}-{column}", tuple(c * by for c in (0.40, 0.33, 0.27)), 0.9)
            box(look, (13.4, 12, 14), ((column - 3) * 14, y, z - 7), (0, 0, dice.uniform(-1, 1)), 0.9)
    box(material("landing", (0.30, 0.25, 0.21), 0.95), (300, 100, 14), (0, -10, -7), bevel=1)
    for side in (-1, 1):
        for row in range(20):
            for along in range(14):
                by = dice.uniform(0.7, 1.25)
                look = material(f"side{side}{row}-{along}", tuple(c * by for c in (0.44, 0.24, 0.14)), 0.9)
                box(look, (10, 19.2, 8.2), (side * 56, 30 + along * 20 + (row % 2) * 10, row * 9 - 88),
                    (0, 0, dice.uniform(-1.5, 1.5)), 1.0)
    # An arch, and behind it the blue of what is below.
    for step in range(15):
        angle = math.pi * step / 14
        x, z = -math.cos(angle) * 48, math.sin(angle) * 40 + 16
        box(material("arch", (0.50, 0.44, 0.38), 0.85), (11.4, 14, 14), (x, 44, z), (0, math.degrees(angle) - 90, 0), 1.2)
    for side in (-1, 1):
        for row in range(2):
            box(material("arch", (0.50, 0.44, 0.38), 0.85), (15, 15, 8.4), (side * 49, 43.5, row * 9 + 3), bevel=1.2)
    masonry((0.44, 0.25, 0.15), 330, 150, 52, dice, lambda x, z: math.hypot(x, max(0, z - 16) * 1.15) < 56)
    with rig.group((-13, -14, 0), (0, 0, 0), (0, 0, 0)):
        with rig.group((0, 0, 0), (0, 0, 0), (0, 0, 148)):
            hero.mercenary(rig.pose_of("walking"), True)
    # Braziers: one that burns, and one that nobody has lit yet.
    for x, lit in ((62, True), (-66, False)):
        cone(material("bowl", (0.20, 0.17, 0.18), 0.5, 0.6), 3, 9, 7, (x, 18, 17))
        cone(material("bowl", (0.20, 0.17, 0.18), 0.5, 0.6), 3.4, 2.2, 17, (x, 18, 0))
        if lit:
            lump(painted("flare"), (6, 6, 9), (x, 18, 30))
            lump(painted("heart"), (3.6, 3.6, 6), (x, 14, 28))
            glow((x, 8, 40), (1.0, 0.45, 0.12), 46)
    glow((-24, 22, 13), (1.0, 0.62, 0.25), 60)
    glow((0, 170, 0), (0.15, 0.55, 1.0), 900, 1.0)
    glow((0, 100, 20), (0.2, 0.55, 1.0), 110, 0.6)
    glow((-30, -90, 90), (0.45, 0.6, 1.0), 170, 2.0)
    eye((8, -96, 104), (0, 40, 2), 36)
    return made


def office():
    """Mister Vail behind his desk, with receipts, and a shelf of things to return."""
    made = scene((640, 480), (0.30, 0.34, 0.5), 0.35)
    dice = random.Random(5)
    masonry((0.42, 0.26, 0.17), 360, 130, 44, dice)
    wood = material("desk", (0.34, 0.15, 0.06), 0.6)
    box(wood, (190, 26, 4), (30, -12, 15), bevel=1.2)
    box(material("front", (0.26, 0.11, 0.045), 0.7), (180, 4, 15), (30, -18, 6.5), bevel=0.8)
    for x in range(-4, 9):
        box(wood, (1.6, 5, 14), (x * 13.6, -20, 6.5), bevel=0.5)
    with rig.group((0, -6, 11.0)):
        dress_low.vail(rig.pose_of("cast"), True, "skin")
    paper = material("paper", (0.92, 0.86, 0.70), 0.9)
    for i in range(9):
        box(paper, (9, 12, 0.6), (-24 + dice.uniform(-1, 1), -13 + dice.uniform(-1, 1), 17.6 + i * 0.6), (0, 0, dice.uniform(-14, 14)), 0)
    box(paper, (13, 9, 0.5), (5, -18, 17.5), (0, 0, 7), 0)
    box(material("seal", (0.62, 0.03, 0.03), 0.4), (2.4, 2.4, 0.8), (9, -20, 18.0), bevel=0.8)
    cone(material("wax", (0.95, 0.90, 0.75), 0.6), 2.2, 2.0, 9, (-38, -14, 17))
    lump(painted("flare"), (1.5, 1.5, 3.4), (-38, -14, 29))
    lump(painted("core"), (0.8, 0.8, 1.8), (-38, -15, 28.4))
    glow((-38, -20, 32), (1.0, 0.55, 0.2), 30, 0.12)
    # The shelf, with what has been brought back and nobody has fetched yet.
    for z in (44, 66):
        box(wood, (290, 14, 3), (30, 34, z), bevel=0.8)
    things = [("steel", 5), ("gold", 4), ("red", 5), ("blue", 5), ("wood", 6), ("straw", 5), ("white", 4), ("green", 5), ("gem", 5)]
    for i in range(26):
        name, size = dice.choice(things)
        x, z = -86 + i % 13 * 21.5, 45.5 if i < 13 else 67.5
        kind = dice.randrange(3)
        if kind == 0:
            box(painted(name), (size * 2, 8, size * 1.7), (x, 33, z + size * 0.85), (0, 0, dice.uniform(-20, 20)), 1.0)
        elif kind == 1:
            cone(painted(name), size * 0.9, size * 0.5, size * 2.2, (x, 33, z))
        else:
            lump(painted(name), (size, size, size), (x, 33, z + size))
        box(paper, (3, 0.4, 4), (x, 26.6, z - 3), (0, dice.uniform(-15, 15), 0), 0)
    glow((-60, -60, 90), (0.5, 0.65, 1.0), 60, 1.5)
    eye((30, -124, 50), (30, 0, 32), 46)
    return made


OUT.mkdir(parents=True, exist_ok=True)
for make in (way_down, office):
    made = make()
    made.render.filepath = str(OUT / f"{make.__name__}.png")
    bpy.ops.render.render(write_still=True)
