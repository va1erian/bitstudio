"""What all models of Hard Landing are made of, for Blender's Python.

Lengths are pixels of the game: x goes to the right, y away from us and z up. Whatever is
alive or on wheels looks to the right."""

import contextlib
import math

import bpy
from mathutils import Vector

import solids
from colors import LOOKS, STEP, ramp
from solids import UNIT


# Whether looks have their own colours: people in the large pictures between the stages do.
PAINT = {"on": False}


def look(name: str):
    """White clay with the shine of a look. `render.py` swaps its light for its number."""
    known = bpy.data.materials.get(name)
    if known:
        return known
    _, _, rough, metal = LOOKS[name]
    made = solids.material(name, (0.85, 0.85, 0.85), rough, metal * 0.5)
    shades = [(0.30,) * 3, (0.86,) * 3]
    if PAINT["on"]:
        colors = ramp(name)
        shades = [tuple((part / 255) ** 2.2 * dim for part in colors[i]) for i, dim in ((-3, 0.6), (-2, 1.0))]
    _soil(made, *shades)
    glow = made.node_tree.nodes.new("ShaderNodeEmission")
    glow.name = "number"
    number = (list(LOOKS).index(name) + 1) * STEP / 255
    glow.inputs["Color"].default_value = (number, number, number, 1)
    return made


def _soil(material, low, high) -> None:
    """Dirt, dents and scratches: nobody here has been clean for weeks."""
    nodes, links = material.node_tree.nodes, material.node_tree.links
    surface = nodes["Principled BSDF"]
    place = nodes.new("ShaderNodeTexCoord").outputs["Object"]
    dirt = nodes.new("ShaderNodeTexNoise")
    dirt.inputs["Scale"].default_value, dirt.inputs["Detail"].default_value = 5.5, 5
    links.new(place, dirt.inputs["Vector"])
    mixed = nodes.new("ShaderNodeValToRGB")
    for part, at, light in zip(mixed.color_ramp.elements, (0.36, 0.60), (low, high)):
        part.position, part.color = at, (*light, 1)
    links.new(dirt.outputs[0], mixed.inputs[0])
    links.new(mixed.outputs[0], surface.inputs["Base Color"])
    bump = nodes.new("ShaderNodeBump")
    bump.inputs["Strength"].default_value, bump.inputs["Distance"].default_value = 0.5, 0.05
    links.new(dirt.outputs[0], bump.inputs["Height"])
    links.new(bump.outputs[0], surface.inputs["Normal"])


def ball(name, radii, at, rough=0.0, seed=0):
    radii = (radii,) * 3 if isinstance(radii, (int, float)) else radii
    return solids.lump(look(name), radii, at, rough, seed)


def block(name, size, at, turn=(0, 0, 0), bevel=0.6, top=(1.0, 1.0), shift=0.0):
    return solids.box(look(name), size, at, turn, bevel, top, shift)


def rod(name, start, end, thick, thin=None, sides=20):
    """A round bar between two places."""
    a, b = Vector(start), Vector(end)
    part = solids.cone(look(name), thick, thick if thin is None else thin, max((b - a).length, 0.01), a, sides=sides)
    part.rotation_euler = (b - a).to_track_quat("Z", "Y").to_euler()
    return part


def limb(name, start, end, thick, thin=None):
    """A bar with round ends, thicker in the middle of a muscle than a pipe would be."""
    thin = thick if thin is None else thin
    rod(name, start, end, thick, thin)
    ball(name, thick, start)
    ball(name, thin, end)


def beam(name, start, end, wide, high, bevel=0.6):
    """A box between two places, `wide` across the picture's depth and `high` along it."""
    a, b = Vector(start), Vector(end)
    way = b - a
    part = solids.box(look(name), (way.length, wide, high), (a + b) / 2, bevel=bevel)
    part.rotation_euler = (0, -math.atan2(way.z, math.hypot(way.x, way.y)), math.atan2(way.y, way.x))
    return part


def swung(start, length, degrees, side=None):
    """The other end of a limb: 0 hangs down, and more swings it forwards."""
    angle = math.radians(degrees)
    y = start[1] if side is None else side
    return start[0] + length * math.sin(angle), y, start[2] - length * math.cos(angle)


def bent(start, end, upper, lower, way=1):
    """The joint between two halves of a limb from `start` to `end`, seen from the side.
    `way` is 1 for a knee, which bends forwards, and -1 for an elbow."""
    a, b = Vector(start), Vector(end)
    line = b - a
    length = min(max(line.length, 0.1), (upper + lower) * 0.999)
    along = (upper ** 2 - lower ** 2 + length ** 2) / (2 * length)
    out = math.sqrt(max(upper ** 2 - along ** 2, 0))
    unit = line.normalized()
    across = Vector((-unit.z, 0, unit.x))
    if across.length < 1e-3:
        across = Vector((1, 0, 0))
    across.normalize()
    return tuple(a + unit * along + across * out * way)


@contextlib.contextmanager
def group(shift=(0, 0, 0), about=(0, 0, 0), turn=(0, 0, 0), size=1.0):
    """Moves, turns (in degrees around `about`) and enlarges everything made within."""
    before = set(bpy.data.objects)
    yield
    pivot = bpy.data.objects.new("group", None)
    bpy.context.collection.objects.link(pivot)
    middle = Vector(about) / UNIT
    for part in set(bpy.data.objects) - before - {pivot}:
        if part.parent is None and part.type in ("MESH", "EMPTY", "CURVE"):
            part.location -= middle
            part.parent = pivot
    pivot.location = middle + Vector(shift) / UNIT
    pivot.rotation_euler = [math.radians(angle) for angle in turn]
    pivot.scale = (size,) * 3
