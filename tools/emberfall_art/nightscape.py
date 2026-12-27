"""The scenes before the wall of Emberfall for Blender's Python: see `stagecraft.py`. By night,
when no fire burns anywhere, somebody holds its gate."""

import numpy as np

import streets
from land import fir
from night import dim
from solids import box, lump, material
from space import HORIZON
from stagecraft import WIDTH, Stamp, ground, paint, ramp, rolling, sky, sprinkle
from vistas import grown
from yard import TILES, tuft

# The row on which the wall stands, the middle of its gate, and how much smaller than the
# fighters it is: twenty-two cells of it go round.
FOOT, GATE, SIZE = 88, 168, WIDTH / 352


def wall():
    """Ten cells of the wall. Two of them and the gate go round."""
    first, last = -80, 80
    box(streets.mortar(), (last - first, 14, streets.WALL), (0, 9, streets.WALL / 2), bevel=0)
    streets.courses(first, last, streets.WALL // streets.ROW)
    box(streets.walk(), (last - first, 14, 2), (0, 10, streets.WALL), bevel=0)
    box(streets.stones()[0], (last - first, 5, 3), (0, 0, streets.WALL), bevel=0.8)
    streets.merlons(first, last, streets.WALL + 1)


def leaf_of_gate():
    """What closes the gate: planks with iron over them."""
    plank, iron = material("gate", (0.20, 0.10, 0.05), 0.9), material("hoop", (0.22, 0.21, 0.27), 0.5)
    for i in range(5):
        box(plank, (5.2, 2, 46), (i * 5.6 - 11.2, 6, 23), bevel=0.4)
    for up in (10, 30):
        box(iron, (28, 2.6, 3), (0, 5, up), bevel=0.3)


def roof():
    """A roof behind the wall, with a chimney from which nothing rises."""
    look = [material(f"tiles{i}", tuple(c * k for c in TILES), 0.5) for i, k in enumerate((1.0, 0.72))]
    for row in range(6):
        box(look[row % 2], (62 - row * 2, 5, 6), (0, row * 4, 62 + row * 5), (24, 0, 0), bevel=0.4)
    box(streets.stones()[1], (8, 8, 26), (18, 20, 92), bevel=0.6)


def cart():
    """A cart that lies on its side. Whoever wants to come in has to climb over it."""
    wood = material("cart", (0.42, 0.22, 0.10), 0.9)
    for i in range(4):
        box(wood, (34, 2, 5.4), (0, 0, 4 + i * 6), (-14, 0, 0), bevel=0.4)
    for x in (-15, 15):
        box(wood, (2.6, 3, 27), (x, -1.6, 12), (-14, 0, 0), bevel=0.4)
    for angle in range(0, 360, 30):
        turn = np.radians(angle)
        lump(material("hoop", (0.22, 0.21, 0.27), 0.5), (2.2, 1.6, 2.2), (10 + 9 * np.cos(turn), -5, 11 + 9 * np.sin(turn)), detail=2)


def clouds(x, row):
    """A night with a little light in the clouds, and no moon to be seen."""
    torn = rolling(x, row + 90, 31, 1, 4) * 0.20 + rolling(x, row + 90, 32, 3, 9) * 0.08
    return ramp(np.clip(np.maximum(row, 0) / HORIZON * 0.85 + torn, 0, 1), "n0 n0 m1 h0 h1")


def trodden(x, row):
    """Meadow, and the road that comes out of the gate."""
    height, color = grown(x, row, (0.115, 0.30, 0.06), 21, 0.50)
    middle = GATE - np.clip(row - FOOT, 0, None) * 0.55
    away = np.abs(x - middle) / (10 + np.clip(row - FOOT, 0, None) * 0.42) + rolling(x, row, 23, 5, 14) * 0.22
    road = (1 / (1 + np.exp((away - 1) * 9)))[..., None]
    return height, color * (1 - road) + np.array((0.36, 0.22, 0.13)) * road


def siege():
    """The gate of the city, barred, before the first wave. The game makes it darker still."""
    dim(0.50, 0.85)
    sky(clouds, FOOT)
    # The middle of the wall is that of its gate.
    for column, up in ((34, 0.60), (92, 0.72), (236, 0.66)):
        Stamp(roof).put(column, FOOT - 6, up, shadow=False)
    Stamp(streets.turret).put(126, FOOT - 5, 0.80, shadow=False)
    stones = Stamp(wall)
    for away in (-96, 96):
        stones.put((GATE + away * SIZE) % WIDTH, FOOT, SIZE, shadow=False)
    ground(trodden, FOOT - 1)
    Stamp(streets.gate_arch).put(GATE, FOOT, SIZE)
    Stamp(leaf_of_gate).put(GATE, FOOT, SIZE)
    side, banner = Stamp(streets.bastion), Stamp(streets.flame_banner)
    for away in (-1, 1):
        side.put(GATE + away * 24, FOOT + 2, SIZE)
        banner.put(GATE + away * 44, FOOT + 1, SIZE)
    barrier = Stamp(cart)
    for column, row, turn in ((GATE - 17, FOOT + 9, 6), (GATE + 15, FOOT + 11, -8)):
        barrier.put(column, row, 0.62, turn)
    low = Stamp(fir)
    for column, row in ((6, FOOT + 5), (22, FOOT + 3), (60, FOOT + 4), (246, FOOT + 6)):
        low.put(column, row, 0.62)
    sprinkle([Stamp(tuft)], 70, 14, FOOT + 12, free=lambda column, row: abs(column - GATE + (row - FOOT) * 0.55) > 14 + (row - FOOT) * 0.42)


SCENES = {make.__name__: make for make in (siege,)}
