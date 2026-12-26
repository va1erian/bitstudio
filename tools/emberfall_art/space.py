"""The space that the models of Emberfall and its pictures share.

Lengths are in pixels: one step to the east is one pixel to the right. The camera
looks north and down, so a step to the south is `SQUASH` pixels down, and a step up
is `LIFT` pixels up. Imported by Blender's Python and by the other one.
"""

import math

# The sine of the camera's height above the horizon.
SQUASH = 0.6
LIFT = math.sqrt(1 - SQUASH ** 2)
# Towards the sun: from the left and before the scene, so that fronts are bright.
SUN = (-0.55, -0.60, 0.75)
# A higher sun for the shadows, so that few tiles have a part of one.
SHADOW_SUN = (-0.30, -0.22, 0.90)
# Renders are this many times as large as the pictures.
SAMPLES = 8

CELL = 16

# People are seen from lower than the ground they stand on, as in most games of the
# kind: from as high as that, large heads hide their faces and the bodies below.
PEOPLE_SQUASH = 0.34

# A picture of somebody who walks, and where in it they stand.
WALKER, WALKER_AT = (24, 32), (12, 29)
# Somebody in a fight, who has a weapon on the left.
FIGHTER, FIGHTER_AT = (32, 32), (18, 29)
# Somebody at the fire of the camp.
CAMPER_AT = (12, 28)

# Those who look to the left are turned this far, so that both eyes are seen.
SIDEWAYS = 54

# For each picture of a walk: how far they are turned, and what the feet do.
WALK = {
    "front": (0, "stand"), "front_step": (0, "step"),
    "back": (180, "stand"), "back_step": (180, "step"),
    "side": (SIDEWAYS, "stand"), "side_step": (SIDEWAYS, "step"), "side_other": (SIDEWAYS, "other"),
}
FIGHT = ("idle", "ready", "strike", "cast", "kneel", "fallen")

HEROES = ("knight", "ranger", "mage")
VILLAGE_FOLK = ("woman", "farmer", "guard")
HOUSE_FOLK = ("elder", "innkeeper", "merchant")

# Who sits at the camp, how far they are turned, and whether they nod.
CAMP = [(who, turn, nods) for who, turn in (("knight", SIDEWAYS), ("mage", SIDEWAYS), ("ranger", 180))
        for nods in (False, True)]

# What stands in the village and in the house: the size of its picture, and where in
# it the thing stands. The pictures have room for the shadow on the right.
THINGS = {
    "house": ((152, 112), (64, 104)), "chimney": ((24, 32), (8, 28)),
    "inn": ((16, 16), (8, 12)), "shop": ((16, 16), (8, 12)), "bow": ((16, 16), (8, 12)),
    "tree": ((56, 56), (20, 46)), "fence": ((88, 32), (40, 26)), "crate": ((32, 28), (12, 22)),
    "sign": ((36, 36), (14, 30)), "well": ((56, 64), (20, 52)), "brazier": ((64, 64), (24, 50)),
    "tuft": ((16, 16), (8, 13)), "daisies": ((16, 16), (8, 13)), "bells": ((16, 16), (8, 13)),
    "reeds": ((48, 40), (24, 28)),
    "shelf": ((56, 60), (24, 52)), "window": ((40, 48), (20, 44)), "hearth": ((72, 72), (32, 60)),
    "painting": ((24, 32), (12, 28)), "bed": ((48, 60), (20, 52)), "barrel": ((36, 36), (12, 28)),
    "counter": ((144, 40), (64, 32)), "bread": ((16, 16), (8, 12)), "jar": ((16, 16), (8, 13)),
    "potion": ((16, 16), (8, 13)), "book": ((16, 16), (8, 12)),
}
# Surfaces, which fill their pictures and repeat after 16 or 32 pixels.
SURFACES = {"ground": (448, 384), "boards": (96, 96), "wall": (96, 48), "rug": (80, 80), "beam": (80, 80), "mat": (32, 16)}


def people() -> list[str]:
    """The names of all renders of people."""
    walks = [f"{who}-{view}" for who in HEROES + VILLAGE_FOLK + HOUSE_FOLK for view in WALK]
    fights = [f"{who}-{pose}" for who in HEROES for pose in FIGHT]
    camps = [f"{who}-{'nod' if nods else 'sit'}" for who, _, nods in CAMP]
    return walks + fights + camps
