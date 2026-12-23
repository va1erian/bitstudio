"""The landscapes behind a fight.

They are 256 pixels wide and go round, because a Mega Drive shows 320. The
windows of a fight cover the lines from 152 to 216, except for the sides of that
wider picture; what is behind them is left out.
"""

import numpy as np

from cave import boulders, crystal
from core import INDEX, blank, grid, ids, noise, paste, shift
from sculpt import curve
from terrain import GREEN

WIDTH, HEIGHT = 256, 224
HORIZON, WINDOWS, BELOW = 66, 152, 216
SIDE = 40
BAYER = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16


def around(picture, thing, x, y):
    """Pastes something that may go over the left or the right side."""
    for turn in (-WIDTH, 0, WIDTH):
        paste(picture, thing, x + turn, y)


def bands(value, names, dither=0.6):
    """Shades from 0 to 1 as colours, dithered where two of them meet."""
    height, width = value.shape
    pattern = np.tile(BAYER, (height // 4 + 1, width // 4 + 1))[:height, :width]
    colors = ids(names)
    step = value * (len(colors) - 1) + (pattern - 0.5) * dither + 0.5
    return colors[np.clip(step.astype(int), 0, len(colors) - 1)]


def ridge(seed, low, high, cells=(64, 32, 16)):
    """The height of a chain of hills for each column; it goes round."""
    line = sum(noise(WIDTH, cell, seed + cell)[7] * cell for cell in cells) / sum(cells)
    line = (line - line.min()) / (line.max() - line.min())
    return (low + line * (high - low)).astype(int)


def ground(names, seed, dark_far=0.15):
    """A plain that comes nearer: its patches grow towards the player."""
    height = HEIGHT - HORIZON
    near = np.clip(np.arange(height) / (WINDOWS - HORIZON), 0, 1)[:, None]
    parts = [noise(WIDTH, cell, seed + cell) for cell in (4, 8, 16, 32)]
    value = np.zeros((height, WIDTH))
    for at, part in enumerate(parts):
        # Far away things are flat: rows are squeezed there.
        squeeze = (np.arange(height) * (3.2 - at * 0.6)).astype(int) % WIDTH
        weight = np.clip(1 - np.abs(near * 3 - at), 0, 1)
        value += part[squeeze] * weight
    value = 0.5 + (value - 0.5) * 0.9 + (near - 0.5) * dark_far
    return bands(np.clip(value, 0, 1), names, 0.35)


def mountains(picture, base, seed, high, light, dark, snow):
    """Far mountains, lit from the left."""
    rng = np.random.default_rng(seed)
    x = 0
    while x < WIDTH:
        top = int(rng.integers(high // 2, high))
        half = int(top * rng.uniform(1.1, 1.5))
        peak = blank(half * 2, top)
        lean = np.cumsum(rng.choice([-1, 0, 0, 1], top))
        for row in range(top):
            reach = int((row + 1) / top * half) + int(rng.integers(0, 2))
            middle = half + lean[row]
            peak[row, max(0, half - reach) : half + reach] = INDEX[dark]
            peak[row, max(0, half - reach) : max(0, middle)] = INDEX[light]
            if row < top * 0.32 + rng.integers(0, 4):
                peak[row, max(0, half - reach) : max(0, middle)] = INDEX[snow]
        around(picture, peak, x - half, base - top)
        x += int(half * rng.uniform(0.7, 1.2))


BUSHES = [
    grid(["...44...", ".4433...", "44332.33", "43322332", "33221321", "22111211"], GREEN),
    grid(["..44...", ".43344.", "4332332", "3221221", "2111111"], GREEN),
]

BLADES = [
    grid(["....5...", ".5..4..5", ".4.45.4.", "..4434..", "..3432..", "...22..."], GREEN),
    grid(["..5..", "5.4.5", "44.4.", ".343.", "..2.."], GREEN),
    grid(["4.4", "33.", ".2."], GREEN),
]
BLOOMS = [
    grid([".w.w", "wwww", ".ww.", ".1..", ".1.."], {"w": "h4", "1": "g1"}),
    grid(["r.r", "rrr", ".1.", ".1."], {"r": "h3", "1": "g1"}),
]


def sprinkle(picture, stamps, count, seed, top=HORIZON + 4):
    """Lays things on the ground, the small ones far away."""
    rng = np.random.default_rng(seed)
    count = count * (HEIGHT - top) // (WINDOWS - top)
    for y in sorted(rng.integers(top, HEIGHT - 6, count)):
        near = min((y - top) / (WINDOWS - top), 1)
        order = int(np.clip((1 - near) * len(stamps) + rng.uniform(-0.6, 0.6), 0, len(stamps) - 1))
        around(picture, stamps[order], int(rng.integers(0, WIDTH)), int(y))


def evening():
    """The sky after the sun has gone, with long clouds."""
    sky = np.linspace(0, 1, HORIZON)[:, None] ** 0.85 * np.ones((1, WIDTH))
    out = bands(sky, "h0 h1 h2 h3 h4", 1.0)
    puff = noise(WIDTH, 32, 5) * 0.6 + noise(WIDTH, 8, 6) * 0.4
    puff = puff[(np.arange(HORIZON) * 3.4).astype(int) % WIDTH]
    cloud = puff > 0.60
    out[cloud] = bands(sky + 0.22, "h1 h2 h3 h4", 0.4)[cloud]
    lit = cloud & ~shift(cloud, 0, -1)
    out[lit] = bands(sky + 0.5, "h2 h3 h4", 0)[lit]
    return out


def meadow():
    """Open land in the evening."""
    out = blank(WIDTH, HEIGHT, "g2")
    out[:HORIZON] = evening()
    mountains(out, HORIZON + 1, 12, 34, "m2", "m1", "h3")
    rows = np.indices(out.shape)[0]
    for seed, low, high, colors in ((3, HORIZON - 12, HORIZON - 3, ("n1", "g1")), (9, HORIZON - 5, HORIZON + 3, ("g1", "g0"))):
        top = ridge(seed, low, high)
        hill = (rows >= top) & (rows < HORIZON + 5)
        out[hill] = INDEX[colors[0]]
        out[hill & (rows > top + 3)] = INDEX[colors[1]]
    out[HORIZON:] = ground("g1 g2 g2 g3 g3 g4", 21)
    rng = np.random.default_rng(6)
    for x in range(0, WIDTH, 5):
        around(out, BUSHES[int(rng.integers(0, 2))], x, HORIZON - 5 + int(rng.integers(0, 4)))
    sprinkle(out, BLADES, 90, 14)
    sprinkle(out, BLOOMS, 16, 15, HORIZON + 24)
    return out


def trunk(out, x, half, foot, names, seed):
    """An old tree whose crown is above the picture."""
    rng = np.random.default_rng(seed)
    colors = ids(names)
    grain = noise(64, 4, seed)
    bend = rng.uniform(-0.12, 0.12)
    for y in range(foot):
        spread = max(0, y - foot + 9) ** 2 * 0.09 + max(0, 24 - y) * 0.12
        reach = half + spread
        middle = x + (y - foot) * bend
        for column in range(int(middle - reach), int(middle + reach) + 1):
            side = (column - middle) / reach
            value = 0.62 - side * 0.5 + (grain[y // 3 % 64, column * 2 % 64] - 0.5) * 0.7
            out[y, column % WIDTH] = colors[int(np.clip(value * len(colors), 0, len(colors) - 1))]
        for edge in (int(middle - reach), int(middle + reach)):
            out[y, edge % WIDTH] = colors[0]


def woods():
    """Between old trees, where a little light comes down."""
    out = blank(WIDTH, HEIGHT, "n0")
    rows, columns = np.indices((HORIZON + 6, WIDTH))
    mist = noise(WIDTH, 32, 41)[: HORIZON + 6] * 0.5 + rows / (HORIZON + 6) * 0.62 - 0.1
    out[: HORIZON + 6] = bands(np.clip(mist, 0, 1), "n0 g0 n1 n2", 0.9)
    for x in range(7, WIDTH, 15):
        trunk(out, x + x * 7 % 9, 2 + x % 2, HORIZON + 1, "g0 g0 n1", x)
    out[HORIZON:] = ground("g0 g1 g1 g2 g2 g3", 47)
    rng = np.random.default_rng(8)
    for x in range(0, WIDTH, 6):
        dark = BUSHES[int(rng.integers(0, 2))].copy()
        for light, less in (("g2", "g1"), ("g3", "g2"), ("g4", "g2")):
            dark[dark == INDEX[light]] = INDEX[less]
        around(out, dark, x, HORIZON - 4 + int(rng.integers(0, 4)))
    # Light falls in slanting shafts, on the ground too.
    lighter = {"n0": "g0", "g0": "n1", "n1": "n2", "g1": "g2", "g2": "g3", "g3": "g4"}
    for x, wide in ((70, 16), (170, 22)):
        rows, columns = np.indices(out.shape)
        inside = ((columns + rows // 2 - x) % WIDTH < wide) & ((rows + columns) % 2 == 0) & (rows < 118 - (columns % 7))
        before = out.copy()
        for dark, light in lighter.items():
            out[inside & (before == INDEX[dark])] = INDEX[light]
    for x, half, foot, seed in ((22, 8, 84, 61), (112, 6, 76, 62), (150, 9, 90, 63), (222, 7, 80, 64)):
        trunk(out, x, half, foot, "n0 t0 t0 t1 t1 p1", seed)
        for dx in range(-half - 8, half + 9, 6):
            around(out, BUSHES[dx % 2], x + dx, foot - 4 + abs(dx) // 6)
    leaves = noise(WIDTH, 16, 71) * 0.5 + noise(WIDTH, 4, 72) * 0.5
    rows = np.indices(out.shape)[0]
    crown = rows < 20 + leaves[3] * 22
    shade = bands(np.clip(leaves[:HEIGHT] * 1.2 - 0.15 + rows / 110, 0, 1), "n0 g0 g0 g1 g2 g3", 0.3)
    out[crown] = shade[crown]
    sprinkle(out, BLADES, 60, 17, HORIZON + 12)
    return out


def wilds():
    """The high land before the mountains."""
    out = blank(WIDTH, HEIGHT, "g2")
    out[:HORIZON] = evening()
    mountains(out, HORIZON + 2, 31, 52, "m2", "m1", "h4")
    mountains(out, HORIZON + 3, 36, 26, "t1", "t0", "p1")
    rows = np.indices(out.shape)[0]
    top = ridge(14, HORIZON - 4, HORIZON + 3)
    out[(rows >= top) & (rows < HORIZON + 5)] = INDEX["t0"]
    out[HORIZON:] = ground("t1 p1 p1 p1 p2 p2", 51)
    stones = [boulder(size, size) for size in (18, 12, 7)]
    sprinkle(out, stones, 12, 19, HORIZON + 6)
    sprinkle(out, BLADES, 110, 23)
    return out


def boulder(size, seed):
    """A stone that lies in the grass."""
    out = blank(size, size * 2 // 3)
    rows, columns = np.indices(out.shape)
    height, width = out.shape
    dx, dy = (columns + 0.5) / width * 2 - 1, (rows + 0.5) / height * 1.5 - 1
    inside = (dx**2 + dy**2 < 1) & (rows < height)
    value = 0.5 - dx * 0.35 - dy * 0.45 + (noise(32, 4, seed)[:height, :width] - 0.5) * 0.5
    colors = bands(np.clip(value, 0, 1), "t0 t1 p1 p2 p2", 0.2)
    out[inside] = colors[inside]
    return out


def tooth(length, half, names, seed):
    """A stalactite."""
    out = blank(half * 2 + 1, length)
    colors = ids(names)
    rng = np.random.default_rng(seed)
    for y in range(length):
        reach = half * (1 - y / length) ** 0.75
        for x in range(out.shape[1]):
            side = (x - half) / max(reach, 0.5)
            if abs(side) <= 1:
                value = 0.55 - side * 0.5 + (rng.random() - 0.5) * 0.25 - (0.15 if y % 9 == 0 else 0)
                out[y, x] = colors[int(np.clip(value * len(colors), 0, len(colors) - 1))]
    return out


def hall(glow):
    """A hall under the mountain, its far end lost in the dark."""
    wall = boulders(WIDTH, HORIZON + 8, 130, 91, "c0 c0 c1 c1 c2 c2 c3", 0.8)
    out = blank(WIDTH, HEIGHT, "c0")
    out[: HORIZON + 8] = wall
    rows, columns = np.indices(out.shape)
    # Two passages lead on.
    for x, half, top in ((74, 20, 26), (196, 27, 18)):
        rough = noise(WIDTH, 8, 93)[:HEIGHT] * 0.35
        hole = (((columns - x) / half) ** 2 + ((np.minimum(rows, HORIZON - 14) - HORIZON + 14) / (HORIZON - 14 - top)) ** 2 < 1.1 - rough) & (rows < HORIZON + 8)
        out[hole] = INDEX["ink"]
        lit = hole & ~shift(hole, 1, 1)
        out[lit] = INDEX["c3"]
        if glow:
            deep = hole & (rows > HORIZON - 16) & ((rows * 3 + columns * 5) % 7 < (rows - HORIZON + 18) // 4)
            out[deep] = INDEX[glow[0]]
    out[HORIZON + 4 :] = ground("c1 c2 c2 c3 c3 c4", 95)[4:]
    out[HORIZON + 3 : HORIZON + 5] = INDEX["c1"]
    rng = np.random.default_rng(12)
    for x in range(0, WIDTH, 13):
        length = int(rng.integers(14, 50))
        around(out, tooth(length, 3 + length // 9, "c0 c1 c2 c3 c4", x), x + int(rng.integers(-4, 5)), 0)
    return out


STONES = [
    grid(["...5544...", ".55444332.", "5444333221", "4433322211", ".11111111."], {str(n): f"c{n}" for n in range(6)}),
    grid([".554..", "544332", "433221", ".1111."], {str(n): f"c{n}" for n in range(6)}),
    grid(["54.", "321"], {str(n): f"c{n}" for n in range(6)}),
]


def cave():
    """The way through the mountain, lit by crystals."""
    out = hall(("k1",))
    for x, y in ((8, 62), (112, 58), (134, 64), (238, 60)):
        around(out, crystal(), x - 8, y - 20)
    sprinkle(out, STONES, 40, 33)
    return out


def lair():
    """Where the wyrm sleeps: the stolen fire runs through the stone."""
    out = hall(("x2", "x3"))
    for path in (
        [(0, 84), (40, 92), (70, 86), (118, 96), (160, 90), (210, 100), (256, 84)],
        [(70, 86), (84, 74), (76, 68)],
        [(160, 90), (190, 78), (196, 70)],
        [(118, 96), (100, 118), (128, 136), (120, 156)],
        [(210, 100), (236, 124), (226, 152), (244, 190), (238, 224)],
    ):
        lava(out, path)
    sprinkle(out, STONES, 40, 35)
    return out


def lava(out, path):
    """A stream of fire in a crack, wider when it is near."""
    rows, columns = np.indices(out.shape)
    far = np.full(out.shape, 99.0)
    for x, y, r in curve([(x, y, 1 + (y - 66) * 0.05) for x, y in path], 30):
        dx = np.abs(columns - x)
        dx = np.minimum(dx, WIDTH - dx)
        far = np.minimum(far, np.hypot(dx, (rows - y) * 1.8) / r)
    rough = noise(WIDTH, 4, 97)[:HEIGHT] * 0.9
    far = far + rough
    for most, color in ((3.4, "c1"), (2.8, "x1"), (2.2, "x2"), (1.7, "x3"), (1.1, "x4")):
        out[far < most] = INDEX[color]


def behind(scene):
    """A landscape without what the windows cover on every machine."""
    out = scene()
    out[WINDOWS:BELOW, SIDE : WIDTH - SIDE] = 0
    return out


SCENES = {"meadow": meadow, "woods": woods, "wilds": wilds, "cavern": cave, "lair": lair}

