"""What is in the place of each tile of a sheet when it is painted in blends: see `blends.py`."""

import functools
import re

import numpy as np

import atlas
import blends
import candlelight
import scenery
import space
import strait
from areas import OPEN
from core import MAPS
from places import AREAS, ROOMS, sheets


def cut(picture):
    """The tiles of a picture, row by row."""
    high, wide = picture.shape[0] // 8, picture.shape[1] // 8
    return picture.reshape(high, 8, wide, 8, *picture.shape[2:]).swapaxes(1, 2).reshape(-1, 8, 8, *picture.shape[2:])


def cells(name):
    """The number of the tile in each cell of a map, row by row, or -1."""
    lines = [line for line in (MAPS / f"{name}.map").read_text("utf-8").split("\n") if not line.startswith("#")]
    first = next(at for at, line in enumerate(lines) if line.startswith("map ")) + 1
    wide, high = map(int, re.findall(r"\d+", lines[first - 1]))
    rows = [[-1 if tile == "." else int(tile) for tile in line.split()] for line in lines[first : first + high]]
    return np.array(rows).reshape(high, wide)


def of_map(name, picture):
    """The tiles of the picture that a map shows, and where they are in its sheet."""
    places = cells(name).ravel()
    return places[places >= 0], cut(picture)[places >= 0]


def area(name, tops_behind):
    """The same of an area: its ground, and what goes over people, which is so many tiles behind."""
    stage, grounds = (AREAS | ROOMS)[name][0].paint()
    ground, tops = stage.layers(np.isin(grounds, OPEN))
    # A model may end a dot earlier than the one the sheet was made from, and then its ground is seen.
    tops = np.where(tops > 0, tops, stage.inks(stage.picture))
    places, tiles = of_map(name, ground)
    return np.concatenate([places, places + tops_behind]), np.concatenate([tiles, of_map(name, tops)[1]])


def together(parts):
    places, tiles = zip(*parts)
    return np.concatenate(places), np.concatenate(tiles)


@functools.cache
def pictures():
    """All that is neither an area nor a scene, painted once by each process, and the book it is in."""
    # `make.py` knows how all of these are made, and has the finer pictures made too.
    import make

    with blends.book() as book:
        return book, make.pictures()


def square():
    """The square of the village by candlelight."""
    stage, _ = AREAS["village"][0].paint()
    day = stage.inks(stage.picture)
    left, top = candlelight.LEFT * 8, candlelight.TOP * 8
    part = day[top : top + candlelight.HIGH * 8, left : left + candlelight.WIDE * 8]
    return candlelight.aglow(blends.opened(), part)


def looks(name, tiles):
    """The numbers of tiles of a sheet which has so many, and the blends in their places. A tile may
    be there often, and then look a little different each time."""
    if name in sheets():
        return together(area(each, tiles // 2) for each in sheets()[name])
    if name == "strait":
        return of_map(name, strait.composed())
    if name == "atlas":
        return together(of_map(*each) for each in atlas.paintings().items())
    picture = square() if name == "candle_square" else scenery.scene(name) if name in space.SCENES else None
    if picture is None:
        book, painted = pictures()
        picture = blends.opened().taken(book, painted[name])
    return np.arange(tiles), cut(picture)
