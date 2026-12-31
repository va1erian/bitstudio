"""Builds the rooms from their plans: a mesh for the floor of each, one for what stands on it, two
for before and after the Turn, and the level that puts them together with walls, doors and the things of
`decor.py`, which all rooms share. The game reads the plans too, from `src/plans.rv`.
"""

import furnish
from plans import HIGH, PLANS, WIDE, rows
from shapes import GAME, WHITE, Mesh, far_away

CELL = 4.0
# Half of the room, and of what is between its walls.
OUT_X, OUT_Z = WIDE * CELL / 2, HIGH * CELL / 2
IN_X, IN_Z = OUT_X - CELL, OUT_Z - CELL
# How high the walls are, as far as they are bricks and as far as anybody sees; those inside; and the doors.
# Pits are this deep.
BRICKS, TALL, INNER, DOOR, DEEP = 9.6, 16.0, 6.4, 8.6, 9.0
# Half as wide as a door.
GAP = 4.0
# The pixels of a texture for two by two cells: see `docs/undergrounds/presentation.md`.
TILE, FLOOR, WALL = 48, 36, 40
CAP, STONE, BRICK, BEAM = (0.30, 0.17, 0.11), (0.62, 0.44, 0.32), (0.46, 0.26, 0.17), (0.34, 0.20, 0.13)
SOLID = "#WGH"
# Where pillars stand half in the walls, and carry beams from the north to the south.
PILLARS_X, PILLARS_Z = (-13, 13), (-13, 13)


def along(value: float) -> float:
    """A place along a wall on its texture, which begins anew every 8 units."""
    return (value + 800.0) % 8.0 * TILE / 8


def stretch(low: float, high: float) -> tuple[int, int]:
    """Both ends of a piece of a wall on its texture."""
    left = round(along(low))
    return left, min(TILE - 1, left + round((high - low) * TILE / 8) - 1)


def cuts(end: float, gap: bool) -> list[tuple[float, float]]:
    """The pieces of a wall from -end to end, at most a cell long, without its door."""
    at, pieces = -end, []
    while at < end - 0.01:
        to = min(at + CELL, end)
        if not gap or to <= -GAP or at >= GAP:
            pieces.append((at, to))
        elif at < -GAP:
            pieces.append((at, -GAP))
        elif to > GAP:
            pieces.append((GAP, to))
        at = to
    return pieces


def upright(mesh: Mesh, a: tuple, b: tuple, low: float, high: float, texture="cellar_wall", dims=(0.95, 0.45)) -> None:
    """A piece of wall between two places on the ground; from before, `a` is on its left."""
    way = max(abs(b[0] - a[0]), abs(b[1] - a[1]))
    start = min(a[0], b[0]) if a[1] == b[1] else min(a[1], b[1])
    left, right = stretch(start, start + way)
    middle = (low + high) / 2 if high - low > 6 else None
    levels = [high, middle, low] if middle else [high, low]
    for top, foot in zip(levels, levels[1:]):
        corners = [(a[0], top, a[1]), (b[0], top, b[1]), (b[0], foot, b[1]), (a[0], foot, a[1])]
        up = [round((max(high, BRICKS if low >= 0 else 0) - y) * (WALL - 1) / BRICKS) for y in (top, foot)]
        dim = [dims[0] if y > 0 else dims[1] for y in (top, foot)]
        mesh.face(corners, WHITE, [dim[0], dim[0], dim[1], dim[1]], texture,
                  [(left, up[0]), (right, up[0]), (right, up[1]), (left, up[1])])


def lie(mesh: Mesh, x0, z0, x1, z1, y, colour, dim=1.0) -> None:
    mesh.face([(x0, y, z1), (x1, y, z1), (x1, y, z0), (x0, y, z0)], colour, dim)


def paved(mesh: Mesh, x0, z0, x1, z1, dim) -> None:
    left, right = stretch(x0, x1)
    up = round((800.0 - z1) % 8.0 * FLOOR / 8)
    down = min(FLOOR - 1, up + round((z1 - z0) * FLOOR / 8) - 1)
    mesh.face([(x0, 0, z1), (x1, 0, z1), (x1, 0, z0), (x0, 0, z0)], WHITE, dim, "cellar_floor",
              [(left, up), (right, up), (right, down), (left, down)])


# ---- What all rooms share ----
#
# One wall is modelled in the north, with its lower edge at `z = 0`, and put four times.

def wall(name: str, end: float, pillars: tuple) -> list:
    """The bricks of a side beside its door, what is above them, and what stands before them. Gives the meshes, each a
    half of a wall, and where they are on it."""
    made = []
    for half, sign in (("l", -1), ("r", 1)):
        bricks, trim = Mesh(), Mesh()
        for a, b in cuts(end, True):
            if a * sign >= 0 and b * sign >= 0:
                upright(bricks, (a, 0), (b, 0), 0, BRICKS)
        upright(bricks, *((a, 0) for a in sorted((0.0, sign * GAP))), DOOR, BRICKS, dims=(0.95, 0.9))
        # The upper part goes into the dark.
        for n in range(4):
            low, high = sorted((sign * min(n * 8, end), sign * min(n * 8 + 8, end)))
            if high > low:
                bricks.face([(low, TALL, 0), (high, TALL, 0), (high, BRICKS, 0), (low, BRICKS, 0)], BRICK, (0, 0, 0.9, 0.9))
        low, high = sorted((sign * (GAP + 1.1), sign * end))
        for a, b in ((low, (low + high) / 2), ((low + high) / 2, high)):
            ledge(trim, a, b, 0, 1.1, 0.35, 0.45, 0.85)
            ledge(trim, a, b, BRICKS - 0.2, BRICKS + 0.4, 0.3, 0.6, 0.9)
        for x in pillars:
            if x * sign > 0:
                trim.box((x - 1.0, 0, -1.0), (x + 1.0, 1.7, 0), STONE, 0.45, 0.95)
                trim.box((x - 0.75, 1.7, -0.75), (x + 0.75, 12.0, 0), STONE, 0.85, 0.75)
                trim.box((x - 1.0, 12.0, -1.1), (x + 1.0, 12.8, 0), STONE, 0.6, 0.8, under=True)
        for part, mesh in (("wall", bricks), ("trim", trim.before_wall())):
            mesh, at = mesh.centred()
            mesh.save(f"rooms/{part}_{name}_{half}")
            made.append((f"{part}_{name}_{half}", at))
    return made


def ledge(mesh: Mesh, a: float, b: float, low: float, high: float, deep: float, bottom: float, top: float) -> None:
    """A strip of stone along a wall: its front, and what is seen of it from above or from below."""
    mesh.face([(a, high, -deep), (b, high, -deep), (b, low, -deep), (a, low, -deep)], STONE, (top, top, bottom, bottom))
    if low <= 0:
        mesh.face([(a, high, 0), (b, high, 0), (b, high, -deep), (a, high, -deep)], STONE, top)
    else:
        mesh.face([(a, low, -deep), (b, low, -deep), (b, low, 0), (a, low, 0)], STONE, bottom)


def edges() -> None:
    """What one walks against, which nobody sees: walls that are as simple as can be, and the ways through them."""
    mesh = Mesh()
    for turned, end, far in ((False, IN_X, IN_Z), (True, IN_Z, IN_X)):
        for sign in (-1, 1):
            for a, b in ((-end, -GAP), (GAP, end)):
                corners = [(a, 4, far), (b, 4, far), (b, 0, far), (a, 0, far)]
                mesh.face([placed(at, turned, sign) for at in corners])
            for x, out in ((-GAP, 1), (GAP, -1)):
                corners = [(x, 4, far), (x, 4, far + CELL), (x, 0, far + CELL), (x, 0, far)]
                mesh.face([placed(at, turned, sign) for at in corners][::out])
    mesh.save("rooms/edges")
    block = Mesh()
    block.box((-1.8, 0, -1.8), (1.8, 4, 1.8), WHITE)
    block.save("rooms/block")
    column = Mesh()
    column.loft([(4, 1.8, 1.8, 0, 0, WHITE, 1), (0, 1.8, 1.8, 0, 0, WHITE, 1)], 8, ends=(False, False))
    column.save("rooms/column")


def placed(at: tuple, turned: bool, sign: int) -> tuple:
    """A place of the north, turned to one of the four sides."""
    x, y, z = at
    return (z * sign, y, -x * sign) if turned else (x * sign, y, z * sign)


def door_way() -> None:
    """A frame of stone, whose corners are cut so that it looks like an arch, and the dark way behind it."""
    frame = Mesh()
    for side in (-1, 1):
        low, high = sorted((side * GAP, side * (GAP + 1.1)))
        frame.box((low, 0, -0.9), (high, DOOR, 0), STONE, 0.6, 1.0)
        # A wedge in each upper corner.
        a, b = (side * GAP, DOOR - 2.4), (side * (GAP - 1.8), DOOR)
        corner = [(side * GAP, DOOR, -0.9), (b[0], b[1], -0.9), (a[0], a[1], -0.9)]
        frame.face(corner if side < 0 else corner[::-1], STONE)
        under = [(a[0], a[1], -0.9), (b[0], b[1], -0.9), (b[0], b[1], 0.4), (a[0], a[1], 0.4)]
        frame.face(under if side < 0 else under[::-1], STONE, (0.8, 0.9, 0.5, 0.4))
        # The end of the wall, and the ceiling between both.
        near, far = (side * GAP, 0), (side * GAP, CELL)
        a, b = (near, far) if side < 0 else (far, near)
        light = (0.6, 0.06) if side < 0 else (0.06, 0.6)
        frame.face([(a[0], DOOR, a[1]), (b[0], DOOR, b[1]), (b[0], 0, b[1]), (a[0], 0, a[1])], BRICK, (light[0], light[1], light[1], light[0]))
    frame.box((-GAP - 1.5, DOOR, -1.1), (GAP + 1.5, DOOR + 1.1, 0), STONE, 0.8, 1.0, under=True)
    frame.box((-0.7, DOOR - 0.35, -1.35), (0.7, DOOR + 1.4, 0), STONE, 0.9, 1.15, under=True)
    frame.face([(-GAP, DOOR, 0), (GAP, DOOR, 0), (GAP, DOOR, CELL), (-GAP, DOOR, CELL)], BRICK, (0.4, 0.4, 0, 0))
    frame.before_wall().save("rooms/way")
    floor = Mesh()
    for a in (-4, 0):
        paved(floor, a, 0, a + 4, 4, (0.6, 0.6, 0.1, 0.1))
    floor.save("rooms/way_floor")
    plug = Mesh()
    for a in (-4, 0):
        upright(plug, (a, 0), (a + 4, 0), 0, DOOR)
    plug.save("rooms/plug")


def beam() -> tuple:
    """The end of one, on a pillar and with its brace: what one sees of a ceiling. Anything longer would hide half of
    the picture when the camera comes near."""
    mesh, low, high, long = Mesh(), 13.6, 14.8, 2.6
    for (ax, ay), (bx, by), light in (((-0.7, low), (0.7, low), 0.55), ((-0.7, high), (-0.7, low), 0.8), ((0.7, low), (0.7, high), 0.8)):
        # It goes into the dark where it goes on.
        mesh.face([(ax, ay, -long), (bx, by, -long), (bx, by, 0), (ax, ay, 0)], BEAM, (0, 0, light, light))
    (y, z), (foot, wall_at) = (low, -2.0), (11.8, -0.7)
    for x in (-0.35, 0.35):
        corners = [(x, y, z), (x, y, z + 0.8), (x, foot + 0.7, wall_at), (x, foot, wall_at)]
        mesh.face(corners if x > 0 else corners[::-1], BEAM, 0.9)
    mesh.face([(-0.35, y, z), (0.35, y, z), (0.35, foot, wall_at), (-0.35, foot, wall_at)], BEAM, 0.6)
    mesh, at = mesh.centred()
    mesh.save("rooms/beam")
    return at


def leaf(name: str, texture: str, high: float, thick: float, top: tuple) -> None:
    """Something that shuts a door. It stands across `z`, with its front to the south."""
    mesh = Mesh()
    for z, left, right in ((-thick, -GAP, GAP), (thick, GAP, -GAP)):
        for a, b in ((left, 0.0), (0.0, right)):
            places = [(0, 0), (23, 0), (23, 39), (0, 39)] if a == left else [(24, 0), (47, 0), (47, 39), (24, 39)]
            mesh.face([(a, high, z), (b, high, z), (b, 0, z), (a, 0, z)], WHITE, (1, 1, 0.6, 0.6), texture, places)
    lie(mesh, -GAP, -thick, 0, thick, high, top)
    lie(mesh, 0, -thick, GAP, thick, high, top)
    mesh.save(f"rooms/{name}")


# ---- One room ----

class Room:
    def __init__(self, name: str) -> None:
        self.name, self.rows = name, rows(name)

    def at(self, column: int, row: int) -> str:
        return self.rows[row][column] if 0 <= row < HIGH and 0 <= column < WIDE else "#"

    def is_hole(self, column: int, row: int, late: bool) -> bool:
        return self.at(column, row) in (":ch" if late else ":c")

    def shade(self, x: int, y: int) -> float:
        """How much light gets to a corner between cells: less beside walls. The light of lamps is the game's."""
        walls = sum(self.at(x - i, y - j) in "#WH" for i in (0, 1) for j in (0, 1))
        return (0.92, 0.66, 0.52, 0.44, 0.4)[walls]

    def build(self) -> list[str]:
        """Writes its meshes, and gives the lines of its level."""
        floors, walls, early, late = [Mesh() for _ in range(6)], Mesh(), Mesh(), Mesh()
        gate = Mesh()
        for row in range(1, HIGH - 1):
            for column in range(1, WIDE - 1):
                # A sixth of the room each, as most of them are behind the camera or beside it.
                floor = floors[(row > HIGH // 2) * 3 + (column - 1) // 5]
                self.cell(column, row, floor, walls, early, late, gate)
        put = []
        for part, mesh, rest in (*((f"floor_{n}", floor, "ghost behind=14") for n, floor in enumerate(floors)), ("things", walls, ""),
                                 ("early", early, "ghost behind=14 name=early"), ("late", late, "ghost behind=14 name=late"),
                                 ("fallen", self.fallen(), "name=late"), ("gate", gate, "name=gate")):
            if mesh.faces:
                mesh, (x, y, z) = mesh.centred()
                mesh.save(f"rooms/{self.name}_{part}")
                put.append((f"{self.name}_{part}", f"{x:g} {y:g} {z:g} {rest}".strip()))
        return put

    def cell(self, column, row, floor, walls, early, late, gate) -> None:
        letter = self.at(column, row)
        x, z = column * CELL - OUT_X, OUT_Z - (row + 1) * CELL
        middle = (x + CELL / 2, 0, z + CELL / 2)
        dim = [self.shade(column + i, row + j) for i, j in ((0, 0), (1, 0), (1, 1), (0, 1))]
        if letter in "WH":
            inside(self, gate if letter == "H" else walls, column, row, x, z, "cellar_crack" if letter == "H" else "cellar_wall")
            if letter == "W":
                return
        if letter in ":c":
            self.banks(floor, column, row, x, z, False)
            return
        if letter == "D":
            self.steps(floor, column, row, x, z)
            return
        if letter == "h":
            paved(early, x, z, x + CELL, z + CELL, dim)
            self.banks(late, column, row, x, z, True)
            return
        paved(floor, x, z, x + CELL, z + CELL, dim)
        if letter in "TC":
            walls.add(plinth(letter == "C"), middle)
        elif letter == "p":
            walls.add(pot(), middle)
        elif letter == "G":
            grate(gate, x, z)

    def banks(self, mesh, column, row, x, z, late) -> None:
        """The sides of a hole, towards the floor around it."""
        hole = lambda c, r: self.is_hole(c, r, late) or self.at(c, r) == "D"
        if not hole(column, row - 1):
            self.side(mesh, (x, z + CELL), (x + CELL, z + CELL))
        if not hole(column, row + 1):
            self.side(mesh, (x + CELL, z), (x, z))
        if not hole(column - 1, row):
            self.side(mesh, (x, z), (x, z + CELL))
        if not hole(column + 1, row):
            self.side(mesh, (x + CELL, z + CELL), (x + CELL, z))

    def side(self, mesh, a, b) -> None:
        corners = [(a[0], 0, a[1]), (b[0], 0, b[1]), (b[0], -DEEP, b[1]), (a[0], -DEEP, a[1])]
        mesh.face(corners, WHITE, (0.62, 0.62, 0, 0), "cellar_wall", [(0, 0), (23, 0), (23, 37), (0, 37)])

    def steps(self, mesh, column, row, x, z) -> None:
        """Two steps in each cell, that go down to the north."""
        first = next(r for r in range(HIGH) if self.at(column, r) == "D")
        last = max(r for r in range(HIGH) if self.at(column, r) == "D")
        for half in range(2):
            number = (last - row) * 2 + half
            y, start = -0.9 * (number + 1), z + half * CELL / 2
            light = max(0.05, 0.85 - number * 0.15)
            left, right = stretch(x, x + CELL)
            mesh.face([(x, y, start + 2), (x + CELL, y, start + 2), (x + CELL, y, start), (x, y, start)], WHITE, light,
                      "cellar_floor", [(left, 0), (right, 0), (right, 8), (left, 8)])
            # The front of the step above it.
            mesh.face([(x + CELL, y + 0.9, start), (x, y + 0.9, start), (x, y, start), (x + CELL, y, start)], STONE, light * 0.7)
        if row == first:
            self.side(mesh, (x, z + CELL), (x + CELL, z + CELL))
        if self.at(column - 1, row) != "D":
            self.side(mesh, (x, z), (x, z + CELL))
        if self.at(column + 1, row) != "D":
            self.side(mesh, (x + CELL, z + CELL), (x + CELL, z))

    def fallen(self) -> Mesh:
        """Stones where the ceiling has come down."""
        mesh = Mesh()
        for row in range(1, HIGH - 1):
            for column in range(1, WIDE - 1):
                if self.at(column, row) == "%":
                    mesh.add(rubble(column * 5 + row), (column * CELL - OUT_X + 2, 0, OUT_Z - row * CELL - 2))
        return mesh


def inside(room: Room, mesh: Mesh, column, row, x, z, texture) -> None:
    """A piece of a wall inside of a room."""
    far, right = z + CELL, x + CELL
    for a, b, other in (((x, z), (right, z), (column, row + 1)), ((right, z), (right, far), (column + 1, row)),
                        ((x, far), (x, z), (column - 1, row)), ((right, far), (x, far), (column, row - 1))):
        if room.at(*other) not in "#WH" or room.at(*other) == "H" != room.at(column, row):
            upright(mesh, a, b, 0, INNER, texture)
    lie(mesh, x, z, right, far, INNER, CAP, 0.75)


# ---- What stands in rooms ----

def pillar() -> Mesh:
    """One that stands free, and goes up into the dark."""
    mesh = Mesh(None)
    mesh.box((-1.9, 0, -1.9), (1.9, 0.9, 1.9), STONE, 0.5, 0.95)
    mesh.loft([(16.0, 1.2, 1.2, 0, 0, STONE, 0.0), (13.4, 1.9, 1.9, 0, 0, STONE, 0.6), (12.0, 1.2, 1.2, 0, 0, STONE, 0.85),
               (5.4, 1.28, 1.28, 0, 0, STONE, 0.95), (2.0, 1.32, 1.32, 0, 0, STONE, 0.8), (0.9, 1.75, 1.75, 0, 0, STONE, 0.75)], 7, 0.5, (False, False))
    return mesh


def plinth(clock: bool) -> Mesh:
    """A piece of the altar of the clock, with cloth over its middle."""
    mesh = Mesh()
    mesh.box((-2, 0, -1.7), (2, 0.5, 1.7), STONE, 0.5, 0.9)
    mesh.box((-2, 0.5, -1.4), (2, 1.8, 1.4), (0.40, 0.22, 0.12), 0.6, 0.8)
    mesh.box((-2, 1.8, -1.7), (2, 2.4, 1.7), STONE, 0.9, 1.1, under=True)
    if clock:
        for z, sign in ((-1.75, 1), (1.75, -1)):
            corners = [(-1.4, 2.4, z), (1.4, 2.4, z), (1.4, 1.0, z), (0, 0.5, z), (-1.4, 1.0, z)][::sign]
            for a, b in ((1, 2), (2, 3), (3, 4)):
                mesh.face([corners[0], corners[a], corners[b]], (0.50, 0.12, 0.20), 0.95)
        mesh.face([(-1.4, 2.45, 1.75), (1.4, 2.45, 1.75), (1.4, 2.45, -1.75), (-1.4, 2.45, -1.75)], (0.50, 0.12, 0.20), 1.1)
    return mesh


def pot() -> Mesh:
    mesh, iron, soup = Mesh(), (0.30, 0.30, 0.38), (0.72, 0.42, 0.14)
    mesh.lathe([(3.0, 1.5, 1.5, (0, 0), soup, 1.0), (3.05, 1.55, 1.55, (0, 0), iron, 1.2), (3.0, 1.9, 1.9, (0, 0), iron, 1.0),
                (1.6, 2.1, 2.1, (0, 0), iron, 0.8), (0.4, 1.4, 1.4, (0, 0), iron, 0.5)], 8)
    return mesh


def rubble(seed: int) -> Mesh:
    mesh = Mesh()
    for i in range(3):
        n = seed * 7 + i * 5
        x, z, size = (n % 5 - 2) * 0.5, (n % 7 - 3) * 0.35 + i - 1, 1.5 - i * 0.3
        mesh.lathe([(size * 1.5, size * 0.5, size * 0.6, (x + 0.2, z), STONE, 0.9), (size * 0.8, size, size * 0.9, (x, z), STONE, 0.75),
                    (0, size * 0.9, size, (x, z), STONE, 0.4)], 5, turn=n * 0.13, open_below=True)
    return mesh


def grate(mesh: Mesh, x: float, z: float) -> None:
    iron = (0.46, 0.48, 0.58)
    for i in range(5):
        at = x + 0.4 + i * 0.8
        mesh.box((at - 0.15, 0, z + 0.2), (at + 0.15, INNER, z + 0.5), iron, 0.5)
    mesh.box((x, INNER - 0.5, z), (x + CELL, INNER, z + 0.2), iron, 0.8)


def stair_up() -> Mesh:
    """Steps into the wall in the north, and daylight at their end. Its middle is at the foot of that wall."""
    mesh, day = Mesh(), (1.0, 0.93, 0.76)
    for n in range(5):
        z, y = -3.0 + n * 0.75, n * 0.8
        mesh.face([(-3.4, y + 0.8, z), (3.4, y + 0.8, z), (3.4, y, z), (-3.4, y, z)], STONE, (1.0, 1.0, 0.7, 0.7))
        mesh.face([(-3.4, y + 0.8, z + 0.75), (3.4, y + 0.8, z + 0.75), (3.4, y + 0.8, z), (-3.4, y + 0.8, z)], STONE, 1.15 + n * 0.08)
    for side in (-1, 1):
        low, high = sorted((side * 3.4, side * 4.6))
        mesh.box((low, 0, -3.3), (high, 1.6, -1.2), STONE, 0.5, 1.0)
        mesh.box((low, 0, -1.2), (high, 10.4, 0), STONE, 0.55, 1.05)
        wedge = [(side * 3.4, 10.4, -1.0), (side * 1.6, 10.4, -1.0), (side * 3.4, 8.2, -1.0)]
        mesh.face(wedge if side < 0 else wedge[::-1], STONE)
    mesh.box((-5.0, 10.4, -1.4), (5.0, 11.5, 0), STONE, 0.9, 1.05, under=True)
    mesh.face([(-3.4, 10.4, -0.06), (3.4, 10.4, -0.06), (3.4, 4.0, -0.06), (-3.4, 4.0, -0.06)], day, (1.0, 1.0, 0.75, 0.75))
    # What falls in from there lies on the floor.
    mesh.face([(-3.2, 0.05, -3.0), (3.2, 0.05, -3.0), (4.6, 0.05, -10.0), (-4.6, 0.05, -10.0)], day, (0.30, 0.30, 0, 0), mix="add")
    return mesh


SIDES = {"n": 0, "e": 16384, "s": 32768, "w": 49152}
LEAVES = ("lock", "bolt", "bars", "stuck", "slab")

LIGHT = "light 0.25 -0.8 0.55 #7c7084 #585068\nbackdrop #000000\nnear 200"


def on_side(at: tuple, side: str) -> str:
    """Where something is that is modelled in the north, on another side of the room."""
    (x, y, z), out = at, IN_Z if side in "ns" else IN_X
    x, z = {"n": (x, z + out), "e": (z + out, -x), "s": (-x, -z - out), "w": (-z - out, x)}[side]
    return f"{x:g} {y:g} {z:g} yaw={SIDES[side]}"


def level(name: str, put: list, walls: dict, beam_at: tuple) -> None:
    lines = [f"# {name}: made by tools/undergrounds_game from its plan.", LIGHT, ""]
    furniture = furnish.furnish(name, rows(name))
    shared = ["edges", "beam", "way", "way_floor", "plug", *LEAVES, *(mesh for pieces in walls.values() for mesh, _ in pieces)]
    lines += [f"mesh {mesh} models/rooms/{mesh}.mesh" for mesh in shared + [mesh for mesh, _ in put]]
    lines += [f"mesh {mesh} {furnish.files(mesh)}" for mesh in sorted({mesh for mesh, _ in furniture})]
    lines += ["", "put edges 0 0 0 hidden"]
    x, y, z = beam_at
    lines += [f"put beam {on_side((x + along, y, z), side)} ghost" for side in SIDES for along in (PILLARS_X if side in "ns" else PILLARS_Z)]
    for side in SIDES:
        for mesh, at in walls["long" if side in "ns" else "short"]:
            lines.append(f"put {mesh} {on_side(at, side)} ghost" + (" behind=2" if mesh.startswith("wall") else ""))
        at = on_side((0, 0, 0), side)
        lines += [f"put way {at} ghost name=frame_{side}", f"put way_floor {at} ghost behind=14 name=way_{side}", f"put plug {at} name=plug_{side}"]
        lines += [f"put {kind} {on_side((0, 0, 0.9), side)} name={kind}_{side}" for kind in LEAVES]
    lines += ["", *(f"put {mesh} {where}" for mesh, where in put + furniture)]
    path = GAME / "levels" / f"{name}.level"
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def tables() -> None:
    """What the game has to know of the plans."""
    names = list(PLANS)
    lines = ["// The rooms as letters: made by tools/undergrounds_game/cellars.py from plans.py, which says", "// what each letter is.", "",
             f"let WIDE: i16 = {WIDE};", f"let HIGH: i16 = {HIGH};", "",
             "enum Plan { " + ", ".join(title(name) for name in names) + " }", "",
             *(f'let {name.upper()}_ROOM = level("levels/{name}.level");' for name in names), "",
             "let ROOM_LEVELS: [level; Plan] = ["]
    lines += [f"    {title(name)}: {name.upper()}_ROOM," for name in names]
    lines += ["];", "", "let LETTERS: [text; Plan] = ["]
    lines += [f'    {title(name)}: "{"".join(rows(name))}",' for name in names]
    lines += ["];"]
    (GAME / "src/plans.rv").write_text("\n".join(lines) + "\n", encoding="utf-8")


def title(name: str) -> str:
    return "".join(word.capitalize() for word in name.split("_"))


def build() -> None:
    walls = {"long": wall("long", IN_X, PILLARS_X), "short": wall("short", IN_Z, PILLARS_Z)}
    edges()
    door_way()
    beam_at = beam()
    pillar().save("rooms/pillar")
    with far_away(0.9):
        pillar().save("rooms/pillar_far")
    stair_up().save("rooms/stair_up")
    iron = (0.40, 0.42, 0.52)
    for name, texture, thick, top in (("lock", "door", 0.5, (0.45, 0.28, 0.14)), ("bolt", "iron_near", 0.5, iron),
                                      ("bars", "iron_far", 0.5, iron), ("stuck", "planks", 0.5, (0.40, 0.24, 0.13)),
                                      ("slab", "slab", 0.8, (0.40, 0.36, 0.36))):
        leaf(name, texture, DOOR, thick, top)
    for name in PLANS:
        level(name, Room(name).build(), walls, beam_at)
    tables()
