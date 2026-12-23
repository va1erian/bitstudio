"""Furniture, as large as people need it."""

import numpy as np

from buildings import BLOCKS, MIXED, TIMBER, beam, masonry
from core import INDEX, blank, grid, paste
from light import dithered
from props import solid

KEY = {**MIXED, "G": "g3", "B": "w1", "W": "w3", "P": "g1"}
CLOTH = "r0 r1 r1 r2 r3"
LINEN = "s2 s3 s4 s4"


def board(width, height, tone=0.0):
    """A flat piece of wood, lit from its left end."""
    rows, columns = np.indices((height, width))
    grain = np.sin(columns * 0.35 + np.sin(rows * 1.7) * 2) * 0.05
    return dithered(0.72 - columns / width * 0.24 - rows / height * 0.1 + grain + tone, TIMBER)


def books(width, high, seed):
    """A row of books of different heights, some of them leaning."""
    rng = np.random.default_rng(seed)
    out = blank(width, high)
    x = 0
    while x < width - 2:
        wide = int(rng.integers(3, 5))
        tall = high - int(rng.integers(0, 4))
        dark, body, light = [("r0", "r1", "r2"), ("w1", "w1", "w3"), ("g1", "g1", "g3"), ("t0", "t1", "p2"), ("s1", "s2", "s4")][int(rng.integers(0, 5))]
        out[high - tall :, x : x + wide] = INDEX[body]
        out[high - tall :, x] = INDEX[light]
        out[high - tall :, min(x + wide, width) - 1] = INDEX[dark]
        out[high - tall + 2, x : x + wide - 1] = INDEX["p3"]
        x += wide + (rng.random() < 0.15) * 2
    return out


def jar(names, width=8, high=9):
    """A jar with a lid."""
    rows, columns = np.indices((high, width)) + 0.5
    belly = (np.abs(columns - width / 2) < width / 2 - (rows < 4) - (rows > high - 1)) & (rows > 2)
    out = solid(belly, names, 0.1)
    out[0:2, 2 : width - 2] = INDEX["p2"]
    out[2, 2 : width - 2] = INDEX["t0"]
    return out


def shelf(seed):
    """A high case with books above: 40 wide and 46 high."""
    out = board(40, 46, 0.05)
    for y, high in ((4, 11), (18, 11), (32, 10)):
        out[y : y + high, 4:36] = INDEX["ink"]
        out[y : y + 2, 4:36] = INDEX["t0"]
        paste(out, beam(36, 3, 0.1), 2, y + high)
    paste(out, books(31, 10, seed), 4, 5)
    paste(out, books(15, 10, seed + 1), 4, 19)
    for x, y, names in ((21, 20, "w1 w2 w3"), (29, 20, "s1 s2 s3 s4"), (5, 33, "t0 t1 p2 p3"), (15, 33, "r0 r1 r2 r3"), (26, 33, "g1 g2 g3")):
        paste(out, jar(names), x, y)
    paste(out, beam(42, 4, 0.15), -1, 0)
    out[4:, 0], out[4:, 39] = INDEX["p2"], INDEX["t0"]
    return out


def bed():
    """A bed seen from its foot, with a quilt of diamonds: 30 wide, 46 high."""
    out = blank(30, 46)
    paste(out, board(30, 14, 0.1), 0, 0)
    paste(out, beam(30, 4, 0.2), 0, 0)
    for x in (0, 26):
        paste(out, beam(4, 46, 0.1 if x == 0 else -0.2), x, 0)
    rows, columns = np.indices((34, 22))
    sheet = dithered(1.0 - columns / 22 * 0.3 - (rows < 2) * 0.4, LINEN)
    paste(out, sheet, 4, 8)
    pillow = np.zeros((9, 18), bool)
    pillow[1:8] = pillow[:, 1:17] = True
    paste(out, solid(pillow, "s1 s2 s3 s4 s4", 0.18, 1.6), 6, 9)
    bulge = np.sin((columns + 0.5) / 22 * np.pi) * 0.14
    diamond = (np.abs((columns + 5) % 10 - 5) + np.abs(rows % 10 - 5)) == 5
    quilt = 0.72 - columns / 22 * 0.36 - rows / 34 * 0.14 + bulge - diamond * 0.3
    paste(out, dithered(quilt, CLOTH)[:22], 4, 20)
    paste(out, dithered(1.1 - columns / 22 * 0.4, LINEN)[:4], 4, 19)
    out[22, 4:26] = INDEX["r0"]
    paste(out, board(30, 8, 0.0), 0, 38)
    paste(out, beam(30, 3, 0.2), 0, 37)
    out[45] = INDEX["t0"]
    return out


def barrel():
    """A cask with two hoops: 20 wide and 27 high."""
    rows, columns = np.indices((27, 20)) + 0.5
    half = 8.4 + 1.5 * np.sin((rows - 3) / 24 * np.pi)
    across = (columns - 10) / half
    body = (np.abs(across) < 1) & (rows > 4) & (rows < 23 + np.sqrt(np.clip(1 - across**2, 0, 1)) * 4)
    round_light = 0.62 - across * 0.42 - np.clip(across - 0.5, 0, 1) * 0.3
    stave = np.abs(np.arcsin(np.clip(across, -1, 1)) * 3.2 % 1) < 0.16
    out = blank(20, 27)
    out[body] = dithered(round_light - stave * 0.2, TIMBER)[body]
    for y in (9, 19):
        sag = (rows - np.sqrt(np.clip(1 - across**2, 0, 1)) * 2).astype(int)
        hoop = body & (sag >= y - 1) & (sag <= y + 1)
        out[hoop] = dithered(round_light - 0.05, "ink s1 s2 s3 s4")[hoop]
    lid = np.hypot((columns - 10) / 8.6, (rows - 5) / 4) < 1
    out[lid] = dithered(0.5 - columns / 20 * 0.25 - (columns.astype(int) % 5 == 0) * 0.2, TIMBER)[lid]
    rim = lid & ~(np.hypot((columns - 10) / 7.2, (rows - 5) / 2.8) < 1)
    out[rim] = dithered(1.0 - columns / 20 * 0.7, TIMBER)[rim]
    return out


def hearth():
    """A fireplace with its mantel and a fire: 48 wide and 48 high."""
    out = masonry(48, 48, 7, 0.02)
    out[:, 44:] = masonry(48, 48, 7, -0.3)[:, 44:]
    rows, columns = np.indices(out.shape) + 0.5
    mouth = (np.abs(columns - 24) < 13) & (rows > 26 + ((columns - 24) / 13) ** 2 * 4) & (rows < 44)
    out[mouth] = INDEX["ink"]
    arch = (np.abs(columns - 24) < 16) & (rows > 22 + ((columns - 24) / 16) ** 2 * 5) & ~mouth & (rows < 44)
    out[arch] = dithered(0.95 - columns / 48 * 0.5 - (np.arctan2(columns - 24, 48 - rows) * 7 % 1 < 0.16) * 0.4, BLOCKS)[arch]
    # Soot, and the glow of the fire on the stones inside.
    glow = np.hypot(columns - 24, (rows - 42) * 1.1)
    lit = mouth & (glow < 13)
    out[lit] = dithered(1.0 - glow / 13, "ink r0 r0 r1", 1.0)[lit]
    sway = np.sin(rows * 0.55) * (44 - rows) * 0.10
    heat = 1.15 - np.abs(columns - 24 - sway) / (2 + (rows - 27) * 0.42).clip(0.4) - (44 - rows) / 40
    for least, color in ((0.05, "r1"), (0.25, "r2"), (0.45, "r3"), (0.68, "p3")):
        out[mouth & (heat > least) & (rows < 42)] = INDEX[color]
    paste(out, beam(20, 3, -0.1), 14, 41)
    paste(out, beam(52, 6, 0.15), -2, 14)
    out[20, :] = INDEX["t0"]
    paste(out, dithered(np.tile([[1.0], [0.8], [0.6], [0.3]], (1, 48)) - np.arange(48) / 48 * 0.3, BLOCKS), 0, 44)
    paste(out, jar("r0 r1 r2 r3"), 6, 5)
    paste(out, jar("s1 s2 s3 s4"), 33, 5)
    return out


def window():
    """Daylight between two curtains: 34 wide and 30 high."""
    out = blank(34, 30)
    paste(out, beam(30, 26, 0.1), 2, 2)
    rows, columns = np.indices((19, 24))
    sky = dithered(0.95 - rows / 19 * 0.5, "w2 w3 s4")
    hill = rows > 12 + np.sin(columns * 0.35) * 2
    sky[hill] = dithered(0.9 - columns / 24 * 0.5, "g1 g2 g3")[hill]
    paste(out, sky, 5, 5)
    out[5:24, 16:18] = INDEX["p1"]
    out[13, 5:29] = INDEX["p1"]
    out[5, 5:29] = INDEX["t0"]
    rows, columns = np.indices((24, 9))
    for x, flip in ((2, False), (23, True)):
        reach = np.where(rows < 13, 9 - rows * 0.25, 5.6 + (rows - 13) * 0.2)
        fold = 0.6 + np.sin(columns * 1.9) * 0.26 - rows / 24 * 0.12 - flip * 0.14
        side = columns[:, ::-1] if flip else columns
        paste(out, np.where(side < reach, dithered(fold, CLOTH), 0), x, 3)
    paste(out, beam(34, 3, 0.2), 0, 1)
    paste(out, beam(32, 4, 0.2), 1, 26)
    return out


def painting():
    """A framed view of the mountain in the east: 24 wide and 20 high."""
    out = board(24, 20, 0.2)
    out[2:18, 2:22] = INDEX["t0"]
    rows, columns = np.indices((14, 18))
    view = dithered(1.0 - rows / 14 * 0.7, "w2 w3 s4")
    peak = rows > 2 + np.abs(columns - 10) * 0.9
    view[peak] = np.where(columns < 10, INDEX["s3"], INDEX["s1"])[peak]
    view[peak & (rows < 6)] = INDEX["s4"]
    view[rows > 10] = INDEX["g2"]
    view[(rows > 11) & (columns < 9)] = INDEX["g3"]
    paste(out, view, 3, 3)
    return out


def counter(width):
    """A long table of boards, 20 high: its lower part is behind its cell."""
    out = blank(width, 20)
    paste(out, board(width, 9, 0.22), 0, 0)
    out[0] = INDEX["p3"]
    out[4, 2:-2] = INDEX["p1"]
    paste(out, beam(width, 3, 0.05), 0, 7)
    paste(out, board(width, 10, -0.22), 0, 10)
    out[10] = INDEX["t0"]
    for x in range(0, width, 16):
        out[12:18, x + 3 : x + 13] = board(10, 6, -0.05)
        out[12, x + 3 : x + 13] = out[12:18, x + 3] = INDEX["t0"]
        out[17, x + 4 : x + 13] = INDEX["p1"]
        out[10:, x] = INDEX["t0"]
    out[19] = INDEX["ink"]
    return out


LOAF = grid(["..0000000..", ".043333210.", "04323232210", "03222222110", ".000000000."], KEY)
BOOK = grid(["0000000000..", "0dddd0dddd0.", ".0d00d0d00d0", ".0dddd0dddd0", "..0d00d0d0d0", "..00000000000"], KEY)
SCALES = grid(["......3......", ".333333333332", ".c...3...c...", "c.c..3..c.c..", "ccc..3..ccc..", ".b...2...b...", "....222......", "...22222....."], KEY)
