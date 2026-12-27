"""Windows, letters, dice and the small things that are the same everywhere."""

import numpy as np

from core import INDEX, blank, grid, paste, shift
from glyphs import DIGITS, letters, tails

KEY = {
    "k": "ink", "p": "paper", "D": "deep", "w": "white", "t": "steel", "T": "iron", "y": "gold", "o": "ember",
    "r": "red", "R": "wine", "b": "brown", "d": "dark", "c": "sky", "n": "tan",
}


SHADOW = 3


def window():
    """The nine tiles of a window: a silver frame with a stud in each corner.

    It throws a shadow to the lower right, which begins a little further in. The
    dark line around it is cut off at the top and the left, where the light falls:
    that centres the text, which has more room below and to the right.
    """
    out = blank(25, 25, "paper")
    lines = ["ink", "white", "steel", "iron", "deep"]
    for depth, light in enumerate(lines):
        dark = ["ink", "steel", "iron", "iron", "ink"][depth]
        end = 24 - SHADOW - depth
        out[depth, depth : end + 1] = INDEX[light]
        out[depth : end + 1, depth] = INDEX[light]
        out[end, depth : end + 1] = INDEX[dark]
        out[depth : end + 1, end] = INDEX[dark]
    stud = grid([".kkkk.", "kwyybk", "kyyybk", "kyybbk", "kbbbnk", ".kkkk."], {**KEY, "n": "brown"})
    far = 19 - SHADOW
    for x in (0, far):
        for y in (0, far):
            paste(out, stud, x, y)
            corner = out[y : y + 6, x : x + 6]
            corner[0 if y == 0 else 5, 0 if x == 0 else 5] = 0
    out = out[1:, 1:]
    # The studs reach one dot into the tiles that are repeated between them.
    out[:8, 15], out[16:, 15] = out[:8, 14], out[16:, 14]
    out[15, :8], out[15, 16:] = out[14, :8], out[14, 16:]
    out[SHADOW:, -SHADOW:] = out[-SHADOW:, SHADOW:] = INDEX["ink"]
    out[:SHADOW, -SHADOW:] = out[-SHADOW:, :SHADOW] = 0
    return out


CURSOR = grid(["pkkppppp", "kwykpppp", "kwyykppp", "kwyyykpp", "kyyybkpp", "kyybkppp", "kybkpppp", "pkkppppp"], KEY)
MORE = grid(["pppppppp", "kkkkkkkp", "kwwwwtkp", "pkwwtkpp", "pkwwtkpp", "ppkwkppp", "pppkpppp", "pppppppp"], KEY)


def gauge(filled):
    """A piece of a bar, with `filled` pixels of it full."""
    out = blank(8, 8, "paper")
    out[1:7] = INDEX["ink"]
    out[2:6] = INDEX["deep"]
    for y, color in ((2, "white"), (3, "gold"), (4, "ember"), (5, "red")):
        out[y, :filled] = INDEX[color]
    return out


PIPS = {
    0: [],
    1: [(7, 7)],
    2: [(4, 4), (10, 10)],
    3: [(4, 4), (7, 7), (10, 10)],
    4: [(4, 4), (10, 4), (4, 10), (10, 10)],
    5: [(4, 4), (10, 4), (7, 7), (4, 10), (10, 10)],
    6: [(4, 4), (10, 4), (4, 7), (10, 7), (4, 10), (10, 10)],
}


def die(value):
    """A die of bone that shows `value`."""
    out = blank(16, 16, "paper")
    out[2:15, 1:15] = INDEX["ink"]
    out[1:15, 2:14] = INDEX["ink"]
    out[2:14, 2:14] = INDEX["white"]
    out[13, 3:14] = out[3:14, 13] = INDEX["steel"]
    out[12, 12] = INDEX["steel"]
    out[13, 13] = INDEX["iron"]
    for x, y in PIPS[value]:
        out[y : y + 2, x : x + 2] = INDEX["red" if value == 1 else "ink"]
        out[y + 1, x + 1] = INDEX["wine" if value == 1 else "iron"]
    return out


def digit(value):
    """A number for the picture itself: white, with a line around it."""
    rows = bytes.fromhex(DIGITS[value])
    lines = np.array([[row >> (7 - x) & 1 for x in range(8)] for row in rows], bool)
    out = blank(8, 8, "ink")
    out[lines] = INDEX["white"]
    out[4:][lines[4:]] = INDEX["gold"]
    out[~lines & ~shift(lines, 1, 0) & ~shift(lines, -1, 0) & ~shift(lines, 0, 1) & ~shift(lines, 0, -1)] = 0
    return out


def ui():
    """The parts of windows in a row."""
    frame = window()
    row = [frame[y : y + 8, x : x + 8] for y in (0, 8, 16) for x in (0, 8, 16)]
    row += [CURSOR, MORE, gauge(8), gauge(4), gauge(0), blank(8, 8, "paper")]
    # The corners beside the shadow, for windows with nothing to see behind them.
    row += [np.where(corner > 0, corner, INDEX["ink"]) for corner in (row[2], row[6])]
    # What is seen through an open door.
    row.append(blank(8, 8, "ink"))
    return np.hstack(row)


def dice():
    """The six sides of a die, and one with nothing on it."""
    return np.hstack([die(value) for value in (*range(1, 7), 0)])


def digits():
    """The numbers that fly off in a fight."""
    return np.hstack([digit(value) for value in range(10)])


def font():
    """The 96 letters, thin and white on the paper of a window, and their tails."""
    out = blank(128, 96, "paper")
    for below, drawn in ((0, letters()), (96, tails())):
        for name, rows in drawn.items():
            at = ord(name) - 32 + below
            lines = np.array([[dot == "#" for dot in row] for row in rows])
            cell = out[at // 16 * 8 :, at % 16 * 8 :][: lines.shape[0], : lines.shape[1]]
            cell[lines] = INDEX["white"]
    return out
