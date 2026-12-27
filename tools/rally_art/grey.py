"""Tracks in flat colours, to try how cars drive on them before anything is painted. They need no
renders."""

import numpy as np

import roads
from space import CELL, TILE, WORLD
from track import Track

# Two shades for each surface, in the levels of a Mega Drive, for one to see how fast the
# ground goes by.
SHADES = {
    "road": ((144, 144, 144), (116, 116, 116)),
    "verge": ((116, 116, 87), (87, 87, 87)),
    "grass": ((87, 87, 87), (52, 52, 52)),
    "gravel": ((172, 144, 116), (116, 116, 87)),
    "mud": ((116, 87, 52), (87, 52, 52)),
    "water": ((52, 87, 144), (52, 116, 172)),
    "ice": ((206, 255, 255), (172, 206, 206)),
    "pad": ((255, 206, 52), (255, 255, 255)),
    "mound": ((206, 206, 206), (87, 87, 87)),
}
WHITE, BLACK = (255, 255, 255), (0, 0, 0)


def pictures(track: Track, ground: np.ndarray) -> list[np.ndarray]:
    """Both playfields, as RGBA, of a track with these surfaces. Nothing here is higher than a
    car."""
    y, x = np.indices((WORLD[1], WORLD[0]))
    kinds = np.kron(ground, np.ones((TILE, TILE), int))
    # Squares of two tiles, and on what one drives over in a moment stripes of half of one.
    second = (x // 16 + y // 16) % 2
    narrow = (x // 4 + y // 4) % 2
    back = np.zeros((*kinds.shape, 4), np.uint8)
    back[..., 3] = 255
    for name, shades in SHADES.items():
        pattern = narrow if name in ("pad", "mound") else second
        here = kinds == roads.SURFACES.index(name)
        back[here, :3] = np.array(shades, np.uint8)[pattern[here]]
    _paint_line(track, back, kinds)
    return [back, np.zeros_like(back)]


def _paint_line(track: Track, back: np.ndarray, kinds: np.ndarray) -> None:
    column, row = roads.start(track.ground)
    y, x = np.indices(kinds.shape)
    middle = column * CELL + CELL // 2 + roads.LINE_AT
    here = ((np.abs(x + 0.5 - middle) < roads.LINE_HALF) & (y // CELL == row)
            & (kinds == roads.SURFACES.index("road")))
    second = (x // 4 + y // 4) % 2
    back[here, :3] = np.array((WHITE, BLACK), np.uint8)[second[here]]
