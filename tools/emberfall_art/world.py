"""The land between the village and the cave."""

import numpy as np

import landmarks as l
import terrain as t
from core import INDEX, blank, grid, paste, shift, tiled
from plans import WORLD as PLAN
from props import sign_post
from stage import Stage
from village import cells, grounds

GROUND = {
    ".": "open", "*": "open", "n": "open", ":": "open", "V": "open", "O": "open",
    "-": "path", "=": "path", "i": "tall", "W": "woods",
}
EARTH = {"0": "t0", "1": "t1", "2": "p1", "3": "p2", "4": "p3", "w": "fw", "k": "g0"}
CROWN = [(9, 12, 7.5), (22, 12, 7.5), (16, 8, 7.5), (16, 17, 9)]


BRIDGE = grid(
    [
        "4333333343333333",
        "0000000000000000",
        "3323332333233323",
        "2212221222122212",
        "3323332333233323",
        "2212221222122212",
        "3323332333233323",
        "2212221222122212",
        "3323332333233323",
        "2212221222122212",
        "3323332333233323",
        "1101110111011101",
        "4333333343333333",
        "2222222222222222",
        "0000000000000000",
        "k11kkkkkk11kkkkk",
    ],
    EARTH,
)

def sand(size=16):
    """A beach with faint ripples of the wind."""
    texture = blank(size, size, "p3")
    ripples = [grid(["2222..", "...222"], {"2": "p2"}), grid([".222"], {"2": "p2"}), grid(["w"], {"w": "fw"}), grid(["1"], {"1": "p1"})]
    t.stamp_round(texture, ripples, t.scatter(size, ripples, 4, 5, 6))
    return texture


def lay_sand(picture, mask):
    """A beach where `mask` is, with a loose edge to the grass."""
    here = tiled(sand(), picture.shape[1], picture.shape[0])
    picture[mask] = here[mask]
    edge = mask & ~(shift(mask, 1, 0) & shift(mask, -1, 0) & shift(mask, 0, 1) & shift(mask, 0, -1))
    picture[edge] = INDEX["p2"]


def lay_woods(stage, plan):
    """Crowns as large as those of the village, staggered, each before the last."""
    woods = plan == "W"
    height, width = plan.shape
    crown = t.canopy((32, 28), CROWN, "g0 g0 g1 g1 g2 g2 g3 g4", seed=3, leaf=0.42)
    single = t.canopy((20, 20), [(6.5, 9, 5.5), (13.5, 9, 5.5), (10, 11, 7)], "g0 g1 g1 g2 g2 g3 g4", seed=8)
    for y in range(height):
        for x in range(width):
            if not woods[y, x]:
                continue
            # Two cells have one crown, a cell that is left over a small one.
            if (x + y) % 2 == 0 and x + 1 < width and woods[y, x + 1]:
                stage.lay(crown, x * 16, y * 16 - 8, y)
            elif (x + y) % 2 == 0 or not woods[y, x - 1]:
                stage.lay(single, x * 16 - 2, y * 16 - 3, y)


def add_mountains(stage, plan):
    """A peak on every second cell, and lower ones at the back."""
    rock = plan == "^"
    for x, y in cells(plan, "^"):
        behind = rock[y - 1, x]
        if (x + y) % 2 == 0 or not (behind or rock[y - 1, x - 1] or rock[y - 1, x + 1]):
            whole = l.peak((x + y * 2) % 3 % 2) if behind else l.peak(0, 40, 38)
            stage.add(whole, x * 16 + 8, y * 16 + 16, (0.5, 5))


def close_covered(ground, stage, plan):
    """Closes the cells that are for the most part behind something high."""
    hidden = np.zeros(stage.picture.shape, np.int16)
    for foot, middle, thing, _ in stage.things:
        paste(hidden, thing, middle - thing.shape[1] // 2, foot - thing.shape[0])
    for y, x in np.ndindex(plan.shape):
        cell = hidden[y * 16 : y * 16 + 16, x * 16 : x * 16 + 16]
        if (cell > 0).mean() > 0.5 and plan[y, x] not in "-VO=":
            ground[y][x] = "closed"


def paint():
    plan = PLAN
    height, width = plan.shape
    picture = tiled(t.grass(16), width * 16, height * 16).copy()
    sea = np.isin(plan, ["~", "="])
    beach = np.isin(plan, [":", "~", "="])
    lay_sand(picture, t.soft_mask(beach, seed=17))
    t.lay_path(picture, t.soft_mask(np.isin(plan, ["-", "=", "O"])), t.earth(16, 25, False))
    t.lay_water(picture, t.soft_mask(sea, seed=19), t.water())
    for x, y in cells(plan, "i"):
        paste(picture, t.tall_grass(), x * 16, y * 16)
    for x, y in cells(plan, "*"):
        paste(picture, t.flower_patch(x + y), x * 16, y * 16)
    for x, y in cells(plan, "="):
        paste(picture, BRIDGE, x * 16, y * 16)
    for x, y in cells(plan, "n"):
        if (x + y) % 2 == 0:
            paste(picture, l.hill(), x * 16 - 6, y * 16)
    stage = Stage(picture)
    lay_woods(stage, plan)
    add_mountains(stage, plan)
    for x, y in cells(plan, "T"):
        stage.add(l.fir(), x * 16 + 8, y * 16 + 15, (0.36, 4))
    for letter, thing in (("O", l.cave_mouth()), ("V", l.hamlet()), ("u", l.shrine()), ("s", sign_post())):
        for x, y in cells(plan, letter):
            stage.add(thing, x * 16 + 8, y * 16 + 17)
    stage.show()
    ground = grounds(plan, GROUND)
    close_covered(ground, stage, plan)
    return stage, ground
