"""Colours and pictures of meshes, as Blender shows them and as Rivet can."""

import pathlib
import re

import bmesh
import bpy
from mathutils import Color

from .parts import Problem


def fill_slots(mesh, seen, plain):
    """Gives a mesh all materials of the object it is from, some of which only the object has. Faces
    that have none get `plain`: Blender's exporter names no material for them, so they would get
    that of the faces before."""
    found = [slot.material.original if slot.material else plain for slot in seen.material_slots]
    for slot, material in enumerate(found or [plain]):
        if slot < len(mesh.materials):
            mesh.materials[slot] = material
        else:
            mesh.materials.append(material)
    for face in mesh.polygons:
        # As Blender shows one that is on a slot that is not there.
        face.material_index = min(face.material_index, len(mesh.materials) - 1)


def used(mesh):
    """The materials that faces have."""
    return {mesh.materials[face.material_index] for face in mesh.polygons}


def nodes(material):
    return material.node_tree.nodes if material.node_tree else []


def feeds_colour(node):
    """Whether what a node gives is the colour that is written. The exporter of Blender follows
    nothing but a link straight into the colour of the shader."""
    return any(link.to_node.type == "BSDF_PRINCIPLED" and link.to_socket.name == "Base Color"
               for output in node.outputs for link in output.links)


def reads_paint(material, mesh):
    """The painted colours of a mesh that a material shows: their name, or none."""
    names = [node.layer_name if node.type == "VERTEX_COLOR" else node.attribute_name
             for node in nodes(material) if node.type in ("VERTEX_COLOR", "ATTRIBUTE")]
    active = mesh.color_attributes.active_color
    found = [name or (active.name if active else "") for name in names]
    return next((name for name in found if name in mesh.color_attributes), None)


def keep_shown_paint(name, mesh, plain, say):
    """Takes away painted colours that no material shows, as Rivet would show them instead of the
    material's. A mesh without a material shows them."""
    materials = used(mesh)
    shown = {material: reads_paint(material, mesh) for material in materials - {plain}}
    names = {paint for paint in shown.values() if paint}
    if names:
        mesh.color_attributes.active_color = mesh.color_attributes[min(names)]
        if len(names) > 1 or None in shown.values():
            say(f"`{name}` has faces that show its painted colours `{min(names)}` and faces that do not, "
                "and a mesh is written with them on all; give the others an object of their own")
    elif shown:
        for paint in [paint.name for paint in mesh.color_attributes]:
            mesh.color_attributes.remove(mesh.color_attributes[paint])
    if not mesh.color_attributes:
        # The name of one that is gone stays, and Blender's exporter writes black for it.
        mesh.color_attributes.active_color_name = ""


def split_paint(mesh):
    """Gives each colour at a point a point of its own, as an OBJ file has one colour for each."""
    paint = mesh.color_attributes.active_color
    if not paint or paint.domain != "CORNER":
        return
    normals = [normal.vector.copy() for normal in mesh.corner_normals]
    colours = [tuple(round(part, 4) for part in corner.color) for corner in paint.data]
    is_smooth = any(face.use_smooth for face in mesh.polygons)
    cut = bmesh.new()
    cut.from_mesh(mesh)
    corners = [corner for face in cut.faces for corner in face.loops]
    # The point that has a colour, for each point and colour of the mesh as it was.
    owners, same, met = {}, {}, set()
    for corner, colour, point in [(corner, colour, corner.vert.index) for corner, colour in zip(corners, colours)]:
        if point not in met:
            met.add(point)
            owners[point, colour] = corner.vert
        elif owners.get((point, colour)) != corner.vert:
            made = bmesh.utils.loop_separate(corner)
            if made is not None:
                same[made] = owners.setdefault((point, colour), made)
    bmesh.ops.weld_verts(cut, targetmap={made: owner for made, owner in same.items() if made != owner})
    cut.to_mesh(mesh)
    cut.free()
    if is_smooth:
        # The light goes over the edges between two colours as before.
        mesh.normals_split_custom_set(normals)


def check_materials(meshes, project, say):
    """Refuses pictures that the game could not read, and tells of what is not written."""
    for material in sorted(set().union(*map(used, meshes)), key=lambda one: one.name):
        pictures = [node for node in nodes(material) if node.type == "TEX_IMAGE" and node.image]
        shown = [node.image for node in pictures if feeds_colour(node)]
        for picture in shown:
            path = pathlib.Path(bpy.path.abspath(picture.filepath, library=picture.library)).resolve()
            if picture.packed_file or not picture.filepath or not path.is_relative_to(project):
                raise Problem(f"the picture `{picture.name}` has to be a file in the folder of the project; "
                              "save it there, and unpack it if it is packed (File > External Data)")
        if not any(node.type == "BSDF_PRINCIPLED" for node in nodes(material)):
            say(f"the material `{material.name}` has no Principled BSDF, whose Base Color is what is written")
        elif pictures and not shown:
            say(f"the picture of the material `{material.name}` is not written, as it does not go straight "
                "into the Base Color of its Principled BSDF")


def limited(parts):
    return " ".join(f"{min(max(float(part), 0.0), 1.0):.4f}" for part in parts)


def show_as_blender_does(path):
    """Writes the colours of materials as colours on a screen are written. Blender has them there
    in linear light, unlike those of points, and Rivet would show them too dark. Neither can be
    brighter than white."""
    def on_screen(found):
        return "Kd " + limited(Color(map(float, found[1].split())).from_scene_linear_to_srgb())

    materials = path.with_suffix(".mtl")
    text = re.sub(r"^Kd (.+)$", on_screen, materials.read_text("utf-8"), flags=re.MULTILINE)
    materials.write_text(text, "utf-8", newline="\n")
    text = re.sub(r"^(v \S+ \S+ \S+) (\S+) (\S+) (\S+)$", lambda found: f"{found[1]} {limited(found.groups()[1:])}",
                  path.read_text("utf-8"), flags=re.MULTILINE)
    path.write_text(text, "utf-8", newline="\n")
