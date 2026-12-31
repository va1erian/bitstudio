"""The pictures of the game: tiles and whole screens from Blender's renders, and what is painted here
dot by dot: faces, flames, letters, signs. All go into `gfx`.
"""

import math
import pathlib
import random
import sys

from PIL import Image, ImageDraw

from shapes import GAME

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
sys.path[:0] = [str(ROOT / "tools/undergrounds_art"), str(ROOT / "tools/emberfall_art"), str(ROOT / "tools/clay")]

from glyphs import letters, tails  # noqa: E402
from preview import few_colours, flame_frames, size_of  # noqa: E402

RENDERS = ROOT / "target/undergrounds/renders"
GFX = GAME / "gfx"
NONE = (0, 0, 0, 0)


def save(picture: Image.Image, name: str, colours: int = 15) -> None:
    """With a palette of at most so many colours, and one that is not seen."""
    clear = picture.convert("RGBA")
    solid = clear.getchannel("A").point(lambda a: 255 if a > 127 else 0)
    flat = Image.new("RGB", clear.size)
    flat.paste(clear.convert("RGB"), mask=solid)
    seen = {dot for dot, a in zip(flat.getdata(), solid.getdata()) if a}
    if len(seen) > colours:
        flat = flat.quantize(colours, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE).convert("RGB")
    out = Image.merge("RGBA", (*flat.split(), solid))
    GFX.mkdir(parents=True, exist_ok=True)
    (out if solid.getextrema()[0] == 0 else flat).save(GFX / f"{name}.png", optimize=True)


# ---- Tiles ----

def tiles() -> dict:
    """The walls and the floor, as large as they are seen."""
    made = {name: few_colours(Image.open(RENDERS / f"textures/{name}.png"), size_of(name)) for name in ("cellar_wall", "cellar_floor", "door")}
    for name, picture in made.items():
        save(picture, name)
    save(cracked(made["cellar_wall"], 3), "cellar_crack")
    rocks = Image.open(RENDERS / "textures/works_wall.png")
    slab = few_colours(rocks.crop((36, 0, rocks.width - 36, rocks.height)), (48, 40))
    save(slab, "slab")
    return made


def darker(dot, by):
    return tuple(int(part * by) for part in dot[:3])


def cracked(picture: Image.Image, seed: int, count: int = 5) -> Image.Image:
    """The same with cracks from its middle to its edges."""
    out, dice = picture.copy(), random.Random(seed)
    for part in range(count):
        x, y = out.width / 2, out.height / 2
        angle = part * 2 * math.pi / count + dice.uniform(-0.4, 0.4)
        while 0 <= x < out.width and 0 <= y < out.height:
            for dx, by in ((0, 0.2), (1, 0.45)):
                at = (min(out.width - 1, int(x) + dx), int(y))
                out.putpixel(at, darker(picture.getpixel(at), by))
            angle += dice.uniform(-0.5, 0.5)
            x, y = x + math.cos(angle), y + math.sin(angle)
    return out


def loose_slab(floor: Image.Image) -> None:
    """A slab that will not hold for long, one cell large."""
    save(cracked(floor.crop((0, 0, 24, 18)).convert("RGB"), 9, 6), "loose")


def leaves(door: Image.Image) -> None:
    """The doors: locked, held by a bolt on the near side, or on the far one, stuck."""
    lock = door.copy()
    draw = ImageDraw.Draw(lock)
    draw.rectangle((18, 13, 29, 27), (250, 196, 70), (120, 70, 24))
    draw.ellipse((22, 16, 25, 20), (60, 32, 20))
    draw.rectangle((23, 19, 24, 24), (60, 32, 20))
    save(lock, "door")
    for name in ("iron_near", "iron_far"):
        plate = Image.new("RGB", (48, 40), (92, 98, 122))
        draw = ImageDraw.Draw(plate)
        for x in range(0, 48, 8):
            draw.line((x, 0, x, 39), (62, 66, 88))
            draw.line((x + 1, 0, x + 1, 39), (126, 132, 158))
        for y in (3, 34):
            draw.rectangle((0, y, 47, y + 3), (70, 74, 98))
            for x in range(4, 48, 8):
                draw.rectangle((x, y + 1, x + 1, y + 2), (176, 182, 204))
        if name == "iron_near":
            # A wheel to open it with.
            draw.ellipse((14, 10, 33, 29), None, (232, 160, 52), 3)
            draw.line((24, 11, 24, 28), (232, 160, 52), 2)
            draw.line((15, 20, 32, 20), (232, 160, 52), 2)
        save(plate, name)
    planks = door.copy()
    draw = ImageDraw.Draw(planks)
    draw.rectangle((0, 0, 47, 39), None, (70, 38, 22))
    draw.line((2, 36, 45, 4), (176, 112, 58), 5)
    draw.line((2, 4, 45, 36), (150, 92, 46), 5)
    save(planks, "planks")


def stair() -> None:
    """Steps that go up into the day, in an arch."""
    picture = Image.new("RGB", (48, 40), (30, 20, 26))
    draw = ImageDraw.Draw(picture)
    for step in range(7):
        inset, y = step * 2, 39 - step * 4
        light = step / 6
        tread = tuple(int(a + (b - a) * light) for a, b in zip((104, 78, 70), (232, 236, 240)))
        draw.rectangle((2 + inset, y - 3, 45 - inset, y), tread)
        draw.line((2 + inset, y, 45 - inset, y), darker(tread, 0.6))
    draw.rectangle((14, 4, 33, 12), (196, 226, 250))
    draw.pieslice((14, -4, 33, 12), 180, 360, (222, 240, 255))
    for side in (0, 1):
        points = [(0, 0), (12, 0), (12, 12), (2, 39), (0, 39)]
        draw.polygon([(47 - x if side else x, y) for x, y in points], (58, 40, 44))
    save(picture, "stair")


# ---- Faces ----

EYE, GLINT = (34, 22, 34), (255, 255, 255)


def features(name: str, skin, blush, brow, eyes=((5, 6), (16, 6)), patch=False, beard=None) -> None:
    """What is on the front of a head: 24 by 16 dots, on the four sides around the nose."""
    picture = Image.new("RGB", (24, 16), skin)
    draw = ImageDraw.Draw(picture)
    if beard:
        draw.rectangle((0, 11, 23, 15), beard)
        draw.rectangle((9, 12, 14, 12), (176, 84, 70))
    for i, (x, y) in enumerate(eyes):
        if patch and i == 1:
            draw.rectangle((x - 1, y - 2, x + 3, y + 3), EYE)
            draw.line((0, 0, x, y), EYE)
            continue
        draw.rectangle((x, y - 1, x + 2, y + 3), EYE)
        draw.rectangle((x, y - 1, x + 1, y), GLINT)
        draw.line((x - 1, y - 4, x + 3, y - 4), brow)
    if blush:
        for x in (2, 19):
            draw.rectangle((x, 11, x + 2, 12), blush)
    save(picture, name)


def faces() -> None:
    skin = (240, 184, 144)
    features("face_hero", skin, (236, 138, 112), (96, 52, 34))
    features("face_bandit", (224, 164, 122), None, (52, 30, 28), patch=True, beard=(52, 34, 34))
    slime = Image.new("RGB", (32, 20), (58, 168, 74))
    draw = ImageDraw.Draw(slime)
    for x, tilt in ((6, 1), (19, -1)):
        draw.ellipse((x, 4, x + 6, 11), (244, 250, 226))
        draw.rectangle((x + 2, 6, x + 4, 10), EYE)
        draw.line((x - 1, 2 if tilt > 0 else 5, x + 7, 5 if tilt > 0 else 2), (22, 78, 40), 2)
    draw.chord((8, 9, 24, 18), 0, 180, (24, 52, 38))
    for x in (12, 18):
        draw.rectangle((x, 14, x + 1, 15), (255, 255, 240))
    save(slime, "face_slime")
    stove = Image.new("RGB", (32, 32), (60, 60, 78))
    draw = ImageDraw.Draw(stove)
    draw.rectangle((1, 1, 30, 30), None, (104, 106, 130), 2)
    draw.rectangle((5, 6, 26, 25), (40, 20, 22))
    for x in (6, 13, 20):
        draw.rectangle((x, 8, x + 4, 24), (244, 116, 28))
        draw.rectangle((x + 1, 12, x + 3, 24), (255, 196, 70))
        draw.rectangle((x + 2, 17, x + 2, 24), (255, 246, 190))
    save(stove, "face_stove")
    dial = Image.new("RGB", (24, 24), (176, 108, 50))
    draw = ImageDraw.Draw(dial)
    draw.ellipse((1, 1, 22, 22), (250, 240, 208), (120, 66, 30), 2)
    for hour in range(12):
        x, y = 11.5 + 8 * math.sin(hour * math.pi / 6), 11.5 - 8 * math.cos(hour * math.pi / 6)
        dial.putpixel((round(x), round(y)), (90, 50, 34))
    draw.line((11, 12, 11, 6), EYE, 2)
    draw.line((11, 12, 16, 14), (190, 40, 34), 1)
    save(dial, "dial")


# ---- What lies over the scene ----

def font() -> dict:
    """The letters of Emberfall in white, each in a frame of its own, to be tinted. Gives their widths."""
    glyphs, below = letters(), tails()
    sheet = Image.new("RGBA", (16 * 8, 6 * 12), NONE)
    widths = {" ": 3}
    for code in range(33, 127):
        letter = chr(code)
        rows = [*glyphs[letter], *below.get(letter, ())]
        widths[letter] = len(rows[0])
        left, top = (code - 32) % 16 * 8, (code - 32) // 16 * 12
        for y, row in enumerate(rows):
            for x, dot in enumerate(row):
                if dot == "#":
                    sheet.putpixel((left + x, top + y), (255, 255, 255, 255))
    save(sheet, "letters")
    return widths


def signs() -> None:
    """Flames of the lantern, full and empty; a square of white; and the signs of the map."""
    sheet = Image.new("RGBA", (9 * 2, 11), NONE)
    draw = ImageDraw.Draw(sheet)
    for i, (outer, inner) in enumerate((((250, 130, 32), (255, 236, 150)), ((70, 62, 84), (44, 38, 56)))):
        x = i * 9
        draw.polygon([(x + 4, 0), (x + 7, 6), (x + 4, 10), (x + 1, 6)], outer)
        draw.polygon([(x + 4, 4), (x + 5, 7), (x + 4, 9), (x + 3, 7)], inner)
    save(sheet, "wick")
    # Squares of paper and pieces of bars, to be tinted.
    for name, size in (("sheet", (32, 32)), ("small", (8, 8)), ("pip", (4, 5)), ("map_room", (40, 24))):
        save(Image.new("RGB", size, (255, 255, 255)), name)
    marks = ("...##...|..####..|.######.|########|...##...|...##...|...##...|...##...",  # the stair up
             "...##...|...##...|...##...|...##...|########|.######.|..####..|...##...",  # the stair down
             "...##...|..####..|..####..|.##..##.|.##..##.|.######.|..####..|...##...",  # a lamp that was given
             ".####...|##..##..|##..##..|.####...|..##....|..####..|..##....|..####..",  # a key
             "..####..|.#....#.|#...#..#|#...#..#|#...##.#|#......#|.#....#.|..####..",  # the clock
             "...##...|..####..|.######.|########|########|.######.|..####..|...##...",  # who looks at the map
             "########|#......#|#.####.#|#.####.#|#.####.#|#.####.#|#......#|########")  # a Warden
    sheet = Image.new("RGBA", (8 * len(marks), 8), NONE)
    for i, mark in enumerate(marks):
        for y, row in enumerate(mark.split("|")):
            for x, dot in enumerate(row):
                if dot == "#":
                    sheet.putpixel((i * 8 + x, y), (255, 255, 255, 255))
    save(sheet, "marks")
    edge = Image.new("RGBA", (40, 24), NONE)
    ImageDraw.Draw(edge).rectangle((0, 0, 39, 23), None, (255, 255, 255), 2)
    save(edge, "map_edge")
    doors = Image.new("RGBA", (8 * 4, 8), NONE)
    draw = ImageDraw.Draw(doors)
    # Open and shut, to a side and then up or down.
    for box in ((0, 1, 7, 2), (0, 5, 7, 6), (11, 0, 12, 7), (17, 0, 18, 7), (21, 0, 22, 7), (24, 3, 31, 4)):
        draw.rectangle(box, (255, 255, 255))
    save(doors, "map_doors")
    stamp = Image.new("RGBA", (52, 52), NONE)
    draw = ImageDraw.Draw(stamp)
    draw.ellipse((0, 0, 51, 51), (166, 34, 30))
    draw.ellipse((3, 3, 48, 48), None, (236, 218, 176), 1)
    glyphs = letters()
    x = 14
    for letter in "BACK":
        for y, row in enumerate(glyphs[letter]):
            for dx, dot in enumerate(row):
                if dot == "#":
                    stamp.putpixel((x + dx, 22 + y), (236, 218, 176))
        x += len(glyphs[letter][0]) + 1
    save(stamp, "stamp")


def logo() -> None:
    """The name of the game: letters of the font, larger, each row a little darker, with an edge."""
    glyphs, below = letters(), tails()
    made = Image.new("RGBA", (240, 64), NONE)
    for words, size, y, bright in (("Emberfall", 2, 0, (222, 214, 236)), ("Undergrounds", 4, 20, (255, 214, 110))):
        dots, x = [], 0
        for letter in words:
            rows = [*glyphs[letter], *below.get(letter, ())]
            dots += [(x + dx, dy) for dy, row in enumerate(rows) for dx, dot in enumerate(row) if dot == "#"]
            x += len(rows[0]) + 1
        left = (240 - x * size) // 2
        draw = ImageDraw.Draw(made)
        for edge in (True, False):
            for dx, dy in dots:
                a, b, grow = left + dx * size, y + dy * size + 2, 2 if edge else 0
                shade = 1 - max(0, dy - 1) * 0.06
                draw.rectangle((a - grow, b - grow, a + size - 1 + grow, b + size - 1 + grow), (34, 16, 26) if edge else tuple(round(c * shade) for c in bright))
    save(made, "logo")


def boards() -> None:
    """What stands in the room and faces the camera."""
    save(flame_frames(), "flame")
    puff = Image.new("RGBA", (16 * 4, 16), NONE)
    for frame in range(4):
        for y in range(16):
            for x in range(16):
                far = math.hypot(x - 7.5, y - 7.5) + 1.5 * math.sin(x * 1.7 + y * 2.3 + frame)
                if far < 7 - frame and not (frame > 1 and (x + y) % 2):
                    shade = 214 - int(far * 9) - frame * 14
                    puff.putpixel((frame * 16 + x, y), (shade, shade - 12, shade - 26, 255))
    save(puff, "puff")
    star = Image.new("RGBA", (16 * 2, 16), NONE)
    for frame in range(2):
        for y in range(16):
            for x in range(16):
                a, b = abs(x - 7.5), abs(y - 7.5)
                near = min(a, b) * 3 + max(a, b) if frame == 0 else abs(a - b) * 2 + max(a, b)
                if near < 8:
                    star.putpixel((frame * 16 + x, y), (255, 250, 214, 255) if near < 5 else (255, 190, 70, 255))
    save(star, "star")
    coin = Image.new("RGBA", (16 * 4, 16), NONE)
    draw = ImageDraw.Draw(coin)
    for frame, half in enumerate((6, 4, 1, 4)):
        draw.ellipse((frame * 16 + 8 - half, 2, frame * 16 + 7 + half, 14), (252, 200, 62, 255), (160, 92, 26, 255))
        if half > 2:
            draw.line((frame * 16 + 8, 6, frame * 16 + 8, 10), (255, 244, 180, 255), 1)
    save(coin, "coin")
    shadow = Image.new("RGBA", (32, 32), NONE)
    ImageDraw.Draw(shadow).ellipse((0, 0, 31, 31), (0, 0, 0, 255))
    save(shadow, "shade")


def screens() -> None:
    """Whole pictures, in two parts, as a texture has at most 256 dots."""
    for name in ("way_down", "office"):
        whole = Image.open(RENDERS / f"posters/{name}.png").convert("RGB").resize((320, 240), Image.LANCZOS)
        whole = whole.quantize(200, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.FLOYDSTEINBERG).convert("RGB")
        save(whole.crop((0, 0, 256, 240)), f"{name}_left", 200)
        save(whole.crop((256, 0, 320, 240)), f"{name}_right", 200)


def paint() -> None:
    made = tiles()
    loose_slab(made["cellar_floor"])
    leaves(made["door"])
    stair()
    faces()
    signs()
    logo()
    boards()
    screens()
    widths = font()
    numbers = ", ".join(str(widths[chr(code)]) for code in range(32, 127))
    source = f"// How wide each letter of gfx/letters.png is, from the space on: made by tools/undergrounds_game.\n\nlet WIDTHS: [u8; 95] = [{numbers}];\n"
    (GAME / "src/widths.rv").write_text(source, encoding="utf-8")
