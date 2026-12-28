"""Renders the models of Hard Landing. Blender runs this: see `make.py`.

Arguments after `--`: the folder for the renders, then the names of those to make. Each gives
two pictures: the light on white clay, and which material is where.
"""

import math
import pathlib
import sys

import bpy
from mathutils import Vector

HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "clay")]

import casts  # noqa: E402
import stone  # noqa: E402
from kits import AIRS  # noqa: E402
from solids import UNIT  # noqa: E402
from space import BACK, RISE, SAMPLES, SUN  # noqa: E402


# From this width on a picture is made from fewer samples: it is far away, or takes minutes.
WIDE = 256
# How high over the ground the camera of the large pictures is.
EYES = 16


def new_scene() -> bpy.types.Scene:
    """An empty scene with a hard sun, a cold light from behind and a dim sky."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 24
    scene.cycles.use_denoising = False
    scene.cycles.seed = 1
    scene.cycles.max_bounces = 3
    scene.render.use_persistent_data = False
    scene.view_settings.view_transform = "Standard"
    scene.render.image_settings.color_mode = "RGBA"
    scene.render.film_transparent = True
    scene.world = bpy.data.worlds.new("sky")
    scene.world.use_nodes = True
    sky = scene.world.node_tree.nodes["Background"]
    sky.inputs["Color"].default_value = (1, 1, 1, 1)
    sky.inputs["Strength"].default_value = 0.16
    for name, way, energy in (("sun", SUN, 3.0), ("rim", (0.7, 0.55, 0.5), 1.4)):
        sun = bpy.data.objects.new(name, bpy.data.lights.new(name, "SUN"))
        sun.data.energy, sun.data.angle = energy, 0.05
        sun.rotation_euler = Vector(way).to_track_quat("Z", "Y").to_euler()
        scene.collection.objects.link(sun)
    return scene


def light_up(scene, air: str):
    """The sun and the sky of a stage, for what is shown in its own colours."""
    sun, energy, sky, strength, rim = AIRS[air]
    background = scene.world.node_tree.nodes["Background"]
    background.inputs["Color"].default_value = (*stone.linear(sky), 1)
    background.inputs["Strength"].default_value = strength
    bpy.data.lights["sun"].color = stone.linear(sun)
    bpy.data.lights["sun"].energy = energy
    bpy.data.lights["rim"].color = stone.linear(rim)
    scene.cycles.samples = 20


def aim_camera(scene, size, at, samples=SAMPLES, lens=0):
    """`at` is the pixel that shows the origin."""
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
    if lens:
        # It looks straight ahead, from as high as somebody's eyes, and sees more of the sky.
        data.type, data.angle = "PERSP", 2 * math.atan2(max(size) / 2, lens)
        data.shift_y = (at[1] - height / 2 - EYES) / max(size)
        camera.location = Vector((width / 2 - at[0], -lens, EYES)) / UNIT
        camera.rotation_euler = (math.radians(90), 0, 0)
    scene.collection.objects.link(camera)
    scene.camera = camera
    scene.render.resolution_x, scene.render.resolution_y = width * samples, height * samples


def turned(degrees):
    """Turns the whole scene towards us, and makes up for the camera, which sees upright
    things a little lower than they are."""
    pivot = bpy.data.objects.new("pivot", None)
    for part in bpy.context.scene.collection.objects:
        if part.type in ("MESH", "EMPTY", "CURVE") and part.parent is None:
            part.parent = pivot
    bpy.context.scene.collection.objects.link(pivot)
    pivot.scale = (1, 1, 1 / RISE)
    pivot.rotation_euler.z = math.radians(degrees)


def shoot(scene, path: pathlib.Path):
    """The light, then the numbers of the materials."""
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)
    for material in bpy.data.materials:
        nodes = material.node_tree.nodes
        if "number" in nodes:
            material.node_tree.links.new(nodes["number"].outputs[0], nodes["Material Output"].inputs["Surface"])
    scene.cycles.samples = 1
    scene.render.filter_size = 0.01
    scene.view_settings.view_transform = "Raw"
    scene.render.filepath = str(path.with_name(path.stem + "-looks.png"))
    bpy.ops.render.render(write_still=True)


def paint(scene, path: pathlib.Path):
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)


def main():
    arguments = sys.argv[sys.argv.index("--") + 1:]
    out = pathlib.Path(arguments[0])
    for name in arguments[1:]:
        cast, number = casts.find(name)
        scene = new_scene()
        cast.build(number)
        turned(cast.turn)
        aim_camera(scene, cast.size, cast.at, SAMPLES if cast.size[0] < WIDE else SAMPLES // 2, cast.lens)
        if cast.air:
            light_up(scene, cast.air)
            paint(scene, out / f"{name}.png")
        else:
            shoot(scene, out / f"{name}.png")


if __name__ == "__main__":
    main()
