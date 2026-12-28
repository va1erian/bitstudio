"""How the train and the works are built: see `ways.py`."""

from terrain import BELT, DEADLY, SOLID, Land


def _car(land: Land, x: int, y: int, wide: int):
    """Its wheels are on the same rails as all others, however high it is."""
    land.ground(x, 20, wide, "roof", deep=False)
    if y < 20:
        for i in range(0, wide, 8):
            land.put("roof", x + i, y, i % 8, wide=min(8, wide - i), high=6)
        land.mark(x, y, wide, 28 - y, SOLID)
    land.put("coupling", x + wide, 22)


def _box(land: Land, name: str, x: int, y: int, wide: int, high: int):
    land.put(name, x, y)
    land.mark(x, y - high, wide, high, SOLID)


def train() -> Land:
    """Cars of different heights with loads on them, and what is below goes by."""
    land = Land(320)
    for x, y, wide in ((0, 20, 40), (43, 18, 32), (78, 20, 24), (106, 16, 40), (150, 20, 32), (186, 17, 24), (214, 20, 32), (250, 18, 32), (286, 20, 34)):
        _car(land, x, y, wide)
    for x, y in ((24, 20), (82, 20), (90, 20), (86, 15), (156, 20), (164, 20), (222, 20), (230, 20), (230, 15), (262, 18)):
        _box(land, "cargo", x, y, 8, 5)
    for x, y in ((12, 20), (52, 18), (64, 18), (114, 16), (134, 16), (194, 17), (202, 17), (296, 20)):
        _box(land, "vent", x, y, 4, 2)
    for x, y in ((72, 18), (102, 20), (178, 20), (278, 18), (312, 20)):
        land.put("mast", x - 3, y)
    land.solid[27] = [SOLID if kind == SOLID else DEADLY for kind in land.solid[26]]
    return land


def twins() -> Land:
    land = Land(56)
    _car(land, 0, 20, 25)
    _car(land, 28, 20, 28)
    _box(land, "cargo", 6, 20, 8, 5)
    _box(land, "vent", 38, 20, 4, 2)
    land.solid[27] = [SOLID if kind == SOLID else DEADLY for kind in land.solid[26]]
    return land


def _belt(land: Land, x: int, y: int, wide: int):
    for i in range(0, wide, 4):
        land.put("belt", x + i, y, wide=min(4, wide - i))
    land.mark(x, y, wide, 1, BELT)


def works() -> Land:
    """Over what is melted there: belts that run the wrong way, presses, and pipes behind it all."""
    land = Land(320)
    for x, top in ((20, 4), (60, 8), (118, 4), (126, 4), (184, 6), (192, 6), (236, 4), (280, 6)):
        land.put("pipes", x, top, light=0.45)
    for x in (4, 100, 206, 300):
        land.put("tank", x, 21 if x != 100 else 17, light=0.75)
    for i in range(0, 320, 8):
        land.put("acid", i, 25)
    land.mark(0, 25, 320, 3, DEADLY)
    land.ground(0, 21, 40, "grate", left=False)
    land.put("console", 26, 21)
    _belt(land, 43, 19, 16)
    _belt(land, 62, 16, 16)
    land.plank(48, 11, 12, "girder")
    land.ground(81, 17, 40, "grate")
    land.put("crane", 84, 2)
    _belt(land, 124, 17, 24)
    land.plank(130, 11, 6, "girder")
    land.plank(140, 9, 6, "girder")
    land.ground(151, 20, 16, "grate")
    # The lift goes up and down here.
    land.plank(178, 11, 12, "girder")
    land.plank(175, 20, 9, "girder")
    land.ground(194, 21, 44, "grate")
    land.put("console", 216, 21)
    land.put("crane", 206, 2)
    land.plank(222, 15, 12, "girder")
    _belt(land, 241, 19, 12)
    _belt(land, 256, 16, 12)
    _belt(land, 271, 13, 12)
    land.ground(286, 20, 34, "grate", right=False)
    land.put("console", 292, 20)
    return land


def foundry() -> Land:
    """The hall of the warden."""
    land = Land(64)
    land.put("pipes", 8, 4, light=0.4)
    land.put("pipes", 16, 4, light=0.4)
    land.put("tank", 0, 22, light=0.7)
    land.put("tank", 54, 22, light=0.7)
    land.put("crane", 26, 1, light=0.8)
    land.ground(0, 22, 64, "grate", left=False, right=False)
    return land
