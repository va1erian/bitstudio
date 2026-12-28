"""Plays actions in Blender, and leaves all as the person there had it."""

import re
from contextlib import contextmanager

import bpy
from mathutils import Matrix


def channels(action):
    """What an action moves, and for whom."""
    return [bag for layer in action.layers for strip in layer.strips for bag in strip.channelbags]


def paths(action, slot):
    """All that an action keys in its slot."""
    return {curve.data_path for bag in channels(action) if bag.slot == slot for curve in bag.fcurves}


class Kept:
    """The value of something that an action can key."""

    def __init__(self, owner, path):
        """Raises `ValueError` for what is gone."""
        value = owner.path_resolve(path)
        self.value = tuple(value) if hasattr(value, "__len__") and not isinstance(value, str) else value
        # A property that a person has made is in brackets, and its name can have anything in it.
        made = re.fullmatch(r'(.*)\["((?:[^"\\]|\\.)*)"\]', path, re.DOTALL)
        before, _, self.name = path.rpartition(".")
        if made:
            before, self.name = made[1], bpy.utils.unescape_identifier(made[2])
        self.is_made = made is not None
        self.holder = owner.path_resolve(before) if before else owner

    def put_back(self):
        if self.is_made:
            self.holder[self.name] = self.value
        else:
            setattr(self.holder, self.name, self.value)


def keep(owner, wanted):
    kept = []
    for path in sorted(wanted):
        try:
            kept.append(Kept(owner, path))
        except ValueError:
            # A key of something that is gone.
            continue
    return kept


def keep_all_animated():
    """All that changes when Blender goes to a frame, whatever it is on. What was changed by hand
    and not keyed would be lost."""
    kept = []
    found = bpy.data.user_map()
    trees = [one.node_tree for one in found if getattr(one, "node_tree", None)]
    for owner in [*found, *trees]:
        data = getattr(owner, "animation_data", None)
        if data:
            playing = [data, *(strip for track in data.nla_tracks for strip in track.strips)]
            wanted = [paths(one.action, one.action_slot) for one in playing if one.action]
            kept += keep(owner, set().union(*wanted))
    return kept


@contextmanager
def played(scene, rig, actions):
    """Lets actions be played on the armature: gives what begins one with all as it was, but the
    bones at rest. Puts back in the end what the person at Blender had."""
    data = rig.animation_data_create()
    before = (data.action, data.action_slot, data.use_nla)
    frame, position = (scene.frame_current, scene.frame_subframe), rig.data.pose_position
    ways = ("location", "rotation_quaternion", "rotation_euler", "rotation_axis_angle", "scale")
    # The actions may key more than that: how much a constraint does, or a switch.
    known = {bone.path_from_id(way) for bone in rig.pose.bones for way in ways}
    kept = keep_all_animated() + keep(rig, known.union(*(paths(action, slot) for action, slot in actions)))

    def begin(action, slot):
        data.action = None
        for one in kept:
            one.put_back()
        for bone in rig.pose.bones:
            bone.matrix_basis = Matrix.Identity(4)
        data.action, data.action_slot = action, slot

    try:
        data.use_nla = False
        rig.data.pose_position = "POSE"
        yield begin
    finally:
        rig.data.pose_position = position
        data.action, slot, data.use_nla = before
        if data.action:
            # Blender chooses a slot by itself, also where there was none.
            data.action_slot = slot
        scene.frame_set(frame[0], subframe=frame[1])
        for one in kept:
            one.put_back()
        bpy.context.view_layer.update()
