"""Where everything is on First Furrow."""

import roads
import track

# The pieces of the ground: see `roads.py`.
GROUND = roads.world((
    "se    we    we    ws    grass se    ws    grass",
    "ns    grass grass ne    we    wn    ns    grass",
    "ne    ws    grass grass grass grass ns    grass",
    "grass ns    grass se    ws    grass ns    grass",
    "se    wn    grass ns    ne    we    wn    grass",
    "ns    grass grass ne    we    we    ws    grass",
    "ne    we    start we    we    we    wn    grass",
    "grass grass grass grass grass grass grass grass",
))
SQUARES = (
    "p.......h.o...p.",
    "..p.rh...p....h.",
    "...H.o........B.",
    "..ph..rp...h...p",
    "....B...H.o...T.",
    "p....r.p.T.p..h.",
    ".h..p.....ro...p",
    "p....o....p...H.",
    "p...B.........r.",
    "..hp....p.r.h..p",
    "..r.H.........o.",
    "..ph.r.p.rhp....",
    "..............T.",
    "p.h...p.....h..p",
    "...o....H..o....",
    "h....r...p...p..",
)
STANDS = {"H": ("house", (56, 8)), "B": ("barn", (48, 24)), "T": ("tower", (40, 40)),
          "p": ("pine", (24, 56)), "o": ("oak", (48, 24)), "r": ("rocks", (40, 40)),
          "h": ("hay", (16, 56))}

TRACK = track.Track("land", "world", GROUND, lumps=((6, 3), (1, 0), (0, 5)),
                    things=track.things(SQUARES, STANDS), place="meadow")
