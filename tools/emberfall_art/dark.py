"""The dark around the light of the Emberblade: a circle in four sizes, which `veil.rv` lays over
everything, and what it has to know of each tile. For `veil.md.rv` it is a ring of sprites over black tiles."""

import itertools

import numpy as np

import inks
from core import GFX, blank, grid, ids

# Half the width of each circle in pixels, and how much of it is twilight.
RADII, TWILIGHT = (38, 48, 60, 72), 12
# The width of all circles in tiles: a tile of dark is around the largest.
ACROSS = 24
# How far, in pixels, the black tiles under a ring of sprites may be behind the light, and how
# many tiles wide a quarter of the largest ring is.
BEHIND, REACH = 8, 12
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


def seen(dark):
    """Which tiles of a quarter must not be black under a ring of sprites, wherever the light
    is that they are at most `BEHIND` from: the rest is far enough out to be nothing but dark."""
    half = len(dark) // 2
    ways = range(-BEHIND, BEHIND + 1)
    light = np.pad(~dark, BEHIND + 4)
    moved = [np.roll(light, way, axis) for axis in (0, 1) for way in ways]
    shown = np.any(moved, axis=0)[BEHIND + 4:, BEHIND + 4:][:2 * half, :2 * half]
    # The same in all quarters, and to the side as up and down, so that one list will do.
    shown = shown | shown[::-1]
    shown = (shown | shown[:, ::-1])[half:, half:]
    shown = shown.reshape(REACH, 8, REACH, 8).any((1, 3))
    return shown | shown.T


def halo(radius):
    """A quarter of the ring of dark that sprites draw over such tiles, and those tiles."""
    dark = circle(radius)
    half = len(dark) // 2
    tiles = seen(dark)
    # What the ring has to hide: all that is not black, wherever it is.
    whole = np.vstack([np.hstack([tiles[::-1, ::-1], tiles[::-1]]), np.hstack([tiles[:, ::-1], tiles])])
    wide = np.pad(whole.repeat(8, 0).repeat(8, 1), BEHIND)
    ways = range(-BEHIND, BEHIND + 1)
    hides = np.any([np.roll(wide, way, axis) for axis in (0, 1) for way in ways], axis=0)
    inside = hides[BEHIND:-BEHIND, BEHIND:-BEHIND]
    assert inside.sum() == hides.sum(), "the ring is too small"
    return (dark & inside)[half:, half:], tiles


def painted(shapes):
    """Pictures of one size, one below the other, in the colour of the dark."""
    ring = np.vstack(shapes)
    out = blank(ring.shape[1], ring.shape[0])
    out[ring] = ids("ink")[0]
    return out


def halos():
    """The quarters of all rings in bands of 32 rows and 64 columns, so that a console draws them
    in few pictures, and nothing that is empty. The first two rings are two bands high and wide.
    The large ones have a wider hole: their first two bands begin 32 pixels from the middle, and
    what the second has before that is a picture of its own."""
    rings = [halo(radius)[0] for radius in RADII]
    small, large = rings[:2], rings[2:]
    assert not any(ring[64:].any() or ring[:, 64:].any() for ring in small)
    assert not any(ring[:32, :32].any() or ring[64:, 64:].any() for ring in large)
    return {
        "halo": painted([ring[:64, :64] for ring in small]
                        + [part for ring in large for part in (ring[:64, 32:], ring[64:, :64])]),
        "halo_side": painted([ring[32:64, :32] for ring in large]),
    }


def halo_tables():
    """For each ring, how many tiles of each row are not black."""
    rings = [halo(radius)[1] for radius in RADII]
    wide = [int(row.sum()) for tiles in rings for row in tiles]
    rows = [int(tiles.any(1).sum()) for tiles in rings]
    return [
        "// Under a ring of sprites, how many tiles of each row to either side are not black, from the",
        f"// middle on. It is the same up and down, and {REACH} rows for each ring.",
        f"let HALO_WIDE: [u8; {len(wide)}] = [{', '.join(map(str, wide))}];",
        "// In how many of these rows that is any.",
        f"let HALO_HIGH: [i16; {len(rows)}] = [{', '.join(map(str, rows))}];",
    ]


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
        *halo_tables(),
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
