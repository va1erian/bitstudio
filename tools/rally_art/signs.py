"""The signs of a race: numbers from Blender with an outline, and small letters."""

import numpy as np

import inks as colors
from space import SIGNS

# Five by seven pixels each; the numbers are a sheet.
SMALL = {
    "0": "01110 11011 11011 11011 11011 11011 01110",
    "1": "00110 01110 00110 00110 00110 00110 01111",
    "2": "01110 11011 00011 00110 01100 11000 11111",
    "3": "11110 00011 00011 01110 00011 00011 11110",
    "4": "00111 01011 11011 11011 11111 00011 00011",
    "5": "11111 11000 11110 00011 00011 11011 01110",
    "6": "01110 11000 11000 11110 11011 11011 01110",
    "7": "11111 00011 00110 00110 01100 01100 01100",
    "8": "01110 11011 11011 01110 11011 11011 01110",
    "9": "01110 11011 11011 01111 00011 00011 01110",
    ":": "00000 01100 01100 00000 01100 01100 00000",
    " ": "00000 00000 00000 00000 00000 00000 00000",
    "/": "00011 00011 00110 00110 01100 01100 11000",
    "D": "11110 11011 11011 11011 11011 11011 11110",
    "E": "11111 11000 11000 11110 11000 11000 11111",
    "M": "10001 11011 11111 11111 10101 10001 10001",
    "O": "01110 11011 11011 11011 11011 11011 01110",
    "L": "11000 11000 11000 11000 11000 11000 11111",
    "A": "01110 11011 11011 11111 11011 11011 11011",
    "C": "01110 11011 11000 11000 11000 11011 01110",
    "P": "11110 11011 11011 11110 11000 11000 11000",
}
# As many as `LAPS` in the game.
LAPS = 3
WHITE = colors.to_lab(np.ones(3))


def pictures(renders) -> dict[str, list]:
    """Each sheet as its frames: colours, where they are, and what is black."""
    large = {text: _large(renders, text) for text in SIGNS}
    return {"places": [large[text] for text in SIGNS if text != "GO"], "go": [large["GO"]],
            "digits": [_small(letter) for letter in "0123456789"],
            # What stands together is one picture, as each that is drawn takes a console time.
            "minutes": [_word(f"{i}:") for i in range(10)],
            "laps": [_word(f"LAP {i + 1}/{LAPS}") for i in range(LAPS)], "demo": [_word("DEMO")]}


def _large(renders, text):
    light, there = renders.thing(f"sign{text}")
    return colors.to_lab(light), there, around(there) & ~there


def around(there):
    """Every pixel next to these, also at a corner."""
    wide = np.pad(there, 1)
    near = np.zeros_like(there)
    for down in (0, 1, 2):
        for right in (0, 1, 2):
            near |= wide[down:down + there.shape[0], right:right + there.shape[1]]
    return near


def _small(letter):
    there = np.zeros((8, 8), bool)
    there[:7, 1:6] = [[each == "1" for each in row] for row in SMALL[letter].split()]
    shadow = np.zeros_like(there)
    shadow[1:, 1:] = there[:-1, :-1]
    return np.broadcast_to(WHITE, (8, 8, 3)), there, shadow & ~there


def _word(text):
    """Letters side by side."""
    return tuple(np.hstack(each) for each in zip(*map(_small, text)))
