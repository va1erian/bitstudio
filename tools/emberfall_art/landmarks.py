"""What stands out on the map of the land: trees, mountains and places."""

import numpy as np

import buildings as b
from core import INDEX, blank, noise, paste, shift
from light import dithered

ROCK = "t0 t0 t1 p1 p2 p3"
FIR = "g0 g0 g1 g1 g2 g3 g4"


def fir(seed=3):
    """A fir with four tiers of branches: 30 wide and 46 high."""
    out = blank(30, 46)
    paste(out, b.beam(5, 8, -0.2), 13, 38)
    rng = np.random.default_rng(seed)
    rows, columns = np.indices(out.shape) + 0.5
    speck = rng.random(out.shape) - 0.5
    for top, bottom, half in ((25, 41, 14.0), (16, 32, 11.5), (8, 22, 8.5), (0, 13, 5.5)):
        down = (rows - top) / (bottom - top)
        far = columns - 15
        # Branches hang, so the hem of a tier is a row of points.
        hem = bottom - 3.4 * np.abs(np.sin(columns * 0.62 + top)) - np.abs(far) * 0.12
        inside = (down > 0) & (rows < hem) & (np.abs(far) < 0.8 + down * half)
        value = 0.62 - far / half * 0.34 - down * 0.30 - top / 46 * 0.16 + (hem - rows < 2) * 0.12 + speck * 0.34
        out[inside] = dithered(value, FIR)[inside]
        under = shift(inside, 1, 2) & ~inside & (out > 0) & (rows > hem)
        out[under] = INDEX["g0"]
    rim = (out > 0) & ~(shift(out > 0, -1, 0) & shift(out > 0, 0, -1)) & (rows < 41)
    out[rim] = INDEX["g0"]
    return out


def peak(kind, width=52, height=52):
    """A mountain: a face in the light, one in shadow, and snow on top."""
    rng = np.random.default_rng(40 + kind)
    rows, columns = np.indices((height, width)) + 0.5
    top = width * (0.44 + kind * 0.08)
    drift = lambda size: np.cumsum(rng.choice([-0.8, 0, 0.8], height))[:, None] * size
    down = rows / height
    left, right = top * (1 - down**0.9) + drift(0.5), top + (width - top) * down**0.9 + drift(0.5)
    ridge = top + drift(0.9) + down * 3
    rough = noise(64, 4, 50 + kind)[:height, :width] - 0.5
    lit = columns < ridge
    side = np.abs(columns - ridge)
    # Gullies run down from the ridge on both sides, and spurs between them.
    gully = np.sin(side * 0.62 - rows * 0.36 + rough * 5 + kind)
    value = np.where(lit, 0.76, 0.22) + gully * 0.15 + rough * 0.16 - down * 0.06
    out = dithered(value, ROCK, 0.7)
    snow = rows < height * 0.30 + 4 * np.sin(columns * 0.9 + kind) + rough * 8
    out[snow] = dithered(np.where(lit, 0.9, 0.2) + gully * 0.2, "p1 w3 fw fw")[snow]
    foot = height - 7 * ((columns - top) / width * 1.8) ** 2 - rough * 3
    outside = (columns < left) | (columns > right) | (rows > foot)
    out[outside] = 0
    rim = (out > 0) & ~shift(out > 0, -1, 0)
    out[rim] = INDEX["t0"]
    return out


def cave_mouth():
    """A gate of rock around the dark: 38 wide and 40 high."""
    rows, columns = np.indices((40, 38)) + 0.5
    rough = noise(64, 4, 61)[:40, :38] - 0.5
    far = np.where(rows < 20, np.hypot(columns - 19, rows - 20), np.abs(columns - 19))
    rock = far + rough * 5 < 18
    out = blank(38, 40)
    angle = np.arctan2(20 - np.minimum(rows, 20), columns - 19)
    block = np.sin(angle * 9) * 0.14 + (rows.astype(int) % 9 == 0) * -0.2 * (rows > 20)
    value = 0.86 - columns / 38 * 0.5 - rows / 40 * 0.22 + rough * 0.5 + block
    out[rock] = dithered(value, ROCK, 0.8)[rock]
    hole = far + rough * 3 < 11.5
    out[hole] = INDEX["t0"]
    out[shift(hole, 2, 3) & hole] = INDEX["ink"]
    paste(out, dithered(0.6 - np.indices((3, 20))[1] / 40, "t1 p1 p2"), 9, 37)
    return out


def hill():
    """A round hill of grass: 28 wide and 17 high."""
    rows, columns = np.indices((17, 28)) + 0.5
    top = 16 - 14 * np.sqrt(np.clip(1 - ((columns - 14) / 14) ** 2, 0, 1))
    mask = rows > top
    slope = 0.92 - columns / 28 * 0.55 - (rows - top) / 17 * 0.42
    return np.where(mask, dithered(slope, "g1 g2 g3 g4 g5", 1.0), 0)


def cottage(width, height, tone=0.0):
    """A house of the hamlet, small in the distance."""
    out = blank(width, height)
    roof = height * 11 // 20
    rows, columns = np.indices((height, width))
    walls = (rows >= roof) & (columns > 1) & (columns < width - 2)
    out[walls] = b.plaster(width, height)[walls]
    sides = (columns >= (roof - rows) * 0.55) & (columns < width - (roof - rows) * 0.55) & (rows < roof)
    out[sides] = b.shingles(width, height, tone + 0.05, width)[sides]
    out[0, 6 : width - 6] = INDEX["r3"]
    out[roof] = INDEX["t0"]
    out[roof + 1 :, 2] = out[roof + 1 :, width - 3] = INDEX["t1"]
    out[-1, 2 : width - 2] = INDEX["s1"]
    for x in range(5, width - 6, 7):
        out[roof + 3 : roof + 6, x : x + 3] = INDEX["r3"]
        out[roof + 3, x : x + 3] = INDEX["t0"]
    return out


def hamlet():
    """Emberfall seen from the road: 66 wide and 46 high, its gate in front."""
    out = blank(66, 46)
    for x, y, wide, high in ((22, 0, 25, 24), (3, 7, 24, 23), (42, 6, 23, 23)):
        paste(out, cottage(wide, high), x, y)
    # A palisade with a gate, lower at the sides.
    for x in range(1, 64, 4):
        if 25 <= x < 41:
            continue
        up = 28 + int(4 * (1 - abs(x - 32) / 32))
        stake = b.beam(4, 42 - up, 0.12 - x / 66 * 0.24)
        stake[0, [0, 3]] = 0
        paste(out, stake, x, up)
    for x, tone in ((22, 0.1), (39, -0.1)):
        paste(out, b.beam(5, 25, tone), x, 21)
    paste(out, b.beam(26, 5, 0.15), 20, 20)
    out[25:44, 27:39] = dithered(np.linspace(0.1, 0.9, 19)[:, None].repeat(12, 1), "p1 p2 p3", 1.0)
    out[25:28, 27:39] = INDEX["t0"]
    return out


def shrine():
    """Four pillars and a pediment around a light: 38 wide and 46 high."""
    out = blank(38, 46)
    rows, columns = np.indices(out.shape)
    gable = (rows >= np.abs(columns - 18.5) * 0.6) & (rows < 13)
    out[gable] = dithered(0.95 - columns / 38 * 0.45 - (rows < np.abs(columns - 18.5) * 0.6 + 2) * -0.2, b.BLOCKS)[gable]
    inner = (rows >= np.abs(columns - 18.5) * 0.6 + 4) & (rows < 11)
    out[inner] = dithered(0.6 - columns / 38 * 0.5, b.BLOCKS)[inner]
    paste(out, dithered(np.tile([[1.0], [0.75], [0.5], [0.1]], (1, 38)) - columns[:4] / 38 * 0.25, b.BLOCKS), 0, 12)
    out[16:38, 4:34] = INDEX["ink"]
    flame = np.hypot(columns - 18.5, (rows - 29) * 0.75)
    glow = (rows >= 16) & (rows < 38) & (columns >= 11) & (columns < 27)
    out[glow] = dithered(1.0 - flame / 11, "ink r0 r1 r2 r3 p3", 1.0)[glow]
    for x, tone in ((3, 0.12), (10, 0.05), (24, -0.05), (31, -0.16)):
        across = np.arange(5)[None].repeat(22, 0) / 5
        paste(out, dithered(0.95 - across * 0.7 + tone, b.BLOCKS), x, 16)
        out[37, x - 1 : x + 6] = out[16, x - 1 : x + 6] = INDEX["s4" if tone > 0 else "s3"]
    for y, inset in ((38, 1), (42, 0)):
        step = np.tile([[1.0], [0.62], [0.55], [0.15]], (1, 38 - inset * 2)) - np.arange(38 - inset * 2) / 38 * 0.25
        paste(out, dithered(step, b.BLOCKS), inset, y)
    return out
