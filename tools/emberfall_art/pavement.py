"""The paving of the square of Emberfall, and of the street that leads through it to the castle.

It is laid from pieces of one cell, which repeat, and a round in its middle. How a piece looks
depends on the sides where the stones end, and on how worn it is. So each that there is is
rendered once, beside the others on one sheet: see `plaza.py`.

Imported by Blender's Python and by the other one.
"""

from plans import layout
from space import CELL

# The upper left cell of the plan, whose letters are
#     o  paving          p  the same with a lighter slab     x  a slab is missing, and grass grows there
#     v  the kerb is worn away, and sand lies on the stones  .  no paving
FIRST = (15, 7)
PLAN = layout(
    """
......oo......
......vo......
......oo......
ovoooooooooovo
oooooooooooooo
oooopooooopooo
vooooooooooxoo
ooooooooooooov
oopooooooooooo
ooooxoooopoooo
ooovooooooovoo
......oo......
......ov......
......oo......
......oo......
......vo......
......oo......
......oo......
......ov......
......oo......
......oo......
......vo......
......oo......
......oo......
......ov......
......oo......
......oo......
......vo......
......oo......
"""
)
# The round has its middle below that of the brazier: how far it reaches, in pixels, and where it is.
ROUND = (96, 56)
MIDDLE = (22 * CELL, 228)
# The name of the sheet, and how many pieces are in a row of it. Each has half a cell around it,
# so that its edges are lit right.
SHEET, ACROSS, SWATCH = "town_paving", 6, 2 * CELL


def paved(x, y):
    """Whether there is paving in a cell of the plan."""
    rows, columns = PLAN.shape
    return 0 <= y < rows and 0 <= x < columns and PLAN[y, x] != "."


def piece_at(x, y):
    """The sides on which the stones of a cell end, and its letter."""
    around = (("n", 0, -1), ("s", 0, 1), ("w", -1, 0), ("e", 1, 0))
    # In the south the street goes on through the gate.
    sides = "".join(side for side, dx, dy in around if not paved(x + dx, y + dy) and not (side == "s" and y + 1 == len(PLAN)))
    return sides, str(PLAN[y, x])


def pieces():
    """The different ones of `piece_at`."""
    rows, columns = PLAN.shape
    return sorted({piece_at(x, y) for y in range(rows) for x in range(columns) if paved(x, y)})


def size():
    """The size of the render of the sheet."""
    return ACROSS * SWATCH, -(-len(pieces()) // ACROSS) * SWATCH


def noted():
    """What is written down beside the render of the sheet: the pieces that it shows."""
    return "".join(f"{sides or '-'} {how}\n" for sides, how in pieces())


def note(renders):
    """Writes down what the render in the folder `renders` shows."""
    (renders / f"{SHEET}.txt").write_text(noted(), "utf-8")


def demand(renders):
    """Stops if the render is older than the plan: its pieces would have other places on the sheet."""
    known = renders / f"{SHEET}.txt"
    if not known.exists() or known.read_text("utf-8") != noted():
        raise SystemExit(f"The paving has changed since `{SHEET}` was rendered. Render it again: make.py {SHEET}")
