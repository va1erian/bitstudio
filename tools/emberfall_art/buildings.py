"""Houses, at the scale of the people who live in them.

Somebody is 24 pixels wide and 32 high, so a door is 40 high, a wall 48 and a
house 96. Light comes from the upper left: the left side of a roof, a post or a
chimney is lit, eaves throw a shadow, and walls grow darker to the right.
"""

import numpy as np

from core import INDEX, blank, grid, noise, paste, tiled
from light import dithered

WOOD = {"0": "t0", "1": "t1", "2": "p1", "3": "p2", "4": "p3", "k": "ink"}
MIXED = {**WOOD, "a": "s1", "b": "s2", "c": "s3", "d": "s4", "R": "r1", "O": "r2", "Y": "r3", "x": "r0", "g": "g2"}
TILES = "r0 r1 r1 r2 r2 r3 r3"
TIMBER = "t0 t1 p1 p2 p3"
BLOCKS = "s1 s2 s3 s4"
WALL, ROOF = 48, 54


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


def roof(width):
    """A hipped roof: its left end faces the light, its right end does not."""
    out = shingles(width, ROOF - 6)
    out = np.vstack([out, blank(width, 6)])
    rows, columns = np.indices(out.shape)
    slope = (ROOF - 6 - rows) * 0.36
    left, right = columns < 4 + rows * 0.42, columns >= width - 4 - rows * 0.42
    for side, tone in ((left, 0.16), (right, -0.30)):
        out[side] = shingles(width, ROOF, tone, 9)[side]
    # The rafters under the hips, and what is outside the slope.
    for edge, names in ((np.abs(columns - 3 - rows * 0.42) < 1.3, "p2 p3"), (np.abs(columns - width + 4 + rows * 0.42) < 1.3, "t1 p1")):
        out[edge] = dithered(np.where(rows % 6 < 3, 0.8, 0.2), names)[edge]
    outside = (columns < slope) | (columns >= width - slope)
    out[outside] = 0
    # The ridge catches the light, and the eaves end in a board.
    inner = slice(17, width - 17)
    out[0:3, inner] = np.array([[INDEX["r2"]], [INDEX["r3"]], [INDEX["r1"]]])
    out[1, inner][::9] = INDEX["r1"]
    out[ROOF - 6 :] = 0
    out[ROOF - 6 : ROOF - 2] = beam(width, 4)
    out[ROOF - 2] = INDEX["t0"]
    return out


def masonry(width, height, seed=3, tone=0.0):
    """Courses of uneven stones."""
    rng = np.random.default_rng(seed)
    out = blank(width, height, "s1")
    for row, y in enumerate(range(0, height, 5)):
        x = -int(rng.integers(0, 5)) if row % 2 else 0
        while x < width:
            long = int(rng.integers(6, 11))
            down, along = np.indices((4, long - 1))
            value = 0.80 - down * 0.15 - along / long * 0.3 + rng.random() * 0.2 - 0.1 + tone
            paste(out, dithered(value, BLOCKS), x, y)
            x += long
    return out


def plaster(width, height):
    """Lime wash: shaded under the eaves, to the right and where it is worn."""
    rows, columns = np.indices((height, width))
    worn = tiled(noise(32, 4, 8), width, height)
    value = 0.98 - np.clip(9 - rows, 0, 9) * 0.075 - columns / width * 0.24 - np.clip(worn - 0.62, 0, 1) * 0.9
    return dithered(value, "s1 s2 s3 s4 s4", 0.8)


def wall(width):
    """Plaster between timbers, on a foot of stones."""
    out = plaster(width, WALL)
    for x in (0, width - 6):
        paste(out, beam(6, WALL, 0.05 if x == 0 else -0.16), x, 0)
    for x in (width // 2 - 20, width // 2 + 15):
        paste(out, beam(5, WALL, -0.04), x, 0)
    paste(out, beam(width, 5, -0.1), 0, 24)
    paste(out, masonry(width, 10), 0, WALL - 10)
    out[WALL - 11] = INDEX["t0"]
    out[0:3] = INDEX["t0"]
    out[3, ::2] = INDEX["t0"]
    return out


SHUTTER = grid(["333333", "322221", "300001", "322221", "300001", "322221", "300001", "322221", "300001", "322221", "300001", "322221", "300001", "322221", "300001", "322221", "300001", "322221", "322221", "000000"], WOOD)


def window():
    """Lit from within, between two shutters, with flowers below."""
    out = blank(32, 27)
    paste(out, beam(20, 20, 0.12), 6, 0)
    rows, columns = np.indices((14, 14))
    glow = 1.1 - np.hypot(columns - 5, rows - 8) / 13
    paste(out, dithered(glow, "r1 r2 r3 p3", 1.0), 9, 3)
    out[3:17, 15:17] = INDEX["t0"]
    out[9:11, 9:23] = INDEX["t0"]
    out[3, 9:23] = out[3:17, 9] = INDEX["t0"]
    paste(out, SHUTTER, 0, 0)
    paste(out, SHUTTER, 26, 0)
    paste(out, FLOWER_BOX, 3, 16)
    return out


FLOWER_BOX = grid(
    [
        "...Y...g...O....g...Y.....",
        "..YOY.gg..OYO..gg..YOY.g..",
        "g.gYg.ORO.gOg.YgOg.gYggOg.",
        "ggOggORYRgggggOYOgggggOYOg",
        ".gggggORggggRggOgggRgggOg.",
        "33333333333333333333333332",
        "22222222222222222222222210",
        "21111111111111111111111110",
        "11111111111111111111111100",
        ".000000000000000000000000.",
    ],
    MIXED,
)


def door():
    """A round arch of stones with a door of planks: 28 wide and 42 high."""
    width, height = 28, 42
    rows, columns = np.indices((height, width)) + 0.5
    far = np.where(rows < 14, np.hypot(columns - 14, rows - 14), np.abs(columns - 14))
    out = blank(width, height)
    arch = far < 14
    angle = np.where(rows < 14, np.arctan2(14 - rows, columns - 14) * 6.4, rows / 5)
    joint = np.abs(angle % 1 - 0.5) > 0.38
    stones = dithered(0.86 - columns / width * 0.45 - rows / height * 0.12 - joint * 0.4, BLOCKS)
    out[arch] = stones[arch]
    inside = far < 9.5
    planks = 0.66 - (columns - 5) / 18 * 0.34 - ((columns - 5).astype(int) % 5 == 4) * 0.36 - (rows < 12) * 0.12
    out[inside] = dithered(planks, "t0 t1 p1 p2")[inside]
    # The door lies deep in its arch.
    deep = inside & ((far > 8.4) & ((columns < 14) | (rows < 14)))
    out[deep] = INDEX["ink"]
    for y in (15, 31):
        out[y, 6:21] = INDEX["s2"]
        out[y + 1, 6:21] = INDEX["ink"]
    paste(out, grid([".dc.", "d..b", "c..a", ".ba."], MIXED), 17, 22)
    paste(out, dithered(np.tile([[0.95], [0.9], [0.4]], (1, width)), BLOCKS), 0, height - 3)
    return out


def chimney():
    """Stones with a cap, lit on the left."""
    out = blank(18, 28)
    paste(out, masonry(14, 23, 5, 0.1), 2, 5)
    out[5:, 11:16] = masonry(14, 23, 5, -0.35)[:, 9:14]
    paste(out, dithered(np.linspace(1, 0.3, 18)[None].repeat(5, 0) - np.arange(5)[:, None] * 0.12, BLOCKS), 0, 0)
    out[5, 2:16] = INDEX["s1"]
    out[0, 4:14] = INDEX["ink"]
    return out


SIGNS = {
    "inn": ["....................", ".dd.................", ".dddd....cccccccc...", ".dddd.OOOOOOOOOOOR..", ".OOOOOOOOOOOOOOOOR..", ".3333333333333331...", ".31............31..."],
    "shop": [".......2222.........", "........cc..........", ".......dccb.........", "......dYOORb........", ".....dYOOORRb.......", ".....dOOOORRb.......", "......bRRRRb........"],
    "bow": ["......3332..........", ".....3...22......dd.", "....3......2....ddd.", "...dcccccccccccccd..", "....3......2....ddd.", ".....3...22......dd.", "......3332.........."],
}


def signboard(name):
    """A board on two chains, 26 wide."""
    out = blank(28, 17)
    out[0:3, 5] = out[0:3, 22] = INDEX["s3"]
    paste(out, beam(28, 14, 0.15), 0, 3)
    out[5:15, 2:26] = INDEX["t0"]
    paste(out, grid(SIGNS[name], MIXED), 4, 6)
    return out


def dormer():
    """A small gable in the roof with a window of its own."""
    out = blank(30, 28)
    rows, columns = np.indices(out.shape)
    front = (np.abs(columns - 14.5) < 11) & (rows > 11) | (rows > 1 + np.abs(columns - 14.5) * 0.9) & (rows < 13)
    out[front] = plaster(30, 28)[front]
    for thick, colors in ((3.2, "t0 t1"), (2.2, "p1 p3")):
        rake = np.abs(rows - 1 - np.abs(columns - 14.5) * 0.9) < thick
        rake &= rows < 15
        out[rake] = dithered(np.where(columns < 15, 0.9, 0.2), colors)[rake]
    out[12:, 3:5] = INDEX["t1"]
    out[12:, 25:27] = INDEX["t0"]
    paste(out, beam(12, 13, 0.05), 9, 13)
    paste(out, dithered(1.05 - np.indices((9, 8)).sum(0) / 16, "r1 r2 r3 p3", 1.0), 11, 15)
    out[15:24, 14:16] = INDEX["t0"]
    return out


def cast(out, thing, x, y):
    """The shadow of a thing on a roof."""
    there = blank(out.shape[1], out.shape[0])
    paste(there, thing, x, y)
    before = out.copy()
    for light, dark in (("r3", "r2"), ("r2", "r1"), ("r1", "r0")):
        out[(there > 0) & (before == INDEX[light])] = INDEX[dark]


def house(sign=None, loft=False):
    """A house of seven by six cells with its door in the middle."""
    width = 112
    out = blank(width, 96)
    paste(out, wall(width - 10), 5, 96 - WALL)
    for x in (9, 71):
        paste(out, window(), x, 55)
    paste(out, door(), 42, 54)
    paste(out, roof(width), 0, 0)
    for thing, x, y in ((chimney(), 78, 0), (dormer(), 28, 12))[: 1 + loft]:
        cast(out, thing, x + 4, y + 3)
        paste(out, thing, x, y)
    if sign:
        paste(out, signboard(sign), 42, 44)
    return out
