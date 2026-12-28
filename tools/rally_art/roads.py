"""Roads through a world without edges, which is made of 8 by 8 pieces of the ground.

A world is rows of the kinds of its pieces: see `pieces.py`. `x` is a crossing of both straight
ones. The one that is `start` is a `we` with the start line. A route begins there to the
east. Imported by Blender's Python and by the other one.
"""

import math
from dataclasses import dataclass

import numpy as np

from pieces import ACROSS, MARGIN, Point, away_from, beyond, lines
from space import CELL, ROAD, SQUASH, TILE, WORLD

World = tuple[tuple[str, ...], ...]

# The start line, from the centre of its piece to the east, and half its width.
LINE_AT, LINE_HALF = 40, 4
# The stops of the route in a piece.
STOPS = 8
# A car beside the road by no more than this is not on the grass yet.
VERGE = 12

# Where the next piece is beyond each side.
STEPS = {"w": (-1, 0), "e": (1, 0), "n": (0, -1), "s": (0, 1)}


def world(text: tuple[str, ...]) -> World:
    return tuple(tuple(row.split()) for row in text)


@dataclass(frozen=True)
class Passage:
    """A piece as the road goes through it."""

    at: tuple[int, int]
    kind: str
    # The sides through which the road comes and goes.
    into: str
    out: str


def start(ground: World) -> tuple[int, int]:
    return next((column, row) for row, line in enumerate(ground)
                for column, kind in enumerate(line) if kind == "start")


def passages(ground: World) -> list[Passage]:
    """The pieces in the order of the drive, from that of the start on. A crossing is
    there twice."""
    at, into = start(ground), "w"
    found: list[Passage] = []
    while not found or at != start(ground):
        kind = ground[at[1]][at[0]]
        ways = {"start": ("we",), "x": ("we", "ns"), "grass": ()}.get(kind, (kind[:2].lower(),))
        way = next((way for way in ways if into in way), None)
        if way is None:
            raise SystemExit(f"the road ends before piece {at}")
        out = way.replace(into, "")
        found.append(Passage(at, kind, into, out))
        step = STEPS[out]
        at = ((at[0] + step[0]) % len(ground[0]), (at[1] + step[1]) % len(ground))
        into = ACROSS[out]
    return found


def to_line(ground: World) -> int:
    """How many stops there are from the edge of the first piece to the start line."""
    line = _through(passages(ground)[0])
    return next(i for i, (x, _) in enumerate(line) if x > LINE_AT)


def at_middle(ground: World, at: tuple[int, int]) -> int:
    """The stop of the route in the middle of a piece, the first time that the road gets there."""
    first = next(i for i, passage in enumerate(passages(ground)) if passage.at == at)
    stops = len(passages(ground)) * STOPS
    return (first * STOPS + STOPS // 2 - to_line(ground)) % stops


def route(ground: World) -> list[tuple[int, int, int, int]]:
    """Pixels of the world along the road, in the direction of the drive, each with
    the way the road goes there over the ground, 16 long. The first is right behind
    the start line."""
    points = []
    through = [(passage, _through(passage)) for passage in passages(ground)]
    for (passage, line), (_, last) in zip(through, [through[-1], *through]):
        _check_joint(passage, last, line)
        for i, (x, y) in enumerate(line[:-1]):
            before, after = line[max(i - 1, 0)], line[i + 1]
            along = (after[0] - before[0], after[1] - before[1])
            points.append((round(passage.at[0] * CELL + CELL / 2 + x) % WORLD[0],
                           round(passage.at[1] * CELL + CELL / 2 + y * SQUASH) % WORLD[1],
                           round(16 * along[0] / math.hypot(*along)),
                           round(16 * along[1] / math.hypot(*along))))
    first = to_line(ground)
    return points[first:] + points[:first]


def _check_joint(passage: Passage, last: list[Point], line: list[Point]) -> None:
    """Stops where a road does not go on as it comes out of the piece before."""
    ways = [(b[0] - a[0], b[1] - a[1]) for a, b in (last[-2:], line[:2])]
    turned = math.remainder(math.atan2(*ways[0]) - math.atan2(*ways[1]), math.tau)
    # Both are seen from the centre of their own piece.
    side = 1 if passage.into in "ns" else 0
    if abs(last[-1][1 - side] - line[0][1 - side]) > 1 or abs(turned) > math.radians(30):
        raise SystemExit(f"the road does not fit where it comes to {passage.kind} in piece {passage.at}")


def _through(passage: Passage) -> list[Point]:
    """The road through a piece in the direction of the drive, a point for each stop."""
    kind = "".join(sorted((passage.into, passage.out), key="wnse".index)) if passage.kind == "x" else passage.kind
    line = lines(kind, STOPS)[0]
    return line if kind[0].lower() == passage.into or kind == "start" else line[::-1]


def heading(point: tuple[int, int, int, int]) -> int:
    """Where a car on the road looks at a stop: a clockwise turn from the east, of 256."""
    return round(math.atan2(point[3], point[2]) * 128 / math.pi) % 256


def nearest(ground: World) -> tuple[np.ndarray, np.ndarray]:
    """For each pixel of the world, how far it is from the middle of the road, over the ground,
    and in which piece the nearest place of the road is, as 8 times its row and its column."""
    away, owner = np.full(WORLD[::-1], 999.0), np.zeros(WORLD[::-1], int)
    side = CELL + 2 * MARGIN
    y, x = np.indices((side, side)) + 0.5 - side / 2
    known = {kind: away_from(lines(kind), x, y / SQUASH) for kind in {kind for row in ground for kind in row}}
    for row, kinds in enumerate(ground):
        for column, kind in enumerate(kinds):
            spots = np.ix_((np.arange(side) - MARGIN + row * CELL) % WORLD[1],
                           (np.arange(side) - MARGIN + column * CELL) % WORLD[0])
            nearer = known[kind] < away[spots]
            away[spots] = np.where(nearer, known[kind], away[spots])
            owner[spots] = np.where(nearer, row * 8 + column, owner[spots])
    return away, owner


def as_drawn(ground: World) -> np.ndarray:
    """How far each pixel is from the road if one knows no more than its own piece, where all
    roads go on straight."""
    y, x = np.indices((CELL, CELL)) + 0.5 - CELL / 2
    known = {kind: away_from(beyond(kind), x, y / SQUASH) for kind in {kind for row in ground for kind in row}}
    return np.vstack([np.hstack([known[kind] for kind in row]) for row in ground])


def beside(ground: World) -> np.ndarray:
    """For each tile of the world, how far its middle is from that of the road."""
    return nearest(ground)[0][TILE // 2::TILE, TILE // 2::TILE]


# What a car can drive on. The game numbers them in this order, in `ground.rv`.
SURFACES = ("road", "verge", "grass", "gravel", "mud", "water", "ice", "pad", "mound", "solid")

# For what lies on a road of a piece: how far from the centre of the piece it begins and
# ends along the road, on either side, and how far to the side of the road it reaches.
# Tiles count whose middle is there. A mound is two tiles long, as a rival feels the ground
# only every fourth frame.
FEATURES = {
    "ice": (0, 999, ROAD),
    "mud": (0, 999, ROAD),
    "water": (0, 40, ROAD + VERGE),
    "mound": (0, 8, ROAD),
    # On either side of the road that crosses, far enough to be off the ground before it.
    "leap": (32, 48, ROAD),
    "pad": (0, 12, ROAD // 2),
}
# The name of a feature, its piece, and the road it lies on, as in `lines`.
Feature = tuple[str, tuple[int, int], str]


def surfaces(ground: World, features: tuple[Feature, ...] = (),
             gravel: tuple[tuple[int, int], ...] = ()) -> np.ndarray:
    """For each tile of the world its number among `SURFACES`, without what stands there.
    In the pieces of `gravel` that is what lies beside the road."""
    away = beside(ground)
    made = np.where(away <= ROAD, _number("road"),
                    np.where(away <= ROAD + VERGE, _number("verge"), _number("grass")))
    for at in gravel:
        piece = made[_tiles(at)]
        piece[piece == _number("verge")] = _number("gravel")
    for name, at, kind in features:
        near, far, wide = FEATURES[name]
        along, side = _along(kind)
        # The other road of a crossing goes on under it.
        there = (along >= near) & (along < far) & (side <= wide)
        made[_tiles(at)][there] = _number("mound" if name == "leap" else name)
    return made


def _number(name: str) -> int:
    return SURFACES.index(name)


def _tiles(at: tuple[int, int]) -> tuple[slice, slice]:
    side = CELL // TILE
    return (slice(at[1] * side, (at[1] + 1) * side), slice(at[0] * side, (at[0] + 1) * side))


def _along(kind: str) -> tuple[np.ndarray, np.ndarray]:
    """For each tile of a piece how far it is from the centre along the road, in pixels of
    the screen, and to the side of the road, in those of the ground."""
    middles = (np.indices((CELL // TILE,) * 2) + 0.5) * TILE - CELL / 2
    y, x = middles
    if kind == "ns":
        return np.abs(y), np.abs(x)
    if kind == "we":
        return np.abs(x), np.abs(y / SQUASH)
    line = np.array(lines(kind)[0])
    side = np.min([np.hypot(x - px, y / SQUASH - py) for px, py in line], axis=0)
    return np.zeros_like(x), side
