"""The golem, the bandit and the wyrm, facing right."""

import numpy as np

import bandit as walker
from core import INDEX, grid, noise, paste, shift
from relief import lit
from sculpt import canvas, ellipse, finish, fur, part, polygon, smooth, tube

ROCK = "c1 c1 c2 c2 c3 c4 c5"
KEY = {
    **walker.KEY, "k": "ink", "0": "c0", "1": "c1", "2": "c2", "3": "c3", "4": "c4", "5": "c5", "a": "k1", "e": "k2", "c": "k3",
    "x": "x0", "q": "x1", "p": "x2", "f": "x3", "h": "x4",
}


def stone(out, size, points, tone=0.0, seed=1):
    """A block of the golem, chipped and worn."""
    rough = (noise(64, 4, seed)[: size[1], : size[0]] - 0.5) * 0.35
    part(out, polygon(size, points), ROCK, tone, rough)


def golem():
    """Blocks of the cave, held together by its crystals."""
    size = (64, 64)
    out = canvas(size)
    # The far arm and leg.
    stone(out, size, [(47, 20), (56, 21), (59, 31), (55, 37), (48, 33)], -0.2, 2)
    stone(out, size, [(50, 36), (58, 34), (63, 42), (61, 51), (53, 53), (48, 45)], -0.16, 3)
    stone(out, size, [(36, 44), (47, 43), (49, 53), (39, 55)], -0.2, 4)
    stone(out, size, [(37, 54), (50, 53), (55, 62), (37, 62)], -0.16, 5)
    # Legs and body.
    stone(out, size, [(15, 43), (29, 44), (28, 54), (15, 54)], -0.05, 6)
    stone(out, size, [(12, 53), (29, 53), (33, 62), (11, 62)], 0.02, 7)
    stone(out, size, [(16, 34), (46, 34), (44, 46), (32, 49), (18, 46)], -0.08, 8)
    stone(out, size, [(14, 15), (30, 10), (49, 14), (54, 24), (47, 37), (32, 41), (17, 36), (10, 25)], 0.04, 9)
    # The heart shines through a crack.
    heart = polygon(size, [(29, 21), (35, 18), (40, 23), (38, 31), (32, 34), (28, 28)])
    part(out, heart, "k1 k2 k2 k3 k3 white", 0.1)
    for line in ([(28, 24, 0.7), (22, 21, 0.7), (18, 24, 0.7)], [(39, 28, 0.7), (45, 30, 0.7), (47, 27, 0.7)], [(33, 34, 0.7), (31, 39, 0.7)]):
        out[tube(size, line)] = INDEX["k2"]
    # The head sits low between the shoulders.
    stone(out, size, [(28, 3), (39, 1), (47, 6), (47, 15), (40, 19), (30, 17), (25, 11)], 0.08, 10)
    stone(out, size, [(27, 6), (40, 5), (49, 8), (48, 11), (28, 10)], 0.12, 11)
    paste(out, grid(["kkkkkkkkkkkkkk", "kccekkkkkkccek", ".kckk....kkck."], KEY), 32, 10)
    paste(out, grid(["k.kk.k.kk", ".k..k.k.."], KEY), 34, 15)
    # The near arm hangs in front.
    stone(out, size, [(5, 14), (17, 11), (22, 19), (18, 28), (7, 28), (2, 21)], 0.1, 12)
    stone(out, size, [(6, 28), (16, 28), (17, 38), (7, 39)], 0.0, 13)
    stone(out, size, [(2, 38), (18, 37), (23, 46), (20, 55), (7, 57), (0, 49)], 0.08, 14)
    for x in (6, 11, 16):
        out[50:55, x] = INDEX["c1"]
    # Crystals grow on its back and shoulder.
    for points in ([(9, 14), (6, 4), (12, 12)], [(13, 13), (14, 0), (18, 13)], [(19, 14), (23, 5), (24, 13)], [(50, 16), (55, 8), (55, 19)]):
        part(out, polygon(size, points), "k1 k2 k3 white", 0.12)
    return finish(out)


COAT = "dark dark brown brown tan"


def bandit():
    """The man on the bridge, with two knives."""
    size = (48, 64)
    out = canvas(size)
    # A torn cloak behind him.
    cloak = [(12, 22), (32, 20), (36, 34), (35, 46), (31, 44), (28, 48), (23, 44), (17, 47), (13, 45), (6, 50), (8, 36)]
    part(out, polygon(size, cloak), "wine wine wine red", -0.05, fur(size, 3, 0.12, 0))
    # Legs: trousers tucked into boots.
    for line, tone in (([(27, 40, 5), (32, 47, 4.2), (33, 54, 3.4)], -0.12), ([(19, 40, 5.4), (15, 47, 4.6), (14, 54, 3.6)], 0.05)):
        part(out, tube(size, line), "navy navy iron iron steel", tone + 0.12)
    for points, tone in (([(29, 50), (37, 50), (37, 58), (44, 61), (43, 63), (30, 63)], -0.1), ([(9, 50), (18, 50), (18, 58), (25, 61), (24, 63), (10, 63)], 0.05)):
        part(out, polygon(size, points), "dark brown tan", tone)
    for x, y in ((29, 50), (10, 50)):
        out[y : y + 2, x : x + 8] = INDEX["tan"]
    # The coat, open over a shirt, with a sash and a belt across.
    coat = smooth(size, [(13, 22), (22, 19), (32, 21), (34, 30), (31, 38), (34, 46), (24, 45), (12, 46), (14, 37), (11, 30)])
    part(out, coat, COAT, 0.05)
    shirt = polygon(size, [(23, 21), (31, 21), (31, 30), (27, 36), (24, 30)])
    part(out, shirt, "tan tan white white")
    strap = tube(size, [(15, 23, 1.6), (23, 30, 1.6), (31, 37, 1.6)])
    part(out, strap, "dark brown tan")
    sash = smooth(size, [(12, 36), (22, 38), (33, 36), (33, 41), (22, 42), (12, 41)])
    part(out, sash, "wine wine red red", 0.1)
    part(out, polygon(size, [(14, 40), (19, 41), (18, 51), (13, 49)]), "wine red red", 0.05)
    paste(out, grid(["kkkkk", "kywyk", "kybbk", "kkkkk"], KEY), 22, 37)
    # The far arm holds its knife low, the near one is raised.
    part(out, tube(size, [(32, 24, 4), (38, 30, 3.4), (40, 35, 2.8)]), COAT, -0.1)
    knife(out, (41, 37), 1)
    part(out, tube(size, [(13, 25, 4.8), (7, 31, 4), (6, 37, 3.2)]), COAT, 0.1)
    part(out, tube(size, [(6, 36, 3), (13, 35, 2.6)]), COAT, 0.1)
    knife(out, (15, 34), 0)
    # The head is the one that he has on the road, turned.
    paste(out, lit(walker.head(2)[:, ::-1]), 15, 3)
    for x, y in ((12, 20), (33, 20)):
        part(out, ellipse(size, x + 1, y + 3, 4.6, 3.4), "dark brown tan", 0.15)
        out[y + 2, x] = out[y + 3, x + 3] = INDEX["gold"]
    return finish(out)


def knife(out, at, up):
    """A curved knife in a fist."""
    blade = [
        ["..........kk", "........kkwk", "......kkwwk.", "ssk.kkwwtk..", "ssskwwttk...", "ssmkttkk....", "kkkkkk......"],
        ["sskkkk......", "sssywwkkk...", "smsyttwwwkk.", "kkkkkkttwwwk", "......kkkttk", ".........kk."],
    ][up]
    x, y = at
    paste(out, grid(blade, {**KEY, "k": "iron"}), x - 1, y - 4 if not up else y - 1)


SCALES = "x0 x0 x1 x1 x2 x2 x3 x3 x4"
BELLY = "x1 brown tan gold gold white"


def scales(size, seed=0):
    """Rows of small lapped plates."""
    rows, columns = np.indices((size[1], size[0]))
    bow = (columns + rows // 3 * 2 + seed) % 4
    return np.where(rows % 3 == 0, -0.10, 0) + np.where((bow == 0) & (rows % 3 != 2), -0.10, 0.03)


def spikes(out, size, line, high, names="x0 brown tan white"):
    """Horn along a back: `line` has points with the way that they lean."""
    for x, y, dx, dy in line:
        points = [(x - 2.4, y + 1.5), (x + dx * high, y + dy * high), (x + 2.6, y + 1.5)]
        part(out, polygon(size, points), names, 0.1)


def dragon_wing(out, size, root, joint, tips, tone):
    """Leather between the fingers of a wing."""
    edge = [root, joint, tips[0]]
    for a, b in zip(tips, tips[1:]):
        edge += [((a[0] + b[0]) / 2 + (root[0] - a[0]) * 0.18, (a[1] + b[1]) / 2 + (root[1] - a[1]) * 0.18), b]
    part(out, polygon(size, edge), "x0 x0 x1 x1 x2", tone, fur(size, 6, 0.14, 0))
    for tip in tips:
        bone = tube(size, [(*joint, 1.5), ((joint[0] + tip[0]) / 2 - 1, (joint[1] + tip[1]) / 2 - 1, 1.2), (*tip, 0.7)])
        out[bone & (out > 0)] = INDEX["x3"]
        under = shift(bone, 1, 1) & ~bone & (out > 0)
        out[under] = INDEX["x0"]
    part(out, tube(size, [(*root, 3.2), (*joint, 2.0)]), "x0 x1 x2 x3 x4", tone + 0.05)
    spikes(out, size, [(joint[0], joint[1], 0.2, -1)], 6)


def wyrm():
    """The wyrm that ate the flame."""
    size = (96, 96)
    out = canvas(size)
    dragon_wing(out, size, (52, 44), (66, 8), [(93, 12), (94, 30), (84, 42), (70, 48)], -0.16)
    # The tail comes round behind.
    tail = [(26, 74, 9), (12, 66, 7), (5, 52, 5), (9, 40, 3.4), (17, 37, 1.6)]
    part(out, tube(size, tail), SCALES, -0.06, scales(size))
    part(out, polygon(size, [(14, 40), (18, 28), (27, 34), (19, 41)]), "x0 brown tan white", 0.05)
    spikes(out, size, [(4, 46, -0.9, -0.5), (3, 55, -1, -0.1), (8, 64, -0.9, 0.3)], 5)
    # The far legs, the body and its belly.
    part(out, tube(size, [(64, 62, 8), (71, 72, 5.5), (70, 84, 4.4)]), SCALES, -0.2, scales(size))
    claws(out, size, 73, 88, -0.15)
    body = smooth(size, [(14, 72), (18, 56), (32, 45), (48, 40), (62, 44), (70, 56), (66, 70), (52, 80), (34, 86), (18, 84)])
    part(out, body, SCALES, 0.02, scales(size))
    dragon_wing(out, size, (42, 46), (28, 6), [(2, 3), (1, 20), (8, 32), (20, 42)], 0.04)
    # The neck rises in a curve, its front covered with plates.
    neck = [(54, 56, 13), (66, 50, 11), (70, 38, 8.6), (64, 27, 7.4), (64, 19, 7)]
    part(out, tube(size, neck), SCALES, 0.06, scales(size, 2))
    front = [(60, 72, 6.5), (71, 59, 7), (76, 46, 4.8), (74, 36, 3.4), (70, 28, 2.6)]
    belly = tube(size, front)
    rows = np.indices(belly.shape)[0]
    part(out, belly, BELLY, 0.06, np.where(rows % 4 == 0, -0.34, 0.04))
    spikes(out, size, [(42, 41, -0.5, -1), (50, 40, -0.6, -1), (56, 36, -1, -0.8), (59, 30, -1, -0.5), (57, 23, -1, -0.4)], 7)
    # The near legs.
    part(out, tube(size, [(30, 70, 11), (24, 80, 7), (30, 87, 5)]), SCALES, 0.08, scales(size, 1))
    claws(out, size, 35, 89, 0.05)
    part(out, tube(size, [(54, 66, 8), (58, 76, 5.6), (56, 86, 4.8)]), SCALES, 0.08, scales(size, 1))
    claws(out, size, 60, 90, 0.05)
    wyrm_head(out, size, 60, 5)
    return finish(out)


def claws(out, size, x, y, tone):
    """A foot with three claws."""
    part(out, ellipse(size, x, y, 8, 4), "x0 x1 x2 x3 x4", tone)
    for step in (-3, 1, 5):
        paste(out, grid(["kwk", "kwwk", ".kbk", "..k."], KEY), x + step, y)


def wyrm_head(out, size, x, y):
    """The head: horns, a brow, long jaws and the fire behind the teeth."""
    for tip, tone in (((x - 6, y - 4), -0.15), ((x - 14, y + 3), 0.08)):
        horn = tube(size, [(x + 6, y + 9, 3), ((x + tip[0]) / 2 + 1, y + 1 + tone * 20, 2.4), (*tip, 0.8)])
        part(out, horn, "x0 brown tan white", tone)
    jaw = smooth(size, [(x + 6, y + 18), (x + 15, y + 22), (x + 26, y + 22), (x + 29, y + 26), (x + 20, y + 29), (x + 9, y + 26), (x + 3, y + 21)])
    part(out, jaw, SCALES, -0.05)
    fire = polygon(size, [(x + 12, y + 17), (x + 31, y + 16), (x + 28, y + 23), (x + 15, y + 22)])
    out[fire] = INDEX["x0"]
    inner = polygon(size, [(x + 13, y + 19), (x + 22, y + 18), (x + 26, y + 21), (x + 16, y + 22)])
    out[inner] = INDEX["x3"]
    out[inner & shift(inner, 1, 1)] = INDEX["gold"]
    skull = smooth(size, [(x + 1, y + 10), (x + 7, y + 4), (x + 15, y + 4), (x + 21, y + 9), (x + 30, y + 10), (x + 34, y + 13), (x + 33, y + 17), (x + 22, y + 18), (x + 12, y + 18), (x + 3, y + 17)])
    part(out, skull, SCALES, 0.12, scales(size, 3))
    brow = tube(size, [(x + 8, y + 6, 1.4), (x + 15, y + 7, 1.8), (x + 21, y + 10, 1.0)])
    part(out, brow, "x1 x3 x4", 0.1)
    paste(out, grid(["kkkkk.", "kyywyk", ".kykyk", "..kkk."], KEY), x + 13, y + 9)
    paste(out, grid(["kk", ".k"], KEY), x + 30, y + 11)
    for at in range(13, 32, 4):
        paste(out, grid(["www", ".w.", ".w."], KEY), x + at, y + 17)
    for at in range(16, 28, 4):
        paste(out, grid([".w.", "www"], KEY), x + at, y + 21)
    spikes(out, size, [(x + 2, y + 17, -1, 0.3), (x + 4, y + 21, -1, 0.6)], 6)


def wyrm_asleep():
    """The wyrm in its cave: rolled up, its head on its tail."""
    size = (64, 64)
    out = canvas(size)
    dragon_wing(out, size, (26, 32), (33, 4), [(56, 10), (61, 24), (55, 34), (42, 38)], -0.08)
    coil = [(50, 34, 6), (58, 44, 7.5), (50, 54, 8), (32, 57, 8), (14, 53, 8), (6, 43, 6)]
    part(out, smooth(size, [(8, 44), (14, 30), (30, 24), (46, 28), (54, 42), (46, 54), (24, 56), (10, 52)]), SCALES, 0.02, scales(size))
    part(out, tube(size, coil), SCALES, 0.05, scales(size, 1))
    under = tube(size, [(56, 49, 3), (46, 59, 3.4), (30, 62, 3.2), (14, 59, 3)])
    columns = np.indices(under.shape)[1]
    part(out, under & (out > 0), BELLY, 0.02, np.where(columns % 4 == 0, -0.3, 0))
    part(out, tube(size, [(6, 43, 5), (6, 35, 3.6), (13, 31, 2.2)]), SCALES, 0.05)
    part(out, polygon(size, [(11, 33), (12, 23), (21, 27), (16, 34)]), "x0 brown tan white", 0.05)
    spikes(out, size, [(16, 29, -0.6, -1), (24, 25, -0.4, -1), (33, 24, -0.1, -1), (42, 26, 0.3, -1)], 6)
    for tip in ((40, 22), (47, 24)):
        part(out, tube(size, [(35, 37, 2.6), (tip[0] - 2, 30, 2), (*tip, 0.8)]), "x0 brown tan white", 0.05)
    head = smooth(size, [(13, 45), (20, 40), (29, 34), (37, 35), (41, 41), (38, 47), (28, 49), (16, 50)])
    part(out, head, SCALES, 0.14, scales(size, 3))
    paste(out, grid(["k....k", ".kkkk."], KEY), 27, 41)
    paste(out, grid(["kk"], KEY), 15, 45)
    out[47, 15:33] = INDEX["ink"]
    for x in (18, 23, 28):
        paste(out, grid(["w", "w"], KEY), x, 47)
    return finish(out)
