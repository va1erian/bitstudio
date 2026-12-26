"""The plans of the green land between Emberfall, the cave and the sea, at the scale of the
people in it: see `plans.py` for the letters, and `plans_mountains.py` for those of cliffs.

    M  wall of the city, and what is behind it         ,  old flags, overgrown
    w  the ground of a wood, between its trees         X  cliff that is higher than two cells
    =  deck of the toll bridge                         H  front of the toll bridge
    j  pier           b  bowl of a fire                L  lamp
    u  shrine         U  the painted shrine            O  way into the cave
    P  pillar         p  broken pillar                 f  fallen pillar
    h  charcoal burner's hut                           k  kiln
    R  rocks, three cells wide                         C  crate, l  barrel, B  boulder

A road that leaves in the east goes on in the west of the next area, and one that leaves in
the south in its north.
"""

from plans import layout

GATE_ROAD = layout(
    """
MMMMMMMMMMMMMMMMMMMMMMMMMTTT.--..TTTTTTT
MMMMMMMMMMMMMMMMMMMMMMMMMTTT.--..TTTTTTT
MMMMMMMMMMMMMMMMMMMMMMMMM.TT.--..TTTTTTT
MMMMMMMMMMMMMMMMMMMMMMMMM...s--.*TTTTTTT
MMMMMMMMMMMMMMMMMMMMMMMMM....--..TTTTTTT
MMMMMMMMMMMMMMMMMMMMMMMMM.TT.--..TTTTTTT
MMMMMMMMMMMMMMMMMMMMMMMMM.TT.--..%%%%%%%
MMMMMMMMMMMMMMMMMMMMMMMMM....--..%%%%%%%
MMMMMMMMMMMMMMMMMMMMMMMMM....--........T
TT......--------.....*....*..--.iiiii.TT
TTT.....--------......uuu....--.iiiii.TT
TTT.A.....--..........uuu....--.iiiii..T
TTT...*...--...........-..A..--.iiiii...
TTT.......--..A........-...*.--.........
TT...*....--........s..-.....--....*....
TT........------------------------------
TT........------------------------------
TT...............--.....................
TT...~~~~~..iiii.--.*...................
TT..~~~~~~~~.....--.....................
TT.~~~~~~~~~iiii.--....TTTTTTTTTTTTTTTTT
TT.~~~~~~~~~iiii.--....TTTTTTTTTTTTTTTTT
TT..~~~~~~~~iiii.--...wwwwwwwwTTTTwwTTTT
TT...~~~~~.......--...wwwwwwwwTTTTwwTTTT
TT.....~~........--.*..TTTT.wwTTTTwwTTTT
TT...........*...--...TTTTTTww.TT.wwTTTT
TTTTT..*.........--...TTTTTTwwwwwwwwTTTT
TTTTTT...........--...TTTTTTwwwwwwwwTTTT
TTTTTTTTTTTTTTT..--.*.TTTTTTTTTTTTTTTTTT
TTTTTTTTTTTTTTTT.--...TTTTTTTTTTTTTTTTTT
TTTTTTTTTTTTTTTT.--...TTTTTTTTTTTTTTTTTT
TTTTTTTTTTTTTTTT.--...TTTTTTTTTTTTTTTTTT
"""
)

TOLL_BRIDGE = layout(
    """
TTTTTTTTTTTTTTT~~~~~~TTTTTTTTTTTTTTT
TTTTTTTTTTTTTTT~~~~~~TTTTTTTTTTTTTTT
TTTTTTTTTTTTTT.~~B~~~.TTTTTTTTTTTTTT
TTTTTTTT.......~~~~~~........TTTTTTT
TTTTTTTT.iiii..~~~~~~..iiii.wwwwwTTT
Twwwwww..iiii..~~~~~~..iiii.wwwwwTTT
Twwwwww..iiii..~~~~B~..iiii.ww....TT
T....ww..iiii..~~~~~~...............
...............~~~~~~.....*.........
...*......*.*..~~~~~~...*.....A..*..
.........A...b.~~~~~~.b.............
--------------====c===--------------
--------------========--------------
%%%%%SS%%%%%%%HHHHHHHH%%%%%%%%%%%%%%
%%%%%SS%%%%%%%HHHHHHHH%%%%%%%%%%%%%%
.....--.............................
.....------------------B............
..............~~~~~~~~....iii.TTTTTT
....iiii......~~~~~~~~....iii.TTTTTT
....iiiiB..*..~~~~~~~~........TTTTTT
TTT.iiii......~~B~~~~~...*....TTTTTT
TTT.........*.~~~~~~~~........TTTTTT
TTT...........~~~~~~~~...TTTTTTTTTTT
TTTTTTTTTT....~~~~~~~~..TTTTTTTTTTTT
TTTTTTTTTTT...~~~~~~~~..TTTTTTTTTTTT
TTTTTTTTTTT...~~~~~~~~..TTTTTTTTTTTT
"""
)

EAST_ROAD = layout(
    """
^^^^^^XXXXXXVVXXXXXXXXXXXXXXXXXXXXXXXXXX
^^^^^^XXXXXXVVXXXXXXXXXXXXXXXXXXXXXXXXXX
^^^^^^XXXXXXVVXXXXXXXXXXXXXXXXX##A###XXX
^^^^^^XXX#A#VV##A#XXXXXXXXXXXXXXXXXXXXXX
^^^^^^XXXXXXVVXXXXXXXXXXXXXXXXXXXXXXXXXX
%%%%%%XXXXXXVVXXXXXX##A######A#XXXXXXXXX
%%%%%%XXXXXXVVXXXXXXXXXXXXXXXXXXXXXXXXXX
TT....XXXXXXVVXXXXXXXXXXXXXXXXXXXXXXXXXX
TTT...XXXXXXVVXXXXXXXXXXXXXXXXXXXXXXXXXX
TTT........~~~~~..XXXXXXXXXXXXXXXXXXXXXX
TTT..iiiii.~~~~~..XXXXXXXXXXXXXXXXXX.TTT
TTT..iiiii........XXXXXXXXOOXXXXXXXXTTTT
TTT..iiiii...........B....--..B..A..TTTT
TTT..iiiii....iiii.A...A..--...*....TTTT
TT............iiii..*.....--........TTTT
....A...*.*...iiii........--.........TTT
..........................--...hhhh.....
----------------------------...hhhh.kkk.
------------------------------------kkk.
.........*..........s.--.......-----....
TTT...................--*.....*.........
TTT...~~~~~~~~~....*..--..........*.....
TTT.~~~~~~~~~~~~~.....--...TTTTTTTTTTTTT
TTT.~~~~~~~~~~~~~.....--...TTTTTTTTTTTTT
TTT.~~~~~~~~~~~~~.....--..wwwwwwwwwwTTTT
TTT.~~~~~~~~~~~~~.iii.--..wwwwwwwwwwTTTT
TTT.~~~~~~~~~~~~~.iii.--...TTTTTT.wwTTTT
TTT.~~~~~~~~~~~~~.iii.--..TTTTTTT.wwTTTT
TTT...~~~~~~~~........--..TTTTwwwwwwTTTT
TTT...................--..TTTTwwwwwwTTTT
TTTTTTTTTTTTTTTTTTTTT.--..TTTTTTTTTTTTTT
TTTTTTTTTTTTTTTTTTTTT.--..TTTTTTTTTTTTTT
"""
)

OLD_SHRINE = layout(
    """
TTTTT...--...TTTTTTTTTTTTTTTTTTT
TTTTT...--...TTTTTTTTTTTTTTTTTTT
TTTTT...--....TTTTTTTTTTTTTTTTTT
TTTTT...--..*......A.iiiiTTTTTTT
TTTTT...--.....A.....iiiiTTTTTTT
TTTTT...--........*..iiiiTTTTTTT
TTTTT...--...............TTTTTTT
TTTTT%%%SS%%%%%%%%%%%%%%%TTTTTTT
TTTTT%%%SS%%%%%%%%%%%%%%%.TTTTTT
TTTTT...,,................TTTTTT
TTTTT...,,.,,,,UUU,,,,.*..TTTTTT
TTTTT.*.,,,,,,,UUU,,,,,,.*wwwwTT
TTTTT...,.,,,b,,,,,b,,.,..wwwwTT
TTTTT....,,,,,,,,,,,.,,,..TTwwTT
TTTTT..P.,,,,.,,,,,,.,,,P.TTwwTT
TTTTT....,,,,,,,,,,,,,,,..TTwwTT
TTTTT....,,,,,,,,,,.,,,,..TTwwTT
TTTTT....,,,..,,.,,,,,,,..wwwwTT
TTTTT..p..,,,,,,,,,,,,...pwwwwTT
TTTTT.....,,.,,,,,,,,,....TTTTTT
TTTTT.....P,,,,,,.,,,,P...TTTTTT
TTTTT.*....,,,,,,,,,,,....TTTTTT
TTTTT.....................TTTTTT
TTTTTTTT....*..fff..*...TTTTTTTT
TTTTTTTT................TTTTTTTT
TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT
TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT
TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT
"""
)

LANDING = layout(
    """
TTTTTTTTTTTTTT.--.TTTTTTTTTTTTTT
TTTTTTTTTTTTTT.--.TTTTTTTTTTTTTT
TTTTTTTTTTTTTT.--.TTTTTTTTTTTTTT
TTTTTTTTTTTTT..--..TTTTTTTTTTTTT
TTTT.........*.--.A.......TTTTTT
TTTT.*iiii..A..--..iiiii..TTTTTT
TTTT..iiii.*...--..iiiii..TTTTTT
TTTT..iiii.....--..iiiii...TTTTT
TTTTT.......*..--.s.....*A......
TTTTT...:::::::::::*::::........
::::::RRR:::::::::::::::::::::::
::::::RRR:::l:::::::::::::::::::
:::::RRR::::::L::::Cl::::::B::::
:::::RRR::::::::::::::::::::::::
::::::RRR:::::::::::::::::::::::
::::::RRR::::::jj::::~~~~~~~~~~~
::::~~~~~~~~~~~jj~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~jj~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~jj~~~~~~~~~~~~B~~
~~~~~~~~~~~~~~~jj~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~jj~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~jj~~~~~~~~~~~~~~~
~~~~~~~~~B~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
~~B~~~~~~~~~~~~~~~~~~~~~~~B~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
"""
)

LANDING_LOW = layout(
    """
TTTTTTTTTTTTTT.--.TTTTTTTTTTTTTT
TTTTTTTTTTTTTT.--.TTTTTTTTTTTTTT
TTTTTTTTTTTTTT.--.TTTTTTTTTTTTTT
TTTTTTTTTTTTT..--..TTTTTTTTTTTTT
TTTT.........*.--.A.......TTTTTT
TTTT.*iiii..A..--..iiiii..TTTTTT
TTTT..iiii.*...--..iiiii..TTTTTT
TTTT..iiii.....--..iiiii...TTTTT
TTTTT.......*..--.s.....*A......
TTTTT...:::::::::::*::::........
::::::RRR:::::::::::::::::::::::
::::::RRR:::l:::::::::::::::::::
:::::RRR::::::L::::Cl::::::B::::
:::::RRR::::::::::::::::::::::::
::::::RRR:::::::::::::::::::::::
::::::RRR::::::jj::::~~~~~~~~~~~
:::::::::::~~~~jj~~~~~~~~~~~~~~~
~~~~::::::~~~~~jj~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~jj~~~~~~~~~~~~B~~
~~~~~~~~~~~~~~~jj~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~jj~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~jj~~~~~~~~~~~~~~~
~~~~~~~~~B~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
~~B~~~~~~~~~~~~~~~~~~~~~~~B~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
"""
)
