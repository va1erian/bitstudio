"""The plans of Low Harbour, of its houses, and of the house of the Harbourmaster: see `plans.py`.

    ~  the sea        w  top of the wall    R  chain at its edge
    #  a wall         V  the treasury       =  stairs, or a way through a wall
    .  stones         -  planks             Y  ribs of ships, and y stones between them
    H  house          S  house of the Harbourmaster
    L  lamp           A  anchor             M  market stall
    F  figurehead     k  bench              c  coil of rope
    o  boat with plants in it               D  door
    _  floor inside   ,  dance floor        |  top of a wall between rooms
    b  row of chairs, or a bed              P  desk, three cells wide
    X  the safe       B  buffet             T  table of dice
    h  hats           f  screen             O  stove
    C  crate          l  barrel             K  bookcase       i  shelf
    u  counter
"""

from plans import layout

# The wall is in the north, and behind it the sea stands higher than the houses.
LOW_HARBOUR = layout(
    """
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
RwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwR
RwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwwR
RRRRR==RRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRR
#####==#####################################
#####==#####################################
#####==#########SSSSSSSSSSS#########VVV#####
#####==#########SSSSSSSSSSS#########VVV#####
#####==#########SSSSSSSSSSS#########VVV#####
yY...--.........SSSSSSSSSSS.........---...yY
Yy.L.--..c....F.SSSSSSSSSSS.FMMM....---...Yy
yY...--.....c...SSSSSSSSSSS..MMM.kk.---...yY
Yy...--..ooo....SSSSSSSSSSS.........---...Yy
yY...--.........SSSSSDSSSSS.........---...yY
Yy.L.--.L.....L.-----------.L.....L.---.L.Yy
yY----------------------------------------yY
Yy----------------------------------------Yy
yY.HHHHHHH.HHHHHHHL-----L-HHHHHHH.HHHHHHH.yY
Yy.HHHHHHH.HHHHHHH--------HHHHHHH.HHHHHHH.Yy
yY.HHHHHHH.HHHHHHH--AAA---HHHHHHH.HHHHHHH.yY
Yy.HHHHHHH.HHHHHHH--AAA---HHHHHHH.HHHHHHH.Yy
yY.HHHHHHH.HHHHHHHkkAAA-kkHHHHHHH.HHHHHHH.yY
Yy.HHHDHHH.HHHDHHH--------HHHDHHH.HHHDHHH.Yy
yY.--------------------------------------.yY
Yy.--------------------------------------.Yy
yY....HHHHHHH....L..---..L...HHHHHHH......yY
Yy..L.HHHHHHH.......---......HHHHHHH..L...Yy
yY....HHHHHHH.......---......HHHHHHH......yY
Yy....HHHHHHH.ooo..F---.F....HHHHHHH......Yy
yY....HHHHHHH.......---......HHHHHHH..ooo.yY
Yy....HHHDHHH.......---......HHHDHHH......Yy
yY....--------------------------------....yY
yYyYyYyYyYyYyYyYyYyYyYyYyYyYyYyYyYyYyYyYyYyY
"""
)

# All houses but one: the counter is where that of `HOUSE` is.
CABIN = layout(
    """
##############
##############
##############
|bb________lC|
|bb__________|
|____________|
|__uuuuuuuu__|
|____________|
|____________|
|____________|
|C__________l|
||||||==||||||
"""
)

# The ball: below, from the left, the hats, the ballroom and the kitchen; above them the
# office, the gallery with the auction, and the salon.
SALOON = layout(
    """
##############################
##############################
##############################
|XX____i|______PPP___|KK__KK_|
|_______|____________|_______|
|__PPP__=__bbb__bbb__=_______|
|_______|____________|__PPP__|
|_____C_|fff____bbb__|_______|
#############==###########=###
#############==###########=###
#############==###########=###
|h__h__|,,,,,,,,,BBBBB|_OO__l|
|______|,,,,,,,,,BBBBB|_OO___|
|______|,,,,,,,,,,,,,,|______|
|______|,,,,,,,,,,,,,,|______|
|_fff__|,,,,,,,,,,,,,,|_PPP__|
|______|,,,,,,,,,,,,,,|______|
|______=,,,,,,,,,,,,,,|______|
|______|,,,,,,,,,,,,,,=______|
|h__h__|,fff,,,,,,fff,|______|
|______|,,,,,,,,,,,,,,|C_____|
|______|,TT,,,,,,,,,,,|CC____|
|______|,TT,,,,,,,,,,,|C____l|
||||||||||||||==||||||||||=|||
"""
)
