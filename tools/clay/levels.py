"""Writes the maps of the examples, which BitStudio's editor places things in.

The tiles are painted by a tool, but what stands where is placed in the editor. So a
map that is written again keeps what the editor put into the one before: the things
after its rows, and the comments that tell the editor how to show it.
"""

import pathlib
from collections.abc import Iterable

# The grids the editor can place things on: `Map::SNAPS` in `crates/rivet-assets/src/map.rs`.
SNAPS = ("1", "4", "8", "16", "32")


def write(path: pathlib.Path, about: list[str], rows: Iterable[Iterable[object]]) -> None:
    """Writes the map of `rows` to `path`. `about` are the comments at its beginning,
    without their `#`."""
    lines = [" ".join(map(str, row)) for row in rows]
    snap, placed = _kept(path)
    # The grid goes below the `map` line, where the editor writes it.
    text = [*(f"# {line}" for line in about),
            f"map {len(lines[0].split())} {len(lines)}", *snap, *lines, *placed]
    path.write_text("\n".join(text) + "\n", "utf-8", newline="\n")


def cells(path: pathlib.Path) -> list[list[int]]:
    """The numbers in the rows of a map, where an empty cell is -1."""
    lines = (line.split("#")[0].split() for line in path.read_text("utf-8-sig").split("\n"))
    return [[-1 if word == "." else int(word) for word in words] for words in lines if words and (words[0] == "." or words[0].isdigit())]


def _kept(path: pathlib.Path) -> tuple[list[str], list[str]]:
    """The grid the things are on, and all that follows the rows."""
    if not path.exists():
        return [], []
    snap, height, left = [], None, None
    # The editor ends lines at newlines alone; `splitlines` would cut a text in a thing apart.
    lines = path.read_text("utf-8-sig").removesuffix("\n").split("\n")
    for number, line in enumerate(lines):
        words = line.split("#")[0].split()
        # The editor reads the grid from either side of the `map` line, but not between rows.
        if not snap and left == height and _is_snap(line):
            snap = [line]
        if not words:
            continue
        if left is None:
            height = left = int(words[2])
        else:
            left -= 1
        if left == 0:
            return snap, lines[number + 1:]
    return snap, []


def _is_snap(line: str) -> bool:
    """Whether the editor takes `line` for the grid, and not for any other comment."""
    comment = line.strip()
    words = comment[1:].split()
    return comment.startswith("#") and len(words) == 2 and words[0] == "snap" and words[1] in SNAPS
