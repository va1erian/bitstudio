"""Where everything is on First Furrow."""

import roads
from space import TEXTURE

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
# What stands in each square as large as the texture of the ground, by its letter.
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
# The letters, and where in its square a thing stands: always at the same place of the
# texture, so that all of its kind share their tiles.
STANDS = {"H": ("house", (56, 8)), "B": ("barn", (48, 24)), "T": ("tower", (40, 40)),
          "p": ("pine", (24, 56)), "o": ("oak", (48, 24)), "r": ("rocks", (40, 40)),
          "h": ("hay", (16, 56))}
PLACES = [(name, (column * TEXTURE + x, row * TEXTURE + y))
          for row, line in enumerate(SQUARES) for column, letter in enumerate(line)
          if letter in STANDS for name, (x, y) in [STANDS[letter]]]
