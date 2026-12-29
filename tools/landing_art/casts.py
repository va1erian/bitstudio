"""Which model is in which picture: its size, where in it the origin of the model is, how
many pictures there are and how each is made."""

import dataclasses
import importlib
from collections.abc import Callable

import kits
from space import TOWARDS_US


@dataclasses.dataclass(frozen=True)
class Cast:
    size: tuple[int, int]
    # The pixel that shows the origin.
    at: tuple[int, int]
    count: int
    build: Callable[[int], None]
    turn: float = TOWARDS_US
    # Whether it is shown in its own colours, as ground is, and who lights it then.
    air: str = ""
    # How far away the camera is, in pixels; 0 is a camera that sees nothing get smaller.
    lens: float = 0
    # Whether it is wet and mirrors light: see `varnish` in `render.py`.
    wet: bool = False
    # How many pixels a pixel of the model becomes.
    zoom: float = 1


def _of(module: str, function: str, *given) -> Callable[[int], None]:
    """Calls a function of a model file, which only Blender's Python can load, with the
    number of the picture."""
    return lambda number: getattr(importlib.import_module(module), function)(*given, number)


# The waist of each picture of the hero's body, which leaves room for the gun: see `AIMS` in
# `people.py`. The last one lies.
WAISTS = ((9, 24), (9, 30), (14, 31), (9, 21), (12, 19), (3, 25))
# People and what is about as large are smaller than their models, to leave room for the bullets.
PEOPLE = 0.8

CASTS = {
    **{f"body{aim}_": Cast((32, 32), waist, 8, _of("people", "aiming", aim), zoom=PEOPLE) for aim, waist in enumerate(WAISTS)},
    "legs": Cast((32, 24), (16, 1), 12, _of("people", "hero_legs"), zoom=PEOPLE),
    "whole": Cast((40, 32), (18, 31), 5, _of("people", "whole"), zoom=PEOPLE),
    "chute": Cast((48, 40), (24, 54), 1, _of("people", "chute"), 0, zoom=PEOPLE),
    "soldier": Cast((32, 40), (14, 37), 15, _of("people", "soldier"), zoom=PEOPLE),
    "turret": Cast((24, 24), (12, 11), 6, _of("machines", "turret"), zoom=PEOPLE),
    "mortar": Cast((24, 24), (12, 22), 3, _of("machines", "mortar"), zoom=PEOPLE),
    "drone": Cast((24, 16), (12, 8), 4, _of("machines", "drone"), zoom=PEOPLE),
    "hound": Cast((32, 24), (15, 22), 6, _of("machines", "hound"), zoom=PEOPLE),
    "pod": Cast((48, 24), (28, 12), 2, _of("machines", "pod")),
    "husk": Cast((32, 40), (14, 37), 9, _of("beasts", "husk"), zoom=PEOPLE),
    "leaper": Cast((24, 16), (12, 14), 6, _of("beasts", "leaper"), zoom=PEOPLE),
    "egg": Cast((24, 24), (12, 22), 3, _of("beasts", "egg"), zoom=PEOPLE),
    "polyp": Cast((24, 24), (12, 22), 3, _of("beasts", "polyp"), zoom=PEOPLE),
    "twin": Cast((48, 40), (24, 18), 2, _of("machines", "twin"), 0),
    "raft": Cast((48, 16), (24, 2), 1, _of("machines", "raft"), 0),
    "wurm": Cast((32, 32), (16, 16), 7, _of("beasts", "wurm"), 0),
    "skull": Cast((48, 48), (24, 22), 2, _of("beasts", "skull")),
    "hand": Cast((48, 48), (24, 24), 2, _of("beasts", "hand"), 0),
}

# The last enemy, which came from far away, looks like nothing else here.
WET = ("alien", "alienmaw")
# The camera of the large pictures.
LENS = 420
# What levels are built of, and what is behind them.
CASTS |= {
    f"{name}-": Cast(size, at, 1, _of(module, "build", name), 0, air, LENS if module == "views" else 0,
                     name in WET)
    for module, air, pieces in kits.ALL for name, (size, at) in pieces.items()
}


def names() -> list[str]:
    return [f"{name}{i}" for name, cast in CASTS.items() for i in range(cast.count)]


def find(name: str) -> tuple[Cast, int]:
    """The cast of a render, and its number in it."""
    kind = name.rstrip("0123456789")
    return CASTS[kind], int(name[len(kind):])
