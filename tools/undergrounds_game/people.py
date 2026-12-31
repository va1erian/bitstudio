"""Bodies of people: how somebody stands when hips, chest, feet and hands are somewhere, and how that
becomes poses. The movements themselves are in `gaits.py` and `moves.py`.

What a pose says, all of it about somebody who looks ahead along `z`:

    hips    (x, y, z, yaw, pitch, roll)     moved from where they are at rest
    chest   (yaw, pitch, roll)              on the hips
    head    (yaw, pitch, roll)              where it looks in the room, whatever the chest does
    foot_l  (x, y, z, pitch, yaw)           the ankle, moved from where it stands
    hand_l  (x, y, z, out)                  from the middle of both shoulders, and how far the elbow is out
    lantern (x, y, z)                       if it is not on the belt but there, in the room

`x` of a foot or hand counts outwards, so that both sides say the same with the same numbers.
"""

import numpy as np

from bones import AHEAD, UP, Hanging, Joint, Skeleton, curve, hanging, reach, turn, unit

THIGH, SHIN, ANKLE = 1.70, 1.56, 0.36
ARM, FORE = 1.22, 1.12
SHOULDER = (1.0, 1.34)


def skeleton(extra: list[Joint]) -> Skeleton:
    joints = [Joint("hips", (0, 3.74, 0), None, "hips"), Joint("chest", (0, 0.44, -0.02), "hips", "chest"),
              Joint("head", (0, 1.74, 0.04), "chest", "head")]
    for side, sign in (("l", -1), ("r", 1)):
        joints += [Joint(f"arm_{side}", (sign * SHOULDER[0], SHOULDER[1], 0), "chest", f"arm_{side}"),
                   Joint(f"fore_{side}", (0, -ARM, 0), f"arm_{side}", f"fore_{side}"),
                   Joint(f"thigh_{side}", (sign * 0.46, -0.10, 0), "hips", "thigh"),
                   Joint(f"shin_{side}", (0, -THIGH, 0), f"thigh_{side}", "shin"),
                   Joint(f"foot_{side}", (0, -SHIN, 0), f"shin_{side}", "foot")]
    return Skeleton(joints + extra)


HERO = skeleton([Joint("tail", (0, 0.05, -0.52), "hips", "tail"), Joint("scarf", (0.25, 1.52, -0.5), "chest", "scarf"),
                 Joint("lantern", (-0.98, -0.1, 0.1), "hips", "lantern")])

REST = {"hips": (0, 0, 0, 0, 0, 0), "chest": (0, 0, 0), "head": (0, 0, 0), "foot_l": (0, 0, 0, 0, 8), "foot_r": (0, 0, 0, 0, 8),
        "hand_l": (1.32, -2.1, 0.35, 0.35), "hand_r": (1.32, -2.1, 0.35, 0.35)}


def stand(pose: dict) -> dict:
    """The turn and place of each part of the body, in the figure."""
    said = {**REST, **pose}
    world = {}
    x, y, z, *turned = said["hips"]
    hips = turn(*turned)
    at = HERO.at("hips") + np.array([x, y, z])
    world["hips"] = (hips, at)
    chest = hips @ turn(*said["chest"])
    chest_at = at + hips @ HERO.at("chest")
    world["chest"] = (chest, chest_at)
    world["head"] = (turn(*said["head"]), chest_at + chest @ HERO.at("head"))
    for side, sign in (("l", -1), ("r", 1)):
        leg(world, said[f"foot_{side}"], side, sign)
        arm(world, said[f"hand_{side}"], side, sign)
    return world


def leg(world: dict, foot: tuple, side: str, sign: int) -> None:
    hips, at = world["hips"]
    x, y, z, pitch, yaw = foot
    root = at + hips @ HERO.at(f"thigh_{side}")
    made = turn(sign * yaw, pitch)
    # On its toes the ankle is higher, and on its heel hardly.
    lifted = ANKLE + (0.62 * np.sin(np.radians(pitch)) if pitch > 0 else -0.12 * np.sin(np.radians(pitch)))
    ankle = np.array([sign * (0.52 + x), y + lifted, z])
    front = unit(hips @ AHEAD * 0.6 + made @ AHEAD * np.array([1, 0, 1]) + np.array([sign * 0.12, 0, 0]))
    thigh, shin = reach(root, ankle, THIGH, SHIN, front, front)
    world[f"thigh_{side}"] = (thigh, root)
    knee = root + thigh @ np.array([0, -THIGH, 0])
    world[f"shin_{side}"] = (shin, knee)
    world[f"foot_{side}"] = (made, knee + shin @ np.array([0, -SHIN, 0]))


def arm(world: dict, hand: tuple, side: str, sign: int) -> None:
    chest, at = world["chest"]
    x, y, z, out = hand
    root = at + chest @ np.array([sign * SHOULDER[0], SHOULDER[1], 0])
    to = at + chest @ np.array([sign * x, SHOULDER[1] + y, z])
    elbow = chest @ unit(np.array([sign * out, -0.35, -1.0 + abs(out) * 0.6]))
    way = to - root
    upper, lower = reach(root, to, ARM, FORE, elbow, unit(-elbow + unit(way) * 0.01))
    world[f"arm_{side}"] = (upper, root)
    world[f"fore_{side}"] = (lower, root + upper @ np.array([0, -ARM, 0]))


# ---- Movements ----

class Move:
    """A movement whose pose is known at each moment. `wind` is how fast somebody goes, which their
    clothes feel."""

    def __init__(self, name: str, lasts: int, at, step: int = 4, once: bool = False, wind=(0, 0, 0)) -> None:
        self.name, self.lasts, self.at, self.step, self.once, self.wind = name, lasts, at, step, once, np.array(wind, dtype=float)

    def lines(self) -> list[str]:
        """Its poses, with what hangs on them."""
        soft = {"tail": Hanging(1.6, 0.10, 0.86, unit(np.array([0, -1.0, -0.22]))),
                "scarf": Hanging(1.7, 0.05, 0.90, unit(np.array([0, -1.0, -0.35]))),
                "lantern": Hanging(1.1, 0.02, 0.95, unit(np.array([-0.1, -1.0, 0])))}
        lines = [f"move {self.name}" + (" once" if self.once else "")]
        # Round and round, until what hangs has found into it.
        rounds = 1 if self.once else 4
        for _ in range(30 if self.once else 0):
            self.hang(0, soft)
        for around in range(rounds):
            for tick in range(self.lasts):
                world = self.hang(tick, soft)
                if around == rounds - 1 and tick % self.step == 0:
                    lines.append(HERO.pose(min(self.step, self.lasts - tick), world))
        return [*merged(lines), ""]

    def hang(self, tick: int, soft: dict) -> dict:
        said = self.at(tick)
        world = stand(said)
        for name, one in soft.items():
            body, at = world[HERO.joints[name].on]
            root = at + body @ HERO.at(name)
            way = one.step(root, body, -self.wind * 0.10)
            front = body @ (AHEAD if name != "scarf" else unit(AHEAD + UP * 0.2))
            world[name] = (hanging(way, front), root)
        if "lantern" in said:
            place = np.array(said["lantern"], dtype=float)
            world["lantern"] = (hanging(unit(place - np.array([0, 5.2, 0.4])), AHEAD), place)
        return world


def merged(lines: list[str]) -> list[str]:
    """Without poses that only say again what the one before them did: that one lasts longer."""
    made: list[str] = []
    for line in lines:
        kind, ticks, *said = line.split(" ", 2)
        before = made[-1].split(" ", 2) if made else []
        if kind == "pose" and before[:1] == ["pose"] and before[2:] == said and int(before[1]) + int(ticks) < 250:
            made[-1] = " ".join(["pose", str(int(before[1]) + int(ticks)), *said])
        else:
            made.append(line)
    return made


def keyed(name: str, *keys, step: int = 2, loop: bool = False, wind=(0, 0, 0)) -> Move:
    """A movement through poses at some ticks: (tick, {..}). What a pose leaves out is at rest."""
    full = [(tick, {**REST, **pose}) for tick, pose in keys]
    lasts = full[-1][0]
    times = [tick for tick, _ in full]
    has_lantern = all("lantern" in pose for _, pose in full)

    def at(tick: float) -> dict:
        names = [*REST, *(["lantern"] if has_lantern else [])]
        return {part: tuple(curve(times, [pose[part][n] for _, pose in full], tick) for n in range(len(full[0][1][part]))) for part in names}

    # A movement that ends has to show its last key too.
    return Move(name, lasts if loop else lasts + 1, at, step, not loop, wind)
