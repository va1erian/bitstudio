"""Monsters are built from solids that are lit together.

Each part is a mask with a ramp of colours, dark first. Parts throw a shadow on
what lies behind them and are told apart by light, not by lines. The contour of
the whole has the darkest colour of the part that it runs along.
"""

import numpy as np

from core import blank, ids, shift
from light import away, dithered, normals, shine


class Clay(np.ndarray):
    """A picture that knows the ramp of every pixel, to darken it later."""

    darker = None
    contour = None
    edge = None


def canvas(size):
    """An empty picture of (width, height)."""
    out = blank(*size).view(Clay)
    out.darker, out.contour, out.edge = (np.zeros(out.shape, np.int16) for _ in range(3))
    return out


def ellipse(size, x, y, rx, ry, turn=0.0):
    """The pixels of an ellipse, turned by `turn` radians."""
    rows, columns = np.indices((size[1], size[0])) + 0.5
    dx, dy = columns - x, rows - y
    a = dx * np.cos(turn) + dy * np.sin(turn)
    b = -dx * np.sin(turn) + dy * np.cos(turn)
    return (a / rx) ** 2 + (b / ry) ** 2 < 1


def polygon(size, points):
    """The pixels inside a closed line."""
    rows, columns = np.indices((size[1], size[0])) + 0.5
    inside = np.zeros(rows.shape, bool)
    for (x0, y0), (x1, y1) in zip(points, points[1:] + points[:1]):
        if y0 == y1:
            continue
        between = (rows > min(y0, y1)) & (rows <= max(y0, y1))
        inside ^= between & (columns < x0 + (rows - y0) / (y1 - y0) * (x1 - x0))
    return inside


def curve(points, steps=12):
    """A smooth line through points (x, y, ...), as Catmull and Rom draw it."""
    p = np.array([points[0], *points, points[-1]], float)
    out = []
    for a, b, c, d in zip(p, p[1:], p[2:], p[3:]):
        for t in np.arange(steps) / steps:
            out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t**2 + (3 * b - a - 3 * c + d) * t**3))
    return [*out, p[-1]]


def smooth(size, points):
    """The pixels inside a closed line with round corners."""
    n = len(points)
    line = curve([points[-1], *points, points[0]])
    return polygon(size, [tuple(q) for q in line[12 : 12 * (n + 1)]])


def tube(size, points):
    """The pixels along a line of points (x, y, radius)."""
    rows, columns = np.indices((size[1], size[0])) + 0.5
    out = np.zeros(rows.shape, bool)
    for x, y, r in curve(points):
        out |= (columns - x) ** 2 + (rows - y) ** 2 < max(r, 0.6) ** 2
    return out


def part(out, mask, names, tone=0.0, rough=None, flat=1.0, cast=2):
    """Adds a solid in front of the others.

    `tone` makes it lighter, `rough` is added to its light, `flat` above 1 makes
    a relief of it, and `cast` is the length of its shadow.
    """
    names = list(dict.fromkeys(names.split()))
    shadow(out, mask, cast)
    lit = shine(normals(mask, flat)) + tone
    if rough is not None:
        lit = lit + rough
    colors = dithered(lit, names)
    out[mask] = colors[mask]
    ramp = ids(names)
    lower = dict(zip(ramp[1:], ramp[:-1])) | {ramp[0]: ramp[0]}
    out.darker[mask] = [lower[c] for c in np.asarray(out)[mask]]
    out.contour[mask] = ramp[0]
    out.edge[mask] = ramp[min(1, len(ramp) - 1)]
    # Where it turns away from the lamp in front of another part.
    behind = away(mask) & (shift(np.asarray(out) > 0, -1, 0) & shift(np.asarray(out) > 0, 0, -1))
    out[behind] = ramp[0]


def shadow(out, mask, length):
    """The shadow that a part throws to the lower right, on what is there."""
    thrown = np.zeros(mask.shape, bool)
    for step in range(1, length + 1):
        thrown |= shift(mask, step // 2 + step % 2, step)
    thrown &= ~mask & (np.asarray(out) > 0) & (out.darker > 0)
    out[thrown] = out.darker[thrown]


def fur(size, seed, strength=0.3, slant=1):
    """Short strokes of hair, to roughen a part."""
    rng = np.random.default_rng(seed)
    hair = rng.random((size[1], size[0])) - 0.5
    longer = hair + shift(hair, slant, 1) + shift(hair, slant * 2, 2)
    return longer / 1.6 * strength


def finish(out):
    """The contour of the whole: dark below and on the right, light above."""
    solid = np.asarray(out) > 0
    drawn = np.asarray(out).copy()
    # Away from the lamp last, so that it wins where both meet.
    for colors, ways in ((out.edge, ((-1, 0), (0, -1))), (out.contour, ((1, 0), (0, 1)))):
        for dx, dy in ways:
            # What was pasted on, such as claws, has none.
            line = shift(solid & (colors > 0), dx, dy) & ~solid
            drawn[line] = shift(colors, dx, dy)[line]
    return drawn
