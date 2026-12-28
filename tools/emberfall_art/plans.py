"""The plans of the areas, one letter for each cell of 16 pixels.

    .  grass          *  flowers        i  high grass     -  path
    :  sand           ~  water          T  trunk          Y  crown of a tree
    ^  mountain       n  hills          =  bridge         V  village
    O  cave mouth     >  stairs         s  sign           W  wood
    [R] roof          p  plaster        Q  window         D  door
    F  fence          w  well           u  brazier        C  crate
    c  counter        b  bed            _  floor          #  wall
    t  carpet         l  barrel         ,  cave floor     %  cave wall
    @  nothing        A  altar          X  crystal, and x above it
    M  masonry        L  lamp           m  market stall   g  cabbages
    a  anvil          h  bench          H  the same, seen from its end
    k  woodpile       f  tub of flowers |  banner on a pole

One can stand behind the uppermost pixels of a thing, but not in it, so what is
higher than its own cell closes the cells above it as well.
"""

import numpy as np


def layout(text):
    """The cells of a plan as an array."""
    return np.array([list(row) for row in text.strip("\n").split("\n")])


def corners(plan, letter, wide, deep):
    """The upper left cell of each block of `wide` by `deep` cells of one letter, as
    column and row. Blocks may touch one another anywhere."""
    taken = set()
    for y, x in np.argwhere(plan == letter).tolist():
        if (x, y) in taken:
            continue
        block = {(x + i, y + j) for i in range(wide) for j in range(deep)}
        if block & taken or (plan[y : y + deep, x : x + wide] == letter).sum() != wide * deep:
            raise ValueError(f"no whole block of {letter!r} at column {x}, row {y}")
        taken |= block
        yield x, y


VILLAGE = layout(
    """
YYYYYYYYYMMMMMMMMMMMMMMMMMMMMMMMMMMYYYYYYYYY
TYYTYYTYYMMMMMMMMMMMMMMMMMMMMMMMMMMYYTYYTYYT
YY[RRRRR]MMMMMMMMMMMMMMMMMMMMMMMMMM[RRRRR]YY
YT[RRRRR]MMMMMMMMMMMMMMMMMMMMMMMMMM[RRRRR]TY
TY[RRRRR]MMMMMMMMMMMMMMMMMMMMMMMMMM[RRRRR]YT
YYppppppp...MMMMMMMMMMMMMMMMMMMM...pppppppYY
YTppppppp...MMMMMMMMMDDMMMMMMMMM...pppppppTY
TYpQpDpQp...--------------------...pQpDpQpYT
YY...----------------------------------...YY
YT...----------------------------------...TY
TY.........*.L-f---|----|---f-L....*......YT
YY[RRRRR].....---hh------kk---.....[RRRRR]YY
YT[RRRRR].....----------------..*..[RRRRR]TY
TY[RRRRR].....--H----uu----H--..ww.[RRRRR]YT
YYppppppp.....--H----uu----H--..ww.pppppppYY
YTppppppp..C..----------------.....pppppppTY
TYpQpDpQp.....----------------.....pQpDpQpYT
YY...----------f------------f----------...YY
YT...----------------------------------...TY
TY............L-mmm------mmm-L..FFFFFFFFF.YT
YY..~~~~~~.....-mmm------mmm-...iiigggiii.YY
YT.~~~~~~~~....--------------...gggiiiggg.TY
TY.~~~~~~~~....-mmm------mmm-.............YT
YY..~~~~~~..*..-mmm------mmm-.............YY
YT.........*...*....----...*.....*........TY
TY[RRRRR]..[RRRRR]..----..[RRRRR]..[RRRRR]YT
YY[RRRRR]..[RRRRR]..----..[RRRRR]..[RRRRR]YY
YT[RRRRR]..[RRRRR]..----..[RRRRR]..[RRRRR]TY
TYppppppp..ppppppp..----..ppppppp..pppppppYT
YYppppppp..ppppppp..----..ppppppp..pppppppYY
YTpQpDpQp..pQpDpQp..----.spQpDpQp.apQpDpQpTY
TY...----------------------------------...YT
YY...----------------------------------...YY
MMMMMMMMMMMMMMMMMMMMM--MMMMMMMMMMMMMMMMMMMMM
MMMMMMMMMMMMMMMMMMMMM--MMMMMMMMMMMMMMMMMMMMM
MMMMMMMMMMMMMMMMMMMMM--MMMMMMMMMMMMMMMMMMMMM
MMMMMMMMMMMMMMMMMMMMM--MMMMMMMMMMMMMMMMMMMMM
TYYTYYTYYTYYTYYTYYTY.--.YTYYTYYTYYTYYTYYTYYT
YYTYYTYYTYYTYYTYYTYY.--.YYTYYTYYTYYTYYTYYTYY
YTYYTYYTYYTYYTYYTYYT.--.TYYTYYTYYTYYTYYTYYTY
"""
)

HOUSE = layout(
    """
##############
##############
##############
#bb________ll#
#bb_________l#
#____________#
#__cccccccc__#
#____________#
#l___tttt____#
#____tttt___l#
#____tttt____#
######__######
"""
)
