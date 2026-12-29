"""The house, the barn and the fence, put together from their pieces."""

import math

import plan
from meshes import Mesh
from plan import turned
from yard import DUSK, gray

HOUSE_HIGH, BARN_HIGH = 14.0, 13.0
PIECE = 8.0


class Built:
    """A mesh made of models, and its faces for the shadows."""

    def __init__(self, about: str, models):
        self.mesh, self.models, self.faces = Mesh(about), models, []
        # The same with the name of a picture and what of it lies on each corner.
        self.painted = []

    def add(self, name: str, at, yaw: float = 0.0, shade: float = 1.0) -> None:
        """A model with its middle at a place."""
        for face in self.models[name]["faces"]:
            corners = [[p + q for p, q in zip(turned(corner[:3], yaw), at)] for corner in face]
            self.face(name, corners, [corner[3:] for corner in face], shade)

    def face(self, name: str, corners, places, shade: float = 1.0) -> None:
        self.mesh.texture(name, f"gfx/{name}.png")
        self.mesh.face(corners, places, name, gray(shade))
        self.faces.append(corners)
        self.painted.append((name, corners, places))

    def slope(self, name: str, eave, ridge, shade: float = 1.0, below: bool = False) -> None:
        """A piece of a roof between two places at its eave and two at its ridge, both from
        left to right as seen from outside. It is as long as two pictures."""
        middle = [[(p + q) / 2 for p, q in zip(low, high)] for low, high in zip(eave, ridge)]
        for (la, lb), (ha, hb) in ((eave, middle), (middle, ridge)):
            corners, places = [la, ha, hb, lb], [(0, 64), (0, 0), (64, 0), (64, 64)]
            self.face(name, corners[::-1] if below else corners, places[::-1] if below else places, shade)


def _wall(built, names, start, way, yaw, shade=1.0, wide=PIECE):
    """Pieces beside each other, whose middles begin half a piece after `start`."""
    for i, name in enumerate(names):
        if name:
            far = (i + 0.5) * wide
            built.add(name, (start[0] + way[0] * far, 0, start[1] + way[1] * far), yaw, shade)


def _gable(built, name, a, b, base, rise, scale, shade=1.0):
    """The triangle below a roof, from `a` to `b` as seen from outside, in upright strips. Its
    picture is that of a wall, of which 8 pixels are `scale` units."""
    long = math.dist(a, b)
    count = round(long / PIECE)
    size = built.models[name]["size"]

    def place(part, up):
        x, z = (p + (q - p) * part for p, q in zip(a, b))
        return x, base + up, z

    def top(part):
        return rise * (1 - abs(2 * part - 1))

    for i in range(count):
        left, right = i / count, (i + 1) / count
        high = [top(left), top(right)]
        # The pieces of a wall are as long as one is wide, and its foot is left out.
        down = [size[1] * 0.75 - up * 8 * scale for up in high]
        corners = [place(left, 0), place(left, high[0]), place(right, high[1]), place(right, 0)]
        places = [(0, size[1] * 0.75), (0, max(0, down[0])), (size[0], max(0, down[1])), (size[0], size[1] * 0.75)]
        if high[0] == 0:
            corners.pop(1), places.pop(1)
        if high[1] == 0:
            corners.pop(2), places.pop(2)
        built.face(name, corners, places, shade)


def _roof(built, name, area, along_x, base, rise, over=1.2, shade=1.0, below=False):
    """Both slopes of a roof over an area, whose ridge goes along `x` or `z`."""
    x0, z0, x1, z1 = area
    half = ((z1 - z0) if along_x else (x1 - x0)) / 2
    drop = over * rise / half
    length = (x1 - x0) if along_x else (z1 - z0)
    if below:
        over = drop = 0
    for i in range(round(length / PIECE)):
        for side in (-1, 1):
            a, b = i * PIECE, (i + 1) * PIECE
            if along_x:
                mid = (z0 + z1) / 2
                ends = [x0 + a, x0 + b] if side < 0 else [x0 + b, x0 + a]
                eave = [(x, base - drop, mid + side * (half + over)) for x in ends]
                ridge = [(x, base + rise, mid) for x in ends]
            else:
                mid = (x0 + x1) / 2
                ends = [z0 + b, z0 + a] if side < 0 else [z0 + a, z0 + b]
                eave = [(mid + side * (half + over), base - drop, z) for z in ends]
                ridge = [(mid, base + rise, z) for z in ends]
            built.slope(name, eave, ridge, shade, below)


def house(models) -> Built:
    built = Built("The house.", models)
    x0, z0, x1, z1 = plan.HOUSE
    plain, window, door = "wall", "wall_window", "wall_door"
    _wall(built, (window, plain, window, door, window, plain), (x0, z0), (1, 0), 0)
    _wall(built, (window, plain, window, plain, window, plain), (x1, z1), (-1, 0), 180)
    _wall(built, (plain, window, plain, window), (x1, z0), (0, 1), -90)
    _wall(built, (window, plain, window, plain), (x0, z1), (0, -1), 90)
    _gable(built, plain, (x1, z0), (x1, z1), HOUSE_HIGH, 12, 1)
    _gable(built, plain, (x0, z1), (x0, z0), HOUSE_HIGH, 12, 1)
    _roof(built, "shingles", plan.HOUSE, True, HOUSE_HIGH, 12)
    return built


def barn(models) -> Built:
    built = Built("The barn, from outside and inside.", models)
    x0, z0, x1, z1 = plan.BARN
    out, old = "barn_wall", "barn_inside"
    # The way in is from the south, at the third and fourth piece, and the way out to the west.
    _wall(built, (out, out, None, None, out), (x0, z0), (1, 0), 0)
    _wall(built, (out,) * 5, (x1, z1), (-1, 0), 180)
    _wall(built, (out,) * 5, (x1, z0), (0, 1), -90)
    _wall(built, (out, None, None, out, out), (x0, z1), (0, -1), 90)
    built.add("barn_gate", (x0 + 24, 0, z0), 0)
    built.add("barn_gate", (x0, 0, z1 - 16), 90)
    near = 0.25
    _wall(built, (old, None, None, old, old), (x1, z0 + near), (-1, 0), 180, DUSK)
    _wall(built, (old,) * 5, (x0, z1 - near), (1, 0), 0, DUSK)
    _wall(built, (old,) * 5, (x1 - near, z1), (0, -1), 90, DUSK * 0.9)
    _wall(built, (old, old, None, None, old), (x0 + near, z0), (0, 1), -90, DUSK * 0.9)
    for z, a, b in ((z0, x0, x1), (z1, x1, x0)):
        _gable(built, out, (a, z), (b, z), BARN_HIGH, 14, 0.7)
        inner = z + (near if z == z0 else -near)
        _gable(built, old, (b, inner), (a, inner), BARN_HIGH, 14, 0.7, DUSK * 0.8)
    _roof(built, "tin", plan.BARN, False, BARN_HIGH, 14)
    _roof(built, "rafters", plan.BARN, False, BARN_HIGH, 13.7, shade=DUSK * 0.7, below=True)
    return built


def fence(models) -> Built:
    """Around the whole garden, seen from inside. It follows the ground."""
    built = Built("The fence.", models)
    east, north = plan.EAST, plan.NORTH
    corners = ((-east, north), (east, north), (east, -north), (-east, -north))
    for a, b in zip(corners, corners[1:] + corners[:1]):
        count = round(math.dist(a, b) / 16)
        for i in range(count):
            ends = [[p + (q - p) * n / count for p, q in zip(a, b)] for n in (i, i + 1)]
            low = [plan.ground_high(*end) for end in ends]
            (ax, az), (bx, bz) = ends
            built.face("fence", [(ax, low[0], az), (ax, low[0] + 5.5, az), (bx, low[1] + 5.5, bz), (bx, low[1], bz)],
                       [(0, 48), (0, 0), (128, 0), (128, 48)])
    return built


def start(models) -> Built:
    """Two brooms, with a banner between them over the road, seen from both sides."""
    built = Built("What hangs over the start line.", models)
    built.add("broom", (-7.0, 0, 0))
    built.add("broom", (7.0, 0, 0), 180)
    for yaw in (0, 180):
        built.add("banner", (0, 5.4, 0), yaw)
    return built


def crossed(models, name: str) -> Built:
    """A plant of two sheets that go through each other, each seen from both sides."""
    built = Built(f"Two sheets with a picture of {name}.", models)
    for yaw in (0, 90, 180, 270):
        built.add(name, (0, 0, 0), yaw)
    return built


def mirrored(models, name: str) -> Built:
    """A model with left and right changed."""
    built = Built(f"The {name} for the other way.", models)
    for face in models[name]["faces"]:
        built.face(name, [(-x, y, z) for x, y, z, _, _ in reversed(face)], [place[3:] for place in reversed(face)])
    return built
