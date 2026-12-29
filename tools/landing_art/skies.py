"""What is far behind a place, in few clean colours. A render that is reduced to the nearest inks gets
dots all over when it is as dark and as pale as things far away are. So each piece of this module is
clay, whose light says how far along a ramp of colours a pixel is, as with the sprites.
Areas are even and have clear edges: nothing is dotted."""

import warnings

import numpy as np

import inks
import paintings

# From the shadow to the light. Every colour is one a Mega Drive has. The pieces of one place share
# some: in an arena the ground needs a few of the 15 as well.
RAMPS = {
    # The farther a tree is, the more mist is before it.
    "junglefar": ("343434", "345734", "345757", "577457", "749074", "90ac74"),
    "fallsfar": ("343434", "343457", "345757", "577474", "5790ac", "90ceff"),
    "trainfar": ("000034", "343434", "343457", "573474", "745790"),
    "worksfar": ("343434", "573434", "743434", "905734", "ce7434", "ffac57"),
    "labfar": ("343434", "343457", "345757", "347474", "57ac90", "90ffce"),
    "shaftfar": ("343434", "343457", "345757", "577474", "74ac90"),
    "nestfar": ("343434", "573434", "573457", "743457", "905757", "ce7474"),
    "hivefar": ("343434", "343457", "573474", "745790", "ac57ac", "ce90ce"),
}
# Above 1 most of a piece is in the shadow, and only what turns to the sun is light.
MOODS = {"worksfar": 6.0, "nestfar": 1.7, "shaftfar": 1.6, "fallsfar": 0.9, "junglefar": 1.2}


def numbers(name: str) -> np.ndarray:
    """The colours of a ramp as numbers in `inks.GRID`."""
    return numbered(RAMPS[name])


def numbered(names) -> np.ndarray:
    """Colours like `ac7474` as numbers in `inks.GRID`."""
    colors = [[int(color[i:i + 2], 16) for i in (0, 2, 4)] for color in names]
    return np.array([int(((inks.GRID - color) ** 2).sum(1).argmin()) for color in colors])


def swapped(light: np.ndarray, pairs) -> np.ndarray:
    """A picture with some colours in the place of others, each pair as in `RAMPS`."""
    out = light.copy()
    for old, new in pairs:
        before, after = inks.to_linear(inks.GRID[numbered((old, new))])
        out[np.isclose(light, before, atol=1e-6).all(-1)] = after
    return out


def palette(names) -> np.ndarray:
    """All colours of some pieces, and black."""
    return np.unique(np.concatenate([[0], *(numbers(name) for name in names)]))


def shaded(name: str, light: np.ndarray, there: np.ndarray) -> np.ndarray:
    """A piece as light again, in the colours of its ramp."""
    shade = inks.to_lab(light)[..., 0]
    low, high = np.percentile(shade[there], (4, 97))
    part = np.clip((shade - low) / (high - low), 0, 1) ** MOODS.get(name, 1)
    return _along(name, _calm(np.where(there, part, np.nan)))


def _calm(part: np.ndarray, rounds=2) -> np.ndarray:
    """The middle one of the nine pixels around each, so that there are areas with clear edges: single
    pixels of another colour look like dirt where there are so few colours. What is not there is NaN,
    and does not count."""
    for _ in range(rounds):
        framed = np.pad(part, 1, mode="wrap")
        around = [framed[y:y + part.shape[0], x:x + part.shape[1]] for y in range(3) for x in range(3)]
        with warnings.catch_warnings():
            # Where nothing is at all.
            warnings.simplefilter("ignore", RuntimeWarning)
            part = np.where(np.isnan(part), np.nan, np.nanmedian(around, axis=0))
    return np.nan_to_num(part)


def _along(name: str, part: np.ndarray) -> np.ndarray:
    ramp = numbers(name)
    if paintings.in_full():
        return inks.to_linear(inks.mixed(inks.GRID[ramp], part * len(ramp) - 0.5))
    step = np.clip(np.floor(part * len(ramp)), 0, len(ramp) - 1).astype(int)
    return inks.to_linear(inks.GRID[ramp[step]])
