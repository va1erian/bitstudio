"""Searches the fastest lap of a track with the numbers of the game, to check tracks and
handling before anybody drives them.

    python tools/rally_art/lap.py                    all tracks, with drifts and without
    python tools/rally_art/lap.py world lap.txt      one, and the buttons as an input script

A step here does exactly what the game does with the player's car in two frames, in whole
numbers as there: `drive_player` in `drivers.rv`, `go_on` and `feel_ground` in `cars.rv`. So
the buttons that are found drive the same lap in the game, which a test in
`crates/rivet-project/tests/rally.rs` does. There are no other cars.
"""

import pathlib
import re
import sys
from dataclasses import dataclass

import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "clay"))

import compose  # noqa: E402
import roads  # noqa: E402
import tables  # noqa: E402
import tracks as every_track  # noqa: E402
from space import TILE, WORLD  # noqa: E402

SOURCES = HERE.parent.parent / "examples/rally/src"
ONE = 65536
ROAD, WATER, ICE, PAD, MOUND, SOLID = map(
    roads.SURFACES.index, ("road", "water", "ice", "pad", "mound", "solid"))
# As in `drivers.rv`: how far before a stop the next one is headed for, and how near one is.
AHEAD, NEAR = 20, 96
# The steps in the air.
FLIGHT = 22
SINE = np.array(tables.sine())


def numbers(source: pathlib.Path) -> dict[str, np.ndarray]:
    """The constants of a file, `fix` ones in 65536ths."""
    text = re.sub(r"//.*", "", source.read_text("utf-8"))
    found = {}
    for name, kind, value in re.findall(r"let (\w+): (.+?) = (.+?);", text, re.S):
        values = [float(each) for each in re.findall(r"-?[\d.]+", value)]
        scale = ONE if "fix" in kind else 1
        whole = np.array([round(each * scale) for each in values])
        found[name] = whole if "[" in kind else whole[0]
    return found


RULES = numbers(SOURCES / "handling.rv")
FORDS = numbers(SOURCES / "ground.rv")["FORDS"]


class Track:
    """A road and what is around it, as the game knows it."""

    def __init__(self, ground: roads.World, surfaces: np.ndarray):
        points = np.array(roads.route(ground))
        self.x, self.y, self.ahead_x, self.ahead_y = points.T
        self.stops = len(points)
        self.heading = np.round(np.arctan2(self.ahead_y, self.ahead_x) * 128 / np.pi).astype(int) % 256
        self.surfaces = surfaces
        far_x = between(self.x, np.roll(self.x, -1))
        far_y = between(self.y, np.roll(self.y, -1)) / 0.75
        # How far each stop is from the first, and the whole way around.
        self.along = np.concatenate(([0], np.cumsum(np.hypot(far_x, far_y))))


def between(a, b):
    """The short way from one place in the world to another."""
    side = WORLD[0]
    return ((b - a + side // 2) & (side - 1)) - side // 2


# What the state of a car has, each an array with one number for each car.
STATE = ("x", "y", "speed", "heading", "stop", "passed", "side", "pay", "spurt", "turned",
         "nose", "swing", "loose", "drawn", "ground", "air", "step_x", "step_y", "held")


@dataclass
class Buttons:
    """What is held in a step: -1 for left, 1 for right; and whether B and A are."""

    hand: np.ndarray
    b: np.ndarray
    a: np.ndarray


def begin(track: Track, x: int, y: int) -> dict[str, np.ndarray]:
    """A car that stands at a pixel of the world and looks to the east."""
    car = {name: np.zeros(1, int) for name in STATE}
    away = np.abs(between(x, track.x)) + np.abs(between(y, track.y))
    car["x"] += x * ONE
    car["y"] += y * ONE
    car["stop"] += int(np.argmin(away))
    car["passed"] += car["stop"] - track.stops
    return car


def step(track: Track, car: dict[str, np.ndarray], held: Buttons) -> np.ndarray:
    """Two frames. Gives which cars are still on their way: those that hit something solid or
    are lost are of no use to a search."""
    near = _pass_stop(track, car)
    lands = car["air"] == 1
    car["air"] = np.maximum(car["air"] - 1, 0)
    rolls = car["air"] == 0
    # In the air the same direction is held on, so that the car does not turn there.
    hand = np.where(rolls, held.hand, car["held"])
    held.hand[:] = car["held"] = hand
    driven = {name: car[name].copy() for name in STATE}
    # A car that has just landed feels what it is on. For others that is known.
    driven["ground"] = np.where(lands, _surface(track, car["x"], car["y"]), car["ground"])
    # In the air the tail has calmed down.
    for name in ("nose", "swing", "loose", "drawn"):
        driven[name] = np.where(lands, 0, car[name])
    _mind_drift(driven, held)
    _pedals(driven, held)
    _steer(driven, held)
    _slow(track, driven)
    _go_on(driven)
    free = _feel_ground(track, driven)
    for name in STATE:
        car[name] = np.where(rolls, driven[name], car[name])
    for axis in ("x", "y"):
        for _ in range(2):
            car[axis] = car[axis] + car[f"step_{axis}"]
            # The world goes on at its other edge, at a whole pixel.
            pixel = car[axis] >> 16
            over = (pixel < 0) | (pixel >= WORLD[0])
            car[axis] = np.where(over, (pixel % WORLD[0]) * ONE, car[axis])
    return near & (free | ~rolls)


def _pass_stop(track, car):
    stop = car["stop"]
    far_x = between(car["x"] >> 16, track.x[stop])
    far_y = between(car["y"] >> 16, track.y[stop])
    near = (np.abs(far_x) < NEAR) & (np.abs(far_y) < NEAR)
    passes = near & (left_to(track, car) < AHEAD)
    after = (stop + 1) % track.stops
    turned = ((track.heading[after] - track.heading[stop] + 128) % 256 - 128) * car["side"]
    paid = passes & (car["side"] != 0)
    car["pay"] = np.where(paid, np.maximum(car["pay"] + turned, 0), car["pay"])
    car["stop"] = np.where(passes, after, stop)
    car["passed"] = car["passed"] + passes
    return near


def left_to(track, car):
    """How many pixels of the road are left to the next stop."""
    stop = car["stop"]
    far_x = between(car["x"] >> 16, track.x[stop])
    far_y = between(car["y"] >> 16, track.y[stop])
    ground = far_y + (far_y >> 2) + (far_y >> 4)
    return far_x * track.ahead_x[stop] + ground * track.ahead_y[stop] >> 4


def _surface(track, x, y):
    """What is at places in 65536ths of a pixel."""
    return track.surfaces[(y >> 19) % (WORLD[1] // TILE), (x >> 19) % (WORLD[0] // TILE)]


def _end_drift(car, ends):
    won = np.where(car["pay"] >= RULES["PAYS_WHOLE"], RULES["WHOLE_SPURT"],
                   np.where(car["pay"] >= RULES["PAYS_HALF"], RULES["HALF_SPURT"], 0))
    ends = ends & (car["side"] != 0)
    car["spurt"] = np.where(ends, np.maximum(car["spurt"], won), car["spurt"])
    car["side"] = np.where(ends, 0, car["side"])


def _mind_drift(car, held):
    drifts = car["side"] != 0
    begins = ~drifts & held.a & (car["speed"] > RULES["DRIFTS_FROM"])
    _end_drift(car, ~held.a | (car["speed"] < RULES["DRIFTS_FROM"]))
    car["side"] = np.where(begins, held.hand, car["side"])
    begins = begins & (held.hand != 0)
    car["loose"] = np.where(begins, 1, car["loose"])
    car["swing"] = car["swing"] + begins * RULES["KICK"] * car["side"]
    car["pay"] = np.where(begins, 0, car["pay"])


def _pedals(car, held):
    speed, drifts, spurts = car["speed"], car["side"] != 0, car["spurt"] > 0
    top = np.where(spurts, RULES["SPURTING"],
                   np.where(drifts & (car["ground"] != ICE), RULES["DRIFTING"][_way(car, held)], RULES["FASTEST"]))
    gas = np.where(spurts, RULES["SPURT_GAS"][car["ground"]], RULES["GAS"])
    driven = np.where(speed > top, np.maximum(speed - RULES["EASE"], top), np.minimum(speed + gas, top))
    braked = np.maximum(speed - RULES["BRAKE"], RULES["REVERSE"])
    rolled = np.where(speed > 0, np.maximum(speed - RULES["COAST"], 0), np.minimum(speed + RULES["COAST"], 0))
    car["speed"] = np.where(held.b | drifts, driven, np.where(held.a, braked, rolled))
    car["spurt"] = np.maximum(car["spurt"] - 1, 0)


def _way(car, held):
    """How they steer in a drift: 0 against it, 1 not at all, 2 into it."""
    return held.hand * car["side"] + 1


def _swing_tail(car, held):
    side = car["side"]
    wanted = RULES["SLIPS"][_way(car, held)] * side
    swing = car["swing"] + (wanted - car["nose"] >> RULES["PULL"]) - (car["swing"] >> RULES["CALMS"])
    nose = car["nose"] + swing
    caught = (side == 0) & (np.abs(nose) <= RULES["CAUGHT"]) & (np.abs(swing) < RULES["CAUGHT"])
    for name, value in (("nose", nose), ("swing", swing), ("loose", car["loose"])):
        car[name] = np.where(caught, 0, value)


def _steer(car, held):
    speed, side, hand = car["speed"], car["side"], held.hand
    _swing_tail(car, held)
    pull = (car["nose"] >> 8) * RULES["GRIP"]
    car["drawn"] = np.where(car["loose"] == 1, car["drawn"] + (pull - car["drawn"] >> RULES["LAGS"]), 0)
    slide = car["drawn"]
    lock = RULES["LOCK"][np.abs(speed) * 8 >> 16]
    turn = np.where(car["turned"] == 0, lock >> 1, np.where(car["turned"] == 1, lock - (lock >> 2), lock))
    turn = np.where(car["ground"] == ICE, turn >> 1, turn)
    steers = (np.abs(speed) > RULES["ROLLS"]) & (hand != 0)
    wheel = np.where(steers, turn * hand * np.where(speed > 0, 1, -1), 0)
    turned = np.where(steers, np.minimum(car["turned"] + 1, 2), 0)
    car["turned"] = np.where(side != 0, car["turned"], turned)
    car["heading"] = (car["heading"] + slide + np.where(side != 0, 0, wheel)) % ONE


def _slow(track, car):
    ground = car["ground"]
    lap = np.clip((car["passed"] - 1) // track.stops, 0, len(FORDS) - 1)
    least = np.where(ground == WATER, FORDS[lap], RULES["SLOWS_TO"][ground])
    slows = (ground != ROAD) & (car["speed"] > least)
    car["speed"] = car["speed"] - np.where(slows, RULES["SLOWS_BY"][ground], 0)


def _go_on(car):
    heading = car["heading"] >> 8
    speed = car["speed"] * 128 >> 16
    south = SINE[heading] * speed
    car["step_x"] = SINE[(heading + 64) % 256] * speed * 8
    car["step_y"] = (south - (south >> 2)) * 8


def _feel_ground(track, car):
    x, y = car["x"] + car["step_x"] * 2, car["y"] + car["step_y"] * 2
    ground = _surface(track, x, y)
    new = ground != car["ground"]
    car["ground"] = ground
    car["spurt"] = np.where(new & (ground == PAD), np.maximum(car["spurt"], RULES["HALF_SPURT"]), car["spurt"])
    flies = new & (ground == MOUND) & (car["speed"] > RULES["FLIES_FROM"])
    _end_drift(car, flies)
    car["air"] = np.where(flies, FLIGHT, car["air"])
    return ground != SOLID


# ---- The search ----

# The buttons that make a difference: a direction, and gas, brake, nothing or a drift.
CHOICES = [(hand, b, a) for hand in (-1, 0, 1) for b, a in ((1, 0), (0, 1), (0, 0), (1, 1)) if (hand, b, a) != (0, 1, 1)]


@dataclass
class Lap:
    """The fastest lap that was found: the buttons of each step, and how it was driven."""

    steps: int
    buttons: list[tuple[int, int, int]]
    # The part of it that was driven sideways.
    sideways: float

    @property
    def seconds(self) -> float:
        return self.steps / 30


def search(track: Track, at: tuple[int, int], drifts: bool = True, hold: int = 4, beam: int = 1200,
           laps: int = 1) -> Lap:
    """From a standing start at a pixel of the world until the line is crossed for the last
    time. Buttons are chosen every `hold` steps, and the best `beam` cars go on. The time
    counts from the first crossing."""
    choices = np.array([each for each in CHOICES if drifts or not (each[2] and (each[0] or each[1]))])
    car = begin(track, *at)
    crossed = np.zeros(1, int)
    history = []
    for time in range(0, 20000, hold):
        count = len(car["x"])
        parent = np.repeat(np.arange(count), len(choices))
        car = {name: car[name][parent] for name in STATE}
        crossed = crossed[parent]
        hand, b, a = np.tile(choices, (count, 1)).T
        alive = np.ones(len(parent), bool)
        held = Buttons(hand.copy(), b == 1, a == 1)
        for i in range(hold):
            alive &= step(track, car, held)
            crossed = np.where((crossed == 0) & (car["passed"] == 1), time + i, crossed)
            done = alive & (car["passed"] > laps * track.stops)
            if done.any():
                winner = int(np.flatnonzero(done)[0])
                history.append((parent, held.hand, b, a, car["side"]))
                return _told(history, winner, time + i - int(crossed[winner]), hold, i + 1)
        best = _best(track, car, alive, beam)
        history.append((parent[best], held.hand[best], b[best], a[best], car["side"][best]))
        car = {name: car[name][best] for name in STATE}
        crossed = crossed[best]
    raise SystemExit("no way around was found")


def _best(track, car, alive, beam):
    """The cars that are furthest, and only one of those that are nearly the same."""
    way = track.along
    far = car["passed"] // track.stops * way[-1] + way[car["stop"]] - left_to(track, car)
    # What it costs to get back to the top speed, in pixels: that many steps more slowly.
    lost = np.maximum(RULES["FASTEST"] - car["speed"], 0) / ONE
    lost = lost * lost / (RULES["GAS"] / ONE)
    saved = np.where(car["side"] != 0, np.minimum(car["pay"], RULES["PAYS_WHOLE"]) * 0.3, 0)
    worth = np.where(alive, far - lost + car["spurt"] + saved, -1e9)
    alike = np.stack([car["x"] // (6 * ONE), car["y"] // (6 * ONE), car["heading"] // 2048,
                      car["speed"] // (ONE // 5), car["side"], car["pay"] // 12, car["spurt"] // 6,
                      car["nose"] // 2048])
    order = np.argsort(-worth, kind="stable")
    _, first = np.unique(alike[:, order], axis=1, return_index=True)
    best = order[np.sort(first)[:beam]]
    return best[alive[best]]


def _told(history, winner, steps, hold, last):
    buttons, sideways = [], 0
    for at, (parent, hand, b, a, side) in enumerate(reversed(history)):
        length = last if at == 0 else hold
        buttons += [(int(hand[winner]), int(b[winner]), int(a[winner]))] * length
        sideways += length * bool(side[winner])
        winner = parent[winner]
    return Lap(steps, buttons[::-1], sideways / len(buttons))


def script(lap: Lap) -> str:
    """The buttons as an input script, of which the first step is in frame 0."""
    lines, before = [f"# {lap.steps} steps from the line to the line"], None
    for at, (hand, b, a) in enumerate(lap.buttons):
        if (hand, b, a) != before:
            held = [name for name, on in (("left", hand < 0), ("right", hand > 0), ("b", b), ("a", a)) if on]
            lines.append(f"{at * 2} 1 {'+'.join(held) or 'none'}")
        before = (hand, b, a)
    return "\n".join(lines) + "\n"


def tracks() -> dict[str, tuple[Track, tuple[int, int]]]:
    """Each track, and where the player's car stands at its start."""
    return {each.map: (Track(each.ground, compose.surfaces(each)), each.starts) for each in every_track.ALL}


def main() -> None:
    name, *file = sys.argv[1:] or [None]
    for each, (track, at) in tracks().items():
        if name in (None, each):
            with_drifts, without = (search(track, at, drifts) for drifts in (True, False))
            print(f"{each}: {with_drifts.seconds:.1f} s, {with_drifts.sideways:.0%} of it sideways, "
                  f"and {without.seconds:.1f} s without drifts")
            if file:
                pathlib.Path(file[0]).write_text(script(with_drifts), "utf-8", newline="\n")


if __name__ == "__main__":
    main()
