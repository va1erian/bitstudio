"""The people of Saltmere, for Blender's Python: see `costumes.py`."""

from rig import arms, ball, block, chest, face, frustum, group, head, legs, limb, rod, scaled, skirt, skull


def oona(pose, eyes):
    """Sister Oona, keeper of a flame that is dead: a white robe and a deep hood."""
    skirt(pose, "white", "steel", 6.4)
    low = pose["sink"]
    frustum("steel", 5.6, 4.4, 2.0, (0, 0, 8.6 - low), flat=0.9)
    limb("iron", (0, 4.4, 9.0 - low), (0, 5.4, 4.6 - low), 0.8)
    arms(pose, "white", "skin", 2.1)
    # A lantern without a light hangs from one hand.
    side, front, up = pose["hands"][0]
    rod("iron", (side, front, up - 1), (side, front, up - 3), 0.5)
    block("iron", (3.4, 3.4, 3.8), (side, front, up - 4.6))
    with head(pose):
        skull()
        face(eyes, cheeks=False)
        ball("white", (8.6, 7.9, 8.4), (0, -1.9, 18.4))
        for at in (-1, 1):
            ball("white", (2.2, 4.0, 6.6), (at * 7.0, 1.0, 15.6))
        ball("steel", (5.4, 1.6, 1.3), (0, 5.6, 21.8))
        rod("white", (0, -5.4, 21.6), (0, -9.6, 16.4), 4.4, 1.0)
        frustum("white", 5.6, 4.2, 2.8, (0, 0, 9.8), flat=0.95)


def fisher(pose, eyes):
    """A fisherman in oilskins and a hat with a broad brim at the back."""
    legs(pose, "iron", "leather")
    chest(pose, "straw", 5.2)
    low = pose["sink"]
    frustum("straw", 6.8, 5.4, 4.6, (0, 0, 2.6 - low), flat=0.88)
    for up in (5.4, 8.6):
        ball("leather", (0.8, 0.6, 0.8), (0, 5.0, up - low))
    arms(pose, "straw", "leather", 2.1)
    with head(pose):
        skull()
        face(eyes, cheeks=False)
        ball("white", (6.4, 4.4, 3.8), (0, 2.6, 11.8))
        ball("skin", (2.0, 1.0, 0.8), (0, 7.0, 13.0))
        ball("straw", (7.8, 7.4, 6.4), (0, -1.2, 21.0))
        brim = frustum("straw", 9.8, 8.2, 1.3, (0, -1.8, 20.0))
        brim.rotation_euler.x = 0.22


def child(pose, eyes):
    """A girl in a red shawl that is too large for her."""
    skirt(pose, "blue", "blue", 5.8)
    low = pose["sink"]
    frustum("red", 6.4, 4.2, 5.4, (0, 0, 6.2 - low), flat=0.92)
    arms(pose, "red", "skin", 1.9)
    with head(pose):
        skull()
        face(eyes)
        ball("red", (8.2, 7.6, 7.8), (0, -1.7, 18.6))
        for side in (-1, 1):
            ball("red", (1.9, 3.8, 5.6), (side * 6.8, 1.2, 15.4))
        ball("blond", (4.8, 1.8, 1.8), (0.6, 5.6, 21.0))
        limb("red", (0, 5.0, 10.6), (2.0, 5.6, 7.4), 1.5)
    scaled((0.88,) * 3)


def eskil(pose, eyes):
    """Jorun's son in his father's coat, which reaches down to the ground."""
    skirt(pose, "straw", "leather", 6.6)
    low = pose["sink"]
    frustum("straw", 6.4, 4.6, 4.0, (0, 0, 6.8 - low), flat=0.92)
    arms(pose, "straw", "straw", 2.2)
    with head(pose):
        skull()
        face(eyes)
        ball("ginger", (7.6, 7.2, 6.2), (0, -1.5, 20.6))
        for side in (-1, 0, 1):
            ball("ginger", (2.6, 1.8, 2.2), (side * 3.6, 4.8, 21.4 - abs(side)))
    scaled((0.9,) * 3)


COSTUMES = {make.__name__: make for make in (oona, fisher, child, eskil)}
