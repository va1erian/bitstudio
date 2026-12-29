"""Cutting painted areas into tiles, and writing their maps."""

import numpy as np

import levels
from core import GFX, MAPS, NUMBER, blank, save

# What a cell of 16 pixels is, in the order that its tiles have in the picture:
# `walk.rv` tells the ground by the number of the first tile of a cell.
GROUNDS = ["open", "path", "tall", "woods", "door", "water", "closed", "counter", "ice"]
# Those that one can walk on, as in `walk.rv`.
OPEN = ["open", "path", "tall", "woods", "door", "ice"]
WIDTH = 32
# How many tiles a map can tell apart: `MAX_CELL` in crates/rivet-assets/src/map.rs.
MOST_TILES = 1024


def cut(sheet, areas):
    """Writes `gfx/<sheet>.png` for the painted areas that share it, and the map of each.

    `areas` has for each name its picture, its tops and its grounds. The tops are what goes
    over people. Their tiles are the lower half of the sheet, in the order of those they
    stand on, so one map is for both. The grounds have one of GROUNDS for each cell of 16
    pixels, or "" for nothing.
    Returns the number of the first tile of each of GROUNDS, and of the tops.
    """
    keys = {ground: {} for ground in GROUNDS}
    cells = {name: collected(keys, *area) for name, area in areas.items()}
    starts, total = {}, 0
    for ground in GROUNDS:
        starts[ground] = total
        total += len(keys[ground])
    if total > MOST_TILES:
        raise SystemExit(f"{sheet}: {total} tiles, and a map can name only {MOST_TILES}")
    size = WIDTH * 8, -(-total // WIDTH) * 8
    halves = np.stack([blank(*size), blank(*size)])
    for ground in GROUNDS:
        for data, at in keys[ground].items():
            number = starts[ground] + at
            y, x = number // WIDTH * 8, number % WIDTH * 8
            halves[:, y : y + 8, x : x + 8] = np.frombuffer(data, NUMBER).reshape(2, 8, 8)
    save(np.vstack(halves), f"{sheet}.png")
    for name, (picture, *_) in areas.items():
        rows, columns = picture.shape[0] // 8, picture.shape[1] // 8
        write_map(name, sheet, columns, rows, {at: starts[g] + n for at, (g, n) in cells[name].items()})
    report(sheet, halves, total)
    return [starts[ground] for ground in GROUNDS], halves[0].size // 64


def collected(keys, picture, tops, grounds):
    """Adds the tiles of an area to `keys`, and says which of them is in each cell."""
    both, cells = np.stack([picture, tops]), {}
    for y, x in np.ndindex(picture.shape[0] // 8, picture.shape[1] // 8):
        ground = grounds[y // 2][x // 2]
        if ground:
            tile = both[:, y * 8 : y * 8 + 8, x * 8 : x * 8 + 8]
            cells[y, x] = (ground, keys[ground].setdefault(tile.tobytes(), len(keys[ground])))
    return cells


def write_grounds(areas):
    """The numbers that the game needs; `areas` has for each name the result of its `cut`."""
    # `gate_road` is `Area::GateRoad` in the game.
    tops = ["".join(map(str.title, name.split("_"))) + f": {tops}" for name, (_, tops) in areas.items()]
    lines = [
        "// Written by tools/emberfall_art: the first tile of each kind of ground, in the",
        "// order of `Ground`, for each area.",
        "",
        f"let GROUND_TILES: [i16; {len(areas) * len(GROUNDS)}] = [",
        *("    " + ", ".join(map(str, starts)) + "," for starts, _ in areas.values()),
        "];",
        "",
        "// How far the top of a tile, which goes over people, is behind it in its sheet.",
        "let TOPS: [i16; Area] = [",
        *("    " + ", ".join(tops[at : at + 8]) + "," for at in range(0, len(tops), 8)),
        "];",
    ]
    (GFX.parent / "src" / "ground.rv").write_text("\n".join(lines) + "\n", newline="\n")


def write_map(name, sheet, columns, rows, cells):
    """The map in the format of the studio's editor; `.` is an empty cell. What the
    editor placed in the map before stays."""
    about = ["Emberfall. Painted by tools/emberfall_art.", f"tiles gfx/{sheet}.png"]
    painted = [[cells.get((y, x), ".") for x in range(columns)] for y in range(rows)]
    levels.write(MAPS / f"{name}.map", about, painted)


def report(sheet, both, total):
    """Says how much video memory a sheet takes: mirrored tiles are shared."""
    counts = []
    for picture in both:
        unique = set()
        for y in range(0, picture.shape[0], 8):
            for x in range(0, picture.shape[1], 8):
                t = picture[y : y + 8, x : x + 8]
                if t.any():
                    unique.add(min(v.tobytes() for v in (t, t[::-1], t[:, ::-1], t[::-1, ::-1])))
        counts.append(len(unique))
    print(f"{sheet}: {total} tiles in the picture, {counts[0]} and {counts[1]} for tops in video memory")
