"""Brightholm, a city of glass on terraces above the sea, put together from the renders of
`panes.py` and `terrace.py`. Beyond its edges is nothing, where the game shows the sky."""

import numpy as np

import blends
from core import ids, tiled
from kit import Kit, Thing, Yard, repeated
from palettes import GARDEN, GLAZED
from plans_bright import BRIGHTHOLM as PLAN, LOWER, SHOWN
from space import THINGS
from village import cells, grounds

GROUND = {"-": "open", "=": "path", "_": "path", "D": "door", "@": ""}
# The cell of the upper left corner of each house, and its sign.
HOUSES = [(3, 7, None), (29, 7, "inn"), (3, 21, "shop"), (29, 21, None), (3, 33, "heart"), (15, 33, "pips"), (29, 33, None)]
# What stands on a cell, how far its middle is from the left of it, and whether it has a shadow.
PLACES = {"L": ("prism_lamp", 8, False), "t": ("topiary", 8, True), "h": ("heliostat", 8, True), "f": ("flower_tub", 8, False)}
# What a colour of this city is in a shadow.
SHADES = {"q4": "q3", "q3": "q2", "q2": "q1", "q1": "q0", "u5": "u3", "u4": "u2", "u3": "u1", "u2": "u1", "u1": "u0",
          "gold": "tan", "tan": "u0", "co": "u1"}
# The edge of a terrace at its sides, seen from above.
CURB = "u3 u5 u5 u5 gold u2"
# Above this row the houses of the uppermost terrace have the sky behind them.
BACK = 10
# The middle of the house of the lamp, and the line it stands on.
LAMP, LAMP_FOOT = 20 * 16, 10 * 16 + 15


# These have no colours but those of `GLAZED`; the plants and the signs also need `GARDEN`.
HEWN = ("glass_house", "glass_wing", "lamp_tower", "glass_rail", "newel", "sundial", "prism_lamp", "heliostat", "glass_bench")


def glass_way(kit):
    """The floor of a bridge of glass, two panes by two. On each lies the light of the sky, as a
    corner of the next colour that ends in a dither: a white streak would look stuck on."""
    y, x = np.indices((32, 32))
    down, bright = x % 16 + y % 16, (x // 16 + y // 16) % 2 == 1
    lit = np.clip((np.where(bright, 24, 12) - down) / 4, 0, 1)
    picture = blends.ramp("q2 q3", lit, np.where((x + y) % 2, -0.3, 0.3))
    picture[15::16] = ids("q1")
    picture[:, ::16] = ids("tan")
    return kit.dots.add(picture, np.ones((32, 32, 3)))


def glass_house(piece):
    """A house whose roof and walls repeat a cell or two of themselves."""
    left = 16
    repeated(piece[:58], left + 32, range(left + 16, left + 80, 16))
    repeated(piece[58:], left + 5, [left + 69], 22)
    return piece


def terrace(kit, plan, floor="flagstones", back=BACK):
    """The ground: paving, steps, walls and the floors of glass, and else nothing. Houses
    above the row `back` have the sky behind them."""
    picture = np.zeros((plan.shape[0] * 16, plan.shape[1] * 16), np.int32)
    slabs = tiled(kit.piece(floor, GLAZED, dither=0.0)[32:64, 32:64], picture.shape[1], picture.shape[0])
    steps, way = kit.piece("glass_steps", GLAZED, dither=0.0), glass_way(kit)
    wall = kit.piece("terrace_wall", GLAZED, dither=0.02)
    curb = kit.dots.add(ids(CURB), np.ones((6, 3)))
    for (y, x), letter in np.ndenumerate(plan):
        here = np.s_[y * 16 : y * 16 + 16, x * 16 : x * 16 + 16]
        if letter == "=":
            picture[here] = steps[16:32, 16:32]
        elif letter == "_":
            picture[here] = way[y % 2 * 16 :, x % 2 * 16 :][:16, :16]
        elif letter in "#O":
            row = next(n for n in range(4) if y == n or plan[y - n - 1, x] not in "#O")
            picture[here] = wall[row * 16 :, (x % 2 + 1) * 16 :][:16, :16]
        elif letter in "GHC" and y < back:
            continue
        elif letter != "@":
            picture[here] = slabs[here]
    beyond = np.pad(plan == "@", 1, constant_values=True)
    for x, y in cells(plan, "r"):
        for beside, edge in ((x, slice(0, 6)), (x + 2, slice(10, 16))):
            if beyond[y + 1, beside]:
                picture[y * 16 : y * 16 + 16, x * 16 : x * 16 + 16][:, edge] = curb
    return picture


def railing(kit, plan):
    """The posts and the glass along the edges of the terraces."""
    whole, (left, foot) = kit.piece("glass_rail"), THINGS["glass_rail"][1]
    middle = whole[:, left - 8 : left + 8]
    return [(Thing(middle, None, (0, foot)), x * 16, y * 16 + 14) for x, y in cells(plan, "r")
            if 0 < x < plan.shape[1] - 1 and "r" in (plan[y, x - 1], plan[y, x + 1])]


def add_houses(yard, houses):
    for x, y, sign in houses:
        middle, foot = x * 16 + 56, y * 16 + 95
        yard.add("glass_house", middle, foot)
        if sign:
            yard.add(sign, middle, foot, 40)


def add_lamp_house(yard):
    """The house of the lamp: a tower between two wings, whose middle is repeated."""
    kit = yard.kit
    wing, (left, foot) = kit.piece("glass_wing"), THINGS["glass_wing"][1]
    for first in (11, 22):
        cell = wing[:, left : left + 16]
        yard.add(Thing(np.hstack([cell] * 7), None, (0, foot)), first * 16, LAMP_FOOT)
    yard.add(kit.thing("lamp_tower", shadow=False), LAMP, LAMP_FOOT)


def add_newels(yard, plan):
    """A post on both sides of each flight of steps."""
    for x, y in cells(plan, "="):
        if y + 1 == len(plan) or plan[y + 1, x] != "=":
            for beside, edge in ((x - 1, x * 16 - 2), (x + 1, x * 16 + 18)):
                if plan[y, beside] == "#":
                    yard.add(yard.kit.thing("newel", shadow=False), edge, y * 16 + 14)


def add_places(yard, plan):
    """What stands in the streets."""
    for letter, (name, middle, shaded) in PLACES.items():
        for x, y in cells(plan, letter):
            yard.add(yard.kit.thing(name, shadow=shaded), x * 16 + middle, y * 16 + 14)
    for x, y in cells(plan, "k"):
        yard.add("glass_bench", x * 16 + 8, y * 16 + 13)
    for letter, name, middle in (("S", "sundial", 32), ("P", "parasols", 24)):
        for x, y in cells(plan, letter)[:1]:
            yard.add(name, x * 16 + middle, y * 16 + 30)


def paint():
    """The stage of the city, and what each cell is. The lowest terrace is there twice: in
    the shade of the others, and in the light."""
    kit = Kit(GLAZED, GARDEN, shades=SHADES)
    for name in HEWN:
        kit.piece(name, GLAZED, dither=0.0)
    kit.replace("glass_house", glass_house)
    plan = np.vstack([PLAN, PLAN[LOWER]])
    yard = Yard(kit, terrace(kit, plan))
    down = SHOWN - LOWER.start
    add_houses(yard, HOUSES + [(x, y + down, sign) for x, y, sign in HOUSES if y >= LOWER.start])
    for thing in railing(kit, plan):
        yard.add(*thing)
    add_lamp_house(yard)
    add_newels(yard, plan)
    add_places(yard, plan)
    stage = yard.show()
    shade = np.zeros(stage.ground.shape, bool)
    shade[LOWER.start * 16 : LOWER.stop * 16] = True
    for picture in (stage.ground, stage.picture):
        kit.dots.darken(picture, shade)
    return stage, covered(stage, grounds(plan, GROUND))


def covered(stage, kinds):
    """Cells of the sky that something is painted in are closed, so that they are drawn."""
    for y, row in enumerate(kinds):
        for x, kind in enumerate(row):
            if not kind and (stage.picture[y * 16 : y * 16 + 16, x * 16 : x * 16 + 16] > 0).any():
                row[x] = "closed"
    return kinds
