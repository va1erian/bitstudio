# Building it

[Overview](README.md) · [Gameplay](gameplay.md) · [Tracks](tracks.md) · [Presentation](presentation.md) · **Production** · [Reviews](reviews.md)

Numbers marked *measured* come from `rivet size` and from throwaway copies of the game, on the emulators, at commit `ff402bf`.
*Tried* means that it was built and run, and thrown away. All others are calculated or estimated, and say so.

## What is full today

| | Limit | Today, *measured* | |
|---|---|---|---|
| Sprites, Super Nintendo | 16 KB, 512 tiles | 507 tiles | **full** |
| Tiles, Super Nintendo | 32 KB | 31.2 KB | **full** |
| Tiles and sprites, Mega Drive | 48 KB | 46.7 KB | **full** |
| Time, Super Nintendo | a frame | about 89% of it in the worst one | **tight** |
| Time, Mega Drive | a frame | about 76% in the worst one | |
| ROM | 2 MiB, for a Mega Drive game that saves | 0.17 MB | |
| Work RAM, Mega Drive | 64 KB | 11.2 KB | |
| Sound memory, Super Nintendo | 64 KB | 51.3 KB, 2 songs | |

So nothing can be added to a race today, not one picture. Everything on the other pages hangs on the next two sections.

## Sprites

Three cars in 16 headings take 432 tiles, as each heading is 24x24 pixels with the shadow of the car in it. Three changes:

1. **Nine headings and not 16.** Those to the west are those to the east, mirrored. So the light has to come from the front, for the
   cars alone, and the shadow has to lie straight below.
2. **Tight pictures.** Without the shadow most headings fit into 24x16, 16x24 or 16x16 pixels. A car takes **58 tiles** and not 144.
3. **The shadow** is a dark edge below the car in its picture. In the air there is one more sprite, a chequered disc on the ground,
   the same for all. It has to be an entity with `Depth`: `screen.draw` puts it over the other cars, as the trial shows.

*Tried,* with noise in place of the new pictures: six such cars, a shadow, six items, five moods, sparks, a lump and all of today's signs are 477
tiles. That builds, at 94% of a Super Nintendo's sprites and 96% of a Mega Drive's video memory with today's scenery. The whole list, *calculated*:

| | Tiles |
|---|---|
| Six cars, nine headings | 348 |
| Dust, places, lap, digits, GO *(there)* | 71 |
| Six items. The Lump and the Roller on the road are the same pictures | 24 |
| Six flat cars | 18 |
| Four signs of the co-driver | 16 |
| Four moods | 16 |
| Sparks 4, shadow 2, crumbs 2 | 8 |
| What moves in this place, one for each stage | 4 |
| **All of it** | **505 of 512** |

It fits, and there is nothing left. White lines of a slipstream are dust, and the pale car is one of the six. The next idea that needs a picture has to take the place of another one, or
the engine has to send the picture of a car when it changes, as games of that time did: six cars are 54 tiles then. That
is a change to both runtimes, and is not part of this plan.

**What lies on the road is not a sprite.** Lumps with a question mark, Slips, hay and cones are tiles on `front`, without `over()`: above the
road and [behind the cars](../../../docs/language.md#tiles-over-sprites). They take 4 to 8 tiles each of the scenery's memory, no line of sprites, and no
[sorting](#what-an-idea-may-cost). They are put anew when they appear, vanish or come into view, two looks a frame. Not tried yet.

**On one line** a Super Nintendo shows 34 tiles of sprites (`dust.rv`). Six cars side by side are 18, four puffs of dust 8, and two moods 4:
30. So there are four puffs and not six.

**One palette** has to do for everything that is not scenery. *Tried:* six colours of cars fit, if three of today's 13 colours are given up.

## Time on a Super Nintendo

*Measured* with a loop of adjustable length in each of 2700 frames of a race. A whole frame is about 580 rounds of it, and
about 2100 on a Mega Drive.

| Rounds added | 64 | 80 | 96 | 112 | 128 |
|---|---|---|---|---|---|
| Late frames of 2700, Super Nintendo | 0 | 1 | 12 | 37 | 129 |

| Rounds added | 512 | 640 | 768 |
|---|---|---|---|
| Late frames of 2700, Mega Drive | 0 | 3 | 31 |

So the worst frame has **about 11% to spare on a Super Nintendo, and 24% on a Mega Drive.** A second trial, with 1500 frames and
another number of rounds in each, tells what a part of the game takes. There the first late frame of today's game comes at 128 rounds:

| | |
|---|---|
| **The scenery** makes the worst frames | without it the first late frame comes at 288 rounds. So it costs more than a quarter of a frame |
| Dust | about 8%: 176 rounds without it |
| Signs, `bump`, `overtake`, showing the cars | between nothing and 5% each, too little to tell apart |
| A jump and a drift angle for all six cars, *tried* | about 5%: 96 rounds with them |
| Eight more things with `Depth`, standing still, *tried* | 17 to 22%: 32 rounds with them, or none, by the order in which they have to be sorted |
| The same eight without `Depth` | about 8%: 80 rounds |

### The scenery has to get faster

It is not only a question of time to spare. *Measured* on the PC, where no frame is late: how far the drawing falls behind the camera. Four
columns wait outside of the picture, so more than four is a hole at its edge.

| Speed | Columns behind, at most | Frames with a hole, of 2400 |
|---|---|---|
| 1.85, today's fastest rival | 2 | 0 |
| 2.2 | 4 | 0 |
| 2.6 | 15 | 793 |
| 3.1 | 29 | 1861 |

**So today's `world.rv` ends at 2.2 pixels a frame.** The new game needs 3.1 for the car, and 3.5 with the lead of the camera.

**Rivet alone does not get there.** The scenery pays about 1.2% of a frame for each of the 22 tiles in a part of a row. In a bare loop, *measured*, a tile
on one playfield is about 0.5%, and one on both about 0.8%. Sideways at 3.5 one needs 14 such pairs a frame, and on a diagonal about 19 and the tops:
**17 to 19%**, *calculated*, with nothing yet spent on finding them. What the scenery takes today and what is spare are about 38% together. Less the 20 that shall be spare, that leaves 18%.

So the way is **a run of tiles as one operation of the engine,** from a sheet to a playfield, for which the machine has a faster way than
one tile after the other. Emberfall needs the same: [issue 66](https://github.com/va1erian/bitstudio/issues/66) has a column that takes 0.6 of a
frame. Beside it, in `world.rv`:

1. **Look up a block once** for the eight tiles in it, in both directions, and keep the row of the sheet instead of
   computing it.
2. **Smaller parts, more often.** *Tried:* a sixth of a row in place of a quarter brings the first late frame at 160 rounds and not at 128. It
   only works after the rest, as it draws less in a frame. Leaving out the empty `front` tiles alone gains almost nothing, *tried* as well.

**The aim: 3.5 pixels a frame without a hole, and 20% to spare in the worst frame.** That pays for the 5% above, and for items and rivals.

### What an idea may cost

| Costs | Ideas |
|---|---|
| nothing: a number that changes | grounds, tempers, hardness, weight |
| one look into the table of the road | the co-driver, the speed of the rivals, the pay of a drift |
| a few tiles, once | lumps with a question mark, Slips, hay, cones |
| less than today | the order of the race in place of 36 pairs |
| a few additions for each car | jumps, grudges |
| **2 to 3% of a frame**, with `Depth` | everything that moves among the cars. **Three at a time:** a Lump, a Roller, and what moves in this place. A shadow in the air is one as well, and the player's comes first. When there is no room for one, it is drawn over the other cars, as in the trial, which costs less and is a little wrong |
| a test for each pair of cars | nothing. `bump` stays the only one, and also sees who lands on whom |

`entities` in `rivet.toml` is 8 today, and six of them are cars. It becomes 20.

## Room for eight tracks

| | Limit | One track, today | Eight tracks | |
|---|---|---|---|---|
| Tiles of paintings | 65535 | 10240 | 81920 as today, **about 61000** if the sheet has tops only where there are any | **tight** |
| Different tiles in a stage | about 900 | 890 | 900 each, as each track is a stage of its own | full |
| Different blocks | 128, set by the tool | 80 | up to 128 each | |
| Table of the road | 32 KB each | 2.6 KB in 5 arrays | 8 tracks, and 4 the other way round: 7 KB in the largest | fits |
| Stages | 64 | 2 | about 14 | fits |
| Pictures and maps in the ROM | 2 MiB | 0.11 MB | about 0.5 MB | fits |
| Songs, Super Nintendo | 64 KB | 51.3 KB | 58 KB with 9 more, at the 0.74 KB of a song in Emberfall | fits |

**Tiles of paintings are why there are eight.** The 61000 leave 4500 for the title, the podium and the shelf, and that only if no track has more
blocks than today's. If one does, the sheets go another way: each different tile once, and a `map` that says
which goes where. Maps have room for four times as much. It costs another look-up, so it is the second choice.

**One sheet for each track** also means that the tool does today's work eight times over, and no track has to
share a tile or a colour with another one. The cars, signs and items are in all stages, with one palette.

**The route.** All tables of the road are one table, with a first stop for each track, as Rivet has no references to arrays. The tool writes
those of The Jug in the other direction.

## Saved games

`save` is there, with three slots of 1352 bytes. One slot has the records: for each of the 12 ways a best time and who drove it, the
cups, the dares, the options, and a version: about 100 bytes. The other two have the pale cars of the eight tracks, four in each, 338 bytes for one.

A pale lap is a place every 16 frames, as two bytes for the way from the last one. The line between two of them is
at most 6 pixels beside the way that was driven, in the tightest drift, *calculated*. So 338 bytes are 45 seconds, and the longest lap that
the search has driven is 32. A lap that takes longer than its room keeps its time and has no pale car. The Jug has none either.

## To be tried first

Each of these can turn out badly, so it is tried with today's pictures before anything is painted for it.

| Question | Good enough | If not |
|---|---|---|
| **Scenery at 3.5 pixels a frame**, with a run of tiles in the engine | no hole, and 20% to spare on a Super Nintendo | 2.2 is the top speed and 2.6 the spurt, no lead for the camera, and all corners are tuned to it |
| **Is drifting fun?** | five people drive First Furrow for ten minutes, and nobody has to be asked to go on. By the third lap all of them drift | the numbers. Then a drift that begins by itself when one turns hard, with A only to hold it |
| A with B | nobody lets go of B by mistake in the second race | the switch of the options becomes the rule |
| The view sideways on a Super Nintendo at 2.6 | nobody says that corners come out of nowhere | more lead, then less speed |
| What lies on the road, as tiles | nine lumps, and no late frame | sprites with `Depth`, three at a time |
| Mirrored cars | nobody notices that the light changes sides | 16 headings for the player, and mirrored ones for the rivals, at the price of the moods |
| Do people know who is who? | after one cup, without names on the screen, four of five are told apart by how they drive | fewer habits, and stronger ones |
| Duel | two people play five rounds, and then five more | it is left out, and nothing else hangs on it |

The first two decide whether this game exists. They come before the second track.

## The order of work

Each step ends with a game that can be played from the title to the results.

| Step | What | Done when |
|---|---|---|
| **0. Room and time** | the run of tiles, then the scenery; six tight cars; the list of the order; lumps as tiles | today's race looks as it does, with six colours, and all three memories and the frame have the room named above |
| **1. The feel** | speed, turning, drift, spurt, start, camera, co-driver, sounds of it, on First Furrow. **Grey** versions of a leap, ice, water, the verge and a sharp bend | the first questions above are answered, with all grounds and the jump, and the search and the game agree on a lap to 5% |
| **2. The rivals** | the table of speeds, tempers, grudges, moods | five people can be told apart. A hundred races without a player: everybody wins some |
| **3. One track, as good as it gets** | Long Drop: leaps, items, its place, its song | people choose it over First Furrow. Its cost is known, and the plan is corrected. The hundred races once more, with items and leaps: nobody wins more than a third. Then the handling is **frozen** |
| **4. The frame** | driver, card, table, podium, the Egg Cup with grey tracks for what is missing, saving | a cup can be won |
| **5. The Egg Cup** | Low Tide, Thin Ice; First Furrow in clay | it goes onto the demo site, in place of today's race |
| **6. The Tea Cup** | Barn Dance, Crossfire, Driftwood, Cold Snap | |
| **7. Again** | The Jug, the clock and the pale car, dares, the Duel | |
| **8. Care** | hardness, options, the shelf, [polish](presentation.md#what-polish-means) | no late frame in any race |

Blender 5 is needed from step 0 on, as the cars are rendered anew.

**The Duel is not free:** `pedals` and `wheel` read one `pad` and one `player` today, and both have to take a number instead.

**If time is short,** leave out the Duel first, then the pale car, then The Jug, and then the Tea Cup, from Driftwood on. The
Egg Cup with five people in it, drifts, jumps and items is a whole game. The co-driver and the spurt are not
to be saved on.

## Files

No file reaches 500 lines.

| File | |
|---|---|
| `cars.rv` | what a car is, and how it moves; loses what the others get |
| `drift.rv` | drift, spurt, start, slipstream: the player's rules |
| `air.rv` | jumps, turns, landings |
| `ground.rv` | the row of numbers for each surface |
| `rivals.rv`, `tempers.rv` | who does what when; the table of people. `drivers.rv` keeps the player's buttons |
| `order.rv` | who is in front of whom; out of `race.rv` |
| `items.rv`, `thrown.rv` | what one has; what rolls on the road |
| `lying.rv` | what lies on the road, as tiles |
| `codriver.rv`, `moods.rv`, `hud.rv` | signs |
| `noises.rv` | which sound may end which |
| `camera.rv`, `world.rv` | where one looks; what is drawn |
| `places.rv` | the tracks and places: sheet, maps, first stop, song, laps |
| `cup.rv`, `clock.rv`, `duel.rv` | the modes |
| `cards.rv`, `podium.rv`, `menu.rv` | the screens between them |
| `keep.rv`, `pale.rv` | saving; laps as places |
| `roads.rv` | made by the tool, as `track.rv` is today |

`tools/rally_art` gets a file for each place with its things, `tracks.py` with the eight maps, and `lap.py`, the search, which is worth keeping: it is
how corners, numbers and the table of the rivals are checked.

## Tests

- **On time.** Every track is driven for a lap on both consoles beside the PC, picture by picture, as `rally.rs` does today with one.
- **No hole.** `the_scenery_is_there_before_it_is_seen` runs for every track, at 3.5 pixels a frame.
- **Tracks are sound.** The tool refuses a track that does not close, uses a piece twice, has a thing on the road, a crossing beside the start, a short cut
  too far from its stops, or a mound from which one lands on something solid.
- **A drift pays in a corner, and not on a straight.** The search runs in the tests of the tool, with the numbers of the game and a choice every 4 frames.
- **The numbers are frozen.** A test fails when the handling changes after step 3, and says that all times and tables go with it.
- **The rivals are fair.** In a hundred races nobody is ever faster than their table, and the winners are counted, as in step 3.
  `step_unseen` makes that a matter of seconds.
- **Everybody arrives.** No rival gets stuck on any track in a hundred laps, items included.
- **The world goes on at its edges:** a lump in the last column of pieces is there when one looks from the first.
- **Going around is no lap,** in both directions of each track, and over each crossing the wrong way as well.
- **Any buttons are fine:** ten minutes of random ones on every track.
