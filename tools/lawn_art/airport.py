"""An airport: a hall with counters, belts and seats, and the field before its windows, where a plane stands."""

import numpy as np

import plan
import rooms
import structures
from plan import FOUR, TWO, Put, gray
from rooms import Wall
from route import along, kerbs

ROUTE = (
    (-36, -57), (-8, -57), (20, -57), (46, -57), (68, -54), (78, -43), (74, -29), (60, -23), (42, -24), (24, -31), (8, -36), (-6, -30),
    (-8, -16), (4, -7), (22, -6), (40, -8), (54, -2), (60, 10), (62, 26), (72, 38), (74, 52), (62, 61), (44, 58), (26, 50), (8, 48),
    (-10, 49), (-28, 56), (-44, 62), (-62, 61), (-76, 52), (-77, 38), (-66, 28), (-60, 14), (-58, 0), (-44, -8), (-34, -20), (-40, -32),
    (-56, -34), (-72, -36), (-79, -46), (-72, -56), (-56, -57),
)
HIGH = 24.0
# The hall ends at the windows.
HALL = (-88, -72, 88, 16)
CARPET = (-40, -8, 32, 16)

GLASS, PANEL, SHOP, GATE = "air_glass", "air_wall", "air_shop", "air_gate"
WALLS = (
    Wall((-88, 16), (88, 16), gaps=(2, 3, 4, 17, 18, 19), south=(GLASS,), north=(GLASS,)),
    Wall((-88, -72), (88, -72), north=(PANEL,)),
    Wall((-88, -72), (-88, 16), north=(SHOP, SHOP, PANEL)),
    Wall((88, -72), (88, 16), south=(PANEL, GATE)),
)
FENCES = (
    Wall((-88, 72), (88, 72), south=("mesh_fence",)),
    Wall((-88, 16), (-88, 72), north=("mesh_fence",)),
    Wall((88, 16), (88, 72), south=("mesh_fence",)),
)
FENCE_HIGH = 8.0
# The plane, below which the road goes, and its wheels.
PLANE = (6, 45.3)
WHEELS = tuple((PLANE[0] + x - 1.6, PLANE[1] + z - 1.4, PLANE[0] + x + 1.6, PLANE[1] + z + 1.4) for x, z in ((-34, 0), (6, -11.3), (6, 11.3)))


def _barriers(road) -> list[Put]:
    """What stops whoever does not get around a bend."""
    belt, case, tyre = {"solid": (6.0, 0.9)}, {"solid": (4.6, 2.4)}, {"solid": (3.4, 3.4)}
    return [
        *along(road, "belt", np.arange(24, 34, 1.5), 6.8, 90, **belt),
        *along(road, "suitcases", np.arange(47, 58, 1.24), -7.0, 90, **case),
        *along(road, "belt", np.arange(64, 70, 1.5), -6.8, 90, **belt),
        *along(road, "chocks", np.arange(84, 92, 1.3), 7.0, 90, solid=(4.6, 1.6)),
        *along(road, "tyres", np.arange(124, 133, 0.76), 7.2, **tyre),
        *along(road, "suitcases", np.arange(150, 159, 1.24), -7.0, 90, **case),
        *along(road, "belt", np.arange(167, 175, 1.5), 6.8, 90, **belt),
    ]


def _things(road) -> list[Put]:
    seats, plant, desk, trolley = {"solid": (9.6, 2.6)}, {"solid": (2.4, 2.4)}, {"solid": (8.0, 4.4)}, {"solid": (3.2, 5.2)}
    paper = {"shadow": False}
    return [
        # Where one leaves one's bags.
        *(Put("check_in", x, -68.6, 0, **desk) for x in range(-60, 60, 10)),
        *(Put("belt", x, -46, 90, solid=(6.0, 0.9)) for x in (-30, -14, 2)),
        # Where one gets them back.
        Put("carousel", 20, -18.2, solid=(24, 8)),
        # What looks into them.
        Put("scanner", 50, -39, 0, solid=(6.4, 15)), Put("scanner", 40, -41, 0, solid=(6.4, 15)),
        *along(road, "arch", (39,), 0),
        # Where one waits.
        *(Put("seats", x, z, yaw, **seats) for x, z, yaw in ((-22, 11, 180), (-11, 11, 180), (0, 11, 180), (-22, 5, 0), (11, 11, 180),
                                                             (22, 11, 180), (78, 4, 90), (78, -8, 90), (-80, 6, -90), (-80, -6, -90), (-60, -20, 0), (-71, -20, 0))),
        *(Put("trolley", x, z, yaw, **trolley) for x, z, yaw in ((84, -66, 0), (80.6, -66, 0), (77.2, -66, 0), (-22, -16, 60), (30, -44, 200), (-84, -66, 0), (-24, -38, 110))),
        *(Put("plant", *at, **plant) for at in ((84, 12), (-84, 12), (44, 12), (-44, 12), (-46, -20), (60, -34), (-52, -46), (28, -46), (84, -20))),
        *(Put("cooler", *at, yaw, solid=(2.6, 2.6)) for *at, yaw in ((-85, -26, 90), (33, 12, 180))),
        *(Put("suitcases", *at, yaw, solid=(4.6, 2.4)) for *at, yaw in ((-36, -42, 30), (-6, -47, 100), (64, -36, 140), (-28, 1, 60))),
        # The field.
        Put("tug", -40, 34, 100, solid=(10, 6.4)), Put("baggage_cart", -28, 33, 88, solid=(6.4, 10)), Put("baggage_cart", -16, 33, 92, solid=(6.4, 10)),
        Put("baggage_cart", 82, 22, 0, solid=(6.4, 10)), Put("fuel", 44, 30, 80, solid=(8.4, 21)), Put("stairs", 34, 65, 180, solid=(7, 6)),
        *(Put("cone", *at) for at in ((-48, 42), (-46, 50), (52, 42), (52, 50), (-10, 28))),
        *(Put("field_lamp", *at, solid=(1.6, 1.6)) for at in ((-84, 68), (84, 68), (-4, 68), (-40, 21), (36, 21))),
        # Over the road, and beside it.
        *along(road, "airport_start", (0,), 0), *along(road, "ramp_belt", (12,), 0, floor=True),
        *along(road, "departures", (20,), 0),
        *along(road, "sign_left", (23, 24.2), 6.6), *along(road, "sign", (45, 46.2), -6.6), *along(road, "sign", (62.6, 63.8), -6.8),
        *along(road, "sign_left", (82, 83.2), 6.6), *along(road, "sign", (168, 169.2), -6.6),
        *(Put("ticket", *at, **paper) for at in ((-24, -49, 20), (12, -47, 80), (66, -14, 10), (-20, -12, 200), (34, 0, 30), (-66, -44, 130), (-50, -20, 80))),
        *(Put("neck_pillow", *at, **paper) for at in ((-30, 8, 20), (70, -36, 0), (-4, -48, 70), (-70, -26, 100))),
        *(Put("toy_plane", *at, **paper) for at in ((4, 2, 220), (-32, -48, 40), (66, 2, 300))),
    ]


class Airport(plan.Place):
    name, title, route = "airport", "THE AIRPORT", ROUTE
    sun, light, shade, backdrop = (-0.42, -0.80, 0.43), "#d0c4a8", "#8890a4", "#7cb0dc"
    sky = "sky_field"
    rows = frozenset(("belt", "suitcases", "chocks", "tyres", "check_in", "carousel", "scanner", "seats", "trolley", "plant", "cooler", "tug",
                      "baggage_cart", "fuel", "stairs", "cone", "field_lamp", "sign", "sign_left"))
    flora = frozenset(("case_kerb", "ticket", "neck_pillow", "toy_plane"))
    sides = {"suitcases": TWO, "tyres": TWO, "check_in": FOUR, "carousel": TWO, "scanner": TWO, "seats": TWO, "trolley": TWO, "plant": TWO,
             "cooler": TWO, "tug": TWO, "baggage_cart": TWO, "fuel": TWO, "stairs": TWO, "belt": TWO, "sign": TWO, "sign_left": TWO, "neck_pillow": TWO,
             "toy_plane": TWO, "chocks": TWO, "field_lamp": TWO}
    atlas = (256, 256)
    parcels = (42, 67, 110, 161)
    walls = (*(box for wall in (*WALLS, *FENCES) for box in wall.boxes()), *WHEELS)

    def tile(self, x, z, dice):
        if plan.inside(CARPET, x, z):
            return plan.Tile("air_carpet", gray(dice.uniform(0.94, 0.99)))
        if plan.inside(HALL, x, z):
            return plan.Tile("terrazzo", gray(dice.uniform(0.78, 0.82)))
        return plan.Tile("concrete_line" if 40 < z < 48 else "concrete", gray(dice.uniform(0.80, 0.85)))

    def road_at(self, x, z):
        return "blue_lines" if plan.inside(HALL, x, z) else "chalk", "#ffffff"

    def puts(self, road):
        return [*kerbs(road, "case_kerb"), *_barriers(road), Put("plane", *PLANE), *_things(road)]

    def loose(self, road):
        rows = [("bag", np.arange(4, 10, 1.4), 5.4), ("bag", np.arange(4, 10, 1.4), -5.4), ("bag", np.arange(73, 79, 1.5), 5.4),
                ("cone", np.arange(96, 118, 2.0), 5.2), ("cone", np.arange(96, 118, 2.0), -5.2), ("bag", np.arange(143, 149, 1.4), 5.3)]
        return [put for what, stops, aside in rows for put in along(road, what, stops, aside)]

    def buildings(self, models):
        fence = rooms.build(models, "The fence of the field.", FENCES, FENCE_HIGH)
        fence.faces.clear()
        hall = rooms.build(models, "The walls of the hall.", WALLS, HIGH)
        # Light comes through the windows, and there are lamps.
        hall.faces.clear()
        return {"airport_walls": (hall, 2), "airport_fence": (fence, 3), "airport_roof": (structures.trusses(models, HALL, HIGH), 3)}
