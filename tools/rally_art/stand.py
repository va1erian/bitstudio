"""What is seen from in front rather than from above: the title and the signs of a race.
Blender runs this. Lengths are in units of Blender, unlike in `models.py`."""

import math

import bpy
import numpy as np
from mathutils import Vector

import models
from solids import material
from space import SAMPLES, TITLE

YELLOW, EDGE = (1.0, 0.50, 0.02), (0.55, 0.05, 0.01)


def shoot(scene, camera, size, path):
    """Renders `size` pixels, see-through where there is nothing."""
    scene.collection.objects.link(camera)
    scene.camera = camera
    scene.render.resolution_x, scene.render.resolution_y = (side * SAMPLES for side in size)
    scene.render.film_transparent = True
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)


def camera_at(place, towards):
    camera = bpy.data.objects.new("camera", bpy.data.cameras.new("camera"))
    camera.location = place
    camera.rotation_euler = (Vector(place) - Vector(towards)).to_track_quat("Z", "Y").to_euler()
    return camera


def words(text: str, size: float, bold: float, deep: float):
    """Letters around the origin that stand and look south."""
    data = bpy.data.curves.new("words", "FONT")
    data.body, data.size, data.align_x, data.align_y = text, size, "CENTER", "CENTER"
    data.offset, data.extrude = bold, deep
    data.bevel_depth, data.bevel_resolution = size * 0.025, 2
    data.materials.append(material("letters", YELLOW, 0.4))
    data.materials.append(material("edge", EDGE, 0.5))
    curve = bpy.data.objects.new("words", data)
    made = bpy.data.meshes.new_from_object(curve)
    for face in made.polygons:
        face.material_index = 0 if face.normal.z > 0.9 else 1
    letters = bpy.data.objects.new("words", made)
    letters.rotation_euler.x = math.pi / 2
    bpy.context.collection.objects.link(letters)
    return letters


def sign(scene, text, size, path):
    """A number or a word that fills its picture but for an outline."""
    letters = words(text, 1.0, 0.03, 0.12)
    letters.rotation_euler.x -= 0.18
    if text == "1":
        flag(letters)
    bpy.context.view_layer.update()
    corners = [letters.matrix_world @ Vector(corner) for corner in letters.bound_box]
    low = Vector(map(min, zip(*corners)))
    high = Vector(map(max, zip(*corners)))
    middle = (low + high) / 2
    camera = camera_at((middle.x, -10, middle.z), middle)
    camera.data.type = "ORTHO"
    # A picture's longer side is `ortho_scale`; the letters are 14 pixels high.
    camera.data.ortho_scale = (high.z - low.z) / (size[1] - 2) * max(size)
    shoot(scene, camera, size, path)


def flag(letters):
    """The 1 of Blender's font is only a bar."""
    bpy.ops.mesh.primitive_cube_add(size=1, location=(-0.17, 0.19, 0), rotation=(0, 0, 0.75))
    stroke = bpy.context.object
    stroke.scale = (0.32, 0.17, 0.26)
    stroke.data.materials.append(material("letters", YELLOW, 0.4))
    stroke.parent = letters


def hills(x, y):
    """The height of the land, which is even near the road and rises far away."""
    far = np.clip((y - 5) / 14, 0, 1)
    return far * (1.3 + 0.7 * np.sin(x * 0.42 + 1) + 0.4 * np.sin(x * 0.9 + y * 0.3))


def land():
    """Grass, and a road that comes round a bend towards the camera."""
    side = np.linspace(-1, 1, 500)
    x, y = np.meshgrid(side * 16, (side + 1) * 14 - 7)
    middle = 0.4 + 0.055 * (y + 2) ** 2 * np.where(y > -2, 1, 0.2)
    away = np.abs(x - middle) / np.sqrt(1 + (0.11 * (y + 2)) ** 2)
    rough = np.sin(x * 9 + np.sin(y * 7)) * np.sin(y * 11 + np.sin(x * 5))
    road = 1 / (1 + np.exp((away - 2.3 + 0.08 * rough) * 14))
    ruts = sum(np.exp(-((away - at) / 0.14) ** 2) for at in (0.35, 1.0, 1.65))
    z = hills(x, y) * (1 - road) - road * (0.08 + 0.05 * ruts)
    turf = np.array((0.095, 0.27, 0.035)) * (1 + 0.16 * rough)[..., None]
    earth = np.array((0.52, 0.31, 0.13)) * (1 - 0.28 * ruts + 0.05 * rough)[..., None]
    return x, y, z, turf * (1 - road[..., None]) + earth * road[..., None]


def place(build, at, turn=0.0, scale=1.0):
    """Puts a model on the land."""
    before = set(bpy.context.scene.objects)
    build()
    pivot = bpy.data.objects.new("pivot", None)
    bpy.context.collection.objects.link(pivot)
    for part in set(bpy.context.scene.objects) - before - {pivot}:
        part.parent = pivot
    pivot.location = (*at, float(hills(np.float64(at[0]), np.float64(at[1]))) - 0.03)
    pivot.rotation_euler.z = math.radians(turn)
    pivot.scale = (scale,) * 3


def title(scene, path):
    """Three cars on their way out of the picture, below the name of the game."""
    from render import lay_mesh
    from solids import UNIT

    x, y, z, color = land()
    lay_mesh(x * UNIT, y * UNIT, z * UNIT, color)
    place(lambda: models.car("red"), (0.0, -2.5), -112, 1.15)
    place(lambda: models.car("blue"), (1.75, -0.6), -106, 1.15)
    place(lambda: models.car("yellow"), (-0.62, 0.85), -100, 1.15)
    for at, turn, age in (((0.65, -1.55), 0, 0.3), ((2.2, 0.55), 40, 0.4), ((-0.3, 2.0), 80, 0.4)):
        place(lambda: models.dust(age), at, turn, 1.5)
    place(models.barn, (-5.4, 5.6), 24, 0.8)
    place(models.tower, (6.6, 4.6), 0, 0.6)
    for at in ((-8.4, 6), (-3.0, 8.5), (-7.6, 3.4), (8.8, 7.0), (4.6, 9.5), (-4.4, 1.3), (9.0, 3.0)):
        place(models.pine, at, at[0] * 50, 0.85)
    for at in ((-1.4, 10), (6.2, 10), (-9.5, 9)):
        place(models.oak, at, at[0] * 50, 0.8)
    place(models.hay, (-3.3, -0.9), 30, 0.9)
    place(models.rocks, (4.4, -0.8), 10, 0.7)
    camera = camera_at((0, -8.6, 2.8), (0, 0, 1.22))
    camera.data.lens = 40
    for text, at in (("CLAY", (0, 1.27, -7)), ("RALLY", (0, 0.35, -7))):
        letters = words(text, 1.15, 0.035, 0.22)
        letters.parent = camera
        letters.rotation_euler = (-0.12, 0, 0)
        letters.location = at
        letters.visible_shadow = False
    shoot(scene, camera, TITLE, path)
