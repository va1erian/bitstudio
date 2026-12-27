"""The Frostmark, the land beyond the sea, put together from the renders of `frost.py`."""

import numpy as np

from core import paste
from kit import Kit, Yard
from palettes import FROST, HARBOUR
from plans_north import COAST as PLAN
from swatch import laid
from village import cells, grounds

GROUND = {
    ".": "open", "*": "open", "n": "open", "I": "open", "H": "open",
    "-": "path", "=": "path", "i": "tall", "W": "woods", "~": "water",
}
PLACES = {"t": "ruin", "H": "saltmere", "s": "sign", "o": "berg"}
# Cells that stay open even if something high is before them.
KEPT = "-H="


def snowfield(kit, area, plan):
    """The ground of an area in the snow: what lies on it, and the planks over water."""
    picture = laid(kit.piece(f"{area}_ground", FROST, dither=0.02), area, plan)
    reeds = kit.piece("cold_reeds", FROST)[8:24, 16:32]
    for x, y in cells(plan, "i"):
        paste(picture, reeds, x * 16, y * 16)
    for x, y in cells(plan, "*"):
        paste(picture, kit.piece("straws", FROST), x * 16, y * 16)
    planks = kit.piece("bridge", FROST)[4:20, :16]
    for x, y in cells(plan, "="):
        paste(picture, planks, x * 16, y * 16)
    return picture


def add_firs(yard, plan, letter):
    """Firs in rows, each between two of the row above, and a young one in a cell that is
    left over. Their shadows would make many more tiles."""
    woods = np.pad(plan == letter, 1)
    for x, y in cells(plan, letter):
        if (x + y) % 2 == 0 and woods[y + 1, x + 2]:
            yard.add(yard.kit.thing("snow_crown", shadow=False), x * 16 + 16, y * 16 + 16)
        elif (x + y) % 2 == 0 or not woods[y + 1, x]:
            yard.add(yard.kit.thing("snow_sapling", shadow=False), x * 16 + 8, y * 16 + 15)


def add_mountains(yard):
    """A peak on every second cell, and lower ones at the back; between them the tower
    of ice."""
    rocks = np.isin(PLAN, ["^", "X"])
    for x, y in cells(PLAN, "^"):
        behind = rocks[y - 1, x]
        if (x + y) % 2 == 0 or not (behind or rocks[y - 1, x - 1] or rocks[y - 1, x + 1]):
            name = ("cold_peak", "cold_peak_other")[(x + y * 2) % 3 % 2] if behind else "cold_crag"
            yard.add(name, x * 16 + 8, y * 16 + 16)
    for x, y in cells(PLAN, "X"):
        yard.add("spire", x * 16 + 8, y * 16 + 16)


def close_covered(ground, plan, things):
    """Closes the cells that are for the most part behind something high."""
    hidden = np.zeros((plan.shape[0] * 16, plan.shape[1] * 16), np.int32)
    for foot, _, x, _, thing in things:
        paste(hidden, thing.dots, x - thing.at[0], foot - thing.at[1])
    for y, x in np.ndindex(plan.shape):
        cell = hidden[y * 16 : y * 16 + 16, x * 16 : x * 16 + 16]
        if (cell > 0).mean() > 0.5 and plan[y, x] not in KEPT:
            ground[y][x] = "closed"


def paint():
    """The stage of the land, and what each cell is."""
    kit = Kit(FROST)
    for name in ("ruin", "saltmere", "sign"):
        kit.piece(name, HARBOUR)
    picture = snowfield(kit, "coast", PLAN)
    for x, y in cells(PLAN, "n"):
        if (x + y) % 2 == 0:
            paste(picture, kit.piece("drift"), x * 16 - 8, y * 16 - 5)
    yard = Yard(kit, picture)
    add_mountains(yard)
    for x, y in cells(PLAN, "T"):
        yard.add("snow_fir", x * 16 + 8, y * 16 + 15)
    for letter, name in PLACES.items():
        for x, y in cells(PLAN, letter):
            yard.add(kit.thing(name, shadow=name != "berg"), x * 16 + 8, y * 16 + 17)
    ground = grounds(PLAN, GROUND)
    close_covered(ground, PLAN, yard.things)
    add_firs(yard, PLAN, "W")
    return yard.show(), ground
