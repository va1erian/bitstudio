"""The models of the open land that several areas share, for Blender's Python: see `yard.py`."""

import math

import numpy as np

from solids import box, cone, lump, material
from studio import lay_mesh
from yard import stone, wood

EARTH, SNOW = np.array((0.33, 0.18, 0.095)), np.array((0.95, 0.93, 0.88))


def fir():
    """A fir with four tiers of branches."""
    cone(material("bark", (0.20, 0.085, 0.035)), 3, 2.6, 9, (0, 0, 0), sides=10)
    look = [material(f"needles{i}", color, 0.8) for i, color in enumerate(((0.012, 0.10, 0.06), (0.03, 0.20, 0.055)))]
    for tier, (z, r, high) in enumerate(((6, 12.0, 16), (16, 10.0, 15), (26, 7.6, 13), (35, 5.2, 13))):
        cone(look[tier % 2], r, 1.0, high, (0, 0, z), sides=40)
        # Boughs hang all around.
        for i in range(9):
            angle = math.tau * (i + tier / 2) / 9
            lump(look[tier % 2], (r * 0.27, r * 0.27, r * 0.20), (r * 0.86 * math.cos(angle), r * 0.86 * math.sin(angle), z + 0.8))


def mount(radius, high, seed, color, snow=2.0, steep=0.9):
    """A mountain with ridges, whose foot in the south is on the origin. It is white
    above `snow`, as a part of its height."""
    turn, far = np.meshgrid(np.linspace(0, math.tau, 97), np.linspace(0, 1, 34))
    chance = np.random.default_rng(seed)
    ridges = sum(chance.uniform(0.5, 1) * np.cos(k * turn + far * chance.uniform(-1, 1) + chance.uniform(0, math.tau)) / 2
                 for k in (4, 7, 11))
    reach = radius * (1 + 0.05 * ridges)
    x, y = reach * far * np.cos(turn), reach * far * np.sin(turn)
    up = high * (1 - far ** steep) * (1 + 0.55 * ridges * far * (1.4 - far)) + 0.05 * high * ridges * (1 - far) * far * 4
    line = snow + 0.10 * np.cos(turn * 7 + seed)
    white = (up / high > line)[..., None]
    paint = np.where(white, SNOW, np.array(color) * (1 + 0.45 * ridges[..., None]))
    lay_mesh(x, y + radius, up, paint)


def peak():
    mount(23, 52, 41, EARTH, 0.62)


def shrine():
    """Four pillars and a roof around a light, on two steps."""
    base, edge = stone(), material("edge", (0.55, 0.52, 0.52), 0.7)
    for inset, z in ((0, 0), (2, 3)):
        box(edge, (38 - inset * 2, 22 - inset * 2, 3), (0, 11, z + 1.5), bevel=0.5)
    box(material("dark", (0.03, 0.015, 0.012)), (26, 1, 22), (0, 17, 16), bevel=0)
    for x in (-14, -7, 7, 14):
        cone(edge, 2.4, 2.1, 20, (x, 4.4, 6), sides=16)
        for z in (7, 25.4):
            box(edge, (6, 6, 1.8), (x, 4.4, z), bevel=0.4)
    box(edge, (37, 19, 3.6), (0, 11, 28), bevel=0.5)
    box(edge, (39, 19, 9), (0, 11, 34), top=(0.05, 1), bevel=0.3)
    box(base, (25, 1, 5), (0, 1.2, 33), top=(0.05, 1), bevel=0)
    for name, color, size, front in (("ember", (0.62, 0.05, 0.02), 1, 12), ("fire", (1.0, 0.35, 0.03), 0.72, 9),
                                     ("bright", (1.0, 0.75, 0.25), 0.42, 6)):
        look = material(name, color, 0.9)
        cone(look, 5.6 * size, 0.2, 17 * size, (0, front, 7), sides=20)


def bridge():
    """Two cells of planks between two rails. They are alike."""
    plank, rail = material("rail", (0.55, 0.32, 0.12), 0.7), wood()
    for i in range(-8, 8):
        box(plank, (3.5, 20, 2), (i * 4 + 2, 0, 0), bevel=0.4)
    for y in (-10.4, 11.4):
        box(rail, (64, 2, 2), (0, y, 5), bevel=0.4)
        for i in range(-4, 4):
            box(rail, (3, 3, 8), (i * 8 + 4, y, 2), bevel=0.4)


THINGS = {make.__name__: make for make in (fir, peak, shrine)}
SURFACES = {"bridge": bridge}
