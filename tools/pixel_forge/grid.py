"""Finds the pixels in a picture that only looks like pixel art.

The model paints squares, but not of a whole number of dots: 18.96 is typical, and the lines
wander by a dot. So the size of a square is measured, each line is looked for where it should be, and a
square becomes one pixel, of the colour in its middle.
"""

import numpy as np

from faults import Fault

# How far from the size that was asked for the squares may be.
SLACK = 1.6
# The same between their width and their height, which are one size but for the wandering of the lines.
SQUARE = 1.05
# How much a line may be off before it costs as much as a line that is not seen at all.
STIFF = 0.15
# The part of a square, from each side, that is not looked at: edges are blurred there.
RIM = 0.25


def edges(dots, axis):
    """How much changes from each column (axis 1) or row (axis 0) to the next."""
    alpha = dots[..., 3:].astype(float) / 255
    seen = np.concatenate([dots[..., :3] * alpha, alpha * 255], axis=2)
    change = np.abs(np.diff(seen, axis=axis)).sum(axis=2)
    # A few hard edges say more than many soft ones, and noise says nothing.
    profile = np.clip(change - 40, 0, 200).mean(axis=1 - axis)
    return np.concatenate([[0], profile, [0]])


def pitch(profile, expected, slack=SLACK):
    """The size of a square: that whose lines stand out most from what is between them."""
    near = np.convolve(profile, [0.5, 1, 0.5], "same")
    total, count = near.sum(), len(near)
    best = (0, expected)
    for size in np.arange(expected / slack, expected * slack, 0.02):
        lines = np.arange(0, count - size, size)
        at = (lines[None, :] + np.arange(0, size, 1)[:, None]).round().astype(int)
        on = near[np.minimum(at, count - 1)].sum(axis=1)
        # Squares of one dot have lines everywhere, and nothing between them.
        off = (total - on) / max(1, count - len(lines))
        contrast = (on / len(lines) - off).max()
        if contrast > best[0]:
            best = (contrast, size)
    if best[0] == 0:
        raise Fault("the picture has no edges, so no pixels can be found in it")
    return best[1]


def lines(profile, size):
    """Where the squares begin and end, by the cheapest way from one side to the other."""
    count = len(profile)
    worth = np.convolve(profile, [0.4, 1, 0.4], "same")
    worth = worth / (np.sort(worth)[-max(1, int(count / size)):].mean() or 1)
    reach = max(1, round(size * 0.12))
    steps = [s for s in range(round(size) - reach, round(size) + reach + 1) if s > 0]
    cost = np.full(count, np.inf)
    back = np.full(count, -1)
    first = int(np.ceil(size))
    cost[:first] = -worth[:first]
    for at in range(first // 2, count):
        for step in steps:
            before = at - step
            if before >= 0 and cost[before] < np.inf:
                price = cost[before] + STIFF * (step - size) ** 2 - worth[at]
                if price < cost[at]:
                    cost[at], back[at] = price, before
    tail = max(0, count - first)
    at = tail + int(cost[tail:].argmin())
    found = []
    while at >= 0:
        found.append(at)
        at = back[at]
    return whole(found[::-1], size, count - 1)


def whole(found, size, end):
    """The lines with those at the borders, where at least half a square is left."""
    if found[0] >= size / 2:
        found.insert(0, 0)
    if end - found[-1] >= size / 2:
        found.append(end)
    return found


def shrink(dots, across, down):
    """One pixel for each square, and how even the squares were, from 0 to 1."""
    out = np.zeros((len(down) - 1, len(across) - 1, 4), np.uint8)
    even = []
    for y, (top, bottom) in enumerate(zip(down, down[1:])):
        for x, (left, right) in enumerate(zip(across, across[1:])):
            high, wide = int((bottom - top) * RIM), int((right - left) * RIM)
            middle = dots[top + high : bottom - high, left + wide : right - wide].reshape(-1, 4)
            solid = middle[middle[:, 3] > 127]
            if len(solid) * 2 > len(middle):
                color = np.median(solid[:, :3], axis=0)
                out[y, x] = (*color.round(), 255)
                even.append((np.abs(solid[:, :3] - color).max(axis=1) < 40).mean())
    return out, float(np.mean(even)) if even else 0.0


def pixels(picture, wide):
    """The pixels of a picture that was asked to be `wide` of them across, and how sure that is."""
    dots = np.array(picture.convert("RGBA"))
    across, down = edges(dots, 1), edges(dots, 0)
    expected = dots.shape[1] / wide
    size = pitch(across, expected)
    # Squares are as high as they are wide. A search of all sizes would take the layers of a picture for them.
    other = pitch(down, size, SQUARE)
    small, even = shrink(dots, lines(across, size), lines(down, other))
    return small, size, even
