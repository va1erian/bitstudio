"""The machines of the army, up to the size of a soldier. They look to the right."""

import math

from shapes import ball, beam, block, group, limb, rod, swung


def turret(number):
    """The gun from flat to upright, then the base it turns on. The gun stands at the origin."""
    if number == 5:
        block("steel", (25, 14, 5), (0, 0, -11), bevel=1.4, top=(0.82, 0.9))
        block("dark", (17, 10, 6), (0, 1, -7), bevel=1.0)
        block("stripe", (19, 1.2, 1.8), (0, -7, -10.4), bevel=0.2)
        return
    with group(turn=(0, -number * 22.5, 0)):
        for side in (-2.6, 2.6):
            rod("steel", (4, side, 0), (15, side, 0), 1.7)
            rod("dark", (13, side, 0), (16.5, side, 0), 2.3)
    ball("red", (7.6, 7.6, 7.2), (0, 0, 0))
    block("steel", (8, 9, 3), (-1, 0, 6), bevel=1.0)
    with group(turn=(0, -number * 22.5, 0)):
        ball("lens", (2.2, 2.2, 2.0), (4.4, -5.6, 1.2))


def mortar(number):
    """A short tube on a carriage: at rest, raised, and kicked back by a shot."""
    block("steel", (27, 14, 6), (0, 0, 4), bevel=1.4, top=(0.86, 0.9))
    for x in (-8, 0, 8):
        rod("dark", (x, -8, 3), (x, -5, 3), 3.0)
        rod("steel", (x, -8.6, 3), (x, -8, 3), 1.4)
    out = (0, 4, 1)[number]
    with group(shift=(0, 0, 11), turn=(0, 14, 0)):
        rod("red", (0, 0, -4), (0, 0, 7), 6.0)
        rod("steel", (0, 0, 5), (0, 0, 9 + out), 4.8)
        rod("dark", (0, 0, 8 + out), (0, 0, 10 + out), 5.4)
        rod("red", (0, 0, 9.4 + out), (0, 0, 10.4 + out), 3.4)
    ball("lens", 1.6, (-9, -6.6, 8))


def drone(number):
    """An eye between two rotors; its wings fold when it dives."""
    dives = number > 1
    ball("red", (6.4, 6.0, 5.2), (0, 0, 0))
    ball("lens", (3.0, 3.0, 3.0), (4.0, -3.2, -0.6))
    block("steel", (9, 7, 2.6), (-2, 0, 4.4), bevel=0.8)
    for side in (-1, 1):
        with group(turn=(0, 0, 0), shift=(side * (5 if dives else 8), 0, 3)):
            beam("dark", (-side * 5, 0, 0), (0, 0, 1), 2, 1.6)
            rod("steel", (0, 0, 0), (0, 0, 2.6), 1.2)
            wide = 6.4 if number % 2 == 0 else 2.6
            block("pale", (wide, 1.8, 0.9), (0, 0, 3.4), (0, 0, 35 * number), bevel=0.2)
    rod("dark", (-4, 0, -4), (-7, 0, -7), 1.0, 0.4)


def hound(number):
    """A dog of steel: four pictures of a gallop, one that crouches and one that leaps."""
    if number < 4:
        turn = number / 4 * math.tau
        angles = [(34 * math.sin(turn + shift), 30 * math.cos(turn + shift)) for shift in (0, 0.7, math.pi, math.pi + 0.7)]
        high, tilt = 13.5 + 1.2 * math.sin(turn), 5 * math.cos(turn)
    elif number == 4:
        angles, high, tilt = [(38, -74), (30, -66), (44, -70), (36, -60)], 8.5, -8
    else:
        angles, high, tilt = [(62, 60), (70, 66), (-58, -76), (-66, -80)], 13, 14
    with group(shift=(0, 0, high), turn=(0, -tilt, 0)):
        block("steel", (17, 7, 6.4), (-1, 0, 1), bevel=2.0, top=(0.9, 0.7))
        block("red", (10, 7.6, 4), (4, 0, 3), bevel=1.4, top=(0.8, 0.7))
        for x in (-7, -4, -1):
            block("dark", (1.4, 7.4, 4), (x, 0, 1.8), bevel=0.3)
        with group(shift=(10, 0, 5), turn=(0, 10, 0)):
            block("steel", (8, 5.4, 5), (3, 0, 0), bevel=1.2, top=(0.7, 0.8))
            block("dark", (6.4, 4.4, 1.6), (6, 0, -2.8), (0, 16, 0), 0.4)
            block("pale", (4.6, 4.0, 0.9), (6.4, 0, -1.8), bevel=0.1)
            block("lens", (2.6, 5.8, 1.3), (3.6, 0, 1.0), bevel=0.3)
            for side in (-1.8, 1.8):
                rod("dark", (0, side, 2), (-2.6, side, 5.4), 1.1, 0.3)
        rod("dark", (-9, 0, 2), (-15, 0, 5), 1.0, 0.4)
        for i, (thigh, shin) in enumerate(angles):
            x, side = (6 if i < 2 else -7), (-3 if i % 2 == 0 else 3)
            knee = swung((x, side, -1), 7, thigh)
            foot = swung(knee, 7, shin if number < 4 else shin)
            limb("steel", (x, side, -1), knee, 2.3, 1.6)
            limb("dark", knee, foot, 1.5, 1.1)
            ball("steel", (1.9, 1.6, 1.2), foot)


def pod(number):
    """A box with wings that brings a core."""
    block("pale", (18, 9, 9), (0, 0, 0), bevel=3.0)
    ball("lens", (4.6, 4.6, 4.6), (1, -3.4, 0))
    block("steel", (3, 9.6, 9.6), (-7, 0, 0), bevel=0.8)
    for side in (-1, 1):
        block("red", (7, 2, 5.4), (-6, side * 3, side * 6 + 1), (0, -24 * side, 0), 0.6)
    rod("dark", (-9, 0, 0), (-12, 0, 0), 2.6, 3.2)
    ball("lamp", (3 if number else 4.4, 2, 2.0), (-13, 0, 0))


def twin(number):
    """One of two large drones, which hold a beam between them."""
    ball("steel", (15, 11, 12), (0, 0, 0))
    block("red", (20, 14, 6), (0, 0, 8), bevel=2.4, top=(0.6, 0.7))
    ball("dark", (8, 5, 8), (3, -8, -1))
    ball("lens", (5.4, 4, 5.4), (4, -11, -1))
    for side in (-1, 1):
        beam("steel", (side * 11, 0, 5), (side * 19, 0, 8), 6, 4)
        rod("dark", (side * 19, 0, 6), (side * 19, 0, 13), 2.4)
        block("pale", ((11, 4)[number], 3, 1.4), (side * 17.5, 0, 14), (0, 0, 20 * side), 0.2)
    for x in (-7, 7):
        rod("dark", (x, -4, -9), (x, -4, -16), 2.4, 1.8)
        ball("lamp", 1.8, (x, -5, -17))
    block("stripe", (14, 2, 2.4), (-1, -11, 9), bevel=0.3)


def raft(_):
    """What carries somebody over water, or up and down."""
    block("steel", (46, 13, 5), (0, 0, -2.5), bevel=1.0)
    for x in range(-19, 20, 8):
        block("stripe", (4, 1.4, 3), (x, -7, -2.6), (0, 28, 0), 0.1)
    for x in (-14, 14):
        ball("red", (7, 6, 4), (x, 0, -7))
        rod("dark", (x, -5, -8), (x, -6, -8), 2.6)
