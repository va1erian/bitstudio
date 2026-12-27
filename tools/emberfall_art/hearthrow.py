"""Hearthrow, the tower of ice, its gallery and its top, put together from the renders of
`icework.py`. All are cut from the same two palettes, as their walls are the same ice."""

import dataclasses

import numpy as np

import plans_hearth
from cave import enlarged
from core import paste, shift, tiled
from kit import Kit, Thing, Yard
from palettes import ASHEN, BARE, GILDED, SPIRE
from swatch import laid
from village import cells, grounds

GROUND = {".": "open", "n": "open", "-": "path", "=": "path", "D": "door", "j": "path", "~": "water", "I": "ice", "c": "path"}
# Things on some cells of the same letter: the render, and how many cells it is wide and deep.
PLACES = {
    "1": ("still_man", 1, 1), "2": ("still_woman", 1, 1), "3": ("still_child", 1, 1), "4": ("still_old", 1, 1),
    "u": ("still_brazier", 2, 2), "w": ("still_well", 2, 2), "L": ("cold_lamp", 1, 1),
    "o": ("ice_pillar", 1, 1), "B": ("great_bell", 4, 2), "M": ("ice_mirror", 2, 2), "K": ("winch", 1, 1), "E": ("lift", 2, 2),
    "b": ("small_bed", 1, 2), "r": ("coat_pegs", 2, 1),
    "G": ("flame_stand", 1, 1), "g": ("empty_stand", 1, 1), "d": ("ledger_desk", 2, 1),
    "s": ("lender", 12, 5), "h": ("great_hand", 3, 1), "t": ("low_table", 3, 1),
}
# What throws no shadow: it would make many more tiles, or lies in the shade of a wall.
UNSHADED = ("cold_lamp", "ice_pillar", "coat_pegs", "still_brazier", "lender")
# What has the colours of fire, wool and wood, and what has those of ash.
WARM = ("flame_stand", "empty_stand", "ledger_desk", "plain_door", "warm_floor", "long_carpet", "great_bell", "winch", "low_table")
GREY = ("lender", "great_hand")
# What is made of ice and stone alone, so that its darkest places are not brown.
COLD = ("spire_gate", "still_house", "still_well", "still_brazier")
# How far the shade of a wall reaches onto the floor before it.
SHADE = 5


@dataclasses.dataclass(frozen=True)
class Floor:
    """What the letters of a floor are painted with, and how often that repeats."""

    render: str
    letters: str
    size: tuple = (32, 32)


SLABS = Floor("ice_floor", "-.cnobBMKErDxsth")
SLIDE = Floor("smooth_floor", "I", (16, 16))
PLANKS = Floor("warm_floor", ".Ggdcx-")


def pave(kit, picture, plan, floor, letters=None):
    """Lays a floor on the cells of its letters."""
    wide, deep = floor.size
    piece = kit.piece(floor.render)[deep : 2 * deep, wide : 2 * wide] if floor.render != "warm_floor" else kit.piece(floor.render)[32:64, 32:64]
    whole = tiled(piece, picture.shape[1], picture.shape[0])
    here = enlarged(np.isin(plan, list(letters or floor.letters)))
    picture[here] = whole[here]


def lay_walls(kit, picture, plan):
    """The ice, which has an edge with snow where somebody can look down on it, and the steps."""
    wall, edge, steps = kit.piece("ice_wall"), kit.piece("ice_edge"), kit.piece("ice_steps")
    for (y, x), letter in np.ndenumerate(plan):
        side, source = 32 + x % 2 * 16, None
        if letter == "#":
            source = edge[24:40] if y and plan[y - 1, x] not in "#=~" else wall[32 + y % 2 * 16 :][:16]
        elif letter == "=":
            source, side = steps[16:32], 16
        if source is not None:
            picture[y * 16 : y * 16 + 16, x * 16 : x * 16 + 16] = source[:, side : side + 16]


def shade_foot(kit, picture, plan):
    """The floor below a wall lies in its shade."""
    wall = enlarged(np.isin(plan, ["#"]))
    near = np.zeros(wall.shape, bool)
    for down in range(1, SHADE + 1):
        near |= shift(wall, 0, down)
    kit.dots.darken(picture, near & ~wall)


def add_places(yard, plan):
    """Everything that has a letter of its own."""
    for letter, (name, wide, deep) in PLACES.items():
        for x, y in cells(plan, letter):
            block = plan[max(0, y - deep + 1) : y + 1, max(0, x - wide + 1) : x + 1]
            # From the upper left on, whole blocks are taken.
            left, top = run(plan, x, y, letter)
            if left % wide == 0 and top % deep == 0 and block.size:
                foot = (y + deep) * 16 - 2
                yard.add(yard.kit.thing(name, shadow=name not in UNSHADED), x * 16 + wide * 8, foot)


def run(plan, x, y, letter):
    """How many cells of the letter are at the left of a cell, and how many above it."""
    left = next(n for n in range(x + 1) if x - n == 0 or plan[y, x - n - 1] != letter)
    top = next(n for n in range(y + 1) if y - n == 0 or plan[y - n - 1, x] != letter)
    return left, top


def add_houses(yard, plan):
    """The houses are all alike, and all shut."""
    for x, y in cells(plan, "H"):
        if run(plan, x, y, "H") == (0, 0):
            yard.add("still_house", x * 16 + 56, y * 16 + 95)


def add_table(yard, plan):
    """The long table in the square: its middle is repeated."""
    places = cells(plan, "T")
    (x, y), wide = places[0], sum(row == places[0][1] for _, row in places) * 16
    whole = yard.kit.piece("feast")
    left, middle = 52 - 48, whole[:, 52 - 16 : 52 + 16]
    inside = np.hstack([middle] * (wide // 32))
    inside[:, :8], inside[:, -8:] = whole[:, left : left + 8], whole[:, 52 + 48 - 8 : 52 + 48]
    yard.add(Thing(inside, None, (0, 36)), x * 16, y * 16 + 32)


def add_boat(yard, plan):
    """The king's boat, beside the end of the pier."""
    x, y = cells(plan, "j")[-1]
    yard.add(yard.kit.thing("kings_boat", shadow=False), x * 16 + 82, y * 16 + 4)
    yard.add(yard.kit.thing("plank", shadow=False), x * 16 + 24, y * 16 - 24)


def add_gate(yard, plan):
    """The tower, of which one sees the foot."""
    x, y = cells(plan, "D")[0]
    yard.add(yard.kit.thing("spire_gate", shadow=False), x * 16 + 16, y * 16 + 15)


def add_door(yard, plan):
    x, y = cells(plan, "D")[-2]
    yard.add(yard.kit.thing("plain_door", shadow=False), x * 16 + 16, y * 16 + 15)


@dataclasses.dataclass(frozen=True)
class Area:
    """A place made of ice: its plan, the floors in it, and what adds the things only it has."""

    plan: np.ndarray
    floors: tuple
    more: tuple = ()

    def paint(self):
        """The stage of the area, and what each cell is."""
        kit = Kit(SPIRE)
        for name in WARM:
            kit.piece(name, GILDED)
        for name in COLD:
            kit.piece(name, BARE)
        for name in GREY:
            kit.piece(name, ASHEN, dither=0.06)
        yard = Yard(kit, self.paint_ground(kit))
        for add in (*self.more, add_places):
            add(yard, self.plan)
        return yard.show(), grounds(self.plan, GROUND)

    def paint_ground(self, kit):
        plan = self.plan
        picture = np.zeros((plan.shape[0] * 16, plan.shape[1] * 16), np.int32)
        if "~" in plan:
            picture = laid(kit.piece("hearth_ground", dither=0.02), "hearth", plan)
            for x, y in cells(plan, "n"):
                paste(picture, kit.piece("drift"), x * 16 - 8, y * 16 - 5)
            for x, y in cells(plan, "j"):
                left = 8 + 16 * int(plan[y, x - 1] == "j")
                picture[y * 16 : y * 16 + 16, x * 16 : x * 16 + 16] = kit.piece("jetty")[:16, left : left + 16]
        for floor in self.floors:
            pave(kit, picture, plan, floor)
        lay_walls(kit, picture, plan)
        if "c" in plan:
            x, y = cells(plan, "c")[0]
            strip = tiled(kit.piece("long_carpet")[16:32], 32, len(cells(plan, "c")) // 2 * 16)
            paste(picture, strip, x * 16, y * 16)
        shade_foot(kit, picture, plan)
        return picture


# The people, the lamps and the brazier stand on the paving.
STREETS = Floor("ice_floor", "-1234uTLD")
HEARTHROW = Area(plans_hearth.HEARTHROW, (STREETS,), (add_houses, add_table, add_gate, add_boat))
TOWER = Area(plans_hearth.TOWER, (SLABS, SLIDE))
GALLERY = Area(plans_hearth.GALLERY, (PLANKS,), (add_door,))
TOP = Area(plans_hearth.TOP, (SLABS,))
