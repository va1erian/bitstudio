"""What the levels are built of: for each stage a module with models, the light it is seen in,
and the size of each piece in pixels with the place of its origin. A piece stands on its origin,
which is the left end of the line that one walks on."""

# The colour of the sun and its strength, the colour of the sky and its strength, and the light
# from behind.
AIRS = {
    "coast": ("#ffdcb4", 3.0, "#8ca0b4", 0.55, "#ffa060"),
    "jungle": ("#d8e0a0", 2.4, "#5c8074", 0.50, "#a0d0a0"),
    "night": ("#b4c4ff", 1.7, "#404c68", 0.55, "#ff9040"),
    "works": ("#ffc890", 2.4, "#5c5c6c", 0.50, "#ff6030"),
    "lab": ("#d0f0e8", 2.3, "#4c6464", 0.50, "#80ffb0"),
    "dusk": ("#ffb074", 3.4, "#64547c", 0.55, "#ff7040"),
    "cabin": ("#ff5038", 2.6, "#402830", 0.50, "#ffc080"),
    "moon": ("#c0d0ff", 2.6, "#38446c", 0.55, "#7090ff"),
    "gore": ("#ff9080", 2.4, "#502848", 0.60, "#c060ff"),
    "dawn": ("#ffd890", 3.4, "#7888b4", 0.60, "#ffc060"),
    "nest": ("#ffb0a0", 2.5, "#583848", 0.60, "#c060ff"),
}

COAST = {
    # Ground that repeats every 128 pixels, and its ends.
    "sand": ((128, 64), (0, 12)), "sandleft": ((32, 64), (8, 12)), "sandright": ((32, 64), (24, 12)),
    "sandup": ((64, 80), (0, 44)), "sanddown": ((64, 80), (0, 12)),
    "wall": ((64, 64), (0, 8)), "wallleft": ((16, 64), (0, 8)), "wallright": ((16, 64), (16, 8)),
    "pier": ((48, 40), (0, 8)),
    "bags": ((48, 24), (0, 22)), "crate": ((32, 32), (0, 30)), "bunker": ((96, 56), (0, 52)),
    "palm": ((80, 104), (36, 100)), "stump": ((32, 48), (14, 46)), "wreck": ((128, 64), (8, 60)),
    "hedgehog": ((32, 32), (16, 30)), "wire": ((64, 24), (0, 22)), "drums": ((40, 32), (4, 30)),
    "ridge": ((512, 64), (0, 63)), "cliffs": ((512, 72), (0, 71)), "fleet": ((512, 64), (0, 63)),
    "clouds": ((256, 64), (0, 40)),
}

JUNGLE = {
    "moss": ((128, 64), (0, 12)), "mossleft": ((32, 64), (8, 12)), "mossright": ((32, 64), (24, 12)),
    "mossup": ((64, 80), (0, 44)), "mossdown": ((64, 80), (0, 12)),
    "log": ((48, 32), (0, 8)), "trunk": ((48, 64), (0, 0)), "roots": ((80, 48), (8, 44)),
    "fern": ((56, 32), (4, 30)), "vines": ((48, 64), (0, 0)), "ruin": ((48, 48), (0, 46)),
    "idol": ((48, 72), (0, 70)), "swamp": ((64, 32), (0, 6)), "skull": ((32, 24), (0, 22)),
    "junglefar": ((512, 224), (0, 200)), "fallsfar": ((512, 224), (0, 200)),
}

TRAIN = {
    "roof": ((64, 64), (0, 8)), "roofleft": ((16, 64), (0, 8)), "roofright": ((16, 64), (16, 8)),
    "cargo": ((64, 48), (0, 44)), "vent": ((32, 24), (0, 20)), "coupling": ((32, 40), (0, 0)),
    "mast": ((24, 64), (4, 62)),
    "trainfar": ((512, 176), (0, 120)),
}

WORKS = {
    "grate": ((64, 64), (0, 8)), "grateleft": ((16, 64), (0, 8)), "grateright": ((16, 64), (16, 8)),
    "girder": ((48, 32), (0, 8)), "belt": ((32, 24), (0, 8)), "tank": ((64, 96), (0, 92)), "pipes": ((64, 64), (0, 0)),
    "press": ((48, 64), (0, 0)), "acid": ((64, 32), (0, 6)), "console": ((48, 40), (0, 38)), "crane": ((96, 56), (0, 0)),
    "worksfar": ((512, 224), (0, 200)),
}

LAB = {
    "tiles": ((64, 64), (0, 8)), "tilesleft": ((16, 64), (0, 8)), "tilesright": ((16, 64), (16, 8)),
    "growth": ((128, 40), (0, 14)), "tube": ((40, 80), (0, 78)), "broken": ((40, 80), (0, 78)),
    "shelf": ((48, 24), (0, 8)), "desk": ((64, 40), (0, 38)), "door": ((48, 72), (0, 70)), "drip": ((64, 48), (0, 0)),
    "lift": ((256, 40), (0, 8)),
    "labfar": ((512, 224), (0, 200)), "shaftfar": ((256, 256), (0, 0)),
}

NEST = {
    "meat": ((128, 64), (0, 12)), "meatleft": ((32, 64), (8, 12)), "meatright": ((32, 64), (24, 12)),
    "meatup": ((64, 80), (0, 44)), "meatdown": ((64, 80), (0, 12)),
    "rib": ((48, 32), (0, 8)), "spikes": ((64, 32), (0, 20)), "sac": ((48, 56), (0, 54)), "arch": ((112, 112), (0, 108)),
    "sinew": ((48, 64), (0, 0)), "bones": ((56, 32), (0, 30)),
    "nestfar": ((512, 224), (0, 200)), "hivefar": ((512, 224), (0, 200)),
}

# The large enemies. What stands is put down with its feet on the lowest row.
IRON = {
    **dict.fromkeys(("gunship", "rotora", "rotorb", "gunshiplean", "rotorleana", "rotorleanb"), ((184, 104), (0, 104))),
    "crab": ((208, 128), (0, 126)), "crabheart": ((48, 40), (0, 40)),
    "strider": ((152, 88), (0, 88)), "stridea": ((152, 112), (0, 108)), "strideb": ((152, 112), (0, 108)),
    "warden": ((128, 88), (0, 88)), "wardenstand": ((128, 56), (0, 52)), "wardencrouch": ((128, 56), (0, 52)),
}

FLESH = {
    "brutea": ((128, 120), (0, 116)), "bruteb": ((128, 120), (0, 116)), "brutec": ((128, 120), (0, 116)),
    "mother": ((192, 136), (0, 136)), "mothersac": ((64, 56), (0, 56)),
    "alien": ((256, 192), (0, 192)), "alienmaw": ((96, 80), (0, 80)),
}

# The large pictures between the stages: what is far away, and what stands before it.
VIEW = ((352, 144), (176, 112))
VIEWS = (
    ("dusk", ("titleview", "logo", "dropview", "plane", "jungleview", "junglehero")), ("cabin", ("cabinview", "cabinhero")),
    ("moon", ("railview", "railhero")), ("lab", ("labview", "labhero")), ("gore", ("nestview", "nesthero")),
    ("dawn", ("dawnview", "dawnhero")),
)

# Whatever is modelled, under which light, and its pieces.
ALL = (("coast", "coast", COAST), ("jungle", "jungle", JUNGLE), ("train", "night", TRAIN), ("works", "works", WORKS),
       ("lab", "lab", LAB), ("nest", "nest", NEST), ("iron", "coast", IRON), ("flesh", "nest", FLESH),
       *(("views", air, dict.fromkeys(names, VIEW)) for air, names in VIEWS))
