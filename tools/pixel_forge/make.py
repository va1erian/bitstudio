"""Paints pictures for a game with Nano Banana 3, and makes them fit for its consoles.

    python tools/pixel_forge/make.py tools/pixel_forge/recipes/emberfall.toml           # all, from what was painted
    python tools/pixel_forge/make.py tools/pixel_forge/recipes/emberfall.toml smith --paint   # asks for one anew

See the README beside this file.
"""

import argparse
import pathlib
import sys

import numpy as np
from PIL import Image

import grid
import ground
import nano
import preview
import prompts
import recipe
import sheet
from colour import fit, own_palette
from faults import Fault
from likeness import opened, shown
from tidy import without_crumbs, without_noise, without_pinholes

HERE = pathlib.Path(__file__).resolve().parent
# The size that is asked for: about 2000 dots on a side, so 15 to 25 for each pixel.
SIZE = "2K"
# Less than this share of even dots, and what was painted is no pixel art.
EVEN = 0.85


def painted(wish, style, project):
    """What the model paints for a wish, with one pixel for each of its squares."""
    body = nano.question(prompts.written(wish, style), shown(project, wish.like), wish.aspect, SIZE, wish.kind != "ground")
    bought = not nano.place(body, wish.take).is_file()
    small, size, even = grid.pixels(nano.ask(body, wish.take), wish.size[0])
    wide, high = small.shape[1], small.shape[0]
    print(f"{wish.name}: {'painted' if bought else 'kept from before'}, squares of {size:.2f} dots, "
          f"{even:.0%} even, {wide}x{high} pixels for {wish.size[0]}x{wish.size[1]}")
    if even < EVEN:
        raise Fault(f"{wish.name}: the squares are not even enough; ask again with another `take`")
    if abs(wide - wish.size[0]) > wish.size[0] * 0.04 or abs(high - wish.size[1]) > wish.size[1] * 0.04:
        raise Fault(f"{wish.name}: this is not the size that was asked for; ask again with another `take`")
    return small


def tidy(picture):
    """A picture in its last colours without what no artist would have left."""
    return without_noise(without_pinholes(without_crumbs(picture)))


def figures(wish, small):
    """The sheet of a walker or of props."""
    parts, places = sheet.cut(without_crumbs(small), wish.columns, wish.rows)
    if wish.kind == "walk":
        # Nine frames of a walker are one row in a game.
        whole = sheet.laid(sheet.walked(parts, places, *wish.frame), 9)
    else:
        whole = sheet.laid(sheet.stood(parts, *wish.frame), wish.columns)
    palettes = wish.palettes or (own_palette(whole),)
    return tidy(fit(whole, palettes, wish.frame if wish.kind == "props" else None))


def grounds(wish, small):
    """The tiles of four grounds, and below them those with which one ends on another."""
    high, wide = small.shape[0] // 2, small.shape[1] // 2
    tiles = []
    for number, palette in enumerate(wish.palettes):
        y, x = number // 2 * high, number % 2 * wide
        # Where two quarters meet the model mixes them.
        area = small[y + 4 : y + high - 4, x + 4 : x + wide - 4]
        if not area[..., 3].all():
            raise Fault(f"{wish.name}: ground {number} has holes")
        tiles.append(ground.variants(fit(area, [palette])))
    out = np.zeros((5 * ground.CELL, 256, 4), np.uint8)
    for number, four in enumerate(tiles):
        square = np.vstack([np.hstack(four[:2]), np.hstack(four[2:])])
        out[:32, number * 32 : number * 32 + 32] = square
    for number, (upper, lower, edge, rough) in enumerate(wish.borders):
        left = number * 5 * ground.CELL
        out[32:, left : left + 5 * ground.CELL] = ground.border(tiles[upper], tiles[lower], edge, number + 1, rough)
    return out


def made(wish, small):
    """The picture of the game for what was painted."""
    return grounds(wish, small) if wish.kind == "ground" else figures(wish, small)


def guard(wish, source, target):
    """Refuses to replace a picture that is not what the tool made: somebody has drawn in it."""
    if not target.is_file():
        return
    if not source.is_file():
        raise Fault(f"{target} is there already and not from here; give the picture another name")
    try:
        ours = np.array_equal(made(wish, opened(source)), opened(target))
    except Fault:
        ours = False
    if not ours:
        raise Fault(f"{target} is not what the recipe made last: it was drawn in, or the recipe has changed. "
                    "Add --replace to lose what is there")


def work(path, names, paint, replace):
    """Makes the wishes of a recipe, all or those that are named."""
    project, style, wishes = recipe.read(path)
    unknown = [name for name in names if name not in wishes]
    if unknown:
        raise Fault(f"{path} has no {' '.join(unknown)}")
    for name in names or wishes:
        wish = wishes[name]
        source = HERE / "sources" / pathlib.Path(path).stem / f"{name}.png"
        target = project / "gfx" / f"{name}.png"
        if not replace:
            guard(wish, source, target)
        if not paint and not source.is_file():
            raise Fault(f"{name} was never painted: add --paint, which asks Google and costs money")
        target.parent.mkdir(exist_ok=True)
        small = painted(wish, style, project) if paint else opened(source)
        # Only what a sheet can be made of takes the place of what was painted before.
        done = made(wish, small)
        if paint:
            source.parent.mkdir(parents=True, exist_ok=True)
            Image.fromarray(small, "RGBA").save(source, optimize=True)
        Image.fromarray(done, "RGBA").save(target, optimize=True)
        print(f"{name}: {target.relative_to(nano.ROOT)}, look at {preview.save(wish, small, done)}")


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("recipe")
    parser.add_argument("names", nargs="*", help="which pictures; all if none is named")
    parser.add_argument("--paint", action="store_true", help="ask the model, one paid picture for each name")
    parser.add_argument("--replace", action="store_true", help="also replace pictures that were changed since")
    asked = parser.parse_args()
    if asked.paint and not asked.names:
        parser.error("--paint needs names, as each picture costs money")
    try:
        work(asked.recipe, asked.names, asked.paint, asked.replace)
    except Fault as fault:
        sys.exit(f"error: {fault}")


if __name__ == "__main__":
    main()
