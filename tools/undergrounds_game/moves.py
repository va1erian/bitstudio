"""What people do beside walking: blows, throws, tumbles. Each movement is a few keys that a smooth line goes
through, and it has the parts that a drawn one has: the body winds up, the hips go first, the arm follows,
and it goes on for a moment after it has landed. The ticks at which blows land are those of `src/acts.rv`.
"""

import math

import numpy as np

from bones import turn
from people import HERO, REST, Move, keyed
from shapes import GAME

import beasts
import gaits

# Both arms up, one foot ahead.
READY = {"hips": (0, -0.42, 0, -28, 6, 0), "chest": (6, 8, 0), "head": (0, 2, 0), "foot_l": (0.05, 0, 0.75, 0, 0), "foot_r": (0.15, 0, -0.65, 6, 34),
         "hand_l": (0.62, -0.42, 1.35, 0.5), "hand_r": (0.58, -0.62, 1.0, 0.5)}
OVER = {"hand_l": (0.95, 1.72, 0.25, 1.0), "hand_r": (0.95, 1.72, 0.25, 1.0)}
APART = {"foot_l": (0.12, 0, 0.35, 0, 8), "foot_r": (0.12, 0, -0.35, 0, 16)}


def aimed(pose: dict, **hands) -> dict:
    """With hands that are said as (x, y, z, out) in the figure, whichever way its chest has turned: a fist lands
    straight ahead. `x` is to the right for both."""
    said = {**REST, **pose}
    chest = turn(*said["hips"][3:]) @ turn(*said["chest"])
    made = dict(pose)
    for name, (x, y, z, out) in hands.items():
        own = chest.T @ np.array([x, y, z])
        # `y` of a hand counts from the shoulders, and so does this place.
        made[name] = (float(own[0]) * (-1 if name == "hand_l" else 1), float(own[1]), float(own[2]), out)
    return made


def but(pose: dict, **changes) -> dict:
    return {**pose, **changes}


def resting() -> list[Move]:
    calm = {"hips": (0.06, -0.10, 0, -6, 1, 1), "chest": (3, 2, -1), "foot_l": (0.02, 0, 0.18, 0, 8), "foot_r": (0.06, 0, -0.16, 0, 18)}
    deep = but(calm, hips=(0.07, -0.13, 0, -6, 1, 1), chest=(3, -2, -1), hand_l=(1.38, -2.04, 0.36, 0.45), hand_r=(1.38, -2.04, 0.36, 0.45), head=(0, -2, 0))
    aside = but(calm, hips=(-0.05, -0.12, 0, 5, 1, -1), chest=(-2, 1, 1), head=(16, 1, 0))
    up = but(READY, hips=(0, -0.36, 0.03, -28, 6, 0), hand_l=(0.62, -0.36, 1.38, 0.5), hand_r=(0.58, -0.54, 1.02, 0.5))
    held = {"hips": (0, -0.2, 0, 0, -3, 0), "chest": (0, -4, 0), "head": (0, -6, 0), **APART}
    return [
        keyed("stand", (0, calm), (44, deep), (96, calm), (130, aside), (170, aside), (200, calm), step=6, loop=True),
        keyed("ready_stand", (0, READY), (18, up), (36, READY), step=4, loop=True),
        keyed("hold", (0, {**held, **OVER}), (30, {**held, **OVER, "hips": (0, -0.27, 0, 0, -3, 0)}), (60, {**held, **OVER}), step=5, loop=True),
    ]


def guarding() -> list[Move]:
    # Both arms crossed in front of the face, behind them somebody who is small.
    low = {"hips": (0, -0.72, -0.1, -20, 10, 0), "chest": (8, 14, 0), "head": (0, 8, 0), "foot_l": (0.12, 0, 0.8, 0, 4), "foot_r": (0.22, 0, -0.75, 10, 36),
           "hand_l": (0.02, 0.22, 1.35, 0.9), "hand_r": (0.12, 0.05, 1.55, 0.9)}
    return [
        keyed("guard", (0, low), (14, but(low, hips=(0, -0.77, -0.1, -20, 10, 0))), (28, low), step=4, loop=True),
        keyed("stopped", (0, low), (3, but(low, hips=(0, -0.95, -0.55, -20, -2, 0), chest=(8, 4, 0), hand_l=(0.0, 0.3, 1.0, 0.9), hand_r=(0.1, 0.1, 1.2, 0.9))),
              (14, low), step=2),
    ]


def striking() -> list[Move]:
    wound = but(READY, hips=(0, -0.55, -0.25, 34, 2, 0), chest=(26, 2, 0), hand_r=(1.35, -0.55, -0.75, 0.9), hand_l=(0.55, -0.3, 1.45, 0.4))
    landed = {"hips": (0, -0.62, 0.55, -30, 12, 0), "chest": (-26, 6, 0), "head": (0, 4, 0), "foot_l": (0.1, 0, 1.25, 0, 0), "foot_r": (0.2, 0, -0.75, 34, 14),
              "hand_l": (0.85, -0.75, 0.5, 0.7)}
    beyond = aimed(but(landed, hips=(0, -0.66, 0.62, -38, 14, 0), chest=(-30, 8, 0)), hand_r=(-0.35, -0.2, 3.05, 0.5))
    landed = aimed(landed, hand_r=(0.05, 0.05, 3.2, 0.5))
    # The left one comes from the side, with the elbow as high as the fist.
    hooked = but(landed, hips=(0, -0.70, 0.55, 30, 12, 0), chest=(30, 6, 0), foot_l=(0.1, 0, 1.25, 20, -30), hand_r=(0.8, -0.55, 0.8, 0.7))
    round_ = aimed(but(hooked, hips=(0, -0.72, 0.6, 44, 14, 0), chest=(38, 6, 0)), hand_l=(1.3, 0.0, 2.35, 1.0))
    hooked = aimed(hooked, hand_l=(0.25, 0.2, 2.85, 1.0))
    # A kick, straight ahead, with the whole hip behind it.
    drawn = {"hips": (0, -0.25, 0.05, -14, -6, 0), "chest": (-6, 8, 0), "head": (0, 4, 0), "foot_l": (0, 0, 0.35, 0, 14), "foot_r": (-0.2, 2.35, 0.9, -8, 0),
             "hand_l": (0.8, -0.5, 1.2, 0.6), "hand_r": (0.95, -0.7, 0.85, 0.6)}
    kicked = but(drawn, hips=(0, -0.30, 0.55, -30, -24, 0), chest=(-8, -4, 0), foot_l=(0, 0, 0.35, 14, 40), foot_r=(-0.35, 3.3, 3.45, -58, 0),
                 hand_l=(1.25, -0.8, 0.5, 0.8), hand_r=(1.4, -1.0, -0.4, 0.8))
    return [
        keyed("tell_strike", (0, READY), (9, but(wound, hips=(0, -0.7, -0.45, 44, -2, 0), chest=(32, -4, 0), hand_r=(1.45, -0.1, -0.95, 1.0))),
              (24, but(wound, hips=(0, -0.78, -0.5, 48, -3, 0), chest=(34, -5, 0), hand_r=(1.45, 0.02, -1.05, 1.0)))),
        keyed("tell_grab", (0, READY), (9, {"hips": (0, -0.55, -0.2, 0, 4, 0), "chest": (0, -8, 0), "hand_l": (2.2, 0.35, 0.8, 0.9), "hand_r": (2.2, 0.35, 0.8, 0.9), **APART}),
              (24, {"hips": (0, -0.75, -0.25, 0, 8, 0), "chest": (0, -6, 0), "hand_l": (2.3, 0.5, 0.7, 0.9), "hand_r": (2.3, 0.5, 0.7, 0.9), **APART})),
        keyed("strike", (0, READY), (4, wound), (8, landed), (11, beyond), (18, but(READY, hips=(0, -0.5, 0.3, -36, 8, 0), chest=(-10, 8, 0)))),
        keyed("strike_left", (0, but(beyond, hand_l=(1.3, -0.4, -0.5, 1.0), chest=(-46, 8, 0))), (4, but(landed, hand_l=(1.55, -0.15, -0.35, 1.0), chest=(-50, 6, 0))),
              (8, hooked), (11, round_), (18, but(READY, hips=(0, -0.5, 0.2, 10, 8, 0)))),
        keyed("push", (0, READY), (7, drawn), (12, kicked), (15, kicked), (23, but(drawn, foot_r=(-0.1, 1.2, 1.3, 0, 0))),
              (34, but(READY, foot_l=(0.05, 0, -0.35, 6, 14), foot_r=(0.1, 0, 0.75, 0, 4), hips=(0, -0.42, 0, 20, 6, 0)))),
        stoke(),
    ]


def stoke() -> Move:
    """The lantern on its chain, once around over the head and down with all one has."""
    back = {"hips": (0, -0.6, -0.4, 50, -4, 0), "chest": (30, -10, 0), "head": (0, 0, 0), "foot_l": (0.1, 0, 0.9, 0, 0), "foot_r": (0.2, 0, -0.9, 10, 44),
            "hand_l": (0.75, 0.0, 1.35, 0.6), "hand_r": (1.5, 0.7, -0.8, 0.9), "lantern": (1.4, 4.0, -1.6)}
    high = but(back, hips=(0, -0.05, 0, 10, -8, 0), chest=(6, -14, 0), hand_r=(0.7, 2.05, 0.1, 0.8), hand_l=(1.2, 0.2, 1.2, 0.7), lantern=(-0.6, 8.8, -1.2))
    down = aimed({"hips": (0, -1.15, 0.7, -32, 24, 0), "chest": (-22, 24, 0), "head": (0, 14, 0), "foot_l": (0.12, 0, 1.6, 0, 0), "foot_r": (0.2, 0, -1.0, 44, 20),
                  "hand_l": (1.5, -0.8, -0.3, 0.9), "lantern": (0.2, 0.9, 5.0)}, hand_r=(0.2, -1.0, 2.6, 0.5))
    return keyed("stoke", (0, but(READY, lantern=(1.0, 2.2, 0.6))), (10, back), (16, but(back, hand_r=(1.6, 1.4, -0.6, 0.9), lantern=(2.2, 6.6, -1.8))), (21, high),
                 (26, down), (33, but(down, hips=(0, -1.2, 0.75, -44, 26, 0), lantern=(-0.5, 1.1, 4.7))), (50, but(READY, lantern=(0.6, 2.4, 1.2))))


def holding() -> list[Move]:
    out = {"hips": (0, -0.55, 0.4, 0, 12, 0), "chest": (0, 12, 0), "head": (0, 0, 0), "foot_l": (0.1, 0, 1.1, 0, 0), "foot_r": (0.18, 0, -0.8, 26, 14)}
    lifts = {"hips": (0, -0.85, 0.1, 0, 14, 0), "chest": (0, 14, 0), "hand_l": (0.8, -0.3, 1.6, 0.8), "hand_r": (0.8, -0.3, 1.6, 0.8), **APART}
    stoops = {"hips": (0, -1.75, -0.5, 0, 34, 0), "chest": (0, 34, 0), "head": (0, 30, 0), "hand_l": (0.85, -1.75, 1.35, 0.8), "hand_r": (0.85, -1.75, 1.35, 0.8),
              "foot_l": (0.35, 0, 0.35, 0, 14), "foot_r": (0.35, 0, -0.5, 14, 20)}
    swung = {"hips": (0, -0.7, -0.3, 0, -10, 0), "chest": (0, -22, 0), "head": (0, 0, 0), "hand_l": (0.9, 1.5, -0.7, 1.0), "hand_r": (0.9, 1.5, -0.7, 1.0), **APART}
    gone = {**out, "hips": (0, -0.75, 0.75, 0, 24, 0), "chest": (0, 30, 0), "head": (0, 6, 0), "hand_l": (0.8, 0.0, 1.95, 0.6), "hand_r": (0.8, 0.0, 1.95, 0.6)}
    return [
        keyed("grab", (0, READY), (5, {**out, "hips": (0, -0.5, 0, 0, 2, 0), "hand_l": (1.9, 0.1, 1.0, 0.9), "hand_r": (1.9, 0.1, 1.0, 0.9)}),
              (12, {**out, "hand_l": (0.35, -0.1, 2.1, 0.7), "hand_r": (0.35, -0.1, 2.1, 0.7)}), (20, {**out, "hand_l": (0.3, -0.2, 2.0, 0.7), "hand_r": (0.3, -0.2, 2.0, 0.7)}), (32, READY)),
        # Whoever is held is heaved up over the head.
        keyed("heave", (0, {**out, "hand_l": (0.5, -0.4, 1.95, 0.7), "hand_r": (0.5, -0.4, 1.95, 0.7)}), (6, lifts),
              (14, {"hips": (0, -0.1, 0, 0, -8, 0), "chest": (0, -10, 0), "head": (0, -4, 0), **OVER, **APART}), (22, {"hips": (0, -0.24, 0, 0, -3, 0), "chest": (0, -4, 0), **OVER, **APART})),
        keyed("throw", (0, {**OVER, **APART, "hips": (0, -0.24, 0, 0, -3, 0)}), (6, swung), (10, but(gone, hand_l=(0.9, 1.2, 1.35, 0.8), hand_r=(0.9, 1.2, 1.35, 0.8))), (14, gone), (26, READY)),
        keyed("lift", (0, stoops), (5, stoops), (12, lifts), (18, {**OVER, **APART, "hips": (0, -0.2, 0, 0, -4, 0)})),
        keyed("put", (0, {**OVER, **APART}), (8, lifts), (14, stoops), (24, {})),
        keyed("give", (0, {}), (10, {"hips": (0, -0.1, 0.25, -14, 6, 0), "chest": (-10, 6, 0), "head": (0, -6, 0), "hand_l": (0.75, 0.55, 1.6, 0.5), **APART}),
              (30, {"hips": (0, -0.05, 0.35, -16, 6, 0), "chest": (-12, 4, 0), "head": (0, -8, 0), "hand_l": (0.65, 0.75, 1.75, 0.5), **APART})),
    ]


def dodging() -> list[Move]:
    ball = {"chest": (0, 58, 0), "hand_l": (0.75, -1.6, 1.15, 0.8), "hand_r": (0.75, -1.6, 1.15, 0.8)}

    def side(name: str, sign: int) -> Move:
        near, far = ("foot_l", "foot_r") if sign > 0 else ("foot_r", "foot_l")
        off = {"hips": (0, -0.95, 0, 0, 8, -sign * 10), "chest": (0, 10, -sign * 8), "hand_l": (1.1, -0.8, 1.0, 0.8), "hand_r": (1.1, -0.8, 1.0, 0.8), near: (0.7, 0, 0, 0, 10), far: (0.1, 0.1, 0, 0, 10)}
        air = {"hips": (0, 0.85, 0, 0, 6, -sign * 16), "chest": (0, 6, sign * 12), "head": (0, 0, 0), near: (0.65, 1.35, -0.2, 24, 8), far: (0.55, 1.15, 0.3, 10, 8),
               "hand_l": (1.75, -0.35, 0.5, 0.9), "hand_r": (1.75, -0.35, 0.5, 0.9)}
        down = but(off, **{near: (0.05, 0, -0.3, 0, 10), far: (0.75, 0, 0.3, 0, 10)}, hips=(0, -1.0, 0, 0, 10, sign * 8), chest=(0, 12, sign * 6))
        return keyed(name, (0, off), (6, air), (11, but(air, hips=(0, 0.45, 0, 0, 6, -sign * 4))), (15, down), (22, READY))

    def rolled(tick: int, pitch: float, y: float, tuck: float) -> tuple:
        """Around the hips, which are near the floor, with the legs pulled in."""
        around = math.radians(pitch)
        ahead, up = math.sin(around), math.cos(around)
        feet = [(0.0, max(0.0, 3.74 + y - 0.36 - tuck * up), -tuck * ahead + 0.35 * up, min(170, pitch), 6)] * 2
        return tick, {**ball, "hips": (0, y, 0, 0, pitch, 0), "head": (0, pitch + 60, 0), "foot_l": feet[0], "foot_r": feet[1]}

    flip = [(0, {"hips": (0, -1.1, -0.2, 0, 14, 0), "chest": (0, 16, 0), "hand_l": (1.2, -1.6, -0.8, 0.6), "hand_r": (1.2, -1.6, -0.8, 0.6), **APART})]
    for tick, pitch, y in ((5, -30, 0.6), (9, -120, 1.7), (13, -230, 1.7), (17, -330, 0.4)):
        number, pose = rolled(tick, pitch, y, 1.9)
        pose["foot_l"] = pose["foot_r"] = (*pose["foot_l"][:3], pitch, 6)
        pose["head"], pose["chest"] = (0, pitch + 10, 0), (0, 24, 0)
        flip.append((number, pose))
    end = but(READY, hips=(0, -1.15, 0, -10, -346, 0), chest=(0, 18, 0), head=(0, -356, 0))
    flip += [(21, end), (28, but(READY, hips=(0, -0.42, 0, -28, -354, 0), head=(0, -358, 0)))]
    return [
        side("hop_r", 1), side("hop_l", -1),
        keyed("flip", *flip),
        keyed("roll", (0, {"hips": (0, -0.9, 0.2, 0, 30, 0), "chest": (0, 36, 0), "head": (0, 40, 0), "hand_l": (0.8, -1.4, 1.7, 0.7), "hand_r": (0.8, -1.4, 1.7, 0.7), **APART}),
              rolled(4, 80, -0.85, 2.0), rolled(6, 118, -0.05, 1.8), rolled(8, 150, 0.1, 1.6), rolled(12, 215, -1.75, 1.5), rolled(16, 290, -2.45, 1.5),
              (20, {"hips": (0, -1.45, 0, 0, 380, 0), "chest": (0, 26, 0), "head": (0, 372, 0), "foot_l": (0.05, 0, 0.6, 360, 6), "foot_r": (0.05, 0, -0.5, 384, 6), "hand_l": (1.1, -1.4, 0.8, 0.7), "hand_r": (1.1, -1.4, 0.8, 0.7)}),
              (26, {"hips": (0, -0.3, 0, 0, 368, 0), "head": (0, 360, 0), "foot_l": (0, 0, 0.5, 360, 8), "foot_r": (0, 0, -0.4, 372, 8)})),
    ]


def suffering() -> list[Move]:
    flat = {"hips": (0, -2.78, -0.4, 6, -84, 0), "chest": (4, -5, 0), "head": (14, -78, 0), "foot_l": (0.35, 0.0, 2.95, -70, 24), "foot_r": (0.3, 0.75, 2.3, -10, 10),
            "hand_l": (2.3, 0.1, 0.35, 0.9), "hand_r": (2.0, -1.2, 0.45, 0.9)}
    sits = {"hips": (0, -2.6, -0.3, 0, -14, 4), "chest": (0, 22, 4), "head": (8, 24, 8), "foot_l": (0.3, 0.05, 2.7, -60, 14), "foot_r": (0.3, 0.05, 2.4, -50, 20),
            "hand_l": (1.4, -2.25, 0.4, 0.5), "hand_r": (1.4, -2.25, 0.3, 0.5)}
    kneels = {"hips": (0, -1.9, 0, 0, 18, 0), "chest": (0, 26, 0), "head": (0, 20, 0), "foot_l": (0.1, 0, 0.9, 0, 4), "foot_r": (0.1, 0, -1.5, 54, 4), "hand_l": (0.75, -1.5, 1.4, 0.7), "hand_r": (1.2, -2.1, 0.5, 0.5)}

    def kicks(name: str, lying: bool) -> Move:
        def at(tick: float) -> dict:
            a, b = math.sin(2 * math.pi * tick / 24), math.cos(2 * math.pi * tick / 24)
            if lying:
                # On the back over somebody's head, with all four in the air.
                return {"hips": (0, -2.9, 0.3, 6 * a, -88, 8 * b), "chest": (0, 8, 5 * a), "head": (0, -64 + 8 * a, 0), "foot_l": (0.2, 0.9 + 0.7 * a, 2.5, -70 + 24 * a, 8), "foot_r": (0.2, 0.9 - 0.7 * a, 2.6, -70 - 24 * a, 8),
                        "hand_l": (1.7, 0.5 * b, 1.3 + 0.5 * a, 0.8), "hand_r": (1.7, -0.5 * b, 1.3 - 0.5 * a, 0.8)}
            return {"hips": (0.05 * a, 0.35, 0.2, 5 * a, -12, 4 * b), "chest": (6 * a, -8, 0), "head": (0, -14, 5 * b), "foot_l": (0.1, 0.55 + 0.35 * a, 0.45 * b, 30, 8), "foot_r": (0.1, 0.55 - 0.35 * a, -0.45 * b, 30, 8),
                    "hand_l": (0.75, 0.05 + 0.15 * b, 1.1, 0.9), "hand_r": (0.75, 0.05 - 0.15 * b, 1.1, 0.9)}
        return Move(name, 24, at, 4)

    def flies(tick: float) -> dict:
        a, b = math.sin(2 * math.pi * tick / 20), math.cos(2 * math.pi * tick / 20)
        return {"hips": (0, -2.3, 0, 10 * a, -100, 6 * b), "chest": (0, 14, 0), "head": (0, -80, 0), "foot_l": (0.45, 1.4 + 0.4 * a, 2.6, -80, 10), "foot_r": (0.45, 1.4 - 0.4 * a, 2.6, -80, 10),
                "hand_l": (1.9, 0.9 + 0.4 * b, 0.9, 0.9), "hand_r": (1.9, 0.9 - 0.4 * b, 0.9, 0.9)}

    bent = {"hips": (0, -0.45, -0.7, 14, -10, 0), "chest": (10, -26, 6), "head": (-14, -26, 0), "foot_l": (0.1, 0.25, 0.75, -20, 4), "foot_r": (0.15, 0, -0.9, 14, 20), "hand_l": (1.9, -0.6, 0.9, 0.8), "hand_r": (2.0, -0.5, 0.6, 0.8)}
    return [
        keyed("hurt", (0, but(bent, hips=(0, -0.3, -0.35, 8, -6, 0))), (4, bent), (10, {"hips": (0, -0.65, -0.5, 6, 20, 0), "chest": (0, 26, 0), "head": (0, 26, 0), "hand_l": (0.5, -1.3, 1.1, 0.7), "hand_r": (0.4, -1.4, 1.0, 0.7), **APART}), (20, READY)),
        kicks("held", False), kicks("held_up", True), Move("fly", 20, flies, 4),
        keyed("down", (0, but(flat, hips=(0, -2.2, -0.2, 0, -62, 0), foot_l=(0.3, 0.9, 2.2, -50, 10), foot_r=(0.3, 1.3, 1.9, -30, 10), hand_l=(1.9, 0.9, 0.9, 0.9), hand_r=(1.9, 0.8, 0.9, 0.9))),
              (6, flat), (10, but(flat, hips=(0, -2.62, -0.4, 6, -80, 0))), (14, flat), (40, flat)),
        keyed("sit", (0, but(sits, chest=(0, -8, 0), head=(0, -20, 0), hips=(0, -2.4, -0.3, 0, -20, 0))), (7, sits), (30, but(sits, head=(-10, 26, -8), chest=(0, 22, -4))), (60, sits)),
        keyed("rise", (0, but(sits, chest=(0, 30, 0), hand_r=(1.5, -2.0, -0.4, 0.6))), (7, kneels), (16, READY)),
        keyed("kneel", (0, kneels), (30, but(kneels, chest=(0, 22, 0))), (60, kneels), step=5, loop=True),
    ]


def write(name: str, lines: list[str]) -> None:
    head = "# Made by tools/undergrounds_game/moves.py."
    (GAME / "models" / f"{name}.figure").write_text("\n".join([head, *lines]).rstrip("\n") + "\n", encoding="utf-8")


def build() -> None:
    moves = [*resting(), *gaits.all_gaits(), *guarding(), *striking(), *holding(), *dodging(), *suffering()]
    write("hero", [*HERO.head("hero"), "", *(line for move in moves for line in move.lines())])
    # The same skeleton, without what only the mercenary has on.
    for name in ("bandit", "bandit_far"):
        bones = [line for line in HERO.head(name) if "lantern" not in line]
        write(name, [*bones, "", "moves models/hero.figure"])
    beasts.build(write)
