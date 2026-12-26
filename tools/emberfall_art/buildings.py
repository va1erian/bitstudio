"""What the buildings on the map of the land are made of, painted: tiles, timber and
plaster. Light comes from the upper left."""

import numpy as np

from core import noise, tiled
from light import dithered

WOOD = {"0": "t0", "1": "t1", "2": "p1", "3": "p2", "4": "p3", "k": "ink"}
MIXED = {**WOOD, "a": "s1", "b": "s2", "c": "s3", "d": "s4", "R": "r1", "O": "r2", "Y": "r3", "x": "r0", "g": "g2"}
TILES = "r0 r1 r1 r2 r2 r3 r3"
TIMBER = "t0 t1 p1 p2 p3"
BLOCKS = "s1 s2 s3 s4"


def shingles(width, height, tone=0.0, seed=6):
    """Lapped tiles of clay: each is round, lit above and darkest at its edge."""
    rng = np.random.default_rng(seed)
    rows, columns = np.indices((height, width))
    row = rows // 6
    across = columns + row % 2 * 4
    age = rng.random((height // 6 + 1, width // 8 + 2))[row, across // 8] - 0.5
    inside = across % 8
    value = 0.62 + tone + age * 0.16 - rows / height * 0.16 - columns / width * 0.12
    value += np.choose(rows % 6, [-0.42, 0.02, 0.16, 0.10, 0.0, -0.12])
    value += np.choose(inside, [-0.16, 0.05, 0.09, 0.06, 0.03, 0.0, -0.08, -0.30])
    return dithered(value, TILES, 0.6)


def beam(width, height, tone=0.0):
    """Timber, lying or standing, lit on its upper and left edges."""
    rows, columns = np.indices((height, width))
    along = columns if width > height else rows
    across = rows / height if width > height else columns / width
    grain = noise(32, 2, 12)[across.astype(int), along % 32] * 0.16
    return dithered(0.78 - across * 0.62 + grain + tone, TIMBER)


def plaster(width, height):
    """Lime wash: shaded under the eaves, to the right and where it is worn."""
    rows, columns = np.indices((height, width))
    worn = tiled(noise(32, 4, 8), width, height)
    value = 0.98 - np.clip(9 - rows, 0, 9) * 0.075 - columns / width * 0.24 - np.clip(worn - 0.62, 0, 1) * 0.9
    return dithered(value, "s1 s2 s3 s4 s4", 0.8)
