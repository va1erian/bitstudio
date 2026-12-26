"""The name of the game as letters of metal in a fire, for Blender's Python."""

import bpy
import numpy as np

from beasts import flame
from rig import look, place, scaled
from solids import UNIT
from space import LOGO, LOGO_HIGH


# Letters are 36 high. Each is a list of closed lines; what lies in an even
# number of them is a hole.
STEM = [(0, 0), (11, 0), (11, 2), (9, 4), (9, 32), (11, 34), (11, 36), (0, 36), (0, 34), (2, 32), (2, 4), (0, 2)]
LETTERS = {
    "E": (22, [[(0, 0), (20, 0), (21, 9), (18, 9), (15, 4), (9, 4), (9, 16), (12, 16), (14, 13), (16, 13), (16, 23), (14, 23), (12, 20), (9, 20), (9, 32), (15, 32), (19, 26), (22, 26), (21, 36), (0, 36), (0, 34), (2, 32), (2, 4), (0, 2)]]),
    "M": (31, [[(0, 0), (9, 0), (15.5, 18), (22, 0), (31, 0), (31, 2), (29, 4), (29, 32), (31, 34), (31, 36), (20, 36), (20, 34), (22, 32), (22, 12), (16.5, 28), (14, 28), (7, 11), (7, 32), (9, 34), (9, 36), (0, 36), (0, 34), (3, 32), (3, 4), (0, 2)]]),
    "B": (22, [[(0, 0), (14, 0), (19, 3), (20, 9), (18, 14), (15, 17), (20, 20), (22, 26), (20, 33), (15, 36), (0, 36), (0, 34), (2, 32), (2, 4), (0, 2)], [(9, 4), (12, 5), (13, 9), (12, 14), (9, 15)], [(9, 19), (13, 20), (15, 26), (13, 31), (9, 32)]]),
    "R": (24, [[(0, 0), (14, 0), (20, 3), (21, 10), (19, 16), (15, 18), (21, 32), (24, 34), (24, 36), (15, 36), (9, 20), (9, 32), (11, 34), (11, 36), (0, 36), (0, 34), (2, 32), (2, 4), (0, 2)], [(9, 4), (12, 5), (14, 10), (12, 15), (9, 16)]]),
    "F": (21, [[(0, 0), (20, 0), (21, 9), (18, 9), (15, 4), (9, 4), (9, 16), (12, 16), (14, 13), (16, 13), (16, 23), (14, 23), (12, 20), (9, 20), (9, 32), (11, 34), (11, 36), (0, 36), (0, 34), (2, 32), (2, 4), (0, 2)]]),
    "A": (26, [[(10, 0), (16, 0), (24, 32), (26, 34), (26, 36), (15, 36), (15, 34), (17, 32), (16, 26), (8, 26), (7, 32), (9, 34), (9, 36), (0, 36), (0, 34), (2, 32)], [(12, 8), (15, 22), (9, 22)]]),
    "L": (20, [STEM[:4] + [(9, 32), (14, 32), (17, 26), (20, 26), (19, 36), (0, 36), (0, 34), (2, 32), (2, 4), (0, 2)]]),
}

SPACE = {"A": -2}


def letter(lines, left):
    """An upright letter with round edges, whose front is at the origin."""
    data = bpy.data.curves.new("letter", "CURVE")
    data.dimensions, data.fill_mode = "2D", "BOTH"
    data.extrude, data.bevel_depth, data.bevel_resolution = 2 / UNIT, 1.3 / UNIT, 2
    # The bevel would make the letter wider.
    data.offset = -1.0 / UNIT
    for line in lines:
        spline = data.splines.new("POLY")
        spline.points.add(len(line) - 1)
        spline.use_cyclic_u = True
        for point, (x, down) in zip(spline.points, line):
            point.co = (x / UNIT, (LOGO_HIGH - down) / UNIT, 0, 1)
    shape = bpy.data.objects.new("letter", data)
    bpy.context.collection.objects.link(shape)
    made = bpy.data.objects.new("letter", bpy.data.meshes.new_from_object(shape.evaluated_get(bpy.context.evaluated_depsgraph_get())))
    bpy.data.objects.remove(shape)
    made.data.materials.clear()
    made.data.materials.append(look("metal"))
    made.location, made.rotation_euler.x = [v / UNIT for v in place((left, 0, 0))], np.pi / 2
    bpy.context.collection.objects.link(made)


def flames():
    """Fire behind the letters, which stands above them. Each colour lies before the
    last, and is flattened later."""
    chance = np.random.default_rng(101)
    spots = [(x + chance.uniform(-3, 3), chance.uniform(40, 54), chance.uniform(6.0, 8.0), chance.uniform(-5, 5))
             for x in range(-100, 101, 11)]
    for layer, (name, size) in enumerate((("wrath", 1.0), ("blaze", 0.8), ("flare", 0.58), ("heart", 0.34))):
        for x, high, wide, lean in spots:
            flame(name, (x, layer * 20, 4), wide * size, high * (0.6 + 0.4 * size) - 4, lean)


def logo():
    """The whole name in front of its fire."""
    flames()
    scaled((1, 0.02, 1))
    widths = [LETTERS[each][0] + SPACE.get(each, 0) for each in "EMBERFALL"]
    left = (LOGO[0] - sum(widths) - 8) // 2 - LOGO[0] // 2
    for each, width in zip("EMBERFALL", widths):
        letter(LETTERS[each][1], left)
        left += width + 1
    for part in bpy.context.scene.collection.objects:
        if part.name.startswith("letter"):
            part.location.y -= 12 / UNIT
