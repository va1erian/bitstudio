"""Walking and running. A foot that stands goes back as fast as somebody goes ahead, so it does not
slide: the speeds are those of `src/hero.rv` and `src/foes.rv`, in units for each 60th of a second.
"""

import math

from people import Move


def swing(way: float) -> float:
    """From 0 to 1, slow at both ends."""
    return way * way * (3 - 2 * way)


def gait(name: str, speed: float, lasts: int, stands: float, *, way=(0, 1), lift=0.7, bounce=0.12, lean=6.0, sway=5.0,
         arms=26.0, bent=0.5, low=0.18, heel=26.0, hands=None, step: int = 4) -> Move:
    """One round of both feet, in so many ticks. `stands` is the part of it that a foot is on the floor,
    `arms` how far the hands swing in degrees and `bent` how much the elbows are. `way` is where to, as (side, ahead)."""
    long = speed * lasts * stands

    def foot(phase: float, side: int) -> tuple:
        phase %= 1.0
        if phase < stands:
            done = phase / stands
            along, up = (0.5 - done) * long, 0.0
            # On the heel, flat, and off with the toes.
            pitch = -16 * max(0.0, 1 - done * 5) + heel * max(0.0, done * 2.6 - 1.6)
        else:
            done = (phase - stands) / (1 - stands)
            along = (swing(done) - 0.5) * long
            up = lift * math.sin(math.pi * done) ** 1.2 * (1.25 - 0.5 * done)
            pitch = heel * (1 - done) ** 1.5 * 1.3 - 16 * done**3
        if way[1] < 0:
            pitch = -pitch * 0.5
        return (way[0] * along * side - 0.12, up, way[1] * along, pitch * (abs(way[1]) or 0.4), 4)

    def at(tick: float) -> dict:
        phase = tick / lasts
        wave, twice = math.sin(2 * math.pi * phase), math.cos(4 * math.pi * (phase - stands / 2))
        cross = math.cos(2 * math.pi * phase)
        # Lowest in the middle of a stand when one runs, highest when one walks.
        up = bounce * (twice if stands > 0.5 else -twice) - low
        turned = sway * way[1]
        pose = {
            "hips": (-0.10 * wave * (stands > 0.4), up, 0, -cross * turned, lean * 0.45, wave * 2.5),
            "chest": (cross * turned * 2.1, lean * 0.55, -wave * 3.5),
            "head": (0, lean * 0.2, 0),
            "foot_l": foot(phase, -1), "foot_r": foot(phase + 0.5, 1),
        }
        # A hand goes ahead with the other foot.
        for side, sign in (("l", -1), ("r", 1)):
            angle = math.radians(sign * cross * arms)
            down = 2.2 - bent * (0.75 + 0.35 * math.sin(angle))
            pose[f"hand_{side}"] = (1.28 - 0.25 * bent * math.sin(max(0.0, angle)), -down * math.cos(angle), 0.25 + bent * 0.6 + down * math.sin(angle), 0.35)
        pose.update(hands(phase) if hands else {})
        return pose

    return Move(name, lasts, at, step, wind=(way[0] * speed, 0, way[1] * speed))


def fists(phase: float) -> dict:
    """Both arms up: somebody who is ready."""
    bob = 0.07 * math.sin(4 * math.pi * phase)
    return {"hand_l": (0.62, -0.42 + bob, 1.35, 0.5), "hand_r": (0.58, -0.62 + bob, 1.0, 0.5), "head": (0, 2, 0)}


def laden(phase: float) -> dict:
    """Both arms above the head, under something heavy."""
    bob = 0.05 * math.sin(4 * math.pi * phase)
    return {"hand_l": (0.95, 1.72 + bob, 0.25, 1.0), "hand_r": (0.95, 1.72 + bob, 0.25, 1.0), "head": (0, -4, 0)}


def all_gaits() -> list[Move]:
    return [
        gait("walk", 0.15, 36, 0.60, lift=0.45, bounce=0.07, lean=4, sway=5, arms=20, bent=0.25),
        gait("jog", 0.27, 28, 0.40, lift=0.95, bounce=0.16, lean=11, sway=8, arms=38, bent=1.0, low=0.24),
        gait("run", 0.42, 24, 0.30, lift=1.35, bounce=0.20, lean=19, sway=11, arms=52, bent=1.25, low=0.30, heel=40, step=3),
        gait("carry", 0.19, 32, 0.58, lift=0.45, bounce=0.06, lean=-3, sway=3, hands=laden, low=0.34),
        gait("ready", 0.24, 28, 0.55, lift=0.5, bounce=0.06, lean=9, sway=5, hands=fists, low=0.42),
        gait("back", 0.24, 28, 0.55, way=(0, -1), lift=0.4, bounce=0.05, lean=5, sway=4, hands=fists, low=0.42),
        gait("side_r", 0.24, 28, 0.55, way=(1, 0), lift=0.4, bounce=0.06, lean=7, sway=0, hands=fists, low=0.46),
        gait("side_l", 0.24, 28, 0.55, way=(-1, 0), lift=0.4, bounce=0.06, lean=7, sway=0, hands=fists, low=0.46),
    ]
