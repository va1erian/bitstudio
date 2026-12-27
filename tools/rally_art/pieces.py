"""The shapes a road can have in a piece of the ground, and their names.

A name begins with the two sides that the road crosses: `we` and `ns` are straight, and `se`
is a quarter circle from the south to the east. It crosses a side in the middle, at a right
angle, unless the name says something else:

- `se!` is a sharp bend.
- `se%` is slanted: a straight line between the middles of both sides, at 45 degrees on the
  screen. `ns%e` comes in slanted and leaves slanted, by way of the east.
- A capital is a side in whose middle the road turns by 45 degrees, half of that on either side
  of it. `wEs` is straight, but turns towards the south at its east end. What follows is `We%`
  or `Ws%` and goes on slanted, or `WS` and turns again at the next side, which makes a wide
  bend.

Imported by Blender's Python and by the other one.
"""

import math

import numpy as np

from space import CELL, SQUASH

Point = tuple[float, float]

HALF = CELL / 2
# The middles of the sides, on the screen, from the centre of the piece; y goes south.
SIDES = {"w": (-HALF, 0.0), "e": (HALF, 0.0), "n": (0.0, -HALF), "s": (0.0, HALF)}
ACROSS = {"w": "e", "e": "w", "n": "s", "s": "n"}
# How far before a corner a road begins to turn. A slanted road is as long as two of the second
# from side to side, so that a wide bend is one circle.
SHARP, WIDE = 32, HALF / math.sqrt(2)
# How far roads are followed beyond their piece.
BEYOND = CELL * 0.75
# So much around a piece is rendered as well, for what is beside a road that ends in it: see
# `nearest` in `roads.py`.
MARGIN = 32

# The kinds that are rendered. All others are one of them in a mirror.
DRAWN = ("grass", "start", "x", "we", "ns", "se", "se!", "se%", "Se%", "sE%", "SE", "wEs", "nSe", "ns%e",
         "we%s")


def lines(kind: str, steps: int = 48) -> list[list[Point]]:
    """The middles of the roads through a piece over the ground, each from the side that its
    name begins with, in points as far from each other."""
    return [_even(_inside(line), steps) for line in beyond(kind)]


def beyond(kind: str) -> list[list[Point]]:
    """The same, but they go on past the sides."""
    if kind == "grass":
        return []
    ways = {"x": ("we", "ns"), "start": ("we",)}.get(kind, (kind,))
    return [[(x, y / SQUASH) for x, y in _rounded(*_corners(way))] for way in ways]


def away_from(roads: list[list[Point]], x: np.ndarray, y: np.ndarray) -> np.ndarray:
    """How far each of these places is from the nearest of these lines. Without any that is
    999."""
    away = np.full(np.broadcast(x, y).shape, 999.0)
    for line in roads:
        for (ax, ay), (bx, by) in zip(line, line[1:]):
            far_x, far_y = bx - ax, by - ay
            part = np.clip(((x - ax) * far_x + (y - ay) * far_y) / (far_x ** 2 + far_y ** 2), 0, 1)
            away = np.minimum(away, np.hypot(x - ax - part * far_x, y - ay - part * far_y))
    return away


def _corners(kind: str) -> tuple[list[Point], dict[Point, float]]:
    """A road as straight lines, on the screen, and where it turns: how far before that corner
    it begins to."""
    first, last = (SIDES[side] for side in kind[:2].lower())
    slanted, lean = "%" in kind, SIDES.get(kind[2:].strip("%!"))
    turns = {SIDES[side.lower()]: WIDE for side in kind[:2] if side.isupper()}
    points = [first, last]
    if slanted and lean:
        points.insert(1, lean)
        turns[lean] = 2 * WIDE
    elif not slanted and not turns and ACROSS[kind[0]] != kind[1]:
        points.insert(1, (0.0, 0.0))
        turns[0.0, 0.0] = SHARP if kind.endswith("!") else HALF
    ends = []
    for name, side, before in ((kind[0], points[0], points[1]), (kind[1], points[-1], points[-2])):
        way = side
        if slanted and name.islower():
            way = (side[0] - before[0], side[1] - before[1])
        elif lean and name.isupper():
            way = (side[0] + lean[0], side[1] + lean[1])
        far = math.hypot(*way)
        ends.append((side[0] + way[0] / far * BEYOND, side[1] + way[1] / far * BEYOND))
    return [ends[0], *points, ends[1]], turns


def _rounded(points: list[Point], turns: dict[Point, float]) -> list[Point]:
    """A line with a part of a circle at each corner."""
    made = [points[0]]
    for before, at, after in zip(points, points[1:], points[2:]):
        if at not in turns:
            made.append(at)
            continue
        first, last = (_towards(at, to, turns[at]) for to in (before, after))
        made += _circle(at, first, last)
    made.append(points[-1])
    # A circle can begin or end right in a point that is there already.
    return [made[0], *(b for a, b in zip(made, made[1:]) if math.dist(a, b) > 1e-6)]


def _towards(at: Point, to: Point, length: float) -> Point:
    far = math.dist(at, to)
    return at[0] + (to[0] - at[0]) * length / far, at[1] + (to[1] - at[1]) * length / far


def _circle(corner: Point, first: Point, last: Point, count: int = 32) -> list[Point]:
    """Points of the circle that touches both lines at a corner in these two points."""
    middle = ((first[0] + last[0]) / 2, (first[1] + last[1]) / 2)
    # From the corner through the middle of both points to the centre.
    near, half = math.dist(corner, middle), math.dist(first, middle)
    part = (near + half * half / near) / near
    centre = np.array(corner) + (np.array(middle) - corner) * part
    a, b = np.array(first) - centre, np.array(last) - centre
    angle = math.acos(np.clip(a @ b / (a @ a), -1, 1))
    return [tuple(centre + (a * math.sin(angle * (1 - t)) + b * math.sin(angle * t)) / math.sin(angle))
            for t in np.linspace(0, 1, count + 1)]


def _inside(line: list[Point]) -> list[Point]:
    """The part of a line that is in its piece."""
    points = np.array(_even(line, 4000))
    there = np.flatnonzero((np.abs(points) <= (HALF + 0.05, (HALF + 0.05) / SQUASH)).all(1))
    return points[there[0]:there[-1] + 1].tolist()


def _even(points: list[Point], steps: int) -> list[Point]:
    """As many points along the same line, each as far from the next."""
    x, y = np.array(points).T
    along = np.concatenate(([0], np.cumsum(np.hypot(np.diff(x), np.diff(y)))))
    wanted = np.linspace(0, along[-1], steps + 1)
    return list(zip(np.interp(wanted, along, x).tolist(), np.interp(wanted, along, y).tolist()))


def drawn(kind: str) -> tuple[str, bool, bool]:
    """The kind that is rendered for this one, and whether it is mirrored from west to east and
    from north to south."""
    for name in DRAWN:
        for across in (False, True):
            for down in (False, True):
                if _same(_mirrored(name, across, down), kind):
                    return name, across, down
    raise SystemExit(f"no road is called {kind}")


def _mirrored(kind: str, across: bool, down: bool) -> str:
    if kind in ("grass", "start", "x"):
        return kind if not across and not down else ""
    swaps = {**(dict(zip("weWE", "ewEW")) if across else {}), **(dict(zip("nsNS", "snSN")) if down else {})}
    return "".join(swaps.get(each, each) for each in kind)


def _same(one: str, other: str) -> bool:
    """Whether two names mean the same, as either side can come first."""
    return one[2:] == other[2:] and one[:2] in (other[:2], other[1::-1])
