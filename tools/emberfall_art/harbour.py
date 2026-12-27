"""What moves off Saltmere in the dark: the two bells of its breakwater, and the boat that
listens to them, for Blender's Python: see `beasts.py`."""

import functools

from rig import ball, block, frustum, group, rod


def bell_frame():
    """Two posts and a beam, and nothing between them."""
    for side in (-1, 1):
        rod("wood", (side * 10, 0, 0), (side * 9, 0, 21), 1.7)
        rod("wood", (side * 10, 4, 0), (side * 9.4, 0, 11), 1.1)
    block("wood", (25, 4, 3), (0, 0, 21.5), bevel=0.5)


def bell(turn):
    """A bell between two posts, which swings by some degrees."""
    bell_frame()
    with group(about=(0, 0, 20), turn=(0, turn, 0)):
        rod("iron", (0, 0, 21), (0, 0, 17), 1.0)
        frustum("brass", 7.0, 3.6, 9.4, (0, 0, 7))
        ball("brass", (3.6, 3.6, 2.2), (0, 0, 16.4))
        frustum("brass", 7.8, 7.4, 1.8, (0, 0, 6))
        ball("iron", (1.8, 1.8, 1.8), (0, 0, 5))


# What the bell of Hearthrow is made of as it cools: white, then red, then like any other.
HEATS = (("core", "heart"), ("heart", "flare"), ("brass", "brass"))


def casting(body, rim):
    """A bell that has just been cast, on the floor."""
    frustum(body, 7.0, 3.6, 9.4, (0, 0, 1.6))
    ball(body, (3.6, 3.6, 2.2), (0, 0, 11.0))
    frustum(rim, 7.8, 7.4, 1.8, (0, 0, 0))
    rod(rim, (-1.6, 0, 13.4), (1.6, 0, 13.4), 1.0)


def castaway(lean):
    """Jorun's son in his boat, wet, with one oar."""
    with group(turn=(0, lean, 0)):
        frustum("wood", 8.4, 13.0, 7, (0, 0, 0), flat=0.55)
        frustum("leather", 11.0, 11.4, 0.6, (0, 0, 7), flat=0.5)
        for side in (-1, 1):
            block("wood", (4.6, 2.6, 7), (side * 12.0, 0, 5.6), (0, side * 24, 0), bevel=0.6)
        ball("blue", (4.4, 3.4, 5.4), (1, 0, 10.6))
        ball("skin", (4.7, 4.2, 4.5), (1, 0.4, 18.4))
        ball("ginger", (5.1, 4.5, 3.9), (1, -0.8, 20.4))
        for side in (-1, 1):
            ball("eye", (0.8, 0.7, 1.3), (1 + side * 1.9, 4.4, 18.0))
        rod("wood", (4, 3, 11), (15, 7, 3), 0.9)
        block("wood", (4.6, 1.4, 3), (15.4, 7.2, 2.6), bevel=0.4)


BELLS = {f"bell{n}": functools.partial(bell, turn) for n, turn in enumerate((0, 24, -24))}
BOATS = {f"castaway{n}": functools.partial(castaway, lean) for n, lean in enumerate((-5, 5))}
CASTINGS = {f"casting{heat}": functools.partial(casting, *looks) for heat, looks in enumerate(HEATS)}
PROPS = {**BELLS, **CASTINGS, "bell_frame": bell_frame, **BOATS}
