"""Faces with a colour at each corner, and the `.mesh` files made of them.

`x` goes to the right, `y` up and `z` away, in units of the game. Corners go clockwise from where a
face is seen.
"""

import dataclasses
import math
import pathlib

GAME = pathlib.Path(__file__).resolve().parent.parent.parent / "examples/undergrounds"

WHITE = (1.0, 1.0, 1.0)


def ink(colour: tuple, by: float = 1.0) -> str:
    """A colour in parts of 1, darkened, as a mesh has it."""
    return "#" + "".join(f"{round(255 * min(1.0, max(0.0, part * by))):02x}" for part in colour)


@dataclasses.dataclass
class Face:
    corners: list
    # A colour for all corners, or one for each.
    colours: list
    texture: str | None = None
    places: list | None = None
    mix: str | None = None


class Mesh:
    """A solid shape, piece by piece."""

    def __init__(self, smooth: int | None = None) -> None:
        self.faces: list[Face] = []
        self.smooth = smooth

    def face(self, corners, colour=WHITE, dim=1.0, texture=None, places=None, mix=None) -> None:
        """`dim` darkens it: a number, or one for each corner."""
        dims = dim if isinstance(dim, (tuple, list)) else [dim] * len(corners)
        colours = [ink(colour, by) for by in dims]
        self.faces.append(Face([tuple(c) for c in corners], colours, texture, places, mix))

    def box(self, low: tuple, high: tuple, colour, bottom=0.6, top=1.0, under=False) -> None:
        """A box, darker below. Its lower side is left out unless `under`."""
        (a, b, c), (d, e, f) = low, high
        at = [(x, y, z) for y in (b, e) for x, z in ((a, c), (d, c), (d, f), (a, f))]
        sides = [(7, 6, 5, 4), (4, 5, 1, 0), (5, 6, 2, 1), (6, 7, 3, 2), (7, 4, 0, 3)]
        for side in sides + ([(0, 1, 2, 3)] if under else []):
            self.face([at[n] for n in side], colour, [top if n > 3 else bottom for n in side])

    def lathe(self, rings: list[tuple], sides: int = 6, turn: float = 0.5, open_below=False) -> None:
        """A shape around `y`: rings of (y, half its width, half its depth, x and z of its middle,
        colour of what is below it, light), the first on top. `colour` may be a function of the side."""
        def places(ring):
            y, wide, deep, (x, z), *_ = ring
            angles = [2 * math.pi * (side + turn) / sides for side in range(sides)]
            return [(x + wide * math.sin(a), y, z + deep * math.cos(a)) for a in angles]

        def colour(ring, side):
            return ring[4](side) if callable(ring[4]) else ring[4]

        for upper, lower in zip(rings, rings[1:]):
            above, below = places(upper), places(lower)
            for side in range(sides):
                on = (side + 1) % sides
                self.face([above[side], below[side], below[on], above[on]], colour(upper, side),
                          [upper[5], lower[5], lower[5], upper[5]])
        for ring, top in ((rings[0], True), (rings[-1], False)):
            if not top and open_below:
                continue
            y, _, _, (x, z), *_ = ring
            around = places(ring)
            for side in range(sides):
                on = (side + 1) % sides
                corners = [(x, y, z), around[side], around[on]] if top else [(x, y, z), around[on], around[side]]
                self.face(corners, colour(ring, side), ring[5])

    def add(self, other: "Mesh", shift=(0, 0, 0)) -> None:
        for one in other.faces:
            corners = [tuple(a + b for a, b in zip(at, shift)) for at in one.corners]
            self.faces.append(dataclasses.replace(one, corners=corners))

    def scaled(self, by: float) -> "Mesh":
        made = Mesh(self.smooth)
        made.faces = [dataclasses.replace(one, corners=[tuple(v * by for v in at) for at in one.corners]) for one in self.faces]
        return made

    def text(self) -> str:
        points, lines, textures = {}, [], set()
        for one in self.faces:
            words = []
            for i, at in enumerate(one.corners):
                key = tuple(round(v, 3) + 0.0 for v in at)
                name = points.setdefault(key, f"p{len(points)}")
                place = f"{one.places[i][0]},{one.places[i][1]}:" if one.texture else ""
                words.append(f"{name}:{place}{one.colours[i]}")
            if len({word.split(":")[0] for word in words}) < 3:
                continue
            if one.texture:
                textures.add(one.texture)
                words.append(f"texture={one.texture}")
            if one.mix:
                words.append(f"mix={one.mix}")
            lines.append("face " + " ".join(words))
        head = [f"smooth {self.smooth}"] if self.smooth is not None else []
        head += [f"texture {name} gfx/{name}.png" for name in sorted(textures)]
        head += [f"point {name} {x:g} {y:g} {z:g}" for (x, y, z), name in points.items()]
        return "\n".join(head + lines) + "\n"

    def volume(self) -> float:
        """What a closed shape holds. It is below 0 if its faces look inwards."""
        whole = 0.0
        for one in self.faces:
            a = one.corners[0]
            for b, c in zip(one.corners[1:], one.corners[2:]):
                whole += a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])
        return whole / 6

    def save(self, name: str) -> None:
        # From above one hardly sees the difference: the far side of a barrel looks like a barrel.
        if not name.startswith("rooms/") and self.volume() <= 0:
            raise ValueError(f"the faces of {name} look inwards")
        path = GAME / "models" / f"{name}.mesh"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(self.text(), encoding="utf-8")
