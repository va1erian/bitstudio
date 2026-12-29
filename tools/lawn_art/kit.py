"""What the models of the garden are built with, for Blender's Python.

Each part is built twice: round and with fine edges for the picture, and with few corners
for the game. The first is then baked onto the second. Lengths are units of the game; as in
Blender, `z` goes up here and `y` away.
"""

import math
import random

import bmesh
import bpy
from mathutils import Vector
from mathutils.bvhtree import BVHTree

import skin
import solids

UNIT = solids.UNIT


def look(name: str, color: tuple, rough: float = 0.7, grain: float = 0.0, scale: float = 3.0,
         stretch: tuple = (1, 1, 1), dark: float = 0.45):
    """A material of this colour in linear light. `grain` mixes in so much of a `dark` one in
    spots of about 1 / `scale`, which `stretch` makes longer along an axis: wood, rust, dirt."""
    known = name in bpy.data.materials
    made = solids.material(name, color, rough)
    if known or not grain:
        return made
    nodes, links = made.node_tree.nodes, made.node_tree.links
    place = nodes.new("ShaderNodeNewGeometry")
    sized = nodes.new("ShaderNodeVectorMath")
    sized.operation = "MULTIPLY"
    sized.inputs[1].default_value = [scale / part for part in stretch]
    noise = nodes.new("ShaderNodeTexNoise")
    noise.inputs["Detail"].default_value = 3
    steep = nodes.new("ShaderNodeMapRange")
    steep.inputs["From Min"].default_value, steep.inputs["From Max"].default_value = 0.35, 0.68
    steep.inputs["To Max"].default_value = grain
    mixed = nodes.new("ShaderNodeMix")
    mixed.data_type = "RGBA"
    mixed.inputs["A"].default_value = (*color, 1)
    mixed.inputs["B"].default_value = (*(part * dark for part in color), 1)
    links.new(place.outputs["Position"], sized.inputs[0])
    links.new(sized.outputs["Vector"], noise.inputs["Vector"])
    links.new(noise.outputs["Fac"], steep.inputs["Value"])
    links.new(steep.outputs["Result"], mixed.inputs["Factor"])
    links.new(mixed.outputs["Result"], nodes["Principled BSDF"].inputs["Base Color"])
    return made


class Model:
    """Something that is built of parts. `side` is how large its picture is, `smooth` up to
    which angle light goes on over its edges."""

    def __init__(self, side: int = 64, smooth: int = 0, wide: int | None = None, joined: bool = False,
                 sheet: bool = False, clear: bool = False):
        self.size = (wide or side, side)
        self.smooth = smooth
        # Parts that become one skin, so that no face goes on inside of another.
        self.solids = [] if joined else None
        # One sheet whose picture reaches from edge to edge, so that others go on beside it.
        self.sheet = sheet
        # Whether one looks through where nothing is. Else that is a gap in the picture.
        self.clear = clear
        # How deep below the few faces the picture is looked for, and as far above them.
        self.deep = None
        # How many times brighter the picture gets.
        self.gain = 1.0
        self.fine = []
        self.few = bmesh.new()

    # ---- Parts ----

    def box(self, look, size, at, turn=(0, 0, 0), bevel=0.04, top=(1.0, 1.0), shift=0.0, only=None):
        """A box around `at`; see `solids.box`. `only` is "fine" for what is just painted
        on, and "few" for what the picture does not need."""
        if only != "few":
            self.fine.append(solids.box(look, _pixels(size), _pixels(at), turn, bevel * UNIT, top, shift * UNIT))
        if only != "fine":
            self._few(solids.box(look, _pixels(size), _pixels(at), turn, 0, top, shift * UNIT))

    def rod(self, look, low, high, long, at, turn=(0, 0, 0), sides=7, only=None, bevel=0.0):
        """A cylinder or a cone that stands on `at` before it is turned."""
        lengths = (low * UNIT, high * UNIT, long * UNIT)
        if only != "few":
            self.fine.append(solids.cone(look, *lengths, _pixels(at), turn, 32, bevel * UNIT))
        if only != "fine":
            # As wide as the round one in the middle of its sides, and not only at the corners.
            more = 1 / math.cos(math.pi / sides) ** 0.5
            made = solids.cone(look, lengths[0] * more, lengths[1] * more, lengths[2], _pixels(at), turn, sides)
            self._few(made)

    def wheel(self, look, radius, wide, at, sides=8, only=None, bevel=0.0):
        """A cylinder whose axis goes along x, around `at`."""
        self.rod(look, radius, radius, wide, (at[0] - wide / 2, at[1], at[2]), (0, 90, 0), sides, only, bevel)

    def lump(self, look, radii, at, rough=0.0, seed=0, few=1, detail=4, smooth=True, only=None):
        """An ellipsoid, uneven by `rough`. `few` is how round it is in the game."""
        if only != "few":
            self.fine.append(solids.lump(look, _pixels(radii), _pixels(at), rough, seed, detail, smooth))
        if only != "fine":
            self._few(solids.lump(look, _pixels([r * 1.04 for r in radii]), _pixels(at), 0, 0, few))

    def cloth(self, look, corners, both=True):
        """A thin sheet, given by its corners as seen from the south, and seen from both sides."""
        mesh = bmesh.new()
        mesh.faces.new([mesh.verts.new(corner) for corner in corners])
        self.fine.append(solids.finish(mesh.copy(), look, smooth=False))
        for part in self.fine[-1:]:
            part.modifiers.new("thick", "SOLIDIFY").thickness = 0.02
        points = [self.few.verts.new(corner) for corner in corners]
        self.few.faces.new(points)
        if both:
            # Its own corners, or the two would become one face.
            self.few.faces.new([self.few.verts.new((x, y + 0.02, z)) for x, y, z in reversed(corners)])
        mesh.free()

    def quad(self, *corners) -> None:
        """A face for the game alone, by its corners, counter-clockwise from where it is seen."""
        self.few.faces.new([self.few.verts.new(corner) for corner in corners])

    def lying(self, wide, long) -> None:
        """The sheet of a piece of ground."""
        x, y = wide / 2, long / 2
        self.quad((-x, -y, 0), (x, -y, 0), (x, y, 0), (-x, y, 0))

    def upright(self, wide, low, high) -> None:
        """The sheet of a wall that is seen from the south."""
        x = wide / 2
        self.quad((-x, 0, low), (x, 0, low), (x, 0, high), (-x, 0, high))

    def add(self, part) -> None:
        """Adds an object of Blender to the picture alone."""
        self.fine.append(part)

    def leaves(self, look, count, spread, size, at, seed=0, up=0.3):
        """Many small leaves around `at`, for the picture alone."""
        chance = random.Random(seed)
        mesh = bmesh.new()
        for _ in range(count):
            way = Vector([chance.gauss(0, 1) for _ in range(3)]).normalized()
            middle = Vector([way[n] * spread[n] * chance.uniform(0.86, 1.06) + at[n] for n in range(3)])
            across = way.cross(Vector([chance.gauss(0, 1) for _ in range(3)])).normalized() * size * chance.uniform(0.6, 1)
            along = (way.cross(across).normalized() + way * up) * size * chance.uniform(0.8, 1.4)
            mesh.faces.new([mesh.verts.new(p) for p in (middle - along, middle + across * 0.5, middle + along, middle - across * 0.5)])
        self.fine.append(solids.finish(mesh, look))

    def _few(self, part) -> None:
        """Moves the faces of a part into the model for the game."""
        if self.solids is not None:
            self.solids.append(part)
            return
        bpy.context.view_layer.update()
        part.data.transform(part.matrix_world)
        self.few.from_mesh(part.data)
        bpy.data.objects.remove(part)

    # ---- What is left for the game ----

    def drop_solids(self) -> None:
        """Leaves only the picture, for a model with other faces."""
        for part in self.solids:
            bpy.data.objects.remove(part)
        self.solids = []

    def join(self) -> None:
        """Makes one skin of all solid parts."""
        if not self.solids:
            return
        self.few, _ = skin.union(self.solids)
        for part in self.solids:
            bpy.data.objects.remove(part)
        skin.thin(self.few, 0.03)

    def drop_hidden(self, ground: bool = True) -> None:
        """Takes away the faces that nobody can see from outside."""
        self.few.normal_update()
        tree = BVHTree.FromBMesh(self.few)
        hidden = [face for face in self.few.faces if not _is_seen(face, tree, ground)]
        bmesh.ops.delete(self.few, geom=hidden, context="FACES")


def _pixels(lengths) -> tuple:
    return tuple(length * UNIT for length in lengths)


def _is_seen(face, tree, ground: bool) -> bool:
    middle = face.calc_center_median()
    for corner in [middle, *(vert.co.lerp(middle, 0.12) for vert in face.verts)]:
        start = corner + face.normal * 0.004
        for way in WAYS:
            if way @ face.normal < 0.05 or ground and (start.z < 0.01 or way.z < 0):
                continue
            if tree.ray_cast(start, way)[0] is None:
                return True
    return False


def _ways(count: int = 90) -> list:
    """Directions that are spread evenly over a ball."""
    found = []
    for i in range(count):
        z = 1 - (2 * i + 1) / count
        around, turn = math.sqrt(1 - z * z), i * math.pi * (3 - math.sqrt(5))
        found.append(Vector((around * math.cos(turn), around * math.sin(turn), z)))
    return found


WAYS = _ways()
