# Lawn Rally: the design

Status: the first piece is built, which is one car to drive, five rivals and four tracks, on all three machines of a 3D project.
Everything under [What comes next](#what-comes-next) is a proposal.

## In short

- **The game.** The sequel to [Clay Rally](../../rally/design/README.md). Its six cars turn out to be toys, and they race where toys
  are: around houses, across lawns, through barns. What stands there is what the road is made of: tyres, bales, flower pots,
  toy bricks and cones, lined up by somebody who wanted a good track.
- **The camera is behind the car.** Clay Rally looks down on a landscape that was rendered beforehand. Here everything is
  drawn anew in each picture, near and far, and at 2 units above the ground a daisy is as tall as the car. This is what the 3D
  half of BitStudio is there to show.
- **A slide is a skill.** The car gets faster than it can turn, and a slide gets it around. The rear overtakes the front unless the
  wheel holds it, and only who balances it for most of a second leaves with a spurt. *Measured* with a scripted driver: over three laps,
  balancing gains about two seconds, and turning in all the way gains nothing.
- **The rivals are the same people.** Bruno does not go around anybody and is hard to push. Clara drives the best line and is
  fastest in bends. Diego is fastest on straights and lies in every bend for the look of it. Emma keeps to the outside, and Frank wakes up in the last lap.

## Items

- **Parcels** lie in four rows of three. In a track they are things of the level, `thing parcel x y z`, and the file of each track says at which stops they lie (`parcels` in `garden.py`). One
  that was taken is back after 80 frames, so that whoever comes a few lengths later finds one too.
- **Nothing gives a spurt for free**, as the first player found those of the first drift too easy to get. The key makes a slide earn twice as much, and
  who does not slide has nothing of it. The rivals earn no spurts, and drive 4% faster with it.
- **Items close a race up**: the first gets puddles, and those behind balls (`BY_PLACE` in `items.rv`).
- **Who was hit has two seconds of peace.** Turning around takes half a second and most of the speed.
- **One can do something about each**: a ball leans only a little towards a car, and is announced. A spring jumps over it, and over puddles. The rivals see two of three puddles.
- *Measured* in eight races with a scripted driver, who uses each item at once: about 25 items are used in a race, each car is hit two or three times, and the driver comes in
  anywhere from 2nd to 6th, with all six cars within six to eight seconds. Without items the same driver is among the first three.
- **They cost little.** In the first 25 seconds of a race the systems run 1,022 times on a PlayStation, where it was 1,101 times without items, and a Nintendo 64 is as fast as before.
  To have room for all faces, a console shows the flat pictures of what is far away up to 72 units, and no longer 90.

## The garden

A unit is about 20 cm of the garden, and a car is 2.2 units long. The garden is 176 by 144 units, and a lap is 588, which takes 23 to
24 seconds. North is up.

| Stops | Where | What one has to do |
|---|---|---|
| 0 to 14 | the start, under the banner, along the pool and the kennel | get past somebody |
| 14 to 29 | between the vegetable beds, by the sunflowers | a long left bend, flat out if one stays inside |
| 32 to 43 | into the barn and out of its other door | a drift in the half-dark, around bales |
| 43 to 58 | the gravel between barn and house | cones, which cost speed |
| 58 to 63 | the ramp | land straight |
| 64 to 80 | behind the house, under the laundry | two left bends that one drift can join |
| 80 to 96 | the terrace, past the pots | the fastest part of the lap |
| 101 to 109 | the first hairpin, before a wall of tyres | brake, or drift for the long spurt |
| 110 to 124 | between the cones on the lawn | left and right |
| 124 to 135 | the second hairpin | as the first, and the start line comes after it |

A **stop** is a place in the middle of the road, 4 units from the one before. `tools/lawn_art/route.py` makes all 147 from a few points
that one draws, and with them the best line and how fast one can go there. The game counts laps by them, the rivals drive by them, and
the tool lines things up along them.

## The other tracks

All are as large as the garden, and each has one ramp and four rows of parcels.

| | Stops | A lap with a scripted driver | What it is about |
|---|---|---|---|
| Office | 188 | 32 to 34 s | the slowest: narrow bends between the desks, two rooms to go through, and a turn among the servers |
| Street | 184 | 31 to 33 s | two long straights, below the van and beside the parked cars, and the yard at the end |
| Airport | 181 | 30 to 33 s | wide bends across the hall, with a ramp right after the start, and out on the field below the plane |

A track is a class in `tools/lawn_art` made from `plan.Place`: the points that the road goes through, what the ground is made of, what stands there, and the light. The tool makes a level, its meshes and its
chart of it, and adds its stops to the tables in `route.rv`. In the game `tracks.rv` lists the levels, and only it knows where in the tables a track begins.

A track has a **stage** of its own, so that only the one that is driven is in memory. Consoles would not have room for all four. With stages a PlayStation game
is a disc, which takes about a second to load a track, and so the chosen one is loaded only once the choice rests for 24 frames.

## What it costs

*Measured* in the emulators that BitStudio plays with, not on consoles.

| | Room | Speed |
|---|---|---|
| PlayStation | 43% of the memory, 58% of the room for textures | over a lap of the garden, four of ten pictures are in time for 30 a second and nearly all others for 20 |
| Nintendo 64 | 68% of the memory | 30 pictures a second over a lap |

The new tracks cost about as much. In the first 19 seconds of a race the systems run 804 times on a PlayStation in the garden, 820 in the office, 922 in the street and 785 at the
airport, and a Nintendo 64 is never late on any of them.

The race goes on as fast when a picture is late: what moves takes the steps that are missing (`go` in `main.rv`). Neither emulator counts
the time of the drawing chip, so a console may show fewer pictures than that. Large faces before the camera are what a Nintendo 64 is slowest at.

At first a picture took a PlayStation twice as long, and the reasons were not the ones to expect:

- **Many small meshes** cost more than their faces. 245 flowers, pots and tyres were each a mesh with its own turn. Now all that is on a
  plot of 24 by 24 units is one (`plots.py`).
- **Large meshes that are never out of sight**, as those of the ground, the road and the shadows were, have all their points worked out for each picture. In plots of 48
  units, those behind the camera cost nothing.
- **What is far away** is a few pixels, and there are 300 things. Beyond 32 units a plot shows flat pictures of them (`cards.py`): two
  upright sheets through the middle of each, with its front and its side. That is a third of the faces, and costs about as much as it
  did to show nothing there. Who looks across the garden sees them only up to 44 units, or some pictures had no room for all faces.
  A test looks from every stop in eight directions. The PC shows everything as it is (`sight.pc.rv`).
- **A step of the camera along a wall** takes long, since it is as long as five cars. It looks for walls in every fourth frame.
- **Textured ground right before the camera** is cut into small pieces, so that it does not bend, and is what costs most now.

## What comes next

In this order, as each step makes the next one worth more:

1. **Drive it more.** The first player found the drift of Clay Rally too easy, which is why there is a slide now. Its numbers are in
   `handling.rv`, and were found with a driver that never errs.
2. **More items** than the [four there are](#items). A garden has a hose, a sprinkler, a mole.
3. **Living things that cross the road**: a cat that lies down on the line, hens at the barn, a mower that comes around once a lap.
4. **More tracks in the same garden**: at dusk with lamps, after rain with puddles, the other way around. They need no new models.
5. **More places** than the garden, [the office, the street and the airport](#the-other-tracks): the attic, the beach, a building site. Each needs a plan and some thirty models.
6. **Two players**, one half of the screen each. A PlayStation could not draw that as it is.
