"""Takes away what no artist would have left: crumbs, pinholes and lonely pixels."""

import numpy as np

from colour import oklab

# Pieces of fewer pixels that touch nothing are crumbs.
CRUMB = 5
# A lonely pixel that differs less than this from those around it is noise, not a detail. An eye is much further.
QUIET = 0.13


def pieces(mask):
    """Numbers the parts of a mask that hang together, corners included. 0 is outside."""
    names = np.zeros(mask.shape, int)
    count = 0
    for start in zip(*np.nonzero(mask)):
        if names[start]:
            continue
        count += 1
        names[start] = count
        waiting = [start]
        while waiting:
            y, x = waiting.pop()
            box = np.s_[max(0, y - 1) : y + 2, max(0, x - 1) : x + 2]
            for dy, dx in zip(*np.nonzero(mask[box] & (names[box] == 0))):
                at = (max(0, y - 1) + dy, max(0, x - 1) + dx)
                names[at] = count
                waiting.append(at)
    return names, count


def without_crumbs(picture):
    """`picture` without small pieces that float about."""
    names, _ = pieces(picture[..., 3] > 0)
    small = np.bincount(names.ravel()) < CRUMB
    out = picture.copy()
    out[small[names] & (names > 0)] = 0
    return out


def around(picture, y, x):
    """The pixels beside one, above, below, left and right, that are inside the picture."""
    high, wide = picture.shape[:2]
    return [picture[b, a] for b, a in ((y - 1, x), (y + 1, x), (y, x - 1), (y, x + 1)) if 0 <= b < high and 0 <= a < wide]


def most_common(colors):
    """The colour that is there most often, and how often."""
    kinds, count = np.unique(np.array(colors), axis=0, return_counts=True)
    return kinds[count.argmax()], count.max()


def without_pinholes(picture):
    """`picture` with single clear pixels closed that have solid ones on all four sides."""
    out = picture.copy()
    for y, x in zip(*np.nonzero(picture[..., 3] == 0)):
        beside = around(picture, y, x)
        if len(beside) == 4 and all(p[3] for p in beside):
            out[y, x] = most_common(beside)[0]
    return out


def without_noise(picture):
    """`picture` with lonely pixels gone that hardly differ from at least three alike around them."""
    out = picture.copy()
    for y, x in zip(*np.nonzero(picture[..., 3])):
        color, count = most_common(around(picture, y, x))
        if count >= 3 and color[3] and (color != picture[y, x]).any():
            if np.linalg.norm(oklab(color[:3]) - oklab(picture[y, x, :3])) < QUIET:
                out[y, x] = color
    return out
