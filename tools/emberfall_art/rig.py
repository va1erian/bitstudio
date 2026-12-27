"""A little person with a large head, for Blender's Python.

Places are (side, front, up): how far to their left as we see them from before, how
far before them, and how high. They look south until they are turned.
"""

import contextlib
import math

import bmesh
import bpy
from mathutils import Vector

from looks import LOOKS, STEP
from solids import UNIT, box, cone, finish, lump, material

# The middle of the head, and its half axes.
HEAD = (0, 0, 17.6)
SKULL = (7.4, 7.0, 7.0)


def look(name):
    """A material that is seen as its number in `LOOKS`; the light comes from
    another render of the same scene."""
    known = bpy.data.materials.get(name)
    if known:
        return known
    made = material(name, (1, 1, 1))
    nodes = made.node_tree
    glow = nodes.nodes.new("ShaderNodeEmission")
    number = (list(LOOKS).index(name) + 1) * STEP / 255
    glow.inputs["Color"].default_value = (number, number, number, 1)
    nodes.links.new(glow.outputs[0], nodes.nodes["Material Output"].inputs["Surface"])
    return made


def headed(made):
    """The same material on a head: `develop.py` tells it from the body by its green."""
    name = f"{made.name} on a head"
    known = bpy.data.materials.get(name)
    if known or made.name.endswith("on a head"):
        return known or made
    twin = made.copy()
    twin.name = name
    glow = next(node for node in twin.node_tree.nodes if node.type == "EMISSION")
    red, _, blue, alpha = glow.inputs["Color"].default_value
    glow.inputs["Color"].default_value = (red, 1, blue, alpha)
    return twin


def place(at):
    """A place of the rig in Blender's axes."""
    return (at[0], -at[1], at[2])


def ball(name, radii, at):
    """An ellipsoid; `radii` are to the side, to the front and up."""
    return lump(look(name), radii, place(at))


def block(name, size, at, turn=(0, 0, 0), bevel=0.4, top=(1.0, 1.0)):
    return box(look(name), size, place(at), turn, bevel, top)


def frustum(name, low, high, height, at, sides=24, flat=1.0):
    """An upright cone or cylinder on `at`; `flat` narrows it from front to back."""
    part = cone(look(name), low, high, height, place(at), sides=sides)
    part.scale.y = flat
    return part


def rod(name, start, end, thick, thin=None):
    """A round bar between two places."""
    a, b = Vector(place(start)), Vector(place(end))
    part = cone(look(name), thick, thick if thin is None else thin, (b - a).length, a)
    part.rotation_euler = (b - a).to_track_quat("Z", "Y").to_euler()
    return part


def web(name, corners, thick=0.7):
    """A thin skin between corners, which lie almost in one plane."""
    mesh = bmesh.new()
    mesh.faces.new([mesh.verts.new([v / UNIT for v in place(at)]) for at in corners])
    part = finish(mesh, look(name))
    part.modifiers.new("thick", "SOLIDIFY").thickness = thick / UNIT
    return part


def limb(name, start, end, thick):
    """A bar with round ends."""
    rod(name, start, end, thick)
    for at in (start, end):
        ball(name, (thick,) * 3, at)


@contextlib.contextmanager
def group(shift=(0, 0, 0), about=(0, 0, 0), turn=(0, 0, 0)):
    """Moves and turns, in degrees around `about`, everything made within."""
    before = set(bpy.data.objects)
    yield
    pivot = bpy.data.objects.new("group", None)
    bpy.context.collection.objects.link(pivot)
    middle = Vector(place(about)) / UNIT
    for part in set(bpy.data.objects) - before - {pivot}:
        if part.parent is None:
            part.location -= middle
            part.parent = pivot
    pivot.location = middle + Vector(place(shift)) / UNIT
    pivot.rotation_euler = [math.radians(angle) for angle in turn]


def scaled(size):
    """Stretches all there is; `size` has a part for each of Blender's axes."""
    whole = bpy.data.objects.new("whole", None)
    for part in bpy.context.scene.collection.objects:
        if part.parent is None and part.type in ("MESH", "EMPTY"):
            part.parent = whole
    bpy.context.collection.objects.link(whole)
    whole.scale = size


def face(open_eyes=True, cheeks=True):
    """Two large eyes. They are placed so that each fills two columns and three rows
    of pixels when it is seen from the front."""
    for side in (-1, 1):
        x = side * 3
        if open_eyes:
            ball("eye", (1.25, 0.9, 2.1), (x, 6.0, 16.7))
            ball("glint", (0.62, 0.4, 0.75), (x - 0.5, 6.5, 17.8))
        else:
            ball("eye", (1.5, 0.9, 0.7), (x, 6.6, 15.9))
        if cheeks:
            ball("blush", (1.1, 0.6, 0.75), (side * 4.9, 5.5, 14.0))


def skull():
    ball("skin", SKULL, HEAD)


# For each pose: how far the head is moved, where the hands and the feet are, with
# the one on our left first, and how far the body is lowered. Whoever takes a step has the head
# where it is when they stand, so that `develop.py` can take it over dot for dot.
POSES = {
    "stand": dict(hands=((-6.0, 1.0, 7.0), (6.0, 1.0, 7.0)), feet=((-2.5, 0.4, 0), (2.5, 0.4, 0))),
    "step": dict(hands=((-5.8, 3.6, 8.4), (5.8, -3.0, 7.4)), feet=((-2.5, -3.6, 1.6), (2.5, 3.8, 0))),
    "other": dict(hands=((-5.8, -3.0, 7.4), (5.8, 3.6, 8.4)), feet=((-2.5, 3.8, 0), (2.5, -3.6, 1.6))),
    "idle": dict(hands=((-5.6, 5.0, 8.6), (5.4, 2.6, 7.6)), feet=((-2.8, 2.6, 0), (2.8, -2.6, 0)), sink=0.8),
    "ready": dict(hands=((-6.4, -4.0, 12.0), (5.6, 4.0, 9.0)), feet=((-2.8, -3.6, 0), (2.8, 3.2, 0)), sink=1.2,
                  head=(0, -1.6, 0)),
    "strike": dict(hands=((-4.4, 8.0, 9.0), (5.4, -2.6, 8.0)), feet=((-2.8, 4.8, 0), (2.8, -4.4, 0.6)), sink=1.6,
                   head=(0, 2.0, 0)),
    "brawl": dict(hands=((-7.6, 6.4, 8.0), (7.4, 6.6, 14.0)), feet=((-3.0, 3.6, 0), (3.0, -3.8, 0)), sink=0.4),
    "cast": dict(hands=((-6.2, 4.6, 13.0), (6.2, 4.6, 12.0)), feet=((-2.8, 1.6, 0), (2.8, -1.6, 0))),
    "kneel": dict(hands=((-5.4, 5.4, 5.4), (5.0, 3.6, 4.0)), feet=((-2.8, 3.4, 0), (2.8, -4.6, 0)), sink=3.6,
                  head=(0, 2.0, -0.8)),
    "sit": dict(hands=((-4.6, 5.0, 6.2), (4.6, 5.0, 6.2)), feet=((-2.6, 7.4, 0), (2.6, 7.4, 0)), sink=3.2),
    "fallen": dict(hands=((-6.6, 0.6, 6.0), (6.6, 0.6, 6.0)), feet=((-2.8, 0.4, 0), (2.8, 0.4, 0))),
}


def pose_of(name):
    """A pose with everything that it does not say."""
    return {"sink": 0.0, "head": (0, 0, 0), **POSES[name]}


@contextlib.contextmanager
def head(pose):
    """Everything made within is a part of the head."""
    side, front, up = pose["head"]
    before = set(bpy.data.objects)
    with group((side, front, up - pose["sink"]), (0, 0, 11), pose.get("nod", (0, 0, 0))):
        yield
    for part in set(bpy.data.objects) - before:
        if part.type == "MESH":
            part.data.materials[0] = headed(part.data.materials[0])


def legs(pose, trousers, boots):
    """Two short legs and large boots."""
    low = pose["sink"]
    for side, foot in zip((-1, 1), pose["feet"]):
        x, front, up = foot
        limb(trousers, (side * 2.3, 0, 6.0 - low), (x, front - 0.4, up + 2.2), 1.9)
        ball(boots, (2.3, 3.2, 2.0), (x, front + 0.8, up + 1.6))


def arms(pose, sleeve, hand="skin", thick=1.8):
    """Two arms that end in round fists."""
    low = pose["sink"]
    for side, at in zip((-1, 1), pose["hands"]):
        shoulder = (side * 3.9, 0, 11.4 - low)
        limb(sleeve, shoulder, at, thick)
        ball(hand, (1.95, 1.95, 1.95), at)


def skirt(pose, name, hem, wide=6.2):
    """A robe or a dress down to the feet, with a hem."""
    low = pose["sink"]
    frustum(hem, wide + 0.2, wide, 1.8, (0, 0, 0.7), flat=0.9)
    frustum(name, wide, 3.3, 10.6 - low, (0, 0, 2.2), flat=0.9)
    ball(name, (4.3, 3.8, 3.0), (0, 0, 10.8 - low))


def chest(pose, name, wide=4.5):
    """The upper body of those who have legs."""
    low = pose["sink"]
    frustum(name, wide + 0.7, wide - 0.5, 6.6, (0, 0, 4.4 - low), flat=0.86)
    ball(name, (wide, 3.9, 2.8), (0, 0, 10.8 - low))
