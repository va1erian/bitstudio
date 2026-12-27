"""The scenes under the open sky, behind a fight: see `stagecraft.py`."""

import functools

import numpy as np

from land import mount
from solids import cone, lump, material
from space import HORIZON
from stagecraft import UP, WIDTH, Stamp, bush, ground, paint, ramp, rolling, size_at, sky, south, sprinkle
from yard import bells, daisies, tuft

GRASS = (0.115, 0.30, 0.045)


def evening():
    """The sky after the sun has gone, with long clouds that have light from below."""
    sky(lambda x, row: ramp((np.clip(row, 0, HORIZON) / HORIZON) ** 0.9, "h0 h0 h1 h2 h3 h4"))
    cloud = material("cloud", tuple(paint("h3") * 0.72), 1.0)

    def puffs(seed):
        chance = np.random.default_rng(seed)
        for i in range(7):
            wide = chance.uniform(9, 16) * (1 - abs(i - 3) * 0.16)
            lump(cloud, (wide, 5, wide * 0.24), ((i - 3) * 9, 0, chance.uniform(-1, 1.4)), 0.05, seed + i)

    stamps = [Stamp(functools.partial(puffs, seed)) for seed in (1, 2, 3)]
    for i, (column, row, size) in enumerate(((30, 10, 1.0), (118, 17, 1.2), (206, 8, 1.1), (70, 29, 0.7), (168, 33, 0.8),
                                             (246, 27, 0.7), (16, 43, 0.5), (104, 45, 0.55), (212, 46, 0.5))):
        stamps[i % 3].put(column, HORIZON - 190, size, up=(HORIZON - 190 - row) / UP, shadow=False)


def range_of(row, high, seed, color, snow, apart=(20, 40)):
    """A chain of mountains with their feet on a row, some of them before others."""
    chance = np.random.default_rng(seed)
    x = 0.0
    while x < WIDTH:
        tall = chance.uniform(0.55, 1.0) * high
        peak = Stamp(functools.partial(mount, tall * 0.92, tall, int(chance.integers(99)), color, snow, 1.0))
        peak.put(x, row + chance.uniform(-1, 1), 1.0, shadow=False)
        x += chance.uniform(*apart)


def grown(x, row, color, seed, contrast):
    """Even land with wide patches, and small ones where it is near."""
    wide, small = rolling(x, row, seed, 2, 7), rolling(x, row, seed + 1, 8, 20)
    near = np.clip((row - HORIZON) / 90, 0, 1)
    light = 1 + contrast * (0.75 * wide + 0.55 * small) + 0.16 * (near - 0.5)
    return (2.0 * wide + 1.2 * small) * near, np.array(color) * light[..., None]


def hedge(names, row, seed, size=0.6):
    """Bushes in a line, where the land ends."""
    stamps = [Stamp(functools.partial(bush, f"hedge{name}{i}", tuple(paint(name) * 1.1), i * 5)) for i, name in enumerate(names)]
    chance = np.random.default_rng(seed)
    for column in range(0, WIDTH, 6):
        stamps[int(chance.integers(len(stamps)))].put(column, row + chance.uniform(-1.5, 1.5), size * chance.uniform(0.8, 1.25), shadow=False)


def meadow():
    """Open land in the evening."""
    evening()
    range_of(HORIZON - 6, 24, 12, tuple(paint("m2") * 0.95), 0.72)
    hill = Stamp(lambda: lump(material("far", tuple(paint("n1") * 0.9), 1.0), (42, 12, 11), (0, 0, 0)))
    for column, row in ((20, 62), (92, 60), (160, 63), (226, 60)):
        hill.put(column, row, 1.0, shadow=False)
    ground(functools.partial(grown, color=GRASS, seed=21, contrast=0.50))
    hedge(("g2", "g1"), HORIZON + 1, 6)
    sprinkle([Stamp(tuft)], 85, 14)
    sprinkle([Stamp(daisies), Stamp(bells)], 13, 15, HORIZON + 22, 0.8)


def trunk(color, half=8.0):
    """An old tree whose crown is above the picture."""
    look = material(f"trunk{color}", color, 0.9)
    cone(look, half * 1.1, half * 0.86, 170, (0, 0, 0), sides=18)
    cone(look, half * 1.9, half * 0.9, 13, (0, 0, 0), sides=18)
    for i in range(7):
        # Roots, and ribs of bark.
        x = (i - 3) * half * 0.42
        lump(look, (half * 0.34, half * 0.7, 4), (x * 1.6, -half * 1.1 + abs(i - 3) * 2.0, 0), 0.05, i)
        cone(look, half * 0.17, half * 0.14, 170, (x * 0.86, -half * 0.94 + abs(i - 3) ** 2 * 0.62, 6), sides=8)


def canopy(names, rows, seed, depth):
    """Leaves above the picture that hang down to some rows."""
    looks = [material(f"leaf{name}", tuple(paint(name) * 1.15), 0.8) for name in names]
    stamps = [Stamp(functools.partial(lump, look, (9, 7, 7.4), (0, 0, 0), 0.10, i, 2)) for i, look in enumerate(looks)]
    chance = np.random.default_rng(seed)
    low = 6 * np.sin(np.arange(WIDTH) / WIDTH * np.pi * 6 + seed) + 4 * np.sin(np.arange(WIDTH) / WIDTH * np.pi * 14)
    for row in np.arange(-6, rows, 5.0):
        for column in np.arange(0, WIDTH, 10.0):
            x = column + chance.uniform(-4, 4)
            if row < rows - 10 + low[int(x) % WIDTH]:
                n = int(np.clip(chance.integers(0, 3) + (row > rows - 18), 0, len(stamps) - 1))
                stamps[n].put(x, depth, chance.uniform(0.7, 1.15), up=(depth - row) / UP, shadow=False)


def woods():
    """Between old trees, where a little light comes down."""
    sky(lambda x, row: ramp(row / (HORIZON + 8) * 0.9 + 0.10 * rolling(x, row + 60, 41, 1, 5), "n0 n0 g0 n1 n1 n2"))
    for tone, row, half, apart in (("n1", HORIZON - 4, 3.0, 13), ("g0", HORIZON, 3.8, 19)):
        far = Stamp(functools.partial(trunk, tuple(paint(tone) * 0.8), half))
        for i, column in enumerate(range(3, WIDTH, apart)):
            far.put(column + i * 7 % 9, row + i % 3, 1.0, shadow=False)
    ground(functools.partial(grown, color=tuple(c * 0.62 for c in GRASS), seed=47, contrast=0.62))
    hedge(("g1", "g0"), HORIZON + 1, 8)
    old, low = Stamp(functools.partial(trunk, (0.17, 0.075, 0.04))), Stamp(functools.partial(bush, "brush", tuple(paint("g2")), 3))
    for column, row in ((22, 84), (112, 77), (150, 92), (222, 80)):
        old.put(column, row, size_at(row) * 1.25)
        for side in (-13, 12, -5, 5):
            low.put(column + side, row + 2 - abs(side) / 6, 0.62)
    canopy(("g1", "g2", "g3"), 34, 5, 100)
    sprinkle([Stamp(tuft)], 60, 17, HORIZON + 10)


def boulders(seed):
    look = material("boulder", (0.42, 0.25, 0.14), 0.9)
    for i, (x, y, r) in enumerate(((0, 0, 8), (9, -4, 4.6), (-8, -5, 3.2))):
        lump(look, (r, r * 0.8, r * 0.74), (x, y, r * 0.3), 0.10, seed + i, 2, smooth=False)


def wilds():
    """The high land before the mountains."""
    evening()
    range_of(HORIZON - 6, 38, 31, tuple(paint("m2") * 0.95), 0.70, (24, 46))
    range_of(HORIZON + 3, 15, 36, (0.17, 0.075, 0.045), 2.0, (8, 18))
    ground(functools.partial(grown, color=(0.31, 0.165, 0.085), seed=51, contrast=0.36))
    hedge(("t1", "t0"), HORIZON + 1, 9, 0.36)
    sprinkle([Stamp(functools.partial(boulders, 2)), Stamp(functools.partial(boulders, 9))], 13, 19, HORIZON + 8)
    sprinkle([Stamp(tuft)], 80, 23)


def frosted(x, row):
    """Bare ground with snow in its hollows, more of it where it is far."""
    height, color = grown(x, row, (0.27, 0.14, 0.075), 61, 0.40)
    hollow = rolling(x, row, 63, 3, 9) + 0.45 * rolling(x, row, 64, 9, 18)
    far = 1 - np.clip((row - HORIZON) / 60, 0, 1)
    snow = 1 / (1 + np.exp(-(hollow - 0.42 + 0.5 * far) * 26))
    white = paint("fw") * (0.80 + 0.10 * hollow[..., None])
    # Its rim is in its own blue shade.
    rim = 0.75 * np.exp(-((snow - 0.45) / 0.26) ** 2)[..., None]
    color = color * (1 - snow[..., None]) + white * snow[..., None]
    return height + 3.0 * snow, color * (1 - rim) + 0.8 * paint("w3") * rim


def pillar(seed):
    """A needle of rock with a cap of snow."""
    mount(9, 44, seed, (0.20, 0.095, 0.055), 0.70, 0.8)


def peaks():
    """High in the mountains, before walls of rock and snow."""
    evening()
    range_of(HORIZON - 8, 46, 71, tuple(paint("m2") * 0.95), 0.50, (26, 44))
    range_of(HORIZON + 2, 30, 74, (0.20, 0.095, 0.055), 0.58, (16, 30))
    ground(frosted)
    hedge(("t1", "t0"), HORIZON + 1, 9, 0.36)
    needles = [Stamp(functools.partial(pillar, seed)) for seed in (41, 47)]
    for i, (column, row) in enumerate(((14, 76), (31, 82), (236, 78), (120, 73))):
        needles[i % 2].put(column, row, size_at(row) * 1.5)
    sprinkle([Stamp(functools.partial(boulders, 4))], 9, 27, HORIZON + 14)


def sea_of_clouds(x, row):
    """Clouds from above, in long banks whose crests have the last light."""
    near = np.clip((row - HORIZON) / 90, 0, 1)
    bank = rolling(x, row, 83, 2, 6) + 0.55 * rolling(x, row, 84, 6, 15)
    return 9 * bank * (0.25 + near), ramp(0.50 + 0.30 * bank - 0.26 * near, "h0 h1 h1 h2 h3 h4")


# Where the top of the north face is in the picture, how far its flat part reaches to the side
# and to the south, and how high it stands over the clouds.
TOP, TOP_WIDE, TOP_DEEP, TOP_HIGH = (128, 200), 66, 34, 80


def north_face(x, row):
    """The clouds, and out of them the last of the mountain: flat, with snow on it."""
    height, color = sea_of_clouds(x, row)
    ridges = rolling(x, row, 91, 5, 14)
    across, down = np.abs(x - TOP[0]), np.abs(south(row) - south(TOP[1]))
    away = np.clip(np.hypot(across / TOP_WIDE, down / TOP_DEEP) - 1 + 0.12 * ridges, 0, 2)
    rock = TOP_HIGH * (1 - np.clip(away, 0, 1.2) ** 0.8) + 7 * ridges * np.clip(away * 4, 0, 1)
    white = (away < 0.20 + 0.22 * ridges)[..., None]
    snow = paint("fw") * (0.84 + 0.10 * ridges[..., None])
    stone = np.array((0.20, 0.095, 0.055)) * (1 + 0.6 * ridges[..., None])
    on_top = rock > np.maximum(height, 0)
    return np.where(on_top, rock, height), np.where(on_top[..., None], np.where(white, snow, stone), color)


def summit():
    """Where there is no more mountain, and every land is below."""
    evening()
    range_of(HORIZON + 3, 15, 93, tuple(paint("m2") * 0.95), 0.45, (34, 62))
    ground(north_face)


SCENES = {make.__name__: make for make in (meadow, woods, wilds, peaks, summit)}
