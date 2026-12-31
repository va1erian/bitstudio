"""Everybody below: closed parts of few faces, put together and moved as `docs/language.md` has it
under "Figures". They are built in the measure of Emberfall's people (`tools/emberfall_art/rig.py`):
places are (side, up, front), and somebody is 27 high. Nothing reaches into anything else.
"""

import math

from shapes import WHITE, Mesh

# Units of the game in one of Emberfall's measure.
SIZE = 0.27

SKIN, HAIR, COAT, SCARF = (0.94, 0.72, 0.56), (0.44, 0.24, 0.15), (0.92, 0.66, 0.24), (0.16, 0.62, 0.62)
LEATHER, PACK, IRON, GLASS = (0.36, 0.22, 0.17), (0.60, 0.42, 0.28), (0.42, 0.42, 0.52), (1.0, 0.92, 0.62)
RED, BLUE, BEARD, BROWN = (0.80, 0.14, 0.16), (0.26, 0.32, 0.62), (0.21, 0.14, 0.14), (0.48, 0.29, 0.20)
JELLY, STEEL, TILE, STOVE = (0.23, 0.66, 0.29), (0.62, 0.66, 0.78), (0.34, 0.52, 0.56), (0.31, 0.31, 0.40)


def rounded(rings: list, sides: int, smooth: int = 70, turn: float = 0.5) -> Mesh:
    """A lathe of (y, half its width, half its depth, z of its middle, colour, light)."""
    mesh = Mesh(smooth)
    mesh.lathe([(y, wide, deep, (0, z), colour, light) for y, wide, deep, z, colour, light in rings], sides, turn)
    return mesh


def head(face: str, top, beard=None, cloth=False) -> Mesh:
    """A large round head, whose middle is the neck. Its face is a picture on the four sides in front,
    so nothing lies on top of anything."""
    sides = 10
    mesh = Mesh(80)
    # Height, half its width and depth: the skin, and the hair or cloth over it.
    skin = ((13.6, 5.2), (9.8, 7.4), (5.4, 7.7), (2.2, 6.0), (0.3, 3.0))
    over = 0.7 if cloth else 0.5

    def place(ring, side, wider):
        y, wide = ring
        angle = 2 * math.pi * side / sides
        return ((wide + wider) * math.sin(angle), y, (wide * 0.95 + wider) * math.cos(angle))

    def is_face(side):
        return side in (0, 1, sides - 2, sides - 1)

    def grown(ring, side):
        """How far the hair stands out at a corner; at the edge of the face it does not."""
        return 0.0 if side % sides in (0, 1, 2, sides - 1, sides - 2) and 0 < ring < 4 else over

    for n, (upper, lower) in enumerate(zip(skin, skin[1:])):
        for side in range(sides):
            corners = [place(upper, side, grown(n, side)), place(lower, side, grown(n + 1, side)),
                       place(lower, side + 1, grown(n + 1, side + 1)), place(upper, side + 1, grown(n, side + 1))]
            if n in (1, 2) and is_face(side):
                # From the left of the picture, which is at the right of who looks out of it.
                left, up = {1: 0, 0: 6, sides - 1: 12, sides - 2: 18}[side], (n - 1) * 8
                mesh.face(corners, WHITE, 1.0, face, [(left + 5, up), (left + 5, up + 7), (left, up + 7), (left, up)])
            else:
                hair = n == 0 or (n < 3 and not is_face(side))
                colour = top if hair else beard if beard and is_face(side) else SKIN
                mesh.face(corners, colour, 0.8 if n > 1 and not is_face(side) else 1.0)
    crown, chin = (0, 15.4, 0), (0, 0.3, 0)
    for side in range(sides):
        mesh.face([crown, place(skin[0], side, over), place(skin[0], side + 1, over)], top)
        mesh.face([chin, place(skin[-1], side + 1, over), place(skin[-1], side, over)], SKIN, 0.5)
    return mesh


def person(name: str, coat, hem, belt, collar, sleeve, hand, boot, crown: Mesh, back: Mesh | None) -> None:
    """The parts of somebody; the middle of each is where it turns."""
    body = rounded([(5.0, 2.8, 2.6, 0, collar, 0.9), (3.6, 5.4, 4.7, 0, collar, 1.0), (2.2, 5.5, 4.8, 0, coat, 1.0),
                    (-0.6, 4.5, 3.9, 0, belt, 0.9), (-1.9, 4.9, 4.2, 0, hem, 1.0), (-4.0, 6.2, 5.2, 0, hem, 0.7)], 8)
    if back:
        body.add(back)
    arm = rounded([(1.5, 0.9, 0.9, 0, sleeve, 1), (0.4, 1.8, 1.8, 0, sleeve, 1), (-3.4, 1.7, 1.7, 0.1, hand, 0.9),
                   (-5.4, 2.1, 2.1, 0.2, hand, 1), (-7.2, 1.0, 1.0, 0.2, hand, 0.8)], 6)
    leg = rounded([(-2.2, 1.7, 1.7, 0, boot, 0.6), (-4.4, 2.1, 2.9, 0.7, boot, 0.9), (-6.0, 2.2, 3.3, 0.9, boot, 0.6)], 6)
    for part, mesh in (("body", body), ("head", crown), ("arm", arm), ("leg", leg)):
        mesh.scaled(SIZE).save(f"{name}/{part}")


def hero() -> None:
    crown = head("face_hero", HAIR)
    # A knot of hair, on top of the rest.
    knot = rounded([(20.2, 0.9, 0.9, 0, HAIR, 1), (18.8, 2.2, 2.2, 0, HAIR, 1), (17.0, 2.1, 2.1, 0, HAIR, 0.8), (15.7, 1.0, 1.0, 0, HAIR, 0.6)], 6)
    crown.add(knot)
    pack = Mesh()
    pack.box((-3.6, -2.6, -9.2), (3.6, 3.2, -5.2), PACK, 0.6, under=True)
    pack.box((-4.2, 3.4, -8.6), (4.2, 5.0, -5.8), (0.86, 0.74, 0.44), 0.8, under=True)
    person("hero", COAT, COAT, LEATHER, SCARF, COAT, LEATHER, LEATHER, crown, pack)
    lantern = Mesh()
    lantern.lathe([(0, 0.5, 0.5, (0, 0), IRON, 1), (-0.9, 1.9, 1.9, (0, 0), GLASS, 1), (-4.4, 1.9, 1.9, (0, 0), IRON, 1), (-5.4, 1.5, 1.5, (0, 0), IRON, 0.7)], 6)
    lantern.scaled(SIZE).save("hero/lantern")


def bandit() -> None:
    crown = head("face_bandit", RED, BEARD, cloth=True)
    # The ends of the cloth, behind the head.
    tail = Mesh()
    tail.box((-1.6, 5.0, -11.0), (1.6, 8.0, -8.6), RED, 0.8, under=True)
    tail.box((-0.2, 1.0, -11.2), (2.0, 4.8, -9.4), RED, 0.6, under=True)
    crown.add(tail)
    person("bandit", BROWN, BROWN, RED, (0.88, 0.84, 0.78), BROWN, SKIN, LEATHER, crown, None)


def slime() -> None:
    """A drop of jelly with a grin, in one piece. Its size is the game's."""
    mesh, sides = Mesh(90), 10
    rings = [(9.0, 0.3, 0.3, 0.6), (7.4, 1.2, 1.1, 0.2), (5.6, 2.6, 2.3, 0), (3.6, 3.7, 3.2, 0), (1.4, 4.6, 4.0, 0), (0.0, 4.1, 3.6, 0)]

    def place(ring, side):
        y, wide, deep, x = ring
        angle = 2 * math.pi * side / sides
        return (x + wide * math.sin(angle), y, deep * math.cos(angle))

    for n, (upper, lower) in enumerate(zip(rings, rings[1:])):
        for side in range(sides):
            corners = [place(upper, side), place(lower, side), place(lower, side + 1), place(upper, side + 1)]
            if n in (2, 3) and side in (0, 1, sides - 2, sides - 1):
                left, up = {1: 0, 0: 8, sides - 1: 16, sides - 2: 24}[side], (n - 2) * 10
                mesh.face(corners, WHITE, 1.0, "face_slime", [(left + 7, up), (left + 7, up + 9), (left, up + 9), (left, up)])
            else:
                mesh.face(corners, JELLY, (1.25, 1.15, 1.0, 1.0, 0.7)[n])
    tip = (0.6, 9.4, 0)
    for side in range(sides):
        mesh.face([tip, place(rings[0], side), place(rings[0], side + 1)], JELLY, 1.3)
        mesh.face([(0, 0, 0), place(rings[-1], side + 1), place(rings[-1], side)], JELLY, 0.4)
    mesh.save("slime/drop")


def warden() -> None:
    """A stove as large as a door, that walks."""
    body = Mesh()
    # Faces about as large as those of the arms, or they would be sorted before what is behind them.
    for upper in range(3):
        high, foot = 3.4 - upper * 2.2, 1.2 - upper * 2.2
        light = [(1.0 - upper * 0.12), (1.0 - upper * 0.12 - 0.12)]
        dims = (light[0], light[0], light[1], light[1])
        for part in range(3):
            a, b = 3.0 - part * 2.0, 1.0 - part * 2.0
            left, right, up, down = part * 11, min(31, part * 11 + 10), upper * 11, min(31, upper * 11 + 10)
            body.face([(a, high, 2.2), (b, high, 2.2), (b, foot, 2.2), (a, foot, 2.2)], WHITE, dims, "face_stove",
                      [(left, up), (right, up), (right, down), (left, down)])
            body.face([(b, high, -2.2), (a, high, -2.2), (a, foot, -2.2), (b, foot, -2.2)], TILE, dims)
        for part in range(2):
            a, b = 2.2 - part * 2.2, -part * 2.2
            body.face([(-3.0, high, a), (-3.0, high, b), (-3.0, foot, b), (-3.0, foot, a)], TILE, dims)
            body.face([(3.0, high, b), (3.0, high, a), (3.0, foot, a), (3.0, foot, b)], TILE, dims)
    for part in range(3):
        a, b = part * 2.0 - 3.0, part * 2.0 - 1.0
        for near, far in ((2.2, 0), (0, -2.2)):
            body.face([(a, 3.4, near), (b, 3.4, near), (b, 3.4, far), (a, 3.4, far)], TILE, 1.0)
            body.face([(a, -3.2, far), (b, -3.2, far), (b, -3.2, near), (a, -3.2, near)], TILE, 0.4)
    top = Mesh(60)
    top.lathe([(2.9, 0.4, 0.4, (0, 0), STEEL, 1), (2.3, 1.7, 1.6, (0, 0), STEEL, 1), (1.4, 2.2, 2.0, (0, 0), lambda side: GLASS if side == 0 else STEEL, 1),
               (0.8, 2.3, 2.1, (0, 0), STEEL, 0.8), (0.05, 2.6, 2.1, (0, 0), STEEL, 0.6)], 8, turn=-0.5)
    pipe = Mesh()
    pipe.lathe([(4.2, 0.75, 0.75, (0, 0), IRON, 1), (3.6, 0.75, 0.75, (0, 0), IRON, 1), (3.5, 0.5, 0.5, (0, 0), IRON, 1), (0, 0.5, 0.5, (0, 0), IRON, 0.7)], 6)
    arm = Mesh(60)
    arm.lathe([(0.9, 0.5, 0.5, (0, 0), STEEL, 1), (0.2, 1.0, 1.0, (0, 0), STEEL, 1), (-1.9, 0.6, 0.6, (0, 0), IRON, 1), (-2.2, 1.1, 1.2, (0, 0), STEEL, 1),
               (-4.0, 0.9, 1.0, (0, 0), STEEL, 0.7)], 6)
    leg = Mesh()
    leg.box((-1.0, -2.6, -1.3), (1.0, -0.3, 1.7), STOVE, 0.6, under=True)
    for part, mesh in (("body", body), ("top", top), ("pipe", pipe), ("arm", arm), ("leg", leg)):
        mesh.save(f"warden/{part}")


def build() -> None:
    hero()
    bandit()
    slime()
    warden()
