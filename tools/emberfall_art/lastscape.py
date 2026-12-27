"""The scene of the last encounter, at the top of the tower, for Blender's Python: see
`stagecraft.py`. She has risen on one arm, and fills half of the picture. The roof is gone
behind her: what is black above the horizon is a hole, in which the game shows its sky."""

import numpy as np

from icework import ash, curve, ice, loft
from solids import cone, lump, material
from space import HORIZON
from stagecraft import WIDTH, Stamp, ground, paint, rolling, sky

# The row on which she lies, and the middle of her head.
BED, HEAD = 116, (0, 14, 50)


def open_sky(x, row):
    return np.broadcast_to(paint("ink"), (*x.shape, 3))


def floor_of_ice(x, row):
    """Slabs under ice. They are grey with ash where she lies."""
    down = np.clip(row - HORIZON, 0, None)
    line = (-6 + np.sqrt(36 + 9.2 * down)) / 4.6 * 1.55
    odd = ((np.floor(x / 32) + np.floor(line)) % 2)[..., None]
    joint = (line % 1 > 0.90) | (x / 32 % 1 > 0.96)
    slab = paint("z1") * 0.85 * odd + paint("z1") * 0.62 * (1 - odd)
    slab = np.where(joint[..., None], paint("z0") * 0.8, slab)
    settled = np.clip(1.5 - np.abs(row - BED) / 22 + rolling(x, row, 5, 1, 5) * 0.7, 0, 0.85)[..., None]
    return rolling(x, row, 9, 2, 8) * 0.8, slab * (1 - settled) + paint("f1") * settled


def needles():
    """What is left of the wall."""
    for x, r, high, tone in ((-13, 7, 52, 1), (0, 9, 66, 2), (12, 7, 44, 1), (22, 5, 26, 2)):
        for face in cone(ice(tone), r, 0.6, high, (x, 0, 0), (0, 0, 14), sides=6).data.polygons:
            face.use_smooth = False


def gown():
    """Shoulder, waist, hip and knees, under ash that has settled."""
    loft(ash(1), curve([(-8, 30, 30, 8, 8), (4, 32, 27, 20, 30), (24, 34, 22, 23, 32), (50, 36, 15, 19, 23), (78, 36, 18, 24, 30),
                        (106, 33, 13, 21, 24), (132, 32, 9, 16, 15), (152, 33, 5, 10, 8), (160, 33, 4, 2, 2)]), 0.022)


def hair():
    for i in range(7):
        loft(ash(0), curve([(-10 + i * 4, 32 + i, 66, 5, 5), (14 + i * 5, 46, 58 - i, 7, 7), (44 + i * 5, 54, 40 - i, 7, 6),
                            (76 + i * 6, 57, 32 - i, 6, 5), (110 + i * 5, 58, 18, 1, 1)]), sides=16)
    loft(ash(0), curve([(-31, 20, 38, 4, 6), (-28, 24, 56, 13, 14), (-14, 25, 72, 18, 12), (6, 24, 73, 18, 11), (22, 24, 60, 14, 14),
                        (27, 24, 42, 9, 12), (30, 24, 28, 3, 5)]), 0.03, 24)


def arms():
    """She leans on one, and somebody holds a finger of the other."""
    loft(ash(1), curve([(-10, 26, 22, 9, 9), (-26, 18, 12, 9, 9), (-33, 14, 14, 8, 8), (-27, 9, 28, 6.4, 6.4), (-20, 6, 34, 5, 5), (-17, 6, 37, 1, 1)]), sides=24)
    loft(ash(2), curve([(12, 14, 30, 10, 11), (6, -2, 16, 9, 9), (-14, -10, 8, 7, 7), (-36, -13, 6, 6, 5), (-46, -13, 6, 7.4, 4.4), (-52, -13, 6, 5, 3)]), sides=24)
    for y, long, high in ((-19.4, 9, 1.4), (-15.4, 13, 2.4), (-11.4, 12, 2.2), (-7.6, 8, 1.2)):
        finger = [(-48, y, 6, 2.2, 2.2), (-50 - long * 0.5, y, 6 + high, 2.2, 2.2), (-51 - long, y, 5, 1.8, 1.7), (-52 - long, y, 4.6, 0.5, 0.5)]
        loft(ash(2), curve(finger), sides=14)


def face():
    """Her eyes are half open. There is not much light in them, and nobody she knows."""
    x, y, z = HEAD
    lump(ash(2), (23, 20, 22), HEAD, detail=5)
    lump(ash(2), (17, 15, 13), (x, y - 2, z - 11), detail=5)
    dark, gleam = material("under the lids", tuple(paint("ink"))), material("gleam", tuple(paint("z4")), 0.4)
    for side in (-9.4, 9.4):
        for i in range(11):
            part = (i - 5) / 5
            # The outer ends hang, as with somebody who is tired.
            row, hang = y - 19.0 + abs(part) * 1.6, -part * np.sign(side) * 1.3
            lump(dark, (1.4, 1.0, 2.1 - part ** 2 * 1.2), (x + side + part * 5.2, row, z - 1 + hang), detail=2)
            lump(ash(0), (1.4, 1.4, 0.9), (x + side + part * 6.2, row - 0.3, z + 2.2 - part ** 2 * 1.6 + hang), detail=2)
        lump(gleam, (1.5, 1.0, 1.5), (x + side - 0.4, y - 20.0, z - 1.0), detail=2)
    lump(ash(2), (2.0, 2.4, 3.4), (x, y - 19.6, z - 7.4), detail=3)
    lump(ash(0), (4.0, 1.0, 0.9), (x, y - 17.6, z - 15), detail=2)


def her_side():
    """She has risen, and is cold."""
    sky(open_sky)
    ground(floor_of_ice)
    wall = Stamp(needles)
    for column, row, size in ((2, 80, 0.9), (44, 76, 0.62), (212, 76, 0.55), (238, 78, 0.8)):
        wall.put(column, row, size, shadow=False)
    for part in (gown, hair, arms, face):
        Stamp(part).put(128, BED, 1.0)


SCENES = {"her_side": her_side}
