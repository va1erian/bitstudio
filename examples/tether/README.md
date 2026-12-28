# Tether

A platformer with one robot and one hook. The cable is flexible: it hangs
through when it is slack, trembles when it is pulled, lies on the ground, and bends
around every corner it meets, so the robot can wind itself up around a block and come
back around it. Its first world is there: three levels over the roofs of a city, to a machine
that ends the world unless the hook gets into it.

| Button | |
|---|---|
| left, right | run; on the cable, swing |
| A | jump; on the cable, let go with a leap |
| B | throw the hook, and hold on to it for as long as the button is held |
| up, down | reel in and out |
| Start | pause, and from there back to the map with C |

The hook flies forwards and up. With up it goes straight up, with up and a side steeply
to that side, and with down straight ahead. When it holds, the winch takes in some of the
cable at once, unless down is held. Letting go keeps the speed of the swing. The hook
slips off glass, and breaks drones. Acid sends the robot back to the last beacon.

Small mistakes are forgiven, and [a test](tests/mistakes.rv) keeps it so:

| | |
|---|---|
| a jump up to 6 frames after the edge or before the ground | counts |
| a leap up to 6 frames after B was let go | counts |
| B up to 8 frames too early, after a blow or while the hook is still out | throws as soon as it can |
| a hook that meets glass up to 7 pixels beside a hold | takes the hold |
| a blow from a drone | throws the robot back the way it came |
| a head or feet that miss an edge by up to 5 pixels | get around it |

How it could become a game of an hour, with a story from start to end, is in
[the design of the whole game](design/README.md). It gives the story away.

## Dusk City

Each level is three sections, one after the other, and each section has beacons to go on from after a fall. Hitch says
something at some of them, and it goes by with the level: nobody has to read it. At the end are the time, the par and
the cells. From then on the coast is there to choose a level from, and its windows light up with the cells that were found.

| Level | Sections | What is new |
|---|---|---|
| 1-1 Rooftops | `1a` `1b` `1c` | the swing, and washing: whoever runs into it is half as fast |
| 1-2 The Cranes | `2a` `2b` `2c` | the winch, loads that hang in the air, drones |
| 1-3 The Machine | `3a` `3b` `3c` | glass, blocks to go around, and the machine |

Three games are kept (`src/keep.rv`), each with its best times and cells. The pars are those of
[the plan](design/production.md#world-1), until people have played.

Every section can also be gone through from right to left, as the end of the game is to need it.
`crates/rivet-project/tests/tether_levels.rs` does both on every machine.

## Rooms without pictures

<kbd>C</kbd> on the title opens a list of grey rooms (`src/rooms.rv`), one for each idea that has to prove itself before
anything is drawn for it. Up and down choose, A goes in, and Start goes back. A room ends at its yellow
door and tells the seconds it took.

| Room | What is new | File |
|---|---|---|
| The weight | something heavy swings with the robot, until it comes loose | `weight.rv`, `last.rv` |
| The last swing | the same with the moon, and without a word | `last.rv` |
| Two hands | the robot at one end of the cable and Splice at the other. B catches a ring with whoever swings, and A throws both | `hands.rv` |
| The bowstring | C ties the cable to the ground, and lets it out until the feet are there. Whoever falls on it is thrown | `tied.rv` |
| Trolleys | a hook that rolls, and keeps its speed | `rides.rv` |
| Kites | they rise with somebody on them, and sink without | `rides.rv` |
| The shaft | a room of four screens, one above the other | `tall.rv` |
| Lamps | it gets dark unless the hook is in one | `lamps.rv` |
| Crates | what the hook is in comes along, and a handle lifts a gate | `blocks.rv`, `kinds.rv` |
| The tide | a buoy calls the sea for twelve seconds, and in it one jumps twice as high | `tide.rv` |
| The snare | a drill trips over a tight line | `walkers.rv` |
| Rotten beams | they hold for a second | `kinds.rv` |
| The wheel | whoever swings on it turns it, and its chain pulls the gate up | `wheel.rv` |
| Counterweights | one goes down, the other goes up | `kinds.rv` |
| The short cable | half of it, until the second beacon | `rooms.rv` |
| Loose roofs | they rise with whoever steps on them | `kinds.rv` |
| The pull | dust rises, and then everything weighs half for a while | `air.rv` |
| Thin air | one weighs less with each beacon | `air.rv` |
| The race | against Splice, who is as fast as one can run | `race.rv` |

They are tried by people for the questions in [the plan](design/production.md#to-be-tried-first), and
`crates/rivet-project/tests/tether_rooms.rs` goes through each on every machine.

## Writing a run down

```bash
rivet run examples/tether --record run.keys
```

keeps the buttons of whoever plays in `run.keys`, until the window is closed. At the end
of a level the game logs how many frames the robot was under way, and the list gets
that as a comment. <kbd>F5</kbd> begins again from power on, in `run-2.keys`. The last line
tells how long the list is, which is what it takes to see the run again:

```bash
rivet test examples/tether --script run.keys --frames 1893 --shot 1892:end.png
```

A list counts frames from power on, and fits the machine and the version of the game it was
made with.

## How it feels

`src/feel.rv` has what one notices and no rule needs. Nothing in it moves the robot, so a run that was written down stays the
same with it or without:

| | |
|---|---|
| The robot | leans into a run, brakes when it turns around, stretches in a leap, squashes when it lands from high up. It looks up if a throw would find a hold there. After ten seconds it winds the cable around a finger |
| The cable | hums while one swings, higher with more speed. The clamp sounds lower the longer it is, and the camera gives a small kick. A rotten beam creaks before it breaks |
| The camera | looks up to 72 pixels ahead of a robot that runs or flies, and keeps still while it stands, aims or swings |
| A fall | is over after 40 frames, and the robot looks the way it did at the beacon |

## The cable

`src/cable.rv` does not simulate a chain. The cable is straight between the corners it is
bent around, and only the part behind the last bend moves. In each frame that part sweeps
over a triangle, from where the hand was to where it is:

- A corner of the level in the triangle, with the solid ahead, becomes a bend. If there
  are several, the one that is met first does, and the rest of the sweep goes on from it in
  the next frame.
- If the cable has turned back past the last bend, that bend is gone, and its length is
  free again.

The robot is then held on a circle around the last bend: the part of its speed that
pulls outwards is taken away, and it is put back onto the circle. That is a few
multiplications in a frame, and no division.

What is seen of it (`src/draw.rv`) is a chain of round beads, one 8x8 sprite each. Beads
look the same in all directions, so there is one picture and no angle to find. The last
part is a parabola, whose middle hangs down as far as the slack allows and lags behind the
swing. From bead to bead it takes additions only.

A Super Nintendo shows 60 frames a second of all this, and has at least an eighth of each to spare.
The level is copied into an array when it is turned on, and its corners are found then. A
column that comes into sight takes the place of one that is gone, and only the cells that
differ are drawn, two or so in a frame. They wait while the cable has much to do. The tests play each section from start to end on
every machine, which only works out if no frame is late.

## From models to tiles

`tools/tether_art` makes the pictures, the cells of the maps and `src/layout.rv` in the way of
[Clay Rally](../rally), and shares its materials and its choice of colours:

```bash
pip install pillow numpy
python tools/tether_art/make.py
```

It needs Blender 5; the environment variable `BLENDER` names the program if it is not on
the path. `make.py robot3 hull` renders only these again, and `make.py --reduce` uses the
renders there are, which are in `target/tether_art`.

| File | |
|---|---|
| `layout.py` | the level: its blocks, and what stands on them |
| `models.py` | the robot in its poses, and what it meets |
| `pieces.py` | what blocks, props and the city are made of |
| `render.py` | runs in Blender: each model by itself, four times as large |
| `compose.py` | puts the level together from tiles of the pieces, and chooses the colours |

Cells, drones, beacons and the entrance are [things](../../docs/language.md#things-in-a-level)
of `maps/level.map`: open it in BitStudio and drag them. The tools leave them where they are.
To change the ground, change `layout.py` and run `make.py --reduce`. A block of any size is
put together from the tiles of one piece: its edges, and between them 4 tiles that repeat.
The map has a cell for 16x16 pixels, and its 2048 cells are of about 160 kinds. The sky is a gradient, and
the city a second playfield that moves more slowly.
