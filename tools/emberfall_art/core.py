"""Drawing pixel art with a few exact colours.

Everything is drawn into arrays of colour names' numbers, so a picture can only
hold colours that `colors.py` defines, and every shade is chosen, not blended.
"""

import pathlib

import numpy as np
from PIL import Image

from colors import COLORS

GFX = pathlib.Path(__file__).parents[2] / "examples" / "emberfall" / "gfx"
MAPS = GFX.parent / "maps"

NAMES = [""] + list(COLORS)
INDEX = {name: number for number, name in enumerate(NAMES)}
RGBA = np.array([(0, 0, 0, 0)] + [(*COLORS[n], 255) for n in NAMES[1:]], np.uint8)


def ids(names):
    """The numbers of colours: a list, or names with spaces between."""
    names = names.split() if isinstance(names, str) else names
    return np.array([INDEX[n] for n in names], np.int16)


def blank(width, height, color=""):
    """A picture of one colour, transparent by default."""
    return np.full((height, width), INDEX[color], np.int16)


def paste(target, source, x, y):
    """Lays `source` on `target`; transparent pixels leave what is there."""
    top, left = max(0, -y), max(0, -x)
    bottom = min(source.shape[0], target.shape[0] - y)
    right = min(source.shape[1], target.shape[1] - x)
    if top >= bottom or left >= right:
        return
    part = source[top:bottom, left:right]
    place = target[y + top : y + bottom, x + left : x + right]
    place[part > 0] = part[part > 0]


def grid(rows, key):
    """A picture from rows of letters. `key` gives letters their colours."""
    rows = rows.strip("\n").split("\n") if isinstance(rows, str) else rows
    width = max(len(row) for row in rows)
    out = blank(width, len(rows))
    for y, row in enumerate(rows):
        for x, letter in enumerate(row):
            if letter not in " .":
                out[y, x] = INDEX[key[letter]]
    return out


def noise(size, cell, seed):
    """Smooth noise between 0 and 1 that repeats every `size` pixels."""
    rng = np.random.default_rng(seed)
    n = max(1, size // cell)
    lattice = rng.random((n, n))
    at = np.arange(size) / cell
    low = at.astype(int)
    part = at - low
    part = part * part * (3 - 2 * part)
    a, b = low % n, (low + 1) % n
    rows = lattice[a] * (1 - part[:, None]) + lattice[b] * part[:, None]
    smooth = rows[:, a] * (1 - part) + rows[:, b] * part
    # Bent, or the lattice shows as upright and level streaks.
    turn = 2 * np.pi * np.arange(size) / size
    down = (cell * 0.9 * np.sin(turn * 2 + seed)).round().astype(int)
    along = (cell * 0.9 * np.sin(turn * 3 + seed * 2)).round().astype(int)
    y, x = np.indices((size, size))
    return smooth[(y + down[None, :]) % size, (x + along[:, None]) % size]


def tiled(texture, width, height):
    """`texture` repeated over an area."""
    down = -(-height // texture.shape[0])
    across = -(-width // texture.shape[1])
    return np.tile(texture, (down, across))[:height, :width]


def shift(mask, dx, dy):
    """`mask` moved, with nothing coming in at the edges."""
    out = np.zeros_like(mask)
    h, w = mask.shape
    out[max(0, dy) : h + min(0, dy), max(0, dx) : w + min(0, dx)] = mask[
        max(0, -dy) : h + min(0, -dy), max(0, -dx) : w + min(0, -dx)
    ]
    return out


def grown(mask, diagonal=False):
    """`mask` and the pixels next to it."""
    out = mask.copy()
    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        out |= shift(mask, dx, dy)
    if diagonal:
        for dx, dy in ((1, 1), (-1, 1), (1, -1), (-1, -1)):
            out |= shift(mask, dx, dy)
    return out


def outline(picture, color, diagonal=False):
    """Draws a line of `color` around what is in `picture`."""
    solid = picture > 0
    picture[grown(solid, diagonal) & ~solid] = INDEX[color]
    return picture


def rgba(picture):
    """The picture as the colours of an image."""
    return RGBA[picture]


def save(picture, name):
    """Writes a picture of the game."""
    Image.fromarray(rgba(picture), "RGBA").save(GFX / name, optimize=True)
