"""The inside of the houses of Emberfall: one room for all of them."""

import numpy as np

import furniture as f
from buildings import beam, plaster
from core import INDEX, blank, paste
from light import dithered
from plans import HOUSE as PLAN
from terrain import darken
from stage import Stage
from village import cells, grounds

GROUND = {"_": "open", "t": "open", "c": "counter"}
WALL = 48


def boards(width, height):
    """A floor of long boards, each with its own grain and shade."""
    rows, columns = np.indices((height, width))
    row = rows // 8
    along = (columns + row * 13) % 64
    end = (along % 32 == 9).astype(float)
    grain = np.sin(along * 0.2 + np.sin(rows % 8 * 1.4) * 1.5) > 0.93
    tone = np.array([0.0, 0.05, -0.05, 0.03])[row % 4]
    value = 0.58 + tone + (rows % 8 == 0) * 0.2 - (rows % 8 == 7) * 0.5 - end * 0.4 - grain * 0.18
    return dithered(value, "t0 t1 p1 p2", 0.25)


def back_wall(width):
    """Three cells high: a beam, plaster, and panels of wood below."""
    out = np.tile(plaster(64, WALL), (1, width // 64 + 1))[:, :width]
    paste(out, beam(width, 7, 0.0), 0, 0)
    out[7] = INDEX["t0"]
    for x in range(0, width, 16):
        paste(out, f.board(16, 14, -0.1), x, WALL - 15)
        out[WALL - 15 :, x] = INDEX["t0"]
        out[WALL - 11 : WALL - 4, x + 4 : x + 13] = INDEX["t1"]
        out[WALL - 11, x + 4 : x + 13] = out[WALL - 11 : WALL - 4, x + 4] = INDEX["t0"]
        out[WALL - 4, x + 4 : x + 14] = INDEX["p2"]
    paste(out, beam(width, 3, 0.2), 0, WALL - 17)
    out[WALL - 1] = INDEX["ink"]
    return out


def carpet(width, height):
    """A woven carpet with a border and diamonds."""
    rows, columns = np.indices((height, width))
    diamond = (np.abs((columns + 0.5) % 16 - 8) + np.abs((rows + 0.5) % 16 - 8)).astype(int)
    out = dithered(0.40 - (diamond == 7) * 0.3 + (diamond < 5) * 0.16 + (diamond < 3) * 0.3, "r0 r1 r2 r3", 0.2)
    out[diamond < 1] = INDEX["s4"]
    inset = np.minimum(np.minimum(rows, height - 1 - rows), np.minimum(columns, width - 1 - columns))
    for depth, color in enumerate(("r0", "p2", "p3", "r0")):
        out[inset == depth] = INDEX[color]
    for y in (0, height - 1):
        out[y, ::2] = INDEX["p3"]
    return out


def side_walls(picture):
    """The walls to the left and right are seen from above."""
    height, width = picture.shape
    left = beam(8, height, 0.1)
    left[:, 7] = INDEX["ink"]
    paste(picture, left, 0, 0)
    right = beam(8, height, -0.1)
    right[:, 0] = INDEX["ink"]
    paste(picture, right, width - 8, 0)


def shadows(picture, plan):
    """Shade along the walls, and to the lower right of what stands about."""
    where = np.zeros(picture.shape, bool)
    where[WALL : WALL + 5, 8:-8] = True
    where[WALL:, 8:12] = True
    for x, y in cells(plan, "b") + cells(plan, "l"):
        where[y * 16 + 4 : y * 16 + 18, x * 16 + 4 : x * 16 + 21] = True
    counters = cells(plan, "c")
    left, right = counters[0][0] * 16, counters[-1][0] * 16 + 16
    foot = counters[0][1] * 16 + 16
    where[foot : foot + 4, left + 3 : right + 4] = True
    darken(picture, where)


def furnish(stage, plan):
    """Everything along the wall and in the room, the farthest first."""
    width = stage.ground.shape[1]
    for thing, x, y in (
        (f.shelf(3), 12, 2),
        (f.window(), 56, 7),
        (f.hearth(), width // 2 - 24, 2),
        (f.painting(), width // 2 + 28, 10),
        (f.shelf(8), width - 52, 2),
    ):
        stage.lay(thing, x, y, 0)
    x, y = cells(plan, "b")[-2]
    stage.lay(f.bed(), x * 16 + 1, y * 16 + 16 - 46, y)
    for x, y in cells(plan, "l"):
        stage.lay(f.barrel(), x * 16 - 2, y * 16 + 15 - 27, y)
    counters = cells(plan, "c")
    x, y = counters[0]
    long = len(counters) * 16
    stage.lay(f.counter(long), x * 16, y * 16 + 16 - 20, y)
    for thing, at, up in ((f.LOAF, 8, 0), (f.jar("s1 s2 s3 s4"), 24, 3), (f.BOOK, 60, 1), (f.SCALES, long - 20, 3), (f.jar("r0 r1 r2 r3"), long - 34, 3)):
        stage.lay(thing, x * 16 + at, y * 16 - 5 - up, y)


def lay_carpets(picture, plan):
    """One carpet for each block of its cells."""
    rug = plan == "t"
    for y, x in np.argwhere(rug):
        if rug[y - 1, x] or rug[y, x - 1]:
            continue
        tall = next(n for n in range(1, 9) if y + n == len(rug) or not rug[y + n, x])
        wide = next(n for n in range(1, 9) if not rug[y, x + n])
        paste(picture, carpet(wide * 16, tall * 16), x * 16, y * 16)


def front(picture, y, gap):
    """The wall towards the player, with the way out."""
    left, right = gap[0] * 16, gap[-1] * 16 + 16
    for start, end in ((0, left), (right, picture.shape[1])):
        picture[y : y + 16, start:end] = INDEX["ink"]
        paste(picture, beam(end - start, 9, 0.05), start, y)
        picture[y + 9, start:end] = INDEX["t0"]
    rows, columns = np.indices((12, right - left - 4))
    mat = dithered(0.7 - columns / 28 * 0.3 - (rows % 3 == 0) * 0.3, "g1 g2 g3")
    mat[::2, 0] = mat[::2, -1] = INDEX["p3"]
    paste(picture, mat, left + 2, y + 2)


def paint():
    plan = PLAN
    height, width = plan.shape[0] * 16, plan.shape[1] * 16
    picture = blank(width, height, "ink")
    paste(picture, boards(width - 16, height - WALL - 8), 8, WALL)
    paste(picture, back_wall(width - 16), 8, 0)
    side_walls(picture)
    lay_carpets(picture, plan)
    shadows(picture, plan)
    front(picture, height - 16, np.nonzero(plan[-1] == "_")[0])
    stage = Stage(picture)
    furnish(stage, plan)
    return stage, grounds(plan, GROUND)
