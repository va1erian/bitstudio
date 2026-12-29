"""The letters and marks that stand over the picture, as sprites in the hero's palette."""

import pathlib
import re

import numpy as np

from colors import HERO

GLYPHS = pathlib.Path(__file__).parents[2] / "crates/rivet-assets/src/glyphs.rs"
# From light to dark, line by line, as if they were cut from brass.
SHINE = ("w", "w", "y", "y", "o", "o", "s1")


def _glyphs() -> list[list[int]]:
    """The seven rows of each letter of Rivet's own font."""
    rows = re.findall(r"\[((?:0b[01]{7}(?:, )?){7})\]", GLYPHS.read_text("utf-8"))
    return [[int(part, 2) for part in row.split(", ")] for row in rows]


def letters() -> np.ndarray:
    """The characters from `!` to `Z`, with a shadow."""
    made = []
    for rows in _glyphs()[1:59]:
        picture = np.zeros((8, 8, 4), np.uint8)
        for shift, colors in ((1, ("k",) * 7), (0, SHINE)):
            for y, row in enumerate(rows):
                for x in range(7):
                    if row >> (6 - x) & 1:
                        picture[y + shift, x + shift] = (*HERO[colors[y]], 255)
        made.append(picture)
    return np.hstack(made)


# Life and no life, whoever is left, what a boss has left and has lost, and an arrow.
SIGNS = """
.kkkkkk. .kkkkkk. ..hSSh.. kkkkkkkk kkkkkkkk ....k...
kwnnnnmk kggggggk .hSSSSS. woyooook gggggggg kkkkyk..
knnnnnmk kgkkkkgk rdddrrr. oooooook gkkkkkkg kyyyyyk.
knnnnnmk kgkkkkgk d.SsksS. rrrrrrrk gkkkkkkg kyyyyyyk
knnnnnmk kgkkkkgk ..Sssss. rrrrrrrk gkkkkkkg koooooyk
knnnnnmk kgkkkkgk ...Sss.. ddddddmk gkkkkkkg kooooork
kmmmmmmk kggggggk .nNSsNn. mmmmmmmk gggggggg kkkkrk..
.kkkkkk. .kkkkkk. nNNnnNNn kkkkkkkk kkkkkkkk ....k...
"""
NAMES = {"k": "k", "w": "w", "y": "y", "o": "o", "r": "r", "d": "d", "g": "g1", "s": "s2", "S": "s1", "h": "g1", "n": "n2", "N": "n1",
         "m": "n1"}


def signs() -> np.ndarray:
    rows = [line.split() for line in SIGNS.strip().split("\n")]
    made = np.zeros((8, 8 * len(rows[0]), 4), np.uint8)
    for y, row in enumerate(rows):
        for x, letter in enumerate("".join(row)):
            if letter != ".":
                made[y, x] = (*HERO[NAMES[letter]], 255)
    return made


def cells() -> np.ndarray:
    """The kinds of cells, for the map editor: see `ground.rv`."""
    made = np.zeros((8, 72, 4), np.uint8)
    y, x = np.mgrid[0:8, 0:8]
    parts = {1: y >= 0, 2: y < 3, 3: (x + y) % 4 < 2, 4: y >= 7 - x // 2, 5: y >= 3 - x // 2, 6: y >= x // 2, 7: y >= 4 + x // 2, 8: (y < 3) & (x % 4 < 3)}
    for kind, there in parts.items():
        color = {2: (255, 172, 0), 3: (255, 0, 0), 8: (116, 206, 116)}.get(kind, (116, 144, 172))
        made[:, kind * 8:kind * 8 + 8][there] = (*color, 255)
    return made


# The letters that hang below the line, from the third row on; the last two rows are in a tile
# of their own.
HANGING = {
    "g": ".#### ##.## ##.## ##.## .#### ...## .###.",
    "p": "####. ##.## ##.## ##.## ####. ##... ##...",
    "q": ".#### ##.## ##.## ##.## .#### ...## ...##",
    "y": "##.## ##.## ##.## ##.## .#### ...## .###.",
}


def _written() -> list[list[int]]:
    """The rows of every letter, from the top of its tile to the end of the one below."""
    letters = [rows + [0] * 9 for rows in _glyphs()]
    for letter, drawn in HANGING.items():
        rows = [int(row.replace(".", "0").replace("#", "1"), 2) << 1 for row in drawn.split()]
        letters[ord(letter) - 32] = [0, 0, *rows, *[0] * 7]
    return letters


def font() -> np.ndarray:
    """Rivet's own letters in the hero's colours, for what is written on a playfield."""
    made = np.zeros((96, 128, 4), np.uint8)
    for i, rows in enumerate(_written()):
        top, left = i // 16 * 8, i % 16 * 8
        for shift, color in ((1, "k"), (0, "w")):
            for y, row in enumerate(rows):
                for x in range(7):
                    if row >> (6 - x) & 1:
                        at = y + shift
                        # What is below the tile goes to the second half of the picture.
                        made[top + at % 8 + at // 8 * 48, left + x + shift] = (*HERO[color], 255)
    return made
