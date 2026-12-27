"""How fast the rivals can be: the fastest lap that `lap.py` finds, as numbers for each stop
of the road. A rival does not drive by the player's rules, for which a console has no time. It
follows this lap at a part of its speed, so nobody sees it do what the player cannot.

After a change to `handling.rv` or a road this has to be made anew:

    python tools/rally_art/pace.py
"""

import concurrent.futures
import pathlib

import numpy as np

import lap
import roads
import tables

# What the game multiplies speeds with: a pixel a frame has so many parts.
PARTS = 64
# How far beside the middle of the road a rival may drive: a wheel stays off the verge.
WIDEST = 20
# So much of a full turn, of 256, in a row to one side is a half circle.
HALF_CIRCLE = 100
# Stops that are straight between two bends to the same side, which are one corner then.
GAP = 2


def table(track: lap.Track, at: tuple[int, int]) -> tuple[np.ndarray, np.ndarray]:
    """The speed, and how far to the right of the middle the car is, at each stop. The first of
    two laps is not used, as it begins from a standstill."""
    found = lap.search(track, at, laps=2)
    car = lap.begin(track, *at)
    speeds, sides = ([[] for _ in range(track.stops)] for _ in range(2))
    for hand, b, a in found.buttons:
        lap.step(track, car, lap.Buttons(np.array([hand]), np.array([b == 1]), np.array([a == 1])))
        if car["passed"][0] <= track.stops:
            continue
        stop = int(car["stop"][0])
        speeds[stop].append(car["speed"][0] / lap.ONE)
        sides[stop].append(beside(track, stop, int(car["x"][0]) >> 16, int(car["y"][0]) >> 16))
    speed, side = (_even(_filled([np.mean(each) if each else np.nan for each in values]))
                   for values in (speeds, sides))
    return np.round(speed * PARTS).astype(int), np.round(side.clip(-WIDEST, WIDEST)).astype(int)


def beside(track: lap.Track, stop: int, x: int, y: int) -> float:
    """How far to the right of the road a place near a stop is, over the ground."""
    far_x = lap.between(track.x[stop], x)
    far_y = lap.between(track.y[stop], y) / 0.75
    return (far_y * track.ahead_x[stop] - far_x * track.ahead_y[stop]) / 16


def _filled(values: list[float]) -> np.ndarray:
    """A fast car passes some stops between two steps."""
    known = np.array(values)
    there = np.flatnonzero(~np.isnan(known))
    return np.interp(np.arange(len(known)), there, known[there], period=len(known))


def _even(values: np.ndarray) -> np.ndarray:
    """Without the steps of single corrections."""
    return np.mean([np.roll(values, i) for i in range(-2, 3)], axis=0)


def bends(ground: roads.World) -> list[int]:
    """For each stop: 0 on a straight, 1 in a corner to the right and 2 in one that is a half
    circle or more, and fewer than none to the left."""
    heading = np.array([tables.heading(point) for point in roads.route(ground)])
    count = len(heading)
    turn = (np.roll(heading, -1) - heading + 128) % 256 - 128
    way = np.sign(turn)
    for i in range(count):
        # A stop where the road does not turn belongs to the corner on both of its sides.
        if way[i] == 0:
            near = {way[(i - 1 - k) % count] for k in range(GAP)} & {way[(i + 1 + k) % count] for k in range(GAP)}
            way[i] = next((each for each in near if each), 0)
    # The start is on a straight, so no corner goes on over the end.
    edges = np.flatnonzero(np.diff(way, prepend=0, append=0))
    made = np.zeros(count, int)
    for first, end in zip(edges, edges[1:]):
        half = abs(turn[first:end].sum()) >= HALF_CIRCLE
        made[first:end] = way[first] * (2 if half else 1)
    return made.tolist()


def write(path: pathlib.Path) -> None:
    tracks = lap.tracks().values()
    with concurrent.futures.ProcessPoolExecutor() as pool:
        found = list(pool.map(table, *zip(*tracks)))
    speeds, lines = (np.concatenate([each[i] for each in found]) for i in (0, 1))
    corners = [bend for ground in lap.GROUNDS for bend in bends(ground)]
    text = ["// Made by tools/rally_art/pace.py from the fastest laps that a search has found. The",
            "// tracks stand behind each other, as in `roads.rv`.", "",
            f"// How fast one can be on the way to each stop, in {PARTS}ths of a pixel a frame.",
            tables.array("SPEEDS", "u8", speeds), "",
            "// How far to the right of the middle of the road the fastest car is there.",
            tables.array("LINES", "i16", lines), "",
            "// 0 on a straight, 1 in a corner to the right and 2 in one that is a half circle or",
            "// more. Fewer than none to the left.",
            tables.array("BENDS", "i16", corners)]
    path.write_text("\n".join(text) + "\n", "utf-8", newline="\n")


if __name__ == "__main__":
    write(lap.SOURCES / "paces.rv")
