"""The map of the coast, from which one goes to a level. It is painted here and not
rendered, as its houses are a few pixels wide. The sky is left to the game's gradient."""

import numpy as np
from PIL import Image, ImageDraw

TILE = 8
# The picture in tiles. A Super Nintendo shows its middle 32 columns.
WIDE, HIGH = 40, 28
# It is painted this many times as large.
SAMPLES = 4
# The row of pixels where the sea begins.
SHORE = 168

FAR, HILL, NEAR = (98, 52, 112), (66, 36, 92), (40, 26, 68)
WALL, ROOF, STONE = (34, 26, 60), (62, 44, 92), (52, 38, 80)
SEA, FOAM, GLOW = (30, 34, 78), (62, 60, 118), (214, 104, 92)
LIGHT, STEEL = (255, 206, 112), (150, 96, 40)

# The houses of Dusk City: left edge, width and height, in pixels, from the back to the front.
HOUSES = (
    (132, 14, 52), (150, 12, 60), (166, 16, 46), (186, 14, 58), (204, 12, 50), (220, 16, 40),
    (124, 16, 34), (142, 14, 40), (158, 14, 32), (174, 16, 42), (194, 14, 36), (210, 14, 28), (226, 12, 24),
)


class Painting:
    def __init__(self):
        size = (WIDE * TILE * SAMPLES, HIGH * TILE * SAMPLES)
        self.picture = Image.new("RGBA", size)
        self.pen = ImageDraw.Draw(self.picture)

    def shape(self, points, color):
        self.pen.polygon([(x * SAMPLES, y * SAMPLES) for x, y in points], fill=(*color, 255))

    def box(self, x, y, width, height, color):
        self.shape(((x, y), (x + width, y), (x + width, y + height), (x, y + height)), color)

    def line(self, start, end, color, thick=1.0):
        points = [(x * SAMPLES, y * SAMPLES) for x, y in (start, end)]
        self.pen.line(points, fill=(*color, 255), width=round(thick * SAMPLES))

    def pixels(self) -> np.ndarray:
        small = self.picture.resize((WIDE * TILE, HIGH * TILE), Image.Resampling.BOX)
        return np.asarray(small)


def _ridge(base, waves):
    """The outline of a range of hills, closed at the shore."""
    xs = range(0, WIDE * TILE + 1, 4)
    tops = [(x, base - sum(high * np.sin(x / long + at) for high, long, at in waves)) for x in xs]
    return [(0, SHORE + 4), *tops, (WIDE * TILE, SHORE + 4)]


def _hills(paint):
    paint.shape(_ridge(112, ((9, 31, 0.4), (5, 13, 2.0))), FAR)
    paint.shape(_ridge(130, ((8, 37, 3.0), (3, 11, 1.0))), HILL)
    paint.shape(_ridge(150, ((5, 43, 1.2), (2, 9, 0.0))), NEAR)


def _harbour(paint):
    """World 2: cranes at the water, and a ship on its side."""
    paint.box(52, 156, 56, 14, STONE)
    for x, way in ((60, -1), (84, 1)):
        paint.box(x, 126, 3, 32, STEEL)
        paint.line((x - 14 * way, 130), (x + 20 * way, 124), STEEL, 2)
        paint.line((x + 1, 120), (x + 20 * way, 124), STEEL, 1)
        paint.line((x + 18 * way, 124), (x + 18 * way, 142), FOAM, 0.8)
    paint.shape(((40, 168), (44, 158), (66, 162), (64, 171)), ROOF)


def _mine(paint):
    """World 3: a tower over a shaft, on the hill behind the harbour."""
    for end in (106, 126):
        paint.line((116, 116), (end, 146), STEEL, 2)
    paint.pen.ellipse([v * SAMPLES for v in (111, 109, 121, 119)], outline=(*FOAM, 255), width=SAMPLES * 2)
    paint.box(104, 144, 24, 8, WALL)


def _mills(paint):
    """World 4: on the cliffs to the right."""
    paint.shape(((236, 172), (246, 138), (268, 126), (296, 122), (320, 128), (320, 172)), STONE)
    for x, y, turn in ((262, 112, 0.3), (284, 106, 0.9), (306, 114, 0.1)):
        paint.shape(((x - 4, y + 20), (x - 2, y), (x + 2, y), (x + 4, y + 20)), ROOF)
        for blade in range(4):
            angle = turn + blade * np.pi / 2
            paint.line((x, y), (x + 11 * np.cos(angle), y + 11 * np.sin(angle)), FOAM, 1.6)


def _tower(paint):
    """World 5: over everything."""
    paint.shape(((198, 150), (201, 70), (213, 70), (216, 150)), WALL)
    paint.shape(((201, 70), (207, 48), (213, 70)), ROOF)
    paint.box(199, 84, 16, 3, STEEL)
    paint.box(198, 104, 18, 3, STEEL)
    paint.box(205, 74, 4, 5, LIGHT)


def _city(paint):
    for number, (x, width, high) in enumerate(HOUSES):
        wall = WALL if number % 2 else tuple(part + 10 for part in WALL)
        paint.box(x, SHORE - 6 - high, width, high + 8, wall)
        paint.box(x - 1, SHORE - 6 - high, width + 2, 2, ROOF)
        if number % 3 == 0:
            paint.line((x + width / 2, SHORE - 6 - high), (x + width / 2, SHORE - 14 - high), ROOF, 1)
    paint.box(112, SHORE - 3, 134, 6, STONE)


def _sea(paint):
    paint.box(0, SHORE, WIDE * TILE, HIGH * TILE - SHORE, SEA)
    chance = np.random.default_rng(7)
    for _ in range(46):
        x, y = chance.integers(0, WIDE * TILE - 20), chance.integers(SHORE + 3, SHORE + 12)
        paint.box(x, y, chance.integers(5, 18), 1, GLOW if chance.random() < 0.3 else FOAM)


def _windows() -> list[tuple[int, int]]:
    """The windows of the houses that nothing stands before, in pixels."""
    seen = []
    for number, (x, width, high) in enumerate(HOUSES):
        before = HOUSES[number + 1:]
        for left in range(x + 2, x + width - 3, 4):
            for top in range(SHORE - high, SHORE - 8, 6):
                hidden = any(a - 3 < left < a + w + 1 and top > SHORE - 10 - h for a, w, h in before)
                if not hidden:
                    seen.append((left, top))
    return seen


def paint() -> tuple[np.ndarray, np.ndarray, list[tuple[int, int]]]:
    """The coast by dark, the same with a light in every window, and the windows."""
    pictures = []
    windows = _windows()
    for lit in (False, True):
        paint = Painting()
        for part in (_hills, _tower, _mine, _harbour, _mills, _sea, _city):
            part(paint)
        for x, y in windows:
            paint.box(x, y, 2, 3, LIGHT if lit else ROOF)
        pictures.append(paint.pixels())
    return pictures[0], pictures[1], windows
