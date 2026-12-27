"""What the areas in the snow share: the ground, and the woods."""

import numpy as np

from core import paste
from palettes import FROST
from swatch import laid
from village import cells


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


def add_woods(yard, plan, letter):
    """Firs in rows, each between two of the row above, and a young one in a cell that is
    left over. Their shadows would make many more tiles."""
    woods = np.pad(plan == letter, 1)
    for x, y in cells(plan, letter):
        if (x + y) % 2 == 0 and woods[y + 1, x + 2]:
            yard.add(yard.kit.thing("snow_crown", shadow=False), x * 16 + 16, y * 16 + 16)
        elif (x + y) % 2 == 0 or not woods[y + 1, x]:
            yard.add(yard.kit.thing("snow_sapling", shadow=False), x * 16 + 8, y * 16 + 15)
