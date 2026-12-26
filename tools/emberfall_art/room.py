"""The models of the inside of a house, for Blender's Python: see `yard.py`."""

import bpy

from solids import UNIT, box, cone, lump, material
from yard import stone, wood

OAK = (0.44, 0.22, 0.08)


def oak():
    return material("oak", OAK, 0.6)


def linen():
    return material("linen", (0.88, 0.84, 0.72), 0.9)


def shelf():
    """Books and jars on two boards, 40 pixels wide."""
    look, back = oak(), material("back", (0.09, 0.035, 0.02))
    box(back, (38, 1, 52), (0, 0, 28), bevel=0)
    for x in (-19, 19):
        box(look, (3, 7, 56), (x, -2.6, 28), bevel=0.6)
    for z in (3, 19, 36, 55):
        box(look, (40, 8, 3), (0, -2.8, z), bevel=0.6)
    spines = [material(f"spine{i}", color, 0.7) for i, color in enumerate(
        ((0.62, 0.07, 0.04), (0.60, 0.36, 0.12), (0.20, 0.18, 0.24), (0.72, 0.66, 0.52)))]
    # The same books again after 16 pixels, but not at the same place in both rows.
    tall = (12, 10, 13, 11)
    for row, z in enumerate((37.5, 20.5)):
        for i in range(8):
            n = (i + row) % 4
            box(spines[n], (3.6, 5, tall[n]), (-14 + i * 4, -3.4, z + tall[n] / 2), bevel=0.5)
    for x in (-11, 0, 11):
        jar_at(x, -3.4, 4.5)


def jar_at(x, y, z):
    clay = material("clay", (0.60, 0.13, 0.05), 0.4)
    lump(clay, (4.4, 3.8, 4.6), (x, y, z + 4.6))
    cone(clay, 2.6, 3.0, 2.4, (x, y, z + 8.4))


def window():
    """A window on the evening side, with curtains."""
    frame = oak()
    sky, hills = material("pane", (0.17, 0.45, 0.72), 0.4), material("hills", (0.10, 0.34, 0.05))
    box(frame, (26, 3, 34), (0, -0.6, 26), bevel=0.6)
    box(sky, (21, 1, 28), (0, -2.2, 26), bevel=0)
    lump(hills, (10, 0.8, 7), (0, -2.4, 18), detail=3)
    box(material("back", (0.09, 0.035, 0.02)), (30, 0.6, 4), (0, -0.6, 7.6), bevel=0)
    box(frame, (1.8, 1.4, 28), (0, -3, 26), bevel=0.2)
    box(frame, (21, 1.4, 1.8), (0, -3, 27), bevel=0.2)
    box(frame, (30, 6, 3), (0, -2, 9), bevel=0.6)
    cloth = material("curtain", (0.62, 0.06, 0.045), 0.9)
    for side in (-1, 1):
        for i in range(3):
            cone(cloth, 2.6 - i * 0.3, 2.0, 33, (side * (14.4 - i * 3), -3.4, 10), (0, side * -i * 1.6, 0), sides=12)
    cone(material("brass", (0.9, 0.6, 0.12), 0.3), 1.1, 1.1, 37, (-18.5, -4, 44), (0, 90, 0), sides=12)


def hearth():
    """A fireplace of blocks, 48 pixels wide, with a fire in it."""
    base = stone()
    box(material("soot", (0.035, 0.02, 0.03)), (30, 6, 34), (0, -1, 17), bevel=0)
    for row in range(11):
        for i in range(6):
            x = -20 + i * 8 + (4 if row % 2 else 0) - 2
            if row < 6 and abs(x) < 14 or abs(x) > 22:
                continue
            box(base, (7.6, 10, 5.6), (x, -4, 3 + row * 5.8), bevel=1.0)
    box(material("slab", (0.52, 0.49, 0.47), 0.7), (50, 16, 4.4), (0, -6, 38), bevel=1.0)
    box(base, (46, 16, 2.4), (0, -9, 1.2), bevel=0.8)
    log = wood()
    for x, turn in ((-4, 16), (4, -16)):
        cone(log, 2.4, 2.4, 18, (x - 9, -6, 4.6), (0, 90, turn), sides=10)
    flames = [material(f"flame{i}", color, 0.9) for i, color in enumerate(((0.9, 0.16, 0.02), (1.0, 0.45, 0.05), (1.0, 0.85, 0.45)))]
    for look, spots in zip(flames, (((-7, 8, 12), (0, 9, 19), (7, 8, 13)), ((-5, 5.4, 9), (1, 6.4, 13), (6, 5, 8)), ((0, 3.6, 7),))):
        for x, r, tall in spots:
            part = cone(look, r * 0.62, 0.3, tall, (x, -8 - tall * 0.02 - (9 - r), 6))
            part.visible_shadow = False
    lump(flames[1], (9, 3, 3), (0, -9, 6.4))


def painting():
    """Hills in a golden frame."""
    box(material("brass", (0.9, 0.6, 0.12), 0.3), (22, 2, 20), (0, 0, 22), bevel=0.8)
    box(material("pane", (0.17, 0.45, 0.72), 0.4), (17, 1, 15), (0, -1.2, 22), bevel=0)
    lump(material("hills", (0.10, 0.34, 0.05)), (6.4, 0.8, 3.4), (-1, -1.6, 18.2))


def bed():
    """A bed for one, with its head to the wall, 32 pixels wide."""
    look = oak()
    box(look, (30, 4, 26), (0, 50, 13), bevel=1.0)
    box(look, (30, 50, 9), (0, 26, 5), bevel=0.8)
    box(linen(), (26, 46, 6), (0, 26, 11), bevel=2.0)
    lump(linen(), (10, 6.4, 4.6), (0, 41, 15.6))
    quilt = [material(f"quilt{i}", color, 0.9) for i, color in enumerate(((0.62, 0.06, 0.045), (0.80, 0.25, 0.09)))]
    for i in range(12):
        x, y = -9.6 + i % 4 * 6.4, 7 + i // 4 * 8.6
        box(quilt[(i + i // 4) % 2], (6.6, 8.8, 5), (x, y, 13), bevel=1.4)
    box(look, (30, 4, 14), (0, 2, 7), bevel=1.0)


def barrel():
    look, hoop = oak(), material("hoop", (0.22, 0.21, 0.27), 0.4, 0.4)
    y = 9
    cone(look, 7.4, 9, 11, (0, y, 0), sides=20)
    cone(look, 9, 7.6, 11, (0, y, 11), sides=20)
    for z, r in ((4, 8.5), (16, 8.7)):
        cone(hoop, r, r, 2.6, (0, y, z), sides=20)
    cone(material("lid", (0.62, 0.36, 0.14), 0.7), 6.4, 6.4, 1.4, (0, y, 21.4), sides=20)
    box(look, (13, 0.8, 0.8), (0, y, 23), bevel=0)


def counter():
    """Eight cells of a counter. Those between its ends are alike."""
    look, top = oak(), material("top", (0.66, 0.40, 0.16), 0.4)
    box(material("back", (0.09, 0.035, 0.02)), (124, 14, 16), (0, 9, 8), bevel=0)
    for i in range(8):
        x = i * 16 - 56
        box(look, (11, 3, 10), (x, 1.8, 7.6), bevel=1.6)
        box(look, (2.4, 3, 16), (x - 8 if i else x - 5.4, 0.4, 8), bevel=0.4)
    box(look, (2.4, 3, 16), (61.4, 1.8, 8), bevel=0.4)
    box(top, (128, 20, 3.4), (0, 9, 17.6), bevel=1.0)


def bread():
    crust = material("crust", (0.62, 0.30, 0.09), 0.6)
    lump(crust, (6.4, 4.4, 4), (0, 0, 3))
    for x in (-3, 0, 3):
        box(linen(), (1, 3.4, 1), (x, -1.6, 6.4), (30, 0, 20), bevel=0.2)


def jar():
    glaze = material("glaze", (0.46, 0.44, 0.46), 0.3)
    lump(glaze, (4.8, 4.4, 5), (0, 0, 5))
    cone(glaze, 2.8, 3.4, 3, (0, 0, 9))


def potion():
    glass = material("flask", (0.85, 0.12, 0.06), 0.2)
    lump(glass, (4.6, 4.2, 4.4), (0, 0, 4.4))
    cone(glass, 1.8, 1.8, 4, (0, 0, 8))
    cone(material("cork", (0.70, 0.42, 0.18)), 2.0, 2.2, 2, (0, 0, 11.6))


def book():
    box(material("cover", (0.62, 0.07, 0.04)), (14, 12, 1.4), (0, 0, 0.7), (0, 0, 0), bevel=0.4)
    for side in (-1, 1):
        box(linen(), (6.2, 10.6, 2), (side * 3.2, 0, 2), (0, side * 7, 0), bevel=0.6)
    ink = material("back", (0.09, 0.035, 0.02))
    for side in (-1, 1):
        for y in (-2.4, 1.2):
            box(ink, (3.8, 1.3, 0.4), (side * 3.4, y, 3.4), bevel=0)


THINGS = {make.__name__: make for make in (shelf, window, hearth, painting, bed, barrel, counter, bread, jar,
                                           potion, book)}


# ---- Surfaces: they fill a picture whose middle is the origin ----

def boards():
    """A floor of boards 8 pixels wide in the picture. It repeats after 32 by 16."""
    look = [material(f"floor{i}", tuple(c * k for c in (0.24, 0.105, 0.045)), 0.6) for i, k in enumerate((1.05, 0.84))]
    deep = 8 / 0.6
    for row in range(-9, 9):
        for i in range(-3, 4):
            x = i * 32 + (16 if row % 2 else 0)
            box(look[row % 2], (30.8, deep - 2.4, 4), (x, (row + 0.5) * deep, -2), bevel=1.3)


def wall():
    """Plaster between a beam above and panels below, 60 high. It repeats after 16."""
    plaster, look = material("plaster", (0.70, 0.64, 0.54), 0.9), oak()
    box(plaster, (140, 4, 60), (0, 2, 0), bevel=0)
    box(look, (140, 5, 9), (0, -0.4, 26), bevel=0.8)
    box(material("back", (0.09, 0.035, 0.02)), (140, 3, 19), (0, -0.4, -21), bevel=0)
    box(look, (140, 5, 3), (0, -1, -11), bevel=0.6)
    for i in range(-5, 5):
        box(look, (13.4, 3, 13), (i * 16 + 8, -2, -20), bevel=2.0)
    box(look, (140, 6, 4), (0, -1, -29), bevel=0.6)


def rug():
    """Five cells by five of a carpet; those in its middle are alike."""
    wool = [material(f"wool{i}", color, 1.0) for i, color in enumerate(((0.25, 0.018, 0.026), (0.62, 0.32, 0.12), (0.50, 0.07, 0.035)))]
    deep = 1 / 0.6
    box(wool[1], (80, 80 * deep, 2), (0, 0, 0), bevel=0.8)
    box(wool[0], (74, 74 * deep, 2.4), (0, 0, 0.2), bevel=0.4)
    for x in range(-2, 3):
        for y in range(-2, 3):
            for size, look, up in ((9.6, wool[2], 1.2), (4.4, wool[1], 1.8)):
                part = box(look, (size, size, 1), (0, 0, 0), (0, 0, 45), bevel=0.3)
                group(part, (x * 16, y * 16 * deep, up), deep)


def group(part, at, stretch):
    """Puts a turned part somewhere, stretched to the north."""
    pivot = bpy.data.objects.new("pivot", None)
    bpy.context.collection.objects.link(pivot)
    part.parent = pivot
    pivot.scale.y = stretch
    pivot.location = [v / UNIT for v in at]


def beam():
    """The top of a wall that goes north, 8 pixels wide, side by side with others."""
    look = oak()
    for i in range(-6, 6):
        box(look, (7.8, 160, 8), (i * 8 + 4, 0, 0), bevel=1.4)


def mat():
    """A mat before the way out."""
    weave = [material(f"weave{i}", color, 1.0) for i, color in enumerate(((0.05, 0.20, 0.05), (0.10, 0.36, 0.05)))]
    for i in range(8):
        box(weave[i % 2], (3.8, 30, 3), (i * 4 - 14, 0, 0), bevel=0.8)


SURFACES = {make.__name__: make for make in (boards, wall, rug, beam, mat)}
