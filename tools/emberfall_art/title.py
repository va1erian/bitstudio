"""The burning name of the game, and the words at its end, from the renders of `logo.py`."""

import numpy as np

import inks
from core import INDEX, grown, ids
from develop import light, materials, person
from looks import LOOKS
from space import LOGO_HIGH, LOGO_TOP

# What the metal is from its top to its foot, molten above and dark below.
METAL = "white gold gold ember ember red wine"


def logo(name="logo"):
    """Fire as it is drawn elsewhere, and letters whose colour is that of their height,
    lighter and darker with the light."""
    out = person(name)
    best, number = materials(name)
    face = best == list(LOOKS).index("metal")
    shown = light(name, best, number)
    rows = np.indices(face.shape)[0]
    pattern = np.tile(inks.DITHER, (face.shape[0] // 4, face.shape[1] // 4))
    names = ids(METAL)
    tone = (rows - LOGO_TOP) / LOGO_HIGH * (len(names) - 1) - (shown - np.median(shown[face])) * 4 + pattern * 0.6
    out[face] = names[np.clip(np.round(tone), 0, len(names) - 1).astype(int)][face]
    line = grown(grown(face), diagonal=True) & ~face
    out[line] = INDEX["ink"]
    return out
