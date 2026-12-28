"""Tests the exporter for figures in Blender itself, and what it writes in a game.

Needs `pip install bpy==5.3.1` for a Python of the same version as that Blender's, and
`cargo build -p rivet-cli`.

    python tools/test_blender.py
"""

import math
import pathlib
import re
import subprocess
import sys
import tempfile
import unittest

import bpy
from mathutils import Euler, Vector

ROOT = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools/blender"))
import rivet_figure  # noqa: E402 - found only there

RIVET = ROOT / "target/debug" / ("rivet.exe" if sys.platform == "win32" else "rivet")

# Compares where the game has the parts of the figure with where Blender has the bones.
GAME = """let PUPPET = figure("models/puppet.figure");
struct Puppet;
on start { spawn(Pos { at: vec(0.0, 0.0, 6.0) }, Turn { }, Figure { figure: PUPPET }, Puppet); }
"""
NEAR = """fn near(a: vec, b: vec) -> bool {
    let away = a - b;
    return away.x.abs() < 0.03 && away.y.abs() < 0.03 && away.z.abs() < 0.03;
}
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


class Written(unittest.TestCase):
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

    def test_a_game_has_every_part_where_blender_has_it(self):
        rig = puppet()
        text = self.write()
        self.assertEqual(self.said, [])
        tests = []
        for action in ("stand", "wave", "Fall Down"):
            rig.animation_data.action = bpy.data.actions[action]
            for posed in rig.pose.bones:
                posed.rotation_euler, posed.location, posed.scale = (0, 0, 0), (0, 0, 0), (1, 1, 1)
            for frame in range(1, 7 if action == "wave" else 4):
                bpy.context.scene.frame_set(frame)
                lines = []
                for name in ("Body", "Arm.L", "Hand.L", "Tip"):
                    x, y, z = rig.pose.bones[name].head
                    lines.append(f'expect(near(space.part(who, "{rivet_figure.rivet_name(name)}"), '
                                 f"vec({-x:.3f}, {z:.3f}, {6 - y:.3f})));")
                tests.append(f"""test "{action} {frame}" {{
    start();
    let mut met = 0;
    for (who: Entity, figure: mut Figure, Puppet) {{
        figure.plays = movement("{rivet_figure.rivet_name(action)}");
        wait(1);
        figure.tick = {frame * 4 - 2}; figure.still = true;
        wait(2);
        {' '.join(lines)}
        met += 1;
    }}
    expect(met == 1);
}}""")
        (self.project / "src/main.rv").write_text(GAME, "utf-8")
        (self.project / "tests/main.rv").write_text(NEAR + "\n".join(tests), "utf-8")
        ran = subprocess.run([RIVET, "test", self.project], capture_output=True, text=True)
        self.assertEqual(ran.returncode, 0, f"{text}\n{ran.stdout}{ran.stderr}")
        self.assertIn(f"{len(tests)} passed, 0 failed", ran.stdout)

    def test_movements(self):
        puppet()
        text = self.write()
        moves = re.findall("^move .*", text, re.MULTILINE)
        self.assertEqual(moves, ["move stand once", "move fall_down once", "move wave"])
        self.assertIn("move stand once\npose 20\n", text, "what holds still is one pose")
        self.assertEqual(text.partition("move wave")[2].count("pose 4"), 6, "a loop ends before its first")
        self.assertRegex(text, r"pose 4  body=\S+  hand_l=off\n", "a size of nothing leaves a part out")
        self.assertTrue(self.write("wave").partition("move ")[2].startswith("wave\n"))

    def test_other_frame_rates_keep_the_time(self):
        puppet()
        bpy.context.scene.render.fps = 24
        text = self.write().partition("move wave")[2]
        self.assertEqual(sum(map(int, re.findall(r"^pose (\d+)", text, re.MULTILINE))), 15)
        bpy.context.scene.frame_step = 2
        # Its third pose is its second again, on the way back.
        self.assertRegex(self.write(), r"move wave\npose 5  .*\npose 10  .*\n$")
        bpy.context.scene.render.fps = 240
        self.figure.unlink()
        self.refused("Frame Rate")

    def test_parts_and_meshes(self):
        puppet()
        text = self.write()
        self.assertRegex(text, r"part body +models/puppet/body.obj +0 1 0\n")
        self.assertRegex(text, r"part arm_l +-0.3 0.5 0 +on=body\n", "the left is at -x")
        self.assertNotIn("shoulder", text)
        nose = max(points(self.project / "models/puppet/body.obj"), key=lambda point: point.z)
        self.assertAlmostEqual(nose.z, 0.4, places=4, msg="who looks along -Y looks along z")
        self.assertAlmostEqual(nose.y, 0.7, delta=0.06)

    def test_colours_are_those_that_blender_shows(self):
        puppet()
        for name in ("Trunk", "Nose"):
            coat = bpy.data.materials.new(name)
            coat.diffuse_color = (0.1, 0.25, 0.6, 1)
            coat.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (0.1, 0.25, 0.6, 1)
            bpy.data.objects[name].data.materials.append(coat)
        self.write()
        text = (self.project / "models/puppet/body.mtl").read_text("utf-8")
        colours = re.findall(r"^Kd (\S+) (\S+) (\S+)$", text, re.MULTILINE)
        self.assertEqual([[round(float(part), 2) for part in colour] for colour in colours],
                         [[0.35, 0.54, 0.8]] * 2)

    def test_a_skin_is_cut_by_its_weights(self):
        rig = puppet()
        skin(rig, [("Body", range(0, 8), 1.0), ("Arm.L", range(8, 16), 0.8), ("Body", range(8, 16), 0.1)])
        text = self.write()
        self.assertEqual(self.said, [])
        self.assertIn("models/puppet/arm_l.obj", text)
        self.assertEqual(len(points(self.project / "models/puppet/arm_l.obj")), 8)

    def test_what_may_not_be_meant_is_said(self):
        rig = puppet()
        skin(rig, [("Body", range(0, 8), 0.5), ("Arm.L", range(4, 8), 1.0)])
        key(rig, "stand", 3, "Hand.L", size=(2, 2, 2))
        bpy.data.objects["Nose"].hide_set(True)
        bpy.data.actions["wave"].use_fake_user = False
        cube(rig, "Hat", (3, 0, 2), (0.1, 0.1, 0.1)).parent = rig
        bpy.context.view_layer.objects.active = rig
        self.write()
        said = "\n".join(self.said)
        for words in ("4 faces of `Skin` have corners", "6 faces of `Skin` are on no bone",
                      "`Nose` is hidden", "`Hat` is on the armature but", "forgets `wave`", "`stand` changes the size of `Hand.L`"):
            self.assertIn(words, said)
        self.assertNotIn("`Tip`", said, "it only hangs on what is larger")

    def test_nothing_is_changed_in_blender(self):
        rig = puppet()
        bpy.ops.object.mode_set(mode="POSE")
        bpy.context.scene.frame_set(3)
        rig.pose.bones["Tip"].location = (1, 2, 3)

        def state():
            return (bpy.context.mode, bpy.context.scene.frame_current, rig.animation_data.action.name,
                    rig.animation_data.action_slot.identifier, rig.data.pose_position,
                    [tuple(bone.matrix_basis.to_translation()) for bone in rig.pose.bones],
                    sorted(obj.name for obj in bpy.data.objects if obj.select_get()),
                    bpy.context.view_layer.objects.active.name,
                    len(bpy.data.objects), len(bpy.data.meshes), len(bpy.data.collections))
        before = state()
        self.write()
        self.assertEqual(state(), before)
        rig.animation_data.action = None
        self.write()
        self.assertIsNone(rig.animation_data.action)

    def test_what_cannot_be_written_is_refused(self):
        rig = puppet()
        rig.scale = (1, 2, 1)
        bpy.context.view_layer.update()
        self.refused("apply its scale")
        rig = puppet()
        bpy.data.actions["wave"].name = "Fall-Down"
        self.refused("both be `fall_down`")
        rig = puppet()
        bpy.data.actions["stand"].layers[0].strips[0].channelbags[0].fcurves[0].keyframe_points[-1].co.x = 200
        key(rig, "stand", 200, "Body", turn=(0, 90, 0))
        self.refused("at most 128")
        rig = puppet()
        for action in list(bpy.data.actions):
            bpy.data.actions.remove(action)
        self.refused("no action")
        puppet()
        self.figure = self.figure.with_name("my puppet.figure")
        self.refused("space")
        self.figure = self.figure.with_name("puppet")
        self.refused("end in")
        self.figure = self.figure.with_name("puppet.figure")
        (self.project / "rivet.toml").unlink()
        self.refused("rivet.toml")

    def test_the_menu_has_it(self):
        puppet()
        rivet_figure.register()
        self.addCleanup(rivet_figure.unregister)
        self.assertEqual(bpy.ops.export_scene.rivet_figure(filepath=str(self.figure)), {"FINISHED"})
        self.assertTrue(self.figure.is_file())


if __name__ == "__main__":
    unittest.main()
