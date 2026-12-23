"""One lamp for the whole game: high on the left, a little towards the player.

A shape is lit as a solid and not from its edge inwards. Its surface is that of
a soap film blown up inside its outline, which makes a ball of a circle and a
pipe of a stripe. The side away from the lamp has a core shadow, and beyond it
the weak light that comes back from the ground.
"""

import numpy as np

from core import ids, shift

LAMP = np.array((-0.52, -0.66, 0.54))
BAYER = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16 + 1 / 32
# How much of the way from one colour to the next is dithered.
BLEND = 0.55


def film(mask):
    """The film over a mask: its square root is the height of the solid."""
    height, width = mask.shape
    wide = np.zeros((height + 2, width + 2))
    inside = np.pad(mask, 1)
    reach = int(min(np.count_nonzero(mask.any(0)), np.count_nonzero(mask.any(1))))
    for _ in range(max(30, reach * reach)):
        middle = (wide[:-2, 1:-1] + wide[2:, 1:-1] + wide[1:-1, :-2] + wide[1:-1, 2:]) / 4 + 1
        wide[1:-1, 1:-1] = np.where(inside[1:-1, 1:-1], middle, 0)
    return wide[1:-1, 1:-1]


def normals(mask, flat=1.0):
    """The way that the surface of a solid faces; `flat` above 1 for a relief."""
    height = film(mask)
    # Beyond the edge the film goes on downwards, or the edge would look flat.
    wide = np.pad(height, 1)
    solid = np.pad(mask, 1)
    slopes = []
    for axis in (1, 0):
        before, after = np.roll(wide, 1, axis), np.roll(wide, -1, axis)
        has_before, has_after = np.roll(solid, 1, axis), np.roll(solid, -1, axis)
        one, other = wide - before, after - wide
        both = np.where(has_before & has_after, (one + other) / 2, np.where(has_before, one - 1, other + 1))
        slopes.append(both[1:-1, 1:-1])
    out = np.stack([-slopes[0] / 2, -slopes[1] / 2, np.sqrt(np.maximum(height, 0.1)) * flat])
    return out / np.linalg.norm(out, axis=0)


def shine(normal):
    """The light on a surface, from 0 in the core shadow to 1 towards the lamp."""
    facing = np.tensordot(LAMP / np.linalg.norm(LAMP), normal, 1)
    back = np.clip(normal[0] * 0.6 + normal[1] * 0.6 - 0.35, 0, 1) * 0.42
    return np.clip(0.20 + facing * 0.80, 0.04, 1) + back


def dithered(value, names, blend=BLEND):
    """Shades from 0 to 1 as the colours of `names`, dark first."""
    colors = ids(names)
    height, width = value.shape
    pattern = np.tile(BAYER, (height // 4 + 1, width // 4 + 1))[:height, :width]
    step = np.clip(value, 0, 0.999) * len(colors) + (pattern - 0.5) * blend
    return colors[np.clip(step.astype(int), 0, len(colors) - 1)]


def away(mask):
    """The pixels at the edge of a mask that face away from the lamp."""
    return mask & ~(shift(mask, -1, 0) & shift(mask, 0, -1))
