"""A street of a small town early in the morning: a van to drive under, a café, roadworks and a yard."""

import numpy as np

import plan
import rooms
from plan import FOUR, TWO, Put, gray
from rooms import Wall
from route import along, kerbs

ROUTE = (
    (-44, -8), (-14, -8), (14, -8), (38, -10), (48, -18), (42, -29), (24, -33), (4, -31), (-18, -31), (-40, -32), (-58, -34), (-66, -45),
    (-58, -56), (-40, -58), (-18, -58), (6, -58), (30, -58), (56, -58), (74, -52), (79, -36), (78, -14), (77, 6), (68, 20), (52, 26), (38, 34),
    (34, 48), (24, 60), (10, 59), (4, 46), (0, 32), (-14, 25), (-30, 27), (-39, 38), (-46, 52), (-60, 59), (-74, 51), (-78, 34),
    (-77, 14), (-72, -2), (-60, -8),
)
HIGH, FENCE_HIGH = 24.0, 6.0
# What cars drive on, big ones: a street from west to east, and one that comes from the north.
MAIN, SIDE = (-88, -40, 88, 0), (8, 0, 40, 72)
YARD = (-88, 32, -24, 72)
ZEBRA = (56, -40, 64, 0)

BAKERY, BOOKS, FLOWERS, DOOR, SHUTTER, BRICK = "shop_bakery", "shop_books", "shop_flowers", "town_door", "town_shutter", "town_brick"
WALLS = (
    Wall((-88, 72), (8, 72), south=(BRICK, SHUTTER, BRICK, DOOR)),
    Wall((40, 72), (88, 72), south=(BAKERY, DOOR, BAKERY, BRICK, FLOWERS, DOOR)),
    Wall((-88, -72), (88, -72), north=(BOOKS, DOOR, BOOKS, BRICK, FLOWERS, FLOWERS, DOOR, BRICK, BAKERY, DOOR, BAKERY, BRICK)),
    Wall((-88, 0), (-88, 72), north=(DOOR, BRICK, BRICK, SHUTTER)),
    Wall((-88, -72), (-88, -40), north=(BRICK, DOOR)),
    Wall((88, 0), (88, 72), south=(BRICK, FLOWERS, DOOR, FLOWERS)),
    Wall((88, -72), (88, -40), south=(DOOR, BRICK)),
)
# The street goes on, but not for those who race.
FENCES = (
    Wall((8, 72), (40, 72), south=("hoarding",)),
    Wall((-88, -40), (-88, 0), north=("hoarding",)),
    Wall((88, -40), (88, 0), south=("hoarding",)),
)
# The van, which one drives below, and its wheels.
VAN = (18, -8.2)
WHEELS = tuple((VAN[0] + x - 1.8, VAN[1] + z - 0.7, VAN[0] + x + 1.8, VAN[1] + z + 0.7) for x in (-10, 11) for z in (-7.1, 7.1))


def _barriers(road) -> list[Put]:
    """What stops whoever does not get around a bend."""
    board, crate, tyre = {"solid": (6.0, 1.2)}, {"solid": (3.6, 3.0)}, {"solid": (3.4, 3.4)}
    return [
        *along(road, "board", np.arange(20, 28, 1.6), -7.0, 90, **board),
        *along(road, "tyres", np.arange(48, 56.5, 0.74), 7.0, **tyre),
        *along(road, "crate", np.arange(83, 90, 0.98), 7.0, 90, **crate),
        *along(road, "crate", np.arange(108, 113, 0.98), 7.2, 90, **crate),
        *along(road, "board", np.arange(118, 126, 1.6), -7.0, 90, **board),
        *along(road, "tyres", np.arange(150, 158, 0.74), 7.2, **tyre),
    ]


def _pavement(road) -> list[Put]:
    """The stones between the pavement and the street, but where the road crosses them."""
    lines = [((x, z), 0) for z in (-40, 0) for x in range(-84, 88, 8) if not (z == 0 and 8 < x < 40)]
    lines += [((x, z), 90) for x in (8, 40) for z in range(4, 72, 8)]
    return [Put("kerbstone", *at, yaw, shadow=False) for at, yaw in lines if road.far(*at) > 9.5]


def _things(road) -> list[Put]:
    post, bench, tree = {"solid": (1.2, 1.2)}, {"solid": (7.4, 2.6)}, {"solid": (3.0, 3.0)}
    chair, table, bin_ = {"solid": (2.4, 2.4)}, {"solid": (3.6, 3.6)}, {"solid": (3.8, 4)}
    paper = {"shadow": False}
    return [
        Put("van", *VAN, 90),
        # Cars that are parked at the southern pavement.
        *(Put(what, x, -44.6, 90, solid=(9.8, 25)) for what, x in (("wagon", -26), ("taxi", 2), ("wagon", 32))),
        # Roadworks between both lanes of the street.
        *(Put("board", x, z, solid=(6.0, 1.2)) for x in (-46, -39.5, -33, -26.5) for z in (-16.5, -23)),
        Put("sand", -36, -19.8, solid=(9, 5)), Put("mixer", -16, -19.6, 40, solid=(4.6, 4.6)), Put("sand", 28, -21, 30, solid=(8, 5)),
        Put("tyres", -4, -19.5, **{"solid": (3.4, 3.4)}), Put("cable", 6, -20, 20, solid=(4.4, 4.4)),
        # The café.
        *(Put("parasol", *at, solid=(3.6, 3.6)) for at in ((56, 40), (66, 50), (52, 56), (74, 38), (62, 8))),
        *(Put("bistro_chair", x + dx, z + dz, yaw, **chair) for x, z in ((56, 40), (66, 50), (52, 56), (74, 38), (62, 8))
          for dx, dz, yaw in ((-4, 0.6, 85), (3.9, -0.8, -95))),
        Put("menu", 60, 32, 200, solid=(2.4, 2)), Put("menu", 46, 14, 160, solid=(2.4, 2)),
        # Between the side street and the yard.
        Put("kiosk", -14, 46, 0, solid=(11, 9)), Put("phone_box", -24, 38, 90, solid=(4.8, 4.8)), Put("letterbox", -6, 40, 20, solid=(2.6, 2.6)),
        Put("bench", -16, 14, 180, **bench), Put("bench", -46, 12, 180, **bench), Put("bench", -18, -67.6, 0, **bench), Put("bench", 30, -67.6, 0, **bench),
        *(Put("street_tree", *at, at[0] * 31, **tree) for at in ((-32, 10), (-2, 12), (-56, 8), (56, 12), (-44, -67), (18, -67), (82, 58), (-12, 64))),
        *(Put("lamp", *at, yaw, **post) for *at, yaw in ((-62, 4, 180), (-22, 4, 180), (46, 5, 180), (-74, -66, 0), (-4, -67, 0), (62, -67, 0), (4.5, 66, 90))),
        *(Put("hydrant", *at, solid=(1.8, 1.8)) for at in ((-8, 6), (68, -44), (-28, -67), (46, 44))),
        *(Put("bollard", x, z, **post) for x, z in ((52, 1.6), (56, 1.6), (60, 1.6), (64, 1.6), (52, -42), (68, -10), (68, -18), (68, -26), (68, -34))),
        # The yard.
        Put("skip", -60, 38, 80, solid=(9, 15)), *(Put("bin", *at, **bin_) for at in ((-66, 26, 90), (-66, 21.6, 84), (-30, 60, 200), (-30, 65, 190))),
        Put("crate", -56, 24, 20, solid=(3.6, 3.6)), Put("crate", -36, 68, 50, solid=(3.6, 3.6)), Put("crate", -84, 66, 10, solid=(3.6, 3.6)),
        # Over the road, and beside it.
        *along(road, "street_start", (0,), 0), *along(road, "ramp", (70.5,), 0, floor=True),
        *along(road, "sign", (19, 20.2), 6.6), *along(road, "sign", (48, 49.2), -6.6), *along(road, "sign_left", (82, 83.2), 6.6),
        *along(road, "sign_left", (105.6, 107), 6.6), *along(road, "sign_left", (149, 150.2), -6.6),
        *(Put("pigeon", *at, **paper) for at in ((-50, 20, 30), (-46, 23, 200), (-26, 18, 80), (44, -50, 10), (40, -66, 120), (-52, -48, 300), (70, 60, 40),
                                                  (18, 40, 100), (24, 34, 200), (20, 20, 60), (-80, -64, 0))),
        *(Put("manhole", *at, **paper) for at in ((-58, -20), (50, -36), (24, 16), (-80, -28))),
        *(Put("leaves", *at, **paper) for at in ((-36, 4, 20), (0, 18, 80), (52, 20, 0), (-44, -64, 130), (16, -64, 40), (-68, 66, 70), (80, 30, 10))),
    ]


class Street(plan.Place):
    name, title, route = "street", "THE STREET", ROUTE
    # The sun is low, and has just come over the roofs.
    sun, light, shade, backdrop = (0.62, -0.72, 0.36), "#f4cfa0", "#8088a8", "#a8b8c8"
    sky = "sky_city"
    rows = frozenset(("board", "tyres", "crate", "wagon", "taxi", "sand", "mixer", "cable", "parasol", "bistro_chair", "menu", "kiosk", "phone_box",
                      "letterbox", "bench", "street_tree", "lamp", "hydrant", "bollard", "skip", "bin", "sign", "sign_left"))
    flora = frozenset(("house_bricks", "kerbstone", "pigeon", "manhole", "leaves"))
    sides = {"board": TWO, "tyres": TWO, "crate": TWO, "wagon": TWO, "taxi": TWO, "sand": TWO, "mixer": TWO, "cable": TWO, "parasol": TWO,
             "bistro_chair": TWO, "kiosk": TWO, "bench": TWO, "street_tree": TWO, "lamp": TWO, "hydrant": TWO, "skip": TWO, "bin": TWO,
             "letterbox": TWO, "sign": TWO, "sign_left": TWO, "pigeon": TWO}
    atlas = (256, 256)
    parcels = (34, 84, 116, 168)
    walls = (*(box for wall in (*WALLS, *FENCES) for box in wall.boxes()), *WHEELS)

    def tile(self, x, z, dice):
        bright = gray(dice.uniform(0.94, 0.99))
        if plan.inside(ZEBRA, x, z):
            return plan.Tile("zebra", bright)
        if plan.inside(MAIN, x, z):
            return plan.Tile("asphalt_line" if -24 < z < -16 else "asphalt", bright)
        if plan.inside(SIDE, x, z):
            return plan.Tile("asphalt", bright)
        return plan.Tile("cobbles" if plan.inside(YARD, x, z) else "pavement", bright)

    def road_at(self, x, z):
        return "chalk", "#ffffff"

    def puts(self, road):
        return kerbs(road, "house_bricks") + _barriers(road) + _pavement(road) + _things(road)

    def loose(self, road):
        rows = [("cone", np.arange(28, 40, 1.7), 5.2), ("cone", np.arange(28, 40, 1.7), -5.2), ("can", np.arange(60, 67, 1.4), 5.3),
                ("can", np.arange(60, 67, 1.4), -5.3), ("cone", np.arange(92, 98, 1.6), -5.3), ("can", np.arange(135, 141, 1.4), -5.3)]
        return [put for what, stops, aside in rows for put in along(road, what, stops, aside)]

    def buildings(self, models):
        fronts = rooms.build(models, "The houses along the street.", WALLS, HIGH)
        # They stand at the edge, and so nobody sees where their shadows fall.
        fronts.faces.clear()
        return {"street_walls": (fronts, 2), "street_fences": (rooms.build(models, "Boards where the street is closed.", FENCES, FENCE_HIGH), 2)}
