"""Lays the faces of a model on its picture, for Blender's Python.

Blender cuts the skin into pieces. They are packed here, on whole pixels, as its own packing
leaves much of so small a picture empty.
"""

import bpy
import numpy as np


def unwrap(few, size: tuple, gap: int) -> None:
    """Gives each corner of the object `few` its place on a picture of `size` pixels, with
    `gap` pixels between pieces."""
    bpy.context.view_layer.objects.active = few
    few.select_set(True)
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=1.0, island_margin=0, rotate_method="AXIS_ALIGNED")
    bpy.ops.object.mode_set(mode="OBJECT")
    layer = few.data.uv_layers.active.data
    pieces = _pieces(few.data, layer)
    boxes = []
    for loops in pieces:
        points = np.array([layer[loop].uv[:] for loop in loops]) * _scale(few.data, layer, loops)
        points -= points.min(0)
        if points[:, 1].max() > points[:, 0].max():
            points = np.stack((points[:, 1], points[:, 0].max() - points[:, 0]), 1)
        boxes.append(points)
    low, high = 0.0, 4096.0
    for _ in range(30):
        tried = (low + high) / 2
        low, high = (tried, high) if _packed(boxes, tried, size, gap) else (low, tried)
    for loops, points, corner in zip(pieces, boxes, _packed(boxes, low, size, gap)):
        for loop, (u, v) in zip(loops, points * low + corner):
            layer[loop].uv = (u / size[0], 1 - v / size[1])


def lay_out(few) -> None:
    """Has a flat model take all of its picture, seen from above or from the south."""
    places = np.array([vert.co[:] for vert in few.data.vertices])
    low, wide = places.min(0), np.ptp(places, 0)
    down = 1 if wide[1] > wide[2] else 2
    layer = few.data.uv_layers.new().data
    for loop in few.data.loops:
        at = (places[loop.vertex_index] - low) / np.maximum(wide, 1e-9)
        layer[loop.index].uv = (at[0], at[down])


def _pieces(data, layer) -> list[list[int]]:
    """The corners of faces that hang together on the picture."""
    owner = {}
    groups: dict[int, list[int]] = {}
    for face in data.polygons:
        mine = {(data.loops[loop].vertex_index, *(round(part, 5) for part in layer[loop].uv)) for loop in face.loop_indices}
        near = {owner[key] for key in mine if key in owner}
        first = min(near, default=face.index)
        loops = list(face.loop_indices)
        for other in near - {first}:
            loops += groups.pop(other)
            owner.update({key: first for key, group in owner.items() if group == other})
        groups[first] = groups.get(first, []) + loops
        owner.update(dict.fromkeys(mine, first))
    return list(groups.values())


def _scale(data, layer, loops) -> float:
    """What makes the longest edge of a piece as long as it is in space."""
    chosen = set(loops)
    best = (0.0, 1.0)
    for face in data.polygons:
        if face.loop_start not in chosen:
            continue
        around = list(face.loop_indices)
        for a, b in zip(around, around[1:] + around[:1]):
            long = (data.vertices[data.loops[a].vertex_index].co - data.vertices[data.loops[b].vertex_index].co).length
            flat = (layer[a].uv - layer[b].uv).length
            if flat > 1e-9:
                best = max(best, (long, long / flat))
    return best[1]


def _packed(boxes: list, scale: float, size: tuple, gap: int) -> list | None:
    """Where each piece goes if they are so large, in rows from the highest to the lowest."""
    sizes = [np.ceil(points.max(0) * scale).astype(int) + gap for points in boxes]
    found = [None] * len(boxes)
    left, top, row = 0, 0, 0
    for i in sorted(range(len(boxes)), key=lambda i: (-sizes[i][1], -sizes[i][0])):
        wide, high = sizes[i]
        if left + wide > size[0] + gap:
            left, top, row = 0, top + row, 0
        if wide > size[0] + gap or top + high > size[1] + gap:
            return None
        found[i] = np.array((left, top), float)
        left, row = left + wide, max(row, high)
    return found
