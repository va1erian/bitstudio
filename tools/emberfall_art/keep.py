"""The models of the inside of the castle, for Blender's Python: see `yard.py`.

All fires are out: candles have a black wick, and the hearth has only ash.
"""

import math

from room import linen, oak
from solids import box, cone, lump, material

DEEP = 1 / 0.6


def pale(tone=1.0):
    """Hewn stone, lighter or darker."""
    return material(f"hewn{tone}", tuple(c * tone for c in (0.40, 0.375, 0.39)), 0.85)


def gold():
    return material("gilt", (0.95, 0.62, 0.13), 0.35)


def velvet():
    return material("velvet", (0.62, 0.05, 0.05), 0.95)


def fold():
    return material("fold", (0.165, 0.010, 0.034), 0.95)


def shade():
    return material("shade", (0.012, 0.008, 0.018), 0.9)


def iron():
    return material("iron", (0.13, 0.12, 0.17), 0.5)


def azure():
    return material("azure", (0.025, 0.075, 0.30), 0.9)


def steel():
    return material("steel", (0.46, 0.45, 0.50), 0.35)


def flame(look, x, y, z, size):
    """The flame of Emberfall as a flat sign: a drop with a point, `size` wide."""
    lump(look, (size * 0.5, 0.6, size * 0.48), (x, y, z + size * 0.5))
    cone(look, size * 0.46, 0.1, size * 1.2, (x, y, z + size * 0.62)).scale.y = 0.12


# ---- The throne room ----

def throne():
    """A high seat with red cushions between golden posts, 40 pixels wide."""
    frame, cloth, base = gold(), velvet(), pale(0.9)
    box(base, (44, 22, 5), (0, 11, 2.5), bevel=0.8)
    box(frame, (34, 5, 46), (0, 18, 28), bevel=1.0)
    box(cloth, (25, 3, 36), (0, 15.2, 30), bevel=2.0)
    for x in (-6.4, 0, 6.4):
        for z in (24, 33, 42):
            lump(frame, (0.9, 0.8, 0.9), (x, 13.4, z), detail=2)
    # The top of the back is a gable with the flame on it.
    box(frame, (38, 6, 5), (0, 18, 51), bevel=1.0)
    cone(frame, 13, 9, 6, (0, 18, 53), sides=4).scale.y = 0.3
    flame(material("gem", (0.70, 0.04, 0.03), 0.3), 0, 14.6, 51, 7)
    for side in (-1, 1):
        box(frame, (5, 6, 58), (side * 17, 18, 29), bevel=1.0)
        lump(frame, (3.6, 3.6, 3.8), (side * 17, 18, 60.5))
        # Arms with a round end.
        box(frame, (6, 17, 4), (side * 15.6, 9, 20), bevel=1.0)
        box(frame, (5, 4, 18), (side * 15.6, 2.6, 10), bevel=0.8)
        lump(frame, (3.8, 3.4, 3.4), (side * 15.6, 1.4, 20))
    box(frame, (28, 14, 8), (0, 9, 8), bevel=0.8)
    box(cloth, (25, 14, 5), (0, 8.6, 14), bevel=2.0)


def hanging():
    """A red cloth behind the throne, 56 wide, that hangs from a golden rod."""
    box(velvet(), (52, 1.6, 66), (0, -0.4, 41), bevel=0.4)
    dark = fold()
    for i in range(7):
        cone(dark, 1.3, 1.3, 64, (-24 + i * 8, -0.7, 9), sides=10)
    for x in (-24.6, 24.6):
        box(gold(), (2.6, 2.4, 66), (x, -0.8, 41), bevel=0.3)
    box(gold(), (52, 2.4, 3.6), (0, -0.8, 9.4), bevel=0.3)
    cone(gold(), 2.0, 2.0, 58, (-29, -2, 75), (0, 90, 0), sides=14)
    for x in (-29, 29):
        lump(gold(), (3, 3, 3), (x, -2, 75))


def tall_window():
    """A pointed window of coloured glass between posts of stone, 24 wide."""
    frame, lead = pale(1.35), shade()
    box(lead, (19, 2, 52), (0, -0.4, 35), bevel=0)
    for side in (-1, 1):
        box(frame, (3.4, 4, 48), (side * 10.4, -1, 33), bevel=0.8)
        box(frame, (3.6, 4, 14), (side * 5.8, -1, 61.4), (0, side * -47, 0), bevel=0.8)
    box(frame, (27, 7, 4), (0, -2, 8), bevel=0.8)
    glass = [material(f"glass{i}", color, 0.3) for i, color in enumerate(
        ((0.045, 0.12, 0.42), (0.09, 0.36, 0.72), (0.32, 0.74, 0.95), (0.85, 0.09, 0.07), (0.98, 0.64, 0.14)))]
    for row in range(6):
        for column, x in enumerate((-5.6, 0, 5.6)):
            if row == 5 and column != 1:
                continue
            pane = 0 if (row + column) % 2 else 1
            box(glass[pane], (4.7, 1, 6.6), (x, -1.8, 14 + row * 7.8), bevel=0)
    # A flame in the glass: the only one that still burns.
    for look, size, up in ((3, 6.6, 26), (4, 4.2, 26.6), (2, 1.8, 27.4)):
        flame(glass[look], 0, -2.4 - (6.6 - size) * 0.3, up - size * 0.5, size * 2)


def banner():
    """A blue banner with the golden flame, which ends in two points, 16 wide."""
    cloth = azure()
    box(cloth, (15, 1.4, 34), (0, -0.6, 36), bevel=0.2)
    for side in (-1, 1):
        box(cloth, (7.5, 1.4, 12), (side * 3.75, -0.6, 14), bevel=0, top=(1.0, 1.0))
        tip = cone(cloth, 5.3, 0.1, 7, (side * 3.75, -0.6, 8.4), (180, 0, 45), sides=4)
        tip.scale.y = 1.0
        box(gold(), (1.5, 1.8, 44), (side * 6.9, -1.0, 31), bevel=0)
    flame(gold(), 0, -1.6, 27, 9)
    flame(velvet(), 0, -2.4, 28, 4.6)
    cone(gold(), 1.5, 1.5, 20, (-10, -1.8, 54), (0, 90, 0), sides=12)
    for x in (-10, 10):
        lump(gold(), (2.0, 2.0, 2.0), (x, -1.8, 54))


def candle(x, y, z, high):
    """A candle that is out, with a drop of wax at its side."""
    wax = linen()
    cone(wax, 1.7, 1.6, high, (x, y, z), sides=14)
    lump(wax, (0.9, 0.9, 1.8), (x + 1.4, y - 0.8, z + high * 0.6), detail=2)
    cone(shade(), 0.6, 0.5, 2.4, (x, y, z + high), sides=8)


def candelabra():
    """Five cold candles on a golden stand, higher than somebody."""
    look = gold()
    cone(look, 7, 4.6, 3, (0, 6, 0))
    cone(look, 1.7, 1.4, 38, (0, 6, 2), sides=14)
    for z in (12, 25):
        lump(look, (2.8, 2.8, 2.0), (0, 6, z))
    for x, z in ((-12, 34), (-6, 31), (6, 31), (12, 34)):
        cone(look, 3.0, 3.2, 1.6, (x, 6, z), sides=14)
        candle(x, 6, z + 1.6, 9)
    for x in (-9, -3, 3, 9):
        box(look, (7.4, 1.8, 1.8), (x, 6, 32 if abs(x) > 5 else 30), (0, -20 if x > 5 else 20 if x < -5 else 0, 0), bevel=0.4)
    cone(look, 3.4, 3.6, 1.6, (0, 6, 39), sides=14)
    candle(0, 6, 40.6, 10)


# ---- The hall ----

def pillar():
    """A pillar as high as the wall, on a square foot of 16 pixels. It is slim, so that
    whoever stands behind it is seen on both sides."""
    for size, z, high, tone in ((16, 2, 4, 0.9), (13.6, 5.4, 3, 1.1)):
        box(pale(tone), (size, size * 0.8, high), (0, 6.5, z), bevel=0.7)
    cone(pale(1.2), 6.2, 5.4, 3, (0, 6.5, 7), sides=28)
    for part in range(4):
        cone(pale(1.0 if part % 2 else 1.1), 5.0, 4.8, 12.6, (0, 6.5, 10 + part * 13), sides=28, bevel=0.4)
    cone(gold(), 5.7, 5.7, 2.2, (0, 6.5, 60), sides=28)
    cone(pale(1.1), 5.0, 7, 6, (0, 6.5, 62), sides=28)
    box(pale(1.3), (16, 13, 5), (0, 6.5, 70), bevel=0.8)


def arch():
    """What is above a way through a wall of 60 high and 48 wide."""
    look = pale(1.0)
    box(look, (48, 7, 12), (0, 4, 49), bevel=0)
    for i in range(6):
        box(pale(1.35), (7.6, 9, 9.4), (i * 8 - 20, 4, 55.4), bevel=1.0)
    # Wedge-shaped stones along a flat curve.
    for i in range(9):
        angle = math.radians(180 - i * 22.5)
        x, z = 21.4 * math.cos(angle), 32 + 13 * math.sin(angle)
        box(pale(1.5 if i % 2 else 1.2), (8.6, 9, 6), (x, 0, z), (0, 90 - math.degrees(angle), 0), bevel=0.8)
    for side in (-1, 1):
        for i, wide in enumerate((3, 6, 10, 15)):
            box(look, (wide, 7, 3.2), (side * (24 - wide / 2), 4, 33 + i * 3), bevel=0)
    box(gold(), (9, 9.6, 10), (0, -0.6, 45.6), bevel=1.2, top=(1.25, 1.0))
    flame(material("gem", (0.70, 0.04, 0.03), 0.3), 0, -5.8, 41.4, 5)


def sconce():
    """A torch in a ring on the wall, black at its end."""
    box(gold(), (7, 2, 10), (0, -0.6, 22), bevel=0.6)
    cone(oak(), 1.9, 2.2, 20, (0, -4, 13), (8, 0, 0), sides=12)
    cone(gold(), 4.2, 4.6, 3, (0, -5, 25), sides=14)
    lump(shade(), (2.8, 2.6, 3.4), (0, -7, 34), 0.12, 3, 2)


def portrait():
    """King Aldric when he was young, or so the painter said: in a heavy golden frame."""
    box(gold(), (26, 3, 36), (0, 0, 32), bevel=1.2)
    box(material("canvas", (0.10, 0.09, 0.14), 0.9), (20, 1, 29), (0, -1.4, 32), bevel=0)
    skin = material("cheek", (0.86, 0.44, 0.24), 0.8)
    lump(velvet(), (8.4, 0.9, 9), (0, -1.6, 20.6))
    box(gold(), (20, 2.6, 3), (0, -1.6, 17), bevel=0.5)
    lump(skin, (4.6, 1.0, 5.4), (0, -2.0, 33))
    lump(material("locks", (0.24, 0.09, 0.04), 0.9), (5.4, 0.8, 5.0), (0, -1.8, 35.6))
    lump(skin, (3.8, 1.1, 4.0), (0, -2.3, 32.4))
    for x in (-1.7, 1.7):
        box(shade(), (1.2, 0.8, 1.8), (x, -3.4, 33), bevel=0)
    box(gold(), (9, 1.4, 2.6), (0, -2.8, 40), bevel=0.3)
    for x in (-3.6, 0, 3.6):
        cone(gold(), 1.3, 0.1, 3.6, (x, -2.8, 41), sides=8)


# ---- The rooms beside it ----

def bookcase():
    """Four rows of books, 48 pixels wide and as high as the wall."""
    look, back = oak(), material("back", (0.09, 0.035, 0.02))
    box(back, (46, 1, 56), (0, 0, 28), bevel=0)
    for x in (-23, 0, 23):
        box(look, (3, 8, 57), (x, -2.8, 28.5), bevel=0.6)
    for z in (2, 15, 28, 41, 56):
        box(look, (48, 9, 2.6), (0, -3, z), bevel=0.6)
    spines = [material(f"spine{i}", color, 0.7) for i, color in enumerate(
        ((0.62, 0.07, 0.04), (0.60, 0.36, 0.12), (0.20, 0.18, 0.24), (0.72, 0.66, 0.52), (0.36, 0.05, 0.06)))]
    tall = (9.6, 8, 10, 8.8)
    for row, z in enumerate((3.4, 16.4, 29.4, 42.4)):
        for i in range(10):
            # Here and there a book is lent.
            if (i * 3 + row * 5) % 11 == 0:
                continue
            x = -19.4 + (i % 5) * 4 + (i // 5) * 23
            high = tall[(i + row * 2) % 4]
            box(spines[(i * 2 + row * 3) % 5], (3.6, 5, high), (x, -3.6, z + high / 2), bevel=0.5)


def long_table():
    """A table of three cells with a cloth of its own colour along the middle."""
    top = material("top", (0.66, 0.40, 0.16), 0.4)
    for x in (-20, 20):
        box(oak(), (4, 4, 14), (x, 2, 7), bevel=0.6)
    box(material("back", (0.09, 0.035, 0.02)), (38, 12, 5), (0, 10, 11), bevel=0)
    box(top, (48, 24, 3.4), (0, 12, 15.6), bevel=1.0)


def globe():
    """The world, as far as anybody has been, on a stand."""
    cone(oak(), 6, 2, 6, (0, 6, 0))
    cone(oak(), 1.6, 1.6, 8, (0, 6, 5), sides=12)
    lump(material("sea", (0.30, 0.29, 0.36), 0.4), (8.4, 8.4, 8.4), (0, 6, 20))
    land = material("land", (0.60, 0.36, 0.14), 0.7)
    for x, y, z, r in ((-3.4, -0.4, 22, 3.4), (3.6, -0.2, 18, 3.0), (1, 0.6, 26, 2.4)):
        lump(land, (r * 1.3, 2.0, r), (x, y, z), 0.15, 4, 2)
    ring = cone(material("brass", (0.9, 0.6, 0.12), 0.3), 10, 10, 1.4, (0, 6, 20), (90, 0, 20), sides=28)
    ring.scale.y = 1


def cold_hearth():
    """The hearth of the kitchen, 64 pixels wide: a kettle over ash."""
    base = pale(0.85)
    box(material("soot", (0.03, 0.02, 0.03)), (42, 6, 40), (0, -1, 20), bevel=0)
    for row in range(7):
        for i in range(9):
            x = -32 + i * 8 + (4 if row % 2 else 0)
            if row < 5 and abs(x) < 19 or abs(x) > 30:
                continue
            box(base, (7.6, 10, 7.4), (x, -4, 4 + row * 7.8), bevel=1.0)
    box(pale(1.4), (66, 16, 4.6), (0, -6, 43), bevel=1.0)
    box(base, (60, 18, 2.4), (0, -9, 1.2), bevel=0.8)
    lump(pale(0.7), (15, 5, 3.4), (0, -9, 2.4), 0.12, 5, 3)
    for x, turn in ((-5, 14), (5, -14)):
        cone(material("char", (0.05, 0.025, 0.025), 0.9), 2.2, 2.2, 18, (x - 9, -10, 5), (0, 90, turn), sides=10)
    cone(iron(), 0.8, 0.8, 14, (0, -7, 27), sides=8)
    lump(iron(), (9, 7, 8), (0, -7, 20))
    cone(steel(), 8.4, 8.8, 2.2, (0, -7, 25), sides=20)


def armour():
    """A suit of armour on a stand, with nobody in it."""
    look, dark = steel(), iron()
    cone(oak(), 8, 7, 3, (0, 7, 0), sides=20)
    for side in (-1, 1):
        cone(look, 2.6, 3.0, 14, (side * 3.4, 7, 3), sides=14)
        lump(look, (3.0, 3.0, 2.6), (side * 3.4, 6, 11))
        lump(look, (4.2, 4.2, 3.8), (side * 8.6, 7, 32))
        cone(look, 2.2, 2.6, 13, (side * 9.4, 6, 18), sides=14)
    cone(look, 6.4, 8.0, 14, (0, 7, 18), sides=20).scale.y = 0.8
    cone(dark, 7.0, 6.6, 3, (0, 7, 16), sides=20).scale.y = 0.8
    lump(look, (5.6, 5.4, 6.4), (0, 7, 41))
    box(shade(), (7.6, 1.6, 1.8), (0, 1.8, 41), bevel=0.2)
    box(shade(), (1.4, 1.6, 5), (0, 1.8, 38.6), bevel=0.2)
    lump(material("plume", (0.62, 0.07, 0.04), 0.9), (2.0, 5.4, 4.4), (0, 8, 48.6))


def weapons():
    """Swords, a shield and spears on the wall, 48 wide."""
    for z in (20, 44):
        box(oak(), (48, 3, 3), (0, -0.6, z), bevel=0.6)
    for x in (-20, -13):
        box(steel(), (2.8, 1.4, 25), (x, -2.4, 33), bevel=0.4)
        box(material("brass", (0.9, 0.6, 0.12), 0.3), (7, 2, 2.2), (x, -2.8, 45), bevel=0.4)
        box(oak(), (2, 2, 6), (x, -2.8, 49), bevel=0.4)
    for x in (15, 21):
        cone(oak(), 1.2, 1.2, 40, (x, -2.6, 10), sides=10)
        cone(steel(), 2.6, 0.2, 8, (x, -2.6, 49), sides=4)
    cone(steel(), 9.4, 9.4, 2, (0, -2, 33), (90, 0, 0), sides=28)
    cone(material("plume", (0.62, 0.07, 0.04), 0.9), 7.2, 7.2, 2, (0, -3, 33), (90, 0, 0), sides=28)
    lump(steel(), (3, 2, 3), (0, -4.4, 33))


THINGS = {make.__name__: make for make in (
    throne, hanging, tall_window, banner, candelabra, pillar, arch, sconce, portrait, bookcase, long_table, globe,
    cold_hearth, armour, weapons)}


# ---- Surfaces: they fill a picture whose middle is the origin ----

def flags():
    """A floor of slabs, dark and light in turn, that repeats after 32 by 32."""
    for row in range(-4, 4):
        for column in range(-4, 4):
            tone = 0.29 if (row + column) % 2 else 0.41
            tone *= 1.06 if (row * 2 + column) % 4 == 0 else 1.0
            slab(column, row, pale(round(tone, 3)))


def slab(column, row, look, up=0.0):
    deep = 16 * DEEP
    box(look, (15.4, deep - 1.2, 4), (column * 16 + 8, (row + 0.5) * deep, up - 2), bevel=0.9)


def flags_lit():
    """The same slabs in the light of a window."""
    for row in range(-4, 4):
        for column in range(-4, 4):
            slab(column, row, pale(0.62 if (row + column) % 2 else 0.86))


def ashlar():
    """A wall of blocks, 48 high under a crown of lighter stones. It repeats after 32,
    and its courses after 16."""
    box(shade(), (200, 2, 70), (0, 6, 0), bevel=0)
    tones = (0.80, 0.98, 0.88, 1.06)
    for row in range(5):
        for i in range(-4, 5):
            x = i * 16 + (8 if row % 2 else 0)
            box(pale(tones[(i % 2) + row % 2 * 2]), (15.4, 6, 9.4), (x, 2, -25 + row * 10), bevel=1.0)
    box(pale(0.75), (200, 9, 8), (0, 1, -26.4), bevel=1.0)
    box(pale(1.1), (200, 9, 3), (0, 1, 17), bevel=0.8)
    for i in range(-8, 8):
        box(pale(1.35), (7.6, 12, 10), (i * 8 + 4, -1, 25.4), bevel=1.0)


def coping():
    """The top of a wall that goes north: stones of 8 pixels."""
    for column in range(-3, 3):
        for row in range(-3, 3):
            box(pale(1.1), (7.6, 8 * DEEP - 0.8, 6), (column * 8 + 4, (row + 0.5) * 8 * DEEP, 0), bevel=1.0)


def carpet(up=0.0, north=70.0, south=-70.0):
    """A red carpet of 48 pixels with golden borders, which repeats after 16."""
    long, middle = north - south, (north + south) / 2
    box(velvet(), (48, long, 1), (0, middle, up), bevel=0)
    dark = fold()
    box(dark, (32, long, 1), (0, middle, up + 0.2), bevel=0)
    for side in (-1, 1):
        box(gold(), (2, long, 1), (side * 21, middle, up + 0.5), bevel=0)
        box(gold(), (1.1, long, 1), (side * 16.5, middle, up + 0.5), bevel=0)
    for row in range(-4, 5):
        y = (row + 0.5) * 16 * DEEP
        if south < y - 8 and y + 8 < north:
            for size, look, high in ((7.4, velvet(), 0.6), (3.6, gold(), 0.9)):
                lozenge(look, size, y, up + high)


def lozenge(look, size, y, up):
    part = cone(look, size, size, 0.6, (0, y, up), sides=4)
    part.scale.y = DEEP


def runner():
    carpet()


def steps(top, side):
    """Two steps around a dais, in a picture of 80 by 80 pixels."""
    south = -40 * DEEP
    for level, tone in ((0, 0.62), (1, 0.9)):
        inset = level * 6
        box(pale(tone), (80 - 2 * inset, 200, 5), (0, south + inset * DEEP + 100, 2.5 + level * 5), bevel=0.7)
    # Light slabs, whose joints are where those of the cells are.
    for column in range(-2, 2):
        for row in range(-2, 5):
            box(top, (15.6, 16 * DEEP - 0.8, 1), (column * 16 + 8, (row + 0.5) * 16 * DEEP + 8, 10.4), bevel=0.4)
    box(side, (64, 1, 1), (0, south + 6 * DEEP + 0.8, 10.2), bevel=0)


def dais():
    steps(pale(1.25), pale(1.5))


def dais_carpet():
    """The same steps under the carpet, in the middle of the picture."""
    dais()
    south = -40 * DEEP
    carpet(10.8, 100, south + 6 * DEEP - 0.6)
    tread = south + 3 * DEEP
    for look, wide, forward in ((velvet(), 48, 0), (fold(), 32, 0.2)):
        box(look, (wide, 6 * DEEP + 1.2, 1), (0, tread, 5.4 + forward), bevel=0)
        box(look, (wide, 1, 5.4), (0, south - 0.4 - forward, 2.7), bevel=0)
        box(look, (wide, 1, 5.4), (0, south + 6 * DEEP - 0.8 - forward, 8), bevel=0)
    for side in (-1, 1):
        for x, wide in ((21, 2), (16.5, 1.1)):
            box(gold(), (wide, 6 * DEEP + 1.4, 1), (side * x, tread, 6), bevel=0)
            box(gold(), (wide, 1, 5.4), (side * x, south - 0.9, 2.7), bevel=0)
            box(gold(), (wide, 1, 5.4), (side * x, south + 6 * DEEP - 1.4, 8), bevel=0)


SURFACES = {make.__name__: make for make in (flags, flags_lit, ashlar, coping, runner, dais, dais_carpet)}
