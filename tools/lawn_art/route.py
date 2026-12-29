"""The road as cars know it: its stops, the best line along them, and how fast to be."""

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


def middle(step: float = plan.STOP) -> np.ndarray:
    return spaced(smooth(np.array(plan.ROUTE, float)), step)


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


def table(name: str, about: str, values) -> str:
    rows = [f"{value:.3f}" for value in values]
    lines = [", ".join(rows[i:i + 12]) for i in range(0, len(rows), 12)]
    body = ",\n    ".join(lines)
    return f"// {about}\nlet {name}: [fix; STOPS] = [\n    {body},\n];\n"


def write(path: pathlib.Path, shades: list[bool]) -> None:
    """Writes the tables of the game. `shades` says for each stop whether the sun is hidden."""
    points = middle()
    way, aside = ways(points), best_line(points)
    pace = speeds(points + rights(points) * aside[:, None])
    dark = ", ".join("true" if shade else "false" for shade in shades)
    parts = [
        "// The road, made by tools/lawn_art/make.py.\n",
        f"let STOPS: u16 = {len(points)};\n",
        table("STOP_X", "The middle of the road, every four units. The first is at the start line.", points[:, 0]),
        table("STOP_Z", "", points[:, 1]).removeprefix("// \n"),
        table("AHEAD_X", "The way ahead, with a length of 1.", way[:, 0]),
        table("AHEAD_Z", "", way[:, 1]).removeprefix("// \n"),
        table("LINES", "How far to the right of the middle the best line is.", aside),
        table("PACES", "How fast one can be there without a slide.", pace),
        f"// Where the sun does not get to.\nlet SHADES: [bool; STOPS] = [{dark}];\n",
    ]
    path.write_text("\n".join(parts), "utf-8", newline="\n")


if __name__ == "__main__":
    line = middle()
    best = line + rights(line) * best_line(line)[:, None]
    pace = speeds(best)
    step = np.linalg.norm(np.roll(best, -1, 0) - best, axis=1)
    print(f"{len(line)} stops, {len(line) * plan.STOP:.0f} units, tightest bend "
          f"{1 / np.abs(bends(line)).max():.1f}, on the best line {1 / np.abs(bends(best)).max():.1f}, "
          f"a lap in {(step / pace).sum() / 60:.1f} s, slowest {pace.min():.2f}")
