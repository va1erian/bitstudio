"""Draws the pictures of `examples/shapes`: a lit ball in eight sizes and three
colours, and the sky behind.

Needs `pip install pillow`.
"""

import pathlib

from PIL import Image

GFX = pathlib.Path(__file__).resolve().parent.parent / "examples/shapes/gfx"
CELL = 16
# Diameters, nearest first. A frame is one hardware sprite on every console.
SIZES = (16, 15, 13, 12, 10, 9, 7, 6)
# The hue in full light; its ramp runs from nearly black to nearly white.
COLOURS = {"blue": (70, 150, 255), "gold": (255, 160, 30), "green": (60, 220, 90)}
SHADES = 15
# The light comes from the upper left, out of the screen.
LIGHT = (-0.48, -0.58, 0.66)


def ramp(hue: tuple[int, int, int]) -> list[tuple[int, int, int]]:
    """Dark to `hue` over the first eleven shades, then to white."""
    colours = []
    for shade in range(SHADES):
        if shade <= 10:
            part = 0.16 + 0.84 * shade / 10
            colours.append(tuple(round(c * part) for c in hue))
        else:
            part = (shade - 10) / 4
            colours.append(tuple(round(c + (255 - c) * part) for c in hue))
    return colours


def ball(diameter: int, far: float, colours: list) -> Image.Image:
    """A ball in the middle of a cell; `far` from 0 to 1 dims it."""
    picture = Image.new("RGBA", (CELL, CELL))
    radius = diameter / 2
    corner = (CELL - diameter) // 2
    for y in range(diameter):
        for x in range(diameter):
            dx, dy = (x + 0.5 - radius) / radius, (y + 0.5 - radius) / radius
            flat = dx * dx + dy * dy
            if flat > 1:
                continue
            dz = (1 - flat) ** 0.5
            light = max(0.0, dx * LIGHT[0] + dy * LIGHT[1] + dz * LIGHT[2])
            level = (0.08 + 0.72 * light + 0.35 * light ** 12) * (1 - 0.55 * far)
            shade = min(SHADES - 1, round(level * (SHADES - 1)))
            picture.putpixel((corner + x, corner + y), colours[shade] + (255,))
    return picture


def sky() -> Image.Image:
    """Eight tiles that lie under each other, blending two blues, and two stars."""
    dither = ((0, 8, 2, 10), (12, 4, 14, 6), (3, 11, 1, 9), (15, 7, 13, 5))
    shades = ((0, 0, 16), (0, 0, 48), (16, 0, 80), (48, 16, 112))
    picture = Image.new("RGBA", (80, 8))
    for tile in range(10):
        for y in range(8):
            for x in range(8):
                depth = min(tile, 7) * 3 / 8 + y / 8 * 3 / 8 if tile < 8 else 0
                step = int(depth + dither[y % 4][x % 4] / 16)
                picture.putpixel((tile * 8 + x, y), shades[min(step, 3)] + (255,))
    picture.putpixel((64 + 3, 4), (255, 255, 255, 255))
    picture.putpixel((72 + 5, 2), (128, 128, 192, 255))
    return picture


def main() -> None:
    GFX.mkdir(parents=True, exist_ok=True)
    for name, hue in COLOURS.items():
        sheet = Image.new("RGBA", (CELL * len(SIZES), CELL))
        for frame, size in enumerate(SIZES):
            far = frame / (len(SIZES) - 1)
            sheet.paste(ball(size, far, ramp(hue)), (frame * CELL, 0))
        sheet.save(GFX / f"{name}.png")
    sky().save(GFX / "sky.png")


if __name__ == "__main__":
    main()
