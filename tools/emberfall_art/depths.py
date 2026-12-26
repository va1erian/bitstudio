"""The scenes under the mountain, behind a fight: see `stagecraft.py`."""

import functools

import numpy as np

from grotto import cluster, pebbles
from solids import box, cone, lump, material
from space import HORIZON
from stagecraft import UP, WIDTH, Stamp, ground, paint, rolling, sky, sprinkle

ROCK = (0.235, 0.140, 0.190)
# Two passages lead on: their middle, half their width, and their upper row.
PASSAGES = ((74, 19, 28), (196, 25, 20))
# Where the stolen fire runs through the stone: columns and rows.
STREAMS = (
    ((0, 84), (40, 92), (70, 86), (118, 96), (160, 90), (210, 100), (256, 84)),
    ((70, 86), (84, 76), (76, 66)),
    ((160, 90), (190, 79), (196, 66)),
    ((118, 96), (100, 118), (128, 136), (120, 160)),
    ((210, 100), (236, 124), (226, 152), (244, 190), (238, 232)),
)


def stone(tone):
    return material(f"hall{tone:.2f}", tuple(c * tone for c in ROCK), 0.9)


def wall():
    """Large stones up to the roof, which are darker above."""
    sky(lambda x, row: np.zeros((*x.shape, 3)) + paint("c0") * 0.6, far=60)
    chance = np.random.default_rng(91)
    stamps = {}
    for level, row in enumerate(range(HORIZON + 3, -8, -12)):
        for i in range(12):
            column = i * WIDTH / 12 + (WIDTH / 24 if level % 2 else 0) + chance.uniform(-4, 4)
            if any(abs(column - middle) < half + 3 and row > top - 2 for middle, half, top in PASSAGES):
                continue
            key = (level, int(chance.integers(3)))
            if key not in stamps:
                tone = 1.05 - 0.13 * level + 0.12 * key[1]
                stamps[key] = Stamp(functools.partial(lump, stone(tone), (14, 9, 9), (0, 0, 0), 0.13, level * 3 + key[1], 2, False))
            stamps[key].put(column, HORIZON, chance.uniform(0.85, 1.1), up=(HORIZON - row) / UP, shadow=False)


def arches(light):
    """The rims of the passages, and the light far within them."""
    chance = np.random.default_rng(12)
    rims = [Stamp(functools.partial(lump, stone(1.5), (5, 5, 5), (0, 0, 0), 0.14, seed, 2, False)) for seed in range(3)]
    for middle, half, top in PASSAGES:
        high = (HORIZON + 2 - top - half) / UP
        hole = Stamp(lambda: opening(half, high))
        hole.put(middle, HORIZON + 3, 1.0, shadow=False)
        far = Stamp(lambda: box(material("far light", tuple(paint(light)), 1.0), (half * 1.7, 1, 7), (0, -1.5, 3.5), bevel=0))
        far.put(middle, HORIZON + 3, 1.0, shadow=False)
        for i in range(15):
            part = i / 14 * 2 - 1
            if abs(part) > 0.6:
                x, z = np.sign(part) * half, (1 - abs(part)) / 0.4 * high
            else:
                angle = np.pi / 2 - part / 0.6 * np.pi / 2
                x, z = half * np.cos(angle), high + half * np.sin(angle)
            rims[i % 3].put(middle + x, HORIZON + 5, chance.uniform(0.7, 1.1), up=z, shadow=False)


def opening(half, high):
    dark = material("dark", (0.006, 0.003, 0.009), 1.0)
    box(dark, (half * 2, 1, high), (0, 0, high / 2), bevel=0)
    cone(dark, half, half, 1, (0, 0.5, high), (90, 0, 0), sides=32)


def tooth():
    """A stalactite of rings, whose point is at the origin."""
    look = stone(1.1)
    for i in range(8):
        cone(look, 0.5 + i * 1.0, 1.9 + i * 1.05, 9, (0, 0, i * 8.4), sides=14)


def teeth():
    chance = np.random.default_rng(12)
    stamp = Stamp(tooth)
    for column in range(0, WIDTH, 12):
        row = chance.uniform(10, 40)
        stamp.put(column + chance.uniform(-4, 4), HORIZON + 14, chance.uniform(0.62, 0.95), up=(HORIZON + 14 - row) / UP, shadow=False)


def floor(x, row):
    wide, small = rolling(x, row, 95, 2, 7), rolling(x, row, 96, 9, 22)
    near = np.clip((row - HORIZON) / 90, 0, 1)
    light = 1 + 0.30 * wide + 0.28 * small + 0.10 * near
    return (2.0 * wide + 1.6 * small) * near, np.array(ROCK) * 0.80 * light[..., None]


def melted(x, row):
    """The floor with streams of fire in it, wider where they are near."""
    height, color = floor(x, row)
    far = np.full(x.shape, 99.0)
    for stream in STREAMS:
        for (ax, ay), (bx, by) in zip(stream, stream[1:]):
            for part in np.linspace(0, 1, 24):
                px, py = ax + (bx - ax) * part, ay + (by - ay) * part
                px += 2.4 * np.sin(py * 0.31 + ax)
                across = np.abs(x - px)
                across = np.minimum(across, np.abs(WIDTH - across))
                far = np.minimum(far, np.hypot(across, (row - py) * 1.7) / (1 + (py - HORIZON) * 0.05))
    far += 0.35 * rolling(x, row, 97, 10, 24)
    for most, name, light in ((3.5, "c1", 0.7), (2.9, "x1", 0.8), (2.3, "x2", 0.85), (1.7, "x3", 0.85), (1.0, "x4", 0.85)):
        color = np.where((far < most)[..., None], paint(name) * light, color)
    return np.where(far < 2.9, -1.0, height), color


def hall(light, shape, crystals):
    """A hall under the mountain."""
    wall()
    arches(light)
    ground(shape)
    teeth()
    stamp = Stamp(cluster)
    for column, row in crystals:
        stamp.put(column, row, 0.82)
    sprinkle([Stamp(pebbles)], 46, 33, size=1.3)


def cavern():
    """The way through the mountain, lit by crystals."""
    hall("k1", floor, ((8, 76), (112, 72), (135, 79), (238, 74)))


def lair():
    """Where the wyrm sleeps."""
    hall("x2", melted, ())


SCENES = {make.__name__: make for make in (cavern, lair)}
