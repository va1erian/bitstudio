"""The Frostmark, the land beyond the sea: the Frozen Pier, the Lake, the Watchtower and its
cellar, put together from the renders of `frost.py`, `rime.py` and `crags.py`."""

import dataclasses

import numpy as np

import blends
import inks
import plans_snow
from cave import enlarged
from cliffs import CLIFF, close_hidden, tiers
from core import ids, paste
from frostland import add_woods, snowfield
from kit import Kit, Yard
from palettes import FROST, HARBOUR
from village import cells, grounds

GROUND = {
    ".": "open", "*": "open", "n": "open", "-": "path", "S": "path", "j": "path", "D": "door", ",": "path",
    "i": "tall", "~": "water", "I": "ice",
}
# Things on one cell, or on several of the same letter: the render, and its size in cells.
PLACES = {
    "A": ("snow_fir", 1, 1), "B": ("boulder_snowy", 1, 1), "b": ("cold_bowl", 1, 1), "L": ("cold_lamp", 1, 1),
    "s": ("sign", 1, 1), "o": ("ice_rock", 1, 1), "O": ("berg", 1, 1), "g": ("sledge", 3, 1),
    "t": ("watch", 6, 5), "C": ("crate", 1, 1), "l": ("barrel", 1, 1),
}
# Without a shadow, which would make many more tiles.
UNSHADED = ("snow_fir", "berg", "ice_rock", "watch")
IN_TOWN = ("sign", "watch", "cold_bowl", "cold_lamp", "sledge", "crate", "barrel", "jetty", "kings_boat", "plank",
           "cold_scarp", "cold_flight", "cold_sheer")
# What the sky is made of, from above to the mist over the valley.
SKY = "z0 z0 z1 z1 z2 z3 z4"
# The colours of the flags in the cellar.
FLAGS = "ink s1 s2 s3 z1"


def paint_ground(kit, plan):
    """Snow, roads, ice and the sea, the cliffs and the pier, and what is far away."""
    picture = snowfield(kit, "snow", plan)
    for x, y in cells(plan, "n"):
        if (x + y) % 2 == 0:
            paste(picture, kit.piece("drift"), x * 16 - 8, y * 16 - 5)
    lay_cliffs(kit, picture, plan)
    # What stands in the cellar stands on flags too.
    flags = ",Cl" if "," in plan else ","
    for letters, name in ((flags, "paving"), ("j", "jetty")):
        piece = kit.piece(name)
        for y, x in np.argwhere(np.isin(plan, list(letters))):
            # The pier begins with the first of its two cells.
            left, top = (8 + 16 * int(plan[y, x - 1] == "j"), 0) if letters == "j" else (x % 2 * 16, y % 2 * 16)
            picture[y * 16 : y * 16 + 16, x * 16 : x * 16 + 16] = piece[top : top + 16, left : left + 16]
    picture[enlarged(plan == " ")] = 0
    if "Z" in plan:
        paste_horizon(kit, picture, int((plan[:, 0] == "Z").sum()) * 16)
    return picture


def lay_cliffs(kit, picture, plan):
    """Cliffs of two cells, with steps, and those that are as high as wanted."""
    edge, steps, rock = kit.piece("cold_scarp"), kit.piece("cold_flight"), kit.piece("cold_sheer")
    part = tiers(plan, CLIFF + "D")
    for y, x in np.ndindex(plan.shape):
        side, letter = x % 2 * 16, plan[y, x]
        if letter == "X":
            source, top = (edge, 0) if y and plan[y - 1, x] != "X" else (rock, y % 2 * 16)
        elif part[y, x] >= 0 and letter in "%S":
            source, top = steps if letter == "S" else edge, part[y, x] * 16
            side = 16 * int(plan[y, x - 1] == "S") if letter == "S" else side
        else:
            continue
        picture[y * 16 : y * 16 + 16, x * 16 : x * 16 + 16] = source[top : top + 16, side : side + 16]
    for x, y in cells(plan, "D"):
        picture[y * 16 - 12 : y * 16 + 16, x * 16 : x * 16 + 16] = way_in(kit)


def way_in(kit):
    """A low way into the rock, dark between two posts."""
    out = kit.piece("cold_sheer")[:28, :16].copy()
    out[2:, 2:14] = plain(kit, np.full((26, 12), ids("ink")[0]))
    return out


def plain(kit, colors):
    """A piece of these colours, on which no shadow falls."""
    return kit.dots.add(colors, np.ones(colors.shape))


def paste_horizon(kit, picture, high):
    """What one sees from the edge of the land: the evening, a range of mountains, and the
    tower of ice in the last light."""
    wide = picture.shape[1]
    pattern = np.tile(inks.DITHER, (high // 4, wide // 4)) * 0.8
    # A tone is that of its number and of all behind it, up to the next one.
    tone = np.broadcast_to(np.linspace(0, len(SKY.split()) - 1.01, high)[:, None], pattern.shape)
    sky = blends.ramp(SKY, tone - 0.5, pattern)
    # Stars, in the same places of every fourth cell.
    for x, y in ((9, 14), (30, 5), (45, 30), (58, 18), (21, 40)):
        sky[y, x::64] = ids("e2")[0]
    picture[:high, :wide] = plain(kit, sky)
    spire = kit.piece("spire")
    paste(picture, spire, 21 * 16, high - 18 - spire.shape[0])
    for row, names in ((high - 34, ("cold_crag",)), (high - 22, ("cold_peak", "cold_crag"))):
        for i in range(-1, wide // 48 + 1):
            piece = kit.piece(names[i % len(names)])
            paste(picture, piece, i * 48 + (24 if row == high - 34 else 0), row - piece.shape[0] + 14)


def add_places(yard, plan):
    """Everything that has a letter of its own."""
    for letter, (name, wide, deep) in PLACES.items():
        block = np.pad(plan == letter, 1)
        for x, y in cells(plan, letter):
            if not block[y + 1, x] and not block[y, x + 1]:
                yard.add(yard.kit.thing(name, shadow=name not in UNSHADED), x * 16 + wide * 8, (y + deep) * 16 - 2)


def add_peaks(yard, plan):
    """Peaks on every second cell of a range."""
    for x, y in cells(plan, "^"):
        if (x + y) % 2 == 0:
            yard.add(yard.kit.thing("cold_peak", shadow=False), x * 16 + 8, y * 16 + 16)


def add_boat(yard, plan):
    """The king's boat beside the end of the pier."""
    x, y = cells(plan, "j")[-1]
    yard.add(yard.kit.thing("kings_boat", shadow=False), x * 16 + 82, y * 16 + 4)
    yard.add(yard.kit.thing("plank", shadow=False), x * 16 + 24, y * 16 - 24)


@dataclasses.dataclass(frozen=True)
class Area:
    """An area of the Frostmark: its plan, and what adds the things that only it has."""

    plan: np.ndarray
    more: tuple = ()

    def paint(self):
        """The stage of the area, and what each cell is."""
        kit = Kit(FROST)
        for name in IN_TOWN:
            kit.piece(name, HARBOUR)
        kit.piece("paving", FLAGS)
        yard = Yard(kit, paint_ground(kit, self.plan))
        for add in (*self.more, add_places, add_peaks):
            add(yard, self.plan)
        ground = grounds(self.plan, GROUND)
        close_hidden(ground, self.plan, yard.things)
        add_woods(yard, self.plan, "W")
        return yard.show(), ground


FROZEN_PIER = Area(plans_snow.FROZEN_PIER, (add_boat,))
LAKE = Area(plans_snow.LAKE)
WATCHTOWER = Area(plans_snow.WATCHTOWER)
CELLAR = Area(plans_snow.CELLAR)
