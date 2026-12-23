"""What stands between the houses, as high as the people who use it."""

import numpy as np

from buildings import BLOCKS, MIXED, TIMBER, beam
from core import INDEX, blank, grid, paste
from light import dithered, normals, shine


def solid(mask, names, tone=0.0, flat=1.0):
    """One smooth body under the lamp."""
    out = blank(mask.shape[1], mask.shape[0])
    colors = dithered(shine(normals(mask, flat)) + tone, names)
    out[mask] = colors[mask]
    return out


def ring(width, height, thick):
    """The pixels of a flat ring seen from above, and of the hole in it."""
    rows, columns = np.indices((height, width)) + 0.5
    dx, dy = (columns - width / 2) / (width / 2), (rows - height / 2) / (height / 2)
    hole = np.hypot(dx * width / (width - thick * 2), dy * height / (height - thick * 1.5)) < 1
    whole = np.hypot(dx, dy) < 1
    return whole & ~hole, hole


def tub(width, high, thick, names=BLOCKS, tone=0.0):
    """A round wall of stones with an opening, seen a little from above."""
    flat = width * 2 // 5
    out = blank(width, flat + high)
    rim, hole = ring(width, flat, thick)
    rows, columns = np.indices(out.shape) + 0.5
    # The outside goes down from the front half of the rim.
    bow = np.sqrt(np.clip(1 - ((columns - width / 2) / (width / 2)) ** 2, 0, 1)) * flat / 2
    front = (rows > flat / 2) & (rows < flat / 2 + bow + high) & (bow > 0)
    angle = np.arcsin(np.clip((columns / width - 0.5) * 2, -1, 1)) / np.pi + 0.5
    down = rows - flat / 2 - bow
    course = (down // 6).astype(int)
    joint = (down % 6 < 1) | ((angle * width * 0.17 + course % 2 * 0.5) % 1 < 0.13)
    out[front] = dithered(0.95 - angle * 0.85 - down / high * 0.15 - joint * 0.3 + tone, names)[front]
    top = np.zeros(out.shape, bool)
    top[:flat] = rim
    out[top] = dithered(1.0 - columns / width * 0.35 + tone, names)[top]
    dark = np.zeros(out.shape, bool)
    dark[:flat] = hole
    out[dark] = INDEX["ink"]
    # The far inside of the wall is seen, and the sun reaches its right part.
    inside = dark & ~np.roll(dark, 4, 0)
    out[inside] = dithered(0.1 + columns / width * 0.55, names)[inside]
    return out


def well():
    """A well with a roof on two posts and a bucket: 36 wide and 50 high."""
    out = blank(36, 50)
    paste(out, tub(32, 14, 3), 2, 24)
    for x, tone in ((3, 0.1), (29, -0.15)):
        paste(out, beam(4, 26, tone), x, 10)
    paste(out, beam(24, 3, 0), 6, 17)
    out[19:27, 18] = INDEX["p3"]
    paste(out, solid(np.ones((7, 8), bool), TIMBER), 14, 26)
    out[28, 14:22] = INDEX["s2"]
    rows, columns = np.indices((15, 36))
    slope = np.abs(columns - 17.5) < 7 + rows * 0.8
    lap = np.choose(rows % 4, [-0.3, 0.1, 0.05, -0.05]) - ((columns + rows // 4 * 3) % 6 == 0) * 0.2
    cover = dithered(0.85 - columns / 36 * 0.4 + lap, "r0 r1 r2 r3")
    cover[13] = INDEX["p2"]
    cover[14] = INDEX["t0"]
    paste(out, np.where(slope, cover, 0), 0, 0)
    return out


def brazier():
    """The bowl of Emberfall, of dark stone on three steps: 40 wide, 44 high."""
    out = blank(40, 44)
    for y, inset, high in ((36, 0, 8), (30, 4, 7), (25, 9, 6)):
        wide = 40 - inset * 2
        across = np.arange(wide)[None] / wide
        step = np.repeat(across, high, 0) * -0.5
        step[:2] += 0.95
        step[2:] += 0.62
        paste(out, dithered(step, BLOCKS), inset, y)
        out[y + high - 1, inset : inset + wide] = INDEX["s1"]
    paste(out, beam(10, 10, 0), 15, 17)
    out[17:27, 15:25] = dithered(0.9 - np.indices((10, 10))[1] / 10 * 0.8, BLOCKS)
    paste(out, tub(34, 7, 4, "ink s1 s2 s3 s4", 0.02), 3, 0)
    coals = grid(["..xRx..RxxR..xx.", "xRxOxRxxRxOxRxRx", ".xRxRxOxRxRxxRx."], MIXED)
    paste(out, coals, 12, 6)
    return out


def sign_post():
    """An arrow of wood on a post: 28 wide and 30 high."""
    out = blank(28, 30)
    paste(out, beam(5, 30, 0.0), 12, 0)
    board = beam(28, 13, 0.18)
    rows, columns = np.indices(board.shape)
    board[(columns > 21 + (6 - np.abs(rows - 6))) | (columns < 1)] = 0
    board[-1] = np.where(board[-1] > 0, INDEX["t0"], 0)
    for y, words in ((4, ((4, 10), (12, 20))), (8, ((4, 8), (10, 17)))):
        for start, end in words:
            board[y, start:end] = INDEX["t0"]
    paste(out, board, 0, 4)
    tufts = grid(["g...g..g.g..g", ".g.gg.g.gg.g.", "gggggggggggg."], MIXED)
    paste(out, tufts, 8, 27)
    return out


def fence(left, right):
    """One cell of a fence, 26 high, whose rails go on to its neighbours."""
    out = blank(16, 26)
    for y in (6, 14):
        rail = beam(16, 4, 0.05)
        rail[-1] = INDEX["t0"]
        start, end = 0 if left else 7, 16 if right else 9
        paste(out, rail[:, start:end], start, y)
    post = beam(6, 24, 0.12)
    post[0, [0, 5]] = 0
    paste(out, post, 5, 2)
    out[2, 6:10] = INDEX["p3"]
    return out


def crate():
    """A box of carrots, for the corner of a shop: 20 wide and 20 high."""
    out = blank(20, 20)
    for y in (7, 11, 15):
        paste(out, beam(20, 4, 0.05), 0, y)
        out[y + 3] = INDEX["t0"]
    for x in (0, 16):
        paste(out, beam(4, 13, 0.1 if x == 0 else -0.2), x, 7)
    rows, columns = np.indices((7, 7)) + 0.5
    carrot = solid(np.hypot(columns - 3.5, rows - 3.5) < 3.4, "r0 r1 r2 r3", 0.1)
    for x, y in ((3, 0), (9, 0), (1, 3), (7, 3), (13, 3)):
        paste(out, carrot[: 8 - y], x, y)
    return out
