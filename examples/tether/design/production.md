# Building it

[Overview](README.md) · [Story](story.md) · [Gameplay](gameplay.md) · [World](world.md) · **Production** · [Reviews](reviews.md)

Numbers marked *measured* come from `rivet size` and from throwaway tests at commit `8fb0cb2`, unless a
section names another time. All others are estimates.

## Time on a Super Nintendo

This is the largest risk of the plan, and has nothing to do with taste.

*Measured:* today's level was played by its list of buttons, on both consoles in the emulator, with a loop of adjustable
length added to each frame. An empty program with the same loop tells how much work a whole frame is.

| | A whole frame, in rounds of the loop | No frame is late up to | Many are late from | To spare |
|---|---|---|---|---|
| Mega Drive | about 1550 | 256 | 384 | **about 16%** |
| Super Nintendo | about 1200 | see below | 128 | **about 8%** |

On the Super Nintendo one single frame of the 1500 is late even with the shortest loop, a little over 1%.
So most frames have 8% left, and the worst has nothing. A trolley, a tide or a tied line has to fit in there.

**So the first work was to get time back,** until the worst frame of today's level has 25% to spare. That is done.

### Where the time went

*Measured* in step 1, by counting the clock of the consoles in the emulator from the start of a frame's work to its end. The
level has another ground since, so the runs are not the same: before, the scripted run of 1576 frames; after, four
runs that a search over buttons found, 3813 frames together, and three more of 2509 frames after the last changes.

| Work of a frame | Super Nintendo before | after | Mega Drive before | after |
|---|---|---|---|---|
| on average | 51% | 41% | 47% | 43% |
| the worst | **101%** | **71%** | 80% | **74%** |

So a Super Nintendo has 29% to spare in its worst frame, and a Mega Drive 26%. What helped:

| | |
|---|---|
| one pass over all things | meeting, drawing and the hook that hits a drone were three |
| one bend in a frame | the rest of a sweep waits for the next, and so does the sweep of the frame in which the hook takes hold |
| fewer products of `fix` | the bow, the drones and the test for a turn have whole numbers of 16 bits. The hook's step is multiplied once, when it is thrown |
| beads | 12 pixels apart instead of 8, so 14 at most and not 19 |
| sparks | a burst is one thing, and draws two of its four sparks in turns |
| columns of the level | wait in a frame that has a bend or a new hold |
| the compiler | a product of `fix` on a Super Nintendo is a sixth faster, for all games |

**What stays true for new things:** new kinds join the one component and its one pass, and whatever is
heavy but can wait takes turns with the cable. If a room is over the limit all the same, it gets fewer things.

**What an idea may cost** is decided before it is built:

| Costs | Ideas |
|---|---|
| nothing: a number that changes | water, thin air, the pull, wind, the tower that leans, the short cable, lamps |
| one thing that moves on a line | crates, gates, trolleys, kites, counterweights, the wheel's gate |
| a solid thing that can go away | rotten beams, loose roofs |
| a new piece of the cable | the bowstring, the snare, what is hooked carries one along, the second hand |

Only the last row needs new mathematics. What breaks or rises is [no cell](#the-rooms), so the cable never bends around it and no corner has to go.

**Things forget.** What is `near` goes 64 pixels outside of the picture and is made anew at its first place. So where a crate or a gate stands
is kept in an array of the section and not in the entity, and `entities = 24` has to grow with care.

## Room for an hour

| | Limit | Now, *measured* | The whole game | |
|---|---|---|---|---|
| Blocks of all maps (2 by 2 cells) | 65536 | 512, and 2048 before step 1 | **about 31000** for 60 sections | fits |
| Different blocks | 16384 | | about 3000 | fits |
| Tiles of paintings | 65535 | | about 28000 | fits |
| Stages | 64 | 1 | about 15 | fits |
| Things in one map | 512 | 46 | about 60 | fits |
| Mega Drive ROM, for a game that saves | 2 MiB | 159 KB | about 0.9 MB | fits |
| Super Nintendo ROM | 4 MiB | 123 KB | about 0.9 MB | fits |
| Mega Drive work RAM | 64 KB | 17.9 KB after step 1 | about 25 KB | fits |
| Tiles of a stage, Super Nintendo | 32 KB | 17.2 KB | under 28 KB | fits |
| Sprites of a stage, Super Nintendo | 16 KB | 11.9 KB, and 6.9 KB since step 3 | about 14 KB | fits |
| Sound memory, Super Nintendo | 64 KB | 56.6 KB, 3 songs | full, 11 songs | **tight** |
| A saved game | 1352 bytes | none | about 150 | fits |

### Maps

A section of 256x32 tiles took 2048 blocks, so 32 of them fill what a program may have. With cells of 16
pixels it takes 512. The first two of these four changes are done:

1. **The game keeps cells and not tiles.** The copy in RAM has a quarter of the entries. The sheet has the cells in the
   order of what they do, so their numbers say it, and the four tiles of a cell are at fixed places in it.
2. **The corners are found when the level is read,** and not by `layout.py`. *Measured:* with that, a Super Nintendo
   shows the title half a second earlier than before.
3. **Tall sections sort them by y.** `find_corners` keeps those that are near by their x. In a tall section
   that would be all of them.
4. **Tall sections draw rows** as they scroll, 32 tiles each, with [four to spare](world.md#what-a-level-is-made-of). The backdrop scrolls
   by less than an eighth of the way there, as it has only 32 pixels to give.

### Sprites

- **In a stage.** The robot has 39 frames, which would be 19.5 KB. Only the one that is seen is in video memory, and a new one is sent
  when it is needed. *Measured* in step 3: the fullest stage has 6.9 KB, so 9 KB are left for what is new in a world.
- **Splice has six frames,** which are 3 KB. They could be sent one by one as well.
- **The dredger, the Mole and the machine are painted on `back`,** which moves as one piece before a plain sky. `ground_at` knows only the
  level, so what the hook can hit there, such as the dredger's plates, are boxes with a test of their own.
- **On a line.** A Mega Drive shows 20 sprites on one line of the picture, in 320 pixels, a Super Nintendo 32
  sprites and 34 tiles (jgenesis, `genesis-components/src/vdp/registers.rs:95` and
  `snes-core/src/ppu.rs:29`). A cable of 148 pixels that lies flat was 19 beads, and is 13 since
  step 1. With hook and robot that makes 15, which leaves a Mega Drive five for what is beside it. A cable that swings
  is never flat, but *a tied one often is.* So where more hangs at its height, its beads are twice as far apart.

### Sound

Eleven songs: one for each world, but world 6 has that of world 1 without its drums; title and map; the bosses and the race;
the machine's note, which is all there is in the last scene; the morning. *Measured:* driver, effects and three songs take 2.8 KB
today, and with 13 songs Emberfall has 10.2 KB. At its average of 0.74 KB a song, eight more come to 8.7 KB, which leaves about 1.6 KB of 64
at today's quality of the recordings. Thirteen would leave 0.1. So there are eleven, and no new instruments.

### Saved games

`save` is there. For each level the best time and its cells, six bytes, then the level reached, scenes seen, options and
the clock of a run: about 150 bytes, or 3 frames of standing still. It is done in the dark after a level. What is read
back is clamped before it is an index.

## To be tried first

Each of these can turn out badly, so a room without pictures answers it before anything is drawn for it.

| Question | Good enough | If not |
|---|---|---|
| Time: 25% to spare in today's level | on a Super Nintendo, in the worst frame | **answered:** [29%](#where-the-time-went) |
| **How long is a section, really?** | somebody who knows it does today's level in 30 to 40 seconds | the number of sections changes. There is room: 90 would be 46000 blocks |
| **The last swing**, first as a picture and then as a room | five of five say what holds what, and let go within three minutes, and nobody was told | the robot's hand opens a little at the right moment. **The first person did not know what to do:** [changed](#what-a-person-said), and to be tried again |
| The bowstring | after five minutes people aim with it | it throws straight up, and is a better jump. **It stays,** and is the best of them |
| A hook in something that moves | it feels the same on a trolley, and a kite gives its speed when one leaves it | trolleys stop while somebody swings. **Both stay** |
| Splice's hand on C, after half an hour in which C tied | nobody ties by mistake in the second room | **answered:** C was too hard on a controller. The hand opens by itself when the other one has hold |
| Tall sections, in a fall | no row is seen late at 4 pixels a frame | they are cut into rooms. **Answered:** none is late at 6.5, the fastest there is |
| Lamps: how dark | one finds the robot at once, and not the way | the stage is painted darker, and not dimmed. **They stay** |

The last swing is tried **before world 1 is built.** Everything leads there. If it does not work, this is
another game.

### The rooms

All nineteen are [in the game](../README.md#rooms-without-pictures), behind C on the title. A search over buttons found a way
through them. Two were helped by hand: the shot over the bowstring's gap, and the snare, which the search did without a knot. So they **can be done**, which says nothing yet about whether they are **fun**. That takes people.

| Room | Seconds it takes with buttons that were searched for | Worst frame, Mega Drive | Super Nintendo |
|---|---|---|---|
| The weight | 7 | 47% | 59% |
| The last swing | 7 | 45% | 54% |
| Two hands | 12 | 45% | 62% |
| The bowstring | 14 | 50% | 61% |
| Trolleys | 11 | 56% | 63% |
| Kites | 5 | 61% | 71% |
| The shaft | 17 | 81% | 87% |
| Lamps | 6 | 65% | 58% |
| Crates | 13 | 60% | 67% |
| The tide | 6 | 61% | 63% |
| The snare | 13 | 46% | 57% |
| Rotten beams | 5 | 64% | 68% |
| The wheel | 9 | 58% | 69% |
| Counterweights | 5 | 46% | 51% |
| The short cable | 12 | 53% | 59% |
| Loose roofs | 9 | 56% | 58% |
| The pull | 8 | 45% | 48% |
| Thin air | 16 | 46% | 55% |
| The race | 10 | 50% | 60% |

No frame is late. All of them stay under 75% but for one frame of the shaft, in which its words are taken away, and that is no part of a level.
But they are without drones, without a stage of several colours and without music that is
as full as the city's: a real section has less left than this table says.

Today's level has a worst frame of 76% on a Super Nintendo and of 74% on a Mega Drive since step 3, over four ways through it. The feel took 6% more at first,
and the columns gave it back: they are two tiles wide now, take the place of an old one, and only cells that differ are drawn, two or so in a frame.

What making them has shown:

- **A knot needs slack.** The winch lifts the robot off the ground when the hook takes hold, so that there was nothing to tie
  when one pressed C. Holding C now lets the cable out until his feet are down, and ties it there.
- **A gap for the bowstring needs glass on its far side.** Otherwise a jump and a hook thrown in flight get across as well, and that
  is what the search did, twice.
- **112 pixels between two pegs are too many for two hands.** The search did not get across. 80 are a real throw.
- **A row of a tall section is mostly there already.** It takes the place of the one 32 rows away, and only cells that differ are
  drawn. That brought the worst frame of the shaft from 77% to 73%.

- **What moves or breaks is a block and no cell.** Crates, gates, counterweights, roofs and rotten beams are one list of
  solid boxes, which the feet, the hook and the knot meet in the same way, and a few lines for what each does. No cable bends around
  one, so no corner has to leave the list when one breaks. The new mathematics that the table above expected is not needed.
- **The drill has to come to the post,** or a line tied there trips nobody. The search got through all the same, with a tight cable in the hand, and only
  playing it as it is meant showed the fault.
- **The sea is painted a row at a time.** Two in one frame took 83% on a Super Nintendo.
- **Splice runs as fast as the robot.** The search beats a faster one, but a person takes twice as long as the search.

### What a person said

The first person to play them, on a controller, liked all but the first two, and **the bowstring best.**

| Room | What was wrong | What was done |
|---|---|---|
| The last swing | it was not clear what to do with the moon. The room stood alone, though the plan has a lesson before it, and who let go at the wrong moment saw nothing happen | the lesson is a room now: a weight over a lid, with the door in sight. The moon creaks, its ring glows at the right moment, and it lurches when somebody lets go too early |
| Two hands | it works, but is very hard. On a controller B is on the right and C on the left, and to change hands one had to hold both | one button at a time. A hand reaches 10 pixels, not 7. It comes late in the game, as it was planned |

That person knows by now that there is something to find, so the last swing also needs somebody who does not.

The same person liked all of the eleven rooms from the crates on, but for one:

| Room | What was wrong | What was done |
|---|---|---|
| The drum | it was not clear what to do, nor what moved the gate | [a wheel](gameplay.md#world-3): it turns with the swing, its chain runs to the gate, and the gate goes up in sight. If one stops, it stops |
| Crates | the room worked, but the robot trembled while it pulled | the winch pulled the crate in jumps of 2 pixels, and the robot stood and ran in turns. Now both go at one speed, which grows, and it has poses for hauling |

**To be tried again:** the last swing, two hands, and the wheel.

### The first time by a person

One recorded run of today's level, on the PC: 3565 frames, or
**59.4 seconds** under way, with five falls. The list was played again with the robot's place logged in every frame:

| | Seconds |
|---|---|
| under way | 59.4 |
| of that, tries that ended in the acid | 19.4 |
| **the same run without them** | **40.0** |
| the scripted run | 26 |

So 40 seconds is what this person needs for the ground itself, and there is still slack in it: the wall after the second
beacon took almost five seconds of jumps before the hook was used. That fits the 30 to 40 hoped for and the 45 of the later
worlds, and **the 63 sections stay**. World 1's 33 are the tight ones. A run without a fall has to confirm it.

It also shows where the level is hard. Four of the five falls are at one gap, the one after the third beacon: twice a drone
was in the way, and twice the hook met the glass between two holds and came back. The fifth was a hook thrown too late. So in 1-3
glass is met over solid ground first, and only then over acid with drones around it.

Step 1 answers it in the controls as well: the hook takes a hold that it misses by 7 pixels, drones
have to be a little closer to hit, B counts when it comes too early, and after a fall one is back in 40 frames instead of
60. The holds under the glass are wider on the new grid, 32 pixels apart instead of 40 to 48.

**The same person after step 1: 40.6 seconds with one fall,** which is 2436 frames, instead of 59.4 with five. The gap after the
third beacon cost no fall. Without the fall it is about 37, so the plan's numbers hold. The list showed two more faults, and both
are gone:

- **The fall.** A drone behind the robot threw it 75 pixels further on, over the edge that it was about to turn back from. A
  blow now throws the robot back the way it came.
- **A drone that could not be hit.** Before the third gap this person threw the hook flat at a drone five times, and lost
  four seconds. The hook flew 22 pixels above it, and reaches 14. *A drone that one sees from a ledge flies at the
  height of a flat throw from there,* which is the ground less 22 pixels, or at most 10 beside it.

**How fast it can be done:** the search needs 10 to 18 seconds for a level that took this person 40. A run through a level that
one knows by heart has far more in it than pars say, which is good for the race and for replays. Pars come from people.

### World 1

**The movement is frozen.** `crates/rivet-project/tests/tether_frozen.rs` has each number of `robot.rv` and `cable.rv`, and fails
when one of them is changed.

**All nine sections can be done from both sides.** The search went through each from left to right and back again, in seconds:

| | 1a | 1b | 1c | 2a | 2b | 2c | 3a | 3b | 3c | All |
|---|---|---|---|---|---|---|---|---|---|---|
| onwards | 9.4 | 11.8 | 10.9 | 9.1 | 8.9 | 8.8 | 10.3 | 11.6 | 10.5 | 91.4 |
| back | 9.6 | 9.0 | 10.3 | 7.2 | 9.8 | 9.5 | 10.6 | 9.8 | 9.8 | 85.7 |

The search is not a person. The only section that both have done is the last, `3c`: the person took about 37 without
the fall, 3.5 times as long. If that holds for the others, the three levels take 5.4 minutes. The plan has 5, and 1.5 for the ending
and the way between levels, so world 1 is where it should be **as far as can be told without a person**. The pars say 1:40 for each level, which is the
plan's number and not a measured one. The first recorded runs replace them.

**The frame time** is above the quarter that was to be spare. No frame is late, but the worst is at 88% on a Super Nintendo and 86% on a Mega Drive.
What is new in every frame is the moon, which has lines of its own to stand still while the city goes by, and is 4% of a Super
Nintendo's frame.

## The order of work

Each step ends with a game that can be played from its start to a real end.

| Step | What | Done when |
|---|---|---|
| **0. The recorder** | a person plays on the PC, and the buttons are kept as a list | today's level has a list made by a person, and a time. `rivet run --record` [is there](../README.md#writing-a-run-down), and [the first time](#the-first-time-by-a-person) too |
| **1. Time and room** | the frame time; cells of 16 pixels; corners found at the start | today's level plays on the new grid, with 25% to spare on all machines. [It does](#where-the-time-went) |
| **2. Rooms without pictures** | tall sections, in the first room that is one; each new idea in one grey room, and the last swing | the table above is answered, and what is no fun is gone. [All nineteen rooms](#the-rooms) are there. Sixteen [stay](#what-a-person-said), and three were changed and wait to be tried again |
| **3. The feel** | the list of [polish](gameplay.md#what-polish-means) for robot, cable, camera and falls. Then the numbers of `robot.rv` **and** `cable.rv` are **frozen** | people replay today's level without being asked to. [The list](../README.md#how-it-feels) is done, and no number of the movement was changed for it. They [are frozen](#world-1) |
| **4. World 1** | three levels, the false ending, map, saving, par | it is measured against its 6.5 minutes, both ways through. [It is there](#world-1), and waits for a person with a clock |
| **5. World 2** | as good as the game is going to be, boss, song and scene included | its cost is known, and the plan is corrected |
| **6. Worlds 3 and 4** | winding, tying, the race | pars up to here add up to 34 minutes, give or take 3 |
| **7. World 5** | the tower, Splice | |
| **8. Worlds 6 and 7** | from the city to the moon | the game has an end |
| **9. Care** | the walk at the end, the run, Loose Ends, options | an hour, by the clock |

After step 4 it can be put on the demo site, in place of the level that is there now, and is a better demo than
that, with a joke at its end.

**If time is short,** leave out world 3 first: its winch goes into the harbour, Sheave's circles go to the
tower's cellar, winding moves into world 2, and 51 minutes remain. Then 5-2. The false ending, tying, the way back through world 1 and
the last swing are the game, and stay.

**If an hour turns out too short,** a world of ice is the first thing to come back, between the Windworks and the tower:
ground that slides, a hook that is heated in a fire and melts itself a hold, and an avalanche.

## Files

No file reaches 500 lines.

| File | |
|---|---|
| `cable.rv` | the hook, reeling, the constraint |
| `bends.rv` | what winds around corners |
| `tied.rv` | a tied line: bowstring, snare, anchor |
| `ground.rv` | what a cell does; the corners |
| `world.rv`, `tall.rv` | drawing what comes into sight, sideways and upwards |
| `air.rv`, `tide.rv` | gravity, wind and pull: the numbers of the moment; the sea |
| `blocks.rv`, `kinds.rv`, `wheel.rv` | what is solid and moves: crates, gates, counterweights, roofs, rotten beams; the wheel |
| `feel.rv` | what one notices and no rule needs: poses, glances, the hum, the kick of the camera |
| `rides.rv` | trolleys, kites, lamps, and the hold in a block |
| `walkers.rv`, `race.rv`, `splice.rv` | drills; the race; the other robot |
| `boss_*.rv` | one each |
| `levels.rv` | the 20 levels: their sections, songs, pars and lines |
| `scenes.rv`, `calls.rv` | the pictures between worlds; the beacons |
| `map.rv`, `keep.rv`, `run.rv` | the map, saving, the clock |
| `last.rv`, `weight.rv` | the last swing and its lesson, and the fall |

`layout.rv` stays: it is made with the pictures.

## Tests

- **Every level is played,** on all three machines, by a list of buttons as today. It only arrives if no frame is late,
  so it proves two things at once: that the level can be done, and that it is on time.
- **The lists come from the recorder** of step 0, and are made again when a level changes. Twenty by hand is too much. It is also how
  pars are taken.
- **The numbers are frozen.** A test fails when a constant of `robot.rv` or `cable.rv` changes after step 3, and says that all
  lists and pars go with it.
- **Any buttons are fine,** as today: minutes without a plan in each section, and no bend without a corner.
- **Things that move hang in the open.** A test looks at every map for a corner within reach of a trolley's way.
- **World 1 can be played backwards:** its lists for 6-2 begin in the last section and end in the first.
- **Every room has a way back.** A search over places where the robot can stand finds pits from which one cannot leave and in
  which one does not fall.
- **The hour.** The sum of pars, bosses and scenes is printed, and is an error above 66 minutes or below 54 as soon as all
  worlds are there.
- **Words.** All texts together, their number, and "let go" before world 5. It fails on today's title.
- **The lamp.** The blinking on the moon is read back and has to say `LET GO`. Somebody will check.
