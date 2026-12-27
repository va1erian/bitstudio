"""The Proving Ground: a track with everything a road can have, to try how cars drive. It stays
grey."""

import roads
import track

GROUND = roads.world((
    "se    we    start we    we    ws    grass grass",
    "ns    grass grass grass grass ns    se    ws",
    "ne    we    we    ws    grass ns    ns    ns",
    "grass grass grass ns    grass ns    ns    ns",
    "grass se!   we    x     we    x     wn    ns",
    "grass ns    grass ns    grass ns    grass ns",
    "grass ne!   we    wn!   grass ne    we    wn",
    "grass grass grass grass grass grass grass grass",
))
FEATURES = (
    ("pad", (4, 0), "we"), ("mound", (5, 2), "ns"), ("mud", (6, 6), "we"),
    ("water", (7, 4), "ns"), ("leap", (5, 4), "we"),
    ("ice", (3, 3), "ns"), ("ice", (3, 2), "ws"), ("ice", (2, 2), "we"), ("ice", (1, 2), "we"),
    ("ice", (0, 2), "ne"), ("pad", (0, 1), "ns"),
)
GRAVEL = ((5, 0), (5, 1), (7, 3), (7, 2), (7, 1))
# From which side the road comes to a leap.
LEAPS = frozenset({((5, 4), "e")})
TRACK = track.Track("proving", "proving", GROUND, FEATURES, GRAVEL, LEAPS, ((5, 5), (1, 5), (1, 0)))
