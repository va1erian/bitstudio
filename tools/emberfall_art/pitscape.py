"""The scenes in the mine of Oster: two behind a fight, and what passes behind the cart. See
`stagecraft.py`."""

import functools
import math

import numpy as np

from depths import arches, floor, stone, wall
from grotto import cluster, pebbles
from pitwork import barrel_frozen, frozen, pipe, pit_cart
from smelter import glow as fire
from smelter import iron, spark
from solids import box, cone, lump, material
from space import HORIZON
from stagecraft import UP, WIDTH, Stamp, ground, paint, ramp, sky, sprinkle

TIMBER = (0.33, 0.165, 0.085)
# Where the engine's fight has a hole in the wall, behind which the cold rises: the middle
# column, half the width, and the rows from above.
SHAFT = (72, 62, 6, 74)


def timber(tone=1.0):
    return material(f"prop{tone:.2f}", tuple(c * tone for c in TIMBER), 0.85)


# ---- The gallery ----

def frame():
    """Two uprights with a beam over them, and a lamp that hangs from it."""
    for side in (-1, 1):
        box(timber(), (7, 7, 70), (side * 31, 0, 35), bevel=0.8)
        box(timber(0.8), (4, 4, 26), (side * 24, 0, 58), (0, side * 42, 0), bevel=0.5)
    box(timber(1.35), (80, 8, 8), (0, 0, 72), bevel=0.9)
    box(iron(1.6), (0.9, 0.9, 12), (9, -2, 62), bevel=0)
    lump(fire(), (3.4, 3.4, 4.6), (9, -2, 53), detail=3)
    lump(spark(), (1.8, 2.0, 2.8), (9, -4.6, 53), detail=2)
    cone(iron(1.9), 4.4, 1.0, 3, (9, -2, 57), sides=12)


def rail_floor(x, row):
    """The floor of the cave with rails across it."""
    height, color = floor(x, row)
    down = row - HORIZON
    sleeper = (down > 15) & (down < 27) & (x % 16 < 6)
    color = np.where(sleeper[..., None], np.array(TIMBER) * 1.15, color)
    for line in (17.5, 24.5):
        rail = np.abs(down - line) < 0.9
        color = np.where(rail[..., None], paint("j2") * 1.2, color)
    return height, color


def gallery():
    """A gallery of the mine: timbers, rails, and ice in every crack."""
    wall()
    arches("k1")
    ground(rail_floor)
    post = Stamp(frame)
    for column in (38, 166):
        post.put(column, HORIZON + 10, 0.92, shadow=False)
    ice = Stamp(cluster)
    for column, row, size in ((8, 74, 0.8), (112, 73, 0.62), (134, 77, 0.9), (232, 74, 0.9), (246, 72, 0.6)):
        ice.put(column, row, size)
    Stamp(pit_cart).put(204, HORIZON + 24, 0.95)
    Stamp(barrel_frozen).put(92, HORIZON + 11, 0.75)
    sprinkle([Stamp(pebbles)], 40, 33, size=1.3)


# ---- The hall of the engine ----

def in_shaft(column, row):
    middle, half, top, bottom = SHAFT
    return abs(column - middle) < half and top < row < bottom


def masonry():
    """The wall of the hall around the hole that was cut for the engine."""
    chance = np.random.default_rng(17)
    stamps = [Stamp(functools.partial(lump, stone(0.55 + 0.2 * i), (13, 8, 8.4), (0, 0, 0), 0.13, i, 2, False)) for i in range(4)]
    for level, row in enumerate(range(HORIZON + 4, -8, -11)):
        for i in range(12):
            column = i * WIDTH / 12 + (WIDTH / 24 if level % 2 else 0) + chance.uniform(-3, 3)
            if not in_shaft(column, row):
                stamps[int(chance.integers(4))].put(column, HORIZON, chance.uniform(0.85, 1.1), up=(HORIZON - row) / UP, shadow=False)


def hall_pipe():
    pipe((0, 0, 0), (0, 0, 80), 4.6)
    for up in (18, 52):
        cone(iron(2.4), 7.0, 7.0, 3, (0, 0, up), sides=16)
    for x, long in ((-3, 12), (2, 18)):
        cone(frozen(2.2), 0.3, 2.0, long, (x, -4, 52 - long), sides=8)


def icy_floor(x, row):
    """Slabs of rock below a skin of ice, which is whiter towards the shaft."""
    height, color = floor(x, row)
    away = np.abs((x - SHAFT[0] + WIDTH / 2) % WIDTH - WIDTH / 2)
    down = np.clip(row - HORIZON, 0, None)
    white = np.clip(1.15 - away / 74 - down / 105, 0, 1)
    glint = np.sin(math.tau * (x + 2 * row) / 32 + np.sin(row * 0.2)) > 0.86
    ice = np.where(glint[..., None], paint("k3") * 0.8, paint("k2") * 0.45)
    return height * (1 - white), color * (1 - white[..., None]) + ice * white[..., None]


def engine_hall():
    """Where the Cold Engine stands. Black is where the game shows its rising cold."""
    sky(lambda x, row: np.zeros((*x.shape, 3)), far=60)
    masonry()
    ground(icy_floor)
    stand = Stamp(hall_pipe)
    for column in (6, 138):
        stand.put(column, HORIZON + 6, 0.92, shadow=False)
    ice = Stamp(cluster)
    for column, row, size in ((154, 74, 0.9), (174, 72, 0.7), (242, 75, 0.9), (228, 72, 0.6)):
        ice.put(column, row, size)
    sprinkle([Stamp(pebbles)], 30, 34, size=1.2)


# ---- Behind the cart ----

# The rows at which one band of the picture ends and the next begins, which moves faster: as
# in `cart.rv`.
BANDS = (40, 112, 160)


def ridge(x, seed, low, high):
    """A line that goes round with the picture, from 0 to 1."""
    chance = np.random.default_rng(seed)
    total = sum(np.sin(math.tau * k * x / WIDTH + chance.uniform(0, math.tau)) / math.sqrt(k) for k in range(low, high))
    return (total - total.min()) / (total.max() - total.min())


def depth(x, row):
    """Four bands: the roof, a hall far away with lights in it, rocks, and the gorge."""
    first, second, third = BANDS
    out = np.zeros((*x.shape, 3))
    grain = 0.5 + 0.5 * np.sin(x * 0.9 + np.sin(row * 0.7) * 2.2) * np.sin(row * 0.53 + x * 0.21)
    roof = row < first
    teeth = 14 + 22 * ridge(x, 3, 3, 15) ** 1.6
    rock = ramp(0.25 + 0.5 * (row / first) + 0.25 * grain, "ink c0 c1 c2")
    edge = np.abs(row - teeth) < 1.6
    out = np.where((roof & (row < teeth))[..., None], np.where(edge[..., None], paint("c3"), rock), out)
    # The hall: a glow of ice below, and columns of rock before it.
    far = (row >= first) & (row < second) | roof & (row >= teeth)
    up = np.clip((row - 14) / (second - 14), 0, 1)
    out = np.where(far[..., None], ramp(up ** 1.6, "ink c0 c0 c1 k1 k1"), out)
    pillar = ridge(x, 11, 2, 9)
    wide = np.clip((np.abs(row - 78) / 40) ** 2, 0, 1)
    column = pillar + 0.24 * wide > 0.76
    lit_side = np.roll(column, 3, axis=1) != column
    out = np.where((far & column & (row >= first))[..., None], np.where(lit_side[..., None], paint("c2"), ramp(0.3 + 0.5 * grain, "c0 c1 c1")), out)
    return bands_below(x, row, grain, out)


def bands_below(x, row, grain, out):
    """The two bands that are nearer."""
    _, second, third = BANDS
    low = second + 4 + 26 * (1 - ridge(x, 21, 3, 12))
    middle = (row >= second) & (row < third)
    out = np.where(middle[..., None], paint("k1") * 0.55, out)
    rock = middle & (row > low)
    top = rock & (row < low + 2.2)
    out = np.where(rock[..., None], np.where(top[..., None], paint("c4"), ramp((row - low) / 34 * 0.7 + 0.3 * grain, "c3 c2 c1 c0")), out)
    gorge = row >= third
    deep = (row - third) / 64
    out = np.where(gorge[..., None], ramp(deep, "c0 ink ink"), out)
    spike = third + 14 + 44 * (1 - ridge(x, 33, 4, 16) ** 1.3)
    out = np.where((gorge & (row > spike))[..., None], np.where((row < spike + 2)[..., None], paint("k2"), ramp(1 - deep + 0.3 * grain, "c0 c1 k1")), out)
    return out


def shaft():
    """What passes behind the cart."""
    sky(depth, bottom=232, far=0)
    ice = Stamp(cluster)
    for column, row in ((30, 108), (96, 104), (170, 109), (226, 105)):
        ice.put(column, row, 0.55, up=0, shadow=False)
    lamp = Stamp(functools.partial(lump, spark(), (1.6, 1.6, 1.8), (0, 0, 0), detail=2))
    for column, row in ((58, 72), (132, 64), (204, 80), (148, 96)):
        lamp.put(column, HORIZON, 1.0, up=(HORIZON - row) / UP, shadow=False)


SCENES = {make.__name__: make for make in (gallery, engine_hall, shaft)}
