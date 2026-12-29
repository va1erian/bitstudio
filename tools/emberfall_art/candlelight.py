"""The square of Emberfall at the end of the long night: its brazier burns again, and one sees by
its light how many have come. Around them it is night yet.

That is one picture with its light in it, and no tiles of the village: with those of the day
and of the night together there would be more palettes than a console has.
"""

import numpy as np

import inks
from awake import map_of
from core import INDEX, NUMBER
from develop import DARKER
from palettes import CANDLELIT, UNLIT, fit

# The part of the village that a Mega Drive shows then, in tiles.
LEFT, TOP, WIDE, HIGH = 22, 16, 44, 31
# The middle of the light in that part, in pixels, how far it reaches to the sides and up, and in
# which parts of that everything is as by day, and in a shade.
MIDDLE, REACH = (146, 104), (150, 92)
DAY, SHADE, TWILIGHT = 0.62, 0.95, 0.16


def square(sheet, tops):
    """The part of the village, with what stands on its ground, from the numbers of the colours
    of its sheet. The tops are so many tiles behind."""
    cells, _ = map_of("village")
    cells = cells[TOP : TOP + HIGH, LEFT : LEFT + WIDE]
    wide = sheet.shape[1] // 8
    out = np.zeros((HIGH * 8, WIDE * 8), NUMBER)
    for behind in (0, tops):
        for (y, x), number in np.ndenumerate(cells + behind):
            row, column = divmod(int(number), wide)
            tile = sheet[row * 8 : row * 8 + 8, column * 8 : column * 8 + 8]
            place = out[y * 8 : y * 8 + 8, x * 8 : x * 8 + 8]
            place[tile > 0] = tile[tile > 0]
    return out


def aglow(book, day):
    """The part of the village in blends, lit from its middle without dots."""
    rows, columns = np.indices(day.shape)
    away = np.hypot((columns - MIDDLE[0]) / REACH[0], (rows - MIDDLE[1]) / REACH[1])
    dim, night = book.changed(day, DARKER, 1), book.changed(day, by_night(), 1)
    # As wide as the dots are spread.
    part = [np.clip((away - edge) / TWILIGHT + 0.5, 0, 1) for edge in (DAY, SHADE)]
    return book.mixed(book.mixed(day, dim, part[0]), night, part[1])


def by_night():
    """For each colour the one that it has at night."""
    names = {number: name for name, number in INDEX.items()}
    return np.array([INDEX.get(f"moon-{names.get(number)}", number) for number in range(len(DARKER))])


def candlelight(sheet, tops):
    """The square, lit from its middle."""
    day = square(sheet, tops)
    rows, columns = np.indices(day.shape)
    pattern = np.tile(inks.DITHER, (HIGH * 2, WIDE * 2)) * TWILIGHT
    away = np.hypot((columns - MIDDLE[0]) / REACH[0], (rows - MIDDLE[1]) / REACH[1]) + pattern
    return fit(np.where(away < DAY, day, np.where(away < SHADE, DARKER[day], by_night()[day])), CANDLELIT, UNLIT)
