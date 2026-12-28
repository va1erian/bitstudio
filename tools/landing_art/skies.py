"""What is far behind a place, in few clean colours. A render that is reduced to the nearest inks gets
dots all over when it is as dark and as pale as things far away are. So each piece of this module is
clay, whose light says how far along a ramp of colours a pixel is, as with the sprites.
Areas are even and have clear edges: nothing is dotted."""

import warnings

import numpy as np

import inks

# From the shadow to the light. Every colour is one a Mega Drive has. The pieces of one place share
# some: in an arena the ground needs a few of the 15 as well.
RAMPS = {
    "clouds": ("573457", "745774", "905774", "ac7474", "ce9074", "ffac74"),
    "ridge": ("745774", "905774", "ac7474"),
    "cliffs": ("343457", "573457", "745774", "ac7474"),
    "fleet": ("000000", "343434", "343457", "905774"),
    "sea": ("343457", "345774", "577490", "ac7474", "ffac74"),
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
MOODS = {"clouds": 1.5, "ridge": 1.2, "cliffs": 1.3, "worksfar": 6.0, "nestfar": 1.7, "shaftfar": 1.6, "fallsfar": 0.9, "junglefar": 1.2}


def numbers(name: str) -> np.ndarray:
    """The colours of a ramp as numbers in `inks.GRID`."""
    colors = [[int(color[i:i + 2], 16) for i in (0, 2, 4)] for color in RAMPS[name]]
    return np.array([int(((inks.GRID - color) ** 2).sum(1).argmin()) for color in colors])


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
    step = np.clip(np.floor(part * len(ramp)), 0, len(ramp) - 1).astype(int)
    return inks.to_linear(inks.GRID[ramp[step]])


def sea(width=128, height=80) -> tuple[np.ndarray, np.ndarray]:
    """Water up to the horizon, which is its first row: waves are longer and farther apart the
    nearer they are. It repeats after `width`."""
    x = np.arange(width) * 2 * np.pi / width
    part = np.zeros((height, width))
    for row in range(height):
        # What is far is close together.
        deep = 26 * np.log1p(row / 7)
        near = min(row / 40, 1.0)
        waves = np.sin(deep * 1.9 + 1.3 * np.sin(2 * x + row * 0.21) + 0.8 * np.sin(5 * x - row * 0.33))
        chop = np.sin((9 - 4 * near) // 1 * x + deep * 2.7 + 2 * np.sin(3 * x + row * 0.15))
        part[row] = 0.42 - 0.22 * near + 0.15 * waves + 0.08 * chop
        # The sun lies on it.
        part[row] += 0.34 * np.exp(-row / 9)
    return _along("sea", part), np.ones((height, width), bool)
