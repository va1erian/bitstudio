"""Whom one fights in the mine of Oster, and what is a sprite there, for Blender's Python:
see `beasts.py`."""

import math

from rig import ball, block, frustum, group, limb, look, place, rod, scaled
from solids import cone


def drum(name, radius, deep, at, sides=36):
    """A cylinder that lies, `deep` from its round side at the front."""
    side, front, up = at
    return cone(look(name), radius, radius, deep, place((side, front - deep, up)), (90, 0, 0), sides=sides)


def icicle(at, long, thick=1.8):
    side, front, up = at
    rod("gem", at, (side, front, up - long), thick, 0.2)


def rimer():
    """A Rimer: a pick that nobody holds. Frost has grown where the hands were."""
    with group((0, 0, 6), (0, 0, 24), (0, -20, 0)):
        rod("wood", (0, 0, 2), (0, 0, 44), 2.3, 2.7)
        for up in (5, 9):
            frustum("iron", 3.2, 3.2, 1.6, (0, 0, up))
        # The head: a long bow of steel.
        frustum("iron", 5.0, 5.0, 8.4, (0, 0, 40))
        points = [(math.sin(a) * 25, 0, 26 + math.cos(a) * 21) for a in (-1.30, -0.98, -0.66, -0.34, 0, 0.34, 0.66, 0.98, 1.30)]
        for n, (a, b) in enumerate(zip(points, points[1:])):
            thick = (0.7, 1.8, 2.7, 3.5, 3.5, 2.7, 1.8, 0.7)
            after = (1.8, 2.7, 3.5, 3.7, 2.7, 1.8, 0.7, 0.3)
            rod("steel", a, b, max(thick[n], 0.7), after[n])
        # What holds it: two fists of ice, and a cold light between them.
        for side, up in ((-1.0, 17), (1.0, 28)):
            ball("gem", (5.6, 5.0, 4.6), (side, 1.5, up))
            for lean in (-7, -2.4, 2.4, 7):
                rod("gem", (side, 1.5, up), (side + lean, 6.4, up + 3.6 - abs(lean) * 0.3), 1.6, 0.2)
        for side in (-3.6, 3.6):
            ball("rune", (1.9, 1.2, 2.5), (side, 5.6, 46.4))
            ball("eye", (0.8, 0.8, 1.4), (side + 0.5, 6.8, 46.2))
        for side, long in ((-19, 6), (-12, 9), (11, 8), (18, 5)):
            icicle((side, 1, 43 - abs(side) * 0.42), long)
    for side, high in ((-9, 9), (-3, 14), (5, 11), (11, 7)):
        rod("gem", (side, 0, 0), (side * 1.4, 0, high), 2.8, 0.2)


def cold_engine_awake():
    """The Cold Engine as one stands before it: a window like an eye, and pipes like arms."""
    block("iron", (74, 30, 9), (0, 0, 5), bevel=1.2)
    for side in (-32, -16, 0, 16, 32):
        ball("steel", (1.6, 1.0, 1.6), (side, 15.4, 6))
    drum("iron", 33, 30, (0, 14, 45))
    drum("steel", 34.4, 4, (0, 15, 45))
    drum("brass", 26, 3, (0, 18, 45))
    drum("crystal", 21.5, 2, (0, 19.6, 45))
    drum("gem", 16, 1.6, (0, 20.8, 45))
    drum("rune", 9.6, 1.4, (0, 22, 45))
    drum("eye", 4.4, 1.4, (1.8, 23.2, 44.4))
    ball("glint", (2.1, 1.0, 2.1), (-3.4, 23.6, 50))
    for step in range(12):
        angle = math.tau * step / 12
        ball("steel", (1.8, 1.4, 1.8), (30.2 * math.cos(angle), 18.6, 45 + 30.2 * math.sin(angle)))
    # A lid of iron over the eye.
    for side in (-1, 1):
        limb("iron", (0, 21.4, 67), (side * 19, 21.4, 60), 3.0)
    for side in (-1, 1):
        limb("steel", (side * 30, 2, 58), (side * 41, 4, 62), 5.0)
        limb("steel", (side * 41, 4, 62), (side * 43, 12, 34), 5.0)
        frustum("brass", 7.0, 7.0, 4.0, (side * 43, 12, 30))
        for lean in (-5, 0, 5):
            icicle((side * 43 + lean, 14, 30), 16 - abs(lean), 2.6)
        frustum("iron", 6.0, 6.0, 16, (side * 18, -4, 74))
        frustum("steel", 7.4, 7.4, 3, (side * 18, -4, 88))
    # The valve that turns it down, and that nobody has turned.
    for turn in range(6):
        angle = math.tau * turn / 6
        limb("red", (7 * math.cos(angle) - 24, 20, 14 + 7 * math.sin(angle)),
             (7 * math.cos(angle + math.tau / 6) - 24, 20, 14 + 7 * math.sin(angle + math.tau / 6)), 1.4)
    limb("red", (-31, 20, 14), (-17, 20, 14), 1.1)
    block("white", (9, 1.4, 11), (23, 17, 14), bevel=0.3)
    for up in (11, 14, 17):
        block("iron", (6, 1.0, 1.0), (23, 18, up), bevel=0)
    scaled((0.9,) * 3)


def ice_door():
    """A door of the mine that has frozen shut."""
    for side in (-1, 1):
        block("rock", (4.0, 4, 24), (side * 12, 0, 12))
    block("rock", (28, 5, 4.0), (0, 0, 25))
    for i in range(6):
        block("rock", (3.6, 2, 22), (-9 + i * 3.6, 0, 11.4))
    for x, high, thick, lean in ((-9, 17, 4.4, -2), (-3, 24, 5.0, 1), (4, 20, 5.0, -1), (9, 14, 4.2, 2)):
        rod("gem", (x, 3, 0), (x + lean, 4, high), thick, 0.4)
    for x, long in ((-7, 8), (0, 6), (6, 10)):
        icicle((x, 4, 25), long)


def valve():
    """A wheel on a pipe, which somebody has painted red so that nobody touches it."""
    for side in (-9, 9):
        block("iron", (3, 3, 8), (side, 0, 4), bevel=0.3)
    limb("steel", (-13, 0, 9), (13, 0, 9), 3.0)
    limb("steel", (0, 0, 9), (0, 2, 16), 2.4)
    for turn in range(8):
        a, b = math.tau * turn / 8, math.tau * (turn + 1) / 8
        limb("red", (8 * math.cos(a), 5, 17 + 8 * math.sin(a)), (8 * math.cos(b), 5, 17 + 8 * math.sin(b)), 1.5)
    limb("red", (-7, 5, 17), (7, 5, 17), 1.1)
    limb("red", (0, 5, 10), (0, 5, 24), 1.1)
    ball("steel", (2.0, 1.4, 2.0), (0, 6.2, 17))


def strongbox(is_open):
    """The iron box in which a miner keeps what is his, with a red lid."""
    block("iron", (20, 13, 10), (0, 0, 6), bevel=0.8)
    for x in (-8, 8):
        block("steel", (2.6, 14, 11), (x, 0, 6), bevel=0.4)
    if is_open:
        block("leather", (17, 11, 1), (0, 0, 11.4))
        block("red", (21, 2.4, 11), (0, -7, 17), bevel=0.8)
    else:
        block("red", (21, 14, 4.4), (0, 0, 13), bevel=1.0)
        block("gold", (4, 1.6, 5), (0, 7.4, 10), bevel=0.4)


def box_shut():
    strongbox(False)


def box_open():
    strongbox(True)


def cart_with_boots():
    """A cart of the mine on two blocks, and what one sees of the man below it."""
    for x in (-9, 9):
        block("leather", (4, 8, 5), (x, 0, 2.5), bevel=0.4)
        ball("steel", (3.4, 1.6, 3.4), (x * 0.8, 6, 7))
    block("leather", (25, 13, 11), (0, 0, 14), bevel=0.8)
    for z in (9.4, 19):
        block("steel", (27, 14, 2.2), (0, 0, z), bevel=0.4)
    for x in (-3, 3):
        limb("blue", (x, 2, 2.4), (x, 7, 2.4), 2.0)
        block("iron", (3.8, 3, 6), (x, 9, 3), bevel=0.8)


BODIES = {make.__name__: make for make in (rimer, cold_engine_awake)}
PROPS = {"ice_door": ice_door, "valve": valve, "box_shut": box_shut, "box_open": box_open, "bolts_cart": cart_with_boots}
