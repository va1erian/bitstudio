"""Writes `src/roads.rv` and `src/kinds.rv` of the game: what it has to know about its roads
and about the tiles of its scenery, as numbers."""

import math
import pathlib
from dataclasses import dataclass

import numpy as np

import codriver
import roads
from track import Track


@dataclass
class Road:
    """What a track gives the tables."""

    track: Track
    # The surface of each different cell of its world, and the first tile of its tops.
    kinds: np.ndarray
    tops: int
    # The first tile of 8 by 8 that are only grass.
    plain: tuple[int, int]


def sine() -> list[int]:
    """64 times the sine of each 256th of a turn."""
    return [round(64 * math.sin(i * math.pi / 128)) for i in range(256)]


def heading(point: tuple[int, int, int, int]) -> int:
    """Where a car on the road looks at a stop: a clockwise turn from the east, of 256."""
    return round(math.atan2(point[3], point[2]) * 128 / math.pi) % 256


def write(sources: pathlib.Path, made: list[Road]) -> None:
    """Both files."""
    _write(sources / "roads.rv", _roads([each.track for each in made]))
    _write(sources / "kinds.rv", _kinds(made))


def _write(path: pathlib.Path, lines: list[str]) -> None:
    path.write_text("\n".join(["// Made by tools/rally_art.", "", *lines]) + "\n", "utf-8", newline="\n")


def _kinds(made: list[Road]) -> list[str]:
    kinds = [each.kinds for each in made]
    return ["// Where the tops begin in the sheet of the scenery of each track.",
            array("TOPS", "i16", [each.tops for each in made]), "",
            "// The first tile of 8 by 8 in the world that are only grass.",
            array("PLAIN_X", "i16", [each.plain[0] for each in made]),
            array("PLAIN_Y", "i16", [each.plain[1] for each in made]), "",
            "// What a car drives on in each cell of a sheet: see `ground.rv`. The sheets stand",
            "// behind each other, and each track has its first cell here.",
            array("FIRST_KIND", "i16", _begins(kinds)[:-1]),
            array("KINDS", "u8", np.concatenate(kinds))]


def _roads(tracks: list[Track]) -> list[str]:
    """The roads of all tracks stand behind each other, as Rivet has no references."""
    routes = [roads.route(track.ground) for track in tracks]
    points = [point for route in routes for point in route]
    signs = [sign for track in tracks for sign in codriver.table(track.ground, track.leaps)]
    lumps = [first + roads.at_middle(track.ground, at)
             for track, first in zip(tracks, _begins(routes)) for at in track.lumps]
    return ["// The tracks stand behind each other in the tables below. For each: its first stop",
            "// and the first of the next one.",
            array("FIRST_STOP", "u16", _begins(routes)), "",
            "// The stops at which three lumps lie side by side, at three places of each track.",
            array("LUMPS", "u16", lumps), "",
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


def _begins(parts: list) -> list[int]:
    return [0, *np.cumsum([len(part) for part in parts]).tolist()]


def array(name: str, kind: str, numbers) -> str:
    """A constant of the game."""
    head = f"let {name}: [{kind}; {len(numbers)}] = ["
    if len(numbers) < 12:
        return head + ", ".join(map(str, numbers)) + "];"
    rows = ["    " + ", ".join(map(str, numbers[i:i + 16])) + "," for i in range(0, len(numbers), 16)]
    return "\n".join([head, *rows, "];"])
