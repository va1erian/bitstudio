"""The garden: a house, a barn, vegetable beds and a lawn. Most of what stands there is lined up
along the road, which is given by its stops: see `Road.beside`."""

import math

import numpy as np

import garden_house
import plan
from garden_house import BARN, DUSK, HOUSE
from plan import Put, gray
from route import along, kerbs

# What the ground is made of, by the least `x` and `z`, then the greatest.
PATIO = (-64, -8, 8, 8)
DRIVE = (0, 8, 32, 72)
BEDS = (40, -48, 88, -8)

ROUTE = (
    (-16, -50), (4, -50), (24, -50), (42, -48), (55, -42), (60, -31), (68, -22), (67, -10),
    (58, 0), (56, 12), (54, 23), (46, 31), (32, 32), (20, 34), (11, 42), (3, 52), (-10, 56),
    (-28, 56), (-46, 56), (-61, 54), (-71, 45), (-74, 32), (-74, 18), (-70, 6), (-58, -1),
    (-42, -2), (-24, -2), (-6, -2), (7, -3), (17, -9), (17, -18), (7, -25), (-8, -27),
    (-22, -22), (-37, -22), (-52, -27), (-64, -29), (-72, -37), (-67, -47), (-52, -50), (-34, -50),
)

# The ramp of the jump, by the place of its lower end and the way up. The road goes west there.
RAMP_AT, RAMP_LONG, RAMP_WIDE, RAMP_HIGH = (-17.0, 56.0), 7.0, 9.4, 1.9


def ground_high(x: float, z: float) -> float:
    """How high the ground is: the back of the garden lies higher, and there is a mound."""
    if BARN[0] < x < BARN[2] and BARN[1] < z < BARN[3]:
        return 0.0
    # It meets the floor of the barn, or one would see below the garden there.
    from_barn = math.hypot(max(BARN[0] - x, x - BARN[2], 0), max(BARN[1] - z, z - BARN[3], 0))
    back = 3.0 * plan.ease((z - 34) / 18) * plan.ease(from_barn / 16)
    mound = 1.5 * plan.ease(1 - math.hypot((x + 24) / 16, (z + 24) / 12))
    return back + mound


def surface(x: float, z: float) -> str:
    """What the ground is made of at a place."""
    for area, name in ((BARN, "boards"), (PATIO, "flags"), (DRIVE, "gravel"), (BEDS, "soil")):
        if plan.inside(area, x, z):
            return name
    return "grass"


def _barriers(road) -> list[Put]:
    """What stops whoever does not get around a bend."""
    tyre, bale = {"solid": (3.4, 3.4)}, {"solid": (5.0, 2.6)}
    return [
        *along(road, "tyres", np.arange(101.5, 109, 0.72), -7.0, **tyre),
        *along(road, "tyres", np.arange(125, 134.5, 0.72), 7.0, **tyre),
        *along(road, "bale", np.arange(69, 74, 1.02), 7.2, 90, **bale),
        *along(road, "bale", np.arange(36.4, 41.5, 0.95), 7.0, 90, **bale),
        *along(road, "bale", np.arange(14, 18.4, 1.02), 7.2, 90, **bale),
        *along(road, "bale", np.arange(82, 86.5, 1.05), 7.2, 90, **bale),
    ]


def _things(road) -> list[Put]:
    """What one sees from the road, and what keeps its parts from each other."""
    hedge, pot = {"solid": (8.0, 2.8)}, {"solid": (1.6, 1.6)}
    found = [
        # Between the terrace and the slalom, and in the meadow within the second hairpin.
        *(Put("hedge", x, -12.5, **hedge) for x in range(-52, 0, 8)),
        *(Put("hedge", x, -38.5, **hedge) for x in (24, 32)),
        Put("tree", 6, -38, 20, solid=(3.4, 3.4)), Put("tree", -78, 62, 70, solid=(3.4, 3.4)),
        Put("tree", 80, 60, 130, solid=(3.4, 3.4)), Put("tree", 34, -9, 200, solid=(3.4, 3.4)),
        Put("tree", 66, -64, 260, solid=(3.4, 3.4)), Put("tree", -82, -62, 300, solid=(3.4, 3.4)),
        Put("tree", -36, 67, 40, solid=(3.4, 3.4)),
        Put("kennel", -12, -39, 200, solid=(5, 6)), Put("pool", -34, -63.5, solid=(13, 13)),
        Put("wagon", 19, 15.5, 2, solid=(9.8, 25)), Put("table", 31, -24, 24, solid=(11, 9)),
        Put("bin", 27.6, 41.5, 90, solid=(3.8, 4)), Put("bin", 27.6, 46, 84, solid=(3.8, 4)),
        # The gnomes watch.
        Put("gnome", 14, -58, 0, solid=(1.4, 1.4)), Put("gnome", 27.5, -34, 200, solid=(1.4, 1.4)),
        Put("gnome", -57, -38, 70, solid=(1.4, 1.4)), Put("gnome", 78, -13, 260, solid=(1.4, 1.4)),
        Put("watering_can", 50, -8.5, 60, solid=(1.8, 1.8)), Put("watering_can", -62, 10.5, 150, solid=(1.8, 1.8)),
        Put("ball", 22, -32, y=0.6), Put("ball", -30, -36, y=0.6), Put("mushrooms", 1, -41), Put("mushrooms", -72, 59),
        Put("mushrooms", -48, -39, 90), Put("mushrooms", 60, -61, 30),
        # Along the terrace, on its edge and at the wall of the house.
        *(Put("pot", x, -7.0, x * 37, **pot) for x in range(-50, 2, 6)),
        *(Put("pot", x, 6.6, x * 53, **pot) for x in (-45, -36, -28, -20, -12, -3)),
        *(Put("bush", x, z, x * 31 + z, solid=(3, 3)) for x, z in (
            (-55, 17), (-54, 25), (-55, 33), (-53, 41), (-46, 45), (-36, 45), (-24, 45), (-83, 38), (-84, 22), (-83, 8),
            (40, -58), (30, -61), (0, -62), (-8, -65), (-58, -62), (50, 4), (42, 2), (71, 4), (78, 12), (80, 30))),
        # Over the road: the wash, and the banner at the start line.
        *along(road, "laundry", (66.4,), 0),
        *along(road, "start", (0,), 0),
        *along(road, "sign", (98.5, 99.7), -6.6), *along(road, "sign", (12, 13), -6.8),
        *along(road, "sign_left", (121.6, 122.8), 6.6), *along(road, "sign_left", (66.8, 68), 7.0),
        Put("ramp", *RAMP_AT, -90, floor=True),
        # In the barn.
        *(Put("bale", x, z, yaw, solid=(5, 2.6)) for x, z, yaw in ((67, 43, 0), (61.5, 44, 8), (68, 38, 90), (36, 12, 90), (36, 18, 88))),
        Put("bale", 64, 43.4, 4, y=2.2), Put("tyres", 42, 43, solid=(3.4, 3.4)), Put("tyres", 38.5, 44, solid=(3.4, 3.4)),
    ]
    found += [Put("tyres", 42, 12, solid=(3.4, 3.4))]
    return found + _beds(road) + _weeds(road)


def _beds(road) -> list[Put]:
    """Rows of what grows in the beds, with boards along the road."""
    found = [*along(road, "border", np.arange(18, 29.5, 2.05), 6.0, 90, shadow=False),
             *along(road, "border", np.arange(18, 29.5, 2.05), -6.0, 90, shadow=False)]
    for row, z in enumerate(range(-45, -9, 6)):
        for x in range(44, 80, 7):
            if road.far(x, z) > 8.2 and not (x < 48 and z < -40):
                found.append(Put("cabbage" if row % 2 else "pumpkin", x, z, x * 71 % 360, solid=(1.6, 1.6)))
    found += [Put("sunflower", 84, z, 90 + (z % 5) * 9, shadow=False) for z in range(-46, 6, 5)]
    return found


def _weeds(road) -> list[Put]:
    """Grass that nobody has mown and flowers, beside the road and at the fence."""
    dice = np.random.default_rng(5)
    # One right behind a bale would be seen through it: faces are sorted by their middles.
    walls = _barriers(road)
    found = []
    tries = 0
    while len(found) < 110 and tries < 4000:
        tries += 1
        stop, aside = dice.uniform(0, len(road.middle)), dice.uniform(5.6, 11) * dice.choice((-1, 1))
        x, z, _ = road.beside(stop, aside)
        near = min((math.hypot(x - put.x, z - put.z) for put in found), default=9)
        free = surface(x, z) == "grass" and not plan.inside(HOUSE, x, z) and abs(x) < 85 and abs(z) < 69
        behind = min(math.hypot(x - put.x, z - put.z) for put in walls) < 4.5
        if free and not behind and near > 2.6 and road.far(x, z) > 5.4:
            what = "daisies" if dice.random() < 0.35 else "tuft"
            found.append(Put(what, x, z, dice.uniform(0, 360), shadow=False))
    return found


def _loose(road) -> list[Put]:
    """What flies away when a car hits it."""
    cones = [*along(road, "cone", np.arange(111, 124, 1.6), 4.9), *along(road, "cone", np.arange(111, 124, 1.6), -4.9),
             *along(road, "cone", np.arange(44, 52, 1.6), 5.0), *along(road, "cone", np.arange(44, 52, 1.6), -5.0),
             *along(road, "cone", np.arange(54, 60, 2), 5.2), *along(road, "cone", np.arange(54, 60, 2), -5.2)]
    cans = [*along(road, "can", np.arange(3, 12, 1.5), 5.4), *along(road, "can", np.arange(3, 12, 1.5), -5.4),
            *along(road, "can", np.arange(75, 82, 1.5), 5.3), *along(road, "can", np.arange(75, 82, 1.5), -5.3)]
    return cones + cans


# The sides that flat pictures show: twice the same two, or all four.
TWO, FOUR = plan.TWO, plan.FOUR


class Garden(plan.Place):
    name, title, route = "garden", "THE GARDEN", ROUTE
    rows = frozenset(("hedge", "tyres", "bale", "bush", "pot", "sunflower", "sign", "sign_left", "wagon", "table", "laundry",
                      "kennel", "pool"))
    flora = frozenset(("tuft", "daisies", "cabbage", "pumpkin", "border", "blocks", "mushrooms", "gnome", "bin", "watering_can",
                       "ball"))
    sides = {"bush": TWO, "pot": TWO, "tyres": TWO, "pumpkin": TWO, "cabbage": TWO, "mushrooms": TWO, "ball": TWO, "bin": TWO,
             "watering_can": TWO, "table": TWO, "wagon": TWO, "pool": TWO, "gnome": FOUR, "kennel": FOUR, "sign": FOUR,
             "sign_left": FOUR}
    roofs = (HOUSE, BARN)
    parcels = (21, 53, 88, 116)
    walls = (HOUSE, *garden_house.barn_walls(), *plan.EDGE)

    def ground_high(self, x, z):
        return ground_high(x, z)

    def tile(self, x, z, dice):
        """The lawn is mown in stripes."""
        if plan.inside(HOUSE, x, z):
            return None
        kind = surface(x, z)
        if kind == "boards":
            return plan.Tile("floor", gray(DUSK), high=0.0)
        stripe = 1.0 if (x // plan.CELL) % 2 else 0.86
        bright = dice.uniform(0.94, 0.98) * (stripe if kind == "grass" else 1.0)
        # Straight lines bend less on small faces.
        return plan.Tile(kind, gray(bright, 0.03 if kind == "grass" and stripe == 1 else 0), 4 if kind == "flags" else 8)

    def road_at(self, x, z):
        kind = surface(x, z)
        return "track" if kind in ("grass", "soil") else "chalk", gray(DUSK if kind == "boards" else 1.0)

    def is_dark(self, x, z):
        return plan.inside(BARN, x, z)

    def puts(self, road):
        return kerbs(road, "blocks", without=(60, 66)) + _barriers(road) + _things(road)

    def loose(self, road):
        return _loose(road)

    def buildings(self, models):
        return {"house": (garden_house.house(models), 1), "barn": (garden_house.barn(models), 1),
                "fence": (garden_house.fence(models, self), 2)}
