"""Who is not a person: slimes, which are clear and show what they have eaten, and a Warden, which is a stove
as large as a door. Their bodies and how they move.
"""

import math

import numpy as np

from bones import AHEAD, Joint, Skeleton, reach, turn, unit
from shapes import WHITE, Mesh, far_away

JELLY, DEEP, BONE = (0.30, 0.92, 0.36), (0.10, 0.42, 0.20), (0.92, 0.90, 0.78)
STEEL, TILE, STOVE = (0.58, 0.62, 0.74), (0.24, 0.42, 0.47), (0.26, 0.26, 0.34)
BRASS, GLOW, SOOT = (0.86, 0.60, 0.26), (1.0, 0.62, 0.18), (0.16, 0.15, 0.20)

# ---- Slimes ----

SLIME = Skeleton([Joint("core", (0, 1.3, 0), None, "core"), Joint("bone", (0.5, 2.1, -0.2), None, "bone"), Joint("drop", (0, 0, 0), None, "drop"),
                  Joint("eyes", (0, 2.6, 0), "drop", "eyes")], 0.72)


def slime_meshes(folder: str) -> None:
    drop = Mesh(90)
    drop.loft([(5.0, 0.35, 0.35, 0.1, -0.1, JELLY, 1.5), (4.7, 1.25, 1.2, 0.05, -0.05, JELLY, 1.4), (3.9, 2.35, 2.2, 0, 0, JELLY, 1.15), (2.7, 3.1, 2.9, 0, 0, JELLY, 0.95), (1.2, 3.75, 3.5, 0, 0, JELLY, 0.8),
               (0.1, 3.95, 3.7, 0, 0, JELLY, 0.5)], 10, ends=(True, False))
    for one in drop.faces:
        one.mix = "half"
    drop.scaled(SLIME.size).save(f"{folder}/drop")
    core = Mesh(80)
    core.loft([(0.9, 0.5, 0.5, 0, 0, DEEP, 1.2), (0.3, 1.5, 1.4, 0, 0, DEEP, 1.0), (-0.5, 1.9, 1.7, 0, 0, DEEP, 0.8), (-1.1, 1.3, 1.2, 0, 0, DEEP, 0.5)], 7)
    core.scaled(SLIME.size).save(f"{folder}/core")
    # Whoever that was, they were not from the office.
    bone = Mesh(70)
    bone.loft([(0.62, 0.25, 0.28, 0, 0, BONE, 1.0), (0.40, 0.56, 0.60, 0, 0, BONE, 1.05), (0.0, 0.58, 0.62, 0, 0.0, lambda ahead, side: SOOT if ahead > 0.6 else BONE, 1.0), (-0.60, 0.34, 0.40, 0, 0.12, BONE, 0.75)], 7)
    bone.scaled(SLIME.size).save(f"{folder}/bone")
    eyes = Mesh(80)
    for sign in (-1, 1):
        x = sign * 1.05
        eyes.loft([(0.62, 0.22, 0.12, x, 2.70, BONE, 1.05), (0.20, 0.64, 0.28, x, 2.82, BONE, 1.05), (-0.52, 0.40, 0.18, x, 2.86, BONE, 0.9)], 5, ends=(False, False))
        eyes.box((x - 0.24 - sign * 0.12, -0.28, 3.06), (x + 0.24 - sign * 0.12, 0.30, 3.24), SOOT, 0.8)
        # A brow, which says what it thinks.
        high, low = (0.74, 0.40) if sign > 0 else (0.40, 0.74)
        eyes.slab([(x - 0.72, high if sign < 0 else low, 2.95), (x - 0.72, (high if sign < 0 else low) + 0.24, 2.9), (x + 0.72, (low if sign < 0 else high) + 0.24, 2.9), (x + 0.72, low if sign < 0 else high, 2.95)][::-1], 0.26, DEEP, (1.0, 1.0))
    eyes.scaled(SLIME.size).save(f"{folder}/eyes")


def swim(tick: float, lasts: int, much: float = 1.0) -> dict:
    """What floats in it comes after it."""
    a, b = math.sin(2 * math.pi * tick / lasts), math.cos(2 * math.pi * tick / lasts)
    return {"core": (turn(a * 8, b * 6 * much, a * 8 * much), np.array([0.25 * a, 1.3 + 0.18 * b, 0.1 * b])),
            "bone": (turn(40 + a * 30, 20 + b * 25, a * 25), np.array([0.75 + 0.35 * b, 2.35 + 0.3 * a, 0.5 + 0.35 * a])),
            "drop": (turn(0, b * 1.5 * much, a * 2 * much), np.zeros(3))}


def slime_moves() -> list[str]:
    lines = ["move stand", *(SLIME.pose(6, swim(tick, 72)) for tick in range(0, 72, 6)), "", "move hop once"]
    for tick in range(0, 26, 2):
        way = tick / 24
        up = 1.9 * math.sin(math.pi * min(1.0, way)) ** 0.8
        pitch = -14 * math.cos(math.pi * way) * math.sin(math.pi * way) ** 0.5
        pose = swim(tick, 72)
        body = turn(0, pitch)
        pose["drop"] = (body, np.array([0, up, 0]))
        # What is inside stays below when it jumps, and falls against the bottom when it lands.
        late = 1.9 * math.sin(math.pi * max(0.0, min(1.0, way - 0.12)))
        pose["core"] = (body, np.array([0, 1.2 + late, 0]))
        pose["bone"] = (turn(40, 160 * way, 0), np.array([0.7, 2.0 + late * 1.15, 0.4]))
        lines.append(SLIME.pose(2, pose))
    for name, lasts, way in (("held", 16, None), ("fly", 20, 360)):
        lines += ["", f"move {name}"]
        for tick in range(0, lasts, 2):
            pose = swim(tick, lasts, 4.0)
            if way:
                around = turn(0, -way * tick / lasts, 0)
                middle = np.array([0, 2.4, 0])
                pose = {part: (around @ made, middle + around @ (place - middle)) for part, (made, place) in pose.items()}
            lines.append(SLIME.pose(2, pose))
    flat = [(0, 60.0), (4, 24.0), (8, -14.0), (12, 8.0), (16, 0.0)]
    lines += ["", "move down once"] + [SLIME.pose(4, {**swim(tick, 40, 2.0), "drop": (turn(0, 0, roll * 0.4), np.array([0, abs(roll) * 0.026, 0]))}) for tick, roll in flat]
    return lines


# ---- The Warden ----

HIP, THIGH, SHIN = 3.35, 1.75, 1.70
WARDEN = Skeleton([Joint("body", (0, 6.9, 0), None, "body"), Joint("top", (0, 3.5, 0.1), "body", "top"), Joint("pipe", (2.1, 3.3, -1.5), "body", "pipe"),
                   *(joint for side, sign in (("l", -1), ("r", 1)) for joint in (
                       Joint(f"arm_{side}", (sign * 3.75, 1.9, 0), "body", f"arm_{side}"), Joint(f"fore_{side}", (0, -2.6, 0), f"arm_{side}", f"fore_{side}"),
                       Joint(f"thigh_{side}", (sign * 1.75, -3.2, 0), "body", "thigh"), Joint(f"shin_{side}", (0, -THIGH, 0), f"thigh_{side}", "shin"),
                       Joint(f"foot_{side}", (0, -SHIN, 0), f"shin_{side}", "foot")))], 0.8)


def warden_body() -> Mesh:
    body = Mesh(60)
    body.loft([(3.4, 2.5, 1.7, 0, 0, STEEL, 1.0), (3.2, 3.15, 2.3, 0, 0, STEEL, 1.1, 5), (2.8, 3.2, 2.35, 0, 0, TILE, 0.8, 5), (2.6, 3.0, 2.15, 0, 0, TILE, 1.1, 5), 
               (-2.2, 3.0, 2.15, 0, 0, STEEL, 0.75, 5), (-2.35, 3.25, 2.4, 0, 0, STEEL, 1.0, 5), (-2.9, 3.2, 2.35, 0, 0, SOOT, 0.7, 5), (-3.2, 2.4, 1.6, 0, 0, SOOT, 0.4)], 8, 0.5)
    # No wall behind the door: faces that lie one behind the other are drawn in the wrong order now and then.
    body.faces = [one for one in body.faces if not all(z > 1.9 and abs(x) < 1.8 and -2.3 < y < 2.7 for x, y, z in one.corners)]
    # Its door, behind which it burns, with a handle and hinges.
    door = Mesh()
    door.box((-1.9, -2.25, 1.9), (1.9, 2.65, 2.62), SOOT, 1.2, 1.8, under=True)
    door.faces = [one for one in door.faces if any(corner[2] < 2.5 for corner in one.corners)]
    for left, right, u in ((-1.9, 0.0, 32), (0.0, 1.9, 0)):
        for top, foot, v in ((2.65, 0.2, 0), (0.2, -2.25, 24)):
            door.face([(right, top, 2.62), (left, top, 2.62), (left, foot, 2.62), (right, foot, 2.62)], WHITE, 1.0, "face_stove", [(u, v), (u + 31, v), (u + 31, v + 23), (u, v + 23)])
    body.add(door)
    for y in (1.3, -1.1):
        hinge = Mesh()
        hinge.box((-2.5, y - 0.25, 2.2), (-1.6, y + 0.25, 2.85), BRASS, 0.8, 1.1, under=True)
        body.add(hinge)
    handle = Mesh()
    handle.box((2.05, -0.6, 2.2), (2.35, 0.7, 3.0), BRASS, 0.8, 1.2, under=True)
    body.add(handle)
    for sign in (-1, 1):
        shoulder = Mesh(60)
        shoulder.loft([(2.7, 0.3, 0.5, sign * 3.3, 0, BRASS, 1.1), (2.3, 0.75, 1.0, sign * 3.3, 0, BRASS, 1.0), (1.5, 0.75, 1.0, sign * 3.3, 0, BRASS, 0.8), (1.2, 0.3, 0.5, sign * 3.2, 0, BRASS, 0.5)], 6)
        body.add(shoulder)
    return body


def warden_meshes() -> None:
    warden_body().scaled(WARDEN.size).save("warden/body")
    top = Mesh(60)
    slit = lambda ahead, side: GLOW if ahead > 0.7 else STEEL
    top.loft([(2.5, 0.3, 0.3, 0, 0, BRASS, 1.1), (2.3, 0.55, 0.55, 0, 0, STEEL, 1.1), (2.0, 1.4, 1.3, 0, 0, STEEL, 1.05), (1.35, 1.75, 1.6, 0, 0, STEEL, 0.8), (1.22, 1.55, 1.42, 0, 0, slit, 1.3), (0.88, 1.6, 1.46, 0, 0, STEEL, 0.8),
              (0.75, 1.85, 1.7, 0, 0, STEEL, 1.0), (0.05, 2.0, 1.75, 0, 0, STEEL, 0.6)], 8, 0.5, (True, False))
    top.scaled(WARDEN.size).save("warden/top")
    pipe = Mesh(50)
    pipe.loft([(4.1, 0.5, 0.5, 0, 0, SOOT, 0.5), (4.15, 0.85, 0.85, 0, 0, STOVE, 1.4), (3.7, 0.9, 0.9, 0, 0, STOVE, 1.1), (3.5, 0.6, 0.6, 0, 0, STOVE, 1.0), (1.9, 0.6, 0.6, 0, 0, BRASS, 1.0), (1.6, 0.62, 0.62, 0, 0, STOVE, 1.0), (0, 0.65, 0.65, 0, 0, STOVE, 0.7)], 7)
    pipe.scaled(WARDEN.size).save("warden/pipe")
    arm = Mesh(55)
    arm.loft([(0.7, 0.4, 0.4, 0, 0, STEEL, 1.1), (0.3, 0.95, 0.95, 0.1, 0, STEEL, 1.05), (-0.6, 0.95, 0.95, 0.1, 0, STOVE, 0.9), (-0.8, 0.55, 0.55, 0, 0, STOVE, 1.2), (-2.4, 0.5, 0.5, 0, 0, STOVE, 1.0), (-2.9, 0.3, 0.3, 0, 0, STOVE, 0.6)], 7)
    fore = Mesh(55)
    fore.loft([(0.45, 0.35, 0.35, 0, 0, BRASS, 1.0), (0.15, 0.7, 0.7, 0, 0, BRASS, 1.0), (-0.4, 0.74, 0.78, 0, 0, STEEL, 1.05), (-2.0, 1.05, 1.1, 0, 0, STEEL, 0.95), (-2.3, 0.8, 0.85, 0, 0, SOOT, 0.7)], 6)
    # Three fingers that close like tongs.
    for x, z, lean in ((0.55, 0.45, 0.3), (-0.55, 0.45, -0.3), (0.0, -0.6, 0.0)):
        finger = Mesh(40)
        finger.loft([(-2.1, 0.26, 0.26, x, z, STOVE, 1.3), (-2.9, 0.28, 0.28, x * 1.5, z * 1.6, STOVE, 1.1), (-3.6, 0.10, 0.12, x * 1.0, z * 1.1, STEEL, 1.1)], 4, 0.5)
        fore.add(finger)
    for name, mesh in (("arm", arm), ("fore", fore)):
        mesh.scaled(WARDEN.size).save(f"warden/{name}_r")
        mesh.mirrored().scaled(WARDEN.size).save(f"warden/{name}_l")
    thigh = Mesh(55)
    thigh.loft([(0.6, 0.5, 0.5, 0, 0, STOVE, 0.8), (0.2, 0.95, 0.95, 0, 0, STOVE, 1.1), (-1.4, 0.7, 0.75, 0, 0, STOVE, 0.9), (-2.1, 0.4, 0.45, 0, 0, STOVE, 0.6)], 7)
    thigh.scaled(WARDEN.size).save("warden/thigh")
    shin = Mesh(55)
    shin.loft([(0.6, 0.35, 0.4, 0, 0.1, BRASS, 1.1), (0.25, 0.75, 0.85, 0, 0.1, BRASS, 1.0), (-0.25, 0.75, 0.8, 0, 0.05, STEEL, 0.9), (-1.5, 1.0, 1.05, 0, 0, STEEL, 0.9), (-1.75, 0.7, 0.8, 0, 0, SOOT, 0.6)], 7)
    shin.scaled(WARDEN.size).save("warden/shin")
    foot = Mesh(30)
    foot.loft([(0.35, 0.6, 0.7, 0, 0, STOVE, 1.0), (0.05, 1.15, 1.35, 0, 0.35, STOVE, 1.25, 4), (-0.4, 1.3, 1.65, 0, 0.45, SOOT, 0.8, 4), (-0.65, 1.25, 1.6, 0, 0.45, SOOT, 0.5, 4)], 8, 0.5)
    foot.scaled(WARDEN.size).save("warden/foot")


def warden_pose(sink: float, sway: float, pitch: float, yaw: float, feet: dict, hands: dict, roll: float = 0.0) -> dict:
    body, at = turn(yaw, pitch, roll), np.array([sway, 6.9 - sink, 0])
    world = {"body": (body, at), "top": (body @ turn(-yaw * 0.8, pitch * 0.4, -roll * 0.5), at + body @ WARDEN.at("top"))}
    for side, sign in (("l", -1), ("r", 1)):
        root = at + body @ WARDEN.at(f"thigh_{side}")
        x, y, z, tip = feet[side]
        ankle = np.array([sign * (1.95 + x), 0.65 + y, z])
        thigh, shin = reach(root, ankle, THIGH, SHIN, unit(np.array([sign * 0.3, 0, 1.0])), AHEAD)
        knee = root + thigh @ np.array([0, -THIGH, 0])
        world[f"thigh_{side}"], world[f"shin_{side}"] = (thigh, root), (shin, knee)
        world[f"foot_{side}"] = (turn(sign * 6, tip), knee + shin @ np.array([0, -SHIN, 0]))
        root = at + body @ WARDEN.at(f"arm_{side}")
        x, y, z = hands[side]
        to = root + body @ np.array([sign * x, y, z])
        upper, lower = reach(root, to, 2.6, 2.3, body @ unit(np.array([sign * 0.8, 0.1, -1.0])), body @ AHEAD)
        world[f"arm_{side}"], world[f"fore_{side}"] = (upper, root), (lower, root + upper @ np.array([0, -2.6, 0]))
    return world


def warden_moves() -> list[str]:
    """It walks in 48 ticks, so one hears a foot in each 24, as `src/warden.rv` has it."""
    lines, lasts, stands = ["move walk"], 48, 0.64
    long = 0.13 / WARDEN.size * lasts * stands

    def foot(phase: float) -> tuple:
        phase %= 1.0
        if phase < stands:
            return 0, 0, (0.5 - phase / stands) * long, 0
        done = (phase - stands) / (1 - stands)
        smooth = done * done * (3 - 2 * done)
        # It lifts its foot high and lets it drop.
        return 0, 1.25 * math.sin(math.pi * done**0.8), (smooth - 0.5) * long, 22 * math.sin(math.pi * done) * (1 - done) - 8 * done
    for tick in range(0, lasts, 4):
        phase = tick / lasts
        a, b = math.sin(2 * math.pi * phase), math.cos(2 * math.pi * phase)
        # The floor gives it a knock with each foot, half a round apart.
        knock = max(0.0, 1 - (phase % 0.5) * 9)
        hands = {side: (1.0, -4.0, 0.9 - sign * b * 1.6) for side, sign in (("l", -1), ("r", 1))}
        lines.append(WARDEN.pose(4, warden_pose(0.35 + 0.35 * knock, a * -0.45, 3 + 3 * knock, b * -7, {"l": foot(phase), "r": foot(phase + 0.5)}, hands, a * -4)))
    lines += ["", "move stand"]
    for tick in range(0, 80, 8):
        a = math.sin(2 * math.pi * tick / 80)
        lines.append(WARDEN.pose(8, warden_pose(0.4 + 0.1 * a, 0, 2, 6 * a, {"l": (0, 0, 0.2, 0), "r": (0, 0, -0.2, 0)}, {side: (1.0, -4.0 + 0.1 * a, 0.9) for side in "lr"})))
    lines += ["", "move take once"]
    for tick in range(0, 52, 3):
        out = min(1.0, tick / 9)
        shut = max(0.0, min(1.0, (tick - 9) / 6))
        up = max(0.0, min(1.0, (tick - 18) / 20))
        hand = (1.4 * (1 - shut) * out - 2.6 * shut + 0.8 * (1 - out), -4.0 + 1.2 * out + 2.2 * up, 0.9 + 3.0 * out)
        lines.append(WARDEN.pose(3, warden_pose(0.35 + 0.6 * out * (1 - up), 0, 4 + 14 * out * (1 - up), 0, {"l": (0, 0, 0.7, 0), "r": (0, 0, -0.7, 0)}, {"l": hand, "r": hand})))
    return lines


def build(write) -> None:
    slime_meshes("slime")
    with far_away(0.35):
        slime_meshes("slime_far")
    warden_meshes()
    write("slime", [*SLIME.head("slime"), "", *slime_moves()])
    write("slime_far", [*SLIME.head("slime_far"), "", "moves models/slime.figure"])
    write("warden", [*WARDEN.head("warden"), "", *warden_moves()])
