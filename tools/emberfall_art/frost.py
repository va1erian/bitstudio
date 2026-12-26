"""The models of the Frostmark and of Saltmere, its town, for Blender's Python: the land
beyond the sea, where it always snows. See `yard.py` and `land.py`, whose models are here
again in other colours.
"""

import functools
import math

import numpy as np

import land
import room
import yard
from ground import lay, lit, mixed, near, step, swatches, waves
from land import mount
from solids import box, cone, lump, material
from space import CELL, SQUASH
from swatch import ICE, ROAD, WATER

ROCK = np.array((0.155, 0.185, 0.27))
SNOW = (0.88, 0.93, 1.0)
SLATE = (0.13, 0.15, 0.24)
NEEDLES = ((0.006, 0.030, 0.040), (0.014, 0.085, 0.075))
DARK = (0.015, 0.012, 0.022)
STRAW = (0.32, 0.17, 0.07)


def snow():
    return material("snow", SNOW, 0.8)


def recolored(build, **colors):
    """A model in other colours. A material is only made once, so it keeps the colour that
    it has when the model asks for it."""
    def make():
        for name, color in colors.items():
            material(name, color, 0.85)
        build()
    return make


# ---- The ground ----

def frozen(area):
    """Snow, trodden roads, lakes of ice and the sea, as one surface."""
    cells, x, y = swatches(area)
    rough, fine = waves(x, y, 5, 1, 2), waves(x, y, 6, 2, 4)
    road = step(near(cells == ROAD, x, y) + 0.05 * fine)
    sea = step(near(cells == WATER, x, y) + 0.04 * fine, 12)
    lake = step(near(cells == ICE, x, y) + 0.04 * fine, 12)
    color = lit((0.76, 0.86, 0.97), 1 + 0.07 * rough + 0.07 * fine)
    # Earth where many have walked, with snow left in its hollows.
    left = np.clip(waves(x, y, 12, 2, 4) - 0.45, 0, 0.5) * 2
    trodden = mixed(lit((0.36, 0.20, 0.105), 1 + 0.22 * rough), np.array((0.42, 0.33, 0.30)), left)
    color = mixed(color, trodden, road)
    # Long cracks and scratches, twice in each cell.
    slant = np.sin(math.tau * (x + 2 * y) / CELL + 1.2 * np.sin(math.tau * y / CELL))
    glaze = lit((0.28, 0.62, 0.82), 1 + 0.10 * rough) + 0.55 * np.clip(slant - 0.80, 0, 1)[..., None]
    color = np.where(lake[..., None] > 0.6, glaze, color)
    bend = 1.1 * np.sin(math.tau * x / CELL) + 0.5 * np.sin(2 * math.tau * x / CELL + 1)
    ripples = np.clip(np.sin(2 * math.tau * y / CELL + bend), 0.55, 1) ** 2 - 0.3
    water = lit((0.006, 0.060, 0.250), 1 + 1.6 * ripples)
    # Ice floats along the shore, and the snow ends in a blue edge.
    rim = np.exp(-((sea - 0.84) / 0.07) ** 2)
    bank = np.exp(-((np.maximum(sea, lake) - 0.40) / 0.24) ** 2)
    color = mixed(color, np.array((0.20, 0.33, 0.62)), bank * 0.85)
    color = np.where(sea[..., None] > 0.7, mixed(water, np.array((0.62, 0.84, 1.0)), rim), color)
    height = (0.9 * rough + 0.4 * fine) * (1 - road) - 2.4 * road + 1.6 * np.exp(-((road - 0.25) / 0.16) ** 2)
    low = np.maximum(sea, lake)
    lay(cells, x, y, height * (1 - low) - 5.0 * sea - 2.0 * lake, color)


# ---- What grows and lies there ----

def tiers(rows, seed=0):
    """Branches of a fir from below, each with snow: (height, radius, how high it is)."""
    look = [material(f"needles{i}", color, 0.8) for i, color in enumerate(NEEDLES)]
    for tier, (z, r, high) in enumerate(rows):
        cone(look[tier % 2], r, 0.8, high, (0, 0, z), sides=40)
        # The snow lies on the lower half of the slope, in lumps.
        for i in range(7):
            angle = math.tau * (i + tier / 2 + seed / 3) / 7
            lump(look[tier % 2], (r * 0.30, r * 0.30, r * 0.20), (r * 0.84 * math.cos(angle), r * 0.84 * math.sin(angle), z + 0.7))
            lump(snow(), (r * 0.26, r * 0.26, r * 0.17), (r * 0.62 * math.cos(angle), r * 0.62 * math.sin(angle), z + high * 0.34))
    z, r, high = rows[-1]
    cone(snow(), r * 0.42, 0.3, high * 0.5, (0, 0, z + high * 0.55), sides=24)


def snow_fir():
    """A fir with four tiers of branches."""
    cone(material("bark", (0.10, 0.05, 0.04)), 3, 2.6, 9, (0, 0, 0), sides=10)
    tiers(((6, 12.0, 16), (16, 10.0, 15), (26, 7.6, 13), (35, 5.2, 13)))


def snow_crown():
    """A fir of a deep wood, two cells wide with its neighbours. No trunk is seen."""
    tiers(((1, 11.0, 13), (9, 8.6, 12), (17, 5.8, 12)))


def snow_sapling():
    """A young fir, for a cell without a neighbour."""
    tiers(((1, 7.6, 10), (8, 5.2, 10)), 1)


def drift():
    """A mound of snow, which one can walk over."""
    lump(snow(), (13, 8, 8), (0, 8, 0), 0.02, 3)
    lump(snow(), (7, 5, 5), (7, 5, 0), 0.02, 4)


def straws():
    """The last blades of a summer long ago."""
    yard.blades(material("straw", STRAW, 0.9), ((-4, 1), (-0.6, -2), (3.6, 0)), 10)


def cold_reeds():
    """High grass that has dried up, and goes on in all directions; its middle is cut out."""
    look = [material("straw", STRAW, 0.9), material("husk", (0.16, 0.075, 0.05), 0.9)]
    deep = CELL / 2 / SQUASH
    for row in range(-3, 4):
        for column in range(-2, 3):
            x, y = column * CELL + (CELL / 2 if row % 2 else 0), row * deep
            for side, lean, high, tone in ((-4.4, -12, 9, 1), (-0.6, 4, 14, 0), (3.4, 14, 10, 0)):
                cone(look[tone], 1.3, 0.5, high, (x + side, y, 0), (6, lean, 0), 6)


def berg():
    """Ice that floats in the sea."""
    look = material("ice", (0.42, 0.74, 0.92), 0.4)
    lump(look, (11, 7, 11), (0, 7, 0), 0.16, 5, 1, smooth=False)
    lump(look, (6, 5, 15), (3, 7, 0), 0.12, 8, 1, smooth=False)
    lump(snow(), (7, 5, 3), (-4, 7, 7), 0.10, 3, 2)


def cold_peak():
    mount(23, 52, 41, ROCK, 0.46)


def cold_peak_other():
    mount(23, 48, 47, ROCK * 0.92, 0.50)


def cold_crag():
    mount(18, 35, 44, ROCK, 0.52)


def spire():
    """The tower of ice in the far north: needles of ice around one that is higher."""
    look, edge = material("ice", (0.12, 0.42, 0.78), 0.3), material("pale", (0.26, 0.68, 0.90), 0.3)
    for x, y, r, high, tone in ((0, 16, 10, 96, edge), (-10, 13, 7, 62, look), (10, 12, 7, 71, look), (-15, 8, 4.4, 30, edge),
                                (15, 7, 4.4, 34, look), (-4, 5, 4.6, 36, look), (5, 4, 4.0, 27, edge)):
        for part in (cone(tone, r, r * 0.72, high * 0.7, (x, y, 0), sides=6), cone(tone, r * 0.72, 0.2, high * 0.3, (x, y, high * 0.7), sides=6)):
            for face in part.data.polygons:
                face.use_smooth = False


def ruin():
    """A watchtower of which half is left, with a dark door."""
    base, dark = material("stone", (0.30, 0.29, 0.34), 0.8), material("dark", DARK)
    for row in range(7):
        # Every row higher up has fewer stones left on its right.
        whole = 14 if row < 3 else 14 - (row - 2) * 2
        for i in range(whole):
            angle = math.pi * 0.62 + math.tau * (i + row % 2 / 2) / 14
            box(base, (5, 6.6, 6.2), (13 * math.cos(angle), 14 + 13 * math.sin(angle), 3.2 + row * 6.4),
                (0, 0, math.degrees(angle)), bevel=1.0)
    cone(dark, 11, 11, 16, (0, 14, 0))
    box(dark, (8, 3, 14), (1, 0.4, 7), bevel=0)
    lump(snow(), (9, 6, 3), (-3, 24, 44), 0.05, 2)
    for x, y, r in ((16, 4, 4.4), (21, 8, 3.2), (12, -3, 3.0), (-17, 3, 3.4)):
        lump(base, (r, r, r * 0.8), (x, y, 1), 0.12, int(x), 1, smooth=False)
        lump(snow(), (r * 0.9, r * 0.9, r * 0.4), (x, y, r * 0.8), 0.05, 1)


# ---- Saltmere ----

COLD = dict(tiles0=SNOW, tiles1=(0.66, 0.78, 0.96), glow=DARK, bloom=SNOW, leaves=SNOW, plaster=(0.36, 0.36, 0.42),
            timber=(0.16, 0.075, 0.045), door=(0.20, 0.10, 0.06))


def tower(high, wide, north=0):
    """A round tower with red bands and a lantern on it that is dark, `north` of the origin."""
    red, pale = material("band", (0.36, 0.030, 0.035), 0.7), material("lime", (0.74, 0.78, 0.86), 0.8)
    base, dark = material("stone", (0.30, 0.29, 0.34), 0.8), material("dark", DARK)
    thin, parts, deep = wide * 0.62, 5, north + wide
    cone(base, wide * 1.24, wide * 1.12, 6, (0, deep, 0), sides=32)
    for i in range(parts):
        low, top = wide - (wide - thin) * i / parts, wide - (wide - thin) * (i + 1) / parts
        cone(red if i % 2 else pale, low, top, high / parts, (0, deep, 6 + high * i / parts), sides=40)
    up = 6 + high
    cone(base, thin * 1.4, thin * 1.4, 2.6, (0, deep, up), sides=32)
    cone(dark, thin * 0.8, thin * 0.8, thin * 1.3, (0, deep, up + 2.6), sides=24)
    for i in range(8):
        angle = math.tau * (i + 0.5) / 8
        box(base, (1.4, 1.4, thin * 1.3), (thin * 0.86 * math.cos(angle), deep + thin * 0.86 * math.sin(angle), up + 2.6 + thin * 0.65), bevel=0)
    cone(red, thin * 1.15, 1.0, thin * 0.9, (0, deep, up + 2.6 + thin * 1.3), sides=32)
    lump(snow(), (thin * 0.8, thin * 0.8, thin * 0.36), (0, deep, up + 2.6 + thin * 1.75))


def lighthouse():
    """The beacon of Saltmere, with a door and two steps."""
    tower(78, 17)
    dark, timber, edge = material("dark", DARK), yard.wood(), material("stone", (0.30, 0.29, 0.34), 0.8)
    box(dark, (10, 2, 17), (0, 0.4, 10), bevel=0)
    box(timber, (8, 2, 15), (0, -0.4, 9), bevel=0.4)
    for z, wide in ((1.2, 24), (3.4, 18)):
        box(edge, (wide, 7, 2.4), (0, -2.4 + z / 2, z), bevel=0.6)
    for z in (42, 66):
        box(dark, (4, 3, 7), (0, 4.0 + z * 0.07, z), bevel=0)


def hamlet():
    """Three houses, with a fence and a gate with a lamp in front."""
    land.cottage(0, 25, 26, 17)
    land.cottage(-18, 12, 25, 15)
    land.cottage(18, 12, 25, 15)
    timber, rail = yard.wood(), material("rail", (0.55, 0.32, 0.12), 0.7)
    for i in range(-7, 8):
        if abs(i) > 1:
            cone(rail, 2.2, 2.0, 9, (i * 4.3, 0, 0), sides=10)
            cone(rail, 2.0, 0.2, 3.4, (i * 4.3, 0, 9), sides=10)
    for side in (-1, 1):
        box(timber, (4, 4, 19), (side * 7.4, 0, 9.5), bevel=0.6)
    box(timber, (22, 4.4, 4), (0, 0, 19), bevel=0.6)
    lump(material("glow", (1.0, 0.27, 0.06), 0.3), (2.2, 1.4, 2.2), (0, -2.6, 19))


def saltmere():
    """The town seen from the road: roofs with snow, and its beacon behind them."""
    hamlet()
    tower(40, 9, 26)


def hull(look, long, wide, high, dark):
    """A boat of planks from the side, open above."""
    for i in range(3):
        part = lump(look, (long * (0.86 + i * 0.07), wide * (0.84 + i * 0.08), high * 0.5), (0, 0, high * (0.35 + i * 0.27)), detail=4)
        part.scale.z = 0.7
    lump(dark, (long * 0.86, wide * 0.78, high * 0.30), (0, 0, high * 1.02), detail=4)


def skiff():
    """A rowing boat on the shore, with a bench and snow in it."""
    timber = material("rail", (0.36, 0.17, 0.075), 0.7)
    hull(timber, 17, 8, 10, material("dark", DARK))
    box(timber, (4, 14, 1.6), (-4, 0, 11.6), bevel=0.4)
    lump(snow(), (6, 5, 2), (7, 0, 11.4), 0.05, 2)


def smack():
    """A fishing boat that lies in the harbour, its sail taken down."""
    timber = material("rail", (0.36, 0.17, 0.075), 0.7)
    hull(material("red", (0.36, 0.030, 0.035), 0.7), 22, 9, 13, material("dark", DARK))
    cone(timber, 1.6, 1.0, 46, (-2, 0, 8), sides=12)
    cone(timber, 1.0, 1.0, 26, (-3, -1, 22), (0, 82, 0), sides=10)
    for i in range(6):
        lump(material("sail", (0.60, 0.64, 0.74), 0.9), (2.8, 2.2, 2.4), (i * 4.0, -1.4, 23.6 + i * 0.5), 0.08, i, 2)
    lump(snow(), (5, 4, 2), (11, 0, 14), 0.05, 2)


def nets():
    """Nets that hang on a rack, with floats."""
    timber, cord = material("rail", (0.36, 0.17, 0.075), 0.7), material("cord", (0.13, 0.15, 0.24), 0.9)
    for x in (-13, 13):
        box(timber, (3, 3, 24), (x, 0, 12), bevel=0.6)
    box(timber, (32, 2.4, 2.4), (0, 0, 23), bevel=0.5)
    for i in range(-3, 4):
        for sway in (-1, 1):
            cone(cord, 0.8, 0.8, 20, (i * 3.6, -1.4, 3.6), (0, sway * 16, 0), sides=6)
        lump(material("float", (0.36, 0.030, 0.035), 0.7), (1.7, 1.7, 1.7), (i * 3.6, -2.4, 5 + abs(i)), detail=2)


THINGS = {
    **{make.__name__: make for make in (snow_fir, snow_crown, snow_sapling, drift, straws, cold_reeds, berg, cold_peak, cold_peak_other,
                                        cold_crag, spire, ruin, lighthouse, skiff, smack, nets)},
    "saltmere": recolored(saltmere, **{**COLD, "tiles0": (0.10, 0.17, 0.38)}, rail=(0.30, 0.15, 0.075)),
    "dead_hearth": recolored(room.hearth, flame0=DARK, flame1=(0.05, 0.04, 0.05), flame2=(0.10, 0.09, 0.10)),
    "cold_house": recolored(yard.house, **COLD),
}
SURFACES = {f"{area}_ground": functools.partial(frozen, area) for area in ("coast", "haven")}
