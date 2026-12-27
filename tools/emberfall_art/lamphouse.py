"""The house of the lamp: five floors under the open sky, put together from the renders of
`panes.py` and `terrace.py`. The mirrors on them are sprites."""

import numpy as np

from bright import HEWN, SHADES, add_newels, covered, railing, terrace
from core import blank, ids
from develop import drawn
from kit import Kit, Yard
from palettes import GARDEN, GLAZED
from plans_bright import LAMP_HOUSE as PLAN
from space import MIRRORS
from village import cells, grounds

GROUND = {".": "open", "=": "path", "@": ""}
# How thick a floor is where it ends, from above.
EDGE = "u5 u4 gold u2 q2 q2 q1 q1 q0 q0 ink"


def edges(kit, picture):
    """The floors have a rim of stone over glass where they end in the south."""
    rim = kit.dots.add(ids(EDGE), np.ones((len(EDGE.split()), 3)))
    for x, y in cells(PLAN, "@"):
        if y and PLAN[y - 1, x] in ".r":
            picture[y * 16 : y * 16 + len(rim), x * 16 : x * 16 + 16] = rim[:, None]


def beam():
    """The light on a cell of 16 pixels, for all ways it can go from its middle: the number of a
    picture is 1 for north, 2 for east, 4 for south and 8 for west, added up."""
    y, x = np.indices((16, 16)) - 7.5
    ends = ((0, -8), (8, 0), (0, 8), (-8, 0))
    out = blank(16 * 16, 16)
    for ways in range(1, 16):
        far = np.full((16, 16), 99.0)
        for bit, (along, down) in enumerate(ends):
            if ways >> bit & 1:
                part = np.clip((x * along + y * down) / 64, 0, 1)
                far = np.minimum(far, np.maximum(np.abs(x - part * along), np.abs(y - part * down)))
        light = np.select([far < 1, far < 2.6, (far < 4.6) & ((x + y) % 2 == 0)], ids("u5 gold tan"), 0)
        out[:, ways * 16 : ways * 16 + 16] = light
    return out


def sprites():
    """The mirrors, the eyes and the doors, in the order of `space.MIRRORS`. From its edge a
    half mirror looks like the others, which saves a Super Nintendo its tiles."""
    shown = ["mirror_edge" if name == "half_edge" else name for name in MIRRORS]
    return np.hstack([drawn(name, [GLAZED], 0.0)[0] for name in shown])


def paint():
    """The stage of the house, and what each cell is."""
    kit = Kit(GLAZED, GARDEN, shades=SHADES)
    for name in (*HEWN, "lens", "oculus"):
        kit.piece(name, GLAZED, dither=0.0)
    ground = terrace(kit, PLAN, "mosaic", 3)
    edges(kit, ground)
    yard = Yard(kit, ground)
    for thing in railing(kit, PLAN):
        yard.add(*thing)
    add_newels(yard, PLAN)
    for x, y in cells(PLAN, "O"):
        yard.add(kit.thing("oculus", shadow=False), x * 16 + 8, y * 16 + 16)
    x, y = cells(PLAN, "C")[-6]
    yard.add(kit.thing("lens", shadow=False), x * 16 + 48, y * 16 + 14)
    stage = yard.show()
    return stage, covered(stage, grounds(PLAN, GROUND))
