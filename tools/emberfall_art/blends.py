"""Colours between those of the game, for the consoles that can show them.

A picture of the game is an array of colours' numbers. While a `Book` is open, the renders
give other numbers in place of these: each stands for a blend of a few inks, and the book knows
which. All that puts pictures together works with such numbers as with the others, and what
changes one ink into another, as a shadow or the night does, changes blends too.
"""

import contextlib

import numpy as np

import inks
from colors import COLORS
from core import INDEX, NAMES, ids

# How many inks a blend has at most.
MOST = 4
# How far from a dot, in Oklab, an ink still counts: with less, even areas have edges again,
# and with more all colours turn into grey.
SOFT = 0.03
# How much of what the inks do not show of a render is kept, of its lightness and of its hue. The
# game has more colour than its renders, so of their hue it is little.
DETAIL = np.array([0.5, 0.1, 0.1])
# No render is further from its inks than this, but for a gap in its palette.
FAR = 0.12
# A blend of vivid colours is duller than they are: how much hue it gets back, for each part of it
# that is not of its first ink.
VIVID = np.array([0, 0.1, 0.1])
# The first number of a blend.
FIRST = 1 << 12

INKS_LAB = np.vstack([np.zeros(3), inks.to_lab(inks.to_linear([COLORS[name] for name in NAMES[1:]]))])

_open = []


class Book:
    """The blends that some pictures are made of."""

    def __init__(self):
        # The first is nothing, so that there is one to look up for an ink.
        self._parts = [(np.zeros((1, MOST), np.int16), np.zeros((1, MOST)), np.zeros((1, 3)))]
        self._count = 1

    def add(self, names, weights, detail):
        """The numbers of new blends: rows of inks and of their weights, and what is between
        the blend and what is wanted."""
        self._parts.append((names.astype(np.int16), weights / weights.sum(1, keepdims=True), detail))
        self._count += len(names)
        return np.arange(self._count - len(names), self._count, dtype=np.int32) + FIRST

    def _rows(self, numbers):
        """The inks, the weights and the detail of numbers, which may be those of inks too."""
        if len(self._parts) > 1:
            self._parts = [tuple(np.concatenate(each) for each in zip(*self._parts))]
        plain = numbers < FIRST
        names, weights, detail = (each[np.where(plain, 0, numbers - FIRST)] for each in self._parts[0])
        names[plain], weights[plain], detail[plain] = 0, 0, 0
        names[plain, 0], weights[plain, 0] = numbers[plain], 1
        return names, weights, detail

    def taken(self, other, numbers):
        """The numbers here of what is in another book."""
        names, weights, detail = other._rows(numbers.ravel())
        return np.where(numbers > 0, self.add(names, weights, detail).reshape(numbers.shape), 0)

    def lab(self, numbers, table=None):
        """The colours of a picture in Oklab, or those once every ink has become that of `table`."""
        names, weights, detail = self._rows(numbers.ravel())
        colors = INKS_LAB if table is None else INKS_LAB[table]
        vivid = 1 + VIVID * (1 - weights.max(1, keepdims=True))
        return ((weights[..., None] * colors[names]).sum(1) * vivid + detail).reshape(*numbers.shape, 3)

    def changed(self, numbers, table, detail):
        """The same picture with other inks, and with this part of its detail."""
        out = np.zeros(numbers.shape, np.int32)
        blend = numbers >= FIRST
        out[~blend] = table[numbers[~blend]]
        if blend.any():
            names, weights, kept = self._rows(numbers[blend])
            out[blend] = self.add(table[names], weights, kept * detail)
        return out

    def near(self, lab, names):
        """Blends of the inks `names` for each dot of a picture in Oklab."""
        flat, choice = lab.reshape(-1, 3), ids(names)
        far = inks.distances(flat, INKS_LAB[choice])
        nearest = np.argsort(far, 1)[:, :MOST]
        far = np.take_along_axis(far, nearest, 1)
        weights = np.exp((far[:, :1] - far) / (2 * SOFT ** 2))
        weights /= weights.sum(1, keepdims=True)
        got = choice[nearest]
        left = flat - (weights[..., None] * INKS_LAB[got]).sum(1)
        return self.add(got, weights, np.clip(left, -FAR, FAR) * DETAIL).reshape(lab.shape[:2])

    def between(self, names, place):
        """Colours of a ramp of inks, where 1.5 is halfway from its second to its third."""
        ramp, place = ids(names), np.clip(place, 0, len(names) - 1)
        low = np.minimum(place.astype(int), len(ramp) - 2).ravel()
        part = place.ravel() - low
        rows, weights = np.zeros((place.size, MOST), int), np.zeros((place.size, MOST))
        rows[:, 0], rows[:, 1], weights[:, 0], weights[:, 1] = ramp[low], ramp[low + 1], 1 - part, part
        return self.add(rows, weights, np.zeros((place.size, 3))).reshape(place.shape)

    def mixed(self, numbers, others, part):
        """A picture with this part of each dot from another one."""
        part = np.clip(np.broadcast_to(part, numbers.shape), 0, 1).ravel()[:, None]
        (names, weights, detail), more = self._rows(numbers.ravel()), self._rows(np.broadcast_to(others, numbers.shape).ravel())
        names = np.hstack([names, more[0]])
        weights = np.hstack([weights * (1 - part), more[1] * part])
        # An ink that both have counts once, and the least of them have no room.
        for at in range(MOST, 2 * MOST):
            for first in range(MOST):
                same = (names[:, at] == names[:, first]) & (weights[:, first] > 0)
                weights[same, first] += weights[same, at]
                weights[same, at] = 0
        kept = np.argsort(-weights, 1, kind="stable")[:, :MOST]
        names, weights = np.take_along_axis(names, kept, 1), np.take_along_axis(weights, kept, 1)
        return self.add(names, weights, detail * (1 - part) + more[2] * part).reshape(numbers.shape)

    def mean(self, pictures, often):
        """What pictures of the same size are together, one behind the other in `pictures`, each of
        which counts as much as it is seen `often`."""
        names, weights, detail = self._rows(pictures.ravel())
        dots = pictures[0].size
        at = np.tile(np.arange(dots), len(pictures))[:, None] * len(INKS_LAB) + names
        whole = np.bincount(at.ravel(), (weights * np.repeat(often, dots)[:, None]).ravel(), dots * len(INKS_LAB)).reshape(dots, -1)
        most = np.argsort(-whole, 1, kind="stable")[:, :MOST]
        detail = np.average(detail.reshape(len(pictures), dots, 3), 0, often)
        return self.add(most, np.take_along_axis(whole, most, 1), detail).reshape(pictures.shape[1:])


@contextlib.contextmanager
def book():
    """Has all pictures made of blends until its end."""
    _open.append(Book())
    try:
        yield _open[-1]
    finally:
        _open.pop()


def opened():
    """The book that is open, if one is."""
    return _open[-1] if _open else None


def changed(numbers, table, detail=1.0):
    """A picture whose inks have become those that `table` has at their numbers."""
    return opened().changed(numbers, table, detail) if opened() else table[numbers]


def ramp(names, place, pattern=0):
    """The colours of a ramp of inks at these places, between which there is a dither."""
    names = names.split() if isinstance(names, str) else names
    if opened():
        return opened().between(names, place)
    return ids(names)[np.clip(np.round(place + pattern), 0, len(names) - 1).astype(int)]


def wash(picture, where, ink, part, pattern):
    """Lays an ink on this part of the dots of `where`, those with the least of `pattern` first."""
    if opened():
        part = np.broadcast_to(part, picture.shape)[where]
        picture[where] = opened().mixed(picture[where], ids(ink)[0], part)
    else:
        picture[where & (pattern < part)] = INDEX[ink]
