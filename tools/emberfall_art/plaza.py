"""The square around the great brazier, for Blender's Python: its paving, and what stands on it.

The slabs are square: seen from above at a slant they are 16 pixels wide and 8 high, and each row
lies half a slab beside the next. Around the brazier they are laid in rings.
"""

import math

import numpy as np

from ground import FINE, lit, mixed, step, waves
from pavement import ACROSS, ROUND, SWATCH, pieces, size
from solids import box, cone, lump, material
from space import CELL, SQUASH
from streets import brass, cloth
from studio import lay_mesh
from yard import LEAVES, stone, wood

SAND, SLAB, PALE = np.array((0.50, 0.29, 0.115)), np.array((0.55, 0.335, 0.155)), np.array((0.74, 0.47, 0.235))
JOINT, GREY, SOOT = np.array((0.27, 0.140, 0.060)), np.array((0.40, 0.37, 0.39)), np.array((0.175, 0.16, 0.22))
BRICK, GRASS = np.array((0.42, 0.075, 0.040)), np.array((0.075, 0.26, 0.042))
# How wide a kerb is, and how far from its cell's border it begins.
KERB, EDGE = 5.0, 1.0


def slabs(x, y):
    """How far each place is from the border of its slab, and whether it is in the slab in the upper
    half of the cell, which is the only one that has the cell for itself."""
    # The joints lie on lines of pixels, and not between two.
    row = np.floor((y + 0.5) / 8)
    along = (x + 0.5 - 8 * (row % 2)) % CELL
    down = y + 0.5 - row * 8
    far = np.minimum(np.minimum(along, CELL - along), np.minimum(down, 8 - down))
    return far, (row == 0) & (x >= 0) & (x < CELL)


def joints(far, wide=1.0):
    """How much of a place is a joint between stones."""
    return np.exp(-((far / wide) ** 2))


def outline(x, y, sides):
    """How far inside of the paving a place is; it has round corners."""
    far = {"w": x, "e": CELL - x, "n": y / SQUASH, "s": (CELL - y) / SQUASH}
    ends = [far[side] for side in sides]
    if not ends:
        return np.full(x.shape, 99.0)
    if len(ends) == 1:
        return ends[0]
    bend = 9.0
    inner = bend - np.hypot(*(np.maximum(0, bend - end) for end in ends[:2]))
    return np.where((ends[0] < bend) & (ends[1] < bend), inner, np.minimum(*ends[:2]))


def paving(x, y, sides, how):
    """The height and the colour of one piece."""
    fine = waves(x, y, 6, 2, 4)
    far, own = slabs(x, y)
    crack = joints(far)
    color = mixed(lit(SLAB, 1 + 0.05 * fine), JOINT, crack)
    if how == "p":
        color = np.where(own[..., None], mixed(lit(PALE, 1 + 0.05 * fine), JOINT, crack), color)
    height = 0.9 * (1 - crack) + 0.12 * fine
    inside = outline(x, y, sides)
    if sides:
        # Long stones of a darker kind; they meet in the middle of each side.
        along = np.where(np.minimum(np.abs(x - CELL / 2), 9) < np.abs(y - CELL / 2), y, x) if len(sides) > 1 else (
            y if sides in "we" else x)
        seam = np.minimum(np.abs(inside - EDGE - KERB), np.abs(along % CELL - CELL / 2))
        crack = joints(seam, 0.8)
        kerb = inside < EDGE + KERB
        color = np.where(kerb[..., None], mixed(lit(GREY, 1 + 0.08 * fine), SOOT, crack), color)
        height = np.where(kerb, 1.6 - 0.8 * crack, height)
    color, height = worn(x, y, how, inside, color, height)
    ground = step((EDGE - inside) / 2 + 0.5 + 0.12 * fine, 9)
    rough = lit(SAND, 1 + 0.10 * fine)
    # The kerb throws a little shade on the sand.
    rough = mixed(rough, JOINT, 0.8 * np.exp(-((inside - EDGE + 0.6) / 0.7) ** 2))
    return height * (1 - ground), mixed(color, rough, ground)


def worn(x, y, how, inside, color, height):
    """What the years have done to a piece."""
    fine = waves(x, y, 12, 1, 3)
    if how == "v":
        # Sand over the kerb and the first slabs.
        away = np.hypot(np.maximum(0, inside) / 1.15, (y - CELL / 2) / 0.95) + 1.6 * fine
        share = step((8.4 - away) / 6 + 0.5, 12)
        return mixed(color, lit(SAND, 1 + 0.10 * fine), share), height * (1 - share)
    if how == "x":
        # Earth in the place of the slab that has the cell for itself, and grass on most of it.
        away = np.maximum(np.abs(x - CELL / 2) / 7.4, np.abs(y - 3.5) / 3.7)
        hole = step((1 - away) * 3 + 0.5, 10)
        color = mixed(color, lit(JOINT * 0.6, 1 + 0.2 * fine), hole)
        away = np.hypot((x - CELL / 2) / 7.6, (y - 3.5) / 4.4) + 0.24 * waves(x, y, 9, 2, 4)
        blades = 0.8 + 0.8 * np.clip(np.sin(math.tau * (x + 0.8 * y) / 4) + fine, -0.6, 1)
        grass = step((1 - away) * 3 + 0.5, 12)
        return mixed(color, lit(GRASS, blades), grass), height + grass * blades
    return color, height


def town_paving():
    """The sheet with all pieces."""
    wide, high = size()
    x, y = np.meshgrid(np.arange(0, wide, 1 / FINE) + 0.5 / FINE, np.arange(0, high, 1 / FINE) + 0.5 / FINE)
    height, color = np.zeros(x.shape), np.zeros((*x.shape, 3)) + SAND
    for n, (sides, how) in enumerate(pieces()):
        left, top = n % ACROSS * SWATCH, n // ACROSS * SWATCH
        here = np.s_[top * 3 // 2 : (top + SWATCH) * 3 // 2, left * 3 // 2 : (left + SWATCH) * 3 // 2]
        height[here], color[here] = paving(x[here] - left - CELL / 2, y[here] - top - CELL / 2, sides, how)
    lay_mesh(x - wide / 2, -(y - high / 2) / SQUASH, height, color)


# The rings around the brazier, from the inner one: how far each reaches, how many stones it has, and
# their colours in turn.
RINGS = ((29, 16, (SOOT * 1.5, SOOT * 1.25)), (41, 24, (PALE, SLAB, BRICK)), (46, 24, (GREY, GREY * 0.9)))


def hearth_round():
    """Rings of worked stone, laid like the rays of a sun, in the paving of the square."""
    wide, high = ROUND
    x, y = np.meshgrid(np.arange(-wide / 2 - 4, wide / 2 + 4, 0.5), np.arange(-high / 2 - 4, high / 2 + 4, 0.5))
    # The middle of the round is that of a slab from north to south, and between two along.
    height, color = paving(x, y + 4, "", "o")
    far, turn = np.hypot(x, y / SQUASH), np.arctan2(y / SQUASH, x) / math.tau
    fine, inner = waves(x, y, 6, 2, 4), 0
    for reach, count, colors in RINGS:
        here = (far >= inner) & (far < reach)
        number = np.floor(turn * count + 0.5)
        beside = (0.5 - np.abs(turn * count - number)) * math.tau * far / count
        crack = joints(np.minimum(beside, np.minimum(far - inner, reach - far)), 0.9)
        tones = np.array(colors)[(np.abs(number) % len(colors)).astype(int)]
        stones = mixed(tones * (1 + 0.05 * fine)[..., None], SOOT * 0.8, crack)
        color = np.where(here[..., None], stones, color)
        height = np.where(here, 1.0 - 0.8 * crack, height)
        inner = reach
    lay_mesh(x, -y / SQUASH, height, color)


# ---- What stands there ----


def timber():
    return material("seat", (0.31, 0.12, 0.045), 0.7)


def bench():
    """A bench whose back is to the north, two cells wide."""
    for x in (-11, 11):
        box(stone(), (4, 11, 7), (x, 6, 3.5), bevel=0.6)
    for y in (2.6, 6.4, 10.2):
        box(timber(), (30, 3.2, 1.8), (0, y, 8), bevel=0.4)
    for z in (12.6, 16.8):
        box(timber(), (30, 1.8, 3.2), (0, 12.4, z), bevel=0.4)
    for x in (-11, 11):
        box(wood(), (2.6, 2, 13), (x, 13.4, 12), bevel=0.4)


def side_bench():
    """A bench without a back, seen from its end. It is two cells long."""
    for y in (6, 34):
        box(stone(), (9, 6, 7), (0, y, 3.5), bevel=0.8)
    for x in (-3.9, 0, 3.9):
        box(timber(), (3.4, 41, 2.2), (x, 20, 8), bevel=0.6)


def planter():
    """Half a barrel with flowers in it."""
    cone(wood(), 6.0, 7.2, 9, (0, 7.4, 0), sides=20)
    for z, r in ((1.4, 6.5), (6.8, 7.3)):
        cone(material("hoop", (0.22, 0.21, 0.27), 0.4, 0.4), r, r, 1.6, (0, 7.4, z), sides=20)
    leaf = [material(f"leaves{i}", tuple(c * k for c in LEAVES), 0.7) for i, k in enumerate((0.55, 1.0))]
    petals = material("bloom", (0.85, 0.09, 0.06)), material("daisy", (0.95, 0.93, 0.85))
    lump(leaf[0], (7.6, 7.6, 5), (0, 7.4, 10), 0.08, 3)
    for i in range(9):
        angle, far = i * 2.4, 6.2 * math.sqrt((i + 0.4) / 9)
        x, y = far * math.cos(angle), 7.0 + far * math.sin(angle)
        lump(leaf[1], (2.6, 2.6, 2.2), (x, y, 13.4 - far * 0.2), 0.1, i, 2)
        lump(petals[i % 3 == 1], (1.9, 1.9, 1.7), (x + 0.4, y - 1.4, 15.6 - far * 0.25), detail=2)


def woodpile():
    """Logs for the fires of the city, two cells wide, between four posts."""
    bark, cut = material("bark", (0.20, 0.085, 0.035)), material("cut", (0.72, 0.47, 0.23), 0.9)
    heart = material("rail", (0.55, 0.32, 0.12), 0.7)
    for row, count in enumerate((5, 4, 5)):
        for i in range(count):
            x, z = (i - (count - 1) / 2) * 5.4, 3 + row * 4.9
            cone(bark, 2.8, 2.8, 15, (x, 15, z), (90, 0, 0), sides=14)
            cone(cut, 2.2, 2.2, 0.6, (x, 0.2, z), (90, 0, 0), sides=14)
            cone(heart, 0.9, 0.9, 0.6, (x, -0.2, z), (90, 0, 0), sides=10)
    for x in (-15, 15):
        box(wood(), (2.4, 2.4, 19), (x, 1.2, 9.5), bevel=0.4)


def standard():
    """The banner of the city on a pole."""
    cone(stone(), 5, 3.4, 4, (0, 2, 0), sides=16)
    cone(wood(), 1.3, 1.1, 50, (0, 2, 3), sides=12)
    lump(brass(), (2, 2, 2.4), (0, 2, 54), detail=2)
    box(wood(), (15, 1.8, 1.8), (0, 0.6, 49), bevel=0.4)
    box(cloth(), (12.6, 1.2, 25), (0, 0, 35.6), bevel=0)
    for side in (-1, 1):
        box(cloth(), (3.8, 1.2, 7), (side * 4.4, 0, 20), bevel=0)
    lump(brass(), (3.2, 1.4, 4.0), (0, -0.8, 33), detail=2)
    cone(brass(), 2.2, 0.2, 8, (0, -0.6, 35.6), sides=12)


THINGS = {"town_bench": bench, "side_bench": side_bench, "planter": planter,
          "woodpile": woodpile, "standard": standard}
SURFACES = {"town_paving": town_paving, "hearth_round": hearth_round}
