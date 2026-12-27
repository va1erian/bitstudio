"""The mirrors in the house of the lamp and what they light, for Blender's Python. They are
sprites of 32 by 32 pixels, in the colours of the city: see `panes.py`."""

import math

from panes import coral, gilt, glass, marble, shade
from solids import box, cone, lump, material


def pedestal():
    """A round stone that turns, on which a mirror stands."""
    cone(shade(), 8.6, 8.6, 1.2, (0, 0, 0), sides=32)
    cone(marble(0.95), 7.8, 7.4, 3.4, (0, 0, 0.8), sides=32)
    cone(gilt(), 6.6, 6.6, 1.2, (0, 0, 4.0), sides=32)


def plate(turn, silver, tall=15):
    """A mirror in a frame of gold, turned by so many degrees from facing us."""
    angle = math.radians(turn)
    along, across = (math.cos(angle), math.sin(angle)), (-math.sin(angle), math.cos(angle))
    middle = 5 + tall / 2
    box(gilt(), (19, 2.6, tall + 3), (0, 0, middle), (0, 0, turn), bevel=0.5)
    for side in (-1, 1):
        at = side * 1.2
        box(silver, (15.6, 1, tall - 0.6), (across[0] * at, across[1] * at, middle), (0, 0, turn), bevel=0)
        for where, wide in ((-3.4, 2.4), (0.6, 1.2)):
            box(glass(4), (wide, 1.2, tall - 1.4), (across[0] * at + along[0] * where, across[1] * at + along[1] * where, middle),
                (0, 0, turn), bevel=0)
        lump(gilt(), (1.9, 1.9, 1.9), (along[0] * side * 9, along[1] * side * 9, 6 + tall + 1.4), detail=3)


def mirror(turn, silver):
    pedestal()
    plate(turn, silver)


def half(turn):
    """A mirror that has lost half of its silver: some light goes on through it."""
    pedestal()
    plate(turn, coral())


def coat():
    """The half mirror with somebody's coat on it."""
    half(45)
    cloth = material("coat", (0.055, 0.030, 0.090), 0.9)
    box(cloth, (20, 9, 14), (0, 0, 15), (0, 0, 45), bevel=2.0, top=(0.86, 0.5))
    box(gilt(), (3, 1.2, 1.2), (0, -7, 20), bevel=0.2)


def eye(lit):
    """A prism on a post: the door that belongs to it opens while there is light in it."""
    cone(marble(0.95), 7, 6, 4, (0, 0, 0), sides=28)
    cone(gilt(), 2.4, 2.0, 7, (0, 0, 4), sides=16)
    cone(gilt(), 5.4, 5.4, 1.6, (0, 0, 10.4), sides=28)
    shine = material("shine", (1.0, 0.92, 0.66), 0.2)
    look = (shine, glass(4)) if lit else (glass(1), glass(0))
    if lit:
        for turn in range(0, 180, 45):
            box(gilt(), (27, 0.8, 1.6), (0, 3, 18.4), (0, turn, 0), bevel=0)
    for low, high, up, tall in ((3.0, 6.0, 12, 5), (6.0, 0.3, 17, 8)):
        part = cone(look[0], low, high, tall, (0, 0, up), (0, 0, 30), sides=6)
        for face in part.data.polygons:
            face.use_smooth = False
    box(look[1], (1.6, 1, 7), (-2, -5.6, 16), (0, 12, 0), bevel=0)


def leaf(wide):
    """A door of glass between two posts, whose halves are each so wide."""
    for side in (-1, 1):
        box(marble(1.3), (3, 4, 27), (side * 9, 0, 13.5), bevel=0.6)
        lump(gilt(), (2, 2, 2), (side * 9, 0, 28), detail=3)
        x = side * (7.4 - wide / 2)
        box(gilt(), (wide, 1.6, 24), (x, 0, 12.6), bevel=0.2)
        if wide > 3:
            box(glass(2), (wide - 1.8, 2, 21.6), (x, 0, 12.6), bevel=0)
            box(glass(4), (1.2, 2.4, 19), (x - 0.8, 0, 12.6), (0, 9, 0), bevel=0)


THINGS = {
    "mirror_up": lambda: mirror(45, glass(2)), "mirror_edge": lambda: mirror(90, glass(2)),
    "mirror_down": lambda: mirror(-45, glass(2)),
    "half_up": lambda: half(45), "half_edge": lambda: half(90), "half_down": lambda: half(-45),
    "eye_dark": lambda: eye(False), "eye_lit": lambda: eye(True),
    "leaf_shut": lambda: leaf(7.2), "leaf_ajar": lambda: leaf(3.4), "leaf_open": lambda: leaf(1.4), "coat": coat,
}
