"""Where everything is in the world of the rally, which has no edges."""

import math

import numpy as np

from space import CELL, SQUASH, TEXTURE, WORLD

# The pieces of the ground: a road goes round once, clockwise from the start.
GROUND = tuple(tuple(row.split()) for row in (
    "se    we    we    ws    grass se    ws    grass",
    "ns    grass grass ne    we    wn    ns    grass",
    "ne    ws    grass grass grass grass ns    grass",
    "grass ns    grass se    ws    grass ns    grass",
    "se    wn    grass ns    ne    we    wn    grass",
    "ns    grass grass ne    we    we    ws    grass",
    "ne    we    start we    we    we    wn    grass",
    "grass grass grass grass grass grass grass grass",
))
# The start line, from the centre of its piece to the east, and half its width.
LINE_AT, LINE_HALF = 40, 4

# What stands in each square as large as the texture of the ground, by its letter.
SQUARES = (
    "p.......h.o...p.",
    "..p.rh...p....h.",
    "...H.o........B.",
    "..ph..rp...h...p",
    "....B...H.o...T.",
    "p....r.p.T.p..h.",
    ".h..p.....ro...p",
    "p....o....p...H.",
    "p...B.........r.",
    "..hp....p.r.h..p",
    "..r.H.........o.",
    "..ph.r.p.rhp....",
    "..............T.",
    "p.h...p.....h..p",
    "...o....H..o....",
    "h....r...p...p..",
)
# The letters, and where in its square a thing stands: always at the same place of the
# texture, so that all of its kind share their tiles.
STANDS = {"H": ("house", (56, 8)), "B": ("barn", (48, 24)), "T": ("tower", (40, 40)),
          "p": ("pine", (24, 56)), "o": ("oak", (48, 24)), "r": ("rocks", (40, 40)),
          "h": ("hay", (16, 56))}
PLACES = [(name, (column * TEXTURE + x, row * TEXTURE + y))
          for row, line in enumerate(SQUARES) for column, letter in enumerate(line)
          if letter in STANDS for name, (x, y) in [STANDS[letter]]]

# Where the road crosses the sides of a piece, in pixels of the ground.
WIDE, HIGH = CELL / 2, CELL / 2 / SQUASH
SIDES = {"w": (-WIDE, 0.0), "e": (WIDE, 0.0), "n": (0.0, -HIGH), "s": (0.0, HIGH)}


def middle_line(kind: str, steps: int = 48) -> list[tuple[float, float]]:
    """The middle of the road through a piece, from one side to the other, seen from
    the centre of the piece; y goes south."""
    if kind == "grass":
        return []
    if kind == "start":
        kind = "we"
    (ax, ay), (bx, by) = SIDES[kind[0]], SIDES[kind[1]]
    if ax + bx == 0 and ay + by == 0:
        return [(ax + (bx - ax) * i / steps, ay + (by - ay) * i / steps) for i in range(steps + 1)]
    # A quarter of an ellipse around the corner between both sides.
    corner = (ax + bx, ay + by)
    turn = [math.pi / 2 * i / steps for i in range(steps + 1)]
    return [(corner[0] - bx * math.cos(t) - ax * math.sin(t),
             corner[1] - by * math.cos(t) - ay * math.sin(t)) for t in turn]


def _start() -> tuple[int, int]:
    return next((column, row) for row, line in enumerate(GROUND)
                for column, kind in enumerate(line) if kind == "start")


def route(per_piece: int = 8) -> list[tuple[int, int, int, int]]:
    """Pixels of the world along the road, in the direction of the drive, each with
    the way the road goes there over the ground, 16 long. The first is right behind
    the start line."""
    column, row = _start()
    side = "w"
    points = []
    while True:
        kind = GROUND[row][column]
        sides = "we" if kind == "start" else kind
        if side not in sides:
            raise SystemExit(f"the road ends before piece {column}, {row}")
        line = middle_line(kind, per_piece)
        if sides[0] != side:
            line.reverse()
        side = sides[1] if sides[0] == side else sides[0]
        for i, (x, y) in enumerate(line[:-1]):
            before, after = line[max(i - 1, 0)], line[i + 1]
            along = (after[0] - before[0], after[1] - before[1])
            points.append((round(column * CELL + CELL / 2 + x) % WORLD[0],
                           round(row * CELL + CELL / 2 + y * SQUASH) % WORLD[1],
                           round(16 * along[0] / math.hypot(*along)),
                           round(16 * along[1] / math.hypot(*along))))
        step = {"w": (-1, 0), "e": (1, 0), "n": (0, -1), "s": (0, 1)}[side]
        column, row = (column + step[0]) % len(GROUND[0]), (row + step[1]) % len(GROUND)
        side = {"w": "e", "e": "w", "n": "s", "s": "n"}[side]
        if (column, row) == _start():
            break
    line_at = column * CELL + CELL // 2 + LINE_AT
    first = next(i for i, point in enumerate(points) if point[0] > line_at)
    return points[first:] + points[:first]


def from_middle() -> np.ndarray:
    """How far each pixel of the world is from the middle of the road, over the ground.
    In a piece without a road that is 999."""
    y, x = np.indices((CELL, CELL)) + 0.5 - CELL / 2
    kinds = {}
    for kind in {kind for row in GROUND for kind in row}:
        away = [np.hypot(x - px, y / SQUASH - py) for px, py in middle_line(kind)]
        kinds[kind] = np.min(away, axis=0) if away else np.full(x.shape, 999.0)
    return np.vstack([np.hstack([kinds[kind] for kind in row]) for row in GROUND])
