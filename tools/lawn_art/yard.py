"""Puts the garden together: its ground, the road, shadows, buildings and the level."""

import json
import math
import pathlib

import numpy as np
from shapely import constrained_delaunay_triangles
from shapely.geometry import MultiPoint, Point, Polygon, box
from shapely.ops import unary_union

import plan
from meshes import Mesh
from placing import Road
from plots import WIDE, Plots

# What the ground is drawn behind, so that whatever stands on it covers it, in units.
BEHIND = {"ground": 15, "road": 7, "shade": 4}
# The light that is left in the barn.
DUSK = 0.62
SHADOW = "#1c2c50"


class Models:
    """The faces of the baked models, by their names."""

    def __init__(self, renders: pathlib.Path):
        self.renders = renders
        self.known: dict[str, dict] = {}

    def __getitem__(self, name: str) -> dict:
        if name not in self.known:
            self.known[name] = json.loads((self.renders / f"{name}.json").read_text("utf-8"))
        return self.known[name]


def lie_on(x: float, z: float) -> float:
    """How high the ground is as it is drawn, which is even from corner to corner of a square."""
    cell = plan.CELL
    x0, z0 = math.floor(x / cell) * cell, math.floor(z / cell) * cell
    x0, z0 = min(x0, plan.EAST - cell), min(z0, plan.NORTH - cell)
    right, up = (x - x0) / cell, (z - z0) / cell
    a, b, c, d = (plan.ground_high(x0 + dx, z0 + dz) for dx, dz in ((0, 0), (0, cell), (cell, cell), (cell, 0)))
    # A machine cuts a square of four corners from the second to the last.
    if right + up <= 1:
        return a + (d - a) * right + (b - a) * up
    return c + (b - c) * (1 - right) + (d - c) * (1 - up)


def gray(part: float, warm: float = 0.0) -> str:
    return "#" + "".join(f"{round(255 * min(1, max(0, part * (1 + tint)))):02x}" for tint in (warm, 0, -warm))


def ground() -> Plots:
    """The garden in squares. The lawn is mown in stripes."""
    found = Plots("ground", "The ground of the garden.", WIDE)
    dice = np.random.default_rng(3)
    cell = plan.CELL
    for x0 in range(-plan.EAST, plan.EAST, cell):
        for z0 in range(-plan.NORTH, plan.NORTH, cell):
            middle = (x0 + cell / 2, z0 + cell / 2)
            if plan.inside(plan.HOUSE, *middle):
                continue
            kind = plan.surface(*middle)
            inside = kind == "boards"
            texture = {"boards": "floor"}.get(kind, kind)
            stripe = 1.0 if (x0 // cell) % 2 else 0.86
            # One shade for each face: with one for each corner, a console has room for fewer.
            bright = DUSK if inside else dice.uniform(0.94, 0.98) * (stripe if kind == "grass" else 1.0)
            shade = gray(bright, 0.03 if kind == "grass" and stripe == 1 else 0)
            # Straight lines bend less on small faces.
            size = cell // 2 if kind == "flags" else cell
            for x1 in range(x0, x0 + cell, size):
                for z1 in range(z0, z0 + cell, size):
                    corners, places = [], []
                    for x, z in ((x1, z1), (x1, z1 + size), (x1 + size, z1 + size), (x1 + size, z1)):
                        corners.append((x, 0.0 if inside else lie_on(x, z), z))
                        places.append(((x - x0) * 8, 64 - (z - z0) * 8))
                    found.face(middle, corners, places, texture, colors=shade)
    return found


def _corners(shape, least: float) -> list:
    """The corners of faces that make up a shape, clockwise from above."""
    found = []
    for piece in getattr(shape, "geoms", [shape]):
        if piece.geom_type != "Polygon" or piece.area < least:
            continue
        whole = not piece.interiors and len(piece.exterior.coords) <= 5 and piece.convex_hull.area - piece.area < 1e-6
        for part in [piece] if whole else constrained_delaunay_triangles(piece).geoms:
            points = list(part.exterior.coords)[:-1]
            found.append(points[::-1] if part.exterior.is_ccw else points)
    return found


def road_plots(road: Road) -> Plots:
    """The road, a face from stop to stop. It has no walls or floors of its own."""
    found = Plots("road", "The road.", WIDE)
    count = len(road.middle)
    for i in range(count):
        near, far = i, (i + 1) % count
        middle = (road.middle[near] + road.middle[far]) / 2
        kind, texture = plan.surface(*middle), "chalk"
        if kind in ("grass", "soil"):
            texture = "track"
        corners = []
        for stop, side in ((near, -1), (far, -1), (far, 1), (near, 1)):
            x, z = road.middle[stop] + road.rights[stop] * side * plan.HALF_ROAD
            corners.append((x, lie_on(x, z), z))
        low = 64 - i % 2 * 32
        shade = gray(DUSK if kind == "boards" else 1.0)
        found.face(middle, corners, ((0, low), (0, low - 32), (64, low - 32), (64, low)), texture, colors=shade)
    x, z = road.middle[0]
    corners = [(x + dx, lie_on(x, z), z + dz) for dx, dz in ((-1.2, 4.5), (1.2, 4.5), (1.2, -4.5), (-1.2, -4.5))]
    found.face((x, z), corners, ((0, 32), (0, 0), (128, 0), (128, 32)), "checks")
    return found


def _cast(faces) -> list[Polygon]:
    """Where the shadows of faces fall on the ground, which is taken to be even around them."""
    found = []
    for corners in faces:
        points = []
        for x, y, z in corners:
            down = max(0.0, y - lie_on(np.clip(x, -88, 88), np.clip(z, -72, 72))) / -plan.SUN[1]
            points.append((x + plan.SUN[0] * down, z + plan.SUN[2] * down))
        hull = MultiPoint(points).convex_hull
        if hull.area > 0.02:
            found.append(hull)
    return found


class Shadows:
    """All that lies in the shade."""

    def __init__(self, faces):
        under_roofs = unary_union([box(*plan.HOUSE), box(*plan.BARN)])
        shape = unary_union(_cast(faces)).buffer(0.25).buffer(-0.25).simplify(1.3)
        self.shape = shape.difference(under_roofs).intersection(box(-88, -72, 88, 72))

    def dark(self, x: float, z: float) -> bool:
        return plan.inside(plan.BARN, x, z) or self.shape.contains(Point(x, z))

    def plots(self) -> Plots:
        found = Plots("shade", "Shadows on a plot of the garden.", WIDE)
        cell = plan.CELL
        for x in range(-plan.EAST, plan.EAST, cell):
            for z in range(-plan.NORTH, plan.NORTH, cell):
                part = self.shape.intersection(box(x, z, x + cell, z + cell))
                for piece in getattr(part, "geoms", [part]):
                    for points in _corners(piece.simplify(0.8), 3.0):
                        found.face((x + 1, z + 1), [(a, lie_on(a, b), b) for a, b in points], colors=SHADOW, mix="half")
        return found


def quarter(x: float, z: float) -> str:
    """Which quarter of the garden a place is in. A mesh cannot hold all of it."""
    return ("north" if z >= 0 else "south") + ("east" if x >= 0 else "west")


def solids(boxes: list[Polygon]) -> dict[str, Mesh]:
    """Upright walls around what stops cars. Nobody sees them."""
    found = {}
    for shape in boxes:
        name = quarter(shape.centroid.x, shape.centroid.y)
        mesh = found.setdefault(name, Mesh("What stops cars in a quarter of the garden. It is hidden."))
        points = list(shape.exterior.coords)[:-1]
        if not shape.exterior.is_ccw:
            points.reverse()
        for (ax, az), (bx, bz) in zip(points, points[1:] + points[:1]):
            low = min(plan.ground_high(ax, az), plan.ground_high(bx, bz)) - 1
            # Clockwise from outside, where they are seen.
            mesh.face([(ax, low, az), (ax, low + 9, az), (bx, low + 9, bz), (bx, low, bz)])
    return found


def around(put) -> Polygon:
    """The box that stops cars at something."""
    wide, long = put.solid[0] / 2, put.solid[1] / 2
    corners = [plan.turned((x, 0, z), put.yaw) for x, z in ((-wide, -long), (wide, -long), (wide, long), (-wide, long))]
    return Polygon([(put.x + x, put.z + z) for x, _, z in corners])


def write_sky(folder: pathlib.Path, brightness: tuple) -> None:
    """What is around the garden, a quarter as large as it is drawn. The sun shines on it like on
    everything, so all of it looks at the sun, and its colour takes back what is too much of
    that, `brightness`. Only an OBJ file can say where points look."""
    sun = [-part / math.hypot(*plan.SUN) for part in plan.SUN]
    color = " ".join(f"{min(1.0, 1 / part):.3f}" for part in brightness)
    points, places, faces = [], [], []
    sides, far = 12, 60.0
    for i in range(sides):
        a, b = (math.tau * n / sides for n in (i, i + 1))
        left = i % 4 / 4
        for t, y, u, v in ((a, -3.0, left, 0), (b, -3.0, left + 0.25, 0), (b, 28.0, left + 0.25, 1), (a, 28.0, left, 1)):
            points.append(f"v {far * math.sin(t):.3f} {y} {-far * math.cos(t):.3f} {color}")
            places.append(f"vt {u} {v}")
        # Normals count where they differ, so there are two that nearly do not.
        faces.append("f " + " ".join(f"{4 * i + n}/{4 * i + n}/{n % 2 + 1}" for n in (1, 2, 3, 4)))
    normals = [f"vn {sun[0]:.4f} {sun[1]:.4f} {-sun[2]:.4f}", f"vn {sun[0]:.4f} {sun[1]:.4f} {-sun[2] + 0.01:.4f}"]
    text = ["# The sky and the trees of the neighbours. Made by tools/lawn_art/make.py.", "mtllib sky.mtl",
            *points, *places, *normals, "usemtl sky", *faces]
    (folder / "sky.obj").write_text("\n".join(text) + "\n", "utf-8", newline="\n")
    (folder / "sky.mtl").write_text("newmtl sky\nKd 1 1 1\nmap_Kd ../gfx/sky.png\n", "utf-8", newline="\n")
