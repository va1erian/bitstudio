"""The grounds of the areas for Blender's Python: grass, roads, beaches, water and rock.

What is at a place depends only on the cells around it, and on where in its cell it is:
see `swatch.py`.
"""

import math

import numpy as np

from space import CELL, SQUASH
from studio import lay_mesh
from swatch import CREST, ROAD, ROCK, SAND, SNOW, WATER, sheet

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


def waves(x, y, seed, low, high, period=CELL):
    """Noise from -1 to 1 that repeats, or it does so in every cell."""
    chance = np.random.default_rng(seed)
    total = np.zeros_like(x)
    for _ in range(18):
        kx, ky = chance.integers(-high, high + 1, 2)
        if low <= math.hypot(kx, ky) <= high:
            total += np.sin(math.tau * (kx * x + ky * y) / period + chance.uniform(0, math.tau))
    return total / np.abs(total).max()


def step(value, sharp=9.0):
    """From 0 to 1 where a value passes one half."""
    return 1 / (1 + np.exp(-(value - 0.5) * sharp))


def lit(color, light):
    """A colour, lighter and darker over an area."""
    return np.array(color) * light[..., None]


def mixed(under, over, share):
    return under * (1 - share[..., None]) + over * share[..., None]


def swatches(area):
    """The sheet of an area: its cells, and the places of a fine mesh in pixels."""
    cells = sheet(area)
    height, width = (side * CELL for side in cells.shape)
    x, y = np.meshgrid(np.arange(-8, width + 8, 1 / FINE), np.arange(-8, height + 8, 1 / FINE))
    return cells, x, y


def lay(cells, x, y, height, color):
    """Puts the mesh of a sheet below the camera."""
    rows, columns = cells.shape
    lay_mesh(x - columns * CELL / 2, -(y - rows * CELL / 2) / SQUASH, height, color)


def land(area):
    """Grass, roads, beaches and water, as one surface with a colour at each corner."""
    cells, x, y = swatches(area)
    rough, fine = waves(x, y, 5, 1, 2), waves(x, y, 6, 2, 4)
    road = step(near(cells == ROAD, x, y) + 0.05 * fine)
    pond = step(near(cells == WATER, x, y) + 0.04 * fine, 12)
    # A beach goes on below the water.
    beach = step(near(np.isin(cells, [SAND, WATER]), x, y) + 0.05 * fine) * near(cells == SAND, x, y).clip(0, 0.12) / 0.12
    # A few hollows in the road, and long low waves, twice in each cell from north to south.
    pebbles = np.clip(waves(x, y, 12, 2, 4) - 0.62, 0, 1)
    bend = 1.1 * np.sin(math.tau * x / CELL) + 0.5 * np.sin(2 * math.tau * x / CELL + 1)
    ripples = np.clip(np.sin(2 * math.tau * y / CELL + bend), 0.55, 1) ** 2 - 0.3
    dunes = np.sin(math.tau * (y * 2 + 2.4 * np.sin(math.tau * x / CELL)) / CELL)
    color = lit((0.085, 0.27, 0.035), 1 + 0.08 * rough + 0.12 * fine)
    color = mixed(color, lit((0.50, 0.29, 0.115), 1 + 0.16 * rough + 0.10 * fine - 0.9 * pebbles), road)
    color = mixed(color, lit((0.78, 0.51, 0.25), 1 + 0.10 * dunes + 0.05 * fine), beach)
    water = lit((0.030, 0.125, 0.36), 1 + 1.7 * ripples)
    height = (0.8 * fine + 0.5 * rough) * (1 - road) + (0.35 * fine - 2.6) * road
    height = height * (1 - beach) + (0.5 * dunes - 2.2) * beach
    # A lip of turf over the road and the beach, and a bank of earth around the water.
    for edge in (road, beach):
        height += 1.4 * np.exp(-((edge - 0.25) / 0.16) ** 2)
    bank = np.exp(-((pond - 0.42) / 0.30) ** 2)
    foam = np.exp(-((pond - 0.86) / 0.10) ** 2)
    color = mixed(color, np.array((0.60, 0.40, 0.20)), bank * (1 - 0.6 * beach))
    color = np.where(pond[..., None] > 0.7, mixed(water, np.array((0.55, 0.80, 0.95)), foam), color)
    height = height * (1 - pond) - 5.0 * pond
    for kind, cover in ((SNOW, snowed), (CREST, craggy)):
        if kind in cells:
            height, color = cover(near(cells == kind, x, y), x, y, height, color)
    lay(cells, x, y, height, color)


def snowed(share, x, y, height, color):
    """Snow over the ground where it has its share, in soft drifts with blue shades."""
    fine, drift = waves(x, y, 6, 2, 4), np.sin(math.tau * (x + 2 * y + 2.0 * np.sin(math.tau * x / CELL)) / CELL)
    snow = step(share + 0.06 * fine, 14)
    white = mixed(np.full((*x.shape, 3), (0.72, 0.78, 0.88)), np.array((0.20, 0.50, 0.86)),
                  0.8 * np.clip(4.0 * drift - 2.9 + 0.8 * fine, 0, 1))
    # It ends in a rounded edge that is thicker than the turf.
    up = 0.4 * drift + 2.0 * np.exp(-((snow - 0.75) / 0.35) ** 2)
    return height * (1 - snow) + up * snow, mixed(color, white, snow)


def craggy(share, x, y, height, color):
    """Bare rock, higher than the ground beside it, in slabs with cracks between them."""
    first, second, tone = slabs(x, y, CELL, 82, 4)
    crack = np.exp(-((second - first) / 0.9) ** 2)
    rock = step(share + 0.10 * waves(x, y, 83, 2, 4), 16)
    earth = lit((0.185, 0.095, 0.050), (0.62 + 0.90 * tone) * (1 - 0.74 * crack))
    # Lit where it begins, as a worn edge is, with a dark foot around it.
    edge, foot = np.exp(-((rock - 0.8) / 0.22) ** 2), np.exp(-((rock - 0.16) / 0.16) ** 2)
    earth = mixed(earth, np.array((0.80, 0.52, 0.27)), 0.75 * edge)
    color = color * (1 - 0.62 * foot[..., None] * (share > 0.02)[..., None])
    return height * (1 - rock) + (2.2 + 0.9 * tone - 1.2 * crack) * rock, mixed(color, earth, rock)


def slabs(x, y, size, seed, count):
    """How far each place is from the middle of its slab and from the next one, and a tone for
    each slab. All of it repeats after `size` pixels."""
    first, second, tone = np.full(x.shape, 1e9), np.full(x.shape, 1e9), np.zeros(x.shape)
    for px, py, light in np.random.default_rng(seed).uniform(0, 1, (count, 3)):
        far = np.hypot(*((at - part * size + size / 2) % size - size / 2 for at, part in ((x, px), (y, py))))
        tone = np.where(far < first, light, tone)
        first, second = np.minimum(first, far), np.where(far < first, first, np.minimum(second, far))
    return first, second, tone


def rock(area="cave"):
    """The top of the rock around the rooms of a cave, which gets lost in the dark."""
    cells, x, y = swatches(area)
    rough, fine = waves(x, y, 31, 1, 2), waves(x, y, 32, 2, 4)
    room = near(cells != ROCK, x, y)
    away = np.clip(room * 2.3 - 0.3 + 0.10 * rough + 0.08 * fine, 0, 1)
    color = lit((0.36, 0.25, 0.28), away ** 1.5 * (1 + 0.25 * fine)) + np.array((0.004, 0.002, 0.014))
    lay(cells, x, y, 2.6 * rough * away + 1.6 * fine * away - 7 * (1 - away), color)


def shore():
    """The lake of the cave: a rim of stone, and black water with some light on it."""
    cells, x, y = swatches("pool")
    rough, fine = waves(x, y, 31, 1, 2), waves(x, y, 32, 2, 4)
    pond = step(near(cells == WATER, x, y) - 0.12 + 0.05 * fine, 12)
    bend = 1.1 * np.sin(math.tau * x / CELL) + 0.4 * np.sin(2 * math.tau * x / CELL + 1)
    ripples = np.clip(np.sin(math.tau * y / CELL + bend), 0.80, 1) - 0.80
    foam = np.exp(-((pond - 0.80) / 0.12) ** 2)
    water = np.array((0.012, 0.030, 0.115)) + ripples[..., None] * np.array((0.35, 1.5, 3.2))
    color = mixed(water, np.array((0.10, 0.42, 0.72)), foam)
    stone = lit((0.36, 0.25, 0.28), 1 + 0.25 * fine + 0.1 * rough)
    lay(cells, x, y, (1.6 * fine + 2.0 * rough) * (1 - pond) - 6.0 * pond, np.where(pond[..., None] > 0.6, color, stone))


def worn(size=64):
    """The floor of the cave: large slabs, worn, with cracks between them."""
    x, y = np.meshgrid(np.arange(-size, size, 1 / FINE), np.arange(-size, size, 1 / FINE))
    first, second, tone = slabs(x, y, size, 71, 15)
    crack = np.exp(-((second - first) / 1.3) ** 2)
    fine = waves(x, y, 72, 4, 12, size)
    color = lit((0.215, 0.120, 0.170), (0.86 + 0.30 * tone) * (1 + 0.10 * fine) * (1 - 0.62 * crack))
    lay_mesh(x, -y / SQUASH, 0.5 * fine - 1.8 * crack + 0.8 * tone, color)
