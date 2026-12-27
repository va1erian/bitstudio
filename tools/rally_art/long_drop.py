"""Where everything is on Long Drop, in the quarry: three crossings, and a leap over each. Two
of them come one after the other, down the longest straight."""

import roads
import track

# The pieces of the ground: see `roads.py`.
GROUND = roads.world((
    "se    start wEs   WS    grass grass grass grass",
    "ns    grass grass Nsw   grass Se%   we%n  wS%",
    "ns    grass grass ns    grass Nse   grass Nsw",
    "ne    we    we    x     we    x     we    wn!",
    "grass grass grass ns    grass ns    grass grass",
    "se!   we    we    x     we    wn    grass grass",
    "nSe   grass grass ns    grass grass grass grass",
    "NE    Wen   we    wn!   grass grass grass grass",
))
SQUARES = (
    "b......cb.S...c.",
    "............cL..",
    "..b..b....L....b",
    ".....c..Lc..L..S",
    "..L.....b...C...",
    "..b..b......c...",
    "................",
    ".c..c........cb.",
    "C...L...bc..C...",
    ".....S......b...",
    ".............c..",
    "..c..c....cC..L.",
    "....Lb...b..Lb..",
    "..C.c....S...cCb",
    ".........cL.bL.S",
    "..c...b...C.....",
)
STANDS = {"C": ("crane", (41, 40)), "S": ("shed", (50, 33)), "L": ("cut", (51, 46)),
          "b": ("boulder", (32, 48)), "c": ("cone", (24, 56))}

TRACK = track.Track(
    "quarry", "quarry", GROUND,
    features=(("leap", (3, 3), "ns"), ("leap", (3, 5), "ns"), ("leap", (5, 3), "ns")),
    gravel=tuple((column, row) for row, line in enumerate(GROUND) for column, kind in enumerate(line)
                 if kind != "grass"),
    leaps=frozenset({((3, 3), "n"), ((3, 5), "n"), ((5, 3), "s")}),
    lumps=((2, 7), (4, 5), (2, 3)), things=track.things(SQUARES, STANDS), place="quarry")
