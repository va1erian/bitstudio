"""Draws the pictures and maps of `examples/copper`: hills, clouds and water as
wide as a playfield, the sun and the moon, a sign with cut-out letters, a boat.

What is left transparent is where the game's gradients and bars show.

Needs `pip install pillow`.
"""

import math
import pathlib
import random

from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parent.parent / "examples/copper"
CELL = 8
# The row of the sea that is behind the words, and left empty for them.
WORDS_ROW = 8
# A playfield is this wide, and what scrolls has to meet itself there.
WIDE = 512

FAR, NEAR, GRASS, SAND = (72, 72, 144), (32, 36, 104), (72, 108, 144), (216, 180, 144)
CLOUD, CLOUD_SHADE, CLOUD_EDGE = (255, 240, 232), (216, 188, 212), (164, 140, 188)
GLINT, GLINT_DIM = (196, 220, 248), (124, 160, 212)

SUN, SUN_RIM = (255, 248, 204), (255, 212, 112)
MOON, CRATER = (236, 236, 252), (188, 192, 224)
PLATE, OUTLINE = (24, 20, 52), (255, 232, 200)
COPPER, COPPER_DARK = (255, 192, 112), (172, 92, 48)
GLOW, GLOW_DIM = (255, 240, 196), (252, 200, 132)

LETTERS = {
    "C": "01110 11011 11000 11000 11000 11011 01110",
    "O": "01110 11011 11011 11011 11011 11011 01110",
    "P": "11110 11011 11011 11110 11000 11000 11000",
    "E": "11111 11000 11000 11110 11000 11000 11111",
    "R": "11110 11011 11011 11110 11110 11011 11011",
    "A": "01110 11011 11011 11111 11011 11011 11011",
    "S": "01111 11000 11000 01110 00011 00011 11110",
    "T": "11111 01110 00100 00100 00100 00100 00100",
}


class Tiles:
    """A picture of 8x8 tiles, each there once, and the maps made of them."""

    def __init__(self, name: str) -> None:
        self.name = name
        self.found: dict[bytes, int] = {}

    def map(self, name: str, picture: Image.Image) -> None:
        columns, rows = picture.width // CELL, picture.height // CELL
        lines = [f"map {columns} {rows}", f"# tiles gfx/{self.name}.png"]
        for y in range(rows):
            cells = [self.cell(picture, x, y) for x in range(columns)]
            lines.append(" ".join(f"{cell:>3}" for cell in cells))
        (ROOT / f"maps/{name}.map").write_text("\n".join(lines) + "\n", "utf-8", newline="\n")

    def cell(self, picture: Image.Image, x: int, y: int) -> object:
        box = (x * CELL, y * CELL, (x + 1) * CELL, (y + 1) * CELL)
        tile = picture.crop(box)
        if tile.getbbox() is None:
            return "."
        return self.found.setdefault(tile.tobytes(), len(self.found))

    def save(self) -> None:
        rows = (len(self.found) + 15) // 16
        sheet = Image.new("RGBA", (16 * CELL, rows * CELL))
        for data, at in self.found.items():
            tile = Image.frombytes("RGBA", (CELL, CELL), data)
            sheet.paste(tile, (at % 16 * CELL, at // 16 * CELL))
        sheet.save(ROOT / f"gfx/{self.name}.png")


def blank(width: int, height: int) -> Image.Image:
    return Image.new("RGBA", (width, height))


def ridge(x: int, waves: list[tuple[int, float, float]]) -> float:
    """From 0 to about 1, the same again after `WIDE` pixels."""
    turn = x / WIDE * math.tau
    height = sum(size * math.sin(turn * times + start) for times, size, start in waves)
    return 0.5 + height / (2 * sum(size for _, size, _ in waves))


def hills() -> Image.Image:
    """Two rows of far hills, then three of near ones with the far behind them,
    so that the two can pass at speeds of their own."""
    picture = blank(WIDE, 40)
    draw = ImageDraw.Draw(picture)
    draw.rectangle((0, 16, WIDE, 39), FAR)
    for x in range(WIDE):
        far = 15 - round(14 * ridge(x, [(3, 3, 0.4), (7, 2, 1.9), (17, 0.7, 4)]))
        draw.line((x, far, x, 15), FAR)
        near = 36 - round(19 * ridge(x, [(2, 3, 2.6), (5, 2, 0.3), (23, 0.5, 1)]))
        draw.line((x, near, x, 39), NEAR)
        draw.line((x, near, x, near + (x * 7 % 3 == 0)), GRASS)
        picture.putpixel((x, 39), SAND)
    return picture


def clouds(rng: random.Random) -> Image.Image:
    picture = blank(WIDE, 32)
    draw = ImageDraw.Draw(picture)
    for middle, base, size in ((44, 28, 9), (152, 16, 6), (244, 30, 7), (330, 18, 8), (440, 27, 6)):
        puffs = [(middle + (i - 2) * size, size - abs(i - 2) * size // 4 - rng.randrange(2))
                 for i in range(5)]
        for down, colour in ((2, CLOUD_EDGE), (1, CLOUD_SHADE), (-1, CLOUD)):
            for x, radius in puffs:
                box = (x - radius, base - 2 * radius + down, x + radius, base + down)
                draw.ellipse(box, colour)
        # Flat below, as if on a sheet of glass.
        draw.rectangle((0 + middle - 4 * size, base - 2, middle + 4 * size, base + 3), (0, 0, 0, 0))
        draw.line((middle - 2 * size, base - 3, middle + 2 * size, base - 3), CLOUD_EDGE)
    return picture


def dashes(picture: Image.Image, rng: random.Random, chance: float, colours: tuple) -> None:
    """Glints on the water: the nearer, the longer, and all within a tile, so
    that few tiles make the whole sea."""
    draw = ImageDraw.Draw(picture)
    # None right below the words either.
    kinds = {row: [(rng.randrange(1, 4), rng.randrange(3 if row == WORDS_ROW + 1 else 0, CELL))
                   for _ in range(4)] for row in range(10)}
    for row in range(10):
        if row == WORDS_ROW:
            continue
        length = 2 + row // 3
        for column in range(picture.width // CELL):
            if rng.random() > chance:
                continue
            x, y = rng.choice(kinds[row])
            x, y = x + column * CELL, y + row * CELL
            draw.line((x, y, x + length - 1, y), colours[y % 2])


def disc(face: tuple, rim: tuple, craters: bool) -> Image.Image:
    picture = blank(40, 40)
    draw = ImageDraw.Draw(picture)
    draw.ellipse((3, 3, 36, 36), rim)
    draw.ellipse((5, 5, 34, 34), face)
    if craters:
        for x, y, radius in ((14, 13, 3), (25, 19, 4), (15, 26, 2), (24, 29, 2)):
            draw.ellipse((x - radius, y - radius, x + radius, y + radius), rim)
    return picture


def sign() -> Image.Image:
    """A plate with letters cut out of it."""
    picture = blank(208, 40)
    draw = ImageDraw.Draw(picture)
    draw.rounded_rectangle((0, 0, 207, 39), 6, COPPER_DARK)
    draw.rounded_rectangle((1, 1, 206, 37), 5, COPPER)
    draw.rounded_rectangle((2, 2, 205, 37), 5, PLATE)
    x = 7
    for letter in "COPPER COAST":
        if letter == " ":
            x += 9
            continue
        holes = [(column, row) for row, bits in enumerate(LETTERS[letter].split())
                 for column, bit in enumerate(bits) if bit == "1"]
        for edge, colour in ((1, OUTLINE), (0, (0, 0, 0, 0))):
            for column, row in holes:
                left, top = x + column * 3, 6 + row * 4
                draw.rectangle((left - edge, top - edge, left + 2 + edge, top + 3 + edge), colour)
        x += 17
    return picture


def boat() -> Image.Image:
    picture = blank(32, 32)
    draw = ImageDraw.Draw(picture)
    draw.line((15, 1, 15, 24), (116, 72, 44))
    draw.polygon([(17, 2), (28, 21), (17, 21)], (244, 240, 232))
    draw.polygon([(17, 2), (21, 9), (17, 21)], (204, 200, 220))
    draw.polygon([(13, 5), (13, 21), (4, 21)], (224, 76, 60))
    draw.polygon([(1, 24), (30, 24), (25, 30), (6, 30)], (140, 84, 48))
    draw.line((1, 24, 30, 24), (232, 180, 112))
    draw.line((5, 29, 26, 29), (92, 52, 40))
    return picture


def main() -> None:
    for folder in ("gfx", "maps"):
        (ROOT / folder).mkdir(parents=True, exist_ok=True)
    rng = random.Random(7)
    coast = Tiles("coast")
    coast.map("hills", hills())
    coast.map("clouds", clouds(rng))
    sea = blank(WIDE, 80)
    dashes(sea, rng, 0.3, (GLINT, GLINT_DIM))
    coast.map("sea", sea)
    coast.save()
    lights = Tiles("lights")
    lights.map("sun", disc(SUN, SUN_RIM, False))
    lights.map("moon", disc(MOON, CRATER, True))
    glitter = blank(40, 80)
    dashes(glitter, rng, 1, (GLOW, GLOW_DIM))
    lights.map("glitter", glitter)
    lights.map("sign", sign())
    lights.save()
    boat().save(ROOT / "gfx/boat.png")


if __name__ == "__main__":
    main()
