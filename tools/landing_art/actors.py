"""The sheets of people and machines that were painted, made of their poses in `painted/`."""

import numpy as np

import casts
import paintings
from colors import HERO

GUNS = 4
AIMS = len(casts.WAISTS)
# Which renders show the poses of each painted picture, in its order.
POSES = {
    "hero_body": [f"body{aim}_{gun * 2}" for gun in range(GUNS) for aim in range(AIMS)],
    "hero_legs": [f"legs{i}" for i in range(12)],
    "hero_whole": [f"whole{i}" for i in range(5)],
    "hero_knife": [f"knife{i}" for i in range(3)],
    "army_soldier": [f"soldier{i}" for i in range(15)],
    "army_machines": [*(f"turret{i}" for i in range(6)), "drone0", "drone2"],
}
# Where a shot pushes the body for each way to aim: right and down, in pixels.
KICKS = ((-1, 0), (-1, 1), (0, 1), (-1, -1), (0, -1), (-1, 0))
# So many rows at the waist stay when a shot pushes the body, as the legs go on there.
WAIST = 3
# What a second picture is made of: the rows of the rotor of a drone, and the columns of the flame of a pod.
ROTOR, FLAME = 3, 8
# How much shorter the flame is every other time.
FLICKER = 3
# How many columns of the tails of the headband flutter.
TAILS = 5


def poses(dots=paintings.dots) -> dict[str, np.ndarray]:
    """All painted poses by the names of their renders."""
    found = {}
    for picture, names in POSES.items():
        whole = dots(picture)
        found |= zip(names, np.split(whole, len(names), axis=1))
    for alone in ("pod", "chute"):
        found[f"{alone}0"] = dots(alone)
    return found


def sheets() -> dict[str, list[np.ndarray]]:
    """The pictures of each cast that was painted, in the order of its renders."""
    found, plain = poses(), poses(paintings.reduced)
    for wide in ("drone0", "drone2"):
        found[f"drone{int(wide[-1]) + 1}"] = turned(found[wide])
    found["pod1"] = flickered(found["pod0"])
    made = {name: [middle(found[f"{name}{i}"], *casts.CASTS[name].size) for i in range(casts.CASTS[name].count)]
            for name in ("legs", "whole", "soldier", "turret", "drone", "pod", "chute")}
    made["body"] = []
    for aim in range(AIMS):
        for gun in range(GUNS):
            rest = found[f"body{aim}_{gun * 2}"]
            made["body"] += [rest, kicked(rest, aim), fluttered(rest, tails(plain[f"body{aim}_{gun * 2}"]))]
    # The strokes of the knife, which are the same with every gun: see `knife.rv`.
    made["body"] += [found[f"knife{i}"] for i in range(3)]
    return made


def turned(drone: np.ndarray) -> np.ndarray:
    """A drone whose rotor has turned, so that half of its blades is seen."""
    out = drone.copy()
    ys, xs = np.nonzero(out[..., 3])
    blades = np.s_[ys.min():ys.min() + ROTOR]
    quarter = (xs.max() + 1 - xs.min()) // 4
    out[blades][:, :xs.min() + quarter] = 0
    out[blades][:, xs.max() + 1 - quarter:] = 0
    return out


def flickered(pod: np.ndarray) -> np.ndarray:
    """A pod whose flame is shorter: its tip is gone, and the rest goes on into the hull."""
    out = pod.copy()
    left = np.flatnonzero(pod[..., 3].any(axis=0)).min()
    flame = np.s_[:, left:left + FLAME]
    out[flame] = 0
    out[:, left + FLICKER:left + FLAME] = pod[:, left:left + FLAME - FLICKER]
    return out


def middle(dots: np.ndarray, wide: int, high: int) -> np.ndarray:
    """The middle of a picture whose box was larger."""
    top, left = (dots.shape[0] - high) // 2, (dots.shape[1] - wide) // 2
    return dots[top:top + high, left:left + wide]


def kicked(rest: np.ndarray, aim: int) -> np.ndarray:
    """The body pushed back by a shot. It is the same picture as at rest, so that nothing flickers."""
    right, down = KICKS[aim]
    pushed = np.zeros_like(rest)
    high, wide = rest.shape[:2]
    pushed[max(0, down):high + min(0, down), max(0, right):wide + min(0, right)] = \
        rest[max(0, -down):high + min(0, -down), max(0, -right):wide + min(0, -right)]
    waist = casts.WAISTS[aim][1]
    still = np.s_[waist - WAIST:]
    pushed[still] = rest[still]
    return pushed


def tails(rest: np.ndarray) -> np.ndarray:
    """Where the ends of the headband are in a body in the colours of the hero."""
    scarf = np.any([(rest == (*HERO[name], 255)).all(-1) for name in ("r", "d", "m")], axis=0)
    left = np.flatnonzero(scarf.any(axis=0)).min()
    ends = scarf.copy()
    ends[:, left + TAILS:] = False
    # The line below them goes with them.
    ends[1:] |= ends[:-1] & (rest[1:] == (*HERO["k"], 255)).all(-1)
    return ends


def fluttered(rest: np.ndarray, ends: np.ndarray) -> np.ndarray:
    """The body with the ends of the headband a pixel higher, as in the wind."""
    out = rest.copy()
    out[ends] = 0
    ys, xs = np.nonzero(ends)
    ys, xs = ys[ys > 0], xs[ys > 0]
    free = out[ys - 1, xs, 3] == 0
    out[ys[free] - 1, xs[free]] = rest[ys[free], xs[free]]
    return out
