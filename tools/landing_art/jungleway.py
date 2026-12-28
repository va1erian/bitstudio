"""How the places of the jungle are built: see `ways.py`."""

from terrain import DEADLY, SOLID, Land


def _swamp(land: Land, x: int, wide: int):
    for i in range(0, wide, 8):
        land.put("swamp", x + i, 25, wide=min(8, wide - i))
    land.mark(x, 25, wide, 3, DEADLY)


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
    _swamp(land, 0, 320)
    land.ground(0, 21, 46, "moss", left=False)
    for x, y in ((49, 19), (57, 16), (49, 12), (65, 19), (73, 17)):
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
    for x, y in ((225, 19), (233, 16), (241, 19)):
        land.plank(x, y, 6, "log")
    land.ground(249, 17, 32, "moss", right=False)
    _ruin(land, 268, 17)
    land.slope(281, 17, "mossdown", 8, False)
    land.ground(289, 21, 31, "moss", left=False, right=False)
    _plants(land, ((16, 21, "fern"), (38, 21, "skull"), (86, 17, "fern"), (95, 17, "skull"), (170, 21, "fern"),
                   (183, 21, "fern"), (214, 21, "skull"), (252, 17, "fern"), (300, 21, "idol"), (310, 21, "fern")))
    return land


def falls() -> Land:
    """Up beside the falling water, and down again."""
    land = Land(288, 40)
    for x in range(0, 288, 8):
        land.put("swamp", x, 37, wide=8)
    land.mark(0, 37, 288, 3, DEADLY)
    _trees(land, ((8, 32), (238, 32), (270, 32)))
    land.ground(0, 32, 34, "moss", left=False)
    _ruin(land, 26, 32)
    for x, y, wide in ((37, 28, 6), (46, 24, 6), (38, 20, 6), (47, 16, 12)):
        land.plank(x, y, wide, "log")
    land.ground(62, 16, 30, "moss")
    _ruin(land, 78, 16)
    for x, y, wide in ((95, 18, 6), (104, 21, 6), (113, 18, 6), (122, 14, 12), (106, 12, 6)):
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
    return land


def pool() -> Land:
    """Where the worm lives: islands of stone and logs."""
    land = Land(56)
    _trees(land, ((2, 20), (48, 20)), 0.5)
    _swamp(land, 0, 56)
    land.ground(0, 20, 13, "moss", left=False)
    land.plank(16, 16, 6, "log")
    land.ground(22, 21, 12, "moss")
    land.plank(34, 16, 6, "log")
    land.ground(43, 20, 13, "moss", right=False)
    _plants(land, ((4, 20, "fern"), (50, 20, "skull")))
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
