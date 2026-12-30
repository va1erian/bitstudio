"""Puts a track together: its ground, the road, shadows, and what stops cars."""

import json
import math
import pathlib

import numpy as np
from shapely import constrained_delaunay_triangles
from shapely.geometry import MultiPoint, Point, Polygon, box
from shapely.ops import unary_union

import plan
from meshes import Mesh
from route import Road
from plots import WIDE, Plots

# What the ground is drawn behind, so that whatever stands on it covers it, in units.
BEHIND = {"ground": 15, "road": 7, "shade": 4}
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


def lie_on(place, x: float, z: float) -> float:
    """How high the ground is as it is drawn, which is even from corner to corner of a square."""
    cell = plan.CELL
    x0, z0 = math.floor(x / cell) * cell, math.floor(z / cell) * cell
    x0, z0 = min(x0, plan.EAST - cell), min(z0, plan.NORTH - cell)
    right, up = (x - x0) / cell, (z - z0) / cell
    a, b, c, d = (place.ground_high(x0 + dx, z0 + dz) for dx, dz in ((0, 0), (0, cell), (cell, cell), (cell, 0)))
    # A machine cuts a square of four corners from the second to the last.
    if right + up <= 1:
        return a + (d - a) * right + (b - a) * up
    return c + (b - c) * (1 - right) + (d - c) * (1 - up)


def ground(place) -> Plots:
    """The ground in squares."""
    found = Plots("ground", "The ground.", WIDE)
    dice = np.random.default_rng(3)
    cell = plan.CELL
    for x0 in range(-plan.EAST, plan.EAST, cell):
        for z0 in range(-plan.NORTH, plan.NORTH, cell):
            middle = (x0 + cell / 2, z0 + cell / 2)
            tile = place.tile(*middle, dice)
            if tile is None:
                continue
            # One shade for each face: with one for each corner, a console has room for fewer.
            for x1 in range(x0, x0 + cell, tile.size):
                for z1 in range(z0, z0 + cell, tile.size):
                    corners, places = [], []
                    for x, z in ((x1, z1), (x1, z1 + tile.size), (x1 + tile.size, z1 + tile.size), (x1 + tile.size, z1)):
                        corners.append((x, lie_on(place, x, z) if tile.high is None else tile.high, z))
                        places.append(((x - x0) * 8, 64 - (z - z0) * 8))
                    found.face(middle, corners, places, tile.texture, colors=tile.shade)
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


def road_plots(place, road: Road) -> Plots:
    """The road, a face from stop to stop. It has no walls or floors of its own."""
    found = Plots("road", "The road.", WIDE)
    count = len(road.middle)
    for i in range(count):
        near, far = i, (i + 1) % count
        middle = (road.middle[near] + road.middle[far]) / 2
        texture, shade = place.road_at(*middle)
        corners = []
        for stop, side in ((near, -1), (far, -1), (far, 1), (near, 1)):
            x, z = road.middle[stop] + road.rights[stop] * side * plan.HALF_ROAD
            corners.append((x, lie_on(place, x, z), z))
        low = 64 - i % 2 * 32
        found.face(middle, corners, ((0, low), (0, low - 32), (64, low - 32), (64, low)), texture, colors=shade)
    x, z = road.middle[0]
    corners = [(x + dx, lie_on(place, x, z), z + dz) for dx, dz in ((-1.2, 4.5), (1.2, 4.5), (1.2, -4.5), (-1.2, -4.5))]
    found.face((x, z), corners, ((0, 32), (0, 0), (128, 0), (128, 32)), "checks")
    return found


def _cast(place, faces) -> list[Polygon]:
    """Where the shadows of faces fall on the ground, which is taken to be even around them."""
    found = []
    for corners in faces:
        points = []
        for x, y, z in corners:
            down = max(0.0, y - lie_on(place, np.clip(x, -88, 88), np.clip(z, -72, 72))) / -place.sun[1]
            points.append((x + place.sun[0] * down, z + place.sun[2] * down))
        hull = MultiPoint(points).convex_hull
        if hull.area > 0.02:
            found.append(hull)
    return found


class Shadows:
    """All that lies in the shade."""

    def __init__(self, place, faces):
        self.place = place
        under_roofs = unary_union([box(*roof) for roof in place.roofs])
        shape = unary_union(_cast(place, faces)).buffer(0.25).buffer(-0.25).simplify(1.3)
        self.shape = shape.difference(under_roofs).intersection(box(-88, -72, 88, 72))

    def dark(self, x: float, z: float) -> bool:
        return self.place.is_dark(x, z) or self.shape.contains(Point(x, z))

    def plots(self) -> Plots:
        found = Plots("shade", "Shadows on a plot.", WIDE)
        cell = plan.CELL
        for x in range(-plan.EAST, plan.EAST, cell):
            for z in range(-plan.NORTH, plan.NORTH, cell):
                part = self.shape.intersection(box(x, z, x + cell, z + cell))
                for piece in getattr(part, "geoms", [part]):
                    for points in _corners(piece.simplify(0.8), 3.0):
                        found.face((x + 1, z + 1), [(a, lie_on(self.place, a, b), b) for a, b in points], colors=SHADOW, mix="half")
        return found


def quarter(x: float, z: float) -> str:
    """Which quarter of the track a place is in. A mesh cannot hold all of it."""
    return ("north" if z >= 0 else "south") + ("east" if x >= 0 else "west")


def solids(place, boxes: list[Polygon]) -> dict[str, Mesh]:
    """Upright walls around what stops cars. Nobody sees them."""
    found = {}
    for shape in boxes:
        name = quarter(shape.centroid.x, shape.centroid.y)
        mesh = found.setdefault(name, Mesh("What stops cars in a quarter of the track. It is hidden."))
        points = list(shape.exterior.coords)[:-1]
        if not shape.exterior.is_ccw:
            points.reverse()
        for (ax, az), (bx, bz) in zip(points, points[1:] + points[:1]):
            low = min(place.ground_high(ax, az), place.ground_high(bx, bz)) - 1
            # Clockwise from outside, where they are seen.
            mesh.face([(ax, low, az), (ax, low + 9, az), (bx, low + 9, bz), (bx, low, bz)])
    return found


def around(put) -> Polygon:
    """The box that stops cars at something."""
    wide, long = put.solid[0] / 2, put.solid[1] / 2
    corners = [plan.turned((x, 0, z), put.yaw) for x, z in ((-wide, -long), (wide, -long), (wide, long), (-wide, long))]
    return Polygon([(put.x + x, put.z + z) for x, _, z in corners])


def write_sky(folder: pathlib.Path, place, brightness: tuple) -> None:
    """What is around a track, a quarter as large as it is drawn. The sun shines on it like on
    everything, so all of it looks at the sun, and its colour takes back what is too much of
    that, `brightness`. Only an OBJ file can say where points look."""
    sun = [-part / math.hypot(*place.sun) for part in place.sun]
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
    text = ["# What is around a track. Made by tools/lawn_art/make.py.", f"mtllib sky_{place.name}.mtl",
            *points, *places, *normals, "usemtl sky", *faces]
    (folder / f"sky_{place.name}.obj").write_text("\n".join(text) + "\n", "utf-8", newline="\n")
    (folder / f"sky_{place.name}.mtl").write_text(f"newmtl sky\nKd 1 1 1\nmap_Kd ../gfx/{place.sky}.png\n", "utf-8", newline="\n")
