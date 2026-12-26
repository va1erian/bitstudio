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


def slash(turn):
    """The mark of a blade: a thin crescent, 32 by 32, that opens and fades."""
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


def effects():
    """All small effects in a row, as `world.rv` numbers them."""
    return np.hstack([*(person(f"flame{turn}") for turn in range(3)), *SPARKLES, ember(), HAND])
