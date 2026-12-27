"""Where everything is on First Furrow."""

import roads
import track

# The pieces of the ground: see `roads.py`.
GROUND = roads.world((
    "grass grass grass grass se%   we%n  ws%   grass",
    "grass grass grass se%   wn%   grass ns%e  grass",
    "grass grass se%   wn%   grass Se%   wn%   grass",
    "se!   wEn   Wn%   grass grass Nse   grass grass",
    "ne!   ws    grass grass se    wn    grass grass",
    "se    wn    grass grass ne    we    we    ws!",
    "ne!   we    we    start we    we    we    wn!",
    "grass grass grass grass grass grass grass grass",
))
SQUARES = (
    ".............p..",
    "..p...Ho..hp..h.",
    "...H.....p..h...",
    "..oh.p...o.....p",
    "..........H..p.h",
    "p..p...p.......o",
    "h........o...o..",
    "..p..ph.B...ph..",
    "...Bo..T.....BH.",
    "p......p..ph....",
    "B...p...h...H...",
    "..p..To.p...hp..",
    "................",
    "p....p.....hp...",
    "h.o.h...ho.....T",
    "....po...p....op",
)
STANDS = {"H": ("house", (56, 8)), "B": ("barn", (48, 24)), "T": ("tower", (40, 40)),
          "p": ("pine", (24, 56)), "o": ("oak", (48, 24)), "r": ("rocks", (40, 40)),
          "h": ("hay", (16, 56))}

TRACK = track.Track("land", "world", GROUND, lumps=((6, 5), (3, 1), (1, 6)),
                    things=track.things(SQUARES, STANDS), place="meadow")
