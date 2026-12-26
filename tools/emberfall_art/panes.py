"""The models of Brightholm, a city of glass on terraces, for Blender's Python: its houses
and the house of the great lamp. See `yard.py`; what stands in the streets is in `terrace.py`.

Everything is white stone, thin gold and glass in the colours of the sea. A wall repeats
after 16 pixels, as those of Emberfall do.
"""

import math

from solids import box, cone, lump, material

# From the deepest glass to that which catches the light.
GLASS = ((0.010, 0.060, 0.125), (0.018, 0.150, 0.235), (0.045, 0.340, 0.420), (0.180, 0.640, 0.640), (0.560, 0.930, 0.820))


def glass(tone):
    return material(f"glass{tone}", GLASS[tone], 0.35)


def marble(tone=1.0):
    return material(f"marble{tone:.2f}", tuple(c * tone for c in (0.80, 0.70, 0.60)), 0.8)


def gilt():
    return material("gilt", (0.95, 0.56, 0.10), 0.35)


def shade():
    return material("shade", (0.012, 0.010, 0.022), 0.9)


def coral():
    return material("coral", (0.86, 0.17, 0.13), 0.7)


def pane(x, z, wide, high, front=0.0):
    """A window of small panes in a frame of gold, on a wall whose front is at `front`."""
    box(gilt(), (wide + 2.4, 1.6, high + 2.4), (x, front - 0.4, z), bevel=0.3)
    columns, rows = max(1, round(wide / 5)), max(1, round(high / 7))
    for column in range(columns):
        for row in range(rows):
            # The light comes from the upper left, so the panes there are paler.
            tone = min(4, max(1, 1 + (row + columns - column) // 2 + (row == rows - 1)))
            box(glass(tone), (wide / columns - 0.9, 1.2, high / rows - 0.9),
                (x + (column + 0.5) * wide / columns - wide / 2, front - 1.2, z + (row + 0.5) * high / rows - high / 2), bevel=0)


def arched(x, z, wide, high, front=0.0):
    """A window with a round head: its panes, and half a wheel of glass over them."""
    pane(x, z, wide, high, front)
    top = z + high / 2
    cone(gilt(), wide / 2 + 1.2, wide / 2 + 1.2, 1.6, (x, front + 1.4, top), (90, 0, 0), sides=28)
    # Behind the panes, so that only its upper half is seen.
    cone(glass(3), wide / 2 - 0.4, wide / 2 - 0.4, 1.4, (x, front + 0.5, top), (90, 0, 0), sides=28)
    for turn in (45, 90, 135):
        angle = math.radians(turn)
        box(gilt(), (0.9, 1, wide / 2), (x + wide / 4 * math.cos(angle), front - 1.0, top + wide / 4 * math.sin(angle)),
            (0, 90 - turn, 0), bevel=0)


def vault(half, deep, rise, up, south, ribs):
    """A round roof of glass whose ridge goes along x, from the line `south` on, with a rib
    every `ribs` pixels."""
    rows = 9
    for row in range(rows):
        a, b = math.pi * row / rows, math.pi * (row + 1) / rows
        ya, za = -math.cos(a) * deep / 2, math.sin(a) * rise
        yb, zb = -math.cos(b) * deep / 2, math.sin(b) * rise
        long, slant = math.hypot(yb - ya, zb - za), math.degrees(math.atan2(zb - za, yb - ya))
        middle = (south + deep / 2 + (ya + yb) / 2, up + (za + zb) / 2)
        for i in range(int(4 * half / ribs)):
            x = -half + (i + 0.5) * ribs / 2
            tone = (2, 3, 4, 3, 2, 2, 1, 1, 1)[row] - (i % 2 if row in (1, 3) else 0)
            box(glass(tone), (ribs / 2 - 0.7, long - 0.5, 1.4), (x, *middle), (slant, 0, 0), bevel=0)
        box(gilt() if row in (0, 3) else marble(1.05), (2 * half, 1.0, 1.0),
            (0, south + deep / 2 + ya, up + za + 0.7), (slant, 0, 0), bevel=0)
        for i in range(int(2 * half / ribs) + 1):
            box(marble(1.2), (1.5, long + 0.6, 2.0), (-half + i * ribs, middle[0], middle[1] + 0.5), (slant, 0, 0), bevel=0.2)


# The house: half its width, and the height of its walls.
HALF, WALLS = 48, 46


def glass_house():
    """A house seven cells wide with its roof, as large as those of Emberfall."""
    box(marble(), (2 * HALF, 56, WALLS), (0, 28, WALLS / 2), bevel=0)
    box(marble(0.72), (2 * HALF + 3, 4, 7), (0, 0, 3.5), bevel=0.8)
    for x in (-HALF, -16, 16, HALF):
        box(marble(1.18), (5, 5, WALLS), (x, 0, WALLS / 2), bevel=0.8)
        box(gilt(), (6.4, 6, 2.6), (x, 0, WALLS - 5), bevel=0.4)
    for x in (-32, 32):
        arched(x, 21, 20, 20, -0.6)
        box(marble(1.2), (25, 6, 3), (x, -1.6, 8.6), bevel=0.6)
    glass_door()
    box(marble(1.25), (2 * HALF + 8, 62, 4), (0, 28, WALLS + 1), bevel=0.8)
    box(gilt(), (2 * HALF + 8.4, 1.6, 1.4), (0, -3.2, WALLS + 0.6), bevel=0.2)
    # A rib on the border of each cell, so that the middle of the roof can be repeated.
    vault(HALF, 56, 37, WALLS + 3, 0, 16)
    for x in (-HALF - 1, HALF + 1):
        # The round ends of the roof.
        for row in range(9):
            angle = math.pi * (row + 0.5) / 9
            box(marble(1.2), (5, 11.5, 4), (x, 28 - 28 * math.cos(angle), WALLS + 3 + 37 * math.sin(angle)),
                (90 - math.degrees(angle), 0, 0), bevel=0.8)


def glass_door():
    """A door of one tall pane under a fan of glass, with a step."""
    for side in (-1, 1):
        box(marble(1.3), (3.4, 5, 26), (side * 9, -1.2, 13), bevel=0.8)
    cone(marble(1.3), 11, 11, 4, (0, 1.6, 25), (90, 0, 0), sides=28)
    cone(gilt(), 8.4, 8.4, 4, (0, 0.6, 25), (90, 0, 0), sides=28)
    cone(glass(4), 7.2, 7.2, 4, (0, -0.2, 25), (90, 0, 0), sides=28)
    for turn in (50, 90, 130):
        angle = math.radians(turn)
        box(gilt(), (1, 1, 7.4), (3.7 * math.cos(angle), -4.4, 25 + 3.7 * math.sin(angle)), (0, 90 - turn, 0), bevel=0)
    box(gilt(), (16, 2, 26), (0, -1.6, 12.8), bevel=0.2)
    for side in (-1, 1):
        box(glass(1), (6.4, 1.4, 23), (side * 3.7, -2.8, 12.6), bevel=0)
        box(glass(3), (1.8, 1.2, 19), (side * 3.7 - 1.4, -3.4, 13), (0, 8, 0), bevel=0)
        lump(gilt(), (1.2, 1.2, 1.8), (side * 1.4, -4.2, 12), detail=2)
    box(marble(1.25), (24, 7, 2.6), (0, -3.6, 1.3), bevel=0.8)


def glass_wing():
    """Three cells of the front of the house of the lamp; the middle one is repeated."""
    high = 62
    box(marble(), (48, 40, high), (0, 20, high / 2), bevel=0)
    box(marble(0.72), (48, 4, 8), (0, 0, 4), bevel=0.8)
    for i in range(-1, 2):
        arched(i * 16, 30, 9, 32, -0.4)
    for i in range(4):
        x = i * 16 - 24
        box(marble(1.2), (4, 6, high), (x, -0.4, high / 2), bevel=0.8)
        box(gilt(), (5, 7, 2.4), (x, -0.4, high - 6), bevel=0.3)
        cone(gilt(), 1.6, 0.2, 9, (x, -1, high + 6), sides=12)
        lump(gilt(), (1.9, 1.9, 1.9), (x, -1, high + 6), detail=2)
    box(marble(1.25), (48, 46, 5), (0, 19, high + 1.5), bevel=0.8)
    box(gilt(), (48, 1.6, 1.6), (0, -4.2, high + 1.4), bevel=0.2)
    vault(24, 40, 26, high + 4, 2, 8)


def lamp_tower():
    """The tower in the middle: its gate, tall windows, and the great lamp on it."""
    wide, high = 29, 92
    box(marble(), (2 * wide, 48, high), (0, 24, high / 2), bevel=0)
    box(marble(0.72), (2 * wide + 3, 5, 9), (0, 0, 4.5), bevel=0.8)
    for side in (-1, 1):
        box(marble(1.2), (7, 7, high), (side * (wide - 1.5), 0, high / 2), bevel=1.0)
        box(marble(1.2), (4, 6, high - 46), (side * 13, 0, 46 + (high - 46) / 2), bevel=0.8)
        for z in (44, high - 6):
            box(gilt(), (8.4, 8.4, 3), (side * (wide - 1.5), 0, z), bevel=0.5)
        arched(side * 20, 24, 6, 26, -0.4)
        arched(side * 20, 64, 6, 22, -0.4)
    box(gilt(), (2 * wide, 3, 2.4), (0, -1, 48), bevel=0.4)
    arched(0, 64, 19, 20, -0.4)
    tower_gate()
    box(marble(1.25), (2 * wide + 9, 56, 5), (0, 23, high + 1), bevel=0.8)
    box(gilt(), (2 * wide + 9.4, 1.8, 1.8), (0, -5.4, high + 1), bevel=0.2)
    for x in (-wide, wide):
        for y in (-2, 46):
            cone(gilt(), 2.2, 0.3, 11, (x, y, high + 4), sides=12)
            lump(gilt(), (2.6, 2.6, 2.6), (x, y, high + 5), detail=3)
    great_lamp(high + 4)


def tower_gate():
    """A gate two cells wide, under a sun of gold."""
    for side in (-1, 1):
        box(marble(1.3), (4, 6, 31), (side * 12.4, -1.4, 15.5), bevel=0.8)
    cone(marble(1.3), 14.4, 14.4, 5, (0, 1.4, 30), (90, 0, 0), sides=32)
    cone(shade(), 10.6, 10.6, 5, (0, 0.2, 30), (90, 0, 0), sides=32)
    box(shade(), (21, 4, 30), (0, -1.8, 15), bevel=0)
    for side in (-1, 1):
        # Both halves of the door stand open.
        box(glass(2), (4.4, 1.4, 27), (side * 8.6, -4.0, 14), bevel=0)
        box(gilt(), (1, 1.8, 28), (side * 6.4, -4.2, 14), bevel=0)
    lump(gilt(), (4.2, 2.4, 4.2), (0, -5.0, 36), detail=3)
    for i in range(7):
        angle = math.radians(i * 30)
        box(gilt(), (1.4, 1.2, 4.4), (6.6 * math.cos(angle), -4.4, 36 + 6.6 * math.sin(angle)), (0, 90 - i * 30, 0), bevel=0.2)
    box(marble(1.25), (34, 9, 3), (0, -4.4, 1.5), bevel=0.8)


def great_lamp(up, y=24):
    """A lens as large as a house, in a cage of gold under a dome."""
    cone(marble(1.1), 24, 22, 6, (0, y, up), sides=40)
    cone(gilt(), 20, 18, 3, (0, y, up + 6), sides=40)
    for i, (r, tone) in enumerate(((9.5, 1), (12.6, 2), (14.6, 3), (15.4, 4), (14.6, 4), (12.6, 3), (9.5, 2))):
        cone(glass(tone), r, r * 0.97, 3.9, (0, y, up + 9 + i * 4.2), sides=40)
        cone(marble(1.4), r + 0.7, r + 0.7, 0.7, (0, y, up + 12.6 + i * 4.2), sides=40)
    # What shines in it.
    lump(material("shine", (1.0, 0.92, 0.66), 0.2), (6.4, 1.2, 8), (0, y - 15.4, up + 23))
    for i in range(10):
        angle = math.tau * (i + 0.5) / 10
        if math.sin(angle) <= 0.5:
            box(gilt(), (1.6, 1.6, 34), (18 * math.cos(angle), y + 18 * math.sin(angle), up + 24), bevel=0)
    cone(gilt(), 21, 20, 3, (0, y, up + 39), sides=40)
    for low, over, tall, z, tone in ((19, 17, 5, 42, 2), (17, 13.6, 5.4, 47, 3), (13.6, 8.6, 4.6, 52.4, 4), (8.6, 1.5, 3.6, 57, 3)):
        cone(glass(tone), low, over, tall, (0, y, up + z), sides=40)
    cone(gilt(), 1.8, 0.2, 13, (0, y, up + 60), sides=12)
    lump(gilt(), (2.6, 2.6, 2.6), (0, y, up + 61), detail=3)


def lens():
    """The great lamp as one sees it on the roof, six cells wide."""
    great_lamp(0, 30)


def heart():
    """The sign of the hospital: a coral heart on white."""
    box(gilt(), (16, 2.4, 14), (0, 0, 7), bevel=0.6)
    box(marble(1.4), (13, 2.8, 11.4), (0, -0.4, 7), bevel=0.3)
    for side in (-1, 1):
        lump(coral(), (2.6, 1.2, 2.5), (side * 1.9, -2, 8.4), detail=3)
        box(coral(), (5.2, 1.6, 4.4), (side * 1.3, -2, 6.0), (0, side * 45, 0), bevel=0.4)


THINGS = {make.__name__: make for make in (glass_house, glass_wing, lamp_tower, lens, heart)}
