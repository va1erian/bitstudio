"""The colours of Emberfall while its flame is out.

The sun is pale, and nothing in the streets has a colour worth the name; only behind the windows
and in the lamps there is a light, which warms nobody. As in `moonlight.py`, each colour of the
city has one of its own here, so both pictures share their tiles. They were computed: half the
colour, a little blue, and then the nearest that a Mega Drive can tell from all others.
"""

import numpy as np

PALLID = {
    "wan-g0": (17, 32, 44),
    "wan-g1": (28, 58, 58),
    "wan-g2": (50, 88, 71),
    "wan-g3": (78, 119, 89),
    "wan-g4": (109, 147, 110),
    "wan-g5": (150, 179, 144),
    "wan-t0": (53, 52, 87),
    "wan-t1": (87, 87, 52),
    "wan-p1": (106, 104, 103),
    "wan-p2": (141, 137, 131),
    "wan-p3": (170, 171, 169),
    "wan-fw": (199, 222, 244),
    "wan-w1": (52, 87, 144),
    "wan-w2": (65, 104, 155),
    "wan-w3": (109, 152, 198),
    "wan-ink": (13, 12, 21),
    "wan-r0": (87, 52, 52),
    "wan-r1": (87, 52, 87),
    "wan-r2": (144, 87, 87),
    "wan-r3": (159, 132, 124),
    "wan-s1": (52, 87, 116),
    "wan-s2": (97, 108, 133),
    "wan-s3": (131, 145, 170),
    "wan-s4": (167, 184, 205),
    # Behind the windows.
    "wan-lamp": (254, 206, 118),
}
# The darkest of the roofs is on hardly any tile, and leaves its place to the lamps.
LEFT_OUT = {"r0": "r1"}


def pallid(palette):
    """A palette as it is while the flame is out."""
    names = [f"wan-{name}" for name in palette.split() if name not in LEFT_OUT]
    return " ".join(names + ["wan-lamp"] * (len(names) < 15))


def is_lit(count):
    """Whether a tile, of whose colours these are the numbers of dots, is of a window or a lamp.

    Their light has the colour of the roofs. Around it is wood, or iron without anything red.
    """
    iron = count["s1"] + count["s2"] + count["s3"]
    wood = count["p1"] + count["t1"]
    return count["r3"] >= 7 and (wood >= 19 or iron >= 8 and not count["r2"])


def pale(picture, index):
    """A painting of the day as it is while the flame is out."""
    out = picture.copy()
    for name, number in index.items():
        if f"wan-{name}" in index:
            out[picture == number] = index[f"wan-{LEFT_OUT.get(name, name)}"]
    for y in range(0, picture.shape[0], 8):
        for x in range(0, picture.shape[1], 8):
            part = slice(y, y + 8), slice(x, x + 8)
            dots = np.bincount(picture[part].ravel(), minlength=len(index) + 1)
            if is_lit({name: dots[number] for name, number in index.items()}):
                out[part][picture[part] == index["r3"]] = index["wan-lamp"]
    return out
