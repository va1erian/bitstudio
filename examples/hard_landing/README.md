# Hard Landing

A run and gun in the way of the arcades, written in Rivet. Six days ago something fell into the
sea. Now the army is on its side, and one soldier jumps out of a plane: over a coast, through a
jungle and along a train into the works and the laboratory, to what has grown below them.

![The title on the PC, drones over the works on the Mega Drive, the last boss on the Super Nintendo](../../docs/images/hard_landing.png)

*From left to right: the PC, the Mega Drive and the Super Nintendo.*

## Playing it

```bash
rivet run examples/hard_landing                  # in a window of the PC
rivet run examples/hard_landing --target md      # the Mega Drive's program, in an emulator
rivet run examples/hard_landing --target snes    # the Super Nintendo's
rivet test examples/hard_landing                 # its tests: the machine plays it to the end
```

| Button | Super Nintendo | Keyboard | |
|---|---|---|---|
| directions | directions | arrows | run, and aim up, down and slanted |
| A | B | Z | leap; with down slide, or drop through a plank |
| B | A | X | shoot, as long as it is held |
| C | Y, X | C | stand still and aim |
| Start | Start | Enter | begin, pause |

A stage has two ways, the first with a small boss at its end and the second with a large one. Four
hits cost a life, and a life costs the newest core. Nothing hurts whoever slides, until they get up.
Down alone is to lie on the ground, below most of what is shot, and in the water of the coast and the jungle to dive.
On the title, left and right choose the stage to begin in, and up and down the part of it. Whoever
leaves the title alone sees the machine play.

## Two cores make a gun

A core is in every pod with a light. The gun holds two, and the newest takes the place of
the older, so there are ten guns and nothing to switch (`src/guns.rv`). The two are shown with a `+`
between them, and the name of what they make beside them:

| | Rapid | Spread | Fire | Seeker |
|---|---|---|---|---|
| **Rapid** | Vulcan | Fan | Rail gun | Hornet |
| **Spread** | Fan | Storm | Dragon | Swarm |
| **Fire** | Rail gun | Dragon | Inferno | Phoenix |
| **Seeker** | Hornet | Swarm | Phoenix | Wasps |

None has code of its own: each is a line in tables of how many shots leave, how far apart, how fast,
and whether they pierce, seek or burst.

## The stages

| Stage | What is new | Small boss | Boss |
|---|---|---|---|
| 1 The coast | piers, bunkers, and water that one can swim in | a gunship that leans into its flight | a tank on six legs that opens its heart to burn |
| 2 The jungle | rafts, packs of dogs, pools to swim in, the way up the falls | a strider with a soft belly between its feet | a worm that follows its own way through the water |
| 3 Iron road | a train at full speed, presses, belts, lava | twins with a beam between them | a machine whose landings run along the floor as fire |
| 4 The ward | lamps that give up, eggs, a shaft downwards | a brute that runs into walls | a mother over a lift that falls faster and faster |
| 5 The nest | the hive that comes after you | a skull on its own spine | what came down |

How it was planned, and what it costs, is in [its design](design/README.md).

## What it shows of Rivet

- **Line by line**: clouds, sea and rails each with their own speed, heat over the lava, walls that
  breathe (`src/behind.rv`).
- **Light**: `screen.fade` above 15 lights the whole picture up for a moment with each large explosion
  (`src/fx.rv`), and the lamps of the ward go out with it.
- **A picture for every frame on the PC**: explosions, smoke and fire have four times the pictures there,
  from a file of its own (`src/fires.pc.rv` in the place of `src/fires.rv`).
- **Rooms for pictures**: soldiers, fires and smoke have more pictures than video memory holds, and
  share a few places in it (`src/rooms.rv`).
- **Bosses as large as the screen** are a playfield of their own; the ground is on the one behind.
- **A story of scripts that wait** between the stages (`src/scenes.rv`, `src/views.rv`).

## Its pictures

Everything began as a 3D model in `tools/landing_art`, rendered by Blender and reduced to the
colours of the consoles:

```bash
python tools/landing_art/make.py                 # renders everything, then reduces it
python tools/landing_art/make.py --reduce coast  # only reduces what was rendered
```

The first stage was then painted by Nano Banana 3: its buildings and two bosses over their renders, the ground,
the sky, the islands, the ships and the sea without any. So were the hero, the soldiers, the turrets, the drones and the
supply rockets of all stages: from a design and a chart of their poses, and the rocket, the parachute, the medals of the weapons and the
two pictures before the stage from words alone. See [Pixel Forge](../../tools/pixel_forge/README.md). The same script builds the levels
of them, and a painted piece in `tools/landing_art/painted` goes before its render.

What stands on the maps is placed in BitStudio's map editor; the script keeps it.
