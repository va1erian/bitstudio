"""Faces with a colour at each corner, the light on them, and the `.mesh` files made of them.

`x` goes to the right, `y` up and `z` away, in units of the game.
"""

import dataclasses

import numpy as np

# Limits of a mesh, a little below those of `rivet-mir/src/space.rs`.
POINTS, FACES = 1000, 2000
# Units of Rivet3D in one of the design, which is a cell of a room. Faces are sorted in steps of a
# quarter of a unit, so people have to be large to be sorted well: see `sorting.py`.
LARGE = 4


@dataclasses.dataclass
class Lamp:
    at: tuple
    color: tuple
    reach: float


@dataclasses.dataclass
class Light:
    """What falls on everything: light from above, from a side, and from lamps."""

    sky: tuple
    ground: tuple
    sun: tuple = (0.0, 0.0, 0.0)
    way: tuple = (0.45, 0.75, -0.5)
    lamps: tuple = ()

    def on(self, at, normal) -> np.ndarray:
        up = normal[1] * 0.5 + 0.5
        light = np.array(self.sky) * up + np.array(self.ground) * (1 - up)
        way = np.array(self.way) / np.linalg.norm(self.way)
        light = light + np.array(self.sun) * max(0.0, float(way @ normal))
        for lamp in self.lamps:
            to = np.array(lamp.at) - at
            far = np.linalg.norm(to)
            if far >= lamp.reach:
                continue
            # Half around the corner, as light comes back from walls.
            along = max(0.0, float(to @ normal) / max(far, 1e-6) * 0.7 + 0.3)
            light = light + np.array(lamp.color) * along * (1 - far / lamp.reach) ** 1.6
        return light


@dataclasses.dataclass
class Face:
    corners: list
    normals: list
    color: tuple = (1.0, 1.0, 1.0)
    texture: str | None = None
    places: list | None = None
    glows: bool = False
    # Darker corners, where little light gets in.
    dim: tuple = (1.0, 1.0, 1.0, 1.0)


def flat_normal(corners) -> np.ndarray:
    """Where a face looks whose corners go clockwise."""
    a, b, c = (np.array(corner, float) for corner in corners[:3])
    way = np.cross(b - a, c - a)
    return way / max(np.linalg.norm(way), 1e-9)


def face(corners, **rest) -> Face:
    normal = flat_normal(corners)
    return Face([np.array(c, float) for c in corners], [normal] * len(corners), **rest)


def screen(value: float) -> int:
    """A byte of a picture for an amount of light."""
    return round(255 * min(1.0, max(0.0, value)) ** (1 / 2.2))


def turned(faces, yaw, at, size=1.0) -> list:
    """Faces turned about `y` by degrees, and moved."""
    angle = np.radians(yaw)
    turn = np.array([[np.cos(angle), 0, np.sin(angle)], [0, 1, 0], [-np.sin(angle), 0, np.cos(angle)]])
    return [dataclasses.replace(one, corners=[turn @ c * size + np.array(at) for c in one.corners],
                                normals=[turn @ n for n in one.normals]) for one in faces]


def turning(places) -> list[int]:
    """The corners of a face at which it turns. Cutting leaves some that are at the same place as
    another, or on a line between two."""
    kept = [i for i, place in enumerate(places) if place not in places[:i]]
    for i in list(kept):
        where = kept.index(i)
        before, here, after = (np.array(places[kept[(where + step) % len(kept)]]) for step in (-1, 0, 1))
        if np.linalg.norm(np.cross(here - before, after - here)) < 1e-3:
            kept.remove(i)
            if len(kept) < 3:
                break
    return kept


def meshes(faces, light: Light) -> list[str]:
    """The texts of `.mesh` files that together hold all faces, lit."""
    texts, points, lines, textures = [], {}, [], set()

    def close():
        if lines:
            head = [f"texture {name} gfx/{name}.png" for name in sorted(textures)]
            head += [f"point {name} {x} {y} {z}" for (x, y, z), name in points.items()]
            texts.append("\n".join(head + lines) + "\n")
        points.clear(), lines.clear(), textures.clear()

    for one in faces:
        if len(points) + 4 > POINTS or len(lines) >= FACES:
            close()
        words = []
        keys = [tuple(round(float(v) * LARGE, 2) + 0.0 for v in at) for at in one.corners]
        kept = turning(keys)
        if len(kept) < 3:
            continue
        for i in kept:
            at, normal, key = one.corners[i], one.normals[i], keys[i]
            name = points.setdefault(key, f"p{len(points)}")
            shine = np.ones(3) if one.glows else light.on(at, normal) * one.dim[i]
            r, g, b = (screen(c * s) for c, s in zip(one.color, shine))
            place = f"{one.places[i][0]},{one.places[i][1]}:" if one.texture else ""
            words.append(f"{name}:{place}#{r:02x}{g:02x}{b:02x}")
        if one.texture:
            textures.add(one.texture)
            words.append(f"texture={one.texture}")
        lines.append("face " + " ".join(words))
    close()
    return texts
