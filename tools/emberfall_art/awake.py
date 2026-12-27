"""The people of Hearthrow, awake: whoever stood there in rime gets back hair, a face and a coat.

They are part of the picture of the city, so they are painted into its tiles: the head is in
those of the tops, and the rest in those of the ground.
"""

import re

import numpy as np

from colors import COLORS
from core import MAPS

# What of the sun is on their tiles, and what they wear.
AWAKE = "sunny-z0 sunny-z1 sunny-z2 sunny-z3 sunny-z4 sunny-z5 sunny-j1 ink p2 t0 t1 r1 r2 w1 w2"

# From the light side to the dark one.
BROWN, WHITE, RED, BLUE, WOOL = ("t1", "t1", "t0"), ("sunny-z5", "sunny-z5", "sunny-z3"), ("r2", "r2", "r1"), ("w2", "w2", "w1"), ("t1", "t1", "t0")
SKIN = ("sunny-z3", "sunny-z3", "p2")
# Who has which hair and coat, and between which columns each row of the coat is.
MAN = (BROWN, BLUE, [(3, 12)] * 5 + [(3, 13)] * 5 + [(3, 12)] * 2)
WOMAN = (BROWN, RED, [(3, 12)] * 4 + [(2, 13)] * 4 + [(1, 14)] * 4)
CHILD = (BROWN, RED, [(4, 12)] * 4 + [(3, 13)] * 8)
ELDER = (WHITE, WOOL, [(3, 11)] * 4 + [(2, 12)] * 8)
WHO = {"still_man": MAN, "still_at_the_pier": MAN, "still_woman": WOMAN, "still_at_the_table": WOMAN,
       "still_child": CHILD, "still_at_the_door": CHILD, "still_elder": ELDER}
# How many rows of a face can be seen below the hair.
FACE = 5
# Two tiles wide, two high, and the head is as much again.
SIDE = 16


def map_of(name):
    """The numbers of the tiles of an area, and what stands on it."""
    # The editor may have put a comment below the first line of the map.
    lines = [line for line in (MAPS / f"{name}.map").read_text().splitlines() if not line.startswith("#")]
    first = next(at for at, line in enumerate(lines) if line.startswith("map ")) + 1
    high = int(lines[first - 1].split()[2])
    people = [re.match(r"thing sight (\d+) (\d+) says=(\w+)", line) for line in lines]
    return np.array([line.split() for line in lines[first : first + high]], int), [found.groups() for found in people if found]


def shade(ramp, column, first, last):
    """The light comes from the left."""
    return ramp[min(2, (column - first) * 3 // max(1, last - first))]


def head(picture, look):
    """Hair where the snow lay, a face below that, and the collar of a coat."""
    hair, coat, _ = look
    solid = picture[..., 3] > 0
    rows = np.flatnonzero(solid.any(axis=1))
    snow = (picture[..., :3] == COLORS["sunny-z5"]).all(axis=2) & solid
    chin = next(row for row in rows[::-1] if snow[row].sum() > 3) + 1
    for row in rows:
        columns = np.flatnonzero(solid[row])
        ramp = hair if row < chin - 1 else SKIN if row < chin + FACE - 1 else coat
        for column in columns:
            picture[row, column, :3] = COLORS[shade(ramp, column, columns[0], columns[-1] + 1)]
        if row == chin + 1 and len(columns) > 6:
            for eye in (2, 5):
                picture[row, columns[0] + eye, :3] = COLORS["ink"]


def body(picture, look):
    """The coat, down to the boots."""
    _, coat, rows = look
    for row, (first, last) in enumerate(rows):
        for column in range(first, last):
            picture[row, column, :3] = COLORS[shade(coat, column, first, last)]
    boots = np.zeros((SIDE - len(rows), SIDE), bool)
    for snow in ("sunny-z4", "sunny-z5"):
        boots |= (picture[len(rows) :, :, :3] == COLORS[snow]).all(axis=2)
    picture[len(rows) :, :, :3][boots] = COLORS["t0"]
    # What shone in the rime has the colour of a hand, as there is no room for both.
    shine = (picture[..., :3] == COLORS["sunny-i1"]).all(axis=2)
    picture[..., :3][shine] = COLORS["sunny-z3"]


def wake(sheet, name, tops):
    """Everybody who stands in an area, painted into its sheet. The heads are `tops` tiles behind."""
    cells, people = map_of(name)
    wide = sheet.shape[1] // 8
    awake = sheet.copy()
    for x, y, who in people:
        if who not in WHO:
            continue
        x, y = int(x) // 8, int(y) // 8
        for numbers, painter in ((cells[y - 2 : y, x : x + 2] + tops, head), (cells[y : y + 2, x : x + 2], body)):
            places = [(at, divmod(int(number), wide)) for at, number in np.ndenumerate(numbers)]
            whole = np.zeros((SIDE, SIDE, 4), np.uint8)
            for at, place in places:
                whole[tile(at)] = sheet[tile(place)]
            painter(whole, WHO[who])
            for at, place in places:
                awake[tile(place)] = whole[tile(at)]
    return awake


def tile(place):
    """The dots of a tile in a picture."""
    row, column = place
    return slice(row * 8, row * 8 + 8), slice(column * 8, column * 8 + 8)
