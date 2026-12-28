"""Writes a figure of Rivet from Blender: a `.figure` file, and the meshes of its parts beside it.

As an add-on it adds File > Export > Rivet Figure. Blender installs it from a ZIP file of this folder,
which releases have:

    python -m zipfile -c rivet_figure.zip tools/blender/rivet_figure

`__main__.py` runs it without a window. Each deforming bone of an armature is a part, and each
action a movement. How to build one is in docs/guide/figures.md, and the format in
docs/language.md#figures.
"""

import argparse
import pathlib
import re
import sys

import bpy
from bpy_extras.io_utils import ExportHelper

from .meshes import write_meshes
from .movements import FIRST, MAX_MOVES, read_actions, read_moves
from .parts import MAX_PARTS, Problem, number, read_parts, rivet_name, upright

__all__ = ["Problem", "main", "register", "rivet_name", "unregister", "write_figure"]

bl_info = {
    "name": "Rivet Figure",
    "description": "Writes an armature with its meshes and actions as a figure of Rivet",
    "author": "BitStudio",
    "version": (1, 0, 0),
    "blender": (5, 0, 0),
    "location": "File > Export > Rivet Figure (.figure)",
    "category": "Import-Export",
}


def find_rig(context):
    """The armature that is meant: the active one, or else the only one."""
    active = context.view_layer.objects.active
    found = [obj for obj in context.view_layer.objects if obj.type == "ARMATURE"]
    found = [active] if active in found else found
    if len(found) != 1:
        raise Problem("select the armature to write" if found else "there is no armature")
    rig = found[0]
    if rig.mode == "EDIT" or context.mode.startswith("EDIT"):
        raise Problem("leave Edit Mode first")
    if not rig.visible_get():
        raise Problem(f"`{rig.name}` is hidden, so that Blender does not move it; show it")
    if rig.animation_data and rig.animation_data.use_tweak_mode:
        raise Problem("leave the Tweak Mode of the NLA editor first (Tab)")
    return rig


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
    lines = [f"# Written from {source} by the add-on rivet_figure, which writes all of it again."]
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


def write_figure(context, path, first=FIRST, say=print):
    """Writes the figure, and tells `say` what is not as it may be meant. Returns what it wrote."""
    figure = pathlib.Path(path).resolve()
    rig, project = find_rig(context), find_project(figure)
    # Taken now, as an action may turn the armature.
    stands = upright(rig)
    parts = read_parts(rig, stands)
    actions = read_actions(rig, first, say)
    moves = read_moves(context, rig, parts, stands, actions, say)
    write_meshes(context, rig, parts, stands, figure, project, say)
    figure.write_text(figure_text(parts, moves), "utf-8", newline="\n")
    return f"{figure.name}: {len(parts)} of {MAX_PARTS} parts, {len(moves)} of {MAX_MOVES} movements"


class ExportRivetFigure(bpy.types.Operator, ExportHelper):
    """Write the armature, its meshes and its actions as a figure of Rivet"""

    bl_idname = "export_scene.rivet_figure"
    bl_label = "Export Rivet Figure"

    filename_ext = ".figure"
    filter_glob: bpy.props.StringProperty(default="*.figure", options={"HIDDEN"})
    first: bpy.props.StringProperty(
        name="Begins with", default=FIRST,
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
    """Writes the figure of the open file, as the words after `--` ask for it."""
    parser = argparse.ArgumentParser(prog="rivet_figure")
    parser.add_argument("figure", help="the .figure file, in the folder of a project")
    parser.add_argument("--first", default=FIRST, help=f"the movement it begins with ({FIRST})")
    asked = parser.parse_args(words)
    try:
        print(write_figure(bpy.context, asked.figure, asked.first,
                           lambda text: print("warning:", text, file=sys.stderr)))
    except (Problem, OSError) as problem:
        sys.exit(f"error: {problem}")
