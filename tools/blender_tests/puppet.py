"""What the tests of the exporter for figures share: somebody to write, and where to."""

import math
import pathlib
import subprocess
import sys
import tempfile
import unittest

import bpy
from mathutils import Euler, Vector

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
sys.path.insert(0, str(ROOT / "tools/blender"))
import rivet_figure  # noqa: E402 - found only there

RIVET = ROOT / "target/debug" / ("rivet.exe" if sys.platform == "win32" else "rivet")

# A game that shows the figure.
GAME = """let PUPPET = figure("models/puppet.figure");
struct Puppet;
on start { spawn(Pos { at: vec(0.0, 0.0, 6.0) }, Turn { }, Figure { figure: PUPPET }, Puppet); }
"""


def bone(rig, name, head, tail, parent=None, roll=0.0, deform=True):
    made = rig.data.edit_bones.new(name)
    made.head, made.tail, made.roll, made.use_deform = head, tail, roll, deform
    made.parent = rig.data.edit_bones[parent] if parent else None


def cube(rig, name, at, size, parent_bone=None):
    bpy.ops.mesh.primitive_cube_add(size=1, location=at)
    made = bpy.context.object
    made.name, made.scale = name, size
    bpy.context.view_layer.update()
    if parent_bone:
        # As Ctrl P > Bone does: it stays where it is.
        stands = made.matrix_world.copy()
        made.parent, made.parent_type, made.parent_bone = rig, "BONE", parent_bone
        made.matrix_world = stands
    return made


def key(rig, name, frame, bone_name, turn=None, place=None, size=None):
    """Keys degrees, a place or a size of a bone in the action `name`."""
    action = bpy.data.actions.get(name) or bpy.data.actions.new(name)
    action.use_fake_user = True
    data = rig.animation_data_create()
    if data.action != action:
        data.action = action
    posed = rig.pose.bones[bone_name]
    posed.rotation_mode = "XYZ"
    for way, value in (("rotation_euler", turn and Euler([math.radians(one) for one in turn])),
                       ("location", place), ("scale", size)):
        if value is not None:
            setattr(posed, way, value)
            posed.keyframe_insert(way, frame=frame)
    return action


def puppet():
    """Somebody with a left arm that has a hand and a fingertip, and bones that lie crooked."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.scene.render.fps = 15
    bpy.ops.object.armature_add(location=(3, 0, 0))
    rig = bpy.context.object
    rig.name = "Puppet"
    bpy.ops.object.mode_set(mode="EDIT")
    rig.data.edit_bones.remove(rig.data.edit_bones[0])
    bone(rig, "Body", (0, 0, 1), (0, 0, 1.6))
    # It helps only, so the arm is on the body.
    bone(rig, "Shoulder", (0, 0, 1.5), (0.2, 0, 1.5), "Body", deform=False)
    bone(rig, "Arm.L", (0.3, 0, 1.5), (0.7, 0.1, 1.2), "Shoulder", roll=0.7)
    bone(rig, "Hand.L", (0.7, 0.1, 1.2), (0.9, -0.1, 1.0), "Arm.L", roll=-1.2)
    bone(rig, "Tip", (0.9, -0.3, 0.9), (0.9, -0.5, 0.9), "Hand.L")
    bpy.ops.object.mode_set(mode="OBJECT")
    cube(rig, "Trunk", (3, 0, 1.4), (0.4, 0.3, 0.8), "Body")
    # At the front, which is -Y in Blender.
    cube(rig, "Nose", (3, -0.3, 1.7), (0.1, 0.2, 0.1), "Body")
    cube(rig, "Mitten", (3.8, 0, 1.1), (0.2, 0.2, 0.2), "Shoulder").name = "Pad"
    wave = key(rig, "wave", 1, "Arm.L", turn=(0, 0, 0))
    key(rig, "wave", 4, "Arm.L", turn=(40, 25, -70))
    key(rig, "wave", 4, "Hand.L", turn=(-20, 80, 35), place=(0.1, 0, 0.05))
    key(rig, "wave", 7, "Arm.L", turn=(0, 0, 0))
    key(rig, "wave", 7, "Shoulder", turn=(0, 30, 0))
    wave.use_frame_range, wave.use_cyclic = True, True
    wave.frame_start, wave.frame_end = 1, 7
    key(rig, "stand", 1, "Body", turn=(0, 0, 0))
    key(rig, "stand", 5, "Body", turn=(0, 0, 0))
    key(rig, "Fall Down", 1, "Body", turn=(0, 0, 0), place=(0, 0, 0))
    key(rig, "Fall Down", 3, "Body", turn=(-90, 20, 10), place=(0, -0.7, 0.2))
    key(rig, "Fall Down", 3, "Hand.L", size=(1, 1, 1))
    key(rig, "Fall Down", 4, "Hand.L", size=(0, 0, 0))
    bpy.context.view_layer.objects.active = rig
    return rig


def skin(rig, weights):
    """A mesh of two loose cubes, whose corners are on bones with these weights."""
    first = cube(rig, "Skin", (3, 0, 1.2), (0.3, 0.3, 0.3))
    second = cube(rig, "Other", (3.6, 0, 1.3), (0.3, 0.3, 0.3))
    for obj in (first, second):
        obj.select_set(True)
    bpy.context.view_layer.objects.active = first
    bpy.ops.object.join()
    for name, corners, weight in weights:
        group = first.vertex_groups.get(name) or first.vertex_groups.new(name=name)
        group.add(corners, weight, "REPLACE")
    first.modifiers.new("Armature", "ARMATURE").object = rig
    bpy.context.view_layer.objects.active = rig


def points(path):
    """The corners in an OBJ file as Rivet reads them, which turns `z` around."""
    lines = [line.split() for line in path.read_text("utf-8").splitlines()]
    return [Vector((float(x), float(y), -float(z))) for x, y, z in
            (line[1:4] for line in lines if line[:1] == ["v"])]


def volume(path):
    """More than nothing if the faces of an OBJ file look outwards."""
    corners, inside = [], 0
    for words in map(str.split, path.read_text("utf-8").splitlines()):
        if words[:1] == ["v"]:
            corners.append(Vector(map(float, words[1:4])))
        elif words[:1] == ["f"]:
            first, *rest = [corners[int(word.partition("/")[0]) - 1] for word in words[1:]]
            inside += sum(first.dot(a.cross(b)) for a, b in zip(rest, rest[1:]))
    return inside


class Written(unittest.TestCase):
    """A project for a figure, and the ways to write one into it."""

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.project = pathlib.Path(folder.name)
        for name in ("src", "models", "tests"):
            (self.project / name).mkdir()
        (self.project / "rivet.toml").write_text('title = "Puppet"\nkind = "3d"\n', "utf-8")
        self.figure = self.project / "models/puppet.figure"
        self.said = []

    def write(self, first="stand"):
        rivet_figure.write_figure(bpy.context, self.figure, first, self.said.append)
        return self.figure.read_text("utf-8")

    def refused(self, words):
        with self.assertRaisesRegex(rivet_figure.Problem, words):
            self.write()
        self.assertFalse(self.figure.exists())
