"""Flames, sparkles, blows, and the hand that points."""

import numpy as np

from core import INDEX, blank, grid, noise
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


def flame(turn):
    """A tongue of fire, 16 by 16, in one of three moments."""
    rows, columns = np.indices((16, 16))
    rough = noise(16, 4, 90)
    lick = np.roll(rough, -turn * 5, axis=0)
    sway = np.sin(rows * 0.6 + turn * 2.1) * (15 - rows) * 0.12
    reach = np.clip((rows + 1) / 11, 0, 1) ** 0.8 * 6.6 * np.where(rows > 12, 1 - (rows - 12) * 0.13, 1)
    far = np.abs(columns - 7.5 - sway) / np.maximum(reach, 0.1)
    heat = 1.12 - far - (1 - rows / 15) * 0.42 + (lick - 0.5) * 0.75
    out = blank(16, 16)
    for least, color in ((0.10, "wine"), (0.2, "red"), (0.36, "ember"), (0.56, "gold"), (0.8, "white")):
        out[heat > least] = INDEX[color]
    return out


def fire(turn):
    """The flame of Emberfall in its bowl, 32 by 32: tongues that lean and part."""
    rows, columns = np.indices((32, 32))
    lick = np.roll(noise(32, 8, 92) * 0.6 + noise(32, 4, 93) * 0.4, -turn * 11, axis=0)
    heat = np.full((32, 32), -1.0)
    for middle, high, half in ((8, 19, 5.5), (16, 29, 8.0), (24, 21, 5.5)):
        up = (31 - rows) / high
        sway = np.sin(rows * 0.34 + turn * 2.1 + middle) * up * 2.4
        reach = np.clip(1 - up, 0, 1) ** 0.75 * half
        heat = np.maximum(heat, 1.25 - np.abs(columns + 0.5 - middle - sway) / np.maximum(reach, 0.3) - up * 0.42)
    heat += (lick - 0.5) * 0.8 - np.clip(rows - 28, 0, 3) * 0.12
    out = blank(32, 32)
    for least, color in ((0.08, "wine"), (0.2, "red"), (0.38, "ember"), (0.62, "gold"), (0.92, "white")):
        out[heat > least] = INDEX[color]
    return out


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
    return np.hstack([flame(0), flame(1), flame(2), *SPARKLES, ember(), HAND])
