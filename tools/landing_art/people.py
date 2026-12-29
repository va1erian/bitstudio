"""The hero of Hard Landing and the soldiers of the army: grown people with small heads, who
hold large guns. The hero is two pictures, a body that aims and legs that run."""

import contextlib
import dataclasses
import math

from shapes import ball, bent, block, group, limb, rod, swung

THIGH, SHIN, TORSO, UPPER, FORE = 10.5, 10.5, 12.5, 7.0, 7.5
# How high the waist is over the soles of somebody who stands straight.
WAIST = 23.0


@dataclasses.dataclass(frozen=True)
class Build:
    """How somebody is built, next to a grown person."""
    head: float = 1.0
    # How thick arms and legs are, and guns.
    limb: float = 1.0
    gun: float = 1.0
    torso: float = 1.0
    # Whether a headband has tails, and how far apart the feet of who stands are.
    tails: bool = False
    stand: tuple = (0.6, (14, -4), (-12, -20))


GROWN = Build()
# The sprites, on which `tools/pixel_forge` paints: a large head and strong limbs are seen at that size.
# The head gets what the chest loses, so that everybody stays as tall as they were.
BOLD = Build(1.42, 1.28, 1.45, 0.80, True, (0.6, (25, 2), (-20, -20)))
_build = GROWN


@contextlib.contextmanager
def bold():
    global _build
    before, _build = _build, BOLD
    try:
        yield
    finally:
        _build = before


# ---- Legs ----

# For each picture of the legs: how far the waist is lowered, and the angles of the thigh and the shin, the
# leg near to us first. A third angle is how far the toes point down, where the foot does not just hang.


def _run(lowered, steps):
    """A run of twice as many pictures as `lowered` says how deep the waist is in: the far leg does what the near
    one did half a run ago."""
    half = len(lowered)
    return [(lowered[i % half], steps[i], steps[(i + half) % len(steps)]) for i in range(len(steps))]


# The heel strikes far ahead, the weight sinks onto a bent knee, the leg pushes off behind, and for a moment both
# feet are in the air. Then the heel is kicked up high, and the knee driven forward. These are larger than in a
# real run, as less than that is not seen in so few pixels.
RUN = _run((2.2, 4.4, 1.4, 0.0), [
    (40, 16, -14), (46, -28, 0), (10, -24, 0), (-26, -42, 40),
    (-38, -92), (-14, -122), (44, -96), (76, -14)])
# The soldiers run heavier, and with fewer pictures.
CHARGE = _run((3.6, 2.6, 0.4), [
    (46, -8, 0), (12, -30, 0), (-28, -48, 38),
    (-28, -104), (22, -110), (70, -18)])
# How far each picture of a soldier's run leans forward and lets the gun swing, in degrees.
SWAYS = ((20, -7), (17, 0), (12, 7)) * 2
STAND = GROWN.stand
CROUCH = (10.5, (88, -14), (38, -72))
PRONE = (0, (-84, -92), (-76, -84))
LEAP = (0, (92, -26), (-18, -84))
FALL = (0, (56, -4), (-26, -72))
LEGS = [*RUN, STAND, PRONE, LEAP, FALL]
# How much farther to the right the picture has the legs of who lies: they do not hang from the waist.
LYING = 12.5


def legs(pose, trousers="cloth", plate="armour", boot="boot"):
    """Two legs that hang from the waist, which is at the origin."""
    _, *both = _build.stand if pose is STAND else pose
    thick = _build.limb
    ball(trousers, (4.2, 4.6, 3.4), (0, 0, 0))
    block({"armour": "gear", "flesh": "iron"}.get(plate, "dark"), (8.6, 9.6, 2.2), (0, 0, 2.0), bevel=0.8)
    for side, (thigh, shin, *foot) in zip((-1, 1), both):
        hip = (0, side * 2.6, -0.5)
        knee = swung(hip, THIGH, thigh)
        ankle = swung(knee, SHIN - 1.5, shin)
        limb(trousers, hip, knee, 3.3 * thick, 2.5 * thick)
        limb(boot, swung(knee, 3.0, shin), ankle, 2.5 * thick, 2.2 * thick)
        ball(plate, (2.6 * thick, 2.6, 2.9 * thick), (knee[0] + 0.7, knee[1] - 0.4, knee[2]))
        with group(about=ankle, turn=(0, foot[0] if foot else -shin * 0.7, 0)):
            block(boot, (8.4 * thick ** 0.5, 4.4, 3.2 * thick), (ankle[0] + 1.7, ankle[1], ankle[2] - 0.8), bevel=1.2)


# ---- Guns: they lie along x with the grip at the origin. ----

def rifle():
    thick = _build.gun
    block("gun", (17, 3.0, 4.2 * thick), (4, 0, 0.6), bevel=0.8)
    rod("gear", (12, 0, 1.2), (21, 0, 1.2), 1.5 * thick, sides=12)
    block("gear", (3.4, 3.2, 3.4 * thick), (20.5, 0, 1.2), bevel=0.5)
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
    # It grows up and forward from the neck.
    with group(about=(at[0] - 1.5, at[1], at[2] - 3.5), size=_build.head):
        _face(at, lean, soldier)


def _face(at, lean, soldier):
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
        for drop in (0.4, -2.0) if _build.tails else ():
            limb("scarf", (x - 3.2, y - 1, z + 1.0), (x - 8.4, y - 1, z + 1.0 + drop), 0.8, 0.8)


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
    # The gun stays where it is, however long the chest is.
    held = swung((0, 0, 0), TORSO, 180 - lean)
    chest = swung((0, 0, 0), TORSO * _build.torso, 180 - lean)
    _chest(chest, lean, soldier)
    # Who aims up looks up.
    head = swung(chest, 5.6, 180 - lean + neck)
    limb("face" if soldier else "skin", chest, head, 1.9)
    _head((head[0] + 0.6, 0, head[2]), -aim * 0.45, soldier)
    if not soldier:
        ball("scarf", (4.0, 4.6, 1.9), (chest[0], 0, chest[2] + 1.6))
    way = math.radians(aim)
    out = reach - kick - (2.5 if abs(aim) == 90 else 0)
    grip = (held[0] + out * math.cos(way) + 1.0, -4.2, held[2] - 3.2 + out * math.sin(way))
    front = tuple(grip[i] + FOREGRIP[gun] * w for i, w in enumerate((math.cos(way), 0.18, math.sin(way))))
    sleeve, thick = "olive" if soldier else "skin", _build.limb
    for side, hand in ((-1, grip), (1, front)):
        shoulder = (chest[0] - 0.3, side * 6.2, chest[2] - 1.2)
        elbow = bent(shoulder, hand, UPPER, FORE, -1)
        ball("red" if soldier else "armour", (3.6 * thick, 3.0, 3.6 * thick), shoulder)
        limb(sleeve, shoulder, elbow, 2.5 * thick, 2.0 * thick)
        limb(sleeve, elbow, hand, 2.1 * thick, 1.7 * thick)
        ball("dark" if soldier else "gear", 2.1, hand)
    with group(shift=grip, turn=(0, -aim, 0)):
        if soldier:
            carbine()
        else:
            GUNS[gun]()


def carbine():
    thick = _build.gun
    block("steel", (15, 2.6, 3.6 * thick), (3, 0, 0.6), bevel=0.6)
    rod("dark", (10, 0, 1.2), (18, 0, 1.2), 1.2 * thick, sides=12)
    block("dark", (2.4, 2.2, 5), (6, 0, -3), bevel=0.5)


@bold()
def aiming(aim, number):
    """One of the pictures of the hero's body: two for each gun, at rest and with its kick. After
    all ways to aim comes who lies on the ground."""
    gun, kick = number // 2, number % 2 * 2.6
    if aim < len(AIMS):
        body(AIMS[aim], gun, kick)
    else:
        body(0, gun, kick, 68, neck=50, reach=1.5)


@bold()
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


@bold()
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
    pose, (lean, swing) = CHARGE[step], SWAYS[step]
    with group(shift=(0, 0, WAIST - pose[0])):
        legs(pose, "olive", "red", "dark")
        body(swing, 0, 1, lean, True)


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
        chest = swung((0, 0, 0), TORSO * _build.torso, 180 - lean)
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
    """The knees are drawn up, so that all of them, with the head, is in the picture."""
    if step == 0:
        with group(shift=(1, 0, 20), turn=(0, -30, 0)):
            legs((0, (76, -6), (34, -34)), "olive", "red", "dark")
            body(50, 0, 4, -10, True)
    else:
        with group(shift=(1.5, 0, 6), turn=(0, -64, 0)):
            legs((0, (70, -24), (44, 0)), "olive", "red", "dark")
            body(20, 0, 4, -4, True)


def soldier_fly():
    """With a rocket on the back."""
    with group(shift=(0, 0, 26), turn=(0, 16, 0)):
        legs((0, (6, -40), (-10, -60)), "olive", "red", "dark")
        body(-24, 0, 0, 10, True)
        for side in (-2.4, 2.4):
            rod("steel", (-9, side, 2), (-9, side, 12), 2.2)
            rod("dark", (-9, side, 2), (-9, side, -1), 1.6, 2.6)


@bold()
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
