"""The sheets of everybody who walks, sits or fights, and of the things that change, from
the renders of `costumes.py`, `beasts.py`, `giants.py` and `treasure.py`."""

import numpy as np

from develop import MIXED_LARGE, person
from space import CAMP, FIGHT, HEROES, HOUSE_FOLK, MONSTERS, VILLAGE_FOLK, WALK

# Whose robe hides both feet: their second step to the side is the first one again,
# which saves a Super Nintendo its tiles.
ROBED = ("mage",)


def walking(who, views):
    """Somebody who walks, seen from all sides."""
    shown = ["side_step" if view == "side_other" and who in ROBED else view for view in views]
    return np.hstack([person(f"{who}-{view}") for view in shown])


def sheets():
    """All sheets of people by the names of their files. Only the heroes have a second
    step to the side."""
    views = list(WALK)
    return {
        "heroes": np.vstack([walking(who, views) for who in HEROES]),
        "village_folk": np.vstack([walking(who, views[:-1]) for who in VILLAGE_FOLK]),
        "house_folk": np.vstack([walking(who, views[:-1]) for who in HOUSE_FOLK]),
        "fighters": np.vstack([np.hstack([person(f"{who}-{pose}") for pose in FIGHT]) for who in HEROES]),
        "bandit": walking("bandit", views[:-1]),
        "campers": np.hstack([person(f"{who}-{'nod' if nods else 'sit'}") for who, _, nods in CAMP]),
    }


def parts(picture, size):
    """Cuts a large monster into squares, row by row: a sprite has at most 64 dots."""
    rows = np.split(picture, picture.shape[0] // size)
    return np.hstack([square for row in rows for square in np.split(row, row.shape[1] // size, axis=1)])


def monsters():
    """The sheets of those that one fights, by the names of their files."""
    shown = {name: person(name, MIXED_LARGE) for name in MONSTERS}
    return {**shown, "wyrm": parts(shown["wyrm"], 48)}


def things():
    """The sheets of what is there or is not: chests, the gate of the cave, and the fire."""
    return {
        "things": np.hstack([person(name) for name in ("chest", "chest_open", "gate")]),
        "fire": np.hstack([person(f"fire{turn}") for turn in range(3)]),
    }
