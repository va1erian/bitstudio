"""The city on the other playfield, behind the roofs of world 1."""

import numpy as np

import inks as colors
from layout import TILE

# A piece, how much of it the haze hides, its left column and the row of its
# top, both in tiles, the furthest first. It goes round after 64 columns.
HAZE = (144, 52, 116)
CITY = (
    ("machine", 0.3, 20, 7),
    ("spire", 0.55, 1, 14), ("slab", 0.55, 9, 17), ("dome", 0.55, 15, 15), ("slab", 0.55, 21, 19), ("dome", 0.55, 28, 18), ("slab", 0.55, 33, 17),
    ("spire", 0.55, 41, 13), ("dome", 0.55, 47, 16), ("slab", 0.55, 54, 15), ("spire", 0.55, 60, 16),
    ("dome", 0.12, 5, 20), ("slab", 0.12, 12, 22), ("spire", 0.12, 20, 21), ("slab", 0.12, 27, 23),
    ("dome", 0.12, 37, 21), ("spire", 0.12, 45, 22), ("slab", 0.12, 51, 21), ("dome", 0.12, 59, 23),
    ("slab", 0.12, 0, 24), ("slab", 0.12, 33, 25), ("slab", 0.12, 19, 26), ("slab", 0.12, 46, 26),
)
PIECES = ("spire", "slab", "dome", "moon", "machine", "looking", "broken")
# In tiles; the moon is in a part that is scrolled by itself: see `src/sky.rv`.
WIDTH, HEIGHT = 64, 32
MOON = (60, 5)
# The eye of the machine, 4 by 4 tiles, in the picture of the machine.
EYE = (5, 2, 4)
# How much light reaches this far, and how much noise there is between two inks.
DISTANT = 0.62
DITHER = 0.006
# How many windows go on and off.
WINDOWS = 24
# The robot has to stand out before all this. So only this share of the windows has a light, and
# this much is left of how a tower, or the machine, differs from its own middle tone.
AWAKE = 0.35
CALM, CALM_MACHINE = 0.4, 0.65


def _put(renders, name, far):
    piece, there = renders.piece(name)
    haze = colors.to_linear(np.array(HAZE))
    return (piece * (1 - far) + haze * far) * DISTANT, there


def _tile(x, y):
    return np.s_[y * TILE:(y + 1) * TILE, x * TILE:(x + 1) * TILE]


def _build(renders):
    """The light of the city, where it is, and the number of the piece that is seen there."""
    height, width = HEIGHT * TILE, WIDTH * TILE
    light, owner = np.zeros((height, width, 3)), np.full((height, width), -1)
    for number, (name, far, column, row) in enumerate(CITY):
        piece, there = _put(renders, name, far)
        # The windows below the crown go on down to the ground.
        body = 0 if name == "machine" else 32
        x, y = column * TILE, row * TILE
        while y < height:
            rows = min(len(piece), height - y)
            to = np.ix_(range(y, y + rows), [(x + i) % width for i in range(piece.shape[1])])
            mask = there[:rows]
            light[to] = np.where(mask[..., None], piece[:rows], light[to])
            owner[to] = np.where(mask, number, owner[to])
            y += rows
            if not body:
                break
            piece, there = piece[-body:], there[-body:]
    return light, owner


def _lights(light, owner):
    """The tiles in one column of one tower, those with a light and those without."""
    for x in range(WIDTH):
        for number in range(1, len(CITY)):
            rows = [y for y in range(HEIGHT) if (owner[_tile(x, y)] == number).all()]
            lit = [_is_lit(light, x, y) for y in rows]
            yield x, [y for y, on in zip(rows, lit) if on], [y for y, on in zip(rows, lit) if not on]


def _is_lit(light, x, y) -> bool:
    return light[_tile(x, y)].max() > 2.5 * np.median(light[_tile(x, y)].max(axis=-1))


def _windows(light, owner) -> list[int]:
    """Pairs of tiles, one with a light and one without, and most of the others put out."""
    chance = np.random.default_rng(5)
    pairs = []
    for x, on, off in _lights(light, owner):
        if not on or not off:
            continue
        pairs.append((off[0] * WIDTH + x, on[0] * WIDTH + x))
        for y in on[1:]:
            if chance.random() > AWAKE:
                light[_tile(x, y)] = light[_tile(x, off[0])]
    chosen = chance.permutation(len(pairs))[:WINDOWS]
    return [int(place) for i in chosen for place in pairs[i]]


def _calm(light, owner):
    """Draws each tower, and the machine, closer to its own middle tone. Gives that of the
    machine, which is the first piece."""
    tones = []
    for number in range(len(CITY)):
        there = owner == number
        tones.append(np.median(light[there], axis=0))
        light[there] = _closer(light[there], tones[-1], CALM if number else CALM_MACHINE)
    return tones[0]


def _closer(light, tone, left):
    return tone + (light - tone) * left


def paint(renders, inked) -> tuple[np.ndarray, list[int]]:
    """The picture, which leaves the sky to a gradient, and its windows. Towers further back are
    seen through more of the evening's haze. Below it are the eye that looks up, and the one
    that is out."""
    light, owner = _build(renders)
    windows = _windows(light, owner)
    tone = _calm(light, owner)
    seen = owner >= 0
    left, top = MOON
    for y in range(2):
        for x in range(2):
            light_, there = renders.piece("moon")
            light[_tile(left + x, top + y)] = light_[_tile(x, y)]
            seen[_tile(left + x, top + y)] = there[_tile(x, y)]
    column, row, size = EYE
    light = np.concatenate((light, np.zeros((size * TILE, WIDTH * TILE, 3))))
    seen = np.concatenate((seen, np.zeros((size * TILE, WIDTH * TILE), bool)))
    for number, name in enumerate(("looking", "broken")):
        far = next(far for piece, far, _, _ in CITY if piece == "machine")
        eye, _ = _put(renders, name, far)
        from_ = np.s_[row * TILE:(row + size) * TILE, column * TILE:(column + size) * TILE]
        to = np.s_[HEIGHT * TILE:, number * size * TILE:(number + 1) * size * TILE]
        light[to] = _closer(eye[from_], tone, CALM_MACHINE)
        seen[to] = True
    lab = colors.dithered(colors.to_lab(light), DITHER)
    return inked(lab, seen, colors.choose_inks(lab[seen])), windows
