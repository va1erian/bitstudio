"""What is carried, thrown, lit and picked up."""

from shapes import WHITE, Mesh

WOOD, HOOP, CLAY, IRON, GOLD = (0.66, 0.40, 0.20), (0.50, 0.52, 0.62), (0.80, 0.46, 0.28), (0.34, 0.32, 0.40), (0.98, 0.74, 0.24)


def lathe(rings: list, sides: int, smooth: int = 50) -> Mesh:
    mesh = Mesh(smooth)
    mesh.lathe([(y, wide, wide, (0, 0), colour, light) for y, wide, colour, light in rings], sides)
    return mesh


def flat(mesh: Mesh, half: float, y: float, **look) -> Mesh:
    mesh.face([(-half, y, half), (half, y, half), (half, y, -half), (-half, y, -half)], **look)
    return mesh


def build() -> None:
    lathe([(3.4, 1.1, WOOD, 1.0), (2.7, 1.45, HOOP, 1.0), (2.3, 1.55, WOOD, 1.0), (1.1, 1.55, HOOP, 0.9), (0, 1.1, WOOD, 0.6)], 7).save("barrel")
    lathe([(2.7, 0.75, CLAY, 1.1), (2.4, 0.6, CLAY, 0.9), (1.5, 1.25, CLAY, 1.0), (0, 0.7, CLAY, 0.6)], 7).save("jar")
    bowl = [(3.2, 1.2, (0.14, 0.10, 0.10), 1.0), (3.21, 1.5, IRON, 1.2), (2.4, 1.1, IRON, 1.0), (2.0, 0.4, IRON, 0.8), (0.5, 0.4, IRON, 0.8), (0, 1.1, IRON, 0.6)]
    lathe(bowl, 7).save("lamp")
    # One that was given shines like gold, for those who do not see it by its flame.
    lathe([(y, wide, GOLD if colour == IRON else colour, light) for y, wide, colour, light in bowl], 7).save("lamp_given")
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
    for name, half in (("shadow", 1.7), ("shadow_wide", 3.4)):
        flat(Mesh(), half, 0.06, texture="shade", places=[(0, 0), (31, 0), (31, 31), (0, 31)], dim=0.0, mix="half").save(name)
