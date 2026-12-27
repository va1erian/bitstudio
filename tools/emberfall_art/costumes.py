"""Everybody in Emberfall, dressed, for Blender's Python: a body for each, and a head.

A head may look at us or away, so what is on its front is only hidden by the head.
"""

from mathutils import Vector

from rig import arms, ball, block, chest, face, frustum, head, legs, limb, pose_of, rod, skirt, skull


def belt(pose, name, buckle, high=5.4, wide=5.4):
    low = pose["sink"]
    frustum(name, wide, wide - 0.1, 1.7, (0, 0, high - low), flat=0.88)
    block(buckle, (2.6, 1.2, 2.4), (0, wide * 0.88, high + 0.8 - low))


def apron(pose, wide=6.2):
    """A white apron on the front of a dress."""
    low = pose["sink"]
    part = frustum("white", wide - 1.6, 2.4, 9.2 - low, (0, 2.0, 2.6), flat=0.9)
    part.scale.x = 0.86
    frustum("white", 4.9, 4.7, 1.2, (0, 0, 7.4 - low), flat=0.9)


# ---- Heroes ----

def knight(pose, eyes):
    legs(pose, "steel", "steel")
    chest(pose, "red")
    belt(pose, "gold", "white")
    for side in (-1, 1):
        ball("steel", (2.7, 2.7, 2.2), (side * 4.6, 0, 11.6 - pose["sink"]))
    arms(pose, "steel", "steel")
    low = pose["sink"]
    cape = frustum("red", 5.8, 3.6, 9.4 - low * 0.6, (0, -2.4, 2.4), flat=0.5)
    cape.scale.x = 1.0
    with head(pose):
        skull()
        face(eyes)
        # A helmet that leaves the face free, with a rim and a crest.
        ball("steel", (8.2, 7.8, 7.7), (0, -1.7, 19.0))
        for side in (-1, 1):
            ball("steel", (1.9, 3.6, 4.6), (side * 7.0, 1.6, 16.2))
        band = frustum("gold", 7.9, 7.6, 1.7, (0, -0.6, 20.8))
        band.rotation_euler.x = 0.12
        for step in range(6):
            back = step / 5
            ball("red", (1.5, 2.6, 2.7), (0, 3.4 - 11.4 * back, 26.6 + 1.2 * (1 - (2 * back - 0.8) ** 2) - 4.6 * back ** 2))


def ranger(pose, eyes):
    legs(pose, "leather", "leather")
    chest(pose, "green")
    skirt_low = pose["sink"]
    frustum("green", 6.0, 4.8, 3.0, (0, 0, 3.2 - skirt_low * 0.8), flat=0.86)
    belt(pose, "leather", "gold")
    arms(pose, "green", "leather")
    # A quiver on the back, over the left shoulder.
    low = pose["sink"]
    rod("leather", (-2.4, -5.0, 4.0 - low), (3.4, -6.2, 13.0 - low), 2.0, 2.3)
    for side in (2.6, 4.6):
        rod("white", (side, -6.2, 12.4 - low), (side + 1.2, -6.8, 16.0 - low), 0.9)
    with head(pose):
        skull()
        face(eyes)
        # A hood that ends in a point, over a fringe of hair.
        ball("green", (8.3, 7.7, 7.9), (0, -1.7, 18.5))
        for side in (-1, 1):
            ball("green", (2.0, 3.8, 5.6), (side * 6.9, 1.2, 15.6))
        for i, side in enumerate((-4.2, -1.4, 1.4, 4.2)):
            ball("hair", (2.0, 1.7, 1.9), (side, 6.0 - abs(side) * 0.28, 21.4 - i % 2 * 0.7))
        rod("green", (0, -5.0, 22.6), (0, -10.6, 25.4), 4.0, 0.7)
        frustum("green", 5.0, 3.6, 2.6, (0, 0, 10.2), flat=0.95)


def mage(pose, eyes):
    skirt(pose, "blue", "gold")
    low = pose["sink"]
    block("gold", (1.8, 1.2, 9.6 - low), (0, 4.1, 6.8 - low / 2), (-19, 0, 0), 0.2)
    arms(pose, "blue", "skin", 2.0)
    with head(pose):
        skull()
        face(eyes)
        # Long fair hair, and a hat with a broad brim whose tip hangs over.
        ball("blond", (8.0, 7.0, 7.3), (0, -2.0, 17.4))
        for side in (-1, 1):
            limb("blond", (side * 6.5, 1.2, 18.4), (side * 6.3, 1.0, 11.6), 1.7)
        ball("blond", (6.4, 3.0, 6.4), (0, -5.0, 12.4))
        brim = frustum("blue", 10.6, 9.6, 1.1, (0, -0.8, 21.6))
        brim.rotation_euler.x = 0.10
        frustum("gold", 7.3, 6.9, 2.0, (0, -0.8, 22.5))
        frustum("blue", 6.9, 3.4, 4.2, (0, -0.8, 24.2))
        rod("blue", (0, -0.8, 27.6), (3.6, -3.4, 30.4), 3.4, 0.8)


# ---- The people of the village ----

def woman(pose, eyes):
    skirt(pose, "green", "green")
    apron(pose)
    arms(pose, "green")
    with head(pose):
        skull()
        face(eyes)
        ball("hair", (8.0, 7.4, 7.6), (0, -1.6, 18.6))
        for side in (-1, 1):
            limb("hair", (side * 6.6, 0.8, 19.4), (side * 6.4, 0.4, 12.6), 1.8)
        ball("hair", (3.4, 2.6, 2.2), (-2.8, 4.8, 22.2))
        # A bun with a ribbon.
        ball("hair", (3.6, 3.4, 3.4), (0, -7.4, 23.6))
        ball("green", (4.4, 1.6, 1.5), (0, -5.0, 23.2))


def farmer(pose, eyes):
    legs(pose, "blue", "leather")
    chest(pose, "white")
    low = pose["sink"]
    frustum("blue", 5.4, 5.0, 3.4, (0, 0, 3.8 - low), flat=0.88)
    block("blue", (5.4, 1.4, 5.0), (0, 3.9, 8.0 - low))
    for side in (-1, 1):
        block("blue", (1.5, 8.6, 1.3), (side * 2.4, 0, 12.8 - low))
    arms(pose, "white")
    with head(pose):
        skull()
        face(eyes, cheeks=False)
        ball("hair", (7.7, 6.6, 6.0), (0, -1.7, 17.6))
        for side in (-1, 1):
            ball("hair", (2.6, 1.3, 1.2), (side * 1.9, 6.8, 13.4))
        frustum("straw", 11.0, 10.2, 1.1, (0, -0.4, 21.4))
        frustum("red", 7.1, 6.9, 1.9, (0, -0.4, 22.3))
        frustum("straw", 6.9, 5.2, 3.2, (0, -0.4, 24.0))
        ball("straw", (5.2, 5.2, 1.6), (0, -0.4, 27.0))


def guard(pose, eyes):
    legs(pose, "steel", "iron")
    chest(pose, "blue")
    belt(pose, "leather", "gold")
    arms(pose, "steel", "leather")
    with head(pose):
        skull()
        face(eyes, cheeks=False)
        ball("steel", (7.9, 7.4, 6.4), (0, -1.6, 18.0))
        frustum("steel", 9.9, 8.0, 1.4, (0, -0.2, 21.0))
        ball("steel", (7.7, 7.5, 5.6), (0, -0.4, 22.0))
        ball("blue", (1.7, 1.7, 1.9), (0, -0.4, 28.2))
        for side in (-1, 1):
            ball("hair", (2.5, 1.3, 1.1), (side * 1.9, 6.8, 13.5))


def elder(pose, eyes):
    skirt(pose, "red", "gold")
    low = pose["sink"]
    block("gold", (2.0, 1.2, 8.0 - low), (0, 4.3, 5.4 - low / 2), (-19, 0, 0), 0.2)
    arms(pose, "red", "skin", 2.0)
    with head(pose):
        skull()
        face(eyes, cheeks=False)
        # Bald above, a ring of white hair, and a beard to the belt.
        for side in (-1, 1):
            ball("white", (2.2, 4.4, 3.4), (side * 6.8, -1.0, 17.0))
            ball("white", (1.6, 0.9, 0.8), (side * 3.1, 6.7, 20.0))
        ball("white", (6.6, 3.0, 4.6), (0, -5.0, 16.0))
        ball("white", (5.8, 3.6, 4.0), (0, 4.2, 11.4))
        ball("white", (3.6, 2.6, 4.2), (0, 5.4, 8.4))


def innkeeper(pose, eyes):
    skirt(pose, "blue", "blue", 6.6)
    apron(pose, 6.6)
    arms(pose, "white")
    with head(pose):
        skull()
        face(eyes)
        ball("ginger", (8.0, 7.3, 7.0), (0, -1.6, 18.0))
        for side in (-1, 1):
            ball("ginger", (2.5, 2.5, 2.7), (side * 7.4, -0.6, 14.8))
        ball("ginger", (4.6, 2.2, 1.8), (1.4, 5.4, 22.0))
        frustum("white", 7.0, 7.3, 2.2, (0, -1.0, 22.6))
        ball("white", (7.5, 7.0, 3.6), (0, -1.0, 25.4))


def merchant(pose, eyes):
    skirt(pose, "red", "gold", 6.8)
    apron(pose, 6.4)
    arms(pose, "red")
    with head(pose):
        skull()
        face(eyes)
        # A scarf tied at the back, and rings in the ears.
        ball("green", (8.1, 7.6, 7.0), (0, -1.6, 19.4))
        ball("hair", (5.6, 1.8, 1.5), (0, 5.4, 21.0))
        ball("green", (3.0, 2.2, 2.0), (0, -8.8, 17.4))
        for side in (-1, 1):
            limb("green", (side * 1.0, -8.8, 16.6), (side * 2.8, -9.0, 11.6), 1.3)
            ball("gold", (1.2, 1.2, 1.5), (side * 7.5, 1.4, 13.4))


def bandit(pose, eyes):
    legs(pose, "blue", "leather")
    chest(pose, "leather")
    low = pose["sink"]
    # An open coat over a shirt, and a long red sash.
    frustum("leather", 6.4, 4.9, 4.6, (0, -0.6, 2.8 - low), flat=0.84)
    block("white", (3.4, 1.4, 6.0), (0, 3.7, 9.0 - low), (-12, 0, 0))
    belt(pose, "red", "gold", 5.0, 6.1)
    limb("red", (4.0, 4.0, 5.4 - low), (4.8, 4.6, 1.6), 1.2)
    arms(pose, "leather")
    with head(pose):
        skull()
        face(eyes, cheeks=False)
        # A patch on one eye, a black beard, and a red cloth with a knot at the back.
        ball("eye", (2.4, 0.9, 2.5), (3.2, 5.7, 16.6))
        rod("eye", (3.2, 5.6, 17.6), (-3.6, 5.2, 21.0), 0.7)
        ball("hair", (7.5, 5.6, 4.2), (0, 0.6, 12.6))
        ball("skin", (2.2, 1.2, 1.0), (0, 6.3, 13.6))
        ball("red", (8.1, 7.8, 6.6), (0, -0.9, 20.2))
        ball("red", (2.4, 2.0, 2.0), (1.0, -8.6, 18.6))
        for side in (-1, 1):
            limb("red", (side * 1.0 + 1, -9.0, 18.0), (side * 2.4 + 1, -10.0, 13.4), 1.2)


COSTUMES = {make.__name__: make for make in (knight, ranger, mage, woman, farmer, guard, elder, innkeeper, merchant,
                                             bandit)}


# ---- What the heroes fight with ----

# For each pose, the way that a sword or a staff points from the hand.
POINTS = {"idle": (-0.2, 0.55, 0.9), "ready": (0.0, -0.45, 1.0), "strike": (0.0, 1.0, 0.12),
          "cast": (0.0, 0.1, 1.0), "kneel": (-0.2, 1.0, -0.25)}


def along(hand, way, far):
    """The place `far` from a hand."""
    way = Vector(way).normalized()
    return tuple(h + w * far for h, w in zip(hand, way))


def sword(hand, name):
    way = POINTS[name]
    rod("steel", along(hand, way, 2.0), along(hand, way, 15.0), 1.35, 1.15)
    rod("steel", along(hand, way, 15.0), along(hand, way, 17.0), 1.15, 0.2)
    rod("leather", along(hand, way, -2.8), along(hand, way, 1.6), 0.8)
    ball("gold", (2.7, 1.5, 1.5), along(hand, way, 2.0))


def staff(hand, name):
    way = POINTS[name]
    top = along(hand, way, 11.5 if name != "kneel" else 9.0)
    rod("wood", along(hand, way, -8.0 if name in ("idle", "cast") else -5.0), top, 1.05)
    ball("gold", (2.3, 2.3, 1.4), top)
    ball("pages", (2.3, 2.3, 2.3), along(hand, way, 14.0 if name != "kneel" else 11.5))


# The other hand of who draws a bow.
DRAWING = (4.6, 1.4, 10.0)


def bow(hand, name):
    """A bow held before its owner, bent forward, and an arrow while it is drawn."""
    drawn = name == "ready"
    side, front, up = hand
    tips, before = [], None
    for step in range(-6, 7):
        part = step / 6
        at = (side, front + 3.0 - 4.4 * part * part, up + 9.4 * part)
        if before:
            rod("leather", before, at, 0.95)
        if abs(step) == 6:
            tips.append(at)
        before = at
    nock = (side, front - (7.5 if drawn else 1.4), up)
    for tip in tips:
        rod("white", tip, nock, 0.55)
    if drawn:
        rod("white", nock, (side, front + 6.0, up), 0.6)
        rod("steel", (side, front + 5.4, up), (side, front + 8.4, up), 1.5, 0.1)


WEAPONS = {"knight": sword, "ranger": bow, "mage": staff}


def axe(hand, name):
    """Judith, as Red Marn holds her: with a blade to both sides."""
    way = POINTS[name]
    rod("wood", along(hand, way, -6.0), along(hand, way, 13.0), 1.0)
    head_at = along(hand, way, 10.0)
    for side in (-1, 1):
        rod("steel", (head_at[0] + side * 0.8, *head_at[1:]), (head_at[0] + side * 5.4, *head_at[1:]), 2.0, 3.8)
    ball("gold", (1.7, 1.7, 1.7), along(hand, way, 13.4))


WEAPONS["chief"] = axe
WEAPONS["captain"] = sword


def dress(who, name, armed=False, eyes=True, nods=False):
    """Makes somebody in a pose; `armed` with the weapon in the hand on the left."""
    pose = pose_of(name)
    if nods:
        pose.update(nod=(16, 0, 0), head=(0, 1.0, -1.2))
    if armed and who == "ranger" and name in POINTS:
        # With the arm held out, the bow and its string are clear of the face.
        pose["hands"] = ((-5.0, 10.0, 10.0 - pose["sink"]), DRAWING if name == "ready" else pose["hands"][1])
    COSTUMES[who](pose, eyes)
    if armed and name in POINTS:
        WEAPONS[who](pose["hands"][0], name)


# The people of other places are dressed in files of their own, which use what is above.
import dress_bright  # noqa: E402
import dress_castle  # noqa: E402
import dress_city  # noqa: E402
import dress_hand  # noqa: E402
import dress_low  # noqa: E402
import dress_last  # noqa: E402
import dress_north  # noqa: E402
import dress_oster  # noqa: E402
import dress_peaks  # noqa: E402
import dress_tower  # noqa: E402

for others in (dress_bright, dress_castle, dress_city, dress_hand, dress_last, dress_low, dress_north, dress_oster, dress_peaks,
               dress_tower):
    COSTUMES.update(others.COSTUMES)
