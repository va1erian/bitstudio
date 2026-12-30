"""What is put together from pieces: walls, and what hangs over the road."""

from meshes import Mesh
from plan import gray, turned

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


def wall(built, names, start, way, yaw, shade=1.0, wide=PIECE):
    """Pieces of a wall beside each other, whose middles begin half a piece after `start`."""
    for i, name in enumerate(names):
        if name:
            far = (i + 0.5) * wide
            built.add(name, (start[0] + way[0] * far, 0, start[1] + way[1] * far), yaw, shade)


def start(models, pole: str = "broom") -> Built:
    """Two brooms or other poles, with a banner between them over the road, seen from both sides."""
    built = Built("What hangs over the start line.", models)
    built.add(pole, (-7.0, 0, 0))
    built.add(pole, (7.0, 0, 0), 180)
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


def trusses(models, area: tuple, high: float, step: float = 44.0) -> Built:
    """Girders over a hall, from its south to its north, seen from both sides. Between them is glass."""
    built = Built("What carries the roof of glass.", models)
    x0, z0, x1, z1 = area
    long = 2 * PIECE
    for i in range(round((x1 - x0) / step)):
        x = x0 + (i + 0.5) * step
        for n in range(round((z1 - z0) / long + 0.01)):
            for yaw in (90, -90):
                built.add("girder", (x, high - 3, z0 + (n + 0.5) * long), yaw)
    built.faces.clear()
    return built
