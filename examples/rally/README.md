# Clay Rally

A race of six cars over three laps of a country road, where everything on the screen is
a 3D model that was rendered beforehand, as in the games of the middle of the nineties.
The red car is yours. If nobody presses a button, the title shows a race by itself.

| Button | |
|---|---|
| A | drive |
| B | brake, then go back |
| left, right | steer |
| Start | start, or leave the race |

Grass is slow. The road goes on over the edges of the world, and only counts if you
follow it: a car that is lost is put back where it left.

The other drivers keep to a lane and change it when a car is close ahead. They wait a
little for a player who is far behind, and catch up with one who is far ahead. Cars that
touch push each other apart.

How it could become a whole arcade game, with eight tracks, drifts, jumps, items and rivals one
can tell apart, is in [the design of the whole game](design/README.md).

| File | |
|---|---|
| `main.rv` | the title, a race and its results, one after the other |
| `world.rv` | the world on the playfields |
| `cars.rv`, `drivers.rv` | how cars drive, and who steers them |
| `race.rv`, `hud.rv` | laps, places and times, and the signs that show them |
| `dust.rv`, `sound.snd` | what the wheels throw up, music and effects |
| `instruments.snd` | what plays them, with recordings from `samples` |
| `track.rv` | the road, made with the pictures |

## A world larger than a playfield

The world is 1024x1024 pixels, eight times a playfield. `maps/world.map` has the number of
a tile for each of its 128x128 cells: `gfx/land.png` has the ground of that tile in its
upper half, and what stands higher than a car at the same place in the lower one. As the
camera moves, `world.rv` draws the row or the column that comes next beyond the edge of
the screen, with [`back.part` and `front.part`](../../docs/language.md#maps-larger-than-a-playfield).

Where the cars line up is in the map too, as six
[things](../../docs/language.md#things-in-a-level): open it in BitStudio to move them.

A Super Nintendo has little time to spare with six cars, so the work is spread over
frames: a row or a column takes two, half of the cars steer in each, and a driver looks once in
16 frames at the next car, which `race.rv` knows from the order of the race. Then the
camera can go at 3.5 pixels a frame, nearly twice as fast as the cars do, and a fifth of the
slowest frame is left.

## From models to tiles

`tools/rally_art` makes all pictures, the maps, and `src/track.rv`:

```bash
pip install pillow numpy
python tools/rally_art/make.py
```

It needs Blender 5; the environment variable `BLENDER` names the program if it is not
on the path. `make.py red0 pine` renders only these again, and `make.py --reduce` uses
the renders there are, which are in `target/rally_art`.

| File | |
|---|---|
| `space.py` | the camera, the sun and the sizes that all share |
| `models.py` | the models, made of boxes, cones and lumps |
| `layout.py` | the road as a map of letters, and where things stand |
| `render.py` | runs in Blender: each piece by itself, four times as large, and its shadow |
| `stand.py`, `title.py` | the scene of the title, and its colours |
| `signs.py` | numbers and small letters |
| `compose.py` | puts the pieces together, and the tops of things on the other playfield |
| `../clay` | what [Emberfall](../emberfall) uses too: solids, lights, running Blender, and choosing palettes and dithers |

What makes it fit in a console:

- **One light and one camera** without perspective. A thing looks the same wherever it
  stands, so its tiles are in video memory once. The pattern of the dither repeats
  within a tile for the same reason. The world has 16384 cells on each
  playfield and about 900 different tiles.
- **Three palettes for the scenery**, chosen together with which tile uses which, and
  one for the cars, the signs and the font. All colours are ones a Mega Drive has.
- **Shadows** of the scenery are part of the ground. A sprite cannot dim what is behind
  it, so the shadow of a car is a chequered black.
- **Small cars**, of 24x24 pixels. Sprites of a Super Nintendo have 512 tiles, and three
  colours of cars in 16 headings take 432. `SCALE` in `space.py` is the size of all models.
- **Tops**: what is higher than the car is on the front playfield, over the sprites.
  `split` in `compose.py` says where a thing is cut, and the tiles where the cut
  would show are solid.

`crates/rivet-project/tests/rally.rs` compares each picture of a lap on the consoles with
the PC, and the edges of the screen with the world, and checks the rules of a race.
