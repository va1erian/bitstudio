# Lawn Rally

The cars of [Clay Rally](../rally) are toys, and here one sees how small they are. Six of them race
three laps around a house: along the vegetable beds, through the barn, over a ramp, down the terrace
and between the cones on the lawn. The camera flies behind yours, the red one. If nobody presses a
button, the title shows a race by itself.

| Button | |
|---|---|
| A | drive |
| B, L or R with a direction, at speed | let the rear go, and slide for as long as it is held |
| B alone | brake, then go back |
| left, right, or the stick | steer |
| C or Y | use the item: square or triangle on a PlayStation, Z or the yellow button up on a Nintendo 64 |
| Start | start, or pause |

At full speed a car does not get around the narrow bends by steering. Sideways it does: in a **slide** the nose turns further
than the car goes, and the wheel says how far. Straight it holds the slide, against the bend it catches the car, and all the way in
the car turns ever tighter, until it spins and stands nearly still. A slide costs a little speed, and pays if one keeps it up: after most of a
second the sparks at the rear wheels are yellow, and letting go gives a short **spurt**. After twice as long they are orange, for a long one. The gas pressed while the
1 is shown, and not before, gives a spurt at the start. Beside the road everything is slow. Cones and watering cans fly
when they are hit and take a little speed, and whoever is stuck is put back on the road after four seconds.

The **parcels** across the road have items in them. One holds one at a time, and which it is depends on the place one is in:

| | |
|---|---|
| tennis ball | rolls ahead along the road, and turns around the first car it comes to. A ball blinks below when one comes from behind |
| puddle | is spilt behind the car, for whoever does not look |
| spring | throws the car up, over puddles, balls and others |
| key | winds the car up for eight seconds, in which a slide earns its spurt in half the time |

No item makes a car faster by itself: a spurt has to be earned by a slide.

This is a first piece of a larger game, one car to drive and one track. What it is meant to become, and what it
costs the consoles, is in [design](design/README.md).

    rivet build examples/lawn     # for a PlayStation, a Nintendo 64 and a PC
    rivet test examples/lawn

`tools/lawn_art` makes all pictures, models and the level from 3D models, with Blender as a module of Python:

    pip install bpy==5.3.1 numpy pillow shapely
    python tools/lawn_art/make.py

To move something, change [placing.py](../../tools/lawn_art/placing.py) and run it with `--compose`, which takes a few seconds.
