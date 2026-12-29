"""The burning name of the game, and the words at its end, from the renders of `logo.py`."""

import numpy as np

import blends
import inks
from core import INDEX, grown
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
    tone = (rows - LOGO_TOP) / LOGO_HIGH * (len(METAL.split()) - 1) - (shown - np.median(shown[face])) * 4
    out[face] = blends.ramp(METAL, tone[face], pattern[face] * 0.6)
    line = grown(grown(face), diagonal=True) & ~face
    out[line] = INDEX["ink"]
    return out
