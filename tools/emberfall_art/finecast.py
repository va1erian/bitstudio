"""Which pictures of Emberfall are there with finer colours, and which of them share palettes.

A Super Nintendo has 7 palettes for what is on its layers, of which the windows of the game take
one, and 4 for its sprites. A sheet has the same palettes wherever it is shown, and each sheet of
sprites has only one, so all sheets of a stage must be from few enough groups.
"""

import dataclasses

from places import sheets
from space import SCENES

# The end of the name of a picture for a Super Nintendo and a PC, which have such colours.
MACHINES = "snes.pc"


@dataclasses.dataclass(frozen=True)
class Family:
    """Sheets of tiles that share their palettes, all but the first with one of these each, in all lights
    that they are there in: `lights` has
    for the first part of a name of colours, as in `moonlight.py`, the sheet that each becomes."""

    sheets: tuple
    lights: dict = dataclasses.field(default_factory=dict)
    palettes: int = 6


def at_night(sheet):
    return {"moon": {sheet: f"night_{sheet}"}}


# Those that have several lights, or more than one sheet or fewer palettes.
SPECIAL = [
    Family(("village",), at_night("village") | {"wan": {"village": "pale_village"}}),
    Family(("mountains",), at_night("mountains")),
    Family(("gate_road",), at_night("gate_road")),
    Family(("shore",), at_night("shore")),
    Family(("meadow",), at_night("meadow")),
    Family(("hearthrow",), {"sunny": {"hearthrow": "hearthrow_thawed"}}),
    Family(("house", "dead_hearth"), {"soot": {"house": "soot_house"},
                                      "frost": {"house": "frost_house", "dead_hearth": "frost_dead_hearth"}}),
    Family(("ruins", "bridge_fall")),
    Family(("lamp_house", "beam")),
    Family(("saloon", "gaze")),
    Family(("shaft", "track")),
    # The words on them have a palette of their own.
    Family(("title",), palettes=5),
    Family(("logo",), palettes=1),
    Family(("dawn",), palettes=5),
    Family(("the_end",), palettes=1),
    Family(("candle_square",)),
    Family(("atlas",), palettes=5),
    Family(("strait",)),
]


def families():
    """All families of tiles."""
    known = {sheet for family in SPECIAL for sheet in family.sheets}
    alone = [name for name in (*sheets(), *SCENES) if name not in known]
    return [*SPECIAL, *(Family((name,)) for name in alone)]


# The sheets of sprites that have the same palette. No stage has more than four of these.
SPRITES = [
    # Whoever is played looks the same everywhere.
    ("heroes", "heroes_marn", "fighters", "fighters_marn", "fighters_ysra", "campers", "campers_marn"),
    # What shines, and all marks of a fight.
    ("effects", "slash", "embers", "digits", "glimmer", "candle", "fire", "campfire", "pins", "ring", "foam", "tracks", "ash",
     "casting"),
    # The gold and wood of chests, and the blue of the crystals: with more in here, each hue would be
    # one flat colour.
    ("things", "crystal", "crystal_foot", "glint"),
    ("gate", "valve", "ice_door"),
    # Who lives where.
    ("village_folk",),
    ("captain", "ysra"),
    ("castle_folk", "draped"),
    ("halvard", "bandit", "chief", "bandit_armed", "chief_armed"),
    ("house_folk",),
    ("eira_eats",),
    ("den_folk",),
    ("road_folk",),
    ("haven_folk",),
    ("bright_folk", "keeper_orsola"),
    ("bright_hosts",),
    ("mirrors",),
    ("lamplighter", "orsola"),
    ("low_folk", "keeper_harbourmaster"),
    ("low_hosts",),
    ("ball_guests",),
    ("oster_folk", "keeper_grell"),
    ("oster_hosts",),
    ("infirmary",),
    ("street_folk", "keepers", "bell_frame"),
    ("eira", "vail", "vail_smokes", "eye"),
    ("bell", "castaway"),
    ("cart", "perils"),
    ("bolts_cart",),
    ("odos_flag",),
    ("wyrm_asleep",),
    # Whom one fights. No fight has beasts of more than two of these.
    ("slime", "spider", "wisp"),
    ("bat", "wolf", "boar"),
    ("golem",),
    ("harpy",),
    ("shade", "yeti"),
    ("wyrm",),
    ("collector_armed",),
    ("glass_moth",),
    ("lamplighter_armed",),
    ("rimer",),
    ("cold_engine_awake",),
    ("harbourmaster_armed",),
    ("sweeper",),
    ("vail_armed",),
    ("eira_reads",),
]
