# What Rivet3D needs for it

[Overview](README.md) · [Story](story.md) · [Gameplay](gameplay.md) · [Missions](missions.md) · [Presentation](presentation.md) · **Engine** · [Production](production.md) · [Reviews](reviews.md)

This page is for whoever builds [Rivet3D](../rivet3d-plan.md). It compares the game with the engine as it is at commit `0815f6d`, after milestone 3b, and
with the plan. Levels have been built since, and the plan [has answered](#what-was-answered). Code on this page is a proposal, to show what is meant.

## In short

- **The game can be begun today.** Rooms can be [meshes that are drawn in their place](#what-works-already), so fighting and generating need nothing new.
- **Three things are missing that no game code can replace:** light that lies smoothly on models and follows a lantern, models in parts that move, and
  flat pictures over the scene.
- **One is a warning:** the list of faces is full before the time is. A room with four figures takes up to 99.8% of it, and 44% of the processor's time.
- **Asked of the plan, and agreed:** [movement before the mesh editor](#in-which-order), and rooms that can change, pictures and lamps right after levels.

## Where each feature is seen

Every feature that Rivet3D has or plans has a place in the game, and a mistake in it would be seen there.

| Feature | Milestone | In the game | What one would see if it were wrong |
|---|---|---|---|
| Meshes, a colour for each corner | 2 | everything | wrong colours, faces inside out |
| Textures, video memory | 2 | floors, walls, doors of four regions | joints between tiles |
| `behind`, sorting | 2, 3 | floor below shadows below feet | feet that are cut off, flicker |
| `vec`, `Pos`, `Turn` | 3 | throws, turning to the nearest foe | flying past the pit |
| `camera`, `lens` | 3 | the fixed view; sliding from room to room; shaking | textures that shimmer |
| `Board` | 3 | flames, dust, sparks, webs | flames that stand slanted |
| `tint` | 3 | coats, frost, being hit, a lamp that goes out | |
| `light` | 3 | the desk, and whatever is carried in front of the camera | |
| `fog`, `backdrop` | 3 | Ice Halls, deep pits, the stair of the poster | a hard edge in the distance, late pictures |
| OBJ import | 3 | all figures and things to carry come from Blender | |
| **Cutting of near faces** | 3b | the stair at the start of each mission, with walls beside the camera; never in a room, where all is farther than 12 units | bent joints |
| `.level`, `thing` | 4 | all 84 patterns and their marks | |
| Floors and walls to touch | 4 | walking, pits, throws against walls | walking through corners |
| Level editor | 4 | patterns are drawn in it. 84 are a long test | |
| Mesh editor | 5 | figures are cleaned in it | |
| Sound, songs | 6 | the Warden's steps, by their side and distance | |
| Memory card | 6 | the story, the shelf, the lamps on the stair; the number of a mission that is not finished | |
| Discs, stages | 7 | a region is a stage; the desk covers the loading | |
| Models in parts, animation | 8 | everybody | arms that come off |
| Nintendo 64 | 9 | the same game with a depth buffer: sorting no longer matters | |
| Entities, events, scripts, `random` | plain Rivet | foes, throws, talks, missions | |
| `rate = 30` | 3 | fights must feel alike on both machines | |

## What works already

| | How | |
|---|---|---|
| A room | one mesh for each pattern, `space.draw(ROOM, at, yaw, ...)` | *tried*: the previews are rooms as meshes |
| A floor of a mission | nothing but the room where one is, and the next one while the camera slides | |
| Walls to touch | a table of letters beside the mesh, looked up by cell | plain Rivet |
| Missions from a number | a generator of one's own in Rivet. `random` also counts the time, so it never gives the same twice | |
| People | whole meshes for each pose, as in the previews. Enough to try fighting, too large for the game | |
| Words | `screen.text`, 8 pixels wide | |

So steps 1 to 3 of [the order of work](production.md#the-order-of-work) wait for nobody.

## What is missing

**A** is needed before the game can be right, **B** makes it good, **C** can be done without.

| | What | Today | Fits into | |
|---|---|---|---|---|
| 1 | **Smooth light on models** | a mesh has one normal for each face (`rivet_mir::space::Face`), and `rivet-raster/src/light.rs` lights whole faces. Smooth models have to be painted, and their light does not turn with them | with 8 | **A** |
| 2 | **Lamps**: light with a place and a reach, on rooms and people | one light, from one direction | 4, or right after | **A** |
| 3 | **Models in parts**, and movements | milestone 8 | **before 5** | **A** |
| 4 | **Flat pictures on the screen**, also 320x240 as a whole | left over from milestone 3 | with 4 | **A** |
| 5 | **Rooms put anywhere**: a level at a place, turned by quarters, mirrored, two at once, and closed again; its things given to the game | a level is opened as a whole | 4 | **A** |
| 6 | **Floors and walls to touch** for such rooms | milestone 4, for a level | 4 | **A** |
| 7 | **How full the list is**, and a warning when something was not drawn | faces are silently left out | 4, with the budget panel | **A** |
| 8 | **More buttons**: the four shoulder buttons, two more on the right, select | `pad` has a, b, c and start | small | **B** |
| 9 | **Models of another size**, by axis: squashed, grown | left over from milestone 3 | with 8 | **B** |
| 10 | **Added and see-through faces**: water, glow, shadows | shadows are now every second pixel. The raster has `Glowing` already, for textures | small | **B** |
| 11 | **Where a place is on the screen**, for bars and words over somebody | has to be computed in the game | small | **B** |
| 12 | **Textures that move**: water, stove fire | none | with 4 | **B** |
| 13 | **A check for models**: holes, and faces that go through each other | none | the mesh importer, or 5 | **B** |
| 14 | `random` from a number of the game's | `random` mixes in the time | small | **C** |
| 15 | Letters of different widths | 8 pixels each | with 4 | **C** |
| 16 | The analogue stick | none | later | **C** |

### Lamps

The largest wish. A room is a grid, so its corners can be lit each time the lantern has moved, and a figure by where it stands:

```text
space.lamp(at, 5.0 * CELL, color(255, 180, 90));   // for this frame, up to four of them
```

- **On rooms:** each corner of a floor or wall gets what falls on it, added to its own colour. About 250 corners of floor in a room, and about as many of walls.
- **On figures:** one amount for all of a model, from its place, as a second light from the side of the lamp.
- **What it costs is not known.** *Estimated:* 500 corners, four lamps, 40 cycles for each pair are 80,000 cycles, 7% of a picture at 30 a second. That is worth
  [a trial](production.md#to-be-tried-first) before anything is decided. If it is too much: corners are lit in turns, a quarter of them each time.
- **Without it** the game stays possible, and loses much: lamps that brighten a room as a whole, by `tint`.

### Rooms

```text
let CELLARS: [level; 18] = [level("levels/cellars_01.level"), ...];

let room = space.open(CELLARS[n], vec(272.0, 0.0, 0.0), 1, true);  // where, quarter turns, mirrored
for mark in room.things { ... }                                      // what the author marked, for the generator
space.close(room);
```

A mirrored mesh has its faces the other way round, so the runtime has to know it, or the compiler makes both. A level at rest at `x = 0` with
up to 512 things, as planned, is enough for a pattern.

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
| Cellars | 3,153 | 1,768 | 39% | 92% |
| Drowned Stair | 2,990 | 1,648 | 37% | 86% |
| Old Workings | 3,542 | 1,950 | 44% | **99.8%** |
| Ice Halls | 2,015 | 1,208 | 27% | 66% |

*Calculated* with the table in [ps1-hardware.md](../ps1-hardware.md#what-a-face-costs), for the figures that the program made. With [those that are
cleaned by hand](presentation.md#the-figures) it is a third to a half less. The drawing chip's own time is not in it, and has to be measured.

### Faces in the right order

The first figures flickered: skin through hair, hats through heads. It looks like z-fighting, but there is no depth buffer to fight in. **Whole faces are drawn from far to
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

**What follows for the game:** a cell is 4 units, all models are closed skins, and both are [checked by a test](production.md#tests). Part of the 5.5% are corners that moved by up to two thirds of a
pixel when faces were saved, so it is not all flicker. The aim for models cleaned by hand is under 3%.

**What follows for the engine:** nothing has to change. But the guide should say that size matters for sorting, and
a check for open edges and crossing faces at the import (13 above) would have saved this whole search.

## In which order

The plan of Rivet3D has taken this order over, in commit `90114a6`:

| | Contents | For this game |
|---|---|---|
| **4. Levels**, done | `.level`, things, `space.floor` and `space.slide` (6, for one level) | patterns can be written as text |
| **4b. The level editor** | with a budget, and a word when something was left out (7) | step 4 |
| **4c. Rooms and pictures** | rooms at a place, turned, mirrored, two at once (5, 6); meshes that are switched on and off (18); walls for large foes (17); `screen.draw` (4); larger tables | step 4 |
| **4d. Lamps** | a trial, and then `space.lamp` if the trial says so (2) | step 5 |
| **8. Movement** | parts, movements from a file of poses, a normal for each corner (1), size (9) | step 6 |
| **6. Sound and saves** | | step 8 |
| **5. Mesh editor** | with the check for closed skins (13) | nothing waits for it: Blender does until then |
| **7. Discs** | | four regions, step 9 |
| **9. Nintendo 64** | | |

## What was answered

| | Answer | For this game |
|---|---|---|
| Rooms | *measured* there: a room takes 19 KiB, and ten fit into a program until 4c makes the tables larger | as expected here. A region at a time needs 30 rooms, 570 KiB |
| Mirrored rooms | the runtime will turn its test for faces that look away | no second copy of each room |
| Marks | work today, as functions with `@place(always)` | the generator can be built on them |
| Lamps | nothing is promised before the trial | right. If it fails, [a quarter of the corners at a time, or `tint`](#lamps) |
| The list of faces | can be half as long again, for 64 KiB | not asked for yet. Figures cleaned by hand come first |
| Movements | no editor for them at first | poses are made in Blender, as the previews are |
| 8, 10, 11, 12, 14, 15, 16 | no place in the plan yet | none stops the game. Buttons (8) are wanted by step 2, which begins with A and B together |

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
| 2 | mercenary, guests, slime, bat, bandit, spider, wolf, glint, rimer, shade. Soft bodies and thin legs may touch a wall | 0.5% each |
| 3.5 | Warden, sweeper without its broom, golem. They fill a door | below 3.7% each, one or two in a room |
| 6 | nobody yet | 7.7% each |

- **The Warden and the golem are drawn a little smaller**, until no more than their arms touch a door frame.
- **Things that move are entities while they do.** A door that falls is one, and the one of the level is switched on when it is down. So a door falls only when nobody is below
  it, or pushes them out to the side they came from.
- **A room is as new when it is opened.** The game keeps for each room which switches are off, and sets them again when one comes back.
