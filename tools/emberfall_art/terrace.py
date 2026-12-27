"""What stands in the streets of Brightholm and on the road to it, for Blender's Python, and
the terraces themselves: see `panes.py`."""

import math

from keep import DEEP
from panes import arched, coral, gilt, glass, marble, shade
from solids import box, cone, lump, material


def leaves(tone):
    return material(f"clipped{tone}", ((0.05, 0.20, 0.06), (0.14, 0.40, 0.06), (0.34, 0.58, 0.08))[tone], 0.8)


def night():
    return material("night", (0.030, 0.020, 0.060), 0.8)


def deep(odd):
    """The glass of a floor over which the light goes: nearly black, so that a ray is seen."""
    return material(f"deep{odd % 2}", ((0.010, 0.036, 0.085), (0.018, 0.085, 0.150))[odd % 2], 0.5)


# ---- Surfaces: they fill a picture whose middle is the origin ----

def flagstones():
    """White slabs with a small stone of glass where four of them meet; it repeats after 32."""
    box(marble(0.55), (240, 400, 1), (0, 0, -3), bevel=0)
    for row in range(-4, 4):
        for column in range(-4, 4):
            tone = 0.80 if (row + column) % 2 else 0.60
            box(marble(tone), (15.3, 16 * DEEP - 1.1, 4), (column * 16 + 8, (row + 0.5) * 16 * DEEP, -2), bevel=0.8)
            if (row + column) % 2 == 0:
                for look, size, up in ((gilt(), 3.4, -0.2), (glass(3), 2.2, 0.2)):
                    part = cone(look, size, size, 0.8, (column * 16, row * 16 * DEEP, up), sides=4)
                    part.scale.y = DEEP


def terrace_wall():
    """What holds a terrace up: 48 high and repeated after 32, with an arch of deep glass in
    each, under a rim of white stone and gold."""
    box(marble(0.80), (200, 2, 80), (0, 6, 0), bevel=0)
    for i in range(-3, 4):
        x = i * 32
        box(marble(1.05), (6, 6, 60), (x - 16, 2, 0), bevel=1.0)
        box(shade(), (22, 3, 40), (x, 4, -8), bevel=0)
        arched(x, -10, 18, 26, 3.4)
        for z in (-26, 10):
            box(gilt(), (7.4, 7, 2), (x - 16, 1.6, z), bevel=0.4)
    box(marble(0.7), (200, 9, 7), (0, 1, -27), bevel=1.0)
    box(marble(1.2), (200, 9, 5), (0, 1, 20), bevel=0.8)
    box(gilt(), (200, 9.6, 1.6), (0, 0.8, 16.6), bevel=0.2)
    for i in range(-12, 12):
        box(marble(1.35), (7.4, 11, 7), (i * 8 + 4, 0, 26), bevel=0.8)


def glass_steps():
    """Six broad steps of glass and stone, each 8 high in the picture, which repeat after 16."""
    # A step goes back as far as it goes up, seen from here.
    for row in range(-5, 5):
        y, z = row * 5 * DEEP * 0.6 * 2, row * 3.75
        box(marble(1.05 if row % 2 else 0.85), (200, 5 * DEEP * 1.2, 3), (0, y, z), bevel=0.6)
        box(glass(2), (200, 1.2, 3.4), (0, y - 3 * DEEP - 0.2, z - 2.4), bevel=0)
        box(gilt(), (200, 1.4, 0.9), (0, y - 3 * DEEP - 0.3, z + 1.0), bevel=0)


def glass_way():
    """The floor of a bridge of glass, which repeats after 16 by 16 and lets the depth be seen."""
    box(glass(0), (240, 400, 1), (0, 0, -6), bevel=0)
    for row in range(-4, 5):
        for column in range(-4, 4):
            y = (row + 0.5) * 16 * DEEP
            box(glass(3 if (row + column) % 2 else 2), (14.6, 16 * DEEP - 1.6, 2), (column * 16 + 8, y, 0), bevel=0.5)
            box(glass(4), (7, 1.8, 0.6), (column * 16 + 6, y + 3 * DEEP, 1.1), (0, 0, 32), bevel=0)
    for column in range(-4, 5):
        box(gilt(), (1.2, 400, 2.4), (column * 16, 0, 0), bevel=0)


def mosaic():
    """The floor of the house of the lamp: dark glass between lines of bronze, on which a ray
    of light is seen well. It repeats after 32."""
    box(material("bronze", (0.30, 0.17, 0.12)), (240, 400, 1), (0, 0, -3), bevel=0)
    for row in range(-4, 4):
        for column in range(-4, 4):
            x, y = column * 16 + 8, (row + 0.5) * 16 * DEEP
            box(deep(row + column), (14.8, 16 * DEEP - 1.6, 4), (x, y, -2), bevel=0.4)
            if (row + column) % 2 == 0:
                box(deep(1), (5, 5 * DEEP, 0.6), (x, y, 0.2), bevel=0)


# ---- In the streets ----

def glass_rail():
    """Three cells of a railing: a post of stone in each, and glass between them."""
    for i in range(3):
        x = i * 16 - 16
        box(marble(1.2), (4.6, 4.6, 17), (x, 2.4, 8.5), bevel=0.8)
        lump(gilt(), (2.4, 2.4, 2.4), (x, 2.4, 18.6), detail=3)
    for x in (-8, 8):
        box(glass(2), (11.6, 1.2, 9), (x, 2.4, 8), bevel=0)
        box(glass(4), (2, 1, 9), (x - 1.6, 1.6, 8), (0, 24, 0), bevel=0)
    box(marble(1.3), (36, 4, 2.6), (0, 2.4, 14), bevel=0.5)
    box(marble(1.0), (36, 5, 3), (0, 2.4, 1.5), bevel=0.5)


def newel():
    """The post at the side of the steps, with a globe of glass, three cells high."""
    box(marble(1.1), (6, 6, 52), (0, 3, 26), bevel=0.8)
    for z in (4, 44):
        box(gilt(), (7.4, 7.4, 2.4), (0, 3, z), bevel=0.4)
    box(marble(1.35), (8.4, 8.4, 3.4), (0, 3, 53), bevel=0.6)
    lump(glass(3), (4.4, 4.4, 4.4), (0, 3, 59.5))
    lump(glass(4), (1.8, 1, 2), (-1.4, -1, 61), detail=2)


def oculus():
    """A round window in a wall, through which the light of the next mirror comes."""
    cone(gilt(), 8.4, 8.4, 3, (0, 1, 9), (90, 0, 0), sides=32)
    cone(material("shine", (1.0, 0.92, 0.66), 0.2), 6.2, 6.2, 3, (0, -0.4, 9), (90, 0, 0), sides=32)
    for turn in range(4):
        box(gilt(), (0.9, 1, 12), (0, -3.6, 9), (0, turn * 45, 0), bevel=0)


def topiary():
    """A tree clipped into two balls, in a tub with a band of gold."""
    box(marble(1.1), (13, 11, 10), (0, 6, 5), bevel=0.8, top=(1.12, 1.12))
    box(gilt(), (14.4, 12.4, 1.8), (0, 6, 7.6), bevel=0.3)
    cone(material("bark", (0.20, 0.085, 0.035)), 1.5, 1.3, 26, (0, 6, 8), sides=10)
    for z, r in ((20, 8.6), (34, 6.2)):
        lump(leaves(0), (r, r, r * 0.9), (0, 6, z - 1), 0.04, int(z))
        lump(leaves(1), (r * 0.94, r * 0.9, r * 0.84), (-0.8, 5, z + 0.6), 0.05, int(z) + 1)
        lump(leaves(2), (r * 0.56, r * 0.5, r * 0.46), (-2.4, 3.0, z + r * 0.46), 0.06, int(z) + 2)


def flower_tub():
    """A long bed of flowers behind a rim of stone, one cell of it."""
    box(marble(1.15), (15.6, 4, 7), (0, 1.6, 3.5), bevel=0.7)
    box(marble(0.8), (15.6, 16, 5), (0, 9, 2.5), bevel=0)
    for i in range(12):
        x, y = i % 4 * 4 - 6, 5 + i // 4 * 5
        lump(leaves(i % 2), (2.7, 2.7, 2.6), (x, y, 6), 0.1, i, 2)
        lump((coral(), marble(1.4), gilt())[(i + i // 4) % 3], (1.7, 1.7, 1.6), (x + (i % 3 - 1) * 0.7, y - 1.2, 9), detail=2)


def sundial():
    """The sundial of Brightholm on two steps, whose shadow is paid for."""
    for low, high, tall, z, look in ((21, 20, 4, 0, marble(0.95)), (17, 16.4, 4, 4, marble(1.15)),
                                     (14.6, 14.6, 1.4, 8, gilt()), (12.8, 12.8, 1.4, 8.6, marble(1.35))):
        cone(look, low, high, tall, (0, 15, z), sides=40)
    for i in range(12):
        angle = math.tau * i / 12
        box(shade() if i % 3 == 0 else gilt(), (3.4, 1.4, 0.8), (10.4 * math.cos(angle), 15 + 10.4 * math.sin(angle), 10.2),
            (0, 0, math.degrees(angle)), bevel=0)
    # The hand is a sail of glass.
    for i in range(7):
        box(glass(1 + i // 2), (1.6, 13 - i * 1.7, 2.8), (0, 15 + i * 0.85, 11 + i * 2.7), bevel=0)
    box(gilt(), (2.2, 2.2, 21), (0, 21.6, 20), (3, 0, 0), bevel=0.4)
    lump(gilt(), (2.8, 2.8, 2.8), (0, 21.4, 31.5), detail=3)


def prism_lamp():
    """A lamp that is a prism on a post: it takes its light from the mirrors."""
    cone(marble(1.1), 5, 3.2, 5, (0, 3, 0), sides=16)
    cone(gilt(), 1.5, 1.2, 32, (0, 3, 4), sides=12)
    lump(gilt(), (2.6, 2.6, 1.6), (0, 3, 35), detail=3)
    for low, high, up, tall, tone in ((0.4, 5.0, 35, 7, 2), (5.0, 0.3, 42, 9, 3)):
        part = cone(glass(tone), low, high, tall, (0, 3, up), (0, 0, 30), sides=6)
        for face in part.data.polygons:
            face.use_smooth = False
    box(glass(4), (1.4, 1, 9), (-1.8, -1.6, 42), (0, 12, 0), bevel=0)


def heliostat():
    """A mirror as high as two people that hands the sun on to the next one."""
    cone(marble(1.05), 8, 6.4, 5, (0, 6, 0), sides=28)
    cone(gilt(), 1.9, 1.7, 17, (0, 6, 4), sides=14)
    for side in (-1, 1):
        box(gilt(), (2, 2, 24), (side * 11.4, 6, 30), bevel=0.4)
        lump(gilt(), (2.2, 2.2, 2.2), (side * 11.4, 6, 43), detail=3)
    box(gilt(), (24, 2.2, 2.2), (0, 6, 19.4), bevel=0.4)
    cone(gilt(), 11.2, 11.2, 2.4, (0, 6, 31), (70, 0, 0), sides=40)
    cone(glass(2), 9.6, 9.6, 2.0, (0, 5, 31), (70, 0, 0), sides=40)
    for x, wide in ((-3.6, 3.0), (0.8, 1.6)):
        box(glass(4), (wide, 0.8, 14), (x, 2.6, 31.4), (-20, 24, 0), bevel=0)


def parasols():
    """The stall of Tobb: a table of rolled up shadows under three black parasols."""
    for x, y, z, r in ((-15, 12, 38, 12), (15, 12, 38, 12), (0, 8, 46, 14)):
        cone(gilt(), 0.9, 0.9, z, (x, y, 0), sides=8)
        cone(night(), r, 1.2, 8, (x, y, z), sides=10)
        for i in range(10):
            angle = math.tau * (i + 0.5) / 10
            lump(gilt(), (0.9, 0.9, 0.9), (x + r * math.cos(angle), y + r * math.sin(angle), z), detail=1)
        lump(gilt(), (1.4, 1.4, 2.0), (x, y, z + 8.6), detail=2)
    box(marble(0.9), (42, 13, 12), (0, 9, 6), bevel=0.8)
    box(night(), (44, 14, 2), (0, 9, 13), bevel=0.6)
    for i in range(6):
        cone(night(), 2.2, 2.2, 10, (i * 6.4 - 16, 12, 16), (90, 0, 0), sides=12)
        box(coral() if i % 2 else gilt(), (5, 1.6, 1.4), (i * 6.4 - 16, 5, 17.6), bevel=0)


def glass_pylon():
    """A post of the gate at the end of the bridge, with a globe of glass on it."""
    box(marble(0.9), (17, 14, 7), (0, 8, 3.5), bevel=0.8)
    box(marble(1.1), (12.6, 11, 46), (0, 8, 28), bevel=0.8, top=(0.9, 0.9))
    arched(0, 29, 5, 22, 2.2)
    for z in (12, 47):
        box(gilt(), (14.4, 12.8, 2.4), (0, 8, z), bevel=0.4)
    box(marble(1.3), (17, 15, 4), (0, 8, 53), bevel=0.8)
    lump(glass(3), (6.6, 6.6, 6.6), (0, 8, 62))
    lump(glass(4), (3.0, 1.6, 3.2), (-2.2, 2.4, 64.6), detail=3)
    cone(gilt(), 5, 5, 1.8, (0, 8, 55), sides=24)


def glass_bench():
    """A bench of stone, by the minute."""
    for x in (-11, 11):
        box(marble(0.95), (4, 8, 7), (x, 5, 3.5), bevel=0.6)
    box(marble(1.3), (30, 10, 3), (0, 5, 8.4), bevel=0.8)
    box(gilt(), (30.4, 1, 1.2), (0, -0.2, 8.2), bevel=0)


# ---- On the Glass Road ----

def shard():
    """A mirror as large as a door that has fallen on its corner, and is broken."""
    for size, x, z, lean, tone in ((15, 0, 16, 16, 2), (9, -9, 6, -24, 1), (7, 9, 4, 38, 3)):
        box(gilt(), (size + 2, 2.4, size * 1.7 + 2), (x, 4, z), (-8, lean, 0), bevel=0.3)
        box(glass(tone), (size, 2, size * 1.7), (x, 3, z), (-8, lean, 0), bevel=0)
        box(glass(4), (size * 0.16, 1, size * 1.6), (x - size * 0.16, 1.6, z), (-8, lean + 26, 0), bevel=0)
    for i, (x, y) in enumerate(((-14, -2), (13, -3), (3, -5))):
        cone(glass(3), 2.6, 0.2, 5, (x, y, 0), (20, 30 * (i - 1), 0), sides=3)


def looking_glass():
    """A mirror two cells wide that still stands: whoever comes by sees who is behind them."""
    box(marble(0.95), (38, 9, 6), (0, 6, 3), bevel=0.8)
    for side in (-1, 1):
        box(gilt(), (3, 3, 40), (side * 16.5, 6, 25), bevel=0.5)
        lump(gilt(), (2.6, 2.6, 2.6), (side * 16.5, 6, 46.6), detail=3)
    for z in (7, 44):
        box(gilt(), (36, 3, 3), (0, 6, z), bevel=0.5)
    box(glass(1), (31, 1.6, 34), (0, 6, 25.4), bevel=0)
    for x, wide in ((-10, 3.0), (-5, 1.4)):
        box(glass(2), (wide, 1.0, 33), (x, 5, 25.4), (0, 14, 0), bevel=0)


def dune_grass():
    """The dry grass of the dunes, in a tuft."""
    look = [material(f"dune{i}", color, 0.9) for i, color in enumerate(((0.50, 0.42, 0.10), (0.24, 0.30, 0.05)))]
    for i, (x, lean) in enumerate(((-4, -22), (-2, -8), (0, 6), (2.2, 16), (4.2, 28))):
        cone(look[i % 2], 1.3, 0.3, 11 - abs(i - 2), (x, 0, 0), (4, lean, 0), sides=6)


THINGS = {make.__name__: make for make in (
    glass_rail, newel, oculus, topiary, flower_tub, sundial, prism_lamp, heliostat, parasols, glass_pylon, glass_bench, shard,
    looking_glass, dune_grass)}
SURFACES = {make.__name__: make for make in (mosaic, flagstones, terrace_wall, glass_steps, glass_way)}
