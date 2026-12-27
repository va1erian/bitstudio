"""The Harbourmaster as one fights her, for Blender's Python: see `beasts.py`."""

import math

from rig import ball, block, frustum, group, limb, rod


def harbourmaster_armed():
    """She holds a boathook across, and wears all four hats of her offices."""
    for side in (-1, 1):
        limb("white", (side * 5, 0, 13), (side * 6.6, 1.5, 5), 3.8)
        ball("leather", (4.6, 6.4, 3.4), (side * 6.8, 3, 2.8))
    frustum("blue", 15, 9.0, 18, (0, -1, 6), flat=0.76)
    for side, lean in ((-12, -8), (10, 8)):
        rod("blue", (side * 0.7, -4, 12), (side + lean, -10, 4), 6.0, 0.8)
    block("white", (6.4, 2.4, 15), (0, 8.4, 20), (-16, 0, 0))
    for up in range(4):
        for side in (-1, 1):
            ball("gold", (1.3, 1.0, 1.3), (side * 5.0, 10.6 - up * 0.9, 9 + up * 4.4))
    ball("blue", (11.6, 8.4, 7.6), (0, 0, 27))
    frustum("gold", 11.4, 11.2, 2.2, (0, -0.4, 14.4), flat=0.76)
    for side in (-1, 1):
        ball("gold", (5.6, 5.2, 2.8), (side * 11.4, 0, 31))
        for front in (-3, 0, 3):
            limb("gold", (side * 14.4, front, 30), (side * 15.6, front, 26.4), 0.9)
    limb("blue", (11, 1, 29), (15, 9, 20), 4.0)
    limb("blue", (-11, 1, 29), (-15, 9, 27), 4.0)
    for hand in ((15.6, 10.6, 19), (-15.4, 10.6, 27.4)):
        ball("white", (3.5, 3.5, 3.5), hand)
    boathook()
    with group((0, 3, 0)):
        her_head()


def boathook():
    """A pole with a point and a hook, longer than she is."""
    rod("wood", (25, 12, 11), (-22, 12, 32), 1.4)
    rod("steel", (-21, 12, 31.4), (-29, 12, 35.2), 1.9, 0.2)
    for i in range(6):
        a, b = math.radians(200 + i * 28), math.radians(228 + i * 28)
        limb("steel", (-20.6 + 4.6 * math.cos(a), 12, 37.4 + 4.6 * math.sin(a)), (-20.6 + 4.6 * math.cos(b), 12, 37.4 + 4.6 * math.sin(b)), 0.9)
    ball("gold", (2.0, 2.0, 2.0), (25.4, 12, 10.8))


def her_head():
    """Grey hair, an eyebrow that has seen many excuses, and four hats."""
    ball("skin", (8.4, 7.8, 8.0), (0, 1, 37))
    for side in (-1, 1):
        ball("eye", (1.4, 1.0, 1.9), (side * 3.4, 8.2, 38))
        ball("glint", (0.7, 0.5, 0.8), (side * 3.4 - 0.5, 8.8, 38.8))
        ball("steel", (2.8, 4.6, 5.2), (side * 7.6, -0.6, 35.4))
        limb("hair", (side * 1.8, 8.6, 41.0), (side * 5.0, 7.8, 41.8 + (side > 0)), 0.7)
    ball("skin", (1.6, 1.9, 1.5), (0, 9.2, 36))
    ball("red", (1.9, 0.8, 0.8), (0, 8.2, 32.6))
    ball("steel", (8.2, 7.4, 5.0), (0, -1.2, 41))
    for i, (look, band, wide) in enumerate((("blue", "gold", 13.4), ("red", "white", 11.2), ("green", "gold", 9.2), ("iron", "white", 7.4))):
        lean, up = (0.8, -1.2, 1.0, -0.6)[i], 42.4 + i * 5.0
        frustum(look, wide, wide - 0.8, 1.6, (lean, 0, up))
        frustum(band, wide * 0.68, wide * 0.66, 1.4, (lean, 0, up + 1.6))
        frustum(look, wide * 0.66, wide * 0.62, 2.4, (lean, 0, up + 3.0))
    ball("glare", (1.7, 1.1, 1.7), (0.8, 9.2, 45))


BODIES = {make.__name__: make for make in (harbourmaster_armed,)}
