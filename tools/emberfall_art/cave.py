"""The cave of the wyrm."""

import numpy as np

import terrain as t
from core import INDEX, blank, grid, noise, paste, shift, tiled
from light import dithered
from plans import CAVE as PLAN
from stage import Stage
from village import cells, grounds

GROUND = {",": "open", ">": "door"}
WALL = 48
KEY = {"k": "ink", "0": "c0", "1": "c1", "2": "c2", "3": "c3", "4": "c4", "5": "c5", "a": "k1", "b": "k2", "c": "k3", "w": "white"}


def boulders(width, height, count, seed, names, flat=1.0, apart=5, shade=0.0):
    """Rocks packed closely, each round and lit from the upper left."""
    rng = np.random.default_rng(seed)
    points = [(x, y) for x, y, _ in t.scatter(max(width, height), [0], count, seed, apart)]
    points = [(x, y) for x, y in points if y < height]
    rows, columns = np.indices((height, width))
    best = np.full((height, width), 1e9)
    second = best.copy()
    lit = np.zeros((height, width))
    for x, y in points:
        tone = rng.random() * 0.24 - 0.12
        for ox in (-width, 0, width):
            for oy in (-height, 0, height):
                dx, dy = columns - x - ox, (rows - y - oy) * flat
                far = np.sqrt(dx**2 + dy**2)
                nearer = far < best
                second = np.where(nearer, best, np.minimum(second, far))
                lit = np.where(nearer, -(dx * 0.5 + dy * 0.85) / 9 * 5 / apart + tone, lit)
                best = np.where(nearer, far, best)
    out = dithered(0.52 + lit * 0.62 + shade, names, 0.8)
    out[second - best < 1.5] = INDEX[names.split()[0]]
    return out.astype(np.int16)


def floor(size=64):
    """Worn stone, with cracks and gravel."""
    out = blank(size, size, "c3")
    soft = noise(size, 8, 71) * 0.6 + noise(size, 4, 72) * 0.4
    out[soft > 0.66] = INDEX["c4"]
    out[soft < 0.30] = INDEX["c2"]
    marks = [
        grid(["22...", "..22.", "....2"], KEY),
        grid(["..2", ".2.", ".22", "...2"], KEY),
        grid([".44.", "4332", ".11."], KEY),
        grid(["43", "21"], KEY),
        grid(["4"], KEY),
        grid(["21"], KEY),
    ]
    t.stamp_round(out, marks, t.scatter(size, marks, 60, 73, 6))
    return out


def face(size=64):
    """A wall of rock three cells high: lit at the top, dark at its foot."""
    rows = np.indices((WALL, size))[0]
    tone = 0.10 - rows / WALL * 0.34
    return boulders(size, WALL, 34, 75, "c0 c0 c1 c1 c2 c2 c3 c4 c5", 0.75, 8, tone)


def shard(out, x, foot, half, high, lean=0):
    """A crystal of three faces: lit, clear and in the shade."""
    rows, columns = np.indices(out.shape) + 0.5
    up = foot - rows
    middle = x + up / high * lean
    tip = np.clip((high - up) / (half * 1.6), 0, 1) * half
    inside = (up > 0) & (up < high) & (np.abs(columns - middle) < tip)
    across = (columns - middle) / half
    value = np.where(across < -0.35, 0.86, np.where(across < 0.3, 0.58, 0.18)) + up / high * 0.14
    out[inside] = dithered(value, "k1 k1 k2 k3 white", 0.7)[inside]
    out[inside & ~shift(inside, -1, 0)] = INDEX["k1"]


def crystal():
    """A cluster that glows on the stones around it: 32 wide and 38 high."""
    out = blank(32, 38)
    rows, columns = np.indices(out.shape) + 0.5
    glow = np.hypot((columns - 16) / 16, (rows - 33) / 5) < 1
    out[glow] = dithered(1 - np.hypot((columns - 16) / 16, (rows - 33) / 5), "k1 k1 k2", 1.0)[glow]
    for x, foot, half, high, lean in ((8, 32, 3.4, 20, -4), (24, 32, 3.6, 18, 4), (16, 34, 5.4, 32, 0), (11, 35, 3.2, 13, -3), (21, 36, 3.6, 15, 3)):
        shard(out, x, foot, half, high, lean)
    return out


def altar():
    """A table of stone with old signs and a hollow for the ember: 44 by 38."""
    out = blank(44, 38)
    rows, columns = np.indices(out.shape) + 0.5
    names = "c1 c2 c3 c4 c5"
    for y, high, inset, tone in ((0, 12, 0, 0.30), (12, 5, 1, -0.05), (17, 14, 6, -0.12), (31, 7, 2, 0.05)):
        slab = np.zeros(out.shape, bool)
        slab[y : y + high, inset : 44 - inset] = True
        value = 0.68 - columns / 44 * 0.36 + tone - (rows > y + high - 1.6) * 0.4 + (rows < y + 1) * 0.2
        out[slab] = dithered(value, names)[slab]
    bowl = np.hypot((columns - 22) / 9, (rows - 5.5) / 4) < 1
    out[bowl] = dithered(0.1 + columns / 44 * 0.5, "ink c0 c2 c3")[bowl]
    for x in (4, 35):
        paste(out, grid(["ab.ba", ".bab.", "ab.ba", ".aaa."], KEY), x, 4)
    paste(out, grid(["..aaaaaa..", ".abccccba.", "abcwwwwcba", ".abccccba.", "..aaaaaa.."], KEY), 17, 21)
    out[38 - 1, 2:42] = INDEX["c0"]
    return out


def stairs():
    """Steps that lead up into the daylight: 32 wide and 24 high."""
    rows, columns = np.indices((24, 32)) + 0.5
    step = rows.astype(int) % 6
    value = 0.35 + rows / 24 * 0.4 - columns / 32 * 0.2 + np.choose(step, [0.28, 0.2, 0.12, -0.12, -0.2, -0.34])
    out = dithered(value, "c0 c1 c2 c3 c4 c5")
    out[:, [0, 31]] = INDEX["c0"]
    out[:, 1:3] = dithered(np.tile([[0.8, 0.5]], (24, 1)), "c1 c3 c5")
    out[:, 29:31] = INDEX["c1"]
    return out


def paint():
    plan = PLAN
    height, width = plan.shape
    picture = tiled(floor(), width * 16, height * 16).copy()
    void = np.repeat(np.repeat(plan == "@", 16, 0), 16, 1)
    wall = np.repeat(np.repeat(plan == "%", 16, 0), 16, 1)
    lay_walls(picture, plan)
    picture[void] = INDEX["c0"]
    ground = ~(void | wall)
    # The foot of a wall and the left side of a room lie in the shade.
    shade = np.zeros_like(ground)
    for depth in range(1, 7):
        shade |= shift(wall | void, 0, depth) & ground
    for depth in range(1, 4):
        shade |= shift(void, depth, 0) & ground
    before = picture.copy()
    for light, dark in (("c4", "c2"), ("c3", "c2"), ("c2", "c1")):
        picture[shade & (before == INDEX[light])] = INDEX[dark]
    rims(picture, void, ground | wall)
    lay_details(picture, plan)
    stage = Stage(picture)
    for x, y in cells(plan, "X"):
        stage.lay(crystal(), x * 16 - 8, y * 16 - 20, y)
    for thing, letter in ((altar(), "A"), (stairs(), ">")):
        places = cells(plan, letter)
        x, y = places[len(places) // 2]
        stage.lay(thing, x * 16 + 8 - thing.shape[1] // 2, y * 16 + 18 - thing.shape[0], y)
    return stage, grounds(plan, GROUND)


def lay_walls(picture, plan):
    """Faces start at the uppermost cell of rock."""
    rock = face()
    for y, x in np.argwhere(plan == "%"):
        top = y
        while top > 0 and plan[top - 1, x] == "%":
            top -= 1
        part = (y - top) % 3 * 16
        side = x % 4 * 16
        picture[y * 16 : y * 16 + 16, x * 16 : x * 16 + 16] = rock[part : part + 16, side : side + 16]
        if y == top:
            line = picture[y * 16 : y * 16 + 3, x * 16 : x * 16 + 16]
            line[0] = INDEX["c5"]
            line[1] = INDEX["c4"]
            line[2, ::3] = INDEX["c4"]


def rims(picture, void, room):
    """The top of the rock around the rooms, fading into the dark."""
    height, width = void.shape
    rough = tiled(noise(32, 4, 77), width, height)
    rock = tiled(boulders(64, 64, 90, 79, "c0 c1 c1 c2 c2 c3"), width, height)
    dim = rock.copy()
    for light, dark in (("c3", "c1"), ("c2", "c1"), ("c1", "c0")):
        dim[rock == INDEX[light]] = INDEX[dark]
    near, seen = room.copy(), room.copy()
    for depth in range(15):
        near = near | shift(near, 1, 0) | shift(near, -1, 0) | shift(near, 0, 1) | shift(near, 0, -1)
        ring = near & ~seen
        seen |= near
        if depth == 0:
            picture[ring] = np.where(rough > 0.45, INDEX["c5"], INDEX["c4"])[ring]
        elif depth == 1:
            picture[ring] = INDEX["c4"]
        elif depth == 2:
            picture[ring] = INDEX["c2"]
        elif depth < 7:
            picture[ring] = rock[ring]
        else:
            here = ring & (rough > (depth - 7) / 9)
            picture[here] = dim[here]


SMALL = [
    grid(["..k.....", ".kck.k..", ".kbkkck.", "kcbakbk.", "kbbakakk", ".1111111"], KEY),
    grid(["..11....", ".1551.1.", "154431.1", "14433151", ".1331441", "..11.11."], KEY),
    grid(["1.......", ".11..1..", "...11...", "..1..11.", "......1."], KEY),
    grid([".11111..", "1aaaab1.", "1acbaab1", ".1aabaa1", "..11111."], KEY),
]


def lay_details(picture, plan):
    """Pebbles, cracks, puddles and young crystals here and there."""
    rng = np.random.default_rng(81)
    for y, x in np.argwhere(plan == ","):
        if rng.random() < 0.2:
            which = SMALL[int(rng.integers(0, len(SMALL)))]
            paste(picture, which, x * 16 + 4, y * 16 + 6)
