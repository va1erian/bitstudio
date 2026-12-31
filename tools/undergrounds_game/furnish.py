"""Which things stand and hang in which room. Each has a theme, so that one knows a larder from a prison; what is
where in it was drawn by lot once, and stays so.
"""

import random

import decor

# What hangs on the walls of a room, what stands where its plan has an `x`, what lies on the floor as (what, column,
# row), and what hangs from beams. A name that is there twice comes more often.
THEMES = {
    "up": (("tools", "roots", "notes", "niche_a", "banner_red", "shackles"), ("cart", "logs", "crates"), (("straw", 3, 8), ("puddle", 13, 7)), ("hoist",)),
    "down": (("pipes", "niche_b", "banner_blue", "shackles", "roots"), ("statue",), (("puddle", 3, 9), ("bones", 14, 3)), ("cage",)),
    "job": (("banner_red", "niche_a", "banner_red", "shelf_a", "notes"), ("books",), (("rug", 8, 6),), ()),
    "fight_pit": (("shackles", "banner_red", "niche_b", "window", "tools"), ("tuns", "crates"), (("bones", 3, 8), ("straw", 13, 6)), ("cage", "hoist")),
    "fight_fire": (("larder", "shackles", "banner_blue", "niche_a", "pipes"), ("logs",), (("straw", 11, 9), ("bones", 13, 4)), ("cage",)),
    "fight_barrels": (("casks", "casks", "shelf_b", "larder", "tools"), ("tuns", "sacks"), (("puddle", 8, 6), ("straw", 3, 4)), ("hoist",)),
    "fight_ledge": (("roots", "window", "shackles", "niche_b", "banner_blue"), ("crates",), (("bones", 2, 6), ("puddle", 14, 6)), ("cage", "hoist")),
    "cross_cracks": (("roots", "window", "niche_b", "banner_red"), ("crates",), (), ("cage", "hoist")),
    "cross_cells": (("shackles", "shackles", "window", "niche_b", "notes"), ("crates",), (("bones", 8, 1),), ("cage", "cage")),
    "cross_bridges": (("roots", "tools", "window", "pipes"), ("crates",), (("puddle", 2, 1),), ("hoist", "hoist")),
    "riddle_weights": (("pipes", "tools", "notes", "pipes", "niche_a"), ("cart",), (("puddle", 8, 7), ("straw", 3, 10)), ("hoist", "hoist")),
    "riddle_wall": (("tools", "roots", "pipes", "shelf_b", "window"), ("cart",), (("straw", 8, 5), ("puddle", 14, 6)), ("hoist",)),
    "store": (("shelf_a", "casks", "larder", "shelf_b", "casks"), ("sacks", "tuns", "crates"), (("straw", 5, 7), ("straw", 12, 8)), ("hoist",)),
    "hearth": (("larder", "shelf_a", "banner_red", "window", "shelf_b", "notes"), ("table", "sacks", "table", "logs"), (("rug", 8, 7), ("straw", 13, 5)), ()),
}
# The bays between the pillars of a wall: how far their middle is from the door, on long walls and on short ones.
LONG, SHORT = (-23, -17, -8.8, 8.8, 17, 23), (-17.5, -8.8, 8.8, 17.5)
# From here on the middle of something is about 40 pixels high.
FAR = 19
# As many as a PlayStation has time for.
MOST_HUNG = 8
# What stands on the floor although it is on a wall.
STANDS = ("casks", "pipes", "roots")
IN_X, IN_Z, YAWS = 30, 22, {"n": 0, "e": 16384, "s": 32768, "w": 49152}


def folder(mesh: str) -> str:
    kits = (decor.WALL, decor.FLOOR, decor.FLAT, decor.ABOVE)
    return "decor" if any(mesh in kit for kit in kits) else "rooms"


def files(mesh: str) -> str:
    """What the line of a mesh says of its files. Those with many faces have another one far away."""
    path = f"models/{folder(mesh)}/{mesh}"
    has_far = any(mesh in kit for kit in (decor.WALL, decor.FLOOR, decor.ABOVE)) or mesh == "pillar"
    return f"{path}.mesh" + (f" beyond {FAR} {path}_far.mesh" if has_far else "")


def place(column: int, row: int) -> tuple:
    return column * 4 - 32, 24 - row * 4


def before_wall(side: str, along: float) -> tuple:
    """A place at a wall, for something whose right is `along` it as seen from the room."""
    return {"n": (along, IN_Z), "e": (IN_X, -along), "s": (-along, -IN_Z), "w": (-IN_X, along)}[side]


def is_free(rows: list, x: float, z: float, stands: bool) -> bool:
    """Whether a bay has no stair, no wall inside of the room, and a floor if it needs one."""
    for off in (-2, 0, 2):
        for column, row in (((x + off + 34) / 4, (26 - z) / 4), ((x + 34) / 4, (26 - z - off) / 4)):
            column, row = min(max(int(column), 1), 15), min(max(int(row), 1), 11)
            letter = rows[row][column]
            if letter in "UWGHx" or (stands and letter in ":chDjo"):
                return False
    return True


def furnish(name: str, rows: list) -> list:
    """All of it, as (mesh, where) for the level."""
    walls, floor, flat, above = THEMES[name]
    chance, put = random.Random(name), []
    bays = [(side, along) for side, places in (("n", LONG), ("s", LONG), ("e", SHORT), ("w", SHORT)) for along in places]
    chance.shuffle(bays)
    hung = 0
    for side, along in bays:
        x, z = before_wall(side, along)
        thing = walls[hung % len(walls)]
        if hung < MOST_HUNG and is_free(rows, x, z, thing in STANDS):
            put.append((thing, f"{x:g} 0 {z:g} yaw={YAWS[side]} ghost name=decor"))
            hung += 1
    count = 0
    for row, letters in enumerate(rows):
        for column, letter in enumerate(letters):
            x, z = place(column, row)
            if letter == "x":
                thing = floor[count % len(floor)]
                put += [(thing, f"{x} 0 {z} yaw={to_middle(x, z)} ghost name=decor"), ("block", f"{x} 0 {z} hidden")]
                count += 1
            elif letter == "P":
                put += [("pillar", f"{x} 0 {z} ghost name=decor"), ("column", f"{x} 0 {z} hidden")]
            elif letter == "U" and rows[row][column - 1] != "U":
                put.append(("stair_up", f"{x + 4} 0 {IN_Z} ghost name=decor"))
    for thing, column, row in flat:
        x, z = place(column, row)
        put.append((thing, f"{x} 0 {z} yaw={chance.randrange(4) * 16384 if thing != 'rug' else 0} ghost behind=8 name=decor"))
    for thing, x in zip(above, chance.sample((-13, 13), 2)):
        put.append((thing, f"{x} 0 {chance.choice((-9, 6, 11))} yaw={chance.randrange(65536)} ghost name=decor"))
    for x, z, yaw in chance.sample(((IN_X, IN_Z, 0), (IN_X, -IN_Z, 16384), (-IN_X, -IN_Z, 32768), (-IN_X, IN_Z, 49152)), 2):
        put.append(("web", f"{x} 0 {z} yaw={yaw} ghost name=decor"))
    return put


def to_middle(x: float, z: float) -> int:
    """The way something looks that stands at the edge of a room, so that its front is seen: models look to the south."""
    if abs(z) * IN_X > abs(x) * IN_Z:
        return 0 if z > 0 else 32768
    return 16384 if x > 0 else 49152
