"""The models of the village, for Blender's Python.

Things stand on the origin and go north from there. What is repeated along a wall or a
roof does so every 8 or 16 pixels, so that few tiles make a whole house.
"""

import math
import random

from solids import box, cone, lump, material

PLASTER = (0.72, 0.60, 0.42)
TIMBER = (0.27, 0.125, 0.05)
TILES = (0.60, 0.085, 0.035)
STONE = (0.34, 0.32, 0.36)
LEAVES = (0.11, 0.37, 0.045)


def wood():
    return material("timber", TIMBER, 0.7)


def stone():
    return material("stone", STONE, 0.8)


# The house: half its width, the height of its walls and of its eaves, how deep the
# roof is up to the ridge, and how much it rises to there.
HALF, WALLS, EAVES, DEEP, RISE = 50, 52, 45, 34, 46


def house():
    plaster, dark = material("plaster", PLASTER, 0.9), material("dark", (0.03, 0.015, 0.012))
    timber, base = wood(), stone()
    box(plaster, (2 * HALF, 56, WALLS), (0, 28, WALLS / 2), bevel=0)
    # Blocks at the foot, two for each 16 pixels.
    for i in range(-7, 7):
        box(base, (7.6, 3, 8), (i * 8 + 4, -0.6, 4), bevel=1.0)
    for x in (-HALF, HALF):
        box(timber, (6, 5, WALLS), (x, 0, WALLS / 2), bevel=0.8)
    for x in (-24, 24):
        box(timber, (4, 3, WALLS), (x - math.copysign(8, x), 0, WALLS / 2), bevel=0.6)
    box(timber, (2 * HALF, 3, 4), (0, 0, 39), bevel=0.6)
    for x in (-32, 32):
        opening(x, timber)
    door(timber, dark)
    roof()


def opening(x, timber):
    """A window with warm light, a frame and a box of flowers."""
    glow = material("glow", (1.0, 0.27, 0.06), 0.3)
    box(timber, (15, 2.6, 19), (x, -0.4, 25), bevel=0.5)
    box(glow, (10.5, 1.4, 14), (x, -1.6, 25.5), bevel=0.1)
    box(timber, (1.6, 1.6, 15), (x, -2.2, 25.5), bevel=0.1)
    box(timber, (11, 1.6, 1.6), (x, -2.2, 26), bevel=0.1)
    box(timber, (15.6, 5, 4), (x, -3, 14.4), bevel=0.6)
    leaf, bloom = material("leaves", LEAVES), material("bloom", (0.85, 0.09, 0.06))
    for i in range(4):
        lump(leaf, (2.4, 2.2, 2.0), (x - 5.4 + i * 3.6, -4, 17), 0.1, i)
        lump(bloom, (1.4, 1.4, 1.3), (x - 5.4 + i * 3.6, -5.4, 18.4), detail=2)


def door(timber, dark):
    """A round-headed door in a frame of stone, with a step."""
    base = stone()
    planks = material("door", (0.36, 0.15, 0.045), 0.6)
    for side in (-1, 1):
        box(base, (3.6, 4, 27), (side * 9.2, -0.8, 13.5), bevel=1.0)
    for i in range(7):
        angle = math.pi * i / 6
        box(base, (4.6, 4, 4.6), (9.2 * math.cos(angle), -0.8, 27 + 8.4 * math.sin(angle)),
            (0, -math.degrees(angle), 0), bevel=1.0)
    cone(dark, 8, 8, 2, (0, 0.2, 27), (90, 0, 0))
    cone(planks, 7.4, 7.4, 2, (0, -0.6, 27), (90, 0, 0))
    for i in range(4):
        box(planks, (3.5, 2, 27), (-5.4 + i * 3.6, -1.4, 13.8), bevel=0.5)
    for z in (8, 22):
        box(material("hinge", (0.10, 0.09, 0.12)), (13, 1, 1.8), (-0.6, -2.8, z), bevel=0.2)
    lump(material("brass", (0.9, 0.6, 0.12), 0.3, 0.3), (1.4, 1.2, 1.4), (4.8, -3.2, 15), detail=2)
    box(base, (20, 6, 2.4), (0, -3.4, 1.2), bevel=0.8)


def roof():
    """Round tiles in rows, each row over the one below, and a ridge."""
    look = [material(f"tiles{i}", tuple(c * k for c in TILES), 0.5) for i, k in enumerate((1.0, 0.86))]
    slope = math.atan2(RISE, DEEP)
    long = math.hypot(RISE, DEEP)
    rows = 9
    for row in range(rows):
        up = (row + 0.5) / rows
        y, z = -6 + DEEP * up, EAVES + RISE * up
        for i in range(-7, 8):
            x = i * 8 + (4 if row % 2 else 0)
            if abs(x) > 53:
                continue
            # The lower edge of a tile is lifted, and rounded.
            box(look[row % 2], (7.5, long / rows + 2.4, 2.2), (x, y - 0.4, z + 0.6),
                (math.degrees(slope) - 9, 0, 0), bevel=1.0)
    box(look[0], (108, long, 2), (0, -6 + DEEP / 2, EAVES + RISE / 2 - 2.2), (math.degrees(slope), 0, 0), bevel=0)
    box(look[1], (108, long, 2), (0, -6 + DEEP * 1.5, EAVES + RISE / 2 - 2.2), (-math.degrees(slope), 0, 0), bevel=0)
    for i in range(-7, 7):
        cone(look[0], 3.4, 3.0, 8.4, (i * 8, DEEP - 6, EAVES + RISE), (0, 90, 0), bevel=0.4)
    timber = wood()
    for side in (-1, 1):
        box(timber, (4, long + 4, 5), (side * 56, -6 + DEEP / 2, EAVES + RISE / 2 + 0.6),
            (math.degrees(slope), 0, 0), bevel=0.8)
    box(timber, (112, 2.4, 3.4), (0, -5.6, EAVES - 2.6), bevel=0.6)


def chimney():
    base = stone()
    for row in range(4):
        for x in (-3, 3):
            shift = 1.2 if row % 2 else -1.2
            box(base, (6.4 + shift * (1 if x < 0 else -1), 9, 5.2), (x + shift / 2, 4.5, 2.6 + row * 5.4), bevel=0.8)
    box(base, (15, 11, 3.4), (0, 4.5, 23), bevel=0.8)
    box(material("dark", (0.03, 0.015, 0.012)), (8, 5, 1), (0, 4.5, 24.6), bevel=0)


def board():
    """A signboard, which hangs over a door."""
    box(material("board", (0.10, 0.035, 0.03)), (15, 2, 14), (0, 0, 7), bevel=0.8)
    frame = material("frame", (0.62, 0.36, 0.12))
    for z in (0.8, 13.2):
        box(frame, (16, 2.8, 2), (0, -0.4, z), bevel=0.4)
    for x in (-7.2, 7.2):
        box(frame, (1.8, 2.8, 14), (x, -0.4, 7), bevel=0.4)


def inn():
    """A bed."""
    board()
    sheet = material("linen", (0.9, 0.88, 0.8))
    box(sheet, (10, 1.4, 3), (0, -1.8, 5.4), bevel=0.6)
    box(material("cloth", (0.75, 0.10, 0.05)), (6.4, 1.6, 3.4), (1.8, -2, 5.6), bevel=0.6)
    lump(sheet, (2.0, 1.2, 1.7), (-3.4, -2.4, 7.8), detail=2)


def shop():
    """A flask."""
    board()
    glass = material("flask", (0.85, 0.12, 0.06), 0.2)
    lump(glass, (3.8, 1.8, 3.6), (0, -1.8, 5.4))
    box(material("linen", (0.9, 0.88, 0.8)), (2.2, 1.6, 4), (0, -1.8, 10), bevel=0.4)


def bow():
    """A bow and an arrow."""
    board()
    frame, metal = material("frame", (0.62, 0.36, 0.12)), material("linen", (0.9, 0.88, 0.8))
    for i in range(-4, 5):
        box(frame, (2, 1.2, 1.9), (-1.8 - 2.2 * (i / 4) ** 2 + 2.2, -1.8, 7 + i * 1.15), bevel=0.3)
    box(metal, (10, 1.2, 1.5), (0.4, -2, 7), bevel=0.2)


def tree():
    """A round tree, wide enough to close a gap of two cells with its neighbours."""
    cone(material("bark", (0.20, 0.085, 0.035)), 5, 3.6, 16, (0, 0, 0), sides=12)
    leaf = [material(f"leaves{i}", tuple(c * k for c in LEAVES), 0.7) for i, k in enumerate((0.55, 1.0, 1.4))]
    spots = ((0, 4, 24, 14, 0), (-9, 0, 21, 8, 0), (9, 0, 21, 8, 0), (0, -4, 18, 8.6, 0),
             (-9, -1, 30, 7.4, 1), (8.6, -1, 29, 7.2, 1), (-4.4, -6, 25, 7.4, 1), (5, -6, 23, 7, 1),
             (0, 0, 36, 9.4, 1), (-5, -3, 35, 6.6, 2), (4.6, -4, 32, 6, 2), (-1.4, -4, 41, 5.6, 2))
    for i, (x, y, z, r, tone) in enumerate(spots):
        lump(leaf[tone], (r, r, r * 0.88), (x, y, z), 0.03, i)


def fence():
    """Four cells of a fence; those between its ends are alike."""
    timber = material("rail", (0.55, 0.32, 0.12), 0.7)
    for i in range(4):
        x = i * 16 - 24
        box(timber, (5, 4, 22), (x, 0, 11), bevel=1.0, top=(0.9, 0.9))
        lump(timber, (2.6, 2.2, 2.2), (x, 0, 22), detail=2)
    for z in (8, 16):
        box(timber, (48, 2, 3.4), (0, -0.6, z), bevel=0.8)


def crate():
    """A box of carrots."""
    timber = material("rail", (0.55, 0.32, 0.12), 0.7)
    for z in (2.4, 6.8, 11.2):
        box(timber, (18, 14, 3.8), (0, 7, z), bevel=0.6)
    for x in (-8, 8):
        box(timber, (3, 15, 13.4), (x, 7, 6.8), bevel=0.6)
    carrot, green = material("carrot", (0.85, 0.22, 0.05)), material("leaves", LEAVES)
    for i in range(8):
        x, y = -6 + i % 4 * 4, 4 + i // 4 * 6
        lump(carrot, (2.8, 3.2, 2.8), (x, y, 14), detail=2)
        lump(green, (1.3, 1.3, 1.6), (x + 0.6, y + 1.6, 16.6), detail=1)


def sign():
    """A post with a board that points up the road."""
    timber = material("rail", (0.55, 0.32, 0.12), 0.7)
    box(wood(), (4.4, 4, 28), (0, 0, 14), bevel=0.8)
    box(timber, (25, 2.4, 12), (0, -2.8, 21), bevel=1.0)
    ink = material("dark", (0.03, 0.015, 0.012))
    for z, parts in ((23.4, ((-6, 7), (4, 8))), (18.6, ((-7, 5), (3, 11)))):
        for x, wide in parts:
            box(ink, (wide, 0.6, 1.5), (x, -4.2, z), bevel=0)


def round_wall(look, radius, high, at, thick, blocks):
    """A ring of blocks in two rows."""
    for row in range(2):
        for i in range(blocks):
            angle = math.tau * (i + row / 2) / blocks
            x, y = (radius - thick / 2) * math.cos(angle), (radius - thick / 2) * math.sin(angle)
            box(look, (thick, math.tau * radius / blocks * 0.96, high / 2 - 0.3),
                (at[0] + x, at[1] + y, at[2] + high * (row + 0.5) / 2), (0, 0, math.degrees(angle)), bevel=1.0)


def well():
    """A well with a roof on two posts, and a bucket."""
    base, timber = stone(), wood()
    round_wall(base, 14.5, 15, (0, 14, 0), 4, 12)
    cone(material("deep", (0.02, 0.05, 0.12), 0.1), 11, 11, 1, (0, 14, 3))
    for x in (-13, 13):
        box(timber, (3.4, 3.4, 40), (x, 14, 20), bevel=0.6)
    box(timber, (24, 2, 2), (0, 14, 33), bevel=0.4)
    box(material("rope", (0.75, 0.52, 0.26)), (1.2, 1.2, 12), (0, 14, 27), bevel=0)
    cone(material("rail", (0.55, 0.32, 0.12), 0.7), 3.6, 4.2, 6, (0, 14, 16))
    look = material("tiles0", TILES, 0.5)
    for row in range(3):
        for i in range(-2, 3):
            box(look, (7.5, 8, 2.2), (i * 8, 3 + row * 4.6, 38 + row * 4.2), (33, 0, 0), bevel=1.0)
    box(look, (40, 14, 2), (0, 20.6, 41), (-42, 0, 0), bevel=0.4)
    cone(look, 2.4, 2.4, 40, (-20, 14, 49), (0, 90, 0), bevel=0.4)


def brazier():
    """The great bowl of Emberfall, on three steps, with cold coals."""
    base, edge = stone(), material("edge", (0.55, 0.52, 0.52), 0.7)
    for i, (r, z) in enumerate(((20, 0), (15.5, 4.5), (11, 9))):
        cone(base, r, r - 0.8, 4.5, (0, 15, z), (0, 0, 15), sides=12)
        cone(edge, r + 0.4, r + 0.4, 1.2, (0, 15, z + 3.4), (0, 0, 15), sides=12)
    cone(base, 6.4, 5.4, 9, (0, 15, 13), sides=24)
    cone(base, 6, 16.4, 8, (0, 15, 21), sides=32)
    round_wall(base, 17.6, 6.4, (0, 15, 28), 3.6, 14)
    coal, ember = material("coal", (0.05, 0.03, 0.045)), material("ember", (0.62, 0.07, 0.03))
    cone(coal, 14.4, 14.4, 1, (0, 15, 30))
    chance = random.Random(3)
    for i in range(26):
        turn, far = i * 2.4, 12.5 * math.sqrt(i / 26)
        lump(ember if i % 4 == 0 else coal, (2.4, 2.4, 2.0), (far * math.cos(turn), 15 + far * math.sin(turn), 31.4),
             0.15, chance.randrange(99), detail=1, smooth=False)


def blades(look, spots, high):
    """Grass that leans a little to all sides."""
    chance = random.Random(8)
    for x, y in spots:
        lean = chance.uniform(-20, 20)
        cone(look, 1.3, 0.2, high * chance.uniform(0.8, 1.15), (x, y, 0), (chance.uniform(-6, 12), lean, 0), 6)


def tuft():
    blades(material("blades", (0.22, 0.52, 0.06)), ((-3, 0), (-1.2, -1), (0.8, 0), (2.8, -1), (4.4, 1)), 7)


def flowers(petals, spots):
    stem = material("blades", (0.22, 0.52, 0.06))
    heart = material("heart", (0.95, 0.62, 0.10))
    for x, y in spots:
        cone(stem, 0.8, 0.8, 5, (x, y, 0), sides=6)
        lump(stem, (2.0, 1.6, 1.0), (x + 1, y, 1), detail=2)
        for i in range(5):
            angle = math.tau * i / 5
            lump(petals, (1.5, 1.5, 1.3), (x + 1.7 * math.cos(angle), y - 0.6, 6.4 + 1.7 * math.sin(angle)), detail=2)
        lump(heart, (1.1, 1.1, 1.1), (x, y - 2.0, 6.4), detail=2)


def daisies():
    flowers(material("daisy", (0.95, 0.93, 0.85)), ((-4, 6), (3.4, 1), (-3.4, -4)))


def bells():
    flowers(material("bell", (0.28, 0.62, 0.95)), ((3.6, 6), (-3.6, 1), (3, -4.4)))


def reeds():
    """High grass that goes on in all directions; its middle is cut out."""
    look = [material(f"reeds{i}", tuple(c * k for c in LEAVES), 0.8) for i, k in enumerate((0.12, 0.8, 2.0))]
    deep = 8 / 0.6
    for row in range(-4, 5):
        for i in range(-7, 8):
            x, y = i * 8 + (4 if row % 2 else 0), row * deep
            for side, tone, high in ((-2.2, 1, 11), (2.0, 0, 10), (0, 2, 14)):
                cone(look[tone], 2.5, 0.2, high, (x + side, y, 0), (10, side * 8, 0), 6)


THINGS = {make.__name__: make for make in (house, chimney, inn, shop, bow, tree, fence, crate, sign, well, brazier,
                                           tuft, daisies, bells, reeds)}
