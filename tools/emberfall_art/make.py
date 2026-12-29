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
import bright
import castle
import cave
import dark
import deck
import effects
import farm
import glassroad
import green
import haven
import hearthrow
import lamphouse
import low
import mountains
import oster
import pavement
import pennant
import people
import pit
import pour
import saloons
import scenery
import snow
import space
import strait
import swatch
import title
import track
import ui
import village
from areas import OPEN, cut, write_grounds
from awake import wake
from candlelight import candlelight
from colors import COLORS
from core import GFX, INDEX, save
from develop import RENDERS
from homes import HOMES, fires, moved
from house import House
from palettes import (ASHEN, BELOW, FORGED, FROST, GARDEN, GEARS, GILDED, GLAZED, HALL, HARBOUR, HULLS, LAND, PEOPLE, PIT, ROOM,
                      SLAG, SPIRE, STONE, TOWN, fit)
from pallor import pale
from parlour import Parlour
from plans_rooms import CABINS, HOUSES, PARLOURS
from thrift import saved

# The areas in the order of `Area` in `world.rv`: what paints each, and its palettes.
AREAS = {
    "village": (village, LAND, TOWN),
    "house": (House("house"), ROOM, LAND),
    "cave": (cave, STONE),
    "mountains": (mountains, LAND, TOWN),
    "castle": (castle, HALL, ROOM),
    "haven": (haven, FROST, HARBOUR),
    "gate_road": (green.GATE_ROAD, LAND, TOWN),
    "toll_bridge": (green.TOLL_BRIDGE, LAND, TOWN),
    "east_road": (green.EAST_ROAD, LAND, TOWN),
    "old_shrine": (green.OLD_SHRINE, LAND, TOWN),
    "landing": (green.LANDING, LAND, TOWN),
    "landing_low": (green.LANDING_LOW, LAND, TOWN),
    "frozen_pier": (snow.FROZEN_PIER, FROST, HARBOUR),
    "lake": (snow.LAKE, FROST, HARBOUR),
    "watchtower": (snow.WATCHTOWER, FROST, HARBOUR),
    "cellar": (snow.CELLAR, FROST, HARBOUR),
    "brightholm": (bright, GLAZED, GARDEN),
    "parlour": (Parlour("parlour"), GLAZED, GARDEN),
    "glass_road": (glassroad, LAND, GLAZED, PEOPLE),
    "lamp_house": (lamphouse, GLAZED, GARDEN),
    "deck": (deck, FROST, HARBOUR),
    "slag_road": (oster.ROAD, SLAG, FORGED, PEOPLE),
    "oster": (oster.TOWN, SLAG, FORGED),
    "mine": (pit, PIT, GEARS),
    "low_harbour": (low, HULLS, BELOW),
    "cabin": (saloons.Cabin("cabin"), HULLS, BELOW),
    "saloon": (saloons.SALOON, HULLS, BELOW),
    "hearthrow": (hearthrow.HEARTHROW, SPIRE, GILDED),
    "tower": (hearthrow.TOWER, SPIRE, GILDED),
    "tower_gallery": (hearthrow.GALLERY, SPIRE, GILDED),
    "tower_top": (hearthrow.TOP, SPIRE, ASHEN),
}
# The other rooms of the houses, which have maps of their own and no `Area`: see `ROOM_MAPS` in
# `rooms.rv`.
ROOMS = {
    **{name: (House(name), ROOM, LAND) for name in HOUSES if name not in AREAS},
    **{name: (Parlour(name), GLAZED, GARDEN) for name in PARLOURS if name not in AREAS},
    **{name: (saloons.Cabin(name), HULLS, BELOW) for name in CABINS if name not in AREAS},
}
# Areas that share a sheet, by its name. All others have one of their own.
SHARED = {"ruins": ("toll_bridge", "old_shrine"), "shore": ("landing", "landing_low"),
          "frozen": ("frozen_pier", "lake", "cellar"), "spire": ("tower", "tower_gallery"),
          "house": tuple(HOUSES), "parlour": tuple(PARLOURS), "cabin": tuple(CABINS)}
# The sheets that are there a second time, without any fire: see `moonlight.py`.
NIGHTS = ("village", "gate_road", "shore", "mountains", "meadow")
# How many tiles the ground of an area may take, where it would take more than there are.
MOST = {"village": 680, "mountains": 670, "brightholm": 730, "low_harbour": 715}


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


def sheets():
    """The names of the areas on each sheet, by its name."""
    alone = {name: (name,) for name in AREAS if not any(name in names for names in SHARED.values())}
    return {**alone, **SHARED}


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
    numbers = np.zeros(picture.shape[:2], np.int16)
    for color in palettes.split():
        numbers[(picture == (*COLORS[color], 255)).all(axis=2)] = INDEX[color]
    return numbers


def save_other_lights(known):
    """The sheets that are there once more in other colours, once all that they are made from is there."""
    for name in NIGHTS:
        save_relit(relit(name, "moon"), f"night_{name}")
    save_relit(relit("cliff_fall", "moon"), "night_cliff_fall")
    save_relit(wake(relit("hearthrow", "sunny"), "hearthrow", known["hearthrow"][0]), "hearthrow_thawed")
    save(pale(numbers_of("village", f"{LAND} {TOWN}"), INDEX), "pale_village.png")
    save(candlelight(numbers_of("village", f"{LAND} {TOWN}"), known["village"][1]), "candle_square.png")
    burning = set().union(*(fires((GFX.parent / f"maps/{name}.map").read_text()) for name in HOUSES))
    for place in HOMES:
        save(moved(numbers_of("house", f"{ROOM} {LAND}"), INDEX, place, burning), f"{place}_house.png")
    # In Oster the fires go on shining.
    save(moved(numbers_of("dead_hearth", ROOM), INDEX, "frost"), "frost_dead_hearth.png")


def main():
    if sys.argv[1:] != ["--reduce"]:
        render(sys.argv[1:])
    known = save_areas()
    drawn = {"ui": ui.ui(), "dice": ui.dice(), "digits": ui.digits(), "font": ui.font(), "effects": effects.effects(),
             "glint": effects.glint(), "glimmer": effects.glimmer(), "embers": effects.embers(),
             "strike": effects.strike(), "tracks": effects.tracks(), "candle": effects.candle(),
             "ash": effects.ash(people.monsters()["wisp"]), "odos_flag": pennant.odos_flag(), "draped": np.hstack([effects.draped(), effects.grandfather()]),
             "ysra": effects.ysra(people.sheets()["captain"]),
             "slash": effects.slashes(), "logo": title.logo(), "the_end": title.logo("the_end"),
             "dead_hearth": haven.dead_hearth(), "dark": dark.circles(), **dark.halos(), "eye": dark.eye(),
             "foam": atlas.foam(), "pins": atlas.pins(), "ring": atlas.rings(),
             "track": track.track(), "bridge_fall": pour.pour(), "cliff_fall": pour.cliff(),
             "beam": lamphouse.beam(), "mirrors": lamphouse.sprites(), "gaze": saloons.gaze()}
    atlas.save_atlas()
    strait.save_strait()
    scenes = {name: scenery.scene(name) for name in space.SCENES}
    things = people.things()
    # That of the camp is another sheet, as `camp.rv` tells.
    others = {**people.sheets(), **people.monsters(), **things, "campfire": things["fire"], **people.ride(), **strait.sprites(), **scenes}
    for name, sheet in {**drawn, **others}.items():
        save(sheet, f"{name}.png")
    save_other_lights(known)


if __name__ == "__main__":
    main()
