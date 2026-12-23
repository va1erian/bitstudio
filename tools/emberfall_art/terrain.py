"""Ground: grass, paths, shores and what grows on them.

Textures repeat every 16 or 32 pixels and edges are made of a cell's
neighbours, so a whole area is painted at once and still is made of few tiles.
"""

import numpy as np

from core import INDEX, blank, grid, noise, paste, shift, tiled
from light import LAMP, dithered

GREEN = {"0": "g0", "1": "g1", "2": "g2", "3": "g3", "4": "g4", "5": "g5"}

TUFTS = [
    grid(["4..4.", ".4.4.", ".242.", "..2.."], GREEN),
    grid([".4..", "2.4.", ".22."], GREEN),
    grid(["..5..", "4.4.4", ".424.", "..2.."], GREEN),
    grid(["2...2", ".2.2."], GREEN),
    grid(["4.4", ".2."], GREEN),
]


def scatter(size, stamps, count, seed, apart=6):
    """Places of stamps on a repeating square, none too close to another."""
    rng = np.random.default_rng(seed)
    places = []
    for _ in range(count * 40):
        x, y = rng.integers(0, size, 2)
        far = [
            max(min(abs(x - a), size - abs(x - a)), min(abs(y - b), size - abs(y - b)))
            for a, b, _ in places
        ]
        if all(d >= apart for d in far):
            places.append((x, y, int(rng.integers(0, len(stamps)))))
        if len(places) == count:
            break
    return places


def stamp_round(texture, stamps, places):
    """Lays stamps on a texture, coming in again on the other side."""
    size = texture.shape[0]
    for x, y, which in places:
        for dx in (0, -size):
            for dy in (0, -size):
                paste(texture, stamps[which], x + dx, y + dy)


def grass(size=32, seed=4):
    """A quiet meadow: small patches that lean one way, and tufts."""
    texture = blank(size, size, "g3")
    soft = noise(size, 4, seed) * 0.6 + noise(size, 8, seed + 1) * 0.4
    rows, columns = np.indices(texture.shape)
    # Broken into blades, two pixels high, instead of flat patches.
    blade = (columns + rows // 2 * 2) % 4
    texture[(soft > 0.70) | (soft > 0.60) & (blade < 1)] = INDEX["g4"]
    texture[(soft < 0.24) | (soft < 0.34) & (blade == 2)] = INDEX["g2"]
    stamp_round(texture, TUFTS, scatter(size, TUFTS, size * size // 90, seed + 2, 7))
    return texture


BLADES = [
    grid(["..5.....", ".45..5..", ".44.45..", "2434.44.", "2333244.", ".2232332", ".1221221", "..1.11.1"], GREEN),
    grid([".5....5.", ".44..45.", "2.34.44.", "2334244.", ".2332332", "12213221", ".1.11211"], GREEN),
]


def tall_grass(size=16):
    """High grass in rows, each hiding the feet of the one behind."""
    texture = blank(size, size, "g2")
    for row, y in enumerate(range(-2, size, 5)):
        for column in range(0, size, 8):
            blade = BLADES[(row + column // 8) % 2]
            for dx in (0, -size, size):
                for dy in (0, -size, size):
                    paste(texture, blade, column + row * 3 % 8 + dx, y + dy)
    return texture


FLOWERS = [
    grid([".w.w.", "wwyww", ".www.", "..1..", ".31.."], {"w": "fw", "y": "p3", "1": "g1", "3": "g4"}),
    grid([".5.5.", "55w55", ".535.", "..1..", "..14."], {"5": "g5", "w": "fw", "3": "p3", "1": "g1", "4": "g4"}),
    grid([".b.", "bwb", ".b.", ".1.", "41."], {"b": "w3", "w": "fw", "1": "g1", "4": "g4"}),
]


def flower_patch(kind):
    """What to lay on 16 pixels of grass."""
    patch = blank(16, 16)
    spots = [((1, 2, 0), (9, 8, 0), (2, 10, 2)), ((8, 1, 1), (1, 6, 1), (9, 10, 2))]
    for x, y, which in spots[kind % 2]:
        paste(patch, FLOWERS[which], x, y)
    return patch


def soft_mask(cells, size=16, period=16, seed=9, wobble=3.0, reach=0):
    """The pixels of a kind of ground, with round and uneven borders."""
    big = np.repeat(np.repeat(cells.astype(float), size, 0), size, 1)
    width = 5
    pad = np.pad(big, width, mode="edge")
    line = np.arange(-width, width + 1)
    kernel = np.exp(-(line**2) / 14.0)
    kernel /= kernel.sum()
    for axis in (0, 1):
        pad = np.apply_along_axis(lambda v: np.convolve(v, kernel, "same"), axis, pad)
    smooth = pad[width:-width, width:-width]
    rough = tiled(noise(period, 4, seed), big.shape[1], big.shape[0]) - 0.5
    return smooth + rough * wobble * 0.08 > 0.5 - reach * 0.08


PEBBLES = [
    grid(["33.", "122"], {"3": "p3", "2": "p2", "1": "p1"}),
    grid([".33.", "3221", ".11."], {"3": "p3", "2": "p2", "1": "p1"}),
    grid(["11"], {"1": "p1"}),
    grid(["3"], {"3": "p3"}),
]


def earth(size=32, seed=21, patches=True):
    """Trodden earth with pebbles."""
    texture = blank(size, size, "p2")
    soft = noise(size, 8, seed) * 0.6 + noise(size, 4, seed + 1) * 0.4
    if patches:
        texture[soft > 0.68] = INDEX["p3"]
        texture[soft < 0.26] = INDEX["p1"]
    stamp_round(texture, PEBBLES, scatter(size, PEBBLES, size * size // 80, seed + 2, 5))
    return texture


def past_the_edge(lay):
    """Lets ground go on outside the area, so that no border is drawn there."""

    def laid(picture, mask, *rest):
        wide = np.pad(picture, 32, mode="edge")
        lay(wide, np.pad(mask, 32, mode="edge"), *rest)
        picture[:] = wide[32:-32, 32:-32]

    return laid


@past_the_edge
def lay_path(picture, mask, texture):
    """Earth where `mask` is, lower than the grass around it."""
    earth_here = tiled(texture, picture.shape[1], picture.shape[0])
    picture[mask] = earth_here[mask]
    above = mask & ~shift(mask, 0, 1)
    second = mask & ~shift(mask, 0, 2) & ~above
    picture[above] = INDEX["t1"]
    picture[second] = INDEX["p1"]
    side = mask & ~shift(mask, 1, 0) & ~above
    picture[side] = INDEX["p1"]
    # Blades hang over the upper edge, and the lower one is lit.
    rows, columns = np.indices(mask.shape)
    hang = above & ((columns * 5 + columns // 3) % 4 == 0)
    picture[hang] = INDEX["g2"]
    rim = ~mask & shift(mask, 0, 1)
    picture[rim] = INDEX["g4"]
    left = ~mask & shift(mask, 1, 0) & ~rim
    picture[left] = INDEX["g2"]
    lip = ~mask & shift(mask, 0, -1)
    picture[lip] = INDEX["g2"]


def water(size=32, seed=33):
    """Calm water: long low ripples and a few glints."""
    rows, columns = np.indices((size, size))
    turn = 2 * np.pi / size
    bend = 2.2 * np.sin(columns * turn * 2 + 0.6) + 1.3 * np.sin(columns * turn * 3)
    ripple = np.sin((rows * 4) * turn + bend * 0.5) + (noise(size, 4, seed) - 0.5) * 1.5
    texture = blank(size, size, "w1")
    texture[ripple > 1.0] = INDEX["w2"]
    texture[ripple < -1.38] = INDEX["g0"]
    shapes = (["3333", "..33"], [".33333"], ["33"])
    glints = [grid(rows, {"3": "w3"}) for rows in shapes]
    stamp_round(texture, glints, scatter(size, glints, size * size // 170, seed + 2, 9))
    return texture


@past_the_edge
def lay_water(picture, mask, texture, bank=("p3", "p1")):
    """Water behind a bank, with foam along it."""
    here = tiled(texture, picture.shape[1], picture.shape[0])
    picture[mask] = here[mask]
    top = mask & ~shift(mask, 0, 1)
    edge = mask & ~(shift(mask, 1, 0) & shift(mask, -1, 0) & shift(mask, 0, -1) & shift(mask, 0, 1))
    inner = edge.copy()
    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        inner |= shift(edge, dx, dy)
    inner &= mask
    second = inner.copy()
    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        second |= shift(inner, dx, dy)
    second &= mask & ~inner
    picture[second] = INDEX["w2"]
    picture[inner] = INDEX["w3"]
    picture[edge] = INDEX["fw"]
    # The far bank is seen from the front: it has a height.
    for depth, color in enumerate((bank[1], "t1", "g0")):
        wall = mask & shift(top, 0, depth) if depth else top
        picture[wall] = INDEX[color]


LEAVES = "g0 g0 g1 g1 g2 g2 g3 g3 g4 g5"


def canopy(size, lobes, names=LEAVES, seed=1, leaf=0.5):
    """A crown of leaves: `lobes` are balls (x, y, r), the back ones first.

    Each ball is lit, and so is the crown as a whole, or it would look like a
    heap of balls: what lies on its lower right is in the shade of the rest.
    """
    width, height = size
    rows, columns = np.indices((height, width)) + 0.5
    out = blank(width, height)
    rng = np.random.default_rng(seed)
    # Leaves are two or three pixels that catch the light together.
    speck = rng.random((height, width))
    speck = np.maximum(speck, np.maximum(shift(speck, 1, 0), shift(speck, 0, 1) * 0.9))
    crown = 0.36 - 0.30 * columns / width - 0.42 * rows / height
    for x, y, r in lobes:
        dx, dy = (columns - x) / r, (rows - y) / (r * 0.94)
        angle = np.arctan2(dy, dx)
        far = np.hypot(dx, dy) / (1 + 0.06 * np.sin(angle * 6 + x) + 0.06 * np.sin(angle * 11 + y))
        inside = far < 1
        facing = dx * LAMP[0] + dy * LAMP[1] + np.sqrt(np.clip(1 - far**2, 0, 1)) * LAMP[2]
        value = 0.40 + facing * 0.40 + crown + (speck - 0.68) * leaf
        value[(far > 0.8) & (facing < 0.35)] -= 0.16
        colors = dithered(value, names)
        out[inside] = colors[inside]
    rim = (out > 0) & ~(shift(out > 0, -1, 0) & shift(out > 0, 0, -1))
    out[rim] = INDEX["g0"]
    return out


def trunk(width, height):
    """A stem with roots, round and lit on its left."""
    rows, columns = np.indices((height, width)) + 0.5
    half = 3.6 + np.clip(rows - height + 6, 0, 6) ** 1.6 * 0.42
    across = (columns - width / 2) / half
    bark = np.sin(columns * 2.4 + np.sin(rows * 0.7) * 1.2) * 0.14
    out = blank(width, height)
    colors = dithered(0.52 - across * 0.42 + bark - np.clip(5 - rows, 0, 5) * 0.09, "t0 t0 t1 p1 p2")
    inside = np.abs(across) < 1
    out[inside] = colors[inside]
    return out


def shade(picture, x, y, rx, ry):
    """The shadow of something on grass: each green becomes the next darker."""
    rows, columns = np.indices(picture.shape)
    inside = ((columns + 0.5 - x) / rx) ** 2 + ((rows + 0.5 - y) / ry) ** 2 < 1
    darken(picture, inside)


DARKER = {"g5": "g3", "g4": "g2", "g3": "g2", "g2": "g1", "g1": "g0", "p3": "p1", "p2": "p1", "p1": "t1"}


def darken(picture, where):
    """Shadow on the ground."""
    before = picture.copy()
    for light, dark in DARKER.items():
        picture[where & (before == INDEX[light])] = INDEX[dark]


CROWNS = [
    [(14, 17, 10), (34, 16, 10), (24, 10, 10), (9, 27, 8.5), (40, 27, 8.5), (24, 23, 12), (16, 34, 9), (32, 35, 9.5)],
    [(24, 9, 9), (13, 15, 9.5), (35, 15, 9.5), (24, 19, 11), (9, 28, 8.5), (39, 28, 8.5), (18, 32, 10), (31, 34, 9.5)],
]


def tree(kind=0):
    """A broad tree, 48 pixels wide and 56 high, without its shadow."""
    out = blank(48, 56)
    paste(out, trunk(22, 18), 13, 38)
    paste(out, canopy((48, 45), CROWNS[kind], seed=5 + kind), 0, 0)
    return out
