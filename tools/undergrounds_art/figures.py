"""Turns the people and beasts of Emberfall into models of few faces. Blender runs this:
see `make.py`.

Emberfall builds everybody from balls, cones and boxes (`tools/emberfall_art/rig.py`) and
renders them as sprites. Here the same functions run with coarser solids, and what lies inside of
others is cut away (`skin.py`). So both games show the same people.

Arguments after `--`: the folder with Emberfall's tools, and the file to write.
"""

import json
import math
import pathlib
import sys

import bmesh
import bpy
import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
TOOLS, OUT = (pathlib.Path(arg) for arg in sys.argv[sys.argv.index("--") + 1:][:2])
sys.path[:0] = [str(HERE), str(TOOLS / "emberfall_art"), str(TOOLS / "clay")]

import rig  # noqa: E402
import solids  # noqa: E402
import skin  # noqa: E402
from solids import UNIT, finish, material  # noqa: E402

# Pixels of Emberfall's people in a unit of the game: a hero is about 1.7 units high.
SCALE = 17.0


def ball_of(size: float) -> tuple[int, int]:
    """How many sides and rings a ball has: more, the larger it is."""
    if size > 6:
        return 9, 6
    if size > 3.4:
        return 7, 5
    if size > 1.7:
        return 6, 4
    return 4, 2


def coarse_lump(look, radii, at, rough=0.0, seed=0, detail=3, smooth=True):
    sides, rings = ball_of(max(radii))
    mesh = bmesh.new()
    bmesh.ops.create_uvsphere(mesh, u_segments=sides, v_segments=rings, radius=1)
    for v in mesh.verts:
        v.co = [c * r / UNIT for c, r in zip(v.co, radii)]
    return finish(mesh, look, at, smooth=smooth)


def coarse_cone(look, low, high, height, at, turn=(0, 0, 0), sides=24, bevel=0.0):
    wide = max(low, high)
    few = min(sides, 9 if wide > 5 else 6 if wide > 1.6 else 4)
    mesh = bmesh.new()
    bmesh.ops.create_cone(mesh, cap_ends=True, segments=few, radius1=low / UNIT,
                          radius2=max(high, 0.05) / UNIT, depth=height / UNIT)
    bmesh.ops.translate(mesh, verts=mesh.verts, vec=(0, 0, height / 2 / UNIT))
    part = finish(mesh, look, at, turn, 0.0, smooth=few > 4)
    for face in part.data.polygons:
        face.use_smooth = few > 4 and abs(face.normal.z) < 0.95
    return part


def coarse_box(look, size, at, turn=(0, 0, 0), bevel=0.5, top=(1.0, 1.0), shift=0.0):
    return solids.box(look, size, at, turn, 0.0, top, shift)


for module_name, module in list(sys.modules.items()):
    if module is rig:
        rig.lump, rig.cone, rig.box = coarse_lump, coarse_cone, coarse_box
rig.look = lambda name: material(name, (1, 1, 1))
# Heads are told apart for sprites only.
rig.headed = lambda made: made

import beasts  # noqa: E402
import costumes  # noqa: E402
import critters  # noqa: E402
import dress_low  # noqa: E402
import dress_tower  # noqa: E402
import giants  # noqa: E402
import hero  # noqa: E402

for module in (beasts, costumes, critters, dress_low, dress_tower, giants, hero):
    for name, own in (("lump", coarse_lump), ("cone", coarse_cone), ("box", coarse_box)):
        if hasattr(module, name):
            setattr(module, name, own)


def corners_of(part, graph) -> tuple:
    """The corners of a part in the axes of the game, its faces, and a normal for each corner
    of each face."""
    seen = part.evaluated_get(graph)
    data = seen.to_mesh()
    matrix = np.array(part.matrix_world)
    turn = np.linalg.inv(matrix[:3, :3]).T
    points = np.array([v.co[:] for v in data.vertices]) @ matrix[:3, :3].T + matrix[:3, 3]
    faces, normals = [], []
    for face in data.polygons:
        faces.append(list(face.vertices))
        smooth = [data.vertices[v].normal[:] if face.use_smooth else face.normal[:] for v in face.vertices]
        turned = np.array(smooth) @ turn.T
        normals.append(turned / np.maximum(np.linalg.norm(turned, axis=1, keepdims=True), 1e-9))
    mirrored = np.linalg.det(matrix[:3, :3]) < 0
    seen.to_mesh_clear()
    return points * UNIT / SCALE, faces, normals, mirrored


def figure(make) -> dict:
    """Everything that `make` builds as coloured faces: as one skin, and whole, with which
    `sorting.py` compares it."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    make()
    bpy.context.view_layer.update()
    graph = bpy.context.evaluated_depsgraph_get()
    parts = [part for part in bpy.context.scene.objects if part.type == "MESH"]
    whole, old = [], []
    for part in parts:
        look = part.data.materials[0].name
        points, faces, normals, mirrored = corners_of(part, graph)
        for face, normal in zip(faces, normals):
            corners = points[face]
            if mirrored:
                corners, normal = corners[::-1], normal[::-1]
            old.append((look, corners, normal))
            whole.extend(pieces(look, np.hstack([corners, normal])))
    mesh, names = skin.union(parts)
    skin.thin(mesh, skin.NEAR * SCALE / UNIT)
    shine, shown = skin.Shine(old), []
    for face in mesh.faces:
        look = names[face.material_index]
        corners = np.array([v.co[:] for v in face.verts]) * UNIT / SCALE
        shown.extend(pieces(look, np.hstack([corners, shine.of(look, corners, np.array(face.normal[:]))])))
    return {"faces": shown, "whole": whole, "open": skin.open_edges(mesh)}


def pieces(look, corners):
    """A face in parts of three or four corners. In Blender `y` goes away and `z` up, and faces go
    around the other way."""
    def swap(v):
        return [round(float(v[0]), 4), round(float(v[2]), 4), round(float(v[1]), 4)]
    corners = corners[::-1]
    for start in range(1, len(corners) - 1, 2):
        take = [0, *range(start, min(start + 3, len(corners)))]
        yield [look, [swap(corners[k][:3]) for k in take], [swap(corners[k][3:]) for k in take]]


def dressed(costume, pose="stand"):
    return lambda: costume(rig.pose_of(pose), True)


FIGURES = {
    "mercenary": dressed(hero.mercenary, "walking"),
    "mercenary_strikes": dressed(hero.mercenary, "strike"),
    "mercenary_carries": dressed(hero.carrying, "carrying"),
    "mercenary_stands": dressed(hero.mercenary),
    "vail": dressed(dress_low.vail),
    "knight": dressed(costumes.knight),
    "ranger": dressed(costumes.ranger),
    "mage": dressed(costumes.mage),
    "farmer": dressed(costumes.farmer, "step"),
    "bandit": dressed(costumes.bandit, "brawl"),
    "warden": hero.warden,
    "slime": beasts.slime,
    "bat": beasts.bat,
    "wolf": beasts.wolf,
    "spider": critters.spider,
    "golem": giants.golem,
    "sweeper": dress_tower.sweeper,
}

made = {name: figure(make) for name, make in FIGURES.items()}
for name, one in made.items():
    print("figure", name, len(one["faces"]), "faces,", one["open"], "open edges")
OUT.write_text(json.dumps(made))
