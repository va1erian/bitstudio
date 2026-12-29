"""The Glass Road, from its pier over the dunes to the bridge of Brightholm, put together
from the renders of `terrace.py`."""

from bright import SHADES, covered, railing
from core import paste
from kit import Kit, Yard
from palettes import GLAZED, LAND, PEOPLE
from plans_bright import GLASS_ROAD as PLAN
from swatch import laid
from village import cells, grounds

GROUND = {":": "open", "_": "path", "J": "path", "i": "tall", "~": "water", "@": ""}
# The boat has the red of her sail from the people.
SHIP = f"{LAND} {PEOPLE}"
# What stands on a cell, and how far its middle is from the left of it.
PLACES = {"p": ("glass_pylon", 8), "X": ("shard", 8), "M": ("looking_glass", 16)}


def paint_ground(kit):
    """The dunes and the sea, and the road of glass on them."""
    picture = laid(kit.piece("road_ground", LAND, dither=0.02), "road", PLAN)
    # The pier is half as wide as the jetty of the others.
    reeds, pier = kit.piece("reeds", LAND)[8:24, 16:32], kit.piece("jetty", LAND)[:16, 8:24]
    way = kit.piece("glass_way", GLAZED, dither=0.0)
    for x, y in cells(PLAN, "i"):
        paste(picture, reeds, x * 16, y * 16)
    for x, y in cells(PLAN, "J"):
        paste(picture, pier, x * 16, y * 16)
    for x, y in cells(PLAN, "_"):
        paste(picture, way[(y % 2 + 1) * 16 :, (x % 2 + 1) * 16 :][:16, :16], x * 16, y * 16)
    for x, y in cells(PLAN, "@"):
        picture[y * 16 : y * 16 + 16, x * 16 : x * 16 + 16] = 0
    return picture


def paint():
    """The stage of the road, and what each cell is."""
    kit = Kit(GLAZED, LAND, shades=SHADES)
    for name in ("glass_pylon", "shard", "looking_glass", "glass_rail"):
        kit.piece(name, GLAZED, dither=0.0)
    yard = Yard(kit, paint_ground(kit))
    for letter, (name, middle) in PLACES.items():
        for x, y in cells(PLAN, letter):
            yard.add(name, x * 16 + middle, y * 16 + 14)
    for thing in railing(kit, PLAN):
        yard.add(*thing)
    # The king's boat beside the end of the pier, and her plank.
    x, y = cells(PLAN, "J")[-1]
    for name, right, up in (("kings_boat", 82, -4), ("plank", 24, 24)):
        kit.piece(name, SHIP)
        yard.add(kit.thing(name, shadow=False), x * 16 + right, y * 16 - up)
    stage = yard.show()
    kinds = grounds(PLAN, GROUND)
    for x, y in cells(PLAN, "M"):
        # Nor behind it, where nobody would be seen.
        kinds[y][x + 1] = kinds[y - 1][x] = kinds[y - 1][x + 1] = "closed"
    return stage, covered(stage, kinds)
