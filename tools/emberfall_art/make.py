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
from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "clay"))

import atlas
import dark
import effects
import farm
import fine
import haven
import lamphouse
import pavement
import pennant
import people
import pour
import saloons
import scenery
import space
import strait
import swatch
import title
import track
import ui
from areas import OPEN, cut, write_grounds
from awake import wake
from candlelight import candlelight
from colors import COLORS
from core import GFX, INDEX, NUMBER, save
from develop import RENDERS
from homes import HOMES, fires, moved
from palettes import LAND, ROOM, TOWN, fit
from pallor import pale
from places import AREAS, MOST, NIGHTS, ROOMS, sheets
from plans_rooms import HOUSES
from thrift import saved


def render(names):
    """Has Blender make the renders of these names, or all of them."""
    # The scenes take longest, so they are shared out first.
    everything = [*space.SCENES, *swatch.SHEETS, *space.people(), *space.MONSTERS, *space.RIDE, *space.PROPS, *space.THINGS,
                  *space.SURFACES, pavement.SHEET, *space.WORDS]
    farm.render(HERE / "render.py", RENDERS, names or everything)


def painted(name):
    """The ground, the tops and the kinds of the cells of an area."""
    area, *colors = (AREAS | ROOMS)[name]
    stage, grounds = area.paint()
    ground, tops = stage.layers(np.isin(grounds, OPEN))
    ground, tops = fit(ground, *colors), fit(tops, *colors)
    return saved(ground, MOST[name]) if name in MOST else ground, tops, grounds


def save_areas():
    """The tiles and maps of the areas, and what the game has to know of them."""
    # Each area is painted by a process of its own.
    with concurrent.futures.ProcessPoolExecutor(4) as pool:
        areas = dict(zip([*AREAS, *ROOMS], pool.map(painted, [*AREAS, *ROOMS])))
    known = {}
    for sheet, on_it in sheets().items():
        known |= dict.fromkeys(on_it, cut(sheet, {name: areas[name] for name in on_it}))
    write_grounds({name: known[name] for name in AREAS})
    return known


def relit(name, light):
    """A picture in another light, dot for dot."""
    picture = np.array(Image.open(GFX / f"{name}.png").convert("RGBA"))
    other = picture.copy()
    for color, rgb in COLORS.items():
        if f"{light}-{color}" in COLORS:
            same = (picture[..., :3] == rgb).all(axis=2) & (picture[..., 3] > 0)
            other[same, :3] = COLORS[f"{light}-{color}"]
    return other


def save_relit(picture, called):
    Image.fromarray(picture, "RGBA").save(GFX / f"{called}.png", optimize=True)


def numbers_of(name, palettes):
    """A picture of the game as numbers of colours, which are among those of its palettes."""
    picture = np.array(Image.open(GFX / f"{name}.png").convert("RGBA"))
    numbers = np.zeros(picture.shape[:2], NUMBER)
    for color in palettes.split():
        numbers[(picture == (*COLORS[color], 255)).all(axis=2)] = INDEX[color]
    return numbers


def save_other_lights(known):
    """The sheets that are there once more in other colours, once all that they are made from is there."""
    for name in NIGHTS:
        save_relit(relit(name, "moon"), f"night_{name}")
    save_relit(relit("cliff_fall", "moon"), "night_cliff_fall")
    save_relit(wake(relit("hearthrow", "sunny"), "hearthrow", known["hearthrow"][1]), "hearthrow_thawed")
    save(pale(numbers_of("village", f"{LAND} {TOWN}"), INDEX), "pale_village.png")
    save(candlelight(numbers_of("village", f"{LAND} {TOWN}"), known["village"][1]), "candle_square.png")
    burning = set().union(*(fires((GFX.parent / f"maps/{name}.map").read_text()) for name in HOUSES))
    for place in HOMES:
        save(moved(numbers_of("house", f"{ROOM} {LAND}"), INDEX, place, burning), f"{place}_house.png")
    # In Oster the fires go on shining.
    save(moved(numbers_of("dead_hearth", ROOM), INDEX, "frost"), "frost_dead_hearth.png")


def pictures():
    """Everything but areas and scenes, by the names of the files."""
    monsters, walkers, things = people.monsters(), people.sheets(), people.things()
    drawn = {"ui": ui.ui(), "dice": ui.dice(), "digits": ui.digits(), "font": ui.font(), "effects": effects.effects(),
             "glint": effects.glint(), "glimmer": effects.glimmer(), "embers": effects.embers(),
             "strike": effects.strike(), "tracks": effects.tracks(), "candle": effects.candle(),
             "ash": effects.ash(monsters["wisp"]), "odos_flag": pennant.odos_flag(), "draped": np.hstack([effects.draped(), effects.grandfather()]),
             "ysra": effects.ysra(walkers["captain"]),
             "slash": effects.slashes(), "logo": title.logo(), "the_end": title.logo("the_end"),
             "dead_hearth": haven.dead_hearth(), "dark": dark.circles(), **dark.halos(), "eye": dark.eye(),
             "foam": atlas.foam(), "pins": atlas.pins(), "ring": atlas.rings(),
             "track": track.track(), "bridge_fall": pour.pour(), "cliff_fall": pour.cliff(),
             "beam": lamphouse.beam(), "mirrors": lamphouse.sprites(), "gaze": saloons.gaze()}
    # That of the camp is another sheet, as `camp.rv` tells.
    return {**drawn, **walkers, **monsters, **things, "campfire": things["fire"], **people.ride(), **strait.sprites()}


def main():
    if sys.argv[1:] != ["--reduce"]:
        render(sys.argv[1:])
    known = save_areas()
    atlas.save_atlas()
    strait.save_strait()
    scenes = {name: scenery.scene(name) for name in space.SCENES}
    for name in MOST.keys() & scenes.keys():
        scenes[name] = saved(scenes[name], MOST[name])
    for name, sheet in {**pictures(), **scenes}.items():
        save(sheet, f"{name}.png")
    save_other_lights(known)
    fine.save_all()


if __name__ == "__main__":
    main()
