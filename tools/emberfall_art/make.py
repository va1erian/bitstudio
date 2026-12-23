"""Paints all pictures and maps of Emberfall: python tools/emberfall_art/make.py"""

import numpy as np

import bosses
import camp
import cave
import effects
import fighters
import foes
import house
import people
import scenery
import things
import title
import ui
import village
import world
from areas import OPEN, cut, write_grounds
from core import save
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


def main():
    starts = []
    for name, (area, *colors) in AREAS.items():
        stage, grounds = area.paint()
        ground, tops = stage.layers(np.isin(grounds, OPEN))
        starts.append(cut(fit(ground, *colors), fit(tops, *colors), grounds, name))
    write_grounds(starts)
    for name, (who, frames) in people.SHEETS.items():
        save(people.sheet(who, frames), name)
    save(ui.ui(), "ui.png")
    save(ui.dice(), "dice.png")
    save(ui.digits(), "digits.png")
    save(ui.font(), "font.png")
    save(things.things(), "things.png")
    save(effects.effects(), "effects.png")
    save(np.hstack([effects.fire(turn) for turn in range(3)]), "fire.png")
    save(np.hstack([effects.slash(0), effects.slash(1)]), "slash.png")
    save(fighters.sheet(), "fighters.png")
    save(parts(bosses.wyrm(), 48), "wyrm.png")
    for foe in (foes.slime, foes.bat, foes.wolf, foes.wisp, bosses.golem, bosses.wyrm_asleep):
        save(foe(), f"{foe.__name__}.png")
    save(bosses.bandit(), "bandit_armed.png")
    for name, scene in scenery.SCENES.items():
        save(fit(scenery.behind(scene), SCENES[name]), f"{name}.png")
    save(fit(camp.camp(), NIGHT), "camp.png")
    save(camp.party(), "campers.png")
    save(fit(title.land(), SKY), "title.png")
    save(title.logo(), "logo.png")


if __name__ == "__main__":
    main()
