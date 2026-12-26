"""Putting areas together from few pieces.

Pieces lie on cells of 16 pixels, or halves of them, and things that are long repeat
the same piece. So most tiles of an area are there many times.
"""

import dataclasses

import numpy as np

import develop
from core import paste
from space import CELL, THINGS
from stage import Stage

HALF = CELL // 2


class Kit:
    """The renders that an area is made of, in the colours of its palettes."""

    def __init__(self, *palettes):
        self.palettes = palettes
        self.dots = develop.Dots()
        self._pieces = {}

    def piece(self, name, *palettes, dither=0.04):
        """The dots of a render, which are the same whenever it is used."""
        if name not in self._pieces:
            self._pieces[name] = self.dots.add(*develop.drawn(name, palettes or self.palettes, dither))
        return self._pieces[name]

    def replace(self, name, change):
        """Changes a piece for everything that will use it."""
        self._pieces[name] = change(self.piece(name).copy())

    def thing(self, name, shadow=True):
        """A thing of the kit as it was rendered."""
        return Thing(self.piece(name), develop.shadow(name) if shadow else None, THINGS[name][1])


@dataclasses.dataclass
class Thing:
    """Something that stands in an area: its dots, the pixels it keeps the sun from, and
    the place in both that is on the ground."""

    dots: np.ndarray
    shadow: np.ndarray | None
    at: tuple[int, int]


class Yard:
    """Things on a ground: their shadows, and who hides whom."""

    def __init__(self, kit, ground):
        self.kit = kit
        self.stage = Stage(ground, kit.dots.inks)
        self.things = []

    def add(self, thing, x, foot, up=0):
        """Puts a thing at column `x` with its foot on line `foot`, or a thing of the
        kit by its name. It may hang `up` pixels above its foot, without a shadow."""
        if isinstance(thing, str):
            thing = self.kit.thing(thing, shadow=not up)
        self.things.append((foot, len(self.things), x, up, thing))

    def show(self):
        """Lays the shadows, and then the things from the farthest to the nearest."""
        for foot, _, x, _, thing in self.things:
            if thing.shadow is not None:
                self._shade(thing, x, foot)
        for foot, _, x, up, thing in sorted(self.things, key=lambda each: each[:2]):
            left, above = thing.at
            # A foot may be a pixel or two below the cell of its thing.
            self.stage.lay(thing.dots, x - left, foot - above - up, (foot - 2) // CELL)
        return self.stage

    def _shade(self, thing, x, foot):
        where = np.zeros(self.stage.ground.shape, np.int8)
        paste(where, thing.shadow.astype(np.int8), x - thing.at[0], foot - thing.at[1])
        for picture in (self.stage.ground, self.stage.picture):
            self.kit.dots.darken(picture, where > 0)


def repeated(picture, source, columns, step=CELL):
    """Copies a part `step` wide, which begins at column `source`, to others."""
    part = picture[:, source : source + step].copy()
    for column in columns:
        picture[:, column : column + step] = part
    return picture


def alike(picture, kinds):
    """Gives all quarters of cells whose surroundings are of the same kinds the same
    dots. `kinds` has the kind of ground of each cell."""
    around = np.pad(kinds, 1, mode="edge")
    known = {}
    for row in range(kinds.shape[0] * 2):
        for column in range(kinds.shape[1] * 2):
            y, x, down, right = row // 2 + 1, column // 2 + 1, row % 2 * 2 - 1, column % 2 * 2 - 1
            key = (down, right, *(around[at] for at in ((y, x), (y + down, x), (y, x + right), (y + down, x + right))))
            spot = np.s_[row * HALF : row * HALF + HALF, column * HALF : column * HALF + HALF]
            picture[spot] = known.setdefault(key, picture[spot].copy())
    return picture
