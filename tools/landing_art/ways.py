"""The places of the game: which pieces stand where, and which picture is behind them. What lives
there is placed in BitStudio's map editor, whose lines the maps keep."""

import dataclasses
from collections.abc import Callable

import baseway
import coastway
import deepway
import jungleway
from terrain import Land

# Pieces for the back playfield, and the row of cells at which the origin of each is.
Behind = tuple[tuple[str, int], ...]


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
    middle: float = 0.48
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
    middle: float = 0.48
    middle_far: float = 0.36


def _alone(*names: str) -> dict[str, tuple[tuple[str, int], ...]]:
    return {name: ((name, 0),) for name in names}


# The sea begins at row 18. It lies on the feet of the cliffs, and the ships on it.
COAST_BEHIND = (("clouds", 7), ("ridge", 18), ("cliffs", 18), ("sea", 18), ("fleet", 19))

SCENERIES: dict[str, Scenery | Arena] = {
    "coast": Scenery({"beach": coastway.beach, "seawall": coastway.seawall}, COAST_BEHIND, 24, 480, 400),
    "gunship": Arena(coastway.landing, COAST_BEHIND, 24, {
        "gunshipa": (("gunship", 0), ("rotora", 0)), "gunshipb": (("gunship", 0), ("rotorb", 0)),
        "gunshipleana": (("gunshiplean", 0), ("rotorleana", 0)), "gunshipleanb": (("gunshiplean", 0), ("rotorleanb", 0)),
    }, (), 430, 430),
    "crab": Arena(coastway.harbour, COAST_BEHIND, 24, _alone("crab"), (("crabheart", 10, 7),)),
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
# The tiles that a Super Nintendo has beside the letters.
VIEW_TILES = 860
