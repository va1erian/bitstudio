"""Lights drawings of people as solids.

The drawings in `bandit.py` and `bosses.py` say what is where: which cloth, and
which side of a fold is dark. Here every piece of one material becomes a solid
under the lamp of `light.py`, and the lines around the pieces take the dark
colour of what they enclose, lighter where the light falls on them.
"""

import numpy as np

from core import INDEX, shift
from light import dithered, normals, shine

# The colours that make one material, its shades with how much of the light each
# of them takes, and its line in the shade and in the light.
MATERIALS = [
    ("skin tan", "brown 1 tan 3 skin 8", "dark", "brown"),
    ("red wine", "dark 1 wine 4 red 6 tan 1", "dark", "wine"),
    ("blue navy", "navy 5 blue 5 steel 2", "navy", "navy"),
    ("green pine", "pine 5 green 7 gold 1", "pine", "pine"),
    ("white steel iron", "navy 1 iron 3 steel 5 white 3", "navy", "iron"),
    ("gold", "brown 2 tan 2 gold 6 white 2", "dark", "brown"),
    ("brown dark", "dark 4 brown 6 tan 2", "dark", "dark"),
]
LINEN = "iron 1 steel 4 white 7"
DARKER_SIDE = [INDEX[n] for n in ("wine", "navy", "pine", "iron", "dark")]
WAYS = ((1, 0), (0, 1), (-1, 0), (0, -1))
# A smaller piece is a button or a buckle: it keeps its colour.
SMALLEST = 9


def pieces(mask):
    """The connected parts of a mask."""
    left = mask.copy()
    while left.any():
        part = np.zeros_like(mask)
        part[tuple(np.argwhere(left)[0])] = True
        while True:
            more = part.copy()
            for dx, dy in WAYS:
                more |= shift(part, dx, dy)
            more &= left
            if (more == part).all():
                break
            part = more
        left &= ~part
        yield part


def shares(text):
    """"red 2 tan 1" as the ramp "red red tan"."""
    words = text.split()
    return [name for name, times in zip(words[::2], words[1::2]) for _ in range(int(times))]


def lit(picture, tone=0.0):
    """The drawing under the lamp, with lines in the colours of its materials."""
    line = picture == INDEX["line"]
    body = (picture > 0) & ~line
    whole = shine(normals(picture > 0))
    out = picture.copy()
    shaded, bright = np.zeros_like(picture), np.zeros_like(picture)
    for colors, names, dark, light in MATERIALS:
        here = np.isin(picture, [INDEX[n] for n in colors.split()])
        shaded[here], bright[here] = INDEX[dark], INDEX[light]
        for part in pieces(here):
            if part.sum() < SMALLEST:
                continue
            of_cloth = (picture[part] == INDEX["white"]).mean() > 0.6
            fold = np.where(np.isin(picture, DARKER_SIDE), -0.2, 0.04)
            value = shine(normals(part)) * 0.6 + whole * 0.4 + fold + tone
            out[part] = dithered(value, shares(LINEN if of_cloth else names), 2.6)[part]
    return lines(out, line, body, shaded, bright)


def lines(out, line, body, shaded, bright):
    """Colours the lines after what they touch; a line around nothing goes."""
    outside = shift(~(line | body), 1, 0) | shift(~(line | body), 0, 1)
    drawn = np.zeros_like(line)
    # What lies to the upper left of a line is what it shades.
    for colors, ways in ((bright, WAYS[2:]), (shaded, WAYS[:2])):
        for dx, dy in ways:
            touched = line & shift(body, dx, dy) & (shift(colors, dx, dy) > 0)
            out[touched] = shift(colors, dx, dy)[touched]
            drawn |= touched
    rest = line & ~drawn
    out[rest] = 0
    inner = rest & ~outside
    out[inner] = INDEX["dark"]
    for dx, dy in ((-1, -1), (1, -1), (-1, 1), (1, 1)):
        near = inner & (shift(shaded, dx, dy) > 0)
        out[near] = shift(shaded, dx, dy)[near]
    return out
