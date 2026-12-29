"""The pictures of Hard Landing with finer colours, for a Super Nintendo and a PC.

They are made like the others, but of what was painted before its colours were reduced, and of renders whose
ramps go on without steps. Then each tile gets the place that it has in the sheets of a Mega Drive, so that the maps,
the numbers in the game and the room in video memory are the same.

    python tools/landing_art/fine.py                 makes all of them from the renders there are
    python tools/landing_art/fine.py coast soldier   makes these again, and what shares their palettes
"""

import concurrent.futures
import sys

import numpy as np
from PIL import Image

# This adds the folder of `quantize.py` to the path.
import make
import paintings
import scenes
import ways
from colors import ARMY, BROOD, HERO
from terrain import TILE

import inks  # isort: skip
import levels  # isort: skip
import quantize  # isort: skip

MACHINES = "snes.pc"
# How many palettes the near and the far part of each have. They have 7 for tiles, and one is for the font.
PALETTES = {ways.Scenery: (4, 2), ways.Arena: (3, 3)}
VIEW_PALETTES = 3, 3
# The sheets of sprites that share a palette. The first two are in every stage, which have 4 for sprites.
SPRITES = (
    ("body", "legs", "whole", "signs"),
    ("blast", "puff", "flame", "ring", "blast_smooth", "puff_smooth", "flame_smooth", "ring_smooth", "spark", "scrap", "goo", "shots",
     "bullet", "grenade", "muzzle", "slash", "special", "ripple", "cores", "letters"),
    ("soldier",),
    ("turret", "mortar", "drone", "hound", "pod", "chute", "raft", "twin"),
    ("husk", "leaper"),
    ("egg", "polyp", "wurm", "skull", "hand"),
)
# Colours that a palette must have although few dots do: the blade and the life of the hero, their fire, and the eyes of the
# army and the brood. By the first of the sheets above.
KEPT = {"body": [HERO[name] for name in "wy"] + [HERO["n2"]], "blast": [HERO[name] for name in "wyb"],
        "soldier": [ARMY["a"]], "turret": [ARMY["a"], ARMY["w"]], "husk": [BROOD["a"]], "egg": [BROOD["w"], BROOD["e2"]]}
# How often each of them is seen, as a tile that is full of it.
KEPT_SEEN = 150
# How much more the dots of a small sheet of sprites count than those of a large one with the same palette.
SMALL = 0.5
# From how many places on an even tile is what they have in common.
VARIED = 4


def cut(picture: np.ndarray) -> np.ndarray:
    """The tiles of a picture, row by row."""
    high, wide = picture.shape[0] // TILE, picture.shape[1] // TILE
    return picture.reshape(high, TILE, wide, TILE, -1).swapaxes(1, 2).reshape(high * wide, TILE, TILE, -1)


def joined(tiles: np.ndarray, high: int, wide: int) -> np.ndarray:
    """The picture of so many dots that has these tiles."""
    return tiles.reshape(high // TILE, wide // TILE, TILE, TILE, -1).swapaxes(1, 2).reshape(high, wide, -1)


def read(name: str) -> np.ndarray:
    """A sheet as a Mega Drive has it."""
    return np.array(Image.open(make.GAME / "gfx" / f"{name}.png").convert("RGBA"))


def to_lab(bytes_: np.ndarray) -> np.ndarray:
    return inks.to_lab(inks.to_linear(bytes_))


def grid(name: str) -> np.ndarray:
    """The number of the tile in each cell of a map, or -1."""
    return np.array(levels.cells(make.GAME / "maps" / f"{name}.map"))


def finer(name: str, pictures: dict) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
    """The tiles of a sheet in Oklab with the colours of the finer pictures that its maps show, where they are solid, and
    how often each is seen."""
    now = cut(read(name))
    solid, own = now[..., 3] > 0, to_lab(now[..., :3])
    places = np.concatenate([grid(shown).ravel() for shown in pictures])
    looks = np.concatenate([cut(lab) for lab, _ in pictures.values()])
    there = np.concatenate([cut(seen[..., None])[..., 0] for _, seen in pictures.values()])
    looks, there, places = looks[places >= 0], there[places >= 0], places[places >= 0]
    looks = np.where((there & solid[places])[..., None], looks, own[places])
    out, order = own.copy(), np.argsort(places, kind="stable")
    known, starts = np.unique(places[order], return_index=True)
    for number, each in zip(known, np.split(looks[order], starts[1:])):
        out[number] = typical(each, (now[number] == now[number, 0, 0]).all())
    return out, solid, np.bincount(places, minlength=len(now))


def typical(looks: np.ndarray, even: bool) -> np.ndarray:
    """What a tile looks like that has these looks in different places: the one that is most like all others. An `even`
    tile of a Mega Drive is in the light in one place and in the shade in the next, where only finer colours differ:
    a slice of such a shade would be seen again and again, like scales, so it is what they have in common."""
    if even and len(looks) >= VARIED:
        return looks.mean(0)
    seen = quantize.soft(looks)
    return looks[((seen - np.median(seen, axis=0)) ** 2).sum((1, 2, 3)).argmin()]


def save(name: str, tiles: np.ndarray, colors: np.ndarray) -> None:
    """Writes a sheet of these numbers of colours, of which 0 is nothing."""
    shown = np.vstack([[0, 0, 0, 0], np.hstack([quantize.shown(colors), np.full((len(colors), 1), 255)])]).astype(np.uint8)
    picture = joined(shown[tiles], *read(name).shape[:2])
    Image.fromarray(picture).save(make.GAME / "gfx" / f"{name}.{MACHINES}.png", optimize=True)


def make_tiles(name: str) -> str:
    """The sheets of a place or a view."""
    with paintings.full_colours():
        if name in ways.VIEWS:
            pictures, counts = {sheet: {sheet: each} for sheet, each in scenes.view(name).items()}, VIEW_PALETTES
        else:
            scene = scenes.of(name)
            pictures, counts = {part.sheet: part.pictures for part in (scene.near, scene.far)}, PALETTES[type(ways.SCENERIES[name])]
    report = []
    for (sheet, shown), count in zip(pictures.items(), counts):
        looks, solid, seen = finer(sheet, shown)
        colors, tiles = quantize.quantized(looks[:, None], solid, np.maximum(seen, 1), np.arange(len(looks)), count)
        save(sheet, tiles, colors[:, 0])
        report.append(f"{sheet}: {len(colors)} colours, {off(looks, solid, tiles, colors):.3f} off")
    return ", ".join(report)


def off(looks: np.ndarray, solid: np.ndarray, tiles: np.ndarray, colors: np.ndarray) -> float:
    """How far a sheet is from the colours wanted, in Oklab."""
    shown = np.vstack([np.zeros(3), quantize.to_lab(colors[:, 0])])[tiles]
    return float(np.sqrt(((shown - looks)[solid] ** 2).sum(1).mean()))


def make_sprites(names: tuple[str, ...]) -> str:
    """Sheets of sprites that share a palette."""
    with paintings.full_colours():
        made = make.figures()
    looks, solids = [], []
    for name in names:
        before, after = cut(read(name)), cut(made[name])
        solid = before[..., 3] > 0
        looks.append(to_lab(np.where((solid & (after[..., 3] > 0))[..., None], after[..., :3], before[..., :3])))
        solids.append(solid)
    counts = [len(solid) for solid in solids]
    dots = np.array([solid.sum() for solid in solids])
    seen = np.repeat((dots.max() / dots) ** SMALL, counts)
    kept = np.broadcast_to(to_lab(np.array(KEPT[names[0]]))[:, None, None], (len(KEPT[names[0]]), TILE, TILE, 3))
    looks, solid = np.concatenate([*looks, kept]), np.concatenate([*solids, np.ones(kept.shape[:3], bool)])
    alone = np.repeat(np.arange(len(names) + len(kept)), [*counts, *[1] * len(kept)])
    colors, tiles = quantize.quantized(looks[:, None], solid, np.append(seen, [KEPT_SEEN] * len(kept)), alone, 1)
    for name, own in zip(names, np.split(tiles, np.cumsum(counts))):
        save(name, own, colors[:, 0])
    return f"{' '.join(names)}: {off(looks, solid, tiles, colors):.3f} off"


def make_one(what) -> str:
    return make_sprites(what) if isinstance(what, tuple) else make_tiles(what)


def save_all(names: list[str]) -> None:
    """All of them, or those with one of these names."""
    wanted = [each for each in (*ways.SCENERIES, *ways.VIEWS, *SPRITES)
              if not names or set(names) & (set(each) if isinstance(each, tuple) else {each})]
    with concurrent.futures.ProcessPoolExecutor(4) as pool:
        for report in pool.map(make_one, wanted):
            print(report, flush=True)


if __name__ == "__main__":
    save_all(sys.argv[1:])
