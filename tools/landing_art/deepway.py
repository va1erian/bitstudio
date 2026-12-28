"""How the laboratory and the nest are built: see `ways.py`."""

from terrain import AIR, DEADLY, PLANK, SOLID, Land


def _desk(land: Land, x: int, y: int):
    land.put("desk", x, y)
    land.mark(x, y - 3, 8, 1, PLANK)


def _tubes(land: Land, y: int, whole: tuple[int, ...], broken: tuple[int, ...]):
    for x in whole:
        land.put("tube", x, y, light=0.85)
    for x in broken:
        land.put("broken", x, y, light=0.85)


def ward() -> Land:
    """White tiles, and the farther one goes, the more grows on them."""
    land = Land(320)
    for x, y in ((0, 22), (150, 18)):
        land.put("door", x + 2, y, light=0.8)
    _tubes(land, 22, (14, 20, 26, 60), (32, 66, 96))
    _tubes(land, 18, (134, 206), (140, 212, 218))
    land.ground(0, 22, 50, "tiles", left=False)
    _desk(land, 40, 22)
    land.ground(54, 22, 28, "tiles")
    land.plank(72, 16, 12, "shelf")
    land.ground(86, 22, 24, "tiles")
    _desk(land, 100, 22)
    land.plank(108, 17, 6, "shelf")
    land.ground(116, 18, 44, "tiles")
    land.plank(124, 12, 12, "shelf")
    land.plank(142, 12, 6, "shelf")
    for x, y in ((163, 16), (171, 13), (179, 16), (187, 19)):
        land.plank(x, y, 6, "shelf")
    land.ground(196, 18, 36, "tiles")
    land.plank(204, 12, 12, "shelf")
    land.ground(236, 22, 40, "tiles")
    _tubes(land, 22, (), (242, 262, 268))
    _desk(land, 250, 22)
    land.ground(280, 22, 40, "tiles", right=False)
    for x, y in ((86, 22), (120, 18), (142, 18), (198, 18), (214, 18), (236, 22), (256, 22), (280, 22), (296, 22), (304, 22)):
        land.put("growth", x, y, wide=min(16, 320 - x))
    for x in (54, 100, 148, 196, 228, 250, 270, 290, 306):
        land.put("drip", x, 0)
    return land


def theatre() -> Land:
    """Where the brute was made."""
    land = Land(64)
    _tubes(land, 22, (2, 58), (10, 50))
    land.ground(0, 22, 64, "tiles", left=False, right=False)
    # Up here nobody is run over.
    for x, y in ((8, 16), (16, 10), (26, 16), (34, 10), (44, 16), (52, 10)):
        land.plank(x, y, 6, "shelf")
    for x in (0, 32, 48):
        land.put("growth", x, 22)
    for x in (0, 16, 40, 56):
        land.put("drip", x, 0)
    return land


def shaft() -> Land:
    """Down, from one side to the other: each floor has its way down at the other end."""
    land = Land(40, 120)
    for floor in range(8):
        y = 12 + floor * 14
        left = floor % 2 == 1
        gap = 9
        wide = 40 - gap if floor < 7 else 40
        x = gap if left and floor < 7 else 0
        land.ground(x, y, wide, "tiles", left=x > 0, right=x == 0 and wide < 40)
        # Below each floor there is only its own height of wall.
        for row in range(y + 5, 120):
            land.there[row * 8:row * 8 + 8] = False
            land.solid[row] = AIR
        if floor % 3:
            land.put("growth", x + 6, y, wide=16)
        if 0 < floor < 7:
            land.plank(16 if left else 14, y - 6, 6, "shelf")
        if floor % 2:
            land.put("broken", 30, y, light=0.85)
        else:
            land.put("tube", 4, y, light=0.85)
        land.put("drip", 12 + floor % 3 * 8, y + 5)
    land.put("door", 33, 110)
    land.mark(0, 0, 1, 120, SOLID)
    land.mark(39, 0, 1, 104, SOLID)
    return land


def _spikes(land: Land, x: int, y: int, wide: int):
    for i in range(0, wide, 8):
        land.put("spikes", x + i, y, wide=min(8, wide - i))
    land.mark(x, y - 1, wide, 3, DEADLY)


def nest() -> Land:
    land = Land(320)
    for x, y in ((8, 21), (84, 17), (170, 21), (292, 21)):
        land.put("arch", x, y, light=0.6)
    for x in (40, 104, 130, 200, 214, 268):
        for top in (0, 8, 16):
            land.put("sinew", x, top, light=0.6)
    _spikes(land, 0, 26, 320)
    land.ground(0, 21, 48, "meat", left=False)
    land.put("sac", 30, 21)
    for x, y in ((51, 18), (59, 15), (67, 18)):
        land.plank(x, y, 6, "rib")
    land.ground(76, 17, 44, "meat", right=False)
    land.put("sac", 98, 17)
    land.slope(120, 17, "meatdown", 8, False)
    land.ground(128, 21, 24, "meat", left=False)
    land.plank(134, 14, 12, "rib")
    for x, y in ((155, 18), (163, 21)):
        land.plank(x, y, 6, "rib")
    land.ground(172, 21, 26, "meat", right=False)
    land.slope(198, 21, "meatup", 8, True)
    land.ground(206, 17, 24, "meat", left=False)
    land.put("sac", 220, 17)
    for x, y in ((233, 14), (241, 11), (249, 14), (257, 17), (241, 19)):
        land.plank(x, y, 6, "rib")
    land.ground(266, 21, 54, "meat", right=False)
    land.put("sac", 284, 21)
    for x, y in ((14, 21), (88, 17), (140, 21), (186, 21), (212, 17), (276, 21), (306, 21)):
        land.put("bones", x, y)
    return land


def spine() -> Land:
    land = Land(56)
    land.put("arch", 2, 22, light=0.55)
    land.put("arch", 38, 22, light=0.55)
    land.ground(0, 22, 56, "meat", left=False, right=False)
    land.plank(12, 15, 6, "rib")
    land.plank(36, 15, 6, "rib")
    land.put("bones", 24, 22)
    return land


def hive() -> Land:
    """Something follows, so this has to be passed without a stop."""
    land = Land(384)
    for x in range(30, 380, 38):
        for top in (0, 8, 16):
            land.put("sinew", x, top, light=0.5)
    _spikes(land, 0, 26, 384)
    pieces = ((0, 21, 44), (50, 21, 20), (76, 18, 16), (110, 21, 24), (140, 17, 28), (190, 21, 18), (214, 18, 18), (238, 21, 26), (290, 21, 20), (316, 17, 16), (338, 21, 46))
    for i, (x, y, wide) in enumerate(pieces):
        land.ground(x, y, wide, "meat", left=i > 0, right=i < len(pieces) - 1)
    for x, y in ((95, 17), (103, 19), (171, 16), (179, 18), (267, 19), (275, 16), (283, 18), (148, 11), (244, 14), (344, 14), (354, 14)):
        land.plank(x, y, 6, "rib")
    for x, y in ((28, 21), (120, 21), (222, 18), (300, 21), (362, 21)):
        land.put("sac", x, y)
    for x, y in ((12, 21), (60, 21), (160, 17), (250, 21), (322, 17), (350, 21)):
        land.put("bones", x, y)
    return land


def throne() -> Land:
    """Where the last one waits."""
    land = Land(64)
    land.ground(0, 23, 64, "meat", left=False, right=False)
    for x in (0, 58):
        for top in (0, 8, 16):
            land.put("sinew", x, top, light=0.7)
    return land
