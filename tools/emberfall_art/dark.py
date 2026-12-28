"""The dark around the light of the Emberblade: a circle in four sizes, which `veil.rv` lays over
everything, and what it has to know of each tile."""

import itertools

import numpy as np

import inks
from core import GFX, blank, grid, ids

# Half the width of each circle in pixels, and how much of it is twilight.
RADII, TWILIGHT = (38, 48, 60, 72), 12
# The width of all circles in tiles: a tile of dark is around the largest.
ACROSS = 24
# In how many frames a step is drawn: as many as the leader takes for a tile.
FRAMES = 4


def circle(radius):
    """The pixels of the dark around a light, the same in all four quarters."""
    half = ACROSS * 4
    y, x = np.indices((half, half)) + 0.5
    pattern = np.tile(inks.DITHER, (half // 4, half // 4))
    quarter = np.hypot(x, y) + pattern * TWILIGHT > radius - TWILIGHT / 2
    lower = np.hstack([quarter[:, ::-1], quarter])
    return np.vstack([lower[::-1], lower])


def tiles(dark, known):
    """For each tile of a circle a number for what it shows. New ones are added to those `known`."""
    shown = dark.reshape(ACROSS, 8, ACROSS, 8).swapaxes(1, 2).reshape(ACROSS ** 2, 64)
    return np.array([known.setdefault(tile.tobytes(), len(known)) for tile in shown]).reshape(ACROSS, ACROSS)


def circles():
    """The picture of all tiles that there are in the circles. The first is nothing but light."""
    known = {bytes(64): 0}
    write_tables([tiles(circle(radius), known) for radius in RADII])
    dark = np.vstack([np.frombuffer(tile, bool).reshape(8, 8) for tile in known])
    # Rows of sixteen, and more than 256 tiles: up to there `rivet-assets` keeps a picture as it is,
    # and mirrored tiles would not be shared.
    rows = max(17, -(-len(known) // 16))
    dark = np.vstack([dark, np.zeros((rows * 128 - len(dark), 8), bool)]).reshape(rows, 16, 8, 8).swapaxes(1, 2).reshape(rows * 8, 128)
    out = blank(dark.shape[1], dark.shape[0])
    out[dark] = ids("ink")[0]
    return out


def spans(shown, axis):
    """For each row, the tiles from the middle on that look different after a step to either
    side of an axis: the first, and the one after the last. A circle is the same on the left."""
    changes = (np.roll(shown, 1, axis) != shown) | (np.roll(shown, -1, axis) != shown)
    changes |= changes[:, ::-1]
    edges = [np.flatnonzero(row[ACROSS // 2:]) for row in changes]
    return [(int(edge[0]), int(edge[-1]) + 1) if len(edge) else (0, 0) for edge in edges]


def shares(rows):
    """After which rows each of the four frames of a step ends, so that the fullest has as few
    tiles as can be."""
    wide = [end - first for first, end in rows]
    cuts = itertools.combinations_with_replacement(range(ACROSS + 1), FRAMES - 1)
    fullest = lambda ends: max(sum(wide[a:b]) for a, b in itertools.pairwise((0, *ends, ACROSS)))
    return (*min(cuts, key=fullest), ACROSS)


def write_tables(found):
    """`src/dusk.rv`: where there is light, and what a step changes."""
    steps = [spans(shown, axis) for shown in found for axis in (1, 0)]
    changed = [span for rows in steps for span in rows]
    ends = [end for rows in steps for end in shares(rows)]
    text = "\n".join([
        "// Written by tools/emberfall_art/dark.py: the circles of light, for `veil.rv`.",
        "",
        "// Which tile of the picture each circle has where. 0 is nothing but light.",
        f"let DUSK_TILES: [u8; {len(found) * ACROSS ** 2}] = [",
        *("    " + ", ".join(str(tile) for tile in row) + "," for shown in found for row in shown),
        "];",
        "// In each row, the tiles that change when the light goes on by one tile: the first from the",
        "// middle on, and the one after the last. It is the same on the left of the middle. For each",
        "// circle there are the rows for a step to the side, and then those for one up or down.",
        f"let DUSK_FIRST: [u8; {len(changed)}] = [{', '.join(str(first) for first, _ in changed)}];",
        f"let DUSK_END: [u8; {len(changed)}] = [{', '.join(str(end) for _, end in changed)}];",
        "// For each of these steps, the row after the last one that each of its frames draws.",
        f"let DUSK_SHARES: [u8; {len(ends)}] = [{', '.join(map(str, ends))}];",
    ])
    (GFX.parent / "src" / "dusk.rv").write_text(text + "\n", newline="\n")


# One eye of the Lender: as it opens, and open. It is the only thing about her that glows.
EYE = [
    "................\n................\n................\n..kkkkkkkkkkk...\n.kkwoogggooowkk.\n..kkkkkkkkkkkk..\n................\n................\n" + "................\n" * 7 + "................",
    "................\n...kkkkkkkk.....\n..kwwoggggowkk..\n.kwwogyyyygowwk.\n.kwwogykkygowwk.\n.kkwoogyygoowkk.\n..kkkwoooowkkk..\n....kkkkkkkk....\n" + "................\n" * 7 + "................",
]
EYE_KEY = {"k": "ink", "w": "white", "o": "tan", "g": "gold", "y": "gold"}


def eye():
    """The eye that she opens at the top of the tower."""
    return np.hstack([grid(rows, EYE_KEY) for rows in EYE])
