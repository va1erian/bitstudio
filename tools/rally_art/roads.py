"""Roads through a world without edges, which is made of 8 by 8 pieces of the ground.

A world is rows of the kinds of its pieces. `we` and `ns` are straight, `se` leads from the
south to the east, and so on; `x` is a crossing of both straight ones, and `se!` a sharp
bend. The one that is `start` is a `we` with the start line. A route begins there to the
east. Imported by Blender's Python and by the other one.
"""

import math
from dataclasses import dataclass

import numpy as np

from space import CELL, ROAD, SQUASH, TILE, WORLD

World = tuple[tuple[str, ...], ...]

# The start line, from the centre of its piece to the east, and half its width.
LINE_AT, LINE_HALF = 40, 4
# The bend of a sharp piece, in the middle of the road.
SHARP = 32
# The stops of the route in a piece.
STOPS = 8
# A car beside the road by no more than this is not on the grass yet.
VERGE = 12

# Where the road crosses the sides of a piece, in pixels of the ground.
WIDE, HIGH = CELL / 2, CELL / 2 / SQUASH
SIDES = {"w": (-WIDE, 0.0), "e": (WIDE, 0.0), "n": (0.0, -HIGH), "s": (0.0, HIGH)}
STEPS = {"w": (-1, 0), "e": (1, 0), "n": (0, -1), "s": (0, 1)}
ACROSS = {"w": "e", "e": "w", "n": "s", "s": "n"}

Point = tuple[float, float]


def world(text: tuple[str, ...]) -> World:
    return tuple(tuple(row.split()) for row in text)


def lines(kind: str, steps: int = 48) -> list[list[Point]]:
    """The middles of the roads through a piece."""
    if kind in ("grass", "x"):
        return [_line(each, steps) for each in ("we", "ns") if kind == "x"]
    return [_line("we" if kind == "start" else kind, steps)]


def _line(kind: str, steps: int) -> list[Point]:
    """From one side to the other in points as far from each other, seen from the centre of
    the piece; y goes south."""
    (ax, ay), (bx, by) = SIDES[kind[0]], SIDES[kind[1]]
    if ACROSS[kind[0]] == kind[1]:
        return [(ax + (bx - ax) * i / steps, ay + (by - ay) * i / steps) for i in range(steps + 1)]
    if not kind.endswith("!"):
        # A quarter of an ellipse around the corner between both sides.
        return [_around((ax + bx, ay + by), (bx, by), (ax, ay), i / steps) for i in range(steps + 1)]
    first, last = _shorter((ax, ay), SHARP), _shorter((bx, by), SHARP)
    middle = (first[0] + last[0], first[1] + last[1])
    bend = [_around(middle, last, first, i / 32) for i in range(33)]
    return _even([(ax, ay), *bend, (bx, by)], steps)


def _around(corner: Point, last: Point, first: Point, part: float) -> Point:
    t = math.pi / 2 * part
    return (corner[0] - last[0] * math.cos(t) - first[0] * math.sin(t),
            corner[1] - last[1] * math.cos(t) - first[1] * math.sin(t))


def _shorter(way: Point, length: float) -> Point:
    far = math.hypot(*way)
    return way[0] * length / far, way[1] * length / far


def _even(points: list[Point], steps: int) -> list[Point]:
    """As many points along the same line, each as far from the next."""
    x, y = np.array(points).T
    along = np.concatenate(([0], np.cumsum(np.hypot(np.diff(x), np.diff(y)))))
    wanted = np.linspace(0, along[-1], steps + 1)
    return list(zip(np.interp(wanted, along, x).tolist(), np.interp(wanted, along, y).tolist()))


@dataclass(frozen=True)
class Passage:
    """A piece as the road goes through it."""

    at: tuple[int, int]
    kind: str
    # The sides through which the road comes and goes.
    into: str
    out: str

    @property
    def turn(self) -> int:
        """1 to the right, -1 to the left, 0 straight on."""
        around = "nesw"
        quarters = (around.index(self.out) - around.index(ACROSS[self.into])) % 4
        return {0: 0, 1: 1, 3: -1}[quarters]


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
        ways = {"start": ("we",), "x": ("we", "ns"), "grass": ()}.get(kind, (kind[:2],))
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
    for passage in passages(ground):
        line = _through(passage)
        for i, (x, y) in enumerate(line[:-1]):
            before, after = line[max(i - 1, 0)], line[i + 1]
            along = (after[0] - before[0], after[1] - before[1])
            points.append((round(passage.at[0] * CELL + CELL / 2 + x) % WORLD[0],
                           round(passage.at[1] * CELL + CELL / 2 + y * SQUASH) % WORLD[1],
                           round(16 * along[0] / math.hypot(*along)),
                           round(16 * along[1] / math.hypot(*along))))
    first = to_line(ground)
    return points[first:] + points[:first]


def _through(passage: Passage) -> list[Point]:
    """The road through a piece in the direction of the drive, a point for each stop."""
    entry = SIDES[passage.into]
    return next(each for line in lines(passage.kind, STOPS) for each in (line, line[::-1])
                if math.dist(each[0], entry) < 1)


def from_middle(ground: World) -> np.ndarray:
    """How far each pixel of the world is from the middle of the road, over the ground.
    In a piece without a road that is 999."""
    y, x = np.indices((CELL, CELL)) + 0.5 - CELL / 2
    kinds = {}
    for kind in {kind for row in ground for kind in row}:
        away = [np.hypot(x - px, y / SQUASH - py) for line in lines(kind) for px, py in line]
        kinds[kind] = np.min(away, axis=0) if away else np.full(x.shape, 999.0)
    return np.vstack([np.hstack([kinds[kind] for kind in row]) for row in ground])


def beside(ground: World) -> np.ndarray:
    """For each tile of the world, how far its middle is from that of the road."""
    return from_middle(ground)[TILE // 2::TILE, TILE // 2::TILE]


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
