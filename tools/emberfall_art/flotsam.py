"""What stands in the streets of Low Harbour, and before its wall, for Blender's Python: things
that fell off ships, and what somebody has made of them. See `hulls.py`."""

import math
import random

from hulls import bottom, brass, lit, pitch, rime, rust, sail, tar, timber, warm, wet
from solids import box, cone, lump


def ship_lamp():
    """A street lamp: the lantern of a ship on a piece of its mast."""
    cone(wet(1.3), 5.4, 4.0, 4, (0, 3, 0), sides=14)
    cone(timber(1.1), 2.0, 1.6, 30, (0, 3, 3), sides=12)
    for z in (9, 26):
        cone(brass(), 2.6, 2.6, 1.6, (0, 3, z), sides=12)
    cone(brass(), 4.2, 4.8, 2, (0, 3, 33), sides=8)
    cone(lit(), 3.4, 4.4, 8, (0, 3, 35), sides=8)
    for turn in range(8):
        angle = math.tau * turn / 8
        cone(brass(), 0.5, 0.5, 8, (4.0 * math.cos(angle), 3 + 4.0 * math.sin(angle), 35), sides=6)
    cone(brass(), 5.6, 0.8, 5, (0, 3, 43), sides=8)
    lump(brass(), (1.2, 1.2, 1.4), (0, 3, 48.6), detail=2)


def anchor():
    """The monument on the square: the anchor of the first ship that fell on the city."""
    cone(wet(1.2), 20, 19, 5, (0, 12, 0), sides=32)
    cone(wet(1.7), 15, 14.4, 4, (0, 12, 5), sides=32)
    iron = pitch()
    box(rust(), (4.4, 4, 42), (0, 10, 30), bevel=1.0)
    box(timber(1.1), (30, 5, 5), (0, 10, 44), bevel=1.2)
    for side in (-1, 1):
        for i in range(7):
            a, b = math.radians(180 + i * 13), math.radians(193 + i * 13)
            x, z = 17 * math.cos((a + b) / 2), 27 + 18 * math.sin((a + b) / 2)
            box(rust(), (5.2, 4, 5.4), (side * x, 9.4, z), (0, -side * (90 - 13 * (i + 0.5)), 0), bevel=0.8)
        cone(rust(), 5.4, 0.5, 10, (side * 17.4, 9.4, 24), (0, side * 18, 0), sides=4)
    for i in range(10):
        angle = math.tau * i / 10
        lump(iron if i % 2 else rust(), (1.8, 1.6, 1.8), (4.4 * math.cos(angle), 10, 54.6 + 4.4 * math.sin(angle)), detail=2)


def ribs():
    """The ribs of a ship that nobody has found a use for yet, one cell of them."""
    chance = random.Random(6)
    for x, y, tall in ((-5, 9, 40), (4, 4, 46)):
        for i in range(8):
            a = i / 7
            box(timber(0.75 + 0.35 * (i % 2)), (4.6, 5.0 - a * 1.8, tall / 7 + 1.2),
                (x + 4.5 * math.sin(a * math.pi * 0.9), y, (i + 0.5) * tall / 8), (0, 24 * math.cos(a * math.pi * 0.9), 0), bevel=0.9)
        lump(wet(1.1), (6, 4.6, 3.2), (x, y - 1, 1), 0.1, chance.randrange(9), 2)


def figurehead():
    """A lady from the bow of a ship, who waits for one."""
    box(wet(1.1), (15, 12, 7), (0, 7, 3.5), bevel=1.0)
    box(timber(1.0), (8, 7, 14), (0, 9, 13), (14, 0, 0), bevel=1.2, top=(1.1, 1.1))
    lump(sail(1.0), (5.4, 4.4, 8.6), (0, 6, 22), detail=3)
    lump(bottom(1.2), (6.0, 4.6, 6.0), (0, 6.6, 16), detail=3)
    lump(sail(0.9), (3.9, 3.7, 4.4), (0, 3.4, 33), detail=3)
    lump(brass(), (4.9, 4.4, 5.0), (0, 5.6, 34.4), detail=3)
    for side in (-1, 1):
        lump(brass(), (2.0, 2.4, 6.0), (side * 4.4, 6.4, 28), detail=3)
        box(sail(0.9), (2.6, 2.8, 11), (side * 5.4, 4.6, 22), (0, side * 16, 0), bevel=1.0)
    box(brass(), (9, 1.4, 1.6), (0, 2.6, 17), bevel=0.4)


def boat_stall():
    """A market stall: half a rowing boat on its end, with a sail for a roof."""
    for side in (-1, 1):
        cone(timber(1.0), 1.4, 1.2, 36, (side * 21, 0, 0), sides=10)
        cone(timber(0.8), 1.4, 1.2, 42, (side * 21, 16, 0), sides=10)
    for i in range(6):
        look = sail(1.0) if i % 2 else bottom(1.2)
        box(look, (8.2, 23, 1.6), (i * 8 - 20, 7, 39), (17, 0, 0), bevel=0.4)
        box(look, (8.0, 1.4, 6), (i * 8 - 20, -4.4, 33.6), bevel=0.8)
    box(timber(1.2), (44, 11, 4), (0, 4, 13), bevel=0.6)
    for i in range(5):
        box(timber(0.75 + 0.2 * (i % 2)), (44, 2, 2.6), (0, -0.4, 1.6 + i * 2.6), bevel=0.4)
    goods = ((-17, brass()), (-11, wet(2.6)), (-4, sail(1.0)), (3, rust()), (10, wet(2.0)), (17, brass()))
    for i, (x, look) in enumerate(goods):
        if i % 2:
            lump(look, (3.0, 2.6, 2.8), (x, 2, 17.4), detail=2)
        else:
            cone(look, 2.8, 1.6, 6.4, (x, 3, 15), sides=12)


def coil():
    """Rope that waits for somebody to need it."""
    for i in range(4):
        cone(sail(0.62 + 0.12 * (i % 2)), 7.4 - i * 0.5, 7.4 - i * 0.5, 2.3, (0, 5, i * 2.2), sides=20)
    cone(tar(), 3.4, 3.4, 0.6, (0, 5, 8.6), sides=16)


def cannon_bench():
    """A bench: two cannon with a hatch across them."""
    for x in (-10, 10):
        cone(pitch(), 3.4, 2.7, 14, (x, 11, 4), (90, 0, 0), sides=14)
        lump(rust(), (1.6, 1.6, 1.6), (x, -3.4, 4), detail=2)
    box(timber(1.35), (30, 9, 2.4), (0, 4, 8.6), bevel=0.6)
    for x in (-9, 0, 9):
        box(timber(0.7), (1.2, 9.4, 2.6), (x, 4, 8.8), bevel=0)


def crown_rail():
    """Three cells of the rail at the edge of the wall: posts, and an anchor chain."""
    for i in range(3):
        x = i * 16 - 16
        box(timber(0.9), (4.4, 4.4, 14), (x, 2.4, 7), bevel=0.9)
        box(brass(), (5.4, 5.4, 2), (x, 2.4, 14.4), bevel=0.5)
    for i in range(24):
        x = i * 2 - 23
        sag = 3.2 * math.sin(math.pi * ((x % 16) / 16))
        lump(rust() if i % 2 else pitch(), (1.5, 1.1, 1.2), (x, 2, 11 - sag), detail=1)


def bunting():
    """Flags for a ball between two poles, three cells wide; the middle one is repeated."""
    for i in range(25):
        x = i * 2 - 24
        lump(tar(), (1.3, 0.7, 0.7), (x, 0, 30 - 3.4 * math.sin(math.pi * ((x % 16) / 16))), detail=1)
    for i in range(12):
        x = i * 4 - 22
        look = (bottom(1.3), sail(1.0), wet(2.4), brass())[i % 4]
        top = 29 - 3.4 * math.sin(math.pi * ((x % 16) / 16))
        cone(look, 0.2, 2.4, 6.4, (x, 0, top - 6.4), sides=4)


def rower():
    """A rowing boat on the stones, with plants in it: the park."""
    for i in range(3):
        part = lump((timber(1.0), sail(1.0), bottom(1.1))[i], (16 + i * 1.2, 7 + i * 0.7, 5), (0, 8, 3.6 + i * 2.4), detail=4)
        part.scale.z = 0.7
    lump(tar(), (15.6, 6.6, 2.4), (0, 8, 9.4), detail=4)
    for i in range(9):
        x = i * 3.2 - 12.8
        lump(wet(1.5 + 0.4 * (i % 3)), (2.6, 2.4, 3.8 + i % 2), (x, 7 + i % 3, 11.6), 0.14, i, 2)
        if i % 3 == 1:
            lump(bottom(1.5), (1.4, 1.2, 1.4), (x, 4.6, 14.6), detail=2)


# ---- The treasury ----

def vault_door():
    """The door of the treasury in the foot of the wall: round, of iron, with a wheel. It has
    stood a hand open since the ice came out of it."""
    cone(wet(0.8), 25, 25, 6, (0, 4, 25), (90, 0, 0), sides=40)
    cone(brass(), 22.4, 22.4, 6, (0, 2.6, 25), (90, 0, 0), sides=40)
    cone(pitch(), 20.4, 20.4, 6, (0, 1.6, 25), (90, 0, 0), sides=40)
    cone(rime(0.8), 19.6, 19.6, 4, (2.6, -1.0, 25), (90, 0, 0), sides=40)
    cone(rust(), 18.6, 18.6, 5, (3.4, -2.0, 25), (90, 0, 0), sides=40)
    cone(wet(1.1), 14.4, 14.4, 5, (3.4, -3.0, 25), (90, 0, 0), sides=40)
    for i in range(10):
        angle = math.tau * i / 10
        lump(brass(), (1.5, 1.2, 1.5), (3.4 + 16.6 * math.cos(angle), -7.2, 25 + 16.6 * math.sin(angle)), detail=2)
    for i in range(3):
        box(brass(), (2, 2, 19), (3.4, -9.4, 25), (0, i * 60, 0), bevel=0.4)
    lump(brass(), (3, 2, 3), (3.4, -10.4, 25), detail=2)
    box(wet(1.7), (44, 10, 3), (0, -4, 1.5), bevel=0.8)
    icicles(((-21, 24, 20), (-16, 12, 16), (-20, 40, 12), (20, 44, 10), (24, 12, 8), (-8, 3, 16)))


def icicles(places):
    """Ice that has come out of a joint: a lump, and what hangs from it."""
    for i, (x, z, size) in enumerate(places):
        lump(rime(1.0), (size * 0.42, 2.6, size * 0.34), (x, -4, z), 0.10, i, 2, smooth=False)
        lump(rime(0.72), (size * 0.5, 2.0, size * 0.44), (x + 1, -2.6, z - 1), 0.10, i + 9, 2, smooth=False)
        for step in (-1, 0, 1):
            cone(rime(1.15), 0.2, 1.5, size * (0.5 - 0.12 * abs(step)), (x + step * size * 0.24, -4.6, z - size * 0.62), sides=6)


def wall_ice():
    """Frost on the wall, two cells wide, from the inside: it hangs from every beam, and what
    has run down between them has stayed there."""
    chance = random.Random(12)
    for up, most in ((90, 26), (45, 24)):
        for i in range(12):
            x = i * 2.9 - 16
            long = most * chance.uniform(0.35, 1.0) * (1 - abs(i - 5.5) / 14)
            cone(rime(1.15 if i % 3 else 0.7), 0.3, 1.9, long, (x, -6.2, up - long), sides=6)
        box(rime(0.95), (31, 4, 3), (0, -4.4, up), bevel=1.2)
        box(rime(0.6), (20, 1, most * 0.7), (chance.uniform(-4, 4), -4.0, up - most * 0.5), bevel=0, top=(1.3, 1))


THINGS = {make.__name__: make for make in (ship_lamp, anchor, ribs, figurehead, boat_stall, coil, cannon_bench, crown_rail, bunting,
                                           rower, vault_door, wall_ice)}
