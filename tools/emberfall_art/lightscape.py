"""The scene behind a fight on the roofs of Brightholm: see `stagecraft.py`."""

import functools

import numpy as np

from panes import GLASS, gilt, glass, marble
from solids import cone, lump
from space import HORIZON
from stagecraft import WIDTH, Stamp, ground, paint, ramp, sky

# The column where the light comes from, behind the roofs.
LAMP = 96
# How far apart the slabs are at the horizon, and how much more in each row after it.
FIRST, LONGER = 7.0, 4.6


def noon(x, row):
    """A sky with rays from a lamp behind the houses."""
    color = ramp((np.clip(row, 0, HORIZON) / HORIZON) ** 1.3, "q1 q2 q2 q3 q4")
    along = (x - LAMP + WIDTH / 2) % WIDTH - WIDTH / 2
    up = HORIZON + 4 - row
    far = np.hypot(along, up)
    ray = (np.sin(np.arctan2(up, along) * 18) > 0.1) * np.clip(1 - far / 150, 0, 1) * 0.55
    light = np.clip(ray + np.clip(1 - far / 40, 0, 1) ** 2, 0, 1)[..., None]
    return color * (1 - light) + paint("u5") * light


def slabs(x, row):
    """Squares of dark glass between lines of bronze, deeper where they are nearer, on which
    the light of the lamp lies in a broad path."""
    down = np.clip(row - HORIZON, 0, None)
    # The rows of squares begin where this is a whole number.
    line = (-FIRST + np.sqrt(FIRST ** 2 + 2 * LONGER * down)) / LONGER * 1.55
    deep, along = line % 1, x / 32 % 1
    odd = (np.floor(x / 32) + np.floor(line)) % 2
    color = paint("q1") * (1 - odd)[..., None] + paint("q0") * odd[..., None]
    middle = (x - LAMP + WIDTH / 2) % WIDTH - WIDTH / 2
    path = np.clip(1 - np.abs(middle) / (14 + down * 0.34), 0, 1)[..., None] * 0.75
    color = color * (1 - path) + paint("q3") * path
    glint = (np.abs(along * 0.7 + deep * 0.5 - 0.42) < 0.05) & (odd < 1)
    color = np.where(glint[..., None], paint("q3"), color)
    joint = (deep > 0.88) | (along > 0.955)
    return np.where(joint, 0.6, 0.0), np.where(joint[..., None], paint("tan") * 0.7, color)


def dome(radius, tone):
    """A roof of glass far away, with a point of gold."""
    cone(marble(0.9), radius, radius, radius * 0.7, (0, 0, 0), sides=32)
    cone(gilt(), radius * 1.08, radius * 1.08, 1.6, (0, 0, radius * 0.7), sides=32)
    lump(glass(tone), (radius, radius, radius * 0.9), (0, 0, radius * 0.74), detail=4)
    lump(glass(4), (radius * 0.3, radius * 0.2, radius * 0.36), (-radius * 0.4, -radius * 0.86, radius * 1.1), detail=3)
    cone(gilt(), 1.2, 0.2, radius * 0.7, (0, 0, radius * 1.6), sides=8)


def roofs():
    """A roof terrace at noon, between the domes of the city."""
    sky(noon)
    for column, radius, tone in ((14, 17, 2), (52, 11, 1), (140, 13, 2), (178, 21, 3), (222, 12, 1)):
        Stamp(functools.partial(dome, radius, tone)).put(column, HORIZON - 1, 1.0, shadow=False)
    ground(slabs)
    post = Stamp(rail_post)
    for column in range(8, WIDTH, 16):
        post.put(column, HORIZON + 3, 1.0, shadow=False)


def rail_post():
    """A piece of the railing at the edge of the roof."""
    cone(marble(1.2), 2.0, 1.6, 9, (0, 0, 0), sides=12)
    lump(gilt(), (1.9, 1.9, 1.9), (0, 0, 10), detail=2)
    for up in (3.0, 7.6):
        cone(marble(1.3), 1.0, 1.0, 16.4, (-8.2, 0, up), (0, 90, 0), sides=8)


SCENES = {"roofs": roofs}
