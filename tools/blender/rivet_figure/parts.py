"""From the bones of an armature to the parts of a figure."""

import re
from dataclasses import dataclass

from mathutils import Matrix, Vector

# Where Rivet has the axes of Blender. `x` goes to the right, `y` up and `z` away from the viewer.
# A model that looks at Blender's front view looks along `z`, as whoever has a yaw of 0 does.
TO_RIVET = Matrix(((-1, 0, 0), (0, 0, 1), (0, -1, 0)))

# What crates/rivet-space/src/figure.rs allows.
MAX_PARTS = 16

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
    """Refuses names that are the same in Rivet. Blender has two that are the same when one of them
    is linked from another file."""
    known = {}
    for name in names:
        made = rivet_name(name)
        if made in known:
            raise Problem(f"the {what} `{known[made]}` and `{name}` would both be `{made}`")
        known[made] = name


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


def goals(rule):
    """The objects that a constraint follows."""
    found = [getattr(rule, "target", None), getattr(rule, "pole_target", None)]
    found += [one.target for one in getattr(rule, "targets", [])]
    return [goal for goal in found if goal]


def read_parts(rig, stands):
    """The parts of an armature that `stands` so, each after the one that it is on."""
    bones = [bone for bone in rig.data.bones if bone.use_deform]
    bones.sort(key=lambda bone: len(bone.parent_recursive))
    if not bones:
        raise Problem(f"`{rig.name}` has no bone that deforms")
    if len(bones) > MAX_PARTS:
        raise Problem(f"`{rig.name}` has {len(bones)} bones that deform, and a figure has at most "
                      f"{MAX_PARTS} parts; turn off Deform for those that only help")
    once_each([bone.name for bone in bones], "bones")
    place = {bone.name: index for index, bone in enumerate(bones)}
    turned = TO_RIVET @ stands
    parts = []
    for bone in bones:
        above = deforming(bone.parent)
        head = above.head_local if above else Vector()
        parts.append(Part(rivet_name(bone.name), bone.name, place[above.name] if above else None,
                          turned @ (bone.head_local - head), bone.matrix_local.copy()))
    return parts
