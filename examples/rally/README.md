# Clay Rally

Six cars race on a country road, where everything on the screen is a 3D model that was
rendered beforehand, as in the games of the middle of the nineties. The red car is
yours; it finds its own way until a button is pressed.

| Button | |
|---|---|
| A | drive |
| B | brake, then go back |
| left, right | steer |
| Start | let the car drive by itself again |

Grass is slow. The world is as large as a playfield and has no edges.

The other drivers keep to a lane of the road and change it when a car is close ahead.
Cars that touch push each other apart. For a Super Nintendo to show 60 frames a second,
only half of the cars steer in a frame.

## From models to tiles

`tools/rally_art` makes all pictures, the map of what stops a car, and `src/route.rv`:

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
| `layout.py` | the road, and where things stand |
| `render.py` | runs in Blender: each piece by itself, four times as large, and its shadow |
| `compose.py` | puts the pieces together, and the tops of things on the other playfield |
| `../clay` | what [Emberfall](../emberfall) uses too: solids, lights, running Blender, and choosing palettes and dithers |

What makes it fit in a console:

- **One light and one camera** without perspective. A thing looks the same wherever it
  stands, so its tiles are in video memory once. The pattern of the dither repeats
  within a tile for the same reason. The world has 4096 cells on both playfields and
  about 800 different tiles.
- **Three palettes for the scenery**, chosen together with which tile uses which, and
  one for the cars, their dust and the font. All colours are ones a Mega Drive has.
- **Shadows** of the scenery are part of the ground. A sprite cannot dim what is behind
  it, so the shadow of a car is a chequered black.
- **Small cars**, of 24x24 pixels. Sprites of a Super Nintendo have 512 tiles, and three
  colours of cars in 16 headings take 432. `SCALE` in `space.py` is the size of all models.
- **Tops**: what is higher than the car is on the front playfield, over the sprites.
  `split` in `compose.py` says where a thing is cut, and `maps/surface.map` keeps cars
  from where the cut would show.

`crates/rivet-project/tests/rally.rs` checks that every machine shows a new picture
in each frame of a lap.
