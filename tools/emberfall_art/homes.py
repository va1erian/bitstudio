"""The houses of Oster and of Saltmere. They are built like those of Emberfall and share their
tiles, and only the colours are others: soot lies on everything in Oster, and frost in Saltmere.

As in `pallor.py`, each colour of a house has one of its own there. They were computed: less
colour, the light of the place, and then the nearest that a Mega Drive can tell from all others.
"""

import re

import numpy as np

SOOTED = {
    "soot-ink": (13, 9, 13),
    "soot-r0": (54, 23, 29),
    "soot-r1": (116, 52, 52),
    "soot-r2": (144, 52, 52),
    "soot-r3": (145, 87, 87),
    "soot-s1": (54, 52, 87),
    "soot-s2": (92, 90, 95),
    "soot-s3": (124, 122, 124),
    "soot-s4": (157, 154, 152),
    "soot-t0": (47, 30, 27),
    "soot-t1": (74, 53, 39),
    "soot-p1": (103, 79, 57),
    "soot-p2": (135, 107, 77),
    "soot-p3": (163, 133, 100),
    "soot-g0": (15, 25, 28),
    "soot-g1": (24, 47, 35),
    "soot-g2": (44, 70, 42),
    "soot-g3": (72, 95, 52),
    "soot-g4": (101, 116, 63),
    "soot-g5": (141, 141, 83),
    "soot-fw": (189, 173, 147),
    "soot-w1": (52, 52, 116),
    "soot-w2": (58, 82, 98),
    "soot-w3": (100, 120, 124),
    # A fire, whose colour in Emberfall is that of the beds.
    "soot-glow": (253, 172, 52),
}
FROSTED = {
    "frost-ink": (16, 16, 25),
    "frost-r0": (55, 52, 87),
    "frost-r1": (116, 87, 87),
    "frost-r2": (141, 114, 122),
    "frost-r3": (206, 172, 172),
    "frost-s1": (81, 95, 125),
    "frost-s2": (117, 138, 171),
    "frost-s3": (158, 186, 221),
    "frost-s4": (201, 235, 255),
    "frost-t0": (56, 51, 61),
    "frost-t1": (89, 89, 92),
    "frost-p1": (126, 130, 134),
    "frost-p2": (166, 176, 180),
    "frost-p3": (201, 219, 230),
    "frost-g0": (23, 39, 54),
    "frost-g1": (38, 72, 75),
    "frost-g2": (65, 108, 97),
    "frost-g3": (98, 148, 126),
    "frost-g4": (134, 183, 157),
    "frost-g5": (181, 226, 204),
    "frost-fw": (240, 255, 255),
    "frost-w1": (58, 92, 144),
    "frost-w2": (85, 131, 190),
    "frost-w3": (137, 192, 250),
}
HOMES = ("soot", "frost")
# Where the fire of a house is, in tiles: as in `is_cold` of story_haven.rv.
HEARTH = slice(4, 7), slice(12, 16)


def there(place, palette):
    """A palette of a house as it is in another place."""
    names = [f"{place}-{name}" for name in palette.split()]
    return " ".join(names + ["soot-glow"] * (place == "soot" and len(names) < 15))


def fires(plan):
    """The numbers of the tiles that a map of a house has at its hearth."""
    rows = [line.split() for line in plan.splitlines() if re.match(r"[.\d]", line)]
    return {int(tile) for row in rows[HEARTH[0]] for tile in row[HEARTH[1]] if tile != "."}


def moved(picture, index, place, burning=()):
    """A sheet of a house as it is in another place. `burning` are the tiles with its fire."""
    out = picture.copy()
    for name, number in index.items():
        if f"{place}-{name}" in index:
            out[picture == number] = index[f"{place}-{name}"]
    for tile in burning if f"{place}-glow" in index else ():
        y, x = tile // (picture.shape[1] // 8) * 8, tile % (picture.shape[1] // 8) * 8
        part = slice(y, y + 8), slice(x, x + 8)
        out[part][picture[part] == index["r3"]] = index[f"{place}-glow"]
    return out
