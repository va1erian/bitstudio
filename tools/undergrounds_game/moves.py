"""How everybody moves. A pose snaps, holds, and goes on, as clay figures do. A part has
(yaw, pitch, roll) and perhaps how far it is moved; an arm that is pitched by -90 points ahead.
The times are those of `src/acts.rv`: a blow lands where its pose does.
"""

import math

from shapes import GAME

PERSON = """\
part body   models/{name}/body.mesh   0 2.35 0
part head   models/{name}/head.mesh   0 1.4 0       on=body
part left   models/{name}/arm.mesh    -1.95 0.75 0  on=body
part right  models/{name}/arm.mesh    1.95 0.75 0   on=body
part leg    models/{name}/leg.mesh    -0.66 1.62 0
part foot   models/{name}/leg.mesh    0.66 1.62 0
"""

# How arms hang, and what else is not at rest in a pose.
HANG = {"left": (0, -8, -14), "right": (0, -8, 14)}


def pose(ticks: int, **parts) -> str:
    said = [f"{name}={'off' if turn == 'off' else ','.join(f'{round(n, 2):g}' for n in turn)}" for name, turn in {**HANG, **parts}.items()]
    return "  ".join([f"pose {ticks}", *said])


def low(by: float, pitch: float = 0, yaw: float = 0, ahead: float = 0) -> tuple:
    """A body that is lowered, leans ahead and is turned."""
    return (yaw, pitch, 0, 0, -by, ahead)


def walk(name: str, ticks: int, swing: float, lean: float, arms=None) -> list[str]:
    lines = [f"move {name}"]
    for step in range(6):
        way = math.sin(2 * math.pi * step / 6)
        up = 0.12 * abs(math.cos(2 * math.pi * step / 6))
        rise = [max(0.0, math.cos(2 * math.pi * step / 6 + side)) * 0.35 for side in (0, math.pi)]
        held = arms or {"left": (0, swing * way, -12), "right": (0, -swing * way, 12)}
        lines.append(pose(ticks, body=(0, lean, 2 * way, 0, up, 0), leg=(0, -swing * way, 0, 0, rise[0], -0.55 * way * swing / 30),
                          foot=(0, swing * way, 0, 0, rise[1], 0.55 * way * swing / 30), **held))
    return lines


WIDE = {"leg": (0, 0, 0, -0.15, 0, 0.5), "foot": (0, 0, 0, 0.15, 0, -0.5)}
OVER = {"left": (0, -165, 8), "right": (0, -165, -8)}


def people() -> list[str]:
    """What all people can do; the hero and the bandits share it."""
    say = lambda name, *poses: [f"move {name}", *poses, ""]
    return [
        *say("stand", pose(34), pose(34, body=(0, 0, 0, 0, -0.08, 0))),
        *walk("walk", 5, 30, 4), "", *walk("run", 4, 44, 12), "",
        *walk("carry", 6, 22, -4, OVER), "",
        *say("hold", pose(34, **OVER), pose(34, body=(0, 0, 0, 0, -0.08, 0), **OVER)),
        # Both arms in front: a guard.
        *say("guard", pose(8, body=low(0.2, 6), left=(38, -112, 0), right=(-38, -112, 0), **WIDE),
             pose(8, body=low(0.24, 6), left=(38, -110, 0), right=(-38, -110, 0), **WIDE)),
        # One arm back: a strike comes. The whole body says so.
        *say("tell_strike once", pose(6, body=low(0.1, 0, 20), right=(0, 40, 30), left=(0, -50, -10), **WIDE),
             pose(60, body=low(0.3, -8, 46), right=(0, 78, 34), left=(0, -70, -10), **WIDE)),
        # Two open arms: a grab.
        *say("tell_grab once", pose(6, body=low(0, -4), left=(0, -70, -60), right=(0, -70, 60), **WIDE),
             pose(60, body=low(0.1, -10), left=(0, -92, -84), right=(0, -92, 84), **WIDE)),
        *say("strike once", pose(4, body=low(0.15, 0, 34), right=(0, 50, 24), left=(0, -40, -10), **WIDE),
             pose(4, body=low(0.2, 6, 8), right=(0, -40, 14), left=(0, -20, -10), **WIDE),
             pose(8, body=low(0.3, 16, -34, 0.5), right=(18, -96, 0), left=(0, 34, -20), **WIDE),
             pose(30, body=low(0.15, 8, -16), right=(0, -50, 10), left=(0, 14, -14), **WIDE)),
        *say("strike_left once", pose(4, body=low(0.15, 0, -34), left=(0, 50, -24), right=(0, -40, 10), **WIDE),
             pose(4, body=low(0.2, 6, -8), left=(0, -40, -14), right=(0, -20, 10), **WIDE),
             pose(8, body=low(0.3, 16, 34, 0.5), left=(-18, -96, 0), right=(0, 34, 20), **WIDE),
             pose(30, body=low(0.15, 8, 16), left=(0, -50, -10), right=(0, 14, 14), **WIDE)),
        *say("push once", pose(6, body=low(0.3, -10), left=(0, 30, -10), right=(0, 30, 10), **WIDE),
             pose(6, body=low(0.4, 4), left=(0, -30, -4), right=(0, -30, 4), **WIDE),
             pose(12, body=low(0.4, 24, 0, 0.8), left=(-8, -98, 0), right=(8, -98, 0), **WIDE),
             pose(30, body=low(0.2, 10), left=(0, -46, -6), right=(0, -46, 6), **WIDE)),
        *say("stoke once", pose(8, body=low(0.3, -6, 40), right=(0, -150, 20), left=(0, -40, -20), **WIDE),
             pose(18, body=low(0.5, -14, 60), right=(0, -190, 20), left=(0, -60, -20), **WIDE),
             pose(12, body=low(0.7, 34, -40, 0.9), right=(0, -70, 0), left=(0, 50, -30), **WIDE),
             pose(30, body=low(0.4, 20, -24), right=(0, -40, 6), left=(0, 20, -20), **WIDE)),
        *say("grab once", pose(6, body=low(0.1, -4), left=(0, -70, -50), right=(0, -70, 50), **WIDE),
             pose(6, body=low(0.2, 10, 0, 0.3), left=(0, -88, -24), right=(0, -88, 24), **WIDE),
             pose(30, body=low(0.3, 18, 0, 0.6), left=(14, -92, 0), right=(-14, -92, 0), **WIDE)),
        *say("keep", pose(10, body=low(0.2, 4), left=(10, -92, 0), right=(-10, -92, 0), **WIDE),
             pose(10, body=low(0.26, 2), left=(10, -96, 0), right=(-10, -96, 0), **WIDE)),
        *say("throw once", pose(10, body=low(0.3, -16, 50), left=(0, -120, 0), right=(0, -120, 0), **WIDE),
             pose(30, body=low(0.4, 26, -40, 0.5), left=(0, -70, 10), right=(0, -70, -10), **WIDE)),
        *say("lift once", pose(8, body=low(0.9, 40), left=(0, -70, 0), right=(0, -70, 0)),
             pose(8, body=low(0.5, 20), left=(0, -100, 0), right=(0, -100, 0)), pose(60, **OVER)),
        *say("give once", pose(6, body=low(0, 4), left=(0, -70, -6)), pose(60, body=low(0, 10, -10, 0.3), left=(0, -120, 0))),
        *say("step once", pose(8, body=low(0.6, 0, 0), leg=(0, 0, 0, -0.5, 0, 0), foot=(0, 0, 0, 0.5, 0, 0), left=(0, -30, -40), right=(0, -30, 40)),
             pose(30, body=low(0.3, 4))),
        *say("hurt once", pose(8, body=low(0.1, -26), left=(0, -50, -50), right=(0, -50, 50), **WIDE), pose(40, body=low(0.1, -10), **WIDE)),
        *say("held", pose(5, body=low(0, -14, 10), left=(0, -30, -70), right=(0, -30, 70), leg=(0, 24, 0), foot=(0, -24, 0)),
             pose(5, body=low(0, -14, -10), left=(0, -60, -50), right=(0, -60, 50), leg=(0, -24, 0), foot=(0, 24, 0))),
        *say("fly", pose(4, body=(0, -80, 0, 0, 0.3, 0), left=(0, -150, -30), right=(0, -150, 30), leg=(0, -80, 0, 0, 0.7, 1.7), foot=(0, -60, 0, 0, 0.7, 1.7)),
             pose(4, body=(30, -96, 0, 0, 0.4, 0), left=(0, -120, -60), right=(0, -120, 60), leg=(0, -60, 0, 0, 0.7, 1.7), foot=(0, -80, 0, 0, 0.7, 1.7))),
        *say("down once", pose(60, body=(0, -88, 0, 0, -1.0, 0), left=(0, -20, -60), right=(0, -20, 60), leg=(0, -84, 0, 0, -0.6, 1.9), foot=(0, -84, 0, 0, -0.6, 1.9))),
        *say("sit", pose(20, body=(0, -6, 6, 0, -1.2, 0), leg=(0, -80, 0, -0.1, -0.5, 1.2), foot=(0, -80, 0, 0.1, -0.5, 1.2)),
             pose(20, body=(0, -6, -6, 0, -1.2, 0), leg=(0, -80, 0, -0.1, -0.5, 1.2), foot=(0, -80, 0, 0.1, -0.5, 1.2))),
        *say("rise once", pose(8, body=low(1.0, 30)), pose(30, body=low(0.5, 16))),
        *say("wave", pose(10, right=(0, -160, 20)), pose(10, right=(0, -160, 44))),
    ]


def write(name: str, lines: list[str]) -> None:
    head = "# Made by tools/undergrounds_game/moves.py."
    (GAME / "models" / f"{name}.figure").write_text("\n".join([head, *lines]).rstrip("\n") + "\n", encoding="utf-8")


def slime() -> list[str]:
    """It has no limbs, so it jumps; how it is squashed is the game's."""
    return ["part drop models/slime/drop.mesh 0 0 0", "", "move stand", "pose 20", "pose 20 drop=0,0,3", "pose 20", "pose 20 drop=0,0,-3", "",
            "move hop once", "pose 6 drop=0,10,0", "pose 10 drop=0,-8,0,0,0.6,0", "pose 8 drop=0,6,0", "",
            "move held", "pose 4 drop=0,-14,14", "pose 4 drop=0,-14,-14", "",
            "move fly", "pose 4 drop=0,-70,0,0,2,0", "pose 4 drop=90,-70,0,0,2,0", "",
            "move down once", "pose 60 drop=0,0,24"]


def warden() -> list[str]:
    parts = ["part body models/warden/body.mesh 0 6 0", "part top models/warden/top.mesh 0 3.4 0 on=body", "part pipe models/warden/pipe.mesh 2.2 3.4 -1.6 on=body",
             "part left models/warden/arm.mesh -4.2 2 0 on=body", "part right models/warden/arm.mesh 4.2 2 0 on=body",
             "part leg models/warden/leg.mesh -1.7 2.6 0", "part foot models/warden/leg.mesh 1.7 2.6 0", ""]
    lines = [*parts, "move stand", "pose 30", "pose 30 body=0,0,0,0,-0.12,0", "", "move walk"]
    # One leg after the other, and a rest after each, so that one hears four of them for eight.
    for leg, side in (("leg", 1), ("foot", -1)):
        lines += [f"pose 8 body=0,2,{3 * side} {leg}=0,0,0,0,0.9,0.5 left=0,{16 * side},0 right=0,{-16 * side},0",
                  f"pose 8 body=0,3,{2 * side} {leg}=0,0,0,0,0.4,0.9 left=0,{16 * side},0 right=0,{-16 * side},0", f"pose 8 {leg}=0,0,0,0,0,0.3"]
    return [*lines, "", "move take once", "pose 8 left=0,-60,-20 right=0,-60,20", "pose 60 body=0,14,0 left=0,-95,6 right=0,-95,-6"]


def build() -> None:
    hero = PERSON.format(name="hero") + "part lantern models/hero/lantern.mesh 0 -1.9 0.1 on=left\n"
    # Parts that a pose leaves out are as they were put, so a lantern hangs with its arm.
    write("hero", [hero, *people()])
    write("bandit", [PERSON.format(name="bandit"), "moves models/hero.figure"])
    write("slime", slime())
    write("warden", warden())
