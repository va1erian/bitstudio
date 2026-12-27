"""The deck of the king's boat on the open sea, put together from the renders of `ship.py`."""

import numpy as np

import plans_snow
from core import paste
from kit import Kit, Thing, Yard
from palettes import FROST, HARBOUR
from swatch import laid
from village import cells, grounds

PLAN = plans_snow.DECK
GROUND = {",": "path", "~": "water"}
PLACES = {"h": ("bench", 2), "t": ("tiller", 1), "L": ("bow_lamp", 1), "M": ("sail", 1)}


def paint():
    """The stage of the deck, and what each cell is."""
    kit = Kit(HARBOUR)
    ground = laid(kit.piece("snow_ground", FROST, dither=0.02), "snow", np.where(PLAN == "~", "~", "O"))
    deck = kit.thing("deck", shadow=False)
    # The middle of the deck, between its four rows.
    middle, line = 11 * 16 + 4, 10 * 16
    paste(ground, deck.dots, middle - deck.at[0], line - deck.at[1])
    yard = Yard(kit, ground)
    for letter, (name, wide) in PLACES.items():
        for x, y in cells(PLAN, letter):
            if PLAN[y, x - 1] != letter:
                yard.add(yard.kit.thing(name, shadow=name != "sail"), x * 16 + wide * 8, y * 16 + 13)
    # It stands in front of everybody on board, and its foot is below them.
    side, foot = kit.thing("bulwark", shadow=False), 12 * 16 + 14
    yard.add(Thing(side.dots, None, (side.at[0], side.at[1] + foot - line)), middle, foot)
    return yard.show(), grounds(PLAN, GROUND)
