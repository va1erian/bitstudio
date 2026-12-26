"""What the level of `examples/tether` is made of. Positions are in tiles of 8x8
pixels, sizes too: `(style, x, y, width, height)`."""

TILE = 8
WIDTH, HEIGHT = 256, 32

# What a cell does. The tiles of the sheet are in this order, so that the game can
# tell from the number of a tile: see `KIND_NAMES`.
AIR, HURT, GOAL, SLICK, SOLID = range(5)
# The names of the first tile of each kind but the first in `src/layout.rv`.
KIND_NAMES = {HURT: "HURT_FROM", GOAL: "GOAL_FROM", SLICK: "SLICK_FROM", SOLID: "SOLID_FROM"}

STYLES = {"hull": SOLID, "beam": SOLID, "glass": SLICK, "acid": HURT, "reactor": GOAL}

BLOCKS = (
    # A quiet start, and a first gap below a crane's beam.
    ("hull", 0, 0, 2, 26), ("hull", 0, 26, 28, 6), ("hull", 16, 24, 4, 2),
    ("beam", 30, 10, 14, 2),
    ("hull", 44, 26, 14, 6),
    # From block to block.
    ("hull", 62, 8, 8, 4), ("hull", 75, 6, 8, 4), ("hull", 88, 8, 8, 4),
    ("hull", 94, 26, 16, 6),
    # Up and over a tower.
    ("hull", 98, 23, 4, 3), ("beam", 103, 18, 5, 2), ("hull", 110, 12, 6, 20),
    ("beam", 104, 4, 16, 2),
    # A platform and a column that the cable winds around.
    ("beam", 124, 2, 8, 2), ("hull", 130, 13, 6, 2), ("hull", 141, 0, 4, 13),
    ("beam", 145, 5, 6, 2),
    ("hull", 150, 23, 14, 9),
    # The hook slips off glass: only what is mounted on it holds.
    ("glass", 164, 3, 34, 4), ("hull", 169, 7, 6, 2), ("hull", 180, 7, 6, 2),
    ("hull", 191, 7, 6, 2),
    ("hull", 198, 24, 12, 8),
    # Blocks to swing all the way around.
    ("hull", 215, 9, 4, 4), ("hull", 228, 8, 4, 4),
    ("hull", 238, 22, 18, 10), ("hull", 253, 0, 3, 22),
    # What the world is to be saved from.
    ("beam", 244, 4, 9, 2), ("reactor", 246, 6, 6, 6),
    # The acid in the gaps.
    ("acid", 28, 30, 16, 2), ("acid", 58, 30, 36, 2), ("acid", 116, 30, 34, 2),
    ("acid", 164, 30, 34, 2), ("acid", 210, 30, 28, 2),
)

# What stands on the ground, by its left column and the row of the ground.
PROPS = (
    ("dish", 4, 26), ("lamp", 11, 26), ("tank", 22, 26), ("lamp", 45, 26), ("tank", 52, 26),
    ("lamp", 95, 26), ("tank", 104, 26), ("dish", 157, 23), ("lamp", 151, 23),
    ("tank", 201, 24), ("lamp", 206, 24), ("lamp", 241, 22), ("dish", 246, 22),
)
# The masts that blocks hang from, by their left column and the row where they end.
MASTS = ((33, 10), (39, 10), (65, 8), (78, 6), (91, 8), (105, 4), (117, 4), (127, 2), (147, 5),
         (171, 3), (182, 3), (193, 3), (216, 9), (229, 8), (248, 4))

# The city: a piece, how much of it the haze hides, its left column and the row of its
# top, the furthest first. It goes round after 64 columns.
HAZE = (144, 52, 116)
CITY = (
    ("machine", 0.3, 20, 7),
    ("spire", 0.55, 1, 14), ("slab", 0.55, 9, 17), ("dome", 0.55, 15, 15), ("slab", 0.55, 21, 19), ("dome", 0.55, 28, 18), ("slab", 0.55, 33, 17),
    ("spire", 0.55, 41, 13), ("dome", 0.55, 47, 16), ("slab", 0.55, 54, 15), ("spire", 0.55, 60, 16),
    ("dome", 0.12, 5, 20), ("slab", 0.12, 12, 22), ("spire", 0.12, 20, 21), ("slab", 0.12, 27, 23),
    ("dome", 0.12, 37, 21), ("spire", 0.12, 45, 22), ("slab", 0.12, 51, 21), ("dome", 0.12, 59, 23),
    ("slab", 0.12, 0, 24), ("slab", 0.12, 33, 25), ("slab", 0.12, 19, 26), ("slab", 0.12, 46, 26),
)

# Where the robot begins, and where it goes on after a fall: the pixel it stands on.
START = (56, 208)
BEACONS = ((388, 208), (768, 208), (1224, 184), (1608, 192), (1920, 176))

# The middle of each thing, in pixels.
CELLS = (
    (144, 180), (260, 150), (300, 160), (340, 150), (430, 196),
    (500, 150), (544, 150), (596, 130), (648, 150), (700, 130), (740, 160),
    (844, 132), (880, 84), (912, 80), (944, 84), (980, 130),
    (1064, 90), (1064, 136), (1120, 130), (1180, 80), (1260, 172),
    (1344, 130), (1392, 150), (1436, 130), (1484, 150), (1528, 130), (1640, 180),
    (1700, 140), (1736, 60), (1780, 150), (1840, 52), (1880, 130),
)
# Drones fly to and fro, `reach` pixels each way.
DRONES = ((456, 184, 24), (672, 176, 24), (1000, 176, 28), (1300, 150, 24),
          (1420, 176, 30), (1500, 100, 20), (1770, 176, 30), (1944, 130, 20))


def grid() -> list[list[tuple[int, int] | None]]:
    """For each cell, the kind and the number of the block it belongs to."""
    cells: list[list[tuple[int, int] | None]] = [[None] * WIDTH for _ in range(HEIGHT)]
    for number, (style, x, y, w, h) in enumerate(BLOCKS):
        for row in range(y, y + h):
            for column in range(x, x + w):
                cells[row][column] = (STYLES[style], number)
    return cells


def stops(cells, x: int, y: int) -> bool:
    """Whether the robot and its cable cannot go through a cell."""
    if not (0 <= x < WIDTH and 0 <= y < HEIGHT):
        return False
    return cells[y][x] is not None and cells[y][x][0] >= GOAL


def corners(cells) -> list[tuple[int, int, int, int]]:
    """The corners that a cable can bend around, by x: the pixel just outside of each,
    and which way the solid is from there."""
    found = []
    for y in range(1, HEIGHT):
        for x in range(1, WIDTH):
            around = {(sx, sy): stops(cells, x + (sx - 1) // 2, y + (sy - 1) // 2)
                      for sx in (-1, 1) for sy in (-1, 1)}
            solid = [way for way, there in around.items() if there]
            if len(solid) == 1:
                sx, sy = solid[0]
                found.append((x * TILE - (sx > 0), y * TILE - (sy > 0), sx, sy))
    return sorted(found)


def _table(name: str, kind: str, values) -> list[str]:
    numbers = [str(int(value)) for value in values]
    lines = [f"let {name}: [{kind}; {len(numbers)}] = ["]
    lines += ["    " + ", ".join(numbers[i:i + 14]) + "," for i in range(0, len(numbers), 14)]
    return [*lines, "];"]


def source(first: dict[int, int]) -> str:
    """`src/layout.rv`. `first` has the first tile of each kind."""
    cells = grid()
    bends = corners(cells)
    lines = ["// Made by tools/tether_art from its layout.py: what is where in the level.", "",
             "// Tiles from these numbers on hurt, end the level, stop the robot, and hold the hook."]
    lines += [f"let {name}: i16 = {first[kind]};" for kind, name in KIND_NAMES.items()]
    lines += ["", f"let START_X: i16 = {START[0]};", f"let START_Y: i16 = {START[1]};", ""]
    lines.append("// The corners a cable can bend around, and the way to the solid from there.")
    lines.append(f"let BENDS: u16 = {len(bends)};")
    for n, name in enumerate(("BEND_X", "BEND_Y", "BEND_RIGHT", "BEND_DOWN")):
        lines += _table(name, "i16", [bend[n] for bend in bends])
    lines += ["", f"let CELLS: u16 = {len(CELLS)};"]
    for n, name in enumerate(("CELL_X", "CELL_Y")):
        lines += _table(name, "i16", [cell[n] for cell in sorted(CELLS)])
    lines += ["", f"let DRONES: u16 = {len(DRONES)};"]
    for n, name in enumerate(("DRONE_X", "DRONE_Y", "DRONE_REACH")):
        lines += _table(name, "i16", [drone[n] for drone in sorted(DRONES)])
    lines += ["", f"let BEACONS: u16 = {len(BEACONS)};"]
    for n, name in enumerate(("BEACON_X", "BEACON_Y")):
        lines += _table(name, "i16", [beacon[n] for beacon in BEACONS])
    return "\n".join(lines) + "\n"
