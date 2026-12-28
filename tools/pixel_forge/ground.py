"""Makes tiles that fit together from painted patches of ground.

A model cannot paint a tile whose left edge continues its right one, nor the thirteen pieces with which
one ground ends on another. It paints a patch of each ground, and the rest is done here, so it is exact:
every variant of a ground fits beside every other, and every border beside every border.
"""

import numpy as np

from colour import oklab
from faults import Fault

CELL = 16
# How many pixels the ends of a tile are laid over each other to find a seam.
LAP = 4
# Four variants of each ground.
VARIANTS = 4
# What it costs a tile to look unlike the ground as a whole, against a seam that shows.
TYPICAL = 1.5
# How far from the edge of its cells a ground ends, and how round its corners are.
INSET, ROUND = 4, 5


def seam(cost):
    """The cheapest way from the top to the bottom of `cost`: a column for each row."""
    total = cost.copy()
    for y in range(1, len(total)):
        before = np.pad(total[y - 1], 1, constant_values=np.inf)
        total[y] += np.minimum(np.minimum(before[:-2], before[1:-1]), before[2:])
    way = [int(total[-1].argmin())]
    for y in range(len(total) - 2, -1, -1):
        low = max(0, way[-1] - 1)
        way.append(low + int(total[y, low : way[-1] + 2].argmin()))
    return way[::-1]


def closed(patch):
    """A patch that is `LAP` wider than its tile, as a tile whose right side goes on at its left."""
    tile, over = patch[:, :-LAP].copy(), patch[:, -LAP:]
    cost = ((oklab(tile[:, :LAP, :3]) - oklab(over[..., :3])) ** 2).sum(axis=2)
    for y, x in enumerate(seam(cost)):
        tile[y, :x] = over[y, :x]
    return tile


def seamless(patch):
    """A square patch, `LAP` larger than a cell each way, as a tile that repeats both ways."""
    return closed(closed(patch).transpose(1, 0, 2)).transpose(1, 0, 2)


def windows(area, size):
    """All places in `area` where a square of `size` can be cut out."""
    high, wide = area.shape[:2]
    if high < size or wide < size:
        raise Fault(f"a patch of {wide}x{high} pixels is too small to cut tiles of")
    return [(y, x) for y in range(high - size + 1) for x in range(wide - size + 1)]


def strange(area, rare):
    """How much the colours in the middle of each window differ in their shares from those of all of the area.
    With `rare`, a few pebbles count beside a lot of sand."""
    kinds, which = np.unique(area[..., :3].reshape(-1, 3), axis=0, return_inverse=True)
    which = which.reshape(area.shape[:2])
    whole = np.bincount(which.ravel(), minlength=len(kinds)) / which.size
    out = {}
    for y, x in windows(area, CELL):
        middle = which[y + 2 : y + CELL - 2, x + 2 : x + CELL - 2]
        share = np.bincount(middle.ravel(), minlength=len(kinds)) / middle.size
        out[y, x] = np.abs(np.sqrt(share) - np.sqrt(whole) if rare else share - whole).sum()
    return out


def base(area):
    """The tile of an area that repeats with the least to be mended."""
    lab = oklab(area[..., :3])
    size = CELL + LAP

    def torn(at):
        y, x = at
        part = lab[y : y + size, x : x + size]
        return ((part[:, :LAP] - part[:, CELL:]) ** 2).sum() + ((part[:LAP] - part[CELL:]) ** 2).sum()

    # Its rim is in every variant, so a pebble there would come back in each cell.
    places, odd = windows(area, size), strange(area, rare=False)
    tears = {at: torn(at) for at in places}
    usual = np.median(list(tears.values())) or 1
    y, x = min(places, key=lambda at: tears[at] / usual + TYPICAL * odd[at])
    return seamless(area[y : y + size, x : x + size])


def variants(area):
    """Tiles of one ground with the same rim and different middles."""
    first = base(area)
    lab, target = oklab(area[..., :3]), oklab(first[..., :3])
    rim = np.zeros((CELL, CELL), bool)
    rim[:3], rim[-3:], rim[:, :3], rim[:, -3:] = True, True, True, True
    kept = rim.copy()
    kept[2:-2, 2:-2] = False
    price = {at: ((lab[at[0] : at[0] + CELL, at[1] : at[1] + CELL] - target)[rim] ** 2).sum() for at in windows(area, CELL)}
    usual, odd = np.median(list(price.values())) or 1, strange(area, rare=True)
    tiles, taken = [first], []
    for y, x in sorted(price, key=lambda at: price[at] / usual + TYPICAL * odd[at]):
        # Windows that nearly lie on each other would show the same stones twice.
        if len(tiles) < VARIANTS and all(abs(y - b) + abs(x - a) >= 6 for b, a in taken):
            taken.append((y, x))
            tiles.append(np.where(kept[..., None], first, area[y : y + CELL, x : x + CELL]))
    return tiles


def wave(seed):
    """How far a border strays at each pixel of a cell. It is 0 at both ends, so borders meet."""
    rng = np.random.default_rng(seed)
    turn = np.pi * (np.arange(CELL) + 0.5) / CELL
    stray = sum(rng.uniform(-1, 1) * np.sin(turn * n) for n in (2, 3, 4))
    return (stray * 0.8 * np.minimum(1, np.sin(turn) * 2)).round()


def depth(x, y, left, top, right, bottom):
    """How deep points are inside a box with round corners. Outside it is negative."""
    ax = np.maximum(left + ROUND - x, x - (right - ROUND))
    ay = np.maximum(top + ROUND - y, y - (bottom - ROUND))
    outside = np.hypot(np.maximum(ax, 0), np.maximum(ay, 0))
    return ROUND - outside - np.minimum(np.maximum(ax, ay), 0)


def island(seed, rough):
    """How deep each pixel of 3x3 cells is inside a ground that ends all around."""
    size = 3 * CELL
    y, x = np.indices((size, size)) + 0.5
    stray = np.tile(wave(seed), 3) if rough else np.zeros(size)
    # Around a corner both sides would pull at once, and leave crumbs.
    stray[: INSET + ROUND] = stray[-INSET - ROUND :] = 0
    level = np.minimum(y, size - y) < np.minimum(x, size - x)
    shift = np.where(level, stray[None, :], stray[:, None])
    return depth(x, y, INSET, INSET, size - INSET, size - INSET) + shift


def bays():
    """How deep each pixel is in the four cells where a ground has another at one corner only:
    at the lower right, lower left, upper right, upper left."""
    y, x = np.indices((CELL, CELL)) + 0.5
    # A corner of the other ground, large enough that only its round end is in the cell.
    corner = -depth(x, y, CELL - INSET, CELL - INSET, 4 * CELL, 4 * CELL)
    return [corner, corner[:, ::-1], corner[::-1], corner[::-1, ::-1]]


def ending(deep, upper, lower, edge):
    """One ground on another where `deep` says so, with a rim in the colours of `edge`, from outside in."""
    high, wide = deep.shape
    repeat = (high // CELL, wide // CELL, 1)
    out = np.where((deep > 0)[..., None], np.tile(upper, repeat), np.tile(lower, repeat))
    for step, color in enumerate(edge):
        out[(deep > step) & (deep <= step + 1)] = (*color, 255)
    return out


def border(upper, lower, edge, seed, rough):
    """5x3 cells: an island of 3x3, then the four bays, and two more variants of the upper ground."""
    out = np.zeros((3 * CELL, 5 * CELL, 4), np.uint8)
    out[:, : 3 * CELL] = ending(island(seed, rough), upper[0], lower[0], edge)
    for number, deep in enumerate(bays()):
        top, left = number // 2 * CELL, (3 + number % 2) * CELL
        out[top : top + CELL, left : left + CELL] = ending(deep, upper[0], lower[0], edge)
    out[2 * CELL :, 3 * CELL :] = np.hstack([upper[1], upper[2]])
    return out
