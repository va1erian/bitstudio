"""What is carried, thrown, lit and picked up."""

import math

from shapes import WHITE, Mesh

WOOD, HOOP, CLAY, IRON, GOLD = (0.66, 0.40, 0.20), (0.50, 0.52, 0.62), (0.80, 0.46, 0.28), (0.34, 0.32, 0.40), (0.98, 0.74, 0.24)
PLANK, SOOT, GLAZE, EMBER = (0.50, 0.29, 0.14), (0.16, 0.12, 0.12), (0.30, 0.44, 0.56), (0.80, 0.28, 0.10)


def lathe(rings: list, sides: int, smooth: int = 60) -> Mesh:
    mesh = Mesh(smooth)
    mesh.lathe([(y, wide, wide, (0, 0), colour, light) for y, wide, colour, light in rings], sides, open_below=True)
    return mesh


def flat(mesh: Mesh, half: float, y: float, **look) -> Mesh:
    mesh.face([(-half, y, half), (half, y, half), (half, y, -half), (-half, y, -half)], **look)
    return mesh


def barrel() -> None:
    """Two hoops, a lid that lies a little lower than the staves, and the bung that somebody will look for."""
    mesh = lathe([(3.22, 1.02, PLANK, 0.8), (3.45, 1.16, WOOD, 1.15), (2.7, 1.46, HOOP, 1.0), (2.4, 1.52, WOOD, 1.0),
                  (0.95, 1.50, HOOP, 0.75), (0, 1.14, WOOD, 0.5)], 7)
    mesh.box((-0.24, 1.6, 1.36), (0.24, 2.05, 1.72), PLANK, 0.9)
    mesh.save("barrel")


def jar() -> None:
    """With a painted belt and two ears to carry it by."""
    mesh = lathe([(2.55, 0.52, SOOT, 0.7), (2.85, 0.78, CLAY, 1.15), (2.45, 0.56, CLAY, 0.9), (1.85, 1.14, GLAZE, 1.05), (1.35, 1.28, CLAY, 1.0), (0, 0.66, CLAY, 0.5)], 7)
    for side in (-1, 1):
        mesh.slab([(side * 0.55, 2.62, 0.14), (side * 1.24, 2.62, 0.14), (side * 1.24, 1.75, 0.14), (side * 0.98, 1.75, 0.14)][::side], 0.28, CLAY, (1.1, 0.8))
    mesh.save("jar")


def fire_bowl(metal: tuple) -> Mesh:
    """A bowl of coals on three legs that cross under it."""
    mesh = lathe([(3.05, 1.15, EMBER, 1.0), (3.35, 1.52, metal, 1.25), (2.85, 1.34, metal, 1.0), (2.2, 0.55, metal, 0.65)], 8)
    for n in range(3):
        way = 2 * math.pi * n / 3 + math.pi / 6
        x, z = math.sin(way), math.cos(way)
        mesh.loft([(2.75, 0.13, 0.13, x * 1.25, z * 1.25, metal, 1.0), (1.3, 0.12, 0.12, x * 0.55, z * 0.55, metal, 0.85), (0, 0.17, 0.17, x * 1.25, z * 1.25, metal, 0.6)], 3, ends=(False, False))
    return mesh


def build() -> None:
    barrel()
    jar()
    fire_bowl(IRON).save("lamp")
    # One that was given shines like gold, for those who do not see it by its flame.
    fire_bowl(GOLD).save("lamp_given")
    # What old Tam has missed since autumn: as high as a goat, and louder.
    whole = Mesh()
    whole.box((-1.5, 0, -0.9), (1.5, 0.7, 0.9), (0.44, 0.24, 0.13), 0.7, under=True)
    whole.box((-1.2, 0.7, -0.7), (1.2, 3.5, 0.7), WOOD, 0.8, under=True)
    front = [(1.2, 3.5, 0.7), (-1.2, 3.5, 0.7), (-1.2, 0.7, 0.7), (1.2, 0.7, 0.7)]
    whole.faces = [one for one in whole.faces if sorted(one.corners) != sorted(front)]
    whole.face(front, WHITE, 1.0, "dial", [(0, 0), (23, 0), (23, 23), (0, 23)])
    whole.box((-1.5, 3.5, -0.9), (1.5, 4.1, 0.9), (0.52, 0.30, 0.16), 0.8, under=True)
    whole.save("clock")
    key = Mesh()
    key.box((-0.2, 0.6, -0.2), (0.2, 2.4, 0.2), GOLD, 0.8, under=True)
    key.box((-0.8, 2.4, -0.25), (0.8, 3.8, 0.25), GOLD, 1.0, under=True)
    key.box((0.2, 0.7, -0.2), (0.9, 1.1, 0.2), GOLD, 0.8, under=True)
    key.save("key")
    lathe([(1.1, 0.5, (0.86, 0.56, 0.26), 1.1), (0.7, 1.2, (0.86, 0.56, 0.26), 1.0), (0, 1.0, (0.86, 0.56, 0.26), 0.6)], 7, 80).save("bread")
    # A slab with cracks, of one cell; its middle is the middle of the cell.
    slab = flat(Mesh(), 1.95, 0, texture="loose", places=[(0, 0), (23, 0), (23, 17), (0, 17)], dim=0.95)
    slab.face([(-1.95, 0, -1.95), (1.95, 0, -1.95), (1.95, -0.8, -1.95), (-1.95, -0.8, -1.95)], (0.5, 0.42, 0.36), 0.6)
    slab.save("loose")
    for name, high, light in (("plate", 0.5, 1.0), ("plate_down", 0.1, 0.7)):
        plate = Mesh()
        plate.box((-1.8, 0, -1.8), (1.8, high, 1.8), (0.62, 0.62, 0.70), 0.5, light)
        flat(plate, 1.0, high + 0.02, colour=GOLD, dim=light)
        plate.save(name)
    for name, half in (("shadow", 1.4), ("shadow_wide", 3.4)):
        flat(Mesh(), half, 0.06, texture="shade", places=[(0, 0), (31, 0), (31, 31), (0, 31)], dim=0.0, mix="half").save(name)
