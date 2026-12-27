"""The plans of Brightholm, its houses, the Glass Road and the house of the lamp: see `plans.py`.

    @  the sky        -  paving         _  a floor of glass
    =  steps          #  a wall         r  railing at the edge of a terrace
    H  house          G  house of the lamp
    t  clipped tree   f  flowers        L  lamp
    h  mirror         S  sundial        P  stall of Tobb
    k  bench          D  door           s  sign
    :  sand           i  dune grass     ~  water          J  pier
    .  floor inside   O  round window   C  the great lamp
    b  bed            c  counter
    p  post of a gate X  broken mirror  M  a mirror that still stands, two cells wide
"""

from plans import layout

# Three terraces, and a bridge to the lowest one. The rows after `SHOWN` have the lowest
# terrace again, in the light: `is_lit` in story_bright.rv shows it in place of the other.
BRIGHTHOLM = layout(
    """
@@@@@@@@@@@@@@@@@@GGGG@@@@@@@@@@@@@@@@@@
@@@@@@@@@@@@@@@@@@GGGG@@@@@@@@@@@@@@@@@@
@@@@@@@@@@@@@@@@@@GGGG@@@@@@@@@@@@@@@@@@
@@@@@@@@@@@@@@@@@@GGGG@@@@@@@@@@@@@@@@@@
@@@@@@@@@@@@@@@@@@GGGG@@@@@@@@@@@@@@@@@@
@@@@@@@@@@@GGGGGGGGGGGGGGGGGG@@@@@@@@@@@
@@@@@@@@@@@GGGGGGGGGGGGGGGGGG@@@@@@@@@@@
@@@HHHHHHH@GGGGGGGGGGGGGGGGGGHHHHHHH@@@@
@@@HHHHHHH@GGGGGGGGGGGGGGGGGGHHHHHHH@@@@
@@@HHHHHHH@GGGGGGGGGGGGGGGGGGHHHHHHH@@@@
@@rHHHHHHH-GGGGGGGGDDGGGGGGGGHHHHHHH-r@@
@@rHHHHHHH-t---------------t-HHHHHHH-r@@
@@rHHHDHHH-f-L-----------L-f-HHHDHHH-r@@
@@r---------------SSSS---------------r@@
@@rh--------------SSSS-------------h-r@@
@@r---------k-------------k----------r@@
@@r----------------------------------r@@
@@rrrrrrrrrrrr====rrrr====rrrrrrrrrrrr@@
@@############====####====############@@
@@############====####====############@@
@@############====####====############@@
@@rHHHHHHH-----t--------t----HHHHHHH-r@@
@@rHHHHHHH-ffff---------ffff-HHHHHHH-r@@
@@rHHHHHHH---------PPP-------HHHHHHH-r@@
@@rHHHHHHH-----h---PPP-h-----HHHHHHH-r@@
@@rHHHHHHH-ffff---------ffff-HHHHHHH-r@@
@@rHHHDHHH---L-----------L---HHHDHHH-r@@
@@r----------------------------------r@@
@@r---------k-------------k----------r@@
@@rrrrrr====rrrrrrrrrrrrrrrr====rrrrrr@@
@@######====################====######@@
@@######====################====######@@
@@######====################====######@@
@@rHHHHHHH-----HHHHHHH-------HHHHHHH-r@@
@@rHHHHHHH-ff--HHHHHHH---ff--HHHHHHH-r@@
@@rHHHHHHH-----HHHHHHH-------HHHHHHH-r@@
@@rHHHHHHH-----HHHHHHH-------HHHHHHH-r@@
@@rHHHHHHH-----HHHHHHH-------HHHHHHH-r@@
@@rHHHDHHH-L---HHHDHHH---L---HHHDHHH-r@@
@@r----------------------------------r@@
@@r----------h---------h-------------r@@
@@r----------------------------------r@@
@@rrrrrrrrrrrrrrrr____rrrrrrrrrrrrrrrr@@
@@################____################@@
@@################____################@@
@@################____################@@
@@@@@@@@@@@@@@@@@@____@@@@@@@@@@@@@@@@@@
@@@@@@@@@@@@@@@@@@____@@@@@@@@@@@@@@@@@@
"""
)
SHOWN, LOWER = 48, slice(33, 46)

# The road over the dunes, from the pier to the bridge.
GLASS_ROAD = layout(
    """
@@@@@@@@@@@@@@____@@@@@@@@@@@@@@
@@@@@@@@@@@@@@____@@@@@@@@@@@@@@
@@@@@@@@@@@@@@____@@@@@@@@@@@@@@
@@@@@@@@@@@@@@____@@@@@@@@@@@@@@
@@@@@@@@@@@@@@____@@@@@@@@@@@@@@
@@@rrrrrrrrrrr____rrrrrrrrrrr@@@
@@@r::::::::pp____pp::::::iir@@@
@@@r::iiii::::____::X::::iii:~~@
@~~::iiii:::::____:::::::ii:::~~
~~~::iii::M::::___::::::::::::~~
~~:::::::::::::____::::M::::::~~
~~:::::::X:::::_____:::::::ii:~~
~~:::ii::::::::::____:::::iii:~~
~~::iiii:::::::::____:::::ii::~~
~::iiiii:::X:::::____::::::::::~
~:::iii:::::::::____:::X:::::::~
~::::::::::::::____::::::::::::~
~:::::::M::::::___:::::::iii:::~
~~::::::::::::____:::M:::iiii::~
~~:::::::::::____::::::::iiii:~~
~~::iii::::::____::::::::::ii:~~
~~~:iiii:X::::____::::X:::::::~~
~~~::iii:::::::____:::::::::~~~~
~~~~:::::::::::____::::::::~~~~~
~~~~~~~::::::::____::::~~~~~~~~~
~~~~~~~~~~~~~:::::::~~~~~~~~~~~~
~~~~~~~~~~~~~~~~J~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~J~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~J~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~J~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
"""
)

# The way up to the great lamp: five floors under the open sky, each above the last. The
# mirrors, and what they light, are in mirrors.rv.
LAMP_HOUSE = layout(
    """
@@@@@CCCCCC@@@@@
@@@@@CCCCCC@@@@@
@@@@@CCCCCC@@@@@
@rrrrCCCCCCrrrr@
r..............r
r..............r
r..............r
r..............r
r..............r
r..............r
r..............r
r..............r
r..@@@....@@@..r
r..@@@....@@@..r
#######==#######
#######==#######
#######==#######
r..............r
r..............r
r..............r
r..............r
########=#######
###O####=#######
########=#######
r...@@@@.@@@@..r
r...@@@@.@@@@..r
r...@@@@.@@@@..r
r...@@@@.@@@@..r
r..............r
r..............r
r..............r
r..............r
r..............r
##########=#####
#######O##=#####
##########=#####
r..............r
r..............r
r..............r
r..............r
r..@@@@..@@@...r
r..@@@@..@@@...r
r..............r
r..............r
r..............r
#######=########
#######=####O###
#######=########
r..............r
r..............r
r.....@@@@@....r
r.....@@@@@....r
r.....@@@@@....r
r..............r
r..............r
r..............r
r..............r
##########=#####
###O######=#####
##########=#####
r..............r
r..............r
r..............r
r..............r
r..............r
r..............r
r..............r
r..............r
r..............r
rrrrrrr==rrrrrrr
#######==#######
#######==#######
"""
)

# All houses of Brightholm look alike inside, and the counter is where that of `HOUSE` is.
PARLOUR = layout(
    """
##############
##############
##############
rbb_________tr
rbb__________r
r____________r
r__cccccccc__r
r____________r
r____________r
r____________r
rt__________tr
rrrrrr==rrrrrr
"""
)
