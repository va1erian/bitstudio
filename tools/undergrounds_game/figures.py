"""Everybody on two legs: closed parts, one for each bone of `people.py`, which turn about their joints. They are
in units of the game, look ahead along `z`, and their right is where `x` is.
"""

import math

from heads import cap, head, lock
from shapes import Mesh, far_away

SKIN, HAIR, SCARF = (0.93, 0.70, 0.54), (0.36, 0.19, 0.12), (0.12, 0.60, 0.62)
COAT, TRIM, SHIRT = (0.88, 0.58, 0.18), (0.62, 0.34, 0.12), (0.86, 0.80, 0.68)
LEATHER, STRAP, TROUSERS = (0.36, 0.21, 0.15), (0.26, 0.15, 0.12), (0.32, 0.30, 0.36)
IRON, GLASS, GOLD = (0.44, 0.44, 0.54), (1.0, 0.90, 0.55), (0.95, 0.72, 0.26)
TAN, RED, RAG, BEARD, HIDE = (0.80, 0.56, 0.42), (0.68, 0.12, 0.14), (0.52, 0.38, 0.30), (0.17, 0.11, 0.11), (0.40, 0.27, 0.20)


def ball(mesh: Mesh, x: float, y: float, z: float, size: float, colour: tuple, sides: int = 4) -> None:
    mesh.loft([(y + size, size * 0.3, size * 0.3, x, z, colour, 1.1), (y, size, size, x, z, colour, 0.9), (y - size, size * 0.3, size * 0.3, x, z, colour, 0.6)], sides)


def fist(mesh: Mesh, colour: tuple, wrist: float) -> None:
    """A hand that is closed, with a thumb, below a wrist."""
    y = wrist
    mesh.loft([(y, 0.13, 0.15, 0, 0.0, colour, 0.8), (y - 0.14, 0.17, 0.22, 0, 0.03, colour, 1.0, 3), (y - 0.36, 0.16, 0.21, 0, 0.05, colour, 0.95, 3), (y - 0.46, 0.11, 0.13, 0, 0.04, colour, 0.65, 3)], 5, 0.5, (False, True))
    mesh.loft([(y - 0.10, 0.05, 0.06, -0.10, 0.21, colour, 1.0), (y - 0.24, 0.07, 0.07, -0.08, 0.27, colour, 1.05), (y - 0.36, 0.04, 0.05, 0.0, 0.27, colour, 0.8)], 3, ends=(False, False))


def boot(colour: tuple, sole: tuple, wide: float = 1.0) -> Mesh:
    """From the ankle down: a heel, and a toe that is higher than the sole."""
    mesh = Mesh(60)
    mesh.loft([(0.16, 0.20 * wide, 0.22, 0, -0.02, colour, 0.9), (-0.04, 0.24 * wide, 0.34, 0, 0.08, colour, 1.0),
               (-0.24, 0.29 * wide, 0.60, 0, 0.28, sole, 0.9, 2.6), (-0.36, 0.27 * wide, 0.59, 0, 0.28, sole, 0.6, 2.6)], 6, 0.5, (False, True))
    return mesh


def surface(mesh: Mesh, x: float, y: float, side: int) -> float:
    """How far to the front a mesh goes at a place, or to the back if `side` is -1."""
    found = []
    for one in mesh.faces:
        a = one.corners[0]
        for b, c in zip(one.corners[1:], one.corners[2:]):
            area = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])
            if abs(area) < 1e-9:
                continue
            of_b = ((x - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (y - a[1])) / area
            of_c = ((b[0] - a[0]) * (y - a[1]) - (x - a[0]) * (b[1] - a[1])) / area
            if min(of_b, of_c, 1 - of_b - of_c) >= -1e-6:
                found.append(a[2] + of_b * (b[2] - a[2]) + of_c * (c[2] - a[2]))
    return max(found) if side > 0 else min(found)


def strap(mesh: Mesh, above: tuple, below: tuple, side: int, light: tuple, pieces: int = 3) -> None:
    """A band that lies on a mesh, a little above it all the way, from one pair of places (x, y) to another. What only
    reaches through what it lies on is hidden on a machine that knows the depth of each pixel."""
    made = Mesh()

    def place(n: int, edge: int) -> tuple:
        x, y = (a + (b - a) * n / pieces for a, b in zip(above[edge], below[edge]))
        return x, y, surface(mesh, x, y, side) + 0.06 * side
    for n in range(pieces):
        lights = [light[0] + (light[1] - light[0]) * m / pieces for m in (n, n + 1)]
        corners = [place(n, 0), place(n, 1), place(n + 1, 1), place(n + 1, 0)]
        # Clockwise from where it is seen, whichever way the band goes.
        (ax, ay, _), (bx, by, _), (cx, cy, _) = corners[:3]
        is_turned = ((bx - ax) * (cy - ay) - (cx - ax) * (by - ay)) * side < 0
        shown = [lights[0], lights[0], lights[1], lights[1]]
        made.face(corners[::-1] if is_turned else corners, STRAP, shown[::-1] if is_turned else shown)
    # Of faces as deep as each other, a machine without depths for pixels shows the first.
    mesh.faces[:0] = made.faces


def coat_tail(rows: list, tips: list, colour: tuple, light: tuple) -> Mesh:
    """Cloth that hangs over a skirt: rows of (y, half its width, z), the first on top, and the two tips that it ends
    in. It goes outwards as what is under it does, and around it. It has no thickness: of sides so thin only a pixel
    here and there is seen, which look like holes."""
    mesh, around, deep = Mesh(40), 0.08, rows[0][0] - rows[-1][0]

    def both(*corners: tuple) -> None:
        """A piece of it from behind, where its right is on the right, and the same from the front."""
        lights = [light[0] + (light[1] - light[0]) * min(1.0, (rows[0][0] - y) / deep) for _, y, _ in corners]
        mesh.face(corners, colour, lights)
        mesh.face(corners[::-1], colour, [by * 0.7 for by in lights[::-1]])
    for (y, wide, z), (foot, on, out) in zip(rows, rows[1:]):
        above = [(-wide, y, z), (0.0, y, z - around), (wide, y, z)]
        below = [(-on, foot, out), (0.0, foot, out - around), (on, foot, out)]
        for n in (0, 1):
            both(above[n], above[n + 1], below[n + 1], below[n])
    for (x, y), left, right in zip(tips, below, below[1:]):
        both(left, right, (x, y, rows[-1][2] - around / 2))
    return mesh


# ---- The mercenary ----

def hero_trunk() -> tuple[Mesh, Mesh]:
    def front(open_, else_):
        return lambda ahead, side: open_ if ahead > 0.9 else else_

    chest = Mesh(65)
    chest.loft([(1.62, 0.36, 0.33, 0, -0.03, COAT, 0.9), (1.50, 0.74, 0.42, 0, -0.03, front(SHIRT, COAT), 1.1), (1.22, 0.92, 0.56, 0, 0.0, front(SHIRT, COAT), 1.05, 2.3),
                (0.70, 0.84, 0.61, 0, 0.04, front(TRIM, COAT), 1.0, 2.3), (-0.12, 0.62, 0.46, 0, 0.02, COAT, 0.65)], 8, ends=(False, False))
    # From the left shoulder to the right hip, and the same behind.
    for side in (1, -1):
        strap(chest, ((-0.62, 1.40), (-0.42, 1.48)), ((0.34, 0.14), (0.54, 0.30)), side, (1.2, 0.9))
    # The scarf lies around the neck, in two thick turns.
    chest.loft([(1.98, 0.36, 0.36, 0, 0.02, SCARF, 0.8), (1.90, 0.50, 0.52, 0, 0.05, SCARF, 1.15), (1.70, 0.58, 0.60, 0.03, 0.08, SCARF, 0.85),
                (1.50, 0.50, 0.50, 0.02, 0.05, SCARF, 0.55)], 7, ends=(True, False))
    ball(chest, -0.06, 0.92, 0.66, 0.09, GOLD, 4)
    hips = Mesh(65)
    hips.loft([(0.36, 0.66, 0.50, 0, 0.0, LEATHER, 1.1, 2.3), (0.10, 0.70, 0.54, 0, 0.0, COAT, 0.95, 2.3), (-0.30, 0.86, 0.72, 0, 0.0, COAT, 1.05, 2.3),
               (-0.80, 1.00, 0.88, 0, 0.0, TRIM, 0.95, 2.3), (-0.98, 1.01, 0.89, 0, 0.0, STRAP, 0.8, 2.3), (-0.80, 0.70, 0.60, 0, 0.0, STRAP, 0.3)], 8, ends=(False, True))
    hips.box((-0.16, 0.12, 0.50), (0.16, 0.34, 0.60), GOLD, 0.8, under=True)
    hips.box((0.64, -0.36, -0.12), (0.98, 0.14, 0.34), LEATHER, 0.7, 1.1, under=True)
    return chest, hips


def hero_limbs() -> dict:
    arm = Mesh(70)
    arm.loft([(0.34, 0.16, 0.18, -0.06, 0, COAT, 1.15), (0.20, 0.38, 0.38, 0.0, 0, COAT, 1.1), (-0.10, 0.40, 0.40, 0.03, 0, COAT, 1.0),
              (-0.46, 0.32, 0.34, 0.02, 0.01, SHIRT, 1.0), (-1.30, 0.20, 0.21, 0, 0, SHIRT, 0.9)], 6, ends=(True, False))
    # It gets wider slowly where it comes out of the arm: what looks up there would be a bright line around it.
    fore = Mesh(70)
    fore.loft([(0.16, 0.13, 0.14, 0, 0, SHIRT, 0.9), (0.0, 0.19, 0.20, 0, 0, SHIRT, 0.9), (-0.42, 0.31, 0.32, 0, 0.01, LEATHER, 1.2),
               (-1.02, 0.17, 0.18, 0, 0, LEATHER, 0.8)], 6, ends=(True, False))
    fist(fore, LEATHER, -1.0)
    thigh = Mesh(70)
    thigh.loft([(0.28, 0.24, 0.28, 0, 0, TROUSERS, 0.6), (0.0, 0.41, 0.45, 0, 0, TROUSERS, 0.8), (-0.55, 0.40, 0.43, 0.01, 0.03, TROUSERS, 1.05), (-1.60, 0.28, 0.31, 0, 0.03, TROUSERS, 0.9),
                (-1.88, 0.16, 0.18, 0, 0.02, TROUSERS, 0.6)], 6, ends=(False, False))
    shin = Mesh(70)
    shin.loft([(0.14, 0.17, 0.18, 0, 0.0, TROUSERS, 0.9), (-0.12, 0.27, 0.29, 0, 0.0, STRAP, 1.3), (-0.24, 0.35, 0.38, 0, 0.0, LEATHER, 1.2),
               (-0.68, 0.30, 0.37, 0, -0.06, LEATHER, 1.1), (-1.20, 0.20, 0.23, 0, -0.02, LEATHER, 0.95), (-1.62, 0.19, 0.21, 0, 0, LEATHER, 0.8)], 6, ends=(False, False))
    return {"arm_r": arm, "fore_r": fore, "thigh": thigh, "shin": shin, "foot": boot(LEATHER, STRAP)}


def hero_head() -> Mesh:
    def low(angle: float) -> float:
        ahead = math.cos(angle)
        return 1.16 if ahead > 0.7 else 0.94 if ahead > 0.2 else 0.62 if ahead > -0.5 else 0.46
    made = head("face_hero", SKIN, (0.17, 0.10), low)
    made.add(cap(HAIR, low, 0.09, 3, 0.05))
    # What falls into the face, and what stands off at the back.
    for x, y, z, to_x, to_y, to_z in ((-0.30, 1.30, 0.50, -0.46, 0.92, 0.72), (-0.08, 1.34, 0.56, -0.16, 1.00, 0.80), (0.14, 1.34, 0.55, 0.20, 1.06, 0.78), (0.34, 1.28, 0.48, 0.50, 0.90, 0.62),
                                       (-0.52, 1.02, 0.14, -0.66, 0.58, 0.26), (0.52, 1.02, 0.14, 0.66, 0.58, 0.26), (-0.28, 0.62, -0.58, -0.36, 0.20, -0.74), (0.24, 0.62, -0.60, 0.32, 0.16, -0.72)):
        made.add(lock((x, y, z), (to_x, to_y, to_z), 0.15, HAIR, 1.15))
    knot = Mesh(60)
    knot.loft([(1.98, 0.10, 0.10, 0, -0.44, HAIR, 1.3), (1.86, 0.26, 0.26, 0, -0.42, HAIR, 1.2), (1.66, 0.24, 0.24, 0, -0.38, SCARF, 1.1), (1.56, 0.20, 0.20, 0, -0.34, SCARF, 0.8)], 5, ends=(True, False))
    made.add(knot)
    return made


def lantern() -> Mesh:
    """It hangs from a ring; the glass is the brightest thing on them."""
    mesh = Mesh(30)
    mesh.loft([(0.02, 0.05, 0.05, 0, 0, IRON, 1.2), (-0.32, 0.06, 0.06, 0, 0, IRON, 1.2), (-0.50, 0.30, 0.30, 0, 0, IRON, 1.0), (-0.56, 0.25, 0.25, 0, 0, GLASS, 1.2),
               (-1.02, 0.25, 0.25, 0, 0, IRON, 0.9), (-1.08, 0.31, 0.31, 0, 0, IRON, 1.1), (-1.20, 0.27, 0.27, 0, 0, IRON, 0.7)], 5, ends=(False, True))
    return mesh


def hero() -> None:
    chest, hips = hero_trunk()
    limbs = hero_limbs()
    tail = coat_tail([(0.04, 0.42, -0.06), (-0.36, 0.52, -0.18), (-0.90, 0.60, -0.26), (-1.34, 0.66, -0.20)], [(-0.24, -1.64), (0.24, -1.64)], COAT, (0.95, 0.75))
    scarf = Mesh(40).slab([(-0.17, 0.05, 0), (0.17, 0.05, 0), (0.27, -1.40, 0), (0.12, -1.72, 0), (0.0, -1.46, 0), (-0.14, -1.78, 0), (-0.27, -1.42, 0)], -0.08, SCARF, (1.0, 0.85))
    save("hero", {"chest": chest, "hips": hips, "head": hero_head(), "tail": tail, "scarf": scarf, "lantern": lantern(), **limbs})


# ---- Bandits ----

def bandit(name: str) -> None:
    """Broader, with bare arms and a hood, and a mask of cloth over most of the face."""
    bare = lambda ahead, side: TAN if ahead > 0.5 else HIDE
    chest = Mesh(65)
    chest.loft([(1.66, 0.42, 0.38, 0, -0.04, HIDE, 0.9), (1.52, 0.86, 0.50, 0, -0.04, bare, 1.1), (1.20, 1.04, 0.68, 0, 0.02, bare, 1.05, 2.3), (0.76, 0.98, 0.72, 0, 0.07, HIDE, 1.0, 2.3),
                (-0.08, 0.76, 0.62, 0, 0.06, HIDE, 0.75, 2.2)], 8, ends=(False, False))
    strap(chest, ((0.66, 1.42), (0.42, 1.48)), ((-0.50, 0.24), (-0.70, 0.36)), 1, (1.3, 1.0))
    # The hood lies on the shoulders.
    chest.loft([(1.94, 0.46, 0.46, 0, -0.02, RED, 1.0), (1.74, 0.68, 0.62, 0, 0.0, RED, 1.05), (1.46, 0.90, 0.66, 0, 0.0, RED, 0.85)], 7, ends=(False, False))
    hips = Mesh(65)
    hips.loft([(0.46, 0.72, 0.56, 0, 0.03, HIDE, 0.7), (0.32, 0.78, 0.62, 0, 0.03, RED, 1.05, 2.3), (0.02, 0.80, 0.64, 0, 0.02, RAG, 1.0, 2.3), (-0.44, 0.86, 0.72, 0, 0.0, RAG, 0.9, 2.3), (-0.52, 0.60, 0.5, 0, 0, STRAP, 0.35)], 7, ends=(False, True))
    hips.box((-1.0, -0.42, -0.2), (-0.74, 0.12, 0.3), LEATHER, 0.7, 1.1, under=True)
    arm = Mesh(70)
    arm.loft([(0.36, 0.18, 0.2, -0.06, 0, TAN, 1.1), (0.18, 0.45, 0.45, 0.02, 0, TAN, 1.05), (-0.16, 0.44, 0.44, 0.05, 0.01, TAN, 0.95), (-0.60, 0.36, 0.40, 0.02, 0.04, TAN, 1.0), (-1.30, 0.20, 0.22, 0, 0, TAN, 0.9)], 6, ends=(True, False))
    fore = Mesh(70)
    fore.loft([(0.16, 0.13, 0.15, 0, 0, TAN, 0.9), (0.0, 0.20, 0.21, 0, 0, TAN, 0.9), (-0.36, 0.32, 0.33, 0, 0.01, STRAP, 1.6), (-1.00, 0.20, 0.21, 0, 0, STRAP, 1.1)], 6, ends=(True, False))
    for y in (-0.46, -0.72):
        fore.add(lock_out(y))
    fist(fore, TAN, -1.0)
    thigh = Mesh(70)
    thigh.loft([(0.28, 0.28, 0.3, 0, 0, RAG, 0.6), (-0.05, 0.48, 0.5, 0, 0, RAG, 0.85), (-0.65, 0.48, 0.5, 0.02, 0.02, RAG, 1.05), (-1.35, 0.38, 0.40, 0, 0.03, RAG, 0.95), (-1.88, 0.2, 0.22, 0, 0.02, RAG, 0.6)], 6, ends=(False, False))
    shin = Mesh(70)
    shin.loft([(0.14, 0.2, 0.22, 0, 0, RAG, 0.8), (-0.14, 0.37, 0.39, 0, 0, RAG, 1.0), (-0.40, 0.33, 0.36, 0, -0.02, SHIRT, 0.8), (-0.80, 0.28, 0.34, 0, -0.05, SHIRT, 0.7), (-1.62, 0.2, 0.22, 0, 0, HIDE, 0.7)], 6, ends=(False, False))
    low = lambda angle: 1.10 if abs(angle_in(angle)) < 1.0 else 0.30
    crown = head("face_bandit", TAN, (0.14, 0.13), low, RED)
    crown.add(cap(RED, low, 0.13, 3, 0.0, 0.7))
    crown.add(lock((0, 1.30, -0.66), (0.1, 0.75, -1.15), 0.24, RED, 0.9))
    tail = coat_tail([(0.0, 0.50, -0.10), (-0.50, 0.56, -0.20), (-1.02, 0.60, -0.16)], [(-0.36, -1.26), (0.18, -1.36)], RAG, (0.95, 0.7))
    scarf = Mesh(40).slab([(-0.2, 0.05, 0), (0.2, 0.05, 0), (0.22, -0.85, 0), (0.0, -1.25, 0), (-0.22, -0.85, 0)], -0.08, RED, (1.0, 0.75))
    save(name, {"chest": chest, "hips": hips, "head": crown, "tail": tail, "scarf": scarf, "arm_r": arm, "fore_r": fore, "thigh": thigh, "shin": shin, "foot": boot(HIDE, STRAP, 1.15)})


def angle_in(angle: float) -> float:
    """The same angle between -180 and 180 degrees, in radians."""
    return math.atan2(math.sin(angle), math.cos(angle))


def lock_out(y: float) -> Mesh:
    """A spike on a bracer."""
    return lock((0.24, y, 0.0), (0.52, y - 0.04, 0.0), 0.09, IRON, 1.4)


def save(folder: str, parts: dict) -> None:
    for name, mesh in parts.items():
        mesh.save(f"{folder}/{name}")
        if name.endswith("_r"):
            mesh.mirrored().save(f"{folder}/{name[:-1]}l")


def build() -> None:
    hero()
    bandit("bandit")
    with far_away(0.35):
        bandit("bandit_far")
