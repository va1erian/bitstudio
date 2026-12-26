"""The plans of Brightholm, of the Glass Road and of the house of the lamp: see `plans.py`.

    @  the sky        -  paving         _  a floor of glass
    =  steps          #  a wall         r  railing at the edge of a terrace
    H  house          G  house of the lamp
    t  clipped tree   f  flowers        L  lamp
    h  mirror         S  sundial        P  stall of Tobb
    b  bench          D  door           s  sign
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
@@r---------b-------------b----------r@@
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
@@r---------b-------------b----------r@@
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
