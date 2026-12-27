"""The models of the city beyond its houses, for Blender's Python: the walls, the outside
of the castle, and what stands in the streets. See `yard.py`.

A row of stones is 10 high, which is 8 pixels, and lies half a stone beside the one below.
So a wall and a tower repeat after 16 pixels, both along and up.
"""

import math

from solids import box, cone, lump, material
from yard import TILES, board, wood

# The height of a row of stones.
ROW = 10
# The height of the walls, without their battlements.
WALL = 60


def stones():
    """The stones of the walls, a light one beside a darker one."""
    return [material(f"block{i}", color, 0.8) for i, color in enumerate(((0.40, 0.38, 0.41), (0.33, 0.31, 0.35)))]


def mortar():
    return material("mortar", (0.12, 0.11, 0.15), 0.9)


def walk():
    """The top of a wall, which is dark, or its battlements would get lost in it."""
    return material("walk", (0.13, 0.12, 0.17), 0.9)


def cloth():
    return material("banner", (0.62, 0.05, 0.05), 0.8)


def brass():
    return material("brass", (0.9, 0.6, 0.12), 0.3, 0.3)


def courses(first, last, rows, front=0.0):
    """Rows of stones 16 wide, from the column `first` to `last`."""
    for row in range(rows):
        for i in range(first // 16 - 1, last // 16 + 1):
            left = max(first, i * 16 + (8 if row % 2 else 0))
            right = min(last, i * 16 + 16 + (8 if row % 2 else 0))
            if right > left:
                box(stones()[row % 2], (right - left - 0.9, 4, ROW - 0.9),
                    ((left + right) / 2, front + 1, row * ROW + ROW / 2), bevel=1.0)


def merlons(first, last, high, front=0.0):
    """Battlements on a wall: one for each cell."""
    for i in range((last - first) // 16):
        box(stones()[0], (9.4, 6, 11), (first + i * 16 + 8, front + 2, high + 5.5), bevel=1.0)


def rampart():
    """Three cells of a wall with a walk behind its battlements; its middle is repeated."""
    box(mortar(), (48, 14, WALL), (0, 9, WALL / 2), bevel=0)
    courses(-24, 24, WALL // ROW)
    box(walk(), (48, 14, 2), (0, 10, WALL), bevel=0)
    box(stones()[0], (48, 5, 3), (0, 0, WALL), bevel=0.8)
    merlons(-24, 24, WALL + 1)


def drum(radius, rows, blocks):
    """A round tower of stones whose nearest point is on the line of its foot."""
    cone(mortar(), radius - 1, radius - 1, rows * ROW, (0, radius, 0), sides=48)
    for row in range(rows):
        for i in range(blocks):
            angle = math.tau * (i + (0.5 if row % 2 else 0)) / blocks
            if math.sin(angle) > 0.4:
                continue
            x, y = (radius - 2) * math.cos(angle), (radius - 2) * math.sin(angle)
            box(stones()[row % 2], (4, math.tau * radius / blocks - 0.9, ROW - 0.9),
                (x, radius + y, row * ROW + ROW / 2), (0, 0, math.degrees(angle)), bevel=1.0)


def crown_of(radius, high, blocks):
    """The battlements of a round tower, on a rim that is wider than it."""
    middle = (0, radius, high)
    cone(stones()[1], radius - 0.6, radius + 2.4, 5, middle, sides=48)
    cone(stones()[0], radius + 2.4, radius + 2.4, 4, (0, radius, high + 5), sides=48, bevel=0.6)
    cone(walk(), radius, radius, 0.6, (0, radius, high + 9), sides=48)
    for i in range(blocks):
        angle = math.tau * (i + 0.5) / blocks
        x, y = (radius + 0.4) * math.cos(angle), (radius + 0.4) * math.sin(angle)
        box(stones()[0], (4, math.tau * radius / blocks * 0.62, 9), (x, radius + y, high + 13),
            (0, 0, math.degrees(angle)), bevel=0.8)


def slit(high):
    """A narrow window in the front of a tower."""
    box(material("dark", (0.03, 0.015, 0.012)), (3.4, 3, 11), (0, 0.4, high), bevel=0.2)


def bastion():
    """A round tower with battlements, two cells wide, that stands beside a gate."""
    drum(13.4, 8, 10)
    slit(55)
    crown_of(13.4, 80, 8)


def turret():
    """A high round tower with a pointed roof and a flag, three cells wide."""
    radius = 17.5
    drum(radius, 7, 12)
    slit(45)
    cone(stones()[1], radius - 0.6, radius + 2, 6, (0, radius, 70), sides=48)
    look = [material(f"tiles{i}", tuple(c * k for c in TILES), 0.5) for i, k in enumerate((1.0, 0.72))]
    rows = 7
    for row in range(rows):
        low, up = (radius + 5) * (1 - row / rows), 75 + row * 6.4
        cone(look[row % 2], low, low * 0.80, 7.4, (0, radius, up), sides=20, bevel=0.4)
    cone(wood(), 0.9, 0.9, 18, (0, radius, 116), sides=8)
    lump(brass(), (1.8, 1.8, 1.8), (0, radius, 134), detail=2)


def great_tower():
    """A tower so high that no picture shows where it ends. Its foot is wider than it."""
    radius = 25
    drum(radius, 17, 18)
    cone(stones()[1], radius + 1.6, radius - 0.4, 12, (0, radius, 0), sides=48)
    cone(stones()[0], radius + 1.0, radius + 1.0, 2, (0, radius, 11), sides=48, bevel=0.6)


def buttress():
    """A pier of the keep, one cell wide, whose stones repeat as those of the walls do."""
    for row in range(11):
        wide = 13 if row % 2 else 11.6
        box(stones()[row % 2], (wide, 8, ROW - 0.9), (0, 0, row * ROW + ROW / 2), bevel=1.0)
    box(mortar(), (10, 6, 11 * ROW), (0, 0.6, 5.5 * ROW), bevel=0)


def small_window():
    """A window of the keep with a light in it: no higher than a head, as far away as it is."""
    box(stones()[0], (8, 2, 12.6), (0, 0, 6.3), bevel=0.5)
    box(material("glow", (1.0, 0.27, 0.06), 0.3), (4, 1.4, 8.6), (0, -0.9, 6), bevel=0.1)


def gate_arch():
    """The wall over a gate, two cells wide; one can go through below it."""
    look = stones()
    for side in (-1, 1):
        box(look[1], (4, 14, 34), (side * 14.4, 9, 17), bevel=0.8)
    for i in range(9):
        angle = math.pi * i / 8
        box(look[i % 2], (5.6, 6, 5.4), (13.6 * math.cos(angle), 0.4, 34 + 12 * math.sin(angle)),
            (0, -math.degrees(angle), 0), bevel=0.8)
    box(mortar(), (32, 12, 18), (0, 10, 58), bevel=0)
    for row, up in enumerate((52, 62)):
        for i in range(3):
            x = i * 16 - 16 + (8 if row else 0)
            left, right = max(-16, x - 8), min(16, x + 8)
            if right > left:
                box(look[row], (right - left - 0.9, 4, ROW - 0.9), ((left + right) / 2, 2, up), bevel=0.8)
    box(walk(), (32, 14, 2), (0, 10, 68), bevel=0)
    box(look[0], (32, 5, 3), (0, 0, 68), bevel=0.8)
    merlons(-16, 16, 69)


def portal():
    """What is seen through the gate of the castle: a hall in the dark, and a grating
    that is drawn up."""
    box(material("hall", (0.004, 0.002, 0.007), 1.0), (30, 1, 46), (0, 8, 23), bevel=0)
    iron = material("grating", (0.30, 0.29, 0.34), 0.5)
    for i in range(-2, 3):
        cone(iron, 1.3, 1.3, 20, (i * 5.6, 5, 30), sides=8)
        cone(iron, 0.2, 1.5, 4, (i * 5.6, 5, 26), sides=8)
    for z in (33, 40):
        box(iron, (28, 1.6, 2), (0, 4.6, z), bevel=0.3)
    box(cloth(), (14, 10, 0.8), (0, 2, 0.4), bevel=0)


def flame_banner():
    """A long red banner with a flame of gold, which hangs from a wall."""
    box(wood(), (15, 2, 2.4), (0, 0, 43), bevel=0.4)
    box(cloth(), (12.6, 1.4, 32), (0, 0, 27), bevel=0)
    # Two tails.
    for side in (-1, 1):
        box(cloth(), (3.2, 1.4, 9), (side * 4.7, 0, 7), bevel=0)
    lump(brass(), (3.4, 1.4, 4.4), (0, -0.8, 24), detail=2)
    cone(brass(), 2.4, 0.2, 9, (0, -0.6, 27), sides=12)


def lamp():
    """A lamp on a post at the side of a street."""
    iron = material("hoop", (0.22, 0.21, 0.27), 0.4, 0.4)
    cone(iron, 4, 2.4, 4, (0, 2, 0), sides=12)
    cone(iron, 1.5, 1.3, 34, (0, 2, 3), sides=12)
    box(material("glow", (1.0, 0.27, 0.06), 0.3), (7, 6, 9), (0, 2, 41), bevel=0.8)
    for x in (-3.6, 3.6):
        box(iron, (1.4, 6.4, 10), (x, 2, 41), bevel=0.2)
    cone(iron, 6.4, 1.2, 5, (0, 2, 46), sides=4)


def stall():
    """A market stall, three cells wide: goods on a table below a striped awning."""
    timber = material("rail", (0.55, 0.32, 0.12), 0.7)
    for x in (-22, 22):
        for y in (1, 19):
            box(wood(), (3, 3, 40), (x, y, 20), bevel=0.4)
    box(wood(), (44, 13, 11), (0, 9, 6), bevel=0.5)
    for i in range(6):
        box(timber, (6.4, 1.4, 10), (i * 7.4 - 18.5, 1.6, 6), bevel=0.4)
    box(timber, (46, 16, 2.4), (0, 9, 13), bevel=0.6)
    goods = [material(name, color, 0.5) for name, color in (
        ("apple", (0.72, 0.06, 0.04)), ("carrot", (0.85, 0.22, 0.05)), ("melon", (0.13, 0.36, 0.05)))]
    for i in range(12):
        lump(goods[i // 4], (2.6, 2.6, 2.5), (i % 4 * 3.6 - 19 + i // 4 * 14.6, 4 + i % 2 * 4, 16.4), detail=2)
    stripes = [cloth(), material("linen", (0.88, 0.84, 0.72), 0.9)]
    for i in range(6):
        x = i * 8 - 20
        box(stripes[i % 2], (8, 27, 1.6), (x, 9, 41), (22, 0, 0), bevel=0)
        cone(stripes[i % 2], 4, 4, 1.6, (x, -4.2, 35.6), (90, 0, 0), sides=16)


def anvil():
    """An anvil on a block of wood."""
    iron = material("hoop", (0.22, 0.21, 0.27), 0.4, 0.4)
    cone(wood(), 5.4, 5.8, 8, (0, 5, 0), sides=14)
    box(iron, (6, 5, 4), (0, 5, 10), bevel=0.6)
    box(iron, (13, 6, 4), (0.6, 5, 14), bevel=0.8)
    cone(iron, 2.4, 0.4, 5, (-5.6, 5, 14.4), (0, -90, 0), sides=12)


def cabbages():
    """Four cabbages, which fill a cell of a garden."""
    leaf = [material(f"cabbage{i}", tuple(c * k for c in (0.20, 0.50, 0.12)), 0.7) for i, k in enumerate((0.5, 1.0, 1.7))]
    for x in (-4, 4):
        for y in (-1, 12.3):
            for turn in range(5):
                angle = math.tau * turn / 5
                lump(leaf[turn % 2], (2.3, 2.3, 1.6), (x + 2.1 * math.cos(angle), y + 2.1 * math.sin(angle), 1.6), detail=2)
            lump(leaf[2], (2.2, 2.2, 2.2), (x, y, 3), detail=2)


def pips():
    """The sign of the dice den: a die."""
    board()
    box(material("linen", (0.9, 0.88, 0.8)), (8, 1.6, 9), (0, -1.6, 7), bevel=0.8)
    for x, z in ((-2.2, 4.4), (0, 7), (2.2, 9.6)):
        lump(material("dark", (0.03, 0.015, 0.012)), (1.0, 0.8, 1.2), (x, -2.6, z), detail=2)


def hammer():
    """The sign of the smith."""
    board()
    box(material("frame", (0.62, 0.36, 0.12)), (1.9, 1.4, 9), (0, -1.8, 6), bevel=0.3)
    box(material("linen", (0.9, 0.88, 0.8)), (9, 1.8, 4), (0, -2, 10), bevel=0.4)


THINGS = {make.__name__: make for make in (rampart, bastion, turret, great_tower, buttress, small_window, gate_arch, portal, flame_banner, lamp, stall,
                                           anvil, cabbages, pips, hammer)}
