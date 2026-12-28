"""Somebody who drives like most people: they see a little of the road, need a sixth of a
second to do anything, and are never quite sure of the direction. The search of `lap.py`
drives better than anybody, so it does not tell whether a car is pleasant to drive. This does,
a little: what this driver cannot keep on the road is no fun.

    python tools/rally_art/novice.py
"""

import math
import random
from dataclasses import dataclass

import numpy as np

import lap
import roads

# The stops ahead that they steer for, and the steps until their hands do it.
SEES, HANDS = 5, 5
# How wrong they judge a direction, in 256ths of a full turn, and what they do not correct.
UNSURE, CARELESS = 3, 8
# From how sharp a turn on they lift, unless they are slow.
SHARP, SLOW = 22, 1.9
# By how much the road has to turn within a piece for them to drift. A wide corner turns less,
# and there one is faster without.
GENTLE = 48
# In a slide they see where the car points, and that it will go there: so much of the way.
TRUST = 0.3
GRASS = roads.SURFACES.index("grass")


@dataclass
class Drive:
    """How it went: the seconds of each lap, and the parts of the time that were sideways and
    on the grass."""

    laps: list[float]
    sideways: float
    grass: float


class Novice:
    """`way` is to which side they drift, 0 while they do not."""

    def __init__(self, track: lap.Track, drifts: bool):
        self.track, self.drifts, self.way = track, drifts, 0
        self.chance = random.Random(1)

    def turns(self, stop: int, first: int, last: int) -> int:
        """How far the road turns between two stops from here."""
        heading = self.track.heading
        stops = self.track.stops
        return (heading[(stop + last) % stops] - heading[(stop + first) % stops] + 128) % 256 - 128

    def decide(self, car: dict[str, np.ndarray]) -> tuple[int, bool, bool]:
        """The direction, and whether they press B and A."""
        track, stop, speed = self.track, int(car["stop"][0]), car["speed"][0] / lap.ONE
        ahead = (stop + SEES) % track.stops
        far_x = lap.between(int(car["x"][0]) >> 16, track.x[ahead])
        far_y = lap.between(int(car["y"][0]) >> 16, track.y[ahead]) / 0.75
        wanted = math.atan2(far_y, far_x) * 128 / math.pi + self.chance.gauss(0, UNSURE)
        goes = car["heading"][0] + (car["nose"][0] * TRUST if car["loose"][0] else 0)
        wrong = (wanted - goes / 256 + 128) % 256 - 128
        if self.drifts:
            hand = self._drift(stop, speed, wrong)
            if self.way:
                return hand, True, True
        hand = 0 if abs(wrong) < CARELESS else int(math.copysign(1, wrong))
        return hand, not (abs(wrong) > SHARP and speed > SLOW), False

    def _drift(self, stop: int, speed: float, wrong: float) -> int:
        corner, here = self.turns(stop, 1, 9), self.turns(stop, -1, 4)
        if not self.way:
            if abs(corner) >= GENTLE and abs(here) >= 8 and speed > 1.7:
                self.way = int(math.copysign(1, corner))
            return self.way
        inwards = wrong * self.way
        if here * self.way <= 4 and inwards < 6:
            self.way = 0
        return self.way if inwards > 26 else 0 if inwards > 8 else -self.way


def drive(track: lap.Track, at: tuple[int, int], drifts: bool, laps: int = 2) -> Drive:
    novice, car = Novice(track, drifts), lap.begin(track, *at)
    waiting = [(0, True, False)] * HANDS
    lines, sideways, grass, steps = [], 0, 0, 0
    while len(lines) <= laps:
        waiting.append(novice.decide(car))
        hand, b, a = waiting.pop(0)
        before = int(car["passed"][0])
        lap.step(track, car, lap.Buttons(np.array([hand]), np.array([b]), np.array([a])))
        steps += 1
        if steps > 10000:
            raise SystemExit("they never came around")
        if car["passed"][0] > before and (car["passed"][0] - 1) % track.stops == 0:
            lines.append(steps)
        sideways += int(car["side"][0] != 0)
        grass += int(car["ground"][0] == GRASS)
    times = [(end - start) / 30 for start, end in zip(lines, lines[1:])]
    return Drive(times, sideways / steps, grass / steps)


def main() -> None:
    for name, (track, at) in lap.tracks().items():
        for drifts in (True, False):
            went = drive(track, at, drifts)
            print(f"{name}, {'with' if drifts else 'without'} drifts: "
                  f"{', '.join(f'{each:.1f}' for each in went.laps)} s, "
                  f"{went.sideways:.0%} of it sideways, {went.grass:.0%} on the grass")


if __name__ == "__main__":
    main()
