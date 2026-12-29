"""The inside of the houses of Brightholm, with a wall of glass, put together from the renders of
`terrace.py` and `room.py`: the rooms of `plans_rooms.PARLOURS`."""

import numpy as np

from bright import HEWN, SHADES, add_newels, covered, terrace
from house import COUNTER, WALL, furnish
from kit import Kit, Yard
from palettes import GARDEN, GLAZED
from plans_rooms import PARLOURS
from village import cells, grounds

GROUND = {"_": "open", "=": "path", **dict.fromkeys(COUNTER, "counter")}
# What comes from the houses of Emberfall, here in the colours of glass and stone.
FURNITURE = ("shelf", "bed", "counter", "book", "potion", "jar")


class Parlour:
    """One of the rooms."""

    def __init__(self, name):
        self.room = PARLOURS[name]

    def paint(self):
        """The stage of the room, and what each cell is."""
        plan = self.room.plan
        kit = Kit(GLAZED, GARDEN, shades=SHADES)
        for name in (*HEWN, *FURNITURE):
            kit.piece(name, GLAZED, dither=0.0)
        ground = terrace(kit, plan, "flagstones", 0)
        shade = np.zeros(ground.shape, bool)
        shade[WALL : WALL + 4, 6:-6] = True
        kit.dots.darken(ground, shade)
        yard = Yard(kit, ground)
        furnish(yard, self.room)
        for x, y in cells(plan, "t"):
            yard.add(kit.thing("topiary", shadow=False), x * 16 + 8, y * 16 + 14)
        add_newels(yard, plan)
        stage = yard.show()
        return stage, covered(stage, grounds(plan, GROUND))
