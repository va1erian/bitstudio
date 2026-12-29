"""What the model is shown of a game, so that new pictures look like the old ones."""

import re

import numpy as np
from PIL import Image

from faults import Fault

# Pictures are shown this many times as large, as the model sees no single dots.
LARGER = 16


def larger(dots):
    """A picture with a square for each pixel."""
    picture = Image.fromarray(dots, "RGBA")
    return picture.resize((picture.width * LARGER, picture.height * LARGER), Image.Resampling.NEAREST)


def opened(path):
    """The dots of a picture."""
    try:
        return np.array(Image.open(path).convert("RGBA"))
    except (OSError, SyntaxError) as error:
        raise Fault(f"{path} is no picture that can be read: {error}") from error


def walk(path, row):
    """A row of a sheet of walkers, with three of its nine frames below each other three times."""
    sheet = opened(path)
    mine = sheet[row * 32 : row * 32 + 32]
    if mine.shape[:2] != (32, 216):
        raise Fault(f"{path} has no row {row} of nine frames of 24x32")
    return np.vstack(np.split(mine, 3, axis=1))


def part_of_map(path, left, top, wide, high):
    """What a part of a map looks like. The map names its tiles in a comment."""
    try:
        text = path.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as error:
        raise Fault(f"{path} cannot be shown to the model: {error}") from error
    sheet = re.search(r"^# tiles (\S+)", text, re.M)
    header = re.search(r"^map (\d+) (\d+)", text, re.M)
    if not sheet or not header:
        raise Fault(f"{path} is no map that names its tiles")
    tiles = opened(path.parents[1] / sheet[1])
    across = tiles.shape[1] // 8
    lines = text[header.end():].splitlines()[1:]
    rows = [line.split("#")[0].split() for line in lines if line.strip() and not line.startswith("#")]
    out = np.zeros((high * 8, wide * 8, 4), np.uint8)
    for y in range(high):
        for x in range(wide):
            try:
                name = rows[top + y][left + x]
                number = None if name == "." else int(name)
            except (IndexError, ValueError) as error:
                raise Fault(f"{path} has no tile at {left + x}, {top + y}") from error
            if number is not None:
                from_y, from_x = number // across * 8, number % across * 8
                out[y * 8 : y * 8 + 8, x * 8 : x * 8 + 8] = tiles[from_y : from_y + 8, from_x : from_x + 8]
    return out


def template(wish):
    """The template of a wish, which has the size of its canvas."""
    dots = opened(wish.template)
    if (dots.shape[1], dots.shape[0]) != wish.size:
        raise Fault(f"{wish.template} has {dots.shape[1]}x{dots.shape[0]} pixels, and the canvas {wish.size[0]}x{wish.size[1]}")
    return dots


def shown(project, names):
    """The pictures that a recipe names: `sheet.png#row` for walkers, `some.map#x,y,wide,high` in tiles."""
    found = []
    for name in names:
        file, _, where = name.partition("#")
        path = project / file
        numbers = [int(n) for n in where.split(",")] if re.fullmatch(r"\d+(,\d+)*", where) else []
        if path.suffix == ".map" and len(numbers) == 4:
            found.append(larger(part_of_map(path, *numbers)))
        elif path.suffix == ".png" and not where:
            found.append(larger(opened(path)))
        elif path.suffix == ".png" and len(numbers) == 1:
            found.append(larger(walk(path, numbers[0])))
        else:
            raise Fault(f"{name}: write sheet.png, sheet.png#row or some.map#x,y,wide,high")
    return found
