"""Shows what became of a picture, large enough to judge it."""

import numpy as np
from PIL import Image

from nano import KEPT

BACK = (90, 110, 90, 255)
LARGER = 6


def on_back(dots):
    """Dots before a plain colour, enlarged."""
    picture = Image.fromarray(dots, "RGBA")
    out = Image.new("RGBA", picture.size, BACK)
    out.alpha_composite(picture)
    return out.resize((out.width * LARGER, out.height * LARGER), Image.Resampling.NEAREST)


def meadow(sheet, across=12, down=8):
    """The four variants of the first ground at random, where seams would show."""
    rng = np.random.default_rng(1)
    rows = []
    for _ in range(down):
        spots = rng.integers(0, 2, (across, 2)) * 16
        rows.append(np.hstack([sheet[y : y + 16, x : x + 16] for y, x in spots]))
    return np.vstack(rows)


def save(wish, small, made):
    """Writes what was painted above what the game gets, and for a walker its steps as a GIF."""
    folder = KEPT / "preview"
    folder.mkdir(parents=True, exist_ok=True)
    shown = [on_back(small), *(on_back(dots) for dots in made)]
    done = made[0]
    if wish.kind == "ground":
        shown.append(on_back(np.hstack([meadow(done[:32, n * 32 : n * 32 + 32], 4) for n in range(4)])))
    out = Image.new("RGBA", (max(p.width for p in shown), sum(p.height + 12 for p in shown)), (30, 30, 34, 255))
    top = 0
    for picture in shown:
        out.paste(picture, (0, top))
        top += picture.height + 12
    path = folder / f"{wish.name}.png"
    out.save(path)
    if wish.kind == "walk":
        frames = np.split(done, 9, axis=1)
        turns = [on_back(np.hstack([frames[view * 3 + foot] for view in range(3)])) for foot in (0, 1, 0, 2)]
        turns[0].save(folder / f"{wish.name}.gif", save_all=True, append_images=turns[1:], duration=140, loop=0)
    return path
