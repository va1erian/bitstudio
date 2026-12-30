"""What stands where in the garden. Most of it is lined up along the road, which is given by its
stops: see `Road.beside`."""

import math

import numpy as np

import plan
import route
from plan import Put

# Which stops are where. They are counted from the start line.
BEDS, BARN, DRIVE = (14, 29), (32, 43), (43, 53)
FIRST_HAIRPIN, SLALOM, SECOND_HAIRPIN = (101, 109), (110, 124), (124, 135)


class Road:
    def __init__(self):
        self.middle = route.middle()
        self.ways = route.ways(self.middle)
        self.rights = route.rights(self.middle)
        self.bends = route.bends(self.middle)

    def beside(self, stop: float, aside: float) -> tuple[float, float, float]:
        """A place so far to the right of the road's middle, and the yaw of the road there."""
        first, part = int(stop) % len(self.middle), stop % 1
        after = (first + 1) % len(self.middle)
        x, z = self.middle[first] * (1 - part) + self.middle[after] * part
        right = self.rights[first] * (1 - part) + self.rights[after] * part
        way = self.ways[first] * (1 - part) + self.ways[after] * part
        return x + right[0] * aside, z + right[1] * aside, math.degrees(math.atan2(way[0], way[1]))

    def far(self, x: float, z: float) -> float:
        """How far a place is from the middle of the road."""
        return float(np.linalg.norm(self.middle - (x, z), axis=1).min())


def _along(road, what, stops, aside, turn=0.0, **rest):
    for stop in stops:
        x, z, yaw = road.beside(stop, aside)
        yield Put(what, x, z, yaw + turn, **rest)


def kerbs(road: Road) -> list[Put]:
    """Rows of toy bricks on the inside of each bend."""
    found = []
    stop = 0.0
    while stop < len(road.middle) - 1:
        bend = np.mean([road.bends[(int(stop) + n) % len(road.middle)] for n in range(2)])
        if abs(bend) > 0.045 and not 60 < stop < 66:
            x, z, yaw = road.beside(stop + 0.75, 4.75 if bend > 0 else -4.75)
            found.append(Put("blocks", x, z, yaw + 90, shadow=False))
            # On the inside they stand closer together.
            stop += 1.5 / max(0.45, 1 - abs(bend) * 4.75)
        else:
            stop += 1
    return found


def barriers(road: Road) -> list[Put]:
    """What stops whoever does not get around a bend."""
    tyre, bale = {"solid": (3.4, 3.4)}, {"solid": (5.0, 2.6)}
    return [
        *_along(road, "tyres", np.arange(101.5, 109, 0.72), -7.0, **tyre),
        *_along(road, "tyres", np.arange(125, 134.5, 0.72), 7.0, **tyre),
        *_along(road, "bale", np.arange(69, 74, 1.02), 7.2, 90, **bale),
        *_along(road, "bale", np.arange(36.4, 41.5, 0.95), 7.0, 90, **bale),
        *_along(road, "bale", np.arange(14, 18.4, 1.02), 7.2, 90, **bale),
        *_along(road, "bale", np.arange(82, 86.5, 1.05), 7.2, 90, **bale),
    ]


def garden(road: Road) -> list[Put]:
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
        *_along(road, "laundry", (66.4,), 0),
        *_along(road, "start", (0,), 0),
        *_along(road, "sign", (98.5, 99.7), -6.6), *_along(road, "sign", (12, 13), -6.8),
        *_along(road, "sign_left", (121.6, 122.8), 6.6), *_along(road, "sign_left", (66.8, 68), 7.0),
        Put("ramp", *plan.RAMP_AT, -90, shadow=True),
        # In the barn.
        *(Put("bale", x, z, yaw, solid=(5, 2.6)) for x, z, yaw in ((67, 43, 0), (61.5, 44, 8), (68, 38, 90), (36, 12, 90), (36, 18, 88))),
        Put("bale", 64, 43.4, 4, y=2.2), Put("tyres", 42, 43, solid=(3.4, 3.4)), Put("tyres", 38.5, 44, solid=(3.4, 3.4)),
    ]
    found += [Put("tyres", 42, 12, solid=(3.4, 3.4))]
    return found + _beds(road) + _weeds(road)


def _beds(road: Road) -> list[Put]:
    """Rows of what grows in the beds, with boards along the road."""
    found = [*_along(road, "border", np.arange(18, 29.5, 2.05), 6.0, 90, shadow=False),
             *_along(road, "border", np.arange(18, 29.5, 2.05), -6.0, 90, shadow=False)]
    for row, z in enumerate(range(-45, -9, 6)):
        for x in range(44, 80, 7):
            if road.far(x, z) > 8.2 and not (x < 48 and z < -40):
                found.append(Put("cabbage" if row % 2 else "pumpkin", x, z, x * 71 % 360, solid=(1.6, 1.6)))
    found += [Put("sunflower", 84, z, 90 + (z % 5) * 9, shadow=False) for z in range(-46, 6, 5)]
    return found


def _weeds(road: Road) -> list[Put]:
    """Grass that nobody has mown and flowers, beside the road and at the fence."""
    dice = np.random.default_rng(5)
    # One right behind a bale would be seen through it: faces are sorted by their middles.
    walls = barriers(road)
    found = []
    tries = 0
    while len(found) < 110 and tries < 4000:
        tries += 1
        stop, aside = dice.uniform(0, len(road.middle)), dice.uniform(5.6, 11) * dice.choice((-1, 1))
        x, z, _ = road.beside(stop, aside)
        near = min((math.hypot(x - put.x, z - put.z) for put in found), default=9)
        free = plan.surface(x, z) == "grass" and not plan.inside(plan.HOUSE, x, z) and abs(x) < 85 and abs(z) < 69
        behind = min(math.hypot(x - put.x, z - put.z) for put in walls) < 4.5
        if free and not behind and near > 2.6 and road.far(x, z) > 5.4:
            what = "daisies" if dice.random() < 0.35 else "tuft"
            found.append(Put(what, x, z, dice.uniform(0, 360), shadow=False))
    return found


def loose(road: Road) -> list[Put]:
    """What flies away when a car hits it."""
    cones = [*_along(road, "cone", np.arange(111, 124, 1.6), 4.9), *_along(road, "cone", np.arange(111, 124, 1.6), -4.9),
             *_along(road, "cone", np.arange(44, 52, 1.6), 5.0), *_along(road, "cone", np.arange(44, 52, 1.6), -5.0),
             *_along(road, "cone", np.arange(54, 60, 2), 5.2), *_along(road, "cone", np.arange(54, 60, 2), -5.2)]
    cans = [*_along(road, "can", np.arange(3, 12, 1.5), 5.4), *_along(road, "can", np.arange(3, 12, 1.5), -5.4),
            *_along(road, "can", np.arange(75, 82, 1.5), 5.3), *_along(road, "can", np.arange(75, 82, 1.5), -5.3)]
    # Rows of three across the road, where it is straight.
    rows = [road.beside(stop, aside)[:2] for stop in (21, 53, 88, 116) for aside in (-2.6, 0, 2.6)]
    parcels = [Put("parcel", x, z, y=plan.ground_high(x, z) + 1) for x, z in rows]
    return cones + cans + parcels
