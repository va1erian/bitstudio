"""Renders the pieces of the rally. Blender runs this: see `make.py`.

Arguments after `--`: the folder for the renders, then the names of those to make.
"""

import math
import pathlib
import sys

import bpy
import numpy as np
from mathutils import Vector

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import layout  # noqa: E402
import models  # noqa: E402
import stand  # noqa: E402
from solids import UNIT, material  # noqa: E402
from space import (CAR_AT, CAR_SIDE, CELL, DUST_FRAMES, DUST_SIDE, GROUNDS, HEADINGS, LIFT,  # noqa: E402
                   PAINTS, ROAD, SAMPLES, SCALE, SIGNS, SQUASH, SUN, TEXTURE, THINGS)

# A higher sun for the shadows of the cars, which have little room in their pictures.
CAR_SUN = (SUN[0] / 3, SUN[1] / 3, SUN[2])
# Where the dust is in its picture.
DUST_AT = (DUST_SIDE // 2, 11)


def new_scene() -> bpy.types.Scene:
    """An empty scene with the light of the rally."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.samples = 48
    scene.cycles.use_denoising = False
    scene.cycles.seed = 1
    scene.view_settings.view_transform = "Standard"
    scene.render.image_settings.color_mode = "RGBA"
    scene.world = bpy.data.worlds.new("sky")
    scene.world.use_nodes = True
    sky = scene.world.node_tree.nodes["Background"]
    sky.inputs["Color"].default_value = (0.62, 0.78, 1.0, 1)
    sky.inputs["Strength"].default_value = 0.55
    sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
    sun.data.energy, sun.data.angle, sun.data.color = 3.3, 0.03, (1.0, 0.93, 0.80)
    scene.collection.objects.link(sun)
    aim(SUN)
    return scene


def aim(towards):
    """Puts the sun in a direction."""
    sun = bpy.data.objects["sun"]
    sun.rotation_euler = Vector(towards).to_track_quat("Z", "Y").to_euler()


def shoot(scene, size, at, path, clear=True):
    """Renders `size` pixels, of which `at` shows the origin of the ground."""
    width, height = size
    data = bpy.data.cameras.new("camera")
    data.type, data.ortho_scale = "ORTHO", max(size) / UNIT
    data.clip_end = 200
    camera = bpy.data.objects.new("camera", data)
    # Going north is `SQUASH` up in the picture, and rising is `LIFT` up.
    right, up = Vector((1, 0, 0)), Vector((0, SQUASH, LIFT))
    back = right.cross(up)
    middle = right * (width / 2 - at[0]) + up * (at[1] - height / 2)
    camera.location = middle / UNIT + back * 60
    camera.rotation_euler = back.to_track_quat("Z", "Y").to_euler()
    scene.collection.objects.link(camera)
    scene.camera = camera
    scene.render.resolution_x, scene.render.resolution_y = width * SAMPLES, height * SAMPLES
    scene.render.film_transparent = clear
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)


def waves(x, y, seed, low, high):
    """Noise from -1 to 1 that repeats with the texture of the ground."""
    chance = np.random.default_rng(seed)
    total = np.zeros_like(x)
    for _ in range(26):
        kx, ky = chance.integers(-high, high + 1, 2)
        if low <= math.hypot(kx, ky) <= high:
            phase = chance.uniform(0, math.tau)
            total += np.sin(math.tau * (kx * x / TEXTURE + ky * y * SQUASH / TEXTURE) + phase)
    return total / np.abs(total).max()


# The road goes on straight after the edge of a piece, up to this far from its centre.
AHEAD = np.linspace(1.02, 1.7, 30)


def ground(kind: str):
    """A piece of the ground, with enough around it for the light."""
    xs = np.linspace(-0.6, 0.6, 440) * CELL
    x, y = np.meshgrid(xs, xs / SQUASH)
    rough = waves(x, y, 5, 3, 9)
    fine = waves(x, y, 6, 8, 16)
    line = np.array(layout.middle_line(kind)).reshape(-1, 2)
    away = np.full(x.shape, 99.0)
    if len(line):
        ends = [line[0] * k for k in AHEAD] + [line[-1] * k for k in AHEAD]
        for px, py in [*line, *ends]:
            away = np.minimum(away, np.hypot(x - px, y - py))
    edge = away - ROAD + 1.4 * rough
    grass = 1 / (1 + np.exp(-edge * 1.6))
    ruts = sum(np.exp(-((away - at) / 2.0) ** 2) for at in (5, 13.5, 21))
    height = grass * (2.0 + 0.7 * rough + 0.9 * fine) + (1 - grass) * (0.35 * fine - 0.8 * ruts)
    height += 1.3 * np.exp(-((edge - 1) / 2) ** 2)
    turf = np.array((0.095, 0.27, 0.035))[None, None] * (1 + 0.20 * rough + 0.16 * fine)[..., None]
    earth = np.array((0.52, 0.31, 0.13))[None, None] * (1 - 0.28 * ruts + 0.07 * fine)[..., None]
    if kind == "start":
        squares = (np.floor((x - layout.LINE_AT) / 4) + np.floor(y / 4)) % 2
        line = (np.abs(x - layout.LINE_AT) < layout.LINE_HALF)[..., None]
        earth = np.where(line, 0.04 + 0.8 * squares[..., None], earth)
    color = turf * grass[..., None] + earth * (1 - grass[..., None])
    lay_mesh(x, -y, height, color)


def lay_mesh(x, y, z, color):
    """A surface with a colour at each corner."""
    rows, columns = x.shape
    corners = np.stack((x, y, z), -1).reshape(-1, 3) / UNIT
    first = (np.arange(rows - 1)[:, None] * columns + np.arange(columns - 1)).ravel()
    faces = np.stack((first, first + columns, first + columns + 1, first + 1), -1)
    data = bpy.data.meshes.new("ground")
    data.from_pydata(corners.tolist(), [], faces.tolist())
    paint = data.color_attributes.new("paint", "FLOAT_COLOR", "POINT")
    paint.data.foreach_set("color", np.dstack((color, np.ones(x.shape))).astype(np.float32).ravel())
    for face in data.polygons:
        face.use_smooth = True
    look = material("ground", (1, 1, 1), 0.95)
    nodes = look.node_tree
    source = nodes.nodes.new("ShaderNodeVertexColor")
    source.layer_name = "paint"
    nodes.links.new(source.outputs["Color"], nodes.nodes["Principled BSDF"].inputs["Base Color"])
    data.materials.append(look)
    bpy.context.collection.objects.link(bpy.data.objects.new("ground", data))


def floor(color):
    """An even ground, which only passes light on until it is shown."""
    bpy.ops.mesh.primitive_plane_add(size=60)
    plane = bpy.context.object
    plane.data.materials.append(material("floor", color, 1.0))
    plane.visible_camera = False
    return plane


def thing(build, size, at, out, name, turn=0.0, sun=SUN):
    """Renders a model, and the shadow `sun` throws of it on a white ground."""
    scene = new_scene()
    build()
    parts = [part for part in scene.collection.objects if part.type == "MESH"]
    pivot = bpy.data.objects.new("pivot", None)
    scene.collection.objects.link(pivot)
    for part in parts:
        part.parent = pivot
    pivot.rotation_euler.z = math.radians(turn)
    pivot.scale = (SCALE,) * 3
    plane = floor((0.12, 0.25, 0.05))
    shoot(scene, size, at, out / f"{name}.png")
    plane.data.materials[0] = material("white", (0.5, 0.5, 0.5), 1.0)
    plane.visible_camera = True
    aim(sun)
    for part in parts:
        part.visible_camera = False
    shoot(scene, size, at, out / f"{name}-shadow.png", clear=False)


def main():
    arguments = sys.argv[sys.argv.index("--") + 1:]
    out, wanted = pathlib.Path(arguments[0]), arguments[1:]
    for name in wanted:
        if name in GROUNDS:
            scene = new_scene()
            ground(name)
            shoot(scene, (CELL, CELL), (CELL // 2, CELL // 2), out / f"{name}.png", clear=False)
        elif name in THINGS:
            size, at, _ = THINGS[name]
            thing(models.THINGS[name], size, at, out, name)
        elif name.startswith(PAINTS):
            paint = next(paint for paint in PAINTS if name.startswith(paint))
            # Headings go round as a clock does, from the east.
            turn = -360 / HEADINGS * int(name.removeprefix(paint))
            thing(lambda: models.car(paint), (CAR_SIDE, CAR_SIDE), CAR_AT, out, name, turn, CAR_SUN)
        elif name.startswith("dust"):
            age = int(name[4:]) / (DUST_FRAMES - 1)
            thing(lambda: models.dust(age), (DUST_SIDE, DUST_SIDE), DUST_AT, out, name)
        elif name.startswith("sign"):
            scene = new_scene()
            stand.sign(scene, name[4:], SIGNS[name[4:]], out / f"{name}.png")
        elif name == "title":
            stand.title(new_scene(), out / "title.png")
        else:
            raise SystemExit(f"nothing is called {name}")


if __name__ == "__main__":
    main()
