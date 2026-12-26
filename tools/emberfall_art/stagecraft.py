"""What the scenes behind a fight, the camp and the title are built with, for Blender's
Python.

A scene is 256 pixels wide and goes round, because a Mega Drive shows 320. The camera is
low and has no perspective, or the sides would not meet. So what is far is built smaller.
Places in a scene are the column and the row of the picture where something touches the
ground.
"""

import math

import bpy
import numpy as np

from colors import COLORS
from inks import to_linear
from solids import UNIT, lump, material
from space import HORIZON, SCENE, SCENE_SQUASH
from studio import lay_mesh, lift

WIDTH, HEIGHT = SCENE
UP = lift(SCENE_SQUASH)
# The row from which on things have their full size.
NEAR = 152


def paint(name):
    """A colour of the game as light."""
    return to_linear(COLORS[name])


def ramp(value, names):
    """Light between the colours of a list, for values from 0 to 1."""
    lights = np.array([paint(name) for name in names.split()])
    at = np.clip(value, 0, 1) * (len(lights) - 1)
    return np.stack([np.interp(at, np.arange(len(lights)), lights[:, i]) for i in range(3)], -1)


def south(row):
    """How far before the horizon the ground of a row is."""
    return (row - HORIZON) / SCENE_SQUASH


def size_at(row):
    """How large things are that stand on a row."""
    return 0.34 + 0.66 * min(max((row - HORIZON) / (NEAR - HORIZON), 0), 1.15)


def rolling(x, y, seed, low, high):
    """Noise from -1 to 1 that goes round with the picture. It is wider than it is deep,
    and flatter towards the horizon."""
    chance = np.random.default_rng(seed)
    total = np.zeros_like(x)
    deep = np.sqrt(np.maximum(y - HORIZON, 0) + 6) * 26
    for _ in range(26):
        kx, ky = chance.integers(-high, high + 1, 2)
        if low <= math.hypot(kx, ky) <= high:
            total += np.sin(math.tau * (kx * x + ky * deep) / WIDTH + chance.uniform(0, math.tau))
    return total / np.abs(total).max()


def grid(top, bottom, fine=1.0):
    """The columns and rows of a fine mesh, with a rest at both sides."""
    return np.meshgrid(np.arange(-24, WIDTH + 25, fine), np.arange(top, bottom + fine, fine))


def ground(shape, top=HORIZON):
    """The ground up to a row; `shape(x, row)` gives its height and its colour."""
    x, row = grid(top, HEIGHT + 8)
    height, color = shape(x, row)
    lay_mesh(x, -south(row), height, color)


def glow():
    """Gives the last mesh its own light, so that it is seen as it is painted."""
    part = bpy.context.scene.collection.objects[-1]
    look = bpy.data.materials.new("glow")
    look.use_nodes = True
    nodes = look.node_tree
    source, shine = nodes.nodes.new("ShaderNodeVertexColor"), nodes.nodes.new("ShaderNodeEmission")
    source.layer_name = "paint"
    nodes.links.new(source.outputs["Color"], shine.inputs["Color"])
    nodes.links.new(shine.outputs[0], nodes.nodes["Material Output"].inputs["Surface"])
    part.data.materials[0] = look
    part.visible_shadow = part.visible_diffuse = part.visible_glossy = False


def sky(shape, bottom=HORIZON + 30, far=500):
    """What is behind everything; `shape(x, row)` gives its colour."""
    x, row = grid(-8, bottom)
    y = np.full(x.shape, float(far))
    # Upright, and as high as the camera sees it.
    lay_mesh(x, y, (HORIZON - row - y * SCENE_SQUASH) / UP, shape(x, row))
    glow()


class Stamp:
    """A model that stands in many places of a scene."""

    def __init__(self, build):
        before = set(bpy.data.objects)
        build()
        self.parts = [part for part in bpy.data.objects if part not in before and part.type == "MESH"]
        for part in self.parts:
            bpy.context.scene.collection.objects.unlink(part)

    def put(self, column, row, size=None, turn=0.0, up=0.0, shadow=True):
        """Puts it on a row, and again where it comes in at the other side."""
        size = size_at(row) if size is None else size
        for x in (column - WIDTH, column, column + WIDTH):
            if not -70 < x < WIDTH + 70:
                continue
            stand = bpy.data.objects.new("stand", None)
            bpy.context.collection.objects.link(stand)
            stand.location = (x / UNIT, -south(row) / UNIT, up / UNIT)
            stand.scale, stand.rotation_euler.z = (size,) * 3, math.radians(turn)
            for part in self.parts:
                copy = part.copy()
                bpy.context.collection.objects.link(copy)
                copy.parent, copy.visible_shadow = stand, shadow


def sprinkle(stamps, count, seed, top=HORIZON + 5, size=1.0, free=lambda column, row: True):
    """Puts models here and there where it is `free`, more of them far away, where they
    are small."""
    chance = np.random.default_rng(seed)
    for _ in range(count):
        row = top + (HEIGHT - 4 - top) * chance.random() ** 1.25
        stamp, column, turn = stamps[int(chance.integers(len(stamps)))], chance.uniform(0, WIDTH), chance.uniform(-50, 50)
        if free(column, row):
            stamp.put(column, row, size_at(row) * size, turn)


def bush(name, color, seed=0):
    """A low bush of three lumps."""
    look = material(name, color, 0.8)
    for i, (x, r) in enumerate(((-5, 5), (4.6, 5.4), (0, 6.6))):
        lump(look, (r, r * 0.8, r * 0.86), (x, 0, r * 0.5), 0.10, seed + i, 2)
