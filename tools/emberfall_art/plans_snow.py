"""The plans of the Frostmark at the scale of the people in it: see `plans_north.py`.

    W  deep wood      A  fir            n  drift          *  straws       i  dried reeds
    ^  mountain       X  cliff higher than two cells      %  cliff        S  steps
    _  ledge in a cliff
    I  ice            o  block in the ice, which stops whoever slides
    ~  sea            O  ice that floats in it             j  pier
    b  bowl of a fire L  lamp           s  sign           B  boulder      g  sledge
    t  watchtower     D  way into its cellar               Z  what is far away, painted
    ,  flags, planks  C  crate          l  barrel
    h  bench          t  tiller         M  mast
"""

from plans import layout

FROZEN_PIER = layout(
    """
^^^^^^^^^^^^^^^^^^^^^^^^WWWWWWWW
^^^^^^^^^^^^^^^^^^^^^^^^WWWWWWWW
^^^^XXXXXXXXXXXXXXXXXXXXWWWWWWWW
XXXXXXXXXXXXXXXXX___A_XXWWWWWWWW
XXXXXXX__A__A_XXXXXXXXXXgggnWWWW
X___XXXXXXXXXXXXXXXXXXXXnnnnWWWW
XXXXXXXXXXXXXXXXXXXXXWWWnnnnWWWW
XXX.................AWWW....WWWW
XXX..........nn...WWWWWW..WWWWWW
~~..nnA....*....A.WWWWWW..WWWWWW
~~..B...........................
~~......------------------------
~~~~....------------------------
~~~~....--..........iiii...*....
~O~~~~..--.L.s.B.*nniiiiA.....A.
~~~~~~..--................~~~~~~
~~~~~~~~jj~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~jj~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~jj~~~~~~~~~~~~~~~~~~~O~~
~~~~~~~~jj~~~~~~~~~~~~~~~~~~~~~~
~~~O~~~~jj~~~~~~~~~~~~~~O~~~~~~~
~~~~~~~~jj~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~jj~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~O~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~
"""
)

LAKE = layout(
    """
WWWWWWWWWWWW.--..WWWWW^^^^^^^^^^^^^^^^^^
WWWWWWWWWWWW.--..WWWWW^^^^^^^^^^^^^^^^^^
WWWWWWWWWWWW.--..WWWWW^^^^^^^^^^^^^^^^^^
WWWWWWWWWWWW.--..WWWWW^^^^^^^^^^^^^^^^^^
WWWWWWWWWWWW.--..WWWWW^^^^^^^^^^^^^^^^^^
WWWWWWWWWWWW.--..WWWXXXXXXXXXXXXXXXXXXXX
WWWWWWWWWWWW.--..WWWXXXXXXXXXXXXXXXXXXXX
WWWWWWWWWWWW.--..WWWXXXXXXXXXXXXXXXXXXXX
WWWWWWWWWWWW.--.....XXXXXXXXXXXXXXXXXXXX
.............--..A..XXXXXXXXXXXXXXXXXXXX
.........*.b.--.s.....................WW
---------------.........iiiiii....A...WW
---------------.nnnn*...iiiiii.B......WW
.....--.........nnnn..............iii.WW
WWWW.--..A........................iii.WW
WWWW.--.....IIIIIIIIIIIIIIIIIIII..iii.WW
WWWW.--.....IIIIIIIIIIIIIIIIIoII..iii.WW
WWWW.--...IIIIIIIIIIIIoIIIIIIIIII.iii.WW
WWWW.--...IIIIIIIIIIoIIIIIIoIIIII.....WW
WWWW.--...IIIIIIoIIIIIIIIIIIIIoII.nn..WW
WWWW.--.*.IIIIoIIIIIIIIoIIIIIIIII.nn..WW
WWWW.--...IIIIIIIIIIIIIIIIIIIIIII.....WW
WWWW.--...IIIIoIIIIIIoIIIIIIIIIoI.*...WW
WWWW.--...IIIIIoIIIIIIIIIIIoIIIII.......
WWWW.--.B.IIIIIIIIIIIIIIIIIIIIIII..-----
WWWW.--...IIIIIIIIIIIIIIIIIIIIIII..-----
WWWW.--...IIIIoIIIIIIIoIIIIIIIIII..--...
WWWW.--nnn..IIIIoIIIooIIIIIIIoII...--.WW
WWWW.--nnn..IIIIIIIIIIIIIIIIIIII...--.WW
WWWW.--..........................A.--.WW
WWWW.--.A...*........*.............--.WW
WWWW.--------------------------------.WW
WWWW.--------------------------------.WW
WWWW..................................WW
WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW
WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW
"""
)

WATCHTOWER = layout(
    """
ZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZ
ZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZ
ZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZ
ZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZ
ZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZ
ZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZ
ZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZ
ZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZ
ZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZZ
WWW..........................WWW
WWW.A.....................A..WWW
WWW......nn..................WWW
WWW..........tttttt.....nn...WWW
WWW..........tttttt..........WWW
WWW..*.......tttttt....iiii..WWW
WWW..........tttttt....iiii..WWW
WWW.......B..tttttt....iiii..WWW
WWW............--........*...WWW
WWW.b.----b------......B.....WWW
WWW...-----------............WWW
%%%%%%--%%%%%%%%%%%%%%%%%%%%%%%%
%%%%%%--%%%%%%%%%%%%%%D%%%%%%%%%
......--..............-....WWWWW
....s.--..nn*.....B.A......WWWWW
--------.iii.........A..A..WWWWW
--------.iii........A......WWWWW
.........iiiWWWWWW.........WWWWW
...*........WWWWWW.........WWWWW
WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW
WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW
WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW
WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW
"""
)

CELLAR = layout(
    """
                  
   XXXXXXXXXXXX   
   XXXXXXXXXXXX   
   SSXXXXXXXXXX   
   SSXXXXXXXXXX   
   ,,,ll,,,,CCl   
   ,,,,,,,,,,,C   
   ,,,,,,,,,,,,   
   ,,,,,,,,,,,,   
   ,,,,,,,,,,,,   
   l,,,,,,,,,,,   
                  
                  
                  
"""
)

DECK = layout(
    """
~~~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~
~~~~,hh,,hh,,,hh,~~~~~~~
~~~~,,,,,,,,M,,,,,L~~~~~
~~~~t,,,,,,,,,,,,,,~~~~~
~~~~,,,,,,,,,,,,,,~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~~~~~
"""
)

STRAIT = layout(
    """
~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~~~~~~~~o~~
~o~~~~~~~~~~~~~~~~~~
~~~~~~~~~OO~~~~~~~~~
~~~~~~~~~~~~~~~~o~~~
~~~~~~~~~~~~~~~~~~~~
~~~~~~OO~~~~OO~~~~~~
~~~~~~~~~~~~~~~~~~~~
~~~~~~~~~~O~~~~~~o~~
~~~~~~~~~~~~~~~~~~~~
jjjjjjj~~~~~~jjjjjjj
jjjjLjj~~~~~~jjjjjjj
jjjjjjj~~~~~~jjjjjjj
"""
)
