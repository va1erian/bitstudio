"""The ground of the village for Blender's Python: grass, roads and a pond.

What is at a place depends only on the cells around it, and on where in its cell it is.
So `village.py` can use one piece for all places that are alike.
"""

import math

import numpy as np

from plans import VILLAGE
from space import CELL, SQUASH, SURFACES
from studio import lay_mesh

# Steps of the mesh in a pixel.
FINE = 1.5
# How far from the border of a cell its ground reaches into the next: less than half
# a cell, or more than the nearest cells would count.
SOFT = 6.0


def near(kinds, x, y):
    """How much of the ground around a pixel is of a kind, from 0 to 1."""
    rows, columns = kinds.shape
    total = np.zeros(x.shape)
    around = np.arange(-SOFT, SOFT + 1)
    share = np.cos(around / (SOFT + 1) * math.pi / 2) ** 2
    share /= share.sum()
    for dx, wx in zip(around, share):
        for dy, wy in zip(around, share):
            column = np.clip((x + dx) // CELL, 0, columns - 1).astype(int)
            row = np.clip((y + dy) // CELL, 0, rows - 1).astype(int)
            total += wx * wy * kinds[row, column]
    return total


def waves(x, y, seed, low, high):
    """Noise from -1 to 1 that repeats in every cell."""
    chance = np.random.default_rng(seed)
    total = np.zeros_like(x)
    for _ in range(18):
        kx, ky = chance.integers(-high, high + 1, 2)
        if low <= math.hypot(kx, ky) <= high:
            total += np.sin(math.tau * (kx * x + ky * y) / CELL + chance.uniform(0, math.tau))
    return total / np.abs(total).max()


def step(value, sharp=9.0):
    """From 0 to 1 where a value passes one half."""
    return 1 / (1 + np.exp(-(value - 0.5) * sharp))


def ground():
    """All of it, as one surface with a colour at each corner."""
    width, height = SURFACES["ground"]
    x, y = np.meshgrid(np.arange(-8, width + 8, 1 / FINE), np.arange(-8, height + 8, 1 / FINE))
    rough, fine = waves(x, y, 5, 1, 2), waves(x, y, 6, 2, 4)
    road = step(near(np.isin(VILLAGE, ["-", "u"]), x, y) + 0.05 * fine)
    pond = step(near(VILLAGE == "~", x, y) + 0.04 * fine, 12)
    # A few hollows in the road, and long low waves, twice in each cell from north to south.
    pebbles = np.clip(waves(x, y, 12, 2, 4) - 0.62, 0, 1)
    bend = 1.1 * np.sin(math.tau * x / CELL) + 0.5 * np.sin(2 * math.tau * x / CELL + 1)
    ripples = np.clip(np.sin(2 * math.tau * y / CELL + bend), 0.55, 1) ** 2 - 0.3
    turf = np.array((0.085, 0.27, 0.035)) * (1 + 0.08 * rough + 0.12 * fine)[..., None]
    earth = np.array((0.50, 0.29, 0.115)) * (1 + 0.16 * rough + 0.10 * fine - 0.9 * pebbles)[..., None]
    water = np.array((0.030, 0.125, 0.36)) * (1 + 1.7 * ripples)[..., None]
    high = 0.8 * fine + 0.5 * rough
    height_of = high * (1 - road) + (0.35 * fine - 2.6) * road
    # A lip of turf over the road, and a bank of earth around the pond.
    height_of += 1.4 * np.exp(-((road - 0.25) / 0.16) ** 2)
    color = turf * (1 - road[..., None]) + earth * road[..., None]
    bank = np.exp(-((pond - 0.42) / 0.30) ** 2)[..., None]
    foam = np.exp(-((pond - 0.86) / 0.10) ** 2)[..., None]
    color = color * (1 - bank) + np.array((0.60, 0.40, 0.20)) * bank
    color = np.where(pond[..., None] > 0.7, water * (1 - foam) + np.array((0.55, 0.80, 0.95)) * foam, color)
    height_of = height_of * (1 - pond) - 5.0 * pond
    lay_mesh(x - width / 2, -(y - height / 2) / SQUASH, height_of, color)
