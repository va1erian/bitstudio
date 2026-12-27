"""The colours of a night without any fire, and of the first morning in the north.

Each colour of the land has one of its own here, so a picture keeps its tiles when it goes
dark, and the game has those only once. They were computed: less colour, more blue, and then
the nearest that a Mega Drive can tell from all others.
"""

MOONLIT = {
    "moon-g0": (0, 0, 87),
    "moon-g1": (17, 51, 82),
    "moon-g2": (0, 87, 87),
    "moon-g3": (42, 89, 98),
    "moon-g4": (57, 107, 110),
    "moon-g5": (87, 116, 116),
    "moon-t0": (0, 52, 116),
    "moon-t1": (52, 52, 52),
    "moon-p1": (59, 77, 104),
    "moon-p2": (87, 87, 144),
    "moon-p3": (90, 121, 149),
    "moon-fw": (104, 155, 199),
    "moon-w1": (27, 60, 126),
    "moon-w2": (52, 87, 172),
    "moon-w3": (58, 111, 175),
    "moon-ink": (11, 20, 59),
    "moon-r0": (0, 52, 52),
    "moon-r1": (87, 52, 116),
    "moon-r2": (70, 66, 97),
    "moon-r3": (86, 95, 119),
    "moon-s1": (52, 52, 87),
    "moon-s2": (53, 82, 131),
    "moon-s3": (52, 116, 144),
    "moon-s4": (88, 131, 175),
    "moon-h0": (0, 52, 144),
    "moon-h1": (52, 52, 172),
    "moon-h2": (87, 87, 172),
    "moon-h3": (87, 116, 172),
    "moon-h4": (116, 144, 172),
    "moon-m1": (52, 0, 87),
    "moon-m2": (50, 67, 131),
    "moon-n1": (0, 87, 116),
}

# Snow, ice and cold stone when the sun is on them for the first time in a hundred years. What it
# does not reach is blue, or the snow would not look white. The sea stays as it is.
SUNNY = {
    "sunny-z0": (72, 70, 112),
    "sunny-z1": (122, 112, 150),
    "sunny-z2": (216, 206, 192),
    "sunny-z3": (246, 212, 166),
    "sunny-z4": (212, 216, 246),
    "sunny-z5": (255, 250, 238),
    "sunny-y1": (46, 42, 72),
    "sunny-i1": (252, 214, 142),
    "sunny-j1": (104, 88, 96),
}


def sunny(palette):
    """A palette as it is in the first morning."""
    return " ".join(f"sunny-{name}" if f"sunny-{name}" in SUNNY else name for name in palette.split())


def moonlit(palette):
    """A palette as it is at night."""
    return " ".join(f"moon-{name}" for name in palette.split())
