"""The rails of the ride through the mine, seen from the side, in blocks of 64 pixels: the maps
`cart1.map` to `cart3.map` are made of these, and `cart.rv` knows what each of them is."""

import numpy as np

from core import INDEX, blank, paste

SIZE = 64
# The line of the rails in a block, and how high rails and timber are together.
RAIL, DEEP = 54, 10
# The rows of the rails from above, across a cell: iron with frost on it, and then timber.
LINES = ("white", "k3", "k2", "c0", "p1", "t1", "t1", "ink")


def rails(picture, column, row):
    """One column of rails and the timber that carries them."""
    for down, name in enumerate(LINES):
        if 0 <= row + down < SIZE:
            picture[row + down, column] = INDEX[name]
    # Sleepers end below the rails.
    if column % 16 in (3, 4, 5, 6, 7):
        for down in (3, 4, 5, 6):
            if 0 <= row + down < SIZE:
                picture[row + down, column] = INDEX["p1" if down < 6 else "ink"]


def straight(first=0, last=SIZE):
    picture = blank(SIZE, SIZE)
    for column in range(first, last):
        rails(picture, column, RAIL)
    return picture


def splintered(picture, column, way):
    """What is left of the timber at the edge of a gap; `way` is where the gap is."""
    for i, long in enumerate((5, 3, 7, 2, 4)):
        for step in range(long):
            picture[RAIL + 3 + i, column + way * step] = INDEX["x3" if i < 2 else "p1"]
    return picture


def gap():
    """The rails end and begin again."""
    picture = straight(0, 12) + straight(52, SIZE)
    splintered(picture, 12, 1)
    return splintered(picture, 51, -1)


def slope(start, end):
    """A block of a ramp whose rails go from one row to another; rows outside are left out."""
    picture = blank(SIZE, SIZE)
    for column in range(SIZE):
        rails(picture, column, start + (end - start) * column // SIZE)
    return picture


def ramp(first, second):
    """A ramp that leaves the rails below, which go on."""
    return [np.where(part > 0, part, straight()) for part in (first, second)]


def legs():
    """The props below the rails, with a cross of timber."""
    picture = blank(SIZE, SIZE)
    for column in (8, 40):
        for wide, name in enumerate(("p1", "t1", "t1", "t1", "ink")):
            picture[:, column + wide] = INDEX[name]
        for row in (6, 38):
            picture[row : row + 3, column - 2 : column + 7] = INDEX["k1"]
            picture[row, column - 2 : column + 7] = INDEX["k2"]
    for step in range(28):
        for thick in range(3):
            picture[14 + step + thick, 13 + step - (step > 26)] = INDEX["t1" if thick < 2 else "ink"]
    # Ice hangs below the rails.
    for column, long in ((20, 9), (24, 14), (29, 7), (52, 11), (57, 6)):
        for row in range(long):
            half = 1 if row < long * 0.6 else 0
            picture[row, column - half : column + half + 1] = INDEX["k2" if row > 2 else "k3"]
    return picture


def buffer():
    """The end of the rails, with a beam across it."""
    picture = straight(0, 46)
    paste(picture, np.full((26, 7), INDEX["t1"]), 38, RAIL - 24)
    paste(picture, np.full((26, 2), INDEX["p1"]), 38, RAIL - 24)
    paste(picture, np.full((7, 14), INDEX["x3"]), 32, RAIL - 22)
    paste(picture, np.full((2, 14), INDEX["x4"]), 32, RAIL - 22)
    return picture


def track():
    """All blocks in the order of `Block` in `cart.rv`. A ramp is two blocks wide and one high,
    so its picture is in both rows of the map: the upper half goes over the edge."""
    up, down = RAIL, RAIL - SIZE
    middle = RAIL - SIZE // 2
    blocks = [
        blank(SIZE, SIZE), straight(), gap(),
        *ramp(slope(up, middle), slope(middle, down)), legs(),
        *ramp(slope(down, middle), slope(middle, up)),
        # The upper halves of both ramps, which are seen in the row above.
        slope(middle + SIZE, up), slope(up, middle + SIZE), buffer(),
        # A ramp down from rails above that go on.
        ramp(slope(up, middle + SIZE), slope(up, up))[0],
    ]
    return np.hstack(blocks)
