"""Makes all pictures and maps of Emberfall.

The people, the village and the inside of its houses are 3D models. Blender renders
them, and they are reduced to the colours and tiles of the consoles. All else is
painted. Needs `pip install pillow numpy`, and Blender 5 for the renders: the program
named by the environment variable `BLENDER`, else the one on the path.

    python tools/emberfall_art/make.py                    renders and paints everything
    python tools/emberfall_art/make.py knight-front tree  renders these again
    python tools/emberfall_art/make.py --reduce           uses the renders there are
"""

import pathlib
import sys

import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "clay"))

import bandit
import bosses
import camp
import cave
import effects
import farm
import foes
import house
import people
import scenery
import things
import title
import ui
import village
import space
import world
from areas import OPEN, cut, write_grounds
from core import save
from develop import RENDERS
from palettes import EVENING, FIRE, LAND, NIGHT, ROOM, SKY, STONE, TOWN, WILDS, WOODS, fit

AREAS = {
    "world": (world, LAND, TOWN),
    "village": (village, LAND, TOWN),
    "house": (house, ROOM, LAND),
    "cave": (cave, STONE),
}
SCENES = {"meadow": EVENING, "woods": WOODS, "wilds": WILDS, "cavern": STONE, "lair": FIRE}


def parts(picture, size):
    """Cuts a large monster into squares, row by row: a sprite has at most 64 dots."""
    rows = np.split(picture, picture.shape[0] // size)
    return np.hstack([square for row in rows for square in np.split(row, row.shape[1] // size, axis=1)])


def render(names):
    """Has Blender make the renders of these names, or all of them."""
    farm.render(HERE / "render.py", RENDERS, names or [*space.people(), *space.THINGS, *space.SURFACES])


def main():
    if sys.argv[1:] != ["--reduce"]:
        render(sys.argv[1:])
    starts = []
    for name, (area, *colors) in AREAS.items():
        stage, grounds = area.paint()
        ground, tops = stage.layers(np.isin(grounds, OPEN))
        starts.append(cut(fit(ground, *colors), fit(tops, *colors), grounds, name))
    write_grounds(starts)
    for name, sheet in people.sheets().items():
        save(sheet, f"{name}.png")
    save(bandit.sheet(), "bandit.png")
    save(ui.ui(), "ui.png")
    save(ui.dice(), "dice.png")
    save(ui.digits(), "digits.png")
    save(ui.font(), "font.png")
    save(things.things(), "things.png")
    save(effects.effects(), "effects.png")
    save(np.hstack([effects.fire(turn) for turn in range(3)]), "fire.png")
    save(np.hstack([effects.slash(0), effects.slash(1)]), "slash.png")
    save(parts(bosses.wyrm(), 48), "wyrm.png")
    for foe in (foes.slime, foes.bat, foes.wolf, foes.wisp, bosses.golem, bosses.wyrm_asleep):
        save(foe(), f"{foe.__name__}.png")
    save(bosses.bandit(), "bandit_armed.png")
    for name, scene in scenery.SCENES.items():
        save(fit(scenery.behind(scene), SCENES[name]), f"{name}.png")
    save(fit(camp.camp(), NIGHT), "camp.png")
    save(fit(title.land(), SKY), "title.png")
    save(title.logo(), "logo.png")


if __name__ == "__main__":
    main()
