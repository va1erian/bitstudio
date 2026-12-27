"""Builds a room from a plan of letters, as the game would from its tiles.

A cell is one unit. `#` is wall, `.` floor, `~` water, `:` a pit, `Dd` a door in the wall to the north, `P` a
pillar, `B` a brazier that burns, `b` one that does not, `o` a barrel, `x` a crate, `=` a bridge
of planks. Rows go from the north to the south.
"""

import dataclasses

import numpy as np

from solid import Face, Lamp, face, turned

HIGH, LOW, DEEP = 2.4, 0.45, 1.4
# The pixels of a texture, which covers two cells: as many as the camera shows of them, so
# that a texel is a pixel. It looks down, and sees floors and walls shorter than they are.
WIDE, FLOOR, WALL = 48, 36, 40


@dataclasses.dataclass
class Kit:
    """The textures of a place."""

    wall: str
    floor: str
    top: tuple
    water: str = "water"


def corner_places(x, z):
    """Where a cell lies on a texture of two by two cells."""
    left, up = (x % 2) * WIDE // 2, (1 - z % 2) * FLOOR // 2
    return left, up, left + WIDE // 2 - 1, up + FLOOR // 2 - 1


class Room:
    def __init__(self, plan: str, kit: Kit):
        self.rows = [row for row in plan.strip("\n").split("\n")]
        self.deep, self.wide = len(self.rows), max(map(len, self.rows))
        self.kit = kit
        self.lamps: list[Lamp] = []
        self.flames: list[tuple] = []
        self.floor: list[Face] = []
        self.walls: list[Face] = []
        self.things: list[Face] = []
        for z in range(self.deep):
            for x in range(self.wide):
                self.cell(x, z)

    def at(self, x, z) -> str:
        """The letter of a cell; `z` counts from the south here."""
        row = self.deep - 1 - z
        inside = 0 <= row < self.deep and 0 <= x < len(self.rows[row])
        return self.rows[row][x] if inside else " "

    def is_wall(self, x, z):
        return self.at(x, z) in "#Dd "

    def shade(self, x, z) -> float:
        """How much light gets to a corner between cells: less beside walls."""
        walls = sum(self.is_wall(x - i, z - j) for i in (0, 1) for j in (0, 1))
        return (1.0, 0.66, 0.5, 0.42, 0.35)[walls]

    def cell(self, x, z):
        letter = self.at(x, z)
        if letter == " ":
            return
        if letter in "#Dd":
            self.wall(x, z, letter)
            return
        if letter == "~":
            self.lie(x, z, -0.28, self.kit.water)
            self.banks(x, z, 0.28)
        elif letter in ":=":
            self.banks(x, z, DEEP, dark=True)
            if letter == "=":
                self.lie(x, z, 0.0, "works_floor")
        else:
            self.lie(x, z, 0.0, self.kit.floor)
        make = {"P": pillar, "B": brazier, "b": brazier, "o": barrel, "x": crate}.get(letter)
        if make:
            self.things += turned(make(self.kit), 17 * (x * 3 + z) % 40 if letter in "ox" else 0, (x + 0.5, 0, z + 0.5))
        if letter == "B":
            self.lamps.append(Lamp((x + 0.5, 1.5, z + 0.5), (1.9, 0.95, 0.35), 6.5))
            self.flames.append((x + 0.5, 0.78, z + 0.5))

    def lie(self, x, z, y, texture):
        left, up, right, down = corner_places(x, z)
        corners = [(x, y, z + 1), (x + 1, y, z + 1), (x + 1, y, z), (x, y, z)]
        dim = tuple(self.shade(int(cx), int(cz)) for cx, _, cz in corners)
        self.floor.append(face(corners, texture=texture, dim=dim,
                               places=[(left, up), (right, up), (right, down), (left, down)]))

    def banks(self, x, z, deep, dark=False):
        """The sides of a hole towards the floor around it."""
        here = self.at(x, z)
        if self.at(x, z + 1) not in "~:=" or (dark and self.at(x, z + 1) == "~"):
            left, _, right, _ = corner_places(x, 0)
            corners = [(x, 0, z + 1), (x + 1, 0, z + 1), (x + 1, -deep, z + 1), (x, -deep, z + 1)]
            low = 0.0 if dark else 0.4
            self.floor.append(face(corners, texture=self.kit.wall, dim=(0.7, 0.7, low, low),
                                   places=[(left, 0), (right, 0), (right, 24), (left, 24)]))
        for side, other in ((x, x - 1), (x + 1, x + 1)):
            if dark and self.at(other, z) not in "~:=" and here != "=":
                near, far = (z, z + 1) if side == x else (z + 1, z)
                corners = [(side, 0, near), (side, 0, far), (side, -deep, far), (side, -deep, near)]
                self.floor.append(face(corners, texture=self.kit.wall, dim=(0.6, 0.6, 0, 0),
                                       places=[(0, 0), (23, 0), (23, 24), (0, 24)]))

    def high(self, x, z) -> float:
        """Walls to the south of a floor are low, so that one sees over them."""
        before = any(not self.is_wall(x + i, z + 1) for i in (-1, 0, 1))
        behind = any(not self.is_wall(x + i, z - 1) for i in (-1, 0, 1))
        return LOW if before and not behind else HIGH

    def wall(self, x, z, letter):
        high = self.high(x, z)
        sides = (((x, z), (x + 1, z), (x, z - 1)), ((x + 1, z), (x + 1, z + 1), (x + 1, z)),
                 ((x, z + 1), (x, z), (x - 1, z)))
        for (ax, az), (bx, bz), other in sides:
            if self.at(*other) == " ":
                continue
            foot = self.high(*other) if self.is_wall(*other) else 0.0
            if foot >= high:
                continue
            along = x if az == bz else z
            left = (along % 2) * WIDE // 2
            texture, places = self.kit.wall, None
            # There is no wall behind a door, as it would be drawn over its upper half.
            foot = 1.9 if az == bz and letter in "Dd" else foot
            for low, top in ((foot, min(high, 1.2)), (max(foot, 1.2), high)):
                if top <= low:
                    continue
                corners = [(ax, top, az), (bx, top, bz), (bx, low, bz), (ax, low, az)]
                up = [round((HIGH - y) * (WALL - 1) / HIGH) for y in (top, low)]
                right = left + WIDE // 2 - 1
                places = [(left, up[0]), (right, up[0]), (right, up[1]), (left, up[1])]
                dim = tuple((0.45 if y == 0 else 0.95 if y < HIGH else 0.6) for _, y, _ in corners)
                self.walls.append(face(corners, texture=texture, places=places, dim=dim))
        if letter == "D":
            self.door(x, z)
        # What is on top is dark, and darker the farther it is from a floor.
        near = lambda cx, cz: any(not self.is_wall(cx - i, cz - j) for i in (0, 1) for j in (0, 1))
        corners = [(x, high, z + 1), (x + 1, high, z + 1), (x + 1, high, z), (x, high, z)]
        dim = tuple(0.55 if near(cx, cz) else 0.0 for cx, _, cz in corners)
        self.walls.append(face(corners, color=self.kit.top, dim=dim))

    def door(self, x, z):
        """A door of two cells in a frame of stone."""
        corners = [(x, 1.9, z), (x + 2, 1.9, z), (x + 2, 0, z), (x, 0, z)]
        right, down = WIDE - 1, WALL - 1
        self.things.append(face(corners, texture="door", places=[(0, 0), (right, 0), (right, down), (0, down)], dim=(1, 1, 0.7, 0.7)))
        stone = tuple(min(1, c * 2) for c in self.kit.top)
        for left, right, low, high in ((-0.16, 0.12, 0, 1.0), (-0.16, 0.12, 1.0, 1.9), (1.88, 2.16, 0, 1.0), (1.88, 2.16, 1.0, 1.9), (-0.25, 2.25, 1.9, 2.15)):
            self.things += box((x + (left + right) / 2, (low + high) / 2, z - 0.1), (right - left, high - low, 0.24), stone)


def box(middle, size, color, top=1.0) -> list[Face]:
    """A box around `middle`; `top` narrows its upper side."""
    x, y, z = (s / 2 for s in size)
    at = lambda i, j, k: np.array(middle) + np.array((i * x * (top if j > 0 else 1), j * y, k * z * (top if j > 0 else 1)))
    sides = (((-1, 1, 1), (1, 1, 1), (1, 1, -1), (-1, 1, -1)), ((-1, 1, -1), (1, 1, -1), (1, -1, -1), (-1, -1, -1)),
             ((1, 1, -1), (1, 1, 1), (1, -1, 1), (1, -1, -1)), ((-1, 1, 1), (-1, 1, -1), (-1, -1, -1), (-1, -1, 1)))
    made = []
    for corners in sides:
        low = tuple(1.0 if j > 0 else 0.6 for _, j, _ in corners)
        made.append(face([at(*corner) for corner in corners], color=color, dim=low))
    return made


def lathe(rings, sides=8, cap=True) -> list[Face]:
    """A solid of rings, each a (height, radius, colour, light), from below to above."""
    def corner(ring, i):
        angle = 2 * np.pi * i / sides
        return np.array((np.sin(angle) * ring[1], ring[0], np.cos(angle) * ring[1]))

    made = []
    for low, high in zip(rings, rings[1:]):
        lean = (low[1] - high[1]) / max(abs(high[0] - low[0]), 1e-6)
        for i in range(sides):
            corners = [corner(high, i + 1), corner(high, i), corner(low, i), corner(low, i + 1)]
            normals = []
            for k in (i + 1, i, i, i + 1):
                angle = 2 * np.pi * k / sides
                way = np.array((np.sin(angle), lean, np.cos(angle)))
                normals.append(way / np.linalg.norm(way))
            made.append(Face(corners, normals, color=high[2], dim=(high[3], high[3], low[3], low[3])))
    top = rings[-1]
    if cap and top[1] > 0.02:
        for i in range(1, sides - 1, 2):
            around = [corner(top, k) for k in ((0, i, i + 1, i + 2) if i + 2 <= sides else (0, i, i + 1))]
            made.append(Face(around, [np.array((0, 1.0, 0))] * len(around), color=top[2], dim=(top[3],) * 4))
    return made


def pillar(kit):
    stone = tuple(min(1, c * 1.7) for c in kit.top)
    return (lathe([(0, 0.46, stone, 0.5), (0.3, 0.46, stone, 1), (0.36, 0.34, stone, 0.7), (1.9, 0.30, stone, 1),
                   (2.0, 0.44, stone, 0.8), (2.3, 0.48, stone, 1)]))


def brazier(kit):
    iron = (0.16, 0.14, 0.17)
    return lathe([(0, 0.26, iron, 0.6), (0.1, 0.10, iron, 1), (0.5, 0.09, iron, 1), (0.62, 0.30, iron, 1.4),
                  (0.8, 0.38, iron, 2.2), (0.8, 0.30, (0.05, 0.04, 0.04), 1)])


def barrel(kit):
    wood, hoop = (0.42, 0.20, 0.08), (0.34, 0.35, 0.42)
    return lathe([(0, 0.30, wood, 0.5), (0.2, 0.36, wood, 0.8), (0.28, 0.375, hoop, 1), (0.6, 0.375, wood, 1),
                  (0.68, 0.37, hoop, 1), (0.9, 0.31, wood, 1.1)])


def crate(kit):
    wood, dark = (0.46, 0.24, 0.10), (0.24, 0.11, 0.045)
    return box((0, 0.4, 0), (0.8, 0.8, 0.8), wood) + box((0, 0.42, -0.02), (0.86, 0.14, 0.84), dark)
