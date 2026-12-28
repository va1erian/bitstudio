"""The space that the models of Emberfall and its pictures share.

Lengths are in pixels: one step to the east is one pixel to the right. The camera
looks north and down, so a step to the south is `SQUASH` pixels down, and a step up
is `LIFT` pixels up. Imported by Blender's Python and by the other one.
"""

import math

# The sine of the camera's height above the horizon.
SQUASH = 0.6
LIFT = math.sqrt(1 - SQUASH ** 2)
# Towards the sun: from the left and before the scene, so that fronts are bright.
SUN = (-0.55, -0.60, 0.75)
# A higher sun for the shadows, so that few tiles have a part of one.
SHADOW_SUN = (-0.30, -0.22, 0.90)
# Renders are this many times as large as the pictures.
SAMPLES = 8

CELL = 16

# The scenes behind a fight, the camp and the title: their size, the row of the horizon,
# and how much of a step to the south is seen there.
SCENE, HORIZON, SCENE_SQUASH = (256, 224), 66, 0.45
SCENES = ("meadow", "woods", "wilds", "cavern", "lair", "camp", "title", "peaks", "tundra", "roofs", "gallery", "engine_hall", "shaft",
          "ballroom", "still_street", "lantern_hall", "her_side", "her_light", "siege", "dawn", "summit")

# The name of the game, which is seen from the front: the size of its picture, and where
# its letters begin and how high they are.
LOGO, LOGO_TOP, LOGO_HIGH = (224, 56), 17, 36
# What is written so, and how far the fire behind it reaches to both sides.
WORDS = {"logo": ("EMBERFALL", 100), "the_end": ("THE END", 80)}

# People are seen from lower than the ground they stand on, as in most games of the
# kind: from as high as that, large heads hide their faces and the bodies below.
PEOPLE_SQUASH = 0.34

# A picture of somebody who walks, and where in it they stand.
WALKER, WALKER_AT = (24, 32), (12, 29)
# Somebody in a fight, who has a weapon on the left.
FIGHTER, FIGHTER_AT = (32, 32), (18, 29)
# Somebody at the fire of the camp.
CAMPER_AT = (12, 28)

# Those who look to the left are turned this far, so that both eyes are seen.
SIDEWAYS = 54

# For each picture of a walk: how far they are turned, and what the feet do.
WALK = {
    "front": (0, "stand"), "front_step": (0, "step"), "front_other": (0, "other"),
    "back": (180, "stand"), "back_step": (180, "step"), "back_other": (180, "other"),
    "side": (SIDEWAYS, "stand"), "side_step": (SIDEWAYS, "step"), "side_other": (SIDEWAYS, "other"),
}
FIGHT = ("idle", "ready", "strike", "cast", "kneel", "fallen")

HEROES = ("knight", "ranger", "mage")
VILLAGE_FOLK = ("woman", "farmer", "guard")
HOUSE_FOLK = ("elder", "innkeeper", "merchant")
# Those who never leave their place: their steps are the pictures in which they stand.
STILL = ("chief", "captain", "steward", "gambler", "smith", "orsola", "quill", "mirren", "cousin", "tobb",
         "wall_hand", "salvager", "publican", "cormorant", "harbourmaster", "masked_vail", "masked_lady", "masked_lord", "usher",
         "pitwoman", "cinder", "grell", "magpie", "ranger_cold", "collector", "ilka", "eira", "halvard")
HAVEN_FOLK = ("oona", "fisher", "child", "eskil")
DEN_FOLK = ("gambler", "smith", "sailor")
# Who is met on the roads beyond the sea.
ROAD_FOLK = ("sailor", "collector", "ilka")
# Those in the streets of Brightholm, and those in its houses.
BRIGHT_FOLK = ("tobb", "promenader", "ninepence")
BRIGHT_HOSTS = ("quill", "mirren", "cousin")
# Those in the streets of Oster, and those in its houses. The last is Finn without his coat.
OSTER_FOLK = ("miner", "pitwoman", "cartboy")
OSTER_HOSTS = ("cinder", "grell", "magpie")
FINN_COLD = "ranger_cold"
# Those in the streets of Hearthrow, and who waits at the top of the tower.
STREET_FOLK = ("tace",)
PLEDGE = "eira"
# Who keeps the flame of each city, in the order of `Keeper` in `keepers.rv`.
KEEPERS = ("oona", "orsola", "grell", "harbourmaster", "king", "halvard", "vail")
# Whom a chapter lends a seat in a fight: see `guest.rv`.
GUEST = "chief"
# On whose seat the guest is.
LENT = "ranger"
# Those in the streets of Low Harbour, those in its houses, and the guests of the ball.
LOW_FOLK = ("wall_hand", "gambler", "usher", "sailor")
LOW_HOSTS = ("publican", "salvager", "cormorant")
BALL_GUESTS = ("harbourmaster", "usher", "masked_vail", "masked_lady", "masked_lord", "gambler")

# Those that one fights, who look to the right: the size of the picture, where in it
# they stand, and how far they are turned.
MONSTERS = {
    "slime": ((48, 40), (24, 36), -24), "bat": ((48, 40), (23, 38), -16),
    "wolf": ((64, 48), (28, 44), -58), "wisp": ((48, 56), (22, 52), -8),
    "golem": ((64, 64), (32, 59), -22), "bandit_armed": ((48, 64), (20, 59), -40),
    "wyrm": ((96, 96), (42, 90), -48), "wyrm_asleep": ((64, 64), (32, 54), 0),
    "chief_armed": ((64, 64), (24, 59), -36), "harpy": ((64, 48), (30, 46), -30),
    "shade": ((48, 56), (17, 53), -34), "yeti": ((64, 64), (30, 59), -34),
    "spider": ((48, 40), (23, 34), -30), "glass_moth": ((48, 40), (24, 38), 16),
    "collector_armed": ((48, 64), (22, 60), -34),
    "lamplighter_armed": ((64, 64), (33, 60), 30), "boar": ((64, 48), (28, 44), -58),
    "harbourmaster_armed": ((64, 64), (32, 61), -30),
    "rimer": ((48, 64), (24, 58), -24), "cold_engine_awake": ((96, 96), (48, 86), -8),
    "sweeper": ((64, 64), (24, 60), -34), "vail_armed": ((64, 64), (26, 60), -30),
    "eira_reads": ((40, 48), (19, 45), -30), "eira_waits": ((40, 48), (19, 45), -30),
}

# Who sits at the camp, how far they are turned, and whether they nod.
CAMP = [(who, turn, nods) for who, turn in (("knight", SIDEWAYS), ("mage", SIDEWAYS), ("ranger", 180))
        for nods in (False, True)]

# The ride through the mine: the size of the picture, where in it the rails are, and how far
# it is turned.
RIDE = {
    **{name: ((48, 48), (23, 43), SIDEWAYS + 14) for name in ("cart_ride", "cart_jolt", "cart_duck", "cart_crash")},
    **{name: ((32, 32), (16, 29), -20) for name in ("rail_rock", "rail_bat0", "rail_bat1", "rail_ore", "rail_up", "rail_down")},
    "rail_beam": ((32, 32), (16, 32), -20),
}

# Things that are drawn as people are, because a sprite has one palette: the size of
# the picture, and where in it they stand.
PROPS = {
    **{f"bell{turn}": ((32, 32), (16, 28)) for turn in range(3)}, "bell_frame": ((32, 32), (16, 28)),
    **{f"castaway{turn}": ((32, 32), (15, 25)) for turn in range(2)},
    **{f"casting{heat}": ((32, 32), (16, 28)) for heat in range(3)},
    "chest": ((32, 32), (16, 27)), "chest_open": ((32, 32), (16, 27)),
    "crystal": ((16, 24), (8, 22)), "crystal_foot": ((32, 16), (16, 10)), "gate": ((32, 32), (16, 30)), "ice_door": ((32, 32), (16, 29)), "valve": ((32, 32), (16, 29)),
    "bolts_cart": ((32, 32), (16, 29)),
    **{f"fire{turn}": ((32, 32), (16, 31)) for turn in range(3)},
    **{f"flame{turn}": ((16, 16), (8, 15)) for turn in range(3)},
}

# What stands in the village and in the house: the size of its picture, and where in
# it the thing stands. The pictures have room for the shadow on the right.
THINGS = {
    "house": ((152, 112), (64, 104)), "chimney": ((24, 32), (8, 28)),
    "inn": ((16, 16), (8, 12)), "shop": ((16, 16), (8, 12)), "bow": ((16, 16), (8, 12)),
    "tree": ((56, 56), (20, 46)), "fence": ((88, 32), (40, 26)), "crate": ((32, 28), (12, 22)),
    "sign": ((36, 36), (14, 30)), "well": ((56, 64), (20, 52)), "brazier": ((64, 64), (24, 50)),
    "tuft": ((16, 16), (8, 13)), "daisies": ((16, 16), (8, 13)), "bells": ((16, 16), (8, 13)),
    "reeds": ((48, 40), (24, 28)),
    "shelf": ((56, 60), (24, 52)), "window": ((40, 48), (20, 44)), "hearth": ((72, 72), (32, 60)),
    "painting": ((24, 32), (12, 28)), "bed": ((48, 60), (20, 52)), "barrel": ((36, 36), (12, 28)),
    "counter": ((144, 40), (64, 32)), "bread": ((16, 16), (8, 12)), "jar": ((16, 16), (8, 13)),
    "potion": ((16, 16), (8, 13)), "book": ((16, 16), (8, 12)),
    "fir": ((48, 60), (16, 50)),
    "peak": ((72, 72), (28, 66)), "shrine": ((64, 64), (24, 54)),
    "cluster": ((48, 48), (18, 40)), "altar": ((64, 48), (24, 40)), "stairs": ((48, 48), (20, 42)),
    "pebbles": ((16, 16), (8, 10)), "sprouts": ((16, 16), (8, 13)), "caps": ((16, 16), (8, 13)),
    "boulder": ((40, 36), (16, 28)), "boulder_snowy": ((40, 36), (16, 28)), "fir_snowy": ((48, 60), (16, 50)),
    "grave": ((40, 40), (16, 32)), "hut": ((88, 72), (36, 62)), "tent": ((72, 56), (28, 48)),
    "pavilion": ((128, 96), (52, 84)), "stakes": ((88, 40), (40, 32)), "gatepost": ((32, 48), (12, 42)),
    "firepit": ((40, 32), (16, 28)), "log": ((56, 24), (24, 18)), "lookout": ((80, 112), (32, 102)),
    "table": ((44, 32), (18, 24)), "strongbox": ((32, 28), (12, 22)), "span": ((40, 48), (20, 24)),
    "mooring": ((48, 32), (20, 26)),
    "snow_fir": ((48, 60), (16, 50)), "snow_crown": ((32, 40), (13, 32)), "snow_sapling": ((24, 32), (10, 25)),
    "drift": ((40, 28), (16, 22)), "straws": ((16, 16), (8, 13)), "berg": ((40, 32), (16, 26)),
    "cold_peak": ((72, 72), (28, 66)), "cold_crag": ((60, 60), (24, 54)),
    "spire": ((64, 104), (26, 94)),
    "dead_hearth": ((72, 72), (32, 60)),
    "cold_house": ((152, 112), (64, 104)), "cold_reeds": ((48, 40), (24, 28)),
    "lighthouse": ((80, 144), (28, 130)), "skiff": ((56, 32), (24, 24)), "smack": ((64, 64), (28, 54)),
    "nets": ((56, 40), (20, 32)),
    "rampart": ((64, 72), (24, 68)), "bastion": ((48, 96), (20, 92)), "turret": ((64, 124), (24, 120)), "great_tower": ((72, 136), (32, 132)), "buttress": ((24, 88), (12, 84)), "small_window": ((16, 16), (8, 13)),
    "gate_arch": ((40, 72), (16, 68)), "portal": ((40, 48), (16, 44)), "flame_banner": ((24, 40), (8, 38)),
    "lamp": ((24, 48), (8, 44)), "stall": ((72, 56), (24, 48)), "anvil": ((32, 28), (12, 22)),
    "cabbages": ((16, 16), (8, 14)), "pips": ((16, 16), (8, 12)), "hammer": ((16, 16), (8, 12)),
}
# Surfaces, which fill their pictures and repeat after 16, 32 or 64 pixels. The grounds
# are in `swatch.py`.
SURFACES = {"bridge": (32, 24), "cliff": (64, 48), "worn": (64, 64), "boards": (96, 96), "wall": (96, 48), "rug": (80, 80), "beam": (80, 80),
            "mat": (32, 16), "scarp": (64, 32), "flight": (32, 32), "fall": (32, 40)}

# The inside of the castle.
THINGS.update({
    "throne": ((64, 80), (28, 72)), "hanging": ((72, 72), (34, 68)), "tall_window": ((36, 64), (16, 60)),
    "banner": ((32, 56), (14, 52)), "candelabra": ((48, 56), (20, 48)), "pillar": ((44, 80), (16, 70)),
    "arch": ((64, 60), (32, 56)), "sconce": ((16, 40), (8, 36)), "portrait": ((36, 48), (16, 44)),
    "bookcase": ((64, 60), (28, 52)), "long_table": ((68, 44), (28, 34)), "globe": ((36, 40), (14, 32)),
    "cold_hearth": ((84, 68), (36, 56)), "armour": ((40, 60), (16, 52)), "weapons": ((60, 56), (28, 52)),
})
SURFACES.update({
    "flags": (96, 96), "flags_lit": (96, 96), "ashlar": (96, 48), "coping": (32, 32), "runner": (48, 80),
    "dais": (80, 80), "dais_carpet": (80, 80),
})

# Brightholm, and the road to it.
THINGS.update({
    "glass_house": ((152, 112), (64, 104)), "glass_wing": ((64, 100), (24, 94)), "lamp_tower": ((104, 176), (44, 168)),
    "heart": ((16, 16), (8, 12)), "lens": ((72, 104), (36, 100)), "oculus": ((24, 24), (12, 20)), "glass_rail": ((72, 32), (32, 24)), "topiary": ((36, 52), (14, 44)), "newel": ((20, 64), (8, 56)),
    "flower_tub": ((32, 32), (12, 24)), "sundial": ((64, 56), (24, 44)), "prism_lamp": ((28, 56), (10, 50)),
    "heliostat": ((44, 56), (16, 48)), "parasols": ((80, 64), (32, 54)), "glass_pylon": ((40, 76), (14, 68)),
    "glass_bench": ((44, 28), (18, 20)), "shard": ((52, 48), (20, 38)), "looking_glass": ((56, 56), (22, 46)),
    "dune_grass": ((16, 16), (8, 13)),
})
# The sheet of the mirrors in the house of the lamp, in the order of `mirrors.rv`.
MIRRORS = ("mirror_up", "mirror_edge", "mirror_down", "half_up", "half_edge", "half_down", "eye_dark", "eye_lit",
           "leaf_shut", "leaf_ajar", "leaf_open", "coat")
THINGS.update({name: ((32, 32), (16, 26)) for name in MIRRORS})
SURFACES.update({"mosaic": (96, 96), "flagstones": (96, 96), "terrace_wall": (96, 48), "glass_steps": (48, 48), "glass_way": (64, 64)})
# What stands beside the roads: see `wayside.py`.
THINGS.update({
    "bowl": ((32, 40), (12, 34)), "fern": ((16, 16), (8, 13)), "rocks": ((72, 64), (28, 56)),
    "causeway": ((144, 64), (72, 56)), "parapet": ((144, 24), (72, 18)), "cave_gate": ((120, 88), (52, 78)),
    "kiln": ((80, 56), (32, 46)), "burner_hut": ((88, 72), (36, 62)), "wick_pillar": ((40, 72), (14, 62)),
    "wick_stump": ((40, 48), (14, 40)), "wick_fallen": ((64, 32), (28, 24)), "flame_shrine": ((72, 80), (30, 70)),
    "kings_boat": ((152, 120), (68, 100)), "plank": ((40, 24), (16, 14)),
})
# The deck of the king's boat: see `ship.py`.
THINGS.update({
    "deck": ((304, 128), (140, 64)), "bulwark": ((304, 80), (140, 24)), "sail": ((128, 160), (72, 150)),
    "bench": ((48, 32), (20, 26)), "tiller": ((48, 40), (16, 32)), "bow_lamp": ((24, 56), (8, 50)),
})
# Oster, the Slag Road and the mine: see `smelter.py` and `pitwork.py`.
THINGS.update({
    "slag_heap": ((72, 72), (28, 46)), "slag_fire": ((96, 80), (38, 54)), "clinker": ((16, 16), (8, 11)), "old_wall": ((112, 48), (48, 38)),
    "iron_house": ((152, 112), (64, 104)), "iron_chimney": ((24, 32), (8, 28)), "furnace": ((96, 112), (38, 102)),
    "headframe": ((160, 136), (72, 126)), "iron_lamp": ((24, 48), (8, 42)), "ore_cart": ((44, 40), (16, 32)), "ingots": ((44, 36), (16, 28)),
    "pit_prop": ((32, 48), (12, 40)), "pit_cart": ((44, 44), (16, 36)), "barrel_frozen": ((36, 40), (12, 32)),
    "cold_engine": ((144, 112), (60, 100)),
})
SURFACES.update({"melt": (64, 48), "pit_rails": (48, 32)})
# In the Frostmark: see `rime.py`.
THINGS.update({
    "cold_bowl": ((32, 40), (12, 34)), "ice_rock": ((40, 36), (16, 28)), "cold_lamp": ((24, 48), (8, 44)),
    "sledge": ((80, 48), (36, 38)), "watch": ((128, 168), (54, 152)),
})
SURFACES.update({"cold_scarp": (64, 32), "cold_flight": (32, 32), "cold_sheer": (64, 64)})
# Low Harbour: see `hulls.py` and `flotsam.py`; and the rooms in it: see `saloon.py`.
THINGS.update({
    "hull_house": ((152, 112), (64, 104)), "stern_house": ((232, 152), (100, 144)), "ship_lamp": ((28, 56), (10, 50)),
    "anchor": ((64, 72), (26, 60)), "ribs": ((36, 56), (14, 48)), "figurehead": ((36, 48), (14, 40)), "boat_stall": ((72, 56), (28, 48)),
    "coil": ((28, 24), (10, 18)), "cannon_bench": ((44, 28), (18, 20)), "crown_rail": ((72, 32), (32, 24)), "bunting": ((56, 40), (24, 36)),
    "rower": ((56, 32), (22, 24)), "vault_door": ((64, 56), (28, 50)), "wall_ice": ((40, 72), (20, 66)),
    "sea_window": ((44, 48), (22, 44)), "chandelier": ((72, 72), (32, 60)), "buffet": ((96, 44), (42, 34)), "hat_stand": ((44, 60), (18, 50)),
    "folding_screen": ((60, 52), (24, 42)), "strong_safe": ((48, 52), (18, 42)), "desk": ((64, 44), (26, 34)),
    "galley_stove": ((52, 60), (20, 50)), "helm_table": ((60, 44), (24, 34)), "bench_row": ((64, 36), (26, 28)),
})
SURFACES.update({
    "sea_wall": (96, 80), "crown": (96, 96), "wet_cobbles": (96, 96), "decking": (96, 96), "swell": (96, 96), "ladder_way": (32, 48),
    "panelling": (96, 48), "cabin_wall": (96, 48), "dance_floor": (96, 96), "parquet": (96, 96), "bulkhead": (48, 48),
})
SURFACES.update({"sheer": (64, 64), "jetty": (48, 32), "paving": (64, 64), "cobbles": (32, 32)})
# Hearthrow and the tower of ice: see `icework.py`.
THINGS.update({
    **{f"still_{who}": ((40, 44), (14, 36)) for who in ("man", "woman", "child", "old")},
    "still_house": ((152, 112), (64, 104)), "still_brazier": ((64, 64), (24, 50)), "still_well": ((56, 64), (20, 52)),
    "feast": ((112, 48), (52, 36)), "spire_gate": ((104, 136), (48, 132)), "ice_pillar": ((36, 44), (14, 36)),
    "great_bell": ((96, 80), (40, 68)), "ice_mirror": ((56, 72), (20, 60)), "lift": ((56, 72), (20, 60)), "winch": ((44, 40), (14, 32)),
    "small_bed": ((36, 56), (12, 48)), "coat_pegs": ((40, 48), (18, 44)), "flame_stand": ((40, 56), (14, 48)),
    "empty_stand": ((40, 56), (14, 48)), "ledger_desk": ((56, 48), (20, 38)), "plain_door": ((48, 48), (22, 44)),
    "lender": ((216, 96), (96, 84)), "great_hand": ((56, 40), (24, 30)), "low_table": ((68, 40), (28, 30)),
})
SURFACES.update({"ice_wall": (96, 96), "ice_edge": (96, 64), "ice_floor": (96, 96), "smooth_floor": (64, 64), "ice_steps": (48, 48),
                 "warm_floor": (128, 96), "long_carpet": (32, 48)})
# The square of Emberfall: see `plaza.py`. The sheet of its paving is as large as `pavement.py` says.
THINGS.update({
    "town_bench": ((48, 32), (20, 26)), "side_bench": ((32, 48), (10, 42)),
    "planter": ((32, 36), (12, 30)), "woodpile": ((56, 36), (22, 30)), "standard": ((32, 64), (12, 58)),
})
SURFACES["hearth_round"] = (96, 56)


CASTLE_FOLK = ("captain", "steward")


def people() -> list[str]:
    """The names of all renders of people."""
    folk = (*HEROES, *VILLAGE_FOLK, *HOUSE_FOLK, *DEN_FOLK, *ROAD_FOLK[1:], *CASTLE_FOLK, *HAVEN_FOLK, *BRIGHT_FOLK, *BRIGHT_HOSTS,
            *LOW_HOSTS, "wall_hand", *BALL_GUESTS[:-1], "vail",
            *OSTER_FOLK, *OSTER_HOSTS, FINN_COLD, *STREET_FOLK, PLEDGE, "orsola", "lamplighter", "bandit", "chief", "halvard")
    walks = [f"{who}-{view}" for who in folk for view in (("front", "back", "side") if who in STILL else WALK)]
    fights = [f"{who}-{pose}" for who in (*HEROES, GUEST, "captain") for pose in FIGHT]
    camps = [f"{who}-{'nod' if nods else 'sit'}" for who, _, nods in (*CAMP, (GUEST, 0, False), (GUEST, 0, True))]
    # The guest stands still in the mountains, and walks where she is one of the party.
    steps = [f"{GUEST}-{view}" for view in WALK if f"{GUEST}-{view}" not in walks]
    return ["king-front", "king-side", "eira_eats-front", "vail_smokes-front", *walks, *steps, *fights, *camps]
