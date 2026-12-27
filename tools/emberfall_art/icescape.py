"""The scenes behind a fight in the dark streets of Hearthrow, and in the gallery where the
flames of the cities are kept: see `stagecraft.py`."""

import numpy as np

from frost import DARK, SNOW, recolored, snow
from icework import COLD_CITY, flame_stand, ice, still_child, still_man, still_old, still_woman
from solids import cone, lump
from space import HORIZON
from stagecraft import WIDTH, Stamp, ground, paint, ramp, rolling, sky
from yard import house

# Where the light of the blade ends on the ground, and the middle of it.
LIT = (128, 128)
# How far apart the planks of the gallery are at the horizon, and how much more in each row.
FIRST, LONGER = 3.0, 1.9


# ---- Hearthrow ----

def under_the_ice(x, row):
    """No sky, but a roof of ice, through which nothing shines."""
    color = ramp((np.clip(row, 0, HORIZON) / HORIZON) ** 1.6, "ink ink y1 y1 z0")
    crack = np.abs(np.sin(x * 2 * np.pi / WIDTH * 5 + np.sin(row * 0.21) * 1.4)) < 0.05
    return np.where((crack & (row < 50))[..., None], paint("z0") * 0.9, color)


def paving(x, row):
    """Slabs and snow, light where the party stands and dark all around."""
    down = np.clip(row - HORIZON, 0, None)
    line = (-6 + np.sqrt(36 + 9.2 * down)) / 4.6 * 1.55
    odd = (np.floor(x / 32) + np.floor(line)) % 2
    drift = np.clip(rolling(x, row, 7, 1, 5) * 2 - 0.35, 0, 1)[..., None]
    far = np.hypot((x - LIT[0]) / 122, (row - LIT[1]) / 66)
    light = np.clip(1.35 - far * 0.95, 0.10, 1)[..., None]
    slab = paint("z1") * 0.9 * odd[..., None] + paint("z0") * 1.3 * (1 - odd)[..., None]
    joint = (line % 1 > 0.90) | (x / 32 % 1 > 0.96)
    slab = np.where(joint[..., None], paint("y1"), slab)
    return drift[..., 0] * 1.2, (slab * (1 - drift) + np.array(SNOW) * 0.62 * drift) * light


def still_street():
    """A street of Hearthrow, and those who stand in it."""
    sky(under_the_ice)
    home = Stamp(recolored(house, **{**COLD_CITY, "bloom": DARK, "leaves": DARK}))
    for column, size in ((20, 0.50), (74, 0.42), (150, 0.46), (208, 0.54)):
        home.put(column, HORIZON + 3, size, shadow=False)
    ground(paving)
    shapes = [Stamp(make) for make in (still_man, still_woman, still_child, still_old)]
    for column, row, which in ((8, 88, 0), (46, 78, 3), (58, 79, 2), (112, 76, 1), (176, 80, 0), (188, 82, 1), (240, 92, 3), (228, 77, 2)):
        shapes[which].put(column, row, 0.62 + (row - 76) * 0.018)


# ---- The gallery ----

def warm_wall(x, row):
    """A wall of ice, in which the light of the lanterns stands."""
    color = ramp(np.clip(row / HORIZON, 0, 1), "ink z1 z1 z3")
    facet = 0.72 + 0.28 * np.sin(x * 2 * np.pi / 32 + 0.6 * np.sin(x * 2 * np.pi / 64))
    near = np.clip(1 - np.hypot((x - 18 + 18) % 36 - 18, (row - 44) * 0.8) / 26, 0, 1)[..., None]
    return color * facet[..., None] * (1 - near) + paint("x4") * near


def planks(x, row):
    """Boards that lead away, with the light of seven lanterns on them."""
    down = np.clip(row - HORIZON, 0, None)
    line = (-FIRST + np.sqrt(FIRST ** 2 + 2 * LONGER * down)) / LONGER * 1.55
    which = np.floor(line)
    tone = 0.78 + 0.26 * (which * 5 % 4) / 3
    color = paint("p1") * tone[..., None]
    light = np.clip(1.25 - down / 120, 0.5, 1.2)[..., None]
    end = (x + which * 40) % 128 < 1.4
    joint = (line % 1 > 0.86) | end
    return np.where(joint, -0.4, 0.0), np.where(joint[..., None], paint("t0") * 0.7, color * light)


def drape():
    """A needle of ice between two lanterns."""
    for x, r, high in ((0, 6, 58), (-6, 3.6, 34), (6, 3.4, 40)):
        cone(ice(3), r, 0.4, high, (x, 0, 0), sides=6)
    lump(snow(), (9, 4, 2.4), (0, -1, 0.6), 0.05, 2)


def lantern_hall():
    """The gallery, with the flames of the cities along its wall."""
    sky(warm_wall)
    ground(planks)
    needle, lantern = Stamp(drape), Stamp(flame_stand)
    for i in range(4):
        needle.put(i * 64 + 32, HORIZON + 2, 0.95, shadow=False)
        lantern.put(i * 64, HORIZON + 8, 1.05)


SCENES = {make.__name__: make for make in (still_street, lantern_hall)}
