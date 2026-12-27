"""The mine of Oster, put together from the renders of `grotto.py` and `pitwork.py`."""

from cave import enlarged, shade_foot
from cliffs import folded
from core import paste, tiled
from kit import Kit, Yard
from palettes import GEARS, PIT
from plans_oster import MINE as PLAN
from swatch import laid
from village import cells, grounds

GROUND = {",": "open", "=": "open", "~": "ice"}
# The rock around the rooms, whose dark parts are all as dark as the void.
RIM = "c0 c2 c3 c4 c5"
ROCKY = "c0 c1 c2 c3 c4 c5 k1 k2 k3 white"
PLACES = {"X": "cluster", "T": "pit_prop", "c": "pit_cart", "b": "barrel_frozen"}


def lay_walls(picture, cliff):
    """Walls are three cells high, and begin at the uppermost cell of rock."""
    for x, y in cells(PLAN, "%"):
        top = y
        while PLAN[top - 1, x] == "%":
            top -= 1
        part, side = (y - top) % 3 * 16, x % 2 * 16
        picture[y * 16 : y * 16 + 16, x * 16 : x * 16 + 16] = cliff[part : part + 16, side : side + 16]


def paint_ground(kit):
    """The floor, the walls, the rock around them, the rails and the lake of ice."""
    height, width = PLAN.shape
    picture = tiled(kit.piece("worn", ROCKY, dither=0.02), width * 16, height * 16).copy()
    void, lake = enlarged(PLAN == "@"), enlarged(PLAN == "~")
    picture[void] = laid(kit.piece("mine_rim", RIM), "mine", PLAN)[void]
    picture[lake] = laid(kit.piece("pit_ice", ROCKY), "ice", PLAN)[lake]
    lay_walls(picture, kit.piece("cliff", ROCKY))
    shade_foot(kit, picture, ~void & ~lake & ~enlarged(PLAN == "%"))
    rails = kit.piece("pit_rails")[8:24, 16:32]
    for x, y in cells(PLAN, "="):
        paste(picture, rails, x * 16, y * 16)
    return picture


def paint():
    """The stage of the mine, and what each cell is."""
    kit = Kit(PIT)
    kit.piece("cluster", ROCKY)
    kit.piece("cold_engine", GEARS)
    yard = Yard(kit, paint_ground(kit))
    for letter, name in PLACES.items():
        for x, y in cells(PLAN, letter):
            yard.add(kit.thing(name, shadow=letter != "T"), x * 16 + 8, y * 16 + 15)
    engine = cells(PLAN, "E")
    yard.add(folded(kit, "cold_engine"), (engine[0][0] + 3) * 16, (engine[-1][1] + 1) * 16 - 2)
    for x, y in cells(PLAN, ","):
        if (x * 7 + y * 11) % 23 == 0:
            yard.add("pebbles", x * 16 + 8, y * 16 + 12)
    return yard.show(), grounds(PLAN, GROUND)

