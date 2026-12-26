"""The inside of the houses of Emberfall, put together from the renders of `room.py`:
one room for all of them."""

import numpy as np

from core import ids, paste
from kit import Kit, Thing, Yard
from palettes import LAND, ROOM
from plans import HOUSE as PLAN
from village import cells, grounds

GROUND = {"_": "open", "t": "open", "c": "counter"}
WALL = 48


def carpet(rug, across, down):
    """A carpet of cells of 16 pixels: those of its middle are all the same."""

    def stretched(picture, count):
        middle = picture[:, 32:48]
        return np.hstack([picture[:, :16], *[middle] * (count - 2), picture[:, 64:]])

    return stretched(stretched(rug, across).T, down).T


def lay_carpets(picture, rug):
    """One carpet for each block of its cells."""
    there = PLAN == "t"
    for y, x in np.argwhere(there):
        if there[y - 1, x] or there[y, x - 1]:
            continue
        tall = next(n for n in range(1, 9) if y + n == len(there) or not there[y + n, x])
        wide = next(n for n in range(1, 9) if not there[y, x + n])
        paste(picture, carpet(rug, wide, tall), x * 16, y * 16)


def tiled(piece, width, height):
    """A piece repeated over an area."""
    down, across = -(-height // piece.shape[0]), -(-width // piece.shape[1])
    return np.tile(piece, (down, across))[:height, :width]


def shell(kit, ink):
    """The floor and the four walls."""
    height, width = PLAN.shape[0] * 16, PLAN.shape[1] * 16
    picture = np.full((height, width), ink, np.int32)
    paste(picture, tiled(kit.piece("boards", dither=0.015)[32:48, 32:64], width, height), 0, 0)
    paste(picture, tiled(kit.piece("wall", dither=0.02)[:, 32:48], width, WALL), 0, 0)
    # The walls beside the room, and the one before it, are seen from above.
    post = kit.piece("beam")[32:40, 32:40]
    for x in (0, width - 8):
        paste(picture, tiled(post, 8, height), x, 0)
    way_out = np.nonzero(PLAN[-1] == "_")[0]
    left, right = way_out[0] * 16, way_out[-1] * 16 + 16
    for start, end in ((0, left), (right, width)):
        picture[height - 16 :, start:end] = ink
        paste(picture, tiled(post.T, end - start, 8), start, height - 16)
    paste(picture, kit.piece("mat", LAND), left, height - 16)
    lay_carpets(picture, kit.piece("rug"))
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


def furnish(yard):
    """Everything along the wall and in the room. What hangs on the wall or stands
    before it has its foot where the floor begins."""
    width = PLAN.shape[1] * 16
    for name, x, up in (("shelf", 32, 0), ("window", 72, 4), ("hearth", width // 2, 0), ("painting", 152, 8),
                        ("shelf", width - 32, 0)):
        yard.add(name, x, WALL, up)
    x, y = cells(PLAN, "b")[-2]
    yard.add("bed", x * 16 + 16, y * 16 + 15)
    for x, y in cells(PLAN, "l"):
        yard.add("barrel", x * 16 + 8, y * 16 + 13)
    goods = cells(PLAN, "c")
    x, y = goods[0]
    foot = y * 16 + 15
    yard.add(counter(yard.kit, len(goods)), x * 16, foot)
    for name, cell in (("bread", 0), ("jar", 1), ("book", 3), ("potion", len(goods) - 2), ("jar", len(goods) - 1)):
        yard.add(name, (x + cell) * 16 + 8, foot, 18)


def paint():
    """The stage of the room, and what each cell is."""
    kit = Kit(ROOM)
    ink = kit.dots.add(ids("ink").reshape(1, 1), np.zeros((1, 1, 3)))[0, 0]
    for name in ("window", "painting"):
        kit.piece(name, ROOM, LAND)
    kit.piece("counter", dither=0.02)
    picture = shell(kit, ink)
    shade_walls(kit, picture)
    yard = Yard(kit, picture)
    furnish(yard)
    return yard.show(), grounds(PLAN, GROUND)
