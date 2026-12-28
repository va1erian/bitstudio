"""From the meshes on an armature to an OBJ file for each part of a figure."""

import bmesh
import bpy
from mathutils import Matrix

from .materials import Looks, dress, finish, split_paint
from .parts import deforming, goals


def bone_that_carries(obj, rig):
    """The name of the bone that an object hangs on, by itself or with another object."""
    while obj:
        if obj.parent == rig and obj.parent_type == "BONE":
            return obj.parent_bone
        obj = obj.parent
    return None


def is_skinned(obj, rig):
    return any(changes.type == "ARMATURE" and changes.object == rig for changes in obj.modifiers)


def hangs(obj, rig):
    """Whether an object follows the armature in any way."""
    if is_skinned(obj, rig) or any(rig in goals(rule) for rule in obj.constraints):
        return True
    return obj.parent is not None and (obj.parent == rig or hangs(obj.parent, rig))


def parts_of_faces(obj, mesh, place, say):
    """The part of each face of a skinned mesh, by the weights of its corners for the bones of `place`.
    `obj` is evaluated, as modifiers can add groups."""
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


def copied(mesh, faces, matrix, collection):
    """A new object with only these faces."""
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
    split_paint(made)
    piece = bpy.data.objects.new(mesh.name, made)
    collection.objects.link(piece)
    return piece


def cut_meshes(context, rig, parts, stands, looks, collection, say):
    """What each part shows, as objects whose origin is its joint."""
    known = [part.bone for part in parts]
    place = {bone.name: known.index(deforming(bone).name) for bone in rig.data.bones if deforming(bone)}
    # Weights for a bone that does not deform move nothing.
    weighted = {part.bone: index for index, part in enumerate(parts)}
    pieces = [[] for _ in parts]
    shown = context.evaluated_depsgraph_get()
    # Blender makes the letters of a text so too, which is told of below.
    showing = {one.parent.original for one in shown.object_instances if one.is_instance and one.parent}
    for name in sorted(obj.name for obj in showing if obj.type in ("MESH", "EMPTY") and hangs(obj, rig)):
        say(f"`{name}` shows instances, which are left out; make them real (Object > Apply, or the node "
            "Realize Instances)")
    solid = ("MESH", "CURVE", "SURFACE", "FONT", "META")
    for obj in [obj for obj in context.view_layer.objects if obj.type in solid and hangs(obj, rig)]:
        carrier = bone_that_carries(obj, rig)
        if not obj.visible_get():
            say(f"`{obj.name}` is hidden, and left out")
            continue
        if obj.type != "MESH":
            say(f"`{obj.name}` is no mesh, and left out; convert it to one")
            continue
        if carrier is None and not is_skinned(obj, rig):
            say(f"`{obj.name}` is on the armature but on none of its bones, and left out; set its parent "
                "to a bone")
            continue
        seen = obj.evaluated_get(shown)
        mesh = bpy.data.meshes.new_from_object(seen, preserve_all_data_layers=True, depsgraph=shown)
        if carrier is None:
            owners = parts_of_faces(seen, mesh, weighted, say)
        else:
            owners = [place.get(carrier)] * len(mesh.polygons)
            if place.get(carrier) is None:
                say(f"`{obj.name}` is on `{carrier}`, which does not deform, and left out")
        dress(obj.name, mesh, seen, [face for face, owner in enumerate(owners) if owner is not None], looks)
        within = rig.matrix_world.inverted() @ seen.matrix_world
        for part in sorted(set(owners) - {None}):
            faces = {index for index, owner in enumerate(owners) if owner == part}
            joint = Matrix.Translation(-parts[part].rest.translation)
            pieces[part].append(copied(mesh, faces, stands.to_4x4() @ joint @ within, collection))
        bpy.data.meshes.remove(mesh)
    return pieces


def modes(context):
    return {obj: obj.mode for obj in context.view_layer.objects if obj.mode != "OBJECT"}


def show_again(context, active, selected, before):
    """Selects what was selected, and puts back the modes, which the exporter of Blender leaves."""
    objects = context.view_layer.objects
    for obj in objects:
        obj.select_set(obj in selected)
    for obj, mode in before.items():
        if obj.mode != mode:
            objects.active = obj
            bpy.ops.object.mode_set(mode=mode)
    objects.active = active


def write_meshes(context, rig, parts, stands, figure, project, say):
    """Writes an OBJ file for each part that shows something, and notes its path. The meshes are
    those of the frame that is shown, on the armature at rest."""
    folder, looks = figure.with_suffix(""), Looks(project, say)
    active, position, before = context.view_layer.objects.active, rig.data.pose_position, modes(context)
    selected = [obj for obj in context.view_layer.objects if obj.select_get()]
    collection = bpy.data.collections.new("Rivet Figure")
    try:
        context.scene.collection.children.link(collection)
        rig.data.pose_position = "REST"
        context.view_layer.update()
        pieces = cut_meshes(context, rig, parts, stands, looks, collection, say)
        # What was linked last can be selected only then.
        context.view_layer.update()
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
            finish(path, looks.names)
            part.file = path.relative_to(project).as_posix()
    finally:
        rig.data.pose_position = position
        for piece in list(collection.objects):
            shape = piece.data
            bpy.data.objects.remove(piece)
            bpy.data.meshes.remove(shape)
        bpy.data.collections.remove(collection)
        looks.remove()
        context.view_layer.update()
        show_again(context, active, selected, before)
