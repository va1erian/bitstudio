"""The large machines of the army. Each is drawn on a playfield, so what moves about it is a picture
of its own: a rotor, legs, a door that opens."""

import math
import random

import bpy
from mathutils import Matrix, Vector

from solids import UNIT, box, cone, wheel
from stone import plain, rock, rough_look, tube


def hull():
    return rough_look("hull", ["#16181a", "#3a3e38", "#62624e", "#86806a"], 22, 0, 0.3, rough=0.5, metal=0.3, low=0.3, high=0.66)


def red():
    return plain("warred", "#782018", 0.5, 0.3, worn=0.9)


def steel():
    return plain("barepart", "#6c6c6c", 0.35, 0.7, worn=0.7)


def dark():
    return plain("gap", "#08080a", 0.7)


def eye(color="#ff5020", strength=2.6):
    return plain(f"eye{color}", color, 0.3, glow=strength)


def bolts(places, y, size=1.3):
    for x, z in places:
        cone(steel(), size, size * 0.8, 1.4, (x, y, z), (90, 0, 0), 10)


def bar(look, start, end, thick, thin=None):
    tube(look, [start, end], thick, thin, 12)


def stripes(left, right, z, y):
    for x in range(int(left), int(right), 9):
        box(plain("yellow", "#a87c20", 0.6, worn=0.8), (4.5, 1.6, 4), (x + 4, y, z), (0, 30, 0), 0.1)


# ---- The gunship: looks to the left ----

def gunship():
    body = hull()
    box(body, (84, 34, 30), (76, 0, 40), bevel=8, top=(0.86, 0.8))
    rock(body, (30, 18, 19), (36, 0, 38), 3, 0.05)
    glass = plain("canopy", "#28505c", 0.12, 0.4)
    rock(glass, (21, 15, 14), (30, -5, 47), 3, 0.02)
    for x, turn in ((26, 14), (40, -6)):
        box(body, (2.2, 25, 28), (x, -7, 48), (0, turn, 0), 0.6)
    box(body, (74, 14, 12), (136, 4, 47), (0, -5, 0), 4, top=(1, 0.8))
    box(red(), (17, 5, 29), (170, 4, 62), (0, 24, 0), 1.6, top=(0.6, 0.8))
    box(body, (28, 26, 4), (163, 4, 48), bevel=1.2)
    wheel(dark(), 9, 4, (174, -4, 60))
    for i in range(4):
        box(steel(), (17, 1, 2.4), (174, -7, 60), (0, 45 * i, 0), 0.2)
    box(body, (52, 24, 13), (80, 3, 62), bevel=4, top=(0.7, 0.8))
    for x in (60, 100):
        box(dark(), (11, 5, 7), (x, -9, 62), bevel=1.6)
    cone(steel(), 4, 3, 22, (80, 3, 66))
    box(steel(), (20, 8, 5), (80, 3, 79), bevel=1.5)
    # A short wing with pods, and the guns below the nose.
    box(body, (34, 30, 5), (82, -22, 33), bevel=1.6)
    for x, z in ((74, 25), (92, 25)):
        cone(red(), 7, 7, 34, (x + 13, -30, z), (0, -90, 0), bevel=1.6)
        for k in range(5):
            angle = k * math.tau / 5
            cone(dark(), 1.7, 1.7, 2, (x - 20.4, -30 + 3.8 * math.cos(angle), z + 3.8 * math.sin(angle)), (0, -90, 0), 8)
    rock(steel(), (8, 8, 7), (30, -8, 22), 1, 0.04)
    for y in (-5, -11):
        bar(steel(), (30, y - 2, 21), (6, y - 2, 15), 2.0, 1.6)
    for x in (52, 104):
        bar(steel(), (x, -12, 28), (x - 3, -16, 12), 1.7)
    bar(steel(), (32, -17, 11), (124, -17, 11), 2.0)
    box(red(), (9, 2, 16), (112, -17.6, 41), bevel=0.8)
    box(dark(), (24, 3, 17), (76, -17, 42), bevel=1.5)
    box(eye("#ff9040", 1.4), (18, 3, 3), (76, -17.8, 47), bevel=0.8)
    bolts([(56 + 8 * i, 31) for i in range(8)], -17.4, 1.0)


def _rotor(length):
    """Two blades on the mast. Seen from the side they only get longer and shorter as they turn."""
    box(steel(), (length, 9, 2.2), (80, 3, 91), (0, 0, 3), 0.4)
    box(steel(), (18, 12, 5), (80, 3, 90), bevel=1.2)


def rotora():
    _rotor(156)


def rotorb():
    _rotor(84)


# How far its nose goes down when it is fast, in degrees, and the place that it turns around.
LEAN = 6
MIDDLE = Vector((80, 0, 44))


def _leaning():
    """Turns all that is there."""
    turn = Matrix.Translation(MIDDLE / UNIT) @ Matrix.Rotation(math.radians(-LEAN), 4, "Y") @ Matrix.Translation(-MIDDLE / UNIT)
    pivot = bpy.data.objects.new("lean", None)
    parts = [part for part in bpy.context.scene.collection.objects if part.type in ("MESH", "CURVE") and part.parent is None]
    bpy.context.scene.collection.objects.link(pivot)
    for part in parts:
        part.parent = pivot
    pivot.matrix_world = turn


def gunshiplean():
    gunship()
    _leaning()


def rotorleana():
    rotora()
    _leaning()


def rotorleanb():
    rotorb()
    _leaning()


# ---- The crab: a tank that came out of the sea on six legs ----

def crab():
    body = hull()
    for i, x in enumerate((30, 52, 156, 178)):
        way = -1 if x < 100 else 1
        bar(steel(), (104 + way * 44, 0, 48), (x + way * 6, -10, 58 - i % 2 * 8), 6.5, 5)
        bar(red(), (x + way * 6, -10, 58 - i % 2 * 8), (x + way * 12, -14, 4), 6, 3)
        rock(steel(), (7.4, 8, 7.4), (x + way * 6, -11, 58 - i % 2 * 8), 1, 0.05)
        box(steel(), (17, 18, 5), (x + way * 12, -14, 2.5), bevel=1.6)
    box(body, (132, 54, 36), (104, 0, 56), bevel=11, top=(0.76, 0.7))
    box(body, (96, 44, 25), (104, 2, 83), bevel=8, top=(0.66, 0.7))
    box(red(), (138, 50, 6), (104, -2, 44), bevel=2.2)
    stripes(44, 164, 44, -28)
    for x in (62, 146):
        cone(steel(), 13, 12, 6, (x, -4, 74), bevel=1)
    # The door in the middle, behind which its heart is.
    box(dark(), (48, 6, 36), (104, -27, 62), bevel=3)
    for x in (92, 116):
        box(body, (22, 6, 31), (x, -30, 62), bevel=2)
        box(red(), (15, 2, 4), (x, -33.6, 70), bevel=0.6)
        box(red(), (15, 2, 4), (x, -33.6, 54), bevel=0.6)
    bolts([(60 + i * 5, 49) for i in range(5)] + [(130 + i * 5, 49) for i in range(5)], -27, 1.3)
    for x in (72, 136):
        box(eye(), (13, 4, 5), (x, -26.5, 62), (0, 12 if x < 100 else -12, 0), 1.6)
    for x, high in ((84, 26), (92, 34), (120, 30)):
        bar(steel(), (x, 14, 92), (x + 2, 15, 92 + high), 1.4, 0.8)
    for x in (60, 148):
        tube(steel(), [(x, 16, 84), (x, 18, 104), (x + 8, 18, 110)], 4)
    rust = random.Random(4)
    for _ in range(14):
        x = rust.uniform(44, 164)
        rock(plain("weed", "#34401c", 0.8), (3.4, 2, rust.uniform(3, 8)), (x, -27, 42), int(x), 0.5, 2)


def crabheart():
    """The door when it is open."""
    box(dark(), (46, 4, 34), (24, 0, 20), bevel=3)
    box(hull(), (48, 4, 40), (24, 4, 20), bevel=2)
    for x in (4, 44):
        box(hull(), (7, 9, 31), (x, -4, 20), bevel=2)
    rock(eye("#ff7028", 3.2), (11, 6, 11), (24, -4, 20), 2, 0.05)
    for i in range(6):
        angle = i * math.tau / 6
        bar(steel(), (24 + 12 * math.cos(angle), -5, 20 + 12 * math.sin(angle)), (24 + 19 * math.cos(angle), -3, 20 + 16 * math.sin(angle)), 2.0)


# ---- The strider: it walks over whoever is there ----

def strider():
    body = hull()
    rock(body, (58, 24, 25), (76, 0, 40), 5, 0.05)
    box(body, (92, 40, 23), (82, 2, 43), bevel=8, top=(0.8, 0.8))
    box(red(), (100, 42, 5), (80, 0, 32), bevel=2)
    for i in range(5):
        box(body, (15, 34, 7), (44 + i * 18, 2, 62 - abs(i - 2) * 3), (0, (i - 2) * 9, 0), 2)
    # The head, on the left.
    box(body, (36, 28, 22), (20, -5, 34), bevel=6, top=(0.8, 0.8))
    box(dark(), (22, 4, 9), (12, -19, 36), bevel=2)
    box(eye("#ffb040", 2.4), (16, 4, 4.5), (11, -20, 36.5), bevel=1.2)
    for z in (22, 27):
        bar(steel(), (18, -12, z), (-6, -13, z - 4), 2.2, 1.8)
    for x in (56, 108):
        rock(steel(), (13, 15, 13), (x, -14, 30), 1, 0.04)
        rock(red(), (7, 5, 7), (x, -27, 30), 1, 0.04)
    # The belly, which is soft.
    rock(eye("#ff6028", 2.6), (13, 10, 9), (82, -9, 21), 4, 0.05)
    for x in (68, 96):
        box(steel(), (6, 17, 9), (x, -8, 23), bevel=1.6)
    bar(steel(), (120, 4, 58), (138, 6, 84), 1.4, 0.6)
    bolts([(44 + i * 9, 45) for i in range(9)], -19, 1.1)


def _leg(hip, knee, foot, y, shade):
    joint = steel()
    look = hull() if shade else dark()
    bar(look, (hip[0], y, hip[1]), (knee[0], y, knee[1]), 8, 6)
    bar(joint, (hip[0] + 7, y + 4, hip[1]), (knee[0] + 7, y + 4, knee[1]), 2.4)
    rock(red() if shade else joint, (9.5, 10, 9.5), (knee[0], y, knee[1]), 1, 0.05)
    bar(look, (knee[0], y, knee[1]), (foot[0], y, foot[1] + 9), 6.5, 4.5)
    box(joint, (15, 14, 12), (foot[0], y, foot[1] + 11), bevel=3)
    box(look, (33, 26, 8), (foot[0], y, foot[1] + 4), bevel=2.4, top=(0.7, 0.7))


def stridea():
    """One leg ahead of the other."""
    _leg((108, 104), (128, 60), (112, 0), 14, False)
    _leg((56, 104), (28, 62), (30, 0), -14, True)


def strideb():
    """They pass each other, and one is in the air."""
    _leg((108, 104), (104, 58), (70, 14), 14, False)
    _leg((56, 104), (44, 58), (72, 0), -14, True)


# ---- The warden: what guards the works ----

def warden():
    """Its trunk, with a cannon for one arm and a press for the other."""
    body = hull()
    box(body, (56, 38, 40), (64, 0, 34), bevel=8, top=(1.25, 1))
    box(red(), (34, 6, 20), (62, -20, 38), bevel=3, top=(1.2, 1))
    rock(eye("#ff8030", 3.0), (6.5, 4, 6.5), (62, -23, 38), 1, 0.04)
    box(body, (25, 24, 18), (58, -4, 64), bevel=5, top=(0.8, 0.8))
    box(eye("#ff3820", 3.0), (15, 3, 3), (54, -16, 65), bevel=0.8)
    for x in (52, 76):
        bar(steel(), (x + 6, 8, 58), (x + 10, 12, 78), 3.2, 2.6)
    for x in (28, 100):
        rock(body, (17, 17, 15), (x, -2, 52), 2, 0.05)
        box(red(), (25, 25, 5), (x, -3, 61), bevel=2)
    # The cannon, towards the left.
    bar(steel(), (26, -8, 46), (22, -12, 30), 6.5)
    cone(body, 11, 10, 26, (36, -14, 27), (0, -90, 0), bevel=1.6)
    cone(steel(), 7, 7, 20, (12, -14, 27), (0, -90, 0), bevel=0.8)
    cone(dark(), 5, 5, 2, (-7.6, -14, 27), (0, -90, 0))
    # The press.
    bar(steel(), (102, -8, 46), (110, -12, 26), 6.5)
    box(body, (31, 30, 25), (108, -12, 15), bevel=4)
    for x in (98, 108, 118):
        box(steel(), (6.5, 32, 10), (x, -13, 2), bevel=1.4)
    stripes(94, 121, 20, -28)
    bolts([(44 + i * 9, 20) for i in range(5)], -19.4, 1.2)


def wardenstand():
    box(steel(), (37, 26, 12), (64, 0, 44), bevel=3)
    for way in (-1, 1):
        hip, knee, foot = 64 + way * 14, 64 + way * 27, 64 + way * 29
        bar(hull(), (hip, -2, 42), (knee, -9, 24), 9, 8)
        rock(red(), (9.6, 9, 9), (knee, -13, 25), 1, 0.05)
        box(hull(), (19, 21, 22), (foot, -6, 15), bevel=4, top=(0.8, 0.8))
        box(steel(), (29, 34, 7), (foot - 2, -8, 3.5), bevel=2)


def wardencrouch():
    """Before and after a leap."""
    box(steel(), (37, 26, 12), (64, 0, 32), bevel=3)
    for way in (-1, 1):
        bar(hull(), (64 + way * 14, -2, 30), (64 + way * 36, -9, 26), 9, 8)
        rock(red(), (9.6, 9, 9), (64 + way * 37, -13, 26), 1, 0.05)
        box(hull(), (19, 21, 18), (64 + way * 32, -6, 13), bevel=4, top=(0.8, 0.8))
        box(steel(), (29, 34, 7), (62 + way * 32, -8, 3.5), bevel=2)


def build(name, _):
    globals()[name]()
