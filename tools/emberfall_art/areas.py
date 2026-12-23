"""Cutting painted areas into tiles, and writing their maps."""

import numpy as np

from core import GFX, MAPS, blank, save

# What a cell of 16 pixels is, in the order that its tiles have in the picture:
# `walk.rv` tells the ground by the number of the first tile of a cell.
GROUNDS = ["open", "path", "tall", "woods", "door", "closed", "counter"]
WIDTH = 32


def cut(picture, grounds, name):
    """Writes `gfx/<name>.png` and `maps/<name>.map` for a painted area.

    `grounds` has one of GROUNDS for each cell of 16 pixels, or "" for nothing.
    Returns the number of the first tile of each of GROUNDS.
    """
    rows, columns = picture.shape[0] // 8, picture.shape[1] // 8
    keys = {ground: {} for ground in GROUNDS}
    cells = {}
    for y in range(rows):
        for x in range(columns):
            ground = grounds[y // 2][x // 2]
            if not ground:
                continue
            tile = picture[y * 8 : y * 8 + 8, x * 8 : x * 8 + 8]
            found = keys[ground].setdefault(tile.tobytes(), len(keys[ground]))
            cells[y, x] = (ground, found)
    starts, total = {}, 0
    for ground in GROUNDS:
        starts[ground] = total
        total += len(keys[ground])
    sheet = blank(WIDTH * 8, -(-total // WIDTH) * 8)
    for ground in GROUNDS:
        for data, at in keys[ground].items():
            number = starts[ground] + at
            y, x = number // WIDTH * 8, number % WIDTH * 8
            sheet[y : y + 8, x : x + 8] = np.frombuffer(data, np.int16).reshape(8, 8)
    save(sheet, f"{name}.png")
    write_map(name, columns, rows, {at: starts[g] + n for at, (g, n) in cells.items()})
    report(name, picture, total)
    return [starts[ground] for ground in GROUNDS]


def write_grounds(areas):
    """The numbers that `walk.rv` needs; `areas` has the result of each `cut`."""
    lines = [
        "// Written by tools/emberfall_art: the first tile of each kind of ground, in the",
        "// order of `Ground`, for each area.",
        "",
        f"const GROUND_TILES: [i16; {len(areas) * len(GROUNDS)}] = [",
        *("    " + ", ".join(map(str, starts)) + "," for starts in areas),
        "];",
    ]
    (GFX.parent / "src" / "ground.rv").write_text("\n".join(lines) + "\n", newline="\n")


def write_map(name, columns, rows, cells):
    """The map in the format of the studio's editor; `.` is an empty cell."""
    lines = ["# Emberfall. Painted by tools/emberfall_art.", f"# tiles gfx/{name}.png", f"map {columns} {rows}"]
    for y in range(rows):
        lines.append(" ".join(str(cells.get((y, x), ".")) for x in range(columns)))
    (MAPS / f"{name}.map").write_text("\n".join(lines) + "\n", newline="\n")


def report(name, picture, total):
    """Says how much video memory an area takes: mirrored tiles are shared."""
    unique = set()
    for y in range(0, picture.shape[0], 8):
        for x in range(0, picture.shape[1], 8):
            t = picture[y : y + 8, x : x + 8]
            unique.add(min(v.tobytes() for v in (t, t[::-1], t[:, ::-1], t[::-1, ::-1])))
    print(f"{name}: {total} tiles in the picture, {len(unique)} in video memory")
