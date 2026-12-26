"""The cave of the wyrm, put together from the renders of `grotto.py`."""

import numpy as np

from core import shift, tiled
from kit import Kit, Yard
from palettes import STONE
from plans_cave import CAVE as PLAN
from swatch import laid
from village import cells, grounds

GROUND = {",": "open", ">": "door", "~": "water"}
# The rock around the rooms, whose dark parts are all as dark as the void.
RIM = "c0 c2 c3 c4 c5"
# On how many cells of the floor of 32 there is each small thing.
SMALL = {"pebbles": 3, "sprouts": 2, "caps": 1}


def enlarged(mask):
    """Cells as pixels."""
    return np.repeat(np.repeat(mask, 16, 0), 16, 1)


def lay_walls(picture, cliff):
    """Walls are three cells high, and begin at the uppermost cell of rock."""
    for y, x in np.argwhere(PLAN == "%"):
        top = y
        while PLAN[top - 1, x] == "%":
            top -= 1
        part, side = (y - top) % 3 * 16, x % 2 * 16
        picture[y * 16 : y * 16 + 16, x * 16 : x * 16 + 16] = cliff[part : part + 16, side : side + 16]


def shade_foot(kit, picture, floor):
    """The floor below a wall and on the right of one lies in the shade."""
    beside = np.zeros(floor.shape, bool)
    for along, down in [(0, n) for n in range(1, 7)] + [(n, 0) for n in range(1, 4)]:
        beside |= shift(~floor, along, down)
    kit.dots.darken(picture, beside & floor)


def paint_ground(kit):
    """The floor, the walls, and the rock around them."""
    height, width = PLAN.shape
    picture = tiled(kit.piece("worn", dither=0.02), width * 16, height * 16).copy()
    void = enlarged(PLAN == "@")
    picture[void] = laid(kit.piece("rim", RIM), "cave", PLAN)[void]
    lake = enlarged(PLAN == "~")
    picture[lake] = laid(kit.piece("shore"), "pool", PLAN)[lake]
    lay_walls(picture, kit.piece("cliff"))
    shade_foot(kit, picture, ~void & ~lake & ~enlarged(PLAN == "%"))
    return picture


def add_small(yard):
    """Pebbles, mushrooms and young crystals here and there."""
    chance = np.random.default_rng(81)
    names = [name for name, many in SMALL.items() for _ in range(many)]
    for x, y in cells(PLAN, ","):
        n = int(chance.integers(0, 32))
        if n < len(names):
            yard.add(names[n], x * 16 + 8, y * 16 + 12)


def paint():
    """The stage of the cave, and what each cell is."""
    kit = Kit(STONE)
    yard = Yard(kit, paint_ground(kit))
    add_small(yard)
    for x, y in cells(PLAN, "X"):
        yard.add("cluster", x * 16 + 8, y * 16 + 15)
    for name, letter in (("altar", "A"), ("stairs", ">")):
        places = cells(PLAN, letter)
        x, y = places[len(places) // 2]
        yard.add(name, x * 16 + 8, y * 16 + 15)
    return yard.show(), grounds(PLAN, GROUND)
