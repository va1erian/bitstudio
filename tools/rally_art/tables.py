"""Writes `src/roads.rv` of the game: what it has to know about its roads, as numbers."""

import math
import pathlib
from dataclasses import dataclass

import numpy as np

import codriver
import roads


@dataclass
class Track:
    """What a track gives the tables."""

    ground: roads.World
    # The surface of each different cell of its world, and the first tile of its tops.
    kinds: np.ndarray
    tops: int
    # The first tile of 8 by 8 that are only grass.
    plain: tuple[int, int]
    # The leaps, each with the side from which the road comes.
    leaps: set[tuple[tuple[int, int], str]]


def sine() -> list[int]:
    """64 times the sine of each 256th of a turn."""
    return [round(64 * math.sin(i * math.pi / 128)) for i in range(256)]


def heading(point: tuple[int, int, int, int]) -> int:
    """Where a car on the road looks at a stop: a clockwise turn from the east, of 256."""
    return round(math.atan2(point[3], point[2]) * 128 / math.pi) % 256


def write(path: pathlib.Path, tracks: list[Track]) -> None:
    """The roads of all tracks stand behind each other, as Rivet has no references."""
    routes = [roads.route(track.ground) for track in tracks]
    points = [point for route in routes for point in route]
    signs = [sign for track in tracks for sign in codriver.table(track.ground, track.leaps)]
    kinds = [track.kinds for track in tracks]
    lines = ["// Made by tools/rally_art.", "",
             "// The tracks stand behind each other in the tables below. For each: its first stop",
             "// and the first of the next one, and its first cell in KINDS.",
             array("FIRST_STOP", "u16", _begins(routes)),
             array("FIRST_KIND", "i16", _begins(kinds)[:-1]), "",
             "// Where the tops begin in the sheet of the scenery.",
             array("TOPS", "i16", [track.tops for track in tracks]), "",
             "// The first tile of 8 by 8 in the world that are only grass.",
             array("PLAIN_X", "i16", [track.plain[0] for track in tracks]),
             array("PLAIN_Y", "i16", [track.plain[1] for track in tracks]), "",
             "// What a car drives on in each cell of a sheet: see `ground.rv`.",
             array("KINDS", "u8", np.concatenate(kinds)), "",
             "// Pixels of the world along the road, in the direction of the drive from the start",
             "// line on, the way the road goes there over the ground, 16 long, and its heading.",
             array("STOP_X", "i16", [point[0] for point in points]),
             array("STOP_Y", "i16", [point[1] for point in points]),
             array("AHEAD_X", "i16", [point[2] for point in points]),
             array("AHEAD_Y", "i16", [point[3] for point in points]),
             array("HEADING", "u8", [heading(point) for point in points]), "",
             "// What the co-driver says on the way to each stop: see `codriver.rv`.",
             array("SIGNS", "u8", signs), "",
             "// 64 times the sine of each 256th of a turn. Long multiplications with `sin` are",
             "// too slow for a Super Nintendo with so many cars.",
             array("SINE", "i16", sine())]
    path.write_text("\n".join(lines) + "\n", "utf-8", newline="\n")


def _begins(parts: list) -> list[int]:
    return [0, *np.cumsum([len(part) for part in parts]).tolist()]


def array(name: str, kind: str, numbers) -> str:
    """A constant of the game."""
    head = f"let {name}: [{kind}; {len(numbers)}] = ["
    if len(numbers) < 12:
        return head + ", ".join(map(str, numbers)) + "];"
    rows = ["    " + ", ".join(map(str, numbers[i:i + 16])) + "," for i in range(0, len(numbers), 16)]
    return "\n".join([head, *rows, "];"])
