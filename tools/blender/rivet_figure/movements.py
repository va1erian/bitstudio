"""From the actions of an armature to the movements of a figure."""

import math
from contextlib import contextmanager

import bpy
from mathutils import Matrix, Vector

from .parts import SLIGHT, TO_RIVET, Problem, goals, number, once_each, rivet_name

# What crates/rivet-space/src/figure.rs allows.
MAX_MOVES = 64
MAX_POSES = 128
MAX_TICKS = 255

# What a figure begins with, if nothing else is asked for.
FIRST = "stand"


def channels(action):
    """What an action moves, and for whom."""
    return [bag for layer in action.layers for strip in layer.strips for bag in strip.channelbags]


def is_for(slot, rig):
    """Whether a slot was made for this armature. It is for another one if that uses it, or gave it
    its name."""
    if slot.name_display == rig.name or rig in slot.users():
        return True
    other = bpy.data.objects.get(slot.name_display)
    return not slot.users() and not (other and other.type == "ARMATURE")


def slot_for(action, rig, others):
    """What an action does with the bones of this armature, if it does anything. One that does so for
    another armature is added to `others`."""
    known = tuple(f'pose.bones["{bpy.utils.escape_identifier(bone.name)}"]' for bone in rig.data.bones)
    moving = [bag.slot for bag in channels(action)
              if any(curve.data_path.startswith(known) for curve in bag.fcurves)]
    found = [slot for slot in moving if is_for(slot, rig)]
    if moving and not found:
        others.append(f"`{action.name}` of `{moving[0].name_display}`")
    # One that two armatures share has a slot for each.
    return next((slot for slot in found if slot.name_display == rig.name), found[0] if found else None)


def read_actions(rig, first, say):
    """The actions of the armature with their slots: `first`, and then by their names."""
    others = []
    slots = [(action, slot_for(action, rig, others)) for action in bpy.data.actions]
    found = [(action, slot) for action, slot in slots if slot]
    if others:
        say(f"left out, as these actions belong to another armature: {', '.join(others)}. To have one, give "
            f"its slot the name `{rig.name}`")
    if not found:
        raise Problem(f"`{rig.name}` has no action; key a pose of its bones")
    if len(found) > MAX_MOVES:
        raise Problem(f"there are {len(found)} actions, and a figure has at most {MAX_MOVES} movements")
    once_each([action.name for action, _ in found], "actions")
    for action, slot in found:
        if not action.users:
            say(f"Blender forgets `{action.name}` when it saves, as nothing uses it; turn on its Fake "
                "User, the shield beside its name")
        if any(path in ("location", "scale") or path.startswith("rotation") for path in paths(action, slot)):
            say(f"`{action.name}` also moves the armature itself, which is not written; move a bone instead")
    names = [rivet_name(action.name) for action, _ in found]
    first = rivet_name(first) if first.strip() else FIRST
    if first not in names and first != FIRST:
        say(f"there is no action `{first}` to begin with, so it is `{min(names)}`")
    return sorted(found, key=lambda one: (rivet_name(one[0].name) != first, rivet_name(one[0].name)))


def moves_itself(obj):
    """Whether an object or what it is on has keys, in an action that it plays or may play."""
    while obj:
        data = obj.animation_data
        if data and (data.action or data.nla_tracks):
            return True
        if any(slot.identifier == f"OB{obj.name}" for action in bpy.data.actions for slot in action.slots):
            return True
        obj = obj.parent
    return False


def tell_of_goals(rig, say):
    """Tells of goals that move by themselves, as only the armature plays the actions."""
    followed = {goal: bone.name for bone in rig.pose.bones for rule in bone.constraints
                for goal in goals(rule) if goal != rig}
    for goal, bone in followed.items():
        if moves_itself(goal):
            say(f"`{bone}` follows `{goal.name}`, which has keys of its own, and these are not of any one "
                "movement; make that goal a bone of the armature that does not deform")


def paths(action, slot):
    """All that an action keys in its slot."""
    return {curve.data_path for bag in channels(action) if bag.slot == slot for curve in bag.fcurves}


def loops(action):
    return action.use_frame_range and action.use_cyclic


def span(action, slot):
    """The first frame and the last. Others that share the action may take longer."""
    keyed = [curve.range() for bag in channels(action) if bag.slot == slot
             for curve in bag.fcurves if curve.keyframe_points]
    if action.use_frame_range or not keyed:
        return action.frame_range
    return min(first for first, _ in keyed), max(last for _, last in keyed)


def frames(action, slot, step):
    """The frames whose poses are written. The last one of a loop is its first again, and that of
    any other is what it ends in, whatever the step."""
    start, end = span(action, slot)
    count = max(1, math.ceil((end - start) / step - 1e-6))
    found = [start + index * step for index in range(count)]
    return found if loops(action) or end <= start else found + [end]


def yaw_pitch_roll(turn):
    """The angles of Rivet's `Turn`, whose matrix is in crates/rivet-space/src/turn.rs."""
    pitch = math.asin(max(-1.0, min(1.0, -turn[1][2])))
    if abs(turn[1][2]) > 0.999999:
        # Yaw and roll turn about the same axis then, so one of them does all of it.
        return math.atan2(-turn[2][0], turn[0][0]), pitch, 0.0
    return math.atan2(turn[0][2], turn[2][2]), pitch, math.atan2(turn[1][0], turn[1][1])


def stance(rig, parts, turned, scaled):
    """How each part is held now, as a pose has it: nothing for one that is as it was put. Adds the
    places of those with another size to `scaled`."""
    bones = rig.evaluated_get(bpy.context.evaluated_depsgraph_get()).pose.bones
    back = turned.inverted()
    # The turn of each part and the place of its middle, or nothing for one that is gone.
    held = []
    words = {}
    for index, part in enumerate(parts):
        above = held[part.on] if part.on is not None else (Matrix.Identity(3), Vector())
        if above is None:
            held.append(None)
            continue
        posed = bones[part.bone].matrix
        moved = turned @ (posed @ part.rest.inverted()).to_3x3() @ back
        sizes = [column.length for column in moved.col]
        if max(sizes) < SLIGHT:
            held.append(None)
            words[part.name] = "off"
            continue
        if any(abs(size - 1) > SLIGHT for size in sizes) or moved.determinant() < 0:
            scaled.add(index)
        turn = moved.to_quaternion().to_matrix()
        middle = turned @ posed.translation
        held.append((turn, middle))
        back_to_above = above[0].transposed()
        angles = [number(math.degrees(angle), 1) for angle in yaw_pitch_roll(back_to_above @ turn)]
        by = [number(way, 3) for way in back_to_above @ (middle - above[1]) - part.at]
        said = angles + by if by != ["0"] * 3 else angles
        if said != ["0"] * 3:
            words[part.name] = ",".join(said)
    return "  ".join(f"{name}={how}" for name, how in words.items())


def poses_a_second(scene):
    """One frame is one pose, or one in so many as the scene steps over."""
    rate = scene.render.fps / scene.render.fps_base / scene.frame_step
    if not 60 / MAX_TICKS <= rate <= 60:
        raise Problem(f"a pose is held for 1 to {MAX_TICKS} 60ths of a second, and here it would be "
                      f"{number(60 / rate, 2)}; set the Frame Rate to 15, and the Step of the frame range to 1")
    return rate


def read_poses(scene, rig, parts, turned, action, slot, say):
    """The poses of the action that is on the armature: how long each is held, and its parts."""
    rate = poses_a_second(scene)
    scaled = set()
    poses = []
    for index, frame in enumerate(frames(action, slot, scene.frame_step)):
        scene.frame_set(math.floor(frame), subframe=frame % 1)
        words = stance(rig, parts, turned, scaled)
        ticks = round((index + 1) * 60 / rate) - round(index * 60 / rate)
        # What holds still, as constant keys do, is written once.
        if poses and poses[-1][1] == words and poses[-1][0] + ticks <= MAX_TICKS:
            poses[-1][0] += ticks
        else:
            poses.append([ticks, words])
    # What hangs on one of another size has it from there.
    for part in [parts[index] for index in sorted(scaled) if parts[index].on not in scaled]:
        say(f"`{action.name}` changes the size of `{part.bone}`, and a part can only turn and move")
    if len(poses) > MAX_POSES:
        raise Problem(f"`{action.name}` has {len(poses)} poses, and a movement has at most {MAX_POSES}; "
                      "set the Frame Rate to 15, or a larger Step of the frame range")
    return poses


def put(rig, path, value):
    """Sets what a key of an action sets."""
    if path.endswith("]"):
        owner, _, name = path.rpartition("[")
        (rig.path_resolve(owner) if owner else rig)[bpy.utils.unescape_identifier(name[1:-2])] = value
    else:
        owner, _, name = path.rpartition(".")
        setattr(rig.path_resolve(owner) if owner else rig, name, value)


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
    known.update(*(paths(action, slot) for action, slot in actions))
    had = {}
    for path in known:
        try:
            value = rig.path_resolve(path)
        except ValueError:
            # A key of something that is gone.
            continue
        had[path] = tuple(value) if hasattr(value, "__len__") and not isinstance(value, str) else value

    def begin(action, slot):
        data.action = None
        for path, value in had.items():
            put(rig, path, value)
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
        if slot:
            data.action_slot = slot
        scene.frame_set(frame[0], subframe=frame[1])
        # What was moved by hand and not keyed is lost by going to a frame.
        for path, value in had.items():
            put(rig, path, value)
        bpy.context.view_layer.update()


def read_moves(context, rig, parts, stands, actions, say):
    """The name of each movement, whether it is `once`, and its poses."""
    tell_of_goals(rig, say)
    moves = []
    with played(context.scene, rig, actions) as begin:
        for action, slot in actions:
            begin(action, slot)
            poses = read_poses(context.scene, rig, parts, TO_RIVET @ stands, action, slot, say)
            moves.append((rivet_name(action.name), not loops(action), poses))
    return moves
