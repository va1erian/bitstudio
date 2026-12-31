"""Faces with a colour at each corner, and the `.mesh` files made of them.

`x` goes to the right, `y` up and `z` away, in units of the game. Corners go clockwise from where a
face is seen.
"""

import contextlib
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


def plain(rings: list[tuple]) -> list[tuple]:
    """The rings of a loft without those that it would nearly have the same shape and colours without."""
    most, kept, left_out = max(ring[1] for ring in rings), [rings[0]], []
    for ring, after in zip(rings[1:], rings[2:]):
        before = kept[-1]

        def is_near(one: tuple) -> bool:
            part = (before[0] - one[0]) / ((before[0] - after[0]) or 1)
            return abs(one[1] - before[1] - (after[1] - before[1]) * part) < most * 0.16
        if ring[5] == before[5] and all(is_near(one) for one in (*left_out, ring)):
            left_out.append(ring)
        else:
            kept.append(ring)
            left_out = []
    return [*kept, rings[-1]]


@contextlib.contextmanager
def far_away(least: float):
    """Makes all meshes in it rough."""
    Mesh.rough = least
    try:
        yield
    finally:
        Mesh.rough = 0.0


class Mesh:
    """A solid shape, piece by piece."""
    # For a mesh that is seen from far away: how large a piece has to be so that it is not left out. Round things then
    # have few sides and rings, and nothing is smooth. 0 is for one that has it all.
    rough = 0.0

    def __init__(self, smooth: int | None = None) -> None:
        self.faces: list[Face] = []
        self.smooth = None if Mesh.rough else smooth

    def face(self, corners, colour=WHITE, dim=1.0, texture=None, places=None, mix=None) -> None:
        """`dim` darkens it: a number, or one for each corner."""
        dims = dim if isinstance(dim, (tuple, list)) else [dim] * len(corners)
        colours = [ink(colour, by) for by in dims]
        self.faces.append(Face([tuple(c) for c in corners], colours, texture, places, mix))

    def box(self, low: tuple, high: tuple, colour, bottom=0.6, top=1.0, under=False) -> None:
        """A box, darker below. Its lower side is left out unless `under`. A small one is not worth it far away."""
        if Mesh.rough and max(b - a for a, b in zip(low, high)) < Mesh.rough:
            return
        (a, b, c), (d, e, f) = low, high
        at = [(x, y, z) for y in (b, e) for x, z in ((a, c), (d, c), (d, f), (a, f))]
        sides = [(7, 6, 5, 4), (4, 5, 1, 0), (5, 6, 2, 1), (6, 7, 3, 2), (7, 4, 0, 3)]
        for side in sides + ([(0, 1, 2, 3)] if under and not Mesh.rough else []):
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

    def loft(self, rings: list[tuple], sides: int = 6, turn: float = 0.0, ends=(True, True)) -> "Mesh":
        """A skin over rings, the first on top: (y, half its width, half its depth, x, z, colour of what is below
        it, light, how square it is: 2 is round). `ends` says which ones are closed."""
        if Mesh.rough:
            if max(rings[0][0] - rings[-1][0], *(2 * ring[1] for ring in rings)) < Mesh.rough:
                return self
            rings, sides = plain(rings), min(sides, 7 if sides > 9 else 5 if sides > 6 else 4)
        def places(ring):
            y, wide, deep, x, z, *_ = ring
            power = 2 / (ring[7] if len(ring) > 7 else 2)
            made = []
            for side in range(sides):
                a = 2 * math.pi * (side + turn) / sides
                s, c = math.sin(a), math.cos(a)
                made.append((x + wide * math.copysign(abs(s) ** power, s), y, z + deep * math.copysign(abs(c) ** power, c)))
            return made

        def colour(ring, side):
            """A function of how far to the front a side looks, from 1 to -1, and on which side it is."""
            middle = 2 * math.pi * (side + 0.5 + turn) / sides
            return ring[5](math.cos(middle), math.sin(middle)) if callable(ring[5]) else ring[5]

        for upper, lower in zip(rings, rings[1:]):
            above, below = places(upper), places(lower)
            for side in range(sides):
                on = (side + 1) % sides
                self.face([above[side], below[side], below[on], above[on]], colour(upper, side), [upper[6], lower[6], lower[6], upper[6]])
        for ring, top, shut in ((rings[0], True, ends[0]), (rings[-1], False, ends[1])):
            # A tip needs nothing to close it.
            if shut and max(ring[1:3]) > 0.08:
                around = places(ring) if top else places(ring)[::-1]
                for side in range(1, sides - 1, 2):
                    self.face([around[0], *around[side:side + 3]], ring[5] if not callable(ring[5]) else ring[5](0, 0), ring[6])
        return self

    def mirrored(self) -> "Mesh":
        """Left for right."""
        made = Mesh(self.smooth)
        for one in self.faces:
            made.faces.append(dataclasses.replace(one, corners=[(-x, y, z) for x, y, z in reversed(one.corners)], colours=one.colours[::-1],
                                                  places=one.places and one.places[::-1]))
        return made

    def slab(self, outline: list[tuple], thick: float, colour, light=(1.0, 0.8)) -> "Mesh":
        """A flat piece of cloth or a board: an outline (x, y, z), and how thick it is along `z`, to either side."""
        made = Mesh()
        front, back = [(x, y, z + thick) for x, y, z in outline], list(outline)
        lights = [light[0] if n in (0, len(outline) - 1) else light[1] for n in range(len(outline))]
        for n in range(1, len(outline) - 1):
            made.face([back[0], back[n], back[n + 1]], colour, [lights[0], lights[n], lights[n + 1]])
            made.face([front[0], front[n + 1], front[n]], colour, [lights[0], lights[n + 1], lights[n]])
        for n, a in enumerate(back):
            on = (n + 1) % len(back)
            made.face([a, front[n], front[on], back[on]], colour, 0.7)
        if made.volume() < 0:
            made.turn_out()
        self.add(made)
        return self

    def turn_out(self) -> None:
        """Makes faces that look inwards look out."""
        for one in self.faces:
            one.corners.reverse()
            one.colours.reverse()
            if one.places:
                one.places.reverse()

    def add(self, other: "Mesh", shift=(0, 0, 0)) -> None:
        for one in other.faces:
            corners = [tuple(a + b for a, b in zip(at, shift)) for at in one.corners]
            self.faces.append(dataclasses.replace(one, corners=corners))

    def centred(self) -> tuple["Mesh", tuple]:
        """The same around its middle, and where that is. What the camera does not see is left out by how far a mesh
        reaches from where it is put, so that is to be little."""
        corners = [at for one in self.faces for at in one.corners]
        middle = tuple(round((min(at[n] for at in corners) + max(at[n] for at in corners)) / 2, 2) for n in range(3))
        made = Mesh(self.smooth)
        made.faces = [dataclasses.replace(one, corners=[tuple(v - m for v, m in zip(at, middle)) for at in one.corners]) for one in self.faces]
        return made, middle

    def before_wall(self) -> "Mesh":
        """Without the faces that nobody can see of something on a wall, whose back is at `z = 0`: those that look at the
        wall, and those that look down and are lower than a knee."""
        def is_seen(one: Face) -> bool:
            a, b, c = one.corners[:3]
            u, v = [p - q for p, q in zip(b, a)], [p - q for p, q in zip(c, a)]
            x, y, z = u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]
            long = math.sqrt(x * x + y * y + z * z) or 1.0
            return z / long < 0.3 and not (y / long < -0.7 and max(at[1] for at in one.corners) < 3.0)
        self.faces = [one for one in self.faces if is_seen(one)]
        return self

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
        # From above one hardly sees the difference: the far side of a barrel looks like a barrel. Rooms have no
        # outside, and what is far away lacks too many faces to tell.
        if not name.startswith("rooms/") and "_far" not in name and self.volume() <= 0:
            raise ValueError(f"the faces of {name} look inwards")
        path = GAME / "models" / f"{name}.mesh"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(self.text(), encoding="utf-8")
