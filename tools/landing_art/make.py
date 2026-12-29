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
import levels  # noqa: E402
import scenes  # noqa: E402
import signs  # noqa: E402
import terrain  # noqa: E402
import ways  # noqa: E402

RENDERS = HERE.parents[1] / "target/landing_art"
GAME = HERE.parents[1] / "examples/hard_landing"


def save(name: str, picture: np.ndarray) -> None:
    Image.fromarray(picture).save(GAME / "gfx" / f"{name}.png", optimize=True)


def figures() -> dict[str, np.ndarray]:
    """The sheets of all that moves, and of the letters."""
    painted = actors.sheets()
    made = {name: develop.sheet(pictures, 12 if name == "body" else 0) for name, pictures in painted.items()}
    for name, cast in casts.CASTS.items():
        if not cast.air and not name.startswith("body") and name not in painted:
            made[name] = develop.sheet([develop.sprite(f"{name}{i}") for i in range(cast.count)])
    for name, draw in blasts.SHEETS.items():
        made[name] = develop.sheet(draw())
    return made | {"letters": signs.letters(), "signs": signs.signs()}


def sprites() -> None:
    for name, picture in figures().items():
        save(name, picture)
    save("font", signs.font())
    save("cells", signs.cells())


def scenery(name: str) -> None:
    """The tiles, the maps, the maps of what one stands on, and the picture behind."""
    scene = scenes.of(name)
    parts = scene.near, scene.far
    near, far = (terrain.Sheet(list(part.pictures.values()), part.most, part.dither) for part in parts)
    report(name, near, far)
    fixed = [terrain.own_inks(sheet) if part.fixed is None else part.fixed for sheet, part in zip((near, far), parts)]
    for part, sheet, picture in zip(parts, (near, far), terrain.colored([near, far], tuple(fixed))):
        save(part.sheet, picture)
        for shown, grid in zip(part.pictures, sheet.grids):
            write(shown, part.sheet, grid)
    for shown, solid in scene.solid.items():
        write(f"{shown}_solid", "cells", solid)


def view(name: str) -> None:
    """A picture between two stages: what is far away, and what stands before it."""
    pictures = scenes.view(name)
    near = terrain.Sheet([pictures[f"{name}_near"]], ways.VIEW_TILES // 2, 0)
    far = terrain.Sheet([pictures[f"{name}_far"]], ways.VIEW_TILES - len(near.tiles), 0)
    report(name, near, far)
    for sheet, part in ((near, "near"), (far, "far")):
        save(f"{name}_{part}", terrain.placed(sheet))
        write(f"{name}_{part}", f"{name}_{part}", sheet.grids[0])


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
