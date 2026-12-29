"""The water before Saltmere, as wide as a screen, which the game shows in the dark: rocks
with snow on them, and between two breakwaters the way in. Put together from the renders
of `frost.py` and `rime.py`."""

import numpy as np

from atlas import save_paintings
from core import INDEX, grown, paste
from develop import person
from frostland import snowfield
from kit import Kit, Yard
from palettes import FROST, HARBOUR, fit
from plans_snow import STRAIT as PLAN
from village import cells

PLACES = {"O": "berg", "o": "ice_rock"}


def composed():
    """The picture, of which a Super Nintendo shows the middle, put together from its pieces."""
    kit = Kit(HARBOUR)
    ground = snowfield(kit, "snow", np.full(PLAN.shape, "~"))
    for x, y in cells(PLAN, "j"):
        paste(ground, kit.piece("cobbles")[y % 2 * 16 : y % 2 * 16 + 16, x % 2 * 16 : x % 2 * 16 + 16], x * 16, y * 16)
    yard = Yard(kit, ground)
    for letter, name in PLACES.items():
        for x, y in cells(PLAN, letter):
            yard.add(kit.thing(name, shadow=False), x * 16 + 8, y * 16 + 14)
    x, y = cells(PLAN, "L")[0]
    yard.add("lighthouse", x * 16 + 8, y * 16 + 14)
    stage = yard.show()
    out = stage.inks(stage.picture)
    add_edge(out, stage.rows == 0)
    return out


def add_edge(out, ground):
    """A line of light stones along the breakwaters, where the ground is seen."""
    stones = np.kron(np.isin(PLAN, list("jL")), np.ones((16, 16), bool))
    outer = stones & grown(~stones, diagonal=True)
    out[grown(grown(outer, True), True) & stones & ground] = INDEX["s3"]
    out[outer & ground] = INDEX["ink"]


def save_strait():
    """Its tiles and its map."""
    save_paintings("strait", {"strait": fit(composed(), FROST, HARBOUR)})


def sprites():
    """The bell as it hangs and to both sides, that of Hearthrow as it cools, its frame without one
    and with it, and the boat in two moments."""
    return {"bell": np.hstack([person(f"bell{n}") for n in range(3)]),
            "bell_frame": np.hstack([person(name) for name in ("bell_frame", "bell0", "bell1")]),
            "casting": np.hstack([person(f"casting{heat}") for heat in range(3)]),
            "castaway": np.hstack([person(f"castaway{n}") for n in range(2)])}
