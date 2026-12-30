"""The letters and signs that lie over the race, for Blender's Python: thick ones, with a dark
edge around them. A unit is 8 pixels here."""

import math

import bpy

import cars
import route
import tracks
from kit import Model, look
from props import ORANGE, RED, WHITE, YELLOW

DARK = (0.02, 0.015, 0.03)


def _word(model, text, at, size, color, name, edge=0.16, deep=0.25):
    """A word whose middle is at `at`, seen from the south."""
    for look_of, offset, back in ((look(name, color, 0.5), 0.02 * size, 0.0), (look("edge", DARK), 0.02 * size + edge, deep)):
        data = bpy.data.curves.new("word", "FONT")
        data.body, data.size, data.align_x, data.align_y = text, size, "CENTER", "CENTER"
        data.extrude, data.offset = deep, offset
        data.bevel_depth, data.bevel_resolution = (0.05 * size / 2, 2) if not back else (0, 0)
        # Letters of the font stand far apart for so thick ones.
        data.space_character = 1.12
        made = bpy.data.objects.new("word", data)
        bpy.context.collection.objects.link(made)
        made.location, made.rotation_euler = (at[0], back * 2, at[1]), (math.pi / 2, 0, 0)
        for other in bpy.context.selected_objects:
            other.select_set(False)
        bpy.context.view_layer.objects.active = made
        made.select_set(True)
        bpy.ops.object.convert(target="MESH")
        made = bpy.context.object
        made.data.materials.clear()
        made.data.materials.append(look_of)
        model.add(made)


def _sheet(wide, high):
    """A picture of so many pixels."""
    model = Model(high, wide=wide, sheet=True, clear=True)
    model.upright(wide / 8, 0, high / 8)
    model.deep, model.gain = 2.0, 1.35
    return model


def places():
    """1st to 6th, in two columns of 48 by 32 pixels."""
    model = _sheet(96, 96)
    colors = (("gold", YELLOW), ("silver", WHITE), ("bronze", ORANGE), ("low", WHITE), ("low", WHITE), ("low", WHITE))
    for i, (ends, (name, color)) in enumerate(zip(("st", "nd", "rd", "th", "th", "th"), colors)):
        x, z = (i % 2) * 6 - 3, 10 - i // 2 * 4
        _word(model, str(i + 1), (x - 0.9, z), 4.4, color, name)
        _word(model, ends, (x + 1.3, z + 0.55), 1.9, color, name, 0.12)
    return model


def count():
    """3, 2, 1 and GO, of 64 by 48 pixels."""
    model = _sheet(128, 96)
    for i, (text, name, color) in enumerate((("3", "red", RED), ("2", "orange", ORANGE), ("1", "yellow", YELLOW), ("GO!", "go", (0.10, 0.62, 0.10)))):
        _word(model, text, ((i % 2) * 8 - 4, 9 - i // 2 * 6), 6.4 if i < 3 else 4.0, color, name, 0.25, 0.4)
    return model


def logo():
    model = _sheet(208, 96)
    _word(model, "LAWN", (-3.0, 8.6), 6.6, (0.16, 0.62, 0.08), "lawn", 0.32, 0.6)
    _word(model, "RALLY", (2.4, 3.6), 6.6, YELLOW, "rally", 0.32, 0.6)
    # Blades of grass that grow behind it.
    for i in range(40):
        x = i * 0.64 - 12.6
        high = 1.6 + 1.3 * abs(math.sin(i * 2.4))
        model.rod(look("blade", (0.10, 0.36, 0.04)), 0.22, 0.02, high, (x, 1.4, 0), (0, 14 * math.sin(i * 1.7), 0), sides=4, only="fine")
    return model


def _line(text, wide, name, color, size=3.4):
    model = _sheet(wide, 32)
    _word(model, text, (0, 2.0), size, color, name, 0.2)
    return model


def banner():
    """What hangs over the start line; it is cloth and no sign."""
    model = Model(32, wide=128, sheet=True)
    model.box(look("banner", (0.86, 0.84, 0.76), 0.9), (14.4, 0.1, 3.4), (0, 0.3, 1.5), only="fine")
    for i in range(24):
        for row in range(2):
            for low in (0, 2.52):
                if (i + row) % 2:
                    model.box(look("black", DARK), (0.6, 0.1, 0.26), (i * 0.6 - 6.9, 0.22, low + 0.1 + row * 0.26), bevel=0, only="fine")
    _word(model, "LAWN RALLY", (0, 1.52), 1.75, RED, "red", 0.0, 0.05)
    model.upright(14, 0, 3)
    model.deep = 1.2
    return model


def chart(place):
    """The road from above, in a corner of the picture: 3.5 units are a pixel."""
    model = _sheet(64, 48)
    points = route.middle(place.route, 6.0)
    for near, far in zip(points, list(points[1:]) + [points[0]]):
        x, z = (near + far) / 2 / 28
        long = math.hypot(*(far - near)) / 28
        turn = -math.degrees(math.atan2(*(far - near)[::-1]))
        for name, color, wide, back in (("chart", WHITE, 0.30, 0.0), ("edge", DARK, 0.56, 0.4)):
            model.box(look(name, color), (long + 0.12, 0.1, wide), (x, back, z + 3), (0, turn, 0), 0, only="fine")
    x, z = place.route[0][0] / 28, place.route[0][1] / 28 + 3
    model.box(look("red", RED), (0.2, 0.1, 0.62), (x, -0.2, z), only="fine")
    return model


def dots():
    """Where each car is on the chart, of 8 by 8 pixels, in the order of the cars."""
    model = _sheet(48, 8)
    for i, color in enumerate(("red", "black", "white", "yellow", "violet", "blue")):
        x = i - 2.5
        model.lump(look("rim", WHITE if color in ("red", "black") else DARK), (0.44, 0.1, 0.44), (x, 0.3, 0.5), only="fine")
        model.lump(look(f"dot-{color}", cars.PAINTS[color]), (0.32, 0.1, 0.32), (x, 0, 0.5), only="fine")
    return model


def puff():
    """Dust as it spreads and thins out, in four pictures of 16 by 16 pixels."""
    model = _sheet(64, 16)
    dust = look("dust", (0.60, 0.52, 0.40), 0.2)
    for i, (balls, wide, far) in enumerate(((5, 0.50, 0.25), (7, 0.44, 0.45), (8, 0.30, 0.62), (7, 0.16, 0.72))):
        for ball in range(balls):
            way = ball * 2.4 + i
            off = far * (0.55 + 0.45 * (ball % 3) / 2)
            model.lump(dust, (wide, wide, wide), (i * 2 - 3 + math.sin(way) * off, 0, 1 + math.cos(way) * off * 0.8), only="fine")
    return model


def spark():
    """What a wheel throws in a long drift; the game gives it its colour."""
    model = _sheet(8, 8)
    model.lump(look("spark", (1.0, 1.0, 1.0)), (0.36, 0.1, 0.36), (0, 0, 0.5), only="fine")
    return model


MODELS = {**{f"chart_{place.name}": (lambda place=place: chart(place)) for place in tracks.PLACES},
          "puff": puff, "spark": spark, "places": places, "count": count, "logo": logo, "banner": banner, "dots": dots,
          "finish": lambda: _line("FINISH!", 160, "yellow", YELLOW),
          "last_lap": lambda: _line("LAST LAP", 160, "orange", ORANGE, 3.0),
          "wrong_way": lambda: _line("WRONG WAY", 184, "red", RED, 3.0)}
