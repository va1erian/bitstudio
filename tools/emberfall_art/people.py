"""The sheets of everybody who walks, sits or fights, and of the things that change, from
the renders of `costumes.py`, `beasts.py`, `giants.py` and `treasure.py`."""

import numpy as np

from develop import MIXED_LARGE, in_step, person
from space import (BALL_GUESTS, BRIGHT_FOLK, BRIGHT_HOSTS, CAMP, CASTLE_FOLK, DEN_FOLK, FIGHT, FINN_COLD, GUEST,
                   HAVEN_FOLK, HEROES, HOUSE_FOLK, KEEPERS, LENT, LOW_FOLK, LOW_HOSTS, MONSTERS, OSTER_FOLK, OSTER_HOSTS,
                   PLEDGE, ROAD_FOLK, STILL, STREET_FOLK, VILLAGE_FOLK, WALK)

# Who only takes steps towards us, which saves a cartridge the others.
TOWARDS_US = ("lamplighter",)
# Who only ever looks at us.
OF_ONE_LOOK = ("eskil",)
# How each look of a sheet is called: `LOOKS_EACH` and `DIR_LOOK` in walk.rv count them.
VIEWS = tuple(WALK)


def walking(who, still=STILL):
    """Somebody who walks, seen from all sides: for each they stand, and then take a step
    with either foot. Those who are `still` only stand."""
    return np.hstack([look(who, view, who in still) for view in VIEWS])


def look(who, view, stands):
    """One picture of somebody who walks, or `stands` instead."""
    side = view.split("_")[0]
    if who in OF_ONE_LOOK:
        return person(f"{who}-front")
    if view == side or stands or who in TOWARDS_US and side != "front":
        return person(f"{who}-{side}")
    return in_step(f"{who}-{view}", f"{who}-{side}")


def sheets():
    """All sheets of people by the names of their files."""
    return {
        "heroes": np.vstack([walking(who) for who in HEROES]),
        "village_folk": np.vstack([walking(who) for who in VILLAGE_FOLK]),
        "house_folk": np.vstack([walking(who) for who in HOUSE_FOLK]),
        "fighters": fighting(HEROES),
        # The same three sheets once more with the guest on the seat that is lent out, who stands
        # still wherever else she is seen.
        "heroes_marn": np.vstack([walking(GUEST if who == LENT else who, still=()) for who in HEROES]),
        "fighters_marn": fighting([GUEST if who == LENT else who for who in HEROES]),
        "campers_marn": camping([(GUEST if who == LENT else who, nods) for who, _, nods in CAMP]),
        "oster_folk": np.vstack([walking(who) for who in OSTER_FOLK]),
        "oster_hosts": np.vstack([walking(who) for who in OSTER_HOSTS]),
        # Finn in his shirt, and one of those whom he has dressed.
        "infirmary": np.vstack([walking(who) for who in (FINN_COLD, "miner")]),
        "den_folk": np.vstack([walking(who) for who in DEN_FOLK]),
        "road_folk": np.vstack([walking(who) for who in ROAD_FOLK]),
        "captain": walking("captain"),
        "bandit": walking("bandit"),
        "castle_folk": castle_folk(),
        "chief": walking("chief"),
        "haven_folk": np.vstack([walking(who) for who in HAVEN_FOLK]),
        "bright_folk": np.vstack([walking(who) for who in BRIGHT_FOLK]),
        "bright_hosts": np.vstack([walking(who) for who in BRIGHT_HOSTS]),
        "low_folk": np.vstack([walking(who) for who in LOW_FOLK]),
        "low_hosts": np.vstack([walking(who) for who in LOW_HOSTS]),
        "ball_guests": np.vstack([walking(who) for who in BALL_GUESTS]),
        "vail": walking("vail"),
        "orsola": walking("orsola"),
        "lamplighter": walking("lamplighter"),
        "street_folk": np.vstack([walking(who) for who in STREET_FOLK]),
        "eira": walking(PLEDGE),
        # Bran and the captain, in the night in which they hold the gate.
        "fighters_ysra": fighting(["knight", "captain"]),
        "halvard": walking("halvard"),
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


def camping(sitters):
    """Those at the fire in one row, awake or nodding."""
    return np.hstack([person(f"{who}-{'nod' if nods else 'sit'}") for who, nods in sitters])


def castle_folk():
    """The king, who sits and is seen from before only, the captain and the steward, who
    stand, and a guard, the only one of them who walks."""
    return np.vstack([
        np.hstack([person("king-front")] * len(VIEWS)),
        *[walking(who) for who in CASTLE_FOLK],
        walking("guard"),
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
        "fire": np.hstack([person(f"fire{turn}") for turn in range(3)]),
    }


def ride():
    """The cart that goes to the right, and what is on its rails."""
    return {
        "cart": np.hstack([person(f"cart_{name}")[:, ::-1] for name in ("ride", "jolt", "duck", "crash")]),
        "perils": np.hstack([person(f"rail_{name}") for name in ("rock", "beam", "bat0", "bat1", "ore", "up", "down")]),
    }
