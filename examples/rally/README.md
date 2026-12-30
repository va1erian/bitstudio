# Clay Rally

A race of six cars over three laps of a country road, where everything on the screen is
a 3D model that was rendered beforehand, as in the games of the middle of the nineties.
The red car is yours. If nobody presses a button, the title shows a race by itself.

| Button | |
|---|---|
| B | drive |
| A and a direction, at speed | drift, for as long as A is held |
| A alone | brake, then go back |
| C | use the item |
| left, right | steer; in the air, spin; on the title, choose the track |
| Start | start, or pause the race; C, or Y on a Super Nintendo, leaves it from there |

At full speed the car does not get around a corner by steering. A drift does. The tail breaks out and the car slides on for
a moment before it follows its nose, so begin it early, and steer against it if the tail comes too far around. A drift through
a whole corner is worth a **spurt** when A is let go: a short one when the sparks at the wheels are yellow,
and one three times as long when they are orange. There are four other ways to a spurt: press B while the 1 is
shown, spin once around in the air and land straight, pull out from close behind
another car, or drive over a yellow pad. A sign at the upper edge tells which corner comes next.

There are three tracks. **First Furrow** goes through a countryside, with a long slanted straight in the second half of it. **Long Drop** is in a quarry, where the road crosses
itself three times and leaps over itself each time: whoever is too slow lands among the others. **Proving Ground** is grey, with a
leap, mud, water, ice, a pad and sharp corners, to try how they drive.

## Items

A lump with a question mark has an item in it. One can hold one at a time, and what one gets depends on the place:

| | |
|---|---|
| **Lump** | rolls ahead in the lane where it was thrown, and flattens the first car it meets |
| **Slip** | a puddle behind the car. Whoever drives in slides for a second |
| **Spring** | a jump |
| **Glaze** | takes the next hit |
| **Fire** | a whole spurt |
| **Roller** | four seconds as a rolling pin: a spurt, and everybody it touches is flat |

Whoever is **flat** rolls on at half the speed for not quite a second, and then blinks for two, in which nothing can hit them. A car that lands on
another one flattens it as well. What comes from behind shows its sign at the edge of the screen before one sees it.

Grass is slow. The road goes on over the edges of the world, and only counts if you
follow it: a car that is lost is put back where it left.

## The five others

One can tell who somebody is by how they drive:

| | Car | |
|---|---|---|
| **Bruno** | black | pushes whoever is beside him, twice as hard as anybody else, and steams. He runs wide in half circles: the inside is free. He uses an item the moment he has it, whether it hits anybody or not |
| **Clara** | white | drives the best line there is, and touches nobody if she can help it. Her items are for whoever follows her |
| **Diego** | yellow | has sparks at his wheels in every corner. One in eight goes wrong, and he slides around once |
| **Emma** | violet | drives where the car behind her wants to go, with a note above hers. She keeps an item for a corner with somebody behind her, or for whoever has hit her |
| **Frank** | blue | starts last and late, sits in slipstreams until he has a spurt, and gains with each lap. On the last one, drops of sweat are above whoever he is after, and he remembers his item |

Whoever is hit remembers it for ten seconds, and shows it. Bruno goes after them, and Frank keeps away.
Somebody more than two seconds ahead of the player waits a little, but not on the last lap. **Nobody gets
faster because the player is ahead.**

How it could become a whole arcade game, with eight tracks, items and cups, is in [the design of the whole game](design/README.md).

| File | |
|---|---|
| `main.rv` | the title, a race and its results, one after the other |
| `world.rv` | the world on the playfields |
| `places.rv` | the tracks: their scenery, and where each begins in the tables |
| `handling.rv` | all numbers of the player's car, and of the ground |
| `cars.rv`, `drivers.rv` | how cars drive, the player's buttons, and how one keeps to the road |
| `tempers.rv` | the five others, as numbers |
| `rivals.rv`, `moods.rv` | what they do and why; what they feel, and whom they do not forgive |
| `items.rv`, `cunning.rv` | who has which item and what it does; when the others use theirs |
| `lying.rv`, `thrown.rv`, `mishaps.rv` | what lies on the road, what rolls along it, and what happens to whoever is hit |
| `drift.rv`, `air.rv`, `ground.rv` | the drift and what it pays, jumps, what a car drives on |
| `camera.rv`, `codriver.rv` | where one looks, and the sign of what comes next |
| `race.rv`, `hud.rv` | laps, places and times, and the signs that show them |
| `dust.rv`, `sparks.rv` | what the wheels throw up |
| `sound.snd`, `noises.rv` | music and effects, and which effect may end which |
| `instruments.snd` | what plays them, with recordings from `samples` |
| `roads.rv`, `paces.rv`, `kinds.rv` | the roads of all tracks, how fast one can be at each place, and what a car drives on in each tile, made by the tools |

## A world larger than a playfield

The world is 1024x1024 pixels, eight times a playfield. `maps/world.map` has the number of
a tile for each of its 128x128 cells: `gfx/land.png` has the ground of that tile in its
upper half, and what stands higher than a car at the same place in the lower one. As the
camera moves, `world.rv` draws the row or the column that comes next beyond the edge of
the screen, with [`back.part` and `front.part`](../../docs/language.md#maps-larger-than-a-playfield).

Where the cars line up is in the map too, as six
[things](../../docs/language.md#things-in-a-level): open it in BitStudio to move them.

A Super Nintendo has little time to spare with six cars, so the work is spread over
frames: a row or a column takes two, the others steer in every fourth one and at most two of them
at once, and each looks once in 16 frames at the car before and the one behind, which `race.rv` knows
from the order of the race. Then the camera can go at 3.5 pixels a frame, and the fastest car, in a
spurt, goes at 3.1. More than a twentieth of the slowest frame is left.

**What lies on the road** is tiles too, and so costs no sprites: `lying.rv` puts them on `front`, where a road has nothing, and does it again
when the scenery comes into view and is drawn over them. A puddle on the grass is only drawn where no top of a tree or a crane is.

## From models to tiles

`tools/rally_art` makes all pictures, the maps, `src/roads.rv` and `src/kinds.rv`:

```bash
pip install pillow numpy
python tools/rally_art/make.py
```

It needs Blender 5; the environment variable `BLENDER` names the program if it is not
on the path. `make.py red0 pine` renders only these again, and `make.py --reduce` uses
the renders there are, which are in `target/rally_art`. `make.py --roads` needs no Blender: it
works out the roads, the grey track and the small signs anew, for a road that changes
under the scenery there is. `make.py --cars` renders only what moves in a race, and `make.py --track quarry` the scenery of
one track, by the name of its map.

| File | |
|---|---|
| `space.py` | the camera, the sun and the sizes that all share |
| `models.py` | the models, made of boxes, cones and lumps |
| `quarry.py`, `wares.py` | the models of the quarry; the items, half of them drawn and half of them models |
| `places.py` | the ground and the light of each place |
| `track.py`, `tracks.py` | what there is to say about a track, and the list of them |
| `first_furrow.py`, `long_drop.py`, `proving.py` | the tracks as maps of letters, and where things stand |
| `grey.py` | a track in flat colours, to drive on it before anything is painted |
| `pieces.py` | the shapes a road can have in a piece of the ground, and their names |
| `roads.py` | from letters to a road: its line, its stops, and what the ground is |
| `corners.py` | where a road turns, how far and how fast |
| `codriver.py`, `tables.py` | which corners are one sign, and `src/roads.rv` with `src/kinds.rv` |
| `marks.py` | signs, sparks and the shadow, which are drawn and not rendered |
| `lap.py`, `novice.py` | the fastest lap, and that of somebody who is not so good |
| `pace.py` | `src/paces.rv`: the speed and the line of the fastest lap, at each stop |
| `render.py` | runs in Blender: each piece by itself, four times as large, and its shadow |
| `stand.py`, `title.py` | the scene of the title, and its colours |
| `signs.py` | numbers and small letters |
| `compose.py` | puts the pieces together, and the tops of things on the other playfield |
| `alike.py` | leaves out tiles that look nearly like another one, until there is room |
| `../clay` | what [Emberfall](../emberfall) uses too: solids, lights, running Blender, and choosing palettes and dithers |

What makes it fit in a console:

- **One light and one camera** without perspective. A thing looks the same wherever it
  stands, so its tiles are in video memory once. The pattern of the dither repeats
  within a tile for the same reason. The world has 16384 cells on each
  playfield and about 900 different tiles.
- **Every piece of road once.** A road has fourteen shapes, and the other directions are mirrors, which cost no tiles. For that
  the sun shines on a road from all four sides. Only things have a shadow.
- **Three palettes for the scenery**, chosen together with which tile uses which, and
  one for the cars, the signs and the font. All colours are ones a Mega Drive has.
- **Shadows** of the scenery are part of the ground. A sprite cannot dim what is behind
  it, so the shadow of a car is a chequered black.
- **Small cars**, of 24x24 pixels. Six colours in 16 headings are 864 tiles, and a Super Nintendo has 512 for
  sprites. So only the pictures that are shown are there: 9 tiles for each car, sent
  when it turns. `SCALE` in `space.py` is the size of all models.
- **Tops**: what is higher than the car is on the front playfield, over the sprites.
  `split` in `compose.py` says where a thing is cut, and the tiles where the cut
  would show are solid.

## How fast is it?

`lap.py` has the rules of the player's car once more, in whole numbers as the console has them, and reads
the numbers from `handling.rv`. It tries all buttons and keeps the best 1200 cars:

```bash
python tools/rally_art/lap.py
python tools/rally_art/novice.py
```

| | First Furrow | Long Drop | Proving Ground |
|---|---|---|---|
| The best lap, with drifts and without | 21.0 s, 23.4 s | 30.4 s, 32.1 s | 31.7 s, 35.2 s |
| Somebody with slow hands and a poor eye | 23.9 s, 27.0 s | 33.4 s, 35.9 s | 34.8 s, 41.6 s |

Who changes a number in `handling.rv` has to search again, as a test drives these laps in the game:
`python tools/rally_art/lap.py world crates/rivet-project/tests/rally/furrow.keys`, and the
same for `quarry` and `proving`. `tools/test_laps.py` checks that drifts are worth it, and only in corners. In a wide one they are worth less.

The others do not obey these rules. They have `src/paces.rv`, which is the fastest lap as a table, and drive at 84 to 98% of
it: `python tools/rally_art/pace.py` writes it anew. So they need about 27 seconds for a lap of First Furrow, 37 for Long Drop and 40 for the Proving Ground.
Of 200 races on each track without a player, this is how many each of them won:

| | Ada | Bruno | Clara | Diego | Emma | Frank |
|---|---|---|---|---|---|---|
| First Furrow | 21 | 31 | 49 | 51 | 41 | 7 |
| Long Drop | 50 | 25 | 17 | 35 | 32 | 41 |
| Proving Ground | 31 | 65 | 14 | 43 | 41 | 6 |

`crates/rivet-project/tests/rally.rs` compares each picture of a lap on the consoles with
the PC, and the edges of the screen with the world, and runs a hundred races to see who wins. The tests in
[`tests`](tests) are about the rules of a race, what items do, and that each of the others does what the
table above says: `rivet test examples/rally` runs them in a second.
