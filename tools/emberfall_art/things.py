"""What stands in an area and can change: chests, and the gate of the cave."""

import numpy as np

from core import INDEX, blank, grid, outline, paste
from light import dithered
from ui import KEY

SIZE = 32
PLANKS = "dark brown brown tan"
BRASS = "dark brown gold gold white"
IRON = "ink navy iron steel white"


def metal(width, height, names, tone=0.0):
    """A band of metal, bright where it bends towards the lamp."""
    rows, columns = np.indices((height, width))
    bright = np.exp(-(((columns / width - 0.28) / 0.2) ** 2)) * 0.45
    return dithered(0.46 + bright - rows / height * 0.26 + tone, names)


def chest(opened):
    """A chest with brass bands: 26 wide, on the lower half of its picture."""
    out = blank(SIZE, SIZE)
    rows, columns = np.indices((12, 26))
    body = dithered(0.86 - columns / 26 * 0.42 - (rows % 4 == 3) * 0.32 - rows / 12 * 0.1, PLANKS)
    paste(out, body, 3, 18)
    if opened:
        inside = dithered(0.1 + columns[:8] / 26 * 0.4, "ink ink dark brown")
        paste(out, inside, 3, 11)
        paste(out, dithered(0.5 - columns[:5] / 26 * 0.3, PLANKS), 3, 6)
        paste(out, metal(26, 2, BRASS), 3, 5)
        paste(out, metal(26, 2, BRASS), 3, 17)
    else:
        # A round lid: the light falls on its upper half.
        lid = 1.05 - rows[:10] / 10 * 0.62 - columns[:10] / 26 * 0.3 - (rows[:10] % 5 == 4) * 0.12
        paste(out, dithered(lid, PLANKS), 3, 8)
        out[8, [3, 28]] = 0
        paste(out, metal(26, 2, BRASS), 3, 17)
        paste(out, grid(["yyyyyo", "ywyybo", "yykkbo", "yykkbo", "ybkkbo", ".obbo."], {**KEY, "o": "brown"}), 13, 16)
    for x in (4, 24):
        band = metal(4, 13, BRASS, 0.1 if x == 4 else -0.2)
        paste(out, band, x, 17)
        if not opened:
            paste(out, metal(4, 9, BRASS, 0.2 if x == 4 else -0.05), x, 8)
    out[19, 8:24] = np.where(out[19, 8:24] == INDEX["gold"], INDEX["gold"], INDEX["dark"])
    return outline(out, "dark")


def gate():
    """Bars of iron between two posts, with a lock: 32 by 32."""
    out = blank(SIZE, SIZE)
    for x in (6, 11, 18, 23):
        paste(out, metal(3, 28, IRON, 0.12 - x / 32 * 0.2), x, 3)
        paste(out, grid([".w.", "wtT"], KEY), x, 1)
    for y in (6, 24):
        paste(out, metal(26, 3, IRON), 3, y)
    for x, tone in ((1, 0.1), (27, -0.12)):
        paste(out, metal(4, 31, IRON, tone), x, 1)
    paste(out, metal(10, 9, BRASS), 11, 13)
    paste(out, grid([".kk.", "kkkk", ".kk.", ".kk."], KEY), 14, 15)
    return out


def things():
    """The closed and the open chest, and the gate."""
    return np.hstack([chest(False), chest(True), gate()])
