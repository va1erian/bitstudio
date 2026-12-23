"""The monsters of the meadows and the woods, facing right."""

import numpy as np

from core import INDEX, grid, noise, paste, shift
from sculpt import canvas, ellipse, finish, fur, part, polygon, smooth, tube

EYES = {"k": "ink", "y": "gold", "w": "l4", "f": "white", "r": "red", "v": "v0", "d": "ink", "o": "ember", "2": "l2", "W": "white"}


def slime():
    """A drop of green jelly: the light goes in above and comes out below."""
    size = (48, 40)
    out = canvas(size)
    body = smooth(size, [(3, 36), (4, 26), (10, 15), (19, 8), (25, 2), (30, 9), (39, 16), (44, 27), (45, 36), (36, 38), (24, 38), (11, 38)])
    rows, columns = np.indices(body.shape)
    through = np.clip(1 - np.hypot((columns - 33) / 17, (rows - 32) / 12), 0, 1) * 0.55
    part(out, body, "l1 l2 l3 l4", -0.12, through)
    heart = ellipse(size, 24, 26, 11, 7)
    part(out, heart, "l1 l2 l3", 0.0, through * 0.8, 2.0, 0)
    glint = grid(["...www..", ".wwwwww.", "wwww....", "www.....", "ww......", "w......."], EYES)
    paste(out, glint, 12, 13)
    paste(out, grid([".ww", "www", "ww."], EYES), 8, 24)
    paste(out, grid(["ww", "ww"], EYES), 26, 9)
    for x, y in ((34, 22), (37, 27), (12, 32), (18, 34)):
        paste(out, grid([".w.", "w.3", ".33"], {**EYES, "3": "l3"}), x, y)
    eye = grid(["kk....", "wkkk..", "wwwkkk", "wwykkw", ".wwwww", "..www."], EYES)
    paste(out, eye, 19, 18)
    paste(out, eye[:, ::-1], 31, 18)
    mouth = grid(["k............k", "kk.........kkk", "dkkfkkkkkfkkk.", ".dkffkkkffkkd.", "..dkkkkkkkkd..", "...dddddddd..."], EYES)
    paste(out, mouth, 21, 27)
    return finish(out)


BAT = "v0 v0 v1 v1 v2 v2 v3"


def wing(out, size, side):
    """One wing of the bat: skin between long fingers."""
    skin = [(23, 22), (17, 12), (8, 4), (3, 14), (1, 27), (6, 23), (9, 30), (13, 25), (17, 33), (20, 27)]
    fingers = [[(8, 4), (3, 14), (1, 26)], [(8, 4), (7, 16), (9, 29)], [(8, 4), (13, 16), (17, 32)]]
    if side:
        skin = [(47 - x, y - 1) for x, y in skin]
        fingers = [[(47 - x, y - 1) for x, y in f] for f in fingers]
    part(out, polygon(size, skin), "v0 v0 v1 v1 v1", 0.05)
    for finger in fingers:
        mask = tube(size, [(x, y, 1.0) for x, y in finger])
        out[mask & (out > 0)] = INDEX["v2"]
        out[shift(mask, 1, 1) & ~mask & (out > 0)] = INDEX["v0"]
    arm = [(23, 21, 2.2), (16, 11, 2.0), (8, 4, 1.4)]
    arm = [(47 - x, y - 1, r) for x, y, r in arm] if side else arm
    part(out, tube(size, arm), "v0 v1 v2 v3")


def bat():
    """A bat with spread wings, mouth open."""
    size = (48, 40)
    out = canvas(size)
    wing(out, size, False)
    wing(out, size, True)
    for points in ([(19, 15), (17, 4), (24, 12)], [(29, 15), (33, 4), (25, 12)]):
        part(out, polygon(size, points), "v0 v1 v2 v2")
    for x in (21, 27):
        part(out, tube(size, [(x, 32, 1.5), (x + 1, 37, 1.2)]), "v0 v1 v2")
        paste(out, grid(["f.f.f", "k.k.k"], EYES), x - 2, 37)
    body = ellipse(size, 24.5, 22, 8.5, 12)
    part(out, body, BAT, 0.0, fur(size, 5, 0.42))
    chest = ellipse(size, 25, 28, 4.5, 5)
    part(out, chest & body, "v1 v2 v3 v3", 0.1, fur(size, 8, 0.3))
    eye = grid(["k....", "yk...", "yykk.", "kyyk.", ".kk.."], EYES)
    paste(out, eye, 19, 14)
    paste(out, eye[:, ::-1], 27, 14)
    paste(out, grid(["kkkkkkkk", "kfvvvvfk", "kfvrrvfk", ".kfrrfk.", "..kkkk.."], {**EYES, "r": "v1"}), 21, 20)
    return finish(out)


WOLF = "f0 f0 f1 f1 f2 f2 f3"


def leg(out, size, points, paw, tone):
    """A leg of the wolf with its paw."""
    part(out, tube(size, points), WOLF, tone, fur(size, paw[0], 0.25, 0))
    x, y = paw
    part(out, ellipse(size, x, y, 4.6, 2.6), "f0 f1 f2 f3", tone)
    paste(out, grid(["f.f.f", "k.k.k"], EYES), int(x), int(y) + 1)


def wolf():
    """A wolf about to spring, with bared teeth."""
    size = (64, 48)
    out = canvas(size)
    tail = [(13, 23, 2.5), (6, 18, 4.4), (4, 10, 3.8), (8, 3, 1)]
    part(out, tube(size, tail), WOLF, -0.05, fur(size, 11, 0.4))
    leg(out, size, [(19, 26, 5), (21, 35, 3), (17, 40, 2.4), (20, 44, 2.2)], (23, 44), -0.25)
    leg(out, size, [(42, 28, 5), (47, 36, 3.2), (46, 43, 2.4)], (50, 44), -0.25)
    body = smooth(size, [(10, 25), (15, 16), (26, 15), (37, 11), (48, 15), (48, 28), (41, 35), (30, 31), (20, 32), (12, 32)])
    part(out, body, WOLF, 0.0, fur(size, 12, 0.42))
    leg(out, size, [(14, 26, 6.5), (11, 34, 3.6), (6, 39, 2.6), (9, 44, 2.4)], (12, 44.5), 0.02)
    leg(out, size, [(39, 27, 6), (38, 36, 3.6), (36, 43, 2.6)], (39, 44.5), 0.02)
    # The mane stands up along the neck.
    mane = [(25, 16), (27, 8), (31, 12), (33, 4), (37, 9), (41, 2), (44, 8), (50, 6), (51, 22), (46, 31), (43, 25), (39, 31), (36, 23), (31, 25), (31, 18)]
    part(out, polygon(size, mane), WOLF, 0.02, fur(size, 13, 0.5))
    for points in ([(43, 11), (41, 1), (48, 8)], [(48, 10), (50, 0), (54, 9)]):
        part(out, polygon(size, points), "f0 f1 f2")
    jaw = smooth(size, [(47, 22), (55, 25), (60, 27), (57, 30), (50, 29), (45, 26)])
    part(out, jaw, "f0 f1 f2 f3", -0.1)
    skull = smooth(size, [(42, 14), (46, 8), (53, 9), (58, 14), (63, 17), (62, 21), (55, 22), (49, 23), (44, 21)])
    part(out, skull, WOLF, 0.06, fur(size, 14, 0.3))
    mouth = grid(["fkfkfkfkfkf", "kfvfvfvfvfk", ".kvvvvvvvk.", "..fkfkfkf..", "..kfkfkfk.."], {**EYES, "v": "f0"})
    paste(out, mouth, 50, 21)
    paste(out, grid(["kk", "kk"], EYES), 61, 16)
    paste(out, grid(["kkk..", "kyykk", ".kyyk", "..kk."], EYES), 50, 12)
    out[13, 44:49] = INDEX["f0"]
    return finish(out)


def wisp():
    """A spirit of fire with an old grudge."""
    size = (48, 56)
    out = canvas(size)
    rows, columns = np.indices((56, 48)).astype(float)
    lick = noise(64, 8, 31)[:56, :48] * 0.6 + noise(64, 4, 32)[:56, :48] * 0.4
    sway = np.sin(rows * 0.2 + 0.6) * (40 - rows) * 0.12
    reach = np.where(rows < 36, 3 + (rows / 36) ** 1.2 * 17, np.sqrt(np.clip(1 - ((rows - 36) / 19) ** 2, 0, 1)) * 20)
    far = np.abs(columns - 24 - np.where(rows < 40, sway, 0)) / np.maximum(reach, 0.5)
    heat = 1.18 - far + (lick - 0.5) * 0.95 - np.clip((30 - rows) / 30, 0, 1) * 0.35
    for least, color in ((0.18, "wine"), (0.27, "red"), (0.45, "ember"), (0.70, "gold"), (0.98, "white")):
        out[heat > least] = INDEX[color]
    # Its face is darker than the fire around it.
    for x in (15, 29):
        socket = polygon(size, [(x - 1, 27), (x + 6, 31 if x == 15 else 27), (x + 6, 36), (x + 1, 37), (x - 2, 33)] if x == 15 else [(x - 1, 31), (x + 7, 27), (x + 8, 33), (x + 4, 37), (x - 1, 36)])
        out[socket] = INDEX["wine"]
        inner = socket & shift(socket, 1, 1) & shift(socket, -1, -1)
        out[inner] = INDEX["ink"]
        paste(out, grid(["Wy", "Wy"], EYES), x + 2, 32)
    mouth = polygon(size, [(14, 42), (20, 41), (24, 43), (28, 41), (35, 41), (31, 49), (24, 52), (18, 49)])
    out[mouth] = INDEX["wine"]
    out[mouth & shift(mouth, 1, 1) & shift(mouth, -1, -1)] = INDEX["ink"]
    paste(out, grid(["W...W...W", "Wy..Wy.WW", ".........", "..W...W..", "..WW.WW.."], EYES), 20, 43)
    return out
