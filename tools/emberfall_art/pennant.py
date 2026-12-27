"""The flag that Odo wanted to put on the top of the north face, which has a word on each side. It
is drawn, as its letters are only five dots high."""

import numpy as np

from core import INDEX, blank, grid

LETTERS = {
    "ALMOST": ["ww.w...w...w.www..ww.www", "w.w.w...ww.ww.w.w.w....w.", "www.w...w.w.w.w.w..w...w.", "w.w.w...w...w.w.w...w..w.",
               "w.w.www.w...w.www.ww...w."],
    "THERE": ["www.w.w.www.ww..www", ".w..w.w.w...w.w.w..", ".w..www.ww..ww..ww.", ".w..w.w.w...w.w.w..", ".w..w.w.www.w.w.www"],
}
CLOTH_HIGH, CLOTH_TOP = 13, 4


def wave(turn, letters):
    """How far down each column of the cloth hangs in a moment. A letter hangs as a whole, or
    nobody could read it; `letters` says where there is one."""
    down = np.round(1.3 * np.sin((np.arange(27) + turn * 13) / 27 * 2 * np.pi)).astype(int)
    for x in range(1, 27):
        if letters[x] and letters[x - 1]:
            down[x] = down[x - 1]
    return down


def cloth(word):
    """The red cloth with a word on it, flat, with a darker hem."""
    out = blank(27, CLOTH_HIGH, "red")
    out[[0, -1], :] = out[:, -1:] = INDEX["wine"]
    letters = grid(LETTERS[word], {"w": "white"})
    top, left = (CLOTH_HIGH - 5) // 2, (27 - letters.shape[1]) // 2
    here = out[top : top + 5, left : left + letters.shape[1]]
    here[letters > 0] = letters[letters > 0]
    return out


def flying(word, turn, to_left):
    """The flag at its pole, blown to one side. Its word is never mirrored."""
    out = blank(32, 32)
    pole = 29 if to_left else 2
    out[2:32, pole] = INDEX["brown"]
    out[2:32, pole - 1] = INDEX["dark"]
    out[1, pole - 1 : pole + 1] = INDEX["gold"]
    flat = cloth(word)
    hangs = wave(turn, (flat[1:-1] == INDEX["white"]).any(axis=0))
    for x in range(27):
        down = CLOTH_TOP + hangs[x]
        out[down : down + CLOTH_HIGH, x + (1 if to_left else 3)] = flat[:, x]
    return out


def odos_flag():
    """Both sides, each in two moments: from the back the pole is at the right."""
    return np.hstack([flying(word, turn, to_left) for word, to_left in (("ALMOST", False), ("THERE", True)) for turn in range(2)])
