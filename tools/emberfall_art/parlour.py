"""The inside of the houses of Brightholm: one room for all of them, with a wall of glass, put
together from the renders of `terrace.py` and `room.py`."""

import numpy as np

from bright import HEWN, SHADES, add_newels, covered, terrace
from house import counter
from kit import Kit, Yard
from palettes import GARDEN, GLAZED
from plans_bright import PARLOUR as PLAN
from village import cells, grounds

GROUND = {"_": "open", "=": "path", "c": "counter"}
# What comes from the houses of Emberfall, here in the colours of glass and stone.
FURNITURE = ("shelf", "bed", "counter", "book", "potion", "jar")
WALL = 48


def paint():
    """The stage of the room, and what each cell is."""
    kit = Kit(GLAZED, GARDEN, shades=SHADES)
    for name in (*HEWN, *FURNITURE):
        kit.piece(name, GLAZED, dither=0.0)
    ground = terrace(kit, PLAN, "flagstones", 0)
    shade = np.zeros(ground.shape, bool)
    shade[WALL : WALL + 4, 6:-6] = True
    kit.dots.darken(ground, shade)
    yard = Yard(kit, ground)
    for x in (112, 176):
        yard.add("shelf", x, WALL)
    x, y = cells(PLAN, "b")[-2]
    yard.add("bed", x * 16 + 16, y * 16 + 15)
    for x, y in cells(PLAN, "t"):
        yard.add(kit.thing("topiary", shadow=False), x * 16 + 8, y * 16 + 14)
    goods = cells(PLAN, "c")
    x, y = goods[0]
    yard.add(counter(kit, len(goods)), x * 16, y * 16 + 15)
    for name, cell in (("jar", 0), ("book", 2), ("potion", len(goods) - 1)):
        yard.add(name, (x + cell) * 16 + 8, y * 16 + 15, 18)
    add_newels(yard, PLAN)
    stage = yard.show()
    return stage, covered(stage, grounds(PLAN, GROUND))
