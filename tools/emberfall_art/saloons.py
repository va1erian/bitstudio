"""The rooms of Low Harbour, put together from the renders of `saloon.py` and `room.py`: a
cabin for all houses but one, and the house of the Harbourmaster on the night of her ball."""

import numpy as np

import plans_low
from core import blank, ids
from house import counter
from kit import Kit, Yard
from low import SHADES, laid
from palettes import BELOW, HULLS
from village import cells, grounds

GROUND = {"_": "open", ",": "open", "=": "path", "u": "counter"}
WALL = 48
FLOORS = {".": "parquet", "_": "parquet", "=": "parquet", ",": "dance_floor", "k": "decking", "|": "bulkhead"}
# What stands on the first cell of its letters: how many cells those are wide, and high.
FURNITURE = {
    "P": ("desk", 3, 1), "X": ("strong_safe", 2, 1), "B": ("buffet", 5, 2), "T": ("helm_table", 2, 2), "f": ("folding_screen", 3, 1),
    "O": ("galley_stove", 2, 2), "K": ("bookcase", 2, 1), "h": ("hat_stand", 1, 1), "C": ("crate", 1, 1), "l": ("barrel", 1, 1),
    "i": ("globe", 1, 1),
}
# Where the windows of the ballroom are, whose light is that of the sea, and its chandelier.
WINDOWS = (9 * 16 + 8, 12 * 16 + 8, 18 * 16 - 8, 20 * 16 + 8)
UPPER_WINDOWS = (11 * 16, 14 * 16, 18 * 16)
CANDLES = 15 * 16, 16 * 16


def add_furniture(yard, plan, skipped=""):
    """The things of `FURNITURE`, each at the first of its cells."""
    for letter, (name, wide, high) in FURNITURE.items():
        if letter in skipped:
            continue
        for x, y in cells(plan, letter)[:: wide * high] if high == 1 else cells(plan, letter)[:1]:
            yard.add(name, x * 16 + wide * 8, (y + high) * 16 - 2)


def shaded(kit, plan, picture):
    """The shadow that the walls throw on the floors below them."""
    shade = np.zeros(picture.shape, bool)
    for x, y in cells(plan, "#"):
        if y + 1 < len(plan) and plan[y + 1, x] not in "#|":
            shade[y * 16 + 16 : y * 16 + 20, x * 16 : x * 16 + 16] = True
    kit.dots.darken(picture, shade)
    return picture


class Saloon:
    """The house of the Harbourmaster."""

    @staticmethod
    def paint():
        plan = plans_low.SALOON
        kit = Kit(HULLS, BELOW, shades=SHADES)
        floor = np.where(np.isin(plan, ["|", "#", "="]), plan, "_")
        floor[11:23, 8:22] = ","
        floor[11:23, 23:29] = "k"
        yard = Yard(kit, shaded(kit, plan, laid(kit, floor, FLOORS, {"#": "panelling"})))
        for x in WINDOWS:
            yard.add(kit.thing("sea_window", shadow=False), x, 11 * 16)
        for x in UPPER_WINDOWS:
            yard.add(kit.thing("sea_window", shadow=False), x, 3 * 16)
        add_furniture(yard, plan)
        for x, y in cells(plan, "b")[::3]:
            yard.add("bench_row", x * 16 + 24, y * 16 + 14)
        yard.add(kit.thing("chandelier", shadow=False), *CANDLES, 26)
        return yard.show(), grounds(plan, GROUND)


class Cabin:
    """The inside of any other house."""

    @staticmethod
    def paint():
        plan = plans_low.CABIN
        kit = Kit(HULLS, BELOW, shades=SHADES)
        yard = Yard(kit, shaded(kit, plan, laid(kit, plan, {**FLOORS, "_": "decking", ".": "decking"}, {"#": "cabin_wall"})))
        x, y = cells(plan, "b")[-2]
        yard.add("bed", x * 16 + 16, y * 16 + 15)
        yard.add("shelf", 9 * 16, WALL)
        add_furniture(yard, plan)
        goods = cells(plan, "u")
        x, y = goods[0]
        yard.add(counter(kit, len(goods)), x * 16, y * 16 + 15)
        for name, cell in (("jar", 0), ("book", 2), ("potion", len(goods) - 1)):
            yard.add(name, (x + cell) * 16 + 8, y * 16 + 15, 18)
        return yard.show(), grounds(plan, GROUND)



def gaze():
    """What a guard sees of the floor, on a cell of 16 pixels: every other dot, and more of
    them along its edge, so that the cells are counted easily."""
    y, x = np.indices((16, 16))
    edge = (np.minimum(x, 15 - x) == 1) | (np.minimum(y, 15 - y) == 1)
    out = np.where((x + y) % 2 == 0, ids("ember")[0], blank(16, 16))
    out[edge & (np.minimum(np.minimum(x, 15 - x), np.minimum(y, 15 - y)) == 1)] = ids("gold")[0]
    return out


SALOON, CABIN = Saloon, Cabin
