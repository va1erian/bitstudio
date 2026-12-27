"""Sparkles, blows, and the hand that points, which are drawn: they are marks, not things.
The flames beside them are renders of `treasure.py`."""

import numpy as np

from core import INDEX, blank, grid
from develop import person
from ui import KEY

HAND = grid(
    [
        "................",
        "....kkkk........",
        "...kwwwwkkkkkk..",
        "..kwwwwwwwwwwwk.",
        ".kwwwwwwwwwwwwwk",
        "kttwwwtkkkkkkkk.",
        "krtwwwwwwtk.....",
        "krRtwwtkkkk.....",
        "krRtwwwwtk......",
        ".kRTtwtkkk......",
        "..kTTtwwtk......",
        "...kkTttk.......",
        ".....kkk........",
        "................",
        "................",
        "................",
    ],
    KEY,
)

SPARKLES = [
    grid(
        [
            ".......c........",
            ".......c........",
            ".......w........",
            "......cwc.......",
            "......cwc.......",
            ".....ccwcc......",
            "...ccwwwwwcc....",
            "ccwwwwwwwwwwwcc.",
            "...ccwwwwwcc....",
            ".....ccwcc...c..",
            "......cwc...cwc.",
            "......cwc....c..",
            ".......w........",
            "..c....c........",
            ".cwc...c........",
            "..c.............",
        ],
        KEY,
    ),
    grid(
        [
            "............c...",
            "............w...",
            "..........ccwcc.",
            "............w...",
            "............c...",
            "....c...........",
            "....w...........",
            "...cwc..........",
            ".ccwwwcc....c...",
            "...cwc.....cwc..",
            "....w.......c...",
            "....c...........",
            ".........c......",
            "........cwc.....",
            ".........c......",
            "................",
        ],
        KEY,
    ),
]


def ember():
    """A spark."""
    return grid(["................"] * 5 + ["......oo........", ".....oyyo.......", "....oywwyo......", ".....oyyo.......", "......oo........"] + ["................"] * 6, KEY)


def slashes():
    """The mark of a blade as it opens and as it fades. Each is 24 dots wide: the first is cut
    at its left and the second at its right, where there is nothing."""
    return np.hstack([slash(0)[:, 8:], slash(1)[:, :24]])


def slash(turn):
    """One of the two moments of that mark: a thin crescent in 32 by 32 dots."""
    rows, columns = np.indices((32, 32)) + 0.5
    out = blank(32, 32)
    outer = np.hypot(columns - 34, rows - 32)
    inner = np.hypot(columns - 37.5, rows - 35)
    thick = 32 - outer
    inside = (outer < 32) & (inner > 32.2)
    along = np.arctan2(32 - rows, 34 - columns) / (np.pi / 2)
    seen = along > 0.38 if turn == 0 else along < 0.66
    for least, color in ((0, "sky"), (0.7, "white")):
        out[inside & seen & (thick > least)] = INDEX[color]
    if turn == 1:
        out[(rows + columns).astype(int) % 3 == 0] = 0
    return out


# What glitters on a crystal: a small star and a large one, in colours that it has too.
STARS = [
    grid(["........", "........", "...t....", "..twt...", "...t....", "........", "........", "........"], KEY),
    grid(["...t....", "...t....", "...w....", "ttwwwtt.", "...w....", "...t....", "...t....", "........"], KEY),
]


def glint():
    """The two moments of the glitter on a crystal."""
    return np.hstack(STARS)


# The colours of a fire that belongs to somebody else, for those of a warm one.
COOLED = {"red": "deep", "wine": "ink", "ember": "iron", "gold": "sky", "brown": "ink"}

# The place of an ember that is not there.
SOCKET = grid(["................"] * 9 + ["..kkkkkkkkkkkk..", ".kwttttttttttTk.", ".ktkkkkkkkkkkTk.", "..kttTTTTTTTTk..",
                                          "...kkTTTTTTkk...", ".....kkkkkk.....", "................"], KEY)


def embers():
    """A cold flame, which the game mirrors to make it flicker, and an empty place for one."""
    flame = person("flame0")
    cold = flame.copy()
    for warm, cool in COOLED.items():
        cold[flame == INDEX[warm]] = INDEX[cool]
    return np.hstack([cold, SOCKET])


def effects():
    """All small effects in a row, as `world.rv` numbers them."""
    return np.hstack([*(person(f"flame{turn}") for turn in range(3)), *SPARKLES, ember(), HAND])
