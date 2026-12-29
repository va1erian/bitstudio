"""Chests, the crystal, the gate of the cave, and flames, for Blender's Python: see `beasts.py`."""

import functools

from beasts import flame
import harbour
from rig import ball, block, frustum, group, rod, scaled

# With the line around it a chest is as wide as its cell, so it does not cover the walls beside it.
WIDE, DEEP, HIGH = 13, 9, 6
# How far the bands are from its middle, and how wide they are.
BANDS, BAND = 4.6, 2.4


def trunk():
    """The lower half of a chest, with its bands."""
    block("plank", (WIDE - 1, DEEP, HIGH), (0, 0, HIGH / 2), bevel=0.6)
    for side in (-1, 1):
        block("brass", (BAND, DEEP + 1.2, HIGH + 0.4), (side * BANDS, 0, HIGH / 2), bevel=0.4)
    block("brass", (WIDE, DEEP + 0.8, 1.6), (0, 0, HIGH - 0.4), bevel=0.4)


def lid(name, wide, radius, at):
    """Half a barrel that lies on its side; what is below is in the trunk."""
    side, front, up = at
    rod(name, (side - wide / 2, front, up), (side + wide / 2, front, up), radius)


def chest():
    """A chest with a round lid and a large lock."""
    trunk()
    lid("plank", WIDE - 1, 4.6, (0, 0, HIGH))
    for side in (-1, 1):
        lid("brass", BAND, 5.2, (side * BANDS, 0, HIGH))
    block("brass", (3.8, 2.0, 4.6), (0, DEEP / 2 + 0.6, HIGH - 0.4), bevel=0.5)
    ball("eye", (0.9, 0.8, 1.1), (0, DEEP / 2 + 1.7, HIGH - 0.4))


def chest_open():
    """The chest with its lid thrown back. It is empty."""
    trunk()
    block("eye", (WIDE - 3, DEEP - 2.4, 1.6), (0, 0, HIGH + 0.2), bevel=0)
    block("plank", (WIDE - 1, 2.4, 7.0), (0, -DEEP / 2 - 0.8, HIGH + 3.6), (14, 0, 0), 0.8)
    block("eye", (WIDE - 4, 1.0, 4.4), (0, -DEEP / 2 + 0.7, HIGH + 3.2), (14, 0, 0), 0)
    for side in (-1, 1):
        block("brass", (BAND, 3.0, 7.6), (side * BANDS, -DEEP / 2 - 0.8, HIGH + 3.6), (14, 0, 0), 0.5)


def spike(at, rings, lean=0):
    """A crystal with six flat faces; `rings` says how thick it is at which heights. The
    light catches the edge between two of its faces."""
    side, front, up = at
    with group(about=at, turn=(0, lean, 26)):
        for (thick, low), (over, high) in zip(rings, rings[1:]):
            frustum("crystal", thick, over, high - low, (side, front, up + low), sides=6)
            ends = [(side - wide * 0.5, front + wide * 0.87, up + height)
                    for wide, height in ((thick, low), (over, high))]
            rod("glint", *ends, 0.45)


def crystal():
    """The crystal that hovers, with a point below as well."""
    spike((0, 0, 0), ((0.1, 0), (6.2, 9.0), (6.2, 15.0), (0.1, 26.6)))


def crystal_foot():
    """The stone over which it hovers, with small ones that grow there."""
    frustum("iron", 11.0, 10.0, 2.2, (0, 0, 0), flat=0.7)
    frustum("iron", 8.4, 7.4, 2.0, (0, 0, 2.2), flat=0.7)
    for side, high, lean in ((-7.0, 9.6, -20), (7.0, 7.6, 22)):
        spike((side, 1.6, 1.8), ((1.9, 0), (2.8, high * 0.6), (0.1, high)), lean)


def gate():
    """Bars of iron between two posts, with a lock."""
    for x in (-8.5, 0, 8.5):
        rod("steel", (x, 0, 0), (x, 0, 28.0), 1.25)
        rod("steel", (x, 0, 27.0), (x, 0, 32.6), 2.0, 0.2)
    for side in (-1, 1):
        rod("iron", (side * 13.8, 0, 0), (side * 13.8, 0, 30.0), 1.9)
        ball("steel", (2.3, 2.3, 2.3), (side * 13.4, 0, 30.4))
    for up in (4.6, 25.6):
        block("iron", (27, 2.4, 2.4), (0, 0.4, up), bevel=0.5)
    block("brass", (9.0, 4.0, 8.6), (0, 1.0, 15.4), bevel=1.2)
    ball("eye", (1.7, 1.2, 1.7), (0, 3.4, 16.8))
    block("eye", (1.5, 1.2, 3.6), (0, 3.2, 14.6), bevel=0)


# How the three tongues of a fire lean, and how high they are, in one of its moments.
TURNS = (((-2.2, 0.90), (2.0, 1.00), (3.0, 0.80)), ((1.6, 1.06), (-2.6, 0.90), (1.0, 1.02)),
         ((-0.6, 0.78), (0.6, 1.08), (-2.4, 0.92)))
# Each colour lies before the last, as flat as paper: how large it is, and how far up
# it begins.
FLAT = (1, 0.03, 1)
SHEETS = (("wrath", 1.0, 0.0), ("blaze", 0.84, 0.3), ("flare", 0.66, 0.6), ("heart", 0.46, 0.9), ("core", 0.24, 1.2))


def tongues(turn, wide, high, apart):
    """A fire with a tall tongue between two small ones."""
    for layer, (name, size, up) in enumerate(SHEETS):
        for (lean, tall), side, part in zip(TURNS[turn], (-1, 0, 1), (0.68, 1.0, 0.68)):
            if layer == len(SHEETS) - 1 and side:
                continue
            at = (side * apart, layer * 20 + abs(side) * 4, up)
            reach = high * part * tall * (0.3 + 0.7 * size)
            flame(name, at, wide * part * size, reach, lean * wide / 7 * (1 if side == 0 else part))
    scaled(FLAT)


def small_flame(turn):
    """One tongue, for a spell."""
    lean, tall = TURNS[turn][1]
    for layer, (name, size, up) in enumerate(SHEETS[1:]):
        flame(name, (0, layer * 20, up), 5.6 * size, 14.0 * tall * (0.42 + 0.58 * size), lean)
    scaled(FLAT)


PROPS = {
    **harbour.PROPS,
    "chest": chest, "chest_open": chest_open, "gate": gate,
    "crystal": crystal, "crystal_foot": crystal_foot,
    **{f"fire{turn}": functools.partial(tongues, turn, 8.4, 30, 8.6) for turn in range(3)},
    **{f"flame{turn}": functools.partial(small_flame, turn) for turn in range(3)},
}
