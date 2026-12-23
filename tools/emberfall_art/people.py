"""Everybody who walks about: the heroes and the people of the village."""

import numpy as np

import heads
from bodies import CUTS, LEGS
from core import blank, grid, paste
from relief import lit

WIDTH, HEIGHT = 24, 32

# The cut of their clothes, and the colours of cloth (AB), trim (CD), the
# buckle (Y), legs (EF) and boots (OP).
CLOTHES = {
    "knight": ("armor", dict(A="red", B="wine", E="steel", F="iron", O="steel", P="iron")),
    "ranger": ("tunic", dict(A="green", B="pine", C="gold", D="brown", E="brown", F="dark", O="tan", P="brown")),
    "mage": ("robe", dict(A="blue", B="navy", C="gold", D="gold", O="brown", P="dark")),
    "elder": ("robe", dict(A="red", B="wine", C="gold", D="gold", O="brown", P="dark")),
    "innkeeper": ("dress", dict(A="blue", B="navy", O="brown", P="dark")),
    "woman": ("dress", dict(A="green", B="pine", O="brown", P="dark")),
    "farmer": ("tunic", dict(A="white", B="steel", C="blue", D="blue", E="blue", F="navy", O="brown", P="dark")),
    "merchant": ("dress", dict(A="red", B="wine", O="brown", P="dark")),
    "guard": ("armor", dict(A="blue", B="navy", E="steel", F="iron", O="steel", P="iron")),
    "bandit": ("tunic", dict(A="brown", B="dark", C="red", D="wine", E="iron", F="navy", O="brown", P="dark")),
}

HEAD_AT = {"front": 0, "back": 1, "side": 2}
WALK = [("front", "stand"), ("front", "step"), ("back", "stand"), ("back", "step"), ("side", "stand"), ("side", "step"), ("side", "other")]


def body(who, view, pose):
    """The clothes of somebody, 16 pixels high."""
    cut, colors = CLOTHES[who]
    parts = CUTS[cut]
    key = {**heads.KEY, "Y": "gold", "n": "tan", **colors}
    from_behind = view == "back" and (view, pose) not in parts
    if from_behind:
        # The front without its collar, buttons and apron strings.
        view = "front"
        key.update(n=colors["A"], C=colors["A"], Y=colors.get("D", "white"))
        if cut == "dress":
            key.update(w=colors["A"], t=colors["B"], Y="white", b="steel")
    if (view, pose) not in parts:
        pose = "step"
    rows = parts[view, pose].strip("\n").split("\n")
    if len(rows) < 16:
        rows = rows + LEGS[view, pose].strip("\n").split("\n")
    return grid(rows, key)


def drawing(who, view, pose):
    """Somebody who walks, as drawn: lines and flat colours."""
    out = blank(WIDTH, HEIGHT)
    paste(out, body(who, view, pose), 0, 16)
    # Whoever takes a long step is a little lower for a moment.
    low = 1 if view == "side" and pose != "stand" else 0
    head = heads.head(who, HEAD_AT[view])
    paste(out, head[: 18 - low], 3, low)
    return out


def person(who, view, pose):
    """One picture of somebody who walks."""
    return lit(drawing(who, view, pose))


def sheet(names, frames=7):
    """A row of pictures for each of `names`."""
    rows = [np.hstack([person(who, *pose) for pose in WALK[:frames]]) for who in names]
    return np.vstack(rows)


SHEETS = {
    "heroes.png": (["knight", "ranger", "mage"], 7),
    "village_folk.png": (["woman", "farmer", "guard"], 6),
    "house_folk.png": (["elder", "innkeeper", "merchant"], 6),
    "bandit.png": (["bandit"], 6),
}
