"""Checks the pictures against the palettes: python tools/emberfall_art/check.py

A machine has four palettes of 15 colours, and each tile has one of them. A
stage of the game shows its sheets with the four that are named here. The colours
of a palette must also stay apart on a Mega Drive, which has fewer.
"""

import sys

import numpy as np
from PIL import Image

from colors import COLORS
from core import GFX
from awake import AWAKE
from homes import there
from moonlight import moonlit, sunny
from palettes import (ASHEN, AURORA, BARE, BEASTS, BELOW, CANDLELIT, COLD, DAWN, EVENING, FIRE, FORGED, FROST, GARDEN, GEARS, GILDED,
                      GLAZED, HALL, HARBOUR, HULLS, LAND, MOTHS, NIGHT, PARCHMENT, PEAKS, PEOPLE, PIT, ROOM, SALOON,
                      SCALES, SIEGE, SKY, SLAG, SPIRE, STONE, TOWN, UI, UNLIT, WARMED, WILDS, WOODS)
from pallor import pallid

# The ring of dark of a Mega Drive.
HALOS = ["halo", "halo_side"]
SAVES = ["crystal", "crystal_foot", "glint"]
PARTY = ["fighters", "effects", "slash", "embers", "digits"]
# The party with its guest.
WITH_MARN = ["fighters_marn", *PARTY[1:]]

# For each stage: its sheets and its palettes, without the ones of all stages.
STAGES = {
    "gate road": (["gate_road", "heroes", "things", *SAVES], [LAND, TOWN]),
    # The same without any fire, and what is there only then.
    "night gate road": (["night_gate_road", "heroes", "things", *SAVES], [moonlit(LAND), moonlit(TOWN)]),
    "night landing": (["night_shore", "heroes", "vail", "things"], [moonlit(LAND), moonlit(TOWN)]),
    "night village": (["night_village", "heroes", "village_folk", "captain", "candle"], [moonlit(LAND), moonlit(TOWN)]),
    "night mountains": (["night_mountains", "heroes", "halvard", "tracks", "glimmer", "things", *SAVES], [moonlit(LAND), moonlit(TOWN)]),
    "square by candlelight": (["candle_square", "heroes", "village_folk", "candle", "fire"], [CANDLELIT, UNLIT]),
    "siege": (["siege", "wolf", "boar", "shade", "ash", "fighters_ysra", *PARTY], [SIEGE, BEASTS]),
    "night meadow": (["night_meadow", "wolf", "boar", "shade", "ash", "fighters_ysra", *PARTY], [moonlit(EVENING), BEASTS]),
    "east road": (["east_road", "heroes", "things"], [LAND, TOWN]),
    "ruins": (["ruins", "heroes", "bandit", "things", *SAVES], [LAND, TOWN]),
    "landing": (["shore", "heroes", "den_folk", "things"], [LAND, TOWN]),
    "village": (["village", "heroes", "village_folk", "captain", "fire"], [LAND, TOWN]),
    "summit": (["summit", "heroes", "odos_flag", "pins"], [PEAKS]),
    "pale village": (["pale_village", "heroes", "village_folk", "captain", "fire"], [pallid(LAND), pallid(TOWN)]),
    "house": (["house", "heroes", "house_folk", "things", *SAVES], [ROOM, LAND]),
    "den": (["house", "heroes", "den_folk", "things", *SAVES], [ROOM, LAND]),
    "cave": (["cave", "heroes", "wyrm_asleep", "things", *SAVES, "gate"], [STONE, SCALES]),
    "castle": (["castle", "heroes", "castle_folk", "things", *SAVES], [HALL, ROOM]),
    "menu": (["camp", "campers", "campers_marn", "campfire"], [NIGHT]),
    "deck": (["deck", "heroes", "den_folk", "foam"], [FROST, HARBOUR]),
    "strait": (["strait", "bell", "castaway"], [FROST, HARBOUR]),
    "atlas": (["atlas", "pins", "ring"], [PARCHMENT]),
    "title": (["title", "logo", "heroes", "effects"], [SKY]),
    "meadow": (["meadow", "slime", "bat", "boar", *PARTY], [EVENING, BEASTS]),
    "woods": (["woods", "slime", "bat", "wolf", "spider", *PARTY], [WOODS, BEASTS]),
    "wilds": (["wilds", "bat", "wolf", "wisp", "spider", *PARTY], [WILDS, BEASTS]),
    "bridge": (["wilds", "bandit_armed", *PARTY], [WILDS]),
    "collector on the glass road": (["wilds", "collector_armed", *PARTY], [WILDS]),
    "cavern": (["cavern", "wisp", "golem", "spider", *PARTY], [STONE, BEASTS]),
    "frostmark": (["frozen", "heroes", "road_folk", "things", "glimmer", *SAVES], [FROST, HARBOUR]),
    "watchtower": (["watchtower", "heroes", "things", "glimmer"], [FROST, HARBOUR]),
    "haven": (["haven", "heroes", "haven_folk", "things"], [FROST, HARBOUR]),
    "tundra": (["tundra", "wolf", "shade", "yeti", *PARTY], [AURORA, BEASTS]),
    "lair": (["lair", "wyrm", *PARTY], [FIRE, SCALES]),
    "mountains": (["mountains", "heroes", "bandit", "chief", "things", *SAVES], [LAND, TOWN]),
    "peaks": (["peaks", "wolf", "harpy", *PARTY], [PEAKS, BEASTS]),
    "bandit camp": (["peaks", "bandit_armed", "chief_armed", *PARTY], [PEAKS]),
    "brightholm": (["brightholm", "heroes", "bright_folk", "things"], [GLAZED, GARDEN]),
    "parlour": (["parlour", "heroes", "bright_hosts", "orsola", "things", *SAVES], [GLAZED, GARDEN]),
    "glass road": (["glass_road", "heroes", "den_folk", "things"], [LAND, GLAZED]),
    "house of the lamp": (
        ["lamp_house", "beam", "heroes", "mirrors", "lamplighter", "orsola", "things", *SAVES], [GLAZED, GARDEN]),
    "roofs": (["roofs", "glass_moth", *PARTY], [GLAZED, MOTHS]),
    "low harbour": (["low_harbour", "heroes", "low_folk", "things"], [HULLS, BELOW]),
    "cabin": (["cabin", "heroes", "low_hosts", "things", *SAVES], [HULLS, BELOW]),
    "saloon": (["saloon", "gaze", "heroes", "ball_guests"], [HULLS, BELOW]),
    "ballroom": (["ballroom", "harbourmaster_armed", *PARTY], [SALOON]),
    "roof of the lamp": (["roofs", "lamplighter_armed", *PARTY], [GLAZED]),
    "slag road": (["slag_road", "heroes", "den_folk", "glimmer", "things"], [SLAG, FORGED]),
    "oster": (["oster", "heroes", "oster_folk", "things"], [SLAG, FORGED]),
    "house in oster": (["soot_house", "heroes", "oster_hosts", "oster_folk", "infirmary", "chief", "bolts_cart", "casting", "effects",
                        "things", *SAVES],
                       [there("soot", ROOM), there("soot", LAND)]),
    "house in saltmere": (["frost_house", "frost_dead_hearth", "heroes", "den_folk", "things", *SAVES], [there("frost", ROOM), there("frost", LAND)]),
    "mine": (["mine", "heroes_marn", "ice_door", "valve", "things", "glimmer", *SAVES], [PIT, GEARS]),
    "ride": (["shaft", "track", "cart", "perils", "glint"], [PIT, COLD]),
    "hearthrow": (["hearthrow", "dark", *HALOS, "heroes", "street_folk", "things", "bell_frame", "glimmer", *SAVES], [SPIRE, GILDED]),
    # Chapter 9: where the keepers are, and what the fire of Hearthrow has done.
    "saltmere at the end": (["haven", "pins"], [FROST, HARBOUR]),
    "brightholm at the end": (["brightholm", "keeper_orsola", "pins"], [GLAZED, GARDEN]),
    "oster at the end": (["oster", "keeper_grell", "pins"], [SLAG, FORGED]),
    "low harbour at the end": (["low_harbour", "keeper_harbourmaster", "pins"], [HULLS, BELOW]),
    "castle at the end": (["castle", "castle_folk", "pins"], [HALL, ROOM]),
    "hearthrow at the end": (["hearthrow", "dark", *HALOS, "heroes", "street_folk", "keepers", "pins", "things", "bell_frame", *SAVES], [SPIRE, GILDED]),
    "hearthrow thawed": (["hearthrow_thawed", "heroes", "street_folk", "pins", "things", "bell_frame", *SAVES], [sunny(SPIRE), AWAKE]),
    "tower at the end": (["spire", "dark", *HALOS, "heroes", "keepers", "things", "glimmer"], [SPIRE, GILDED]),
    "beside her": (["her_side", "eira_reads", "keepers", *PARTY], [ASHEN]),
    "in her light": (["her_light", "eira_reads", "keepers", *PARTY], [WARMED]),
    "the end": (["dawn", "the_end", "campers", "campfire", "effects"], [DAWN]),
    "inn at the end": (["house", "heroes", "house_folk", "eira_eats", *SAVES], [ROOM, LAND]),
    "gate road at the end": (["gate_road", "heroes", "vail_smokes", "things", *SAVES], [LAND, TOWN]),
    "tower": (["spire", "dark", *HALOS, "heroes", "street_folk", "things", "glimmer"], [SPIRE, GILDED]),
    "seven lanterns": (["spire", "heroes", "vail", "things", *SAVES], [SPIRE, GILDED]),
    "top of the tower": (["tower_top", "heroes", "eira", "vail", "eye"], [SPIRE, ASHEN]),
    "still street": (["still_street", "sweeper", *PARTY], [BARE]),
    "hall of lanterns": (["lantern_hall", "vail_armed", *PARTY], [GILDED]),
    "gallery": (["gallery", "rimer", *WITH_MARN], [PIT, COLD]),
    "hall of the engine": (["engine_hall", "cold_engine_awake", *WITH_MARN], [PIT, COLD]),
}

LEVELS = np.array([0, 52, 87, 116, 144, 172, 206, 255])
NAMES = {rgb: name for name, rgb in COLORS.items()}


def console(rgb):
    """A colour as a Mega Drive shows it."""
    return tuple(int(np.abs(LEVELS - channel).argmin()) for channel in rgb)


def alike(palette):
    """The colours of a palette that a Mega Drive cannot tell apart."""
    seen = {}
    for name in palette.split():
        seen.setdefault(console(COLORS[name]), []).append(name)
    return [names for names in seen.values() if len(names) > 1]


def tiles(sheet):
    """The colours of each tile of a picture, by name, with its place."""
    picture = np.array(Image.open(GFX / f"{sheet}.png").convert("RGBA"))
    for y in range(0, picture.shape[0], 8):
        for x in range(0, picture.shape[1], 8):
            tile = picture[y : y + 8, x : x + 8].reshape(-1, 4)
            solid = {tuple(int(v) for v in dot[:3]) for dot in tile if dot[3]}
            yield (x, y), {NAMES[rgb] for rgb in solid}


def problems():
    """Everything that does not fit, in words."""
    for stage, (sheets, own) in STAGES.items():
        palettes = [UI, PEOPLE, *own]
        for palette in palettes:
            if len(palette.split()) > 15:
                yield f"{stage}: a palette has more than 15 colours: {palette}"
            for names in alike(palette):
                yield f"{stage}: the same on a Mega Drive: {' '.join(names)}"
        sets = [set(palette.split()) for palette in palettes]
        for sheet in sheets:
            wrong = [(at, used) for at, used in tiles(sheet) if not any(used <= colors for colors in sets)]
            if wrong:
                at, used = wrong[0]
                nearest = min((used - colors for colors in sets), key=len)
                yield f"{stage}: {len(wrong)} tiles of {sheet} fit no palette, first {at} for {' '.join(sorted(nearest))}"


def main():
    found = list(dict.fromkeys(problems()))
    print("\n".join(found) or "every tile fits its palettes")
    sys.exit(bool(found))


if __name__ == "__main__":
    main()
