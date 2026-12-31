"""Builds the rooms from their plans: a mesh for the floor of each, one for what stands on it, two
for before and after the Turn, and the level that puts them together with walls and doors, which
all rooms share. The game reads the plans too, from `src/plans.rv`.
"""

from plans import HIGH, PLANS, WIDE, rows
from shapes import GAME, WHITE, Mesh

CELL = 4.0
# Half of the room, and of what is between its walls.
OUT_X, OUT_Z = WIDE * CELL / 2, HIGH * CELL / 2
IN_X, IN_Z = OUT_X - CELL, OUT_Z - CELL
# How high the walls are, the one in the south, those inside, and the doors. Pits are this deep.
TALL, RIM, INNER, DOOR, DEEP = 9.6, 1.8, 5.0, 7.6, 6.0
# Half as wide as a door.
GAP = 4.0
# The pixels of a texture for two by two cells: see `docs/undergrounds/presentation.md`.
TILE, FLOOR, WALL = 48, 36, 40
CAP, STONE = (0.30, 0.17, 0.11), (0.62, 0.44, 0.32)
SOLID = "#WGH"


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
        up = [round((max(high, TALL if low >= 0 else 0) - y) * (WALL - 1) / TALL) for y in (top, foot)]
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

def shell() -> None:
    walls = Mesh()
    for a, b in cuts(IN_X, True):
        upright(walls, (a, IN_Z), (b, IN_Z), 0, TALL)
        lie(walls, a, IN_Z, b, OUT_Z, TALL, CAP, 0.4)
        # The rim in the south: what one touches, its top, and what is seen of it.
        upright(walls, (b, -IN_Z), (a, -IN_Z), 0, RIM)
        lie(walls, a, -OUT_Z, b, -IN_Z, RIM, CAP, 0.8)
        upright(walls, (a, -OUT_Z), (b, -OUT_Z), 0, RIM, dims=(0.5, 0.1))
    upright(walls, (-GAP, IN_Z), (GAP, IN_Z), DOOR, TALL)
    lie(walls, -GAP, IN_Z, GAP, OUT_Z, TALL, CAP, 0.4)
    for a, b in cuts(IN_Z, True):
        upright(walls, (-IN_X, a), (-IN_X, b), 0, TALL)
        upright(walls, (IN_X, b), (IN_X, a), 0, TALL)
        lie(walls, -OUT_X, a, -IN_X, b, TALL, CAP, 0.4)
        lie(walls, IN_X, a, OUT_X, b, TALL, CAP, 0.4)
    walls.save("rooms/walls")
    ways = Mesh()
    for x0, x1, z0, z1 in ((-GAP, GAP, IN_Z, OUT_Z), (-GAP, GAP, -OUT_Z, -IN_Z), (-OUT_X, -IN_X, -GAP, GAP), (IN_X, OUT_X, -GAP, GAP)):
        for a in range(int(x0), int(x1), 4):
            for b in range(int(z0), int(z1), 4):
                paved(ways, a, b, a + 4, b + 4, 0.5)
    ways.save("rooms/ways")


def frames() -> None:
    """A frame of stone around each door, and the wall where there is none."""
    north = Mesh()
    for side in (-1, 1):
        low, high = sorted((side * GAP, side * (GAP + 1.0)))
        north.box((low, 0, IN_Z - 0.8), (high, DOOR, IN_Z), STONE)
    north.box((-GAP - 1.4, DOOR, IN_Z - 1.0), (GAP + 1.4, DOOR + 1.0, IN_Z), STONE)
    jambs(north, IN_Z, OUT_Z, DOOR)
    north.save("rooms/way_n")
    south = Mesh()
    for side in (-1, 1):
        low, high = sorted((side * GAP, side * (GAP + 1.2)))
        south.box((low, RIM, -OUT_Z + 1.0), (high, RIM + 1.6, -IN_Z), STONE)
    jambs(south, -OUT_Z, -IN_Z, RIM)
    south.save("rooms/way_s")
    for name, sign in (("way_e", 1), ("way_w", -1)):
        side = Mesh()
        for end in (-1, 1):
            low, high = sorted((end * GAP, end * (GAP + 1.0)))
            inner, outer = sorted((sign * IN_X, sign * (IN_X - 0.8)))
            side.box((inner, 0, low), (outer, TALL, high), STONE)
            # The end of the wall, seen from the way through it.
            a, b = (sign * IN_X, end * GAP), (sign * OUT_X, end * GAP)
            upright(side, *((a, b) if (sign > 0) == (end > 0) else (b, a)), 0, TALL, dims=(0.7, 0.3))
        side.save(f"rooms/{name}")
    plugs()


def jambs(mesh: Mesh, near: float, far: float, high: float) -> None:
    """The ends of the wall at a door in the north or south."""
    upright(mesh, (-GAP, near), (-GAP, far), 0, high, dims=(0.7, 0.3))
    upright(mesh, (GAP, far), (GAP, near), 0, high, dims=(0.7, 0.3))


def plugs() -> None:
    north, south = Mesh(), Mesh()
    for a, b in ((-4, 0), (0, 4)):
        upright(north, (a, IN_Z), (b, IN_Z), 0, DOOR)
        upright(south, (b, -IN_Z), (a, -IN_Z), 0, RIM)
        lie(south, a, -OUT_Z, b, -IN_Z, RIM, CAP, 0.8)
        upright(south, (a, -OUT_Z), (b, -OUT_Z), 0, RIM, dims=(0.5, 0.1))
    north.save("rooms/plug_n")
    south.save("rooms/plug_s")
    for name, sign in (("plug_e", 1), ("plug_w", -1)):
        side = Mesh()
        for a, b in ((-4, 0), (0, 4)):
            upright(side, *(((IN_X, b), (IN_X, a)) if sign > 0 else ((-IN_X, a), (-IN_X, b))), 0, TALL)
            inner, outer = sorted((sign * IN_X, sign * OUT_X))
            lie(side, inner, a, outer, b, TALL, CAP, 0.4)
        side.save(f"rooms/{name}")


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
        floor, walls, early, late = Mesh(), Mesh(), Mesh(), Mesh()
        gate = Mesh()
        for row in range(1, HIGH - 1):
            for column in range(1, WIDE - 1):
                self.cell(column, row, floor, walls, early, late, gate)
        put = []
        for part, mesh, rest in (("floor", floor, "ghost behind=14"), ("things", walls, ""), ("early", early, "ghost behind=14 name=early"),
                                 ("late", late, "ghost behind=14 name=late"), ("fallen", self.fallen(), "name=late"), ("gate", gate, "name=gate")):
            if mesh.faces:
                mesh.save(f"rooms/{self.name}_{part}")
                put.append((f"{self.name}_{part}", f"0 0 0 {rest}".strip()))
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
        if letter == "P":
            walls.add(pillar(), middle)
        elif letter == "x":
            walls.add(crates(column * 3 + row), middle)
        elif letter in "TC":
            walls.add(plinth(), middle)
        elif letter == "p":
            walls.add(pot(), middle)
        elif letter == "G":
            grate(gate, x, z)
        elif letter == "U" and self.at(column - 1, row) != "U":
            stair_up(walls, x + 1.5 * CELL)

    def banks(self, mesh, column, row, x, z, late) -> None:
        """The sides of a hole, towards the floor around it. The one in the south is never seen."""
        hole = lambda c, r: self.is_hole(c, r, late) or self.at(c, r) == "D"
        dims = (0.62, 0.0)
        if not hole(column, row - 1):
            upright(mesh, (x, z + CELL), (x + CELL, z + CELL), -DEEP, 0, dims=dims[::-1])
            mesh.faces[-1].colours = [mesh.faces[-1].colours[2]] * 2 + ["#000000"] * 2
        if not hole(column - 1, row):
            self.side(mesh, (x, z), (x, z + CELL))
        if not hole(column + 1, row):
            self.side(mesh, (x + CELL, z + CELL), (x + CELL, z))

    def side(self, mesh, a, b) -> None:
        corners = [(a[0], 0, a[1]), (b[0], 0, b[1]), (b[0], -DEEP, b[1]), (a[0], -DEEP, a[1])]
        mesh.face(corners, WHITE, (0.5, 0.5, 0, 0), "cellar_wall", [(0, 0), (23, 0), (23, 24), (0, 24)])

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
        if row == first:
            upright(mesh, (x, z + CELL), (x + CELL, z + CELL), -DEEP, 0)
            mesh.faces[-1].colours = ["#808080"] * 2 + ["#101010"] * 2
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
    mesh = Mesh(None)
    mesh.lathe([(9.4, 1.9, 1.9, (0, 0), STONE, 0.9), (8.2, 1.5, 1.5, (0, 0), STONE, 0.75), (7.8, 1.2, 1.2, (0, 0), STONE, 0.9),
                (1.5, 1.4, 1.4, (0, 0), STONE, 0.7), (1.2, 1.9, 1.9, (0, 0), STONE, 0.9), (0, 1.9, 1.9, (0, 0), STONE, 0.45)], 8, open_below=True)
    return mesh


def crates(seed: int) -> Mesh:
    mesh, wood, dark = Mesh(), (0.62, 0.38, 0.19), (0.44, 0.25, 0.12)
    lean = (seed % 3 - 1) * 0.3
    mesh.box((-1.8 + lean, 0, -1.8), (1.6 + lean, 3.2, 1.6), wood, 0.45)
    if seed % 2:
        mesh.box((-1.3 - lean, 3.2, -1.3), (1.3 - lean, 5.6, 1.3), dark, 0.7)
    return mesh


def plinth() -> Mesh:
    """A piece of the table for the clock."""
    mesh = Mesh()
    mesh.box((-2, 0, -1.6), (2, 1.6, 1.6), (0.40, 0.22, 0.12), 0.5)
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


def stair_up(mesh: Mesh, middle: float) -> None:
    """An arch in the wall in the north, with daylight behind some steps."""
    z = IN_Z - 0.3
    mesh.face([(middle - 4, 8.4, z), (middle + 4, 8.4, z), (middle + 4, 0, z), (middle - 4, 0, z)], WHITE, 1.0, "stair",
              [(0, 0), (47, 0), (47, 39), (0, 39)])
    for side in (-1, 1):
        low, high = sorted((side * 4.0, side * 5.0))
        mesh.box((middle + low, 0, IN_Z - 1.0), (middle + high, 8.4, IN_Z), STONE)


SIDES = (("n", 0, IN_Z + 0.9, 0), ("e", IN_X + 0.9, 0, 16384), ("s", 0, -IN_Z - 0.9, 32768), ("w", -IN_X - 0.9, 0, 49152))
LEAVES = ("lock", "bolt", "bars", "stuck", "slab")

LIGHT = "light 0.25 -0.8 0.55 #7c7084 #585068\nbackdrop #000000\nnear 200"


def level(name: str, put: list) -> None:
    lines = [f"# {name}: made by tools/undergrounds_game from its plan.", LIGHT, ""]
    shared = ["walls", "ways", *(f"{kind}_{side}" for kind in ("way", "plug") for side in "nesw"),
              *LEAVES, *(f"{kind}_low" for kind in LEAVES)]
    lines += [f"mesh {mesh} models/rooms/{mesh}.mesh" for mesh in shared + [mesh for mesh, _ in put]]
    lines += ["", "put ways 0 0 0 ghost behind=14", "put walls 0 0 0"]
    for side, x, z, yaw in SIDES:
        lines += [f"put {kind}_{side} 0 0 0 name={kind}_{side}" for kind in ("way", "plug")]
        # Those in the south are low, so that nobody stands behind them unseen.
        lines += [f"put {kind}{'_low' if side == 's' else ''} {x:g} 0 {z:g} yaw={yaw} name={kind}_{side}" for kind in LEAVES]
    lines += ["", *(f"put {mesh} {where}" for mesh, where in put)]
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
    shell()
    frames()
    iron = (0.40, 0.42, 0.52)
    for name, texture, thick, top in (("lock", "door", 0.5, (0.45, 0.28, 0.14)), ("bolt", "iron_near", 0.5, iron),
                                      ("bars", "iron_far", 0.5, iron), ("stuck", "planks", 0.5, (0.40, 0.24, 0.13)),
                                      ("slab", "slab", 0.8, (0.40, 0.36, 0.36))):
        leaf(name, texture, DOOR, thick, top)
        leaf(f"{name}_low", texture, 3.6, thick, top)
    for name in PLANS:
        level(name, Room(name).build())
    tables()
