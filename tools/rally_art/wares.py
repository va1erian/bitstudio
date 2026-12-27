"""What the items look like. Most is drawn here pixel by pixel, in colours that the cars have too;
what turns as it moves is rendered from the models at the end, which only Blender reads."""

import math

import numpy as np

import signs
from marks import BLACK, BLUE, CLEAR, RED, WHITE, YELLOW

VIOLET, LILAC, BONE = (144, 52, 172, 255), (116, 87, 172, 255), (206, 206, 172, 255)
INKS = {".": CLEAR, "k": BLACK, "w": WHITE, "y": YELLOW, "r": RED, "b": BLUE, "v": VIOLET, "l": LILAC, "o": BONE}

# Lies on the road: a lump with a question mark, and a puddle that shines like oil.
WONDER = ("....kkkkkkkk....", "..kkllllllllkk..", ".kllwwllllllllk.", ".klwwwwwwwwlllk.", "kllwwwllwwwwllvk",
          "klllwlllllwwllvk", "kllllllllwwwllvk", "klllllllwwwlllvk", "kllllllwwwllllvk", "kllllllwwlllvvvk",
          "kllllllllllvvvvk", "klllllvwwvvvvvvk", ".kllvvvwwvvvvvk.", ".kvvvvvvvvvvvvk.", "..kkvvvvvvvvkk..",
          "....kkkkkkkk....")
PUDDLE = ("..................kk....", "......kkkkkk.....kvkk...", "...kkkkkkkkkkkk..kkkk...",
          "..kkvvbbbvvkkkkkkkkk....", ".kkvbwwlbbvvvkkkkkkkkk..", ".kvbwllyylbbvvkkkkkkkkk.",
          "kkvblyyyyllbbvvkkkkkkkk.", "kkvbblyylkkkkkkkkkvvkkk.", "kkkvbbllkkkkkkkvvbbbvkk.",
          ".kkkvvbbkkkkkvvbblylbvk.", "..kkkkvvvkkkvvbblyylbvkk", "...kkkkkkkkkkvvbblwbvkkk",
          ".kk..kkkkkkkkkkvvvvvkkk.", "kvkk....kkkkkkkkkkkkkk..", ".kk........kkkkkkkk.....",
          "........................")
# The items, in the order of `items.rv`, to be seen on a dark field.
ICONS = (
    ("............", "...yyyyyy...", "..yyyyyyyy..", ".yywwyyyyyr.", ".ywwyyyyyyr.", ".yyyyyyyyrr.",
     ".yyyyyyyyrr.", ".yyyyyyyrrr.", "..yyyyrrrr..", "...rrrrrr...", "............", "............"),
    ("............", "............", "....bbbb....", "..bbbbbbbb..", ".bbwwbbbbbb.", ".bwwbbbbbbb.",
     "bbbbbbbbbbbb", "bbbbbbbbwbbb", ".bbbbbbwwbb.", "...bbbbbb...", "............", "............"),
    ("............", "..yyyyyyyy..", "....wwwwww..", "..wwwwww....", "..ooo.......", "..wwwwwwww..",
     ".......ooo..", "....wwwwww..", "..wwwwww....", "..ooo.......", "..yyyyyyyy..", "............"),
    (".....ww.....", ".....ww.....", "..w..ww..w..", "...w.ww.w...", "....bwwb....", "wwwwwwwwwwww",
     "wwwwwwwwwwww", "....bwwb....", "...w.ww.w...", "..w..ww..w..", ".....ww.....", ".....ww....."),
    (".....r......", ".....rr.....", "..r..rrr....", "..rr.rrr....", "..rrrryrr.r.", ".rrryyyrrrr.",
     ".rryyyyyrrr.", ".rryywyyyrr.", ".rryywwyyrr.", "..ryywwyyr..", "...ryyyyr...", "....rrrr...."),
    ("..........ww", ".........wro", "......yy.wo.", ".....yyyyo..", "....yyyyyy..", "...yyyyyyr..",
     "..yyyyyyr...", ".yyyyyyr....", ".yyyyyr.....", ".wyyyr......", "wro.r.......", "ow.........."),
)


def _drawn(rows: tuple[str, ...]) -> np.ndarray:
    return np.array([[INKS[each] for each in row] for row in rows], np.uint8)


def _icon(rows: tuple[str, ...]) -> np.ndarray:
    """An item on a dark disc with a light edge."""
    y, x = np.indices((16, 16)) - 7.5
    away = np.hypot(x, y)
    made = np.zeros((16, 16, 4), np.uint8)
    made[away < 8.2] = BLACK
    thing = np.zeros_like(made)
    thing[2:14, 2:14] = _drawn(rows)
    made[(away >= 6.7) & (away < 7.7)] = BONE
    return np.where(thing[..., 3:] > 0, thing, made)


def pictures() -> dict[str, np.ndarray]:
    return {"wares": np.hstack([_drawn(WONDER), _drawn(PUDDLE)]), "items": np.hstack([_icon(rows) for rows in ICONS])}


# ---- For Blender ----

BALLS, ROLLERS = 4, 8


def ball(turn: int):
    """A lump of clay that rolls east, a quarter of a turn further each time."""
    from solids import lump, material

    clay = material("clay", (0.95, 0.42, 0.02), 0.6)
    dent = material("dent", (0.62, 0.012, 0.02), 0.8)
    lump(clay, (9, 9, 9), (0, 0, 9), 0.05, 3, detail=3)
    for i in range(5):
        angle = math.radians(i * 72 + turn * 72 / BALLS)
        lump(dent, (2.6, 3.4, 2.6), (7.6 * math.cos(angle), (-1) ** i * 3, 9 + 7.6 * math.sin(angle)), detail=2)


def roller():
    """A rolling pin that goes east, and so lies from north to south."""
    from solids import material, wheel

    wood = material("pin", (0.95, 0.52, 0.16), 0.5)
    band = material("bone", (0.90, 0.80, 0.55), 0.5)
    grip = material("grip", (0.62, 0.012, 0.02), 0.4)
    wheel(wood, 7, 20, (0, 0, 7), 1.0)
    for side in (-1, 1):
        wheel(band, 7.2, 1.6, (0, side * 8, 7), 0.2)
        wheel(grip, 2.6, 8, (0, side * 14, 7), 1.0)


def pancake(paint: tuple):
    """What is left of a car for a moment."""
    from solids import box, cone, lump, material

    color = material("paint", paint, 0.3)
    rubber = material("rubber", (0.018, 0.018, 0.022), 0.6)
    glass = material("glass", (0.02, 0.07, 0.13), 0.1)
    white = material("stripe", (0.90, 0.88, 0.80), 0.3)
    cone(color, 12.5, 11.5, 2.4, (0, 0, 0.6), sides=28)
    for x, y in ((-9, -9), (9, -9), (-9, 9), (9, 9)):
        lump(rubber, (4.2, 4.2, 1.1), (x, y, 1.2), detail=2)
    box(glass, (6, 11, 1), (2, 0, 3), bevel=0.4)
    box(white, (9, 3, 1), (-6.5, 0, 3), bevel=0.3)
