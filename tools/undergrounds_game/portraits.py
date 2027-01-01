"""Faces, painted large and made small: what `heads.py` lays around the front of a skull, and the fire door of
a Warden.
"""

from PIL import Image, ImageDraw, ImageFilter

SCALE = 8
WIDE, HIGH = 48, 40


def soft(base: Image.Image, shape, colour: tuple, much: float, blur: float) -> None:
    """Lays a colour over part of a picture, with an edge that is not seen."""
    mask = Image.new("L", base.size)
    shape(ImageDraw.Draw(mask))
    mask = mask.filter(ImageFilter.GaussianBlur(blur * SCALE)).point(lambda v: int(v * much))
    base.paste(Image.new("RGB", base.size, colour), mask=mask)


def ellipse(x: float, y: float, a: float, b: float):
    return lambda draw: draw.ellipse([v * SCALE for v in (x - a, y - b, x + a, y + b)], 255)


def eye(draw: ImageDraw.ImageDraw, x: float, y: float, side: int, iris: tuple, lid: tuple, narrow: float) -> None:
    s = SCALE
    white = [(x - 4.0, y + 0.4), (x - 2.0, y - 2.0 * narrow), (x + 1.4, y - 2.1 * narrow), (x + 4.0, y + 0.2), (x + 1.6, y + 1.9 * narrow), (x - 2.0, y + 1.8 * narrow)]
    draw.polygon([(a * s, b * s) for a, b in white], (238, 232, 222))
    # Looking ahead: both a little towards the nose.
    middle = x - side * 0.5
    draw.ellipse([v * s for v in (middle - 1.9, y - 2.2, middle + 1.9, y + 1.9)], iris)
    draw.ellipse([v * s for v in (middle - 1.0, y - 1.2, middle + 1.0, y + 0.9)], (18, 12, 18))
    draw.ellipse([v * s for v in (middle - 1.4, y - 1.8, middle - 0.3, y - 0.7)], (255, 255, 255))
    draw.line([(a * s, b * s) for a, b in (white[0], white[1], white[2], white[3])], lid, int(1.1 * s), "curve")
    outer = x + side * 4.0
    draw.line([(outer * s, y * s), ((outer + side * 1.0) * s, (y - 0.9) * s)], lid, int(0.8 * s))


def brow(draw: ImageDraw.ImageDraw, x: float, y: float, side: int, colour: tuple, thick: float, tilt: float) -> None:
    s = SCALE
    points = [(x - side * 4.2, y + tilt), (x, y - 0.9), (x + side * 4.6, y + 0.9)]
    draw.line([(a * s, b * s) for a, b in points], colour, int(thick * s), "curve")
    draw.ellipse([v * s for v in (points[0][0] - thick / 2, points[0][1] - thick / 2, points[0][0] + thick / 2, points[0][1] + thick / 2)], colour)


def hero() -> Image.Image:
    skin = (237, 179, 138)
    made = Image.new("RGB", (WIDE * SCALE, HIGH * SCALE), skin)
    for side in (-1, 1):
        soft(made, ellipse(24 + side * 9, 12, 7, 5), (196, 128, 100), 0.55, 2.0)
        soft(made, ellipse(24 + side * 12, 22, 5, 4), (236, 128, 100), 0.55, 2.0)
        soft(made, ellipse(24 + side * 23, 26, 6, 18), (190, 124, 92), 0.7, 3.0)
    soft(made, ellipse(24, 38, 16, 5), (188, 122, 92), 0.7, 2.5)
    soft(made, ellipse(24, 23.5, 4, 2), (196, 122, 94), 0.8, 1.0)
    soft(made, ellipse(24, 33.5, 5, 1.6), (200, 128, 98), 0.8, 1.0)
    draw = ImageDraw.Draw(made)
    for side in (-1, 1):
        eye(draw, 24 + side * 8.4, 13.6, side, (56, 120, 122), (58, 28, 26), 1.0)
        brow(draw, 24 + side * 8.6, 8.6, side, (74, 38, 26), 1.7, 0.7)
    s = SCALE
    draw.line([(a * s, b * s) for a, b in ((19.5, 29.2), (22.5, 29.8), (26, 29.7), (29.2, 28.6))], (134, 62, 52), int(1.1 * s), "curve")
    draw.line([(a * s, b * s) for a, b in ((21.5, 31.2), (24.5, 31.7), (27, 31.1))], (214, 128, 108), int(0.9 * s))
    # An old cut over the cheek.
    draw.line([(a * s, b * s) for a, b in ((36, 17.5), (33.2, 23.5))], (206, 122, 100), int(0.8 * s))
    return made.resize((WIDE, HIGH), Image.LANCZOS)


def bandit() -> Image.Image:
    skin, cloth = (206, 146, 108), (134, 22, 28)
    made = Image.new("RGB", (WIDE * SCALE, HIGH * SCALE), skin)
    soft(made, ellipse(24, 0, 26, 7), (92, 22, 26), 0.9, 1.6)
    for side in (-1, 1):
        soft(made, ellipse(24 + side * 9, 12, 8, 6), (126, 74, 58), 0.8, 1.8)
        soft(made, ellipse(24 + side * 24, 16, 5, 14), (112, 40, 38), 0.8, 2.0)
    draw = ImageDraw.Draw(made)
    s = SCALE
    # A cloth from the nose down, with folds.
    draw.polygon([(a * s, b * s) for a, b in ((0, 17.5), (12, 20), (24, 18.0), (36, 20), (48, 17.5), (48, 40), (0, 40))], cloth)
    for a, b, c, d in ((3, 24, 17, 30), (45, 24, 31, 30), (8, 33, 20, 36), (40, 33, 28, 36)):
        draw.line([a * s, b * s, c * s, d * s], (92, 12, 20), int(1.4 * s))
        draw.line([a * s, (b - 1.4) * s, c * s, (d - 1.4) * s], (176, 44, 44), int(0.9 * s))
    draw.line([(a * s, b * s) for a, b in ((0, 17.5), (12, 20), (24, 18.0), (36, 20), (48, 17.5))], (188, 54, 50), int(1.0 * s))
    for side in (-1, 1):
        eye(draw, 24 + side * 8.2, 13.4, side, (150, 96, 34), (34, 18, 18), 0.78)
        brow(draw, 24 + side * 8.0, 9.4, side, (36, 22, 22), 2.6, 2.4)
    draw.line([(a * s, b * s) for a, b in ((12.5, 6.5), (17.5, 16.5))], (232, 178, 148), int(0.9 * s))
    return made.resize((WIDE, HIGH), Image.LANCZOS)


def stove() -> Image.Image:
    """A door of iron with slits, behind which it is as bright as it gets."""
    wide, high, s = 64, 48, SCALE
    made = Image.new("RGB", (wide * s, high * s), (58, 58, 74))
    draw = ImageDraw.Draw(made)
    draw.rectangle([v * s for v in (1.5, 1.5, 62.5, 46.5)], None, (104, 108, 132), 2 * s)
    draw.rounded_rectangle([v * s for v in (7, 7, 57, 41)], 5 * s, (26, 18, 24))
    fire = Image.new("RGB", made.size, (228, 88, 20))
    glow = ImageDraw.Draw(fire)
    glow.ellipse([v * s for v in (8, 16, 56, 56)], (255, 158, 44))
    glow.ellipse([v * s for v in (17, 25, 47, 56)], (255, 232, 150))
    fire = fire.filter(ImageFilter.GaussianBlur(3 * s))
    mask = Image.new("L", made.size)
    slits = ImageDraw.Draw(mask)
    # Two eyes, and a mouth with teeth.
    slits.polygon([(a * s, b * s) for a, b in ((11, 12), (27, 17), (26, 22), (12, 20))], 255)
    slits.polygon([(a * s, b * s) for a, b in ((53, 12), (37, 17), (38, 22), (52, 20))], 255)
    for x in range(11, 53, 7):
        slits.rounded_rectangle([v * s for v in (x, 26, x + 5, 38)], 1.5 * s, 255)
    made.paste(fire, mask=mask)
    for x in (4, 60):
        for y in (4, 24, 44):
            draw.ellipse([v * s for v in (x - 1.4, y - 1.4, x + 1.4, y + 1.4)], (150, 154, 178))
    return made.resize((wide, high), Image.LANCZOS)
