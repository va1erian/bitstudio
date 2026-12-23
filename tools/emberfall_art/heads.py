"""Faces, and the hair and hats that make somebody of them.

A head is 18 pixels wide and 18 high. It is drawn as seen from the front, from
behind and from its left side.
"""

from core import blank, grid, paste
from folk_heads import FOLK

KEY = {
    "k": "line", "s": "skin", "m": "tan", "b": "brown", "d": "dark", "y": "gold", "w": "white", "t": "steel",
    "T": "iron", "r": "red", "R": "wine", "u": "blue", "U": "navy", "g": "green", "G": "pine", "K": "ink",
}

FRONT = """
................
....kkkkkkkk....
..kkssssssssmk..
.kssssssssssmmk.
.kssssssssssmmk.
.kssssssssssmmk.
.kssssssssssmmk.
kmssssssssssmmmk
kmssKKssssKKmmmk
kmsswKssssKwmmmk
kkssUKssssUKmmkk
.kssssssssssmmk.
.kmssssmmsssmmk.
..kmsssssssmmk..
...kkmmmmmmkk...
"""

SIDE = """
................
....kkkkkkk.....
..kkssssssskk...
.kssssssssssmk..
.kssssssssssmk..
.kssssssssssmk..
.ksssssssssssmk.
.ksssssssssssmk.
.ksKKssssssssmk.
.kswKsssssmmsmk.
kssUKssssmbmsmk.
ksssssssssmmsmk.
.kbssssssssmmk..
..ksssssssmmk...
...kkmmmmmkk....
"""

HAIR = {
    # Bran: a steel helmet with a red plume.
    "knight": (
        """
........rrR.......
.......rrrRR......
......kkrrRkk.....
....kkwwtRttTkk...
...kwwtttRttttTk..
..kwwttttTtttttTk.
..kwtttttTttttTTk.
.kwwtttttTtttttTTk
.kwttttttTtttttTTk
.kyyyyyyyyyyyyybbk
.kwtk........kTTTk
.kttk........kTTTk
.kttk........kTTTk
.kttk........kTTTk
..kttk......kTTTk.
..kkTTk....kTTTkk.
....kkk....kkkk...
""",
        """
........rrR.......
.......rrrRR......
......kkrrRkk.....
....kkwwrrRtTkk...
...kwwttrrRtttTk..
..kwwtttrrRttttTk.
..kwttttrrRtttTTk.
.kwwttttrrRttttTTk
.kwtttttrrRttttTTk
.kwtttttrrRttttTTk
.kyyyyyyyrRyyyybbk
.kwtttttttttttTTTk
.kttttttttttttTTTk
.kttttttttttttTTTk
..kttttttttttTTTk.
..kkttttttttTTTkk.
...kkTTTTTTTTTkk..
""",
        """
........rrrrR.....
......rrrrrrrRR...
.....rrkkkkrrrRR..
....kkwwtttkkrrRR.
...kwwttttttTkrRR.
..kwwttttttttTkRR.
..kwtttttttttTTkR.
..kwttttttttttTkR.
..kwttttttttttTTk.
..kyyyyyyyyyyybbk.
..kkk...kwtttttTk.
........kwttttTTk.
........kttttTTTk.
........kttttTTTk.
.........kttTTTk..
.........kkTTTkk..
..........kkkk....
""",
    ),
    # Finn: a green hood, and brown hair under it.
    "ranger": (
        """
..................
.......kkkk.......
.....kkgggGkk.....
....kgggggggGk....
...kgggggggggGk...
..kggggggggggGGk..
..kggggGGGGggGGk..
.kgggGGbbbbGGgGGk.
.kggGbbbbbbbbGGGk.
.kgGbbdbbdbbdbGGk.
.kgGd..b..b..dGGk.
.kgGd........dGGk.
.kgGk........kGGk.
.kggGk......kGGGk.
..kggGk....kGGGk..
..kkggGGGGGGGGkk..
....kkkkkkkkkk....
""",
        """
..................
.......kkkk.......
.....kkgggGkk.....
....kgggggggGk....
...kgggggggggGk...
..kggggggggggGGk..
..kgggggggggggGk..
.kggggggggggggGGk.
.kggggggggggggGGk.
.kggggggggggggGGk.
.kgggggggggggGGGk.
.kgggggggggggGGGk.
.kggggggggggGGGGk.
.kgggggggggGGGGGk.
..kgggggggGGGGGk..
..kkggggGGGGGGkk..
....kkkkGGkkkk....
""",
        """
..................
.......kkkk.......
.....kkggggkk.....
....kgggggggGkk...
...kgggggggggGGk..
..kggggggggggggGk.
..kgGGGgggggggGGk.
..kGbbbGGggggggGGk
..kbbbbbbGgggggGGk
..kbdbbdbbGggggGGk
..k.b.dbbbGggggGGk
........bdGgggGGGk
........kGgggGGGk.
.......kGggggGGGk.
......kGgggGGGGk..
......kkgGGGGGkk..
........kkkkkk....
""",
    ),
    # Lyra: a wide blue hat over long golden hair.
    "mage": (
        """
.........kkk......
........kuuUk.....
.......kuuuUUk....
......kuuuuUUk....
......kuuuuuUUk...
.....kuuuuuuUUk...
.....kyyyyyyybk...
..kkkbbbbbbbbbkkk.
.kuuuuuuuuuuuuuUUk
kuuuuuuuuuuuuUUUUk
.kkUUUUUUUUUUUUkk.
.kyyk........kyyk.
.kyyk........kybk.
.kyyyk......kyybk.
.kyyyk......kyybk.
.kyybkk....kkybbk.
..kybk......kybk..
...kk........kk...
""",
        """
.........kkk......
........kuuUk.....
.......kuuuUUk....
......kuuuuUUk....
......kuuuuuUUk...
.....kuuuuuuUUk...
.....kyyyyyyybk...
..kkkbbbbbbbbbkkk.
.kuuuuuuuuuuuuuUUk
kuuuuuuuuuuuuUUUUk
.kkUUUUUUUUUUUUkk.
.kyyyyyyyyyyyyybk.
.kyyyyyybyyyyyybk.
.kyybyyybyyybyybk.
.kyybyyybyyybybbk.
.kyybbyybyybbybbk.
..kybyyybyyybybk..
..kybyybbbyybybk..
""",
        """
...........kkk....
..........kuuUkk..
.........kuuuUUUk.
........kuuuuUkkk.
.......kuuuuUUk...
......kuuuuuUUk...
......kyyyyyybk...
...kkkbbbbbbbbkkk.
.kkuuuuuuuuuuuuUUk
kuuuuuuuuuuuuUUUUk
.kkUUUUUUUUUUUUkk.
..k.....yyyyyyyk..
........kyyyyyybk.
.........kyybyybk.
.........kyybyybk.
.........kyybyybk.
.........kybyybk..
.........kybybbk..
""",
    ),
}

HAIR.update(FOLK)


def head(who, view):
    """A head from the front (0), from behind (1) or from its left side (2)."""
    out = blank(18, 18)
    face = SIDE if view == 2 else FRONT
    if view != 1:
        # A wide hat is narrower above its brim than a head is.
        top = 7 if who in ("mage", "farmer", "guard") else 0
        paste(out, grid(face, KEY)[top:], 1, 2 + top)
    hair = HAIR[who][view]
    paste(out, grid(hair, KEY), 0, 0)
    return out
