"""From renders to the colours of the sprites."""

import pathlib

import numpy as np
from PIL import Image

import inks
import paintings
from colors import LOOKS, STEP, ramp
from space import SAMPLES

RENDERS = pathlib.Path(__file__).parents[2] / "target/landing_art"
# The light on white clay at which a material shows its first and its last colour, and how
# wide the dither is between two of them.
DARK, BRIGHT = 0.07, 0.80
MIXED = 0.3


def _samples(name: str) -> np.ndarray:
    """A render with all samples of a pixel along the last but one axis."""
    picture = np.asarray(Image.open(RENDERS / f"{name}.png").convert("RGBA"), float) / 255
    rows, columns = picture.shape[0] // SAMPLES, picture.shape[1] // SAMPLES
    split = picture.reshape(rows, SAMPLES, columns, SAMPLES, 4)
    return split.swapaxes(1, 2).reshape(rows, columns, SAMPLES ** 2, 4)


def _materials(name: str) -> tuple[np.ndarray, np.ndarray]:
    """The number of the material of each sample of a render, and of most of each pixel; -1 is none."""
    looks = _samples(f"{name}-looks")
    number = np.round(looks[..., 0] * 255 / STEP).astype(int) * (looks[..., 3] > 0.5) - 1
    share = np.stack([(number == n).mean(-1) for n in range(len(LOOKS))], -1)
    return number, np.where(share.sum(-1) >= 0.5, share.argmax(-1), -1)


def chart(name: str) -> np.ndarray:
    """A pose as RGBA, in which each material has one flat colour: where everything is, and nothing of its light."""
    _, best = _materials(name)
    out = np.zeros((*best.shape, 4), np.uint8)
    for n, look in enumerate(LOOKS):
        out[best == n] = (*ramp(look)[-2], 255)
    return outlined(out, best)


def sprite(name: str, line=True) -> np.ndarray:
    """A render as RGBA in the colours of its materials, with a line around it where it is in the shade."""
    light = _samples(name)
    number, best = _materials(name)
    bright = inks.to_linear(light[..., :3] * 255) @ (0.2126, 0.7152, 0.0722)
    own = number == best[..., None]
    value = (bright * own).sum(-1) / np.maximum(own.sum(-1), 1)
    # Eyes see steps of light, not its amount.
    part = np.clip((np.sqrt(value) - DARK ** 0.5) / (BRIGHT ** 0.5 - DARK ** 0.5), 0, 1)
    height, width = best.shape
    part_dither = np.tile(inks.DITHER, (height // 4 + 1, width // 4 + 1))[:height, :width] * MIXED
    out = np.zeros((height, width, 4), np.uint8)
    for n, look in enumerate(LOOKS):
        here = best == n
        if here.any():
            colors = np.array(ramp(look))
            place = part[here] * (len(colors) - 1)
            step = np.clip(np.round(place + part_dither[here]), 0, len(colors) - 1).astype(int)
            out[here, :3] = inks.mixed(colors, place) if paintings.in_full() else colors[step]
            out[here, 3] = 255
    return outlined(out, best) if line else out


def outlined(picture: np.ndarray, best: np.ndarray) -> np.ndarray:
    """`picture` with a line below and to the right, in the darkest colour of what it goes around.
    The side towards the sun has none, so that the light eats into it."""
    out = picture.copy()
    dark = np.array([ramp(look)[0] for look in LOOKS])
    for axis in (0, 1):
        beside = np.roll(best, 1, axis)
        beside[(0,) if axis == 0 else (slice(None), 0)] = -1
        free = (out[..., 3] == 0) & (beside >= 0)
        out[free, :3] = dark[beside[free]]
        out[free, 3] = 255
    return out


def sheet(pictures: list[np.ndarray], in_row: int = 0) -> np.ndarray:
    """Pictures of one size side by side, in rows of at most 1024 pixels."""
    in_row = in_row or min(len(pictures), 1024 // pictures[0].shape[1])
    empty = np.zeros_like(pictures[0])
    rows = [pictures[i:i + in_row] for i in range(0, len(pictures), in_row)]
    return np.vstack([np.hstack(row + [empty] * (in_row - len(row))) for row in rows])
