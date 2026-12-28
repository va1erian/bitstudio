"""Writes a figure of Rivet from Blender: a `.figure` file, and the meshes of its parts beside it.

As an add-on (Edit > Preferences > Add-ons > Install from Disk) it adds File > Export > Rivet
Figure. Without a window:

    blender --background hero.blend --python rivet_figure.py -- game/models/hero.figure

Each deforming bone of an armature is a part, and each action a movement. How to build one is in
docs/guide/figures.md, and the format in docs/language.md#figures.
"""

import argparse
import math
import pathlib
import re
import sys
from contextlib import contextmanager
from dataclasses import dataclass

import bmesh
import bpy
from bpy_extras.io_utils import ExportHelper
from mathutils import Color, Matrix, Vector

bl_info = {
    "name": "Rivet Figure",
    "description": "Writes an armature with its meshes and actions as a figure of Rivet",
    "author": "BitStudio",
    "version": (1, 0, 0),
    "blender": (5, 0, 0),
    "location": "File > Export > Rivet Figure (.figure)",
    "category": "Import-Export",
}

# Where Rivet has the axes of Blender. `x` goes to the right, `y` up and `z` away from the viewer.
# A model that looks at Blender's front view looks along `z`, as whoever has a yaw of 0 does.
TO_RIVET = Matrix(((-1, 0, 0), (0, 0, 1), (0, -1, 0)))

# What crates/rivet-space/src/figure.rs allows.
MAX_PARTS = 16
MAX_MOVES = 64
MAX_POSES = 128
MAX_TICKS = 255

# How far a size may be off. A bone that is no larger than this is meant to be gone.
SLIGHT = 0.01


class Problem(Exception):
    """What keeps a figure from being written, for the person at Blender."""


@dataclass
class Part:
    """A bone that is written as a part."""
    name: str
    bone: str
    on: int | None
    # From the part it is on, in Rivet's axes.
    at: Vector
    # The bone at rest, in the space of the armature.
    rest: Matrix
    file: str | None = None


def rivet_name(name):
    """What a program calls something: `Arm.L` is `arm_l`."""
    made = re.sub(r"[^a-z0-9]+", "_", name.lower()).strip("_")
    if not made:
        raise Problem(f"`{name}` needs a name with letters or digits from a to z")
    return made


def once_each(names, what):
    """Refuses names that are the same in Rivet."""
    known = {}
    for name in names:
        other = known.setdefault(rivet_name(name), name)
        if other != name:
            raise Problem(f"the {what} `{other}` and `{name}` would both be `{rivet_name(name)}`")


def number(value, digits):
    """Without zeros that say nothing, and without a `-0`."""
    return f"{round(value, digits) + 0.0:.{digits}f}".rstrip("0").rstrip(".")


def upright(rig):
    """How the armature stands in the scene, without its place, so that a figure is where its armature is."""
    stands = rig.matrix_world.to_3x3()
    sizes = [column.length for column in stands.col]
    if min(sizes) < SLIGHT or max(sizes) - min(sizes) > SLIGHT * max(sizes) or stands.determinant() < 0:
        raise Problem(f"`{rig.name}` is stretched or mirrored; apply its scale (Ctrl A)")
    return stands


def deforming(bone):
    """The bone that moves what is on this one: itself, or the next above that deforms."""
    while bone and not bone.use_deform:
        bone = bone.parent
    return bone


def read_parts(rig):
    """The parts, each after the one that it is on."""
    bones = [bone for bone in rig.data.bones if bone.use_deform]
    bones.sort(key=lambda bone: len(bone.parent_recursive))
    if not bones:
        raise Problem(f"`{rig.name}` has no bone that deforms")
    if len(bones) > MAX_PARTS:
        raise Problem(f"`{rig.name}` has {len(bones)} bones that deform, and a figure has at most "
                      f"{MAX_PARTS} parts; turn off Deform for those that only help")
    once_each([bone.name for bone in bones], "bones")
    place = {bone.name: index for index, bone in enumerate(bones)}
    turned = TO_RIVET @ upright(rig)
    parts = []
    for bone in bones:
        above = deforming(bone.parent)
        head = above.head_local if above else Vector()
        parts.append(Part(rivet_name(bone.name), bone.name, place[above.name] if above else None,
                          turned @ (bone.head_local - head), bone.matrix_local.copy()))
    return parts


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
    """The part of each face of a skinned mesh, by the weights of its corners."""
    groups = [place.get(group.name) for group in obj.vertex_groups]
    strongest = []
    for vertex in mesh.vertices:
        held = [(group.weight, groups[group.group]) for group in vertex.groups
                if group.weight > 0 and groups[group.group] is not None]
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


def copied(obj, mesh, faces, matrix, collection):
    """A new object with only these faces."""
    kept = bmesh.new()
    kept.from_mesh(mesh)
    bmesh.ops.delete(kept, geom=[face for face in kept.faces if face.index not in faces], context="FACES")
    made = mesh.copy()
    kept.to_mesh(made)
    kept.free()
    piece = bpy.data.objects.new(obj.name, made)
    piece.matrix_world = matrix
    collection.objects.link(piece)
    return piece


def cut_meshes(context, rig, parts, collection, say):
    """What each part shows, as objects whose origin is its joint."""
    stands = upright(rig).to_4x4()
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
            owners = parts_of_faces(obj, mesh, place, say)
        else:
            owners = [place.get(carrier)] * len(mesh.polygons)
            if place.get(carrier) is None:
                say(f"`{obj.name}` is on `{carrier}`, which does not deform, and left out")
        within = rig.matrix_world.inverted() @ seen.matrix_world
        for part in sorted(set(owners) - {None}):
            faces = {index for index, owner in enumerate(owners) if owner == part}
            joint = Matrix.Translation(-parts[part].rest.translation)
            pieces[part].append(copied(obj, mesh, faces, stands @ joint @ within, collection))
        bpy.data.meshes.remove(mesh)
    return pieces


def show_as_blender_does(materials):
    """Writes the colours of materials as colours on a screen are written. Blender has them there
    in linear light, unlike those of corners, and Rivet would show them too dark."""
    def on_screen(found):
        light = Color(map(float, found[1].split()))
        return "Kd " + " ".join(f"{part:.6f}" for part in light.from_scene_linear_to_srgb())

    text = materials.read_text("utf-8")
    materials.write_text(re.sub(r"^Kd (.+)$", on_screen, text, flags=re.MULTILINE), "utf-8", newline="\n")


def write_meshes(context, rig, parts, figure, project, say):
    """Writes an OBJ file for each part that shows something, and notes its path."""
    folder = figure.with_suffix("")
    collection = bpy.data.collections.new("Rivet Figure")
    context.scene.collection.children.link(collection)
    active = context.view_layer.objects.active
    mode = active.mode if active else "OBJECT"
    selected = [obj for obj in context.view_layer.objects if obj.select_get()]
    try:
        pieces = cut_meshes(context, rig, parts, collection, say)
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
            show_as_blender_does(path.with_suffix(".mtl"))
            part.file = path.relative_to(project).as_posix()
    finally:
        for piece in list(collection.objects):
            shape = piece.data
            bpy.data.objects.remove(piece)
            bpy.data.meshes.remove(shape)
        bpy.data.collections.remove(collection)
        context.view_layer.update()
        for obj in context.view_layer.objects:
            obj.select_set(obj in selected)
        context.view_layer.objects.active = active
        # The exporter of Blender leaves the mode that it finds.
        if active and active.mode != mode:
            bpy.ops.object.mode_set(mode=mode)


def slot_for(action, rig):
    """What an action does with the bones of this armature, if it does anything."""
    known = {f'pose.bones["{bpy.utils.escape_identifier(bone.name)}"]' for bone in rig.data.bones}
    bags = (bag for layer in action.layers for strip in layer.strips for bag in strip.channelbags)
    found = [bag.slot for bag in bags
             if any(curve.data_path.rpartition(".")[0] in known for curve in bag.fcurves)]
    # One that two armatures share has a slot for each.
    return next((slot for slot in found if slot.name_display == rig.name), found[0] if found else None)


def read_actions(rig, first, say):
    """The actions of the armature with their slots: `first`, and then by their names."""
    slots = [(action, slot_for(action, rig)) for action in bpy.data.actions]
    found = [(action, slot) for action, slot in slots if slot]
    if not found:
        raise Problem(f"`{rig.name}` has no action; key a pose of its bones")
    if len(found) > MAX_MOVES:
        raise Problem(f"there are {len(found)} actions, and a figure has at most {MAX_MOVES} movements")
    once_each([action.name for action, _ in found], "actions")
    for action, _ in found:
        if not action.users:
            say(f"Blender forgets `{action.name}` when it saves, as nothing uses it; turn on its Fake "
                "User, the shield beside its name")
    return sorted(found, key=lambda one: (rivet_name(one[0].name) != first, rivet_name(one[0].name)))


def loops(action):
    return action.use_frame_range and action.use_cyclic


def frames(action, step):
    """The frames whose poses are written. The last one of a loop is its first again."""
    start, end = action.frame_range
    steps = (end - start) / step
    count = max(1, math.ceil(steps - 1e-6)) if loops(action) else math.floor(steps + 1e-6) + 1
    return [start + index * step for index in range(count)]


def yaw_pitch_roll(turn):
    """The angles of Rivet's `Turn`, whose matrix is in crates/rivet-space/src/turn.rs."""
    pitch = math.asin(max(-1.0, min(1.0, -turn[1][2])))
    if abs(turn[1][2]) > 0.999999:
        # Yaw and roll turn about the same axis then, so one of them does all of it.
        return math.atan2(-turn[2][0], turn[0][0]), pitch, 0.0
    return math.atan2(turn[0][2], turn[2][2]), pitch, math.atan2(turn[1][0], turn[1][1])


def stance(rig, parts, turned, scaled):
    """How each part is held now, as a pose has it: nothing for one that is as it was put. Adds the
    places of those with another size to `scaled`."""
    bones = rig.evaluated_get(bpy.context.evaluated_depsgraph_get()).pose.bones
    back = turned.inverted()
    # The turn of each part and the place of its middle, or nothing for one that is gone.
    held = []
    words = {}
    for index, part in enumerate(parts):
        above = held[part.on] if part.on is not None else (Matrix.Identity(3), Vector())
        if above is None:
            held.append(None)
            continue
        posed = bones[part.bone].matrix
        moved = turned @ (posed @ part.rest.inverted()).to_3x3() @ back
        sizes = [column.length for column in moved.col]
        if max(sizes) < SLIGHT:
            held.append(None)
            words[part.name] = "off"
            continue
        if any(abs(size - 1) > SLIGHT for size in sizes) or moved.determinant() < 0:
            scaled.add(index)
        turn = moved.to_quaternion().to_matrix()
        middle = turned @ posed.translation
        held.append((turn, middle))
        back_to_above = above[0].transposed()
        angles = [number(math.degrees(angle), 1) for angle in yaw_pitch_roll(back_to_above @ turn)]
        by = [number(way, 3) for way in back_to_above @ (middle - above[1]) - part.at]
        said = angles + by if by != ["0"] * 3 else angles
        if said != ["0"] * 3:
            words[part.name] = ",".join(said)
    return "  ".join(f"{name}={how}" for name, how in words.items())


def read_poses(context, rig, parts, action, say):
    """The poses of the action that is on the armature: how long each is held, and its parts."""
    scene = context.scene
    # One frame is one pose, so what holds still, as constant keys do, is written once.
    rate = scene.render.fps / scene.render.fps_base / scene.frame_step
    if rate > 60:
        raise Problem("a pose is held for a 60th of a second at least; set the Frame Rate to 15")
    turned = TO_RIVET @ upright(rig)
    scaled = set()
    poses = []
    for index, frame in enumerate(frames(action, scene.frame_step)):
        scene.frame_set(math.floor(frame), subframe=frame % 1)
        words = stance(rig, parts, turned, scaled)
        ticks = round((index + 1) * 60 / rate) - round(index * 60 / rate)
        if poses and poses[-1][1] == words and poses[-1][0] + ticks <= MAX_TICKS:
            poses[-1][0] += ticks
        else:
            poses.append([ticks, words])
    # What hangs on one of another size has it from there.
    for part in [parts[index] for index in sorted(scaled) if parts[index].on not in scaled]:
        say(f"`{action.name}` changes the size of `{part.bone}`, and a part can only turn and move")
    if len(poses) > MAX_POSES:
        raise Problem(f"`{action.name}` has {len(poses)} poses, and a movement has at most {MAX_POSES}; "
                      "set the Frame Rate to 15, or a larger Step of the frame range")
    return poses


@contextmanager
def as_it_was(context, rig):
    """Puts back what the person at Blender had: the frame, the action and the pose."""
    scene, data = context.scene, rig.animation_data_create()
    before = (data.action, data.action_slot, data.use_nla)
    frame, position = (scene.frame_current, scene.frame_subframe), rig.data.pose_position
    ways = ("location", "rotation_quaternion", "rotation_euler", "rotation_axis_angle", "scale")
    pose = [(bone, way, tuple(getattr(bone, way))) for bone in rig.pose.bones for way in ways]
    try:
        yield data
    finally:
        rig.data.pose_position = position
        data.action, slot, data.use_nla = before
        if slot:
            data.action_slot = slot
        scene.frame_set(frame[0], subframe=frame[1])
        for bone, way, value in pose:
            setattr(bone, way, value)
        context.view_layer.update()


def find_rig(context):
    """The armature that is meant: the active one, or else the only one."""
    active = context.view_layer.objects.active
    found = [obj for obj in context.view_layer.objects if obj.type == "ARMATURE"]
    found = [active] if active in found else found
    if len(found) != 1:
        raise Problem("select the armature to write" if found else "there is no armature")
    if found[0].mode == "EDIT" or context.mode.startswith("EDIT"):
        raise Problem("leave Edit Mode first")
    if not found[0].visible_get():
        raise Problem(f"`{found[0].name}` is hidden, so that Blender does not move it; show it")
    return found[0]


def find_project(figure):
    """The folder that paths in a figure begin at."""
    if figure.suffix != ".figure":
        raise Problem(f"`{figure.name}` has to end in `.figure`")
    project = next((folder for folder in figure.parents if (folder / "rivet.toml").is_file()), None)
    if not project:
        raise Problem(f"`{figure}` is in no project: no folder above it has a `rivet.toml`")
    if re.search(r"\s", str(figure.relative_to(project))):
        raise Problem(f"`{figure.relative_to(project)}` has a space, and paths in a figure cannot")
    return project


def figure_text(parts, moves):
    source = pathlib.Path(bpy.data.filepath).name or "Blender"
    lines = [f"# Written from {source} by rivet_figure.py, which writes all of it again."]
    rows = [[f"part {part.name}", part.file or "",
             " ".join(number(way, 3) for way in part.at),
             f"on={parts[part.on].name}" if part.on is not None else ""] for part in parts]
    widths = [max(len(row[column]) for row in rows) for column in range(4)]
    lines += ["  ".join(cell.ljust(width) for cell, width in zip(row, widths) if width).rstrip()
              for row in rows]
    for name, once, poses in moves:
        lines += ["", f"move {name}{' once' if once else ''}"]
        lines += [f"pose {ticks}  {words}".rstrip() for ticks, words in poses]
    return "\n".join(lines) + "\n"


def write_figure(context, path, first="stand", say=print):
    """Writes the figure, and tells `say` what is not as it may be meant. Returns what it wrote."""
    figure = pathlib.Path(path).resolve()
    rig, project = find_rig(context), find_project(figure)
    parts = read_parts(rig)
    actions = read_actions(rig, first, say)
    with as_it_was(context, rig) as data:
        data.use_nla = False
        moves = []
        for action, slot in actions:
            # An action keys only some of the bones, and the last one has left the others.
            for bone in rig.pose.bones:
                bone.matrix_basis = Matrix.Identity(4)
            data.action, data.action_slot = action, slot
            poses = read_poses(context, rig, parts, action, say)
            moves.append((rivet_name(action.name), not loops(action), poses))
        rig.data.pose_position = "REST"
        context.view_layer.update()
        write_meshes(context, rig, parts, figure, project, say)
    figure.write_text(figure_text(parts, moves), "utf-8", newline="\n")
    return f"{figure.name}: {len(parts)} of {MAX_PARTS} parts, {len(moves)} of {MAX_MOVES} movements"


class ExportRivetFigure(bpy.types.Operator, ExportHelper):
    """Write the armature, its meshes and its actions as a figure of Rivet"""

    bl_idname = "export_scene.rivet_figure"
    bl_label = "Export Rivet Figure"

    filename_ext = ".figure"
    filter_glob: bpy.props.StringProperty(default="*.figure", options={"HIDDEN"})
    first: bpy.props.StringProperty(
        name="Begins with", default="stand",
        description="The movement that a figure does at first. Without one of this name, it is the "
                    "first by the alphabet")

    def execute(self, context):
        try:
            wrote = write_figure(context, self.filepath, self.first,
                                 lambda text: self.report({"WARNING"}, text))
        except (Problem, OSError) as problem:
            self.report({"ERROR"}, str(problem))
            return {"CANCELLED"}
        self.report({"INFO"}, wrote)
        return {"FINISHED"}


def menu(self, _context):
    self.layout.operator(ExportRivetFigure.bl_idname, text="Rivet Figure (.figure)")


def register():
    bpy.utils.register_class(ExportRivetFigure)
    bpy.types.TOPBAR_MT_file_export.append(menu)


def unregister():
    bpy.types.TOPBAR_MT_file_export.remove(menu)
    bpy.utils.unregister_class(ExportRivetFigure)


def main(words):
    parser = argparse.ArgumentParser(prog="rivet_figure.py")
    parser.add_argument("figure", help="the .figure file, in the folder of a project")
    parser.add_argument("--first", default="stand", help="the movement it begins with (stand)")
    asked = parser.parse_args(words)
    try:
        print(write_figure(bpy.context, asked.figure, asked.first,
                           lambda text: print("warning:", text, file=sys.stderr)))
    except (Problem, OSError) as problem:
        sys.exit(f"error: {problem}")


if __name__ == "__main__":
    main(sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else [])
