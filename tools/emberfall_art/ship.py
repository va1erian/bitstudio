"""The deck of the king's boat, on which the party stands between two piers, for Blender's
Python: see `yard.py`. She sails to the right. The deck is at the height of the ground, and
its middle on the origin."""

import math

import numpy as np

from solids import box, cone, lump, material
from studio import lay_mesh
from wayside import cloth, rail
from yard import wood

STERN, BOW = -126, 150
# From where on she becomes narrower towards the bow.
SHOULDER = 52
HALF = 60


def beam(x):
    """How wide one half of her is at a place along her."""
    if x > SHOULDER:
        return HALF * max(0.0, 1 - ((x - SHOULDER) / (BOW - SHOULDER)) ** 2.2)
    return HALF - 7 * ((SHOULDER - x) / (SHOULDER - STERN)) ** 3


def strakes():
    return [material("strake0", (0.36, 0.16, 0.055), 0.6), material("strake1", (0.23, 0.095, 0.038), 0.6)]


def brass():
    return material("brass", (0.9, 0.6, 0.12), 0.3, 0.3)


def deck():
    """Planks from the stern to the bow, and the bulwark behind them."""
    tones = [material(f"plank{i}", color, 0.8) for i, color in enumerate(((0.55, 0.30, 0.115), (0.48, 0.25, 0.09)))]
    box(material("gap", (0.10, 0.042, 0.024), 0.9), (BOW - STERN - 40, HALF * 1.6, 1), (0, 0, -0.2), bevel=0)
    wide = 12.0
    for row in range(-5, 5):
        middle = (row + 0.5) * wide
        inside = [x for x in range(STERN, BOW) if beam(x) > abs(middle) - 5]
        first, last = min(inside), max(inside)
        # Planks end at different places in each row.
        at = first
        while at < last:
            end = min(last, at + (44 if at > first else 20 + (row * 17) % 26))
            box(tones[row % 2], (end - at - 0.7, wide - 0.9, 2), ((at + end) / 2, middle, 0.6), bevel=0.3)
            at = end
    board(1, 0, 15)
    # The stern is a straight wall.
    box(strakes()[1], (4, HALF * 1.86, 17), (STERN - 1, 0, 7), bevel=0.8)
    box(brass(), (5.4, HALF * 1.9, 2.4), (STERN - 1, 0, 17), bevel=0.4)


def board(side, low, high):
    """One of her two sides, of strakes that follow her beam, with a rail on top."""
    parts, look = 46, strakes()
    rows = max(2, round((high - low) / 6))
    each = (high - low) / rows
    for i in range(parts):
        x0, x1 = (STERN + (BOW - STERN) * k / parts for k in (i, i + 1))
        y0, y1 = beam(x0), beam(x1)
        turn = math.degrees(math.atan2((y1 - y0) * side, x1 - x0))
        long, middle = math.hypot(x1 - x0, y1 - y0) + 0.8, ((x0 + x1) / 2, side * (y0 + y1) / 2)
        # She rises towards the bow.
        rise = 9 * max(0.0, ((x0 - SHOULDER) / (BOW - SHOULDER))) ** 2
        for row in range(rows):
            box(look[row % 2], (long, 2.6, each + 0.3), (*middle, low + (row + 0.5) * each + rise), (0, 0, turn), bevel=0.4)
        box(brass() if side < 0 else rail(), (long, 4.6, 2.6), (*middle, high + 1 + rise), (0, 0, turn), bevel=0.5)


def bulwark():
    """The side that is nearest, down to the water."""
    board(-1, -15, 13)
    # Foam where she cuts the water.
    white = material("foam", (0.80, 0.90, 0.98), 0.6)
    for i in range(15):
        x = STERN + 8 + i * 19
        lump(white, (9 + i % 3 * 2, 3.0, 2.4), (x, -beam(x) - 3, -16 + (i % 2)), 0.08, i, 2)
    for i in range(4):
        lump(white, (7 - i, 4, 4 - i * 0.6), (BOW - 4 - i * 9, -3 - beam(BOW - 4 - i * 9), -9 - i), 0.1, i + 40, 2)


def sail():
    """The mast with its sail set: linen full of wind, with the flame of Emberfall."""
    cone(wood(), 4.0, 2.4, 172, (0, 0, 0), sides=16)
    for z in (4, 60, 158):
        cone(brass(), 4.6, 4.6, 2.4, (0, 0, z), sides=16)
    along, up = np.meshgrid(np.linspace(-1, 1, 65), np.linspace(0, 1, 65))
    left, right = -58 + up * 12, 34 - up * 6
    x = (left + right) / 2 + along * (right - left) / 2
    # Its foot hangs a little, and its belly comes towards us.
    z = 66 + up * 88 + along * -7 * up - 5 * (1 - along ** 2) * (1 - up)
    y = -6 - 17 * (1 - along ** 2) * np.sin(up * np.pi * 0.9 + 0.2)
    linen = np.array((0.90, 0.85, 0.72)) * (0.94 - 0.13 * (np.abs(np.sin(along * 7.5)) < 0.10))[..., None]
    a, b = along * 1.15 + 0.06, up * 2 - 0.88
    flame = np.hypot(a / (0.40 * np.clip(1.05 - b * 0.62, 0, 2)), (b + 0.12) / 0.62) < 1
    heart = np.hypot(a / 0.17, (b + 0.34) / 0.30) < 1
    paint = np.where(flame[..., None], (0.45, 0.035, 0.03), linen)
    lay_mesh(x, y, z, np.where(heart[..., None], (0.95, 0.42, 0.10), paint))
    cone(rail(), 2.0, 2.0, 84, (-47, -4, 161), (0, 95, 0), sides=10)
    cone(rail(), 1.9, 1.9, 96, (-60, -4, 63), (0, 90, 0), sides=10)


def bench():
    """One of her three benches, two cells wide."""
    for x in (-11, 11):
        box(wood(), (3, 9, 8), (x, 6, 4), bevel=0.4)
    for y in (3, 8.4):
        box(cloth(), (31, 4.6, 2.6), (0, y, 9), bevel=0.5)
    box(wood(), (33, 1.6, 3), (0, 0.4, 7.4), bevel=0.3)


def tiller():
    """The rudder's post and the bar with which it is turned."""
    box(wood(), (7, 7, 15), (-4, 5, 7.5), bevel=0.8)
    box(brass(), (8, 8, 2.4), (-4, 5, 14), bevel=0.4)
    cone(rail(), 2.4, 1.8, 26, (-4, 5, 17), (0, 82, 0), sides=12)
    lump(brass(), (2.6, 2.6, 2.6), (22, 5, 20.4), 0, 1, 2)


def bow_lamp():
    """The lamp at the bow, which one holds over a star."""
    iron = material("hoop", (0.22, 0.21, 0.27), 0.4, 0.4)
    cone(iron, 3.4, 2.0, 4, (0, 2, 0), sides=12)
    cone(iron, 1.4, 1.2, 38, (0, 2, 3), sides=12)
    box(material("glow", (1.0, 0.27, 0.06), 0.3), (8, 7, 10), (0, 2, 45), bevel=0.8)
    for x in (-4, 4):
        box(iron, (1.4, 7.4, 11), (x, 2, 45), bevel=0.2)
    cone(iron, 7.4, 1.4, 5, (0, 2, 50), sides=4)


THINGS = {make.__name__: make for make in (deck, bulwark, sail, bench, tiller, bow_lamp)}
