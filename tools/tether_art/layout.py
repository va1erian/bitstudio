"""What the level of `examples/tether` is made of. Positions are in cells of 16x16
pixels, sizes too: `(style, x, y, width, height)`."""

# A cell of the map is 2 by 2 tiles.
TILE = 8
CELL = 16
WIDTH, HEIGHT = 128, 16

# What a cell does. The sheet has them in this order, so that the game can tell from the
# number of a cell: see `KIND_NAMES`.
AIR, HURT, GOAL, SLICK, SOLID = range(5)
# The names of the first cell of each kind but the first in `src/layout.rv`.
KIND_NAMES = {HURT: "HURT_FROM", GOAL: "GOAL_FROM", SLICK: "SLICK_FROM", SOLID: "SOLID_FROM"}

STYLES = {"hull": SOLID, "beam": SOLID, "glass": SLICK, "acid": HURT, "reactor": GOAL}

BLOCKS = (
    # A quiet start, and a first gap below a crane's beam.
    ("hull", 0, 0, 1, 13), ("hull", 0, 13, 14, 3), ("hull", 8, 12, 2, 1),
    ("beam", 15, 5, 7, 1),
    ("hull", 22, 13, 7, 3),
    # From block to block.
    ("hull", 31, 4, 4, 2), ("hull", 38, 3, 4, 2), ("hull", 44, 4, 4, 2),
    ("hull", 47, 13, 8, 3),
    # Up and over a tower.
    ("hull", 49, 11, 2, 2), ("beam", 52, 9, 2, 1), ("hull", 55, 6, 3, 10),
    ("beam", 52, 2, 8, 1),
    # A platform and a column that the cable winds around.
    ("beam", 62, 1, 4, 1), ("hull", 65, 6, 3, 1), ("hull", 70, 0, 2, 7),
    ("beam", 72, 3, 3, 1),
    ("hull", 75, 11, 7, 5),
    # The hook slips off glass: only what is mounted on it holds.
    ("glass", 82, 1, 17, 2), ("hull", 84, 3, 4, 1), ("hull", 90, 3, 4, 1),
    ("hull", 96, 3, 3, 1),
    ("hull", 99, 12, 6, 4),
    # Blocks to swing all the way around.
    ("hull", 108, 4, 2, 2), ("hull", 114, 4, 2, 2),
    ("hull", 119, 11, 9, 5), ("hull", 126, 0, 2, 11),
    # What the world is to be saved from.
    ("beam", 122, 2, 4, 1), ("reactor", 123, 3, 3, 3),
    # The acid in the gaps.
    ("acid", 14, 15, 8, 1), ("acid", 29, 15, 18, 1), ("acid", 58, 15, 17, 1),
    ("acid", 82, 15, 17, 1), ("acid", 105, 15, 14, 1),
)

# What stands on the ground, by its left column and the row of the ground.
PROPS = (
    ("dish", 2, 13), ("lamp", 5, 13), ("tank", 11, 13), ("lamp", 23, 13), ("tank", 26, 13),
    ("lamp", 47, 13), ("tank", 52, 13), ("lamp", 75, 11), ("dish", 78, 11),
    ("tank", 100, 12), ("lamp", 103, 12), ("lamp", 120, 11), ("dish", 123, 11),
)
# The masts that blocks hang from, by their left column and the row where they end.
MASTS = ((16, 5), (20, 5), (32, 4), (39, 3), (45, 4), (53, 2), (58, 2), (63, 1), (73, 3),
         (85, 1), (91, 1), (97, 1), (108, 4), (114, 4), (124, 2))

# The city: a piece, how much of it the haze hides, its left column and the row of its
# top, both in tiles, the furthest first. It goes round after 64 columns.
HAZE = (144, 52, 116)
CITY = (
    ("machine", 0.3, 20, 7),
    ("spire", 0.55, 1, 14), ("slab", 0.55, 9, 17), ("dome", 0.55, 15, 15), ("slab", 0.55, 21, 19), ("dome", 0.55, 28, 18), ("slab", 0.55, 33, 17),
    ("spire", 0.55, 41, 13), ("dome", 0.55, 47, 16), ("slab", 0.55, 54, 15), ("spire", 0.55, 60, 16),
    ("dome", 0.12, 5, 20), ("slab", 0.12, 12, 22), ("spire", 0.12, 20, 21), ("slab", 0.12, 27, 23),
    ("dome", 0.12, 37, 21), ("spire", 0.12, 45, 22), ("slab", 0.12, 51, 21), ("dome", 0.12, 59, 23),
    ("slab", 0.12, 0, 24), ("slab", 0.12, 33, 25), ("slab", 0.12, 19, 26), ("slab", 0.12, 46, 26),
)


def grid() -> list[list[tuple[int, int] | None]]:
    """For each cell, the kind and the number of the block it belongs to."""
    cells: list[list[tuple[int, int] | None]] = [[None] * WIDTH for _ in range(HEIGHT)]
    for number, (style, x, y, w, h) in enumerate(BLOCKS):
        for row in range(y, y + h):
            for column in range(x, x + w):
                cells[row][column] = (STYLES[style], number)
    return cells


def source(first: dict[int, int]) -> str:
    """`src/layout.rv`. `first` has the first cell of each kind."""
    lines = ["// Made by tools/tether_art: what the cells of the level do.", "",
             "// Cells from these numbers on hurt, end the level, stop the robot, and hold the hook."]
    lines += [f"let {name}: i16 = {first[kind]};" for kind, name in KIND_NAMES.items()]
    return "\n".join(lines) + "\n"
