"""Palettes for pictures that have more colours than a palette has room for.

A sheet may be in the game in several lights. It has the same dots in each, and only other
palettes, so that a cartridge has its tiles once: each entry is chosen for all lights together.
"""

import dataclasses

import numpy as np

import inks

# Entries of a palette besides the transparent one.
ENTRIES = 15
# How much more the hue of two colours counts than their lightness.
HUE = np.array([1, 1.8, 1.8])
# The same where one palette is for all of many hues: gold must not become one with skin.
CROWDED = np.array([1, 4, 4])
# How much worse a tile is that is off in the same direction everywhere: its edge shows.
DRIFT = 3
# Below this distance two palettes share a colour, so that no seam is seen between their tiles.
TOGETHER = 0.022
# Colours nearer than this are in the same even areas, how often each is moved until they fit
# together, and how much where it should be counts beside that.
CLOSE, SETTLING, OWN = 0.03, 6, 0.5
# How much each light but the first counts.
OTHER_LIGHT = 0.7
# How many dots are looked at for a palette, and how often it gets better.
DOTS, STEPS = 5000, 8


@dataclasses.dataclass
class Tiles:
    """The colours of the solid dots of all tiles in Oklab, `(dot, light, 3)`, the tile that each
    is of, how often each tile is seen, and how much their hue counts."""

    dots: np.ndarray
    tile: np.ndarray
    seen: np.ndarray
    hue: np.ndarray = dataclasses.field(default_factory=HUE.copy)

    def points(self):
        return spread(self.dots, self.hue)


@dataclasses.dataclass
class Palettes:
    """The levels of red, green and blue, 0 to 31, of all colours in each light, `(color, light, 3)`;
    which of them are the entries of each palette; and the palette of each tile."""

    colors: np.ndarray
    entries: list
    of_tile: np.ndarray


def shown(levels):
    """The bytes of a colour whose levels are 0 to 31, as the consoles spread them."""
    return levels << 3 | levels >> 2


def to_levels(lab):
    """The nearest levels of colours in Oklab."""
    return np.round(inks.to_shown(lab) * 31).astype(int)


def to_lab(levels):
    return inks.to_lab(inks.to_linear(shown(levels)))


def spread(lab, hue):
    """Colours in all lights as points, whose distance is how different they look."""
    counts = np.array([1] + [OTHER_LIGHT] * (lab.shape[-2] - 1))[:, None]
    return (lab * hue * counts).reshape(*lab.shape[:-2], -1)


def gathered(points, lights, hue):
    """The colours of the points that `spread` gives."""
    counts = np.array([1] + [OTHER_LIGHT] * (lights - 1))[:, None]
    return points.reshape(-1, lights, 3) / hue / counts


def nearest(points, colors):
    """The nearest of some colours for each point, and its squared distance."""
    far = (points ** 2).sum(1)[:, None] + (colors ** 2).sum(1)[None] - 2 * points @ colors.T
    at = far.argmin(1)
    return at, np.maximum(far[np.arange(len(points)), at], 0)


def seeds(points, count, chance):
    """Points that are far apart, so that small bright things get a colour too."""
    chosen = points[[chance.integers(len(points))]]
    far = ((points - chosen) ** 2).sum(1)
    while len(chosen) < count:
        whole = far.sum()
        at = chance.choice(len(points), p=far / whole) if whole > 0 else 0
        chosen = np.vstack([chosen, points[at]])
        far = np.minimum(far, ((points - points[at]) ** 2).sum(1))
    return chosen


def centres(points, weights, colors):
    """The colours, moved to the middle of the points that are nearest to each."""
    for _ in range(STEPS):
        at, far = nearest(points, colors)
        whole = np.bincount(at, weights, len(colors))
        sums = np.stack([np.bincount(at, weights * each, len(colors)) for each in points.T], 1)
        colors = np.where(whole[:, None] > 0, sums / np.maximum(whole, 1e-9)[:, None], colors)
        # Whoever has no points gets those that are worst off.
        empty = np.flatnonzero(whole == 0)
        colors[empty] = points[np.argsort(-far * weights)[: len(empty)]] if len(points) >= len(empty) else colors[empty]
    return colors


def rounded(points, lights, hue):
    """Points at the nearest colours that a console has."""
    return spread(to_lab(to_levels(gathered(points, lights, hue))), hue)


def costs(tiles, points, weights, palettes, lights):
    """How far each tile is from what it would be in each palette."""
    count = len(tiles.seen)
    size = np.maximum(np.bincount(tiles.tile, minlength=count), 1)
    out = np.zeros((count, len(palettes)))
    for number, palette in enumerate(palettes):
        colors = rounded(palette, lights, tiles.hue)
        at, far = nearest(points, colors)
        off = colors[at] - points
        drift = sum(np.bincount(tiles.tile, each, count) ** 2 for each in off.T) / size
        out[:, number] = np.bincount(tiles.tile, far * weights, count) + DRIFT * drift * np.sqrt(tiles.seen)
    return out


def shared_out(tiles, points, count, seed, rounds):
    """One way to share the tiles out to so many palettes: how far off it is, the palettes, and
    that of each tile."""
    chance, lights = np.random.default_rng(seed), tiles.dots.shape[1]
    weights = np.sqrt(tiles.seen)[tiles.tile]
    size = np.maximum(np.bincount(tiles.tile), 1)[:, None]
    mean = np.stack([np.bincount(tiles.tile, each) for each in points.T], 1) / size
    wide = np.sqrt(np.stack([np.bincount(tiles.tile, each) for each in ((points - mean[tiles.tile]) ** 2).T], 1) / size)
    looks = np.hstack([mean, wide])
    of_tile = nearest(looks, seeds(looks, count, chance))[0]
    palettes, best = [None] * count, (np.inf, None, None)
    for turn in range(rounds):
        for number in range(count):
            own = np.flatnonzero(of_tile[tiles.tile] == number)
            if len(own) < ENTRIES:
                own = np.arange(len(points))
            if len(own) > DOTS:
                own = chance.choice(own, DOTS, p=weights[own] / weights[own].sum())
            # The first palettes are for tiles that will not stay together.
            fresh = palettes[number] is None or turn < 2
            start = seeds(points[own], ENTRIES, chance) if fresh else palettes[number]
            palettes[number] = centres(points[own], weights[own], start)
        cost = costs(tiles, points, weights, palettes, lights)
        of_tile = cost.argmin(1)
        whole = cost.min(1).sum()
        if whole < best[0]:
            best = whole, list(palettes), of_tile
    return best


def joined(points, owner):
    """For each colour the first of those that it becomes one with: `owner` is its palette."""
    group = np.arange(len(points))
    far = np.sqrt(np.maximum(inks.distances(points, points), 0))
    pairs = np.argwhere(np.triu(far < TOGETHER, 1))
    for one, other in sorted(pairs.tolist(), key=lambda pair: far[pair[0], pair[1]]):
        ours, theirs = group == group[one], group == group[other]
        if group[one] == group[other] or set(owner[ours]) & set(owner[theirs]):
            continue
        if far[np.ix_(ours, theirs)].max() < TOGETHER * 1.3:
            group[theirs] = group[one]
    return group


def apart(lab):
    """The levels of colours of one light, all of them different: where two would be the same,
    the picture could not have the dots that it has in another light."""
    wanted, levels = lab * HUE, to_levels(lab)
    around = np.stack(np.meshgrid(*[np.arange(-2, 3)] * 3), -1).reshape(-1, 3)
    # How close two colours are, which are then often beside each other.
    close = np.exp(-inks.distances(wanted, wanted) / (2 * CLOSE ** 2))
    np.fill_diagonal(close, 0)
    for _ in range(SETTLING):
        for number, own in enumerate(wanted):
            others = {tuple(each) for at, each in enumerate(levels.tolist()) if at != number}
            free = [each for each in np.clip(to_levels(lab[number]) + around, 0, 31).tolist() if tuple(each) not in others]
            looks = to_lab(np.array(free)) * HUE
            # A step between two close colours that goes the wrong way is seen before both being off.
            off = (to_lab(levels) * HUE - wanted) * close[number][:, None]
            aim = off.sum(0) / (1 + close[number].sum())
            levels[number] = free[(((looks - own - aim) ** 2).sum(1) + OWN * ((looks - own) ** 2).sum(1)).argmin()]
    return levels


def palettes_for(tiles, count, tries=10, rounds=14):
    """The best that was found of so many palettes."""
    points = tiles.points()
    _, found, of_tile = min((shared_out(tiles, points, count, seed, rounds) for seed in range(tries)), key=lambda each: each[0])
    lights = tiles.dots.shape[1]
    every = np.concatenate(found)
    group = joined(every, np.repeat(np.arange(count), ENTRIES))
    first, number = np.unique(group, return_inverse=True)
    middle = gathered(np.stack([every[group == each].mean(0) for each in first]), lights, tiles.hue)
    colors = np.stack([apart(middle[:, light]) for light in range(lights)], 1)
    return Palettes(colors, np.split(number, count), of_tile)


def painted(tiles, palettes):
    """The number of the colour of each solid dot."""
    points, out = tiles.points(), np.zeros(len(tiles.dots), int)
    looks = spread(to_lab(palettes.colors), tiles.hue)
    for number, entries in enumerate(palettes.entries):
        own = palettes.of_tile[tiles.tile] == number
        out[own] = entries[nearest(points[own], looks[entries])[0]]
    return out


def quantized(colors, solid, seen, alone, count):
    """The levels of all colours in each light, and for each dot of each tile 1 and the number of its
    colour, or 0 where there is nothing. Tiles with the same number in `alone` have the same palette."""
    at = np.nonzero(solid)
    dots = colors.swapaxes(1, 2).swapaxes(2, 3)[at]
    of_all = np.zeros(alone.max() + 1)
    np.maximum.at(of_all, alone, seen)
    tiles = Tiles(dots, alone[at[0]], of_all, CROWDED if count == 1 else HUE)
    palettes = palettes_for(tiles, count)
    numbers = np.zeros(solid.shape, int)
    numbers[at] = painted(tiles, palettes) + 1
    return palettes.colors, numbers


def soft(lab):
    """Tiles as they are seen from afar, where a dither is an even colour."""
    wide = np.pad(lab, ((0, 0), (1, 1), (1, 1), (0, 0)), mode="edge")
    return sum(wide[:, 1 + down : 9 + down, 1 + along : 9 + along] for down in (-1, 0, 1) for along in (-1, 0, 1)) / 9
