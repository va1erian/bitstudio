"""The city of Emberfall, put together from the renders of `yard.py`."""

import dataclasses

import numpy as np

import pavement
from core import paste
from develop import RENDERS
from kit import Kit, Thing, Yard, repeated
from palettes import LAND, TOWN
from plans import VILLAGE as PLAN
from space import CELL, THINGS
from swatch import laid

GROUND = {".": "open", "*": "open", "-": "path", "i": "tall", "W": "woods"}
# The cell of the upper left corner of each house, its sign, and what it is built like.
HOUSES = [(2, 2, None, "house"), (35, 2, "inn", "house"), (2, 11, "shop", "house"), (35, 11, "pips", "slated"),
          (2, 25, "bow", "house"), (11, 25, None, "slated"), (26, 25, None, "house"), (35, 25, "hammer", "slated")]
# The colours of a roof of slate instead of tiles.
SLATE = {"r0": "ink", "r1": "s1", "r2": "s2", "r3": "s3"}
# Those of a wall that is far away and in the shade.
SHADE = {"s4": "s3", "s3": "s2", "s2": "s1"}
# The keep: how many cells it is wide, and the line of its foot, which is hidden but for its ends.
# From its middle to both sides: its piers, and its windows and how far these are above its foot.
KEEP_WIDE, KEEP_FOOT = 26, 5 * 16 - 1
PIERS = (56, 104)
WINDOWS = [(x, up) for up in (34, 58) for x in (8, 72, 88, 172, 196)]
# The middle of the castle and of the city's south gate, and the lines that they stand on.
GATE, CASTLE_FOOT, WALL_FOOT = 22 * 16, 6 * 16 + 15, 36 * 16 + 15
# The colours of the paving, with the grass between its stones.
STONES = f"{TOWN} g3"
# What stands on the square, by its letter: how far its middle is from the left of its last cell.
FURNITURE = {"f": ("planter", 8), "|": ("standard", 8), "h": ("town_bench", 0), "k": ("woodpile", 0),
             "H": ("side_bench", 8)}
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


def rampart(kit, cells_wide):
    """A wall as long as wanted: all of its cells are the same."""
    middle = kit.piece("rampart")[:, 16:32]
    return Thing(np.hstack([middle] * cells_wide), None, (0, THINGS["rampart"][1][1]))


def courses(first, last):
    """Makes the stones of a tower repeat after 16 lines, between two lines of its picture."""

    def change(piece):
        for line in range(last - 32, first - 1, -16):
            piece[line : line + 16] = piece[last - 16 : last]
        return piece

    return change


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
    picture = laid(kit.piece(f"{area}_ground", LAND, dither=0.02), area, plan)
    reeds = kit.piece("reeds", LAND)[8:24, 16:32]
    for x, y in cells(plan, "i"):
        paste(picture, reeds, x * 16, y * 16)
    for x, y in cells(plan, "*"):
        paste(picture, kit.piece(("daisies", "bells")[(x + y) % 2], LAND), x * 16, y * 16)
    return picture


def pave(kit, picture):
    """The paving of the square and of its street, and the round below the brazier."""
    pavement.demand(RENDERS)
    sheet = kit.piece(pavement.SHEET, STONES, dither=0.02)
    number = {piece: n for n, piece in enumerate(pavement.pieces())}
    for y, x in np.argwhere(pavement.PLAN != "."):
        down, across = divmod(number[pavement.piece_at(x, y)], pavement.ACROSS)
        top, left = (part * pavement.SWATCH + CELL // 2 for part in (down, across))
        column, row = pavement.FIRST
        paste(picture, sheet[top : top + CELL, left : left + CELL], (column + x) * CELL, (row + y) * CELL)
    (wide, high), (x, y) = pavement.ROUND, pavement.MIDDLE
    paste(picture, kit.piece("hearth_round", STONES, dither=0.02), x - wide // 2, y - high // 2)


def paint_ground(kit):
    """Grass, roads and the pond, the paving, and what grows there."""
    picture = meadow(kit, "village", PLAN)
    pave(kit, picture)
    for x, y in cells(PLAN, "g"):
        paste(picture, kit.piece("cabbages", LAND), x * 16, y * 16)
    for x, y in cells(PLAN, "."):
        if (x * 7 + y * 11) % 16 < GROWTH["tuft"]:
            paste(picture, kit.piece("tuft"), x * 16, y * 16)
    return picture


def add_trees(yard, plan):
    """Woods of trees in rows, each two cells wide and between two of the row above.

    One stands where its foot and the lower part of its crown are in the woods."""
    woods = np.pad(np.isin(plan, ["T", "Y"]), 2, mode="edge")
    height, width = plan.shape
    for y in range(height + 2):
        for x in range(-1, width):
            if (x + y) % 2 == 0 and woods[y + 1 : y + 3, x + 2 : x + 4].all():
                yard.add("tree", x * 16 + 16, y * 16 + 14)


def add_houses(yard):
    for x, y, sign, look in HOUSES:
        middle, foot = x * 16 + 56, y * 16 + 95
        yard.add(kit_house(yard.kit, look), middle, foot)
        yard.add("chimney", middle + 32, foot, 71)
        if sign:
            yard.add(sign, middle, foot, 35)


def kit_house(kit, look):
    """A house with one of its roofs; both throw the same shadow."""
    return dataclasses.replace(kit.thing("house"), dots=kit.piece(look))


def hall(kit, cells_wide):
    """The roof of a hall that stands behind a wall: that of a house, but longer."""
    part = kit.piece("house")[:80, 40:48]
    return Thing(np.hstack([part] * (cells_wide * 2)), None, (0, 80))


def keep(kit, cells_wide, high):
    """The wall of the keep, which has two rows of stones of the other walls again and again."""
    foot = THINGS["rampart"][1][1]
    stones = kit.piece("far_rampart")[foot - 32 : foot - 16, 16:32]
    return Thing(np.vstack([np.hstack([stones] * cells_wide)] * -(-high // 16))[-high:], None, (0, high))


def add_keep(yard):
    """The keep behind the castle's front. No picture shows how high it is."""
    kit = yard.kit
    yard.add(keep(kit, KEEP_WIDE, KEEP_FOOT + 1), GATE - KEEP_WIDE * 8, KEEP_FOOT)
    for side in (-1, 1):
        for x in PIERS:
            yard.add(kit.thing("buttress", shadow=False), GATE + side * x, KEEP_FOOT)
        for x, up in WINDOWS:
            yard.add("small_window", GATE + side * x, KEEP_FOOT, up)


def add_castle(yard):
    """The castle, of few pieces: its keep, and before that the walls, four towers and the gate."""
    kit, foot = yard.kit, CASTLE_FOOT
    add_keep(yard)
    yard.add(rampart(kit, 18), GATE - 9 * 16, foot)
    for side in (-1, 1):
        yard.add(kit.thing("great_tower", shadow=False), GATE + side * 136, foot)
        yard.add(kit.thing("bastion", shadow=False), GATE + side * 32, foot)
        for x in (64, 96):
            yard.add("flame_banner", GATE + side * x, foot, 8)
        for up in (32, 72):
            yard.add("small_window", GATE + side * 136, foot, up)
    yard.add("portal", GATE, foot, 0)
    yard.add(kit.thing("gate_arch", shadow=False), GATE, foot)


def add_wall(yard):
    """The wall of the city in the south, and its gate."""
    kit, half = yard.kit, PLAN.shape[1] // 2 - 1
    for x in (0, GATE + 16):
        yard.add(rampart(kit, half), x, WALL_FOOT)
        yard.add("flame_banner", GATE - 48 + x // (GATE + 16) * 96, WALL_FOOT, 8)
    yard.add(kit.thing("gate_arch", shadow=False), GATE, WALL_FOOT)


def add_streets(yard):
    """The stalls of the market, lamps, and what stands before the houses."""
    for x, y in cells(PLAN, "m"):
        if PLAN[y, x - 1] != "m" and PLAN[y - 1, x] != "m":
            yard.add(yard.kit.thing("stall", shadow=False), x * 16 + 24, y * 16 + 30)
    for letter, name in (("L", "lamp"), ("a", "anvil")):
        for x, y in cells(PLAN, letter):
            yard.add(yard.kit.thing(name, shadow=False), x * 16 + 8, y * 16 + 13)


def add_furniture(yard):
    """What stands around the brazier. What is two cells large is put by the last of them."""
    for letter, (name, middle) in FURNITURE.items():
        for x, y in cells(PLAN, letter):
            if letter not in (PLAN[y, x + 1], PLAN[y + 1, x]):
                yard.add(name, x * CELL + middle, y * CELL + 13)


def add_props(yard):
    """Fences, crates, and the well, the sign and the brazier."""
    for x, y in cells(PLAN, "F"):
        if PLAN[y, x - 1] != "F":
            long = next(n for n in range(1, 12) if PLAN[y, x + n] != "F")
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
    kit.recolored("slated", "house", 72, SLATE)
    kit.replace("bastion", courses(44, 76))
    kit.replace("great_tower", courses(0, 116))
    kit.recolored("far_rampart", "rampart", THINGS["rampart"][0][1], SHADE)
    yard = Yard(kit, paint_ground(kit))
    add_houses(yard)
    add_props(yard)
    add_furniture(yard)
    add_castle(yard)
    add_wall(yard)
    add_streets(yard)
    add_trees(yard, PLAN)
    return yard, grounds(PLAN, {**GROUND, "D": "door"})


def paint():
    """The stage of the village, and what each cell is."""
    yard, kinds = compose()
    return yard.show(), kinds
