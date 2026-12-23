"""The colours of the game.

The Mega Drive has eight levels a channel: 0, 52, 87, 116, 144, 172, 206 and 255
(the measured output that `rivet-assets` rounds to). Every colour here is the
only one of its palette that rounds to its Mega Drive colour, so both consoles
draw the same pixels, and the Super Nintendo shows a finer shade of them.
`check.py` makes sure of it.
"""

COLORS = {
    # Shared by everything.
    "ink": (18, 12, 24),
    # A line of a drawing, until `relief.py` gives it the colour of what it is
    # around. No palette has it, so none can be forgotten.
    "line": (255, 0, 255),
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
}
