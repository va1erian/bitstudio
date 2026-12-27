"""The sheets of everybody who walks, sits or fights, and of the things that change, from
the renders of `costumes.py`, `beasts.py`, `giants.py` and `treasure.py`."""

import numpy as np

from develop import MIXED_LARGE, person
from space import (BALL_GUESTS, BRIGHT_FOLK, BRIGHT_HOSTS, CAMP, CASTLE_FOLK, DEN_FOLK, FIGHT, FINN_COLD, GUEST,
                   HAVEN_FOLK, HEROES, HOUSE_FOLK, KEEPERS, LENT, LOW_FOLK, LOW_HOSTS, MONSTERS, OSTER_FOLK, OSTER_HOSTS,
                   PLEDGE, ROAD_FOLK, STILL, STREET_FOLK, VILLAGE_FOLK, WALK)

# Whose robe hides both feet: their second step to the side is the first one again,
# which saves a Super Nintendo its tiles.
ROBED = ("mage",)


# Who is never seen from behind, for the same reason.
FACING = ("lamplighter",)
# Who only ever looks at us.
OF_ONE_LOOK = ("eskil",)


def walking(who, views):
    """Somebody who walks, seen from all sides."""
    shown = ["side_step" if view == "side_other" and who in ROBED else view for view in views]
    if who in STILL:
        shown = [view.removesuffix("_step") for view in shown]
    if who in FACING:
        shown = [view.replace("back", "front") for view in shown]
    if who in OF_ONE_LOOK:
        shown = ["front"] * len(views)
    return np.hstack([person(f"{who}-{view}") for view in shown])


def sheets():
    """All sheets of people by the names of their files. Only the heroes have a second
    step to the side."""
    views = list(WALK)
    return {
        "heroes": np.vstack([walking(who, views) for who in HEROES]),
        "village_folk": np.vstack([walking(who, views[:-1]) for who in VILLAGE_FOLK]),
        "house_folk": np.vstack([walking(who, views[:-1]) for who in HOUSE_FOLK]),
        "fighters": fighting(HEROES),
        # The same three sheets once more with the guest on the seat that is lent out.
        "heroes_marn": np.vstack([guest_walking(views) if who == LENT else walking(who, views) for who in HEROES]),
        "fighters_marn": fighting([GUEST if who == LENT else who for who in HEROES]),
        "campers_marn": camping([(GUEST if who == LENT else who, nods) for who, _, nods in CAMP]),
        "oster_folk": np.vstack([walking(who, views[:-1]) for who in OSTER_FOLK]),
        "oster_hosts": np.vstack([walking(who, views[:-1]) for who in OSTER_HOSTS]),
        # Finn in his shirt, and one of those whom he has dressed.
        "infirmary": np.vstack([walking(who, views[:-1]) for who in (FINN_COLD, "miner")]),
        "den_folk": np.vstack([walking(who, views[:-1]) for who in DEN_FOLK]),
        "road_folk": np.vstack([walking(who, views[:-1]) for who in ROAD_FOLK]),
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
        "street_folk": np.vstack([walking(who, views[:-1]) for who in STREET_FOLK]),
        "eira": walking(PLEDGE, views[:-1]),
        # Bran and the captain, in the night in which they hold the gate.
        "fighters_ysra": fighting(["knight", "captain"]),
        "halvard": walking("halvard", views[:-1]),
        # Those who step forward with a light at the end, a picture for each.
        "keepers": np.hstack([person(f"{who}-side") for who in KEEPERS]),
        # Three of them alone, for streets that have no room for all.
        **{f"keeper_{who}": person(f"{who}-side") for who in KEEPERS[1:4]},
        "eira_eats": person("eira_eats-front"),
        "vail_smokes": person("vail_smokes-front"),
        "campers": camping([(who, nods) for who, _, nods in CAMP]),
    }


def fighting(three):
    """Whoever fights together, a row for each."""
    return np.vstack([np.hstack([person(f"{who}-{pose}") for pose in FIGHT]) for who in three])


def guest_walking(views):
    """The guest walks, although she stands still wherever else she is seen."""
    return np.hstack([person(f"{GUEST}-{view}") for view in views])


def camping(sitters):
    """Those at the fire in one row, awake or nodding."""
    return np.hstack([person(f"{who}-{'nod' if nods else 'sit'}") for who, nods in sitters])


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
    without = shown.pop("eira_waits")
    return {**shown, "eira_reads": np.hstack([shown["eira_reads"], without]), "wyrm": parts(shown["wyrm"], 48),
            "cold_engine_awake": parts(shown["cold_engine_awake"], 48)}


def things():
    """The sheets of what is there or is not: chests, the crystal, the gate of the cave, and
    the fire."""
    return {
        "things": np.hstack([person(name) for name in ("chest", "chest_open")]),
        **{name: person(name) for name in ("crystal", "crystal_foot", "gate")},
        "ice_door": person("ice_door"),
        "valve": person("valve"),
        "bolts_cart": person("bolts_cart"),
        "strongbox": np.hstack([person("box_shut"), person("box_open")]),
        "fire": np.hstack([person(f"fire{turn}") for turn in range(3)]),
    }


def ride():
    """The cart that goes to the right, and what is on its rails."""
    return {
        "cart": np.hstack([person(f"cart_{name}")[:, ::-1] for name in ("ride", "jolt", "duck", "crash")]),
        "perils": np.hstack([person(f"rail_{name}") for name in ("rock", "beam", "bat0", "bat1", "ore", "up", "down")]),
    }
