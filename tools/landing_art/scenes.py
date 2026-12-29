"""How each place and each view looks before its colours are reduced: which pictures share a sheet of tiles, and
the map that shows each. `make.py` makes the tiles of them, and `fine.py` those with more colours."""

import dataclasses

import numpy as np

import casts
import inks
import paintings
import skies
import terrain
import ways

Picture = tuple[np.ndarray, np.ndarray]


@dataclasses.dataclass
class Part:
    """The pictures that share the sheet of tiles `sheet`, in Oklab, by the names of their maps."""
    sheet: str
    pictures: dict[str, Picture]
    # How many tiles they may have, and how much they are dithered.
    most: int
    dither: float = 0
    # The colours that they need, whatever else is in them. None: they were painted, and have only those.
    fixed: np.ndarray | tuple | None = ()


@dataclasses.dataclass
class Scene:
    """What is near and what is far in a place, and what one stands on, by the names of its maps."""
    near: Part
    far: Part
    solid: dict[str, np.ndarray]


def of(name: str) -> Scene:
    """A place of the game."""
    plan = ways.SCENERIES[name]
    return _arena(name, plan) if isinstance(plan, ways.Arena) else _scenery(name, plan)


def _scenery(name: str, plan: ways.Scenery) -> Scene:
    lands = {way: build() for way, build in plan.ways.items()}
    behind = backdrop(plan.behind, plan.drowned, *plan.around)
    near = {way: terrain.lit(land.light, land.there, plan.middle) for way, land in lands.items()}
    far = {f"{name}_far": (_seen_far(behind, plan), behind.there)}
    return Scene(Part(name, near, plan.near, fixed=() if plan.middle else None),
                 Part(f"{name}_far", far, plan.far, 0 if _clean(plan) else 0.03, _fixed_inks(plan)),
                 {way: land.solid for way, land in lands.items()})


def _arena(name: str, plan: ways.Arena) -> Scene:
    """The ruler of a place, and the ground together with what is behind it."""
    land = plan.land()
    scene = backdrop(plan.behind, plan.drowned, land.width, land.height)
    ground, there = terrain.lit(skies.swapped(land.light, plan.instead), land.there, plan.middle)
    picture = _seen_far(scene, plan)
    picture[there] = ground[there]
    pictures = {piece: terrain.joined(parts) for piece, parts in plan.ruler.items()}
    for piece, x, y in plan.patches:
        pictures[piece] = terrain.patched(pictures[next(iter(plan.ruler))], terrain.piece(piece), x, y)
    near = {piece: terrain.lit(*each, plan.middle_ruler) for piece, each in pictures.items()}
    far = {f"{name}_at": (picture, scene.there | there)}
    return Scene(Part(name, near, plan.near, fixed=() if plan.middle_ruler else None),
                 Part(f"{name}_at", far, plan.far, 0.04 if plan.middle else 0, _fixed_inks(plan)), {f"{name}_at": land.solid})


def view(name: str) -> dict[str, Picture]:
    """What is near and what is far in a picture between two stages, by the names of their sheets and maps."""
    far, near = ways.VIEWS[name]
    return {f"{name}_near": _seen(near, 1), f"{name}_far": _seen(far, 2)}


def _seen(name: str, count: int) -> Picture:
    """One of the two parts of a view. What was painted has its colours already, and others get `count` palettes."""
    if not paintings.there_is(name):
        return terrain.painted(*terrain.piece(name), count)
    return terrain.staged(name, casts.CASTS[f"{name}-"].size, ways.STAGED[name])


def _clean(plan) -> bool:
    """Whether what is behind has its colours already: it was painted, or see `skies.py`."""
    return all(piece in skies.RAMPS or paintings.there_is(piece) for piece, *_ in plan.behind)


def _fixed_inks(plan):
    """The colours that the picture behind has to keep, and in an arena those of the ground on it."""
    if not _clean(plan) or paintings.in_full():
        return ()
    behind = {piece for piece, *_ in plan.behind}
    painted = {piece for piece in behind if paintings.there_is(piece)}
    found = [skies.palette(sorted(behind - painted)), *(terrain.inks_of(piece) for piece in sorted(painted))]
    own = getattr(plan, "own", ())
    return np.unique(np.concatenate([*found, skies.numbered(own)] if own else found))


def _seen_far(behind: terrain.Land, plan) -> np.ndarray:
    """What is behind in Oklab."""
    if _clean(plan):
        return inks.to_lab(behind.light)
    return terrain.lit(behind.light, behind.there, plan.middle_far)[0]


def backdrop(pieces: ways.Behind, drowned: int, wide: int, high: int) -> terrain.Land:
    """What is far behind a place."""
    behind = terrain.Land(wide, high)
    for piece, row, *column in pieces:
        # What is there once may go on at the other side.
        places = (column[0], column[0] - wide) if column else range(0, wide, terrain.width_of(piece))
        for x in places:
            behind.put(piece, x, row)
    if drowned:
        behind.drown(drowned)
    return behind
