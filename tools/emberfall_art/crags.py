"""The models of the mountains and of the camp in them, for Blender's Python: see `yard.py`."""

import math
import random

import numpy as np

from ground import CELL, FINE, lit, mixed, waves
from land import EARTH, fir
from solids import box, cone, lump, material
from space import SQUASH
from studio import lay_mesh
from yard import stone, wood

CANVAS, STRIPE, SNOW = (0.70, 0.50, 0.30), (0.50, 0.055, 0.035), (0.86, 0.90, 0.97)


def earth(tone=1.0):
    return material(f"earth{tone:.2f}", tuple(EARTH * tone), 0.9)


def dark():
    return material("dark", (0.03, 0.015, 0.012))


def rail():
    return material("rail", (0.55, 0.32, 0.12), 0.7)


def canvas(tone=1.0):
    return material(f"canvas{tone}", tuple(c * tone for c in CANVAS), 0.9)


def cloth():
    return material("cloth", STRIPE, 0.8)


# ---- What stands in the mountains ----

def boulder():
    """A large stone with two smaller ones."""
    for i, (x, y, r, up) in enumerate(((0, 6, 9.4, 7.0), (-7.4, 2, 4.4, 2.6), (7.0, 1.4, 3.8, 2.2))):
        lump(earth(1.15 + i * 0.1), (r, r * 0.8, r * 0.95), (x, y, up), 0.16, 27 + i, 1 if i else 2, smooth=False)
    # Cracks that part it into blocks.
    for x, z, lean in ((-2.4, 8, 14), (3.6, 7, -22)):
        box(earth(0.25), (0.9, 3, 9), (x, -1.0, z), (0, lean, 0), bevel=0)


def boulder_snowy():
    """The same stone with a cap of snow."""
    boulder()
    lump(material("snow", SNOW, 0.8), (8.0, 6.4, 4.4), (-0.4, 6.4, 13.0), 0.05, 4, 3)


def fir_snowy():
    """A fir with snow on all of its boughs."""
    fir()
    white = material("snow", SNOW, 0.8)
    for z, r, high in ((6, 12.0, 16), (16, 10.0, 15), (26, 7.6, 13), (35, 5.2, 13)):
        cone(white, r * 0.80, 0.6, high * 0.80, (-0.6, -0.8, z + high * 0.24), sides=40)
        for i in range(5):
            angle = math.tau * (i + z) / 5
            lump(white, (r * 0.24, r * 0.24, r * 0.18), (r * 0.72 * math.cos(angle), r * 0.72 * math.sin(angle), z + high * 0.26))


def grave():
    """Stones in a heap, and the staff of whoever lies below."""
    base = stone()
    for i, (x, y, r) in enumerate(((-6, 3, 4.6), (5.6, 3, 4.4), (0, 1, 5.0), (0, 6, 5.0), (-1, 4, 5.4))):
        lump(base, (r, r * 0.8, r * 0.8), (x, y, 3 + (4 if i == 4 else 0)), 0.12, i, 2, smooth=False)
    cone(rail(), 1.4, 1.2, 24, (2, 6, 4), (0, 8, 0), sides=10)
    box(rail(), (12, 2, 2.4), (4.4, 5, 21), (0, 8, 0), bevel=0.4)


def hut():
    """The hut of a hermit: logs, a door that stays shut, and slate with snow on the roof."""
    # Dark logs with pale ends, and a roof of slate: the ground around it is as brown as wood.
    timber, light = material("tarred", (0.11, 0.045, 0.022), 0.8), rail()
    pale = material("linen", (0.85, 0.74, 0.55), 0.9)
    for z in range(5):
        cone(timber, 3.2, 3.2, 56, (-28, 0, 3 + z * 5.4), (0, 90, 0), sides=16)
        for x in (-27, 27):
            cone(pale, 2.6, 2.6, 5, (x, -4.0, 3 + z * 5.4), (-90, 0, 0), sides=16)
    box(timber, (52, 30, 26), (0, 16, 13), bevel=0)
    box(dark(), (14, 2, 23), (0, -3.0, 11.5), bevel=0.2)
    box(pale, (18, 1.6, 2.6), (0, -4.0, 23.6), bevel=0.3)
    for x in (-8, 8):
        box(pale, (2.4, 1.6, 23), (x, -4.0, 11.5), bevel=0.3)
    for i in range(3):
        box(material("door", (0.45, 0.06, 0.035), 0.6), (3.8, 2, 21), (-4 + i * 4, -3.8, 10.5), bevel=0.5)
    lump(material("brass", (0.9, 0.6, 0.12), 0.3, 0.3), (1.3, 1.1, 1.3), (3.6, -5.2, 11), detail=2)
    # The windows are boarded up, with a line of light.
    for x in (-17, 17):
        box(dark(), (11, 2, 11), (x, -3.0, 15), bevel=0.2)
        box(material("glow", (1.0, 0.27, 0.06), 0.3), (11, 1, 2.0), (x, -3.8, 15), bevel=0)
        for z in (11.4, 18.6):
            box(light, (13, 1.6, 3.4), (x, -4.2, z), (0, z - 15, 0), bevel=0.3)
    slate = material("slate", (0.17, 0.20, 0.34), 0.9)
    box(pale, (66, 3, 2.6), (0, -8.4, 26.4), bevel=0.4)
    for row in range(5):
        for i in range(-4, 4):
            x = i * 8 + (4 if row % 2 else 2)
            box(slate, (7.6, 10, 2.4), (x, -4 + row * 6.0, 28 + row * 5.0), (36, 0, 0), bevel=0.8)
    white = material("snow", SNOW, 0.8)
    for i in range(-4, 5):
        lump(white, (6.0, 6.0, 5.0), (i * 7.2, 21 - abs(i % 3) * 2.4, 48 - abs(i % 3) * 1.4), 0.04, i)
    box(stone(), (8, 8, 16), (0, 22, 54), bevel=0.8)
    lump(white, (5, 5, 3), (0, 22, 63))


# ---- The camp ----

def tent():
    """A tent with its open end to the south, three cells wide."""
    peak(22, 34, 30, canvas(), canvas(0.72))
    for side in (-1, 1):
        cone(rail(), 0.9, 0.9, 5, (side * 22, 1, 0), (0, side * 24, 0), sides=8)
    # A patch, for a tent that has seen better days.
    box(cloth(), (6, 1, 6), (-12.4, 8.0, 14.6), (0, 0, 0), bevel=0.3)


def peak(half, high, deep, look, shade):
    """Canvas over a ridge, with flaps on both sides of a dark way in."""
    slope = math.degrees(math.atan2(high, half))
    long = math.hypot(high, half)
    for side in (-1, 1):
        box(look, (long + 2, deep, 1.6), (side * half / 2, deep / 2, high / 2), (0, side * slope, 0), bevel=0.4)
    dim = dark()
    for step in range(12):
        z = (step + 0.5) * high / 12
        box(dim, (2 * half * (1 - z / high), 1, high / 12 + 0.4), (0, 2.4, z), bevel=0)
    for side in (-1, 1):
        for step in range(12):
            z = (step + 0.5) * high / 12
            wide = half * (1 - z / high)
            # Folded back the most at the middle of the way in.
            part = wide * (0.42 + 0.30 * (z / high) ** 2)
            box(shade if step % 2 else look, (part, 1.6, high / 12 + 0.5), (side * (wide - part / 2), 0.8, z), bevel=0.2)
    cone(rail(), 1.2, 1.0, high + 6, (0, 0.4, 0), sides=10)


def pavilion():
    """The tent of the chief, six cells wide: red and white, with a flag of its own."""
    pale, red = material("linen", (0.85, 0.74, 0.55), 0.9), cloth()
    count = 22
    for i in range(count):
        angle = math.tau * (i + 0.5) / count
        x, y = 42 * math.cos(angle), 22 + 19 * math.sin(angle)
        turn = math.degrees(math.atan2(19 * math.cos(angle), -42 * math.sin(angle)))
        box(red if i % 2 == 0 else pale, (42 * math.tau / count, 3, 27), (x, y, 13.5), (0, 0, turn), bevel=0.2)
    round_roof(count)
    box(dark(), (19, 4, 24), (0, 0.6, 12), bevel=0.4)
    for side in (-1, 1):
        box(pale, (6, 3, 24), (side * 11, -1.6, 12), (0, side * 9, 0), bevel=1.0)
        cone(wood(), 1.4, 1.4, 28, (side * 15, -3, 0), sides=10)
    cone(wood(), 1.5, 1.2, 24, (0, 22, 52), sides=10)
    for i in range(6):
        box(red, (3.4, 1, 9 - i * 1.1), (2.6 + i * 3.0, 22, 70 + math.sin(i * 1.3) * 1.2), bevel=0.2)


def round_roof(strips):
    """The roof of a round tent: strips of two colours that meet at the pole, and hang over
    the wall in a row of tongues."""
    turn, up = np.meshgrid(np.linspace(0, math.tau, strips * 12 + 1), np.linspace(0, 1, 40))
    part = turn * strips / math.tau
    reach = 1 - up
    x, y = 49 * reach * np.cos(turn), 22 + 24 * reach * np.sin(turn)
    tongue = np.abs(np.sin(part * math.pi)) * np.clip(1 - up * 14, 0, 1)
    high = 25 + 31 * up ** 1.35 - 5.0 * tongue + 1.2 * np.abs(np.sin(part * math.pi)) * reach
    red = (np.floor(part) % 2 == 0)[..., None]
    lay_mesh(x, y, high, np.where(red, np.array(STRIPE), np.array((0.80, 0.68, 0.49))))


def stakes():
    """Four cells of a palisade, with two stakes in each; those between its ends are alike."""
    for i in range(8):
        x = i * 8 - 28
        cone(material("bark2", (0.36, 0.17, 0.065), 0.8), 3.5, 3.3, 25, (x, 0, 0), sides=14)
        cone(material("cut", (0.66, 0.42, 0.18), 0.8), 3.3, 0.3, 7.6, (x, 0, 25), sides=14)
    box(dark(), (64, 2, 25), (0, 2.6, 12.5), bevel=0)
    box(rail(), (64, 1.6, 2.6), (0, -3.6, 17), bevel=0.4)


def gatepost():
    """A thick post beside the gate, with a red flag."""
    cone(wood(), 4.4, 4.0, 40, (0, 0, 0), sides=16)
    lump(material("bone", (0.85, 0.78, 0.62), 0.7), (4.2, 4.0, 3.8), (0, -0.4, 42.4))
    for x in (-1.6, 1.6):
        lump(dark(), (1.1, 0.8, 1.2), (x, -4.2, 42.4), detail=2)
    box(cloth(), (8, 1, 15), (0, -4.6, 26), bevel=0.3)
    box(cloth(), (4.6, 1, 4), (0, -4.6, 17.4), bevel=0.3)


def firepit():
    """A ring of stones with wood that burnt to coal long ago, and no spark in it."""
    base, coal = stone(), material("coal", (0.05, 0.03, 0.045))
    cone(material("ash", (0.20, 0.17, 0.17), 1.0), 13, 12, 1.6, (0, 15, 0))
    for i in range(12):
        angle = math.tau * i / 12
        lump(base, (4.0, 4.0, 3.6), (13 * math.cos(angle), 15 + 15 * math.sin(angle), 2.4), 0.12, i, 2, smooth=False)
    for i, turn in enumerate((20, 80, 140)):
        cone(coal, 2.4, 1.8, 20, (-9 * math.cos(math.radians(turn)), 15 - 9 * math.sin(math.radians(turn)), 3 + i), (0, 82, turn), sides=8)


def log():
    """A trunk to sit on, three cells long."""
    bark, face = material("bark3", (0.15, 0.065, 0.03), 0.9), material("heartwood", (0.72, 0.46, 0.22), 0.8)
    cone(bark, 5.0, 5.0, 40, (-20, 5, 5), (0, 90, 0), sides=20)
    for x in (-20.6, 18.4):
        cone(face, 4.4, 4.4, 2.2, (x, 5, 5), (0, 90, 0), sides=20)
    cone(bark, 1.8, 1.4, 6, (8, 4, 8), (0, 20, 0), sides=10)


def lookout():
    """A platform on four posts under a roof of red cloth, with a ladder. It is the same on
    both sides of its middle."""
    timber, light = wood(), rail()
    for x in (-19, 19):
        for y in (2, 24):
            cone(timber, 2.4, 2.0, 74, (x, y, 0), sides=12)
    for side in (-1, 1):
        box(timber, (46, 2, 3), (0, 1, 22), (0, side * 38, 0), bevel=0.4)
    box(dark(), (46, 26, 3), (0, 13, 45), bevel=0.3)
    for i in range(6):
        cone(timber, 4.1, 3.8, 15, (i * 8 - 20, -2, 44), sides=12)
        cone(light, 3.8, 0.3, 4.4, (i * 8 - 20, -2, 59), sides=12)
    box(light, (47, 1.6, 2.4), (0, -6.4, 52), bevel=0.4)
    for x in (-4.6, 4.6):
        cone(timber, 1.5, 1.5, 46, (x, -5, 0), (-3, 0, 0), sides=8)
    for i in range(7):
        box(light, (9, 1.8, 2.2), (0, -5.8, 4 + i * 6.2), bevel=0.3)
        box(dark(), (9, 1.0, 2.0), (0, -5.0, 2 + i * 6.2), bevel=0)
    # Two slopes that meet in a ridge, and a pale edge to each.
    for side, red in ((-1, cloth()), (1, material("shade", tuple(c * 0.6 for c in STRIPE), 0.8))):
        for i in range(-3, 3):
            strip = red if i % 2 else canvas(0.9)
            box(strip, (8.4, 20, 2), (i * 8.4 + 4.2, 13 + side * 8.4, 79), (-side * 34, 0, 0), bevel=0.5)
    box(canvas(), (50, 2.4, 2.4), (0, -3.6, 73.6), bevel=0.4)
    box(rail(), (52, 3, 3), (0, 13, 85), bevel=0.6)


def table():
    """A board on two barrels, with a map that has a red mark."""
    for x in (-9, 9):
        cone(wood(), 4.6, 4.6, 11, (x, 6, 0), sides=16)
    box(rail(), (30, 15, 2.6), (0, 6, 12.4), bevel=0.6)
    box(material("linen", (0.85, 0.74, 0.55), 0.9), (18, 11, 0.8), (-1, 6, 14.2), (0, 0, 6), bevel=0.2)
    for turn in (45, -45):
        box(cloth(), (6, 1.6, 0.8), (3, 7, 15), (0, 0, turn), bevel=0)
    box(dark(), (8, 1.2, 0.6), (-5, 4, 15), (0, 0, 20), bevel=0)


def strongbox():
    """An open box of coins that are new, and pale."""
    box(wood(), (15, 10, 8), (0, 5, 4), bevel=0.6)
    box(wood(), (15, 2.4, 9), (0, 11, 11), (-14, 0, 0), bevel=0.6)
    for x in (-5.4, 5.4):
        box(stone(), (1.8, 10.6, 8.4), (x, 5, 4.2), bevel=0.3)
    coin = material("silver", (0.80, 0.77, 0.70), 0.3)
    chance = random.Random(5)
    for i in range(16):
        cone(coin, 1.9, 1.9, 0.9, (chance.uniform(-5, 5), chance.uniform(2, 8), 7.6 + i % 3),
             (chance.uniform(-20, 20), chance.uniform(-20, 20), 0), sides=12)


def span():
    """Planks between two ropes, from south to north; it repeats after a cell."""
    look, rope = rail(), material("rope", (0.75, 0.52, 0.26))
    apart = CELL / SQUASH / 4
    for i in range(-9, 9):
        box(look, (25, apart * 0.62, 2), (0, (i + 0.5) * apart, 0), bevel=0.5)
    box(dark(), (22, 200, 1), (0, 0, -2), bevel=0)
    for side in (-1, 1):
        box(rope, (2.0, 200, 2.0), (side * 14.0, 0, 5), bevel=0.4)


def mooring():
    """The two posts that a bridge hangs on."""
    for side in (-1, 1):
        cone(wood(), 3.0, 2.6, 19, (side * 14.4, 0, 0), sides=14)
        for z in (9, 12, 15):
            cone(material("rope", (0.75, 0.52, 0.26)), 3.3, 3.3, 1.8, (side * 14.4, 0, z), sides=14)


THINGS = {make.__name__: make for make in (boulder, boulder_snowy, fir_snowy, grave, hut, tent, pavilion, stakes, gatepost,
                                           firepit, log, lookout, table, strongbox, span, mooring)}


# ---- Surfaces ----

def scarp():
    """A cliff two cells high, whose stones repeat after two cells, with an edge in the sun."""
    box(earth(0.16), (200, 2, 80), (0, 9, 0), bevel=0)
    chance = random.Random(91)
    for row, (z, high, tone) in enumerate(((-15, 10.0, 0.62), (-3.4, 10.4, 0.90), (8.0, 9.4, 1.20))):
        for i in range(3):
            x = (i + (0.5 if row % 2 else 0.1)) * 32 / 3 + chance.uniform(-1.4, 1.4)
            wide, seed, shade = chance.uniform(6.4, 7.6), chance.randrange(99), chance.uniform(0.88, 1.14)
            for again in range(-2, 3):
                lump(earth(tone * shade), (wide, 8, high), (x + again * 32, 4 + row, z), 0.13, seed, 2, smooth=False)
    for again in range(-4, 5):
        for i, wide in enumerate((9.4, 12.0, 10.0)):
            box(earth(1.95 - 0.1 * i), (wide, 9, 6.4), (again * 32 + (4.8, 15.8, 27.0)[i], 0, 17.6 - i % 2 * 0.8), bevel=1.6)


def flight():
    """Steps up a cliff, two cells wide and high."""
    box(earth(0.16), (60, 2, 80), (0, 30, 0), bevel=0)
    steps = 7
    for i in range(steps):
        box(earth(1.05 + i * 0.05), (27, 4.4, 6), (0, -9 + i * 3.0, -20.6 + i * 5.2), bevel=0.3)
        box(earth(1.75 + i * 0.09), (27, 4.8, 1.8), (0, -9.4 + i * 3.0, -17.2 + i * 5.2), bevel=0.5)
    for side in (-1, 1):
        for i in range(5):
            lump(earth(0.8 + i * 0.22), (3.4, 5, 5.4), (side * 14.8, -8 + i * 4, -15 + i * 7.6), 0.12, i + side, 2, smooth=False)


def fall():
    """Water that comes down a cliff, two cells wide, and the foam below it."""
    x, y = np.meshgrid(np.arange(-24, 24, 1 / FINE), np.arange(-28, 28, 1 / FINE))
    thread = waves(x, y * 0, 95, 2, 6) + 0.35 * np.sin(math.tau * (y / 16 + 0.35 * np.sin(math.tau * x / 8)))
    water = lit((0.05, 0.19, 0.50), 1 + 0.9 * np.clip(thread, -0.5, 1))
    color = mixed(water, np.array((0.62, 0.84, 0.97)), np.clip(thread * 1.7 - 0.5, 0, 1))
    # It bends over the edge above, and breaks up below.
    white = np.clip(np.exp(-((y + 18) / 3.2) ** 2) * 0.7 + 1 / (1 + np.exp(-(y - 11 + 2.4 * np.sin(math.tau * x / 16)) * 1.1)), 0, 1)
    color = mixed(color, np.array((0.93, 0.96, 0.98)), white)
    # The sides are in the shade of the cliff.
    color = color * (1 - 0.6 * np.exp(-((np.abs(x) - 16) / 1.8) ** 2))[..., None]
    lay_mesh(x, -y / SQUASH, 1.2 * thread * (1 - white), color)


SURFACES = {"scarp": scarp, "flight": flight, "fall": fall}
