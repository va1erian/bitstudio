"""The models of `examples/tether`: the robot and what it meets, and the pieces the level
and the city are made of. Lengths are in pixels; x goes right, y away and z up."""

import math
import random

from solids import box, cone, lump, material


def glow(name: str, color: tuple, strength: float = 2.0):
    """A material that shines by itself."""
    made = material(name, color, 0.5)
    surface = made.node_tree.nodes["Principled BSDF"]
    surface.inputs["Emission Color"].default_value = (*color, 1)
    surface.inputs["Emission Strength"].default_value = strength
    return made


# ---- The robot ----

THIGH, SHIN, TORSO, UPPER, FORE = 5.6, 5.8, 7.5, 5.0, 5.4


def _turned(start, length, degrees):
    """The other end of a limb; 0 hangs down, and more swings it forward."""
    angle = math.radians(degrees)
    return start[0] + length * math.sin(angle), start[1], start[2] - length * math.cos(angle)


def _limb(look, start, degrees, length, thick, thin):
    """A limb from a joint on, with round ends. Gives its other end."""
    end = _turned(start, length, degrees)
    # A cone grows upwards from where it stands.
    cone(look, thick, thin, length, start, (0, 180 - degrees, 0), 20)
    lump(look, (thick,) * 3, start)
    lump(look, (thin,) * 3, end)
    return end


def robot(hip, lean, legs, arms):
    """`hip` is its height, `lean` how far the body tilts forward. `legs` and `arms` have
    the angles of both halves of a limb, the one near the camera first."""
    blue = material("blue", (0.03, 0.30, 0.95), 0.3)
    white = material("white", (0.85, 0.87, 0.92), 0.3)
    dark = material("joint", (0.05, 0.055, 0.09), 0.5)
    orange = material("orange", (0.95, 0.25, 0.01), 0.3)
    visor = glow("visor", (0.05, 0.9, 1.0), 1.6)
    body = (0.0, 0.0, hip)
    up = 180 - lean
    chest = _turned(body, TORSO, up)
    for side, (thigh, shin) in zip((-1, 1), legs):
        knee = _limb(dark, (0, side * 2.8, hip), thigh, THIGH, 1.9, 1.6)
        foot = _limb(blue, knee, shin, SHIN, 2.1, 2.5)
        box(white, (7.2, 4.4, 2.6), (foot[0] + 1.2, foot[1], foot[2] - 0.4), (0, -shin * 0.6, 0), 0.8)
        lump(white, (1.9, 1.5, 1.9), (knee[0] + 0.7, knee[1] - 0.6, knee[2]))
    box(dark, (6, 6.5, 3.5), (0, 0, hip + 0.5), (0, lean, 0), 1.0)
    middle = _turned(body, TORSO * 0.62, up)
    box(blue, (8.4, 9.4, 7.6), middle, (0, lean, 0), 1.8, top=(1.1, 1.12))
    front = _turned(middle, 3.9, 90 - lean)
    box(white, (1.6, 6.0, 4.6), front, (0, lean, 0), 0.6)
    lump(visor, (1.0, 1.5, 1.5), _turned(middle, 4.8, 90 - lean))
    back = _turned(middle, 5.0, -90 - lean)
    box(orange, (3.6, 7, 6.4), back, (0, lean, 0), 0.9)
    head = _turned(chest, 3.9, up)
    lump(white, (4.6, 4.5, 4.3), head)
    face = _turned(head, 1.9, 90 - lean)
    box(visor, (4.4, 7.2, 2.5), face, (0, lean, 0), 1.0)
    for side in (-1, 1):
        lump(blue, (1.8, 1.1, 1.8), (head[0] - 0.6, side * 4.3, head[2]))
    cone(orange, 0.55, 0.3, 4.5, (head[0] - 2.4, 0, head[2] + 2.6), (0, -14, 0), 10)
    for side, (upper, fore) in zip((-1, 1), arms):
        shoulder = (chest[0], side * 5.6, chest[2] - 0.6)
        lump(blue, (2.7, 2.4, 2.7), shoulder)
        elbow = _limb(dark, shoulder, upper, UPPER, 1.6, 1.4)
        # The near arm is the one with the winch.
        look = orange if side < 0 else blue
        hand = _limb(look, elbow, fore, FORE, 1.9, 2.4)
        lump(white, (1.9, 1.9, 1.9), hand)


def _run(step, lean=19, near=None):
    """The legs swing against each other, and the arms against the legs, unless the near arm
    has something to hold."""
    turn = step / 8 * math.tau

    def leg(phase):
        thigh = 8 + 42 * math.sin(phase)
        return thigh, thigh - 14 - 48 * max(0.0, math.cos(phase))

    def arm(phase):
        upper = 42 * math.sin(phase)
        return upper, upper + 70

    hip = 11.6 + 0.9 * math.cos(2 * turn)
    return hip, lean, (leg(turn), leg(turn + math.pi)), (near or arm(turn + math.pi), arm(turn))


def _hang(step):
    """Hangs by the near hand, whose place `HANG_HAND` is; the pose is leaned as a whole."""
    swing = step * 7
    return 11.5, 0, ((26 + swing, -28 + swing), (4 + swing, -52 + swing)), ((172, 180), (-30, 24))


POSES = [
    (12.4, 3, ((8, -2), (-8, -12)), ((-10, 28), (12, 44))),
    (11.9, 5, ((14, -10), (-4, -18)), ((-14, 24), (14, 40))),
    *(_run(step) for step in range(8)),
    # Up, down, and throwing.
    (13.0, 8, ((62, -18), (-6, -48)), ((140, 160), (-50, -10))),
    (13.0, -4, ((34, 6), (-22, -50)), ((120, 60), (-110, -70))),
    (12.0, 8, ((22, -6), (-18, -30)), ((136, 136), (-34, 10))),
    *(_hang(step) for step in range(-2, 3)),
    # After a blow.
    (12.4, -26, ((50, 20), (16, -4)), ((60, 110), (-70, -110))),
    # Turning around while it slides, stretched in a leap, and squashed by a landing.
    (10.6, 24, ((52, 8), (-34, -58)), ((-64, -20), (48, 96))),
    (13.4, 20, ((-14, -30), (-40, -58)), ((160, 172), (-70, -50))),
    (8.4, 26, ((66, -44), (38, -62)), ((-46, -10), (62, 24))),
    # Looking up.
    (12.4, -13, ((8, -2), (-8, -12)), ((-16, 14), (6, 34))),
    # Bored: winds the cable around a finger.
    *((12.2, 4, ((8, -2), (-8, -12)), ((26, 96 + turn), (20, 82))) for turn in (0, 34, 58, 24)),
    # Hauling, with the cable over its shoulder.
    *(_run(step, 34, (128, 218)) for step in (0, 2, 4, 6)),
    # Running with the cable in its hand.
    *(_run(step, 14, (160, 176)) for step in range(8)),
]
# The poses that hang, and how far each leans, in degrees.
HANGS = {13 + i: (i - 2) * 16 for i in range(5)}


def pose(number: int):
    robot(*POSES[number])


# ---- What the robot meets ----

def drone(step: int):
    red = material("red", (0.62, 0.01, 0.03), 0.25)
    dark = material("joint", (0.05, 0.055, 0.09), 0.5)
    steel = material("steel", (0.45, 0.47, 0.55), 0.3, 0.4)
    lump(red, (7, 7, 5.6), (0, 0, 9))
    cone(dark, 7.3, 7.3, 1.6, (0, 0, 8.2), sides=32)
    lump(glow("eye", (1.0, 0.65, 0.05), 2.0), (2.6, 1.6, 2.6), (-3.4, -6, 8.6))
    cone(steel, 1, 1, 5, (0, 0, 13), sides=12)
    turn = math.radians(20 + 90 * step)
    for way in (0, 180):
        angle = turn + math.radians(way)
        box(steel, (10, 2.6, 0.9), (5 * math.cos(angle), 5 * math.sin(angle), 18), (0, 0, math.degrees(turn)), 0.2)
    for x in (-4.5, 4.5):
        box(dark, (1.6, 2, 5), (x, 0, 2.4), (0, x * -6, 0), 0.4)


def cell(step: int):
    """A crystal between two caps, which looks the same after a quarter turn."""
    core = glow("core", (0.0, 0.75, 0.55), 1.3)
    cap = material("cap", (0.9, 0.9, 0.95), 0.25)
    turn = (0, 0, 22.5 * step)
    cone(core, 4.6, 0.4, 5.4, (0, 0, 7.5), turn, 4)
    cone(core, 0.4, 4.6, 5.4, (0, 0, 2.1), turn, 4)
    cone(cap, 2.2, 1.4, 1.6, (0, 0, 12), sides=20)
    cone(cap, 1.4, 2.2, 1.6, (0, 0, 1.2), sides=20)


def beacon(lit: int):
    dark = material("joint", (0.05, 0.055, 0.09), 0.5)
    steel = material("steel", (0.45, 0.47, 0.55), 0.3, 0.4)
    box(dark, (9, 7, 3), (0, 0, 1.5), bevel=0.8)
    cone(steel, 1.5, 1.2, 12, (0, 0, 3), sides=16)
    lamp = glow("lit", (0.0, 0.9, 0.55), 1.6) if lit else glow("unlit", (0.8, 0.02, 0.02), 0.5)
    lump(lamp, (3.4, 3.4, 3.8), (0, 0, 18))
    cone(steel, 3.6, 2.8, 1.8, (0, 0, 14), sides=20)


def hook():
    steel = material("steel", (0.45, 0.47, 0.55), 0.3, 0.4)
    orange = material("orange", (0.95, 0.25, 0.01), 0.3)
    lump(orange, (3.0, 3.0, 3.0), (0, 0, 8))
    for turn in (45, 135, 225, 315):
        angle = math.radians(turn)
        x, z = math.cos(angle), math.sin(angle)
        box(steel, (4.6, 2.2, 1.8), (3.4 * x, -1, 8 + 3.4 * z), (0, -turn, 0), 0.5)


def bead():
    lump(material("brass", (0.95, 0.50, 0.08), 0.3, 0.2), (2.9, 2.9, 2.9), (0, 0, 4))


def spark(age: int):
    hot = glow("fire", ((1.0, 0.8, 0.3), (1.0, 0.5, 0.08), (0.8, 0.2, 0.02), (0.3, 0.06, 0.03))[age], 1.0)
    chance = random.Random(5)
    for i in range(3 + 2 * age):
        far = age * 1.6
        size = (3.6, 3.0, 2.2, 1.3)[age]
        lump(hot, (size,) * 3, (chance.uniform(-far, far), 0, 8 + chance.uniform(-far, far)), detail=2)


def wash(which: int):
    """A shirt, a sheet, trousers and a towel, which hang from a line at the top."""
    look = material(f"cloth{which}", ((0.80, 0.82, 0.88), (0.85, 0.72, 0.62), (0.10, 0.22, 0.55), (0.72, 0.12, 0.16))[which], 0.8)
    fold = material(f"fold{which}", ((0.55, 0.58, 0.70), (0.62, 0.46, 0.42), (0.05, 0.12, 0.34), (0.48, 0.05, 0.10))[which], 0.8)
    peg = material("peg", (0.80, 0.55, 0.20), 0.6)
    if which == 0:
        box(look, (8.4, 2, 15), (0, 0, 14), bevel=0.8)
        for way in (-1, 1):
            box(look, (4, 2, 8), (5.2 * way, 0, 17.4), (0, -24 * way, 0), 0.8)
        box(fold, (1, 0.8, 13), (0, -1.2, 13), bevel=0.2)
    elif which == 1:
        box(look, (14.4, 1.6, 18), (0, 0, 13), bevel=0.6)
        for x in (-4, 0.6, 5):
            box(fold, (1.2, 0.8, 16), (x, -1.0, 12), bevel=0.3)
    elif which == 2:
        box(look, (10, 2.4, 4.6), (0, 0, 19.4), bevel=0.8)
        for way in (-1, 1):
            box(look, (4.4, 2.2, 13), (2.9 * way, 0, 11), (0, 3 * way, 0), 0.8)
        box(fold, (8, 0.8, 1), (0, -1.5, 18), bevel=0.2)
    else:
        box(look, (8.4, 1.6, 13), (0, 0, 15.4), bevel=0.6)
        for z in (11, 13.4):
            box(fold, (8, 0.8, 1), (0, -1.0, z), bevel=0.2)
    for x in (-3, 3):
        box(peg, (1.2, 1.4, 3), (x, -1.4, 21.8), bevel=0.2)


def way_out():
    """The door of a staircase on a roof, with the light on."""
    dark = material("joint", (0.05, 0.055, 0.09), 0.5)
    brick = material("wall", (0.24, 0.20, 0.36), 0.8)
    steel = material("steel", (0.45, 0.47, 0.55), 0.3, 0.4)
    box(brick, (26, 12, 27), (0, 7, 13.5), bevel=0.8)
    box(steel, (30, 15, 2.6), (0, 6, 28), bevel=0.8)
    box(dark, (14, 1, 21), (0, 0.6, 10.5), bevel=0.4)
    box(glow("inside", (1.0, 0.72, 0.28), 1.3), (10.6, 1, 18.6), (0, 0, 9.6), bevel=0.3)
    box(dark, (10.6, 1.2, 1), (0, -0.4, 5), bevel=0)
    box(glow("sign", (0.05, 0.9, 0.5), 1.4), (9, 1.4, 2.4), (0, -0.4, 24), bevel=0.4)


def blink():
    """The lamp on the moon."""
    lump(glow("signal", (1.0, 0.95, 0.75), 2.0), (1.7, 1.7, 1.7), (0, 0, 4))


# What stands on the ground at the origin: the size of its picture, where in it that is,
# how many frames it has and how it is made.
SPRITES = {
    "robot": ((32, 32), (15, 30), len(POSES), pose),
    "drone": ((24, 24), (12, 22), 2, drone),
    "cell": ((16, 16), (8, 15), 4, cell),
    "beacon": ((16, 24), (8, 23), 2, beacon),
    "hook": ((16, 16), (8, 16), 1, lambda _: hook()),
    "bead": ((8, 8), (4, 8), 1, lambda _: bead()),
    "spark": ((16, 16), (8, 16), 4, spark),
    "wash": ((16, 24), (8, 24), 4, wash),
    "exit": ((32, 32), (16, 31), 1, lambda _: way_out()),
    "blink": ((8, 8), (4, 8), 1, lambda _: blink()),
}
