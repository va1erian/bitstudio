"""Low Harbour, a city below the sea behind its wall, put together from the renders of
`hulls.py` and `flotsam.py`."""

import numpy as np

from core import tiled
from kit import Kit, Thing, Yard, repeated
from palettes import BELOW, HULLS
from plans_low import LOW_HARBOUR as PLAN
from space import THINGS
from village import cells, grounds

GROUND = {".": "open", "-": "path", "w": "open", "=": "path", "D": "door", "~": "water"}
# The cell of the upper left corner of each house, and its sign.
HOUSES = [(3, 20, "inn"), (11, 20, "shop"), (26, 20, "pips"), (34, 20, None), (6, 28, None), (29, 28, None)]
# What stands on a cell, how far its middle is from the left of it, and whether it has a shadow.
PLACES = {"L": ("ship_lamp", 8, False), "Y": ("ribs", 8, False), "F": ("figurehead", 8, True), "c": ("coil", 8, True)}
# What a colour of this city is in a shadow.
SHADES = {"lo5": "lo4", "lo4": "lo2", "lo3": "lo2", "lo2": "lo1", "lo1": "lo0", "r3": "r2", "r2": "r1", "r1": "r0", "gold": "p1", "fw": "p2",
          "t1": "t0", "z5": "lo4", "tan": "p1"}
# These have no colours but those of one palette; other things are of both.
BUILT = ("hull_house", "stern_house", "ship_lamp", "ribs", "figurehead", "boat_stall", "coil", "cannon_bench", "decking",
         "ladder_way", "kings_boat", "plank", "inn", "shop", "pips", "bunting")
WASHED = ("wet_cobbles", "crown", "swell", "wall_ice")
# The boat lies behind the wall, the foot of her hull on this line; and the plank to her.
BOAT, BOAT_FOOT = 13 * 16, 4 * 16 - 1
# Where the frost comes through the wall: columns in cells.
FROST = (29, 31, 33, 41)


def hull_house(piece):
    """A house whose roof repeats a cell, and whose right side is its left one."""
    left = 16
    repeated(piece[:66], left + 32, range(left + 16, left + 80, 16))
    repeated(piece[66:], left + 5, [left + 69], 22)
    return piece


def stern_house(piece):
    """A stern whose windows are all the same, and whose right side mirrors its left one."""
    middle, half = THINGS["stern_house"][1][0], 94
    repeated(piece[62:], middle - 56, (middle - 72, middle - 40))
    piece[:, middle : middle + half] = piece[:, middle - half : middle][:, ::-1]
    return piece


def new_kit():
    """The pieces of the city, each in its colours."""
    kit = Kit(HULLS, BELOW, shades=SHADES)
    for name in BUILT:
        kit.piece(name, HULLS, dither=0.02)
    for name in WASHED:
        kit.piece(name, BELOW, dither=0.02)
    kit.replace("hull_house", hull_house)
    kit.replace("stern_house", stern_house)
    return kit


def laid(kit, plan, floors, walls):
    """The ground: for each letter of `floors` a surface that repeats after two cells, and for
    those of `walls` one that is as high as the wall."""
    picture = np.zeros((plan.shape[0] * 16, plan.shape[1] * 16), np.int32)
    wide = {letter: tiled(kit.piece(name)[32:64, 32:64], picture.shape[1], picture.shape[0]) for letter, name in floors.items()}
    for (y, x), letter in np.ndenumerate(plan):
        here = np.s_[y * 16 : y * 16 + 16, x * 16 : x * 16 + 16]
        if letter in walls:
            row = next(n for n in range(y + 1) if y == n or plan[y - n - 1, x] not in walls)
            picture[here] = kit.piece(walls[letter])[row * 16 :, (x % 2 + 1) * 16 :][:16, :16]
        else:
            picture[here] = wide.get(letter, wide["."])[here]
    return picture


def streets(kit, plan):
    """The sea, the wall with its stairs, and the streets."""
    floors = {".": "wet_cobbles", "-": "decking", "w": "crown", "R": "crown", "~": "swell"}
    foot = int(np.argwhere(plan == "#")[:, 0].max()) + 1
    # The large house stands before the wall, and the treasury is in it.
    behind = plan.copy()
    behind[:foot][np.isin(plan[:foot], ["S", "V"])] = "#"
    behind[foot:][np.isin(plan[foot:], ["S", "V"])] = "."
    picture = laid(kit, behind, floors, {"#": "sea_wall"})
    steps = kit.piece("ladder_way")[16:32, 8:24]
    for x, y in cells(plan, "="):
        picture[y * 16 : y * 16 + 16, x * 16 : x * 16 + 16] = steps
    # What the crown throws a shadow on.
    shade = np.zeros(picture.shape, bool)
    shade[foot * 16 : foot * 16 + 5] = plan[foot].repeat(16) != "-"
    kit.dots.darken(picture, shade)
    return picture


def chain(kit, plan):
    """The posts and the chain at the edge of the crown."""
    whole, (left, foot) = kit.piece("crown_rail"), THINGS["crown_rail"][1]
    middle = Thing(whole[:, left - 8 : left + 8], None, (0, foot))
    return [(middle, x * 16, y * 16 + 14) for x, y in cells(plan, "R")]


def add_places(yard, plan):
    """What stands in the streets."""
    for letter, (name, middle, shaded) in PLACES.items():
        for x, y in cells(plan, letter):
            yard.add(yard.kit.thing(name, shadow=shaded), x * 16 + middle, y * 16 + 14)
    for letter, name, middle, down in (("A", "anchor", 24, 44), ("M", "boat_stall", 24, 30), ("V", "vault_door", 24, 47)):
        x, y = cells(plan, letter)[0]
        yard.add(yard.kit.thing(name, shadow=letter != "V"), x * 16 + middle, y * 16 + down)
    for letter, name, wide in (("k", "cannon_bench", 2), ("o", "rower", 3)):
        for x, y in cells(plan, letter)[::wide]:
            yard.add(name, x * 16 + wide * 8, y * 16 + 13)


def paint():
    """The stage of the city, and what each cell is."""
    kit = new_kit()
    yard = Yard(kit, streets(kit, PLAN))
    yard.add(kit.thing("kings_boat", shadow=False), BOAT, BOAT_FOOT)
    yard.add(kit.thing("plank", shadow=False), BOAT + 8, BOAT_FOOT + 6)
    for thing in chain(kit, PLAN):
        yard.add(*thing)
    foot = 12 * 16
    for x in FROST:
        yard.add(kit.thing("wall_ice", shadow=False), x * 16 + 8, foot)
    x, y = cells(PLAN, "S")[0]
    yard.add(kit.thing("stern_house", shadow=False), x * 16 + 88, y * 16 + 127)
    for x, y, sign in HOUSES:
        yard.add("hull_house", x * 16 + 56, y * 16 + 95)
        if sign:
            yard.add(sign, x * 16 + 56, y * 16 + 95, 34)
    add_places(yard, PLAN)
    return yard.show(), grounds(PLAN, GROUND)
