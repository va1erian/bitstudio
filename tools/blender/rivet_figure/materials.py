"""Colours and pictures of meshes, as Blender shows them and as Rivet can.

The exporter of Blender does not follow what goes into a colour, so it gets simple materials that say
only what is meant.
"""

import pathlib
import re
from dataclasses import dataclass

import bmesh
import bpy
from mathutils import Color

from .parts import Problem


@dataclass
class Look:
    """What a material says that a game can show."""

    # In linear light.
    colour: tuple = (1.0, 1.0, 1.0)
    picture: pathlib.Path | None = None
    # The map that lays the picture on a mesh: a name, or nothing for the one that renders.
    laid_by: str = ""
    # The painted colours it shows: a name, or nothing for the active ones.
    paint: str | None = None


def source(socket):
    """The node and the socket that a link into this one comes from, if there is one."""
    while socket.is_linked and not socket.links[0].is_muted:
        link = socket.links[0]
        if link.from_node.type != "REROUTE":
            return link.from_node, link.from_socket.name
        socket = link.from_node.inputs[0]
    return None, None


def moves_nothing(mapping):
    # Which of these there are depends on the type of the mapping.
    ways = [(mapping.inputs.get("Location"), 0), (mapping.inputs.get("Rotation"), 0), (mapping.inputs.get("Scale"), 1)]
    return mapping.vector_type != "NORMAL" and all(
        not way.is_linked and tuple(way.default_value) == (same,) * 3 for way, same in ways if way)


def map_of(node, material, say):
    """The name of the map that lays the picture of a node."""
    before, socket = source(node.inputs["Vector"])
    if before and before.type == "MAPPING" and moves_nothing(before):
        before, socket = source(before.inputs["Vector"])
    if before is None or before.type == "TEX_COORD" and socket == "UV":
        return ""
    if before.type in ("UVMAP", "ATTRIBUTE"):
        return before.uv_map if before.type == "UVMAP" else before.attribute_name
    say(f"the picture of the material `{material.name}` is laid on by nodes, which is not written; do it "
        "in the UV map")
    return ""


def file_of(picture, project, say):
    """The file of a picture, which has to be one that the game can read."""
    path = pathlib.Path(bpy.path.abspath(picture.filepath, library=picture.library)).resolve()
    if picture.packed_file or not picture.filepath or not path.is_relative_to(project) or not path.is_file():
        raise Problem(f"the picture `{picture.name}` has to be a file in the folder of the project; "
                      "save it there, and unpack it if it is packed (File > External Data)")
    if picture.is_dirty:
        say(f"the picture `{picture.name}` has changes that are not saved, so the game does not show them")
    return path


def read_look(material, project, say):
    """What a material of Blender looks like."""
    end = material.node_tree and material.node_tree.get_output_node("ALL")
    shader = source(end.inputs[0])[0] if end else None
    if shader is None or shader.type != "BSDF_PRINCIPLED":
        say(f"the material `{material.name}` has no Principled BSDF at its output, whose Base Color is what "
            "is written")
        return Look(tuple(material.diffuse_color[:3]))
    base = shader.inputs["Base Color"]
    look = Look(tuple(base.default_value[:3]))
    node, socket = source(base)
    if node is None:
        return look
    if node.type == "TEX_IMAGE" and node.image and socket == "Color":
        look.picture, look.laid_by = file_of(node.image, project, say), map_of(node, material, say)
    elif node.type == "RGB":
        look.colour = tuple(node.outputs[0].default_value[:3])
    elif node.type in ("VERTEX_COLOR", "ATTRIBUTE") and socket == "Color":
        look.paint = node.layer_name if node.type == "VERTEX_COLOR" else node.attribute_name
    else:
        say(f"the Base Color of the material `{material.name}` comes from nodes that are not written; give "
            "it a colour, a picture or a Color Attribute straight away, or bake it to a picture")
    return look


class Looks:
    """The simple materials of one export."""

    def __init__(self, project, say):
        self.project, self.say = project, say
        # The look and the simple material for each of Blender's, and for none.
        self.made = {}
        self.pictures = []
        # What each simple material is called in the end.
        self.names = {}

    def of(self, material):
        """The look of a material, or of none, and the simple material that says it."""
        if material not in self.made:
            look = read_look(material, self.project, self.say) if material else Look()
            self.made[material] = (look, self.simple(look, material.name if material else "plain"))
        return self.made[material]

    def simple(self, look, name):
        made = bpy.data.materials.new("rivet_look")
        tree = made.node_tree
        # By its type, as Blender may translate the names of nodes.
        base = next(node for node in tree.nodes if node.type == "BSDF_PRINCIPLED").inputs["Base Color"]
        base.default_value = (*look.colour, 1.0)
        if look.picture:
            node = tree.nodes.new("ShaderNodeTexImage")
            node.image = bpy.data.images.load(str(look.picture))
            self.pictures.append(node.image)
            tree.links.new(node.outputs["Color"], base)
        # Rivet tells materials apart by their names, and these have no spaces in a file.
        name = re.sub(r"\s+", "_", name)
        while name in self.names.values():
            name += "_"
        self.names[made.name] = name
        return made

    def remove(self):
        for _, made in self.made.values():
            bpy.data.materials.remove(made)
        for picture in self.pictures:
            bpy.data.images.remove(picture)


def materials_of(mesh, seen):
    """What each slot of a mesh has, some of which only its object has, `seen` as it is shown."""
    found = list(mesh.materials)
    for place, slot in enumerate(seen.material_slots):
        if place >= len(found):
            found.append(slot.material)
        elif slot.link == "OBJECT":
            found[place] = slot.material
    return [material and material.original for material in found] or [None]


def dress(name, mesh, seen, written, looks):
    """Gives a mesh simple materials, and the painted colours and the map that they show. Only those
    on `written` faces matter."""
    found = materials_of(mesh, seen)
    # As Blender shows a face on a slot that is not there.
    slots = [min(face.material_index, len(found) - 1) for face in mesh.polygons]
    used = {slot: looks.of(found[slot]) for slot in sorted({slots[face] for face in written})}
    mesh.materials.clear()
    for slot in range(len(found)):
        mesh.materials.append(used[slot][1] if slot in used else None)
    mesh.polygons.foreach_set("material_index", slots)
    choose_paint(name, mesh, [look for slot, (look, _) in used.items() if found[slot]], looks.say)
    choose_map(name, mesh, [look.laid_by for look, _ in used.values() if look.picture], looks.say)


def choose_map(name, mesh, asked, say):
    """Makes the map active that lays the pictures, as that is what is written."""
    renders = next((layer.name for layer in mesh.uv_layers if layer.active_render), None)
    known = {layer.name for layer in mesh.uv_layers}
    wanted = {one if one in known else renders for one in asked} - {None}
    if set(asked) - known - {""}:
        say(f"`{name}` has no UV map `{min(set(asked) - known - {''})}`, which lays a picture on it")
    if wanted:
        mesh.uv_layers.active = mesh.uv_layers[min(wanted)]
    if len(wanted) > 1:
        say(f"the pictures of `{name}` are laid on by different UV maps, and only `{min(wanted)}` is written; "
            "give each an object of its own")


def choose_paint(name, mesh, looks, say):
    """Makes the painted colours active that the materials show. Takes away those that none shows,
    as Rivet would show them instead of the material's. A mesh without a material shows them."""
    active = mesh.color_attributes.active_color
    shown = [None if look.paint is None else look.paint or (active.name if active else "") for look in looks]
    names = {paint for paint in shown if paint and paint in mesh.color_attributes}
    if names:
        mesh.color_attributes.active_color = mesh.color_attributes[min(names)]
        if set(shown) != {min(names)}:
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


def limited(parts):
    return " ".join(f"{min(max(float(part), 0.0), 1.0):.4f}" for part in parts)


def finish(path, names):
    """Gives materials their names, and writes their colours as colours on a screen are written.
    Blender has them there in linear light, unlike those of points, and Rivet would show them too
    dark. Neither can be brighter than white."""
    def on_screen(found):
        return "Kd " + limited(Color(map(float, found[1].split())).from_scene_linear_to_srgb())

    changes = [(r"^(usemtl|newmtl) (.+)$", lambda found: f"{found[1]} {names[found[2]]}"),
               (r"^Kd (.+)$", on_screen),
               (r"^(v \S+ \S+ \S+) (\S+) (\S+) (\S+)$", lambda found: f"{found[1]} {limited(found.groups()[1:])}")]
    for file in (path, path.with_suffix(".mtl")):
        text = file.read_text("utf-8")
        for pattern, change in changes:
            text = re.sub(pattern, change, text, flags=re.MULTILINE)
        file.write_text(text, "utf-8", newline="\n")
