"""The sheets of the heroes and the people of the village, from the renders of `rig.py`
and `costumes.py`."""

import numpy as np

from develop import person
from space import CAMP, FIGHT, HEROES, HOUSE_FOLK, VILLAGE_FOLK, WALK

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
        "campers": np.hstack([person(f"{who}-{'nod' if nods else 'sit'}") for who, _, nods in CAMP]),
    }
