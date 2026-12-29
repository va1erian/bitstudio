"""The plans of the houses that one can enter: a few rooms for each country, so that no two
houses of a town are alike. All have the same shell, and the same tiles are laid in it anew.

`_` is the floor, `b` a bed, `l` a barrel, `t` a carpet, or in Brightholm a clipped tree, `C` a crate,
`#` a wall and `|` and `r` the walls that one sees from above. Letters of a counter say what lies
on it: `c` nothing, `B` bread, `J` a jar, `K` a book and `P` a potion.

What the game counts on is in the same place in all of them: the way out, the hearth of
`homes.rv`, the cell (6, 5) of whoever keeps a counter, and what is in front of it at (6, 7).
"""

import dataclasses

import numpy as np

from plans import layout


@dataclasses.dataclass(frozen=True)
class Room:
    """A plan, and what stands at its back wall: the render, its middle, and how far above the
    floor it hangs."""

    plan: np.ndarray
    wall: tuple[tuple[str, int, int], ...]


def room(wall, floor, sides="#", door="_"):
    """A room of 14 by 12 cells, of which `floor` has the eight rows between its walls."""
    rows = floor.strip("\n").split("\n")
    front = sides * 6 + door * 2 + sides * 6
    return Room(layout("\n".join(["#" * 14] * 3 + [sides + row + sides for row in rows] + [front])), wall)


# ---- Emberfall, Saltmere and Oster ----

# Tiles are few, as the sheet of these rooms is there three times: what stands in odd columns in one
# of them does so in all, and what hangs on the wall keeps its place within a cell.
HEARTH, WINDOW = ("hearth", 112, 0), ("window", 72, 4)
HOUSES = {
    # Of whoever has lived there for long.
    "house": room((HEARTH, ("shelf", 32, 0), WINDOW, ("painting", 152, 8), ("shelf", 192, 0)), """
bb________ll
bb_________l
____________
__BJcKccPJ__
____________
l___tttt____
____tttt___l
____tttt____
"""),
    # An inn: two beds, and a counter beside the wall.
    "house_inn": room((HEARTH, WINDOW, ("painting", 152, 8)), """
bb________bb
bb________bb
____________
BJcKccPJ____
____________
____________
____tttttt__
l___tttttt_l
"""),
    # A shop: a long counter, and nothing but goods behind it.
    "house_shop": room((HEARTH, ("shelf", 32, 0), WINDOW, ("painting", 152, 8), ("shelf", 192, 0)), """
__________ll
___________l
____________
BJcKccccPJ__
____________
l__________l
l__________l
l__________l
"""),
    # A smithy: a clear floor beside the fire, and a bench.
    "house_smithy": room((HEARTH, ("shelf", 32, 0), ("shelf", 192, 0)), """
__________ll
___________l
____________
____BJPJ____
____________
cccc________
___________l
l__________l
"""),
    # The houses of the dice: a large carpet, and paintings.
    "house_den": room((HEARTH, ("painting", 40, 8), ("painting", 72, 8), ("painting", 152, 8), ("painting", 184, 8)), """
____________
____________
____________
__BJccPJ____
____________
__tttttttt__
__tttttttt__
l_tttttttt_l
"""),
    # A home without a counter: a table to eat at.
    "house_cottage": room((HEARTH, WINDOW, ("painting", 152, 8)), """
__________bb
__________bb
____________
BJPJ________
____tttt____
____tttt____
____tttt____
l__________l
"""),
    # At the pit: barrels before the lift, and room for a cart.
    "house_pit": room((HEARTH, ("painting", 40, 8), ("shelf", 192, 0)), """
__________ll
BJPJ_______l
____________
____________
____________
l___________
___________l
___________l
"""),
    # The infirmary, with one bed for all.
    "house_infirmary": room((HEARTH, ("shelf", 32, 0), WINDOW, ("painting", 152, 8), ("painting", 184, 8)), """
bb__________
bb__________
______BJPJ__
____________
____________
____________
____tttt____
l___tttt___l
"""),
}

# ---- Brightholm ----


def parlour(wall, floor):
    return room(wall, floor, "r", "=")


PARLOURS = {
    "parlour": parlour((("shelf", 112, 0), ("shelf", 176, 0)), """
bb_________t
bb__________
____________
__JcKccccP__
____________
____________
____________
t__________t
"""),
    # An inn: two beds.
    "parlour_inn": parlour((("shelf", 112, 0),), """
bb________bb
bb________bb
____________
__JcKccccP__
____________
____________
____________
____________
"""),
    # A shop: shelves along the wall.
    "parlour_shop": parlour((("shelf", 48, 0), ("shelf", 112, 0), ("shelf", 176, 0)), """
____________
____________
____________
JPcJcKcPcJ__
____________
____________
____________
t__________t
"""),
    # The old map hangs before the glass between its shelves.
    "parlour_archive": parlour((("shelf", 48, 0), ("shelf", 176, 0)), """
___________t
____________
____________
____KccK____
____________
KccK____KccK
____________
____________
"""),
    # A hospital: beds side by side.
    "parlour_hospital": parlour((), """
bb__bb__bb_t
bb__bb__bb__
____________
____JccP____
____________
____________
bb________bb
bb________bb
"""),
    # The house of the dice: little tables, and trees around them.
    "parlour_dice": parlour((("shelf", 112, 0),), """
___________t
____________
____________
__JccccP____
____________
__cP____Jc__
____________
t__________t
"""),
    # Swept clean.
    "parlour_empty": parlour((), """
bb__________
bb__________
____________
____________
____________
____________
____________
____________
"""),
}

# ---- Low Harbour ----


def cabin(wall, floor):
    return room(wall, floor, "|", "=")


CABINS = {
    "cabin": cabin((("shelf", 144, 0),), """
bb________lC
bb__________
____________
__JcKccccP__
____________
____________
____________
C__________l
"""),
    # Whatever has fallen off a ship.
    "cabin_shop": cabin((("shelf", 48, 0), ("shelf", 144, 0)), """
__________lC
____________
____________
__JPKcJPcP__
____________
C__________l
____________
C__________l
"""),
    # A house of cards, with little tables.
    "cabin_cards": cabin((("shelf", 112, 0),), """
bb________lC
bb__________
____________
____JccP____
____________
__cP____JP__
____________
C__________l
"""),
}
