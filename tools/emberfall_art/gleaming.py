"""Whom one fights in Brightholm, for Blender's Python: see `beasts.py`."""

import math

from beasts import eyes
from rig import ball, block, frustum, group, limb, rod, web


def glass_moth():
    """A Glint: a moth of glass with eyes on its wings. It gives back what light it gets."""
    with group((0, 0, 5)):
        for side in (-1, 1):
            # Two wings on each side: a skin of glass in a frame of light.
            upper = [(side * 2, 0, 15), (side * 11, -3, 29), (side * 20, -5, 27), (side * 20.5, -5, 18), (side * 8, -1, 12)]
            lower = [(side * 3, -1, 12), (side * 14, -4, 14), (side * 15, -4, 5), (side * 8, -2, 2)]
            for corners in (upper, lower):
                web("gem", corners, 1.2)
                for one, other in zip(corners, corners[1:] + corners[:1]):
                    limb("pale", one, other, 0.9)
            ball("glare", (2.9, 1.2, 2.9), (side * 14.6, -1.4, 22.4))
            ball("eye", (1.4, 1.0, 1.4), (side * 14.6, -0.2, 22.4))
            # Feelers like feathers.
            limb("pale", (side * 1.6, 3, 21), (side * 6.4, 6, 28), 0.8)
            ball("glare", (1.3, 1.3, 1.3), (side * 6.8, 6, 28.6))
        for step in range(5):
            ball("pale", (3.6 - step * 0.45, 3.6 - step * 0.4, 3.0), (0, 1 - step * 0.6, 14 - step * 3.0))
        ball("pale", (4.8, 4.6, 4.4), (0, 3.0, 18.6))
        eyes(2.3, 7.0, 19.4, 0.7)


def lamplighter_armed():
    """The Lamplighter with his pole held across, and all of his lamps lit."""
    for side in (-1, 1):
        limb("iron", (side * 5, 0, 13), (side * 6.4, 1.5, 4), 4.0)
        ball("leather", (4.6, 6.4, 3.2), (side * 6.6, 3, 2.6))
    # The coat, which is wide below, with tails that the light blows about.
    frustum("white", 15, 9.0, 20, (0, -1, 7), flat=0.76)
    for side, lean in ((-12, -7), (10, 6), (0, 1)):
        rod("white", (side * 0.7, -4, 12), (side + lean, -9, 3.6), 6.0, 0.8)
    block("blue", (5.2, 2.0, 19), (0, 10.2, 17), (-14, 0, 0))
    for up in range(4):
        ball("gold", (1.2, 1.0, 1.2), (0, 11.4 - up * 1.0, 11 + up * 4.6))
    ball("white", (11.6, 8.4, 8.0), (0, 0, 29))
    for side in (-1, 1):
        ball("gold", (5.4, 5.0, 3.0), (side * 11.4, 0, 33))
        for front in (-3, 0, 3):
            limb("gold", (side * 14.4, front, 32), (side * 15.4, front, 28.6), 0.8)
    # The pole goes from the lower right to the upper left, with the lamp at its upper end.
    limb("white", (11, 1, 31), (15, 10, 22), 4.0)
    limb("white", (-11, 1, 31), (-14, 11, 31), 4.0)
    for hand in ((15.4, 11.6, 21), (-14.4, 12.6, 31.6)):
        ball("white", (3.5, 3.5, 3.5), hand)
    rod("wood", (23, 13, 13), (-20.6, 14, 37), 1.5)
    lantern((-21.6, 14, 42))
    with group((0, 3, 0)):
        lamplighter_head()


def lantern(at):
    """A lamp whose light stands around it like the hours of a clock."""
    side, front, up = at
    frustum("gold", 4.4, 3.4, 2, (side, front, up - 6))
    ball("glare", (4.2, 4.2, 4.6), at)
    ball("glint", (2.6, 2.6, 3.0), (side, front + 2.6, up + 0.4))
    frustum("gold", 5.0, 0.8, 4, (side, front, up + 3.4))
    for turn in range(8):
        angle = math.tau * turn / 8
        rod("glare", (side + 6.2 * math.cos(angle), front, up + 6.2 * math.sin(angle)),
            (side + 9.4 * math.cos(angle), front, up + 9.4 * math.sin(angle)), 0.9, 0.3)


def lamplighter_head():
    """A beard to a point, and a tall hat with a lamp before it."""
    ball("skin", (8.6, 8.0, 8.4), (0, 1, 42))
    for side in (-1, 1):
        ball("eye", (1.4, 1.0, 1.9), (side * 3.4, 8.4, 43))
        ball("glint", (0.7, 0.5, 0.8), (side * 3.4 - 0.5, 9.0, 43.8))
        rod("blond", (side * 1.0, 9.0, 39.4), (side * 6.0, 7.4, 40.6), 1.5, 0.4)
        ball("blond", (2.6, 4.4, 5.0), (side * 7.8, -0.6, 41))
    ball("skin", (1.8, 2.0, 1.6), (0, 9.6, 41))
    rod("blond", (0, 6.6, 38), (0, 9.6, 27.6), 5.0, 0.6)
    frustum("blue", 14.0, 13.2, 1.8, (0, 0, 47.6))
    frustum("gold", 9.4, 9.2, 2.4, (0, 0, 49.4))
    frustum("blue", 9.0, 8.0, 9.0, (0, 0, 51.6))
    ball("gold", (3.4, 2.0, 3.4), (0, 9.0, 54))
    ball("glint", (2.0, 1.4, 2.0), (0, 10.6, 54))


BODIES = {make.__name__: make for make in (glass_moth, lamplighter_armed)}
