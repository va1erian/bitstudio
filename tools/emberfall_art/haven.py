"""Saltmere, the harbour in the snow, put together from the renders of `frost.py`."""

from frostland import add_woods, snowfield
from develop import drawn
from kit import Kit, Yard
from palettes import FROST, HARBOUR, ROOM
from plans_north import HAVEN as PLAN
from village import cells, grounds, house

GROUND = {".": "open", "*": "open", "-": "path", "=": "path", "D": "door", "~": "water"}
# The cell of the upper left corner of each house, and its sign.
HOUSES = [(10, 2, "inn"), (21, 2, None), (22, 13, "shop")]
# What stands on a cell, and how far its middle is from the left of it.
PLACES = {"s": ("sign", 8), "N": ("nets", 8), "k": ("skiff", 8), "M": ("smack", 8)}


def paint():
    """The stage of the town, and what each cell is."""
    kit = Kit(HARBOUR)
    for name in ("snow_crown", "snow_sapling"):
        kit.piece(name, FROST)
    kit.replace("cold_house", house)
    yard = Yard(kit, snowfield(kit, "haven", PLAN))
    for x, y, sign in HOUSES:
        middle, foot = x * 16 + 56, y * 16 + 95
        yard.add("cold_house", middle, foot)
        if sign:
            yard.add(sign, middle, foot, 35)
    for letter, (name, middle) in PLACES.items():
        for x, y in cells(PLAN, letter):
            yard.add(name, x * 16 + middle, y * 16 + 14)
    x, y = cells(PLAN, "L")[-2]
    yard.add("lighthouse", x * 16 + 8, y * 16 + 14)
    add_woods(yard, PLAN, "T")
    kinds = grounds(PLAN, GROUND)
    # Nobody is seen behind the lighthouse, so one only passes there, along the street.
    kinds[y - 2][x] = kinds[y - 4][x] = "closed"
    return yard.show(), kinds


def dead_hearth():
    """The fire of `house.py` without its flames: the tiles that `is_cold` in
    story_haven.rv replaces."""
    return drawn("dead_hearth", [ROOM], 0.04)[0][44:68, 16:48]
