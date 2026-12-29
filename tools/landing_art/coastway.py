"""How the places of the coast are built: see `ways.py`.

The strip of sand begins at another `phase` in some places: ends and slopes that show the same part of
it are made of the same tiles, and there are not many."""

from terrain import SOLID, SEA, Land


def _sea(land: Land, x: int, wide: int):
    """Water to swim in, so high that one leap leads out of it onto the highest ground."""
    land.mark(x, 24, wide, 4, SEA)


def _bags(land: Land, x: int, y: int):
    land.put("bags", x, y)
    land.mark(x + 1, y - 2, 4, 2, SOLID)


def _crate(land: Land, x: int, y: int):
    land.put("crate", x, y)
    land.mark(x, y - 3, 4, 3, SOLID)


def _bunker(land: Land, x: int, y: int):
    land.put("bunker", x, y)
    land.mark(x, y - 6, 12, 6, SOLID)


def beach() -> Land:
    land = Land(256)
    _sea(land, 0, 256)
    land.put("wreck", 4, 22)
    for x in (22, 64, 120, 176, 236):
        land.put("palm", x, 22 if x < 90 or x > 200 else 18)
    land.ground(0, 22, 44, "sand", 2, left=False)
    land.ground(50, 22, 22, "sand", right=False)
    for x, name in ((26, "hedgehog"), (33, "wire"), (56, "stump"), (62, "hedgehog"), (96, "wire"), (104, "stump"), (150, "hedgehog"), (157, "wire"), (211, "stump"), (228, "drums")):
        land.put(name, x, 22 if x < 80 or x > 200 else 18)
    _bags(land, 38, 22)
    land.plank(46, 18, 6, "pier")
    land.ground(80, 18, 30, "sand", left=False)
    land.slope(72, 22, "sandup", 8, True)
    _bags(land, 88, 18)
    _crate(land, 100, 18)
    _crate(land, 104, 18)
    _crate(land, 102, 15)
    # Over the water on what is left of the pier.
    for x, y, wide in ((112, 17, 6), (120, 15, 6), (128, 17, 6), (136, 14, 6)):
        land.plank(x, y, wide, "pier")
    land.ground(144, 18, 40, "sand", right=False)
    _bunker(land, 164, 18)
    land.slope(192, 18, "sanddown", 8, False)
    land.ground(184, 18, 8, "sand", left=False, right=False)
    land.ground(200, 22, 56, "sand", left=False, right=False)
    land.plank(176, 12, 12, "pier")
    _bags(land, 206, 22)
    _bunker(land, 216, 22)
    return land


def seawall() -> Land:
    """The wall of the fortress: bunkers on top of each other, and piers that lead over the water."""
    land = Land(320)
    _sea(land, 0, 320)
    for x in (10, 84, 150, 232):
        land.put("wreck", x, 24)
    land.ground(0, 22, 30, "sand", left=False)
    land.put("hedgehog", 14, 22)
    _bags(land, 24, 22)
    for x, y, wide in ((33, 20, 6), (42, 17, 6), (51, 14, 12), (52, 21, 12), (66, 18, 6)):
        land.plank(x, y, wide, "pier")
    land.ground(74, 18, 34, "sand", 2)
    _bunker(land, 84, 18)
    _crate(land, 80, 18)
    _bags(land, 98, 18)
    land.plank(97, 11, 12, "pier")
    for x, y, wide in ((111, 14, 6), (120, 11, 6), (120, 20, 6), (129, 15, 12), (144, 18, 6)):
        land.plank(x, y, wide, "pier")
    land.ground(152, 21, 60, "sand", 10)
    _bunker(land, 162, 21)
    _bunker(land, 174, 21)
    _crate(land, 158, 21)
    land.put("bunker", 168, 15)
    land.mark(168, 9, 12, 6, SOLID)
    _crate(land, 164, 15)
    land.put("wire", 192, 21)
    _bags(land, 198, 21)
    for i, (x, y) in enumerate(((214, 19), (222, 16), (230, 13), (238, 16), (246, 19), (254, 16))):
        land.plank(x, y, 6, "pier")
        if i % 2:
            land.plank(x, y + 6, 6, "pier")
    land.ground(262, 18, 24, "sand", 2, right=False)
    _crate(land, 270, 18)
    _crate(land, 274, 18)
    _crate(land, 272, 15)
    land.slope(286, 18, "sanddown", 8, False, 2)
    land.ground(294, 22, 26, "sand", 2, left=False, right=False)
    land.put("drums", 300, 22)
    land.put("palm", 310, 22)
    return land


def landing() -> Land:
    """A piece of the beach without much to hide behind."""
    land = Land(64)
    _sea(land, 0, 64)
    land.put("palm", 4, 22)
    land.put("palm", 44, 22)
    land.ground(0, 22, 26, "sand", left=False)
    land.ground(38, 22, 26, "sand", right=False)
    land.plank(29, 21, 6, "pier")
    land.plank(14, 15, 6, "pier")
    land.plank(42, 15, 6, "pier")
    land.put("wire", 54, 22)
    land.put("stump", 8, 22)
    return land


def harbour() -> Land:
    """Behind the wall, where something waits under water."""
    land = Land(64)
    _sea(land, 0, 64)
    land.put("wreck", 46, 23)
    land.ground(0, 22, 64, "sand", left=False, right=False)
    _bags(land, 2, 22)
    land.plank(9, 15, 6, "pier")
    land.plank(20, 13, 6, "pier")
    return land
