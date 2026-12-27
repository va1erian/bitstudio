"""Where everything is on Long Drop, in the quarry: three crossings, and a leap over each. Two
of them come one after the other, down the longest straight."""

import roads
import track

# The pieces of the ground: see `roads.py`.
GROUND = roads.world((
    "se    start we    ws    grass grass grass grass",
    "ns    grass grass ns    grass se    we    ws",
    "ns    grass grass ns    grass ns    grass ns",
    "ne    we    we    x     we    x     we    wn",
    "grass grass grass ns    grass ns    grass grass",
    "se    we    we    x     we    wn    grass grass",
    "ns    grass grass ns    grass grass grass grass",
    "ne    we    we    wn    grass grass grass grass",
))
SQUARES = (
    "c........b..L..b",
    "........b..C....",
    "..cL.c..c......c",
    "...b....L.......",
    "..C......b..S...",
    "....L...c...c...",
    "................",
    "...............c",
    ".L..b...L...C...",
    "...c....b.....c.",
    "c...........L...",
    ".............b..",
    "..S..L..b..C..b.",
    "...bc....L....L.",
    ".........c..b...",
    "c......cL..S...b",
)
STANDS = {"C": ("crane", (41, 40)), "S": ("shed", (50, 33)), "L": ("cut", (51, 46)),
          "b": ("boulder", (32, 48)), "c": ("cone", (24, 56))}

TRACK = track.Track(
    "quarry", "quarry", GROUND,
    features=(("leap", (3, 3), "ns"), ("leap", (3, 5), "ns"), ("leap", (5, 3), "ns")),
    gravel=tuple((column, row) for row, line in enumerate(GROUND) for column, kind in enumerate(line)
                 if kind != "grass"),
    leaps=frozenset({((3, 3), "n"), ((3, 5), "n"), ((5, 3), "s")}),
    lumps=((3, 1), (1, 5), (1, 3)), things=track.things(SQUARES, STANDS), place="quarry")
