"""Makes the pictures and maps of `examples/hard_landing`. Everybody and everything in it is a 3D
model, which Blender renders; fire and smoke are worked out in `blasts.py`. Pieces in `painted/` were
painted by `tools/pixel_forge`, and are taken instead of renders; `actors.py` makes sheets of the poses there.

Needs `pip install pillow numpy`, and Blender 5 for the renders: the program named by the
environment variable `BLENDER`, else the one on the path.

    python tools/landing_art/make.py                 renders everything
    python tools/landing_art/make.py palm-0 legs3    renders these again
    python tools/landing_art/make.py --reduce        uses the renders there are
    python tools/landing_art/make.py --reduce coast  only for this scenery, or "sprites"
"""

import pathlib
import sys

import numpy as np
from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
sys.path.append(str(HERE.parent / "clay"))

import actors  # noqa: E402
import blasts  # noqa: E402
import casts  # noqa: E402
import develop  # noqa: E402
import farm  # noqa: E402
import inks  # noqa: E402
import levels  # noqa: E402
import signs  # noqa: E402
import skies  # noqa: E402
import terrain  # noqa: E402
import ways  # noqa: E402

RENDERS = HERE.parents[1] / "target/landing_art"
GAME = HERE.parents[1] / "examples/hard_landing"


def save(name: str, picture: np.ndarray) -> None:
    Image.fromarray(picture).save(GAME / "gfx" / f"{name}.png", optimize=True)


def sprites() -> None:
    painted = actors.sheets()
    for name, pictures in painted.items():
        save(name, develop.sheet(pictures, 12 if name == "body" else 0))
    for name, cast in casts.CASTS.items():
        if not cast.air and not name.startswith("body") and name not in painted:
            save(name, develop.sheet([develop.sprite(f"{name}{i}") for i in range(cast.count)]))
    for name, draw in blasts.SHEETS.items():
        save(name, develop.sheet(draw()))
    save("letters", signs.letters())
    save("signs", signs.signs())
    save("font", signs.font())
    save("cells", signs.cells())


def scenery(name: str) -> None:
    """The tiles, the maps, the maps of what one stands on, and the picture behind."""
    plan = ways.SCENERIES[name]
    if isinstance(plan, ways.Arena):
        arena(name, plan)
        return
    lands = {way: build() for way, build in plan.ways.items()}
    behind = backdrop(plan.behind, plan.drowned, *plan.around)
    near = terrain.Sheet([terrain.lit(land.light, land.there, plan.middle) for land in lands.values()], plan.near)
    far = terrain.Sheet([(seen_far(behind, plan), behind.there)], plan.far, 0 if clean(plan) else 0.03)
    report(name, near, far)
    near_picture, far_picture = terrain.colored([near, far], (() if plan.middle else terrain.own_inks(near), fixed_inks(plan)))
    save(name, near_picture)
    save(f"{name}_far", far_picture)
    for (way, land), grid in zip(lands.items(), near.grids):
        write(way, name, grid)
        write(f"{way}_solid", "cells", land.solid)
    write(f"{name}_far", f"{name}_far", far.grids[0])


def view(name: str) -> None:
    """A picture between two stages: what is far away, and what stands before it."""
    far_piece, near_piece = ways.VIEWS[name]
    near = terrain.Sheet([seen(near_piece, 1)], ways.VIEW_TILES // 2, 0)
    far = terrain.Sheet([seen(far_piece, 2)], ways.VIEW_TILES - len(near.tiles), 0)
    report(name, near, far)
    for sheet, part in ((near, "near"), (far, "far")):
        save(f"{name}_{part}", terrain.placed(sheet))
        write(f"{name}_{part}", f"{name}_{part}", sheet.grids[0])


def seen(name: str, count: int) -> tuple[np.ndarray, np.ndarray]:
    """One of the two parts of a view. What was painted has its colours already, and others get `count` palettes."""
    if not terrain.is_painted(name):
        return terrain.painted(*terrain.piece(name), count)
    return terrain.staged(name, casts.CASTS[f"{name}-"].size, ways.STAGED[name])


def clean(plan) -> bool:
    """Whether what is behind has its colours already: it was painted, or see `skies.py`."""
    return all(piece in skies.RAMPS or terrain.is_painted(piece) for piece, *_ in plan.behind)


def fixed_inks(plan):
    """The colours that the picture behind has to keep, and in an arena those of the ground on it."""
    if not clean(plan):
        return ()
    behind = {piece for piece, *_ in plan.behind}
    painted = {piece for piece in behind if terrain.is_painted(piece)}
    found = [skies.palette(sorted(behind - painted)), *(terrain.inks_of(piece) for piece in sorted(painted))]
    own = getattr(plan, "own", ())
    return np.unique(np.concatenate([*found, skies.numbered(own)] if own else found))


def seen_far(behind: terrain.Land, plan) -> np.ndarray:
    """What is behind in Oklab."""
    if clean(plan):
        return inks.to_lab(behind.light)
    return terrain.lit(behind.light, behind.there, plan.middle_far)[0]


def backdrop(pieces: ways.Behind, drowned: int, wide: int, high: int) -> terrain.Land:
    behind = terrain.Land(wide, high)
    for piece, row, *column in pieces:
        # What is there once may go on at the other side.
        places = (column[0], column[0] - wide) if column else range(0, wide, terrain.width_of(piece))
        for x in places:
            behind.put(piece, x, row)
    if drowned:
        behind.drown(drowned)
    return behind


def arena(name: str, plan: ways.Arena) -> None:
    """The ruler of a place, and the ground together with what is behind it."""
    land = plan.land()
    scene = backdrop(plan.behind, plan.drowned, land.width, land.height)
    ground, there = terrain.lit(skies.swapped(land.light, plan.instead), land.there, plan.middle)
    picture = seen_far(scene, plan)
    picture[there] = ground[there]
    pictures = {piece: terrain.joined(parts) for piece, parts in plan.ruler.items()}
    for piece, x, y in plan.patches:
        pictures[piece] = terrain.patched(pictures[next(iter(plan.ruler))], terrain.piece(piece), x, y)
    near = terrain.Sheet([terrain.lit(*picture, plan.middle_ruler) for picture in pictures.values()], plan.near)
    far = terrain.Sheet([(picture, scene.there | there)], plan.far, 0.04 if plan.middle else 0)
    report(name, near, far)
    near_picture, far_picture = terrain.colored([near, far], (() if plan.middle_ruler else terrain.own_inks(near), fixed_inks(plan)))
    save(name, near_picture)
    save(f"{name}_at", far_picture)
    for piece, grid in zip(pictures, near.grids):
        write(piece, name, grid)
    write(f"{name}_at", f"{name}_at", far.grids[0])
    write(f"{name}_at_solid", "cells", land.solid)


def report(name: str, near: terrain.Sheet, far: terrain.Sheet) -> None:
    print(f"{name}: {near.found} tiles near and {far.found} far, reduced to {len(near.tiles)} and {len(far.tiles)}")


def write(name: str, sheet: str, rows: np.ndarray) -> None:
    levels.write(GAME / "maps" / f"{name}.map", ["Made by tools/landing_art.", f"tiles gfx/{sheet}.png"],
                 [["." if cell < 0 else cell for cell in row] for row in rows])


def main() -> None:
    names = sys.argv[1:]
    if names[:1] != ["--reduce"]:
        farm.render(HERE / "render.py", RENDERS, names or casts.names())
        names = []
    for name in names[1:] or ["sprites", *ways.SCENERIES, *ways.VIEWS]:
        if name == "sprites":
            sprites()
        elif name in ways.VIEWS:
            view(name)
        else:
            scenery(name)


if __name__ == "__main__":
    main()
