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

import pathlib
import sys

import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "clay"))

import cave
import effects
import farm
import house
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
from palettes import LAND, ROOM, STONE, TOWN, fit

AREAS = {
    "world": (world, LAND, TOWN),
    "village": (village, LAND, TOWN),
    "house": (house, ROOM, LAND),
    "cave": (cave, STONE),
}


def render(names):
    """Has Blender make the renders of these names, or all of them."""
    # The scenes take longest, so they are shared out first.
    everything = [*space.SCENES, *swatch.SHEETS, *space.people(), *space.MONSTERS, *space.PROPS, *space.THINGS,
                  *space.SURFACES, "logo"]
    farm.render(HERE / "render.py", RENDERS, names or everything)


def save_areas():
    """The tiles and maps of the areas, and what the game has to know of them."""
    starts = []
    for name, (area, *colors) in AREAS.items():
        stage, grounds = area.paint()
        ground, tops = stage.layers(np.isin(grounds, OPEN))
        starts.append(cut(fit(ground, *colors), fit(tops, *colors), grounds, name))
    write_grounds(starts)


def main():
    if sys.argv[1:] != ["--reduce"]:
        render(sys.argv[1:])
    save_areas()
    drawn = {"ui": ui.ui(), "dice": ui.dice(), "digits": ui.digits(), "font": ui.font(), "effects": effects.effects(),
             "slash": np.hstack([effects.slash(0), effects.slash(1)]), "logo": title.logo()}
    scenes = {name: scenery.scene(name) for name in space.SCENES}
    for name, sheet in {**drawn, **people.sheets(), **people.monsters(), **people.things(), **scenes}.items():
        save(sheet, f"{name}.png")


if __name__ == "__main__":
    main()
