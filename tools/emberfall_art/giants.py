"""The golem, the man on the bridge and the wyrm, for Blender's Python: see `beasts.py`."""

import math

from beasts import eyes, fangs
from costumes import dress
from rig import POSES, ball, group, limb, look, place, rod, scaled, web
from solids import lump


def boulder(radii, at, seed):
    """A block with a few large faces."""
    return lump(look("rock"), radii, place(at), 0.13, seed, 1, smooth=False)


def crystal(start, end, thick):
    """A crystal with five faces, which ends in a point."""
    middle = tuple(a + (b - a) * 0.62 for a, b in zip(start, end))
    for part in (rod("gem", start, middle, thick * 0.8, thick), rod("gem", middle, end, thick, 0.1)):
        for face in part.data.polygons:
            face.use_smooth = False


def golem():
    """Blocks of the cave, held together by its crystals."""
    for side in (-1, 1):
        boulder((8.4, 9.4, 6.0), (side * 10.4, 2.6, 5.4), 3 + side)
    boulder((12.0, 9.0, 7.4), (0, 0, 15.6), 11)
    boulder((18.0, 12.0, 11.0), (0, 0, 29.0), 12)
    for side in (-1, 1):
        boulder((8.0, 8.4, 7.6), (side * 20.6, 0, 34.6), 14 + side)
        boulder((9.6, 10.4, 9.6), (side * 23.6, 6.0, 15.0), 20 + side)
    # What drives it sits in its chest.
    crystal((0, 10.0, 19.0), (0, 14.4, 34.0), 4.4)
    for side in (-1, 1):
        crystal((side * 3.4, 10.4, 23.0), (side * 9.0, 13.4, 29.4), 2.1)
    with group((0, 6, 0)):
        boulder((13.6, 11.0, 10.6), (0, 0, 46.6), 25)
        boulder((14.4, 5.4, 3.4), (0, 8.0, 52.0), 26)
        boulder((10.4, 5.4, 4.0), (0, 8.0, 39.6), 27)
        for side in (-1, 1):
            ball("eye", (4.6, 2.0, 3.4), (side * 5.6, 11.0, 46.4))
            ball("rune", (2.5, 1.4, 2.1), (side * 5.6, 12.8, 46.2))
    for side, high, wide in ((-22.6, 54.0, 3.6), (-17.0, 49.0, 2.6), (-27.4, 46.4, 2.4), (22.0, 53.0, 3.6), (27.0, 46.0, 2.4)):
        crystal((side * 0.92, -2.0, 38.0), (side * 1.06, -4.0, high), wide)


def bandit_armed():
    """The bandit as he stands in the way: with two knives."""
    dress("bandit", "brawl")
    low, high = POSES["brawl"]["hands"]
    knife(low, (-7.6, 19.4, 11.0))
    knife(high, (8.4, 11.0, 25.4))
    scaled((1.9,) * 3)


def knife(hand, tip):
    """A broad knife in a fist."""
    thick = 1.6
    guard = tuple(h + (t - h) * 0.22 for h, t in zip(hand, tip))
    middle = tuple(h + (t - h) * 0.72 for h, t in zip(hand, tip))
    ball("gold", (1.5, 1.5, 1.3), guard)
    rod("steel", guard, middle, thick * 0.8, thick)
    rod("steel", middle, tip, thick, 0.1)


# ---- The wyrm ----

def trail(name, points, steps=5):
    """Balls along a line of (side, front, up, radius), close enough to be one body."""
    for (*a, r), (*b, s) in zip(points, points[1:]):
        for step in range(steps):
            part = step / steps
            radius = r + (s - r) * part
            ball(name, (radius,) * 3, tuple(p + (q - p) * part for p, q in zip(a, b)))


def spikes(points, long):
    """Horn along the back: from places, leaning back."""
    for side, front, up in points:
        rod("horn", (side, front, up), (side, front - long * 0.7, up + long), long * 0.36, 0.2)


def wyrm():
    """The wyrm that ate the flame, upright on its hind legs."""
    trail("scale", [(0, -10, 14, 12), (4, -30, 9, 8.5), (16, -43, 7, 6), (32, -46, 6, 4), (42, -38, 8, 2.4)], 6)
    rod("horn", (42, -38, 8), (47, -30, 12), 3.6, 0.2)
    ball("scale", (17, 17.5, 18), (0, -4, 23))
    ball("scale", (13, 12, 15), (0, 1, 38))
    # Plates on its belly, each over the next.
    for step in range(10):
        up = 9 + step * 4.6
        front = 9.8 - max(0, step - 3) * 0.55 - max(0, 2 - step)
        ball("plate", (11.4 - abs(step - 2.6) * 0.8, 6.0, 3.6), (0, front, up))
    for side in (-1, 1):
        ball("scale", (8.4, 11, 11.5), (side * 14, -3, 15))
        ball("scale", (7.4, 10.5, 4.8), (side * 15.6, 6, 4.8))
        for toe in (-4.4, 0, 4.4):
            rod("horn", (side * 15.6 + toe, 13.4, 4.0), (side * 15.6 + toe, 20.0, 1.0), 2.3, 0.2)
        limb("scale", (side * 11, 6, 43), (side * 15.6, 14, 35), 4.4)
        limb("scale", (side * 15.6, 14, 35), (side * 12.4, 22, 38), 3.5)
        for toe in (-2.6, 0.4, 3.4):
            rod("horn", (side * 12.4 + toe, 23, 38.6), (side * 12.0 + toe, 28.4, 36.6), 1.5, 0.2)
        wyrm_wing(side)
    trail("scale", [(0, 0, 46, 11), (0, 1, 54, 9.4), (0, 4, 62, 9.4)])
    spikes([(0, -11 - (i == 4) * 4, 58 - i * 7.6) for i in range(5)], 8.4)
    with group((0, 5, 62)):
        wyrm_head()
    scaled((0.88,) * 3)


def wyrm_wing(side):
    """Leather between an arm and three long fingers."""
    # The far one is lower, or its tip would look like a hat.
    high = 78 if side < 0 else 58
    root, joint = (side * 8, -11, 47), (side * 26, -18, high)
    tips = [(side * 50, -25, high - 8), (side * 50, -23, 45), (side * 36, -18, 28), (side * 14, -13, 31)]
    for tip, after in zip(tips, tips[1:]):
        hem = tuple((a + b) / 2 + (c - (a + b) / 2) * 0.22 for a, b, c in zip(tip, after, joint))
        web("wing", [joint, tip, hem], 1.0)
        web("wing", [joint, hem, after], 1.0)
    web("wing", [joint, tips[-1], root], 1.0)
    limb("scale", root, joint, 3.0)
    for tip in tips[:-1]:
        rod("scale", joint, tip, 2.1, 0.8)
    rod("horn", joint, (side * 27, -18, high + 9), 2.4, 0.2)


def wyrm_head(asleep=False):
    """A large round head with horns, long jaws, and fire behind the teeth. Its middle is
    the origin."""
    ball("scale", (13, 12.4, 11.4), (0, 0, 5))
    ball("scale", (9.0, 11.4, 5.8), (0, 13.4, 3.6))
    drop = 0 if asleep else 5.4
    if not asleep:
        ball("eye", (7.4, 10.4, 5.0), (0, 12.0, -1.6))
        ball("glare", (4.6, 9.0, 2.6), (0, 13.6, -3.0))
    ball("scale", (7.8, 10.6, 3.2), (0, 11.6, -1.4 - drop))
    for side in (-1, 1):
        ball("eye", (1.5, 1.2, 1.2), (side * 3.4, 23.8, 5.6))
        ball("scale", (3.0, 3.0, 2.2), (side * 3.8, 21.4, 6.6))
        fangs([(side * (7.4 - i * 1.1), 11.0 + i * 5.0, 1.0) for i in range(3)], 4.6, 1.6)
        # Horns, and a frill of spikes on the cheeks.
        rod("horn", (side * 6.6, -5.0, 13.0), (side * 10.6, -14.0, 20.0), 3.4, 2.4)
        rod("horn", (side * 10.6, -14.0, 20.0), (side * 11.0, -19.0, 29.0), 2.4, 0.2)
        for up, long in ((6, 9), (0, 8)):
            rod("horn", (side * 11.0, -3.0, up), (side * (11.0 + long * 0.7), -3.0 - long, up + 1), 2.5, 0.2)
        ball("scale", (5.4, 4.6, 2.6), (side * 7.0, 8.4, 13.2))
    if asleep:
        for side in (-1, 1):
            ball("eye", (3.6, 1.4, 1.0), (side * 7.2, 11.2, 9.2))
    else:
        eyes(6.8, 12.0, 10.4, 1.7)


def wyrm_asleep():
    """The wyrm in its cave: rolled up, its head on its tail."""
    ring = []
    for step in range(21):
        part = step / 20
        angle = math.radians(200 + part * 320)
        far = 18.5
        ring.append((far * math.cos(angle), far * 0.95 * math.sin(angle), 9.4 - part * 4.6, 11.6 - part ** 2 * 7.6))
    trail("scale", ring, 3)
    ball("scale", (15, 14, 14), (-6, -8, 13))
    side, front, up, _ = ring[-1]
    rod("horn", (side, front, up), (side - 5, front + 5, up + 1), 4.0, 0.3)
    spikes([(ring[i][0] * 1.0, ring[i][1], ring[i][2] + ring[i][3] - 1.6) for i in range(8, 17, 2)], 5.0)
    # A wing is laid over the back.
    root, tip = (-8, -14, 24), (17, -14, 41)
    for a, b in (((25, -13, 27), (21, -8, 18)), ((21, -8, 18), (9, -4, 18)), ((9, -4, 18), root)):
        web("wing", [tip, a, b], 1.0)
    limb("scale", root, tip, 2.4)
    for end in ((25, -13, 27), (21, -8, 18), (9, -4, 18)):
        rod("scale", tip, end, 1.6, 0.8)
    with group((-3, 14, 13), turn=(8, 0, 24)):
        wyrm_head(asleep=True)


BODIES = {make.__name__: make for make in (golem, bandit_armed, wyrm, wyrm_asleep)}
