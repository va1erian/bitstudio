"""From the meshes on an armature to an OBJ file for each part of a figure."""

import pathlib
import re

import bmesh
import bpy
from mathutils import Color, Matrix

from .parts import Problem, deforming


def bone_that_carries(obj, rig):
    """The name of the bone that an object hangs on, by itself or with another object."""
    while obj:
        if obj.parent == rig and obj.parent_type == "BONE":
            return obj.parent_bone
        obj = obj.parent
    return None


def is_skinned(obj, rig):
    return any(changes.type == "ARMATURE" and changes.object == rig for changes in obj.modifiers)


def parts_of_faces(obj, mesh, place, say):
    """The part of each face of a skinned mesh, by the weights of its corners. `obj` is evaluated, as
    modifiers can add groups."""
    groups = dict(enumerate(place.get(group.name) for group in obj.vertex_groups))
    strongest = []
    for vertex in mesh.vertices:
        held = [(group.weight, groups[group.group]) for group in vertex.groups
                if group.weight > 0 and groups.get(group.group) is not None]
        strongest.append(max(held, default=(0, None), key=lambda one: one[0])[1])
    owners = []
    torn = 0
    for face in mesh.polygons:
        among = [strongest[corner] for corner in face.vertices]
        owners.append(max(sorted(set(among) - {None}), default=None, key=among.count))
        torn += len(set(among)) > 1
    if torn:
        say(f"{torn} faces of `{obj.name}` have corners on more than one bone. Nothing is bent, so "
            "they tear there: give each bone closed pieces of its own")
    if None in owners:
        say(f"{owners.count(None)} faces of `{obj.name}` are on no bone that deforms, and left out")
    return owners


def copied(mesh, faces, matrix, plain, collection):
    """A new object with only these faces, and the material `plain` where there was none."""
    kept = bmesh.new()
    kept.from_mesh(mesh)
    bmesh.ops.delete(kept, geom=[face for face in kept.faces if face.index not in faces], context="FACES")
    made = mesh.copy()
    kept.to_mesh(made)
    kept.free()
    # The object could not hold a matrix that shears.
    made.transform(matrix)
    if matrix.determinant() < 0:
        made.flip_normals()
    # The exporter names no material for such faces, so they would get that of the faces before.
    for slot, material in enumerate(made.materials):
        if material is None:
            made.materials[slot] = plain
    if not made.materials:
        made.materials.append(plain)
    piece = bpy.data.objects.new(mesh.name, made)
    collection.objects.link(piece)
    return piece


def cut_meshes(context, rig, parts, stands, plain, collection, say):
    """What each part shows, as objects whose origin is its joint."""
    known = [part.bone for part in parts]
    place = {bone.name: known.index(deforming(bone).name) for bone in rig.data.bones if deforming(bone)}
    pieces = [[] for _ in parts]
    shown = context.evaluated_depsgraph_get()
    for obj in [obj for obj in context.view_layer.objects if obj.type == "MESH"]:
        carrier = bone_that_carries(obj, rig)
        if carrier is None and not is_skinned(obj, rig):
            if obj.parent == rig:
                say(f"`{obj.name}` is on the armature but on none of its bones, and left out")
            continue
        if not obj.visible_get():
            say(f"`{obj.name}` is hidden, and left out")
            continue
        seen = obj.evaluated_get(shown)
        mesh = bpy.data.meshes.new_from_object(seen, preserve_all_data_layers=True, depsgraph=shown)
        if carrier is None:
            owners = parts_of_faces(seen, mesh, place, say)
        else:
            owners = [place.get(carrier)] * len(mesh.polygons)
            if place.get(carrier) is None:
                say(f"`{obj.name}` is on `{carrier}`, which does not deform, and left out")
        within = rig.matrix_world.inverted() @ seen.matrix_world
        for part in sorted(set(owners) - {None}):
            faces = {index for index, owner in enumerate(owners) if owner == part}
            joint = Matrix.Translation(-parts[part].rest.translation)
            pieces[part].append(copied(mesh, faces, stands.to_4x4() @ joint @ within, plain, collection))
        bpy.data.meshes.remove(mesh)
    return pieces


def check_pictures(pieces, project):
    """Refuses pictures that the game could not read."""
    materials = {material for piece in pieces for material in piece.data.materials}
    for node in [node for material in materials if material.node_tree for node in material.node_tree.nodes]:
        is_seen = node.type == "TEX_IMAGE" and node.image and any(
            link.to_socket.name == "Base Color" for link in node.outputs["Color"].links)
        if not is_seen:
            continue
        path = pathlib.Path(bpy.path.abspath(node.image.filepath, library=node.image.library)).resolve()
        if node.image.packed_file or not node.image.filepath or not path.is_relative_to(project):
            raise Problem(f"the picture `{node.image.name}` has to be a file in the folder of the project; "
                          "save it there, and unpack it if it is packed (File > External Data)")


def limited(parts):
    return " ".join(f"{min(max(float(part), 0.0), 1.0):.4f}" for part in parts)


def show_as_blender_does(path):
    """Writes the colours of materials as colours on a screen are written. Blender has them there
    in linear light, unlike those of corners, and Rivet would show them too dark. Neither can be
    brighter than white."""
    def on_screen(found):
        return "Kd " + limited(Color(map(float, found[1].split())).from_scene_linear_to_srgb())

    materials = path.with_suffix(".mtl")
    text = re.sub(r"^Kd (.+)$", on_screen, materials.read_text("utf-8"), flags=re.MULTILINE)
    materials.write_text(text, "utf-8", newline="\n")
    text = re.sub(r"^(v \S+ \S+ \S+) (\S+) (\S+) (\S+)$", lambda found: f"{found[1]} {limited(found.groups()[1:])}",
                  path.read_text("utf-8"), flags=re.MULTILINE)
    path.write_text(text, "utf-8", newline="\n")


def write_meshes(context, rig, parts, stands, figure, project, say):
    """Writes an OBJ file for each part that shows something, and notes its path. The meshes are
    those of the frame that is shown, on the armature at rest."""
    folder = figure.with_suffix("")
    collection = bpy.data.collections.new("Rivet Figure")
    context.scene.collection.children.link(collection)
    plain = bpy.data.materials.new("plain")
    plain.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (1, 1, 1, 1)
    active, position = context.view_layer.objects.active, rig.data.pose_position
    mode = active.mode if active else "OBJECT"
    selected = [obj for obj in context.view_layer.objects if obj.select_get()]
    try:
        rig.data.pose_position = "REST"
        context.view_layer.update()
        pieces = cut_meshes(context, rig, parts, stands, plain, collection, say)
        check_pictures([piece for shown in pieces for piece in shown], project)
        for part, shown in zip(parts, pieces):
            if not shown:
                continue
            for obj in context.view_layer.objects:
                obj.select_set(obj in shown)
            folder.mkdir(parents=True, exist_ok=True)
            path = folder / f"{part.name}.obj"
            bpy.ops.wm.obj_export(
                filepath=str(path), check_existing=False, export_selected_objects=True,
                forward_axis="Z", up_axis="Y", export_colors=True, path_mode="RELATIVE")
            show_as_blender_does(path)
            part.file = path.relative_to(project).as_posix()
    finally:
        rig.data.pose_position = position
        for piece in list(collection.objects):
            shape = piece.data
            bpy.data.objects.remove(piece)
            bpy.data.meshes.remove(shape)
        bpy.data.collections.remove(collection)
        bpy.data.materials.remove(plain)
        context.view_layer.update()
        for obj in context.view_layer.objects:
            obj.select_set(obj in selected)
        context.view_layer.objects.active = active
        # The exporter of Blender leaves the mode that it finds.
        if active and active.mode != mode:
            bpy.ops.object.mode_set(mode=mode)
