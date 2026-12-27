"""The camp in the woods, whose light is its fire, and the land behind the title, for
Blender's Python: see `stagecraft.py`."""

import functools

import bpy
import numpy as np

from land import mount
from solids import UNIT, box, cone, lump, material, wedge
from space import HORIZON
from stagecraft import HEIGHT, UP, WIDTH, Stamp, bush, ground, paint, ramp, rolling, sky, south, sprinkle
from vistas import trunk
from yard import tuft

# The row where the clearing ends, and the middle of the fire, over which the game shows
# its flames.
EDGE, FIRE = 128, (128, 183)


def dim(sun, air):
    """Leaves a part of the light of the day, which is that of the moon."""
    lamp = bpy.data.objects["sun"].data
    lamp.energy, lamp.color = lamp.energy * sun, (0.55, 0.72, 1.0)
    bpy.context.scene.world.node_tree.nodes["Background"].inputs["Strength"].default_value *= air


def firelight():
    lamp = bpy.data.objects.new("fire", bpy.data.lights.new("fire", "POINT"))
    lamp.data.energy, lamp.data.color, lamp.data.shadow_soft_size = 1500, (1.0, 0.74, 0.42), 0.35
    lamp.location = (FIRE[0] / UNIT, -south(FIRE[1]) / UNIT, 48 / UNIT)
    bpy.context.collection.objects.link(lamp)


def clearing(x, row):
    """Grass, and bare earth around the fire."""
    wide, small = rolling(x, row, 23, 3, 9), rolling(x, row, 24, 10, 24)
    away = np.hypot(x - FIRE[0], (row - FIRE[1] - 2) * 2.1) + 7 * wide + 4 * small
    bare = (1 / (1 + np.exp((away - 45) / 2.4)))[..., None]
    grass = np.array((0.10, 0.27, 0.05)) * (1 + 0.24 * wide + 0.28 * small)[..., None]
    earth = np.array((0.46, 0.28, 0.14)) * (1 + 0.12 * small)[..., None]
    return 1.4 * wide + 1.2 * small, grass * (1 - bare) + earth * bare


def log():
    """A trunk to sit on, 44 pixels long; its right end is cut."""
    look, cut = material("log", (0.27, 0.13, 0.06), 0.9), material("cut", (0.68, 0.44, 0.22), 0.9)
    cone(look, 5.4, 5.4, 42, (-21, 0, 5), (0, 90, 0), sides=20)
    for i in range(3):
        cone(look, 1.0, 1.0, 42, (-21, -4.6 + i * 1.6, 5.4 + i * 1.9), (0, 90, 0), sides=8)
    cone(cut, 4.6, 4.6, 1, (20.6, 0, 5), (0, 90, 0), sides=20)
    cone(look, 2.2, 2.2, 1.2, (20.8, 0, 5), (0, 90, 0), sides=16)


def tent():
    """A tent of canvas with its opening to the west."""
    canvas, dark = material("canvas", (0.68, 0.46, 0.25), 0.9), material("dark", (0.012, 0.012, 0.02), 1.0)
    wedge(canvas, 48, 52, 41, (0, 0, 0))
    box(dark, (1, 22, 27), (-24.4, 0, 13.5), top=(1, 0.04), bevel=0)
    cone(material("pole", (0.40, 0.21, 0.09)), 1.3, 1.3, 56, (-28, 0, 41.4), (0, 90, 0), sides=10)
    for side in (-1, 1):
        # The flaps are thrown back.
        box(canvas, (1.6, 5, 28), (-25.2, side * 10.4, 13.4), (side * 21, 0, 0), top=(1, 0.3), bevel=0.4)


def hearth():
    """Sticks in a ring of stones."""
    look, stick = material("ring", (0.40, 0.27, 0.17), 0.9), material("stick", (0.17, 0.08, 0.04), 0.9)
    for i in range(12):
        angle = i / 12 * 2 * np.pi
        lump(look, (3.4, 3.0, 2.8), (17.5 * np.cos(angle), 14.5 * np.sin(angle), 1.2), 0.12, i, 2, smooth=False)
    for turn in (0, 60, 120):
        cone(stick, 1.7, 1.7, 26, (-13 * np.cos(np.radians(turn)), -13 * np.sin(np.radians(turn)), 3), (0, 90, turn), sides=10)


def camp():
    """A clearing between old trees at night."""
    dim(0.10, 0.20)
    sky(lambda x, row: ramp(row / EDGE * 0.8 - 0.2 + 0.12 * rolling(x, row + 70, 41, 1, 5), "n0 n0 n0 g0"), EDGE + 16)
    ground(clearing, EDGE)
    for half, apart, color in ((3.0, 15, (0.10, 0.06, 0.04)), (4.2, 27, (0.18, 0.085, 0.05))):
        far = Stamp(functools.partial(trunk, color, half))
        for i, column in enumerate(range(5, WIDTH, apart)):
            far.put(column + i * 7 % 9, EDGE + half * 1.5 - 4, 1.0, shadow=False)
    low = Stamp(functools.partial(bush, "brush", (0.10, 0.27, 0.05), 3))
    for column in range(0, WIDTH, 9):
        low.put(column, EDGE + 2 + column * 5 % 4, 0.8, shadow=False)
    old = Stamp(functools.partial(trunk, (0.21, 0.10, 0.06)))
    for column, row in ((14, 147), (56, 139), (246, 152)):
        old.put(column, row, 1.1)
    Stamp(tent).put(212, 154, 1.0, 38)
    beam = Stamp(log)
    for column, row in ((82, 190), (181, 192), (142, 221)):
        beam.put(column, row, 1.0)
    Stamp(hearth).put(*FIRE, 1.0)
    firelight()
    sprinkle([Stamp(tuft)], 44, 5, EDGE + 8, 0.8, lambda column, row: np.hypot(column - FIRE[0], (row - FIRE[1]) * 2) > 72)


# ---- The title ----

# The row where the sky ends, and the mountain of the wyrm.
GLOW, WYRM = 150, 150
# Fire that runs down from its top: columns, rows and widths.
RIVERS = (((150, 93, 2.6), (151, 101, 2.0), (147, 110, 1.7), (149, 119, 1.4), (144, 128, 1.1), (142, 140, 0.8)),
          ((148, 111, 1.2), (155, 121, 1.0), (158, 131, 0.8), (163, 140, 0.6)))
# The middle of the rock on which the heroes stand, near its far side.
LEDGE = (120, 200)


def dusk(x, row):
    """Night above, and the glow of the mountain on the horizon."""
    away = np.abs((x - WYRM + WIDTH / 2) % WIDTH - WIDTH / 2) / WIDTH
    return ramp((np.maximum(row, 0) / GLOW) ** 1.5 * (1.06 - away * 0.5), "n0 m1 h0 h1 h2 h3 h4")


def shining(name, radius):
    """A small thing with a light of its own."""
    look = bpy.data.materials.new(f"shine {name}")
    look.use_nodes = True
    surface = look.node_tree.nodes["Principled BSDF"]
    surface.inputs["Base Color"].default_value = (0, 0, 0, 1)
    surface.inputs["Emission Color"].default_value = (*paint(name), 1)
    surface.inputs["Emission Strength"].default_value = 1.0
    lump(look, (radius,) * 3, (0, 0, 0), detail=2)


def seen_at(stamp, column, row, depth, size=1.0):
    """Puts something in the air at a place of the picture; `depth` is the row where it
    would touch the ground."""
    stamp.put(column, depth, size, up=(depth - row) / UP, shadow=False)


def volcano():
    """The mountain of the wyrm, which burns at its top."""
    Stamp(functools.partial(mount, 62, 60, 23, tuple(paint("m1") * 0.9), 2.0, 0.8)).put(WYRM, GLOW + 22, 1.0, shadow=False)
    hot, warm = Stamp(functools.partial(shining, "h4", 1)), Stamp(functools.partial(shining, "h3", 1))
    for river in RIVERS:
        for (ax, ay, a), (bx, by, b) in zip(river, river[1:]):
            for part in np.linspace(0, 1, 12):
                place = ax + (bx - ax) * part, ay + (by - ay) * part, GLOW + 24
                seen_at(warm, *place, a + (b - a) * part)
                seen_at(hot, *place[:2], GLOW + 26, (a + (b - a) * part) * 0.5)
    for column in (146, 150, 154):
        seen_at(hot, column, 93, GLOW + 26, 2.4)
    smoke = Stamp(functools.partial(lump, material("smoke", tuple(paint("m2")), 1.0), (6, 4, 4.4), (0, 0, 0), 0.08, 4))
    for column, row, size in ((153, 86, 0.8), (158, 80, 1.1), (166, 76, 1.4), (176, 71, 1.5), (187, 69, 1.2), (197, 66, 0.8)):
        seen_at(smoke, column, row, GLOW - 60, size)


def pine(tone):
    """A fir that is far away."""
    look = material(f"pine{tone}", tuple(paint(tone)), 0.9)
    for z, r, high in ((2, 6.2, 11), (8, 4.9, 10), (14, 3.5, 10)):
        cone(look, r, 0.4, high, (0, 0, z), sides=9)


def wooded(tone, row, size, seed):
    """A hill with a wood on it, down to the foot of the picture."""
    chance = np.random.default_rng(seed)
    look = material(f"pine{tone}", tuple(paint(tone)), 0.9)
    slab = Stamp(functools.partial(box, look, (WIDTH, 1, 120), (0, 0, -60), bevel=0))
    seen_at(slab, WIDTH / 2, row + 5, row + 46)
    tree = Stamp(functools.partial(pine, tone))
    x = 0.0
    while x < WIDTH:
        line = row + 5 * np.sin(x / WIDTH * np.pi * 4 + seed) + chance.uniform(-1, 2)
        seen_at(tree, x, line + 6, row + 50, size * chance.uniform(0.75, 1.2))
        x += chance.uniform(3, 8) * size


def morning(x, row):
    """The sun is not up yet, and one sees where it will be."""
    away = np.abs((x - 196 + WIDTH / 2) % WIDTH - WIDTH / 2) / WIDTH
    long = rolling(x, row * 3 + 120, 43, 1, 3) * 0.05
    return ramp((np.maximum(row, 0) / GLOW) ** 1.1 * (1.10 - away * 0.62) + long, "w2 w2 w3 w3 h4 fw fw")


def ledge(rock="n0", grass="g2"):
    """The rock on which the heroes stand, with grass on it."""
    look, turf = material("ledge", tuple(paint(rock) * 1.6), 0.95), material("top", tuple(paint(grass) * 0.72), 0.9)
    for i, (z, r) in enumerate(((-9, 63), (-20, 60), (-32, 63), (-45, 66))):
        for k in range(13):
            angle = np.pi * (1 + k / 12)
            lump(look, (11, 9, 9), (r * np.cos(angle), r * 0.72 * np.sin(angle) + 4, z), 0.16, i * 13 + k, 2, smooth=False)
    cone(turf, 64, 66, 5, (0, 0, -5), sides=60).scale.y = 0.72
    for k in range(40):
        angle = 2 * np.pi * k / 40
        lump(turf, (4.6, 3.4, 2.6), (65 * np.cos(angle), 65 * 0.72 * np.sin(angle), -1.6), 0.12, k, 2)


def title():
    """Night falls; far away the stolen fire glows."""
    sky(dusk, GLOW + 20)
    chance = np.random.default_rng(5)
    stars = [Stamp(functools.partial(shining, name, 1)) for name in ("h4", "h2", "h2", "h1")]
    for i in range(52):
        seen_at(stars[i % 4], chance.uniform(0, WIDTH), chance.uniform(0, 80), HORIZON - 180, (0.95, 0.75, 0.6, 0.8)[i % 4])
    volcano()
    small = Stamp(functools.partial(mount, 22, 19, 31, tuple(paint("m2") * 0.9), 2.0, 1.0))
    for column in range(6, WIDTH, 25):
        small.put(column, GLOW + 24 + column % 3, 0.8 + column * 7 % 5 * 0.08, shadow=False)
    for tone, row, size, seed in (("n1", 152, 0.62, 3), ("g1", 165, 0.95, 9), ("g0", 186, 1.4, 17)):
        wooded(tone, row, size, seed)
    rock = Stamp(ledge)
    seen_at(rock, *LEDGE, HEIGHT + 40)


def dawn():
    """The same place on another morning. There is snow on the mountain, and no fire in it."""
    sky(morning, GLOW + 20)
    Stamp(functools.partial(mount, 62, 60, 23, tuple(paint("m2") * 0.9), 0.62, 0.8)).put(WYRM, GLOW + 22, 1.0, shadow=False)
    small = Stamp(functools.partial(mount, 22, 19, 31, tuple(paint("h1") * 0.95), 0.7, 1.0))
    for column in range(6, WIDTH, 25):
        small.put(column, GLOW + 24 + column % 3, 0.8 + column * 7 % 5 * 0.08, shadow=False)
    for tone, row, size, seed in (("g1", 152, 0.62, 3), ("g2", 165, 0.95, 9), ("g1", 186, 1.4, 17)):
        wooded(tone, row, size, seed)
    rock = Stamp(functools.partial(ledge, "t1", "g3"))
    seen_at(rock, *LEDGE, HEIGHT + 40)


SCENES = {make.__name__: make for make in (camp, title, dawn)}
