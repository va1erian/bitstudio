"""Sparkles, blows, and the hand that points, which are drawn: they are marks, not things.
The flames beside them are renders of `treasure.py`."""

import numpy as np

import blends
from core import INDEX, NUMBER, blank, grid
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


# A flame on a candle, in two moments.
CANDLES = [
    grid([*rows, "..kwtk..", "..kwtk..", "..kwtk..", "..kwtk..", "...kk..."], KEY)
    for rows in (["...r....", "...yr...", "..ryyr..", "..ryyr..", ".ryyyyr.", ".ryywyr.", ".ryywyr.", ".ryywyr.", "..rwwr..", "...rr...",
                  "..kkkk.."],
                 ["....r...", "...ry...", "..ryyr..", ".ryyyr..", ".ryyyyr.", ".rywyyr.", ".rywyyr.", ".ryywyr.", "..rwwr..", "...rr...",
                  "..kkkk.."])
]


def candle():
    """A small flame that somebody holds."""
    return np.hstack(CANDLES)


# The colours of ash, for those of fire.
BURNT = {"wine": "dark", "red": "iron", "ember": "steel", "gold": "steel"}


def ash(wisp):
    """A wisp that has nothing left to burn."""
    return recolored(wisp, BURNT)


# The colours of a fire that belongs to somebody else, for those of a warm one.
COOLED = {"red": "deep", "wine": "ink", "ember": "iron", "gold": "sky", "brown": "ink"}

# The place of an ember that is not there.
SOCKET = grid(["................"] * 9 + ["..kkkkkkkkkkkk..", ".kwttttttttttTk.", ".ktkkkkkkkkkkTk.", "..kttTTTTTTTTk..",
                                          "...kkTTTTTTkk...", ".....kkkkkk.....", "................"], KEY)


def cold_flame(turn):
    """A flame that belongs to somebody else."""
    return recolored(person(f"flame{turn}"), COOLED)


def recolored(picture, colors):
    """The same dots, some of them in other colours."""
    table = np.arange(len(INDEX) + 1, dtype=NUMBER)
    for old, new in colors.items():
        table[INDEX[old]] = INDEX[new]
    return blends.changed(picture, table)


def embers():
    """A cold flame, which the game mirrors to make it flicker, and an empty place for one."""
    return np.hstack([cold_flame(0), SOCKET])


def glimmer():
    """The light in which foes come closer: a cold flame that burns."""
    return np.hstack([cold_flame(turn) for turn in range(3)])


def tracks():
    """Two steps in the snow: up or down, and across."""
    out = blank(16, 16)
    for x, y in ((4, 9), (9, 2)):
        out[y : y + 5, x : x + 3] = INDEX["navy"]
        out[y + 3, x : x + 3] = INDEX["blue"]
    return np.hstack([out, out.T])


def strike():
    """A line through words, with nothing around it."""
    out = blank(8, 8)
    out[4, :] = INDEX["ember"]
    return out


def draped():
    """A painting that leans against a wall, with a cloth over it that falls in folds."""
    out = blank(32, 32)
    for y in range(5, 32):
        wide = 10 + (y > 8) + (y > 20) + (y > 27)
        # The hem hangs lower between the folds.
        for x in range(16 - wide, 16 + wide):
            fold = (x + (y > 18)) % 6
            if y > 29 and fold in (0, 3):
                continue
            color = ("wine", "wine", "red", "red", "red", "wine")[fold]
            out[y, x] = INDEX["red" if y < 7 else color]
    for x in (8, 23):
        # The feet of the frame.
        out[30:32, x - 1 : x + 2] = INDEX["brown"]
    edge = out.copy()
    solid = out > 0
    around = solid.copy()
    around[1:] |= solid[:-1]
    around[:-1] |= solid[1:]
    around[:, 1:] |= solid[:, :-1]
    around[:, :-1] |= solid[:, 1:]
    edge[around & ~solid] = INDEX["ink"]
    return edge


def grandfather():
    """The same painting without its cloth: a king who looks like the one there is."""
    out = blank(32, 32)
    out[3:32, 5:27] = INDEX["ink"]
    out[4:31, 6:26] = INDEX["gold"]
    out[5:30, 7:25] = INDEX["brown"]
    out[6:29, 8:24] = INDEX["navy"]
    king = person("king-front")[4:27, 4:20]
    # An old painting has gone dark.
    out[6:29, 8:24][king > 0] = king[king > 0]
    return np.where(out == INDEX["white"], INDEX["steel"], out)


def ysra(walking):
    """The captain as she fights, from her sheet: she faces right, with a sword of wood."""
    out = blank(32, 32)
    # The third view looks left.
    out[:, :24] = walking[:, 96:120][:, ::-1]
    for step in range(13):
        x, y = 17 + step * 3 // 4, 23 - step
        out[y, x - 1 : x + 3] = [INDEX[color] for color in ("ink", "tan", "brown", "ink")]
    out[10, 26:28] = INDEX["ink"]
    out[23, 14:20] = INDEX["dark"]
    return out


def effects():
    """All small effects in a row, as `world.rv` numbers them."""
    return np.hstack([*(person(f"flame{turn}") for turn in range(3)), *SPARKLES, ember(), HAND])
