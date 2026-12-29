"""Lays renders out as the templates that Nano Banana 3 paints over: see `tools/pixel_forge`. Things are
shown as they are; of people and machines only where each part of them is, in flat colours.

    python tools/landing_art/make.py bunker-0 legs3       renders pieces and poses
    python tools/landing_art/templates.py                 lays out what the recipe wants
"""

import pathlib
import sys

import numpy as np
from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
sys.path += [str(HERE.parent / "clay"), str(HERE.parent / "pixel_forge")]

import actors  # noqa: E402
import develop  # noqa: E402
import inks  # noqa: E402
import recipe  # noqa: E402
import strokes  # noqa: E402
import terrain  # noqa: E402

FORGE = HERE.parent / "pixel_forge"
RECIPE = FORGE / "recipes/hard_landing.toml"
# How light a template is.
MIDDLE = 0.5


def shown(name: str) -> np.ndarray:
    """A render in the colours of the consoles."""
    light, there = terrain.rendered(name)
    lab, _ = terrain.lit(light, there, MIDDLE)
    dots = np.dstack((inks.paint(lab, np.arange(len(inks.GRID))), there * np.uint8(255)))
    dots[~there] = 0
    return dots


def charted(wish: recipe.Wish) -> list[np.ndarray]:
    """What is in each box of a template."""
    if wish.name == "hero_knife":
        return [strokes.chart(number) for number in range(len(wish.parts))]
    if wish.name == "special_grenade":
        return [strokes.grenade()]
    if wish.kind == "poses":
        return [develop.chart(name) for name in actors.POSES[wish.name]]
    return [shown(part.name) for part in wish.parts]


def laid_out(wish: recipe.Wish) -> np.ndarray:
    wide, high = wish.size
    out = np.zeros((high, wide, 4), np.uint8)
    for part, dots in zip(wish.parts, charted(wish), strict=True):
        # In the middle of the box, if it is larger.
        x, y = (at + (room - size) // 2 for at, room, size in zip(part.at, part.size, dots.shape[1::-1]))
        out[y:y + dots.shape[0], x:x + dots.shape[1]] = dots
    return out


def main() -> None:
    folder = FORGE / "templates" / RECIPE.stem
    folder.mkdir(parents=True, exist_ok=True)
    _, _, wishes = recipe.read(RECIPE)
    for name in sys.argv[1:] or wishes:
        if wishes[name].template:
            Image.fromarray(laid_out(wishes[name])).save(folder / f"{name}.png", optimize=True)


if __name__ == "__main__":
    main()
