"""What the areas under the sky share: cliffs with their steps and waterfalls, bridges, peaks
and firs. `plan` is that of the area, in the letters of `plans_mountains.py`."""

import numpy as np

from cave import enlarged
from core import paste, shift
from kit import Thing
from palettes import TOWN
from village import cells

CLIFF = "%SWJ"


def tiers(plan, letters):
    """For each cell of a cliff which of its two rows it is, or -1."""
    rock = np.isin(plan, list(letters))
    out = np.full(plan.shape, -1)
    for y, x in np.argwhere(rock):
        out[y, x] = (out[y - 1, x] + 1) % 2 if rock[y - 1, x] else 0
    return out


def lay_cliffs(kit, picture, plan):
    """Cliffs two cells high, with the steps and the waterfalls in them."""
    scarp, flight, fall = kit.piece("scarp"), kit.piece("flight"), kit.piece("fall")
    part = tiers(plan, CLIFF)
    for y, x in np.argwhere(part >= 0):
        source, side = scarp, x % 2
        if plan[y, x] in "SW":
            source, side = {"S": flight, "W": fall}[plan[y, x]], int(plan[y, x - 1] == plan[y, x])
        top = part[y, x] * 16
        picture[y * 16 : y * 16 + 16, x * 16 : x * 16 + 16] = source[top : top + 16, side * 16 : side * 16 + 16]
    for x, y in cells(plan, "W"):
        if part[y, x] == 1:
            side = int(plan[y, x - 1] == "W") * 16
            paste(picture, fall[32:, side : side + 16], x * 16, y * 16 + 16)


def lay_bridge(kit, picture, plan):
    """Planks over the gorge, two cells wide, and their shadow on what is below."""
    planks = kit.piece("span", TOWN)[16:32, 4:36]
    deck = np.isin(plan, ["J", "="])
    kit.dots.darken(picture, shift(enlarged(deck), 5, 0) & ~enlarged(deck) & ~enlarged(np.isin(plan, list("-#"))))
    for y, x in np.argwhere(deck):
        if not deck[y, x - 1]:
            paste(picture, planks, x * 16, y * 16)


def run_of(kit, name, wide):
    """A thing of four cells made as long as it has to be: its middle is the same cell."""
    whole = kit.thing(name)
    left = whole.at[0] - 32

    def longer(picture):
        middle = picture[:, left + 16 : left + 32]
        return np.hstack([picture[:, : left + 16], *[middle] * (wide - 2), picture[:, left + 48 :]])

    return Thing(longer(whole.dots), longer(whole.shadow), (left, whole.at[1]))


def add_peaks(yard, plan):
    """A peak on every second cell. Peaks of more than one kind would take many more tiles,
    as they lie over each other."""
    for x, y in cells(plan, "^"):
        if (x + y) % 2 == 0:
            yard.add(yard.kit.thing("peak", shadow=False), x * 16 + 8, y * 16 + 16)


def add_firs(yard, plan):
    """Firs on every second cell of a wood, and on each that stands alone. Their shadows would
    make many more tiles."""
    for letter, name in (("A", "fir"), ("a", "fir_snowy")):
        woods = np.pad(plan == letter, 1)
        for x, y in cells(plan, letter):
            alone = not (woods[y + 1, x] or woods[y + 1, x + 2])
            if alone or (x + y) % 2 == 0:
                yard.add(yard.kit.thing(name, shadow=False), x * 16 + 8, y * 16 + 14)


def folded(kit, name):
    """A thing whose right half is its left one again, which takes half the tiles."""
    whole = kit.thing(name, shadow=False)
    dots, middle = whole.dots.copy(), whole.at[0]
    dots[:, middle : 2 * middle] = dots[:, :middle][:, ::-1]
    dots[:, 2 * middle :] = 0
    return Thing(dots, None, whole.at)


def close_hidden(ground, plan, things):
    """Closes the open cells whose people would be for the most part behind something."""
    hidden = np.zeros((plan.shape[0] * 16, plan.shape[1] * 16), np.int32)
    for foot, _, x, _, thing in things:
        paste(hidden, thing.dots, x - thing.at[0], foot - thing.at[1])
    for y, x in np.ndindex(plan.shape):
        if ground[y][x] in ("open", "tall") and (hidden[y * 16 : y * 16 + 16, x * 16 : x * 16 + 16] > 0).mean() > 0.72:
            ground[y][x] = "closed"
