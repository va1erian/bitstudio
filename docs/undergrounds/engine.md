# What Rivet3D needs for it

[Overview](README.md) · [Story](story.md) · [Gameplay](gameplay.md) · [Missions](missions.md) · [Presentation](presentation.md) · **Engine** · [Production](production.md) · [Reviews](reviews.md)

This page is for whoever builds [Rivet3D](../rivet3d-plan.md). It compared the game with the engine after milestone 3b, and
has been brought up to date after milestones 8 and 6: levels, rooms, pictures, lamps, figures and sounds are there. The plan [has answered](#what-was-answered). Code on this page was a proposal, to show what is meant; [the reference](../language.md#3d-projects) has what is there.

## In short

- **The game can be begun today.** Rooms can be [meshes that are drawn in their place](#what-works-already), so fighting and generating need nothing new.
- **The three things that no game code could replace are there:** light that lies smoothly on models and follows a lantern, models in parts that move, and
  flat pictures over the scene. All that the game cannot do without is there.
- **One is a warning:** the list of faces is full before the time is. With the previews' figures a room took up to 99.8% of it. With seven figures of 293 faces it takes [77%](#how-many-fit-into-a-room).
- **Asked of the plan, and agreed:** [movement before the mesh editor](#in-which-order), and rooms that can change, pictures and lamps right after levels.

## Where each feature is seen

Nearly every feature that Rivet3D has or plans has a place in the game, and a mistake in it would be seen there. [What has none](#what-the-game-does-not-test) is below.

| Feature | Milestone | In the game | What one would see if it were wrong |
|---|---|---|---|
| Meshes, a colour for each corner | 2 | everything | wrong colours, faces inside out |
| Textures, video memory | 2 | floors, walls, doors of four regions | joints between tiles |
| `behind`, sorting | 2, 3 | floor below shadows below feet | feet that are cut off, flicker |
| `vec`, `Pos`, `Turn` | 3 | throws, turning to the nearest foe | flying past the pit |
| `camera`, `lens` | 3 | the fixed view; sliding from room to room; shaking | textures that shimmer |
| `Board` | 3 | flames, dust, sparks, webs | flames that stand slanted |
| `tint` | 3 | coats, frost, being hit, a lamp that goes out | |
| `light` | 3 | the stair at the start of each mission: daylight from the door above falls on the mercenary's back, and fades with each step | a figure that is lit from the wrong side as it turns |
| `fog`, `backdrop` | 3 | the same stair, whose lower end is lost in it, and the last stair | a hard edge in the distance, late pictures |
| OBJ import | 3 | all figures and things to carry come from Blender | |
| **Cutting of near faces** | 3b | the stair at the start of each mission, with walls beside the camera; never in a room, where all is farther than 12 units | bent joints |
| `.level`, `thing` | 4 | all 84 patterns and their marks | |
| Floors and walls to touch | 4 | walking, pits, throws against walls | walking through corners |
| Level editor | 4 | patterns are drawn in it. 84 are a long test | |
| Mesh editor | 5, done | the finds for the shelf and the things to throw are made in it, as far as they come after it. Figures are not: they come before | |
| Sound, songs | 6 | the Warden's steps, by their side and distance | |
| Memory card | 6 | the story, the shelf, the lamps on the stair; the number of a mission that is not finished | |
| Discs, [stages](../language.md#stages-in-space) | 7, done | a region is a stage; the desk covers the loading, which is two seconds and more for 600 KiB | |
| Models in parts, animation | 8 | everybody | arms that come off |
| Nintendo 64 | 9 | the same game with a depth buffer: sorting no longer matters | |
| Entities, events, scripts, `random` | plain Rivet | foes, throws, talks, missions | |
| `rate = 30` | 3 | fights must feel alike on both machines | |

### What the game does not test

`rate = 60`, a second controller, [rooms that are turned](#rooms), and fog on a room full of people. Whoever wants those tested needs another example.

## What works already

| | How | |
|---|---|---|
| A room | two or three meshes for each pattern, as `behind` holds for a whole one: the floor, and what stands on it, `space.draw(ROOM, at, yaw, ...)` | *tried*: the previews are rooms as meshes |
| A floor of a mission | nothing but the room where one is, and the next one, [without its foes](#how-many-fit-into-a-room), while the camera slides | |
| Walls to touch | a table of letters beside the mesh, looked up by cell | plain Rivet |
| Missions from a number | a generator of one's own in Rivet, with `seed_random`. `random` also counts the time, so it never gives the same twice | |
| People | whole meshes for each pose, as in the previews. Enough to try fighting, too large for the game | |
| Words | `screen.text`, 8 pixels wide, or `screen.write`, as wide as each letter is | |

So steps 1 to 3 of [the order of work](production.md#the-order-of-work) wait for nobody.

## What is missing

**A** is needed before the game can be right, **B** makes it good, **C** can be done without.

| | What | Today | Fits into | |
|---|---|---|---|---|
| 1 | **Smooth light on models** | **done**: `smooth 60` in a `.mesh` | 8 | **A** |
| 2 | **Lamps**: light with a place and a reach, on rooms and people | **done**: `space.lamp`, up to four | 4d | **A** |
| 3 | **Models in parts**, and movements | **done**: `Figure`. [What it still lacks](#what-figures-still-lack) | 8 | **A** |
| 4 | **Flat pictures on the screen**, also 320x240 as a whole | **done**: `screen.draw` | 4c | **A** |
| 5 | **Rooms put anywhere**: a level at a place, mirrored, two at once, and closed again; its things given to the game | **done**: `space.add` | 4c | **A** |
| 6 | **Floors and walls to touch** for such rooms | **done** | 4c | **A** |
| 7 | **How full the list is**, and a warning when something was not drawn | **done**: the level editor and the game view say it | 4b | **A** |
| 8 | **More buttons**: the one on the right that is left, two shoulder buttons, select | `pad.y`, `pad.l`, `pad.r` and `pad.select`; on a PlayStation triangle, L1, R1 and select (`rivet-ps1/runtime/pads.s`) | **done** | **B** |
| 19 | **A sound with a side and a loudness**, that can change while it plays: the Warden's steps | **done**: `space.play_from` | 6 | **A** |
| 20 | **A song of which one layer can be silenced**, for the Turn | **done**: a `layer` for each track, and `set_layer_volume` | 6 | **B** |
| 9 | **Models of another size**, by axis: squashed, grown | **done**: `size` | 8 | **B** |
| 21 | **A way to make poses**: from Blender to a `.figure` file, and a preview | **done**: [Blender writes figures](../guide/figures.md), for [about 180 movements](presentation.md#movement), and the IDE shows them | **done** | **A** |
| 22 | **A part of a figure that a game swaps, hides or tints**: the tool in the hand, thicker arms | **done**: `space.swap_part`, `hide_part`, `tint_part` and `reset_part` | | **B** |
| 10 | **Added and see-through faces**: water, glow, shadows | **done**: `mix=half` and `mix=add` on a face, `half` and `add` behind a `texture`, also for `screen.draw`; a material of an OBJ file that is not solid is half | | **B** |
| 11 | **Where a place is on the screen**, for bars and words over somebody | **done**: `space.on_screen(at)` | | **B** |
| 12 | **Textures that move**: water, stove fire | **done**: a `texture` with frames in a `.mesh`, 16 for a program | | **B** |
| 13 | **A check for models**: holes, and faces that go through each other | **done**: [`rivet models`](../guide/checking.md#models), also for how much is drawn in the wrong order | | **B** |
| 14 | `random` from a number of the game's | **done**: `seed_random` and `seeded_random`, the same on all machines | | **C** |
| 15 | Letters of different widths | **done**: `screen.write`, and `words.width()` to centre or wrap a text | | **C** |
| 16 | The analogue stick | **done**: `pad.stick`, which the directions give too | | **C** |

### What figures still lack

Found when milestone 8 was reviewed, at commit `57775ca`:

- **Joints must not reach into each other.** What does so shows through: [the numbers](#faces-in-the-right-order).
- **A figure that lacks a movement plays its first.** `space.over` never became true then, and foes that share code would have waited for ever. **Mended:** one that is `once` for others is over as soon as it begins.
  Nothing said that it is lacking. **Mended:** the compiler warns [where it can know](../language.md#a-movement-that-is-lacking), and the game view says it for all others while it happens.
  Only who plays sees that, so a test still asks each foe for each movement that shared code names.
- **The table of turns was full at 7,281** different ones in a program (65,535 numbers, 9 for each). *Tried* with 22 figures and 1,760 poses in seven parts, of which none were alike: the compiler refused.
  **Mended:** a program holds [65,535 different turns](../rivet3d-plan.md#what-emberfall-undergrounds-asks-for), and as many parts in all of its poses: 9,362 poses in seven parts. The 22 figures compile for both machines and
  take 390 KB of the PlayStation's memory (*measured*). So the PC needs no stages for them. There it is the memory that ends first,
  as the poses of all regions [are always in it](../rivet3d-plan.md#what-a-stage-costs).
- **A fifth lamp was left out without a word.** **Mended:** the game view says so. The game still [counts its lamps](production.md#lamps-in-a-room), as it is the last ones that are left out.

### Lamps

**Done, for less than was feared:** the plan [measured](../rivet3d-plan.md#what-emberfall-undergrounds-asks-for) 16,300 cycles for three lamps on the corners of a room and 35,500 for four. What was asked:

The largest wish. A room is a grid, so its corners can be lit each time the lantern has moved, and a figure by where it stands:

```text
space.lamp(at, 5.0 * CELL, color(255, 180, 90));   // for this frame, up to four of them
```

- **On rooms:** each corner of a floor or wall gets what falls on it, added to its own colour. About 250 corners of floor in a room, and about as many of walls.
- **On figures:** one amount for all of a model, from its place, as a second light from the side of the lamp.
- **What it was thought to cost.** *Estimated:* 500 corners, four lamps, 40 cycles for each pair are 80,000 cycles, 7% of a picture at 30 a second. On top of it
  come the colours that have to be written, one for each corner of each *face*: about 1,170 for the floor and walls of the Cellars. That is worth
  [a trial](production.md#to-be-tried-first) before anything is decided. If it is too much: corners are lit in turns, a quarter of them each time.
- **Without it** the game stays possible, and loses much: lamps that brighten a room as a whole, by `tint`.

### Rooms

```text
let CELLARS: [level; 18] = [level("levels/cellars_01.level"), ...];

let room = space.open(CELLARS[n], vec(68.0, 0.0, 52.0), 0, true);  // where, quarter turns, mirrored
for mark in room.things { ... }                                      // what the author marked, for the generator
space.close(room);
```

A mirrored mesh has its faces the other way round, so the runtime has to know it, or the compiler makes both. A level at rest at `x = 0` with
up to 512 things, as planned, is enough for a pattern.

**Quarter turns are not needed**, though this page asked for them and 4c has them. A room of 17 by 13 cells does not fit onto the grid when it is turned by a quarter, and
by a half its high wall stands in front of the camera. Rivet3D may leave them out, or keep them for others: this game will not find their mistakes.

### Fog

The Ice Halls were to have fog that ends where the light of the lantern does. `space.fog` cannot do that: it counts from the camera, so it would lie across the picture in
bands and not around the player. It is also dear, as a face with a texture is drawn twice in it. *Calculated*, for the previews' Ice Halls: about 80% of the list in place of 66%, and 60 to 70% of the
processor's time in place of 35%. So the haze there is made of the colours of corners, as [lamps](#lamps) are, and `space.fog` stays on the stairs, where few are.

## What the pictures have found

They were drawn by `rivet test`, on the PC and on the emulated PlayStation. That is what this game is to be for the engine, and it has begun:

| | Found | How sure |
|---|---|---|
| 1 | Both machines agree: 288 of 76,800 pixels differ in a full room | *measured* |
| 2 | **Faces of small models are sorted too coarsely** | *measured*, below |
| 3 | **The list is full before the time is.** See the table | *calculated*, and seen: eight figures side by side lost faces without a word |
| 4 | A door in a wall needs a real hole behind it, and its frame has to be cut into pieces. Large faces cover small ones | seen |
| 5 | A mesh with a face of no area is refused, with its line. Good. The programs that export have to clean up after themselves | seen |
| 6 | Textures larger than what is seen of them flicker when the camera moves. Nothing warns about it | seen |

| Room with its people | Faces | seen | Cycles, of 1,142,480 | Words, of 16,384 |
|---|---|---|---|---|
| Cellars, 4 figures | 3,153 | 1,768 | about 51% | 92% |
| Drowned Stair, 3 | 2,990 | 1,648 | about 48% | 86% |
| Old Workings, 3 | 3,542 | 1,950 | about 57% | **99.8%** |
| Ice Halls, 3 | 2,015 | 1,208 | about 35% | 66% |

*Calculated* with the table in [ps1-hardware.md](../ps1-hardware.md#what-a-face-costs), for the figures that the program made, and without flames and letters. The time was given as 27 to 44% before: 40 cycles for each face
of a mesh with more than 98 points had been left out. Parts of figures stay below that, and do not pay it. With [those that are
cleaned by hand](presentation.md#the-figures) it is a third to a half less. The drawing chip's own time is not in it, and has to be measured.

### How many fit into a room

*Calculated* with [figures cleaned by hand](presentation.md#the-figures), half of whose faces are seen, at 7.6 words each as in the previews, and the largest room, the Cellars:

| | Words | Together | Of the list |
|---|---|---|---|
| The room | 5,900 | 5,900 | 36% |
| The mercenary, 300 faces, and a load of 60 | 1,370 | 7,270 | 44% |
| Four foes of 200 | 3,040 | 10,310 | 63% |
| A guest of 300 | 1,140 | 11,450 | 70% |
| A Warden of 350 | 1,330 | 12,780 | 78% |
| Flames, dust, letters | about 500 | 13,280 | **81%** |

That is the most that there may be: **four foes, one guest, one Warden.** Two Wardens, in contract 10, mean two foes less.

**Tried after milestone 8,** with the rooms of the previews, `examples/keeper`'s figure of 293 faces in 11 parts at this game's size, and four lamps. The words were counted by `rivet-raster`:

| | Words | Of the list | Pixels filled, of 76,800 on the screen |
|---|---|---|---|
| Cellars, no figure | 5,363 | 33% | 84,900 |
| Cellars, seven figures | 12,693 | **77%** | 88,600 |
| Old Workings, seven figures | 11,313 | 69% | 80,000 |
| The camera between two Cellars, two figures | 13,030 | 80% | 92,200 |

So the budget holds. The processor needs about 55 to 65% of a picture for the full room, *calculated* with the table of costs, before most of the game's own work. **What the drawing chip needs is
still not measured** ([trial 3](production.md#to-be-tried-first)). A little more than one screen of pixels is a good sign, and no more than that.

- **While the camera slides** there are two rooms, 11,800 words. With the mercenary, a load and a guest that is 87%. So foes are not drawn while it does, and nobody fights in a doorway.
- **At the end** many people walk behind the player. Five models, the room and 100 flat boards of 10 words are about 81%. So [those behind are boards](story.md#the-end).

### Faces in the right order

The first figures flickered: skin through hair, hats through heads. It looks like z-fighting, but on a PlayStation there is no depth buffer to fight in (the PC has one since the
playtest of the first contract). **Whole faces are drawn from far to
near, by the mean of their corners, and there were two reasons for a wrong order:**

1. **Solids were pushed into each other.** If two faces go through each other, neither is in front, and any order is wrong somewhere.
2. **The steps were too coarse.** Depth is sorted in steps of a quarter of a unit (`DEPTH` in `rivet-mir/src/space.rs`). With a cell of one unit a head is four steps deep, and
   a fringe is in the same step as the forehead.

| *Measured:* 17 figures from 16 sides, compared with a depth for each pixel | Wrong pixels | Holes |
|---|---|---|
| As first drawn | 16.6% | none |
| Only finer steps, a cell of 4 units | 8.2% | none |
| Only one closed skin | 6.9% | none |
| **Both**, as in the pictures now | **5.5%** | none |

A trial in between cut each face by itself. It sorted as well (5.1%) and left 955 pixels of holes where the pieces met, which one saw at once as dark specks. A closed skin has
no such place, as faces share their corners. The check finds 94 pixels in its 272 views, and 106 in the solids, which have no holes: thin legs, not gaps.

**Figures in parts,** *calculated* after milestone 8 with the same model, for all 15 poses of the keeper from 16 sides:

| | Wrong pixels |
|---|---|
| As it first was, its thighs reaching into the coat | 5.1% |
| The same with four times finer steps | 5.3% |
| Its legs sorted 2 to 8 steps farther back | 5.9 to 6.2% |
| **As it is now, its thighs ending below the coat** | **1.2%** |

Three quarters of the mistakes were legs and coat. So parts end where the next begins, and do not reach into it. That is one figure.
These are *calculated* with a mean of the depths that is exact. The machines took triangles for 1.6% nearer than they are; now they
have a better third ([the GTE](../ps1-hardware.md#the-gte)). `rivet models`, which draws as they do, finds 0.3% wrong for the keeper as it is now, and 1.7% with the old third.
It has less than the table because that counts pixels at an edge for both faces that meet there, and the chip draws each once.
In pictures of it on both machines the specks of legs on the coat are gone, and no gap is seen: the hem is wider than the legs, and one looks from above. The joint stays inside of the coat; only the mesh begins lower.

**What follows for the game:** a cell is 4 units, all models are closed skins, and both are [checked by a test](production.md#tests). Part of the 5.5% are corners that moved by up to two thirds of a
pixel when faces were saved, so it is not all flicker. The aim for models cleaned by hand is under 3%.

**What follows for the engine:** only its third had to change. The reference says how [joints](#what-figures-still-lack) are made, and the guide
that size matters for sorting. `rivet models` (13 above) finds open edges and crossing faces, which would have saved this whole search.

## In which order

Rivet3D follows this order. All up to 6 is done but for the small ones:

| | Contents | For this game |
|---|---|---|
| **4. Levels**, done there | `.level`, things, `space.floor` and `space.slide` (6, for one level) | patterns can be written as text |
| **4b. The level editor** | with a budget, and a word when something was left out (7) | step 4 |
| **4c. Rooms and pictures** | rooms at a place, turned, mirrored, two at once (5, 6); meshes that are switched on and off (18); walls for large foes (17); `screen.draw` (4); larger tables | step 4 |
| **4d. Lamps** | a trial, and then `space.lamp` if the trial says so (2) | step 5 |
| **8. Movement** | parts, movements from a file of poses, a normal for each corner (1), size (9) | step 6 |
| **Small ones** | the buttons that were left (8), a way to make poses (21), mixed faces (10), places on the screen (11), textures that move (12), a check for models (13), letters as wide as they are (15), the stick (16), a series of random numbers (14) and parts that a game changes (22), all **done** | steps 2 and 6 |
| **6. Sound and saves** | with a side and a loudness (19), and songs in layers (20) | step 8 |
| **7. Discs** | **done**, but for a real console | more than two regions, step 7 |
| **5. Mesh editor** | **done**, with the check for closed skins (13) | nothing waits for it: Blender does until then |
| **9. Nintendo 64** | | |

## What was answered

| | Answer | For this game |
|---|---|---|
| Rooms | *measured* there: a room takes 19 KiB, and 43 fit into a program | as expected here. A region at a time needs 30 rooms, 570 KiB |
| Mirrored rooms | **done**: the runtime turns its test for faces that look away | no second copy of each room |
| Marks | work today, as functions with `@place(always)` | the generator can be built on them |
| Lamps | **done**, for up to four | [how they are shared out](production.md#lamps-in-a-room) |
| The list of faces | can be half as long again, for 64 KiB | not asked for yet. Figures cleaned by hand come first |
| Movements | **done**, without an editor | [Blender writes them](../guide/figures.md) |
| 10, 11, 12, 14, 15, 16, 22 | **done**, as the small ones | none stopped the game |
| 8 | **done**, as one of the small ones | step 2 has its buttons for the lantern and the tool |
| 19, 20 | **done** in 6 | the Warden's steps and the Turn can be built |

**Two things came up when the new levels were read against the game,** and both are taken into 4c, in commit `214051f`:

17. **Walls for large foes.** `space.slide` keeps somebody at most 2 units off a wall today, half a cell. *Measured:* the mercenary is 2.2 to each side, the
    slime 4.1, the spider 4.5, the Warden 5.3, the golem 6.5 and the sweeper with its broom 6.8. `reach` will go up to 6, and who is large pays for it.
18. **A level that can change.** The Turn shuts doors, opens shutters and sinks floors. A mesh of a level can get a name (`put shutter 0 0 24 name=north`), and the game
    switches it on and off, with its floor and walls. *Tried* there, with 24 shutters in a room of our size, for next to no time and 2.4 KiB for ten rooms.

**What that asks of the game:**

- **How far a foe is held off is not how wide it looks.** A door is two cells, 8 units, so whoever is held off by 4 or more cannot go through. And large is dear:
  as systems run twice for each picture at 30 a second, the cycles that were *measured* there for one `slide` count twice.

| `reach` | Who | Time of a picture, *calculated* |
|---|---|---|
| 2 | mercenary, guests, slime, bat, bandit, spider, wolf, nipper, slider, shade. Soft bodies and thin legs may touch a wall | 0.5% each |
| 3.5 | Warden, sweeper without its broom, golem. They fill a door | below 3.7% each, one or two in a room |
| 6 | nobody yet | 7.7% each |

- **The Warden is drawn a quarter smaller**, 4 to each side. **The golem** would have to lose more than a third. It pulls in its arms in a doorway, or stays in its room.
- **Things that move are entities while they do.** A door that falls is one, and the one of the level is switched on when it is down. So a door falls only when nobody is below
  it, or pushes them out to the side they came from.
- **A room is as new when it is opened.** The game keeps for each room which switches are off, and sets them again when one comes back.
