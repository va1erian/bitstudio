"""The green land between Emberfall, the cave and the sea, put together from the renders of
`wayside.py`, `crags.py` and `yard.py`. Its areas share their pieces."""

import dataclasses

import numpy as np

import plans_green
from cave import enlarged, shade_foot
from cliffs import add_firs, add_peaks, close_hidden, folded, lay_cliffs
from core import paste
from kit import Kit, Thing, Yard
from palettes import LAND, TOWN
from village import add_trees, cells, courses, grounds, hall, house, meadow, rampart

GROUND = {
    ".": "open", "*": "open", ":": "open", ",": "path", "-": "path", "S": "path", "=": "path", "j": "path",
    "O": "path", "D": "door", "i": "tall", "w": "woods", "~": "water",
}
# Things on one cell, or on several of the same letter: the render, and its size in cells.
PLACES = {
    "B": ("boulder", 1, 1), "s": ("sign", 1, 1), "C": ("crate", 1, 1), "l": ("barrel", 1, 1), "L": ("lamp", 1, 1),
    "b": ("bowl", 1, 1), "P": ("wick_pillar", 1, 1), "p": ("wick_stump", 1, 1), "f": ("wick_fallen", 3, 1),
    "u": ("shrine", 3, 2), "U": ("flame_shrine", 3, 2), "h": ("burner_hut", 4, 2), "k": ("kiln", 3, 2),
    "R": ("rocks", 3, 2), "c": ("crate", 1, 1),
}
IN_LAND = ("boulder", "fir", "peak", "tuft", "fern", "scarp", "sheer", "flight", "fall", "tree", "rocks", "kiln")
ROCK = "%XSHV#^"
# The colours of the old flags: earth would be brown between their stones.
FLAGS = "ink t0 s1 s2 s3 g2"


def paint_ground(kit, plan):
    """Grass, roads, the sea, and the cliffs between two levels."""
    picture = meadow(kit, "green", plan)
    for x, y in cells(plan, "."):
        if (x * 7 + y * 11) % 16 < 4:
            paste(picture, kit.piece("tuft"), x * 16, y * 16)
    for x, y in cells(plan, "w"):
        if (x * 5 + y * 3) % 8 < 3:
            paste(picture, kit.piece("fern"), x * 16, y * 16)
    lay_flags(kit, picture, plan)
    lay_cliffs(kit, picture, plan)
    lay_sheer(kit, picture, plan)
    rock = enlarged(np.isin(plan, list(ROCK)))
    shade_foot(kit, picture, ~rock & ~enlarged(plan == "~"))
    return picture


def lay_flags(kit, picture, plan):
    """Old flags, the deck of the bridge and the pier: pieces that repeat after two cells."""
    for letter, name in ((",", "paving"), ("=c", "cobbles"), ("j", "jetty")):
        piece = kit.piece(name)
        for y, x in np.argwhere(np.isin(plan, list(letter))):
            # The pier begins with the first of its two cells.
            left, top = (8 + 16 * int(plan[y, x - 1] == "j"), 0) if letter == "j" else (x % 2 * 16, y % 2 * 16)
            picture[y * 16 : y * 16 + 16, x * 16 : x * 16 + 16] = piece[top : top + 16, left : left + 16]


def lay_sheer(kit, picture, plan):
    """Cliffs that are higher than two cells: an edge, and below it as much rock as wanted.
    Water falls down some of them."""
    edge, rock, fall = kit.piece("scarp"), kit.piece("sheer"), kit.piece("fall")
    for x, y in cells(plan, "X"):
        source, top = (edge, 0) if y and plan[y - 1, x] != "X" else (rock, y % 2 * 16)
        picture[y * 16 : y * 16 + 16, x * 16 : x * 16 + 16] = source[top : top + 16, x % 2 * 16 : x % 2 * 16 + 16]
    for x, y in cells(plan, "V"):
        side = 16 * int(plan[y, x - 1] == "V")
        picture[y * 16 : y * 16 + 16, x * 16 : x * 16 + 16] = fall[8:24, side : side + 16]
        if plan[y + 1, x] != "V":
            paste(picture, fall[24:, side : side + 16], x * 16, y * 16 + 8)


def add_places(yard, plan):
    """Everything that has a letter of its own."""
    for letter, (name, wide, deep) in PLACES.items():
        block = np.pad(plan == letter, 1)
        for x, y in cells(plan, letter):
            # Blocks of one letter may touch from north to south.
            above = next(n for n in range(y + 2) if not block[y - n, x + 1])
            if not block[y + 1, x] and above % deep == 0:
                yard.add(folded(yard.kit, name) if name == "burner_hut" else name, x * 16 + wide * 8, (y + deep) * 16 - 2)


def add_city(yard, plan):
    """The wall of Emberfall with its gate, and the roofs behind it."""
    kit = yard.kit
    wide, high = (int(np.argmin(line)) for line in (plan[0] == "M", plan[:, 0] == "M"))
    foot, gate = high * 16 - 1, 11 * 16
    for x, up, look in ((4, 92, "slated"), (116, 92, "house"), (228, 92, "slated"), (340, 92, "house"),
                        (64, 40, "house"), (304, 40, "slated")):
        yard.add(dataclasses.replace(kit.thing("house", shadow=False), dots=kit.piece(look)), x, foot - up)
        yard.add(kit.thing("chimney", shadow=False), x + 32, foot - up, 71)
    yard.add(hall(kit, 7), gate - 56, foot - 38)
    for side in (-1, 1):
        yard.add(kit.thing("turret", shadow=False), gate + side * 60, foot - 22)
    yard.add(rampart(kit, 10), 0, foot)
    yard.add(rampart(kit, wide - 12), gate + 16, foot)
    yard.add(kit.thing("gate_arch", shadow=False), gate, foot)
    for side in (-1, 1):
        yard.add(kit.thing("bastion", shadow=False), gate + side * 32, foot)
        for x in (72, 104):
            yard.add("flame_banner", gate + side * x, foot, 8)
    yard.add(kit.thing("turret", shadow=False), wide * 16 - 20, foot)


def add_bridge(yard, plan):
    """The toll bridge: its two walls, and the river that falls out of its arch and over
    the way behind it."""
    front, deck = cells(plan, "H"), cells(plan, "=")
    middle, foot = front[0][0] * 16 + 64, front[-1][1] * 16 + 15
    yard.add(yard.kit.thing("causeway", shadow=False), middle, foot)
    yard.add(yard.kit.thing("parapet", shadow=False), middle, min(y for _, y in deck) * 16 - 1)
    fall = yard.kit.piece("fall")
    sheet = np.vstack([fall[8:24], fall[8:]])[:, np.r_[0:16, 8:24, 16:32]]
    # Its foot is a row further down, so that it hides whoever walks behind it.
    yard.add(Thing(sheet, None, (24, 58)), middle, foot + 35)


def add_cave(yard, plan):
    """The gate of rock around the way into the cave."""
    x, y = cells(plan, "O")[0]
    yard.add(yard.kit.thing("cave_gate", shadow=False), x * 16 + 16, y * 16 + 17)


def add_boat(yard, plan):
    """The king's boat beside the end of the pier."""
    x, y = cells(plan, "j")[-1]
    yard.add(yard.kit.thing("kings_boat", shadow=False), x * 16 + 82, y * 16 + 4)
    yard.add(yard.kit.thing("plank", shadow=False), x * 16 + 24, y * 16 - 24)


def new_kit():
    """The pieces of the green land."""
    kit = Kit(TOWN)
    for name in IN_LAND:
        kit.piece(name, LAND)
    kit.piece("paving", FLAGS)
    kit.replace("house", house)
    kit.recolored("slated", "house", 72, {"r0": "ink", "r1": "s1", "r2": "s2", "r3": "s3"})
    kit.replace("bastion", courses(44, 76))
    kit.replace("turret", courses(68, 100))
    return kit


@dataclasses.dataclass(frozen=True)
class Area:
    """An area of the green land: its plan, and what adds the things that only it has."""

    plan: np.ndarray
    more: tuple = ()

    def paint(self):
        """The stage of the area, and what each cell is."""
        kit = new_kit()
        yard = Yard(kit, paint_ground(kit, self.plan))
        for add in (*self.more, add_places, add_peaks, add_firs, add_trees):
            add(yard, self.plan)
        ground = grounds(self.plan, GROUND)
        close_hidden(ground, self.plan, yard.things)
        return yard.show(), ground


GATE_ROAD = Area(plans_green.GATE_ROAD, (add_city,))
TOLL_BRIDGE = Area(plans_green.TOLL_BRIDGE, (add_bridge,))
EAST_ROAD = Area(plans_green.EAST_ROAD, (add_cave,))
OLD_SHRINE = Area(plans_green.OLD_SHRINE)
LANDING = Area(plans_green.LANDING, (add_boat,))
# The same at low water, when one can walk around the rocks.
LANDING_LOW = Area(plans_green.LANDING_LOW, (add_boat,))
