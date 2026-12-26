"""The land between the village and the cave, put together from the renders of `land.py`."""

import numpy as np

from core import paste
from kit import Kit, Yard
from palettes import LAND, TOWN
from plans import WORLD as PLAN
from village import cells, grounds, meadow

GROUND = {
    ".": "open", "*": "open", "n": "open", ":": "open", "V": "open", "O": "open",
    "-": "path", "=": "path", "i": "tall", "W": "woods",
}
PLACES = {"O": "cave_mouth", "V": "hamlet", "u": "shrine", "s": "sign"}
# Cells that stay open even if something high is before them.
KEPT = "-VO="


def paint_ground(kit):
    """The land and the sea, with what one walks over."""
    picture = meadow(kit, "world", PLAN)
    planks = kit.piece("bridge", LAND)[4:20, :16]
    for x, y in cells(PLAN, "="):
        paste(picture, planks, x * 16, y * 16)
    hill = kit.piece("hill")
    for x, y in cells(PLAN, "n"):
        if (x + y) % 2 == 0:
            paste(picture, hill, x * 16 - 8, y * 16 - 5)
    return picture


def add_woods(yard, kit):
    """Crowns in rows, each between two of the row above. Two cells have one crown, and
    a cell that is left over a small one. Their shadows would make many more tiles."""
    woods = np.pad(PLAN == "W", 1)
    for y, x in np.argwhere(PLAN == "W"):
        if (x + y) % 2 == 0 and woods[y + 1, x + 2]:
            yard.add(kit.thing("crown", shadow=False), x * 16 + 16, y * 16 + 17)
        elif (x + y) % 2 == 0 or not woods[y + 1, x]:
            yard.add(kit.thing("sapling", shadow=False), x * 16 + 8, y * 16 + 15)


def add_mountains(yard):
    """A peak on every second cell, and lower ones at the back."""
    rocks = PLAN == "^"
    for x, y in cells(PLAN, "^"):
        behind = rocks[y - 1, x]
        if (x + y) % 2 == 0 or not (behind or rocks[y - 1, x - 1] or rocks[y - 1, x + 1]):
            name = ("peak", "peak_other")[(x + y * 2) % 3 % 2] if behind else "crag"
            yard.add(name, x * 16 + 8, y * 16 + 16)


def close_covered(ground, things):
    """Closes the cells that are for the most part behind something high."""
    hidden = np.zeros((PLAN.shape[0] * 16, PLAN.shape[1] * 16), np.int32)
    for foot, _, x, _, thing in things:
        paste(hidden, thing.dots, x - thing.at[0], foot - thing.at[1])
    for y, x in np.ndindex(PLAN.shape):
        cell = hidden[y * 16 : y * 16 + 16, x * 16 : x * 16 + 16]
        if (cell > 0).mean() > 0.5 and PLAN[y, x] not in KEPT:
            ground[y][x] = "closed"


def paint():
    """The stage of the land, and what each cell is."""
    kit = Kit(LAND)
    for name in ("cave_mouth", "hamlet", "shrine", "sign"):
        kit.piece(name, TOWN)
    yard = Yard(kit, paint_ground(kit))
    add_mountains(yard)
    for x, y in cells(PLAN, "T"):
        yard.add("fir", x * 16 + 8, y * 16 + 15)
    for letter, name in PLACES.items():
        for x, y in cells(PLAN, letter):
            yard.add(name, x * 16 + 8, y * 16 + 17)
    ground = grounds(PLAN, GROUND)
    close_covered(ground, yard.things)
    add_woods(yard, kit)
    return yard.show(), ground
