"""The Pale Hand, for Blender's Python: see `costumes.py`. Each of them has a grey coat down
to the ground, and one white glove."""

from rig import POSES, arms, ball, block, face, frustum, head, limb, rod, scaled, skirt, skull


def coat(pose, hem=6.6, glove=0):
    """Buttoned up to the chin, with a white scarf; `glove` is the hand that has touched a
    flame."""
    skirt(pose, "iron", "iron", hem)
    low = pose["sink"]
    frustum("iron", 6.2, 5.0, 5.2, (0, 0, 6.0 - low), flat=0.9)
    for up in (4.0, 6.4, 8.8):
        ball("steel", (0.8, 0.6, 0.8), (0, 5.8 - up * 0.1, up - low))
    frustum("white", 5.4, 4.4, 2.4, (0, 0.2, 10.2 - low), flat=0.95)
    arms(pose, "iron", "leather", 2.1)
    ball("white", (2.6, 2.6, 2.6), pose["hands"][glove])


def collector(pose, eyes):
    """A Collector of the Pale Hand: a tall hat, and a book of receipts under the arm."""
    coat(pose)
    side, front, up = pose["hands"][1]
    block("red", (2.4, 4.6, 5.4), (side, front + 0.6, up + 0.6), bevel=0.4)
    with head(pose):
        under_the_hat(eyes, 4.4)


def under_the_hat(eyes, high):
    """His head, and a hat of some height."""
    skull()
    face(eyes, cheeks=False)
    ball("hair", (7.4, 6.8, 6.0), (0, -2.0, 18.0))
    frustum("iron", 9.4, 9.0, 1.4, (0, -0.6, 21.0))
    frustum("iron", 6.2, 6.6, high, (0, -0.8, 22.0))
    frustum("white", 6.5, 6.5, 1.5, (0, -0.8, 22.2))


def ilka(pose, eyes):
    """The youngest of them, in a coat for somebody of twice her size."""
    coat(pose, 7.2)
    low = pose["sink"]
    frustum("iron", 7.0, 5.6, 4.0, (0, 0, 8.0 - low), flat=0.95)
    with head(pose):
        skull()
        face(eyes)
        ball("blond", (7.7, 7.0, 6.8), (0, -1.6, 18.8))
        ball("blond", (4.8, 1.8, 1.8), (-0.8, 5.4, 21.4))
        for side in (-1, 1):
            limb("blond", (side * 7.2, -1.0, 17.0), (side * 9.6, -0.6, 11.4), 1.9)
            ball("red", (1.7, 1.7, 1.4), (side * 8.0, -0.8, 15.4))
    scaled((0.86,) * 3)


def collector_armed():
    """A Collector who has been refused. He does not like it either: the white hand is out,
    and the book is open."""
    pose = {"sink": 0.2, "head": (0, 0.8, 0), **POSES["brawl"]}
    pose["hands"] = ((-8.0, 7.4, 8.0), (6.6, 10.6, 10.6))
    coat(pose, 6.6, glove=1)
    with head(pose):
        under_the_hat(True, 6.4)
    for finger in (-1.7, 0, 1.7):
        rod("white", (6.6 + finger, 12.0, 11.0), (6.8 + finger * 1.5, 15.4, 12.0), 1.1, 0.7)
    for side in (-1, 1):
        block("pages", (4.4, 1.0, 5.6), (-7.6 + side * 2.3, 9.6, 10.0), (0, 0, side * -14), bevel=0.2)
    scaled((1.9,) * 3)


COSTUMES = {make.__name__: make for make in (collector, ilka)}
BODIES = {"collector_armed": collector_armed}
