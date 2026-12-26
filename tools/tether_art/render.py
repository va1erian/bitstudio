"""Renders the models of `examples/tether`. Blender runs this: see `make.py`.

Arguments after `--`: the folder for the renders, then the names of those to make.
"""

import math
import pathlib
import sys

import bpy
from mathutils import Vector

HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "rally_art")]

from models import HANGS, SPRITES  # noqa: E402
from pieces import PIECES  # noqa: E402
from solids import UNIT  # noqa: E402

# Renders are this many times as large as the pictures.
SAMPLES = 4
# The camera looks at the front of things and a little down: what is further back is this
# much higher in the picture. What is high is `RISE` as high there.
BACK = 0.24
RISE = math.sqrt(1 - BACK ** 2)
# Towards the sun: from the left, above and before the scene.
SUN = (-0.55, -0.62, 0.75)
# The robot looks right and a little towards us.
ROBOT_TURN = -28
# Where in its picture the robot has the hand that holds the cable.
HAND_AT = (16, 6)


def new_scene() -> bpy.types.Scene:
    """An empty scene with the light of the evening."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 64
    scene.cycles.use_denoising = False
    scene.cycles.seed = 1
    scene.view_settings.view_transform = "Standard"
    scene.render.image_settings.color_mode = "RGBA"
    scene.render.film_transparent = True
    scene.world = bpy.data.worlds.new("sky")
    scene.world.use_nodes = True
    sky = scene.world.node_tree.nodes["Background"]
    sky.inputs["Color"].default_value = (0.62, 0.60, 1.0, 1)
    sky.inputs["Strength"].default_value = 0.6
    lights = (("sun", SUN, 3.4, (1.0, 0.92, 0.82)), ("dusk", (0.9, 0.35, 0.1), 1.6, (1.0, 0.35, 0.30)))
    for name, way, energy, color in lights:
        sun = bpy.data.objects.new(name, bpy.data.lights.new(name, "SUN"))
        sun.data.energy, sun.data.angle, sun.data.color = energy, 0.05, color
        sun.rotation_euler = Vector(way).to_track_quat("Z", "Y").to_euler()
        scene.collection.objects.link(sun)
    return scene


def shoot(scene, size, at, path):
    """Renders `size` pixels, of which `at` shows the origin."""
    width, height = size
    data = bpy.data.cameras.new("camera")
    data.type, data.ortho_scale = "ORTHO", max(size) / UNIT
    data.clip_end = 400
    camera = bpy.data.objects.new("camera", data)
    right, up = Vector((1, 0, 0)), Vector((0, BACK, RISE))
    back = right.cross(up)
    middle = right * (width / 2 - at[0]) + up * (at[1] - height / 2)
    camera.location = middle / UNIT + back * 60
    camera.rotation_euler = back.to_track_quat("Z", "Y").to_euler()
    scene.collection.objects.link(camera)
    scene.camera = camera
    scene.render.resolution_x, scene.render.resolution_y = width * SAMPLES, height * SAMPLES
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)


def gather(scene) -> bpy.types.Object:
    """Something to move all parts of the scene with. It makes up for the camera, which
    sees upright things a little lower than they are."""
    pivot = bpy.data.objects.new("pivot", None)
    scene.collection.objects.link(pivot)
    for part in scene.collection.objects:
        if part.type == "MESH":
            part.parent = pivot
    pivot.scale = (1, 1, 1 / RISE)
    return pivot


def hang(pivot, lean):
    """Leans the robot around its near hand, and puts that at `HAND_AT`."""
    from models import FORE, TORSO, UPPER
    _, at, _, _ = SPRITES["robot"]
    hand = Vector((0, 0, 11.5 + TORSO - 0.6 + UPPER + FORE)) / UNIT
    goal = Vector((HAND_AT[0] - at[0], 0, at[1] - HAND_AT[1])) / UNIT
    inner = bpy.data.objects.new("hand", None)
    bpy.context.collection.objects.link(inner)
    for part in list(pivot.children):
        part.parent = inner
        part.location -= hand
    pivot.rotation_euler.z = 0
    pivot.location = goal
    inner.rotation_euler.z = math.radians(ROBOT_TURN)
    turn = bpy.data.objects.new("lean", None)
    bpy.context.collection.objects.link(turn)
    inner.parent, turn.parent = turn, pivot
    # Positive leans the feet to the right.
    turn.rotation_euler.y = -math.radians(lean)


def main():
    arguments = sys.argv[sys.argv.index("--") + 1:]
    out = pathlib.Path(arguments[0])
    for name in arguments[1:]:
        scene = new_scene()
        if name in PIECES:
            (width, height), build = PIECES[name]
            build(width, height)
            gather(scene)
            shoot(scene, (width, height), (0, height), out / f"{name}.png")
            continue
        kind = name.rstrip("0123456789")
        size, at, _, build = SPRITES[kind]
        number = int(name[len(kind):])
        build(number)
        pivot = gather(scene)
        if kind == "robot":
            pivot.rotation_euler.z = math.radians(ROBOT_TURN)
            if number in HANGS:
                hang(pivot, HANGS[number])
        shoot(scene, size, at, out / f"{name}.png")


if __name__ == "__main__":
    main()
