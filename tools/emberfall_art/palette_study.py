"""What more palettes could do for the village and the heroes, without changing a tile.

A Mega Drive has 4 palettes for everything. A Super Nintendo has 8 for playfields and
8 more for sprites, and the PC could have as many. Here every pixel keeps the palette
entry it has now, and only the colours behind the entries change: each is the mean of
the light that the renders have where it is used. Only the last row of the people is
drawn anew, for palettes of their own.

    python tools/emberfall_art/palette_study.py

writes `docs/images/palettes_*.png` and prints the numbers of `docs/extra-palettes-plan.md`.
"""

import pathlib
import sys

import numpy as np
from PIL import Image

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "clay"))

import develop  # noqa: E402
import inks  # noqa: E402
import village  # noqa: E402
from areas import OPEN  # noqa: E402
from colors import COLORS  # noqa: E402
from core import INDEX, NAMES, RGBA  # noqa: E402
from looks import LOOKS  # noqa: E402
from palettes import LAND, TOWN, fit  # noqa: E402
from space import HEROES, VILLAGE_FOLK  # noqa: E402

IMAGES = HERE.parents[1] / "docs/images"
TILE = 8
BASES = [np.array([INDEX[name] for name in names.split()]) for names in (LAND, TOWN)]
# Rounds of giving each cell its best palette and each palette its best colours.
ROUNDS = 12
# The light on a cloth that shows it in its own colour.
FULL = 0.55
# Other roofs: how the four reds of the tiles look in slate, moss and straw.
ROOFS = {
    1: ("#1a2a58", "#2c4c90", "#4878c0", "#80aee4"),
    2: ("#123c34", "#23644a", "#439060", "#80bc80"),
    3: ("#5c3414", "#96601c", "#cc9430", "#f0c860"),
}


def snes(colors):
    """Colours with five bits for each part, as `Target::shown` widens them."""
    level = np.round(np.asarray(colors, float) * 31 / 255).astype(int)
    return (level << 3 | level >> 2).astype(np.uint8)


def mega_drive(colors):
    """The nearest of the eight levels for each part."""
    far = np.abs(np.asarray(colors, int)[..., None] - inks.LEVELS)
    return inks.LEVELS[far.argmin(-1)].astype(np.uint8)


def to_bytes(light):
    light = np.clip(light, 0, 1)
    return np.where(light <= 0.0031308, light * 12.92, 1.055 * light ** (1 / 2.4) - 0.055) * 255


def tiles(picture):
    """A picture as rows of tiles, each a row of dots."""
    height, width, *parts = picture.shape
    split = picture.reshape(height // TILE, TILE, width // TILE, TILE, *parts).swapaxes(1, 2)
    return split.reshape(-1, TILE * TILE, *parts)


def untiled(dots, height, width):
    split = dots.reshape(height // TILE, width // TILE, TILE, TILE, 3).swapaxes(1, 2)
    return split.reshape(height, width, 3)


class Study:
    """The ground of the village: the entry of each dot, and the light it stands for."""

    def __init__(self):
        yard, grounds = village.compose()
        dots, stage = yard.kit.dots, yard.show()
        stage.inks = lambda picture: picture  # The numbers, for the light behind them.
        ground, _ = stage.layers(np.isin(grounds, OPEN))
        self.shape = ground.shape
        colors = fit(dots.inks(ground), LAND, TOWN)
        self.entries = tiles(colors)
        self.light = tiles(inks.to_lab(dots.lights(ground)))
        # Which of the two palettes of today a cell has.
        self.base = np.array([0 if np.isin(cell, BASES[0]).all() else 1 for cell in self.entries])

    def shown(self, owners, palettes):
        """The picture with palette `owners[i]` for cell i. A palette has a colour for
        every number of a colour name."""
        return untiled(palettes[owners[:, None], self.entries], *self.shape)

    def refitted(self, counts):
        """Divides the cells of each of today's palettes between several with the same
        entries, whose colours are the mean of what they stand for."""
        owners, made = np.zeros(len(self.base), int), []
        for base, count in enumerate(counts):
            mine = np.flatnonzero(self.base == base)
            owner = self._seeds(mine, count)
            for _ in range(ROUNDS):
                palettes = [self._means(mine[owner == n], mine) for n in range(count)]
                misses = [self.light[mine] - each[self.entries[mine]] for each in palettes]
                owner = np.stack([(miss**2).sum((1, 2)) for miss in misses]).argmin(0)
            owners[mine] = owner + len(made)
            made += palettes
        table = np.array([to_bytes(from_lab(each)) for each in made])
        return owners, snes(table)

    def _seeds(self, mine, count):
        """A first division, by the mean colour of the cells."""
        means = self.light[mine].mean(1)
        centres = means[[0]]
        for _ in range(count - 1):
            centres = np.vstack([centres, means[inks.distances(means, centres).min(1).argmax()]])
        return inks.distances(means, centres).argmin(1)

    def _means(self, cells, fallback):
        """The mean light of each entry in some cells, or in all where they lack it."""
        table = np.zeros((len(NAMES), 3))
        for part in (fallback, cells):
            entries, light = self.entries[part].ravel(), self.light[part].reshape(-1, 3)
            many = np.bincount(entries, minlength=len(NAMES))
            total = np.stack([np.bincount(entries, light[:, i], len(NAMES)) for i in range(3)], -1)
            table[many > 0] = total[many > 0] / many[many > 0][:, None]
        return table

    def error(self, picture):
        """How far a picture is from the light, in Oklab times 100. Both are taken as
        the means of 4 by 4 dots, as the eye mixes a dither."""
        light = untiled(self.light, *self.shape)
        lab = inks.to_lab(inks.to_linear(picture))
        height, width = self.shape
        blocks = (height // 4, 4, width // 4, 4, 3)
        soft = [each.reshape(blocks).mean((1, 3)) for each in (light, lab)]
        return 100 * np.sqrt(((soft[0] - soft[1]) ** 2).sum(-1).mean())


def from_lab(lab):
    """Light from Oklab."""
    cones = lab @ np.linalg.inv(inks.TO_LAB).T
    return cones ** 3 @ np.linalg.inv(inks.TO_CONES).T


def with_roofs(study):
    """Three of the houses with roofs of their own: the same tiles in other palettes."""
    today = np.where(np.arange(len(NAMES))[:, None] > 0, RGBA[:, :3], 0)
    palettes = [today]
    owners = np.zeros(len(study.base), int)
    columns = study.shape[1] // TILE
    for number, roof in ROOFS.items():
        palette = today.copy()
        for name, color in zip(("r0", "r1", "r2", "r3"), roof):
            palette[INDEX[name]] = [int(color[i : i + 2], 16) for i in (1, 3, 5)]
        palettes.append(palette)
        x, y, *_ = village.HOUSES[number]
        for row in range(y * 2, y * 2 + 8):
            cells = row * columns + np.arange(x * 2 - 1, x * 2 + 15)
            cells = cells[(cells // columns == row) & (study.base[cells] == 1)]
            owners[cells] = number
    return study.shown(owners, snes(np.array(palettes)))


def hero(name):
    """Somebody in the colours of today, with the same pixels in a palette of their own,
    and drawn anew for such a palette, with up to four shades for each cloth."""
    best, number = develop.materials(name)
    value = develop.light(name, best, number)
    level = develop.levels(value)
    today = develop.person(name)
    there = best >= 0
    groups = best * 4 + level
    kinds = np.unique(groups[there])
    albedo = np.array([color for color, *_ in LOOKS.values()])
    lit = albedo[np.maximum(best, 0)] * value[..., None] / FULL
    colors = [lit[there & (groups == kind)].mean(0) for kind in kinds]
    weights = [float((groups == kind).sum()) for kind in kinds]
    owner, lab = merged(inks.to_lab(np.array(colors)), weights, inks.INKS - 1)
    table = snes(to_bytes(from_lab(lab)))
    out = RGBA[today]
    # The line around them takes what is nearest in the new palette.
    around = (today > 0) & ~there
    lines = inks.to_lab(inks.to_linear(out[around][:, :3]))
    out[around, :3] = table[np.unique(owner)[inks.distances(lines, lab[np.unique(owner)]).argmin(1)]]
    for kind, group in zip(kinds, owner):
        out[there & (groups == kind)] = (*table[group], 255)
    same = RGBA[today]
    for entry in np.setdiff1d(today[there], INDEX["ink"]):
        same[today == entry, :3] = snes(to_bytes(lit[there & (today == entry)].mean(0)))
    return RGBA[today], same, out


def merged(lab, weights, most):
    """Joins the colours that differ least until `most` are left."""
    owner = np.arange(len(lab))
    lab, weights = lab.copy(), np.array(weights)
    while len(np.unique(owner)) > most:
        left = np.unique(owner)
        far = inks.distances(lab[left], lab[left]) * np.minimum.outer(weights[left], weights[left])
        far[np.tril_indices(len(left))] = np.inf
        a, b = (left[i] for i in np.unravel_index(far.argmin(), far.shape))
        lab[a] = (lab[a] * weights[a] + lab[b] * weights[b]) / (weights[a] + weights[b])
        weights[a] += weights[b]
        owner[owner == b] = a
    return owner, lab


def enlarged(picture, scale):
    return Image.fromarray(picture).resize((picture.shape[1] * scale, picture.shape[0] * scale), 0)


def main():
    study = Study()
    names = RGBA[:, :3]
    owners = study.base * 0
    pictures = {
        "Mega Drive": study.shown(owners, mega_drive(names)[None]),
        "SNES, as it is": study.shown(owners, snes(names)[None]),
        "the same 2, other colours": study.shown(*study.refitted((1, 1))),
        "4 palettes": study.shown(*study.refitted((2, 2))),
        "7 palettes": study.shown(*study.refitted((3, 4))),
    }
    for name, picture in pictures.items():
        print(f"{name}: {study.error(picture):.2f}")
    IMAGES.mkdir(parents=True, exist_ok=True)
    part = np.s_[96:272, 40:264]
    gap = np.full((176, 8, 3), 255, np.uint8)
    chosen = [pictures[name][part] for name in ("Mega Drive", "SNES, as it is", "7 palettes")]
    row = np.hstack([chosen[0], gap, chosen[1], gap, chosen[2]])
    enlarged(row, 2).save(IMAGES / "palettes_village.png", optimize=True)
    enlarged(with_roofs(study), 2).save(IMAGES / "palettes_roofs.png", optimize=True)
    looks = [hero(f"{who}-front") for who in (*HEROES, *VILLAGE_FOLK)]
    people = np.vstack([np.hstack([look[i] for look in looks]) for i in range(3)])
    grass = np.array((*COLORS["g3"], 255), np.uint8)
    people = np.where(people[..., 3:] > 0, people, grass)
    enlarged(people[..., :3], 6).save(IMAGES / "palettes_people.png", optimize=True)


if __name__ == "__main__":
    main()
