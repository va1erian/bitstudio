"""What all tracks of `examples/lawn` have in common: how large they are, and what one says of a track.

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

def ease(part: float) -> float:
    part = min(1.0, max(0.0, part))
    return part * part * (3 - 2 * part)


def inside(area: tuple, x: float, z: float) -> bool:
    return area[0] <= x <= area[2] and area[1] <= z <= area[3]


def turned(at, yaw: float) -> tuple:
    """A place after a turn to the right by `yaw` degrees."""
    s, c = math.sin(math.radians(yaw)), math.cos(math.radians(yaw))
    return at[0] * c + at[2] * s, at[1], at[2] * c - at[0] * s


@dataclasses.dataclass(frozen=True)
class Put:
    """Something that stands on a track. `solid` is how wide and deep the box is that
    stops cars, without one they go through it."""

    what: str
    x: float
    z: float
    yaw: float = 0.0
    y: float | None = None
    solid: tuple | None = None
    behind: float = 0.0
    shadow: bool = True
    # Whether cars drive on it.
    floor: bool = False


@dataclasses.dataclass(frozen=True)
class Tile:
    """What a square of the ground looks like. `size` is how wide its faces are, and `high` its
    height, if it does not follow the ground."""

    texture: str
    shade: str
    size: int = CELL
    high: float | None = None


# The sides that a flat picture of a thing shows: the same two from behind, or all four.
TWO, FOUR = (0, 90, 0, 90), (0, 90, 180, 270)


class Place:
    """A track. Each has a module of its own, with a class made from this one."""

    # What its files are called, and what the game calls it.
    name = title = ""
    # What the middle of the road goes through. The first is the start line.
    route: tuple = ()
    # The way of the light, its colour, that of the shade, and what is seen behind everything.
    sun, light, shade, backdrop = (0.55, -0.8, 0.42), "#f0dcb4", "#8c94ac", "#5a96d2"
    # The picture of what is around it.
    sky = "sky"
    # What only stands there, and is one mesh with all of it that is on the same plot.
    rows: frozenset = frozenset()
    # Small things, which throw no shadow and are part of those meshes too.
    flora: frozenset = frozenset()
    # What has flat pictures for far away, with the sides that it is seen from: see `cards.py`.
    sides: dict = {}
    # How large the picture is that holds all of those.
    atlas = (256, 128)
    # Areas that the sun does not get to, as they have a shade of their own.
    roofs: tuple = ()
    # Areas that nobody gets into.
    walls: tuple = ()
    # The stops with a row of three parcels across the road, which goes about straight on there.
    parcels: tuple = ()

    def ground_high(self, x: float, z: float) -> float:
        """How high the ground is."""
        return 0.0

    def high(self, put: Put) -> float:
        """How high something stands."""
        return self.ground_high(put.x, put.z) if put.y is None else put.y

    def tile(self, x: float, z: float, dice) -> Tile | None:
        """The square of the ground around a place, if there is one."""
        raise NotImplementedError

    def road_at(self, x: float, z: float) -> tuple[str, str]:
        """The picture of the road at a place, and its shade."""
        raise NotImplementedError

    def is_dark(self, x: float, z: float) -> bool:
        """Whether cars are dark there, although no shadow lies on the ground."""
        return False

    def puts(self, road) -> list[Put]:
        """What stands there."""
        raise NotImplementedError

    def loose(self, road) -> list[Put]:
        """What flies away when a car hits it."""
        return []

    def parcel_rows(self, road) -> list[Put]:
        """What one takes in passing. The middle of a parcel is 1 above the ground."""
        spots = [road.beside(stop, aside)[:2] for stop in self.parcels for aside in (-2.6, 0, 2.6)]
        return [Put("parcel", x, z, y=self.ground_high(x, z) + 1) for x, z in spots]

    def buildings(self, models) -> dict:
        """What is as large as the place, by its name: a `structures.Built`, and what it is drawn behind."""
        return {}

    @property
    def strewn(self) -> frozenset:
        return self.rows | self.flora


# Walls around all of it.
EDGE = ((-90, -74, 90, -71.5), (-90, 71.5, 90, 74), (-90, -74, -87.5, 74), (87.5, -74, 90, 74))


def gray(part: float, warm: float = 0.0) -> str:
    """The shade of a face, which may be a little yellow."""
    return "#" + "".join(f"{round(255 * min(1, max(0, part * (1 + tint)))):02x}" for tint in (warm, 0, -warm))
