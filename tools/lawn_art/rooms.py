"""Straight walls of rooms, which are made of pieces and seen from both sides, with ways through."""

import dataclasses
import math

import numpy as np

import plan

from structures import PIECE, Built

# Half as thick as such a wall is.
HALF = 0.4
# Up to where a way through is open.
OPEN = 10.0


@dataclasses.dataclass(frozen=True)
class Wall:
    """A wall from the place `a` to `b`, east or north of it. `gaps` are the pieces that are left out, counted from `a`.
    `south` are the pictures that one sees from the south or from the west, one after the other
    again and again, and `north` those from the other side. Without any nobody sees that side."""

    a: tuple
    b: tuple
    gaps: tuple = ()
    south: tuple = ()
    north: tuple = ()

    @property
    def count(self) -> int:
        return round(math.dist(self.a, self.b) / PIECE)

    @property
    def way(self) -> tuple:
        return tuple((q - p) / math.dist(self.a, self.b) for p, q in zip(self.a, self.b))

    def place(self, far: float, aside: float = 0.0) -> tuple:
        """So far along the wall, and `aside` to the north or the east of it."""
        (dx, dz), (x, z) = self.way, self.a
        return x + dx * far + dz * aside, z + dz * far + dx * aside

    def boxes(self) -> list[tuple]:
        """What stops cars: the least `x` and `z`, then the greatest."""
        found, start = [], None
        for i in range(self.count + 1):
            is_wall = i < self.count and i not in self.gaps
            if is_wall and start is None:
                start = i
            if not is_wall and start is not None:
                found.append((*self.place(start * PIECE, -HALF), *self.place(i * PIECE, HALF)))
                start = None
        return found


def build(models, about: str, walls, high: float, shade: float = 1.0) -> Built:
    """All walls of a place, `high` units high."""
    built = Built(about, models)
    for wall in walls:
        along_x = wall.way[0] > 0.5
        for names, side in ((wall.south, -1), (wall.north, 1)):
            if not names:
                continue
            yaw = (0 if side < 0 else 180) if along_x else (90 if side < 0 else -90)
            for i in range(wall.count):
                x, z = wall.place((i + 0.5) * PIECE, side * HALF)
                name = names[i % len(names)]
                if i not in wall.gaps:
                    built.add(name, (x, 0, z), yaw, shade * (1.0 if along_x else 0.88))
                else:
                    _lintel(built, name, wall, i, side, high, shade * (0.9 if along_x else 0.8))
        for i in wall.gaps:
            _jambs(built, wall, i, (wall.south or wall.north)[0], high, shade * 0.75)
    return built


def _lintel(built, name, wall, i, side, high, shade) -> None:
    """What is left of a wall over a way through."""
    ends = [i * PIECE, (i + 1) * PIECE]
    # From left to right as one sees them. A wall along `z` is seen from the west with its far end left.
    if (side > 0) == (wall.way[0] > 0.5):
        ends.reverse()
    (ax, az), (bx, bz) = (wall.place(end, side * HALF) for end in ends)
    wide, tall = built.models[name]["size"]
    down = tall * (high - OPEN) / high
    built.face(name, [(ax, OPEN, az), (ax, high, az), (bx, high, bz), (bx, OPEN, bz)], [(0, down), (0, 0), (wide, 0), (wide, down)], shade)


def _jambs(built, wall, i, name, high, shade) -> None:
    """The ends of the wall at a way through."""
    tall = built.models[name]["size"][1]
    for end, beyond, turn in ((i, i - 1, 1), (i + 1, i + 1, -1)):
        if beyond in wall.gaps:
            continue
        sides = [wall.place(end * PIECE, aside * turn * (1 if wall.way[0] > 0.5 else -1)) for aside in (-HALF, HALF)]
        (ax, az), (bx, bz) = sides
        # Clockwise from within the way through.
        built.face(name, [(ax, 0, az), (ax, OPEN, az), (bx, OPEN, bz), (bx, 0, bz)], [(0, tall), (0, 0), (6, 0), (6, tall)], shade)


def ceiling(models, name: str, high: float, wide: float = 16.0) -> Built:
    """A ceiling over all of a place, seen from below. It throws no shadow, as the lamps are in it."""
    built = Built("The ceiling.", models)
    tall = built.models[name]["size"][1]
    for x in np.arange(-plan.EAST, plan.EAST, wide):
        for z in np.arange(-plan.NORTH, plan.NORTH, wide):
            built.face(name, [(x, high, z), (x + wide, high, z), (x + wide, high, z + wide), (x, high, z + wide)],
                       [(0, tall), (tall, tall), (tall, 0), (0, 0)])
    built.faces.clear()
    return built
