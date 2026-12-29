"""Ends and slopes of ground that was painted. Both are made of its strip, so that they go on where the
strip ends, whatever part of it that is."""

import numpy as np

import inks

TILE = 8
# How far an end leans out over the last cell of the ground, in pixels.
OVER = 8
# How far an end goes in at each pixel below its surface: a rounded edge, then blocks of rock.
ROUND = (5, 3, 2, 1, 1)
ROCK = (0, 0, 1, 1, 0, 0, 1, 2, 3, 3, 2, 1, 1, 0, 1, 2)
# The line around an end, above and below the edge of the light rock.
LINE, DEEP_LINE = (87, 52, 87), (52, 52, 52)
LIGHT = 34
# What a painted strip gets to below, and what goes on from there.
DARK = (52, 52, 52)
# How deep the rock of a slope is seen, in pixels. Leaning rock needs tiles of its own, and there are not many.
LEANS = 44


def rows_of(strip: np.ndarray, count: int) -> np.ndarray:
    """The first rows of a strip, light or where it is; after its last one all is dark ground."""
    beyond = inks.to_linear(np.array(DARK)) if strip.dtype == float else True
    out = np.empty((count, *strip.shape[1:]), strip.dtype)
    out[:] = beyond
    out[:len(strip)] = strip[:count]
    return out


def ground(land, strip, origin: int, x: int, y: int, wide: int, phase: int):
    """Level ground of `wide` cells, down to the lowest row."""
    top, columns = y * TILE - origin, np.arange(x * TILE, (x + wide) * TILE)
    light, there = (rows_of(part, land.light.shape[0] - top)[:, (columns + phase * TILE) % part.shape[1]] for part in strip)
    here = np.s_[top:, x * TILE:(x + wide) * TILE]
    land.light[here][there] = light[there]
    land.there[here] |= there


def end(land, strip, origin: int, x: int, y: int, phase: int, side: int):
    """The end of a piece of ground at the cell `x`: `side` is -1 for its left one, and 1 for its right."""
    top = y * TILE - origin
    light, there = (rows_of(part, land.light.shape[0] - top) for part in strip)
    # What grows above the surface does not lean out.
    for row in range(origin, len(light)):
        depth = row - origin
        inward = ROUND[depth] if depth < len(ROUND) else ROCK[depth % len(ROCK)]
        for out in range(OVER - inward):
            at = x * TILE + out if side > 0 else x * TILE - 1 - out
            if not 0 <= at < land.light.shape[1]:
                continue
            column = (at + phase * TILE) % light.shape[1]
            if not there[row, column]:
                continue
            color = light[row, column]
            if out == OVER - inward - 1:
                color = inks.to_linear(LINE if depth < LIGHT else DEEP_LINE)
            land.light[top + row, at] = color
            land.there[top + row, at] = True


def slope(land, strip, origin: int, x: int, low: int, wide: int, up: bool, phase: int):
    """Ground that rises or falls by a pixel for every two, `low` being the row of its lower end."""
    columns = strip[0].shape[1]
    for i in range(wide * TILE):
        surface = low * TILE - (i if up else wide * TILE - 1 - i) // 2
        at, top = x * TILE + i, surface - origin
        light, there = (rows_of(part[:, (at + phase * TILE) % columns], land.light.shape[0] - top) for part in strip)
        # The slope has the place for itself.
        land.there[top:, at] = there
        light[origin + LEANS:] = inks.to_linear(np.array(DARK))
        land.light[top:, at][there] = light[there]
