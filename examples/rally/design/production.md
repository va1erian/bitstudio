# Building it

[Overview](README.md) · [Gameplay](gameplay.md) · [Tracks](tracks.md) · [Presentation](presentation.md) · **Production** · [Reviews](reviews.md)

Numbers marked *measured* come from `rivet size` and from throwaway copies of the game, on the emulators, at commit `ff402bf`, or after
[step 0](#the-order-of-work) where it is named. *Tried* means that it was built and run, and thrown away. All others are calculated or estimated, and say so.

## What is full today

| | Limit | Today, *measured* | |
|---|---|---|---|
| Sprites, Super Nintendo | 16 KB, 512 tiles | 507 tiles | **full** |
| Tiles, Super Nintendo | 32 KB | 31.2 KB | **full** |
| Tiles and sprites, Mega Drive | 48 KB | 46.7 KB | **full** |
| Time, Super Nintendo | a frame | about 89% of it in the worst one, 80% since step 0 | |
| Time, Mega Drive | a frame | about 76% in the worst one, 70% since step 0 | |
| ROM | 2 MiB, for a Mega Drive game that saves | 0.17 MB | |
| Work RAM, Mega Drive | 64 KB | 11.2 KB | |
| Sound memory, Super Nintendo | 64 KB | 51.3 KB, 2 songs | |

So nothing could be added to a race then, not one picture. Everything on the other pages hangs on the next two sections.

**Since step 1** the pictures of the cars are [sent when they change](../../../docs/language.md), and only those that are shown are in video
memory. *Measured:*

| | Limit | With all of step 1 |
|---|---|---|
| Sprites, Super Nintendo | 512 tiles | 149 |
| Tiles, Super Nintendo | 32 KB | 31.2 KB |
| Tiles and sprites, Mega Drive | 48 KB | 35.4 KB |
| Time to spare in the worst frame | a frame | 11% on a Super Nintendo, 24% on a Mega Drive |
| Sound memory, Super Nintendo | 64 KB | 60.9 KB |

So there is room for sprites. **Time is what is short now,** see [below](#time-on-a-super-nintendo).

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
| Four signs of the co-driver, six by now | 16 |
| Four moods | 16 |
| Sparks 4, shadow 2, crumbs 2 | 8 |
| What moves in this place, one for each stage | 4 |
| **All of it** | **505 of 512** |

It fits, and there is nothing left. White lines of a slipstream are dust, and the pale car is one of the six. The next idea that needs a picture has to take the place of another one, or
the engine has to send the picture of a car when it changes, as games of that time did: six cars are 54 tiles then. That
is a change to both runtimes, and is not part of this plan.

**What lies on the road is not a sprite.** Lumps with a question mark, Slips, hay and cones are tiles on `front`, without `over()`: above the
road and [behind the cars](../../../docs/language.md#tiles-over-sprites). They take 4 to 8 tiles each of the scenery's memory, no line of sprites, and no
[sorting](#what-an-idea-may-cost). They are put anew when they appear, vanish or come into view, two looks a frame. *Tried:* nine lumps, three side by side, in 4 tiles. They stay
where they are, cars drive over them, and there is no late frame at 116 rounds more in each, at 1.85 and at 3.5 pixels a frame.

**On one line** a Super Nintendo shows 34 tiles of sprites (`dust.rv`). Six cars side by side are 18, four puffs of dust 8, and two moods 4:
30. So there are four puffs and not six.

**One palette** has to do for everything that is not scenery. *Tried:* six colours of cars fit, if three of today's 13 colours are given up.

## Time on a Super Nintendo

*Measured* with a loop of adjustable length in each of 2700 frames of a race. A whole frame is about 580 rounds of it, and
about 2100 on a Mega Drive. The fastest rival drives at 1.85 pixels a frame today. For 3.5 the speeds of all cars were raised as much.

| Rounds added, Super Nintendo | 64 | 80 | 96 | 112 or 116 | 128 |
|---|---|---|---|---|---|
| Late frames of 2700 before step 0 | 0 | 1 | 12 | 37 | 129 |
| since then | 0 | 0 | 0 | 0 | 1 |
| at 3.5 pixels a frame | 0 | 0 | 0 | 0 | 1 |

| Rounds added, Mega Drive | 512 | 640 | 768 | 896 |
|---|---|---|---|---|
| Late frames of 2700 before step 0 | 0 | 3 | 31 | |
| since then | 0 | 0 | 3 | 44 |
| at 3.5 pixels a frame | 0 | 0 | 3 | 104 |

So the worst frame had about 11% to spare on a Super Nintendo and 24% on a Mega Drive, and has **20% and 30%** now, at either speed.
What parts of the game took before, from a second trial with 1500 frames, where the first late frame came at 128 rounds:

| | |
|---|---|
| **The scenery** made the worst frames | without it the first late frame came at 288 rounds. So it cost more than a quarter of a frame |
| Dust | about 8%: 176 rounds without it |
| Signs, `bump`, `overtake`, showing the cars | between nothing and 5% each, too little to tell apart |
| A jump and a drift angle for all six cars, *tried* | about 5%: 96 rounds with them |
| Eight more things with `Depth`, standing still, *tried* | 17 to 22%: 32 rounds with them, or none, by the order in which they have to be sorted |
| The same eight without `Depth` | about 8%: 80 rounds |

**Step 1 costs 9% of a frame on a Super Nintendo, and not the 5% planned for it.** *Measured* like above, with the player as a rival and all cars
at their new speeds, up to 2.55:

| Rounds added | 32 | 64 | 80 | 96 | 112 |
|---|---|---|---|---|---|
| Late frames of 2700, First Furrow | 0 | 0 | 15 | 89 | 320 |
| Proving Ground | 0 | 1 | | 83 | |
| First Furrow, without sending pictures of cars | | | | 10 | 111 |

| Rounds added, Mega Drive | 256 | 512 | 768 |
|---|---|---|---|
| Late frames of 2700, First Furrow | 0 | 0 | 170 |
| Proving Ground | 0 | 1 | 155 |

**Step 2 wins some of it back,** although the others do more. They steer in every fourth frame and not in every second one, there are four puffs of dust and not six,
and a look is at one car or two. *Measured* like above:

| Rounds added, Super Nintendo | 64 | 80 | 96 |
|---|---|---|---|
| Late frames of 2700, First Furrow | 0 | 1 | 3 |
| Proving Ground | 0 | 1 | 5 |
| Proving Ground, a player alone with their buttons | 0 | | 0 |

On a Mega Drive at 512 rounds it is none or one.

**Step 3 spends most of the rest.** *Measured* like above, with items, on tracks whose rivals use them:

| Rounds added, Super Nintendo | 32 | 48 | 64 |
|---|---|---|---|
| Late frames of 2700, Long Drop | 0 | 2 | 4 |
| First Furrow, Proving Ground | 0 | | |

On a Mega Drive none is late at 256 rounds, on any track. So a Super Nintendo has **5%** left in its worst frame, of 20% before step 1.
What moves in a place and the frame of the game have to live on that, or win some back first.

No frame is late without the loop. But 11% had to pay for the tempers, the items and what moves, so step 3 had to be careful with it. About a third of what step 1 costs is the sending of pictures. The rest is the higher speed, which needs more rows of the scenery, and the new rules.

### The scenery is fast enough

The new game needs 3.1 pixels a frame for the car, and 3.5 with the lead of the camera. **The aim was 3.5 without a hole, and 20% to spare in the
worst frame.** That pays for the 5% above, and for items and rivals. Before step 0 the drawing fell behind at more than 2.2: at 2.6 a third of all frames had a hole at
the edge of the picture. Now there is none, with a camera that goes at 3.5 in each of 32 directions in turn. A test in
`rally.rs` does that.

What did it:

1. **[A part of a map](../../../docs/language.md#maps-larger-than-a-playfield) as one operation of the engine.** A cell of a row takes a sixth of what it takes one by one, *measured*.
   Emberfall needs the same for [issue 66](https://github.com/va1erian/bitstudio/issues/66).
2. **A map of tiles** in place of one of squares of 64x64 pixels, so that there is one look-up for a cell and not two.
3. **Steps that take as long as each other.** The drawing of a row, its tops and those of the row below the signs is two steps, and so is a column. There is one step in a
   frame. That is enough up to 3.1 in any direction. Beyond that there is now and then a second one.
4. **Less for the cars:** the list of the order, dust that comes with the steering, no sums with pushes of 0.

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

`entities` in `rivet.toml` is 8, and six of them are cars. That is still enough: what rolls is drawn and not an entity, as below.

## Room for eight tracks

| | Limit | One track, today | Eight tracks | |
|---|---|---|---|---|
| Tiles of paintings | 65535 | 1792 | 14336 | fits |
| Different tiles in a stage | about 900 | 890 | 900 each, as each track is a stage of its own | full |
| Different cells in a map | 2048, as the sheet is 1024 pixels high | 873 | up to 1750 each | mirrors are cells of their own |
| Blocks of maps | 65536 | 4096, of which 285 are different | 32768 | fits |
| Table of the road | 32 KB each | 2.6 KB in 5 arrays | 8 tracks, and 4 the other way round: 7 KB in the largest | fits |
| Stages | 64 | 2 | about 14 | fits |
| Pictures and maps in the ROM | 2 MiB | 0.1 MB | about 0.5 MB | fits |
| Songs, Super Nintendo | 64 KB | 51.3 KB | 58 KB with 9 more, at the 0.74 KB of a song in Emberfall. Since step 3 it is 62.8 KB with 2 | **does not fit** before the recordings are smaller |

**The room is no longer why there are eight.** Before step 0 a sheet had squares of 64x64 pixels, and more than eight tracks did not fit. Now it has
each different tile once, and a map says which goes where. What a track may have is limited by the tiles of its stage. Eight are still as many as can be made well.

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
| ~~Scenery at 3.5 pixels a frame~~ | **it is there**: no hole, and 20% to spare on a Super Nintendo | |
| **Is drifting fun?** One person so far: "quite challenging", and "fun enough" to go on. With the slide a drift "feels good" | five people drive First Furrow for ten minutes, and nobody has to be asked to go on. By the third lap all of them drift | the numbers. Then a drift that begins by itself when one turns hard, with A only to hold it |
| A with B | nobody lets go of B by mistake in the second race | the switch of the options becomes the rule |
| The view sideways on a Super Nintendo at 2.6 | nobody says that corners come out of nowhere | more lead, then less speed |
| ~~What lies on the road, as tiles~~ | **it works**: nine lumps, and no late frame | |
| Mirrored cars | nobody notices that the light changes sides | 16 headings for the player, and mirrored ones for the rivals, at the price of the moods |
| Do people know who is who? | after one cup, without names on the screen, four of five are told apart by how they drive. One person so far: "they drive nothing alike", and "some of them act a bit like psycho", which is meant as praise | fewer habits, and stronger ones |
| Duel | two people play five rounds, and then five more | it is left out, and nothing else hangs on it |

The first two decide whether this game exists. One of them is answered. For the other there is the word of one, and four more people have to try it before the handling
is frozen in step 3.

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

**Step 0** is done. The six cars are rendered with all 16 headings and their shadows, neither mirrored nor tight, as only [the pictures that are
shown](../../../docs/language.md) are in video memory.

**Of step 1** everything is built. *Measured:* the search and the game agree on a lap not to 5% but in each step, on both tracks, and a test drives the best lap of each in the
game. Whether drifting is fun, and whether A with B, the view on a Super Nintendo and the engine are pleasant, takes
[five people](#to-be-tried-first), of whom one has played.

**Of step 2** everything is built that needs no items. *Measured* in 200 races on each track without a player: everybody wins some, from 4 to 71 on First Furrow and from 11 to 56 on the
Proving Ground. A test runs a hundred. Whether one can tell the five apart has been
answered by one person, with yes. On First Furrow Clara won more than a third, which step 3 has
changed.

**Of step 3** everything is built, and what is left is a question for people: whether they choose Long Drop over First Furrow. **The handling
is not frozen before that is answered.** One person has played it: items and jumps are good, being crushed is funny, the puddle looked too
plain, and the tracks use the same curve everywhere. So there are [more kinds of corners](tracks.md#what-a-track-is-made-of) now, and both tracks were laid out anew.
They like that "much better", but a drift was "closer to a turn more button". So now the car [slides](gameplay.md#the-drift), and that "feels good".
*Measured* in 300 races on each of the three tracks without a player: everybody arrives, everybody wins between 12 and 89, and nobody a third.

What turned out otherwise than planned:

- **The quarry was too rich:** 1077 different tiles, and 900 are allowed. Smaller things that stand on whole tiles, a narrower edge of gravel
  and the same straight pieces around each crossing brought it to 962, and `alike.py` replaces the last 62 by ones that look nearly the same.
- **Sound memory is nearly full** on a Super Nintendo: 62.8 of 64 KB with two songs and the sounds of the items. So there is no room for the
  songs of the other places as they are planned, before the recordings get smaller.
- **Items have changed who wins.** Clara won 47 of 100 races when they came, as she is hit least. All speeds had to be found anew, and Emma
  has a better line now.
- **A rival who was flat rolled on at full speed at first,** and only slowed down bit by bit. A test found that. Now they lose as much as the player does.
- **Rivals drove a whole circle** when they had missed a stop on their left, as they turned to the right for whatever was behind them. The
  new sharp corners to the left showed it. Each circle cost 60 to 80 frames.
- **All three leaps of Long Drop go north or south,** so a leap from the west or the east has not been painted or driven here. Only the grey track has one.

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
| `items.rv`, `cunning.rv`, `thrown.rv` | what one has; when the others use it; what rolls on the road |
| `mishaps.rv` | what happens to whoever is hit |
| `lying.rv` | what lies on the road, as tiles |
| `codriver.rv`, `moods.rv`, `hud.rv` | signs |
| `noises.rv` | which sound may end which |
| `camera.rv`, `world.rv` | where one looks; what is drawn |
| `places.rv` | the tracks and places: sheet, maps, first stop, song, laps |
| `cup.rv`, `clock.rv`, `duel.rv` | the modes |
| `cards.rv`, `podium.rv`, `menu.rv` | the screens between them |
| `keep.rv`, `pale.rv` | saving; laps as places |
| `handling.rv` | the numbers of the player's car *(there)* |
| `roads.rv`, `paces.rv`, `kinds.rv` | made by the tool *(there)* |

`tools/rally_art` has a file for each track with its map and one for the things of each place, and all else is made from them. `lap.py` is the search, which is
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
