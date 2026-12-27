"""The people of Low Harbour, dressed, for Blender's Python, and Mister Vail, who only visits:
see `costumes.py`."""

from costumes import apron, belt, head
from rig import arms, ball, block, chest, face, frustum, legs, limb, rod, skirt, skull


def mask(name, rim="gold"):
    """A mask over the eyes, which still look out of it."""
    for side in (-1, 1):
        ball(name, (2.9, 1.0, 2.5), (side * 3.1, 5.5, 17.0))
        limb(rim, (side * 4.6, 5.6, 19.2), (side * 7.0, 3.6, 20.4), 0.6)
    ball(name, (1.6, 1.0, 1.2), (0, 6.6, 17.2))


def top_hat(name, band, wide=9.4, tall=6.4):
    frustum(name, wide, wide - 0.4, 1.2, (0, -0.6, 21.4))
    frustum(band, 6.6, 6.5, 1.6, (0, -0.6, 22.4))
    frustum(name, 6.4, 6.9, tall, (0, -0.6, 23.4))


def evening_coat(pose, name, front):
    """A coat with tails over a white front."""
    chest(pose, name, 4.6)
    low = pose["sink"]
    frustum(name, 6.0, 4.8, 6.0, (0, -0.8, 1.8 - low), flat=0.8)
    block(front, (3.4, 1.4, 6.6), (0, 3.9, 8.6 - low), (-12, 0, 0))
    ball("red", (1.9, 0.9, 1.0), (0, 4.8, 11.4 - low))


def vail(pose, eyes, glove="white"):
    """Mister Vail: a long coat of good cloth, a tall hat, a pipe, and one white glove."""
    legs(pose, "iron", "leather")
    chest(pose, "iron", 4.7)
    low = pose["sink"]
    frustum("iron", 6.6, 4.9, 7.4, (0, -0.4, 1.4 - low), flat=0.84)
    block("white", (2.6, 1.3, 4.2), (0, 4.2, 10.2 - low), (-10, 0, 0))
    ball("blue", (1.4, 0.8, 1.6), (0, 4.9, 9.8 - low))
    for up in (3.8, 6.4):
        ball("steel", (0.7, 0.6, 0.7), (1.0, 5.4, up - low))
    arms(pose, "iron", "skin", 2.0)
    ball(glove, (2.2, 2.2, 2.2), pose["hands"][0])
    with head(pose):
        skull()
        face(eyes, cheeks=False)
        ball("steel", (7.7, 6.6, 5.6), (0, -2.2, 17.4))
        for side in (-1, 1):
            rod("steel", (side * 0.4, 7.0, 13.7), (side * 3.4, 6.2, 13.3), 1.0, 0.4)
        # The pipe is cold.
        limb("wood", (2.2, 7.0, 12.6), (4.4, 9.4, 11.4), 0.6)
        ball("wood", (1.3, 1.3, 1.6), (4.8, 9.8, 12.2))
        top_hat("iron", "white", 9.2, 5.0)


def masked_vail(pose, eyes):
    """The gentleman of the auction. The mask hides everything but the glove."""
    vail(pose, eyes)
    with head(pose):
        mask("gold", "white")


def usher(pose, eyes):
    """A guard at the ball: the livery of the harbour, white stockings, and a hat with a feather."""
    legs(pose, "white", "iron")
    chest(pose, "blue", 4.8)
    low = pose["sink"]
    frustum("blue", 6.2, 5.0, 5.2, (0, -0.4, 3.0 - low), flat=0.84)
    belt(pose, "gold", "white")
    for side in (-1, 1):
        ball("gold", (2.7, 2.6, 1.3), (side * 4.7, 0, 12.4 - low))
        limb("gold", (side * 1.4, 4.4, 11.4 - low), (side * 1.4, 5.0, 7.4 - low), 0.5)
    arms(pose, "blue", "white", 2.0)
    with head(pose):
        skull()
        face(eyes, cheeks=False)
        ball("white", (7.7, 6.8, 5.4), (0, -2.0, 17.4))
        # A hat with its brim turned up on both sides.
        for side in (-1, 1):
            ball("blue", (5.6, 6.4, 2.6), (side * 4.4, -0.4, 22.6))
            limb("gold", (side * 8.6, 0.6, 24.2), (side * 1.0, 5.2, 21.4), 0.8)
        ball("blue", (6.6, 6.6, 4.6), (0, -0.6, 23.0))
        rod("red", (0, 1.4, 25.4), (-3.4, -1.0, 30.4), 2.0, 0.6)


def masked_lady(pose, eyes):
    """A lady at the ball: a wide red gown, and a mask with feathers."""
    skirt(pose, "red", "gold", 8.0)
    low = pose["sink"]
    frustum("gold", 4.2, 3.9, 1.2, (0, 0, 8.4 - low), flat=0.86)
    ball("skin", (3.4, 3.4, 1.8), (0, 0.8, 12.6 - low))
    arms(pose, "white", "white", 1.6)
    with head(pose):
        skull()
        face(eyes)
        ball("hair", (7.9, 7.0, 7.0), (0, -1.9, 18.4))
        ball("hair", (5.0, 4.6, 5.4), (0, -1.4, 25.4))
        mask("blue")
        for side, tall, look in ((-1, 6.4, "red"), (0, 8.0, "gold"), (1, 6.4, "red")):
            rod(look, (4.6 + side, 4.0, 21.0), (5.6 + side * 3.0, 1.0, 22.4 + tall), 1.4, 0.4)


def masked_lord(pose, eyes):
    """A gentleman at the ball, in green, with the beak of a gull."""
    legs(pose, "white", "leather")
    evening_coat(pose, "green", "white")
    arms(pose, "green", "white", 1.9)
    with head(pose):
        skull()
        face(eyes, cheeks=False)
        ball("ginger", (7.7, 6.8, 5.8), (0, -2.0, 17.8))
        mask("white")
        rod("gold", (0, 6.4, 16.0), (0, 11.0, 13.8), 1.9, 0.4)
        top_hat("green", "gold", 9.0, 5.0)


def wall_hand(pose, eyes):
    """Nell, who works at the pumps below the wall: a yellow oilskin and a hat against drips."""
    legs(pose, "straw", "iron")
    chest(pose, "straw", 5.0)
    low = pose["sink"]
    frustum("straw", 7.0, 5.2, 7.0, (0, -0.2, 1.6 - low), flat=0.88)
    for up in (4.4, 7.4, 10.2):
        ball("iron", (0.8, 0.6, 0.8), (0, 5.4, up - low))
    arms(pose, "straw", "skin", 2.1)
    with head(pose):
        skull()
        face(eyes)
        ball("ginger", (7.8, 7.0, 6.6), (0, -1.8, 17.8))
        for side in (-1, 1):
            limb("ginger", (side * 6.6, 1.0, 16.4), (side * 6.2, 1.6, 10.6), 1.7)
        brim = frustum("straw", 10.4, 8.6, 1.6, (0, -1.4, 20.6))
        brim.rotation_euler.x = 0.18
        ball("straw", (7.4, 7.0, 5.0), (0, -1.2, 22.4))


def salvager(pose, eyes):
    """Mrs Flott, who sells what has fallen off ships: three coats at once and a spyglass."""
    skirt(pose, "leather", "gold", 7.0)
    low = pose["sink"]
    frustum("green", 6.6, 4.9, 6.0, (0, -0.4, 4.0 - low), flat=0.86)
    block("red", (3.0, 1.4, 7.0), (0, 4.2, 7.8 - low), (-12, 0, 0))
    arms(pose, "green", "skin", 2.2)
    side, front, up = pose["hands"][1]
    rod("gold", (side - 0.6, front + 1.0, up), (side + 1.2, front + 6.4, up + 3.6), 1.5, 2.1)
    with head(pose):
        skull()
        face(eyes)
        ball("white", (8.0, 7.2, 6.8), (0, -1.8, 18.2))
        ball("white", (4.0, 3.6, 3.4), (0, -5.0, 24.4))
        frustum("red", 7.8, 7.7, 2.2, (0, -0.4, 19.6), flat=0.96)
        for at in (-1, 1):
            ball("gold", (1.3, 1.3, 1.7), (at * 7.5, 1.4, 13.4))


def publican(pose, eyes):
    """Mister Bilge, who keeps the inn and has never been dry: a striped shirt and an apron."""
    legs(pose, "blue", "leather")
    chest(pose, "white", 5.4)
    low = pose["sink"]
    for up in (5.2, 8.0, 10.8):
        frustum("red", 5.8 - (up - 5) * 0.16, 5.7 - (up - 5) * 0.16, 1.2, (0, 0, up - low), flat=0.87)
    apron(pose, 6.6)
    arms(pose, "white", "skin", 2.2)
    with head(pose):
        skull()
        face(eyes)
        ball("hair", (7.6, 6.2, 4.6), (0, -2.6, 16.6))
        rod("hair", (0, 6.6, 12.8), (0, 5.6, 8.4), 4.0, 1.4)
        ball("blue", (7.5, 7.0, 4.4), (0, -0.8, 21.2))
        ball("red", (1.6, 1.6, 1.6), (0, -0.8, 26.0))


def cormorant(pose, eyes):
    """Cormorant, a cousin of Rook: the same hat and the same smile, in black and white."""
    legs(pose, "iron", "leather")
    chest(pose, "iron")
    low = pose["sink"]
    frustum("iron", 6.2, 4.8, 4.6, (0, -0.5, 2.8 - low), flat=0.84)
    block("white", (3.4, 1.4, 6.6), (0, 3.8, 8.8 - low), (-12, 0, 0))
    ball("gold", (2.2, 1.0, 1.2), (0, 4.6, 11.2 - low))
    arms(pose, "iron", "white")
    with head(pose):
        skull()
        face(eyes, cheeks=False)
        ball("hair", (7.8, 7.0, 6.6), (0, -1.8, 17.6))
        for side in (-1, 1):
            rod("hair", (side * 0.6, 7.0, 13.8), (side * 3.8, 6.4, 14.8), 0.9, 0.5)
        rod("gold", (0, 6.4, 16.2), (0, 9.4, 14.8), 1.4, 0.3)
        frustum("iron", 10.6, 10.0, 1.2, (0, -0.4, 21.6))
        frustum("gold", 6.9, 6.8, 2.0, (0, -0.4, 22.6))
        frustum("iron", 6.7, 7.2, 5.4, (0, -0.4, 24.2))


def harbourmaster(pose, eyes):
    """The Harbourmaster: a coat of the fleet with much gold on it, and all four of her hats,
    one on top of the other."""
    legs(pose, "white", "leather")
    chest(pose, "blue", 4.8)
    low = pose["sink"]
    frustum("blue", 7.0, 4.9, 7.6, (0, -0.4, 1.6 - low), flat=0.84)
    block("white", (3.2, 1.4, 6.4), (0, 4.0, 8.8 - low), (-12, 0, 0))
    for side in (-1, 1):
        ball("gold", (2.9, 2.7, 1.4), (side * 4.9, 0, 12.4 - low))
        for up in (4.2, 6.8, 9.2):
            ball("gold", (0.7, 0.6, 0.7), (side * 2.6, 4.9, up - low))
    arms(pose, "blue", "white", 2.1)
    with head(pose):
        skull()
        face(eyes)
        ball("steel", (7.8, 7.0, 6.4), (0, -1.9, 17.4))
        for side in (-1, 1):
            ball("steel", (2.0, 2.4, 3.4), (side * 6.9, 0.8, 15.0))
        # Each is a little smaller than the one below, and none of them sits straight.
        for i, (look, band, wide) in enumerate((("blue", "gold", 8.6), ("red", "white", 7.2), ("green", "gold", 6.0), ("iron", "white", 4.8))):
            lean, up = (0.5, -0.6, 0.5, -0.3)[i], 20.0 + i * 2.0
            frustum(look, wide, wide - 0.4, 1.0, (lean, -0.6, up))
            frustum(band, wide * 0.72, wide * 0.7, 0.9, (lean, -0.6, up + 0.9))
            frustum(look, wide * 0.70, wide * 0.66, 1.4, (lean, -0.6, up + 1.7))


COSTUMES = {make.__name__: make for make in (vail, masked_vail, usher, masked_lady, masked_lord, wall_hand, salvager, publican, cormorant,
                                             harbourmaster)}
