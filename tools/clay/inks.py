"""Reducing renders to the colours of the consoles."""

import concurrent.futures
import functools

import numpy as np

# The levels of red, green and blue on a Mega Drive: `MD_LEVELS` in
# `crates/rivet-mir/src/target.rs`. All pictures keep to them, so that they have the
# same colours, and as many, on every machine.
LEVELS = np.array((0, 52, 87, 116, 144, 172, 206, 255))
# Entries of a palette besides the transparent one.
INKS = 15

# Processes that look for palettes at the same time.
WORKERS = 6

# Which pixels go to the darker of two near colours first. It repeats within a tile,
# so that even ground gives the same tiles everywhere.
BAYER = np.array(((0, 8, 2, 10), (12, 4, 14, 6), (3, 11, 1, 9), (15, 7, 13, 5)))
DITHER = (BAYER + 0.5) / 16 - 0.5

# From linear light to the cone responses of Oklab, and from there on
# (Björn Ottosson, "A perceptual color space for image processing", 2020).
TO_CONES = np.array(((0.4122214708, 0.5363325363, 0.0514459929),
                     (0.2119034982, 0.6806995451, 0.1073969566),
                     (0.0883024619, 0.2817188376, 0.6299787005)))
TO_LAB = np.array(((0.2104542553, 0.7936177850, -0.0040720468),
                   (1.9779984951, -2.4285922050, 0.4505937099),
                   (0.0259040371, 0.7827717662, -0.8086757660)))


def to_linear(shown: np.ndarray) -> np.ndarray:
    """Light from bytes of sRGB."""
    part = np.asarray(shown) / 255
    return np.where(part <= 0.04045, part / 12.92, ((part + 0.055) / 1.055) ** 2.4)


def to_lab(light: np.ndarray) -> np.ndarray:
    """Oklab, where distances are what the eye sees, from light."""
    return np.cbrt(np.clip(light, 0, 1) @ TO_CONES.T) @ TO_LAB.T


GRID = np.array([(r, g, b) for r in LEVELS for g in LEVELS for b in LEVELS])
GRID_LAB = to_lab(to_linear(GRID))


def between(ramp: np.ndarray, place: np.ndarray) -> np.ndarray:
    """Colours in Oklab from a ramp of them, at places from 0, its first one, to that of its last."""
    place = np.clip(place, 0, len(ramp) - 1)
    return np.stack([np.interp(place, np.arange(len(ramp)), each) for each in ramp.T], -1)


def to_shown(lab: np.ndarray) -> np.ndarray:
    """The amounts of red, green and blue in sRGB, from 0 to 1, of colours in Oklab."""
    light = np.clip((lab @ np.linalg.inv(TO_LAB).T) ** 3 @ np.linalg.inv(TO_CONES).T, 0, 1)
    return np.where(light <= 0.0031308, light * 12.92, 1.055 * light ** (1 / 2.4) - 0.055)


def mixed(colors: list, place: np.ndarray) -> np.ndarray:
    """Bytes of sRGB between those of a ramp: see `between`."""
    return np.round(255 * to_shown(between(to_lab(to_linear(np.array(colors))), place))).astype(np.uint8)


def distances(points: np.ndarray, inks: np.ndarray) -> np.ndarray:
    """The squared distance of each point to each ink."""
    return ((points[:, None] - inks[None]) ** 2).sum(-1)


def choose_inks(points: np.ndarray, count: int = INKS, rounds: int = 14) -> np.ndarray:
    """The numbers in `GRID` of the colours that show `points` best."""
    chance = np.random.default_rng(2)
    if len(points) > 6000:
        points = points[chance.choice(len(points), 6000, replace=False)]
    centres = points[[0]]
    # Begin far apart, so that small bright things get an ink too.
    for _ in range(count - 1):
        far = distances(points, centres).min(1)
        centres = np.vstack((centres, points[chance.choice(len(points), p=far / far.sum())]))
    for _ in range(rounds):
        nearest = distances(points, centres).argmin(1)
        centres = np.array([points[nearest == i].mean(0) if (nearest == i).any() else centres[i]
                            for i in range(len(centres))])
    taken: list[int] = []
    for centre in centres:
        order = ((GRID_LAB - centre) ** 2).sum(1).argsort()
        taken.append(next(int(n) for n in order if n not in taken))
    return np.array(taken)


def pattern_of(height: int, width: int) -> np.ndarray:
    """`DITHER` over a picture of this size."""
    return np.tile(DITHER, (height // 4, width // 4))


def dithered(lab: np.ndarray, strength: float, pattern: np.ndarray | None = None) -> np.ndarray:
    """`lab` as rows of pixels, lighter and darker in the pattern of `DITHER`, or in this one."""
    if pattern is None:
        pattern = pattern_of(*lab.shape[:2])
    moved = lab.copy()
    moved[..., 0] += pattern * strength
    return moved


def paint(lab: np.ndarray, inks: np.ndarray) -> np.ndarray:
    """The nearest of `inks` for each pixel, as bytes."""
    flat = lab.reshape(-1, 3)
    nearest = distances(flat, GRID_LAB[inks]).argmin(1)
    return GRID[inks][nearest].reshape(lab.shape).astype(np.uint8)


def share_palettes(tiles: list[np.ndarray], count: int, tries: int = 24) -> tuple[list, list]:
    """Divides tiles, each the Oklab colours of its pixels, between `count` palettes.
    Gives the inks of each palette, and the palette of each tile."""
    # A tile counts once however often it is seen, or grass would take every ink.
    different = list({tile.tobytes(): tile for tile in tiles}.values())
    with concurrent.futures.ProcessPoolExecutor(WORKERS) as pool:
        found = list(pool.map(functools.partial(_share, different, count), range(tries)))
    inks = min(found, key=lambda each: each[0])[1]
    return inks, _costs(tiles, inks).argmin(1).tolist()


def _costs(tiles, palettes) -> np.ndarray:
    """How far each tile is from what it would be in each palette."""
    ends = np.cumsum([len(tile) for tile in tiles])[:-1]
    pixels = np.concatenate(tiles)
    near = [distances(pixels, GRID_LAB[inks]).min(1) for inks in palettes]
    return np.array([[part.sum() for part in np.split(each, ends)] for each in near]).T


def _share(tiles, count, seed, rounds=10) -> tuple[float, list]:
    """One way to divide them, and how far off it is altogether."""
    chance = np.random.default_rng(seed)
    looks = np.array([np.concatenate((tile.mean(0), tile.std(0))) for tile in tiles])
    seeds = looks[[chance.integers(len(looks))]]
    for _ in range(count - 1):
        far = distances(looks, seeds).min(1)
        seeds = np.vstack((seeds, looks[chance.choice(len(looks), p=far / far.sum())]))
    owner = distances(looks, seeds).argmin(1)
    best = (float("inf"), [])
    # How often each tile is asked: those that came out badly more often.
    voices = np.ones(len(tiles), int)
    for _ in range(rounds):
        groups = [[tiles[i] for i in np.flatnonzero(owner == n) for _ in range(voices[i])] or tiles
                  for n in range(count)]
        inks = [choose_inks(np.concatenate(group)) for group in groups]
        costs = _costs(tiles, inks)
        least = costs.min(1)
        # Squares, as one tile in wrong colours is seen before many that are a little off.
        best = min(best, (float((least ** 2).sum()), inks), key=lambda each: each[0])
        owner = costs.argmin(1)
        voices = np.clip(least / least.mean() * 2, 1, 12).astype(int)
    return best
