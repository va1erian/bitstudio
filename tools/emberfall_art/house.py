"""The inside of the houses of Emberfall, put together from the renders of `room.py`: the rooms
of `plans_rooms.HOUSES`."""

import numpy as np

from core import ids, paste
from kit import Kit, Thing, Yard
from palettes import LAND, ROOM
from plans import corners
from plans_rooms import HOUSES
from village import cells, grounds

# What lies on a counter, by its letter in a plan.
GOODS = {"B": "bread", "J": "jar", "K": "book", "P": "potion"}
COUNTER = "c" + "".join(GOODS)
GROUND = {"_": "open", "t": "open", **dict.fromkeys(COUNTER, "counter")}
WALL = 48


def carpet(rug, across, down):
    """A carpet of cells of 16 pixels: those of its middle are all the same."""

    def stretched(picture, count):
        middle = picture[:, 32:48]
        return np.hstack([picture[:, :16], *[middle] * (count - 2), picture[:, 64:]])

    return stretched(stretched(rug, across).T, down).T


def lay_carpets(plan, picture, rug):
    """One carpet for each block of its cells."""
    there = plan == "t"
    for y, x in np.argwhere(there):
        if there[y - 1, x] or there[y, x - 1]:
            continue
        tall = next(n for n in range(1, 9) if y + n == len(there) or not there[y + n, x])
        wide = next(n for n in range(1, 14) if not there[y, x + n])
        paste(picture, carpet(rug, wide, tall), x * 16, y * 16)


def tiled(piece, width, height):
    """A piece repeated over an area."""
    down, across = -(-height // piece.shape[0]), -(-width // piece.shape[1])
    return np.tile(piece, (down, across))[:height, :width]


def shell(kit, plan, ink):
    """The floor and the four walls."""
    height, width = plan.shape[0] * 16, plan.shape[1] * 16
    picture = np.full((height, width), ink, np.int32)
    paste(picture, tiled(kit.piece("boards", dither=0.015)[32:48, 32:64], width, height), 0, 0)
    paste(picture, tiled(kit.piece("wall", dither=0.02)[:, 32:48], width, WALL), 0, 0)
    # The walls beside the room, and the one before it, are seen from above.
    post = kit.piece("beam")[32:40, 32:40]
    for x in (0, width - 8):
        paste(picture, tiled(post, 8, height), x, 0)
    way_out = np.nonzero(plan[-1] == "_")[0]
    left, right = way_out[0] * 16, way_out[-1] * 16 + 16
    for start, end in ((0, left), (right, width)):
        picture[height - 16 :, start:end] = ink
        paste(picture, tiled(post.T, end - start, 8), start, height - 16)
    paste(picture, kit.piece("mat", LAND), left, height - 16)
    lay_carpets(plan, picture, kit.piece("rug"))
    return picture


def shade_walls(kit, picture):
    """Shade on the floor along the walls."""
    where = np.zeros(picture.shape, bool)
    where[WALL : WALL + 4, 8:-8] = where[WALL:-16, 8:11] = True
    kit.dots.darken(picture, where)


def counter(kit, cells_wide):
    """A counter whose cells between its ends are the same."""
    whole = kit.thing("counter")

    def shorter(picture):
        middle = picture[:, 32:48]
        return np.hstack([picture[:, :16], *[middle] * (cells_wide - 2), picture[:, 112:]])

    return Thing(shorter(whole.dots), shorter(whole.shadow), (0, whole.at[1]))


def add_counters(yard, plan):
    """A counter for each row of its cells, and what lies on it."""
    there = np.isin(plan, list(COUNTER))
    for y, x in np.argwhere(there):
        foot = y * 16 + 15
        if not there[y, x - 1]:
            wide = next(n for n in range(1, 14) if not there[y, x + n])
            yard.add(counter(yard.kit, wide), x * 16, foot)
        if plan[y, x] in GOODS:
            yard.add(GOODS[plan[y, x]], x * 16 + 8, foot, 18)


def furnish(yard, room):
    """What all houses have: things at the wall, beds and counters. What hangs on the wall or
    stands before it has its foot where the floor begins."""
    for name, x, up in room.wall:
        yard.add(name, x, WALL, up)
    for x, y in corners(room.plan, "b", 2, 2):
        yard.add("bed", x * 16 + 16, y * 16 + 31)
    add_counters(yard, room.plan)


class House:
    """One of the rooms."""

    def __init__(self, name):
        self.room = HOUSES[name]

    def paint(self):
        """The stage of the room, and what each cell is."""
        plan = self.room.plan
        kit = Kit(ROOM)
        ink = kit.dots.add(ids("ink").reshape(1, 1), np.zeros((1, 1, 3)))[0, 0]
        for name in ("window", "painting"):
            kit.piece(name, ROOM, LAND)
        kit.piece("counter", dither=0.02)
        picture = shell(kit, plan, ink)
        shade_walls(kit, picture)
        yard = Yard(kit, picture)
        furnish(yard, self.room)
        for x, y in cells(plan, "l"):
            yard.add("barrel", x * 16 + 8, y * 16 + 13)
        return yard.show(), grounds(plan, GROUND)
