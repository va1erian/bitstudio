"""What one drives on, seen from above, for Blender's Python: pieces of 8 by 8 units that go on
in each other, the road, which lies on them and lets them be seen beside it, and plants that
are flat pictures."""

import math
import random

import bmesh

import solids
from kit import Model, look
from props import WHITE, YELLOW

PIECE = 8.0


def _around(at, far=5.4):
    """The same place in the pieces beside this one, as far as they are seen here."""
    for dx in (-PIECE, 0, PIECE):
        for dy in (-PIECE, 0, PIECE):
            x, y = at[0] + dx, at[1] + dy
            if abs(x) < far and abs(y) < far:
                yield x, y


def _blades(model, name, colors, count, long, wide, seed, places=None, lean=0.9):
    """Many blades of grass, which are each in a mesh with those of the same colour."""
    chance = random.Random(seed)
    meshes = [bmesh.new() for _ in colors]
    for i in range(count):
        at = places[i] if places else (chance.uniform(-4, 4), chance.uniform(-4, 4))
        turn, size = chance.uniform(0, math.tau), chance.uniform(0.6, 1.2) * long
        way, side = (math.cos(turn), math.sin(turn)), (-math.sin(turn) * wide, math.cos(turn) * wide)
        mesh = meshes[chance.randrange(len(colors))]
        for x, y in _around(at):
            points = ((x - side[0], y - side[1], 0), (x + side[0], y + side[1], 0),
                      (x + way[0] * size * lean, y + way[1] * size * lean, size * (1.2 - lean) + 0.05))
            mesh.faces.new([mesh.verts.new(point) for point in points])
    for i, (mesh, color) in enumerate(zip(meshes, colors)):
        model.add(solids.finish(mesh, look(f"{name}{i}", color, 0.9)))


def _under(model, color, name="ground"):
    model.box(look(name, color, 1.0, 0.7, 1.2, dark=0.6), (16, 16, 0.1), (0, 0, -0.06), bevel=0, only="fine")


GREENS = ((0.19, 0.42, 0.05), (0.25, 0.52, 0.06), (0.33, 0.62, 0.08), (0.44, 0.72, 0.11))


def grass():
    model = Model(64, sheet=True)
    _under(model, (0.05, 0.12, 0.02), "roots")
    _blades(model, "blade", GREENS, 5200, 0.55, 0.05, 1)
    model.lying(PIECE, PIECE)
    model.deep = 1.0
    return model


def soil():
    model = Model(64, sheet=True)
    _under(model, (0.16, 0.085, 0.04), "earth")
    chance = random.Random(2)
    for i in range(520):
        shade = chance.uniform(0.55, 1.25)
        size = chance.uniform(0.08, 0.32)
        for x, y in _around((chance.uniform(-4, 4), chance.uniform(-4, 4))):
            model.lump(look(f"clod{round(shade * 7)}", (0.20 * shade, 0.11 * shade, 0.055 * shade), 1.0), (size, size, size * 0.6),
                       (x, y, 0), detail=1, only="fine")
    model.lying(PIECE, PIECE)
    model.deep = 1.0
    return model


def flags():
    model = Model(64, sheet=True)
    _under(model, (0.20, 0.19, 0.15), "joints")
    chance = random.Random(3)
    plan = ((0, 0, 4, 4), (4, 0, 4, 2), (4, 2, 2, 2), (6, 2, 2, 4), (0, 4, 2, 4), (2, 4, 4, 2), (2, 6, 2, 2), (4, 6, 4, 2))
    for i, (x, y, wide, long) in enumerate(plan):
        shade = chance.uniform(0.85, 1.12)
        slab = look(f"slab{i}", (0.40 * shade, 0.34 * shade, 0.27 * shade), 0.9, 0.45, 1.3, dark=0.7)
        for dx in (-8, 0, 8):
            for dy in (-8, 0, 8):
                model.box(slab, (wide - 0.16, long - 0.16, 0.2), (x + wide / 2 - 4 + dx, y + long / 2 - 4 + dy, 0), bevel=0.05, only="fine")
    model.lying(PIECE, PIECE)
    return model


def gravel():
    model = Model(64, sheet=True)
    _under(model, (0.28, 0.27, 0.25), "bed")
    chance = random.Random(4)
    for i in range(900):
        shade, size = chance.uniform(0.6, 1.2), chance.uniform(0.08, 0.2)
        for x, y in _around((chance.uniform(-4, 4), chance.uniform(-4, 4)), 4.6):
            model.lump(look(f"pebble{round(shade * 7)}", (0.44 * shade, 0.42 * shade, 0.39 * shade), 0.9), (size, size, size * 0.5),
                       (x, y, 0), detail=1, only="fine")
    model.lying(PIECE, PIECE)
    model.deep = 1.0
    return model


def floor():
    """The boards in the barn, with straw on them."""
    model = Model(64, sheet=True)
    chance = random.Random(5)
    for i in range(-1, 9):
        shade = chance.uniform(0.8, 1.1) if 0 <= i < 8 else 1
        model.box(look(f"plank{round(shade * 9)}", (0.36 * shade, 0.23 * shade, 0.12 * shade), 0.9, 0.6, 2, (1, 7, 1)),
                  (0.94, 16, 0.2), (i - 3.5, 0, -0.1), bevel=0.03, only="fine")
    _blades(model, "straw", ((0.62, 0.42, 0.12), (0.75, 0.52, 0.17)), 170, 0.8, 0.035, 6)
    model.lying(PIECE, PIECE)
    model.deep = 1.0
    return model


def _side(y, seed, wide=4.0):
    """Where the road ends at `y`: uneven, and the same again after a piece."""
    chance = random.Random(seed)
    return wide + sum(chance.uniform(0.08, 0.24) * math.sin(math.tau * n * y / PIECE + chance.uniform(0, 6)) for n in (1, 2, 3, 5))


def _strip(model, material, left, right, high=0.0):
    """A ribbon along the road between two edges, `left` and `right` of `y`."""
    mesh = bmesh.new()
    steps = [i / 8 - 6 for i in range(97)]
    for a, b in zip(steps, steps[1:]):
        mesh.faces.new([mesh.verts.new(p) for p in ((left(a), a, high), (right(a), a, high), (right(b), b, high), (left(b), b, high))])
    model.add(solids.finish(mesh, material))


def track():
    """Where so many have driven that no grass grows: 9 wide, with grass in from its sides."""
    model = Model(64, sheet=True, clear=True)
    _strip(model, look("dust", (0.31, 0.18, 0.085), 1.0, 0.55, 1.0, (1, 4, 1), 0.72), lambda y: -_side(y, 1), lambda y: _side(y, 2))
    for x, seed in ((-2.0, 3), (1.5, 4)):
        rut = look("rut", (0.20, 0.11, 0.05), 1.0, 0.6, 2, (1, 5, 1), 0.7)
        _strip(model, rut, lambda y: x - 0.7 + 0.6 * (_side(y, seed) - 4), lambda y: x + 0.7 + 0.6 * (_side(y, seed) - 4), 0.01)
    chance = random.Random(9)
    for i in range(130):
        size = chance.uniform(0.05, 0.13)
        for x, y in _around((chance.uniform(-3.7, 3.7), chance.uniform(-4, 4))):
            if abs(x) < 3.9:
                model.lump(look("pebble-d", (0.42, 0.31, 0.20), 1.0), (size, size, size), (x, y, 0.02), detail=1, only="fine")
    edge = [(way * (_side(y, 1 if way < 0 else 2) + chance.uniform(-0.25, 0.3)), y)
            for way, y in ((chance.choice((-1, 1)), chance.uniform(-4, 4)) for _ in range(520))]
    _blades(model, "blade", GREENS, len(edge), 0.6, 0.06, 7, edge)
    model.lying(9, PIECE)
    model.deep = 1.0
    return model


def chalk():
    """Two lines of chalk along a road on stone."""
    model = Model(64, sheet=True, clear=True)
    white = look("chalk", (0.92, 0.90, 0.84), 1.0)
    chance = random.Random(3)
    for x in (-4.0, 4.0):
        for i in range(60):
            y = i * PIECE / 60 - 4
            model.box(white, (chance.uniform(0.3, 0.46), 0.15, 0.02), (x + chance.uniform(-0.04, 0.04), y + 0.07, 0), only="fine", bevel=0)
    model.lying(9, PIECE)
    return model


def checks():
    """The line where they start."""
    model = Model(32, wide=128, sheet=True)
    for i in range(12):
        for row in range(3):
            color, name = ((WHITE, "white"), ((0.02, 0.02, 0.02), "black"))[(i + row) % 2]
            model.box(look(name, color, 0.9), (0.75, 0.75, 0.05), ((i - 5.5) * 0.75, (row - 1) * 0.75, 0), bevel=0, only="fine")
    model.lying(9, 2.25)
    return model


def _standing(model, wide, high, deep=1.5):
    """The sheet of a plant that is seen from the south."""
    model.upright(wide, 0, high)
    model.deep = deep
    return model


def tuft():
    model = Model(32, wide=64, sheet=True, clear=True)
    chance = random.Random(4)
    for i in range(46):
        x, lean = chance.uniform(-1.3, 1.3), chance.uniform(-0.5, 0.5)
        high = chance.uniform(0.7, 1.75)
        color = chance.randrange(4)
        for part in range(3):
            model.box(look(f"blade{color}", GREENS[color], 0.9), (0.15 - part * 0.03, 0.05, high / 3 + 0.05),
                      (x + lean * high * (part + 0.5) ** 1.6 / 6, chance.uniform(-0.2, 0.2), (part + 0.5) * high / 3),
                      (0, math.degrees(lean) * (part + 0.5) / 2.2, 0), 0, only="fine")
    return _standing(model, 3.6, 1.8)


def daisies():
    model = Model(32, wide=64, sheet=True, clear=True)
    chance = random.Random(6)
    for i in range(7):
        x, high = (i - 3) * 0.55, chance.uniform(0.9, 1.8)
        model.rod(look("blade1", GREENS[1]), 0.05, 0.04, high, (x, 0, 0), sides=4, only="fine")
        for turn in range(0, 360, 45):
            a = math.radians(turn)
            model.lump(look("white", WHITE), (0.13, 0.05, 0.13), (x + 0.17 * math.cos(a), -0.1, high + 0.17 * math.sin(a)), detail=2, only="fine")
        model.lump(look("yellow", YELLOW), (0.12, 0.08, 0.12), (x, -0.16, high), detail=2, only="fine")
        model.lump(look("blade2", GREENS[2]), (0.3, 0.06, 0.1), (x + 0.15, 0, 0.25), detail=2, only="fine")
    return _standing(model, 4.2, 2.1)


def sunflower():
    model = Model(128, wide=64, sheet=True, clear=True)
    model.rod(look("blade1", GREENS[1]), 0.16, 0.12, 7.4, (0, 0, 0), sides=5, only="fine")
    for z, side in ((1.6, 1), (2.8, -1), (4.0, 1), (5.2, -1)):
        model.lump(look("blade2", GREENS[2]), (0.95, 0.06, 0.42), (side * 0.9, 0, z), detail=3, only="fine")
    for turn in range(0, 360, 20):
        a = math.radians(turn)
        model.box(look("yellow", YELLOW), (0.95, 0.05, 0.34), (1.15 * math.cos(a), -0.3, 7.6 + 1.15 * math.sin(a)), (0, -turn, 0), 0.02, only="fine")
    model.lump(look("seeds", (0.10, 0.04, 0.015), 1.0, 0.5, 9), (0.85, 0.2, 0.85), (0, -0.4, 7.6), only="fine")
    return _standing(model, 4.6, 9.2)


MODELS = {"grass": grass, "soil": soil, "flags": flags, "gravel": gravel, "floor": floor, "track": track,
          "chalk": chalk, "checks": checks, "tuft": tuft, "daisies": daisies, "sunflower": sunflower}
