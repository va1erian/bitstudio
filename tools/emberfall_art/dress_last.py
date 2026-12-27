"""Eira at the end, for Blender's Python: with her book, and without it. She is larger there
than in an area, and holds a finger of the Lender with the hand that has gone white. After it
she has soup, and Mister Vail has a light."""

from costumes import head
from dress_low import vail
from dress_tower import eira
from rig import ball, block, frustum, group, scaled


def eira_reads():
    """She reads aloud what is owed."""
    pose = {"sink": 0.0, "head": (0, 0.8, -0.4), "feet": ((-2.5, 0.4, 0), (2.5, 0.4, 0)), "hands": ((-7.6, 2.0, 9.0), (5.0, 7.0, 9.4))}
    eira(pose, True)
    with group((0.6, 0, -1.6), (5, 8, 9), (0, 0, -10)):
        block("red", (12.6, 1.2, 8.8), (4.6, 8.8, 9.6), (-34, 0, 0), bevel=0.3)
        for side in (-1, 1):
            block("white", (5.4, 1.0, 7.4), (4.6 + side * 2.8, 9.6, 10.0), (-34, 0, side * -10), bevel=0.2)
            for line in (-2, 0, 2):
                block("iron", (3.6, 0.7, 0.5), (4.6 + side * 2.8, 10.3, 10.4 + line), (-34, 0, side * -10), bevel=0)
    scaled((1.6,) * 3)


def eira_waits():
    """The same without it, looking up at her."""
    pose = {"sink": 0.0, "head": (0, -1.2, 0.4), "feet": ((-2.5, 0.4, 0), (2.5, 0.4, 0)), "hands": ((-7.6, 2.0, 9.0), (4.6, 5.6, 11.0))}
    eira(pose, True)
    scaled((1.6,) * 3)


def eira_eats(pose, eyes):
    """At the inn, with a bowl in both hands, and both of them warm."""
    eira(pose, eyes, "skin")
    with group((0, 0, 0), (0, 0, 0), (0, 0, 0)):
        frustum("red", 2.4, 4.4, 3.2, (0, 7.4, 8.2))
        frustum("straw", 3.6, 3.6, 0.6, (0, 7.4, 11.0))
        for side in (-1, 1):
            ball("skin", (1.8, 1.8, 1.8), (side * 4.4, 7.6, 9.6))


def vail_smokes(pose, eyes):
    """Without the glove, and the pipe burns."""
    vail(pose, eyes, "skin")
    with head(pose):
        ball("gold", (1.3, 1.3, 0.9), (4.8, 9.8, 13.8))


COSTUMES = {make.__name__: make for make in (eira_eats, vail_smokes)}
BODIES = {make.__name__: make for make in (eira_reads, eira_waits)}
