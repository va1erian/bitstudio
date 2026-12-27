"""The space that the renders, the scenery and the game share.

Lengths are in pixels: one step to the east is one pixel to the right. The camera
looks north and down, so a step to the south is only `SQUASH` pixels down, and a
step up is `LIFT` pixels up. Imported by Blender's Python and by the other one.
"""

import math

# The sine of the camera's height above the horizon.
SQUASH = 0.75
LIFT = math.sqrt(1 - SQUASH ** 2)
# Towards the sun: from the left, a little before the scene.
SUN = (-0.70, -0.28, 0.80)

# Renders are this many times as large as the pictures.
SAMPLES = 4

# The world repeats after this many pixels.
WORLD = (1024, 1024)
# A piece of the ground on the screen, and what its grass and earth repeat after.
CELL = 128
TEXTURE = 64
TILE = 8
# Half the width of the road: room for three or four cars.
ROAD = 28

# The size of the models next to what `models.py` says.
SCALE = 0.75

HEADINGS = 16
PAINTS = ("red", "black", "white", "yellow", "violet", "blue")
CAR_SIDE = 24
# Where a car stands in its picture, and how far it reaches from there in any
# heading: up, down, and to either side. `compose.py` checks it.
CAR_AT = (10, 16)
CAR_UP, CAR_DOWN, CAR_WIDE = 15, 6, 10
DUST_SIDE = 16
DUST_FRAMES = 4

# For each thing that stands in the scenery: the size of its picture, where in it
# the thing stands, and half of the ground it takes, to the east and to the south.
THINGS = {
    "house": ((80, 68), (32, 44), (17, 13)),
    "barn": ((92, 74), (34, 50), (19, 16)),
    "tower": ((86, 74), (20, 62), (9, 9)),
    "pine": ((56, 50), (16, 40), (4, 4)),
    "oak": ((68, 50), (22, 38), (5, 5)),
    "rocks": ((50, 32), (20, 20), (11, 8)),
    "hay": ((38, 26), (14, 17), (7, 6)),
    "crane": ((110, 100), (36, 82), (12, 12)),
    "shed": ((80, 60), (32, 38), (14, 10)),
    "cut": ((92, 68), (34, 42), (21, 13)),
    "boulder": ((46, 34), (18, 22), (9, 8)),
    "cone": ((24, 24), (7, 18), (3, 3)),
}

# The picture of the title, as large as the widest screen, and the signs of a race.
TITLE = (320, 224)
SIGNS = {"1": (16, 16), "2": (16, 16), "3": (16, 16), "4": (16, 16), "5": (16, 16),
         "6": (16, 16), "GO": (32, 16)}
