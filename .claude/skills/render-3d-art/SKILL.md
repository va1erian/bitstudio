---
name: render-3d-art
description: The 3DCG art pipeline of BitStudio's games (Emberfall, Clay Rally, Lawn Rally, Tether, Hard Landing, Undergrounds). Models are Python code for Blender, rendered and reduced to console tiles, sprites, textures or low-poly meshes. Use it to make, change or re-render pictures or models in tools/*_art or tools/clay, to start the art of a new game, or to run Blender on a cloud machine. For pictures painted by Google's image model use pixel-forge.
---
# Art from 3D models

Nobody draws the scenery, the people or the cars of the example games. **A model is a Python function** that puts boxes, cones and lumps
together. Blender renders it, and a second program reduces the render to what a console can show. So a colour, a size
or the light is changed in one place, and everything is made again.

```text
models*.py ──▶ render.py (Blender) ──▶ target/<game>_art/*.png ──▶ compose.py, develop.py ──▶ examples/<game>/gfx, maps, src
 solids         one light, one camera    4 or 8 times as large       colours, dither, tiles
```

`target/` is not in the repository. What comes out of the last step is, so **a game builds without Blender**.

Read what fits the job:

| Job | Read |
|---|---|
| Change or add something in a game that is there | this page, then the "Pictures" part of the game's README and the docstring of its `make.py` |
| Reduce renders to tiles and sprites, or begin the art of a new 2D game | [references/reducing.md](references/reducing.md) |
| Models, textures and figures for a 3D project (`kind = "3d"`) | [references/realtime-3d.md](references/realtime-3d.md) |

## Setting up Blender

The tools need Blender 5, `pillow` and `numpy`. They start the program that the variable `BLENDER` names, else `blender` on the path.

- **On a computer with Blender:** set `BLENDER` to the program if it is not on the path.
- **On a cloud machine:** there is no program, but Blender's Python module does the same. `bpy` 5.3.1 is what the CI uses, and it needs
  exactly Python 3.13. [scripts/blender](scripts/blender) stands in for the program:

```bash
python3.13 -m venv ~/bpy && ~/bpy/bin/pip install bpy==5.3.1 pillow numpy   # 430 MB
export BPY_PYTHON=~/bpy/bin/python BLENDER=$PWD/.claude/skills/render-3d-art/scripts/blender
~/bpy/bin/python tools/rally_art/make.py --cars                             # under a minute
```

If `import bpy` misses a library, install those of the job with `bpy` in `.github/workflows/ci.yml`.

## Making pictures

Each game has one script, `make.py`, with the same words:

| | |
|---|---|
| `make.py` | renders everything, then reduces it |
| `make.py NAME NAME` | renders only these again |
| `make.py --reduce` | uses the renders there are |

| Tools | Game | More |
|---|---|---|
| `tools/rally_art` | Clay Rally: cars in 16 headings, roads, a world that repeats | `--cars`, `--track quarry`, `--roads` (without Blender) |
| `tools/emberfall_art` | Emberfall: people with poses, monsters, towns, scenes | then `check.py`, for palettes and the Mega Drive |
| `tools/tether_art` | Tether: a robot, a level of blocks | |
| `tools/landing_art` | Hard Landing: a run and gun game from the side | `--reduce coast`; pieces in `painted/` go before renders, see the skill `pixel-forge` |
| `tools/lawn_art` | Lawn Rally, in 3D: fine models baked onto few faces, and a garden in plots | `--compose` in place of `--reduce`; runs `bpy` itself, and needs `shapely` |
| `tools/undergrounds_art` | pictures of the design of a 3D game | `--only rooms`; needs `rivet` built with `--release` |
| `tools/undergrounds_game` | Emberfall Undergrounds, in 3D: rooms from plans of letters, figures in parts, their movements | writes models itself; `--render` for the walls and large pictures |
| `tools/clay` | what they share: `solids.py`, `studio.py`, `farm.py`, `inks.py`, `levels.py`, `quantize.py` | |

- **`make.py NAME` and `--reduce` need all the other renders in `target/`**, as they reduce the whole game. In a fresh clone `make.py NAME` renders and then
  ends with a `FileNotFoundError` for another render. Render everything once, or use a narrower word such as `--cars`. To only render, use the command below.
- **Render little while you try things.** One model takes about a second, all of a game many minutes. `farm.py` runs four Blenders at a time.
- `farm.py` hides what Blender prints. When it only says "Blender could not make the renders", run the script by hand:
  `"${BLENDER:-blender}" --background --factory-startup --python-exit-code 1 --python tools/rally_art/render.py -- /tmp/look red0 pine`.
  This is also the quickest way to look at one model, and to fill `target/<game>_art` without reducing.
- **Do not change what is made by hand:** `gfx/`, `maps/` and the sources that a tool writes, such as `src/roads.rv`. The next run writes over it.
  Things that were placed in the map editor are kept (`tools/clay/levels.py`).
- **Look at what git says has changed.** Another version of Pillow packs the same pixels differently, and another version of Blender or numpy moves a few of them.
  Commit the pictures that you meant to change, and put the others back.

## Building a model

```python
from solids import box, cone, gable, lump, material, wedge, wheel

def crate():
    wood, iron = material("wood", (0.36, 0.16, 0.06)), material("iron", (0.20, 0.22, 0.40), 0.3, 0.4)
    box(wood, (16, 16, 14), (0, 0, 7))                         # size, then the place of its middle
    for x in (-7, 7):
        box(iron, (1.5, 17, 15), (x, 0, 7), bevel=0.3)
```

- **Lengths are pixels of the game**, 16 to a unit of Blender. `x` goes east, `y` north and `z` up. The origin is where the thing stands.
- **Colours are linear light**, not the numbers of a screen. `rough` and `metal` come after them.
- `bevel` rounds the edges, and catches the light. It is what makes things look like clay.
- `lump(..., rough=0.1, seed=3)` is a stone or a crown of leaves. Always give a `seed`: a run has to give the same picture again.
- People are built with `tools/emberfall_art/rig.py` (`ball`, `limb`, `head`, `POSES`) and dressed in `costumes.py`. There a place is (side, front, up).
- Exaggerate: large heads, thick limbs, few parts. At 24 pixels, whatever is thinner than a pixel is noise.

To add a thing to a game: write its function, name it in the table of its module (`THINGS`), give the size of its picture and the pixel on which it
stands in `space.py`, render it alone, look at it, then place it in the layout and run `make.py`. Leave room for the shadow on the right.

## What makes it look like one world

1. **One light and one camera for everything**, in `space.py`: `SUN` from the upper left, `SQUASH` for how far the camera looks down. No perspective, so a thing
   looks the same wherever it stands, and its tiles are in memory once.
2. **One scale.** Decide how many pixels a person or a car has, and measure all else by it.
3. **Cycles with a fixed seed, no denoising, view transform "Standard"** (`studio.new_scene`). "AgX" or "Filmic" would shift every colour.
4. **Shadows are rendered apart**: once the model, once only its shadow on a white floor. The game's ground is darkened by it.
5. **Render at 4 or 8 times the size and take the mean in linear light.** Never shrink the bytes of sRGB.
6. **Few materials, strong colours.** The palette is chosen for the whole scene, not for a model.

## Before it is done

1. Look at the render, at the reduced picture enlarged without smoothing, **and at the game** (`rivet test examples/rally --frames 300 --shot 299:look.png`).
2. `python tools/test_art.py` finds names that a module asks of another and that are not there; `python tools/test_maps.py` checks the maps. Neither needs Blender.
   Run `tools/test_landing.py` for Hard Landing, `tools/test_laps.py` for Clay Rally, `tools/emberfall_art/check.py` for Emberfall.
3. `python tools/check_file_length.py`: files stay under 500 lines, so a new family of models gets a file of its own.
4. Commit the tool and what it made together.
