"""Tests the movements that the exporter writes, and asks a game whether they are those of Blender."""

import re
import subprocess
import unittest

import bpy

from puppet import GAME, RIVET, Written, bone, cube, key, puppet, rivet_figure, skin

# Compares where the game has the parts of the figure with where Blender has the bones.
NEAR = """fn near(a: vec, b: vec) -> bool {
    let away = a - b;
    return away.x.abs() < 0.03 && away.y.abs() < 0.03 && away.z.abs() < 0.03;
}
"""


class Movements(Written):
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

    def test_a_slot_has_a_time_of_its_own(self):
        rig = puppet()
        text = self.write()
        goal = bpy.data.objects.new("Goal", None)
        goal.animation_data_create().action = bpy.data.actions["Fall Down"]
        goal.animation_data.action_slot = bpy.data.actions["Fall Down"].slots.new("OBJECT", "Goal")
        for frame in (1, 60):
            goal.keyframe_insert("location", frame=frame)
        self.assertEqual(bpy.data.actions["Fall Down"].frame_range[1], 60)
        self.assertEqual(self.write(), text)
        # What follows such a goal is told of, also if it does not play the action now.
        self.assertEqual(self.said, [])
        rig.pose.bones["Hand.L"].constraints.new("IK").target = goal
        bpy.context.scene.collection.objects.link(goal)
        for action in (bpy.data.actions["Fall Down"], None):
            goal.animation_data.action = action
            self.write()
            self.assertIn("`Hand.L` follows `Goal`", self.said.pop())

    def test_actions_of_an_armature_with_the_old_name_are_said(self):
        rig = puppet()
        rig.name = "Hero"
        self.write()
        self.assertEqual(self.said, [], "the name alone changes nothing")
        other = bpy.data.objects.new("Puppet", rig.data.copy())
        bpy.context.scene.collection.objects.link(other)
        self.write()
        self.assertRegex(self.said[0], "left out.*`stand` of `Puppet`, `wave` of `Puppet`.*the name `Hero`")
        for action in bpy.data.actions:
            action.slots[0].name_display = "Hero"
        self.said.clear()
        self.assertEqual(self.write().count("move "), 3)
        self.assertEqual(self.said, [])

    def test_a_loop_keeps_its_time_whatever_the_step(self):
        puppet()
        bpy.context.scene.frame_step = 4
        self.assertRegex(self.write().partition("move wave")[2], r"^\npose 16\b.*\npose 8\b.*\n$")

    def test_the_shortest_loop_has_a_pose(self):
        puppet()
        bpy.context.scene.render.fps = 60
        bpy.data.actions["wave"].frame_end = 1.25
        self.assertRegex(self.write(), r"move wave\npose 1\b.*\n$")

    def test_a_goal_on_the_armature_is_no_trouble(self):
        rig = puppet()
        pole = bpy.data.objects.new("Pole", None)
        bpy.context.scene.collection.objects.link(pole)
        pole.parent = rig
        rig.pose.bones["Hand.L"].constraints.new("DAMPED_TRACK").target = pole
        self.write()
        self.assertEqual(self.said, [])

    def test_what_is_not_keyed_stays(self):
        rig = puppet()
        pad = bpy.data.objects["Pad"]
        pad.keyframe_insert("location", frame=1)
        pad.location.x += 1
        moved = tuple(pad.location)
        odd = rig.pose.bones["Body"]
        odd["a[b"] = 1.0
        odd.keyframe_insert('["a[b"]', frame=1)
        odd["a[b"] = 2.0
        odd["kind"] = 1
        odd.id_properties_ui("kind").update(items=[("A", "A", ""), ("B", "B", "")])
        odd.keyframe_insert('["kind"]', frame=1)
        fewer = pad.modifiers.new("Fewer", "DECIMATE")
        fewer.keyframe_insert("delimit", frame=1)
        fewer.delimit = {"SEAM", "SHARP"}
        for posed, action in ((rig.pose.bones["Hand.L"], "wave"), (rig.pose.bones["Hand.L"], "stand")):
            rig.animation_data.action = bpy.data.actions[action]
            if action == "wave":
                posed.rotation_mode = "QUATERNION"
                posed.keyframe_insert("rotation_mode", frame=1)
        posed.rotation_mode, posed.rotation_euler = "XYZ", (0.5, 0.25, 0.125)
        self.write()
        self.assertEqual(tuple(posed.rotation_euler), (0.5, 0.25, 0.125))
        self.assertEqual(fewer.delimit, {"SEAM", "SHARP"})
        self.assertEqual(odd["kind"], 1)
        self.assertEqual(tuple(pad.location), moved)
        self.assertEqual(odd["a[b"], 2.0)
        rig.animation_data.action_slot = None
        self.write()
        self.assertIsNone(rig.animation_data.action_slot)
        self.assertIsNotNone(rig.animation_data.action)

    def test_the_modes_stay(self):
        rig = puppet()
        skin(rig, [("Body", range(16), 1.0)])
        bpy.ops.object.mode_set(mode="POSE")
        bpy.context.view_layer.objects.active = bpy.data.objects["Skin"]
        bpy.ops.object.mode_set(mode="WEIGHT_PAINT")
        self.assertEqual(rig.mode, "POSE")
        for name in ("Trunk", "Nose", "Pad"):
            self.assertEqual(bpy.data.objects[name].mode, "OBJECT")
        self.write()
        self.assertEqual((rig.mode, bpy.context.object.name, bpy.context.object.mode), ("POSE", "Skin", "WEIGHT_PAINT"))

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
