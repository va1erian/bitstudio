"""How the places of the jungle are built: see `ways.py`."""

import numpy as np

from terrain import SEA, SOLID, TILE, Land

# The light of deep water, which becomes the darkest teal that the jungle has.
DEPTH = (0.002, 0.017, 0.019)


def _water(land: Land, pools: tuple[tuple[int, int, int], ...]):
    """Water to swim in, from a row down to the lowest, behind the banks that are there already.
    Whoever is in it leaps six rows high, so the bank on its right is no higher than that, or has a
    log before it."""
    behind = Land(land.width, land.height)
    for x, y, wide in pools:
        # The ends of the banks are not straight.
        for i in range(-1, wide + 1, 8):
            behind.put("swamp", x + i, y, wide=min(8, wide + 1 - i))
        # Deep down it is even and dark, as there are too few colours for more.
        deep = np.s_[(y + 2) * TILE:, max(x - 1, 0) * TILE:(x + wide + 1) * TILE]
        behind.light[deep] = DEPTH
        behind.there[deep] = True
        land.mark(x, y, wide, land.height - y, SEA)
    bare = behind.there & ~land.there
    land.light[bare] = behind.light[bare]
    land.there |= behind.there


def _trees(land: Land, places: tuple[tuple[int, int], ...], light=0.6):
    """Trunks from the ground up to where nobody sees them end, with vines between."""
    for x, y in places:
        for top in range(y - 8, -8, -8):
            land.put("trunk", x, top, light=light)
        land.put("roots", x - 1, y, light=light)
        land.put("vines", x + 7, 0, light=light)


def _ruin(land: Land, x: int, y: int):
    land.put("ruin", x, y)
    land.mark(x, y - 5, 6, 5, SOLID)


def _plants(land: Land, places: tuple[tuple[int, int, str], ...]):
    for x, y, name in places:
        land.put(name, x, y)


def swamp() -> Land:
    land = Land(320)
    _trees(land, ((6, 21), (30, 21), (92, 17), (118, 17), (176, 21), (210, 21), (262, 17), (296, 21)))
    land.ground(0, 21, 46, "moss", left=False)
    for x, y in ((49, 19), (57, 16), (49, 12), (65, 19), (75, 19)):
        land.plank(x, y, 6, "log")
    land.ground(81, 17, 46, "moss")
    _ruin(land, 100, 17)
    _ruin(land, 106, 17)
    _ruin(land, 103, 12)
    land.plank(114, 12, 12, "log")
    # Wide water with a raft on it.
    land.plank(150, 13, 6, "log")
    land.plank(158, 10, 6, "log")
    land.ground(166, 21, 56, "moss")
    _ruin(land, 188, 21)
    land.plank(196, 15, 12, "log")
    land.plank(210, 10, 6, "log")
    for x, y in ((225, 19), (233, 16), (243, 19)):
        land.plank(x, y, 6, "log")
    land.ground(249, 17, 32, "moss", right=False)
    _ruin(land, 268, 17)
    land.slope(281, 17, "mossdown", 8, False)
    land.ground(289, 21, 31, "moss", left=False, right=False)
    _plants(land, ((16, 21, "fern"), (38, 21, "skull"), (86, 17, "fern"), (95, 17, "skull"), (170, 21, "fern"),
                   (183, 21, "fern"), (214, 21, "skull"), (252, 17, "fern"), (300, 21, "idol"), (310, 21, "fern")))
    _water(land, ((46, 25, 35), (127, 25, 39), (222, 25, 27)))
    return land


def falls() -> Land:
    """Up beside the falling water, and down again."""
    land = Land(288, 40)
    _trees(land, ((8, 32), (238, 32), (270, 32)))
    land.ground(0, 32, 34, "moss", left=False)
    _ruin(land, 26, 32)
    for x, y, wide in ((37, 28, 6), (46, 24, 6), (38, 20, 6), (47, 16, 12), (56, 28, 6), (56, 22, 6)):
        land.plank(x, y, wide, "log")
    land.ground(62, 16, 30, "moss")
    _ruin(land, 78, 16)
    for x, y, wide in ((95, 18, 6), (104, 21, 6), (113, 18, 6), (122, 14, 12), (106, 12, 6), (132, 19, 6)):
        land.plank(x, y, wide, "log")
    land.ground(138, 14, 16, "moss")
    land.put("idol", 146, 14)
    # Stones in the water that go down in steps.
    for x, y, wide in ((157, 18, 8), (168, 22, 8), (179, 26, 8), (190, 22, 8), (201, 18, 8)):
        land.ground(x, y, wide, "moss")
    land.plank(168, 13, 6, "log")
    land.plank(190, 13, 12, "log")
    for x, y in ((212, 21), (220, 25), (212, 29), (222, 31)):
        land.plank(x, y, 6, "log")
    land.ground(230, 32, 58, "moss", right=False)
    _ruin(land, 252, 32)
    _ruin(land, 258, 32)
    _ruin(land, 258, 27)
    _plants(land, ((14, 32, "fern"), (66, 16, "fern"), (86, 16, "skull"), (140, 14, "fern"), (234, 32, "fern"), (246, 32, "skull"), (276, 32, "idol")))
    # The rocks hold the water in pools, each a little below the lower of its banks.
    _water(land, ((34, 33, 28), (92, 24, 46), (154, 20, 3), (165, 24, 3), (176, 28, 3), (187, 27, 3), (198, 23, 3), (209, 34, 21)))
    return land


def pool() -> Land:
    """Where the worm lives: islands of stone and logs."""
    land = Land(56)
    _trees(land, ((2, 20), (48, 20)), 0.5)
    land.ground(0, 20, 13, "moss", left=False)
    land.plank(16, 16, 6, "log")
    land.ground(22, 21, 12, "moss")
    land.plank(34, 16, 6, "log")
    land.ground(43, 20, 13, "moss", right=False)
    _plants(land, ((4, 20, "fern"), (50, 20, "skull")))
    _water(land, ((13, 25, 9), (34, 25, 9)))
    return land


def clearing() -> Land:
    """Where the strider waits."""
    land = Land(64)
    _trees(land, ((4, 22), (24, 22), (46, 22)), 0.45)
    land.ground(0, 22, 64, "moss", left=False, right=False)
    _plants(land, ((12, 22, "fern"), (34, 22, "skull"), (52, 22, "fern")))
    land.plank(10, 15, 6, "log")
    land.plank(48, 15, 6, "log")
    return land
