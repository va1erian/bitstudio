"""The studio in which the models of the examples are rendered, for Blender's Python.

There is one light and one kind of camera: without perspective, looking north and
down. Lengths are in pixels of the game. A step to the south is `squash` pixels
down, and a step up is `lift(squash)` pixels up.
"""

import math
import pathlib

import bpy
import numpy as np
from mathutils import Vector

from solids import UNIT, material


def lift(squash: float) -> float:
    """How far up in the picture a step up is, for a camera that sees a step to the
    south `squash` long."""
    return math.sqrt(1 - squash ** 2)


def new_scene(sun: tuple) -> bpy.types.Scene:
    """An empty scene with a sky, and a sun in the direction `sun`."""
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
    lamp = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
    lamp.data.energy, lamp.data.angle, lamp.data.color = 3.3, 0.03, (1.0, 0.93, 0.80)
    scene.collection.objects.link(lamp)
    aim(sun)
    return scene


def aim(towards: tuple) -> None:
    """Puts the sun in a direction."""
    lamp = bpy.data.objects["sun"]
    lamp.rotation_euler = Vector(towards).to_track_quat("Z", "Y").to_euler()


def shoot(scene, size: tuple, at: tuple, path: pathlib.Path, squash: float, samples: int,
          clear: bool = True) -> None:
    """Renders `size` pixels, of which `at` shows the origin of the ground, `samples`
    times as large. What is behind the models is see-through if it is to be `clear`."""
    width, height = size
    data = bpy.data.cameras.new("camera")
    data.type, data.ortho_scale = "ORTHO", max(size) / UNIT
    data.clip_end = 200
    camera = bpy.data.objects.new("camera", data)
    right, up = Vector((1, 0, 0)), Vector((0, squash, lift(squash)))
    back = right.cross(up)
    middle = right * (width / 2 - at[0]) + up * (at[1] - height / 2)
    camera.location = middle / UNIT + back * 60
    camera.rotation_euler = back.to_track_quat("Z", "Y").to_euler()
    scene.collection.objects.link(camera)
    scene.camera = camera
    scene.render.resolution_x, scene.render.resolution_y = width * samples, height * samples
    scene.render.film_transparent = clear
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)


def floor(color: tuple) -> bpy.types.Object:
    """An even ground, which only passes light on until it is shown."""
    bpy.ops.mesh.primitive_plane_add(size=60)
    plane = bpy.context.object
    plane.data.materials.append(material("floor", color, 1.0))
    plane.visible_camera = False
    return plane


def lay_mesh(x, y, z, color) -> None:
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
