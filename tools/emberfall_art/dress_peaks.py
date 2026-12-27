"""Red Marn, who leads the bandits in the mountains, for Blender's Python: see `costumes.py`.

It also has the monsters of the peaks, which need nothing of `beasts.py` but eyes and teeth.
"""

from rig import POSES, arms, ball, block, chest, face, frustum, group, head, legs, limb, rod, scaled, skull, web


def chief(pose, eyes):
    """A big woman with a red mane, a collar of fur and more gold than she needs."""
    legs(pose, "leather", "iron")
    chest(pose, "leather", 5.4)
    low = pose["sink"]
    frustum("red", 7.0, 5.6, 4.4, (0, -0.4, 3.0 - low), flat=0.84)
    frustum("leather", 6.2, 6.1, 2.0, (0, 0, 6.0 - low), flat=0.88)
    ball("gold", (2.4, 1.4, 2.2), (0, 5.4, 6.8 - low))
    arms(pose, "skin", "leather", 2.3)
    # Fur on the shoulders, and a chain.
    for side in (-1, 1):
        ball("white", (3.6, 3.6, 2.4), (side * 4.9, 0, 11.8 - low))
        rod("gold", (side * 3.4, 3.8, 11.0 - low), (0, 5.0, 8.8 - low), 0.7)
    side, front, up = pose["head"]
    with group((side, front, up - low), (0, 0, 11)):
        chief_head(eyes)


def chief_head(eyes):
    skull()
    face(eyes, cheeks=False)
    # The mane stands off to all sides, and falls down the back.
    ball("ginger", (8.6, 7.4, 7.6), (0, -2.4, 19.2))
    for side in (-1, 1):
        for up, out, r in ((22.6, 7.2, 3.4), (18.0, 8.8, 3.5), (13.4, 8.6, 3.2), (9.6, 7.2, 2.6)):
            ball("ginger", (r, 3.4, r), (side * out, -1.6, up))
        rod("eye", (side * 1.6, 6.7, 19.4), (side * 4.8, 6.2, 20.6), 0.6)
        ball("gold", (1.3, 1.2, 1.6), (side * 7.3, 2.2, 13.0))
    ball("ginger", (7.6, 3.6, 8.4), (0, -6.0, 13.0))
    for side, up in ((-4.6, 22.8), (-1.2, 24.2), (2.6, 23.6)):
        ball("ginger", (2.8, 2.2, 2.4), (side, 4.2, up))
    # A cloth would only hide the hair: a band of gold is enough.
    frustum("gold", 8.1, 7.9, 1.4, (0, -1.2, 21.2)).rotation_euler.x = 0.16


def halvard(pose, eyes):
    """The hermit, who painted a white hand: a tall man in a coat of patches, with the hair
    of his son gone grey, and paint on one glove."""
    legs(pose, "iron", "leather")
    chest(pose, "wood")
    low = pose["sink"]
    frustum("wood", 6.4, 4.8, 7.4 - low, (0, -0.3, 1.8), flat=0.86)
    block("green", (3.0, 1.2, 3.0), (-2.6, 4.2, 5.6 - low), (0, 8, 0))
    block("leather", (2.6, 1.2, 2.6), (2.8, 4.4, 8.4 - low), (0, -6, 0))
    arms(pose, "wood", "leather")
    side, front, up = pose["hands"][1]
    ball("white", (2.6, 2.6, 2.6), (side, front, up))
    for step in range(-3, 4):
        ball("green", (2.0, 2.2, 1.6), (step * 1.6, 2.6 - abs(step) * 0.7, 12.4 - low))
    with head(pose):
        skull()
        face(eyes, cheeks=False)
        ball("steel", (8.2, 7.4, 7.0), (0, -1.9, 18.4))
        for side in (-1, 1):
            ball("steel", (2.2, 3.0, 5.4), (side * 6.9, 0.6, 14.4))
        for side, up in ((-4.4, 22.6), (-0.6, 23.8), (3.2, 23.0)):
            ball("steel", (2.7, 2.2, 2.2), (side, 4.0, up))
        ball("steel", (5.4, 2.6, 4.2), (0, 4.8, 9.8))
        ball("skin", (1.8, 1.0, 0.9), (0, 6.6, 13.2))


def great_axe(low, high):
    """An axe as long as its owner, held upright in two fists, with its blades to both
    sides as we see them."""
    side, front, up = low
    x, y, top = high[0], high[1], 26.0
    rod("wood", (side, front, up - 7.0), (x, y, top + 4.0), 1.0)
    ball("gold", (1.7, 1.7, 1.7), (side, front, up - 7.0))
    for way in (-1, 1):
        # The ends of a blade are farther out than its middle.
        for down in (-3.6, 0, 3.6):
            rod("steel", (x, y, top), (x + way * 5.4, y + way * 3.9, top + down * 1.5), 1.6, 1.5)
        rod("steel", (x + way * 5.2, y + way * 3.8, top - 5.6), (x + way * 5.2, y + way * 3.8, top + 5.6), 1.1)
    ball("gold", (2.0, 1.8, 2.2), (x, y + 0.6, top))


def chief_armed():
    """Red Marn as she earns her living."""
    pose = {"sink": 0.4, "head": (0, 0.6, 0), **POSES["brawl"]}
    pose["hands"] = ((6.6, 9.4, 7.4), (7.6, 10.4, 14.4))
    chief(pose, True)
    great_axe(*pose["hands"])
    scaled((1.9,) * 3)


def harpy():
    """Half a woman, half a bird of prey, and all of it in a bad mood."""
    ball("night", (8.0, 7.6, 9.4), (0, 0, 16.0))
    ball("fur", (5.4, 4.0, 6.6), (0, 4.6, 16.6))
    for side in (-1, 1):
        harpy_wing(side)
        limb("night", (side * 3.6, 0.6, 9.0), (side * 4.4, 2.0, 5.4), 2.4)
        for toe in (-1.8, 0.2, 2.2):
            rod("glare", (side * 4.4 + toe * 0.5, 2.0, 4.0), (side * 4.6 + toe, 6.4, 0.4), 1.2, 0.2)
        rod("glare", (side * 4.4, 1.6, 4.0), (side * 4.4, -2.2, 0.6), 1.1, 0.2)
    # The feathers of the tail.
    for side in (-4.4, 0, 4.4):
        rod("web", (side * 0.4, -5.0, 11.0), (side, -13.0, 3.0), 2.4, 1.4)
    with group((0, 1.4, 1.0)):
        harpy_head()


def harpy_wing(side):
    """Three rows of feathers that hang from an arm."""
    root, joint, tip = (side * 6.0, -1.6, 21.0), (side * 15.0, -3.4, 34.0), (side * 27.0, -5.0, 30.0)
    for step in range(9):
        part = step / 8
        a, b = (root, joint) if part < 0.5 else (joint, tip)
        share = part * 2 % 1 if part < 1 else 1
        at = tuple(p + (q - p) * share for p, q in zip(a, b))
        long = 15 - 5 * abs(part - 0.6)
        end = (at[0] + side * (1.0 + 4.6 * part), at[1] - 1.0, at[2] - long)
        rod("web" if step % 2 else "night", at, end, 2.7, 0.9)
        rod("night", (at[0], at[1] + 1.4, at[2]), (at[0] + side * 1.2, at[1] + 1.2, at[2] - long * 0.45), 2.4, 1.2)
    web("web", [root, joint, (side * 17.0, -3.6, 20.0)])
    limb("night", root, joint, 2.2)
    limb("night", joint, tip, 1.8)


def harpy_head():
    ball("fur", (7.2, 6.6, 6.8), (0, 3.0, 29.0))
    # Hair like a crest, that stands up in anger.
    ball("mane", (7.8, 6.2, 6.4), (0, 0.6, 31.0))
    for side, up, lean in ((-6.4, 38.0, -4), (-2.4, 41.0, -2), (2.4, 41.0, 2), (6.4, 38.0, 4)):
        rod("mane", (side * 0.8, 0.6, 33.0), (side + lean * 0.6, -3.4, up), 3.2, 0.4)
    for side in (-1, 1):
        limb("mane", (side * 6.6, 0.4, 30.0), (side * 8.0, -0.6, 22.0), 2.2)
        ball("glare", (2.1, 1.1, 2.4), (side * 3.2, 8.4, 29.4))
        ball("eye", (1.0, 0.8, 1.6), (side * 3.0, 9.3, 29.2))
        block("eye", (4.8, 1.0, 1.4), (side * 3.4, 8.9, 32.2), (0, side * -24, 0), 0.3)
    rod("glare", (0, 8.6, 26.4), (0, 13.4, 24.6), 2.0, 0.3)


COSTUMES = {"chief": chief, "halvard": halvard}
BODIES = {"chief_armed": chief_armed, "harpy": harpy}
