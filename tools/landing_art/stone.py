"""Ground, rocks and what grows on them, for the levels and what is behind them. Unlike the
sprites these are rendered in their own colours. For Blender's Python; lengths are pixels of the
game.

A strip of ground repeats: its shape and its colours come from noise on a circle, whose
circumference is the length of the strip."""

import math
import random

import bmesh
import bpy
from mathutils import Vector, noise

import solids
from space import RISE
from solids import UNIT


def linear(shown: str) -> tuple:
    """Light from a colour as `#rrggbb`."""
    parts = [int(shown[i:i + 2], 16) / 255 for i in (1, 3, 5)]
    return tuple(p / 12.92 if p <= 0.04045 else ((p + 0.055) / 1.055) ** 2.4 for p in parts)


# How far away things begin to fade, where they are gone, and the colour they fade to.
HAZE = {"from": 0.0, "to": 0.0, "color": (0, 0, 0, 1)}


def haze(start: float, end: float, color: str) -> None:
    """From now on looks that are made fade with the distance."""
    HAZE.update({"from": start, "to": end, "color": (*linear(color), 1)})


def no_haze() -> None:
    """For the next picture, which knows nothing of the haze of the one before."""
    HAZE["to"] = 0.0


class Look:
    """A material that is put together from nodes."""

    def __init__(self, name: str, rough: float, metal: float):
        self.made = solids.material(name, (1, 1, 1), rough, metal)
        self.tree = self.made.node_tree
        self.surface = self.tree.nodes["Principled BSDF"]

    def node(self, kind: str, **values):
        made = self.tree.nodes.new(kind)
        for key, value in values.items():
            setattr(made, key, value)
        return made

    def join(self, start, end):
        self.tree.links.new(start, end)

    def math(self, operation: str, *given):
        made = self.node("ShaderNodeMath", operation=operation)
        for i, value in enumerate(given):
            if isinstance(value, (int, float)):
                made.inputs[i].default_value = value
            else:
                self.join(value, made.inputs[i])
        return made.outputs[0]

    def place(self, period: float):
        """Where a point is, in pixels: on a circle if things repeat after `period`."""
        split = self.node("ShaderNodeSeparateXYZ")
        self.join(self.node("ShaderNodeNewGeometry").outputs["Position"], split.inputs[0])
        x, y, z = (self.math("MULTIPLY", part, UNIT) for part in split.outputs)
        joined = self.node("ShaderNodeCombineXYZ")
        if period:
            radius = period / math.tau
            angle = self.math("DIVIDE", x, radius)
            self.join(self.math("MULTIPLY", self.math("COSINE", angle), radius), joined.inputs[0])
            self.join(self.math("MULTIPLY", self.math("SINE", angle), radius), joined.inputs[1])
        else:
            self.join(x, joined.inputs[0])
        self.join(z, joined.inputs[2])
        return joined.outputs[0], y

    def noise(self, place, size: float, detail=4.0, rough=0.55):
        vector, w = place
        made = self.node("ShaderNodeTexNoise", noise_dimensions="4D")
        self.join(vector, made.inputs["Vector"])
        self.join(w, made.inputs["W"])
        made.inputs["Scale"].default_value = 1 / size
        made.inputs["Detail"].default_value = detail
        made.inputs["Roughness"].default_value = rough
        return made.outputs[0]

    def cracks(self, place, size: float):
        """0 in the gaps between stones, and 1 on them."""
        vector, w = place
        made = self.node("ShaderNodeTexVoronoi", voronoi_dimensions="4D", feature="DISTANCE_TO_EDGE")
        self.join(vector, made.inputs["Vector"])
        self.join(w, made.inputs["W"])
        made.inputs["Scale"].default_value = 1 / size
        return self.math("MINIMUM", self.math("MULTIPLY", made.outputs[0], 6.0), 1.0)

    def shades(self, amount, colors: list[str], low=0.3, high=0.7):
        ramp = self.node("ShaderNodeValToRGB")
        while len(ramp.color_ramp.elements) < len(colors):
            ramp.color_ramp.elements.new(0.5)
        for i, color in enumerate(colors):
            part = ramp.color_ramp.elements[i]
            part.position = low + (high - low) * i / max(len(colors) - 1, 1)
            part.color = (*linear(color), 1)
        self.join(amount, ramp.inputs[0])
        return ramp.outputs[0]

    def bumps(self, height, strength: float, distance=1.0):
        bump = self.node("ShaderNodeBump")
        bump.inputs["Strength"].default_value = strength
        bump.inputs["Distance"].default_value = distance / UNIT
        self.join(height, bump.inputs["Height"])
        self.join(bump.outputs[0], self.surface.inputs["Normal"])

    def finish(self, color, glow=0.0):
        self.join(color, self.surface.inputs["Base Color"])
        if glow:
            self.join(color, self.surface.inputs["Emission Color"])
            self.surface.inputs["Emission Strength"].default_value = glow
        if HAZE["to"] > 0:
            self._fade()
        return self.made

    def _fade(self):
        _, y = self.place(0)
        part = self.math("DIVIDE", self.math("SUBTRACT", y, HAZE["from"]), HAZE["to"] - HAZE["from"])
        part = self.math("MINIMUM", self.math("MAXIMUM", part, 0.0), 1.0)
        far = self.node("ShaderNodeEmission")
        far.inputs["Color"].default_value = HAZE["color"]
        mix = self.node("ShaderNodeMixShader")
        self.join(part, mix.inputs[0])
        self.join(self.surface.outputs[0], mix.inputs[1])
        self.join(far.outputs[0], mix.inputs[2])
        self.join(mix.outputs[0], self.tree.nodes["Material Output"].inputs["Surface"])


def rough_look(name: str, colors: list[str], size=10.0, period=0.0, bump=0.6, cracks=0.0, rough=0.85,
               metal=0.0, low=0.3, high=0.7, glow=0.0, deep=0.35):
    """Noise between some colours, from the dark to the light. `cracks` is how large the stones
    are between which it is dark."""
    known = bpy.data.materials.get(name)
    if known:
        return known
    made = Look(name, rough, metal)
    place = made.place(period)
    # Large and soft, as there are too few colours for grains.
    amount = made.noise(place, size * 1.3, 1.5)
    fine = made.noise(place, size / 3, 1.0)
    height = made.math("ADD", amount, made.math("MULTIPLY", fine, 0.2))
    if cracks:
        gaps = made.cracks(place, cracks)
        amount = made.math("MULTIPLY", amount, made.math("ADD", made.math("MULTIPLY", gaps, 1 - deep), deep))
        height = made.math("ADD", made.math("MULTIPLY", height, 0.4), gaps)
    made.bumps(height, bump, size / 5)
    return made.finish(made.shades(amount, colors, low, high), glow)


def plain(name: str, color: str, rough=0.6, metal=0.0, glow=0.0, worn=0.0, period=0.0):
    """One colour; `worn` lets rust or dirt through."""
    known = bpy.data.materials.get(name)
    if known:
        return known
    if worn:
        dirt = "#%02x%02x%02x" % tuple(int(int(color[i:i + 2], 16) * f) for i, f in ((1, 0.55), (3, 0.42), (5, 0.36)))
        return rough_look(name, [dirt, color, color], 14, period, 0.25, rough=rough, metal=metal, low=0.34, high=0.34 + 0.2 * worn)
    made = Look(name, rough, metal)
    shade = made.node("ShaderNodeRGB")
    shade.outputs[0].default_value = (*linear(color), 1)
    return made.finish(shade.outputs[0], glow)


# ---- Shapes ----

def _wrapped(x, y, z, period, size, seed):
    """Fractal noise from about -1 to 1, which repeats along x."""
    if period:
        radius = period / math.tau
        turn = x / radius
        place = Vector((math.cos(turn) * radius, math.sin(turn) * radius, z + y * 0.83)) / size
    else:
        place = Vector((x, y, z)) / size
    return noise.fractal(place + Vector((seed * 17.3, seed * 7.1, seed * 3.7)), 0.9, 2.1, 4)


def bank(look, left, right, top, depth=44.0, height=90.0, rough=5.0, size=22.0, period=0.0, seed=0, rounded=5.0,
         rise=0.0, step=2.0):
    """Ground with a face towards us. `top` is where one walks, in the middle of its depth;
    `rise` is how much higher each pixel to the right is."""
    mesh = bmesh.new()
    corner = [(-depth / 2 + rounded * (1 - math.cos(a)), top - rounded * (1 - math.sin(a)))
              for a in (math.pi / 2 * (1 - i / 5) for i in range(6))]
    profile = [(depth / 2, top), *[(depth / 2 - depth * i / 10, top) for i in range(1, 9)], *corner]
    profile += [(-depth / 2, top - rounded - step * i) for i in range(1, int(height / step))]
    rows = []
    count = int((right - left) / step) + 1
    for y, z in profile:
        # The way up is hardly uneven, or feet would sink into it.
        deep = min(max((top - z) / 14, 0.0), 1.0)
        row = []
        for i in range(count):
            x = left + (right - left) * i / (count - 1)
            far = _wrapped(x, y, z, period, size, seed)
            out = far * rough * deep
            up = _wrapped(x, y, z, period, size * 0.6, seed + 5) * (0.8 + 1.6 * deep)
            row.append(mesh.verts.new(((x) / UNIT, (y - abs(out) * 0.6 - out) / UNIT, (z + up + rise * (x - left)) / UNIT)))
        rows.append(row)
    for a, b in zip(rows, rows[1:]):
        for i in range(count - 1):
            mesh.faces.new((a[i], b[i], b[i + 1], a[i + 1]))
    return solids.finish(mesh, look, smooth=True)


def rock(look, radii, at, seed=0, rough=0.35, detail=4, flat=False):
    """A stone."""
    radii = (radii,) * 3 if isinstance(radii, (int, float)) else radii
    mesh = bmesh.new()
    bmesh.ops.create_icosphere(mesh, subdivisions=detail, radius=1)
    for v in mesh.verts:
        shift = Vector((seed * 5.1, seed * 2.3, 0))
        swell = noise.fractal(v.co * 1.1 + shift, 0.8, 2.2, 4)
        edges = noise.cell(v.co * 1.7 + shift)
        v.co *= 1 + rough * (swell + 0.25 * edges)
        v.co = [c * r / UNIT for c, r in zip(v.co, radii)]
    return solids.finish(mesh, look, at, smooth=not flat)


def blades(look, left, right, at_z, y=-18.0, high=9.0, count=60, seed=0, lean=0.0, wide=1.3, period=0.0, depth=6.0):
    """Grass, or anything else that stands up in thin blades."""
    chance = random.Random(seed)
    mesh = bmesh.new()
    for _ in range(count):
        x, deep = chance.uniform(left, right), y + chance.uniform(-depth, depth)
        tall, bow = high * chance.uniform(0.5, 1.1), chance.uniform(-0.5, 0.5) * high + lean
        for shift in (-period, 0, period) if period else (0,):
            foot = [Vector((x + shift + s * wide, deep, at_z)) for s in (-0.5, 0.5)]
            middle = [Vector((x + shift + bow * 0.35 + s * wide * 0.8, deep - 0.6, at_z + tall * 0.6)) for s in (-0.5, 0.5)]
            tip = Vector((x + shift + bow, deep - 1.2, at_z + tall))
            corners = [mesh.verts.new(p / UNIT) for p in (*foot, *middle, tip)]
            mesh.faces.new((corners[0], corners[1], corners[3], corners[2]))
            mesh.faces.new((corners[2], corners[3], corners[4]))
    return solids.finish(mesh, look)


def tube(look, points, thick, thin=None, sides=10):
    """A bar along some places, such as a stem, a root or a pipe."""
    thin = thick if thin is None else thin
    curve = bpy.data.curves.new("tube", "CURVE")
    curve.dimensions, curve.bevel_depth, curve.bevel_resolution = "3D", 1 / UNIT, sides // 4
    curve.resolution_u = 6
    line = curve.splines.new("NURBS")
    line.points.add(len(points) - 1)
    line.use_endpoint_u, line.order_u = True, min(4, len(points))
    for i, (point, place) in enumerate(zip(line.points, points)):
        point.co = (*(p / UNIT for p in place), 1)
        point.radius = thick + (thin - thick) * i / max(len(points) - 1, 1)
    curve.use_fill_caps = True
    curve.materials.append(look)
    part = bpy.data.objects.new("tube", curve)
    bpy.context.collection.objects.link(part)
    return part
