"""The mountains and the camp of the bandits, put together from the renders of `crags.py`."""

import numpy as np

from cave import enlarged, shade_foot
from cliffs import add_firs, add_peaks, close_hidden, folded, lay_bridge, lay_cliffs, run_of
from core import paste
from kit import Kit, Yard
from palettes import LAND, TOWN
from plans_mountains import MOUNTAINS as PLAN
from village import cells, grounds, meadow

GROUND = {
    ".": "open", "*": "open", ",": "open", "i": "tall",
    "-": "path", "S": "path", "=": "path", "J": "path",
}
# Things on one cell, or on several of the same letter: the render, and its size in cells.
PLACES = {
    "B": ("boulder", 1, 1), "b": ("boulder_snowy", 1, 1), "g": ("grave", 1, 1), "s": ("sign", 1, 1),
    "C": ("crate", 1, 1), "l": ("barrel", 1, 1), "q": ("strongbox", 1, 1), "k": ("table", 2, 1),
    "f": ("firepit", 2, 2), "o": ("log", 3, 1), "T": ("tent", 3, 2), "L": ("lookout", 3, 2),
    "h": ("hut", 4, 2), "M": ("pavilion", 6, 3),
}
IN_LAND = ("boulder", "fir", "fir_snowy", "peak", "tuft", "scarp", "flight", "fall")
# Snow has no colours of the earth, or its shades would be brown.
SNOWY = "g0 g1 g2 g3 t0 t1 w1 w2 w3 fw"
FOLDED = ("pavilion", "hut", "lookout")


def paint_ground(kit):
    """The land of all levels, the cliffs between them, and the bridge."""
    picture = meadow(kit, "mountains", PLAN)
    for x, y in cells(PLAN, "."):
        if (x * 7 + y * 11) % 16 < 4:
            paste(picture, kit.piece("tuft"), x * 16, y * 16)
    lay_cliffs(kit, picture, PLAN)
    cliff = enlarged(np.isin(PLAN, list("%J")))
    shade_foot(kit, picture, ~cliff & ~enlarged(np.isin(PLAN, list("SW#^"))))
    lay_bridge(kit, picture, PLAN)
    return picture


def add_palisade(yard):
    """The stakes, and a post on each side of the gate in them."""
    y = cells(PLAN, "P")[0][1]
    row = PLAN[y] == "P"
    starts = [x for x in range(1, len(row)) if row[x] and not row[x - 1]]
    for x in starts:
        wide = next(n for n in range(1, len(row)) if not row[x + n])
        yard.add(run_of(yard.kit, "stakes", wide), x * 16, y * 16 + 13)
    gate = [x for x in range(starts[0], starts[-1]) if not row[x]]
    for x in (gate[0] * 16 - 4, gate[-1] * 16 + 20):
        yard.add("gatepost", x, y * 16 + 14)


def add_places(yard):
    """Everything that has a letter of its own."""
    for letter, (name, wide, deep) in PLACES.items():
        for x, y in cells(PLAN, letter):
            if PLAN[y, x - 1] != letter and PLAN[y - 1, x] != letter:
                thing = folded(yard.kit, name) if name in FOLDED else name
                yard.add(thing, x * 16 + wide * 8, (y + deep) * 16 - 2)


def paint():
    """The stage of the mountains, and what each cell is."""
    kit = Kit(TOWN)
    for name in IN_LAND:
        kit.piece(name, SNOWY if name == "fir_snowy" else LAND)
    kit.piece("boulder_snowy", LAND)
    yard = Yard(kit, paint_ground(kit))
    add_peaks(yard, PLAN)
    add_firs(yard, PLAN)
    add_places(yard)
    add_palisade(yard)
    for x, y in cells(PLAN, "J"):
        if PLAN[y, x - 1] != "J" and PLAN[y - 1, x] == "-":
            yard.add("mooring", x * 16 + 16, y * 16 + 4)
        if PLAN[y, x - 1] != "J" and PLAN[y + 1, x] == "-":
            yard.add("mooring", x * 16 + 16, y * 16 + 18)
    ground = grounds(PLAN, GROUND)
    close_hidden(ground, PLAN, yard.things)
    return yard.show(), ground
