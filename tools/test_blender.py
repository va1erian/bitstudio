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
                         [[0.35, 0.54, 0.8]] * 2 + [[1, 1, 1]], "one has no material")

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

    def test_the_armature_may_be_shown_at_rest(self):
        rig = puppet()
        text = self.write()
        rig.data.pose_position = "REST"
        self.assertEqual(self.write(), text)
        self.assertEqual(rig.data.pose_position, "REST")

    def test_an_action_leaves_nothing_to_the_next(self):
        rig = puppet()
        rig.pose.bones["Arm.L"]["reach"] = 0.0
        goal = rig.pose.bones["Arm.L"].constraints.new("DAMPED_TRACK")
        goal.target = bpy.data.objects["Trunk"]
        goal.influence = 0.0
        rig.animation_data.action = None
        text = self.write()
        rig.animation_data.action = bpy.data.actions["Fall Down"]
        goal.influence = 1.0
        goal.keyframe_insert("influence", frame=1)
        rig.pose.bones["Arm.L"]["reach"] = 1.0
        rig.pose.bones["Arm.L"].keyframe_insert('["reach"]', frame=1)
        rig.animation_data.action = None
        goal.influence = rig.pose.bones["Arm.L"]["reach"] = 0.0
        after = self.write()
        self.assertNotEqual(after, text)
        self.assertEqual(after.partition("move wave")[2], text.partition("move wave")[2])
        self.assertEqual((goal.influence, rig.pose.bones["Arm.L"]["reach"]), (0.0, 0.0))

    def test_keys_of_the_armature_itself_turn_nothing(self):
        rig = puppet()
        self.write()
        body = self.project / "models/puppet/body.obj"
        before = points(body)
        rig.animation_data.action = bpy.data.actions["wave"]
        for frame, turn in ((1, 0), (7, 1.5)):
            rig.rotation_euler.z = turn
            rig.keyframe_insert("rotation_euler", frame=frame)
        rig.animation_data.action, rig.rotation_euler.z = None, 0
        bpy.context.view_layer.update()
        self.write()
        self.assertEqual(points(body), before)
        self.assertEqual(rig.rotation_euler.z, 0)
        self.assertIn("`wave` also moves the armature itself", self.said[-1])

    def test_a_mesh_is_as_it_is_seen(self):
        puppet()
        nose = bpy.data.objects["Nose"]
        self.write()
        body = self.project / "models/puppet/body.obj"
        before = points(body)
        nose.keyframe_insert("location", frame=1)
        nose.location.z += 5
        nose.keyframe_insert("location", frame=7)
        bpy.context.scene.frame_set(1)
        self.write()
        for now, then in zip(points(body), before, strict=True):
            self.assertLess((now - then).length, 0.001)

    def test_a_mesh_that_is_sheared_keeps_its_shape(self):
        rig = puppet()
        hat, trunk = cube(rig, "Hat", (0, 0, 0), (1, 1, 1)), bpy.data.objects["Trunk"]
        hat.parent, hat.rotation_euler = trunk, (0, 0.7, 0)
        trunk.scale = (0.4, 0.3, -2)
        bpy.data.objects.remove(bpy.data.objects["Nose"])
        bpy.context.view_layer.objects.active = rig
        bpy.context.view_layer.update()
        wanted = {tuple(round(way, 2) + 0.0 for way in (3 - at.x, at.z - 1, -at.y)) for at in
                  (hat.matrix_world @ corner.co for corner in hat.data.vertices)}
        self.write()
        body = self.project / "models/puppet/body.obj"
        found = {tuple(round(way, 2) + 0.0 for way in point) for point in points(body)}
        self.assertLessEqual(wanted, found)
        self.assertGreater(volume(body), 0, "a mirror turns no mesh inside out")

    def test_two_armatures_have_actions_of_their_own(self):
        rig = puppet()
        text = self.write()
        ghost = rig.copy()
        ghost.name = "Ghost"
        ghost.animation_data_clear()
        bpy.context.scene.collection.objects.link(ghost)
        key(ghost, "Float", 1, "Body", turn=(0, 0, 0))
        key(ghost, "Float", 3, "Body", turn=(0, 9, 0))
        ghost.animation_data.action = bpy.data.actions["wave"]
        ghost.animation_data.action_slot = bpy.data.actions["wave"].slots[0]
        self.assertEqual(self.write(), text)
        bpy.context.view_layer.objects.active = ghost
        self.assertEqual(re.findall("^move (.*)", self.write(), re.MULTILINE), ["float once", "wave"])

    def test_the_end_is_written_whatever_the_step(self):
        puppet()
        bpy.context.scene.frame_step = 2
        self.assertRegex(self.write(), r"move fall_down once\n(pose .*\n){2}pose 8  .*hand_l=off\n")

    def test_what_it_begins_with_is_named_as_in_blender(self):
        puppet()
        self.assertTrue(self.write("Fall Down").partition("move ")[2].startswith("fall_down once"))
        self.assertEqual(self.said, [])
        self.assertTrue(self.write("Wafe").partition("move ")[2].startswith("fall_down once"))
        self.assertIn("no action `wafe`", self.said[-1])

    def test_what_is_written_can_be_built(self):
        rig = puppet()
        red = bpy.data.materials.new("Red")
        red.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = (2, 0, 0, 1)
        trunk, nose = bpy.data.objects["Trunk"].data, bpy.data.objects["Nose"].data
        trunk.materials.append(red)
        bright = nose.color_attributes.new("Bright", "FLOAT_COLOR", "POINT")
        for corner in bright.data:
            corner.color = (2, 0.25, 0.6, 1)
        skin(rig, [("Body", range(16), 1.0)])
        text = self.write()
        folder = self.project / "models/puppet"
        self.assertRegex((folder / "body.mtl").read_text("utf-8"), r"newmtl plain\n(.*\n){1,3}Kd 1.0+ 1.0+ 1.0+\n")
        self.assertIn("Kd 1.0000 0.0000 0.0000", (folder / "body.mtl").read_text("utf-8"))
        obj = (folder / "body.obj").read_text("utf-8")
        self.assertEqual(obj.count("usemtl"), 4, "one for each object")
        self.assertIn(" 1.0000 0.5371 0.7977\n", obj)
        (self.project / "src/main.rv").write_text(GAME, "utf-8")
        ran = subprocess.run([RIVET, "check", self.project], capture_output=True, text=True)
        self.assertEqual(ran.returncode, 0, f"{text}\n{ran.stdout}{ran.stderr}")

    def test_groups_of_a_modifier_are_known(self):
        rig = puppet()
        skin(rig, [("Body", range(16), 1.0)])
        cap = cube(rig, "Cap", (3, 0, 2), (0.1, 0.1, 0.1))
        cap.vertex_groups.new(name="Zed")
        cap.vertex_groups.new(name="Arm.L").add(range(8), 1.0, "REPLACE")
        tree = bpy.data.node_groups.new("Join", "GeometryNodeTree")
        for way in ("INPUT", "OUTPUT"):
            tree.interface.new_socket("Geometry", in_out=way, socket_type="NodeSocketGeometry")
        ends = [tree.nodes.new(f"NodeGroup{way}") for way in ("Input", "Output")]
        join, other = tree.nodes.new("GeometryNodeJoinGeometry"), tree.nodes.new("GeometryNodeObjectInfo")
        other.inputs["Object"].default_value = cap
        tree.links.new(other.outputs["Geometry"], join.inputs[0])
        tree.links.new(ends[0].outputs[0], join.inputs[0])
        tree.links.new(join.outputs[0], ends[1].inputs[0])
        bpy.data.objects["Skin"].modifiers.new("Join", "NODES").node_group = tree
        bpy.context.view_layer.objects.active = rig
        self.assertIn("models/puppet/arm_l.obj", self.write())

    def test_pictures(self):
        puppet()
        coat = bpy.data.materials.new("Coat")
        bpy.data.objects["Trunk"].data.materials.append(coat)
        node = coat.node_tree.nodes.new("ShaderNodeTexImage")
        coat.node_tree.links.new(node.outputs["Color"], coat.node_tree.nodes["Principled BSDF"].inputs["Base Color"])
        node.image = bpy.data.images.new("wood", 16, 16)
        self.refused("picture `wood`")
        node.image.filepath_raw, node.image.file_format = str(self.project / "wood.png"), "PNG"
        node.image.save()
        self.write()
        self.assertIn("map_Kd ../../wood.png", (self.project / "models/puppet/body.mtl").read_text("utf-8"))
        self.figure.unlink()
        node.image.pack()
        self.refused("unpack it")

    def test_the_tweak_mode_is_left_alone(self):
        rig = puppet()
        strip = rig.animation_data.nla_tracks.new().strips.new("wave", 1, bpy.data.actions["wave"])
        strip.select = True
        rig.animation_data.action = None
        rig.animation_data.nla_tracks[0].is_solo = False
        rig.animation_data.nla_tracks.active = rig.animation_data.nla_tracks[0]
        rig.animation_data.use_tweak_mode = True
        self.assertTrue(rig.animation_data.use_tweak_mode)
        rig.pose.bones["Tip"].location = (1, 2, 3)
        self.refused("Tweak Mode")
        self.assertEqual(tuple(rig.pose.bones["Tip"].location), (1, 2, 3))

    def test_what_cannot_be_written_is_refused(self):
        rig = puppet()
        rig.scale = (1, 2, 1)
        bpy.context.view_layer.update()
        self.refused("apply its scale")
        rig = puppet()
        bpy.data.actions["wave"].name = "Fall-Down"
        self.refused("both be `fall_down`")
        rig = puppet()
        bpy.context.scene.frame_step = 70
        self.refused("Step of the frame range to 1")
        rig = puppet()
        bpy.data.libraries.write(str(self.project / "shared.blend"), {bpy.data.actions["stand"]})
        with bpy.data.libraries.load(str(self.project / "shared.blend"), link=True) as (_, wanted):
            wanted.actions = ["stand"]
        self.refused("`stand` and `stand` would both be `stand`")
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
