"""The sheets of everybody who walks, sits or fights, and of the things that change, from
the renders of `costumes.py`, `beasts.py`, `giants.py` and `treasure.py`."""

import numpy as np

from develop import MIXED_LARGE, person
from space import (BALL_GUESTS, BRIGHT_FOLK, BRIGHT_HOSTS, CAMP, CASTLE_FOLK, DEN_FOLK, FIGHT, HAVEN_FOLK, HEROES,
                   HOUSE_FOLK, LOW_FOLK, LOW_HOSTS, MONSTERS, STILL, VILLAGE_FOLK, WALK)

# Whose robe hides both feet: their second step to the side is the first one again,
# which saves a Super Nintendo its tiles.
ROBED = ("mage",)


# Who is never seen from behind, for the same reason.
FACING = ("lamplighter",)


def walking(who, views):
    """Somebody who walks, seen from all sides."""
    shown = ["side_step" if view == "side_other" and who in ROBED else view for view in views]
    if who in STILL:
        shown = [view.removesuffix("_step") for view in shown]
    if who in FACING:
        shown = [view.replace("back", "front") for view in shown]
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
        "den_folk": np.vstack([walking(who, views[:-1]) for who in DEN_FOLK]),
        "captain": walking("captain", views[:-1]),
        "bandit": walking("bandit", views[:-1]),
        "castle_folk": castle_folk(views[:-1]),
        "chief": walking("chief", views[:-1]),
        "haven_folk": np.vstack([walking(who, views[:-1]) for who in HAVEN_FOLK]),
        "bright_folk": np.vstack([walking(who, views[:-1]) for who in BRIGHT_FOLK]),
        "bright_hosts": np.vstack([walking(who, views[:-1]) for who in BRIGHT_HOSTS]),
        "low_folk": np.vstack([walking(who, views[:-1]) for who in LOW_FOLK]),
        "low_hosts": np.vstack([walking(who, views[:-1]) for who in LOW_HOSTS]),
        "ball_guests": np.vstack([walking(who, views[:-1]) for who in BALL_GUESTS]),
        "vail": walking("vail", views[:-1]),
        "orsola": walking("orsola", views[:-1]),
        "lamplighter": walking("lamplighter", views[:-1]),
        "campers": np.hstack([person(f"{who}-{'nod' if nods else 'sit'}") for who, _, nods in CAMP]),
    }


def castle_folk(views):
    """The king, who sits and is seen from before only, the captain and the steward, who
    stand, and a guard. Only the guard walks: a Super Nintendo has no tiles for the steps
    of all of them."""
    return np.vstack([
        np.hstack([person("king-front")] * len(views)),
        *[walking(who, views) for who in CASTLE_FOLK],
        walking("guard", views),
    ])


def parts(picture, size):
    """Cuts a large monster into squares, row by row: a sprite has at most 64 dots."""
    rows = np.split(picture, picture.shape[0] // size)
    return np.hstack([square for row in rows for square in np.split(row, row.shape[1] // size, axis=1)])


def monsters():
    """The sheets of those that one fights, by the names of their files."""
    shown = {name: person(name, MIXED_LARGE) for name in MONSTERS}
    return {**shown, "wyrm": parts(shown["wyrm"], 48)}


def things():
    """The sheets of what is there or is not: chests, the crystal, the gate of the cave, and
    the fire."""
    return {
        "things": np.hstack([person(name) for name in ("chest", "chest_open")]),
        **{name: person(name) for name in ("crystal", "crystal_foot", "gate")},
        "fire": np.hstack([person(f"fire{turn}") for turn in range(3)]),
    }
