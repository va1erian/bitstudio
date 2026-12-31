"""Heads: a skull whose front is a picture, with a nose, ears and hair that stand out of it. The middle is
where the neck begins.
"""

import math

from shapes import WHITE, Mesh

# Height, half the width, how far it goes to the front and to the back.
SKULL = [(1.52, 0.20, 0.16, 0.22), (1.40, 0.42, 0.42, 0.48), (1.20, 0.54, 0.57, 0.62), (0.92, 0.56, 0.58, 0.66), (0.66, 0.53, 0.58, 0.58), (0.42, 0.46, 0.57, 0.40), (0.20, 0.27, 0.48, 0.22)]
SIDES = 10
# The picture lies on the two sides at each side of the nose, between these heights.
FACE_TOP, FACE_FOOT = 1.20, 0.20
FACE_WIDE, FACE_HIGH = 48, 40


def skull(y: float) -> tuple:
    """Half the width, and how far it goes to the front and back, at a height."""
    if y >= SKULL[0][0]:
        return SKULL[0][1:]
    for upper, lower in zip(SKULL, SKULL[1:]):
        if y >= lower[0]:
            part = (upper[0] - y) / (upper[0] - lower[0])
            return tuple(a + (b - a) * part for a, b in zip(upper[1:], lower[1:]))
    return SKULL[-1][1:]


def on_skull(y: float, angle: float, out: float = 0.0) -> tuple:
    wide, front, back = skull(y)
    deep = front if math.cos(angle) > 0 else back
    return ((wide + out) * math.sin(angle), y, (deep + out) * math.cos(angle))


def angle_of(side: float) -> float:
    return 2 * math.pi * side / SIDES


def head(face: str, skin: tuple, nose: tuple, covered, hood=None) -> Mesh:
    """The skull and what is on it but hair. `hood` colours all that is not the face. Hair or cloth goes down to
    `covered`, which gives a height for an angle; what is under it is left out."""
    mesh = Mesh(75)
    heights = [ring[0] for ring in SKULL]
    for upper, lower in zip(heights, heights[1:]):
        for side in range(SIDES):
            if lower >= max(covered(angle_of(side)), covered(angle_of(side + 1))) - 0.02:
                continue
            is_front = side in (0, 1, SIDES - 1, SIDES - 2) and upper <= FACE_TOP
            corners = [on_skull(upper, angle_of(side)), on_skull(lower, angle_of(side)), on_skull(lower, angle_of(side + 1)), on_skull(upper, angle_of(side + 1))]
            if is_front:
                # From the left of the picture, which is at the right of who looks out of it.
                column = {1: 0, 0: 1, SIDES - 1: 2, SIDES - 2: 3}[side]
                part = FACE_WIDE // 4
                left, right = column * part, column * part + part - (column == 3)
                rows = [min(FACE_HIGH - 1, round((FACE_TOP - y) / (FACE_TOP - FACE_FOOT) * FACE_HIGH)) for y in (upper, lower)]
                mesh.face(corners, WHITE, 1.0, face, [(right, rows[0]), (right, rows[1]), (left, rows[1]), (left, rows[0])])
            else:
                mesh.face(corners, hood or skin, [0.95 if y > 0.5 else 0.7 for y in (upper, lower, lower, upper)])
    for side in range(SIDES):
        if side in (0, 1, 2, SIDES - 1, SIDES - 2, SIDES - 3):
            mesh.face([(0, 0.16, 0.1), on_skull(0.20, angle_of(side + 1)), on_skull(0.20, angle_of(side))], skin, 0.55)
    long, wide = nose
    tip, root = (0, 0.70, 0.60 + long), (0, 0.95, 0.575)
    left, right, under = (-wide, 0.64, 0.56), (wide, 0.64, 0.56), (0, 0.62, 0.575)
    mesh.face([root, right, tip], skin, (1.0, 0.86, 1.08))
    mesh.face([root, tip, left], skin, (1.0, 1.08, 0.86))
    mesh.face([tip, right, under], skin, 0.7)
    mesh.face([tip, under, left], skin, 0.7)
    if not hood and not Mesh.rough:
        for sign in (-1, 1):
            ear = Mesh()
            ear.loft([(1.02, 0.05, 0.10, 0.57, -0.06, skin, 1.0), (0.88, 0.07, 0.12, 0.58, -0.08, skin, 0.9), (0.68, 0.04, 0.06, 0.55, -0.02, skin, 0.7)], 4, ends=(False, False))
            mesh.add(ear if sign > 0 else ear.mirrored())
    neck = Mesh()
    neck.loft([(0.34, 0.27, 0.27, 0, -0.04, skin, 0.62), (-0.18, 0.30, 0.28, 0, -0.06, skin, 0.8)], 5, ends=(False, False))
    mesh.add(neck)
    return mesh


def cap(colour: tuple, low, thick: float, rows: int = 3, wave: float = 0.0, dark: float = 0.62) -> Mesh:
    """Hair or cloth around the skull, down to the height that `low` gives for an angle. `wave` makes some
    strands thicker than others."""
    mesh, top = Mesh(65), 1.44
    if Mesh.rough:
        rows = 2

    def place(row: int, side: int, out: float = 1.0) -> tuple:
        angle, side = angle_of(side), side % SIDES
        foot = low(angle)
        y = top + (foot - top) * row / rows
        x, y, z = on_skull(y, angle, (thick + wave * (side % 2) * (row > 0)) * out)
        return (x, y + (0.10 * out if row == 0 else 0.04 * out * (row < rows)), z)

    def light(row: int, side: int) -> float:
        return (1.12 - (1.12 - dark) * row / rows) * (1.0 if side % 2 or not wave else 0.84)

    for row in range(rows):
        for side in range(SIDES):
            mesh.face([place(row, side), place(row + 1, side), place(row + 1, side + 1), place(row, side + 1)], colour,
                      [light(row, side), light(row + 1, side), light(row + 1, side + 1), light(row, side + 1)])
    for side in range(SIDES):
        mesh.face([(0, 1.60 + thick, -0.03), place(0, side), place(0, side + 1)], colour, (1.2, 1.1, 1.1))
        # Its lower edge, which closes it.
        if not Mesh.rough:
            mesh.face([place(rows, side + 1), place(rows, side), place(rows, side, -0.4), place(rows, side + 1, -0.4)], colour, dark * 0.6)
    return mesh


def lock(at: tuple, to: tuple, wide: float, colour: tuple, light: float = 1.0) -> Mesh:
    """A strand: a thin pyramid from its root, which is open as it is in the hair, to its tip."""
    mesh = Mesh(40)
    if Mesh.rough:
        return mesh
    x, y, z = at
    ring = [(x - wide, y, z), (x, y - wide * 0.3, z + wide * 0.7), (x + wide, y, z), (x, y + wide * 0.4, z - wide * 0.7)]
    for n in range(4):
        mesh.face([ring[n], ring[(n + 1) % 4], to], colour, (light, light, light * 0.7))
    if mesh.volume() < 0:
        mesh.turn_out()
    return mesh
