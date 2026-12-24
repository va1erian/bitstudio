"""Where everything is in the world of the rally, which has no edges."""

import math

import numpy as np

from space import CELL, ROAD, SQUASH, WORLD

# The ground, 4 by 2 pieces. The road goes round once, over the left and right edge.
GROUND = (
    ("se", "ws", "grass", "grass"),
    ("wn", "ne", "we", "start"),
)
# The start line, from the centre of its piece to the east, and half its width.
LINE_AT, LINE_HALF = 40, 4

# Each thing with the pixel of the world it stands on. Things a whole texture of the
# ground apart share their tiles.
PLACES = (
    ("house", (120, 136)),
    ("barn", (368, 88)),
    ("tower", (296, 104)),
    ("pine", (24, 56)), ("pine", (216, 56)), ("pine", (472, 56)),
    ("pine", (88, 248)), ("pine", (344, 248)),
    ("oak", (48, 24)), ("oak", (240, 24)), ("oak", (432, 88)),
    ("rocks", (168, 232)), ("rocks", (424, 232)),
    ("hay", (16, 120)), ("hay", (400, 120)),
)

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
    if kind == "we":
        return [(ax + (bx - ax) * i / steps, ay + (by - ay) * i / steps) for i in range(steps + 1)]
    # A quarter of an ellipse around the corner between both sides.
    corner = (ax + bx, ay + by)
    turn = [math.pi / 2 * i / steps for i in range(steps + 1)]
    return [(corner[0] - bx * math.cos(t) - ax * math.sin(t),
             corner[1] - by * math.cos(t) - ay * math.sin(t)) for t in turn]


def route(per_piece: int = 8) -> list[tuple[int, int, int, int]]:
    """Pixels of the world along the road, in the direction of the drive, each with
    the way the road goes there over the ground, 16 long."""
    column, row, side = 0, 1, "w"
    points = []
    while True:
        kind = GROUND[row][column]
        sides = "we" if kind == "start" else kind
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
        if (column, row, side) == (0, 1, "w"):
            return points


def from_middle() -> np.ndarray:
    """How far each pixel of the world is from the middle of the road, over the ground.
    In a piece without a road that is 999."""
    y, x = np.indices((CELL, CELL)) + 0.5 - CELL / 2
    kinds = {}
    for kind in {kind for row in GROUND for kind in row}:
        away = [np.hypot(x - px, y / SQUASH - py) for px, py in middle_line(kind)]
        kinds[kind] = np.min(away, axis=0) if away else np.full(x.shape, 999.0)
    return np.vstack([np.hstack([kinds[kind] for kind in row]) for row in GROUND])
