"""Oster, the town of iron below its pit, and the Slag Road that leads there, put together
from the renders of `smelter.py`."""

import dataclasses

import numpy as np

from cave import enlarged, shade_foot
from cliffs import folded, lay_cliffs
from core import paste, shift
from kit import Kit, Yard
from palettes import FORGED, LAND, PEOPLE, SLAG
from plans_oster import OSTER, SLAG_ROAD
from swatch import laid
from village import cells, grounds, house

GROUND = {".": "open", "-": "path", "S": "path", "J": "path", "o": "open", "i": "tall", "D": "door", "~": "water"}
# What stands on some cells of a letter: the render, how many cells wide and deep it is, and
# whether it has a shadow.
PLACES = {
    "h": ("slag_heap", 3, 2, True), "G": ("slag_fire", 4, 2, True), "w": ("old_wall", 5, 1, True),
    "F": ("furnace", 4, 3, True), "l": ("iron_lamp", 1, 1, False), "m": ("iron_lamp", 1, 1, False), "c": ("ore_cart", 1, 1, True),
    "n": ("ingots", 1, 1, True), "b": ("barrel", 1, 1, False), "a": ("anvil", 1, 1, False),
}
# The upper left cell of each house of the town, and its sign.
HOUSES = [(3, 4, None), (30, 4, "heart"), (4, 22, "inn"), (11, 22, "pips"), (23, 22, "hammer"), (31, 22, None)]
# What a colour of the slag is in a shadow.
SHADES = {"f2": "f1", "f1": "f0", "f0": "ink", "x4": "x3", "x3": "x2", "s3": "j2", "p1": "t1", "t1": "t0"}
# The colours of slag and snow, without those of the sea.
BLACK = "ink f0 f1 f2 t0 x2 x3 x4 z2 z3 z4 z5"
SHIP = f"{LAND} {PEOPLE}"
IN_SLAG = ("slag_heap", "slag_fire", "clinker", "cold_reeds")
# The cliffs have none of the fire, and the barrels are as old as the houses.
CLIFFS = "ink f0 f1 f2 t0 z2 z3 z4 z5"
WOODEN = "ink f0 j2 s3 t0 t1 p1 z3 z5"


@dataclasses.dataclass
class Area:
    """One of the two areas, by its plan and what only it has."""

    plan: np.ndarray
    more: tuple = ()

    def paint(self):
        """The stage of the area, and what each cell is."""
        plan, kit = self.plan, new_kit()
        yard = Yard(kit, paint_ground(kit, plan))
        for letter in PLACES:
            add_places(yard, plan, letter)
        for add in self.more:
            add(yard, plan)
        for x, y in cells(plan, "o"):
            yard.add(kit.thing("clinker", shadow=False), x * 16 + 8, y * 16 + 13)
        return yard.show(), grounds(plan, GROUND)


def new_kit():
    kit = Kit(FORGED, shades=SHADES)
    for name in IN_SLAG:
        kit.piece(name, BLACK)
    for name in ("scarp", "flight"):
        kit.piece(name, CLIFFS)
    for name in ("barrel", "jetty"):
        kit.piece(name, WOODEN)
    kit.replace("iron_house", house)
    return kit


def paint_ground(kit, plan):
    """Snow, cinders, rock and the sea; cliffs, the pier, and what runs from the furnaces."""
    picture = laid(kit.piece("slag_ground", SLAG, dither=0.02), "slag", plan)
    # The pier is half as wide as the jetty of the others.
    grass, planks = kit.piece("cold_reeds", BLACK)[8:24, 16:32], kit.piece("jetty")[:16, 8:24]
    for x, y in cells(plan, "i"):
        paste(picture, grass, x * 16, y * 16)
    for x, y in cells(plan, "J"):
        paste(picture, planks, x * 16, y * 16)
    lay_cliffs(kit, picture, plan)
    cliff = enlarged(plan == "%")
    shade_foot(kit, picture, ~cliff & ~enlarged(np.isin(plan, list("S^"))))
    melt = kit.piece("melt", BLACK, dither=0.02)[16:32]
    for x, y in cells(plan, "*"):
        side = x % 2 * 16 + 16
        # It cools towards both sides.
        paste(picture, melt[:, side : side + 16], x * 16, y * 16)
    pool = enlarged(plan == "*")
    kit.dots.darken(picture, pool & ~(shift(pool, 3, 0) & shift(pool, -3, 0)))
    return picture


def add_places(yard, plan, letter):
    """Everything that has a letter of its own."""
    name, wide, deep, shaded = PLACES[letter]
    for x, y in cells(plan, letter):
        if plan[y - 1, x] != letter and first_of(plan, x, y, letter, wide):
            yard.add(yard.kit.thing(name, shadow=shaded), x * 16 + wide * 8, (y + deep) * 16 - 2)


def first_of(plan, x, y, letter, wide):
    """Whether a thing `wide` cells wide begins at this cell of its letter."""
    run = 0
    while x - run > 0 and plan[y, x - run - 1] == letter:
        run += 1
    return run % wide == 0


def add_town(yard, plan):
    """The houses, and the winding tower that stands over the one with the pit."""
    kit = yard.kit
    for x, y, sign in [*HOUSES, (16, 4, None)]:
        middle, foot = x * 16 + 56, y * 16 + 95
        yard.add("iron_house", middle, foot)
        if (x, y) != (16, 4):
            yard.add("iron_chimney", middle + 32, foot, 71)
        if sign:
            yard.add(sign, middle, foot, 35)
    yard.add(folded(kit, "headframe"), 19 * 16 + 8, 7 * 16)


def add_boat(yard, plan):
    """The king's boat beside the end of the pier, and her plank."""
    x, y = cells(plan, "J")[-1]
    for name, right, up in (("kings_boat", 82, -4), ("plank", 24, 24)):
        yard.kit.piece(name, SHIP)
        yard.add(yard.kit.thing(name, shadow=False), x * 16 + right, y * 16 - up)


ROAD = Area(SLAG_ROAD, (add_boat,))
TOWN = Area(OSTER, (add_town,))
