"""The places of the game: which pieces stand where, and which picture is behind them. What lives
there is placed in BitStudio's map editor, whose lines the maps keep."""

import dataclasses
from collections.abc import Callable

import baseway
import coastway
import deepway
import jungleway
from terrain import Land

# Pieces for the back playfield, and the row of cells at which the origin of each is. A piece with a column too
# is there once; the others go on from side to side.
Behind = tuple[tuple[str, int] | tuple[str, int, int], ...]


@dataclasses.dataclass(frozen=True)
class Scenery:
    """The places that share a sheet of tiles, and what is far behind them."""
    # The names of the maps, and what builds them.
    ways: dict[str, Callable[[], Land]]
    behind: Behind
    # The row of cells from which on the picture behind repeats itself downwards, if any.
    drowned: int = 0
    # How many tiles the level and the picture behind it may have.
    near: int = 510
    far: int = 330
    # The lightness of both, from 0 to 1.
    # None: the pieces were painted, and keep their light and their colours.
    middle: float | None = 0.48
    middle_far: float = 0.37
    # How large the picture behind is, in cells.
    around: tuple[int, int] = (64, 28)


@dataclasses.dataclass(frozen=True)
class Arena:
    """A place whose ruler is as large as the screen, and has a playfield alone. The other shows
    the ground together with what is behind it."""
    land: Callable[[], Land]
    behind: Behind
    drowned: int
    # The pictures of the ruler. One that is made of several names each and the row of cells where
    # it is, the farthest first.
    ruler: dict[str, tuple[tuple[str, int], ...]]
    # Pictures that replace a part of the first one, and the cell of it where each is.
    patches: tuple[tuple[str, int, int], ...] = ()
    near: int = 280
    far: int = 560
    # The lightness of the ground, of what is behind it and of the ruler, as above.
    middle: float | None = 0.48
    middle_far: float = 0.36
    middle_ruler: float | None = 0.5
    # Colours of the ground that the picture behind does not have, as in `skies.RAMPS`.
    own: tuple[str, ...] = ()
    # Colours of painted pieces for which there is no room, each with the one it becomes where the nearest
    # would be of another hue.
    instead: tuple[tuple[str, str], ...] = ()


def _alone(*names: str) -> dict[str, tuple[tuple[str, int], ...]]:
    return {name: ((name, 0),) for name in names}


# The clouds go by themselves down to row 10: see `behind.rv`. The sea begins at row 18, and the ships lie on it.
COAST_BEHIND = (
    ("cloudstreak", 1, 13), ("cloudbank", 3, 1), ("cloudlong", 5, 25), ("cloudsmall", 3, 45), ("cloudstreak", 8, 51),
    ("isle", 15, 26), ("island", 12, 1), ("isle", 15, 49), ("sea", 18), ("battleship", 14, 31), ("destroyer", 15, 53),
)

# The dark of the rock, two greens for leaves, and wood.
COAST_GROUND = ("343434", "577434", "90ac57", "905734")
# The shadow of the leaves and the rims of the rock would be the blue of the sea.
COAST_INSTEAD = (("345734", "343434"), ("575774", "745774"))

SCENERIES: dict[str, Scenery | Arena] = {
    "coast": Scenery({"beach": coastway.beach, "seawall": coastway.seawall}, COAST_BEHIND, 0, 520, 360, middle=None),
    "gunship": Arena(coastway.landing, COAST_BEHIND, 0, {
        "gunshipa": (("gunship", 0), ("rotora", 0)), "gunshipb": (("gunship", 0), ("rotorb", 0)),
        "gunshipleana": (("gunshiplean", 0), ("rotorleana", 0)), "gunshipleanb": (("gunshiplean", 0), ("rotorleanb", 0)),
    }, (), 370, 490, middle=None, middle_ruler=None, own=COAST_GROUND, instead=COAST_INSTEAD),
    "crab": Arena(coastway.harbour, COAST_BEHIND, 0, _alone("crab"), (("crabheart", 10, 7),), middle=None, middle_ruler=None, own=COAST_GROUND, instead=COAST_INSTEAD),
    "jungle": Scenery({"swamp": jungleway.swamp}, (("junglefar", 25),)),
    "strider": Arena(jungleway.clearing, (("junglefar", 25),), 0, {"stridera": (("stridea", 7), ("strider", 0)), "striderb": (("strideb", 7), ("strider", 0))}, (), 330, 510),
    "falls": Scenery({"rapids": jungleway.falls, "pool": jungleway.pool}, (("fallsfar", 25),), 26, around=(64, 32)),
    "train": Scenery({"train": baseway.train, "twins": baseway.twins}, (("trainfar", 21),)),
    "works": Scenery({"works": baseway.works}, (("worksfar", 25),)),
    "warden": Arena(baseway.foundry, (("worksfar", 25),), 0, {"wardena": (("wardenstand", 7), ("warden", 0)), "wardenb": (("wardencrouch", 6), ("warden", 0))}, (), 330, 510),
    "lab": Scenery({"ward": deepway.ward}, (("labfar", 25),)),
    "brute": Arena(deepway.theatre, (("labfar", 25),), 0, _alone("brutea", "bruteb", "brutec"), (), 420, 400),
    "shaft": Scenery({"shaft": deepway.shaft}, (("shaftfar", 0),), around=(64, 32)),
    "mother": Arena(lambda: Land(64, 32), (("shaftfar", 0),), 0, _alone("mother", "lift"), (("mothersac", 8, 7),), 460, 330),
    "nest": Scenery({"nest": deepway.nest, "spine": deepway.spine}, (("nestfar", 25),)),
    "hive": Scenery({"hive": deepway.hive}, (("hivefar", 25),)),
    "alien": Arena(deepway.throne, (("hivefar", 25),), 0, _alone("alien"), (("alienmaw", 10, 14),), 470, 360),
}

# The pictures between the stages: what is far away and what is near in each.
VIEWS = {
    "title": ("titleview", "logo"), "drop": ("dropview", "plane"), "cabin": ("cabinview", "cabinhero"),
    "temple": ("jungleview", "junglehero"), "rail": ("railview", "railhero"), "tubes": ("labview", "labhero"),
    "throat": ("nestview", "nesthero"), "dawn": ("dawnview", "dawnhero"),
}
# Where the upper left corner of a painted piece lies in its view; what is below the view is not seen. What is far
# is as wide as the widest screen, in the middle of the view: `views.rv` keeps it there.
STAGED = {"dropview": (16, 0), "plane": (40, 8), "cabinview": (16, 0), "cabinhero": (28, -2)}
# The tiles that a Super Nintendo has beside the letters.
VIEW_TILES = 860
