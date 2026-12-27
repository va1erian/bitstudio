"""Who is new in Emberfall Undergrounds, built like everybody in Emberfall: with `rig.py`
of `tools/emberfall_art`, for Blender's Python."""

import rig
from rig import arms, ball, block, chest, face, frustum, head, legs, limb, rod, skull

rig.POSES.setdefault("walking", dict(
    hands=((-6.6, 4.6, 9.6), (6.2, -2.6, 7.6)), feet=((-2.5, -3.4, 1.4), (2.5, 3.6, 0)), sink=-0.4))
rig.POSES.setdefault("carrying", dict(
    hands=((-5.0, 2.4, 25.0), (5.0, 2.4, 25.0)), feet=((-2.6, 3.0, 0), (2.6, -3.0, 0.8)), sink=0.6))


def mercenary(pose, eyes, lantern=True):
    """A mustard coat, a teal scarf, a pack with a rope, a short sword, and a lantern."""
    low = pose["sink"]
    legs(pose, "hair", "leather")
    chest(pose, "coat")
    frustum("coat", 6.5, 4.8, 5.4, (0, -0.2, 2.2 - low), flat=0.86)
    belt = frustum("leather", 5.4, 5.2, 1.6, (0, 0, 5.8 - low), flat=0.9)
    belt.scale.x = 1.02
    block("gold", (2.2, 1.0, 2.0), (0, 5.0, 6.6 - low))
    arms(pose, "coat", "leather")
    block("pack", (7.4, 4.0, 7.0), (0, -5.6, 9.4 - low), bevel=0.8)
    rod("straw", (-4.4, -5.8, 13.8 - low), (4.4, -5.8, 13.8 - low), 1.7)
    left, right = pose["hands"]
    rod("steel", (right[0], right[1] + 1, right[2] + 0.8), (right[0] + 1.6, right[1] + 9.4, right[2] + 4.6), 1.1, 0.4)
    rod("gold", (right[0] - 1.8, right[1] + 1.6, right[2] + 1.0), (right[0] + 2.2, right[1] + 1.6, right[2] + 1.0), 0.6)
    if lantern:
        side, front, up = left
        block("iron", (3.4, 3.4, 0.9), (side - 0.8, front + 1.6, up - 1.2))
        block("core", (2.6, 2.6, 3.4), (side - 0.8, front + 1.6, up - 3.4))
        block("iron", (3.4, 3.4, 0.9), (side - 0.8, front + 1.6, up - 5.4))
    with head(pose):
        skull()
        face(eyes)
        ball("hair", (8.0, 7.4, 7.2), (0, -1.4, 20.4))
        for i, side in enumerate((-4.6, -1.6, 1.6, 4.6)):
            ball("hair", (2.0, 1.2, 1.5), (side, 5.6 - abs(side) * 0.3, 21.6 - i % 2 * 0.6))
        ball("hair", (2.0, 2.4, 2.6), (1.6, -2.6, 27.4))
        frustum("scarf", 5.6, 5.0, 3.0, (0, 0, 9.8), flat=0.95)
        limb("scarf", (2.4, -5.2, 11.4), (5.0, -9.6, 8.6), 1.5)


def carrying(pose, eyes):
    """Both hands above the head, and on them a chest that somebody wants back."""
    mercenary(pose, eyes, lantern=False)
    block("wood", (13.0, 8.6, 6.6), (0, 2.4, 29.6))
    block("wood", (13.0, 8.6, 2.6), (0, 2.4, 34.0), top=(0.92, 0.6))
    for side in (-4.4, 4.4):
        block("gold", (1.5, 9.2, 7.0), (side, 2.4, 29.8))
    block("gold", (2.4, 1.0, 2.8), (0, 7.0, 31.6))


def warden():
    """What closes the doors below: a stove as large as a door, that walks."""
    for side in (-1, 1):
        block("iron", (8.0, 12.0, 5.0), (side * 7.0, 1.6, 2.5))
        block("iron", (5.0, 6.0, 9.0), (side * 7.0, 0, 8.0))
        limb("iron", (side * 14.0, 0, 33.0), (side * 17.0, 3.0, 18.0), 3.2)
        block("steel", (8.0, 9.0, 9.0), (side * 17.2, 4.0, 13.0))
        ball("steel", (5.6, 6.0, 5.0), (side * 13.0, 0, 34.0))
    block("tile", (24.0, 17.0, 26.0), (0, 0, 24.0), top=(1.08, 1.0))
    block("steel", (26.0, 19.0, 3.0), (0, 0, 12.0))
    block("steel", (28.0, 19.0, 3.0), (0, 0, 37.0))
    # The door of the stove, and the fire that one sees through it.
    block("iron", (17.0, 5.0, 17.0), (0, 9.4, 24.0))
    for x in (-5.0, 0, 5.0):
        block("flare", (2.8, 2.0, 10.0), (x, 13.0, 24.0))
    # A small head like the lid of a kettle, with one long eye.
    frustum("steel", 9.0, 7.0, 7.0, (0, 1.0, 38.5))
    ball("steel", (7.0, 7.0, 4.0), (0, 1.0, 45.5))
    block("heart", (8.0, 1.4, 1.8), (0, 9.0, 42.0))
    rod("iron", (8.0, -4.0, 38.0), (8.0, -4.0, 51.0), 2.4)
    frustum("iron", 3.4, 3.4, 2.0, (8.0, 4.0 * -1, 51.0))
