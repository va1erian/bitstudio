"""The map of the world: ink and two washes on parchment, drawn by numbers. The game says in
`atlas.rv` which places it knows, and copies them from a second map of the same tiles."""

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

import blends
import inks
from areas import WIDTH, write_map
from core import INDEX, NUMBER, blank, grid, grown, noise, paste, save, tiled
from glyphs import letters, tails

WIDE, HIGH = 320, 224
LETTERS, TAILS = letters(), tails()
# A pattern between 0 and 1.
EVEN = (inks.DITHER - inks.DITHER.min()) / np.ptp(inks.DITHER)
# A Super Nintendo shows only the columns from 32 to 288, so all places are there.
OLD_LAND = [(44, 112), (56, 96), (84, 88), (108, 84), (134, 92), (146, 110), (142, 134), (146, 154), (126, 166), (104, 160),
            (84, 164), (62, 156), (40, 140)]
FROST_LAND = [(188, 66), (206, 52), (236, 50), (262, 58), (276, 80), (272, 102), (278, 124), (284, 148), (270, 170), (246, 184),
              (218, 186), (212, 172), (232, 158), (226, 138), (216, 118), (200, 108), (188, 92)]
FAR_NORTH = [(118, 14), (150, 8), (200, 8), (232, 18), (224, 34), (192, 46), (160, 48), (132, 40)]
# Places by their name: where their name begins, in tiles.
NAMES = {
    "Emberfall": (7, 17), "Saltmere": (19, 7), "Brightholm": (22, 13), "Oster": (28, 17), "Low Harbour": (19, 21),
    "Hearthrow": (19, 5), "Old Shrine": (12, 21),
}
CITIES = {"Emberfall": (72, 130), "Saltmere": (212, 68), "Brightholm": (246, 118), "Oster": (258, 148), "Low Harbour": (226, 176)}
HEARTHROW = (164, 40)
ROADS = [
    [(82, 127), (92, 128), (106, 126), (122, 126), (134, 122)], [(92, 128), (96, 140), (94, 154)], [(122, 126), (128, 138), (128, 150)],
    [(194, 92), (202, 88)], [(212, 82), (212, 70)], [(222, 88), (238, 88)],
]

KEY = {"k": "o0", "l": "o1", "m": "o2", "p": "o7", "o": "o5", "r": "r2", "u": "d1", "v": "d2", "b": "b1", "c": "b2"}
CITY = grid("""
.......k........
......krk.......
.....krrrk......
.....kpppk..k...
..k..kpkpk.krk..
.krk.kpppkkrrrk.
krrrkkpppkkpppk.
kpppkpppppkpkpk.
kpkpkppkppkpppkk
kpppkppkppkpppmk
kkkkkkkkkkkkkkkk
.mmmmmmmmmmmmmm.
""", KEY)
MOUNTAIN = grid("""
......k.......
.....kpk......
....kppkk.....
...kpppkmk....
...kppkpmk....
..kppppkmmk...
.kpppkppkmmk..
.kppkppppkmmk.
kppppppkpkmmmk
kpppkppppkommk
""", KEY)
TREE = grid("""
..k..
.kvk.
.kuk.
kvuuk
kuuuk
.kkk.
..l..
""", KEY)
FIR = grid("""
..k..
..k..
.kpk.
.kbk.
kpbbk
kkkkk
..l..
""", KEY)
TOWER = grid("""
....k....
....k....
...kpk...
...kpk...
...kck.k.
.k.kcbkpk
kpkkcbkck
kckpcbkck
kckpcbbck
kcbpcbbck
kkkkkkkkk
""", KEY)
SHRINE = grid("""
...kkk...
.kkpppkk.
kpppppppk
kkkkkkkkk
.kpk.kpk.
.kpk.kpk.
kkkkkkkkk
""", KEY)
CAVE = grid("""
...kkkk..
..kppppk.
.kpkkkkpk
.kpkkkkok
kppkkkkok
kkkkkkkkk
""", KEY)
WAVE = grid(".b...b..\nb.b.b.b.\n...b...b", KEY)
SHIP = grid("""
......k.....
.....kk.....
....kpkk....
...kppkpk...
..kpppkppk..
.kkkkkkkkkk.
......k.....
kkkkkkkkkkkk
.kmmmmmmmmk.
..kkkkkkkk..
b..b.bb..b.b
.bb.b..bb.b.
""", KEY)
WHALE = grid("""
..k.k...........
...k............
...k......k..k..
.kkkkk.....kk...
kcccccckk..kk...
kckccccccckck...
kcccccccccck....
bkkkkkkkkkk.bb.b
..bb...bb..b..b.
""", KEY)
WIND = grid("""
.......k.......
.......k.......
......kpk......
......kpk......
...k..kpk..k...
....kkkpkkk....
....kpkpkpk....
..kkkkkpkkkkk..
kkppppppmmmmmkk
..kkkkkmkkkkk..
....kpkmkpk....
....kkkmkkk....
...k..kmk..k...
......kmk......
......kmk......
.......k.......
.......k.......
""", KEY)


def shape(points, seed):
    """The land inside of some points, with a coast."""
    image = Image.new("L", (WIDE, HIGH))
    ImageDraw.Draw(image).polygon(points, fill=255)
    soft = np.asarray(image.filter(ImageFilter.GaussianBlur(5)), float) / 255
    rough = tiled(noise(320, 20, seed), WIDE, HIGH) + tiled(noise(320, 8, seed + 1), WIDE, HIGH) * 0.6
    return soft + (rough - 0.8) * 0.42 > 0.5


def away(mask, most):
    """How far each dot is from a shape, up to `most`."""
    far = np.full(mask.shape, most)
    near = mask.copy()
    for step in range(most):
        far[near & (far == most)] = step
        near = grown(near, diagonal=step % 2 == 1)
    return far


def wash(out, where, color, part):
    """A thin colour on some of the paper: it covers this part of it, or a part for each dot."""
    blends.wash(out, where, color, part, tiled(EVEN, WIDE, HIGH))


def painted(clean):
    """The map: `clean` is without its stain, and with all names."""
    lands = shape(OLD_LAND, 3), shape(FROST_LAND, 11), shape(FAR_NORTH, 21)
    land = lands[0] | lands[1] | lands[2]
    out = blank(WIDE, HIGH, "o6")
    wash(out, out > 0, "o5", 0.15)
    sea = away(land, 12)
    wash(out, sea < 9, "b2", 0.4)
    blends.wash(out, sea < 5, "b2", 0.75, tiled(1 - EVEN, WIDE, HIGH))
    out[(sea < 3)] = INDEX["b1"]
    paint_land(out, lands)
    for x, y in ((40, 40), (72, 64), (88, 24), (160, 88), (168, 128), (152, 176), (184, 152), (40, 184), (256, 32), (288, 40), (16, 96),
                 (296, 176), (300, 104), (8, 160), (120, 192)):
        paste(out, WAVE, x, y)
    add_marks(out)
    paste(out, WIND, 41, 48)
    if clean:
        paste(out, CITY, HEARTHROW[0] - 8, HEARTHROW[1] - 12)
        for name, (x, y) in NAMES.items():
            write_name(out, name, x * 8, y * 8 + 2)
    else:
        stain(out)
    wear(out)
    return out


def paint_land(out, lands):
    """Grass in the west, snow beyond the sea, and a line of ink around all."""
    inland = [away(~land, 16) for land in lands]
    rows = np.indices(out.shape)[0]
    # A wash dries unevenly.
    uneven = tiled(noise(320, 40, 5), WIDE, HIGH)
    out[lands[0]] = INDEX["o7"]
    wash(out, lands[0] & (inland[0] > 2), "d2", uneven * 1.1 + inland[0] / 40 - 0.1)
    wash(out, lands[0] & (inland[0] > 9), "d1", uneven * 0.7 - 0.25)
    for land, deep in zip(lands[1:], inland[1:]):
        out[land] = INDEX["o7"]
        wash(out, land & (deep < 4), "b2", 0.5)
    # Further to the south the ground is ash and rock.
    wash(out, lands[1] & (inland[1] > 2), "o4", (rows - 116) / 50 * (0.4 + uneven * 0.7))
    for land in lands:
        out[land & (away(~land, 3) < 2)] = INDEX["o0"]


def add_marks(out):
    """Mountains, woods, and what people have built."""
    marks = [(MOUNTAIN, x, y) for x, y in ((92, 104), (104, 100), (98, 109), (110, 107), (132, 110), (122, 105), (268, 74), (232, 66), (244, 72),
                                           (256, 78), (250, 84), (262, 92), (264, 132), (272, 156), (246, 164),
                                           (140, 26), (152, 20), (206, 26), (214, 32))]
    marks += [(TREE, x, y) for x, y in ((58, 144), (64, 148), (70, 145), (54, 138), (84, 154), (112, 142), (118, 146), (112, 150), (134, 134),
                                        (64, 108), (72, 104), (58, 112), (80, 110))]
    marks += [(FIR, x, y) for x, y in ((224, 78), (230, 80), (200, 96), (206, 100), (222, 102), (228, 106), (238, 98), (244, 100),
                                       (258, 108), (264, 112))]
    marks += [(CITY, x, y) for x, y in CITIES.values()]
    marks += [(SHRINE, 128, 158), (CAVE, 137, 122)]
    marks.append((TOWER, 190, 33))
    # Whatever is further to the south stands in front.
    for piece, x, y in sorted(marks, key=lambda mark: mark[2]):
        paste(out, piece, x - piece.shape[1] // 2, y - piece.shape[0])
    lake(out, 212, 88)
    for way in ROADS:
        road(out, way)
    paste(out, SHIP, 60, 188)
    paste(out, WHALE, 272, 200 - 8)


def road(out, points):
    """A dotted line of ink from place to place."""
    walked = 0
    for (x0, y0), (x1, y1) in zip(points, points[1:]):
        steps = int(np.hypot(x1 - x0, y1 - y0))
        for i in range(steps):
            if walked % 4 < 2:
                out[round(y0 + (y1 - y0) * i / steps), round(x0 + (x1 - x0) * i / steps)] = INDEX["o1"]
            walked += 1


def lake(out, x, y):
    """The frozen lake."""
    rows, columns = np.indices(out.shape)
    far = np.hypot((columns - x) / 10, (rows - y) / 4.4)
    out[far < 1] = INDEX["o0"]
    out[far < 0.86] = INDEX["b2"]


def write_name(out, words, x, y):
    """A name in ink, on paper that shines through a little."""
    mask = np.zeros(out.shape, bool)
    for letter in words:
        if letter == " ":
            x += 3
            continue
        rows = [*LETTERS[letter], *TAILS.get(letter, ())]
        drawn = np.array([[dot == "#" for dot in row] for row in rows])
        mask[y : y + drawn.shape[0], x : x + drawn.shape[1]] = drawn
        x += drawn.shape[1] + 1
    out[grown(mask, diagonal=True)] = INDEX["o7"]
    out[mask] = INDEX["o0"]


def stain(out):
    """Somebody has spilt something, on a city."""
    rows, columns = np.indices(out.shape)
    turn = np.arctan2(rows - 32, columns - 168)
    edge = 20 + 2.6 * np.sin(turn * 3 + 1) + 1.8 * np.sin(turn * 7) + 1.2 * np.sin(turn * 11 + 2)
    far = np.hypot((columns - 168) * 0.72, rows - 32) / edge
    uneven = tiled(noise(320, 16, 9), WIDE, HIGH)
    wash(out, far < 1.0, "o3", 0.8 + uneven * 0.3)
    wash(out, far < 1.0, "o2", uneven * 1.2 - 0.1)
    wash(out, far < 0.4, "o1", 0.4)
    # It has dried from the middle, and left its rim.
    out[(far < 1.0) & (far > 0.9)] = INDEX["o2"]
    out[(far < 1.0) & (far > 0.95)] = INDEX["o1"]
    for x, y, r in ((214, 44, 3), (128, 50, 2), (221, 38, 1.5)):
        out[np.hypot(columns - x, rows - y) < r] = INDEX["o2"]


def wear(out):
    """The edges of the parchment are brown, and torn a little."""
    rows, columns = np.indices(out.shape)
    waves = 2 * np.sin(columns / 32 * np.pi * 2) + 1.4 * np.sin(columns / 16 * np.pi * 2 + 1)
    sides = 2 * np.sin(rows / 32 * np.pi * 2) + 1.4 * np.sin(rows / 16 * np.pi * 2 + 1)
    edge = np.minimum(np.minimum(rows, HIGH - 1 - rows) + waves, np.minimum(columns, WIDE - 1 - columns) + sides)
    for within, color, part in ((13, "o5", 0.5), (10, "o4", 0.5), (8, "o4", 1), (6, "o3", 0.6), (4.5, "o2", 1), (3, "o0", 1)):
        wash(out, edge < within, color, part)


def paintings():
    """The map as it is found, and as it was, by the names of their maps."""
    return {"atlas": painted(False), "atlas_clean": painted(True)}


def save_atlas():
    """Both paintings."""
    save_paintings("atlas", paintings())


def save_paintings(name, pictures):
    """Pictures as large as a screen: the tiles of all on one sheet, and a map of each."""
    numbers, cells = {}, {}
    for one, picture in pictures.items():
        cells[one] = {}
        for y, x in np.ndindex(HIGH // 8, WIDE // 8):
            tile = picture[y * 8 : y * 8 + 8, x * 8 : x * 8 + 8].tobytes()
            cells[one][y, x] = numbers.setdefault(tile, len(numbers))
    sheet = blank(WIDTH * 8, -(-len(numbers) // WIDTH) * 8)
    for tile, number in numbers.items():
        y, x = number // WIDTH * 8, number % WIDTH * 8
        sheet[y : y + 8, x : x + 8] = np.frombuffer(tile, NUMBER).reshape(8, 8)
    save(sheet, f"{name}.png")
    for one, where in cells.items():
        write_map(one, name, WIDE // 8, HIGH // 8, where)
    print(f"{name}: {len(numbers)} tiles")


# Two moments of a flame, a cold hearth, and a dot of a line.
PINS = [
    "...k....\n..krk...\n..krrk..\n.krorrk.\n.kroork.\n.krwork.\n.kowwok.\n..kkkk..",
    "....k...\n...krk..\n..krrk..\n.krrork.\n.kroork.\n.krowrk.\n.kowwok.\n..kkkk..",
    "........\n........\n........\n..kkkk..\n.ktTTTk.\n.kTTTTk.\n.kkkkkk.\n........",
    "........\n........\n........\n...kk...\n...kk...\n........\n........\n........",
]
PIN_KEY = {"k": "ink", "r": "red", "o": "ember", "w": "gold", "t": "steel", "T": "iron"}


def pins():
    """The small things that lie on the map."""
    return np.hstack([grid(rows, PIN_KEY) for rows in PINS])


def foam():
    """Two crests of waves that go past a boat."""
    crests = ("........................\n.........wwwww..........\n.....wwwwsssswww........\n..wwwsss......ssww......\n.wss.............sww....\n..................ssw...\n........................\n........................",
              "........................\n........................\n...........wwww.........\n.......wwwwsssswww......\n....wwwsss.....ssww.....\n...ws.............sw....\n........................\n........................")
    return np.hstack([grid(rows, {"w": "white", "s": "steel"}) for rows in crests])


def rings():
    """A ring drawn with a broad pen, and the same a little wider."""
    rows, columns = np.indices((24, 24)) + 0.5
    turn = np.arctan2(rows - 12, columns - 12)
    out = []
    for radius in (8.6, 9.8):
        picture = blank(24, 24)
        thick = 0.7 + 0.5 * np.sin(turn * 1 + 0.8)
        picture[np.abs(np.hypot(columns - 12, (rows - 12) * 1.12) - radius) < thick + 0.35] = INDEX["wine"]
        out.append(picture)
    return np.hstack(out)
