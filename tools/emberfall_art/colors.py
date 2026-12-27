"""The colours of the game.

The Mega Drive has eight levels a channel: 0, 52, 87, 116, 144, 172, 206 and 255
(the measured output that `rivet-assets` rounds to). Every colour here is the
only one of its palette that rounds to its Mega Drive colour, so both consoles
draw the same pixels, and the Super Nintendo shows a finer shade of them.
`check.py` makes sure of it.
"""

from homes import FROSTED, SOOTED
from moonlight import MOONLIT, SUNNY
from pallor import PALLID

COLORS = {
    # Shared by everything.
    "ink": (18, 12, 24),
    # Windows.
    "paper": (44, 60, 148),
    "deep": (22, 24, 86),
    "sky": (116, 208, 246),
    # Leaves and grass.
    "g0": (12, 38, 52),
    "g1": (16, 74, 56),
    "g2": (42, 110, 54),
    "g3": (80, 146, 58),
    "g4": (124, 176, 66),
    "g5": (186, 208, 92),
    # Earth and bark.
    "t0": (72, 38, 40),
    "t1": (110, 72, 48),
    "p1": (150, 108, 72),
    "p2": (194, 148, 98),
    "p3": (230, 186, 134),
    # Flowers.
    "fw": (252, 246, 224),
    # Water.
    "w1": (36, 84, 150),
    "w2": (56, 122, 186),
    "w3": (112, 176, 218),
    # Stone.
    "s1": (84, 80, 104),
    "s2": (122, 118, 134),
    "s3": (166, 160, 164),
    "s4": (212, 204, 190),
    # Roofs.
    "r0": (88, 24, 46),
    "r1": (144, 44, 48),
    "r2": (196, 80, 56),
    "r3": (236, 134, 82),
    # People.
    "skin": (252, 206, 160),
    "tan": (212, 148, 112),
    "brown": (146, 88, 56),
    "dark": (84, 48, 48),
    "gold": (252, 208, 88),
    "white": (250, 248, 240),
    "steel": (168, 176, 204),
    "iron": (88, 92, 140),
    "red": (214, 60, 60),
    "wine": (126, 28, 58),
    "blue": (62, 116, 212),
    "navy": (36, 50, 124),
    "green": (98, 178, 78),
    "pine": (28, 92, 62),
    # Fire.
    "ember": (246, 134, 44),
    # The slime, the bat and the wolf.
    "l1": (16, 88, 58),
    "l2": (62, 176, 62),
    "l3": (140, 218, 88),
    "l4": (232, 252, 186),
    "v0": (46, 22, 72),
    "v1": (86, 46, 118),
    "v2": (138, 80, 168),
    "v3": (194, 140, 206),
    "f0": (54, 40, 52),
    "f1": (92, 82, 92),
    "f2": (144, 130, 122),
    "f3": (206, 194, 174),
    # The wyrm.
    "x0": (62, 12, 38),
    "x1": (118, 24, 44),
    "x2": (176, 48, 44),
    "x3": (222, 92, 48),
    "x4": (250, 160, 86),
    # Evening, and mist between trees.
    "h0": (48, 56, 128),
    "h1": (92, 84, 160),
    "h2": (168, 112, 172),
    "h3": (240, 160, 152),
    "h4": (252, 216, 172),
    "m1": (56, 48, 96),
    "m2": (118, 88, 146),
    "n0": (10, 22, 40),
    "n1": (30, 86, 92),
    "n2": (90, 144, 118),
    # The cave.
    "c0": (24, 18, 48),
    "c1": (56, 40, 72),
    "c2": (88, 64, 92),
    "c3": (122, 92, 112),
    "c4": (164, 132, 134),
    "c5": (210, 178, 156),
    # Crystals.
    "k1": (40, 70, 146),
    "k2": (60, 140, 208),
    "k3": (140, 216, 240),
    # The carpet of the castle: `wine` is brown on a Mega Drive.
    "claret": (134, 24, 50),
    # Snow and what lies in its shade, the sea in the north and ice.
    "z0": (44, 60, 116),
    "z1": (78, 104, 164),
    "z2": (120, 154, 204),
    "z3": (166, 194, 234),
    "z4": (206, 226, 246),
    "z5": (240, 248, 255),
    "y1": (18, 42, 84),
    "y2": (30, 80, 146),
    "i1": (142, 216, 238),
    # Firs in the snow, and grey rock.
    "e1": (16, 44, 52),
    "e2": (32, 84, 80),
    "j1": (70, 74, 98),
    "j2": (118, 122, 146),
    # The map of the world: parchment and ink, and washes of water and grass.
    "o0": (60, 32, 22),
    "o1": (108, 66, 46),
    "o2": (150, 106, 66),
    "o3": (178, 138, 86),
    "o4": (206, 168, 114),
    "o5": (222, 194, 146),
    "o6": (240, 220, 174),
    "o7": (252, 240, 208),
    "b1": (118, 144, 148),
    "b2": (172, 184, 172),
    "d1": (116, 120, 64),
    "d2": (164, 166, 98),
    # Lights in the northern sky.
    "a1": (30, 104, 116),
    "a2": (66, 170, 140),
    "a3": (150, 230, 172),
    # The glass of Brightholm.
    "q0": (18, 44, 82),
    "q1": (30, 88, 124),
    "q2": (52, 148, 170),
    "q3": (112, 208, 204),
    "q4": (196, 248, 232),
    # Its white stone, from the shade into the sun, and its flowers.
    "u0": (80, 64, 110),
    "u1": (124, 104, 146),
    "u2": (174, 146, 172),
    "u3": (212, 184, 180),
    "u4": (240, 214, 188),
    "u5": (254, 246, 222),
    "co": (240, 114, 104),
    # Low Harbour: stone that was the bottom of the sea, and the light down there.
    "lo0": (14, 34, 46),
    "lo1": (24, 62, 76),
    "lo2": (44, 98, 104),
    "lo3": (84, 140, 136),
    "lo4": (140, 186, 170),
    "lo5": (206, 226, 200),
    # The land at night.
    **MOONLIT,
    **SUNNY,
    **PALLID,
    # The houses of other cities.
    **SOOTED,
    **FROSTED,
}
