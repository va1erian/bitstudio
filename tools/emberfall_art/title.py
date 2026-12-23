"""The title: a burning name over the land where the flame was lost."""

import numpy as np

from core import INDEX, blank, grid, noise, shift
from scenery import WIDTH, around, bands, mountains, ridge
from sculpt import curve, ellipse, polygon

HEIGHT = 224
GLOW = 150
LOGO = 56
LETTERS_TOP = 17

# Letters are 36 high. Each is a list of closed lines; what lies in an even
# number of them is a hole.
STEM = [(0, 0), (11, 0), (11, 2), (9, 4), (9, 32), (11, 34), (11, 36), (0, 36), (0, 34), (2, 32), (2, 4), (0, 2)]
LETTERS = {
    "E": (22, [[(0, 0), (20, 0), (21, 9), (18, 9), (15, 4), (9, 4), (9, 16), (12, 16), (14, 13), (16, 13), (16, 23), (14, 23), (12, 20), (9, 20), (9, 32), (15, 32), (19, 26), (22, 26), (21, 36), (0, 36), (0, 34), (2, 32), (2, 4), (0, 2)]]),
    "M": (31, [[(0, 0), (9, 0), (15.5, 18), (22, 0), (31, 0), (31, 2), (29, 4), (29, 32), (31, 34), (31, 36), (20, 36), (20, 34), (22, 32), (22, 12), (16.5, 28), (14, 28), (7, 11), (7, 32), (9, 34), (9, 36), (0, 36), (0, 34), (3, 32), (3, 4), (0, 2)]]),
    "B": (22, [[(0, 0), (14, 0), (19, 3), (20, 9), (18, 14), (15, 17), (20, 20), (22, 26), (20, 33), (15, 36), (0, 36), (0, 34), (2, 32), (2, 4), (0, 2)], [(9, 4), (12, 5), (13, 9), (12, 14), (9, 15)], [(9, 19), (13, 20), (15, 26), (13, 31), (9, 32)]]),
    "R": (24, [[(0, 0), (14, 0), (20, 3), (21, 10), (19, 16), (15, 18), (21, 32), (24, 34), (24, 36), (15, 36), (9, 20), (9, 32), (11, 34), (11, 36), (0, 36), (0, 34), (2, 32), (2, 4), (0, 2)], [(9, 4), (12, 5), (14, 10), (12, 15), (9, 16)]]),
    "F": (21, [[(0, 0), (20, 0), (21, 9), (18, 9), (15, 4), (9, 4), (9, 16), (12, 16), (14, 13), (16, 13), (16, 23), (14, 23), (12, 20), (9, 20), (9, 32), (11, 34), (11, 36), (0, 36), (0, 34), (2, 32), (2, 4), (0, 2)]]),
    "A": (26, [[(10, 0), (16, 0), (24, 32), (26, 34), (26, 36), (15, 36), (15, 34), (17, 32), (16, 26), (8, 26), (7, 32), (9, 34), (9, 36), (0, 36), (0, 34), (2, 32)], [(12, 8), (15, 22), (9, 22)]]),
    "L": (20, [STEM[:4] + [(9, 32), (14, 32), (17, 26), (20, 26), (19, 36), (0, 36), (0, 34), (2, 32), (2, 4), (0, 2)]]),
}

SPACE = {"A": -2}


def name():
    """Where the letters of the logo are."""
    size = (224, LOGO)
    out = np.zeros((LOGO, 224), bool)
    widths = [LETTERS[letter][0] + SPACE.get(letter, 0) for letter in "EMBERFALL"]
    x = (224 - sum(widths) - 8) // 2
    for letter, width in zip("EMBERFALL", widths):
        for line in LETTERS[letter][1]:
            out ^= polygon(size, [(x + px, LETTERS_TOP + py) for px, py in line])
        x += width + 1
    return out


def logo():
    """The name of the game, on fire."""
    face = name()
    rows, columns = np.indices(face.shape)
    out = blank(224, LOGO)
    # Flames stand on the letters and lean a little.
    lick = noise(256, 8, 101)[:LOGO, :224] * 0.55 + noise(256, 4, 102)[:LOGO, :224] * 0.45
    above = np.zeros(face.shape)
    for up in range(1, 17):
        above = np.maximum(above, shift(face, up // 4, -up) * (1 - up / 17))
    heat = above + (lick - 0.60) * 1.7
    for least, color in ((0.12, "wine"), (0.24, "red"), (0.42, "ember"), (0.66, "gold")):
        out[(heat > least) & (above > 0)] = INDEX[color]
    rim = face.copy()
    for dx in (-2, -1, 0, 1, 2):
        for dy in (-2, -1, 0, 1, 2, 3):
            if abs(dx) + abs(dy) < 4:
                rim |= shift(face, dx, dy)
    out[rim] = INDEX["ink"]
    # Molten at the top, embers at the foot.
    tone = (rows - LETTERS_TOP) / 36 + (lick - 0.5) * 0.12
    colors = bands(np.clip(tone, 0, 1), "white gold gold ember ember red wine", 0.55)
    out[face] = colors[face]
    light = face & ~(shift(face, 1, 0) & shift(face, 0, 1))
    dark = face & ~(shift(face, -1, 0) & shift(face, 0, -1))
    brighter = {"wine": "red", "red": "ember", "ember": "gold", "gold": "white"}
    before = out.copy()
    for low, high in brighter.items():
        out[light & (before == INDEX[low])] = INDEX[high]
        out[dark & ~light & (before == INDEX[high])] = INDEX[low]
    return out


STARS = [grid(["w"], {"w": "h4"}), grid([".b.", "bwb", ".b."], {"w": "h4", "b": "h1"}), grid(["b"], {"b": "h2"})]


def land():
    """Night falls; far away the stolen fire glows."""
    out = blank(WIDTH, HEIGHT, "ink")
    rows, columns = np.indices(out.shape)
    far = np.abs((columns - 150 + 128) % WIDTH - 128) / WIDTH
    tone = np.clip((rows / GLOW) ** 1.5 * (1.06 - far * 0.5), 0, 1)
    out[:GLOW] = bands(tone[:GLOW], "ink m1 h0 h1 h2 h3 h4", 1.0)
    rng = np.random.default_rng(5)
    for _ in range(46):
        around(out, STARS[int(rng.integers(0, 3))], int(rng.integers(0, WIDTH)), int(rng.integers(0, 84)))
    cloud = noise(WIDTH, 32, 111) * 0.6 + noise(WIDTH, 8, 112) * 0.4
    cloud = cloud[(np.arange(HEIGHT) * 3.6).astype(int) % WIDTH] > 0.60
    cloud &= (rows > 84) & (rows < GLOW)
    out[cloud] = bands(np.clip(tone - 0.24, 0, 1), "ink m1 h0 h1 h2 h3 h4", 0.4)[cloud]
    under = cloud & ~shift(cloud, 0, -1)
    out[under] = bands(np.clip(tone + 0.12, 0, 1), "ink m1 h0 h1 h2 h3 h4", 0)[under]
    volcano(out)
    mountains(out, GLOW + 6, 31, 24, "m2", "m1", "h2")
    firs(out, ridge(3, GLOW - 2, GLOW + 10), "n1", "n2", (7, 11), 201)
    firs(out, ridge(9, GLOW + 14, GLOW + 24), "g0", "n1", (12, 19), 202)
    firs(out, ridge(17, GLOW + 34, GLOW + 42), "n0", "g0", (20, 32), 203)
    out[GLOW + 46 :] = INDEX["n0"]
    cliff(out)
    return out


def fir(high, dark, light, rng):
    """One fir, with boughs that hang and catch the light on the left."""
    half = high // 4 + 1
    out = blank(half * 2 + 1, high)
    tier = max(3, high // 5)
    for y in range(high):
        reach = min(half, (y % tier) * 0.6 + y / high * half * 0.75 + rng.random() * 0.8)
        out[y, half - int(reach) : half + int(reach) + 1] = INDEX[dark]
        if y % tier >= tier - 2 and reach > 1:
            out[y, half - int(reach) : half - int(reach) // 3] = INDEX[light]
    return out


def firs(out, top, dark, light, sizes, seed):
    """A hill with a wood on it."""
    rows = np.indices(out.shape)[0]
    out[rows >= top] = INDEX[dark]
    rng = np.random.default_rng(seed)
    x = 0
    while x < WIDTH:
        tree = fir(int(rng.integers(*sizes)), dark, light, rng)
        around(out, tree, x - tree.shape[1] // 2, int(top[x]) - tree.shape[0] + 3)
        x += int(rng.integers(2, max(4, tree.shape[1] - 1)))


def volcano(out):
    """The mountain of the wyrm, burning at its top."""
    rows, columns = np.indices(out.shape)
    rough = noise(WIDTH, 8, 121)[:HEIGHT]
    top, middle = 92, 150
    down = np.maximum(rows - top, 0)
    reach = 8 + down**1.15 * 0.72 + (rough - 0.5) * 5
    crater = np.abs(columns - middle) < 6
    inside = (rows >= top + crater * 2) & (rows < GLOW + 8) & (np.abs(columns - middle) < reach)
    ribs = noise(WIDTH, 16, 124).T[:HEIGHT] * 0.5
    side = (columns - middle) / np.maximum(reach, 1) + (rough - 0.5) * 0.7 + ribs - 0.25
    out[inside] = bands(np.clip(0.55 - side * 0.8, 0, 1), "ink ink m1 m1 h0", 0.5)[inside]
    out[inside & crater & (rows < top + 5)] = INDEX["h4"]
    streams = [
        [(148, 95, 1.8), (150, 102, 1.6), (146, 110, 1.4), (149, 118, 1.1), (143, 127, 0.9), (144, 137, 0.6), (138, 146, 0.5)],
        [(147, 112, 0.9), (155, 120, 0.8), (157, 129, 0.6), (163, 137, 0.5)],
        [(145, 126, 0.6), (136, 132, 0.5), (133, 139, 0.5)],
    ]
    for stream in streams:
        for x, y, r in curve(stream):
            x, y, r = int(round(x)), int(y), int(round(r))
            out[y, x - r : x + r + 1] = INDEX["h3"]
            if r:
                out[y, x] = INDEX["h4"]
    smoke = ellipse((WIDTH, HEIGHT), middle + 10, top - 12, 26, 9, -0.35)
    smoke &= noise(WIDTH, 8, 122)[:HEIGHT] + noise(WIDTH, 4, 123)[:HEIGHT] * 0.4 > 0.62
    out[smoke] = INDEX["m2"]
    out[smoke & ~shift(smoke, 0, -1)] = INDEX["h3"]


def cliff(out):
    """The rock in front, on which the heroes stand."""
    rows, columns = np.indices(out.shape)
    line = noise(WIDTH, 8, 131)[3] * 3
    edge = 186 + np.maximum(0, np.abs(columns - 100) - 52) * 0.8 + line
    rock = rows > edge
    out[rock] = INDEX["n0"]
    out[rock & (rows < edge + 2)] = INDEX["g2"]
    out[rock & (rows >= edge + 2) & (rows < edge + 4) & (columns % 3 != 1)] = INDEX["g0"]
    blades = rock & (rows < edge + 1) & (columns % 5 == 0)
    out[shift(blades, 0, -1) | shift(blades, 1, -2)] = INDEX["g2"]
