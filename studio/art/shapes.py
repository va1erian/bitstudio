"""The shapes that a frame of a `.px` file can be drawn from, beside its letters."""

import random

from PIL import Image, ImageDraw, ImageFont

# The threshold at which a pixel of a gradient turns to the second colour, by its place.
BAYER = ((0, 8, 2, 10), (12, 4, 14, 6), (3, 11, 1, 9), (15, 7, 13, 5))


class ShapeError(Exception):
    """A shape that cannot be drawn."""


HELP = {
    "fill": "fill C",
    "rect": "rect X Y W H C",
    "oval": "oval X Y W H C",
    "line": "line X0 Y0 X1 Y1 C",
    "poly": "poly C X0 Y0 X1 Y1 X2 Y2 ..",
    "fade": "fade X Y W H C D",
    "speckle": "speckle X Y W H C PERCENT SEED",
    "copy": "copy FRAME [DX DY] [flipx] [flipy]",
    "swap": "swap C D",
    "outline": "outline C",
    "shade": "shade C D",
    "text": "text X Y SCALE C WORDS",
}


def draw(frame: Image.Image, parts: list[str], palette: dict, frames: dict) -> Image.Image:
    """The frame with one more shape."""
    if not parts or parts[0] not in HELP:
        raise ShapeError(f"there is no such shape; there are {', '.join(HELP)}")
    try:
        return _draw(frame, parts, palette, frames)
    except (ValueError, IndexError) as error:
        raise ShapeError(f"it is written `> {HELP[parts[0]]}`") from error


def _colour(palette: dict, letter: str) -> tuple:
    if letter not in palette:
        raise ShapeError(f"`{letter}` has no colour")
    return palette[letter]


def _box(words: list[str]) -> tuple[int, int, int, int]:
    x, y, w, h = (_place(word) for word in words)
    if w < 1 or h < 1:
        raise ShapeError("a shape is at least one pixel wide and high")
    return x, y, w, h


def _place(word: str) -> int:
    value = int(word)
    if abs(value) > 4096:
        raise ShapeError(f"{value} is far outside of every picture")
    return value


def _draw(frame, parts, palette, frames):
    pen = ImageDraw.Draw(frame)
    name, rest = parts[0], parts[1:]
    if name == "fill":
        frame.paste(_colour(palette, rest[0]), (0, 0, *frame.size))
    elif name in ("rect", "oval"):
        x, y, w, h = _box(rest[:4])
        shape = pen.rectangle if name == "rect" else pen.ellipse
        shape((x, y, x + w - 1, y + h - 1), fill=_colour(palette, rest[4]))
    elif name == "line":
        pen.line([_place(word) for word in rest[:4]], fill=_colour(palette, rest[4]))
    elif name == "poly":
        points = [_place(word) for word in rest[1:]]
        if len(points) < 6 or len(points) % 2:
            raise ValueError("a corner is missing")
        pen.polygon(points, fill=_colour(palette, rest[0]))
    elif name == "fade":
        _fade(frame, _box(rest[:4]), _colour(palette, rest[4]), _colour(palette, rest[5]))
    elif name == "speckle":
        _speckle(frame, _box(rest[:4]), _colour(palette, rest[4]), int(rest[5]), int(rest[6]))
    elif name == "copy":
        _copy(frame, rest, frames)
    elif name == "swap":
        _swap(frame, _colour(palette, rest[0]), _colour(palette, rest[1]))
    elif name == "outline":
        return _outline(frame, _colour(palette, rest[0]))
    elif name == "shade":
        _shade(frame, _colour(palette, rest[0]), _colour(palette, rest[1]))
    else:
        return _text(frame, rest, palette)
    return frame


def _inside(frame, box):
    x, y, w, h = box
    for py in range(max(y, 0), min(y + h, frame.height)):
        for px in range(max(x, 0), min(x + w, frame.width)):
            yield px, py


def _fade(frame, box, first, second) -> None:
    """From one colour at the top to another at the bottom, mixed by dots."""
    for x, y in _inside(frame, box):
        part = (y - box[1] + 0.5) / box[3] * 16
        frame.putpixel((x, y), second if part > BAYER[y % 4][x % 4] else first)


def _speckle(frame, box, colour, percent, seed) -> None:
    chance = random.Random(seed)
    for spot in _inside(frame, box):
        if chance.random() * 100 < percent:
            frame.putpixel(spot, colour)


def _copy(frame, rest, frames) -> None:
    flips = [word for word in rest[1:] if word in ("flipx", "flipy")]
    places = [_place(word) for word in rest[1:] if word not in flips]
    if rest[0] not in frames:
        raise ShapeError(f"there is no frame `{rest[0]}` above this one")
    dx, dy = places or (0, 0)
    other = frames[rest[0]]
    if "flipx" in flips:
        other = other.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
    if "flipy" in flips:
        other = other.transpose(Image.Transpose.FLIP_TOP_BOTTOM)
    frame.paste(other, (dx, dy), other)


def _swap(frame, old, new) -> None:
    for spot in _inside(frame, (0, 0, *frame.size)):
        if frame.getpixel(spot) == old:
            frame.putpixel(spot, new)


def _filled(frame, x, y) -> bool:
    return 0 <= x < frame.width and 0 <= y < frame.height and frame.getpixel((x, y))[3] > 0


def _outline(frame, colour):
    """A line around what is drawn, on the pixels that are still empty."""
    done = frame.copy()
    for x, y in _inside(frame, (0, 0, *frame.size)):
        near = ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1))
        if not _filled(frame, x, y) and any(_filled(frame, *spot) for spot in near):
            done.putpixel((x, y), colour)
    return done


def _shade(frame, colour, dark) -> None:
    """The lower right edge of each patch of a colour gets a darker one: light comes from
    the upper left."""
    before = frame.copy()
    for x, y in _inside(frame, (0, 0, *frame.size)):
        if before.getpixel((x, y)) != colour:
            continue
        below = before.getpixel((x, y + 1)) if y + 1 < frame.height else None
        right = before.getpixel((x + 1, y)) if x + 1 < frame.width else None
        if below != colour or right != colour:
            frame.putpixel((x, y), dark)


def _text(frame, rest, palette):
    x, y, scale = _place(rest[0]), _place(rest[1]), int(rest[2])
    said = " ".join(rest[4:])
    if not 1 <= scale <= 8 or not said or len(said) > 40:
        raise ShapeError("a text has 1 to 40 letters and a scale from 1 to 8")
    font = ImageFont.load_default_imagefont()
    left, top, right, bottom = font.getbbox(said)
    ink = Image.new("1", (right - left, bottom - top))
    ImageDraw.Draw(ink).text((-left, -top), said, fill=1, font=font)
    ink = ink.crop(ink.getbbox() or (0, 0, 1, 1))
    ink = ink.resize((ink.width * scale, ink.height * scale), Image.Resampling.NEAREST)
    frame.paste(_colour(palette, rest[3]), (x, y), ink)
    return frame
