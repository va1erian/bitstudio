"""The heroes in a fight, facing left with a weapon in hand."""

import numpy as np

import heads
from bodies import CUTS, LEGS
from core import INDEX, blank, grid, outline, paste
from people import CLOTHES, drawing
from relief import lit

SIZE = 32

KNEELING = """
......kkEEEEFFFFkk......
.....kEEEEkFFFFFFFk.....
....kEEEkkkFFFFkkPPk....
....kOOk..kkkkkkkPPk....
....kkkk........kkkk....
""".strip("\n").split("\n")

BRACED = """
.......kEEEEFFFFk.......
......kEEEEkkFFFFk......
......kEEEk..kFFFk......
.....kOOOk....kPPPk.....
.....kOOOPk...kPPPPk....
.....kkkkkk...kkkkkk....
""".strip("\n").split("\n")


def clothes(who, pose):
    """The body of a pose: from the shoulders down, 24 wide."""
    cut, colors = CLOTHES[who]
    parts = CUTS[cut]
    key = {**heads.KEY, "Y": "gold", "n": "tan", **colors}
    arm = "other" if pose == "ready" else "step"
    rows = parts.get(("side", arm), parts["side", "step"]).strip("\n").split("\n")
    if pose == "kneel":
        rows = rows[:10] + KNEELING if len(rows) == 10 else rows[:10] + rows[13:]
    elif len(rows) == 10:
        rows = rows + (LEGS["side", "step"].strip("\n").split("\n") if pose == "strike" else BRACED)
    return grid(rows, key)


def line(out, start, end, color, width=1):
    """A straight line of square dots."""
    (x0, y0), (x1, y1) = start, end
    steps = max(abs(x1 - x0), abs(y1 - y0), 1)
    for step in range(steps + 1):
        x = round(x0 + (x1 - x0) * step / steps)
        y = round(y0 + (y1 - y0) * step / steps)
        if 0 <= x < out.shape[1] and 0 <= y < out.shape[0]:
            out[y, x : x + width] = INDEX[color]


def sword(hand, tip):
    """A blade from the hand to its tip, with a golden guard."""
    out = blank(SIZE, SIZE)
    (x0, y0), (x1, y1) = hand, tip
    level = abs(x1 - x0) > abs(y1 - y0)
    line(out, hand, tip, "white")
    side = (0, 1) if level else (1, 0)
    line(out, (x0 + side[0], y0 + side[1]), (x1 + side[0], y1 + side[1]), "steel")
    for step in (-2, -1, 0, 1, 2, 3):
        x, y = (x0, y0 + step) if level else (x0 + step, y0)
        if 0 <= x < SIZE and 0 <= y < SIZE:
            out[y, x] = INDEX["gold"]
    return outline(out, "iron")


def staff(top, foot):
    """A staff with a blue stone."""
    out = blank(SIZE, SIZE)
    line(out, top, foot, "brown", 2)
    x, y = top
    paste(out, grid([".yy.", "ywuy", "yuUy", ".yy."], heads.KEY), x - 1, y - 2)
    return outline(out, "dark")


def bow(x, y, pulled):
    """A bow seen from the side, perhaps with an arrow on its string."""
    out = blank(SIZE, SIZE)
    for step in range(-9, 10):
        bend = round(5 * (step / 9) ** 2)
        out[y + step, x + bend] = INDEX["brown"]
        out[y + step, x + bend + 1] = INDEX["gold" if abs(step) < 2 else "tan"]
    outline(out, "dark")
    back = 11 if pulled else 6
    line(out, (x + 6, y - 9), (x + back, y), "white")
    line(out, (x + 6, y + 9), (x + back, y), "white")
    if pulled:
        line(out, (x - 5, y), (x + back, y), "steel")
        out[y - 1 : y + 2, x - 4] = INDEX["white"]
    return out


# For each pose: how far the head and the body lean, and the weapon of each.
LEAN = {"idle": (0, 0), "ready": (2, 0), "strike": (-1, 1), "cast": (1, 0), "kneel": (-1, 5)}

WEAPONS = {
    "knight": {
        "idle": lambda: sword((9, 22), (2, 9)),
        "ready": lambda: sword((26, 21), (29, 5)),
        "strike": lambda: sword((9, 22), (0, 20)),
        "cast": lambda: sword((9, 21), (8, 5)),
        "kneel": lambda: sword((8, 25), (3, 30)),
    },
    "ranger": {
        "idle": lambda: bow(4, 21, False),
        "ready": lambda: bow(5, 20, True),
        "strike": lambda: bow(4, 20, False),
        "cast": lambda: bow(4, 18, False),
        "kneel": lambda: bow(3, 22, False),
    },
    "mage": {
        "idle": lambda: staff((7, 7), (8, 30)),
        "ready": lambda: staff((27, 6), (24, 28)),
        "strike": lambda: staff((2, 14), (12, 25)),
        "cast": lambda: staff((6, 3), (9, 25)),
        "kneel": lambda: staff((4, 12), (7, 30)),
    },
}


def fighter(who, pose):
    """A hero in a pose, 32 by 32."""
    if pose == "fallen":
        return fallen(who)
    out, hero = blank(SIZE, SIZE), blank(SIZE, SIZE)
    dx, dy = LEAN[pose]
    top = 32 - len(clothes(who, pose))
    weapon = WEAPONS[who][pose]()
    in_front = who != "ranger" or pose != "ready"
    if pose == "ready" or not in_front:
        paste(out, weapon, 0, 0)
    paste(hero, clothes(who, pose), 6, top)
    paste(hero, heads.head(who, 2), 9 + dx, top - 16 + (dy if pose != "kneel" else 1))
    paste(out, lit(hero), 0, 0)
    if pose != "ready" and in_front:
        paste(out, weapon, 0, 0)
        hand = grid(["ss", "sm"], heads.KEY)
        grip = {"idle": (10, 22), "strike": (10, 22), "cast": (9, 20), "kneel": (9, 24)}[pose]
        paste(out, outline(np.pad(hand, 1), "brown"), grip[0] - 1, grip[1] - 1)
    return out


def fallen(who):
    """Flat on the back, with closed eyes."""
    lying = drawing(who, "side", "stand")
    face = lying[8:14, 4:9]
    face[np.isin(face, [INDEX["white"], INDEX["navy"]])] = INDEX["skin"]
    turned = lit(np.rot90(lying, -1))
    out = blank(SIZE, SIZE)
    paste(out, turned, 0, SIZE - 22)
    return out


POSES = ["idle", "ready", "strike", "cast", "kneel", "fallen"]


def sheet():
    """The poses of the knight, the ranger and the mage."""
    return np.vstack([np.hstack([fighter(who, pose) for pose in POSES]) for who in ("knight", "ranger", "mage")])
