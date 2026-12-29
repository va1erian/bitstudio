"""The large ones of the brood, on a playfield like the machines of `iron.py`."""

import math

from solids import box
from stone import plain, rock, rough_look, tube


def skin(name="hide", colors=("#14060c", "#481c24", "#8c4644", "#c08870"), size=13):
    return rough_look(name, list(colors), size, 0, 1.0, rough=0.35, low=0.28, high=0.7)


def pale():
    return skin("pale", ("#201418", "#5c4040", "#9c7864", "#d0b090"), 10)


def bone():
    return rough_look("claw", ["#201812", "#5c4c3a", "#a09078", "#d0c8a8"], 8, 0, 0.5, rough=0.35)


def dark():
    return plain("maw", "#0a0206", 0.6)


def bead(color="#c8d838", strength=1.8):
    return plain(f"bead{color}", color, 0.2, glow=strength)


def vein(points, thick=2.0):
    tube(skin("vein", ("#1c0410", "#58142c", "#94384c"), 6), points, thick, thick * 0.5)


def horn(start, middle, end, thick):
    tube(bone(), [start, middle, end], thick, 0.3)


def teeth(places, down, y, long=7.0, thick=1.8):
    for i, (x, z) in enumerate(places):
        way = -1 if down else 1
        horn((x, y, z), (x + 0.6, y - 2, z + way * long * 0.6), (x - 0.4, y - 1, z + way * long * (0.8 + 0.35 * (i % 2))), thick)


# ---- The brute: it was the head of the laboratory. It looks to the left ----

def _trunk(lean):
    hide = skin()
    rock(hide, (31, 22, 27), (68 + lean, 0, 62), 3, 0.16)
    rock(pale(), (22, 14, 22), (58 + lean, -10, 52), 5, 0.14)
    rock(hide, (21, 19, 18), (78 + lean, 4, 80), 6, 0.2)
    for i in range(5):
        horn((72 + lean + i * 6, 2, 88 - i * 4), (80 + lean + i * 7, 3, 97 - i * 4), (86 + lean + i * 7, 2, 104 - i * 6), 3.4 - i * 0.3)
    for i in range(4):
        vein([(50 + lean + i * 9, -20, 70 - i * 3), (54 + lean + i * 8, -24, 56), (50 + lean + i * 9, -20, 42)], 1.8)
    rock(bead(), (5, 4, 5), (72 + lean, -18, 66), 2, 0.1)
    rock(bead(), (3.4, 3, 3.4), (80 + lean, -17, 58), 2, 0.1)
    # What is left of a white coat.
    rag = plain("rag", "#74786c", 0.8, worn=1.0)
    for i in range(5):
        box(rag, (8, 3, 25 - i * 3), (72 + lean + i * 6, -15 + i * 2, 41), (0, 8 - i * 5, 0), 0.6, top=(1.4, 1))


def _head(x, z, open_by):
    rock(pale(), (14, 13, 13), (x, -10, z), 2, 0.12)
    rock(dark(), (7, 5, 4 + open_by), (x - 6, -20, z - 5 - open_by / 2), 1, 0.08)
    teeth([(x - 12 + 3 * i, z - 2) for i in range(5)], True, -22, 5, 1.3)
    rock(skin(), (10, 8, 4.5), (x - 4, -14, z - 11 - open_by), 2, 0.12)
    teeth([(x - 11 + 3 * i, z - 9 - open_by) for i in range(5)], False, -20, 4, 1.2)
    for dx, size in ((-9, 2.6), (-1, 3.2), (6, 2.0)):
        rock(bead(), (size, 2, size), (x + dx, -21 + abs(dx + 4) * 0.4, z + 5), 1, 0.05)


def _arm(points, thick, claws):
    tube(skin(), points, thick, thick * 0.82)
    for (x, y, z), size in zip(points[1:], (1.15, 1.3)):
        rock(skin(), (thick * size, thick * size, thick * size), (x, y, z), 4, 0.2)
    x, y, z = points[-1]
    for i in range(4):
        horn((x - 6 + i * 4, y - 6, z - 4), (x - 11 + i * 4, y - 10, z - 9 + claws), (x - 14 + i * 5, y - 9, z - 15 + claws), 2.8)


def _legs(near, far):
    for (hip, knee, foot), y in ((far, 10), (near, -8)):
        tube(skin(), [(hip, y, 40), (knee, y - 4, 23), (foot, y, 8)], 11, 7)
        rock(skin(), (12, 11, 6), (foot - 4, y - 4, 5), 3, 0.15)
        for i in range(3):
            horn((foot - 12 + i * 5, y - 11, 5), (foot - 17 + i * 5, y - 14, 4), (foot - 20 + i * 5, y - 13, 0), 2.2)


def brutea():
    _legs((74, 60, 66), (62, 84, 92))
    _trunk(0)
    _arm([(90, 8, 74), (104, 2, 48), (100, -4, 20)], 9, 0)
    _head(38, 70, 2)
    _arm([(50, -16, 74), (30, -22, 50), (24, -24, 18)], 11, 0)


def bruteb():
    """In full career, with its arms before it."""
    _legs((66, 84, 98), (74, 56, 46))
    _trunk(-6)
    _arm([(84, 8, 72), (62, -2, 44), (36, -10, 34)], 9, 6)
    _head(30, 62, 7)
    _arm([(46, -16, 74), (24, -24, 60), (12, -24, 40)], 11, 6)


def brutec():
    """It has run into a wall, and does not know where it is."""
    _legs((74, 60, 58), (62, 84, 96))
    _trunk(8)
    _arm([(96, 8, 76), (110, 2, 54), (112, -4, 32)], 9, 0)
    _head(58, 84, 6)
    _arm([(58, -16, 76), (42, -24, 88), (50, -26, 104)], 11, 12)


# ---- The mother: hangs in the shaft and lays her eggs ----

def mother():
    hide = skin("chitin", ("#0c0610", "#30182c", "#5c3448", "#94606c"), 15)
    for side in (-1, 1):
        for i in range(3):
            base = 96 + side * (30 + i * 8)
            tube(hide, [(base, 2, 88 - i * 10), (base + side * 28, -6, 120 - i * 16), (base + side * (52 - i * 5), -8, 92 - i * 26)], 5.5, 3)
            horn((base + side * (52 - i * 5), -8, 92 - i * 26), (base + side * (54 - i * 5), -10, 78 - i * 28), (base + side * (44 - i * 5), -11, 64 - i * 28), 3.4)
    rock(hide, (50, 26, 34), (96, 4, 98), 3, 0.14)
    for i in range(6):
        rock(hide, (33 - i * 2.4, 22, 9), (96, -6, 112 - i * 9), i, 0.12)
    rock(pale(), (26, 18, 26), (96, -14, 60), 5, 0.1)
    for i in range(3):
        for side in (-1, 1):
            vein([(96 + side * 6, -30, 78 - i * 4), (96 + side * (17 + i * 2), -29, 66 - i * 5), (96 + side * 10, -30, 48 - i * 4)], 1.6)
    # Her face looks down.
    rock(hide, (24, 16, 16), (96, -24, 36), 7, 0.08)
    for side in (-1, 1):
        horn((96 + side * 15, -30, 38), (96 + side * 30, -34, 26), (96 + side * 16, -36, 6), 5.0)
        for i in range(3):
            rock(bead(), (4.2 - i * 0.7, 3, 4.2 - i * 0.7), (96 + side * (8 + i * 6), -38 + i * 3, 41 + i * 4), 1, 0.05)
    rock(dark(), (9, 5, 6), (96, -37, 28), 1, 0.05)
    teeth([(89 + i * 3.4, 31) for i in range(5)], True, -41, 5, 1.2)


def mothersac():
    """Her belly when it glows, before something comes out of it."""
    rock(pale(), (26, 18, 26), (32, 10, 28), 5, 0.1)
    rock(plain("womb", "#e08838", 0.25, glow=1.5), (17, 8, 18), (32, -4, 28), 5, 0.06)
    for x, z, size in ((26, 32, 5), (38, 27, 6), (29, 20, 4)):
        rock(plain("unborn", "#38101a", 0.5), (size, 3, size * 0.8), (x, -11, z), x, 0.3)
    for side in (-1, 1):
        vein([(32 + side * 5, -14, 48), (32 + side * 20, -9, 32), (32 + side * 9, -12, 10)], 2.0)


# ---- What came down: only its face fits on the screen ----

def alien():
    hide = skin("elder", ("#080410", "#281432", "#543050", "#90606c"), 20)
    # A crest that goes up and back, like that of something which has never met a hunter.
    rock(hide, (62, 40, 50), (128, 24, 128), 9, 0.10)
    for side in (-1, 1):
        for i in range(5):
            horn((128 + side * (22 + i * 12), 0, 156 - i * 12), (128 + side * (40 + i * 15), -4, 178 - i * 19), (128 + side * (66 + i * 11), -2, 184 - i * 30), 8.5 - i)
        tube(hide, [(128 + side * 50, 0, 116), (128 + side * 56, -12, 84), (128 + side * 36, -22, 52)], 14, 9)
    for i in range(7):
        rock(hide, (15 - i * 0.8, 12, 9), (128, -14 - i, 164 - i * 11), i, 0.14)
        for side in (-1, 1):
            vein([(128 + side * 8, -20, 160 - i * 10), (128 + side * (26 + i * 2), -18, 154 - i * 9), (128 + side * (44 + i), -8, 158 - i * 9)], 2.4)
    # Eyes enough for all sides, the largest low and wide apart.
    for side in (-1, 1):
        tube(hide, [(128 + side * 5, -34, 104), (128 + side * 26, -36, 116), (128 + side * 52, -22, 108)], 8, 5)
        for dx, z, size in ((36, 92, 11), (17, 84, 7), (20, 101, 5), (50, 78, 5), (8, 95, 3.4), (56, 92, 3)):
            rock(dark(), (size * 1.35, 6, size * 1.2), (128 + side * dx, -31, z), 2, 0.08)
            rock(bead("#e8a030", 1.3), (size, 6, size * 0.85), (128 + side * dx, -35, z), 2, 0.05)
            rock(dark(), (size * 0.45, 3, size * 0.4), (128 + side * (dx - size * 0.2), -40, z - size * 0.1), 1, 0.05)
    # A slit down the middle that opens and closes like a gill.
    for i in range(6):
        for side in (-1, 1):
            tube(pale(), [(128, -40, 90 - i * 5), (128 + side * 7, -42, 86 - i * 5), (128 + side * (13 - i), -38, 79 - i * 5)], 2.0, 0.7)
    # Cheeks and the upper jaw.
    for side in (-1, 1):
        rock(pale(), (17, 12, 15), (128 + side * 27, -30, 66), 5, 0.12)
        tube(pale(), [(128 + side * 38, -26, 74), (128 + side * 42, -30, 46), (128 + side * 25, -34, 22)], 6, 4)
    rock(pale(), (34, 13, 9), (128, -33, 62), 6, 0.08)
    rock(dark(), (31, 8, 15), (128, -30, 45), 2, 0.04)
    teeth([(100 + i * 7, 58 - abs(i - 4)) for i in range(9)], True, -44, 12, 2.5)
    _jaw(128, 34)


def _jaw(x, z):
    rock(pale(), (33, 13, 10), (x, -33, z - 5), 7, 0.1)
    teeth([(x - 25 + i * 7, z + 1 + abs(i - 3.5)) for i in range(8)], False, -44, 9, 2.2)
    for side in (-1, 1):
        horn((x + side * 21, -40, z - 8), (x + side * 28, -44, z - 18), (x + side * 16, -45, z - 29), 4.5)
    vein([(x - 18, -45, z - 8), (x, -47, z - 12), (x + 18, -45, z - 8)], 2)


def alienmaw():
    """The mouth when it is open, and what is in it: 96x80 from the cheeks down."""
    rock(dark(), (33, 8, 31), (48, 4, 42), 2, 0.04)
    rock(plain("throat", "#501018", 0.4), (22, 5, 20), (48, -4, 42), 3, 0.1)
    rock(bead("#ff7030", 2.6), (10, 6, 10), (48, -10, 44), 3, 0.06)
    for i in range(6):
        angle = i * math.tau / 6 + 0.4
        vein([(48 + 9 * math.cos(angle), -12, 44 + 9 * math.sin(angle)), (48 + 25 * math.cos(angle), -9, 42 + 24 * math.sin(angle))], 2.4)
    teeth([(20 + i * 7, 74 - abs(i - 4)) for i in range(9)], True, -14, 13, 2.5)
    for side in (-1, 1):
        tube(pale(), [(48 + side * 38, 4, 80), (48 + side * 41, 0, 46), (48 + side * 26, -4, 18)], 6, 4)
    rock(pale(), (32, 12, 9), (48, -4, 11), 7, 0.1)
    teeth([(23 + i * 7, 17 + abs(i - 3.5)) for i in range(8)], False, -14, 10, 2.2)


def build(name, _):
    globals()[name]()
