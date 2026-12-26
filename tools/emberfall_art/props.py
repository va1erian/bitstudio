"""What stands along the roads of the world."""

import numpy as np

from buildings import MIXED, beam
from core import INDEX, blank, grid, paste


def sign_post():
    """An arrow of wood on a post: 28 wide and 30 high."""
    out = blank(28, 30)
    paste(out, beam(5, 30, 0.0), 12, 0)
    board = beam(28, 13, 0.18)
    rows, columns = np.indices(board.shape)
    board[(columns > 21 + (6 - np.abs(rows - 6))) | (columns < 1)] = 0
    board[-1] = np.where(board[-1] > 0, INDEX["t0"], 0)
    for y, words in ((4, ((4, 10), (12, 20))), (8, ((4, 8), (10, 17)))):
        for start, end in words:
            board[y, start:end] = INDEX["t0"]
    paste(out, board, 0, 4)
    tufts = grid(["g...g..g.g..g", ".g.gg.g.gg.g.", "gggggggggggg."], MIXED)
    paste(out, tufts, 8, 27)
    return out
