"""The monsters of the open land, for Blender's Python: small bodies, large heads.

Places are those of `rig.py`. They look south, and are turned to the right later.
"""

from rig import ball, block, group, limb, rod, web


def eyes(apart, front, up, size=1.0, angry=True):
    """Two large eyes that glow, under a brow that comes down in the middle."""
    for side in (-1, 1):
        x = side * apart
        ball("glare", (2.3 * size, 1.2, 2.6 * size), (x, front, up))
        ball("eye", (1.1 * size, 0.9, 1.7 * size), (x + 0.3, front + 1.0, up - 0.2))
        if angry:
            block("eye", (5.0 * size, 1.2, 1.4 * size), (x, front + 0.5, up + 2.5 * size), (0, side * -24, 0), 0.3)


def fangs(places, long, thick=1.0):
    """Teeth that point down from places."""
    for side, front, up in places:
        rod("fang", (side, front, up), (side, front, up - long), thick, 0.25)


def slime():
    """A drop of jelly with a grin."""
    ball("jelly", (20, 15, 11.5), (0, 0, 10.5))
    ball("jelly", (15, 12, 12), (0, 0, 16.5))
    ball("jelly", (9.5, 8, 8.5), (0, 0, 24.0))
    rod("jelly", (0, 0, 27.6), (2.6, -1, 36.6), 6.6, 0.8)
    for side in (-1, 1):
        ball("jelly", (6, 5, 4.4), (side * 15, 6, 4.4))
    # The sun on wet jelly.
    ball("gleam", (2.6, 1.4, 3.6), (-9.4, 8.6, 22.0))
    ball("gleam", (1.4, 1.0, 1.4), (-6.0, 7.6, 28.0))
    for side in (-1, 1):
        ball("fang", (3.6, 1.6, 4.4), (side * 6.4, 11.6, 16.4))
        ball("eye", (1.7, 1.2, 2.7), (side * 5.8, 13.0, 15.8))
        block("eye", (7.0, 1.6, 1.6), (side * 6.6, 12.4, 21.4), (0, side * -20, 0), 0.4)
    ball("eye", (6.6, 2.0, 2.6), (0, 13.8, 7.6))
    fangs(((-3.4, 15.6, 9.8), (3.4, 15.6, 9.8)), 3.4, 1.3)


def bat():
    """A ball of fur with wide wings and large ears."""
    with group((0, 0, 4)):
        ball("night", (9.6, 8.6, 9.2), (0, 0, 15.6))
        for side in (-1, 1):
            rod("night", (side * 5.4, -0.6, 21.4), (side * 8.6, -1.4, 32.4), 4.0, 0.5)
            rod("web", (side * 5.7, 2.4, 22.6), (side * 8.0, 1.0, 29.6), 2.2, 0.3)
            rod("night", (side * 3.4, 1.0, 8.4), (side * 3.8, 2.0, 3.8), 1.5, 1.1)
            ball("night", (2.1, 2.6, 1.3), (side * 3.8, 2.6, 3.2))
            bat_wing(side)
        eyes(4.1, 7.0, 17.6, 1.05)
        ball("eye", (4.7, 1.8, 2.8), (0, 7.2, 11.0))
        fangs(((-2.9, 8.8, 13.0), (2.9, 8.8, 13.0)), 4.0, 1.2)


def bat_wing(side):
    """Skin between an arm and three fingers."""
    root, joint = (side * 7.0, -2.0, 18.0), (side * 14.6, -3.0, 29.4)
    tips = [(side * 25.6, -4.0, 23.0), (side * 22.6, -4.0, 9.8), (side * 14.6, -3.4, 5.0), (side * 7.4, -2.0, 9.4)]
    for tip, after in zip(tips, tips[1:]):
        # The hem is drawn in between two fingers.
        hem = tuple((a + b) / 2 + (c - (a + b) / 2) * 0.24 for a, b, c in zip(tip, after, joint))
        web("web", [joint, tip, hem])
        web("web", [joint, hem, after])
    web("web", [joint, tips[-1], root])
    limb("night", root, joint, 1.5)
    for tip in tips[:-1]:
        rod("night", joint, tip, 1.2, 0.5)
    rod("fang", joint, (side * 15.4, -3.0, 33.4), 1.1, 0.2)


def wolf():
    """A wolf with a large head, and its hair on end."""
    ball("fur", (7.4, 13.5, 7.4), (0, -3, 15.4))
    ball("fur", (8.2, 8.0, 8.4), (0, 6, 17.4))
    for side in (-1, 1):
        limb("fur", (side * 4.6, 8.0, 13.0), (side * 5.2, 9.4, 3.4), 2.7)
        ball("mane", (3.2, 4.0, 2.1), (side * 5.2, 10.6, 2.0))
        ball("fur", (3.6, 5.2, 5.6), (side * 5.2, -12.0, 12.4))
        limb("fur", (side * 5.4, -13.4, 9.6), (side * 5.4, -14.0, 3.4), 2.2)
        ball("mane", (3.0, 4.0, 2.1), (side * 5.4, -12.6, 2.0))
    # A bushy tail, and hair along the back.
    for at, thick in (((0, -17.0, 19.0), 3.2), ((0, -21.6, 23.4), 4.2), ((0, -24.0, 29.0), 4.4)):
        ball("fur", (thick, thick, thick * 1.2), at)
    rod("mane", (0, -24.0, 31.0), (0, -22.6, 39.0), 3.9, 0.4)
    for step in range(6):
        y = 2.0 - step * 3.4
        rod("mane", (0, y, 21.4 - step * 0.2), (0, y - 5.0, 28.4 - step * 0.9), 3.4, 0.3)
    with group((0, 4, 3)):
        wolf_head()


def wolf_head():
    ball("fur", (9.4, 8.6, 8.8), (0, 13.4, 24.4))
    for side in (-1, 1):
        rod("mane", (side * 8.0, 9.6, 22.4), (side * 13.4, 3.4, 17.6), 5.0, 0.4)
        rod("mane", (side * 7.4, 8.6, 27.4), (side * 12.4, 2.0, 27.4), 4.4, 0.4)
        rod("fur", (side * 5.6, 11.6, 30.6), (side * 7.6, 9.8, 40.0), 3.7, 0.4)
        rod("mane", (side * 5.8, 13.4, 31.4), (side * 7.3, 11.6, 37.6), 2.1, 0.3)
    # The muzzle, open, with the nose at its end.
    ball("fur", (5.0, 7.2, 3.7), (0, 22.0, 22.6))
    ball("eye", (3.9, 6.4, 2.8), (0, 21.6, 18.6))
    ball("fur", (4.0, 6.2, 1.8), (0, 20.4, 16.0))
    ball("eye", (2.3, 1.9, 1.8), (0, 28.6, 24.6))
    for side in (-1, 1):
        fangs([(side * 3.1, front, 20.6) for front in (26.4, 22.4, 18.6)], 3.2, 1.1)
    eyes(4.5, 20.4, 28.0, 1.05)


def flame(name, at, wide, high, lean=0.0, flat=0.8):
    """A tongue of fire: round below, and a tip that leans to a side."""
    side, front, up = at
    ball(name, (wide, wide * flat, wide * 0.95), (side, front, up + wide * 0.9))
    last = (side, front, up + wide * 1.25)
    for step in (1, 2, 3):
        part = step / 3
        after = (side + lean * part ** 2, front, up + wide * 1.25 + (high - wide * 1.25) * part)
        thin = [0.93, 0.66, 0.36, 0.04]
        rod(name, last, after, wide * thin[step - 1], wide * thin[step])
        last = after


def wisp():
    """A spirit of fire with an old grudge. Each colour lies before the last."""
    for name, front, tongues in (
        ("wrath", 0, ((0, 0, 16.5, 50, 5), (-13, 5, 7, 30, -5), (13, 6, 7, 32, 6))),
        ("blaze", 5, ((0, 1.6, 14.5, 43, 4), (-11.4, 7, 5, 23, -3), (11.6, 8, 5, 25, 4))),
        ("flare", 11, ((0, 3, 12.0, 34, 3),)),
        ("heart", 17, ((0, 4.6, 9.4, 26, 2),)),
        ("core", 23, ((0, 7, 6.0, 17, 1),)),
    ):
        for side, up, wide, high, lean in tongues:
            flame(name, (side, front, up), wide, high, lean, 0.4)
    for side in (-1, 1):
        ball("eye", (2.9, 1.6, 3.9), (side * 5.0, 27, 19.0))
        ball("fang", (1.0, 0.8, 1.3), (side * 5.0 - 0.8, 29, 20.2))
        block("wrath", (8.0, 1.6, 2.0), (side * 5.4, 28, 24.4), (0, side * -24, 0), 0.4)
    ball("eye", (5.4, 1.6, 2.5), (0, 27, 11.0))
    fangs(((-2.6, 29, 13.0), (2.6, 29, 13.0)), 3.0, 1.1)


BODIES = {make.__name__: make for make in (slime, bat, wolf, wisp)}
