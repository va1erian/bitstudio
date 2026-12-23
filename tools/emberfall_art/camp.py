"""The camp in the woods at night, behind the menu, and the party at its fire.

The picture is 256 pixels wide and goes round like the landscapes of a fight. The
windows of the menu cover it down to line 112, except for the sides that a Mega
Drive shows.
"""

import numpy as np

import heads
from core import INDEX, blank, grid, noise, paste, shift
from fighters import clothes
from people import drawing
from relief import lit
from scenery import BLADES, BUSHES, HEIGHT, SIDE, WIDTH, around, bands
from sculpt import curve

WINDOWS, EDGE = 112, 132
# The middle of the fire, where its light comes from.
FIRE = (128, 180)
GROUND = "n0 g0 g0 g1 g1 g2 g2 g3 g4 g5"
BARK = "n0 n0 t0 t0 t1 p1 p2"


def light(rows, columns, reach=104):
    """How bright the fire makes a place on the ground, from 0 to 1."""
    far = np.hypot(columns - FIRE[0], (rows - FIRE[1]) * 1.9) / reach
    return np.clip(1 - far, 0, 1)


def stem(out, x, half, foot, seed):
    """A tree whose crown is above the picture, lit on the side of the fire."""
    grain = noise(64, 4, seed)
    near = max(0.0, 1 - abs(x - FIRE[0]) / 150) * (foot - 88) / 50
    side = 1 if x < FIRE[0] else -1
    rows = np.arange(foot)
    for y in rows:
        reach = half + max(0, y - foot + 8) ** 2 * 0.08
        for column in range(int(x - reach), int(x + reach) + 1):
            turn = (column - x) / reach * side
            low = np.clip((y - 40) / (foot - 40), 0, 1)
            value = 0.12 + near * low * (0.3 + turn * 0.75) + (grain[y // 3 % 64, column * 2 % 64] - 0.5) * 0.28
            color = BARK.split()[int(np.clip(value * 7, 0, 6))]
            out[y, column % WIDTH] = INDEX[color]


def log(length):
    """A trunk to sit on, seen from the side, with the cut at its right end."""
    out = blank(length, 11)
    rows, columns = np.indices(out.shape)
    grain = noise(64, 4, 77)[:11, :][:, np.arange(length) % 64]
    value = 0.85 - rows / 11 * 0.8 + (grain - 0.5) * 0.4
    out[:] = bands(np.clip(value, 0, 1), "t0 t0 t1 t1 p1 p2", 0.3)
    out[10], out[0, 0], out[10, 0] = INDEX["n0"], 0, 0
    cut = ((columns - length + 5) / 4.5) ** 2 + ((rows - 5) / 5.4) ** 2
    out[cut < 1.1] = INDEX["t0"]
    out[cut < 0.75] = INDEX["p2"]
    out[cut < 0.3] = INDEX["p1"]
    out[(cut >= 1.1) & (columns > length - 6)] = 0
    return out


def tent():
    """A tent of canvas; its left side is towards the fire."""
    out = blank(72, 50)
    rows, columns = np.indices(out.shape)
    fold = noise(64, 8, 15)[:50, :][:, np.arange(72) % 64] - 0.5
    front = np.abs(columns - 26) < (rows - 3) * 0.52
    roof = (columns >= 26 + (rows - 3) * 0.52) & (columns < 52 + (rows - 3) * 0.36) & (rows >= 3)
    out[roof] = bands(np.clip(0.42 - (columns - 40) / 90 + fold * 0.5, 0, 1), "t0 t0 t1 t1 p1", 0.7)[roof]
    out[front] = bands(np.clip(0.95 - columns / 75 + fold * 0.5, 0, 1), "t1 p1 p2 p3 p3", 0.7)[front]
    door = np.abs(columns - 25) < (rows - 16) * 0.24
    out[door] = INDEX["n0"]
    out[shift(door, -1, 0) & ~door] = INDEX["t0"]
    pole = np.abs(columns - 26) < 1
    out[pole & (rows < 5)] = INDEX["p1"]
    ridge = (rows == 3) & (columns > 26) & (columns < 52)
    out[ridge] = INDEX["p2"]
    out[49][out[49] > 0] = INDEX["n0"]
    return out


def camp():
    """A clearing between old trees; everything is lit by the fire."""
    out = blank(WIDTH, HEIGHT, "n0")
    rows, columns = np.indices(out.shape)
    mist = noise(WIDTH, 32, 41)[:HEIGHT] * 0.4 + rows / EDGE * 0.42 - 0.22
    out[:EDGE] = bands(np.clip(mist, 0, 1), "n0 n0 g0 g0 n1", 0.8)[:EDGE]
    for x in range(4, WIDTH, 17):
        stem(out, x + x * 7 % 9, 2 + x % 2, EDGE - 6 + x % 5, x)
    patch = noise(WIDTH, 16, 23)[:HEIGHT] * 0.6 + noise(WIDTH, 4, 24)[:HEIGHT] * 0.4 - 0.5
    glow = light(rows, columns)
    out[EDGE:] = bands(np.clip(0.1 + glow * 0.85 + patch * 0.42, 0, 1), GROUND, 0.5)[EDGE:]
    for x in range(0, WIDTH, 7):
        bush = BUSHES[x % 2].copy()
        if abs(x - FIRE[0]) > 40:
            for bright, less in (("g2", "g0"), ("g1", "g0"), ("g3", "g1"), ("g4", "g1")):
                bush[bush == INDEX[bright]] = INDEX[less]
        around(out, bush, x, EDGE - 5 + x * 5 % 4)
    for x, half, foot, seed in ((14, 9, 146, 61), (56, 6, 137, 62), (100, 5, 134, 63), (244, 9, 150, 64)):
        stem(out, x, half, foot, seed)
    trodden(out, rows, columns)
    paste(out, tent(), 176, 114)
    paste(out, log(44), 60, 180)
    paste(out, log(44), 158, 182)
    paste(out, log(40), 122, 211)
    hearth(out)
    rng = np.random.default_rng(5)
    for _ in range(26):
        x, y = int(rng.integers(0, WIDTH)), int(rng.integers(EDGE + 8, HEIGHT - 8))
        if light(y, x) < 0.55:
            blade = BLADES[int(rng.integers(0, 3))].copy()
            for bright, less in (("g2", "g1"), ("g3", "g1"), ("g4", "g2"), ("g5", "g3")):
                blade[blade == INDEX[bright]] = INDEX[less]
            around(out, blade, x, y)
    out[:WINDOWS, SIDE - 8 : WIDTH - SIDE + 8] = 0
    return out


def trodden(out, rows, columns):
    """Bare earth around the fire."""
    rough = noise(WIDTH, 8, 31)[:HEIGHT]
    far = np.hypot(columns - FIRE[0], (rows - FIRE[1] - 4) * 2.1) + rough * 14
    value = 1.05 - far / 62 + (noise(WIDTH, 4, 32)[:HEIGHT] - 0.5) * 0.3
    out[far < 46] = bands(np.clip(value, 0, 1), "t0 t1 p1 p1 p2 p3", 0.5)[far < 46]


def hearth(out):
    """Crossed sticks in a ring of stones; the flames are a sprite."""
    key = {"0": "n0", "1": "t0", "2": "t1", "3": "p1", "4": "p2"}
    stone = grid([".444..", "443321", "332211", ".1110."], key)
    x, y = FIRE
    for turn in range(10):
        angle = turn / 10 * 2 * np.pi
        dx, dy = round(np.cos(angle) * 20), round(np.sin(angle) * 7)
        paste(out, stone, x + dx - 3, y + dy - 1)
    for path in ([(x - 13, y + 4), (x + 9, y - 4)], [(x + 13, y + 4), (x - 9, y - 4)]):
        for px, py, _ in curve([(*point, 1) for point in path], 26):
            out[int(py) : int(py) + 3, int(px)] = [INDEX["p1"], INDEX["t1"], INDEX["n0"]]


def sitting(who, low):
    """A hero who looks into the fire on the left; `low` with the head down."""
    out = blank(24, 32)
    paste(out, clothes(who, "kneel"), 0, 17)
    paste(out, heads.head(who, 2)[: 17 - low], 2, 2 + low)
    if low:
        eyes = out[8:15, 2:9]
        eyes[np.isin(eyes, [INDEX["white"], INDEX["navy"]])] = INDEX["skin"]
    return lit(out)


def from_behind(who, low):
    """A hero on a log with the back to us."""
    whole = drawing(who, "back", "stand")
    out = blank(24, 32)
    paste(out, whole[16:27], 0, 21)
    paste(out, whole[: 18 - low], 0, 5 + low)
    return lit(out)


def party():
    """The knight, the mage and the ranger, each awake and nodding."""
    pictures = [draw(who, low) for draw, who in ((sitting, "knight"), (sitting, "mage"), (from_behind, "ranger")) for low in (0, 1)]
    return np.hstack(pictures)
