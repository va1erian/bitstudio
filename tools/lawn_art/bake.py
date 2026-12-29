"""Bakes a model onto its few faces, for Blender's Python.

There is no sun in these pictures: the game has one, and things are turned in it. What is baked
is light from the whole sky, so that everything is dark where it touches something else.
"""

import json
import pathlib

import bmesh
import bpy
import numpy as np

import solids
import unwrap

# How many times larger pictures are baked than they are in the game.
LARGER = 4
# Pixels of the game between two pieces of a picture.
GAP = 2


def new_scene(ground: tuple | None) -> None:
    """An empty scene under a wide sky, on a ground that throws its colour up."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    # Each pixel of the game has as many of the picture as `LARGER` says, squared.
    scene.cycles.samples, scene.cycles.seed = 8, 1
    scene.cycles.use_denoising = False
    scene.view_settings.view_transform = "Standard"
    scene.world = bpy.data.worlds.new("sky")
    scene.world.use_nodes = True
    nodes, links = scene.world.node_tree.nodes, scene.world.node_tree.links
    way = nodes.new("ShaderNodeTexCoord")
    parts = nodes.new("ShaderNodeSeparateXYZ")
    ramp = nodes.new("ShaderNodeMapRange")
    ramp.inputs["From Min"].default_value, ramp.inputs["From Max"].default_value = -0.6, 1.0
    ramp.inputs["To Min"].default_value, ramp.inputs["To Max"].default_value = 0.55, 1.5
    links.new(way.outputs["Generated"], parts.inputs[0])
    links.new(parts.outputs["Z"], ramp.inputs["Value"])
    links.new(ramp.outputs["Result"], nodes["Background"].inputs["Strength"])
    nodes["Background"].inputs["Color"].default_value = (1, 1, 1, 1)
    if ground:
        bpy.ops.mesh.primitive_plane_add(size=60, location=(0, 0, -0.01))
        bpy.context.object.data.materials.append(solids.material("under", ground, 1.0))


def bake(model, folder: pathlib.Path, name: str) -> None:
    """Writes the picture of a model as `name.npy`, larger than it will be, and its faces as
    `name.json`: for each its corners as `x y z u v`, with `y` up and pixels for `u` and `v`."""
    few = _unwrapped(model)
    picture = bpy.data.images.new(name, model.size[0] * LARGER, model.size[1] * LARGER, float_buffer=True)
    look = bpy.data.materials.new("target")
    look.use_nodes = True
    node = look.node_tree.nodes.new("ShaderNodeTexImage")
    node.image = picture
    look.node_tree.nodes.active = node
    few.data.materials.clear()
    few.data.materials.append(look)
    _joined(model.fine).select_set(True)
    few.select_set(True)
    bpy.context.view_layer.objects.active = few
    bpy.ops.object.bake(type="COMBINED", pass_filter={"DIRECT", "INDIRECT", "DIFFUSE", "EMIT"},
                        use_selected_to_active=True, cage_extrusion=model.deep, max_ray_distance=3 * model.deep,
                        margin=0 if model.clear else GAP * LARGER, margin_type="EXTEND")
    pixels = np.array(picture.pixels[:], np.float32).reshape(model.size[1] * LARGER, model.size[0] * LARGER, 4)
    folder.mkdir(parents=True, exist_ok=True)
    np.save(folder / f"{name}.npy", pixels[::-1])
    places = few.data.uv_layers.active.data
    faces = []
    for face in few.data.polygons:
        corners = []
        for loop in face.loop_indices:
            x, y, z = few.data.vertices[few.data.loops[loop].vertex_index].co
            u, v = places[loop].uv
            corners.append([x, z, y, u * model.size[0], (1 - v) * model.size[1]])
        # Corners go clockwise in the game.
        faces.append(corners[::-1])
    about = {"size": model.size, "smooth": model.smooth, "clear": model.clear, "gain": model.gain, "faces": faces}
    (folder / f"{name}.json").write_text(json.dumps(about), "utf-8")


def _joined(parts: list):
    """All of them as one object, as Blender bakes one after the other."""
    bpy.ops.object.select_all(action="DESELECT")
    for part in parts:
        bpy.context.view_layer.objects.active = part
        part.select_set(True)
        for modifier in list(part.modifiers):
            bpy.ops.object.modifier_apply(modifier=modifier.name)
    if len(parts) > 1:
        bpy.ops.object.join()
    return bpy.context.view_layer.objects.active


def _unwrapped(model):
    """The faces for the game as an object, each with its place on the picture."""
    bmesh.ops.remove_doubles(model.few, verts=model.few.verts, dist=0.001)
    round_ends = [face for face in model.few.faces if len(face.verts) > 4]
    bmesh.ops.join_triangles(model.few, faces=bmesh.ops.triangulate(model.few, faces=round_ends)["faces"],
                             angle_face_threshold=0.1, angle_shape_threshold=3)
    data = bpy.data.meshes.new("few")
    model.few.to_mesh(data)
    few = bpy.data.objects.new("few", data)
    bpy.context.collection.objects.link(few)
    if model.deep is None:
        model.deep = 0.3 * min(2.0, max(few.dimensions) / 2)
    if model.sheet:
        unwrap.lay_out(few)
    else:
        unwrap.unwrap(few, model.size, GAP)
    return few
