"""Building blocks of the models, for Blender's Python. Lengths are in pixels of
`space.py`; in Blender y goes north."""

import math
import random

import bmesh
import bpy

# Pixels in a unit of Blender.
UNIT = 16


def material(name: str, color: tuple, rough: float = 0.6, metal: float = 0.0) -> bpy.types.Material:
    """The material of this name; `color` is linear light."""
    found = bpy.data.materials.get(name)
    if found:
        return found
    made = bpy.data.materials.new(name)
    made.use_nodes = True
    surface = made.node_tree.nodes["Principled BSDF"]
    surface.inputs["Base Color"].default_value = (*color, 1)
    surface.inputs["Roughness"].default_value = rough
    surface.inputs["Metallic"].default_value = metal
    return made


def finish(mesh: bmesh.types.BMesh, look, at=(0, 0, 0), turn=(0, 0, 0), bevel=0.0,
           smooth=False) -> bpy.types.Object:
    """Puts a mesh into the scene. `turn` is in degrees."""
    data = bpy.data.meshes.new("part")
    mesh.to_mesh(data)
    mesh.free()
    part = bpy.data.objects.new("part", data)
    bpy.context.collection.objects.link(part)
    part.location = [v / UNIT for v in at]
    part.rotation_euler = [math.radians(a) for a in turn]
    data.materials.append(look)
    for face in data.polygons:
        face.use_smooth = smooth
    if bevel:
        rounded = part.modifiers.new("bevel", "BEVEL")
        rounded.width, rounded.segments = bevel / UNIT, 3
    return part


def box(look, size, at, turn=(0, 0, 0), bevel=0.5, top=(1.0, 1.0), shift=0.0):
    """A box around `at`. `top` narrows its upper side, `shift` moves that along x."""
    mesh = bmesh.new()
    bmesh.ops.create_cube(mesh, size=1)
    for v in mesh.verts:
        high = v.co.z > 0
        v.co.x = v.co.x * size[0] * (top[0] if high else 1) + (shift if high else 0)
        v.co.y *= size[1] * (top[1] if high else 1)
        v.co.z *= size[2]
        v.co /= UNIT
    return finish(mesh, look, at, turn, bevel)


def cone(look, low, high, height, at, turn=(0, 0, 0), sides=24, bevel=0.0):
    """A cone or a cylinder that stands on `at` before it is turned."""
    mesh = bmesh.new()
    bmesh.ops.create_cone(mesh, cap_ends=True, segments=sides, radius1=low / UNIT,
                          radius2=high / UNIT, depth=height / UNIT)
    bmesh.ops.translate(mesh, verts=mesh.verts, vec=(0, 0, height / 2 / UNIT))
    part = finish(mesh, look, at, turn, bevel, smooth=sides > 12)
    if sides > 12:
        # The caps stay flat.
        for face in part.data.polygons:
            face.use_smooth = abs(face.normal.z) < 0.95
    return part


def wheel(look, radius, width, at, bevel=0.6):
    """A cylinder whose axis goes along y, in the middle of `at`."""
    return cone(look, radius, radius, width, (at[0], at[1] + width / 2, at[2]), (90, 0, 0),
                bevel=bevel)


def lump(look, radii, at, rough=0.0, seed=0, detail=3, smooth=True):
    """An ellipsoid; `rough` moves its corners in and out by that part."""
    mesh = bmesh.new()
    bmesh.ops.create_icosphere(mesh, subdivisions=detail, radius=1)
    chance = random.Random(seed)
    for v in mesh.verts:
        v.co *= 1 + chance.uniform(-rough, rough)
        v.co = [c * r / UNIT for c, r in zip(v.co, radii)]
    return finish(mesh, look, at, smooth=smooth)


def gable(look, length, width, rise, at, thick=2.0, courses=0, ribs=0):
    """Both sides of a roof whose ridge goes along x; `at` is below the ridge, at
    the height of the eaves. It has rows of shingles or ribs from the ridge down."""
    slope = math.degrees(math.atan2(rise, width / 2))
    side = math.hypot(rise, width / 2) + 1
    for way in (-1, 1):
        def on_side(size, x, down, above):
            """A box `down` from the middle of this side, and `above` it."""
            lean = math.radians(slope)
            y = width / 4 + down * math.cos(lean) + above * math.sin(lean)
            z = rise / 2 + thick / 2 - down * math.sin(lean) + above * math.cos(lean)
            return (look, size, (at[0] + x, at[1] + way * y, at[2] + z))

        lean = (-way * slope, 0, 0)
        box(*on_side((length, side, thick), 0, 0, 0), lean, bevel=0.4)
        for i in range(courses):
            tall = side / courses
            down = (i + 0.5) * tall - side / 2
            tilt = (-way * (slope - 9), 0, 0)
            box(*on_side((length + 0.6, tall + 0.6, 1.2), 0, down, thick / 2 + 0.5), tilt, bevel=0.2)
        for i in range(ribs):
            x = (i + 0.5) * length / ribs - length / 2
            box(*on_side((1.3, side, 1.6), x, 0, thick / 2 + 0.6), lean, bevel=0.3)


def wedge(look, length, width, rise, at):
    """What is below a gable: a prism along x that stands on `at`."""
    mesh = bmesh.new()
    x, y, z = length / 2 / UNIT, width / 2 / UNIT, rise / UNIT
    ends = [[mesh.verts.new(p) for p in ((s, -y, 0), (s, y, 0), (s, 0, z))] for s in (-x, x)]
    mesh.faces.new(ends[0][::-1])
    mesh.faces.new(ends[1])
    for i in range(3):
        j = (i + 1) % 3
        mesh.faces.new((ends[0][i], ends[0][j], ends[1][j], ends[1][i]))
    bmesh.ops.recalc_face_normals(mesh, faces=mesh.faces)
    return finish(mesh, look, at)
