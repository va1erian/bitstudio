"""The plans of the Frostmark and of its town, as in `plans.py`, with letters of their own:

    .  snow           *  blades of grass  i  high grass    -  path
    ~  water          =  planks           I  ice           o  ice that floats
    W  wood           T  fir              ^  mountain      n  mound of snow
    H  town           t  ruined tower     X  tower of ice  s  sign
    [R] roof          p  plaster          Q  window        D  door
    L  lighthouse     N  nets             k  boat ashore   M  boat in the harbour
"""

from plans import layout

HAVEN = layout(
    """
~~~~~~~~~~TTTTTTTTTTTTTTTTTTTTTT
~~~~~~~~~TTTTTTTTTTTTTTTTTTTTTTT
~~~~~~~~~.[RRRRR]TTT.[RRRRR]TTTT
~~~~~~~~..[RRRRR]....[RRRRR].TTT
~~~~~~~~..[RRRRR]....[RRRRR].TTT
~~~~~~~...ppppppp..*.ppppppp..TT
~~~~~~~.k.ppppppp....ppppppp..TT
~~M~~~~...pQpDpQp.*..pQpDpQp.*TT
~~~~~~~*.------------------...TT
~~~~~~...---...-----...----.*.TT
~~======-------..LLL-----...TTTT
~~~~~~...------..LLL----..*.TTTT
~~~~~~.k..--------------.....TTT
~~~~~..*....---------.[RRRRR].TT
~~~~~.......-------...[RRRRR].TT
~~M~~~.N...*..---.....[RRRRR].TT
~~~~~~......*.--..*...ppppppp.TT
~~=======------------.ppppppp.TT
~~~~~~......---------.pQpDpQp.TT
~~~~~..N.*...---------------..TT
~~~~~~..k....--------------.*.TT
~~~~~~~.....*.---.......*....TTT
~~~~~~~~..*.s.---..*..T.....TTTT
~~~~~~~~TT....---....TTTTTTTTTTT
~~~~~~~TTTTTT.---.TTTTTTTTTTTTTT
~~~~~~TTTTTTTT---TTTTTTTTTTTTTTT
"""
)
