"""Makes a world fit into video memory: of tiles that look nearly the same, one is left. One that
is mirrored needs no memory of its own."""

import numpy as np

import inks as colors
from space import TILE

# What tells a pixel with nothing in it from any colour.
NOTHING = 9.0
# The ways to show a tile: as it is, and in a mirror. Each one undoes itself.
WAYS = (np.s_[:, :], np.s_[::-1, :], np.s_[:, ::-1], np.s_[::-1, ::-1])


def merge(layers: list[np.ndarray], most: int) -> list[np.ndarray]:
    """The playfields with at most so many different tiles. The rarer of the two that are most
    alike is replaced by the other one, again and again."""
    spots: dict[bytes, list] = {}
    for layer in layers:
        for y in range(0, layer.shape[0], TILE):
            for x in range(0, layer.shape[1], TILE):
                spot = layer[y:y + TILE, x:x + TILE]
                # Seen in such a way that all that are the same are together.
                spot = min((spot[way] for way in WAYS), key=np.ndarray.tobytes)
                spots.setdefault(spot.tobytes(), []).append(spot)
    kept = list(spots.values())
    looks = [np.array([_look(places[0][way]) for places in kept]) for way in WAYS]
    aways = np.array([_distances(looks[0], each) for each in looks])
    ways, away = aways.argmin(0), aways.min(0)
    np.fill_diagonal(away, np.inf)
    seen = np.array([len(places) for places in kept])
    for _ in range(len(kept) - most):
        one, other = np.unravel_index(away.argmin(), away.shape)
        gone, stays = (one, other) if seen[one] <= seen[other] else (other, one)
        way = WAYS[ways[one, other]]
        look = kept[stays][0][way].copy()
        for spot in kept[gone]:
            spot[:] = look
        # Or it would be written over again if the one that stays is replaced later.
        kept[stays] += [spot[way] for spot in kept[gone]]
        seen[stays] += seen[gone]
        away[gone], away[:, gone] = np.inf, np.inf
    return layers


def _look(tile: np.ndarray) -> np.ndarray:
    lab = colors.to_lab(colors.to_linear(tile[..., :3]))
    return np.where(tile[..., 3:] > 0, lab, NOTHING).ravel()


def _distances(looks: np.ndarray, others: np.ndarray) -> np.ndarray:
    """How far each one is from each of the others."""
    return (looks ** 2).sum(1)[:, None] + (others ** 2).sum(1)[None] - 2 * looks @ others.T
