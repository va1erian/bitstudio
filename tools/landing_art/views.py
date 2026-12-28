"""The large pictures of Hard Landing: the title, and one between two stages each. Every one has a
far part and a near one, which the game moves past each other. For Blender's Python; the origin is
the middle of the ground, 32 pixels above the lower edge."""

import math
import random

import bpy

import flesh
import people
import shapes
from solids import UNIT, box, cone
from stone import Look, blades, linear, plain, rock, rough_look, tube


def sky(colors, low, high, clouds=0.12, size=70.0, far=900.0):
    """A wall of light behind everything, from its lower colour to its upper one."""
    made = Look("sky", 1, 0)
    place = made.place(0)
    split = made.node("ShaderNodeSeparateXYZ")
    made.join(made.node("ShaderNodeNewGeometry").outputs["Position"], split.inputs[0])
    height = made.math("DIVIDE", made.math("SUBTRACT", made.math("MULTIPLY", split.outputs[2], UNIT), low), high - low)
    flat = made.node("ShaderNodeMapping")
    flat.inputs["Scale"].default_value = (0.32, 1, 1.5)
    made.join(place[0], flat.inputs["Vector"])
    wisps = made.math("MULTIPLY", made.math("SUBTRACT", made.noise((flat.outputs[0], place[1]), size, 5), 0.5), clouds * 8)
    color = made.shades(made.math("ADD", height, wisps), colors, 0, 1)
    glow = made.node("ShaderNodeEmission")
    made.join(color, glow.inputs["Color"])
    made.join(glow.outputs[0], made.tree.nodes["Material Output"].inputs["Surface"])
    box(made.made, (3000, 2, 2000), (0, far, 200))


def shine(color, at, radius, strength=1.0):
    """The sun or the moon."""
    cone(plain(f"shine{color}", color, glow=strength), radius, radius, 1, at, (90, 0, 0), 48)


def lamp(color, at, energy):
    data = bpy.data.lights.new("lamp", "POINT")
    data.color, data.energy, data.shadow_soft_size = linear(color), energy, 0.4
    light = bpy.data.objects.new("lamp", data)
    light.location = [part / UNIT for part in at]
    bpy.context.scene.collection.objects.link(light)


def hills(name, colors, y, high, seed, step=60, size=40.0):
    """A row of mountains from one side to the other."""
    chance = random.Random(seed)
    look = rough_look(name, colors, size, bump=0.9, low=0.32, high=0.66)
    for i in range(-14, 15):
        tall = high * chance.uniform(0.55, 1.0)
        rock(look, (step * 1.2, 60, tall), (i * step + chance.uniform(-20, 20), y, -tall * 0.25), seed * 31 + i, 0.45)


def water(colors, y=300.0, wide=1600.0, deep=1000.0, glow=0.0):
    look = rough_look("water", colors, 16, bump=0.8, rough=0.25, low=0.36, high=0.66, glow=glow)
    box(look, (wide, deep, 4), (0, y, -34))


def smoke(at, count, spread, rise, colors, seed=1, start=10.0):
    """A column that leans with the wind."""
    chance = random.Random(seed)
    look = rough_look(f"smoke{seed}", colors, 18, bump=0.9, low=0.3, high=0.7)
    for i in range(count):
        part = i / count
        size = start + spread * part
        rock(look, size * chance.uniform(0.8, 1.2), (at[0] + part * part * rise * 0.5 + chance.uniform(-1, 1) * size * 0.5, at[1] + chance.uniform(-10, 10),
                                                    at[2] + part * rise), seed * 50 + i, 0.4)


def hero(size, at, turn, legs, aim=0, lean=6, about_z=0.0):
    """The hero, larger than in the game; `turn` is degrees from a look to the right, towards us."""
    with shapes.group(shift=(at[0], at[1], at[2]), turn=(0, about_z, turn), size=size):
        with shapes.group(shift=(0, 0, people.WAIST - legs[0])):
            people.legs(legs)
            people.body(aim, 0, 0, lean)


# ---- The title: what came down, and the name of the game ----

def titleview():
    sky(["#ff8a48", "#c8483c", "#6c2c48", "#2c1c3c", "#100c20"], 0, 560, 0.10)
    hills("farhills", ["#2c1830", "#54283c", "#8c4038"], 620, 120, 4, 70)
    water(["#180c20", "#4c2030", "#c05838"])
    shell = rough_look("shell", ["#0c0810", "#30182c", "#643044"], 26, bump=1.0, cracks=30, low=0.3, high=0.7)
    # It lies in the sea like a dead thing, and is not one.
    rock(shell, (190, 90, 120), (60, 460, 0), 7, 0.22)
    for i in range(9):
        angle = math.radians(20 + i * 17)
        foot = (60 + 150 * math.cos(angle), 430, 80 * math.sin(angle))
        tip = (60 + 300 * math.cos(angle), 420, 60 + 200 * math.sin(angle))
        tube(shell, [foot, ((foot[0] + tip[0]) / 2 + 20, 420, (foot[2] + tip[2]) / 2 + 30), tip], 15, 2)
    glow = plain("wound", "#ff6a28", glow=3.0)
    for x, z, size in ((10, 46, 13), (52, 62, 17), (98, 44, 12), (140, 60, 8), (-30, 30, 8)):
        rock(glow, (size, 4, size * 0.7), (x, 372, z), x, 0.2)
    smoke((210, 420, 60), 16, 46, 300, ["#140c18", "#3c2030", "#8c4838"], 2)


def logo():
    steel = rough_look("letters", ["#4c4c54", "#a8a4a0", "#f0e8d8"], 26, bump=0.35, rough=0.32, metal=0.45, low=0.30, high=0.62)
    edge = plain("letteredge", "#b02818", 0.45, 0.2, worn=0.5)
    for words, size, x, z in (("HARD", 54, -26, 44), ("LANDING", 49, 0, 0)):
        for look, thick, deep, y in ((steel, 0.036, 0.10, -8), (edge, 0.085, 0.14, 0)):
            curve = bpy.data.curves.new("words", "FONT")
            curve.body, curve.size, curve.shear, curve.offset = words, size / UNIT, 0.28, thick
            curve.align_x, curve.extrude, curve.bevel_depth, curve.space_character = "CENTER", deep * 4, 0.045, 1.12
            curve.materials.append(look)
            part = bpy.data.objects.new("words", curve)
            bpy.context.collection.objects.link(part)
            part.location = (x / UNIT, y / UNIT, z / UNIT)
            part.rotation_euler = (math.radians(90), 0, 0)
    lamp("#ffd8b0", (-40, -160, 90), 700)
    # What has gone through the letters.
    hole = plain("gap", "#08080a", 0.7)
    for x, z, size in ((-76, 64, 4), (-69, 55, 3), (86, 18, 4), (94, 10, 3), (-54, 14, 3)):
        rock(hole, (size, 2, size), (x, -22, z), int(x), 0.25)


# ---- The way there ----

def dropview():
    sky(["#ffb468", "#e8785c", "#a04c60", "#543458", "#241c40"], -120, 420, 0.10)
    shine("#ffe8b0", (-190, 880, 40), 34, 1.0)
    chance = random.Random(5)
    look = rough_look("cloud", ["#7c4c68", "#c87c74", "#ffc08c"], 30, bump=0.5, low=0.3, high=0.6)
    for i in range(110):
        y = chance.uniform(120, 800)
        size = chance.uniform(22, 60)
        rock(look, (size * 1.5, size, size * 0.55), (chance.uniform(-1, 1) * (260 + y * 0.6), y, -80 + y * 0.05 + chance.uniform(-14, 14)), i, 0.4)


def plane():
    """A transport with four propellers and its ramp open."""
    skin = rough_look("planeskin", ["#20281e", "#4a563c", "#7c8460"], 24, bump=0.25, rough=0.5, metal=0.2, low=0.3, high=0.66)
    dark = plain("gap", "#08080a", 0.7)
    with shapes.group(shift=(10, 40, 26), turn=(6, -5, 24)):
        rock(skin, (118, 25, 25), (0, 0, 0), 1, 0.015, 5)
        box(skin, (120, 46, 40), (-6, 0, -2), bevel=14)
        box(skin, (54, 26, 30), (-92, 0, 12), (0, -14, 0), 8, top=(0.7, 0.6))
        box(dark, (34, 30, 18), (-72, -2, -12), (0, 16, 0), 2)
        box(skin, (44, 30, 3), (-88, 0, -30), (0, -24, 0), 1)
        box(skin, (38, 5, 62), (-104, 0, 50), bevel=2, top=(0.6, 0.6), shift=-16)
        box(skin, (26, 120, 4), (-112, 0, 30), bevel=1.5)
        box(skin, (46, 330, 7), (16, 0, 24), bevel=2.5)
        box(plain("glass", "#e8a860", 0.1, 0.3, glow=0.5), (14, 36, 9), (98, 0, 13), (0, 18, 0), 2)
        for y in (-116, -62, 62, 116):
            rod = plain("spinner", "#b89030", 0.4, worn=0.5)
            box(skin, (50, 14, 15), (32, y, 18), bevel=5)
            cone(rod, 5, 1, 9, (57, y, 18), (0, 90, 0))
            for i in range(4):
                box(dark, (1.4, 4, 48), (60, y, 18), (45 * i + y, 0, 0), 0.4)


def cabinview():
    """Out of the plane's tail, over the coast."""
    sky(["#ffb060", "#e07058", "#904860", "#403058"], -60, 330, 0.12, far=1200)
    hills("farhills", ["#48304c", "#8c5058", "#d88060"], 1000, 120, 8, 90)
    rib = rough_look("rib", ["#0a0a0c", "#241a1c", "#4c3430"], 20, bump=0.3, metal=0.3)
    for i in range(6):
        y = 10 + i * 70
        for side in (-1, 1):
            box(rib, (18, 12, 260), (side * 205, y, 40), bevel=3)
            box(rib, (90, 12, 14), (side * 165, y, 116), (0, side * 38, 0), 3)
            box(rib, (8, 70, 220), (side * 214, y + 36, 40))
        box(rib, (420, 14, 16), (0, y, 136), bevel=3)
    box(rib, (440, 440, 6), (0, 200, 148))
    box(rib, (400, 420, 6), (0, 190, -34))
    for side in (-1, 1):
        tube(plain("strap", "#90642c", 0.8), [(side * 120, 60, 130), (side * 118, 58, 70), (side * 122, 60, 20)], 1.6)
        box(plain("redlamp", "#ff3018", glow=4), (8, 4, 5), (side * 140, 8, 104), bevel=1)


def cabinhero():
    hero(3.3, (-60, -30, -104), 24, people.STAND, 0, 4)
    lamp("#ff4020", (150, -120, 90), 260)
    lamp("#ffc8a0", (-150, -190, 60), 420)


# ---- Between the stages ----

def jungleview():
    sky(["#ffc070", "#d88858", "#7c6c5c", "#38484c"], 0, 420, 0.10)
    shine("#fff0c0", (90, 880, 90), 40, 1.0)
    hills("farhills", ["#4c5450", "#7c7858", "#c09460"], 760, 150, 3, 80)
    stone = rough_look("temple", ["#20241c", "#4c4c34", "#8c7c50"], 22, bump=0.8, cracks=16)
    for i in range(6):
        box(stone, (240 - i * 36, 160 - i * 24, 22), (80, 470, 6 + i * 22), bevel=1)
    box(stone, (54, 40, 40), (80, 470, 144), bevel=1)
    box(plain("doorglow", "#ff5020", glow=3), (18, 4, 24), (80, 448, 140))
    for x in (30, 130):
        box(plain("doorglow", "#ff5020", glow=3), (5, 4, 7), (x, 388, 62))
    leaf = rough_look("crowns", ["#0c1810", "#24402a", "#5c7038"], 9, bump=1.0, low=0.34, high=0.68)
    chance = random.Random(3)
    for i in range(150):
        y = chance.uniform(90, 430)
        size = chance.uniform(16, 34)
        rock(leaf, (size, size, size * 0.7), (chance.uniform(-1, 1) * (190 + y * 0.45), y, -44 + (y - 90) * 0.13 + chance.uniform(-8, 10)), i, 0.5)


def junglehero():
    stone = rough_look("ledge", ["#100e0c", "#3c3424", "#7c6840"], 12, bump=0.9, cracks=14)
    for i, (x, z, size) in enumerate(((-150, -30, 60), (-90, -34, 50), (-30, -46, 44), (30, -66, 40))):
        rock(stone, (size, 40, 34), (x, 0, z), i + 3, 0.3)
    blades(rough_look("blades", ["#142010", "#4c5c28"], 6), -176, 0, -8, -24, 14, 90, 4)
    hero(2.1, (-84, -8, -1), 40, people.STAND, -45, 2)
    palm = rough_look("frond", ["#0c1810", "#2c4420", "#6c7830"], 8)
    for i in range(7):
        angle = math.radians(120 + i * 24)
        tube(palm, [(178, -60, 100), (178 + 50 * math.cos(angle), -60, 104 + 40 * math.sin(angle)),
                    (178 + 96 * math.cos(angle), -66, 70 + 50 * math.sin(angle))], 5, 0.6)


def railview():
    sky(["#4c6090", "#2c3c70", "#181c48", "#0c0c28"], 0, 420, 0.10)
    shine("#f0f4ff", (150, 880, 190), 46, 1.0)
    hills("farhills", ["#101438", "#2c3868", "#6880b0"], 700, 200, 9, 90)
    hills("nearhills", ["#080a20", "#1c2448", "#445888"], 520, 90, 6, 70)
    stone = rough_look("arches", ["#0c0e1c", "#2c3048", "#646c88"], 18, bump=0.7, cracks=10)
    for i in range(-6, 7):
        box(stone, (15, 26, 130), (i * 62, 330, -28), bevel=1, top=(0.8, 0.9))
        cone(stone, 6, 6, 26, (i * 62 + 31, 343, 55), (90, 0, 0), 32)
    box(stone, (900, 30, 16), (0, 330, 66), bevel=1)
    body = rough_look("cars", ["#0a0c14", "#24303c", "#5c6c78"], 14, bump=0.3, metal=0.3)
    light = plain("carlight", "#ffb040", glow=3)
    for i in range(-3, 3):
        x = i * 104 + 30
        box(body, (98, 22, 28), (x, 328, 90), bevel=2)
        for k in range(5):
            box(light, (9, 3, 6), (x - 36 + k * 18, 316, 94))
    box(body, (70, 22, 38), (330, 328, 94), bevel=3)
    smoke((330, 330, 118), 14, 26, 90, ["#1c2038", "#48507c", "#98a4d0"], 5, 8)


def railhero():
    stone = rough_look("ledge", ["#080810", "#24283c", "#5c6484"], 12, bump=0.9, cracks=14)
    for i, (x, z, size) in enumerate(((-160, -20, 56), (-100, -22, 54), (-44, -38, 40), (160, -66, 60))):
        rock(stone, (size, 40, 34), (x, 0, z), i + 13, 0.3)
    hero(2.1, (-92, -10, 6), 12, people.CROUCH, 0, 10)
    lamp("#b8d0ff", (-150, -170, 110), 900)
    pine = rough_look("pine", ["#04060c", "#101c28", "#2c4450"], 6, bump=1.0)
    for x, z in ((168, -50), (134, -76)):
        for i in range(7):
            cone(pine, 30 - i * 4, 4, 26, (x, 10, z + i * 18), sides=11)


def labview():
    metal = rough_look("wall", ["#06100e", "#16302c", "#3c6458"], 24, bump=0.4, metal=0.3)
    box(metal, (1400, 10, 600), (0, 620, 100))
    box(rough_look("wetfloor", ["#08140f", "#1c3a34", "#58907c"], 20, bump=0.3, rough=0.15), (1400, 900, 4), (0, 300, -34))
    glow, thing = plain("fluid", "#58f0a8", glow=1.1), rough_look("thing", ["#04100a", "#143026"], 8)
    for row, y in enumerate((540, 380, 230)):
        for i in range(-4, 5):
            x = i * (150 - row * 6) + row * 40
            cone(metal, 34, 34, 16, (x, y, -32))
            cone(metal, 34, 30, 40, (x, y, 118))
            cone(glow, 26, 26, 136, (x, y, -18))
            # Whoever is in there has too long arms.
            rock(thing, (9, 6, 11), (x + 2, y - 27, 82), i + 5, 0.2)
            rock(thing, (12, 6, 24), (x, y - 27, 50), i, 0.3)
            for side in (-1, 1):
                tube(thing, [(x + side * 10, y - 28, 64), (x + side * 17, y - 29, 36), (x + side * 11, y - 28, 8)], 4, 1.6)
    for i in range(12):
        tube(metal, [(-700, 200 + i * 30, 150 + i % 3 * 9), (0, 200 + i * 30, 140 + i % 3 * 9), (700, 200 + i * 30, 150 + i % 3 * 9)], 5)


def labhero():
    hero(2.7, (-96, -10, -52), 8, people.STAND, 0, 8)
    lamp("#60ffb0", (60, -60, 90), 300)
    skin = flesh.skin()
    # Something has seen them first.
    for i, z in enumerate((112, 92, 70, 46)):
        tube(skin, [(180, -40, z + 10), (140 - i * 5, -46, z + 16), (112 - i * 3, -50, z - 4)], 9 - i, 4)
        flesh.horn((112 - i * 3, -50, z - 4), (98 - i * 3, -54, z - 8), (90 - i * 2, -52, z - 26), 4)
    rock(skin, (40, 30, 70), (190, -36, 80), 4, 0.3)


def nestview():
    skin = rough_look("gullet", ["#0c040a", "#4c1830", "#a84c50"], 26, bump=1.0, rough=0.35, low=0.32, high=0.7)
    for i in range(9):
        y, radius = 60 + i * 95, 210 - i * 13
        for k in range(20):
            angle = math.radians(k * 18 + i * 9)
            rock(skin, (46, 40, 42), (radius * math.cos(angle), y, 46 + radius * 0.74 * math.sin(angle)), i * 20 + k, 0.35)
    box(plain("deep", "#ff7838", glow=1.4), (500, 4, 500), (0, 960, 40))
    bone = flesh.bone()
    for i in range(3):
        y = 150 + i * 190
        for k in range(12):
            angle = math.radians(k * 30 + i * 15)
            out, near = 176 - i * 26, 112 - i * 18
            flesh.horn((out * math.cos(angle), y, 46 + out * 0.72 * math.sin(angle)),
                       ((out + near) / 2 * math.cos(angle), y - 20, 46 + (out + near) * 0.36 * math.sin(angle)),
                       (near * math.cos(angle), y - 6, 46 + near * 0.72 * math.sin(angle)), 9)
    rock(rough_look("shade", ["#0a0408", "#200810"], 20), (70, 30, 80), (0, 880, 10), 3, 0.4)
    lamp("#ff6040", (0, 130, 60), 1500)
    lamp("#c050ff", (0, 420, 90), 1200)
    eye = plain("farseye", "#ffe060", glow=4)
    for x, z, size in ((-26, 40, 9), (22, 44, 10), (-8, 64, 6), (8, 24, 5), (-42, 58, 5), (40, 62, 5)):
        rock(eye, (size, 4, size * 0.8), (x, 840, z), 1, 0.05)


def nesthero():
    ground = rough_look("fleshledge", ["#14060c", "#4c1c28", "#a05048"], 12, bump=1.0, rough=0.35)
    for i in range(9):
        rock(ground, (40, 34, 26), (-176 + i * 44, 0, -36 - abs(i - 3) * 3), i, 0.35)
    hero(1.9, (-46, -10, -14), 62, people.STAND, 0, 6)
    lamp("#ff7030", (-20, 90, 60), 900)
    lamp("#c0e8ff", (-140, -160, 80), 1500)


def dawnview():
    sky(["#fff0b0", "#ffc070", "#e88c78", "#8878a0", "#485890"], -10, 420, 0.10)
    shine("#ffffe8", (-150, 880, 40), 40, 1.2)
    hills("island", ["#40304c", "#705064", "#c08478"], 640, 100, 5, 40)
    water(["#30406c", "#6c74a0", "#ffcc90"], 300, 2400, 1400)
    smoke((70, 600, 50), 26, 74, 330, ["#30283c", "#74586c", "#e0a080"], 3, 26)
    fire = plain("burning", "#ffa030", glow=3)
    for i, (x, size) in enumerate(((40, 18), (74, 30), (112, 20), (140, 11))):
        rock(fire, (size, 8, size * 1.3), (x, 540, 26), i, 0.5)


def dawnhero():
    wood = rough_look("boat", ["#1c1c20", "#4c4c44", "#8c8468"], 18, bump=0.4)
    for i in range(12):
        rock(wood, (20, 16, 15), (-170 + i * 21, -34, -16 - 8 * math.sin(i / 11 * math.pi)), i, 0.06)
        rock(wood, (20, 16, 15), (-170 + i * 21, 34, -12 - 8 * math.sin(i / 11 * math.pi)), i, 0.06)
    box(wood, (30, 34, 34), (-168, 0, 8), bevel=4)
    hero(2.1, (-70, 0, -18), 34, people.STAND, -90, -4)


def build(name, _):
    shapes.PAINT["on"] = True
    globals()[name]()
