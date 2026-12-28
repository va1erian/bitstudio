"""Tests the meshes, colours and pictures that the exporter writes."""

import re
import subprocess
import unittest

import bpy

from puppet import GAME, RIVET, Written, cube, points, puppet, skin, volume


def coloured(name, colour):
    made = bpy.data.materials.new(name)
    made.node_tree.nodes["Principled BSDF"].inputs["Base Color"].default_value = colour
    return made


class Meshes(Written):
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

    def test_what_is_written_can_be_built(self):
        rig = puppet()
        red = coloured("Red", (2, 0, 0, 1))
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

    def body(self, kind="obj"):
        return (self.project / f"models/puppet/body.{kind}").read_text("utf-8")

    def test_one_object_is_enough(self):
        rig = puppet()
        for name in ("Nose", "Pad"):
            bpy.data.objects.remove(bpy.data.objects[name])
        self.write()
        self.assertEqual(len(points(self.project / "models/puppet/body.obj")), 8)
        cube(rig, "Hat", (3, 0, 2), (0.1, 0.1, 0.1), "Body")
        bpy.context.view_layer.objects.active = rig
        self.write()
        self.assertEqual(len(points(self.project / "models/puppet/body.obj")), 16)

    def test_materials_may_be_those_of_the_object(self):
        puppet()
        trunk, red = bpy.data.objects["Trunk"], coloured("Red", (1, 0, 0, 1))
        trunk.data.materials.append(None)
        trunk.material_slots[0].link, trunk.material_slots[0].material = "OBJECT", red
        self.write()
        self.assertIn("newmtl Red", self.body("mtl"))

    def test_faces_may_be_on_a_slot_that_is_not_there(self):
        puppet()
        trunk = bpy.data.objects["Trunk"].data
        trunk.materials.append(coloured("Red", (1, 0, 0, 1)))
        for face in trunk.polygons:
            face.material_index = 3
        self.write()
        self.assertNotRegex(self.body(), r"usemtl\s*\n")
        self.assertIn("usemtl Red\n", self.body())

    def test_only_bones_that_deform_have_weight(self):
        rig = puppet()
        skin(rig, [("Body", range(8), 1.0), ("Arm.L", range(8, 16), 0.5), ("Shoulder", range(8, 16), 0.9)])
        self.assertIn("models/puppet/arm_l.obj", self.write())

    def test_what_is_left_out_is_said(self):
        rig = puppet()
        skin(rig, [("Body", range(16), 1.0)])
        eye = cube(rig, "Eye", (3, 0, 2), (0.1, 0.1, 0.1))
        eye.parent = bpy.data.objects["Skin"]
        held = cube(rig, "Held", (3, 0, 2), (0.1, 0.1, 0.1))
        held.constraints.new("CHILD_OF").target = rig
        cube(rig, "Tree", (9, 0, 2), (0.1, 0.1, 0.1))
        sign = bpy.data.objects.new("Sign", bpy.data.curves.new("Sign", "FONT"))
        bpy.context.scene.collection.objects.link(sign)
        sign.parent, sign.parent_type, sign.parent_bone = rig, "BONE", "Body"
        bpy.context.view_layer.objects.active = rig
        self.write()
        self.assertEqual(sorted(text.split("`")[1] for text in self.said), ["Eye", "Held", "Sign"])

    def test_pictures_that_are_not_written_are_said(self):
        puppet()
        coat = coloured("Coat", (1, 1, 1, 1))
        bpy.data.objects["Trunk"].data.materials.append(coat)
        tree, shader = coat.node_tree, coat.node_tree.nodes["Principled BSDF"]
        picture, way = tree.nodes.new("ShaderNodeTexImage"), tree.nodes.new("NodeReroute")
        picture.image = bpy.data.images.new("wood", 16, 16)
        tree.links.new(picture.outputs["Color"], way.inputs[0])
        tree.links.new(way.outputs[0], shader.inputs["Base Color"])
        self.write()
        self.assertIn("picture of the material `Coat` is not written", self.said[-1])
        tree.nodes.remove(shader)
        self.write()
        self.assertIn("`Coat` has no Principled BSDF", self.said[-1])

    def test_faces_that_are_painted_keep_their_edges(self):
        puppet()
        nose = bpy.data.objects["Nose"].data
        paint = nose.color_attributes.new("Paint", "BYTE_COLOR", "CORNER")
        for face in nose.polygons:
            for corner in face.loop_indices:
                paint.data[corner].color = (1, 0, 0, 1) if face.index < 3 else (0, 0, 1, 1)
        self.write()
        colours = re.findall(r"^v \S+ \S+ \S+ (.*)$", self.body(), re.MULTILINE)
        self.assertEqual(set(colours), {"1.0000 0.0000 0.0000", "0.0000 0.0000 1.0000"})
        faces = re.findall("^f .*", self.body(), re.MULTILINE)
        self.assertEqual(len(faces), 18, "three cubes")
        # Only points with both colours are there twice, so no more than two for each.
        self.assertLessEqual(len(colours), 16)

    def test_paint_that_is_not_shown_is_left_out(self):
        puppet()
        trunk = bpy.data.objects["Trunk"].data
        trunk.color_attributes.new("Mask", "BYTE_COLOR", "POINT")
        red = coloured("Red", (1, 0, 0, 1))
        trunk.materials.append(red)
        self.write()
        self.assertNotRegex(self.body(), r"(?m)^v( \S+){6}$")
        self.assertIn("Mask", trunk.color_attributes, "the mesh in Blender is as it was")
        pad = bpy.data.objects["Pad"].data
        pad.color_attributes.remove(pad.color_attributes.new("Gone", "BYTE_COLOR", "POINT"))
        self.write()
        self.assertNotRegex(self.body(), r"(?m)^v( \S+){6}$")
        shows = red.node_tree.nodes.new("ShaderNodeVertexColor")
        shows.layer_name = "Mask"
        red.node_tree.links.new(shows.outputs["Color"], red.node_tree.nodes["Principled BSDF"].inputs["Base Color"])
        self.write()
        self.assertRegex(self.body(), r"(?m)^v( \S+){6}$")
        self.assertEqual(self.said, [])
        trunk.materials.append(coloured("Blue", (0, 0, 1, 1)))
        trunk.polygons[0].material_index = 1
        self.write()
        self.assertIn("`Trunk` has faces that show its painted colours `Mask`", self.said[-1])


if __name__ == "__main__":
    unittest.main()
