"""The space that the models of Hard Landing and its pictures share. Imported by Blender's
Python and by the other one."""

import math

# Renders are this many times as large as the pictures.
SAMPLES = 4
# The camera looks at the front of things and a little down: what is further back is this
# much higher in the picture. What is high is `RISE` as high there.
BACK = 0.22
RISE = math.sqrt(1 - BACK ** 2)
# Towards the sun: from the left, above and before the scene.
SUN = (-0.45, -0.70, 0.80)
# Whoever looks to the right is turned a little towards us.
TOWARDS_US = -24
