"""Draws the pictures of `examples/chess`: the pieces, rendered from solid models
as the camera of the game sees them, the cursor and the wall behind the board.

Needs `pip install pillow numpy`.
"""

import math
import pathlib

import numpy as np
from PIL import Image

GFX = pathlib.Path(__file__).resolve().parent.parent / "examples/chess/gfx"
WIDTH = 16
# A file for each height of the pictures. For each row in it: the pixels a square
# is wide where the pieces stand, and the row on which the middle of a foot is.
SHEETS = {32: ((23.5, 27),), 24: ((18.5, 19), (15, 19)), 16: ((12, 13),)}
# The tilt of the camera, as `TILT` in the game: 256 is a full turn.
TILT = 26 / 256 * math.tau
SAMPLES = 6
# From the upper left, before the piece.
LIGHT = np.array((-0.52, 0.66, -0.54))

# Outlines as (radius, height) in squares, from the foot up.
STAND = [(0, 0), (.32, 0), (.32, .07), (.26, .11), (.24, .16)]
PROFILES = {
    "pawn": STAND + [(.12, .24), (.09, .38), (.17, .42), (.10, .45), (.16, .52),
                     (.175, .59), (.15, .67), (.08, .72), (0, .73)],
    "rook": STAND + [(.18, .24), (.16, .52), (.24, .58), (.24, .82), (0, .82)],
    "bishop": STAND + [(.13, .26), (.10, .58), (.19, .62), (.11, .66), (.17, .75),
                       (.16, .84), (.08, .95), (.05, .98), (.06, 1.02), (0, 1.06)],
    "queen": STAND + [(.16, .26), (.11, .70), (.21, .76), (.13, .80), (.23, 1.03),
                      (.17, 1.00), (.08, 1.06), (.08, 1.12), (0, 1.15)],
    "king": STAND + [(.17, .26), (.12, .72), (.22, .78), (.14, .82), (.20, .98),
                     (.15, 1.02), (0, 1.03)],
    "knight": STAND + [(.20, .22), (.16, .27), (0, .27)],
}
# The knight's head from the side, looking to the right.
HEAD = [(-.17, .22), (.17, .22), (.13, .42), (.10, .52), (.27, .52), (.31, .62),
        (.20, .74), (.10, .90), (.04, 1.0), (-.02, .90), (-.13, .80), (-.21, .60),
        (-.20, .40)]
# Quarters of a half turn: towards the camera, then more and more away.
KNIGHT_VIEWS = 5

WHITE = [(48, 28, 28), (96, 62, 48), (140, 100, 74), (182, 142, 106), (216, 180, 140),
         (240, 214, 176), (255, 238, 208), (255, 255, 244)]
BLACK = [(8, 8, 20), (22, 22, 46), (38, 38, 72), (58, 58, 104), (84, 86, 140),
         (118, 124, 180), (166, 174, 220), (224, 232, 255)]
SETS = {"white": WHITE, "black": BLACK}


def polygon(points: list, px: np.ndarray, py: np.ndarray) -> np.ndarray:
    """The distance to a polygon, negative inside."""
    best = np.full(px.shape, 1e9)
    inside = np.zeros(px.shape, bool)
    for (ax, ay), (bx, by) in zip(points, points[1:] + points[:1]):
        ex, ey = bx - ax, by - ay
        wx, wy = px - ax, py - ay
        t = np.clip((wx * ex + wy * ey) / (ex * ex + ey * ey + 1e-12), 0, 1)
        best = np.minimum(best, np.hypot(wx - ex * t, wy - ey * t))
        crosses = (ay > py) != (by > py)
        with np.errstate(divide="ignore", invalid="ignore"):
            inside ^= crosses & (px < (bx - ax) * (py - ay) / (by - ay) + ax)
    return np.where(inside, -best, best)


def box(p: np.ndarray, middle: tuple, half: tuple) -> np.ndarray:
    q = np.abs(p - np.array(middle)) - np.array(half)
    return np.linalg.norm(np.maximum(q, 0), axis=-1) + np.minimum(q.max(axis=-1), 0)


def distance(piece: str, p: np.ndarray) -> np.ndarray:
    """How far each point is from the piece. It looks along +x."""
    x, y, z = p[..., 0], p[..., 1], p[..., 2]
    solid = polygon(PROFILES[piece], np.hypot(x, z), y)
    if piece == "king":
        solid = np.minimum(solid, box(p, (0, 1.16, 0), (.045, .15, .045)))
        solid = np.minimum(solid, box(p, (0, 1.19, 0), (.13, .04, .045)))
        return np.minimum(solid, box(p, (0, 1.19, 0), (.045, .04, .13)))
    if piece == "rook":
        # Two slots from front to back leave three teeth, as on every diagram.
        slots = np.abs(np.abs(x) - .10) - .035
        solid = np.maximum(solid, -np.maximum(slots, .66 - y))
    if piece == "bishop":
        cut = np.abs((y - .86) - (x - .06) * 1.1) / 1.5 - .018
        solid = np.maximum(solid, -np.maximum(cut, -x - .02))
    if piece == "knight":
        flat = polygon(HEAD, x, y)
        # Thick at the neck, thin at the ears.
        thick = np.abs(z) - np.clip(.15 - (y - .4) * .13, .05, .15)
        outside = np.hypot(np.maximum(flat, 0), np.maximum(thick, 0))
        head = outside + np.minimum(np.maximum(flat, thick), 0) - .02
        solid = np.minimum(solid, head)
    return solid


def render(piece: str, height: int, scale: float, foot: int, turn: float) -> tuple[np.ndarray, np.ndarray]:
    """The light (0 to 1) and the coverage of each pixel of a frame."""
    n = SAMPLES
    ys, xs = np.mgrid[0:height * n, 0:WIDTH * n]
    right = ((xs + .5) / n - WIDTH / 2) / scale
    up = (foot - (ys + .5) / n) / scale
    sin, cos = math.sin(TILT), math.cos(TILT)
    ahead = np.array((0, -sin, cos))
    above = np.array((0, cos, sin))
    start = right[..., None] * np.array((1, 0, 0)) + up[..., None] * above - 3 * ahead

    def turned(p: np.ndarray) -> np.ndarray:
        s, c = math.sin(turn), math.cos(turn)
        x, z = p[..., 0], p[..., 2]
        return np.stack((x * c - z * s, p[..., 1], x * s + z * c), -1)

    far = np.zeros(right.shape)
    for _ in range(70):
        far += .8 * np.minimum(distance(piece, turned(start + far[..., None] * ahead)), .5)
    at = start + far[..., None] * ahead
    hit = (np.abs(distance(piece, turned(at))) < .01) & (far < 6)
    normal = np.stack([
        distance(piece, turned(at + d)) - distance(piece, turned(at - d))
        for d in np.eye(3) * .01
    ], -1)
    normal /= np.linalg.norm(normal, axis=-1, keepdims=True) + 1e-9
    light = LIGHT / np.linalg.norm(LIGHT)
    lit = np.maximum(normal @ light, 0)
    half = light - ahead
    shine = np.maximum(normal @ (half / np.linalg.norm(half)), 0) ** 24
    # A little light from the right keeps the dark side round.
    back = np.maximum(normal @ np.array((.8, .1, -.3)), 0)
    level = np.where(hit, .14 + .62 * lit + .45 * shine + .16 * back, 0)

    def shrink(a: np.ndarray) -> np.ndarray:
        return a.reshape(height, n, WIDTH, n).mean((1, 3))

    coverage = shrink(hit.astype(float))
    return shrink(level) / np.maximum(coverage, 1e-9), coverage


def shaded(level: np.ndarray, coverage: np.ndarray, colours: list) -> Image.Image:
    height = len(level)
    solid = coverage >= .45
    picture = Image.new("RGBA", (WIDTH, height))
    for y, x in zip(*np.nonzero(solid)):
        shade = min(len(colours) - 1, max(1, round(level[y, x] * (len(colours) - 1))))
        # The edge on the side away from the light is drawn dark.
        right = x + 1 < WIDTH and not solid[y, x + 1]
        below = y + 1 < height and not solid[y + 1, x]
        if right or below:
            shade = max(0, shade - 3)
        picture.putpixel((int(x), int(y)), colours[shade] + (255,))
    return picture


def poses() -> list[tuple[str, float]]:
    """The pieces in the order of a sheet, and how far each is turned: the knight
    looks at the camera, then half way to the right, and so on until away."""
    # What does not look round from everywhere is seen a little from the side.
    round_ones = [(name, 0 if name in ("rook", "king") else math.radians(-25))
                  for name in ("pawn", "bishop", "rook", "queen", "king")]
    # A knight that looks along +x turns to the camera by a quarter.
    return round_ones + [("knight", (view - 2) * math.pi / 4) for view in range(KNIGHT_VIEWS)]


def draw_pieces(height: int, rows: tuple) -> None:
    columns = poses()
    sheets = {name: Image.new("RGBA", (WIDTH * len(columns), height * len(rows))) for name in SETS}
    for row, (scale, foot) in enumerate(rows):
        for column, (piece, turn) in enumerate(columns):
            level, coverage = render(piece, height, scale, foot, turn)
            for name, colours in SETS.items():
                picture = shaded(level, coverage, colours)
                sheets[name].paste(picture, (column * WIDTH, row * height))
    for name, sheet in sheets.items():
        sheet.save(GFX / f"{name}{height}.png")


def cursor() -> Image.Image:
    """A hand's width of arrow, pointing down, in two frames."""
    sheet = Image.new("RGBA", (32, 16))
    ramp = [(255, 255, 255), (255, 224, 64), (255, 160, 32), (200, 88, 16)]
    for number, width in enumerate((6, 4)):
        for y in range(13):
            half = width / 3 if y < 5 else width * (12.5 - y) / 7.5
            for x in range(16):
                off = (x + .5 - 8) / max(half, .1)
                if abs(off) > 1:
                    continue
                shade = ramp[min(3, int((off + 1) * 2))]
                edge = abs(x + .5 - 8) > half - 1
                sheet.putpixel((number * 16 + x, y), (72, 24, 24, 255) if edge else shade + (255,))
    return sheet


# The letters of the name, 5x7, as the bits of their rows.
LETTERS = {
    "C": (14, 17, 16, 16, 16, 17, 14), "H": (17, 17, 17, 31, 17, 17, 17),
    "E": (31, 16, 16, 30, 16, 16, 31), "S": (15, 16, 16, 14, 1, 1, 30),
    "3": (30, 1, 1, 14, 1, 1, 30), "D": (30, 17, 17, 17, 17, 17, 30),
}


def logo() -> Image.Image:
    """The name in blocks of 3x4 pixels, gold on top and as thick as the board."""
    name = "CHESS 3D"
    faces = [(255, 255, 208), (255, 232, 128), (255, 200, 64), (240, 152, 40), (208, 104, 24)]
    sheet = Image.new("RGBA", (160, 32))

    def blocks():
        for place, letter in enumerate(name):
            for row, bits in enumerate(LETTERS.get(letter, ())):
                for column in range(5):
                    if bits >> (4 - column) & 1:
                        yield 3 + place * 19 + column * 3, 1 + row * 3.5

    def paint(shift: int, colour) -> None:
        for x, y in blocks():
            for dy in range(4):
                for dx in range(3):
                    at = (x + dx + shift, int(y) + dy + shift)
                    sheet.putpixel(at, (colour or faces[min(4, at[1] * 5 // 27)]) + (255,))

    for shift in (4, 3, 2, 1):
        paint(shift, (72, 16, 24) if shift == 4 else (136, 48, 24))
    paint(0, None)
    return sheet


def wall() -> Image.Image:
    """Tiles of a gradient: eight steps from dark to darker, of 16 pixels each."""
    dither = ((0, 8, 2, 10), (12, 4, 14, 6), (3, 11, 1, 9), (15, 7, 13, 5))
    shades = ((0, 0, 32), (16, 16, 72), (32, 40, 112), (56, 72, 152))
    tiles = 16
    sheet = Image.new("RGBA", (tiles * 8, 8))
    for tile in range(tiles):
        for y in range(8):
            for x in range(8):
                depth = (tile * 8 + y) / (tiles * 8) * (len(shades) - 1)
                step = int(depth + dither[y % 4][x % 4] / 16)
                sheet.putpixel((tile * 8 + x, y), shades[min(step, 3)] + (255,))
    return sheet


def main() -> None:
    GFX.mkdir(parents=True, exist_ok=True)
    for height, rows in SHEETS.items():
        draw_pieces(height, rows)
    cursor().save(GFX / "cursor.png")
    logo().save(GFX / "logo.png")
    wall().save(GFX / "wall.png")


if __name__ == "__main__":
    main()
