"""Draws the icons of the Windows programs: a B of pixels for BitStudio, and a
rivet through two plates for the `rivet` command.

Needs `pip install pillow`. With a folder as argument, it also writes every size
there as a PNG, to look at.
"""

import pathlib
import sys

from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageOps

CRATES = pathlib.Path(__file__).resolve().parent.parent / "crates"
# What Windows asks for at its scale factors, from the title bar to Explorer.
SIZES = (16, 20, 24, 32, 40, 48, 64, 256)
# The pictures are described on a square of this side.
SIDE = 256
# Smaller than this, edges are put on whole pixels and fine detail is left out.
FINE = 32
OVERSAMPLE = 8

Colour = tuple[int, int, int]
Box = tuple[float, float, float, float]

BLUE, VIOLET = (78, 140, 255), (92, 40, 200)
YELLOW, PINK = (255, 222, 104), (255, 116, 128)
PALE_COPPER, COPPER = (255, 196, 110), (226, 84, 44)
SKY, INDIGO = (110, 178, 255), (62, 84, 214)
LILAC, PURPLE = (150, 124, 250), (84, 44, 186)

LETTER = ("####.", "##.##", "####.", "##.##", "####.")


class Canvas:
    """One size of an icon, drawn enlarged."""

    def __init__(self, size: int) -> None:
        self.size = size
        self.side = size * OVERSAMPLE
        self.image = Image.new("RGBA", (self.side, self.side))

    @property
    def fine(self) -> bool:
        return self.size >= FINE

    def place(self, value: float) -> int:
        """A position on the square of `SIDE`, on the enlarged picture."""
        pixels = value * self.size / SIDE
        return round(pixels) * OVERSAMPLE if self.size < 64 else round(pixels * OVERSAMPLE)

    def mask(self) -> Image.Image:
        return Image.new("L", (self.side, self.side))

    def rounded(self, box: Box, radius: float) -> Image.Image:
        """The mask of a rectangle with round corners."""
        shape = self.mask()
        left, top, right, bottom = map(self.place, box)
        ImageDraw.Draw(shape).rounded_rectangle(
            (left, top, right - 1, bottom - 1), radius * self.side / SIDE, fill=255
        )
        return shape

    def dome(self, box: Box) -> Image.Image:
        """The mask of the upper half of an ellipse that fills `box`."""
        shape = self.mask()
        left, top, right, bottom = map(self.place, box)
        ImageDraw.Draw(shape).pieslice(
            (left, top, right - 1, 2 * bottom - top - 1), 180, 360, fill=255
        )
        return shape

    def fill(self, shape: Image.Image, start: Colour, end: Colour) -> None:
        """Fills `shape` from its upper left corner to its lower right one."""
        box = shape.getbbox()
        if box is None:
            return
        middle = tuple((a + b) // 2 for a, b in zip(start, end))
        corners = Image.new("RGB", (2, 2))
        corners.putdata([start, middle, middle, end])
        extent = (box[2] - box[0], box[3] - box[1])
        # From the middle of one corner's pixel to the middle of the other's.
        blend = corners.resize(extent, Image.Resampling.BILINEAR, box=(0.5, 0.5, 1.5, 1.5))
        layer = Image.new("RGBA", self.image.size)
        layer.paste(blend, box[:2])
        layer.putalpha(shape)
        self.image.alpha_composite(layer)

    def shade(self, shape: Image.Image, onto: Image.Image, drop: float, strength: float) -> None:
        """The soft shadow of `shape` where it falls on `onto`."""
        blurred = ImageChops.offset(shape, 0, round(drop * self.side / SIDE)).filter(
            ImageFilter.GaussianBlur(drop * self.side / SIDE)
        )
        alpha = ImageChops.multiply(blurred, onto).point(lambda a: round(a * strength))
        layer = Image.new("RGBA", self.image.size, (24, 8, 72, 0))
        layer.putalpha(alpha)
        self.image.alpha_composite(layer)

    def edge_light(self, shape: Image.Image, strength: float) -> None:
        """A thin light along the upper edge, as on the icons of Windows 11."""
        below = ImageChops.offset(shape, 0, round(3 * self.side / SIDE))
        alpha = ImageChops.subtract(shape, below).point(lambda a: round(a * strength))
        layer = Image.new("RGBA", self.image.size, (255, 255, 255, 0))
        layer.putalpha(alpha)
        self.image.alpha_composite(layer)

    def finish(self) -> Image.Image:
        return self.image.resize((self.size, self.size), Image.Resampling.BOX)


def letter(canvas: Canvas) -> Image.Image:
    """The mask of the B, its pixels apart where there is room for that."""
    shape = canvas.mask()
    # Whole pixels for the cells and the corner, so that all rows are equally sharp.
    pixel = SIDE / canvas.size
    cell = canvas.size // 8 * pixel
    left = top = (canvas.size - canvas.size // 8 * len(LETTER)) // 2 * pixel
    # Below 48 the gaps would only blur the letter.
    apart = canvas.size >= 48
    gap = 3 if apart else 0
    for row, line in enumerate(LETTER):
        for column, mark in enumerate(line):
            if mark == "#":
                x, y = left + column * cell, top + row * cell
                corners = (x + gap / 2, y + gap / 2, x + cell - gap / 2, y + cell - gap / 2)
                scaled = [at * canvas.side / SIDE for at in corners]
                scaled[2] -= 1
                scaled[3] -= 1
                radius = (6 if apart else 0) * canvas.side / SIDE
                ImageDraw.Draw(shape).rounded_rectangle(scaled, radius, fill=255)
    return shape


def bitstudio(size: int) -> Image.Image:
    canvas = Canvas(size)
    plate = canvas.rounded((8, 8, 248, 248), 52)
    canvas.fill(plate, BLUE, VIOLET)
    pixels = letter(canvas)
    if canvas.fine:
        canvas.edge_light(plate, 0.45)
        canvas.shade(pixels, plate, 8, 0.6)
    canvas.fill(pixels, YELLOW, PINK)
    return canvas.finish()


def rivet(size: int) -> Image.Image:
    canvas = Canvas(size)
    upper = canvas.rounded((0, 80, 224, 128), 14)
    lower = canvas.rounded((32, 128, 256, 176), 14)
    head = canvas.dome((64, 16, 192, 80))
    shank = canvas.rounded((96, 72, 160, 184), 0)
    tail = ImageOps.flip(canvas.dome((64, 32, 192, 80)))
    canvas.fill(lower, LILAC, PURPLE)
    if canvas.fine:
        canvas.shade(upper, lower, 7, 0.55)
    canvas.fill(upper, SKY, INDIGO)
    if canvas.fine:
        canvas.edge_light(upper, 0.5)
        canvas.shade(head, upper, 8, 0.55)
    canvas.fill(tail, PALE_COPPER, COPPER)
    canvas.fill(shank, (250, 158, 84), (232, 104, 56))
    if canvas.fine:
        canvas.shade(head, shank, 8, 0.4)
    canvas.fill(head, PALE_COPPER, COPPER)
    if canvas.fine:
        canvas.edge_light(head, 0.6)
    return canvas.finish()


def save(path: pathlib.Path, pictures: list[Image.Image]) -> None:
    """One `.ico` with every picture as drawn, none scaled by Pillow."""
    path.parent.mkdir(parents=True, exist_ok=True)
    *smaller, largest = pictures
    largest.save(path, sizes=[p.size for p in pictures], append_images=smaller)


def main() -> None:
    preview = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else None
    for draw, crate in ((bitstudio, "bitstudio"), (rivet, "rivet-cli")):
        pictures = [draw(size) for size in SIZES]
        save(CRATES / crate / "icon.ico", pictures)
        if preview:
            preview.mkdir(parents=True, exist_ok=True)
            for picture in pictures:
                picture.save(preview / f"{draw.__name__}-{picture.width}.png")


if __name__ == "__main__":
    main()
