"""The six cars, for Blender's Python: toy buggies that head for `y`, on wheels of their own.

They are those of Clay Rally, `tools/rally_art/models.py`, seen from close by for the first
time. So each has its colour and what it carries on its roof.
"""

from kit import Model, look

PAINTS = {"red": (0.72, 0.03, 0.03), "black": (0.05, 0.05, 0.06), "white": (0.86, 0.84, 0.78),
          "yellow": (0.95, 0.50, 0.02), "violet": (0.33, 0.05, 0.55), "blue": (0.03, 0.17, 0.68)}

# How far to the side, ahead and up the wheels are; the program has these numbers as well.
WHEELS = {"side": 0.64, "front": 0.74, "rear": -0.70, "radius": 0.36}


def rubber():
    return look("rubber", (0.022, 0.022, 0.026), 0.8)


def _stripes(model, white):
    """Ada and Diego have them along the roof and the bonnet."""
    for x in (-0.13, 0.13):
        model.box(white, (0.14, 0.62, 0.03), (x, -0.27, 1.06), bevel=0.01, only="fine")
        model.box(white, (0.14, 0.72, 0.16), (x, 0.74, 0.66), (-9, 0, 0), bevel=0.01, only="fine")


def _bull_bar(model, white):
    """Bruno's, with two horns: he is not made to go around anybody."""
    bone = look("bone", (0.90, 0.80, 0.55), 0.5)
    for side in (-1, 1):
        model.rod(bone, 0.11, 0.02, 0.52, (side * 0.26, -0.16, 1.05), (0, side * 62, 0), 4)
    model.box(white, (1.0, 0.1, 0.2), (0, 1.24, 0.62), bevel=0.04)


def _scarf(model, white):
    """Clara's, out of the window and over the roof."""
    wool = look("wool", (0.70, 0.03, 0.04), 0.9)
    model.box(wool, (0.98, 0.26, 0.14), (0, -0.14, 1.08), bevel=0.05)
    model.box(wool, (0.26, 0.9, 0.09), (0.36, -0.72, 1.10), (8, 0, 9), bevel=0.04)


def _gramophone(model, white):
    """Emma's horn, which looks ahead."""
    brass = look("brass", (0.95, 0.52, 0.06), 0.4)
    model.rod(brass, 0.07, 0.40, 0.56, (0, -0.46, 1.10), (-68, 0, 0), 7)
    model.lump(look("throat", (0.10, 0.04, 0.02)), (0.3, 0.05, 0.3), (0, 0.055, 1.31), only="fine")


def _mattress(model, white):
    """Frank's, as one never knows."""
    cloth, seam = look("cloth", (0.86, 0.84, 0.78), 0.9), look("seam", (0.10, 0.30, 0.65), 0.9)
    model.box(cloth, (0.96, 0.98, 0.24), (0, -0.32, 1.15), bevel=0.09)
    for y in (-0.62, -0.32, -0.02):
        model.box(seam, (0.98, 0.09, 0.26), (0, y, 1.15), bevel=0.02, only="fine")


LOADS = {"red": _stripes, "yellow": _stripes, "black": _bull_bar, "white": _scarf, "violet": _gramophone,
         "blue": _mattress}


def body(color: str) -> Model:
    model = Model(128, joined=True)
    paint = look(f"paint-{color}", PAINTS[color], 0.3)
    white = look("stripe", (0.90, 0.88, 0.80), 0.4)
    glass = look("glass", (0.05, 0.14, 0.22), 0.1)
    dark, lamp = rubber(), look("lamp", (1.0, 0.85, 0.45), 0.3)
    model.box(dark, (0.86, 2.0, 0.2), (0, 0, 0.36), bevel=0.05, only="fine")
    model.box(paint, (1.06, 2.36, 0.36), (0, 0, 0.50), bevel=0.12, top=(0.88, 0.94))
    model.box(paint, (0.88, 0.8, 0.18), (0, 0.72, 0.74), bevel=0.07, top=(0.8, 0.72))
    model.box(glass, (0.94, 1.16, 0.38), (0, -0.24, 0.84), bevel=0.06, top=(0.80, 0.66))
    model.box(paint, (0.78, 0.8, 0.08), (0, -0.26, 1.03), bevel=0.05, only="fine")
    for x in (-0.44, 0.44):
        model.box(paint, (0.07, 0.1, 0.4), (x, -0.3, 0.84), (0, -10 if x > 0 else 10, 0), bevel=0.02, only="fine")
    for side in (-1, 1):
        for y in (WHEELS["front"], WHEELS["rear"]):
            # The dark of the wheel arches.
            model.wheel(dark, 0.42, 0.2, (side * 0.47, y, 0.38), only="fine")
        model.lump(lamp, (0.14, 0.08, 0.12), (side * 0.34, 1.15, 0.54), only="fine")
        model.box(look("rear", (0.75, 0.02, 0.02), 0.4), (0.24, 0.06, 0.12), (side * 0.32, -1.16, 0.56), only="fine")
        model.box(dark, (0.06, 0.12, 0.34), (side * 0.32, -1.02, 0.84), bevel=0.01)
    model.box(dark, (0.4, 0.06, 0.1), (0, 1.16, 0.5), only="fine")
    model.box(white, (0.34, 0.05, 0.16), (0, -1.17, 0.52), bevel=0.01, only="fine")
    model.box(paint, (1.24, 0.34, 0.07), (0, -1.04, 1.03), (10, 0, 0), bevel=0.03)
    model.box(white, (1.26, 0.06, 0.08), (0, -1.19, 1.0), (10, 0, 0), bevel=0.01, only="fine")
    LOADS[color](model, white)
    return model


def far(color: str) -> Model:
    """The same from farther away, with its wheels, for few faces."""
    model = body(color)
    model.size = (64, 64)
    model.drop_solids()
    paint = look(f"paint-{color}", PAINTS[color])
    model.box(paint, (1.06, 2.36, 0.44), (0, 0, 0.54), top=(0.88, 0.94), only="few")
    model.box(paint, (0.94, 1.16, 0.38), (0, -0.24, 0.9), top=(0.80, 0.66), only="few")
    if color in ("white", "blue", "violet"):
        model.box(paint, (0.9, 0.9, 0.24), (0, -0.32, 1.17), only="few")
    model.box(paint, (1.24, 0.34, 0.07), (0, -1.04, 1.03), (10, 0, 0), only="few")
    for side in (-1, 1):
        for y in (WHEELS["front"], WHEELS["rear"]):
            model.box(rubber(), (0.3, 0.6, 0.6), (side * WHEELS["side"], y, 0.34), only="few")
            wheel_parts(model, side * WHEELS["side"], y, WHEELS["radius"], "fine")
    return model


def wheel_parts(model, x, y, z, only=None) -> None:
    """A fat tyre with a hub that has spokes, so that one sees it turn."""
    hub = look("hub", (0.80, 0.78, 0.70), 0.4)
    model.wheel(rubber(), WHEELS["radius"], 0.32, (x, y, z), 8, only, bevel=0.07)
    model.wheel(hub, 0.2, 0.34, (x, y, z), only="fine", bevel=0.02)
    for turn in (0, 60, 120):
        model.box(rubber(), (0.37, 0.05, 0.36), (x, y, z), (turn, 0, 0), bevel=0, only="fine")
    for turn in range(0, 360, 30):
        model.box(rubber(), (0.33, 0.07, 0.75), (x, y, z), (turn, 0, 0), bevel=0.01, only="fine")


def wheel() -> Model:
    model = Model(32, smooth=0, wide=64)
    wheel_parts(model, 0, 0, 0)
    return model


MODELS = {f"car_{color}": (lambda color=color: body(color)) for color in PAINTS}
MODELS |= {f"far_{color}": (lambda color=color: far(color)) for color in PAINTS}
MODELS["wheel"] = wheel
# These are lit from below as well, as they turn.
ROUND = {"wheel"}
