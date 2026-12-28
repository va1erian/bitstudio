"""Builds the models and movements of `examples/keeper`: a gardener in eleven parts, who
walks, and the garden to walk in. There are no pictures, only colours.
"""

import math
import pathlib
import random

KEEPER = pathlib.Path(__file__).resolve().parent.parent / "examples/keeper"

COAT = "#4a6a8c"
SLEEVE = "#54769a"
SKIN = "#e8b890"
TROUSERS = "#5c4a3c"
BOOT = "#3a2c24"
STRAW = "#d8b860"
IRON = "#585c68"
GLASS = "#ffe8a0"
LEAVES = ("#2f6238", "#37703e", "#3f7d45")
GRASS = ("#4a7c3c", "#528642", "#5a9048")
PATH = ("#a08a68", "#a89270")


class Mesh:
    """The text of a mesh, piece by piece."""

    def __init__(self, first: str = "") -> None:
        self.lines = [first] if first else []
        self.count = 0

    def point(self, x: float, y: float, z: float) -> str:
        name = f"p{self.count}"
        self.count += 1
        self.lines.append(f"point {name} {x:.3f} {y:.3f} {z:.3f}")
        return name

    def face(self, points: list[str], colour: str) -> None:
        self.lines.append(f"face {' '.join(points)} {colour}")

    def round(self, rings: list[tuple], sides: int = 6) -> None:
        """A shape around `y`, from rings of (y, half its width, half its depth, z of its
        middle, colour below), of which the first is on top. Both ends are closed."""
        names = []
        for y, wide, deep, z, _ in rings:
            angles = [2 * math.pi * (side + 0.5) / sides for side in range(sides)]
            names.append([self.point(wide * math.sin(a), y, z + deep * math.cos(a)) for a in angles])
        for ring in range(len(rings) - 1):
            above, below = names[ring], names[ring + 1]
            for side in range(sides):
                following = (side + 1) % sides
                corners = [above[following], below[following], below[side], above[side]]
                self.face(corners, rings[ring][4])
        self.lid(names[0], rings[0], top=True)
        self.lid(names[-1], rings[-1], top=False)

    def lid(self, names: list[str], ring: tuple, top: bool) -> None:
        y, _, _, z, colour = ring
        middle = self.point(0, y, z)
        for side, name in enumerate(names):
            following = names[(side + 1) % len(names)]
            corners = [middle, following, name] if top else [middle, name, following]
            self.face(corners, colour)

    def box(self, low: tuple, high: tuple, colour: str) -> None:
        """A box without its lower side."""
        (a, b, c), (d, e, f) = low, high
        corners = [self.point(x, y, z) for y in (b, e) for x, z in ((a, c), (d, c), (d, f), (a, f))]
        for face in ((7, 6, 5, 4), (4, 5, 1, 0), (5, 6, 2, 1), (6, 7, 3, 2), (7, 4, 0, 3)):
            self.face([corners[n] for n in face], colour)

    def save(self, name: str) -> None:
        path = KEEPER / "models" / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("\n".join(self.lines) + "\n", encoding="utf-8")


def limb(name: str, length: float, wide: float, colour: str, end: str, top: float | None = None) -> None:
    """Something that hangs from its middle, with a hand or a boot at its end. It begins at
    `top`, or a little above its middle."""
    top = wide * 0.7 if top is None else top
    mesh = Mesh("smooth 70")
    part = length * 0.78
    mesh.round(
        [
            (top, wide * 0.7, wide * 0.7, 0, colour),
            (top - wide * 0.7, wide, wide, 0, colour),
            (-part, wide * 0.8, wide * 0.85, 0, end),
            (-length, wide * 0.8, wide * 0.9, 0, end),
        ],
        5,
    )
    mesh.save(name)


def people() -> None:
    body = Mesh("smooth 70")
    body.round(
        [
            (0.56, 0.09, 0.08, 0, COAT),
            (0.50, 0.22, 0.12, 0, COAT),
            (0.20, 0.17, 0.12, 0, COAT),
            (-0.14, 0.24, 0.18, 0, COAT),
        ]
    )
    body.save("body.mesh")
    head = Mesh("smooth 60")
    head.round(
        [
            (0.30, 0.10, 0.10, 0, STRAW),
            (0.21, 0.13, 0.13, 0, STRAW),
            (0.18, 0.27, 0.27, 0, SKIN),
            (0.17, 0.12, 0.13, 0, SKIN),
            (0.05, 0.11, 0.13, 0.01, SKIN),
            (-0.04, 0.06, 0.07, 0.01, SKIN),
        ]
    )
    # The nose says where the front is.
    head.box((-0.02, 0.07, 0.12), (0.02, 0.12, 0.18), SKIN)
    head.save("head.mesh")
    limb("arm.mesh", 0.27, 0.07, SLEEVE, SLEEVE)
    limb("hand.mesh", 0.27, 0.06, SLEEVE, SKIN)
    # Parts that reach into each other show through. So a thigh begins below the coat, however
    # far it swings, although it turns about a joint inside.
    limb("thigh.mesh", 0.42, 0.09, TROUSERS, TROUSERS, top=-0.12)
    limb("shin.mesh", 0.44, 0.08, TROUSERS, BOOT)
    lantern = Mesh()
    lantern.round(
        [(0, 0.02, 0.02, 0, IRON), (-0.08, 0.07, 0.07, 0, GLASS), (-0.22, 0.06, 0.06, 0, IRON)], 4
    )
    lantern.save("lantern.mesh")


PARTS = """\
# The keeper of the garden. The middle of a limb is the joint that it turns about.
part body     models/body.mesh     0 0.92 0
part head     models/head.mesh     0 0.62 0         on=body
part left     models/arm.mesh      -0.25 0.45 0     on=body
part lefthand models/hand.mesh     0 -0.27 0        on=left
part right    models/arm.mesh      0.25 0.45 0      on=body
part hand     models/hand.mesh     0 -0.27 0        on=right
part lantern  models/lantern.mesh  0 -0.27 0        on=hand
part leftleg  models/thigh.mesh    -0.1 -0.06 0     on=body
part leftfoot models/shin.mesh     0 -0.42 0        on=leftleg
part leg      models/thigh.mesh    0.1 -0.06 0      on=body
part foot     models/shin.mesh     0 -0.42 0        on=leg
"""


def pose(ticks: int, **parts: tuple) -> str:
    said = [f"{name}={','.join(f'{n:g}' for n in turn)}" for name, turn in parts.items()]
    return "  ".join([f"pose {ticks}", *said])


def held(arm: float, elbow: float) -> dict:
    """The right arm with the lantern, which hangs down however the arm is."""
    return {
        "right": (0, arm, 0),
        "hand": (0, elbow, 0),
        "lantern": (0, round(-arm - elbow, 1), 0),
    }


def walk() -> list[str]:
    """Eight poses for two steps, a full turn of the legs."""
    lines = ["move walk"]
    for step in range(8):
        turn = 2 * math.pi * step / 8
        swing, lift = math.sin(turn), math.cos(turn)
        # A leg is bent while it comes forward.
        bent = [round(8 + 42 * max(0.0, way), 1) for way in (lift, -lift)]
        up = round(0.03 * abs(math.cos(turn)) - 0.03, 3)
        lines.append(
            pose(
                4,
                body=(round(-4 * swing, 1), 4, 0, 0, up, 0),
                head=(round(4 * swing, 1), -4, 0),
                left=(0, round(24 * swing, 1), -4),
                lefthand=(0, round(-18 + 8 * swing, 1), 0),
                **held(round(-14 - 8 * swing, 1), -50),
                leftleg=(0, round(-26 * swing, 1), 0),
                leftfoot=(0, bent[0], 0),
                leg=(0, round(26 * swing, 1), 0),
                foot=(0, bent[1], 0),
            )
        )
    return lines


def movements() -> None:
    rest = {"left": (0, 0, -4), "lefthand": (0, -12, 0)}
    breath = {"body": (0, 0, 0, 0, -0.01, 0)}
    lines = [
        PARTS,
        "# Whoever stands breathes.",
        "move stand",
        pose(50, **rest, **held(-8, -30)),
        pose(50, **breath, **rest, **held(-10, -30)),
        "",
        *walk(),
        "",
        "# The lantern goes up to a lamp and comes down again.",
        "move raise once",
    ]
    for ticks, arm, back in ((5, -40, 0), (5, -85, -2), (5, -125, -4), (24, -150, -5), (6, -85, -2)):
        parts = {"body": (0, back, 0), "head": (0, back * 3, 0), **rest, **held(arm, -10)}
        lines.append(pose(ticks, **parts))
    path = KEEPER / "models/keeper.figure"
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def garden(dice: random.Random) -> None:
    """Cells of two units, so that the light of a lamp lies round on them."""
    half = 8
    ground = Mesh("smooth 0")
    rows = range(-half, half + 1)
    names = {(x, z): ground.point(2 * x, 0, 2 * z) for z in rows for x in rows}
    for z in rows[:-1]:
        for x in rows[:-1]:
            on_path = x in (-1, 0) or z in (-1, 0)
            colour = dice.choice(PATH if on_path else GRASS)
            corners = [names[at] for at in ((x, z + 1), (x + 1, z + 1), (x + 1, z), (x, z))]
            ground.face(corners, colour)
    ground.save("ground.mesh")
    hedge = Mesh()
    for part in range(8):
        left = -8 + 2 * part
        high = 1.5 + dice.random() * 0.2
        hedge.box((left, 0, -0.5), (left + 2, high, 0.5), dice.choice(LEAVES))
    hedge.save("hedge.mesh")
    post = Mesh()
    post.box((-0.2, 0, -0.2), (0.2, 0.25, 0.2), IRON)
    post.box((-0.06, 0.25, -0.06), (0.06, 1.9, 0.06), IRON)
    post.save("post.mesh")
    for name, colour in (("dark.mesh", "#404858"), ("flame.mesh", "#fff0b0")):
        lamp = Mesh()
        lamp.round([(0.45, 0.03, 0.03, 0, IRON), (0.3, 0.2, 0.2, 0, colour), (0, 0.12, 0.12, 0, IRON)], 6)
        lamp.save(name)
    bush = Mesh("smooth 100")
    bush.round(
        [
            (1.1, 0.25, 0.25, 0, LEAVES[2]),
            (0.8, 0.75, 0.7, 0, LEAVES[1]),
            (0.3, 0.85, 0.8, 0, LEAVES[0]),
            (0, 0.6, 0.6, 0, LEAVES[0]),
        ],
        7,
    )
    bush.save("bush.mesh")


if __name__ == "__main__":
    people()
    movements()
    garden(random.Random(4))
