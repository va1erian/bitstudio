"""The areas of Emberfall: what paints each, in which palettes, and on which sheet it is."""

import bright
import castle
import cave
import deck
import glassroad
import green
import haven
import hearthrow
import lamphouse
import low
import mountains
import oster
import pit
import saloons
import snow
import village
from house import House
from palettes import (ASHEN, BELOW, FORGED, FROST, GARDEN, GEARS, GILDED, GLAZED, HALL, HARBOUR, HULLS, LAND, PEOPLE,
                      PIT, ROOM, SLAG, SPIRE, STONE, TOWN)
from parlour import Parlour
from plans_rooms import CABINS, HOUSES, PARLOURS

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
# How many tiles the ground of an area, or a scene, may take, where it would take more than there
# are. Behind the cart nothing is covered, and there are its rails and letters too.
MOST = {"village": 680, "mountains": 670, "brightholm": 730, "low_harbour": 715, "shaft": 620}


def sheets():
    """The names of the areas on each sheet, by its name."""
    alone = {name: (name,) for name in AREAS if not any(name in names for names in SHARED.values())}
    return {**alone, **SHARED}
