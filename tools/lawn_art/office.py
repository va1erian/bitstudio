"""An office after work: desks, a kitchen, a room to meet in and one full of computers."""

import numpy as np

import plan
import rooms
from plan import FOUR, TWO, Put, gray
from rooms import Wall
from route import along, kerbs

ROUTE = (
    (-20, -58), (6, -58), (34, -58), (58, -56), (73, -47), (76, -32), (68, -19), (52, -17), (39, -25), (26, -34), (13, -29),
    (12, -14), (24, -5), (42, -3), (54, 6), (56, 22), (58, 38), (66, 50), (62, 62), (46, 63), (34, 54), (18, 50), (0, 50),
    (-18, 50), (-31, 43), (-34, 28), (-40, 16), (-52, 14), (-58, 24), (-58, 40), (-62, 55), (-72, 60), (-79, 51), (-78, 36), (-77, 20),
    (-74, 4), (-62, -5), (-46, -6), (-32, -12), (-30, -26), (-42, -34), (-60, -34), (-74, -40), (-76, -52), (-64, -59), (-44, -58),
)
HIGH = 14.0
# The rooms: the least `x` and `z`, then the greatest.
KITCHEN, MEETING, SERVERS = (24, 32, 88, 72), (-40, 32, 24, 72), (-88, 24, -48, 72)
# The dark that is left of the light among the servers.
DUSK = 0.7

PLAIN, BLINDS, BOARD, DOOR = "office_wall", "office_window", "office_board", "office_door"
WALLS = (
    Wall((-88, 72), (88, 72), south=(PLAIN, BLINDS)),
    Wall((-88, -72), (88, -72), north=(BLINDS, BLINDS, PLAIN)),
    Wall((-88, -72), (-88, 72), north=(PLAIN, PLAIN, BLINDS)),
    Wall((88, -72), (88, 72), south=(BLINDS, PLAIN, BLINDS)),
    # The kitchen and the room to meet in, whose south walls one drives through.
    Wall((-40, 32), (88, 32), gaps=(0, 1, 11, 12), south=(PLAIN, BOARD, PLAIN, DOOR), north=(PLAIN,)),
    Wall((24, 32), (24, 72), gaps=(1, 2), south=(BOARD, PLAIN), north=(PLAIN,)),
    Wall((-40, 40), (-40, 72), south=(PLAIN,), north=(PLAIN, BOARD)),
    # The servers.
    Wall((-88, 24), (-48, 24), gaps=(0, 1, 3, 4), south=(PLAIN,), north=(PLAIN,)),
    Wall((-48, 24), (-48, 72), south=(PLAIN,), north=(PLAIN, DOOR)),
)
# The legs of the long table, which one drives below.
TABLE = (-1, 50)
LEGS = tuple((TABLE[0] + x - 0.7, TABLE[1] + z - 0.7, TABLE[0] + x + 0.7, TABLE[1] + z + 0.7) for x in (-14, 0, 14) for z in (-7.2, 7.2))


def _barriers(road) -> list[Put]:
    """What stops whoever does not get around a bend."""
    binders, boxes = {"solid": (5.2, 2.2)}, {"solid": (3.6, 3.0)}
    return [
        *along(road, "binders", np.arange(14, 23, 1.3), 7.0, 90, **binders),
        *along(road, "archive", np.arange(30, 36.5, 1.0), 7.2, 90, **boxes),
        *along(road, "binders", np.arange(109, 117, 1.3), -7.0, 90, **binders),
        *along(road, "archive", np.arange(121, 128, 1.0), 7.2, 90, **boxes),
    ]


def _island(x: float, z: float, south: bool = True) -> list[Put]:
    """Four desks that look at each other, with their chairs."""
    desk, chair = {"solid": (9.4, 5.0)}, {"solid": (2.6, 2.6)}
    found = []
    for side in (-1, 1):
        found += [Put("desk", x + side * 4.8, z - 2.6, 0, **desk), Put("desk", x + side * 4.8, z + 2.6, 180, **desk)]
        if south:
            found.append(Put("chair", x + side * 5.4, z - 7.4 + side * 0.4, 160 + side * 25, **chair))
    return found + [Put("chair", x + 3.6, z + 7.6, 20, **chair)]


def _things(road) -> list[Put]:
    rack, cabinet, counter = {"solid": (4.0, 6.0)}, {"solid": (3.2, 4.2)}, {"solid": (8.0, 4.4)}
    plant, chair, paper = {"solid": (2.4, 2.4)}, {"solid": (2.6, 2.6)}, {"shadow": False}
    x, z = TABLE
    return [
        *_island(56, -38), *_island(30, -46, False), *_island(-8, -38), *_island(-8, -15),
        *_island(-54, -20, False), *_island(6, 14), *_island(-14, 14),
        # Along the walls.
        *(Put("cabinet", at, -69.4, 0, **cabinet) for at in (-70, -66.6, -63.2, 14, 17.4, 20.8, 48, 51.4)),
        *(Put("plant", *at, **plant) for at in ((-84, -68), (84, -68), (84, -6), (-84, -10), (-36, 68), (20, 36), (84, 28), (-44, 4), (30, 4))),
        Put("copier", 82, 14, -90, solid=(5.4, 6.4)), Put("copier", 28, 27.6, 180, solid=(6.4, 5.4)),
        Put("cooler", -20, 28.6, 180, solid=(2.6, 2.6)), Put("cooler", 68, 28.6, 180, solid=(2.6, 2.6)),
        *(Put("basket", *at, solid=(1.6, 1.6)) for at in ((66, -44), (42, -52), (2, -26), (-44, -26), (20, 24), (-22, 4))),
        # The room to meet in.
        Put("long_table", x, z), Put("screen", -8, 71, 180, shadow=False),
        *(Put("chair", x + dx, z + side * 10.5, 90 + side * 90 + dx, **chair) for dx in (-14, -5, 5, 14) for side in (-1, 1)),
        # The kitchen.
        *(Put("counter", at, 69.4, 0, **counter) for at in (68, 76)), *(Put("counter", 85.4, at, 90, **counter) for at in (57, 49)),
        Put("fridge", 84.6, 68.6, 0, solid=(5, 5)), Put("round_table", 44, 45, solid=(5, 5)), Put("round_table", 78, 40, solid=(5, 5)),
        *(Put("chair", 44 + dx, 45 + dz, yaw, **chair) for dx, dz, yaw in ((-5.4, 1, 80), (1, -5.6, 5))),
        # The servers, in rows.
        *(Put("rack", -68, at, 90, **rack) for at in (30, 34.1, 38.2, 42.3, 46.4)),
        *(Put("rack", at, 69, 0, **rack) for at in (-84, -79.9, -60, -55.9, -51.8)),
        # Over the road, and beside it.
        *along(road, "office_start", (0,), 0), *along(road, "ramp_binder", (39.5,), 0, floor=True),
        *along(road, "note", (12, 13.2, 20, 28.5), 6.4, **paper), *along(road, "note_left", (15, 26, 106, 107.2), -6.4, **paper),
        *(Put("papers", *at, **paper) for at in ((-30, -50, 20), (14, -47, 80), (64, -28, 10), (0, -4, 140), (36, 14, 200), (-60, -44, 30),
                                                 (-24, 40, 70), (-68, 10, 10), (30, 40, 320), (-36, 6, 100))),
        *(Put("mug", *at, **paper) for at in ((22, -50), (-46, -50), (-20, -28), (40, 8), (72, 44), (-2, 38), (-64, -26))),
        *(Put("stapler", *at, **paper) for at in ((-12, -52, 60), (80, -20, 10), (4, -8, 200), (-28, 60, 130), (48, 54, 40), (-84, 6, 20), (-38, -20, 80))),
        *(Put("tape", *at, **paper) for at in ((26, -52, 0), (46, -8, 90), (12, 62, 0), (-82, -30, 40), (-24, -46, 10))),
    ]


class Office(plan.Place):
    name, title, route = "office", "THE OFFICE", ROUTE
    # Lamps in the ceiling.
    sun, light, shade, backdrop = (0.38, -0.80, 0.46), "#8c8474", "#a09ea4", "#8fa4b4"
    sky = "sky_city"
    rows = frozenset(("binders", "archive", "desk", "chair", "rack", "cabinet", "counter", "plant", "copier", "cooler", "fridge",
                      "round_table", "note", "note_left", "screen"))
    flora = frozenset(("pencils", "papers", "mug", "stapler", "tape", "basket"))
    sides = {"binders": TWO, "archive": TWO, "desk": TWO, "chair": FOUR, "rack": TWO, "plant": TWO, "copier": TWO, "cooler": TWO,
             "round_table": TWO, "note": FOUR, "note_left": FOUR, "stapler": TWO, "mug": TWO, "basket": TWO, "tape": TWO}
    parcels = (17, 67, 94, 137)
    walls = (*(box for wall in WALLS for box in wall.boxes()), *LEGS)

    def tile(self, x, z, dice):
        if plan.inside(KITCHEN, x, z):
            return plan.Tile("lino", gray(dice.uniform(0.82, 0.86)))
        if plan.inside(SERVERS, x, z):
            return plan.Tile("raised", gray(DUSK * dice.uniform(0.96, 1)))
        light = 1.0 if (x // plan.CELL + z // plan.CELL) % 2 else 0.88
        return plan.Tile("carpet_red" if plan.inside(MEETING, x, z) else "carpet", gray(light * dice.uniform(0.95, 0.99)))

    def road_at(self, x, z):
        return "tape_lines", gray(DUSK if plan.inside(SERVERS, x, z) else 1.0)

    def is_dark(self, x, z):
        return plan.inside(SERVERS, x, z)

    def puts(self, road):
        return kerbs(road, "pencils", without=(36, 43)) + _barriers(road) + _things(road)

    def loose(self, road):
        cups = [*along(road, "cup", np.arange(3, 11, 1.4), 5.4), *along(road, "cup", np.arange(3, 11, 1.4), -5.4),
                *along(road, "cup", np.arange(86, 92, 1.4), 5.2), *along(road, "cup", np.arange(86, 92, 1.4), -5.2),
                *along(road, "cup", np.arange(96, 101, 1.4), -5.2)]
        return cups + [*along(road, "can", np.arange(47, 52, 1.2), -5.3), *along(road, "can", np.arange(47, 52, 1.2), 5.3)]

    def buildings(self, models):
        return {"office_walls": (rooms.build(models, "The walls of the office.", WALLS, HIGH), 1),
                "office_ceiling": (rooms.ceiling(models, "office_ceiling", HIGH), 14)}
