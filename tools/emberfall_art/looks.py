"""What people are made of: for each material its colour in linear light, and the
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
}

# What shows even where it covers only a small part of a pixel.
FINE = {"eye": 0.38, "glint": 0.34, "blush": 0.45}
