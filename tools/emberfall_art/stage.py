"""Things that stand on the ground, and which parts of them hide people.

A machine draws people over the tiles of an area, except for tiles that are marked
to be over them. So an area is painted twice: its ground, and the tops of what
stands on it, which are see-through where there is nothing. A tile is as a whole
over people or not, whoever they are, so a top is what more often has somebody
behind it than in front of it.
"""

import numpy as np

import terrain as t
from core import paste

# Where the picture of a person is, from the corner of the cell they stand in:
# as in `follow_leader` in world.rv.
LEFT, ABOVE, WIDE, HIGH = 4, 16, 24, 32


class Stage:
    """Things that stand on the ground: whoever stands lower is in front."""

    def __init__(self, ground, inks=lambda picture: picture):
        """`inks` gives the colours of a picture, if it is not painted in them."""
        self.inks = inks
        self.ground = ground
        self.picture = ground.copy()
        # One more than the row of cells that the thing seen at a pixel stands
        # in, or 0 where the ground is seen.
        self.rows = np.zeros(ground.shape, int)
        self.things = []

    def add(self, thing, middle, foot, shadow=(0.55, 5)):
        """Places a thing; its shadow has a share of its width, and a height."""
        self.things.append((foot, middle, thing, shadow))

    def lay(self, thing, left, top, row):
        """Lays a thing without a shadow at once. It stands in a row of cells."""
        paste(self.picture, thing, left, top)
        paste(self.rows, np.where(thing > 0, row + 1, 0), left, top)

    def darken(self, where):
        """Shadow on the ground and on what has been laid there."""
        t.darken(self.ground, where)
        t.darken(self.picture, where)

    def show(self):
        """Lays all shadows and then all things."""
        order = sorted(self.things, key=lambda each: each[:2])
        for foot, middle, thing, (wide, high) in order:
            for picture in (self.ground, self.picture):
                t.shade(picture, middle + 4, foot - high + 2, thing.shape[1] * wide, high)
        for foot, middle, thing, _ in order:
            # A foot may be a pixel or two below the cell of its thing.
            self.lay(thing, middle - thing.shape[1] // 2, foot - thing.shape[0], (foot - 2) // 16)

    def layers(self, free):
        """The ground and the tops, for people who can be in the cells `free`."""
        over = self.hiding(free)
        ground, tops = np.where(over, self.ground, self.picture), np.where(over, self.picture, 0)
        return self.inks(ground), self.inks(tops)

    def hiding(self, free):
        """The pixels of things that go over people."""
        rows = self.rows - 1
        votes = {}
        for y, x in np.argwhere(free):
            top, left = max(0, y * 16 - ABOVE), max(0, x * 16 - LEFT)
            seen = rows[top : y * 16 - ABOVE + HIGH, left : x * 16 - LEFT + WIDE]
            for down, along in np.argwhere(seen >= 0):
                place = ((top + down) // 8, (left + along) // 8, seen[down, along])
                votes[place] = votes.get(place, 0) + (1 if place[2] > y else -1)
        over = np.zeros(rows.shape, bool)
        for (y, x, row), more in votes.items():
            if more > 0:
                part = np.s_[y * 8 : y * 8 + 8, x * 8 : x * 8 + 8]
                over[part] |= rows[part] == row
        return over
