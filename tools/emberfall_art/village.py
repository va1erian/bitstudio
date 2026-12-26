"""The village of Emberfall, put together from the renders of `yard.py`."""

import numpy as np

from core import paste
from kit import Kit, Thing, Yard, repeated
from palettes import LAND, TOWN
from plans import VILLAGE as PLAN
from swatch import laid

GROUND = {".": "open", "*": "open", "-": "path", "i": "tall", "W": "woods"}
# The cell of the upper left corner of each house, and its sign.
HOUSES = [(2, 1, None), (20, 1, "inn"), (7, 13, "shop"), (20, 13, "bow")]
# What a small thing that grows here and there is, and on how many meadow cells of 16.
GROWTH = {"tuft": 4}


def grounds(plan, meanings):
    """What each cell is; what is not listed is closed."""
    return [[meanings.get(letter, "closed") for letter in row] for row in plan]


def cells(plan, letter):
    """The places (x, y) of a letter."""
    return [(int(x), int(y)) for y, x in np.argwhere(plan == letter)]


def house(piece):
    """A house whose roof repeats a piece 8 pixels wide, and its walls one of 16."""
    left = 8
    roof = piece[:72]
    repeated(roof, left + 32, range(left + 8, left + 104, 8), 8)
    # The windows and the walls beside the door.
    walls = piece[72:]
    repeated(walls, left + 16, [left + 80])
    return piece


def fence(kit, cells_wide):
    """A fence with a post in each cell. All of its middle is the same cell."""
    whole = kit.thing("fence")
    left = 8

    def shorter(picture):
        middle = picture[:, left + 16 : left + 32]
        return np.hstack([picture[:, : left + 16], *[middle] * (cells_wide - 2), picture[:, left + 48 :]])

    return Thing(shorter(whole.dots), shorter(whole.shadow), (left, whole.at[1]))


def meadow(kit, area, plan):
    """The ground of an area, with its high grass and its flowers."""
    picture = laid(kit.piece(f"{area}_ground", LAND, dither=0.02), area)
    reeds = kit.piece("reeds", LAND)[8:24, 16:32]
    for x, y in cells(plan, "i"):
        paste(picture, reeds, x * 16, y * 16)
    for x, y in cells(plan, "*"):
        paste(picture, kit.piece(("daisies", "bells")[(x + y) % 2], LAND), x * 16, y * 16)
    return picture


def paint_ground(kit):
    """Grass, roads and the pond, and what grows there."""
    picture = meadow(kit, "village", PLAN)
    for x, y in cells(PLAN, "."):
        if (x * 7 + y * 11) % 16 < GROWTH["tuft"]:
            paste(picture, kit.piece("tuft"), x * 16, y * 16)
    return picture


def add_trees(yard):
    """Woods of trees in rows, each two cells wide and between two of the row above.

    One stands where its foot and the lower part of its crown are in the woods."""
    woods = np.pad(np.isin(PLAN, ["T", "Y"]), 2, mode="edge")
    height, width = PLAN.shape
    for y in range(height + 2):
        for x in range(-1, width):
            if (x + y) % 2 == 0 and woods[y + 1 : y + 3, x + 2 : x + 4].all():
                yard.add("tree", x * 16 + 16, y * 16 + 14)


def add_houses(yard):
    for x, y, sign in HOUSES:
        middle, foot = x * 16 + 56, y * 16 + 95
        yard.add("house", middle, foot)
        yard.add("chimney", middle + 32, foot, 71)
        if sign:
            yard.add(sign, middle, foot, 35)


def add_props(yard):
    """Fences, crates, and the well, the sign and the brazier."""
    for x, y in cells(PLAN, "F"):
        if PLAN[y, x - 1] != "F":
            long = next(n for n in range(1, 9) if PLAN[y, x + n] != "F")
            yard.add(fence(yard.kit, long), x * 16, y * 16 + 13)
    for x, y in cells(PLAN, "C"):
        yard.add("crate", x * 16 + 8, y * 16 + 13)
    for x, y in cells(PLAN, "s"):
        yard.add("sign", x * 16 + 8, y * 16 + 14)
    for letter, name in (("w", "well"), ("u", "brazier")):
        x, y = cells(PLAN, letter)[-2]
        yard.add(name, x * 16 + 16, y * 16 + 14)


def compose():
    """The village, put together from its pieces, and what each cell is."""
    kit = Kit(TOWN)
    for name in ("tree", "tuft"):
        kit.piece(name, LAND)
    kit.replace("house", house)
    yard = Yard(kit, paint_ground(kit))
    add_houses(yard)
    add_props(yard)
    add_trees(yard)
    return yard, grounds(PLAN, {**GROUND, "D": "door"})


def paint():
    """The stage of the village, and what each cell is."""
    yard, kinds = compose()
    return yard.show(), kinds
