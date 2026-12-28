"""Water that falls, in four pictures, one below the other, which the game shows in turn:
the river out of the arch of the toll bridge, 48 by 72 pixels, and what comes down a cliff
two cells wide. Of the latter there is the edge above and a part that repeats below it."""

import numpy as np

from core import INDEX, blank

WIDE, HIGH, FRAMES = 48, 72, 4
# How far the water has come down from one picture to the next. The threads repeat after
# `FRAMES` such steps, and after two tiles, so that the pictures take few of them.
STEP = 4
PERIOD = STEP * FRAMES
# Half the width of the water under the arch, and where the foam in the pool begins.
HALF, FOOT = 20, 54
# The colour of each column of the sheet, mirrored at its middle, and where its thread of
# light begins.
BODY = "w1 w2 w2 w3 w2 w1 w2 w2 w3 w2 w1 w1 w2 w3 w2 w2 w1 w2 w2 w3 w2 w2 w1 w1".split()
PHASES = (0, 9, 4, 13, 7, 2, 11, 5, 14, 8, 1, 12)


def pour():
    """All pictures of the fall."""
    return np.vstack([picture(number) for number in range(FRAMES)])


def picture(number):
    """One picture of the fall, in the numbers of colours."""
    out = blank(WIDE, HIGH)
    for x in range(WIDE):
        off = abs(x - (WIDE - 1) / 2)
        if off < HALF:
            fill_column(out, x, off, number * STEP)
        foam_column(out, x, off, number)
    return out


def threaded(color, place):
    """The colour of water at a place of the thread of light in its column."""
    lighter, long = {"w3": ("fw", 7), "w2": ("w3", 4), "w1": ("w2", 6)}[color]
    return lighter if place < long else color


def fill_column(out, x, off, fallen):
    """Water in one column, which begins lower at the sides, as the arch is round."""
    top = 4 + round(9 * (1 - np.sqrt(1 - (off / (HALF + 0.5)) ** 2)))
    color = BODY[min(x, WIDE - 1 - x)]
    phase = PHASES[x // 2 % len(PHASES)]
    for y in range(top, FOOT + 4):
        shown = threaded(color, (y - fallen + phase) % PERIOD)
        # It is bright where it bends over the edge, and dark at its sides.
        if y < top + 2:
            shown = "w3"
        if off > HALF - 1.5:
            shown = "w1"
        out[y, x] = INDEX[shown]


def foam_column(out, x, off, number):
    """The foam where the water comes down, which spreads wider than the fall."""
    turn = number / FRAMES
    swell = 2.5 * np.sin(2 * np.pi * (x / 12 + turn)) + 1.5 * np.sin(2 * np.pi * (x / 7 - turn))
    side = max(0.0, off - HALF + 3)
    first = round(FOOT + swell + side * 1.2)
    last = round(FOOT + 11 - swell / 2 - side * 0.6)
    for y in range(max(first, 0), min(last, HIGH)):
        ripple = y >= last - 2 or y == first
        out[y, x] = INDEX["w3" if ripple else "fw"]
    # Rings on the pool.
    ring = FOOT + 15 + round(np.sin(2 * np.pi * (x / 16 + turn)))
    if (x + number * STEP) % PERIOD < 6 and off < HALF:
        out[min(ring, HIGH - 1), x] = INDEX["w3"]


# The water down a cliff: the edge and then the part that repeats, a cell each.
CLIFF_WIDE, CLIFF_HIGH = 32, 32


def cliff():
    """All pictures of the water down a cliff."""
    return np.vstack([cliff_picture(number) for number in range(FRAMES)])


def cliff_picture(number):
    """One picture of it."""
    out = blank(CLIFF_WIDE, CLIFF_HIGH)
    for x in range(CLIFF_WIDE):
        edge = min(x, CLIFF_WIDE - 1 - x)
        color = BODY[(edge + 3) % len(BODY)]
        phase = PHASES[x // 2 % len(PHASES)]
        for y in range(CLIFF_HIGH):
            shown = threaded(color, (y - number * STEP + phase) % PERIOD)
            # The sides are in the shade of the cliff, and it is bright where it bends over.
            if edge < 2:
                shown = "w1"
            elif 2 <= y < 5 + (x // 3 + number) % 2:
                shown = "fw"
            out[y, x] = INDEX[shown]
    return out
