"""The people of Oster, dressed, for Blender's Python: see `costumes.py`."""

from costumes import belt, head
from rig import arms, ball, block, chest, face, frustum, legs, limb, rod, scaled, skirt, skull


def pit_hat(name="iron"):
    """A hat of leather or iron with a lamp on it."""
    frustum(name, 9.0, 8.0, 1.3, (0, -0.2, 20.6))
    ball(name, (7.9, 7.4, 5.4), (0, -0.6, 21.6))
    ball("gold", (2.3, 1.6, 2.3), (0, 6.6, 23.2))
    ball("glint", (1.2, 0.8, 1.2), (0, 7.9, 23.2))


def scarf(pose, name):
    low = pose["sink"]
    frustum(name, 5.6, 4.8, 2.8, (0, 0, 10.4 - low), flat=0.95)
    limb(name, (2.6, 4.2, 10.6 - low), (3.4, 5.2, 5.6 - low), 1.4)


def miner(pose, eyes):
    """A miner: a vest over a grey shirt, a black beard with frost in it, and a lamp on the hat."""
    legs(pose, "leather", "iron")
    chest(pose, "leather", 5.2)
    low = pose["sink"]
    block("steel", (3.6, 1.4, 6.0), (0, 4.4, 8.6 - low), (-10, 0, 0))
    scarf(pose, "red")
    arms(pose, "steel", "skin", 2.2)
    with head(pose):
        skull()
        face(eyes, cheeks=False)
        ball("hair", (7.5, 6.0, 4.8), (0, 0.6, 12.4))
        ball("skin", (2.2, 1.2, 1.0), (0, 6.6, 13.4))
        for side in (-1, 1):
            ball("white", (1.6, 1.2, 1.0), (side * 2.6, 6.8, 11.0))
        pit_hat()


def pitwoman(pose, eyes):
    """Ida, the smith: bare arms, red cloth over short hair, an apron with burns."""
    legs(pose, "iron", "leather")
    chest(pose, "blue", 5.0)
    low = pose["sink"]
    part = frustum("leather", 6.0, 4.4, 7.4 - low, (0, 1.4, 2.6), flat=0.8)
    part.scale.x = 0.9
    block("leather", (6.2, 1.6, 5.0), (0, 4.0, 9.4 - low))
    arms(pose, "skin", "leather", 2.4)
    with head(pose):
        skull()
        face(eyes)
        ball("hair", (7.9, 7.0, 6.4), (0, -1.8, 17.8))
        ball("red", (8.0, 7.4, 4.8), (0, -1.0, 21.4))
        frustum("red", 7.9, 7.8, 1.8, (0, -0.2, 19.8), flat=0.96)
        for side in (-1, 1):
            limb("red", (0.8, -8.0, 19.6), (0.8 + side * 3.0, -9.0, 15.6), 1.3)


def cartboy(pose, eyes):
    """Tin, who greases the wheels: a coat that was somebody else's, and a cap over both ears."""
    legs(pose, "leather", "leather")
    chest(pose, "iron", 4.9)
    low = pose["sink"]
    frustum("iron", 6.8, 5.0, 6.0, (0, 0, 2.0 - low), flat=0.88)
    for up in (5.2, 8.0):
        ball("gold", (0.8, 0.6, 0.8), (0, 5.2, up - low))
    scarf(pose, "green")
    arms(pose, "iron", "skin", 2.1)
    with head(pose):
        skull()
        face(eyes)
        ball("blond", (7.8, 7.0, 6.4), (0, -1.6, 18.0))
        ball("leather", (8.1, 7.6, 5.6), (0, -1.0, 21.4))
        for side in (-1, 1):
            ball("leather", (2.0, 2.8, 4.0), (side * 7.4, 0.4, 16.6))
        block("leather", (8.4, 4.0, 1.2), (0, 7.2, 20.8), (10, 0, 0))
    scaled((0.9,) * 3)


def cinder(pose, eyes):
    """Old Cinder, who has the lodging house: wide, grey, in three shawls, and with a ladle."""
    skirt(pose, "wood", "leather", 7.2)
    low = pose["sink"]
    frustum("red", 6.8, 3.8, 5.4, (0, 0, 6.6 - low), flat=0.9)
    frustum("steel", 5.4, 3.4, 3.4, (0, 0, 9.4 - low), flat=0.95)
    arms(pose, "red", "skin", 2.2)
    side, front, up = pose["hands"][0]
    rod("iron", (side, front, up - 3), (side - 1.0, front + 1.0, up + 9.0), 0.8)
    ball("steel", (2.4, 2.0, 1.8), (side - 1.0, front + 1.2, up + 9.4))
    with head(pose):
        skull()
        face(eyes)
        ball("steel", (7.9, 7.2, 6.8), (0, -1.8, 18.4))
        ball("steel", (3.8, 3.6, 3.6), (0, -1.6, 26.0))
        rod("wood", (-5.6, -1.6, 26.6), (5.6, -1.6, 25.6), 0.8)


def grell(pose, eyes):
    """Master Grell, who owns the mine: a coat with a collar of fur, a tall black hat, and gloves
    as thick as cushions. He is the only one in Oster who has some."""
    legs(pose, "iron", "leather")
    chest(pose, "blue", 6.0)
    low = pose["sink"]
    frustum("blue", 7.6, 6.2, 6.6, (0, -0.2, 2.0 - low), flat=0.9)
    for up in (4.6, 7.2):
        ball("gold", (0.9, 0.6, 0.9), (0, 6.6, up - low))
    rod("gold", (-3.4, 5.6, 8.4 - low), (0, 6.6, 7.0 - low), 0.6)
    frustum("white", 7.4, 5.4, 3.6, (0, 0, 9.8 - low), flat=0.96)
    arms(pose, "blue", "leather", 2.5)
    for at in pose["hands"]:
        ball("leather", (2.9, 2.9, 2.9), at)
    with head(pose):
        skull()
        face(eyes)
        for side in (-1, 1):
            ball("ginger", (2.0, 3.0, 4.6), (side * 6.9, 1.4, 15.2))
            ball("ginger", (2.4, 1.3, 1.2), (side * 2.0, 6.9, 13.6))
        ball("ginger", (7.6, 6.6, 5.8), (0, -2.0, 17.8))
        frustum("iron", 9.8, 9.4, 1.3, (0, -0.4, 21.0))
        frustum("red", 6.8, 6.7, 1.8, (0, -0.4, 22.2))
        frustum("iron", 6.5, 7.0, 6.8, (0, -0.4, 23.8))


def magpie(pose, eyes):
    """Magpie, a cousin of Rook: his hat and his smile once more, in black and white."""
    legs(pose, "iron", "leather")
    chest(pose, "iron")
    low = pose["sink"]
    frustum("iron", 6.2, 4.8, 4.6, (0, -0.5, 2.8 - low), flat=0.84)
    block("white", (4.0, 1.4, 6.6), (0, 3.8, 8.8 - low), (-12, 0, 0))
    ball("red", (2.2, 1.0, 1.2), (0, 4.8, 11.2 - low))
    arms(pose, "iron", "white")
    with head(pose):
        skull()
        face(eyes)
        ball("hair", (7.8, 7.0, 6.6), (0, -1.8, 17.6))
        for side in (-1, 1):
            limb("hair", (side * 6.8, 0.8, 18.4), (side * 6.8, 0.6, 11.6), 1.7)
        frustum("iron", 10.6, 10.0, 1.2, (0, -0.4, 21.6))
        frustum("white", 6.9, 6.8, 2.0, (0, -0.4, 22.6))
        frustum("iron", 6.7, 7.2, 5.4, (0, -0.4, 24.2))


def ranger_cold(pose, eyes):
    """Finn, who has given away his hood, his gloves and his coat."""
    legs(pose, "leather", "leather")
    chest(pose, "white")
    belt(pose, "leather", "gold")
    arms(pose, "white", "skin")
    with head(pose):
        skull()
        face(eyes)
        ball("hair", (7.9, 7.2, 6.8), (0, -1.7, 18.4))
        for side, up in ((-4.4, 23.0), (-0.6, 24.6), (3.6, 23.4)):
            rod("hair", (side, 0, up - 2), (side * 1.3 + 1.0, 2.0, up + 1.8), 2.6, 0.4)
        for i, side in enumerate((-4.2, -1.4, 1.4, 4.2)):
            ball("hair", (2.0, 1.7, 1.9), (side, 6.0 - abs(side) * 0.28, 21.4 - i % 2 * 0.7))


COSTUMES = {make.__name__: make for make in (miner, pitwoman, cartboy, cinder, grell, magpie, ranger_cold)}
