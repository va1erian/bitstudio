"""Grounds from few pieces. How the ground around a corner of four cells looks depends
only on those four. So each four that an area has is rendered once, on a sheet of
swatches, and the area is put together from the middles of these.

Imported by Blender's Python and by the other one.
"""

import numpy as np

from plans import VILLAGE
from plans_bright import GLASS_ROAD
from plans_cave import CAVE
from plans_green import EAST_ROAD, GATE_ROAD, LANDING, LANDING_LOW, OLD_SHRINE, TOLL_BRIDGE
from plans_hearth import HEARTHROW
from plans_mountains import MOUNTAINS
from plans_north import HAVEN
from plans_oster import MINE, OSTER, SLAG_ROAD
from plans_snow import CELLAR, FROZEN_PIER, LAKE, WATCHTOWER
from space import CELL

TURF, ROAD, WATER, SAND, SNOW, CREST, ICE = range(7)
ROOM, ROCK = range(2)

# The plans of areas that share a sheet of swatches, and what the ground is below each letter;
# it is 0 below all others.
KINDS = {
    "village": ((VILLAGE,), {**dict.fromkeys("-umhHkf|", ROAD), "~": WATER}),
    "cave": ((CAVE,), {"@": ROCK}),
    "mountains": ((MOUNTAINS,), {**dict.fromkeys("-TMfoLClkqP", ROAD), **dict.fromkeys("~=", WATER),
                              **dict.fromkeys(",abs", SNOW), **dict.fromkeys("#^%WJS", CREST)}),
    "snow": ((FROZEN_PIER, LAKE, WATCHTOWER, CELLAR),
             {"-": ROAD, **dict.fromkeys("~jO", WATER), **dict.fromkeys("Io", ICE)}),
    "hearth": ((HEARTHROW,), dict.fromkeys("~j", WATER)),
    "haven": ((HAVEN,), {"-": ROAD, "L": ROAD, "~": WATER, "=": WATER, "M": WATER}),
    "green": ((GATE_ROAD, TOLL_BRIDGE, EAST_ROAD, OLD_SHRINE, LANDING, LANDING_LOW),
              {**dict.fromkeys("-uhkMOD", ROAD), **dict.fromkeys("~=cj", WATER), **dict.fromkeys(":RLCl", SAND),
               **dict.fromkeys("^%XSHV#", CREST)}),
    "pool": ((CAVE,), {"~": WATER}),
    "slag": ((SLAG_ROAD, OSTER), {**dict.fromkeys("-lcnaDF*", ROAD), **dict.fromkeys("~J", WATER), **dict.fromkeys("^%S", CREST)}),
    "mine": ((MINE,), {"@": ROCK}),
    "ice": ((MINE,), {"~": WATER}),
    "road": ((GLASS_ROAD,), {**dict.fromkeys("~J", WATER), **dict.fromkeys(":-_rpXM@", SAND)}),
}
# The renders of the sheets, and which of `KINDS` each is for.
SHEETS = {"village_ground": "village", "rim": "cave", "shore": "pool",
          "mountains_ground": "mountains", "snow_ground": "snow", "haven_ground": "haven", "hearth_ground": "hearth",
          "green_ground": "green", "road_ground": "road", "slag_ground": "slag", "mine_rim": "mine", "pit_ice": "ice"}
# Swatches in a row of the sheet.
ACROSS = 12
SWATCH = 2 * CELL


def corners(area, plan):
    """For each corner of the cells, also those at the edge, the kinds of the ground in the
    four around it, from the upper left to the lower right."""
    letters = KINDS[area][1]
    ground = np.select([plan == letter for letter in letters], list(letters.values()), 0)
    ground = np.pad(ground, 1, mode="edge")
    return np.stack([ground[:-1, :-1], ground[:-1, 1:], ground[1:, :-1], ground[1:, 1:]], -1)


def fours(area):
    """The different ones of `corners` in all plans of the area."""
    return np.unique(np.concatenate([corners(area, plan).reshape(-1, 4) for plan in KINDS[area][0]]), axis=0)


def sheet(area):
    """The kinds of the cells of the sheet of swatches."""
    different = fours(area)
    out = np.zeros((-(-len(different) // ACROSS) * 2, ACROSS * 2), int)
    for n, four in enumerate(different):
        row, column = n // ACROSS * 2, n % ACROSS * 2
        out[row : row + 2, column : column + 2] = four.reshape(2, 2)
    return out


def size(area):
    """The size of the render of the sheet."""
    rows, columns = sheet(area).shape
    return columns * CELL, rows * CELL


def noted(name):
    """What is written down beside a render of a sheet: the kinds that it shows."""
    return "\n".join("".join(map(str, row)) for row in sheet(SHEETS[name]).tolist()) + "\n"


def note(name, renders):
    """Writes down what the render `name` in the folder `renders` shows."""
    (renders / f"{name}.txt").write_text(noted(name), "utf-8")


def demand(name, renders):
    """Stops if the render of a sheet is older than the plans. Once an area has a corner that it had
    not before, the others have other places on the sheet, and all of the ground would be wrong."""
    known = renders / f"{name}.txt"
    if not known.exists() or known.read_text("utf-8") != noted(name):
        raise SystemExit(f"The plans have changed since `{name}` was rendered. Render it again: make.py {name}")


def laid(swatches, area, plan):
    """The ground of a whole plan, from the render of the sheet of its area."""
    number = {tuple(four): n for n, four in enumerate(fours(area))}
    which = np.apply_along_axis(lambda four: number[tuple(four)], -1, corners(area, plan))
    half = CELL // 2
    rows, columns = which.shape
    out = np.zeros((rows * CELL, columns * CELL), swatches.dtype)
    for (row, column), n in np.ndenumerate(which):
        top, left = n // ACROSS * SWATCH + half, n % ACROSS * SWATCH + half
        out[row * CELL : (row + 1) * CELL, column * CELL : (column + 1) * CELL] = (
            swatches[top : top + CELL, left : left + CELL])
    return out[half:-half, half:-half]
