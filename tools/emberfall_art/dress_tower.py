"""Those who live under the ice, for Blender's Python: Eira, and Tace, who dusts; and the
Sweepers and Mister Vail as one fights them. See `costumes.py`, `dress_hand.py`, and
`dress_low.py`, where Mister Vail is dressed."""

from dress_hand import coat
from dress_low import top_hat, vail
from rig import POSES, arms, ball, block, face, frustum, group, head, limb, rod, scaled, skirt, skull


def eira(pose, eyes, hand="white"):
    """Twelve years old, for three hundred years: a blue dress, hair like frost, and one hand
    that has gone white, as it holds another one."""
    pose = {**pose, "hands": ((-6.4, 3.0, 8.6), pose["hands"][1])}
    skirt(pose, "blue", "white", 6.0)
    low = pose["sink"]
    frustum("white", 3.9, 3.7, 1.2, (0, 0, 8.2 - low), flat=0.9)
    arms(pose, "blue", "skin", 1.6)
    ball(hand, (2.2, 2.2, 2.2), pose["hands"][0])
    with head(pose):
        skull()
        face(eyes, cheeks=False)
        ball("steel", (7.9, 7.0, 7.0), (0, -1.8, 18.6))
        ball("steel", (5.4, 2.0, 1.9), (0.6, 5.2, 21.6))
        # It has not been cut since then.
        for side in (-1, 1):
            limb("steel", (side * 6.6, -1.6, 17.0), (side * 7.0, -2.2, 6.4), 2.3)
        limb("steel", (0, -5.4, 17.0), (0, -4.6, 5.0), 4.0)
        frustum("blue", 8.0, 7.8, 1.1, (0, -1.4, 21.2))
    scaled((0.88,) * 3)


def broom(hand, lean=0.0):
    """A broom that stands on the ground before a hand."""
    side, front, up = hand
    rod("wood", (side + lean, front + 1.4, 1.6), (side - lean, front + 0.4, up + 8.0), 0.8)
    frustum("straw", 3.6, 1.5, 4.6, (side + lean, front + 1.4, 0.2), flat=0.6)
    frustum("red", 1.8, 1.7, 1.0, (side + lean, front + 1.4, 4.6), flat=0.6)


def tace(pose, eyes):
    """An old man in the grey coat of the Hand, with a scarf over his mouth, a cap, and a broom."""
    coat(pose, 6.2)
    low = pose["sink"]
    frustum("blue", 5.7, 5.2, 3.6, (0, 0.2, 9.6 - low), flat=0.95)
    broom(pose["hands"][1])
    with head(pose):
        skull()
        face(eyes, cheeks=False)
        ball("steel", (7.5, 6.6, 5.4), (0, -2.2, 17.4))
        for side in (-1, 1):
            limb("white", (side * 1.8, 6.6, 19.6), (side * 4.6, 5.8, 19.2), 0.8)
        frustum("blue", 6.6, 6.0, 3.4, (0, 2.0, 9.8), flat=0.9)
        frustum("iron", 7.9, 6.2, 4.6, (0, -1.0, 20.6))
        ball("iron", (6.2, 5.8, 2.6), (0, -1.0, 25.0))


def sweeper():
    """A coat with a broom. Nobody is in it."""
    pose = {"sink": 0.2, "head": (0, 1.6, -0.6), **POSES["brawl"]}
    pose["hands"] = ((-6.4, 8.0, 9.6), (5.6, 8.6, 6.6))
    coat(pose, 7.0)
    rod("wood", (-9.4, 8.6, 13.4), (12.6, 11.6, 3.4), 0.9)
    rod("straw", (11.6, 11.4, 3.8), (17.6, 12.4, 0.8), 1.6, 4.4)
    rod("red", (10.8, 11.2, 4.2), (12.4, 11.6, 3.4), 1.9)
    with head(pose):
        # The collar stands up, and above it the hat hangs over nothing.
        frustum("iron", 5.0, 7.0, 6.0, (0, 0, 10.4))
        ball("eye", (5.8, 5.6, 3.6), (0, 0.6, 16.6))
        for side in (-1, 1):
            ball("glint", (1.1, 0.8, 0.8), (side * 2.4, 6.0, 17.2))
        top_hat("iron", "blue", 9.6, 5.6)
    scaled((1.9,) * 3)


def vail_armed():
    """Mister Vail insists. He holds the book open before him, and one finger up."""
    pose = {"sink": 0.0, "head": (0, 0.6, 0), **POSES["brawl"]}
    pose["hands"] = ((-7.4, 6.8, 15.4), (6.0, 8.4, 9.0))
    vail(pose, True)
    rod("white", (-7.4, 7.0, 16.0), (-7.8, 7.4, 20.6), 0.9, 0.7)
    with group((0.4, 0, -4.4), (6, 10, 10), (0, 0, -16)):
        block("red", (13.6, 1.4, 9.4), (5.6, 10.4, 11.6), (-26, 0, 0), bevel=0.3)
        for side in (-1, 1):
            block("white", (5.8, 1.2, 8.0), (5.6 + side * 3.0, 11.4, 12.0), (-26, 0, side * -10), bevel=0.2)
            for line in (-2, 0, 2):
                block("iron", (3.8, 0.8, 0.6), (5.6 + side * 3.0, 12.2, 12.4 + line), (-26, 0, side * -10), bevel=0)
    scaled((1.9,) * 3)


COSTUMES = {make.__name__: make for make in (eira, tace)}
BODIES = {"sweeper": sweeper, "vail_armed": vail_armed}
