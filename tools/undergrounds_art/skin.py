"""Makes one closed skin of solids that are pushed into each other. Runs in Blender.

A machine without a depth buffer draws whole faces one after the other, so two that go through each
other are wrong in any order. And faces that are cut one by one leave gaps. A union has neither:
nothing lies inside of it, and faces beside each other share their corners.
"""

import bmesh
import bpy
import numpy as np

# Corners nearer than this become one, in units of the game: two thirds of a pixel.
NEAR = 0.03


def union(parts) -> tuple:
    """All parts as one closed solid, and the names of its materials."""
    others = bpy.data.collections.new("others")
    for part in parts[1:]:
        others.objects.link(part)
    first = parts[0]
    joined = first.modifiers.new("union", "BOOLEAN")
    joined.operation, joined.solver, joined.operand_type = "UNION", "EXACT", "COLLECTION"
    joined.collection, joined.use_self, joined.material_mode = others, True, "TRANSFER"
    bpy.context.view_layer.update()
    seen = first.evaluated_get(bpy.context.evaluated_depsgraph_get())
    mesh = bmesh.new()
    data = seen.to_mesh()
    names = [slot.name for slot in data.materials]
    mesh.from_mesh(data)
    seen.to_mesh_clear()
    mesh.transform(first.matrix_world)
    first.modifiers.remove(joined)
    return mesh, names


def thin(mesh, near: float) -> None:
    """Fewer faces. Corners only move together with all faces around them, so no gap opens."""
    def flatten(angle):
        bmesh.ops.dissolve_limit(mesh, angle_limit=angle, use_dissolve_boundaries=False, delimit={"MATERIAL"},
                                 verts=mesh.verts, edges=mesh.edges)

    flatten(0.01)
    bmesh.ops.triangulate(mesh, faces=mesh.faces)
    bmesh.ops.remove_doubles(mesh, verts=mesh.verts, dist=near / 100)
    bmesh.ops.dissolve_degenerate(mesh, edges=mesh.edges, dist=near)
    close(mesh)
    flatten(0.06)
    bmesh.ops.triangulate(mesh, faces=mesh.faces)
    bmesh.ops.join_triangles(mesh, faces=mesh.faces, cmp_materials=True, angle_face_threshold=0.12,
                             angle_shape_threshold=1.2)


def close(mesh) -> None:
    """Closes what is open: a face goes into each ring of edges, in the material beside it."""
    for _ in range(3):
        loose = [edge for edge in mesh.edges if not edge.link_faces]
        bmesh.ops.delete(mesh, geom=loose, context="EDGES")
        rim = [edge for edge in mesh.edges if len(edge.link_faces) == 1]
        if not rim:
            return
        beside = {edge: edge.link_faces[0].material_index for edge in rim}
        for face in bmesh.ops.holes_fill(mesh, edges=rim, sides=0)["faces"]:
            face.material_index = next((beside[edge] for edge in face.edges if edge in beside), 0)
        bmesh.ops.triangulate(mesh, faces=[face for face in mesh.faces if len(face.verts) > 4])


def open_edges(mesh) -> int:
    """Edges with a face on one side only: holes."""
    return sum(len(edge.link_faces) == 1 for edge in mesh.edges)


class Shine:
    """The way that the corners of the old faces look, for the new ones that lie in them."""

    def __init__(self, faces):
        # Of each old face: its material, its corners and their normals.
        self.faces = [(look, points, normals, self.plane(points)) for look, points, normals in faces]

    @staticmethod
    def plane(points):
        way = np.zeros(3)
        for i in range(1, len(points) - 1):
            way += np.cross(points[i] - points[0], points[i + 1] - points[0])
        way /= max(np.linalg.norm(way), 1e-12)
        return way, way @ points[0]

    def of(self, look, corners, way) -> np.ndarray:
        """A normal for each corner of a new face."""
        middle, best, found = corners.mean(0), 1e9, None
        for name, points, normals, (old, reach) in self.faces:
            if name != look or old @ way < 0.8:
                continue
            off = abs(old @ middle - reach) * 4 + np.linalg.norm(points.mean(0) - middle) + (1 - old @ way)
            if off < best:
                best, found = off, (points, normals)
        if found is None:
            return np.repeat(way[None], len(corners), 0)
        points, normals = found
        near = 1 / (np.linalg.norm(corners[:, None] - points[None], axis=2) ** 2 + 1e-6)
        mixed = near @ normals
        return mixed / np.maximum(np.linalg.norm(mixed, axis=1, keepdims=True), 1e-9)
