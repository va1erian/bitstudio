"""What the levels of `examples/tether` are made of. Positions are in cells of 16x16
pixels, sizes too."""

from collections.abc import Sequence
from dataclasses import dataclass

# A cell of the map is 2 by 2 tiles.
TILE = 8
CELL = 16
HEIGHT = 16

# What a cell does. The sheet has them in this order, so that the game can tell from the
# number of a cell: see `KIND_NAMES` and `KIND_STARTS`.
AIR, HURT, GOAL, SLICK, SOLID = range(5)
# The names of the first cell of each kind but the first in `src/layout.rv`.
KIND_NAMES = {HURT: "HURT_FROM", GOAL: "GOAL_FROM", SLICK: "SLICK_FROM", SOLID: "SOLID_FROM"}

# The first cell of each kind. It is the same in every sheet, `gfx/grey.png` included, whose
# maps no tool writes: the game has one list of kinds for all places.
KIND_STARTS = {AIR: 0, HURT: 80, GOAL: 84, SLICK: 96, SOLID: 112}

STYLES = {"hull": SOLID, "beam": SOLID, "glass": SLICK, "acid": HURT, "reactor": GOAL}


@dataclass(frozen=True)
class Section:
    """One map, with 16 rows. Blocks and floors are `(style, column, row, width, height)`,
    roofs `(column, row, width)` and reach down to the lowest row."""

    # The name of its map in `maps/dusk`.
    name: str
    width: int
    roofs: tuple[tuple[int, int, int], ...]
    blocks: tuple[tuple[str, int, int, int, int], ...] = ()
    # What stands on the ground, by its left column and the row of the ground.
    props: tuple[tuple[str, int, int], ...] = ()
    # The lines that washing hangs from, by their left column, row and width.
    lines: tuple[tuple[int, int, int], ...] = ()

    def pieces(self) -> list[tuple[str, int, int, int, int]]:
        """All blocks, with acid at the bottom of each gap."""
        solid = [("hull", column, row, width, HEIGHT - row) for column, row, width in self.roofs]
        solid += self.blocks
        floor = {x for _, left, row, width, high in solid if row + high == HEIGHT
                 for x in range(left, left + width)}
        shores = [-1, *sorted(floor), self.width]
        gaps = [(left + 1, right) for left, right in zip(shores, shores[1:]) if right > left + 1]
        return solid + [("acid", left, HEIGHT - 1, right - left, 1) for left, right in gaps]

    def masts(self) -> list[tuple[int, int]]:
        """What hangs in the air hangs from masts: their left columns, and the rows where they
        end."""
        taken = {(column, row) for _, x, y, w, h in self.pieces()
                 for column in range(x, x + w) for row in range(y, y + h)}
        made = []
        for style, x, y, w, h in self.pieces():
            stands = any((column, y + h) in taken for column in range(x, x + w)) or y + h == HEIGHT
            if style == "reactor" or stands:
                continue
            columns = (x + 1, x + w - 2) if w > 4 else (x + (w - 1) // 2,)
            made += [(column, y) for column in columns if not any((column, row) in taken for row in range(y))]
        return made


def grid(section: Section) -> list[list[tuple[int, int] | None]]:
    """For each cell, the kind and the number of the block it belongs to."""
    cells: list[list[tuple[int, int] | None]] = [[None] * section.width for _ in range(HEIGHT)]
    for number, (style, x, y, w, h) in enumerate(section.pieces()):
        for row in range(y, y + h):
            for column in range(x, x + w):
                cells[row][column] = (STYLES[style], number)
    return cells


def _array(name: str, of: str, numbers: Sequence[int]) -> list[str]:
    rows = [", ".join(map(str, numbers[i:i + 16])) for i in range(0, len(numbers), 16)]
    return [f"let {name}: [{of}; {len(numbers)}] = [", *(f"    {row}," for row in rows), "];"]


def source(windows: Sequence[int], lit: Sequence[int]) -> str:
    """`src/layout.rv`. `windows` has pairs of tiles of the city that differ in a light, and
    `lit` the tiles of the coast with a window."""
    lines = ["// Made by tools/tether_art: what the cells of the level do.", "",
             "// Cells from these numbers on hurt, end the level, stop the robot, and hold the hook."]
    lines += [f"let {name}: i16 = {KIND_STARTS[kind]};" for kind, name in KIND_NAMES.items()]
    lines += ["", "// Tiles of the city in pairs: a window, and the same with the light on or off."]
    lines += _array("WINDOWS", "i16", windows)
    lines += ["", "// The tiles of the coast with a window, in the order in which they are lit."]
    lines += _array("LIT_WINDOWS", "i16", lit)
    return "\n".join(lines) + "\n"
