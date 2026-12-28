"""Maps: from `.lay` files, in which a letter is a frame of a sheet of tiles or a thing, and of
whole paintings."""

from PIL import Image

from sheet import NAME, PxError, Sheet, number, words

MOST_CELLS = 256  # of a map, each way: docs/language.md, "Assets"
MOST_THINGS = 512  # docs/language.md, "Things in a level"


def compiled(text: str, find_sheet) -> str:
    """The `.map` that a layout describes. `find_sheet` gives a sheet by its name."""
    lines = words(text)
    if not lines or lines[0][1].split()[0] != "sheet" or len(lines[0][1].split()) != 2:
        raise PxError(lines[0][0] if lines else 1, "a layout begins with `sheet NAME`")
    line, name = lines[0][0], lines[0][1].split()[1]
    sheet = find_sheet(line, name)
    legend, things, settings, at = {}, [], [], 1
    while at < len(lines) and lines[at][1] != "rows":
        _entry(lines[at], sheet, legend, things, settings)
        at += 1
    if at + 1 >= len(lines):
        raise PxError(lines[-1][0], "after the legend comes `rows`, and then the level")
    rows = lines[at + 1:]
    cells = _cells(rows, sheet, legend, things)
    if len(things) > MOST_THINGS:
        raise PxError(rows[0][0], f"a map holds {MOST_THINGS} things, and this has {len(things)}")
    return _written(name, cells, settings + things)


def painting(name: str, sheet: Sheet, frame: str) -> str:
    """The `.map` that shows one frame of a sheet of paintings. Nothing is where it is empty."""
    wide, high = sheet.width // 8, sheet.height // 8
    if wide > MOST_CELLS or high > MOST_CELLS:
        raise PxError(1, f"a map has at most {MOST_CELLS} tiles each way")
    cells = [[-1] * wide for _ in range(high)]
    _stamp(cells, sheet, frame, 0, 0)
    seen = sheet.frames[frame].getchannel("A")
    for y, row in enumerate(cells):
        for x in range(wide):
            if not seen.crop((x * 8, y * 8, x * 8 + 8, y * 8 + 8)).getbbox():
                row[x] = -1
    return _written(name, cells, [])


def different_tiles(sheet: Sheet) -> int:
    """How many tiles the frames need in video memory: Rivet keeps those that repeat, mirrored
    or not, once (docs/language.md, "Assets")."""
    found, flip = set(), Image.Transpose
    for frame in sheet.frames.values():
        for y in range(0, sheet.height, 8):
            for x in range(0, sheet.width, 8):
                tile = frame.crop((x, y, x + 8, y + 8))
                if tile.getbbox():
                    side = tile.transpose(flip.FLIP_LEFT_RIGHT)
                    ways = (tile, side, tile.transpose(flip.FLIP_TOP_BOTTOM),
                            side.transpose(flip.FLIP_TOP_BOTTOM))
                    found.add(min(way.tobytes() for way in ways))
    return len(found)


def _written(name: str, cells: list[list[int]], more: list[str]) -> str:
    head = [f"map {len(cells[0])} {len(cells)}", f"# tiles gfx/{name}.png"]
    body = [" ".join(f"{cell if cell >= 0 else '.':>3}" for cell in row) for row in cells]
    return "\n".join(head + body + more) + "\n"


def _entry(entry, sheet: Sheet, legend: dict, things: list, settings: list) -> None:
    """A line of the legend, or a `thing` or `margin` that goes into the map as it is."""
    line, text = entry
    parts = text.split()
    if parts[0] == "thing" and len(parts) >= 4:
        things.append(text)
    elif parts[0] == "margin" and len(parts) == 2:
        settings.append(f"margin {number(line, parts[1], 0, 512)}")
    elif len(parts[0]) != 1 or len(parts) < 2 or parts[0] in legend:
        raise PxError(line, "a letter, once, and what it is: `# wall`, `. empty`, "
                            "or `o empty thing coin 8 8`")
    else:
        if parts[1] != "empty" and parts[1] not in sheet.frames:
            raise PxError(line, f"the sheet has no frame `{parts[1]}`")
        if parts[2:] and (parts[2] != "thing" or len(parts) < 6
                          or not NAME.fullmatch(parts[3])):
            raise PxError(line, "a thing is written `o empty thing NAME DX DY [value=..]`")
        legend[parts[0]] = (parts[1], parts[3:], line)


def _cells(rows, sheet: Sheet, legend: dict, things: list) -> list[list[int]]:
    wide, high = sheet.width // 8, sheet.height // 8
    width = len(rows[0][1])
    if width * wide > MOST_CELLS or len(rows) * high > MOST_CELLS:
        raise PxError(rows[0][0], f"a map has at most {MOST_CELLS} tiles each way")
    cells = [[-1] * (width * wide) for _ in range(len(rows) * high)]
    for y, (line, row) in enumerate(rows):
        if len(row) != width:
            raise PxError(line, f"this row has {len(row)} letters, and the first {width}")
        for x, letter in enumerate(row):
            if letter not in legend:
                raise PxError(line, f"the legend has no `{letter}`")
            frame, thing, at = legend[letter]
            if frame != "empty":
                _stamp(cells, sheet, frame, x * wide, y * high)
            if thing:
                px = x * sheet.width + number(at, thing[1], -256, 256)
                py = y * sheet.height + number(at, thing[2], -256, 256)
                things.append(" ".join(["thing", thing[0], str(px), str(py), *thing[3:]]))
    return cells


def _stamp(cells, sheet: Sheet, frame: str, x: int, y: int) -> None:
    wide, high = sheet.width // 8, sheet.height // 8
    column, row = sheet.place(frame)
    first = row * high * sheet.columns * wide + column * wide
    for dy in range(high):
        for dx in range(wide):
            cells[y + dy][x + dx] = first + dy * sheet.columns * wide + dx
