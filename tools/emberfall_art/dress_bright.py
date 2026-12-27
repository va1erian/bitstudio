"""The people of Brightholm, dressed, for Blender's Python: see `costumes.py`."""

from costumes import belt, head
from rig import arms, ball, block, chest, face, frustum, legs, limb, rod, scaled, skirt, skull


def sun_of(at, size):
    """The sign of the guild: a small sun of gold."""
    side, front, up = at
    ball("gold", (size, size * 0.5, size), at)
    for lean in (-0.8, 0, 0.8):
        rod("gold", at, (side + lean * size * 2.4, front, up + size * (2.6 - abs(lean))), size * 0.34, 0.2)


def orsola(pose, eyes):
    """Orsola, head of the guild: a white gown with gold, high dark hair with a sun in it, and
    a list that nearly reaches the ground."""
    skirt(pose, "white", "gold", 6.8)
    low = pose["sink"]
    frustum("gold", 4.4, 4.0, 1.4, (0, 0, 8.0 - low), flat=0.86)
    limb("gold", (-3.4, 3.4, 11.4 - low), (2.8, 4.8, 6.6 - low), 0.8)
    arms(pose, "white", "skin", 1.9)
    side, front, up = pose["hands"][1]
    block("white", (4.4, 1.0, 9.6), (side, front + 1.6, up - 3.0), (-8, 0, 0), 0.2)
    for line in range(3):
        block("iron", (2.8, 0.4, 0.7), (side, front + 2.4, up - line * 2.2), bevel=0)
    with head(pose):
        skull()
        face(eyes)
        ball("hair", (7.9, 7.2, 7.0), (0, -1.8, 18.6))
        for at in (-1, 1):
            ball("hair", (2.0, 2.6, 4.4), (at * 6.7, 1.2, 16.6))
        frustum("hair", 5.8, 3.6, 5.4, (0, -1.8, 23.0))
        sun_of((0, 2.6, 24.6), 1.7)


def tobb(pose, eyes):
    """Tobb, who sells shadows: thin and dark, below a black parasol."""
    legs(pose, "iron", "leather")
    chest(pose, "iron", 4.4)
    low = pose["sink"]
    frustum("iron", 5.6, 4.4, 5.0, (0, -0.4, 2.4 - low), flat=0.84)
    block("red", (1.8, 1.0, 4.6), (0, 4.0, 9.2 - low), (-10, 0, 0))
    arms(pose, "iron", "skin", 1.8)
    side, front, up = pose["hands"][0]
    rod("gold", (side, front, up - 2), (side * 0.7, front, 25.0), 0.7)
    with head(pose):
        skull()
        face(eyes, cheeks=False)
        ball("ginger", (7.7, 7.0, 6.2), (0, -1.9, 18.0))
        rod("ginger", (0, 7.0, 13.6), (0, 6.2, 9.4), 1.6, 0.3)
    # The parasol is wider than its owner.
    frustum("iron", 11.0, 2.4, 5.4, (-1.0, -0.4, 22.6), sides=10)
    for at in (-9, -5, 0, 4.6, 8):
        ball("gold", (0.8, 0.8, 0.9), (at - 1.0, 8.6 - abs(at) * 0.55, 22.6))
    ball("gold", (1.1, 1.1, 1.4), (-1.0, -0.4, 28.6))


def promenader(pose, eyes):
    """A lady of the upper town, who is there to be seen: a blue gown and a hat as wide as a
    table."""
    skirt(pose, "blue", "white", 7.0)
    low = pose["sink"]
    frustum("white", 5.0, 4.2, 2.2, (0, 0, 10.0 - low), flat=0.9)
    arms(pose, "blue", "white", 1.9)
    with head(pose):
        skull()
        face(eyes)
        ball("blond", (7.8, 7.0, 6.6), (0, -1.8, 18.0))
        for at in (-1, 1):
            for turn in range(3):
                ball("blond", (1.9, 2.0, 1.9), (at * 7.0, 1.4, 17.4 - turn * 2.6))
        brim = frustum("white", 11.0, 10.4, 1.2, (0, -0.6, 21.2))
        brim.rotation_euler.x = 0.16
        frustum("blue", 6.6, 6.4, 1.8, (0, -0.8, 22.4))
        frustum("white", 6.3, 5.6, 3.4, (0, -0.8, 24.0))
        ball("red", (2.0, 1.6, 2.0), (-4.8, 4.2, 23.8))


def ninepence(pose, eyes):
    """A child of the lower town in a coat of patches, with goggles against a light that never
    comes there."""
    legs(pose, "leather", "leather")
    chest(pose, "green", 4.8)
    low = pose["sink"]
    frustum("green", 6.2, 5.0, 4.6, (0, 0, 3.0 - low), flat=0.88)
    for side, up in ((-2.6, 5.0), (2.4, 8.4)):
        block("straw", (2.8, 1.2, 2.8), (side, 4.6, up - low), (0, 12, 0))
    arms(pose, "green", "skin", 1.9)
    with head(pose):
        skull()
        face(eyes)
        ball("ginger", (7.9, 7.2, 6.8), (0, -1.7, 18.8))
        for side, up in ((-4.0, 24.0), (0.6, 25.4), (4.6, 23.6)):
            rod("ginger", (side, 0, up - 2), (side * 1.5, 1.0, up + 2.4), 2.4, 0.3)
        frustum("leather", 7.7, 7.7, 1.6, (0, 0, 20.4), flat=0.95)
        for side in (-3.0, 3.0):
            ball("gold", (2.4, 1.4, 2.2), (side, 6.6, 21.6))
            ball("pages", (1.5, 1.0, 1.4), (side, 7.6, 21.6))
    scaled((0.9,) * 3)


def quill(pose, eyes):
    """Quill, who keeps the inn until four and the shop from four on, and wears both hats."""
    legs(pose, "iron", "leather")
    chest(pose, "white", 5.0)
    low = pose["sink"]
    frustum("red", 5.9, 4.9, 6.4, (0, 0, 3.6 - low), flat=0.86)
    block("white", (3.0, 1.2, 5.6), (0, 4.4, 8.6 - low), (-8, 0, 0))
    for up in (5.0, 7.4):
        ball("gold", (0.7, 0.6, 0.7), (0, 5.2, up - low))
    arms(pose, "white", "skin", 2.0)
    with head(pose):
        skull()
        face(eyes)
        ball("white", (7.6, 6.6, 5.2), (0, -2.2, 17.6))
        for side in (-1, 1):
            rod("white", (side * 0.8, 7.0, 13.6), (side * 4.6, 6.0, 12.4), 1.1, 0.4)
        frustum("blue", 9.4, 9.0, 1.2, (0, -0.4, 21.2))
        frustum("blue", 6.6, 6.2, 2.6, (0, -0.4, 22.2))
        frustum("red", 7.4, 7.2, 1.0, (0.8, -0.4, 24.6))
        frustum("red", 5.0, 5.2, 3.2, (0.8, -0.4, 25.4))


def mirren(pose, eyes):
    """Mirren, who keeps the hospital of the lower town: a blue dress, a white apron with a red
    heart, and a cloth over the hair."""
    skirt(pose, "blue", "blue", 6.2)
    low = pose["sink"]
    block("white", (6.4, 1.4, 9.4), (0, 4.4, 6.0 - low), (-10, 0, 0))
    for side in (-1, 1):
        ball("red", (1.2, 0.8, 1.2), (side * 0.9, 5.4, 8.6 - low))
    ball("red", (1.2, 0.8, 1.5), (0, 5.5, 7.6 - low))
    arms(pose, "blue", "skin", 1.9)
    with head(pose):
        skull()
        face(eyes, cheeks=False)
        ball("hair", (7.8, 7.0, 6.8), (0, -1.8, 18.0))
        ball("white", (8.0, 7.2, 5.4), (0, -1.8, 21.0))
        frustum("white", 7.9, 7.8, 1.8, (0, 0, 19.6), flat=0.95)
        limb("white", (0, -7.4, 19.0), (0, -8.6, 11.0), 2.4)


def cousin(pose, eyes):
    """Jackdaw, a cousin of Rook: the same hat and the same smile, in gold and blue."""
    legs(pose, "leather", "leather")
    chest(pose, "gold")
    low = pose["sink"]
    frustum("gold", 6.2, 4.8, 4.6, (0, -0.5, 2.8 - low), flat=0.84)
    block("white", (3.2, 1.4, 6.4), (0, 3.8, 8.8 - low), (-12, 0, 0))
    ball("blue", (2.2, 1.0, 1.2), (0, 4.6, 11.2 - low))
    arms(pose, "gold", "white")
    with head(pose):
        skull()
        face(eyes, cheeks=False)
        ball("hair", (7.8, 7.0, 6.6), (0, -1.8, 17.6))
        for side in (-1, 1):
            ball("hair", (1.7, 2.0, 3.6), (side * 6.7, 2.0, 16.0))
            rod("hair", (side * 0.6, 7.0, 13.8), (side * 3.6, 6.4, 14.6), 0.9, 0.5)
        frustum("blue", 10.6, 10.0, 1.2, (0, -0.4, 21.6))
        frustum("white", 6.9, 6.8, 2.0, (0, -0.4, 22.6))
        frustum("blue", 6.7, 7.2, 5.4, (0, -0.4, 24.2))


def lamplighter(pose, eyes):
    """The Lamplighter, a watchman of the Hand: a long white coat, a hat with a lamp on it, and a
    pole with a hook to turn the light with."""
    legs(pose, "iron", "leather")
    chest(pose, "white", 4.8)
    low = pose["sink"]
    frustum("white", 6.8, 4.8, 7.6, (0, -0.4, 1.6 - low), flat=0.84)
    belt(pose, "blue", "gold")
    for up in (6.4, 9.0):
        ball("gold", (0.8, 0.6, 0.8), (0, 4.8, up - low))
    arms(pose, "white", "white", 2.1)
    side, front, up = pose["hands"][0]
    rod("wood", (side - 1.0, front, 0), (side - 1.0, front, 25.0), 0.8)
    limb("gold", (side - 1.0, front, 25.0), (side + 1.8, front, 26.6), 0.8)
    with head(pose):
        skull()
        face(eyes, cheeks=False)
        ball("blond", (7.8, 7.0, 6.4), (0, -1.9, 17.8))
        rod("blond", (0, 6.6, 13.4), (0, 6.6, 8.6), 2.8, 0.4)
        frustum("blue", 9.6, 9.2, 1.3, (0, -0.4, 21.0))
        frustum("blue", 6.8, 6.4, 4.0, (0, -0.4, 22.0))
        ball("gold", (2.4, 1.6, 2.4), (0, 6.2, 23.6))
        ball("glint", (1.3, 0.8, 1.3), (0, 7.4, 23.6))


COSTUMES = {make.__name__: make for make in (orsola, tobb, promenader, ninepence, quill, mirren, cousin, lamplighter)}
