"""The scene behind the fight with the Harbourmaster, in her ballroom below the sea: see
`stagecraft.py`."""

import numpy as np

from hulls import brass, lit, sail
from saloon import polished, velvet
from solids import box, cone, lump
from space import HORIZON
from stagecraft import UP, WIDTH, Stamp, ground, paint, ramp, sky

# The windows are this far apart, and half as wide as this many pixels.
APART, HALF_WINDOW = 64, 19
# How far apart the squares of the floor are at the horizon, and how much more in each row.
FIRST, LONGER = 6.0, 4.4


def windows(x, row):
    """A dark red wall with high round windows, and the sea in them, which is lighter above."""
    along = (x + APART / 2) % APART - APART / 2
    wall = ramp(np.clip(row / HORIZON, 0, 1), "r0 r0 r1 r0")
    stripe = (np.abs(along) % 8 < 1.2)[..., None]
    wall = np.where(stripe, wall * 0.72, wall)
    head = 22 - np.sqrt(np.clip(HALF_WINDOW ** 2 - along ** 2, 0, None)) * 0.9
    inside = (np.abs(along) < HALF_WINDOW) & (row > head) & (row < 58)
    frame = (np.abs(along) < HALF_WINDOW + 2.4) & (row > head - 3) & (row < 61) & ~inside
    wave = np.sin(along * 0.5 + row * 0.35) * 0.05
    sea = ramp(np.clip(row / 60 + wave, 0, 1), "lo4 lo3 lo2 lo1")
    # Light from above, in two broad rays.
    ray = (np.sin((along + row * 0.5) * 0.42) > 0.45)[..., None]
    sea = np.where(ray, sea * 0.72 + paint("lo5") * 0.28, sea)
    bar = (np.abs(along) < 0.9) | (np.abs(row - 32) < 0.9)
    sea = np.where(bar[..., None], paint("tan"), sea)
    color = np.where(inside[..., None], sea, wall)
    return np.where(frame[..., None], paint("gold"), color)


def squares(x, row):
    """The dance floor, with light from the candles on it."""
    down = np.clip(row - HORIZON, 0, None)
    line = (-FIRST + np.sqrt(FIRST ** 2 + 2 * LONGER * down)) / LONGER * 1.55
    odd = ((np.floor(x / 32) + np.floor(line)) % 2)[..., None]
    middle = np.abs((x + 64) % 128 - 64)
    light = 0.72 + 0.42 * np.clip(1 - middle / 60, 0, 1)[..., None]
    color = (paint("p2") * odd + paint("lo2") * (1 - odd)) * light
    joint = (line % 1 > 0.9) | (x / 32 % 1 > 0.965)
    return np.where(joint, 0.5, 0.0), np.where(joint[..., None], paint("t0") * 0.6, color)


def candle_wheel():
    """A chandelier from the side: a wheel of brass with candles."""
    cone(brass(), 0.7, 0.7, 40, (0, 0, 8), sides=8)
    cone(brass(), 25, 25, 2.4, (0, 0, 4), sides=40)
    cone(polished(1.4), 23, 24, 2.4, (0, 0, 2), sides=40)
    for i in range(9):
        x = (i - 4) * 5.8
        cone(sail(1.0), 1.4, 1.4, 5, (x, -4, 6.4), sides=8)
        cone(lit(), 1.8, 0.2, 5.4, (x, -4.4, 11.4), sides=8)
    lump(brass(), (3.6, 3.6, 4.2), (0, 0, 0), detail=3)


def post():
    """A post between two windows, with a curtain on each side."""
    box(polished(1.5), (6, 4, 64), (0, 0, 32), bevel=0.8)
    for z in (4, 36, 60):
        box(brass(), (8, 5, 2.4), (0, 0, z), bevel=0.4)
    for side in (-1, 1):
        box(velvet(1.9), (6, 3, 44), (side * 6, -0.6, 36), bevel=1.4, top=(1.5, 1.0))


def ballroom():
    """The ballroom, with the sea in its windows."""
    sky(windows)
    pillar = Stamp(post)
    for column in range(APART // 2, WIDTH, APART):
        pillar.put(column, HORIZON + 1, 1.0, shadow=False)
    ground(squares)
    wheel = Stamp(candle_wheel)
    for column, row in ((64, 20), (192, 20)):
        wheel.put(column, HORIZON - 30, 1.0, up=(HORIZON - 30 - row) / UP, shadow=False)


SCENES = {"ballroom": ballroom}
