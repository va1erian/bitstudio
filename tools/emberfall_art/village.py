"""The village of Emberfall."""

import numpy as np

import buildings as b
import props
import terrain as t
from core import paste, tiled
from plans import VILLAGE as PLAN

GROUND = {".": "open", "*": "open", "-": "path", "i": "tall", "W": "woods"}
# The cell of the upper left corner of each house, its sign and a dormer.
HOUSES = [(2, 1, None, True), (20, 1, "inn", True), (7, 13, "shop", False), (20, 13, "bow", False)]


def grounds(plan, meanings):
    """What each cell is; what is not listed is closed."""
    return [[meanings.get(letter, "closed") for letter in row] for row in plan]


class Stage:
    """Things that stand on the ground: whoever stands lower is in front."""

    def __init__(self, picture):
        self.picture = picture
        self.things = []

    def add(self, thing, middle, foot, shadow=(0.55, 5)):
        """Places a thing; its shadow has a share of its width, and a height."""
        self.things.append((foot, middle, thing, shadow))

    def show(self):
        """Lays all shadows and then all things."""
        order = sorted(self.things, key=lambda each: each[:2])
        for foot, middle, thing, (wide, high) in order:
            t.shade(self.picture, middle + 4, foot - high + 2, thing.shape[1] * wide, high)
        for foot, middle, thing, _ in order:
            paste(self.picture, thing, middle - thing.shape[1] // 2, foot - thing.shape[0])


def cells(plan, letter):
    """The places (x, y) of a letter."""
    return [(int(x), int(y)) for y, x in np.argwhere(plan == letter)]


def add_trees(stage, plan):
    """A tree on each trunk. At the edge they stand half outside."""
    height, width = plan.shape
    for x, y in cells(plan, "T"):
        lean = -8 if x == 1 else 8 if x == width - 2 else 0
        below = 22 if y >= height - 2 else 0
        stage.add(t.tree(y % 2 if below else min(x, 1) if x < 2 else x % 2), x * 16 + 8 + lean, y * 16 + 16 + below, (0.42, 7))


def add_houses(stage):
    """The four houses with the shadows that they throw to the right."""
    for x, y, sign, loft in HOUSES:
        where = np.zeros(stage.picture.shape, bool)
        left, foot = x * 16 + 107, y * 16 + 96
        for step in range(10):
            where[foot - 44 + step * 2 : foot + 3, left + step] = True
        t.darken(stage.picture, where)
        stage.add(b.house(sign, loft), x * 16 + 56, foot, (0.47, 3))


def add_props(stage, plan):
    """Fences, crates, and the well, the sign and the brazier."""
    for x, y in cells(plan, "F"):
        stage.add(props.fence(plan[y, x - 1] == "F", plan[y, x + 1] == "F"), x * 16 + 8, y * 16 + 14, (0.6, 3))
    for x, y in cells(plan, "C"):
        stage.add(props.crate(), x * 16 + 8, y * 16 + 14)
    for x, y in cells(plan, "s"):
        stage.add(props.sign_post(), x * 16 + 8, y * 16 + 14, (0.3, 3))
    for letter, thing in (("w", props.well()), ("u", props.brazier())):
        x, y = cells(plan, letter)[-2]
        stage.add(thing, x * 16 + 16, y * 16 + 14)


def paint():
    plan = PLAN
    height, width = plan.shape
    picture = tiled(t.grass(), width * 16, height * 16).copy()
    t.lay_path(picture, t.soft_mask(np.isin(plan, ["-", "u"]), period=32), t.earth())
    t.lay_water(picture, t.soft_mask(plan == "~", period=32), t.water())
    for x, y in cells(plan, "i"):
        picture[y * 16 : y * 16 + 16, x * 16 : x * 16 + 16] = t.tall_grass()
    for x, y in cells(plan, "*"):
        paste(picture, t.flower_patch(x + y), x * 16, y * 16)
    stage = Stage(picture)
    add_houses(stage)
    add_props(stage, plan)
    add_trees(stage, plan)
    stage.show()
    return picture, grounds(plan, {**GROUND, "D": "door"})
