"""What people, monsters and things are made of: for each material its colour in linear light, and the
four colours of the palette that it is drawn with, from shade to light, and the colour
of the line around it.

`rig.py` numbers the materials in this order, and `develop.py` reads the numbers.
"""

LOOKS = {
    "skin": ((0.95, 0.60, 0.38), "brown tan skin skin", "dark"),
    "blush": ((0.90, 0.36, 0.28), "tan tan tan tan", "dark"),
    "eye": ((0.010, 0.012, 0.05), "ink ink ink ink", "ink"),
    "glint": ((1.0, 1.0, 1.0), "white white white white", "iron"),
    "steel": ((0.66, 0.70, 0.84), "iron steel steel white", "iron"),
    "iron": ((0.20, 0.22, 0.40), "navy iron iron steel", "navy"),
    "white": ((0.95, 0.94, 0.88), "steel white white white", "iron"),
    "gold": ((0.95, 0.60, 0.09), "brown tan gold white", "dark"),
    "blond": ((0.95, 0.62, 0.12), "tan gold gold white", "dark"),
    "straw": ((0.90, 0.60, 0.16), "brown tan gold gold", "dark"),
    "red": ((0.72, 0.045, 0.05), "wine wine red red", "wine"),
    "ginger": ((0.70, 0.13, 0.03), "wine wine red tan", "wine"),
    "blue": ((0.05, 0.18, 0.72), "navy navy blue blue", "navy"),
    "green": ((0.14, 0.50, 0.08), "pine pine green green", "pine"),
    "leather": ((0.30, 0.12, 0.05), "dark dark brown tan", "dark"),
    "wood": ((0.36, 0.16, 0.06), "dark brown tan tan", "dark"),
    "hair": ((0.22, 0.08, 0.035), "dark dark brown tan", "dark"),
    "pages": ((0.40, 0.75, 1.0), "navy blue steel white", "navy"),
    # The beasts of the open land.
    "jelly": ((0.12, 0.60, 0.12), "l1 l2 l2 l3", "l1"),
    "gleam": ((0.80, 1.0, 0.55), "l4 l4 l4 l4", "l2"),
    "night": ((0.30, 0.10, 0.45), "v0 v1 v2 v3", "v0"),
    "web": ((0.16, 0.05, 0.25), "v0 v0 v1 v2", "v0"),
    "fur": ((0.42, 0.36, 0.32), "f0 f1 f2 f3", "f0"),
    "mane": ((0.20, 0.16, 0.18), "f0 f0 f1 f2", "f0"),
    "fang": ((0.95, 0.94, 0.88), "white white white white", "ink"),
    "glare": ((1.0, 0.70, 0.15), "gold gold gold gold", "ink"),
    # Fire, which has its own light.
    "wrath": ((0.40, 0.02, 0.05), "wine wine wine wine", "wine"),
    "blaze": ((0.72, 0.05, 0.05), "red red red red", "wine"),
    "flare": ((0.95, 0.30, 0.03), "ember ember ember ember", "red"),
    "heart": ((1.0, 0.70, 0.15), "gold gold gold gold", "ember"),
    "core": ((1.0, 0.95, 0.85), "white white white white", "gold"),
    # Chests and the gate.
    "plank": ((0.42, 0.20, 0.08), "dark brown brown tan", "dark"),
    "brass": ((0.95, 0.62, 0.12), "brown tan gold white", "dark"),
    # The letters of the title: `title.py` gives them other colours.
    "metal": ((0.95, 0.60, 0.09), "wine red ember gold", "ink"),
    # The golem.
    "rock": ((0.32, 0.22, 0.26), "c1 c2 c4 c5", "c0"),
    "gem": ((0.20, 0.55, 0.85), "k1 k2 k3 white", "k1"),
    "rune": ((0.50, 0.85, 1.0), "k3 k3 k3 k3", "k1"),
    # The wyrm.
    "scale": ((0.62, 0.10, 0.03), "x1 x2 x3 x4", "x0"),
    "plate": ((0.90, 0.62, 0.25), "brown tan gold white", "x0"),
    "wing": ((0.36, 0.03, 0.05), "x0 x1 x1 x2", "x0"),
    "horn": ((0.85, 0.75, 0.55), "brown tan white white", "x0"),
}

# The step between the numbers of two materials in a picture, which has bytes.
STEP = 4

# What shows even where it covers only a small part of a pixel.
FINE = {"eye": 0.38, "glint": 0.34, "blush": 0.45, "fang": 0.40, "glare": 0.40}
