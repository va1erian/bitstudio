"""The models of Low Harbour, a city below the sea, for Blender's Python: the wall that keeps
the water out, and houses that were ships. See `yard.py`; what stands in the streets is in
`flotsam.py`.

Nothing here was made for its place. The roofs are boats that lie on their backs, with their
red bottoms up, and the house of the Harbourmaster is the stern of a galleon.
"""

import math
import random

import bpy

from keep import DEEP
from solids import UNIT, box, cone, lump, material
from space import LIFT, SQUASH


def timber(tone=1.0):
    return material(f"timber{tone:.2f}", tuple(c * tone for c in (0.36, 0.175, 0.075)), 0.8)


def tar(tone=1.0):
    """Planks below the paint, which are nearly black."""
    return material(f"tar{tone:.2f}", tuple(c * tone for c in (0.075, 0.030, 0.026)), 0.7)


def bottom(tone=1.0):
    """The red paint that keeps the worms out."""
    return material(f"bottom{tone:.2f}", tuple(c * tone for c in (0.46, 0.075, 0.045)), 0.7)


def sail(tone=1.0):
    return material(f"sail{tone:.2f}", tuple(c * tone for c in (0.92, 0.86, 0.68)), 0.9)


def brass():
    return material("ship_brass", (0.95, 0.56, 0.10), 0.35)


def lit():
    """A window with a lamp behind it."""
    return material("lit", (1.0, 0.62, 0.12), 0.3)


def warm():
    return material("warm", (0.95, 0.26, 0.05), 0.4)


def pitch():
    return material("pitch", (0.010, 0.008, 0.016), 0.9)


def wet(tone=1.0):
    """Stone that the sea has been at."""
    return material(f"wet{tone:.2f}", tuple(c * tone for c in (0.085, 0.245, 0.235)), 0.6)


def rust():
    return material("rust", (0.40, 0.10, 0.035), 0.8)


def rime(tone=1.0):
    return material(f"wall_rime{tone:.2f}", tuple(c * tone for c in (0.55, 0.86, 0.95)), 0.5)


# ---- Houses ----

def porthole(x, z, radius, front=0.0, look=None):
    """A round window in a ring of brass, with a cross in it."""
    cone(brass(), radius + 1.8, radius + 1.8, 2.4, (x, front + 1.0, z), (90, 0, 0), sides=24)
    cone(look or lit(), radius, radius, 2.4, (x, front + 0.2, z), (90, 0, 0), sides=24)
    for turn in (0, 90):
        box(brass(), (1.1, 1, 2 * radius), (x, front - 2.4, z), (0, turn, 0), bevel=0)


def keel_up(half, deep, rise, up, south):
    """A boat on its back: seven planks on each side, tarred at the eaves, a white line where
    the water was, and red above that; and a keel on the ridge."""
    rows = 14
    looks = (tar(1.5), tar(), sail(0.95), bottom(0.85), bottom(1.1), bottom(0.95), bottom(1.2))
    points = [(-math.cos(math.pi * i / rows) * deep / 2, rise * (1 - abs(math.cos(math.pi * i / rows)) ** 1.9)) for i in range(rows + 1)]
    for row, ((ya, za), (yb, zb)) in enumerate(zip(points, points[1:])):
        long, slant = math.hypot(yb - ya, zb - za), math.degrees(math.atan2(zb - za, yb - ya))
        look = looks[min(row, rows - 1 - row)]
        # Each plank lies a little over the one below.
        box(look, (2 * half, long + 1.0, 2.6), (0, south + deep / 2 + (ya + yb) / 2, up + (za + zb) / 2), (slant + (4 if row < rows / 2 else -4), 0, 0),
            bevel=0.5)
    box(timber(0.8), (2 * half + 6, 4.4, 7), (0, south + deep / 2, up + rise + 2), bevel=0.8)
    return points


# Half the width of a house, and the height of its walls.
HALF, WALLS = 48, 38


def hull_house():
    """A house seven cells wide, as large as those of Emberfall."""
    box(timber(0.8), (2 * HALF, 52, WALLS), (0, 28, WALLS / 2), bevel=0)
    for row in range(6):
        tone = (1.0, 1.25, 0.9, 1.15, 1.0, 1.3)[row]
        box(timber(tone), (2 * HALF, 3, 5.6), (0, 1.6, 6 + row * 6.0), bevel=0.5)
        for i in range(6):
            # Joints and nails, in the same place in each cell.
            box(tar(), (0.9, 3.4, 5.4), (i * 16 - 40 + (row % 2) * 8 - 4, 1.4, 6 + row * 6.0), bevel=0)
    box(wet(0.9), (2 * HALF + 3, 5, 6), (0, 1, 3), bevel=1.0)
    for x in (-HALF + 1, -16, 16, HALF - 1):
        box(timber(0.62), (5.4, 6, WALLS), (x, 0.6, WALLS / 2), bevel=0.8)
    for x in (-32, 32):
        porthole(x, 21, 7.4)
        box(timber(1.35), (20, 5, 2.4), (x, -1.0, 10.2), bevel=0.5)
    ship_door()
    box(sail(0.95), (2 * HALF + 6, 60, 3), (0, 28, WALLS + 0.6), bevel=0.6)
    points = keel_up(HALF + 2, 64, 45, WALLS + 2, -3)
    for x in (-HALF - 2, HALF + 2):
        # Stem and stern: thick timbers that follow the round of the boat.
        for (ya, za), (yb, zb) in zip(points, points[1:]):
            long, slant = math.hypot(yb - ya, zb - za), math.degrees(math.atan2(zb - za, yb - ya))
            box(timber(1.1), (5, long + 2.4, 4.6), (x, 29 + (ya + yb) / 2, WALLS + 3 + (za + zb) / 2), (slant, 0, 0), bevel=0.8)


def ship_door():
    """The door of a cabin, with a lamp over it and a step of stone."""
    for side in (-1, 1):
        box(timber(1.3), (3.6, 5, 28), (side * 9.4, -1, 14), bevel=0.8)
    box(timber(1.4), (24, 6, 4), (0, -1.4, 29), bevel=0.8)
    box(bottom(0.8), (15.4, 3, 26), (0, -0.8, 13.4), bevel=0.4)
    for x in (-3.8, 3.8):
        box(bottom(1.15), (5.6, 1.2, 9), (x, -2.4, 7.4), bevel=0.4)
    porthole(0, 19.4, 3.6, -2.2)
    lump(brass(), (1.4, 1.4, 1.4), (5.4, -3, 12), detail=2)
    box(wet(1.7), (24, 8, 2.6), (0, -3.8, 1.3), bevel=0.8)


def gallery(x, z, wide, high):
    """A tall window of a stern with small panes, lit from within, in a carved frame."""
    box(brass(), (wide + 3, 2, high + 3), (x, -1.0, z), bevel=0.5)
    columns, rows = max(1, round(wide / 5)), max(1, round(high / 6.4))
    for column in range(columns):
        for row in range(rows):
            look = warm() if row == 0 else lit()
            box(look, (wide / columns - 1, 1.4, high / rows - 1),
                (x + (column + 0.5) * wide / columns - wide / 2, -2.2, z + (row + 0.5) * high / rows - high / 2), bevel=0)


def stern_house():
    """The left half and the middle of the house of the Harbourmaster: five cells of a stern
    with two galleries, and the gate in the middle. `low.py` mirrors it."""
    half, high = 88, 96
    box(bottom(0.62), (2 * half, 8, high), (0, 4, high / 2), bevel=0)
    for z, tall, look in ((4, 8, wet(0.9)), (43, 5, timber(1.35)), (78, 5, timber(1.35)), (high - 1, 6, timber(1.45))):
        box(look, (2 * half + 6, 8, tall), (0, 0, z), bevel=1.0)
        box(brass(), (2 * half + 6.4, 8.6, 1.4), (0, 0, z + tall / 2 - 1), bevel=0.2)
    for i in range(12):
        x = i * 16 - half
        if abs(x) > 9:
            box(timber(1.1), (4.4, 7, high), (x, 0, high / 2), bevel=0.8)
            for z in (38, 73):
                lump(brass(), (2.6, 2.2, 3.2), (x, -4, z), detail=2)
    for i in range(11):
        x = i * 16 - half + 8
        if abs(x) > 12:
            gallery(x, 24, 8.4, 22)
        gallery(x, 60, 8.4, 18)
        box(sail(1.0), (8, 2, 5), (x, -1.4, 86.6), bevel=0.6)
    stern_gate()
    taffrail(half, high)


def stern_gate():
    """A gate two cells wide under a lantern."""
    for side in (-1, 1):
        box(timber(1.4), (4.6, 8, 36), (side * 14, -2, 18), bevel=0.9)
        lump(brass(), (3.4, 3, 3.4), (side * 14, -4, 37.4), detail=3)
    box(timber(1.4), (34, 8, 5), (0, -2, 35), bevel=0.9)
    box(pitch(), (24, 3, 33), (0, -1.6, 16.5), bevel=0)
    for side in (-1, 1):
        box(bottom(1.1), (6, 1.6, 31), (side * 9.4, -4.6, 15.5), bevel=0.3)
        box(brass(), (1, 2, 31), (side * 6.2, -4.8, 15.5), bevel=0)
    box(lit(), (9, 1, 22), (0, -3.6, 11), bevel=0)
    box(wet(1.7), (38, 9, 3), (0, -5, 1.5), bevel=0.8)


def taffrail(half, high):
    """What goes round the top: a rail that rises to the middle, with three lanterns."""
    for i in range(23):
        x = i * 8 - half
        rise = 10 * math.cos(x / half * math.pi / 2)
        box(timber(1.2), (9, 5, 6 + rise), (x, 0, high + 3 + rise / 2), bevel=0.8)
        box(brass(), (9.6, 6, 2), (x, 0, high + 7 + rise), bevel=0.4)
    for x in (-half + 8, 0, half - 8):
        rise = 10 * math.cos(x / half * math.pi / 2)
        up = high + 8 + rise
        cone(brass(), 2, 1.6, 6, (x, 0, up), sides=10)
        cone(lit(), 4.4, 6.0, 10, (x, 0, up + 5), sides=8)
        for turn in range(8):
            angle = math.tau * turn / 8
            cone(brass(), 0.6, 0.6, 10.4, (x + 5.2 * math.cos(angle), 5.2 * math.sin(angle), up + 5), sides=6)
        cone(brass(), 7.0, 1.0, 6, (x, 0, up + 15), sides=8)
        lump(brass(), (1.6, 1.6, 2), (x, 0, up + 21.6), detail=2)


# ---- Surfaces: they fill a picture whose middle is the origin ----

def sea_wall():
    """What keeps the sea out: five cells high and repeated after two, of stone, with the
    ribs of ships before it. Whatever leaked was mended with whatever was there."""
    box(wet(0.5), (240, 2, 160), (0, 8, 0), bevel=0)
    chance = random.Random(8)
    for row in range(14):
        z = row * 7.15 - 47
        for i in range(3):
            tone, seed = chance.uniform(0.75, 1.25), chance.randrange(99)
            for across in range(-3, 4):
                x = across * 32 + (i + (row % 2) * 0.5) * 32 / 3 - 12
                box(wet(round(tone, 1)), (10.0, 5, 6.5), (x, 4 + (seed % 3) * 0.5, z), bevel=1.0)
    for across in range(-3, 4):
        x = across * 32
        box(timber(0.75), (6.4, 8, 120), (x - 16, 0, 0), bevel=1.2)
        for z in (-38, -14, 10, 34):
            lump(rust(), (1.9, 1.6, 1.9), (x - 16, -4.4, z), detail=2)
        # A plate of copper, a hatch, and a plug.
        box(rust(), (12, 3, 11), (x + 3, 1.2, -20), (0, 4, 0), bevel=0.8)
        for side in (-1, 1):
            for up in (-1, 1):
                lump(brass(), (0.9, 0.9, 0.9), (x + 3 + side * 4.4, -0.8, -20 + up * 4), detail=1)
        porthole(x, 14, 5.0, 1.0, wet(1.7))
    for z, look in ((44, timber(1.2)), (-1, timber(0.95)), (-46, wet(1.4))):
        box(look, (240, 9, 6), (0, 0, z), bevel=1.0)
    # The floor of a picture is not far below its middle: so all of it comes nearer, and higher.
    for part in bpy.context.scene.collection.objects:
        if part.name.startswith("part"):
            part.location.z += HIGHER / UNIT
            part.location.y -= HIGHER * LIFT / SQUASH / UNIT


# How much a wall that is higher than its picture is deep is lifted, along the line of sight.
HIGHER = 24


def crown():
    """The top of the wall, on which one walks: long slabs that repeat after two cells."""
    box(wet(0.6), (240, 400, 1), (0, 0, -3), bevel=0)
    for row in range(-5, 5):
        for i in range(-5, 5):
            x = i * 32 + (row % 2) * 16
            box(wet(1.5 if row % 2 else 1.75), (31, 16 * DEEP - 1.2, 4), (x, (row + 0.5) * 16 * DEEP, -2), bevel=0.9)


def wet_cobbles():
    """The streets, which were the bottom of the sea: round stones with a gleam on them. They
    repeat after two cells."""
    box(wet(0.42), (240, 400, 1), (0, 0, -3), bevel=0)
    chance = random.Random(23)
    for row in range(6):
        for i in range(5):
            x, y = (i + 0.5 * (row % 2) + chance.uniform(-0.1, 0.1)) * 6.4, (row + 0.5) * 32 / 6 * DEEP
            tone, wide = chance.choice((0.8, 0.95, 1.1, 1.3)), chance.uniform(2.7, 3.2)
            for across in range(-2, 3):
                for down in range(-2, 3):
                    lump(wet(tone), (wide, 2.4 * DEEP, 1.6), (x + across * 32, y + down * 32 * DEEP, -1.6), detail=2)


def decking():
    """Streets of planks, which repeat after two cells."""
    box(tar(), (240, 400, 1), (0, 0, -3), bevel=0)
    chance = random.Random(3)
    for row in range(4):
        tone, joint = (1.0, 1.25, 0.9, 1.12)[row], chance.choice((3, 11, 21, 27))
        for down in range(-3, 3):
            y = (row + 0.5 + down * 4) * 8 * DEEP
            for across in range(-3, 4):
                box(timber(tone), (31.2, 8 * DEEP - 0.9, 4), (across * 32 + joint, y, -2), bevel=0.5)
                for end in (-14.4, 14.4):
                    lump(tar(), (0.8, 0.8, 0.5), (across * 32 + joint + end, y, 0.1), detail=1)


def swell():
    """The sea, from above, as it stands behind the wall. It repeats after two cells."""
    water = [material(f"swell{i}", color, 0.5) for i, color in enumerate(((0.012, 0.055, 0.16), (0.022, 0.12, 0.27), (0.06, 0.30, 0.42)))]
    box(water[0], (240, 400, 1), (0, 0, -3), bevel=0)
    for row, (shift, look) in enumerate(((0, 1), (18, 1), (9, 2), (25, 1))):
        for down in range(-3, 3):
            for across in range(-4, 5):
                y = (row + 0.5 + down * 4) * 8 * DEEP
                lump(water[look], (9, 2.6, 0.8), (across * 32 + shift, y, -2.4), detail=2)
                lump(water[look], (6, 2.0, 0.8), (across * 32 + shift + 11, y + 1.6, -2.4), detail=2)


def ladder_way():
    """The stairs down the wall: treads that were hatch covers, and repeat after 16."""
    for row in range(-8, 8):
        y, z = row * 5 * DEEP * 1.2, row * 3.75
        box(timber(1.3 if row % 2 else 1.05), (200, 5 * DEEP * 1.2, 3), (0, y, z), bevel=0.5)
        box(tar(1.2), (200, 1.2, 3.4), (0, y - 3 * DEEP - 0.2, z - 2.4), bevel=0)


THINGS = {make.__name__: make for make in (hull_house, stern_house)}
SURFACES = {make.__name__: make for make in (sea_wall, crown, wet_cobbles, decking, swell, ladder_way)}
