"""Makes a world fit into video memory: of tiles that look nearly the same, one is left."""

import numpy as np

import inks as colors
from space import TILE

# What tells a pixel with nothing in it from any colour.
NOTHING = 9.0


def merge(layers: list[np.ndarray], most: int) -> list[np.ndarray]:
    """The playfields with at most so many different tiles. The rarer of the two that are most
    alike is replaced by the other one, again and again."""
    spots: dict[bytes, list] = {}
    for layer in layers:
        for y in range(0, layer.shape[0], TILE):
            for x in range(0, layer.shape[1], TILE):
                spot = layer[y:y + TILE, x:x + TILE]
                spots.setdefault(spot.tobytes(), []).append(spot)
    kept = list(spots.values())
    looks = np.array([_look(places[0]) for places in kept])
    away = _distances(looks)
    seen = np.array([len(places) for places in kept])
    for _ in range(len(kept) - most):
        one, other = np.unravel_index(away.argmin(), away.shape)
        gone, stays = (one, other) if seen[one] <= seen[other] else (other, one)
        for spot in kept[gone]:
            spot[:] = kept[stays][0]
        # Or it would be written over again if the one that stays is replaced later.
        kept[stays] += kept[gone]
        seen[stays] += seen[gone]
        away[gone], away[:, gone] = np.inf, np.inf
    return layers


def _look(tile: np.ndarray) -> np.ndarray:
    lab = colors.to_lab(colors.to_linear(tile[..., :3]))
    return np.where(tile[..., 3:] > 0, lab, NOTHING).ravel()


def _distances(looks: np.ndarray) -> np.ndarray:
    """How far every two of them are apart, and nobody from themselves."""
    squares = (looks ** 2).sum(1)
    away = squares[:, None] + squares[None] - 2 * looks @ looks.T
    np.fill_diagonal(away, np.inf)
    return away
