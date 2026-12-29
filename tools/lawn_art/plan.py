"""The garden of `examples/lawn`: how large it is, where the road goes, and what stands where.

Lengths are units of the game, `x` to the right, `y` up and `z` away. A unit is about 18
centimetres of a real garden, so that a car of 2.2 units is as long as a toy one.
"""

import dataclasses
import math

# The ground is made of squares this wide, from the least to the greatest of `x` and of `z`.
CELL = 8
EAST, NORTH = 88, 72

# Half as wide as the road is, and how far apart its stops are, which cars drive by.
HALF_ROAD = 4.5
STOP = 4.0

# Where the house and the barn stand: the least `x` and `z`, then the greatest.
HOUSE = (-48, 8, 0, 40)
BARN = (32, 8, 72, 48)
PATIO = (-64, -8, 8, 8)
DRIVE = (0, 8, 32, 72)
BEDS = (40, -48, 88, -8)

# The way of the sun's light, as the level has it.
SUN = (0.55, -0.8, 0.42)

# What the middle of the road goes through. The first is the start line.
ROUTE = (
    (-16, -50), (4, -50), (24, -50), (42, -48), (55, -42), (60, -31), (68, -22), (67, -10),
    (58, 0), (56, 12), (54, 23), (46, 31), (32, 32), (20, 34), (11, 42), (3, 52), (-10, 56),
    (-28, 56), (-46, 56), (-61, 54), (-71, 45), (-74, 32), (-74, 18), (-70, 6), (-58, -1),
    (-42, -2), (-24, -2), (-6, -2), (7, -3), (17, -9), (17, -18), (7, -25), (-8, -27),
    (-22, -22), (-37, -22), (-52, -27), (-64, -29), (-72, -37), (-67, -47), (-52, -50), (-34, -50),
)

# The ramp of the jump, by the place of its lower end and the way up. The road goes west there.
RAMP_AT, RAMP_LONG, RAMP_WIDE, RAMP_HIGH = (-17.0, 56.0), 7.0, 9.4, 1.9


def ease(part: float) -> float:
    part = min(1.0, max(0.0, part))
    return part * part * (3 - 2 * part)


def ground_high(x: float, z: float) -> float:
    """How high the ground is: the back of the garden lies higher, and there is a mound."""
    if BARN[0] < x < BARN[2] and BARN[1] < z < BARN[3]:
        return 0.0
    # It meets the floor of the barn, or one would see below the garden there.
    from_barn = math.hypot(max(BARN[0] - x, x - BARN[2], 0), max(BARN[1] - z, z - BARN[3], 0))
    back = 3.0 * ease((z - 34) / 18) * ease(from_barn / 16)
    mound = 1.5 * ease(1 - math.hypot((x + 24) / 16, (z + 24) / 12))
    return back + mound


def inside(area: tuple, x: float, z: float) -> bool:
    return area[0] <= x <= area[2] and area[1] <= z <= area[3]


def surface(x: float, z: float) -> str:
    """What the ground is made of at a place."""
    for area, name in ((BARN, "boards"), (PATIO, "flags"), (DRIVE, "gravel"), (BEDS, "soil")):
        if inside(area, x, z):
            return name
    return "grass"


def turned(at, yaw: float) -> tuple:
    """A place after a turn to the right by `yaw` degrees."""
    s, c = math.sin(math.radians(yaw)), math.cos(math.radians(yaw))
    return at[0] * c + at[2] * s, at[1], at[2] * c - at[0] * s


@dataclasses.dataclass(frozen=True)
class Put:
    """Something that stands in the garden. `solid` is how wide and deep the box is that
    stops cars, without one they go through it."""

    what: str
    x: float
    z: float
    yaw: float = 0.0
    y: float | None = None
    solid: tuple | None = None
    behind: float = 0.0
    shadow: bool = True

    @property
    def high(self) -> float:
        return ground_high(self.x, self.z) if self.y is None else self.y
