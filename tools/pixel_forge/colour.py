"""Gives a picture the few exact colours of a palette.

The nearest colour for each pixel would do for a photograph. In pixel art it makes two shades into one,
and a shadow vanishes. So the shades of the picture are found first, and then all of them get
their colours together: near to what they were, and as far from their neighbours as they were.
"""

import numpy as np

from faults import Fault

# The levels of a channel that a Mega Drive has, as in `MD_LEVELS` of crates/rivet-mir/src/target.rs.
LEVELS = np.array([0, 52, 87, 116, 144, 172, 206, 255])
# How many shades are told apart in what the model painted.
SHADES = 28
# Shades that are nearer to each other than this are one, in OKLab.
SAME = 0.035
# How much more a wrong hue counts than a wrong lightness when a colour is chosen. A darker blue is
# still the shirt; a grey that is as light as the blue was is a hole in it.
HUE = np.array([1, 3.5, 3.5])
# What it is worth to keep the steps between shades that touch.
STEPS = 0.8


def oklab(rgb):
    """Colours where a distance is what the eye sees: https://bottosson.github.io/posts/oklab/"""
    c = np.asarray(rgb, float) / 255
    c = np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    cones = c @ np.array([[0.4122214708, 0.2119034982, 0.0883024619],
                          [0.5363325363, 0.6806995451, 0.2817188376],
                          [0.0514459929, 0.1073969566, 0.6299787005]])
    return np.cbrt(cones) @ np.array([[0.2104542553, 1.9779984951, 0.0259040371],
                                      [0.7936177850, -2.4285922050, 0.7827717662],
                                      [-0.0040720468, 0.4505937099, -0.8086757660]])


def shades(picture):
    """The shades of the solid pixels, and which of them each pixel has; -1 where it is clear."""
    solid = picture[..., 3] > 0
    which = np.full(solid.shape, -1)
    colors, member, count = np.unique(picture[solid][:, :3], axis=0, return_inverse=True, return_counts=True)
    if not len(colors):
        raise Fault("nothing is left of the picture: all of it is transparent")
    seen = oklab(colors)
    # Each new middle is the colour worst served so far, so small bright details get one.
    middles = [seen[count.argmax()]]
    while len(middles) < min(SHADES, len(colors)):
        far = np.linalg.norm(seen[:, None] - np.array(middles)[None], axis=2).min(axis=1)
        if far.max() < SAME:
            break
        middles.append(seen[(far * np.sqrt(count)).argmax()] if far.max() < 0.12 else seen[far.argmax()])
    middles = np.array(middles)
    for _ in range(20):
        near = np.linalg.norm(seen[:, None] - middles[None], axis=2).argmin(axis=1)
        for i in np.unique(near):
            mine = near == i
            middles[i] = np.average(seen[mine], axis=0, weights=count[mine])
    used, near = np.unique(near, return_inverse=True)
    which[solid] = near.ravel()[member.ravel()]
    return middles[used], which


def touching(which, count):
    """How often pixels of two shades are next to each other."""
    pairs = np.zeros((count, count))
    for a, b in ((which[:, 1:], which[:, :-1]), (which[1:], which[:-1])):
        both = (a >= 0) & (b >= 0) & (a != b)
        np.add.at(pairs, (a[both], b[both]), 1)
    return pairs + pairs.T


def matched(middles, which, palette):
    """The number of the palette's colour for each shade."""
    lab = oklab(palette) * HUE
    middles = middles * HUE
    count = np.bincount(which[which >= 0], minlength=len(middles)).astype(float)
    # Eyes and buckles are small and matter: the root keeps large areas from deciding alone.
    own = np.sqrt(count)[:, None] * ((middles[:, None] - lab[None]) ** 2).sum(axis=2)
    near = np.sqrt(touching(which, len(middles))) * STEPS
    step = middles[:, None] - middles[None]
    chosen = own.argmin(axis=1)
    for _ in range(30):
        before = chosen.copy()
        for i in range(len(middles)):
            new_step = lab[:, None] - lab[chosen][None]
            lost = ((new_step - step[i][None]) ** 2).sum(axis=2)
            chosen[i] = (own[i] + lost @ near[i]).argmin()
        if (chosen == before).all():
            break
    return chosen


def fit(picture, palettes, box=None):
    """`picture` in the colours of one of the palettes, or of one for each box
    of a size. A tile could have one of its own, but then a stone changes its colour where moss begins."""
    middles, which = shades(picture)
    solid = which >= 0
    seen = np.zeros((*which.shape, 3))
    seen[solid] = oklab(picture[solid][:, :3]) * HUE
    drawn, wrong = [], []
    for palette in palettes:
        colors = np.array(palette, np.uint8)
        out = np.zeros_like(picture)
        out[solid] = np.column_stack([colors[matched(middles, which, colors)][which[solid]], np.full(solid.sum(), 255)])
        far = np.zeros(which.shape)
        far[solid] = ((oklab(out[solid][:, :3]) * HUE - seen[solid]) ** 2).sum(axis=1)
        drawn.append(out)
        wrong.append(far)
    if box is None:
        return drawn[int(np.argmin([w.sum() for w in wrong]))]
    out = drawn[0].copy()
    wide, high = box
    for y in range(0, out.shape[0], high):
        for x in range(0, out.shape[1], wide):
            here = np.s_[y : y + high, x : x + wide]
            out[here] = drawn[int(np.argmin([w[here].sum() for w in wrong]))][here]
    return out


def own_palette(picture, most=15):
    """A palette for a picture that has to go with no other: its shades, apart on every console."""
    middles, which = shades(picture)
    count = np.bincount(which[which >= 0], minlength=len(middles))
    colors = [np.median(picture[which == i][:, :3], axis=0).round().astype(int) for i in range(len(middles))]
    kept = {}
    for i in np.argsort(-count, kind="stable"):
        kept.setdefault(on_mega_drive(colors[i]), []).append(i)
    groups = [(count[g].sum(), g[0]) for g in kept.values()]
    lab = np.array([middles[i] for _, i in groups])
    weight = np.array([float(n) for n, _ in groups])
    left = list(range(len(groups)))
    while len(left) > most:
        # The one that is least missed goes: rare, or with another close by.
        price = {i: weight[i] ** 0.5 * min(((lab[i] - lab[j]) ** 2).sum() for j in left if j != i) for i in left}
        left.remove(min(price, key=price.get))
    return [tuple(int(v) for v in colors[groups[i][1]]) for i in left]


def on_mega_drive(rgb):
    """A colour as a Mega Drive has it: a level for each channel."""
    return tuple(int(np.abs(LEVELS - int(channel)).argmin()) for channel in rgb)
