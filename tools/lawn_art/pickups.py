"""What lies on the road to be taken, and what cars do with it, for Blender's Python: parcels, and a
tennis ball, a puddle, a spring and the key of a clockwork."""

import math

from kit import Model, look
from props import RED, WHITE, YELLOW

DARK = (0.02, 0.015, 0.03)
FELT, WATER, STEEL, BRASS = (0.55, 0.80, 0.04), (0.04, 0.26, 0.62), (0.50, 0.54, 0.62), (0.95, 0.55, 0.06)


def parcel():
    """Brown paper with a red ribbon. It hovers, so its middle is where it is."""
    model = Model(64)
    model.box(look("paper", (0.62, 0.36, 0.14), 0.9, 0.3, 3), (1.3, 1.3, 1.1), (0, 0, 0), bevel=0.05)
    ribbon = look("ribbon", RED, 0.4)
    model.box(ribbon, (0.3, 1.34, 1.14), (0, 0, 0), bevel=0.02, only="fine")
    model.box(ribbon, (1.34, 0.3, 1.14), (0, 0, 0), bevel=0.02, only="fine")
    for side in (-1, 1):
        model.box(ribbon, (0.62, 0.26, 0.26), (side * 0.32, 0, 0.7), (0, side * -28, 0), 0.05)
    return model


def tennis():
    """The ball that rolls ahead, with its middle where it is."""
    # Without light that goes on over its edges, which takes a console more room for each face.
    model = Model(64)
    model.lump(look("felt", FELT, 0.95, 0.25, 6, dark=0.7), (0.8, 0.8, 0.8), (0, 0, 0))
    for i in range(48):
        # The seam of a tennis ball.
        turn = i * math.tau / 48
        x, y, z = (0.75 * math.cos(turn) + 0.25 * math.cos(3 * turn), 0.75 * math.sin(turn) - 0.25 * math.sin(3 * turn),
                   0.87 * math.sin(2 * turn))
        far = 0.8 / math.sqrt(x * x + y * y + z * z)
        model.lump(look("seam", WHITE), (0.09, 0.09, 0.09), (x * far, y * far, z * far), detail=2, only="fine")
    return model


def puddle():
    """Spilt water on the ground, with the sky in it."""
    model = Model(64, sheet=True, clear=True)
    for x, y, wide, long in ((0, 0, 1.45, 1.2), (0.8, 0.6, 0.8, 0.7), (-0.9, -0.5, 0.75, 0.7), (-0.7, 0.8, 0.6, 0.5), (0.9, -0.8, 0.5, 0.5)):
        model.lump(look("rim", (0.02, 0.12, 0.34), 0.3), (wide + 0.12, long + 0.12, 0.04), (x, y, 0.04), only="fine")
        model.lump(look("water", WATER, 0.2), (wide, long, 0.06), (x, y, 0.06), only="fine")
    for x, y, wide, long in ((-0.45, 0.35, 0.5, 0.13), (0.55, 0.65, 0.28, 0.09), (0.3, -0.35, 0.35, 0.08)):
        model.lump(look("shine", (0.75, 0.90, 1.0), 0.3), (wide, long, 0.05), (x, y, 0.12), only="fine")
    model.lying(4, 4)
    model.deep = 0.5
    return model


def key():
    """The key at the back of a wound car. It turns around its shaft, which points away from here."""
    model = Model(32)
    brass = look("brass", BRASS, 0.3)
    # Three sides are enough for so thin a shaft.
    model.rod(brass, 0.09, 0.09, 0.6, (0, 0, 0), (-90, 0, 0), sides=3)
    for side in (-1, 1):
        model.box(brass, (0.46, 0.12, 0.46), (side * 0.29, -0.04, 0), bevel=0.05)
        model.lump(look("hole", DARK), (0.11, 0.2, 0.11), (side * 0.30, -0.04, 0), only="fine")
    return model


def _disc(model, name, color, radii, at, back=0.0):
    """A round flat piece of a sign with a dark edge."""
    model.lump(look("edge", DARK), (radii[0] + 0.18, 0.1, radii[1] + 0.18), (at[0], back + 0.6, at[1]), only="fine")
    model.lump(look(name, color, 0.5), (radii[0], 0.1, radii[1]), (at[0], back, at[1]), only="fine")


def _bar(model, name, color, size, at, turn=0.0):
    for of, more, back in ((look("edge", DARK), 0.32, 0.6), (look(name, color, 0.5), 0.0, 0.0)):
        model.box(of, (size[0] + more, 0.1, size[1] + more), (at[0], back, at[1]), (0, turn, 0), 0, only="fine")


def items():
    """What one holds, in pictures of 32 by 32 pixels: the ball, the puddle, the spring and the key."""
    model = Model(32, wide=128, sheet=True, clear=True)
    model.upright(16, 0, 4)
    model.deep, model.gain = 2.0, 1.35
    _disc(model, "felt", FELT, (1.4, 1.4), (-6, 2))
    for i in range(15):
        for side in (-1, 1):
            up = (i - 7) * 0.17
            model.lump(look("seam", WHITE), (0.13, 0.1, 0.13), (-6 + side * (0.62 + up * up * 0.28), -0.1, 2 + up), detail=2, only="fine")
    # Drops above a puddle.
    _disc(model, "water", WATER, (1.6, 0.55), (-2, 0.9))
    model.lump(look("shine", (0.75, 0.90, 1.0)), (0.6, 0.1, 0.12), (-2.4, -0.1, 1.05), only="fine")
    for x, z, size in ((-2.9, 2.2, 0.28), (-1.9, 2.9, 0.42), (-1.0, 2.1, 0.24)):
        _disc(model, "water", WATER, (size, size * 1.3), (x, z))
    for i in range(4):
        _bar(model, "steel", STEEL, (1.9, 0.26), (2, 0.85 + i * 0.62), 14 if i % 2 else -14)
    _bar(model, "red", RED, (2.3, 0.34), (2, 3.25))
    _bar(model, "red", RED, (2.3, 0.34), (2, 0.4))
    _bar(model, "brass", BRASS, (0.36, 1.7), (6, 1.2))
    for side in (-1, 1):
        _disc(model, "brass", BRASS, (0.72, 0.72), (6 + side * 0.78, 2.8))
    for side in (-1, 1):
        model.lump(look("hole", DARK), (0.28, 0.1, 0.28), (6 + side * 0.78, -0.2, 2.8), only="fine")
    _bar(model, "yellow", YELLOW, (0.7, 0.3), (6.3, 0.6))
    return model


MODELS = {"parcel": parcel, "tennis": tennis, "puddle": puddle, "key": key, "items": items}
# Those that are turned, so that no ground is below them.
ROUND = {"parcel", "tennis", "key"}
