"""Makes all pictures and maps of Emberfall.

People, monsters, areas and scenes are 3D models. Blender renders them, and they are
reduced to the colours and tiles of the consoles. Only the letters, the windows, the
dice and the marks of `effects.py` are drawn. Needs `pip install pillow numpy`, and
Blender 5 for the renders: the program named by the environment variable `BLENDER`,
else the one on the path.

    python tools/emberfall_art/make.py                    renders everything
    python tools/emberfall_art/make.py knight-front tree  renders these again
    python tools/emberfall_art/make.py --reduce           uses the renders there are
"""

import concurrent.futures
import pathlib
import sys

import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "clay"))

import bright
import castle
import cave
import coast
import effects
import farm
import glassroad
import haven
import house
import lamphouse
import mountains
import parlour
import people
import scenery
import space
import swatch
import title
import ui
import village
import world
from areas import OPEN, cut, write_grounds
from core import save
from develop import RENDERS
from palettes import FROST, GARDEN, GLAZED, HALL, HARBOUR, LAND, ROOM, STONE, TOWN, fit
from thrift import saved

AREAS = {
    "world": (world, LAND, TOWN),
    "village": (village, LAND, TOWN),
    "house": (house, ROOM, LAND),
    "cave": (cave, STONE),
    "mountains": (mountains, LAND, TOWN),
    "castle": (castle, HALL, ROOM),
    "coast": (coast, FROST, HARBOUR),
    "haven": (haven, FROST, HARBOUR),
    "brightholm": (bright, GLAZED, GARDEN),
    "parlour": (parlour, GLAZED, GARDEN),
    "glassroad": (glassroad, LAND, GLAZED),
    "lamphouse": (lamphouse, GLAZED, GARDEN),
}
# How many tiles the ground of an area may take, where it would take more than there are.
MOST = {"mountains": 695, "brightholm": 730}

# Where the boat goes: see `sail.rv`.
SAILED = ("world", "coast")


def render(names):
    """Has Blender make the renders of these names, or all of them."""
    # The scenes take longest, so they are shared out first.
    everything = [*space.SCENES, *swatch.SHEETS, *space.people(), *space.MONSTERS, *space.PROPS, *space.THINGS,
                  *space.SURFACES, "logo"]
    farm.render(HERE / "render.py", RENDERS, names or everything)


def save_area(name):
    """The tiles and the map of an area; returns what `write_grounds` needs of it."""
    area, *colors = AREAS[name]
    stage, grounds = area.paint()
    # The boat passes behind the trees of a shore.
    free = [*OPEN, "water"] if name in SAILED else OPEN
    ground, tops = stage.layers(np.isin(grounds, free))
    ground, tops = fit(ground, *colors), fit(tops, *colors)
    return cut(saved(ground, MOST[name]) if name in MOST else ground, tops, grounds, name)


def save_areas():
    """The tiles and maps of the areas, and what the game has to know of them."""
    # Each area is painted by a process of its own.
    with concurrent.futures.ProcessPoolExecutor(8) as pool:
        write_grounds(list(pool.map(save_area, AREAS)))


def main():
    if sys.argv[1:] != ["--reduce"]:
        render(sys.argv[1:])
    save_areas()
    drawn = {"ui": ui.ui(), "dice": ui.dice(), "digits": ui.digits(), "font": ui.font(), "effects": effects.effects(),
             "glint": effects.glint(),
             "slash": np.hstack([effects.slash(0), effects.slash(1)]), "logo": title.logo(),
             "dead_hearth": haven.dead_hearth(), "beam": lamphouse.beam(), "mirrors": lamphouse.sprites()}
    scenes = {name: scenery.scene(name) for name in space.SCENES}
    for name, sheet in {**drawn, **people.sheets(), **people.monsters(), **people.things(), **scenes}.items():
        save(sheet, f"{name}.png")


if __name__ == "__main__":
    main()
