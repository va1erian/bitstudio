"""Reduces pictures to what the game has: few pixels, and 15 colours and none."""

import pathlib

import numpy as np
from PIL import Image

import inks

# All machines show 32 levels of red, green and blue.
LEVELS = 31


def smaller(picture: np.ndarray, size: tuple) -> np.ndarray:
    """A picture of linear light with its coverage, as large as `size`."""
    wide, high = size
    down, across = picture.shape[0] // high, picture.shape[1] // wide
    parts = picture[:high * down, :wide * across].reshape(high, down, wide, across, 4)
    cover = parts[..., 3:]
    light = (parts[..., :3] * cover).sum((1, 3)) / np.maximum(cover.sum((1, 3)), 1e-6)
    return np.dstack((light, cover.mean((1, 3))))


def filled(picture: np.ndarray) -> np.ndarray:
    """The picture with what it lacks taken from beside it."""
    full = picture.copy()
    while (full[..., 3] < 0.5).any() and (full[..., 3] > 0.5).any():
        for axis, way in ((0, 1), (0, -1), (1, 1), (1, -1)):
            moved = np.roll(full, way, axis)
            lacks = (full[..., 3] < 0.5) & (moved[..., 3] >= 0.5)
            full[lacks] = moved[lacks]
    return full


def palette(lab: np.ndarray, count: int) -> np.ndarray:
    """The bytes of so many colours that show these pixels best."""
    chance = np.random.default_rng(2)
    points = lab if len(lab) < 6000 else lab[chance.choice(len(lab), 6000, replace=False)]
    centres = points[[0]]
    for _ in range(count - 1):
        far = inks.distances(points, centres).min(1) + 1e-9
        centres = np.vstack((centres, points[chance.choice(len(points), p=far / far.sum())]))
    for _ in range(16):
        nearest = inks.distances(points, centres).argmin(1)
        centres = np.array([points[nearest == i].mean(0) if (nearest == i).any() else centres[i] for i in range(count)])
    light = np.linalg.inv(inks.TO_CONES) @ ((np.linalg.inv(inks.TO_LAB) @ centres.T) ** 3)
    shown = to_shown(light.T)
    return np.round(np.round(shown * LEVELS) / LEVELS * 255).astype(np.uint8)


def to_shown(light: np.ndarray) -> np.ndarray:
    """sRGB from 0 to 1, from linear light."""
    light = np.clip(light, 0, 1)
    return np.where(light <= 0.0031308, light * 12.92, 1.055 * light ** (1 / 2.4) - 0.055)


def reduced(picture: np.ndarray, size: tuple, clear: bool = True, dither: float = 0.02, colors: int = 15) -> Image.Image:
    """The picture for the game. What is covered by less than half is not there, or, if one is not
    to look through, as what is beside it."""
    small = smaller(picture, size)
    if not clear:
        small = filled(small)
    seen = small[..., 3] > 0.5
    lab = inks.to_lab(small[..., :3])
    chosen = palette(lab[seen], colors)
    pattern = np.tile(inks.DITHER, (-(-size[1] // 4), -(-size[0] // 4)))[:size[1], :size[0]]
    moved = inks.dithered(lab, dither, pattern)
    nearest = inks.distances(moved.reshape(-1, 3), inks.to_lab(inks.to_linear(chosen))).argmin(1)
    pixels = np.zeros((*small.shape[:2], 4), np.uint8)
    pixels[..., :3] = chosen[nearest].reshape(*small.shape[:2], 3)
    pixels[..., 3] = 255
    pixels[~seen] = 0
    return Image.fromarray(pixels, "RGBA")


def write(picture: np.ndarray, size: tuple, path: pathlib.Path, **how) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    reduced(picture, size, **how).save(path, optimize=True)
