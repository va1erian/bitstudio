"""What grew in the base: people who are none any more, and what comes out of eggs."""

import math

from people import CROUCH, STAND, TORSO, WAIST, legs
from shapes import ball, bent, block, group, limb, rod, swung


def _husk_body(lean, near, far):
    """A body with one arm that has become a blade of bone. `near` and `far` are how far the
    arms are swung forwards."""
    chest = swung((0, 0, 0), TORSO, 180 - lean)
    middle = (chest[0] * 0.6, 0, chest[2] * 0.6)
    limb("rag", (0, 0, 0), middle, 4.2, 4.8)
    ball("rag", (5.0, 6.0, 5.4), middle)
    ball("flesh", (5.4, 5.4, 4.8), (chest[0] - 2.2, 1.4, chest[2] - 0.6), 0.10, 3)
    for i, (x, z) in enumerate(((-5.6, 1), (-6.6, -3), (-3.8, 4))):
        rod("bone", (chest[0] + x * 0.6, 0, chest[2] + z), (chest[0] + x * 1.5, 0, chest[2] + z * 1.7), 1.3, 0.2)
    ball("slime", 1.7, (chest[0] - 3.4, -4.4, chest[2] - 1.4))
    ball("slime", 1.1, (chest[0] + 1.0, -5.0, chest[2] - 4.4))
    head = swung(chest, 5.4, 180 - lean - 30)
    limb("flesh", chest, head, 2.0)
    ball("raw", (3.4, 3.2, 3.6), (head[0] + 0.5, 0, head[2]))
    block("void", (2.6, 3.6, 2.6), (head[0] + 3.0, -0.8, head[2] - 2.2), bevel=0.8)
    for y in (-1.8, 0, 1.2):
        rod("tooth", (head[0] + 3.6, y - 0.6, head[2] - 0.8), (head[0] + 3.8, y - 0.6, head[2] - 2.6), 0.5, 0.1, 8)
    ball("eye", 1.2, (head[0] + 2.8, -1.9, head[2] + 1.0))
    # The far arm is a hand still, the near one a blade.
    shoulder = (chest[0], 5.8, chest[2] - 1)
    elbow = swung(shoulder, 7, far)
    limb("rag", shoulder, elbow, 2.3, 1.8)
    hand = swung(elbow, 7.5, far + 24)
    limb("flesh", elbow, hand, 1.8, 1.4)
    shoulder = (chest[0], -5.6, chest[2] - 1)
    elbow = swung(shoulder, 7, near)
    limb("flesh", shoulder, elbow, 3.2, 2.6)
    tip = swung(elbow, 15, near + 30)
    limb("raw", elbow, swung(elbow, 6, near + 30), 3.0, 2.2)
    rod("bone", swung(elbow, 4, near + 30), tip, 2.4, 0.2)


def husk(number):
    if number < 6:
        turn = number / 6 * math.tau
        strides = [(6 + 24 * math.sin(p), 6 + 24 * math.sin(p) - 10 - 34 * max(0, math.cos(p))) for p in (turn, turn + math.pi)]
        with group(shift=(0, 0, WAIST - 1.5 + 0.8 * math.cos(2 * turn))):
            legs((0, *strides), "rag", "flesh", "void")
            _husk_body(18 + 4 * math.sin(turn), 40 + 12 * math.sin(turn), 50 - 10 * math.sin(turn))
    elif number == 6:
        with group(shift=(-1, 0, WAIST - 2.4)):
            legs((0, (30, -16), (-20, -44)), "rag", "flesh", "void")
            _husk_body(-10, 165, 20)
    elif number == 7:
        with group(shift=(0, 0, WAIST - 4)):
            legs((0, (56, 4), (-34, -52)), "rag", "flesh", "void")
            _husk_body(38, 62, -20)
    else:
        with group(shift=(-2, 0, 18), turn=(0, -44, 0)):
            legs((0, (52, 10), (10, -30)), "rag", "flesh", "void")
            _husk_body(-8, 120, 100)


def leaper(number):
    """A hand with a tail: four pictures of a run, one that crouches and one that leaps."""
    turn = number / 4 * math.tau
    high = (6.5, 6.5, 6.5, 6.5, 4.2, 6)[number]
    with group(shift=(0, 0, high), turn=(0, -26 if number == 5 else 0, 0)):
        ball("raw", (6.4, 5.0, 3.4), (0, 0, 0))
        ball("hide", (5.0, 4.0, 2.6), (-2.0, 0, 1.6))
        ball("eye", 1.1, (5.0, -2.2, 1.0))
        for i, x in enumerate((4.5, 1.2, -2.4, -5)):
            for side in (-1, 1):
                swing = 26 * math.sin(turn + i * 1.7 + (side > 0) * math.pi) if number < 4 else (-10 if number == 4 else -60)
                knee = (x + 2 * math.sin(math.radians(swing)), side * 6.0, 3.2)
                foot = (x + 6 * math.sin(math.radians(swing)) + (2 if i < 2 else -2), side * 8.4, -high + 0.5 if number < 5 else -4)
                limb("flesh", (x, side * 3, 0), knee, 1.4, 1.1)
                rod("bone", knee, foot, 1.1, 0.4)
        tail = [(-6, 0, 1), (-9, 0, 2 + 2 * math.sin(turn)), (-11, 0, 5 + 2 * math.cos(turn))]
        for a, b, thick in zip(tail, tail[1:], (1.8, 1.2)):
            limb("raw", a, b, thick, thick * 0.6)
        rod("tooth", (5.4, 0, -1), (7.4, 0, -3), 0.9, 0.1)


def egg(number):
    """Closed, about to open, and open."""
    ball("hide", (9.0, 8.0, 3.0), (0, 0, 1.6), 0.10, 2)
    ball("flesh", (7.4, 7.0, 9.6 if number < 2 else 7.6), (0, 0, 9.6 if number < 2 else 7.4))
    for i in range(5):
        angle = math.radians(i * 40 + 190)
        x, y = math.cos(angle), math.sin(angle)
        limb("hide", (8 * x, 7 * y, 1), (7.4 * x, 6.6 * y, 10), 1.1, 0.6)
    if number == 0:
        ball("slime", (2.6, 2.6, 1.6), (0, -1, 18.4))
    elif number == 1:
        ball("slime", (4.6, 4.0, 2.6), (0, -2, 17.4))
        ball("eye", 1.4, (0.6, -5.6, 17.6))
    else:
        ball("void", (5.4, 5.0, 2.0), (0, -1.4, 14))
        for i in range(5):
            angle = math.radians(i * 72 + 18)
            x, y = math.cos(angle), math.sin(angle)
            limb("raw", (5 * x, 5 * y, 13), (9.6 * x, 8 * y, 18 + 1.5 * (i % 2)), 2.2, 0.9)


def polyp(number):
    """A mouth on a stalk that spits globs up: at rest, swollen, and spitting."""
    swell = (1.0, 1.16, 0.94)[number]
    ball("hide", (13, 9, 3.6), (0, 0, 2), 0.12, 5)
    limb("flesh", (0, 0, 2), (0, 0, 14), 7.0 * swell, 6.0 * swell)
    for i in range(6):
        angle = math.radians(i * 60 + 10)
        x, y = math.cos(angle), math.sin(angle)
        limb("raw", (9 * x, 6 * y, 2), (6.4 * swell * x, 6 * y, 12), 1.8, 1.0)
        open_ = (0.7, 0.35, 1.35)[number]
        rod("bone", (5 * x, 4.4 * y, 17), (7.4 * open_ * x, 6 * open_ * y, 24 if number < 2 else 22), 1.6, 0.2)
    ball("raw", (7.2 * swell, 6.6 * swell, 5.2), (0, 0, 16))
    ball("void", (4.0, 3.6, 1.6), (0, -1.0, 20))
    ball("slime", 1.8, (-5, -5.4, 9))
    ball("slime", 1.3, (4.6, -6, 6))


def wurm(number):
    """The head of a long worm from flat to upright, a piece of its body, and its end."""
    if number == 5:
        ball("hide", (11.5, 10.5, 11), (0, 0, 0), 0.06, 2)
        ball("flesh", (9.4, 9, 8), (0, -2.4, -2), 0.05, 3)
        for angle in (40, 90, 140):
            x, z = math.cos(math.radians(angle)), math.sin(math.radians(angle))
            rod("bone", (8 * x, -2, 8 * z), (14.5 * x, -3, 14.5 * z), 2.2, 0.2)
        ball("slime", 1.8, (-4, -10, 1))
        return
    if number == 6:
        ball("hide", (7.4, 7, 7), (0, 0, 0), 0.06, 2)
        for side in (-1, 1):
            rod("bone", (0, 0, side * 5), (0, -2, side * 11), 1.8, 0.2)
        return
    with group(turn=(0, -number * 22.5, 0)):
        ball("hide", (11, 10.5, 10.5), (-2, 0, 0), 0.05, 4)
        ball("flesh", (8, 9, 7.6), (4, -1, 0), 0.06, 5)
        ball("void", (3.6, 6, 6), (9.4, -2.4, 0))
        for i in range(8):
            angle = i * math.tau / 8
            y, z = math.cos(angle), math.sin(angle)
            rod("tooth", (9, 7 * y - 1.4, 8 * z), (14.4, 3.4 * y - 1.4, 3.8 * z), 1.8, 0.1)
        for z in (-1, 1):
            ball("eye", 1.7, (0.5, -9.6, 5.4 * z))
            rod("bone", (-5, 0, 7 * z), (-13, 0, 13 * z), 2.4, 0.2)


def skull(number):
    """The head at the end of a spine, which hangs from the ceiling: shut, and about to spit."""
    drop = number * 6
    ball("bone", (14, 13, 11), (-2, 0, 6), 0.05, 2)
    ball("hide", (11, 9, 7), (-8, 2, 9), 0.1, 3)
    for side, y in ((1, -9), (-1, -5)):
        ball("void", (4.6, 3, 4.2), (4 + side * 3 - 3, y - 1.4, 5))
        ball("slime" if side < 0 else "eye", (2.0, 1.6, 2.0), (4 + side * 3 - 3, y - 3.4, 4.6))
    ball("bone", (9, 9, 5), (9, -2, 0), 0.05, 4)
    ball("void", (8, 7, 3 + drop * 0.6), (8, -3, -4 - drop * 0.5))
    for i in range(5):
        rod("tooth", (2.5 + i * 3.2, -9 + i * 0.8, -2), (3 + i * 3.2, -10 + i * 0.8, -7.4), 1.5, 0.1)
        rod("tooth", (1 + i * 3, -8 + i * 0.7, -10 - drop), (1.4 + i * 3, -9 + i * 0.7, -5.4 - drop), 1.3, 0.1)
    ball("bone", (9, 7, 3), (5, -2, -11.4 - drop), 0.05, 5)
    if number:
        ball("slime", (4, 4, 4), (8, -6, -8))
    for i in range(3):
        rod("bone", (-8 - i * 2, -2, 12 - i * 3), (-19 - i, -3, 19 - i * 7), 2.6, 0.2)
    for i in range(4):
        limb("raw", (-6 + i * 3, -8, -1), (-8 + i * 4, -7, -13 - i % 2 * 5), 1.2, 0.5)


def hand(number):
    """A hand of the last one, larger than a soldier: open, and a fist."""
    limb("hide", (0, 4, 24), (0, 0, 7), 7.0, 8.4)
    ball("hide", (13, 9, 10), (0, 0, 3), 0.08, 2)
    ball("flesh", (9, 5, 7), (0, -6, 1), 0.08, 5)
    ball("slime", 2.4, (0, -11, 3))
    for i, x in enumerate((-12, -4.5, 4.5, 12)):
        if number == 0:
            joint = (x * 1.45, -4, -7 + abs(x) * 0.2)
            limb("hide", (x * 0.8, -2, 0), joint, 4.4, 3.4)
            rod("bone", joint, (x * 1.6, -7, -21 + abs(x) * 0.4), 3.4, 0.2)
        else:
            joint = (x * 0.95, -10, -5)
            limb("hide", (x * 0.8, -4, 3), joint, 4.8, 4.0)
            rod("bone", joint, (x * 0.7, -10, -13), 3.2, 1.0)
