"""The models of Hearthrow and of the tower of ice, for Blender's Python: see `frost.py`, whose
ice and snow these are made of. What burns in the gallery is the only warm thing here."""

import math
import random

import bmesh

import yard
from frost import DARK, SNOW, recolored, snow
from keep import DEEP
from solids import UNIT, box, cone, finish, lump, material

# From the heart of the ice to its edges.
ICE = ((0.012, 0.045, 0.150), (0.040, 0.130, 0.320), (0.110, 0.290, 0.540), (0.300, 0.560, 0.780), (0.640, 0.850, 0.980))
# What the people who sleep and those who stand here are dressed in: nobody sees the colour.
CLOTH = (0.200, 0.300, 0.480)


def ice(tone):
    return material(f"ice{tone}", ICE[tone], 0.45)


def oak():
    return material("cold oak", (0.17, 0.085, 0.055), 0.8)


def gilt():
    return material("gilt", (0.95, 0.56, 0.10), 0.35)


def linen():
    return material("linen", (0.80, 0.78, 0.76), 0.9)


def wool():
    return material("wool", (0.42, 0.045, 0.040), 0.95)


def facets(part):
    """Ice breaks along planes."""
    for face in part.data.polygons:
        face.use_smooth = False
    return part


# ---- Surfaces: they fill a picture whose middle is the origin ----

def ice_wall():
    """Columns of ice side by side, which repeat after 32 along and after 32 down."""
    box(ice(0), (200, 2, 200), (0, 10, 0), bevel=0)
    for again in range(-3, 4):
        for x, wide, front, tone in ((3, 5.2, 0, 2), (11, 4.4, 2.4, 1), (18, 4.8, 0.6, 3), (26, 5.0, 1.8, 1)):
            facets(cone(ice(tone), wide, wide, 240, (again * 32 + x, 5 + front, -120), (0, 0, 14), sides=6))
        # Cracks, twice as far apart as the columns are wide.
        for down in range(-3, 4):
            for x, z, long, lean in ((4, 6, 13, 24), (19, 24, 11, -32), (27, 12, 9, 18)):
                box(ice(4), (0.9, 1, long), (again * 32 + x, -1.0, down * 40 + z), (0, lean, 0), bevel=0)


def ice_edge():
    """The upper edge of such a wall, with snow that hangs over it."""
    ice_wall()
    box(snow(), (200, 60, 4), (0, 33, 4), bevel=0)
    for again in range(-3, 4):
        for i, (x, r) in enumerate(((3, 4.0), (10, 3.0), (17, 4.6), (25, 3.4), (30, 2.8))):
            lump(snow(), (r, 3.4, r * 0.9), (again * 32 + x, 0, 4), 0.05, i, 3)


def ice_floor():
    """Slabs that were laid by people, under a skin of ice. It repeats after 32 by 32."""
    box(ice(0), (240, 400, 1), (0, 0, -3), bevel=0)
    for row in range(-4, 4):
        for column in range(-4, 4):
            tone = ((0.15, 0.24, 0.42), (0.21, 0.32, 0.52))[(row + column) % 2]
            box(material(f"slab{(row + column) % 2}", tone, 0.5), (15.2, 16 * DEEP - 1.3, 4), (column * 16 + 8, (row + 0.5) * 16 * DEEP, -2), bevel=0.9)
            if (row + column) % 2 == 0:
                box(ice(3), (6, 0.9, 0.4), (column * 16 + 6, (row + 0.6) * 16 * DEEP, 0.2), (0, 0, 34), bevel=0)


def smooth_floor():
    """Ice without a joint, on which nobody stops."""
    box(ice(3), (240, 400, 1), (0, 0, -1), bevel=0)
    for row in range(-5, 5):
        for column in range(-5, 5):
            for x, y, long in ((3, 5, 9), (10, 12, 6), (13, 3, 4)):
                box(ice(4), (long, 0.9, 0.4), (column * 16 + x, (row * 16 + y) * DEEP, 0), (0, 0, 40), bevel=0)
            box(ice(2), (7, 1.6, 0.4), (column * 16 + 9, (row * 16 + 8) * DEEP, 0), (0, 0, 40), bevel=0)


def ice_steps():
    """Steps cut into the ice, six in 48 lines, which repeat after 16."""
    for row in range(-5, 5):
        y, z = row * 6 * DEEP, row * 3.75
        box(ice(3 if row % 2 else 4), (200, 6 * DEEP, 3), (0, y, z), bevel=0.6)
        box(ice(1), (200, 1.2, 3.4), (0, y - 3 * DEEP - 0.2, z - 2.4), bevel=0)


# ---- Hearthrow ----

def somebody(high, wide, bent=0.0, arm=0):
    """The shape of someone who has stopped, with the snow of a hundred years on it. The face is
    not seen. `arm` is a hand that is held out, at that side."""
    look, pale = ice(2), ice(3)
    facets(cone(look, wide, wide * 0.52, high * 0.60, (0, 4, 0), (bent * 0.4, 0, 0), sides=9))
    lump(pale, (wide * 0.66, wide * 0.56, high * 0.13), (0, 4 - bent * 0.12, high * 0.56), 0.04, 1, 2, smooth=False)
    head = (0, 3 - bent * 0.26, high * 0.80 - bent * 0.05)
    lump(pale, (wide * 0.72, wide * 0.68, high * 0.215), head, 0.05, 4, 2, smooth=False)
    lump(snow(), (wide * 0.66, wide * 0.62, high * 0.11), (head[0], head[1] + 1, head[2] + high * 0.15), 0.05, 5)
    for side in (-1, 1):
        lump(snow(), (wide * 0.30, wide * 0.36, 1.8), (side * wide * 0.52, 4, high * 0.63), 0.05, 6)
        if side == arm:
            cone(pale, 2.2, 1.7, 9, (side * wide * 0.5, 2, high * 0.52), (78, 0, side * 24), sides=8)
        else:
            cone(look, 2.0, 1.8, high * 0.30, (side * wide * 0.66, 2, high * 0.25), (0, 0, 0), sides=8)
    for x, r in ((-wide * 0.7, 4.0), (wide * 0.6, 4.8), (0, 3.6)):
        lump(snow(), (r, r * 0.8, r * 0.5), (x, 0.5, 0.4), 0.05, int(r))


def still_man():
    somebody(30, 7.4)


def still_woman():
    somebody(28, 8.6, arm=1)


def still_child():
    somebody(21, 6.2, arm=-1)


def still_old():
    somebody(25, 8.2, bent=16.0)
    cone(oak(), 0.9, 0.9, 17, (9, -2, 0), sides=8)


def feast():
    """Two cells of a long table that somebody laid: a white cloth, and a plate for each. It is
    repeated, and has ends of its own."""
    box(linen(), (32 * 3, 20, 3), (0, 12, 13), bevel=0.5)
    box(linen(), (32 * 3, 1.4, 9), (0, 1.8, 10), bevel=0)
    for x in (-16, 0, 16, 32):
        box(ice(2), (1.2, 1, 9), (x, 0.9, 10), bevel=0)
    box(material("dark", DARK), (32 * 3 - 4, 14, 7), (0, 12, 3.5), bevel=0)
    for x in range(-40, 56, 16):
        for y in (6.5, 17.5):
            cone(ice(4), 4.4, 5.0, 1.1, (x, y, 14.5), sides=20)
            cone(ice(2), 3.0, 3.0, 0.4, (x, y, 15.5), sides=20)
        cone(oak(), 1.5, 1.9, 4.4, (x + 7.4, 12, 14.5), sides=12)


def spire_gate():
    """The way into the tower: two needles, and between them a dark door for giants."""
    dark = material("dark", DARK)
    box(ice(1), (90, 10, 124), (0, 22, 62), bevel=0)
    for x, r, high, tone in ((-27, 10, 150, 2), (27, 10, 146, 3), (-40, 8, 104, 3), (40, 8, 116, 1), (-17, 5, 78, 4), (17, 5, 84, 4)):
        facets(cone(ice(tone), r, r * 0.8, high * 0.7, (x, 12, 0), (0, 0, 20), sides=6))
        facets(cone(ice(tone), r * 0.8, 0.2, high * 0.3, (x, 12, high * 0.7), (0, 0, 20), sides=6))
    box(dark, (27, 4, 50), (0, 14, 25), bevel=0)
    facets(cone(dark, 13.5, 1.0, 26, (0, 16, 50), sides=6))
    for side in (-1, 1):
        box(ice(4), (2.4, 5, 30), (side * 8, 13, 66), (0, side * 28, 0), bevel=0.4)
    box(snow(), (38, 8, 3), (0, 8, 1.2), bevel=1.0)


# ---- In the tower ----

def ice_pillar():
    """A needle that has grown out of the floor, as wide as a cell."""
    for x, y, r, high, tone in ((0, 7, 6.6, 27, 3), (-4.6, 4, 3.6, 15, 2), (5.0, 4, 3.2, 12, 4)):
        facets(cone(ice(tone), r, r * 0.8, high * 0.6, (x, y, 0), (0, 0, 14), sides=6))
        facets(cone(ice(tone), r * 0.8, 0.3, high * 0.4, (x, y, high * 0.6), (0, 0, 14), sides=6))


def bell_wide(up):
    """How wide the bell is, from its lip at 0 to its crown at 1."""
    if up > 0.85:
        return 10.6 * math.sqrt(max(0.05, 1 - ((up - 0.85) / 0.17) ** 2))
    return 10.6 + 9.4 * (1 - up / 0.85) ** 2.6


def great_bell():
    """The bell of Hearthrow, on a frame of beams. Its clapper is wrapped in a coat."""
    timber, bronze, edge = oak(), material("bronze", (0.34, 0.19, 0.095), 0.4), gilt()
    for x in (-27, 27):
        for y in (2, 26):
            box(timber, (5, 5, 46), (x, y, 23), bevel=0.8)
        box(timber, (6, 32, 5), (x, 14, 46), bevel=0.8)
    box(timber, (62, 6, 6), (0, 14, 50), bevel=0.8)
    # From the lip, which is wide, over the waist to the shoulder.
    for low, high, name in ((0, 1, bronze), (1, 2, edge), (2, 14, bronze), (14, 15, edge), (15, 20, bronze)):
        for step in range(low, high):
            a, b = bell_wide(step / 20), bell_wide((step + 1) / 20)
            cone(name, a, b, 1.75, (0, 14, 10 + step * 1.7), sides=48)
    cone(timber, 3, 3, 6, (0, 14, 43), sides=12)
    for x, z, r in ((0, 6.0, 5.6), (-3, 4.0, 4.4), (3.4, 3.6, 4.2)):
        lump(wool(), (r, r * 0.9, r * 0.9), (x, 9, z), 0.04, int(z), 3)
    lump(snow(), (24, 4, 2), (0, 14, 53.4), 0.05, 2)


def ice_mirror():
    """A tall mirror of ice without a frame, two cells wide."""
    facets(cone(ice(1), 17, 15, 5, (0, 8, 0), (0, 0, 22), sides=8))
    box(ice(1), (25, 4, 40), (0, 8, 24), bevel=1.0)
    box(ice(4), (21, 1.4, 35), (0, 5.4, 24.5), bevel=0.5)
    box(ice(3), (10, 1, 32), (3, 4.6, 24.5), (0, 0, 0), bevel=0)
    for x, high in ((-15, 30), (15, 36), (-10, 52), (10, 48), (0, 58)):
        facets(cone(ice(2), 3.6, 0.3, high, (x, 11, 2), (0, 0, 14), sides=6))


def lift():
    """A platform on four chains."""
    timber, iron = oak(), material("chain", (0.10, 0.12, 0.20), 0.5)
    for i in range(6):
        box(timber, (5.0, 34, 3), (i * 5.2 - 13, 17, 3), bevel=0.4)
    for y in (1, 33):
        box(iron, (33, 2.4, 3), (0, y, 5), bevel=0.4)
    for x in (-15, 15):
        for y in (1, 33):
            for link in range(9):
                box(iron, (2.0 if link % 2 else 0.9, 1.4, 4.4), (x, y, 7 + link * 3.8), bevel=0.3)


def winch():
    """What the lift hangs on: a drum with a rope, and a crank."""
    timber, cord = oak(), material("rope", (0.62, 0.42, 0.22), 0.9)
    for x in (-7, 7):
        box(timber, (3, 9, 17), (x, 6, 8.5), bevel=0.6)
    cone(cord, 5.4, 5.4, 11, (-5.5, 6, 13), (0, 90, 0), sides=18)
    cone(material("chain", (0.10, 0.12, 0.20), 0.5), 1.2, 1.2, 5, (8, 6, 13), (0, 90, 0), sides=8)
    box(timber, (2, 2, 9), (12.6, 6, 16), bevel=0.4)


def small_bed():
    """A bed for somebody small, with a grey blanket, and a coat over it."""
    timber = oak()
    box(timber, (15, 46, 5), (0, 23, 4), bevel=0.6)
    box(timber, (15.6, 3, 16), (0, 46, 8), bevel=0.6)
    box(linen(), (13, 10, 4), (0, 39, 8), bevel=1.6)
    box(material("cloth", CLOTH, 0.95), (14.4, 31, 5), (0, 17, 7), bevel=1.6)
    box(material("coat", (0.075, 0.085, 0.150), 0.95), (12, 16, 2.4), (1, 12, 10.4), (0, 0, 8), bevel=1.0)


def coat_pegs():
    """Two cells of a board with pegs, on which coats hang."""
    box(oak(), (36, 2, 3), (0, -1, 31), bevel=0.5)
    for i, x in enumerate((-12, -4, 4, 12)):
        look = material(f"coat{i % 2}", ((0.075, 0.085, 0.150), (0.120, 0.135, 0.210))[i % 2], 0.95)
        lump(look, (3.6, 2.2, 3.4), (x, -2.4, 28), 0.05, i)
        cone(look, 4.4, 3.2, 17 - i % 2 * 4, (x, -2.4, 11 + i % 2 * 4), sides=12)


# ---- The gallery ----

def stand(lit):
    """A post with a lantern under glass, a label, and a blanket around its foot."""
    timber = oak()
    cone(timber, 7.4, 6.0, 4, (0, 6, 0), sides=20)
    cone(timber, 3.0, 2.6, 11, (0, 6, 4), sides=14)
    cone(gilt(), 7.4, 7.4, 2.4, (0, 6, 15), sides=28)
    # Behind the glass it is dark, so that the flame is seen.
    cone(material("soot", (0.10, 0.012, 0.020) if lit else ICE[0]), 5.6, 5.6, 19, (0, 7, 16), sides=24)
    if lit:
        flare = material("flare", (1.0, 0.34, 0.035), 0.4)
        lump(flare, (3.9, 2.4, 4.4), (0, 1.4, 22.4), detail=4)
        cone(flare, 3.4, 0.2, 9, (0, 1.4, 24), sides=16)
        lump(material("core", (1.0, 0.88, 0.50), 0.4), (2.0, 1.2, 3.4), (0, -0.8, 21.8), detail=3)
    for angle in (35, 145, 215, 325):
        x, y = 6.4 * math.cos(math.radians(angle)), 6 + 6.4 * math.sin(math.radians(angle))
        box(gilt(), (1.1, 1.1, 19), (x, y, 26), bevel=0)
    cone(gilt(), 7.6, 3.4, 3.4, (0, 6, 35), sides=28)
    cone(gilt(), 1.8, 1.8, 3, (0, 6, 38), sides=12)
    # A blanket has been laid around each, so that it is not cold.
    if lit:
        for i in range(8):
            angle = math.tau * i / 8
            lump(wool(), (4.2, 3.6, 2.8), (7.4 * math.cos(angle), 6 + 6.4 * math.sin(angle), 2.2), 0.06, i, 2)
    box(linen(), (8.4, 1.0, 4.6), (0, -1.0, 9.6), bevel=0.2)
    box(material("dark", DARK), (5.4, 0.6, 0.9), (0, -1.8, 10.0), bevel=0)


def flame_stand():
    stand(True)


def empty_stand():
    stand(False)


def warm_floor():
    """The floor of the gallery: planks, which are nowhere else in the tower."""
    box(material("gap", (0.05, 0.022, 0.018)), (240, 400, 1), (0, 0, -3), bevel=0)
    for row in range(-10, 10):
        for column in range(-3, 4):
            tone = 0.8 + 0.2 * ((row * 5 + column * 3) % 4) / 3
            look = material(f"plank{tone:.2f}", tuple(c * tone for c in (0.40, 0.20, 0.095)), 0.7)
            box(look, (31.2, 8 * DEEP - 0.9, 4), (column * 32 + 16 + row % 4 * 8, (row + 0.5) * 8 * DEEP, -2), bevel=0.4)


def runner():
    """The carpet to the door; it repeats after 16."""
    box(wool(), (32, 400, 2), (0, 0, 0), bevel=0)
    for side in (-1, 1):
        box(gilt(), (1.6, 400, 2.4), (side * 12.6, 0, 0.2), bevel=0)


def ledger_desk():
    """Mister Vail's desk: books, a pen, and a pipe rack."""
    timber = oak()
    box(timber, (32, 15, 3), (0, 8, 15), bevel=0.6)
    for x in (-13, 13):
        box(timber, (6, 13, 14), (x, 8, 7), bevel=0.6)
    for x, y, look, high in ((-9, 9, wool(), 4), (-9, 9, linen(), 1.4), (10, 10, wool(), 7)):
        box(look, (9, 9, high), (x, y, 16.5 + high / 2), bevel=0.4)
    for side in (-1, 1):
        box(linen(), (5.4, 7.6, 1.2), (1.4 + side * 2.7, 6, 17.6), (0, side * -8, 0), bevel=0.2)


def plain_door():
    """A door of wood in the ice, two cells wide. It has a handle and no lock."""
    timber, dark = material("warm oak", (0.36, 0.17, 0.075), 0.7), material("dark", DARK)
    box(ice(4), (38, 5, 44), (0, 1, 22), bevel=1.2)
    box(dark, (30, 5, 40), (0, 0, 20), bevel=0)
    for i in range(6):
        box(timber, (4.5, 2, 38), (i * 4.7 - 11.75, -2.8, 19.4), bevel=0.4)
    for z in (9, 30):
        box(gilt(), (28, 1.2, 2.2), (0, -4.0, z), bevel=0.2)
    lump(gilt(), (1.9, 1.6, 1.9), (9.4, -5.0, 19), detail=3)


# ---- The top ----

ASH = ((0.115, 0.115, 0.150), (0.235, 0.230, 0.275), (0.420, 0.410, 0.450))


def ash(tone):
    return material(f"ash{tone}", ASH[tone], 0.9)


def loft(look, rings, folds=0.0, sides=40):
    """A smooth body through rings: the middle of each, and its half axes along y and z. The last
    rings close it. `folds` presses creases into it that run along."""
    mesh = bmesh.new()
    made = []
    for x, y, z, ry, rz in rings:
        ring = []
        for i in range(sides):
            angle = math.tau * i / sides
            part = 1 + folds * math.sin(angle * 9 + x * 0.05)
            ring.append(mesh.verts.new([v / UNIT for v in (x, y + ry * part * math.cos(angle), z + rz * part * math.sin(angle))]))
        made.append(ring)
    for one, two in zip(made, made[1:]):
        for i in range(sides):
            j = (i + 1) % sides
            mesh.faces.new((one[i], one[j], two[j], two[i]))
    mesh.faces.new(made[0])
    mesh.faces.new(made[-1])
    bmesh.ops.recalc_face_normals(mesh, faces=mesh.faces)
    return finish(mesh, look, smooth=True)


def curve(points, steps=8):
    """Rings between some rings, on a smooth way through all of them."""
    out = []
    for i in range(len(points) - 1):
        four = [points[max(0, i - 1)], points[i], points[i + 1], points[min(len(points) - 1, i + 2)]]
        for step in range(steps):
            t = step / steps
            out.append(tuple(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t ** 2 + (3 * b - a - 3 * c + d) * t ** 3)
                             for a, b, c, d in zip(*four)))
    return [*out, points[-1]]


def lender():
    """Someone as large as a house, who lies on her side and sleeps, grey like a hearth in the
    morning. She is a star and not a woman: a face, an arm, and the rest is ash that has settled."""
    chance = random.Random(3)
    # Shoulder, waist, hip, knees and feet under one long gown.
    loft(ash(1), curve([(-44, 30, 12, 3, 3), (-34, 30, 15, 19, 21), (-18, 31, 16, 23, 28), (6, 33, 11, 20, 21), (30, 33, 14, 24, 28),
                        (54, 29, 11, 23, 22), (78, 29, 8, 17, 14), (98, 31, 5, 11, 8), (108, 32, 4, 2, 2)]), 0.022)
    # Hair flows from the head over the back and along the ground behind her.
    for i in range(7):
        rise = i * 1.5
        loft(ash(0), curve([(-66 + i * 3, 34 + i, 32 + rise, 4, 4), (-44 + i * 4, 46, 34 + rise, 6, 6), (-16 + i * 5, 52, 26 + rise, 6, 5),
                            (14 + i * 7, 54, 21 + rise * 0.6, 5, 4), (44 + i * 6, 56, 14 + i, 1, 1)]), sides=16)
    # One arm under the head, the other laid before her.
    loft(ash(1), curve([(-22, 16, 14, 9, 9), (-40, 9, 9, 8, 7.4), (-62, 8, 6, 7, 6), (-76, 11, 5, 6, 5), (-83, 13, 4, 1, 1)]), sides=24)
    loft(ash(2), curve([(-14, 12, 22, 9, 9), (-2, 3, 13, 7.4, 7), (-16, -3, 6, 6, 5), (-36, -5, 5, 5, 4), (-41, -5, 5, 1, 1)]), sides=24)
    # The head, and hair that falls over the brow.
    lump(ash(2), (18, 15, 17), (-54, 18, 27), detail=5)
    loft(ash(0), curve([(-76, 24, 16, 4, 5), (-73, 27, 28, 11, 11), (-62, 27, 37, 15, 10), (-46, 26, 38, 15, 9), (-35, 26, 30, 11, 10), (-32, 27, 20, 4, 5)]), 0.03, 24)
    for x in (-61.0, -46.5):
        # Two lids, long and shut.
        for i in range(9):
            part = (i - 4) / 4
            lump(ash(0), (1.0, 1.0, 0.85), (x + part * 4.6, 3.6 + abs(part) * 0.8 + abs(x + 54) * 0.06, 25.4 + part ** 2 * 1.9), detail=2)
    lump(ash(2), (1.3, 1.3, 2.2), (-53.8, 3.4, 20.6), detail=3)
    lump(ash(0), (2.6, 0.9, 0.7), (-53.8, 4.0, 15.4), detail=2)
    # What has not quite gone out.
    for _ in range(9):
        lump(material("cinder", (0.60, 0.12, 0.05), 0.9), (1.0, 1.0, 0.8), (chance.uniform(-6, 84), chance.uniform(7, 9), chance.uniform(6, 13)), 0, 1, 1)


def great_hand():
    """Her hand, which lies open at the end of that arm. Somebody is small enough to hold one
    finger of it."""
    palm = [(27, 10, 5, 1, 1), (25, 10, 5, 4.6, 4.2), (16, 9, 5.4, 6.4, 5), (6, 8.6, 6, 9.4, 5.4), (-4, 8.6, 5.4, 8.6, 4.4), (-7, 8.6, 5, 5, 3)]
    loft(ash(2), curve(palm), sides=24)
    for y, long, high in ((1.4, 13, 2.2), (6.2, 17, 3.4), (11.0, 16, 3.0), (15.6, 11, 1.6)):
        finger = [(-2, y, 5, 2.4, 2.4), (-6 - long * 0.4, y - 0.6, 5 + high, 2.5, 2.4), (-6 - long, y - 0.4, 4.6, 2.0, 1.9), (-8 - long, y, 4, 0.6, 0.6)]
        loft(ash(2), curve(finger), sides=14)
    loft(ash(2), curve([(10, 1, 5, 3, 3), (3, -4.6, 6.4, 2.8, 2.6), (-5, -7, 5, 2.2, 2.0), (-7, -7.4, 4.4, 0.6, 0.6)]), sides=14)


def low_table():
    """Three cells of a table of ice, on which a book lies, and nothing else."""
    box(ice(4), (46, 15, 3), (0, 8, 12), bevel=0.8)
    for x in (-17, 17):
        facets(cone(ice(2), 5, 4, 11, (x, 8, 0), (0, 0, 20), sides=6))
    for side in (-1, 1):
        box(linen(), (6.6, 9, 1.4), (-10 + side * 3.3, 7, 14.6), (0, side * -7, 0), bevel=0.2)


COLD_CITY = dict(tiles0=(0.36, 0.55, 0.80), tiles1=(0.24, 0.42, 0.70), glow=DARK, bloom=SNOW, leaves=SNOW,
                 plaster=(0.20, 0.28, 0.44), timber=(0.055, 0.085, 0.180), door=(0.075, 0.110, 0.220), stone=(0.16, 0.22, 0.36),
                 hinge=DARK, brass=(0.30, 0.42, 0.62))
UNLIT = dict(coal=(0.06, 0.07, 0.11), ember=(0.13, 0.16, 0.24), stone=(0.20, 0.26, 0.40), edge=(0.36, 0.46, 0.64))

THINGS = {
    **{make.__name__: make for make in (still_man, still_woman, still_child, still_old, feast, spire_gate, ice_pillar, great_bell,
                                        ice_mirror, lift, winch, small_bed, coat_pegs, flame_stand, empty_stand, ledger_desk,
                                        plain_door, lender, great_hand, low_table)},
    "still_house": recolored(yard.house, **COLD_CITY),
    "still_brazier": recolored(yard.brazier, **UNLIT),
    "still_well": recolored(yard.well, tiles0=(0.36, 0.55, 0.80), stone=(0.20, 0.26, 0.40), rail=(0.075, 0.110, 0.220),
                            rope=(0.20, 0.28, 0.44), timber=(0.055, 0.085, 0.180)),
}
SURFACES = {make.__name__: make for make in (ice_wall, ice_edge, ice_floor, smooth_floor, ice_steps, warm_floor)}
SURFACES["long_carpet"] = runner
