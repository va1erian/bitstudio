"""Joints: where the parts of a body are when hips, feet and hands are somewhere.

Places are in units of the game: `x` to the right, `y` up, `z` ahead. A turn is a matrix whose columns
are where the three axes of a part point. Limbs hang down along `y` and bend about their `x`.
"""

import dataclasses
import math

import numpy as np

UP, AHEAD = np.array([0.0, 1.0, 0.0]), np.array([0.0, 0.0, 1.0])


def turn(yaw: float = 0, pitch: float = 0, roll: float = 0) -> np.ndarray:
    """Rolled, then pitched down, then yawed to the right, in degrees: as `Turn` of the language."""
    (ys, yc), (ps, pc), (rs, rc) = ((math.sin(math.radians(a)), math.cos(math.radians(a))) for a in (yaw, pitch, roll))
    return np.array([[yc * rc + ys * ps * rs, ys * ps * rc - yc * rs, ys * pc],
                     [pc * rs, pc * rc, -ps],
                     [yc * ps * rs - ys * rc, ys * rs + yc * ps * rc, yc * pc]])


def angles(made: np.ndarray) -> tuple:
    """The yaw, pitch and roll of a turn."""
    pitch = math.asin(max(-1.0, min(1.0, -made[1, 2])))
    return tuple(math.degrees(a) for a in (math.atan2(made[0, 2], made[2, 2]), pitch, math.atan2(made[1, 0], made[1, 1])))


def unit(way: np.ndarray) -> np.ndarray:
    return way / max(1e-9, float(np.linalg.norm(way)))


def hanging(way: np.ndarray, front: np.ndarray) -> np.ndarray:
    """The turn of a limb that points along `way`, with its front as near to `front` as can be."""
    y = -unit(way)
    x = unit(np.cross(y, front))
    return np.stack([x, y, np.cross(x, y)], axis=1)


def reach(root: np.ndarray, to: np.ndarray, upper: float, lower: float, bends: np.ndarray, front: np.ndarray) -> tuple:
    """Two bones from `root` to a place, whose joint goes towards `bends`. Gives both turns. What is too
    far away is only pointed at."""
    way = to - root
    far = min(max(float(np.linalg.norm(way)), abs(upper - lower) + 0.05), (upper + lower) * 0.998)
    ahead = unit(way)
    side = unit(bends - ahead * float(np.dot(bends, ahead)))
    along = (upper**2 - lower**2 + far**2) / (2 * far)
    joint = root + ahead * along + side * math.sqrt(max(0.0, upper**2 - along**2))
    return hanging(joint - root, front), hanging(root + ahead * far - joint, front)


@dataclasses.dataclass
class Joint:
    """A part, where its middle is on another one, and the file of its mesh."""
    name: str
    at: tuple
    on: str | None = None
    mesh: str | None = None


class Skeleton:
    def __init__(self, joints: list[Joint], size: float = 1.0) -> None:
        # How much smaller the figure is than all that is said here about it.
        self.size = size
        self.joints = {one.name: one for one in joints}

    def at(self, name: str) -> np.ndarray:
        return np.array(self.joints[name].at, dtype=float)

    def head(self, folder: str) -> list[str]:
        """The lines that say what a figure is made of."""
        lines = []
        for one in self.joints.values():
            mesh = f"models/{folder}/{one.mesh}.mesh " if one.mesh else ""
            place = " ".join(f"{v * self.size:.4g}" for v in one.at)
            lines.append(f"part {one.name} {mesh}{place}" + (f" on={one.on}" if one.on else ""))
        return lines

    def pose(self, ticks: int, world: dict) -> str:
        """The line for parts that are turned and placed like this in the figure: {name: (turn, place)}.
        A part that is not in it stays as it was put on its own."""
        words = [f"pose {ticks}"]
        frames = {}
        for one in self.joints.values():
            above, below = frames[one.on] if one.on else (np.eye(3), np.zeros(3))
            made, place = world.get(one.name) or (above, below + above @ np.array(one.at))
            if place is None:
                place = below + above @ np.array(one.at)
            frames[one.name] = (made, place)
            own = [*angles(above.T @ made), *(above.T @ (place - below) - np.array(one.at))]
            own = [round(v, 1) + 0.0 for v in own[:3]] + [round(v * self.size, 2) + 0.0 for v in own[3:]]
            if any(own[3:]):
                words.append(f"{one.name}=" + ",".join(f"{v:g}" for v in own))
            elif any(own):
                words.append(f"{one.name}=" + ",".join(f"{v:g}" for v in own[:3]))
        return "  ".join(words)


# ---- Between keys ----

def slopes(times: np.ndarray, values: np.ndarray) -> np.ndarray:
    """How steep a curve is at each of its points so that it never swings beyond them (Fritsch and Carlson)."""
    steps = np.diff(times)
    rises = np.diff(values) / steps
    made = np.zeros_like(values)
    for n in range(1, len(values) - 1):
        a, b = rises[n - 1], rises[n]
        if a * b > 0:
            w, v = 2 * steps[n] + steps[n - 1], steps[n] + 2 * steps[n - 1]
            made[n] = (w + v) / (w / a + v / b)
    return made


def curve(times: list, values: list, at: float) -> float:
    """The value at a time, on a smooth line through all points."""
    t, v = np.array(times, dtype=float), np.array(values, dtype=float)
    if len(t) == 1 or at <= t[0]:
        return float(v[0])
    if at >= t[-1]:
        return float(v[-1])
    n = int(np.searchsorted(t, at, side="right")) - 1
    m, step = slopes(t, v), t[n + 1] - t[n]
    x = (at - t[n]) / step
    return float((2 * x**3 - 3 * x**2 + 1) * v[n] + (x**3 - 2 * x**2 + x) * step * m[n]
                 + (3 * x**2 - 2 * x**3) * v[n + 1] + (x**3 - x**2) * step * m[n + 1])


# ---- What hangs ----

class Hanging:
    """Something soft or on a chain: a weight on a thread, which its body drags along."""

    def __init__(self, length: float, stiff: float, drag: float, rest: np.ndarray) -> None:
        self.length, self.stiff, self.drag, self.rest = length, stiff, drag, rest
        self.at = self.was = None

    def step(self, root: np.ndarray, body: np.ndarray, wind: np.ndarray, floor: float = 0.1) -> np.ndarray:
        """One 60th of a second later. Gives the way from the root to the weight."""
        goal = root + body @ self.rest * self.length
        if self.at is None:
            self.at = self.was = goal.copy()
        speed = (self.at - self.was) * self.drag
        self.was = self.at.copy()
        self.at = self.at + speed + (goal - self.at) * self.stiff - UP * 0.012 + wind
        self.at[1] = max(self.at[1], floor)
        self.at = root + unit(self.at - root) * self.length
        return self.at - root
