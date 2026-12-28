"""The hero of Hard Landing and the soldiers of the army: grown people with small heads, who
hold large guns. The hero is two pictures, a body that aims and legs that run."""

import math

from shapes import ball, beam, bent, block, group, limb, rod, swung

THIGH, SHIN, TORSO, UPPER, FORE = 10.5, 10.5, 12.5, 7.0, 7.5
# How high the waist is over the soles of somebody who stands straight.
WAIST = 23.0

# ---- Legs ----

# For each picture of the legs: how far the waist is lowered, and the angles of the thigh and
# the shin, the leg near to us first.


def _stride(step, count=8):
    turn = step / count * math.tau

    def leg(phase):
        thigh = 12 + 44 * math.sin(phase)
        return thigh, thigh - 12 - 74 * max(0.0, math.cos(phase)) ** 1.3

    return 1.6 - 1.4 * math.cos(2 * turn + 0.5), leg(turn), leg(turn + math.pi)


RUN = [_stride(step) for step in range(8)]
STAND = (0.6, (14, -4), (-12, -20))
CROUCH = (10.5, (88, -14), (38, -72))
PRONE = (0, (-84, -92), (-76, -84))
LEAP = (0, (64, -30), (10, -52))
FALL = (0, (34, 4), (-14, -46))
LEGS = [*RUN, STAND, PRONE, LEAP, FALL]
# How much farther to the right the picture has the legs of who lies: they do not hang from the waist.
LYING = 12.5


def legs(pose, trousers="cloth", plate="armour", boot="boot"):
    """Two legs that hang from the waist, which is at the origin."""
    _, *both = pose
    ball(trousers, (4.2, 4.6, 3.4), (0, 0, 0))
    block({"armour": "gear", "flesh": "iron"}.get(plate, "dark"), (8.6, 9.6, 2.2), (0, 0, 2.0), bevel=0.8)
    for side, (thigh, shin) in zip((-1, 1), both):
        hip = (0, side * 2.6, -0.5)
        knee = swung(hip, THIGH, thigh)
        ankle = swung(knee, SHIN - 1.5, shin)
        limb(trousers, hip, knee, 3.3, 2.5)
        limb(boot, swung(knee, 3.0, shin), ankle, 2.5, 2.2)
        ball(plate, (2.6, 2.6, 2.9), (knee[0] + 0.7, knee[1] - 0.4, knee[2]))
        with group(about=ankle, turn=(0, -shin * 0.7, 0)):
            block(boot, (8.4, 4.4, 3.2), (ankle[0] + 1.7, ankle[1], ankle[2] - 0.8), bevel=1.2)


# ---- Guns: they lie along x with the grip at the origin. ----

def rifle():
    block("gun", (17, 3.0, 4.2), (4, 0, 0.6), bevel=0.8)
    rod("gear", (12, 0, 1.2), (21, 0, 1.2), 1.5, sides=12)
    block("gear", (3.4, 3.2, 3.4), (20.5, 0, 1.2), bevel=0.5)
    block("boot", (2.8, 2.4, 6), (6, 0, -3.6), (0, -12, 0), 0.5)
    block("cool", (6, 3.4, 1.2), (4, 0, 1.6), bevel=0.2)
    block("gun", (6, 2.0, 1.6), (4, 0, 3.6), bevel=0.4)


def scatter():
    block("gun", (13, 4.8, 5.4), (3, 0, 0.6), bevel=1.0)
    for z, y in ((3.0, 0), (-0.6, -1.7), (-0.6, 1.7)):
        rod("gear", (8, y, z), (20, y, z), 1.9, sides=14)
        rod("brass", (18, y, z), (20.6, y, z), 2.2, sides=14)
    ball("hot", (2.0, 3.0, 2.0), (3, 0, 1))


def torch():
    rod("gun", (-4, 0, 0.5), (9, 0, 0.5), 2.6)
    rod("scarf", (-3, 0, 4.4), (8, 0, 4.4), 2.2)
    rod("gear", (9, 0, 0.5), (18, 0, 0.5), 1.4)
    rod("brass", (17, 0, 0.5), (21.6, 0, 0.5), 1.8, 3.2)
    ball("ember", (1.4, 1.8, 1.4), (21.6, 0, 0.5))
    block("boot", (3, 2.4, 5), (5, 0, -3.2), bevel=0.5)


def launcher():
    rod("armour", (-6, 0, 1.6), (15, 0, 1.6), 3.6)
    rod("gear", (13, 0, 1.6), (20, 0, 1.6), 4.3, 4.0)
    ball("scarf", (2.6, 2.6, 2.6), (20, 0, 1.6))
    block("gun", (8, 2.6, 2.4), (3, 0, 6), bevel=0.5)
    block("cool", (1.4, 2.8, 2.0), (7, 0, 6), bevel=0.2)
    block("boot", (3, 2.4, 5), (4, 0, -3.6), bevel=0.5)


GUNS = [rifle, scatter, torch, launcher]
# Where the hand in front holds each gun.
FOREGRIP = [11, 9, 12, 10]
# How far up each picture of the body aims.
AIMS = [0, 45, 90, -45, -90]


def _head(at, lean, soldier):
    x, y, z = at
    if soldier:
        ball("face", (3.0, 2.9, 3.5), (x + 0.3, y, z))
        with group(about=at, turn=(0, lean, 0)):
            ball("red", (4.3, 4.2, 3.9), (x - 0.4, y, z + 1.5))
            block("red", (9.4, 7.6, 1.2), (x + 0.2, y, z + 0.4), bevel=0.5)
            block("dark", (3.4, 5.6, 2.6), (x + 2.2, y, z - 1.8), bevel=0.8)
            block("lens", (1.8, 5.4, 1.5), (x + 3.2, y, z - 0.4), bevel=0.4)
        return
    with group(about=at, turn=(0, lean, 0)):
        ball("skin", (3.1, 3.0, 3.7), at)
        ball("skin", (1.3, 1.5, 1.2), (x + 2.6, y, z - 1.6))
        ball("hair", (3.7, 3.6, 3.4), (x - 0.9, y, z + 1.5))
        ball("hair", (2.4, 2.6, 2.6), (x + 0.6, y, z + 3.2))
        ball("hair", (2.0, 2.6, 3.0), (x - 2.8, y, z - 0.6))
        block("scarf", (7.4, 6.9, 1.5), (x - 0.1, y, z + 1.1), (0, -6, 0), 0.6)
        ball("hair", (0.9, 0.8, 0.7), (x + 2.6, y - 1.5, z - 0.1))


def _chest(chest, lean, soldier):
    """What is between the waist, at the origin, and the shoulders."""
    cloth, plate, gear = ("olive", "red", "dark") if soldier else ("cloth", "armour", "gear")
    middle = (chest[0] * 0.62, 0, chest[2] * 0.62)
    limb(cloth, (0, 0, 0), middle, 4.2, 4.6)
    block(plate, (8.2, 11.4, 8.6), middle, (0, lean, 0), 2.2, top=(1.08, 1.12))
    with group(about=middle, turn=(0, lean, 0)):
        x, _, z = middle
        block(gear, (4.4, 8.4, 9.6), (x - 5.4, 0, z + 0.4), bevel=1.2)
        block(gear, (1.4, 9.6, 1.6), (x + 4.2, 0, z - 3.0), bevel=0.4)
        if soldier:
            block("dark", (2.0, 3.2, 3.0), (x + 4.6, -2.8, z - 2.4), bevel=0.5)
        else:
            block("cool", (1.0, 3.4, 1.2), (x + 4.4, -1.6, z + 1.6), bevel=0.2)
            ball("ember", (1.2, 1.2, 1.2), (x - 6.6, -3.0, z + 3.4))


def body(aim, gun, kick, lean=6, soldier=False, neck=0, reach=6.5):
    """Everything above the waist, with both hands at a gun that points `aim` degrees up.
    `kick` is how far a shot has thrown the gun back, `neck` how far the head is bent back, and
    `reach` how far before the chest the gun is."""
    lean = lean - aim * 0.10
    chest = swung((0, 0, 0), TORSO, 180 - lean)
    _chest(chest, lean, soldier)
    # Who aims up looks up.
    head = swung(chest, 5.6, 180 - lean + neck)
    limb("face" if soldier else "skin", chest, head, 1.9)
    _head((head[0] + 0.6, 0, head[2]), -aim * 0.45, soldier)
    if not soldier:
        ball("scarf", (4.0, 4.6, 1.9), (chest[0], 0, chest[2] + 1.6))
    way = math.radians(aim)
    out = reach - kick - (2.5 if abs(aim) == 90 else 0)
    grip = (chest[0] + out * math.cos(way) + 1.0, -4.2, chest[2] - 3.2 + out * math.sin(way))
    front = tuple(grip[i] + FOREGRIP[gun] * w for i, w in enumerate((math.cos(way), 0.18, math.sin(way))))
    sleeve = "olive" if soldier else "skin"
    for side, hand in ((-1, grip), (1, front)):
        shoulder = (chest[0] - 0.3, side * 6.2, chest[2] - 1.2)
        elbow = bent(shoulder, hand, UPPER, FORE, -1)
        ball("red" if soldier else "armour", (3.6, 3.0, 3.6), shoulder)
        limb(sleeve, shoulder, elbow, 2.5, 2.0)
        limb(sleeve, elbow, hand, 2.1, 1.7)
        ball("dark" if soldier else "gear", 2.1, hand)
    with group(shift=grip, turn=(0, -aim, 0)):
        if soldier:
            carbine()
        else:
            GUNS[gun]()


def carbine():
    block("steel", (15, 2.6, 3.6), (3, 0, 0.6), bevel=0.6)
    rod("dark", (10, 0, 1.2), (18, 0, 1.2), 1.2, sides=12)
    block("dark", (2.4, 2.2, 5), (6, 0, -3), bevel=0.5)


def aiming(aim, number):
    """One of the pictures of the hero's body: two for each gun, at rest and with its kick. After
    all ways to aim comes who lies on the ground."""
    gun, kick = number // 2, number % 2 * 2.6
    if aim < len(AIMS):
        body(AIMS[aim], gun, kick)
    else:
        body(0, gun, kick, 68, neck=50, reach=1.5)


def hero_legs(number):
    pose = LEGS[number]
    with group(shift=(LYING if pose is PRONE else 0, 0, 0)):
        legs(pose)


# ---- The hero as one picture ----

def rolled(turn):
    """Rolled up in a leap, `turn` eighths around."""
    with group(shift=(-1, 0, 15), about=(2, 0, 4), turn=(0, turn * 45, 0), size=0.82):
        with group(shift=(-1, 0, -3)):
            legs((0, (118, -12), (104, -26)))
        with group(shift=(-1, 0, -3), turn=(0, 44, 0)):
            body(-70, 0, 3, 30)


def slide():
    with group(shift=(-1, 0, 5), turn=(0, -58, 0)):
        legs((0, (52, 40), (74, -30)))
        body(52, 0, 0, 0)


def hurt(step):
    """Thrown back by a blow, then lying on the ground."""
    if step == 0:
        with group(shift=(-1, 0, 14), turn=(0, -52, 0)):
            legs((0, (52, 10), (10, -30)))
            body(40, 0, 4, -10)
    else:
        with group(shift=(2, 0, 6), turn=(0, -86, 0)):
            legs((0, (12, 2), (-4, -20)))
            body(-60, 0, 4, 4)


def chute(_):
    """The canopy and its lines; whoever hangs there is drawn below."""
    ball("cloth", (22, 20, 11), (0, 0, 46))
    ball("armour", (16, 16, 10.8), (0, -5, 46.4))
    ball("cloth", (6, 10, 11), (0, -11, 47))
    for x in (-20, -9, 9, 20):
        rod("gear", (x, -5, 42), (x * 0.1, 0, 20), 0.5, sides=6)


def whole(number):
    """The hero as one picture, in the order of `Whole` in `hero.rv`."""
    if number < 2:
        rolled(number)
    elif number == 2:
        slide()
    else:
        hurt(number - 3)


# ---- Soldiers ----

def soldier_run(step):
    pose = _stride(step, 6)
    with group(shift=(0, 0, WAIST - pose[0])):
        legs(pose, "olive", "red", "dark")
        body(0, 0, 1, 14, True)


def soldier_aim(number):
    aim = (0, 40, -40)[number]
    with group(shift=(0, 0, WAIST - STAND[0])):
        legs(STAND, "olive", "red", "dark")
        body(aim, 0, 0, 4, True)


def soldier_kneel():
    with group(shift=(0, 0, WAIST - CROUCH[0])):
        legs(CROUCH, "olive", "red", "dark")
        body(0, 0, 0, 6, True)


def soldier_throw(step):
    """Swings a grenade behind the head, then throws it."""
    with group(shift=(0, 0, WAIST - STAND[0])):
        legs(STAND, "olive", "red", "dark")
        lean = -14 if step == 0 else 22
        chest = swung((0, 0, 0), TORSO, 180 - lean)
        _chest(chest, lean, True)
        head = swung(chest, 5.6, 180 - lean)
        limb("face", chest, head, 1.9)
        _head((head[0] + 0.6, 0, head[2]), 0, True)
        for side, angle in ((-1, 215 if step == 0 else 80), (1, 60 if step == 0 else -20)):
            shoulder = (chest[0] - 0.3, side * 6.2, chest[2] - 1.2)
            elbow = swung(shoulder, UPPER, angle)
            hand = swung(elbow, FORE, angle + 30)
            ball("red", (3.6, 3.0, 3.6), shoulder)
            limb("olive", shoulder, elbow, 2.5, 2.0)
            limb("olive", elbow, hand, 2.1, 1.7)
            ball("dark", 2.1, hand)
            if side < 0 and step == 0:
                ball("lens", 2.6, (hand[0], hand[1], hand[2] + 3))


def soldier_fall(step):
    if step == 0:
        with group(shift=(-2, 0, 20), turn=(0, -36, 0)):
            legs((0, (58, 20), (10, -30)), "olive", "red", "dark")
            body(60, 0, 4, -14, True)
    else:
        with group(shift=(-2, 0, 11), turn=(0, -70, 0)):
            legs((0, (40, 10), (4, -20)), "olive", "red", "dark")
            body(30, 0, 4, -4, True)


def soldier_fly():
    """With a rocket on the back."""
    with group(shift=(0, 0, 26), turn=(0, 16, 0)):
        legs((0, (6, -40), (-10, -60)), "olive", "red", "dark")
        body(-24, 0, 0, 10, True)
        for side in (-2.4, 2.4):
            rod("steel", (-9, side, 2), (-9, side, 12), 2.2)
            rod("dark", (-9, side, 2), (-9, side, -1), 1.6, 2.6)


def soldier(number):
    """All pictures of a soldier, in the order of `Pose` in `soldiers.rv`."""
    if number < 6:
        soldier_run(number)
    elif number < 9:
        soldier_aim(number - 6)
    elif number == 9:
        soldier_kneel()
    elif number < 12:
        soldier_throw(number - 10)
    elif number < 14:
        soldier_fall(number - 12)
    else:
        soldier_fly()
