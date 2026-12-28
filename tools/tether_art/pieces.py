"""The pieces of the level and of the city, for Blender. Each is as wide and high as its
picture, and its front is at y = 0. x goes right, y away and z up.

A block of the level is put together from the tiles of one piece: its edges, and between
them 4 tiles that repeat. So whatever is not at an edge has to repeat after 32 pixels."""

import math

from models import glow
from solids import box, cone, lump, material, wheel

# How far the ground reaches back behind the front of a block.
DEEP = 22


def _steel():
    return {
        "plate": material("plate", (0.30, 0.34, 0.44), 0.42, 0.15),
        "trim": material("trim", (0.50, 0.55, 0.66), 0.35, 0.15),
        "dark": material("gap", (0.035, 0.04, 0.075), 0.7),
        "warn": material("warn", (0.95, 0.42, 0.02), 0.4),
    }


def _solid(look, width, height):
    box(look, (width, DEEP, height), (width / 2, DEEP / 2 + 2, height / 2), bevel=0)


def _rivets(look, width, z):
    for x in range(4, width, 8):
        lump(look, (0.9, 0.7, 0.9), (x, -1.4, z), detail=2)


def hull(width, height):
    """Plates of 16x16 pixels, one in four a vent, with a rim around all of them."""
    look = _steel()
    _solid(look["dark"], width, height)
    for column in range(width // 16):
        # From the top down, as the blocks of the level are counted.
        for row in range(height // 16):
            x, z = column * 16 + 8, height - row * 16 - 8
            if (column + row) % 2 and row % 2:
                box(look["dark"], (14.6, 3, 14.6), (x, 1.5, z), bevel=0.4)
                for slat in (-4.5, -1.5, 1.5, 4.5):
                    box(look["plate"], (13, 3, 1.6), (x, 0.2, z + slat), (30, 0, 0), 0.2)
            else:
                box(look["plate"], (14.8, 3, 14.8), (x, 1.2, z), bevel=1.0)
                box(look["plate"], (9, 3, 9), (x, 0.4, z), bevel=0.8)
    # The ground on top, and the rim below its edge.
    box(look["trim"], (width + 8, DEEP + 3, 3.2), (width / 2, DEEP / 2, height - 1.6), bevel=1.0)
    box(look["warn"], (width + 8, 1, 1.4), (width / 2, -1.6, height - 5), bevel=0.2)
    box(look["trim"], (width + 8, 4, 3), (width / 2, 0, 1.5), bevel=0.9)
    _rivets(look["trim"], width, 1.6)
    for x in (1.4, width - 1.4):
        box(look["trim"], (2.8, 4, height), (x, 0, height / 2), bevel=0.8)


def beam(width, height):
    """A girder: two chords with a lattice between them."""
    look = _steel()
    warn = look["warn"]
    box(look["dark"], (width, 2, height - 2), (width / 2, DEEP / 2 + 6, height / 2), bevel=0)
    box(warn, (width + 8, DEEP, 4), (width / 2, DEEP / 2 - 2, height - 2), bevel=0.9)
    box(warn, (width + 8, 8, 4), (width / 2, 2, 2), bevel=0.9)
    for x in range(0, width + 1, 16):
        for way in (-1, 1):
            box(warn, (12.5, 2, 2.2), (x + 4 * way, 0, height / 2), (0, 45 * way, 0), 0.4)
    for x in (1.8, width - 1.8):
        box(look["trim"], (3.6, 5, height), (x, 0, height / 2), bevel=0.8)


def glass(width, height):
    """Smooth panes with a soft reflection; nothing to hold on to."""
    pane = glow("pane", (0.03, 0.27, 0.44), 0.32)
    foot = glow("foot", (0.02, 0.18, 0.32), 0.32)
    sheen = glow("sheen", (0.05, 0.37, 0.55), 0.32)
    gap = material("gap", (0.035, 0.04, 0.075), 0.7)
    rim = material("trim", (0.50, 0.55, 0.66), 0.35, 0.15)
    _solid(gap, width, height)
    for x in range(16, width, 32):
        box(pane, (30.6, 3, height), (x, 0.6, height / 2), bevel=0)
        # A broad and a narrow band lean over the pane, a little lighter than it. They
        # keep off its outer quarters, which the end of a block may leave out.
        box(sheen, (5, 1, height + 8), (x - 2, -0.6, height / 2), (0, 16, 0), 0)
        box(sheen, (1.6, 1, height + 8), (x + 4, -0.6, height / 2), (0, 16, 0), 0)
        box(foot, (30.6, 1, 4), (x, -1.2, 4), bevel=0)
    box(rim, (width + 8, DEEP, 2.4), (width / 2, DEEP / 2 - 1, height - 1.2), bevel=0.8)
    box(rim, (width + 8, 4, 2.4), (width / 2, 0, 1.2), bevel=0.8)
    for x in (1.2, width - 1.2):
        box(rim, (2.4, 4, height), (x, 0, height / 2), bevel=0.8)


def acid(width, height):
    """It repeats after 32 pixels as well; its surface is a little below its top."""
    slime = glow("slime", (0.16, 0.62, 0.02), 0.55)
    deep = glow("deep", (0.03, 0.20, 0.02), 0.3)
    foam = glow("foam", (0.65, 1.0, 0.15), 0.9)
    box(deep, (width + 60, 10, height - 5), (width / 2, 5, (height - 5) / 2), bevel=0)
    for x in range(-32, width + 33, 16):
        lump(slime, (9.5, 9, 4), (x, 4, height - 6))
        lump(foam, (5, 3, 1.6), (x + 1, -1, height - 3.4))
    for x in range(-32, width + 33, 32):
        for dx, z, r in ((6, 5, 1.6), (18, 3, 1.1), (25, 7, 2.0)):
            lump(foam, (r, r, r), (x + dx, -1, z), detail=2)


def reactor(width, height):
    """What the world is to be saved from: an eye in a ring of claws."""
    look = _steel()
    x, z = width / 2, height / 2
    wheel(look["dark"], 22, 10, (x, 6, z), 1.5)
    for i in range(8):
        turn = i * 45
        angle = math.radians(turn)
        at = (x + 19 * math.cos(angle), -1, z + 19 * math.sin(angle))
        box(look["trim"], (9, 6, 10), at, (0, -turn, 0), 1.2)
        box(look["warn"], (4, 6.6, 5), at, (0, -turn, 0), 0.6)
    wheel(look["plate"], 15, 8, (x, 0, z), 1.0)
    lump(glow("rage", (1.0, 0.04, 0.02), 1.3), (12, 8, 12), (x, -4, z))
    lump(glow("heat", (1.0, 0.75, 0.2), 1.6), (4.5, 4, 6), (x, -11, z))


def mast(width, height):
    """A lattice far behind the blocks, which hang from it."""
    dark = material("mast", (0.10, 0.10, 0.20), 0.6)
    for x in (2, width - 2):
        box(dark, (2.6, 2.6, height + 16), (x, 4, height / 2), bevel=0.3)
    for z in range(-16, height + 17, 16):
        for way in (-1, 1):
            box(dark, (width * 1.3, 1.6, 1.8), (width / 2, 5, z + 8), (0, 45 * way, 0), 0.2)


def lamp(width, height):
    look = _steel()
    cone(look["dark"], 3, 2, 3, (width / 2, 2, 0), sides=16)
    cone(look["trim"], 1.2, 1.0, height - 8, (width / 2, 2, 2), sides=12)
    box(look["dark"], (12, 5, 2.4), (width / 2, 2, height - 4), bevel=0.6)
    box(glow("light", (1.0, 0.8, 0.35), 1.6), (10, 4, 2), (width / 2, 1.6, height - 6), bevel=0.4)


def tank(width, height):
    look = _steel()
    cone(material("tank", (0.62, 0.20, 0.06), 0.4), 12, 12, height - 8, (width / 2, 12, 1), sides=40)
    lump(look["trim"], (12, 12, 5), (width / 2, 12, height - 7))
    for z in (5, 15):
        cone(look["dark"], 12.5, 12.5, 1.8, (width / 2, 12, z), sides=40)
    box(look["warn"], (7, 1, 5), (width / 2, -0.6, 11.5), bevel=0.3)
    cone(look["trim"], 1.6, 1.6, 8, (width / 2 + 5, 10, height - 9), sides=12)


def dish(width, height):
    look = _steel()
    box(look["dark"], (14, 10, 4), (width / 2, 6, 2), bevel=0.8)
    cone(look["trim"], 2.2, 1.6, height / 2, (width / 2, 6, 3), sides=16)
    cone(look["trim"], 2, 13, 7, (width / 2, 5, height * 0.52), (0, 42, 0), 40)
    cone(look["warn"], 0.8, 0.8, 13, (width / 2, 5, height * 0.52), (0, 42, 0), 10)


def line(width, height):
    """The line that washing hangs from. It repeats after 16 pixels."""
    rope = material("rope", (0.55, 0.50, 0.42), 0.7)
    box(rope, (width + 8, 1.2, 1.3), (width / 2, 0, height - 2), bevel=0)


def tower(width, height):
    """What a crane stands on."""
    warn = _steel()["warn"]
    for x in (3, width - 3):
        box(warn, (3.4, 3.4, height), (x, 4, height / 2), bevel=0.4)
    for z in range(0, height, 16):
        box(warn, (width - 4, 2, 2), (width / 2, 5, z + 1), bevel=0.2)
        for way in (-1, 1):
            box(warn, (width * 0.98, 1.6, 1.8), (width / 2, 6, z + 8), (0, 32 * way, 0), 0.2)


def cab(width, height):
    """Where somebody like Hitch sits."""
    look = _steel()
    box(look["dark"], (width - 6, 16, 4), (width / 2, 9, 2), bevel=0.8)
    box(look["warn"], (width - 12, 16, height - 12), (width / 2, 10, height / 2 - 1), bevel=2.0)
    box(glow("cabin", (1.0, 0.75, 0.35), 0.9), (width * 0.4, 1.4, height * 0.36), (width * 0.62, 1.2, height * 0.56), bevel=0.6)
    box(look["trim"], (width - 8, 18, 2.4), (width / 2, 10, height - 6), bevel=0.8)
    for x in (width * 0.2, width * 0.32):
        box(look["dark"], (2, 1, height * 0.36), (x, 1.4, height * 0.5), bevel=0.2)


def chimney(width, height):
    brick = material("brick", (0.36, 0.13, 0.10), 0.8)
    for z in range(0, height - 8, 4):
        box(brick, (width - 5, 9, 3.5), (width / 2, 6, z + 2), bevel=0.4)
    box(_steel()["trim"], (width - 2, 11, 3), (width / 2, 6, height - 8), bevel=0.6)
    cone(_steel()["dark"], 2.6, 2.6, 5, (width / 2, 6, height - 7), sides=16)


def poster(width, height):
    """What everybody says of the machine. It has no teeth."""
    look = _steel()
    paper = material("paper", (0.80, 0.70, 0.52), 0.8)
    ink = material("ink", (0.14, 0.05, 0.10), 0.8)
    for x in (5, width - 5):
        box(look["dark"], (2, 2, height), (x, 4, height / 2 - 2), bevel=0)
    box(paper, (width - 2, 1.4, height - 9), (width / 2, 1.6, height / 2 + 3), bevel=0.2)
    x, z = width / 2, height / 2 + 5
    lump(ink, (10, 1, 8), (x, 0.6, z))
    lump(glow("glare", (1.0, 0.10, 0.04), 0.8), (3.4, 1, 3.4), (x, -0.4, z + 2.4))
    for i in range(5):
        box(paper, (2.2, 0.8, 2.6), (x - 6 + 3 * i, -0.6, z - 3.4), (0, 45, 0), 0)
    box(ink, (width - 9, 0.8, 1.8), (x, 0.4, 7.2), bevel=0)


# ---- The city ----

def _tower(width, height, wall, rows, light, crown):
    """A tower whose windows repeat after 32 pixels, with something on its roof."""
    body = height - crown
    face = material(f"wall{wall}", wall, 0.8)
    box(face, (width, 20, body + 24), (width / 2, 11, body / 2 - 12), bevel=0.3)
    pane = glow(f"window{light}", light, 0.9)
    off = material("off", tuple(part * 0.35 for part in wall), 0.4)
    # Each window is in one tile, so that the game can put it out.
    for z in range(int(body) - 12, -16, -8):
        for x in range(4, width, 8):
            on = (x // 8 * 3 + z // 8 * 5) % 4 < rows
            box(pane if on else off, (4, 1.4, 4), (x, 0.6, z), bevel=0.2)
    return face


def spire(width, height):
    face = _tower(width, height, (0.10, 0.09, 0.22), 2, (1.0, 0.55, 0.22), 24)
    box(face, (width - 10, 14, 8), (width / 2, 11, height - 21), bevel=0.8)
    cone(face, 2, 0.6, 18, (width / 2, 10, height - 18), sides=10)


def slab(width, height):
    face = _tower(width, height, (0.07, 0.08, 0.19), 1, (0.95, 0.75, 0.35), 8)
    for x in (width * 0.25, width * 0.7):
        box(face, (8, 10, 6), (x, 10, height - 6), bevel=0.8)


def dome(width, height):
    face = _tower(width, height, (0.13, 0.08, 0.20), 2, (0.35, 0.80, 0.95), 16)
    lump(face, (width / 2 - 2, 10, 14), (width / 2, 11, height - 17))


def moon(width, height):
    """As small as it is before anybody has pulled at it."""
    pale = glow("moon", (0.80, 0.74, 0.70), 0.55)
    dim = glow("sea", (0.46, 0.40, 0.46), 0.4)
    x, z = width / 2, height / 2
    lump(pale, (width / 2 - 1, 6, height / 2 - 1), (x, 6, z), detail=4)
    for dx, dz, size in ((-2.4, 2.0, 1.9), (2.2, 2.8, 1.2), (-2.8, -2.2, 1.3), (0.6, -4.0, 1.4)):
        lump(dim, (size, 1, size), (x + dx, 0.6, z + dz), detail=2)


def machine(width, height, looks=(0, 0), wakes=True):
    """The same machine from afar, above the city. Its eye looks some pixels aside, or is out."""
    dark = material("hulk", (0.08, 0.06, 0.13), 0.55)
    edge = material("edge", (0.22, 0.15, 0.28), 0.5)
    rage = glow("rage", (1.0, 0.05, 0.03), 1.0) if wakes else material("out", (0.10, 0.03, 0.06), 0.3)
    x, z = width / 2, height - 46
    lump(dark, (36, 24, 36), (x, 30, z), detail=4)
    cone(edge, 44, 44, 5, (x, 30, z - 3), (0, 8, 0), 64)
    for i in range(12):
        angle = math.tau * i / 12
        box(dark, (6, 6, 9), (x + 42 * math.cos(angle), 30 + 42 * math.sin(angle), z), bevel=1.0)
    wheel(edge, 15, 6, (x, 7, z + 13), 1.0)
    lump(rage, (10, 6, 10), (x, 3, z + 13))
    if wakes:
        lump(glow("heat", (1.0, 0.75, 0.2), 1.4), (3, 3, 5), (x + looks[0], -3, z + 13 + looks[1]))
    for way in (-1, 1):
        cone(dark, 3, 1, 26, (x + 14 * way, 30, z + 30), (0, 14 * way, 0), 12)
        cone(edge, 6, 9, height, (x + 20 * way, 30, -height + z - 20), sides=20)
    cone(dark, 14, 9, height, (x, 30, -height + z - 28), sides=30)


# The size of each piece in pixels, and how it is made.
LEVEL = {
    "hull": ((96, 96), hull), "beam": ((96, 16), beam), "glass": ((96, 32), glass),
    "acid": ((96, 16), acid), "reactor": ((48, 48), reactor),
    "mast": ((16, 32), mast), "lamp": ((16, 40), lamp), "tank": ((32, 32), tank),
    "dish": ((40, 40), dish), "line": ((16, 8), line), "tower": ((32, 96), tower),
    "cab": ((48, 40), cab), "chimney": ((16, 32), chimney), "poster": ((32, 40), poster),
}
CITY = {
    "spire": ((40, 88), spire), "slab": ((48, 64), slab), "dome": ((40, 72), dome),
    "moon": ((16, 16), moon), "machine": ((112, 104), machine),
    # The last thing that it does, and then nothing.
    "looking": ((112, 104), lambda w, h: machine(w, h, (4, 5))),
    "broken": ((112, 104), lambda w, h: machine(w, h, wakes=False)),
}
PIECES = {**LEVEL, **CITY}
