"""The road as cars know it: its stops, the best line along them, and how fast to be."""

import math
import pathlib

import numpy as np

import plan

# What the numbers of the rivals come from: the most a car is pushed to the side in a
# bend and what it can brake, both in units a frame for each frame, and its top speed.
GRIP, BRAKES, FASTEST = 0.0136, 0.0022, 0.42
# How far beside the middle the best line may be.
ASIDE = 2.6


def smooth(points: np.ndarray, steps: int = 40) -> np.ndarray:
    """A closed curve through all points, in many short steps."""
    found = []
    count = len(points)
    for i in range(count):
        a, b, c, d = (points[(i + n - 1) % count] for n in range(4))
        for t in np.arange(steps) / steps:
            found.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t ** 2
                                + (3 * b - a - 3 * c + d) * t ** 3))
    return np.array(found)


def spaced(curve: np.ndarray, step: float) -> np.ndarray:
    """Places on a closed curve that are as far apart as each other, about `step`."""
    closed = np.vstack((curve, curve[:1]))
    along = np.concatenate(([0], np.cumsum(np.linalg.norm(np.diff(closed, axis=0), axis=1))))
    at = np.linspace(0, along[-1], round(along[-1] / step), endpoint=False)
    return np.stack([np.interp(at, along, closed[:, axis]) for axis in (0, 1)], 1)


def middle(points, step: float = plan.STOP) -> np.ndarray:
    """The stops of a road that goes through these points."""
    return spaced(smooth(np.array(points, float)), step)


def ways(points: np.ndarray) -> np.ndarray:
    """The way ahead at each stop, with a length of 1."""
    way = np.roll(points, -1, 0) - np.roll(points, 1, 0)
    return way / np.linalg.norm(way, axis=1, keepdims=True)


def rights(points: np.ndarray) -> np.ndarray:
    """The way to the right of it."""
    way = ways(points)
    return np.stack((way[:, 1], -way[:, 0]), 1)


def best_line(points: np.ndarray) -> np.ndarray:
    """How far to the right of the middle the line is that bends least."""
    right = rights(points)
    aside = np.zeros(len(points))
    for _ in range(4000):
        line = points + right * aside[:, None]
        pull = (np.roll(line, 1, 0) + np.roll(line, -1, 0)) * 4 - np.roll(line, 2, 0) - np.roll(line, -2, 0) - 6 * line
        aside = np.clip(aside + 0.06 * (pull * right).sum(1), -ASIDE, ASIDE)
    return aside


def bends(line: np.ndarray) -> np.ndarray:
    """How much a closed line turns for each unit, to the right being more than none."""
    before, after = line - np.roll(line, 1, 0), np.roll(line, -1, 0) - line
    turn = before[:, 1] * after[:, 0] - before[:, 0] * after[:, 1]
    long = np.linalg.norm(before, axis=1) * np.linalg.norm(after, axis=1)
    return np.arcsin(np.clip(turn / long, -1, 1)) / np.sqrt(long)


def speeds(line: np.ndarray) -> np.ndarray:
    """The fastest that a car can be at each stop and still get around the next bends."""
    pace = np.minimum(FASTEST, np.sqrt(GRIP / np.maximum(np.abs(bends(line)), 1e-4)))
    step = np.linalg.norm(np.roll(line, -1, 0) - line, axis=1)
    for _ in range(2):
        for i in reversed(range(len(pace))):
            after = pace[(i + 1) % len(pace)]
            pace[i] = min(pace[i], np.sqrt(after ** 2 + 2 * BRAKES * step[i]))
    return pace


class Road:
    """The road by its stops, to line things up along it."""

    def __init__(self, points):
        self.middle = middle(points)
        self.ways = ways(self.middle)
        self.rights = rights(self.middle)
        self.bends = bends(self.middle)

    def beside(self, stop: float, aside: float) -> tuple[float, float, float]:
        """A place so far to the right of the road's middle, and the yaw of the road there."""
        first, part = int(stop) % len(self.middle), stop % 1
        after = (first + 1) % len(self.middle)
        x, z = self.middle[first] * (1 - part) + self.middle[after] * part
        right = self.rights[first] * (1 - part) + self.rights[after] * part
        way = self.ways[first] * (1 - part) + self.ways[after] * part
        return x + right[0] * aside, z + right[1] * aside, math.degrees(math.atan2(way[0], way[1]))

    def far(self, x: float, z: float) -> float:
        """How far a place is from the middle of the road."""
        return float(np.linalg.norm(self.middle - (x, z), axis=1).min())


def along(road, what, stops, aside, turn=0.0, **rest):
    for stop in stops:
        x, z, yaw = road.beside(stop, aside)
        yield plan.Put(what, x, z, yaw + turn, **rest)


def kerbs(road: Road, what: str, long: float = 6.0, without: tuple = (0, 0)) -> list[plan.Put]:
    """Rows of something on the inside of each bend, but for the stops between two."""
    found = []
    stop = 0.0
    while stop < len(road.middle) - 1:
        bend = np.mean([road.bends[(int(stop) + n) % len(road.middle)] for n in range(2)])
        if abs(bend) > 0.045 and not without[0] < stop < without[1]:
            x, z, yaw = road.beside(stop + 0.75, 4.75 if bend > 0 else -4.75)
            found.append(plan.Put(what, x, z, yaw + 90, shadow=False))
            # On the inside they stand closer together.
            stop += long / plan.STOP / max(0.45, 1 - abs(bend) * 4.75)
        else:
            stop += 1
    return found


def table(name: str, about: str, values, size: str = "ALL_STOPS") -> str:
    rows = [f"{value:.3f}" for value in values]
    lines = [", ".join(rows[i:i + 12]) for i in range(0, len(rows), 12)]
    body = ",\n    ".join(lines)
    return (f"// {about}\n" if about else "") + f"let {name}: [fix; {size}] = [\n    {body},\n];\n"


def write(path: pathlib.Path, roads: list[Road], shades: list[bool]) -> None:
    """Writes the tables of the game, one track after the other. `shades` says for each stop
    whether the sun is hidden."""
    asides = [best_line(road.middle) for road in roads]
    paces = [speeds(road.middle + road.rights * aside[:, None]) for road, aside in zip(roads, asides)]
    counts = [len(road.middle) for road in roads]
    points, way = np.vstack([road.middle for road in roads]), np.vstack([road.ways for road in roads])
    dark = ", ".join("true" if shade else "false" for shade in shades)
    firsts = ", ".join(str(sum(counts[:i])) for i in range(len(counts)))
    parts = [
        "// The roads of all tracks, one after the other, made by tools/lawn_art/make.py. `tracks.rv` reads them.\n",
        f"let TRACKS: u16 = {len(roads)};\nlet ALL_STOPS: u16 = {sum(counts)};\n",
        f"// Where the stops of a track begin, and how many it has.\nlet FIRST_STOPS: [u16; TRACKS] = [{firsts}];",
        f"let STOP_COUNTS: [u16; TRACKS] = [{', '.join(map(str, counts))}];\n",
        table("STOP_X", "The middle of the road, every four units. The first is at the start line.", points[:, 0]),
        table("STOP_Z", "", points[:, 1]),
        table("AHEAD_X", "The way ahead, with a length of 1.", way[:, 0]),
        table("AHEAD_Z", "", way[:, 1]),
        table("LINES", "How far to the right of the middle the best line is.", np.concatenate(asides)),
        table("PACES", "How fast one can be there without a slide.", np.concatenate(paces)),
        f"// Where the sun does not get to.\nlet SHADES: [bool; ALL_STOPS] = [{dark}];\n",
    ]
    path.write_text("\n".join(parts), "utf-8", newline="\n")


def tell(place: plan.Place) -> None:
    """Prints how a road drives."""
    line = middle(place.route)
    best = line + rights(line) * best_line(line)[:, None]
    pace = speeds(best)
    step = np.linalg.norm(np.roll(best, -1, 0) - best, axis=1)
    print(f"{place.name}: {len(line)} stops, tightest bend {1 / np.abs(bends(line)).max():.1f}, "
          f"on the best line {1 / np.abs(bends(best)).max():.1f}, "
          f"a lap in {(step / pace).sum() / 60:.1f} s, slowest {pace.min():.2f}")
