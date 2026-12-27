"""The models of the rooms of Low Harbour, for Blender's Python: the house of the Harbourmaster
on the night of her ball, and the cabins of everybody else. See `hulls.py`."""

import math

from hulls import bottom, brass, lit, pitch, porthole, rust, sail, timber, warm, wet
from keep import DEEP
from solids import box, cone, lump, material


def velvet(tone=1.0):
    return material(f"velvet{tone:.2f}", tuple(c * tone for c in (0.26, 0.018, 0.045)), 0.9)


def polished(tone=1.0):
    return material(f"polished{tone:.2f}", tuple(c * tone for c in (0.20, 0.075, 0.045)), 0.4)


def pale():
    """Maple, which has been danced on for a hundred years."""
    return material("pale", (0.60, 0.40, 0.23), 0.6)


# ---- Surfaces: they fill a picture whose middle is the origin ----

def panelling():
    """The wall of a saloon, 48 high and repeated after two cells: dark red between posts,
    a line of brass, and boards below."""
    box(velvet(1.0), (200, 2, 80), (0, 6, 0), bevel=0)
    for i in range(-3, 4):
        x = i * 32
        box(polished(1.3), (5.4, 5, 60), (x - 16, 3, 0), bevel=0.8)
        for z in (-8, 21):
            lump(brass(), (3.0, 2.0, 3.0), (x - 16, 0, z), detail=2)
        for side in (-6.5, 6.5):
            box(polished(1.0), (11, 3, 12), (x + side, 3.4, -20), bevel=0.8)
            box(polished(1.6), (7.4, 3.4, 8), (x + side, 3.0, -20), bevel=0.8)
        # A small anchor of gold in the middle of each.
        box(brass(), (1.4, 1, 8), (x, 4.6, 8), bevel=0)
        box(brass(), (6.4, 1, 1.4), (x, 4.6, 10.4), bevel=0)
        for side in (-1, 1):
            box(brass(), (1.4, 1, 4.6), (x + side * 2.2, 4.6, 5.0), (0, side * 60, 0), bevel=0)
    box(polished(1.7), (200, 5, 3), (0, 2.6, -10), bevel=0.5)
    box(brass(), (200, 5.4, 1.4), (0, 2.4, -8), bevel=0.2)
    box(polished(1.2), (200, 7, 7), (0, 2, 26), bevel=0.8)
    box(brass(), (200, 7.4, 1.4), (0, 1.8, 22), bevel=0.2)
    box(pitch(), (200, 6, 4), (0, 2, -29), bevel=0.5)


def cabin_wall():
    """The wall of a cabin, 48 high and repeated after two cells: planks between ribs, and a
    porthole that shows how deep one is."""
    for row in range(12):
        box(timber((0.9, 1.15, 1.0, 1.25)[row % 4]), (200, 3, 5.6), (0, 5, row * 6.2 - 34), bevel=0.5)
    for i in range(-3, 4):
        x = i * 32
        box(timber(0.62), (6, 6, 80), (x - 16, 2, 0), bevel=1.0)
        porthole(x, 6, 6.4, 2.4, wet(2.4))
        lump(wet(3.2), (2.4, 0.8, 1.8), (x - 2, -0.6, 8), detail=2)
    box(timber(1.4), (200, 7, 4), (0, 2, 27), bevel=0.8)
    box(pitch(), (200, 6, 4), (0, 2, -29), bevel=0.5)


def dance_floor():
    """Squares of pale and dark wood, one to a cell, which repeat after two."""
    box(pitch(), (240, 400, 1), (0, 0, -3), bevel=0)
    for row in range(-5, 5):
        for column in range(-4, 4):
            odd = (row + column) % 2
            y = (row + 0.5) * 16 * DEEP
            box(pale() if odd else wet(1.05), (15.5, 16 * DEEP - 0.8, 4), (column * 16 + 8, y, -2), bevel=0.4)
            part = cone(brass() if odd else wet(1.6), 3.2, 3.2, 0.6, (column * 16 + 8, y, 0), sides=4)
            part.scale.y = DEEP


def parquet():
    """The floor of all other rooms: polished planks, which repeat after two cells."""
    box(pitch(), (240, 400, 1), (0, 0, -3), bevel=0)
    for row in range(4):
        tone, joint = (1.0, 1.35, 1.15, 1.5)[row], (4, 20, 12, 28)[row]
        for down in range(-3, 3):
            y = (row + 0.5 + down * 4) * 8 * DEEP
            for across in range(-3, 4):
                box(polished(tone), (31.3, 8 * DEEP - 0.8, 4), (across * 32 + joint, y, -2), bevel=0.4)


def bulkhead():
    """The top of a wall between two rooms, one cell wide, which repeats after 16."""
    box(pitch(), (240, 400, 1), (0, 0, -3), bevel=0)
    for column in range(-4, 4):
        box(polished(0.55), (9, 400, 4), (column * 16 + 8, 0, -1), bevel=0.8)
        for side in (-6.2, 6.2):
            box(timber(1.15), (3, 400, 5), (column * 16 + 8 + side, 0, -1), bevel=0.8)


# ---- In the rooms ----

def sea_window():
    """A window of the ballroom, which looks out into the sea: green light, and a fish that
    looks in."""
    box(brass(), (30, 3, 36), (0, 0, 27), bevel=0.8)
    for row in range(4):
        box(wet((1.2, 1.7, 2.3, 3.0)[row]), (25, 1.6, 7.8), (0, -1.6, 15.6 + row * 7.8), bevel=0)
    for x, z in ((-5, 22), (4, 32)):
        lump(bottom(1.4), (3.6, 0.8, 1.9), (x, -2.4, z), detail=2)
        cone(bottom(1.4), 1.8, 0.2, 3.4, (x + 6, -2.4, z), (0, -90, 0), sides=6)
    for x in (-6, 2):
        for i in range(5):
            box(wet(0.7), (1.4, 0.8, 5), (x + 9 * (x > 0) + math.sin(i * 1.4), -2.2, 14 + i * 3.6), (0, 14 * math.cos(i * 1.4), 0), bevel=0)
    for x in (-4.4, 4.4):
        box(brass(), (1.2, 2, 33), (x, -2.4, 27), bevel=0)
    box(brass(), (26, 2, 1.2), (0, -2.4, 30), bevel=0)
    for side in (-1, 1):
        box(velvet(1.7), (6, 4, 38), (side * 16, -1.4, 26), bevel=1.6, top=(1.2, 1.0))
        box(brass(), (7, 5, 1.6), (side * 16, -2, 20), bevel=0.4)


def chandelier():
    """The wheel of a ship that hangs from the ceiling with eight candles on it."""
    cone(brass(), 0.8, 0.8, 26, (0, 10, 46), sides=8)
    for i in range(32):
        angle = math.tau * i / 32
        box(timber(1.2), (4.4, 3.4, 3), (19 * math.cos(angle), 10 + 19 * math.sin(angle), 42), (0, 0, math.degrees(angle) + 90), bevel=0.4)
    for i in range(8):
        angle = math.tau * (i + 0.5) / 8
        x, y = math.cos(angle), math.sin(angle)
        box(timber(0.9), (40, 2, 2), (0, 10, 42), (0, 0, math.degrees(angle)), bevel=0.3)
        cone(sail(1.0), 1.9, 1.7, 6, (23 * x, 10 + 23 * y, 43), sides=10)
        cone(lit(), 1.9, 0.2, 6, (23 * x, 10 + 23 * y, 49), sides=8)
        lump(warm(), (1.0, 1.0, 1.4), (23 * x, 9 + 23 * y, 50), detail=1)
    lump(brass(), (4.4, 4.4, 3.4), (0, 10, 43), detail=3)


def buffet():
    """A long table with a white cloth, a lobster and a cake as high as a hat, five cells wide."""
    box(sail(1.0), (76, 15, 14), (0, 8, 7), bevel=1.0)
    for i in range(10):
        cone(sail(0.82), 3.4, 1.2, 11, (i * 8 - 36, 0.6, 0.4), sides=8)
    box(bottom(1.0), (77, 1.2, 2), (0, 0.4, 12.6), bevel=0.2)
    for i, x in enumerate((-31, -13, 7, 28)):
        cone(brass(), 7, 7.4, 1.4, (x, 8, 14), sides=20)
    lump(bottom(1.6), (6.4, 3, 2.4), (-31, 7, 17), detail=3)
    for side in (-1, 1):
        lump(bottom(1.6), (2.6, 1.6, 1.8), (-31 + side * 6, 3.4, 17), detail=2)
    for i, r in enumerate((6.4, 4.8, 3.2)):
        cone(sail(1.0), r, r, 5.4, (-13, 8, 15 + i * 5.4), sides=20)
        cone(bottom(1.3), r + 0.4, r + 0.4, 1.1, (-13, 8, 19.4 + i * 5.4), sides=20)
    for i in range(7):
        lump((wet(2.2), bottom(1.4), brass())[i % 3], (2.4, 2.2, 2.4), (7 + (i % 4) * 3 - 4.5, 7 - (i // 4) * 2, 17 + (i // 4) * 3), detail=2)
    for i in range(5):
        cone(wet(2.8), 1.0, 1.7, 5, (20 + i * 4, 6 + (i % 2) * 5, 15), sides=8)


def hat_stand():
    """Where the hats of the guests hang, and at the top one that belongs to nobody."""
    cone(polished(1.4), 7, 5.4, 3, (0, 5, 0), sides=16)
    cone(polished(1.2), 1.7, 1.4, 40, (0, 5, 2), sides=10)
    for side, z, look, band in ((-1, 32, wet(1.3), brass()), (1, 30, bottom(1.1), sail(1.0)), (-1, 18, sail(0.9), bottom(1.2)), (1, 16, timber(1.1), brass())):
        box(brass(), (10, 1.6, 1.6), (side * 4, 4, z - 1), (0, -side * 24, 0), bevel=0.3)
        cone(look, 7.2, 6.8, 1.6, (side * 8, 2, z), sides=20)
        cone(band, 4.6, 4.4, 1.6, (side * 8, 2, z + 1.6), sides=20)
        cone(look, 4.4, 3.8, 4, (side * 8, 2, z + 3.0), sides=20)
    cone(pitch(), 7.6, 7.2, 1.6, (0, 4, 43), sides=20)
    cone(brass(), 4.9, 4.7, 1.8, (0, 4, 44.6), sides=20)
    cone(pitch(), 4.7, 5.0, 6, (0, 4, 46.4), sides=20)


def folding_screen():
    """A screen of sailcloth in three parts, behind which one can stand and be nobody."""
    for i, (x, turn) in enumerate(((-13, 18), (0, -14), (13, 18))):
        box(polished(1.4), (14, 2, 40), (x, 6 + (i % 2) * 2, 20), (0, 0, turn), bevel=0.4)
        box(sail(1.0), (10.6, 2.8, 33), (x, 6 + (i % 2) * 2, 20.4), (0, 0, turn), bevel=0.3)
        lump(wet(1.8), (3.8, 3.4, 5.4), (x, 5 + (i % 2) * 2, 17), detail=2)
        lump(bottom(1.3), (2.4, 3.6, 2.4), (x, 5 + (i % 2) * 2, 27), detail=2)


def strong_safe():
    """The safe: as high as a person, with a wheel, a dial and a small plate."""
    box(wet(0.75), (30, 20, 36), (0, 11, 20), bevel=1.4)
    for side in (-1, 1):
        for y in (3, 18):
            lump(brass(), (2.8, 2.8, 2.6), (side * 12, y, 2), detail=2)
    box(brass(), (25, 2, 30), (0, 1.0, 20), bevel=1.0)
    box(wet(1.0), (22, 2.4, 27), (0, 0.4, 20), bevel=0.8)
    cone(brass(), 5.4, 5.4, 2, (-3.6, -0.6, 22), (90, 0, 0), sides=24)
    cone(pitch(), 3.4, 3.4, 2, (-3.6, -1.6, 22), (90, 0, 0), sides=24)
    for i in range(4):
        box(brass(), (1.4, 1.4, 14), (-3.6, -4.0, 22), (0, i * 45, 0), bevel=0.2)
    box(brass(), (7, 1.6, 3.4), (5, -1, 30), bevel=0.3)
    box(sail(1.0), (5, 1.8, 1.4), (5, -1.4, 30), bevel=0)
    box(pitch(), (31, 21, 1.4), (0, 11, 37.4), bevel=0.5)


def desk():
    """The desk of the Harbourmaster, three cells wide, with a lamp and a lot of paper."""
    box(polished(1.5), (46, 17, 3), (0, 8, 14), bevel=0.8)
    for x in (-17, 17):
        box(polished(1.1), (11, 15, 13), (x, 8, 6.5), bevel=0.6)
        for z in (4, 9):
            box(polished(1.6), (8.4, 1.4, 3.6), (x, 0, z), bevel=0.4)
            lump(brass(), (0.9, 0.9, 0.9), (x, -1, z), detail=1)
    box(velvet(1.3), (24, 12, 0.6), (0, 7, 15.8), bevel=0)
    for i in range(3):
        box(sail(1.0), (8, 9, 0.7 + i), (i * 8 - 8, 7 + (i % 2) * 2, 16.4 + i / 2), (0, 0, i * 13 - 10), bevel=0)
    cone(brass(), 3.4, 1.2, 7, (18, 9, 15.6), sides=12)
    cone(warm(), 5.0, 3.0, 5, (18, 9, 22), sides=16)


def galley_stove():
    """The stove of the kitchen, which came with its own galley."""
    box(pitch(), (30, 18, 20), (0, 10, 12), bevel=1.0)
    box(rust(), (31, 19, 3), (0, 10, 22.4), bevel=0.6)
    box(lit(), (13, 1.4, 7), (-5, 0.6, 10), bevel=0.3)
    for i in range(4):
        box(pitch(), (1, 1.8, 7), (i * 3.4 - 10, 0, 10), bevel=0)
    lump(brass(), (1.2, 1, 1.2), (8, 0.4, 12), detail=1)
    cone(rust(), 3.4, 3.4, 30, (9, 15, 23), sides=12)
    cone(brass(), 6.4, 6.8, 7, (-6, 8, 24), sides=20)
    cone(sail(1.0), 5.6, 5.6, 0.8, (-6, 8, 30.6), sides=20)


def helm_table():
    """The table of Rook: the wheel of a ship with green cloth on it, and dice."""
    cone(polished(1.0), 5, 3.4, 11, (0, 10, 0), sides=12)
    for i in range(8):
        box(timber(1.0), (42, 2.6, 2.4), (0, 10, 12), (0, 0, i * 22.5), bevel=0.6)
    cone(polished(1.5), 17, 17, 3.4, (0, 10, 11), sides=36)
    cone(wet(1.4), 14.6, 14.6, 0.8, (0, 10, 14.4), sides=36)
    for x, y in ((-3, 7), (3, 9), (-7, 13)):
        box(sail(1.0), (3.2, 3.2, 3), (x, y, 16.6), (0, 0, x * 9), bevel=0.4)
    for i in range(4):
        cone(brass(), 1.8, 1.8, 0.9 + i * 0.6, (8 - i * 0.4, 13 - i * 3, 15), sides=10)


def bench_row():
    """A row of chairs for an auction, three cells wide, seen from behind."""
    for i in range(3):
        x = i * 16 - 16
        box(polished(1.4), (11, 9, 2.4), (x, 8, 8), bevel=0.6)
        for side in (-4.6, 4.6):
            box(polished(1.1), (1.8, 1.8, 20), (x + side, 3, 10), bevel=0.3)
        box(velvet(1.8), (9.4, 1.8, 8.4), (x, 3, 15), bevel=0.8)
        box(brass(), (11.4, 2.2, 1.6), (x, 3, 20.4), bevel=0.4)


THINGS = {make.__name__: make for make in (sea_window, chandelier, buffet, hat_stand, folding_screen, strong_safe, desk, galley_stove,
                                           helm_table, bench_row)}
SURFACES = {make.__name__: make for make in (panelling, cabin_wall, dance_floor, parquet, bulkhead)}
