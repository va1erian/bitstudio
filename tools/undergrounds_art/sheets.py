"""Puts pictures side by side, and draws the screens that Rivet3D cannot show yet."""

import pathlib
import random

from PIL import Image, ImageDraw

import missions
import preview
import scenes
from glyphs import letters, tails
from solid import Lamp, Light, meshes

INK, PAPER, RED, FADED = (58, 38, 30), (236, 218, 176), (166, 34, 30), (150, 122, 92)
WHITE, GOLD, NIGHT = (250, 246, 236), (255, 206, 92), (16, 14, 26)
GLYPHS, TAILS = letters(), tails()


def grid(pictures: list, columns: int, scale: int = 2, gap: int = 4) -> Image.Image:
    wide, high = pictures[0].width * scale, pictures[0].height * scale
    rows = -(-len(pictures) // columns)
    sheet = Image.new("RGB", (columns * (wide + gap) - gap, rows * (high + gap) - gap), NIGHT)
    for number, picture in enumerate(pictures):
        at = (number % columns * (wide + gap), number // columns * (high + gap))
        sheet.paste(picture.resize((wide, high), Image.NEAREST), at)
    return sheet


def write(picture, x, y, text, color=WHITE, shade=None) -> int:
    """Writes in Emberfall's letters, and gives back where they end."""
    for letter in text:
        if letter == " ":
            x += 3
            continue
        rows = list(GLYPHS[letter]) + list(TAILS.get(letter, ()))
        for down, row in enumerate(rows):
            for along, dot in enumerate(row):
                if dot == "#":
                    if shade:
                        picture.putpixel((x + along + 1, y + down + 1), shade)
                    picture.putpixel((x + along, y + down), color)
        x += len(rows[0]) + 1
    return x


def turn(studio) -> Image.Image:
    """One room on the way in, and after the Turn."""
    plan = scenes.CELLAR_PLAN
    before = (("mercenary", 7.0, 6.6, -20, 1.0), ("bat", 11.4, 8.4, 30, 0.6), ("slime", 12.4, 5.6, 30, 0.7))
    calm, _ = preview.room_picture(studio, "turn_in", plan, scenes.CELLARS, scenes.WARM, before, (8.5, 6.2))
    fallen = plan.replace("#....", "#.:::").replace("o....B...B", "o....B...b").replace("#######Dd########", "###########Dd####")
    late, _ = preview.room_picture(studio, "turn_out", fallen, scenes.CELLARS, scenes.DARK, scenes.TURN_FOLK, (8.5, 6.2),
                                   more=(Lamp((11.6, 1.2, 5.0), (0.9, 0.28, 0.08), 3.5),))
    return grid([calm, late], 2)


def people(studio) -> Image.Image:
    """Who is in the game: people above, and what lives below."""
    # Eight of these models are more than a frame holds: the last ones would lack faces.
    rows = ((("mercenary_stands", 1.3), ("mercenary", 1.3), ("mercenary_strikes", 1.3), ("mercenary_carries", 1.3)),
            (("vail", 1.3), ("bandit", 1.3), ("ranger", 1.3), ("mage", 1.3)),
            (("slime", 0.8), ("bat", 0.75), ("spider", 0.8), ("wolf", 0.8)),
            (("golem", 0.75), ("sweeper", 0.75), ("warden", 0.85)))
    light = Light((0.42, 0.44, 0.58), (0.18, 0.14, 0.20), (0.62, 0.54, 0.44), (-0.5, 0.7, -0.6))
    strips = []
    for number, row in enumerate(rows):
        step = 11.0 / len(row)
        faces, shadows = [], []
        for i, (name, size) in enumerate(row):
            at = ((i + 0.5) * step - 5.5, 0, 0)
            faces += studio.figure(name, at, (-10, 25, -55, 15)[i], size * 1.12)
            shadows.append(studio.cast(at, 0.6 if number < 2 else 0.8))
        folder = preview.project(f"people{number}", studio, [(meshes(shadows, light), 3.0), (meshes(faces, light), 0.0)], [],
                                 preview.above(0, 0.4, pitch=32), extra="    screen.backdrop(color(72, 64, 88));")
        strips.append(preview.shoot(folder).crop((0, 34, 320, 154)))
    return grid(strips, 2)


def machines(studio) -> Image.Image:
    """The same room on the PC and on the PlayStation."""
    pictures = []
    for target in ("pc", "ps1"):
        shot, _ = preview.room_picture(studio, "machines", scenes.ICE_PLAN, scenes.ICE, scenes.COLD,
                                       scenes.ROOMS["ice"][3], (8.5, 5.9), target=target)
        pictures.append(shot)
    other = sum(a != b for a, b in zip(*(list(picture.getdata()) for picture in pictures)))
    print(f"machines: {other} of 76800 pixels differ")
    return grid(pictures, 2)


# ---- Screens that are drawn here, and not by Rivet3D ----

def bar(draw, x, y, wide, part, color):
    draw.rectangle((x, y, x + wide, y + 5), NIGHT, (90, 80, 100))
    draw.rectangle((x + 1, y + 1, x + 1 + round((wide - 2) * part), y + 4), color)


def lights(draw, x, y, full, all_of_them):
    """The flames in the lantern."""
    for i in range(all_of_them):
        at = x + i * 10
        lit = i < full
        draw.polygon([(at + 3, y), (at + 6, y + 6), (at + 3, y + 9), (at, y + 6)], (250, 130, 32) if lit else (54, 48, 66))
        if lit:
            draw.polygon([(at + 3, y + 3), (at + 4, y + 6), (at + 3, y + 8), (at + 2, y + 6)], (255, 236, 150))


def desk(poster: Image.Image) -> Image.Image:
    picture = poster.resize((320, 240), Image.LANCZOS)
    draw = ImageDraw.Draw(picture)
    draw.rectangle((172, 14, 312, 172), PAPER, INK)
    draw.rectangle((175, 17, 309, 169), None, FADED)
    lines = ((22, "CONTRACT No. 7", RED), (38, "To be caught, alive:", INK), (50, "one goat. Answers to", INK), (62, "nothing.", INK),
             (80, "Where: Old Workings, 2", INK), (94, "Pays: 140, and lunch", INK), (112, "Small print:", RED),
             (124, "No lamp below may be", INK), (136, "lit twice.   +40", INK), (154, "A sign   B another one", FADED))
    for y, text, color in lines:
        write(picture, 181, y, text, color)
    draw.rectangle((8, 196, 312, 232), NIGHT, GOLD)
    write(picture, 16, 202, "Vail", GOLD)
    write(picture, 16, 216, "It has eaten the last two contracts. I have made three copies.")
    return picture


def in_play(shot: Image.Image) -> Image.Image:
    picture = shot.copy()
    draw = ImageDraw.Draw(picture)
    bar(draw, 8, 8, 72, 0.7, (208, 48, 44))
    lights(draw, 8, 18, 3, 5)
    write(picture, 228, 8, "The Cellars, 2", WHITE, NIGHT)
    write(picture, 228, 20, "Wanted: a clock", GOLD, NIGHT)
    draw.rectangle((282, 206, 312, 232), NIGHT, GOLD)
    draw.arc((290, 211, 304, 225), 20, 330, (214, 190, 140), 3)
    write(picture, 252, 222, "Hook", WHITE, NIGHT)
    bar(draw, 112, 82, 32, 0.45, GOLD)
    return picture


def receipt() -> Image.Image:
    picture = Image.new("RGB", (320, 240), (40, 26, 22))
    draw = ImageDraw.Draw(picture)
    draw.rectangle((52, 8, 268, 232), PAPER, INK)
    rows = (("RECEIPT", "", RED), ("One goat, alive", "140", INK), ("Small print kept", "40", INK), ("Brought up: a brass bell", "35", INK),
            ("Lamps left burning: 4", "", INK), ("  of 31 on the stairs", "", FADED), ("Broken: a pot (Mrs Flott)", "-2", RED), ("Lunch", "taken", INK))
    for i, (left, right, color) in enumerate(rows):
        y = 20 + i * 18
        write(picture, 64, y, left, color)
        write(picture, 232, y, right, color)
    draw.line((62, 164, 258, 164), INK)
    write(picture, 64, 170, "Together", INK)
    write(picture, 232, 170, "213", INK)
    write(picture, 64, 190, "Received with thanks. V.", FADED)
    draw.ellipse((210, 184, 248, 222), RED)
    write(picture, 219, 199, "BACK", PAPER)
    return picture


KINDS = {"door": "in", "stairs": "", "job": "!", "fight": "", "crossing": "", "riddle": "?", "store": "$", "hearth": "", "guest": ""}


def floor_plan(floor, number, late) -> Image.Image:
    """A floor of a mission as the mercenary draws it."""
    picture = Image.new("RGB", (160, 120), PAPER)
    draw = ImageDraw.Draw(picture)
    place = lambda at: (14 + at[0] * 36, 88 - at[1] * 34)
    ways = floor.ways if not late else floor.ways - floor.fallen
    for way in ways | ({missions.Edge(pair) for pair in zip(floor.outward, floor.outward[1:])} if late else set()):
        (ax, ay), (bx, by) = map(place, way)
        new = late and way not in floor.ways
        draw.line((ax + 12, ay + 10, bx + 12, by + 10), RED if new else INK, 5 if way != floor.lock or late else 9)
        draw.line((ax + 12, ay + 10, bx + 12, by + 10), PAPER if not new else (240, 170, 120), 3)
        if way == floor.lock and not late:
            x, y = (ax + bx) // 2 + 12, (ay + by) // 2 + 10
            draw.rectangle((x - 3, y - 3, x + 3, y + 3), GOLD, INK)
    for at, kind in floor.kinds.items():
        x, y = place(at)
        trodden = late and at in floor.outward
        fill = {"job": (232, 150, 120), "hearth": (255, 206, 120)}.get(kind, (250, 238, 206) if not late or trodden else (206, 186, 148))
        draw.rectangle((x, y, x + 24, y + 20), fill, INK)
        mark = KINDS[kind] if at != floor.key or late else "key"
        write(picture, x + 12 - 2 * len(mark), y + 6, mark, RED if mark in ("!", "key") else INK)
    route = [place(at) for at in (floor.outward if late else floor.inward)]
    draw.line([(x + 12, y + 17) for x, y in route], RED if late else (60, 90, 130), 1)
    write(picture, 6, 3, f"{'Out' if late else 'In'}, floor {number}", RED if late else INK)
    return picture


def mission_map() -> Image.Image:
    """The two floors of one mission, as one goes in and as one comes out."""
    floors = missions.mission(random.Random(12))
    return grid([floor_plan(floor, number + 1, late) for late in (False, True) for number, floor in enumerate(floors)], 2)


def screens(shots: dict, posters: pathlib.Path) -> Image.Image:
    office = Image.open(posters / "office.png").convert("RGB")
    chart = Image.new("RGB", (320, 240), PAPER)
    floors = missions.mission(random.Random(12))
    chart.paste(floor_plan(floors[1], 2, False).resize((320, 240), Image.NEAREST), (0, 0))
    return grid([desk(office), in_play(shots["cellars"]), chart, receipt()], 2)
