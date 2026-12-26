"""The picture of the title: the render before a sky that costs few tiles."""

import numpy as np

import inks as colors
from space import TITLE

TILE = 8
# The font has the fourth palette.
PALETTES = 3
# The light of the sky, at the top and at the hills.
HIGH, LOW = np.array((0.13, 0.30, 0.64)), np.array((0.62, 0.72, 0.80))
HILLS = 118


def picture(renders) -> np.ndarray:
    """The title in the colours of the consoles, as RGBA."""
    width, height = TITLE
    light, cover = renders.over("title")
    down = np.clip(np.arange(height) / HILLS, 0, 1)[:, None, None]
    shown = light + (HIGH + (LOW - HIGH) * down) * (1 - cover[..., None])
    lab = colors.dithered(colors.to_lab(shown), 0.05)
    spots = [np.s_[y:y + TILE, x:x + TILE]
             for y in range(0, height, TILE) for x in range(0, width, TILE)]
    inks, owners = colors.share_palettes([lab[spot].reshape(-1, 3) for spot in spots], PALETTES)
    made = np.full((height, width, 4), 255, np.uint8)
    for spot, owner in zip(spots, owners):
        made[spot][..., :3] = colors.paint(lab[spot], inks[owner])
    return made
