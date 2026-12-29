"""Cuts a repainted template into the pieces that a level is built of.

Each piece has to lie exactly where its template lay, as levels stand on it. The model moves things by a
pixel or two, so each piece is set back to where it covers most of its template.
"""

import numpy as np

from colour import oklab
from faults import Fault
from tidy import pieces as islands

# How far the model may have moved something, in pixels.
REACH = 5
# Less than this share of a template covered, and something else was painted.
ALIKE = 0.6
# How wide the area is in which a strip may begin to go on in itself.
SEAM = 48
# The share of a row that is solid where the upper edge of a strip is.
FULL = 0.97


def on_canvas(picture, wide, high):
    """A picture on a canvas of just this size: the model paints a row more or less at the end."""
    out = np.zeros((high, wide, 4), np.uint8)
    rows, columns = min(high, picture.shape[0]), min(wide, picture.shape[1])
    out[:rows, :columns] = picture[:rows, :columns]
    return out


def owned(picture, boxes):
    """Which box each pixel belongs to: an island goes whole to the box that has most of it, so
    what was painted a little too large is not cut off. -1 is what lies in none."""
    inside = np.full(picture.shape[:2], len(boxes))
    for number, ((x, y), (wide, high)) in enumerate(boxes):
        inside[y : y + high, x : x + wide] = number
    names, count = islands(picture[..., 3] > 0)
    out = np.full(inside.shape, -1)
    for name in range(1, count + 1):
        mine = names == name
        share = np.bincount(inside[mine], minlength=len(boxes) + 1)[:-1]
        if not share.any():
            continue
        # Things that touch each other are parted where the boxes are.
        several = np.count_nonzero(share > share.max() * 0.25) > 1
        out[mine] = np.where(inside[mine] < len(boxes), inside[mine], -1) if several else share.argmax()
    return out


def moved(dots, right, down):
    """`dots` moved, with nothing where they were."""
    out = np.zeros_like(dots)
    high, wide = dots.shape[:2]
    to = np.s_[max(0, down) : high + min(0, down), max(0, right) : wide + min(0, right)]
    source = np.s_[max(0, -down) : high + min(0, -down), max(0, -right) : wide + min(0, -right)]
    out[to] = dots[source]
    return out


def settled(name, dots, template):
    """`dots` moved to where they cover most of their template."""
    there = template[..., 3] > 0
    best = (-1.0, 0, dots)
    for down in range(-REACH, REACH + 1):
        for right in range(-REACH, REACH + 1):
            now = moved(dots, right, down)
            seen = now[..., 3] > 0
            alike = (seen & there).sum() / max(1, (seen | there).sum())
            best = max(best, (alike, -abs(down) - abs(right), now), key=lambda one: one[:2])
    if best[0] < ALIKE:
        raise Fault(f"{name}: only {best[0]:.0%} of it is where its template is; ask again with another `take`")
    return best[2]


def way(begins, goes_on):
    """The cheapest line from above to below along which one picture may end and the other go on:
    for each row where it is, and what it costs."""
    cost = np.linalg.norm(oklab(begins[..., :3]) - oklab(goes_on[..., :3]), axis=2)
    cost += np.where(begins[..., 3] != goes_on[..., 3], 1.0, 0.0)
    total = cost.copy()
    for y in range(1, len(total)):
        near = np.pad(total[y - 1], 1, constant_values=np.inf)
        total[y] += np.min([near[:-2], near[1:-1], near[2:]], axis=0)
    at = int(total[-1].argmin())
    price, line = total[-1, at], [at]
    for y in range(len(total) - 1, 0, -1):
        low = max(0, at - 1)
        at = low + int(total[y - 1, low : at + 2].argmin())
        line.append(at)
    return price, line[::-1]


def repeating(dots, period):
    """`dots` as a strip of `period` pixels that goes on in itself. What was painted beyond the period
    lies over its beginning, up to the line along which the two are most alike. Where the strip begins
    is chosen so that this line is seen least."""
    over = min(SEAM, dots.shape[1] - period)
    best = None
    for first in range(dots.shape[1] - period - over + 1):
        begins, goes_on = dots[:, first : first + over], dots[:, first + period : first + period + over]
        price, line = way(begins, goes_on)
        if best is None or price < best[0]:
            best = (price, first, goes_on, line)
    _, first, goes_on, line = best
    out = dots[:, first : first + period].copy()
    for y, at in enumerate(line):
        out[y, :at] = goes_on[y, :at]
    return out


def edged(name, dots, part):
    """The part of a painted strip that has its upper edge on the row where it belongs. Grass may stand
    above that edge."""
    full = np.flatnonzero((dots[..., 3] > 0).mean(axis=1) >= FULL)
    if not len(full):
        raise Fault(f"{name}: no strip goes from side to side; ask again with another `take`")
    first, high = int(full[0]) - part.top, part.size[1]
    if first < 0:
        dots, first = np.pad(dots, ((-first, 0), (0, 0), (0, 0))), 0
    found = dots[first : first + high]
    if len(found) < high or not (found[part.top :, :, 3] > 0).all():
        raise Fault(f"{name}: the strip has holes or is not {high - part.top} pixels deep; ask again with another `take`")
    return found


def standing(name, dots, size):
    """What was painted, without the clear space around it, in the middle of its picture and on its last row."""
    if not dots[..., 3].any():
        raise Fault(f"{name}: it was not painted; ask again with another `take`")
    ys, xs = np.nonzero(dots[..., 3])
    found = dots[ys.min() : ys.max() + 1, xs.min() : xs.max() + 1]
    wide, high = size
    if found.shape[1] > wide or found.shape[0] > high:
        raise Fault(f"{name}: it is {found.shape[1]}x{found.shape[0]} pixels, and has to fit into {wide}x{high}")
    out = np.zeros((high, wide, dots.shape[2]), np.uint8)
    left = (wide - found.shape[1]) // 2
    out[high - found.shape[0] :, left : left + found.shape[1]] = found
    return out


def cut_free(picture, parts):
    """The dots of each part of a canvas that had no template."""
    if parts[0].repeats:
        return {parts[0].name: repeating(edged(parts[0].name, picture, parts[0]), parts[0].repeats)}
    owner = owned(picture, [(part.at, part.size) for part in parts])
    return {part.name: standing(part.name, np.where((owner == number)[..., None], picture, 0), part.size)
            for number, part in enumerate(parts)}


def cut(picture, parts, template):
    """The dots of each part by its name."""
    owner = owned(picture, [(part.at, part.size) for part in parts])
    found = {}
    for number, part in enumerate(parts):
        mine = np.where((owner == number)[..., None], picture, 0)
        # What sticks out of its box may come back into it.
        whole = settled(part.name, mine, boxed(template, part))
        (x, y), (wide, high) = part.at, part.size
        dots = whole[y : y + high, x : x + wide]
        found[part.name] = repeating(dots, part.repeats) if part.repeats else dots
    return found


def boxed(template, part):
    """A template with nothing but one part."""
    out = np.zeros_like(template)
    (x, y), (wide, high) = part.at, part.size
    box = np.s_[y : y + high, x : x + wide]
    out[box] = template[box]
    return out
