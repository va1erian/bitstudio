# From renders to consoles

What the games have learnt about tiles, palettes and sprites. The code is in `tools/clay/inks.py` and in `compose.py` or `develop.py` of each game.

## Colours

- **Only colours that a Mega Drive has.** Its levels of red, green and blue are 0 52 87 116 144 172 206 255 (`LEVELS` in `inks.py`, from
  `MD_LEVELS` in `crates/rivet-mir/src/target.rs`). Then all machines show the same.
- **15 colours and one see-through** in a palette, and four palettes for backgrounds. Each tile of 8x8 has one of them.
- **Distances are measured in Oklab** (`to_lab(to_linear(rgb))`), where they are what the eye sees.
- **The dither is a 4x4 pattern** (`DITHER`). It repeats within a tile, so even ground gives the same tiles everywhere. Error diffusion would make every
  tile a new one.

There are three ways to choose colours:

| Way | For | Example |
|---|---|---|
| **Found**: `share_palettes` divides tiles between palettes and chooses the inks | scenery that has a stage for itself | `rally_art/compose.py`, `tether_art/compose.py` |
| **Given**: a list of named colours, and each pixel takes the nearest | many areas that share people and palettes | `emberfall_art/colors.py`, `palettes.py`, `develop.drawn` |
| **By material**: the light only chooses between the 4 or 5 shades of a material | people and monsters, whose faces have to stay clean | `emberfall_art/looks.py`, `landing_art/colors.py` |

**By material** takes two renders. The first is the model in white clay, for its light. The second gives each material a number as its colour, with one sample, a tiny filter
and the view transform "Raw", so that no two numbers mix. `develop.py` takes the material that most samples of a pixel have, and its shade from the light. Then it draws
a line around the figure in the dark colour of what it is beside. Black is for eyes.

## Tiles

- A stage of Clay Rally may have 900 different tiles, one of Emberfall 860, as a font and signs need room as well. The tools print what was found:
  `quarry: 900 different tiles of scenery, at most 900`.
- **Build from a kit.** What is long repeats a small part: 8 pixels of shingles, one post of a fence, one tree for a wood. Things stand on whole tiles, or each place
  gives new ones.
- **Use mirrors.** A mirrored tile costs nothing. Clay Rally's roads have the sun from all four sides, so that a mirrored piece is not lit from the wrong one.
- **Too many tiles?** First fewer and calmer things on the ground, then `rally_art/alike.py` or `emberfall_art/thrift.py`, which replace a tile by one that looks nearly the same.
- **What hides the player** is cut off and goes to the front playfield (`split` in `rally_art/compose.py`, `stage.py` in Emberfall).

## Sprites

- One palette for all that moves is best: red, blue and yellow of the cars share it with the signs. Try the hardest colour first. A green car was no good on grass.
- **Turning things** get a picture for each heading. 16 are enough for a car of 24x24 pixels. The sun for cars is higher (`CAR_SUN`), so that the shadow fits into the picture.
- Large sets of pictures do not fit into video memory. Rivet can send only the picture that is shown: see "sent when it changes" in `docs/language.md`.
- **Steps of a walk keep the head of the picture that stands**, moved by a pixel (`in_step` in `develop.py`). A head rendered anew seems to twitch.
- A sprite cannot dim what is behind it: its shadow is a chequered black.
- What is small and flashes is better drawn than rendered: sparks, digits, signs, windows, letters (`marks.py`, `signs.py`, `effects.py`).

## Beginning the art of a new game

Copy the smallest pipeline, `tools/tether_art`, and not the largest:

1. `space.py`, or constants at the top: camera, sun, scale, the size and the standing point of each picture. Both Pythons import it, so it may use neither `bpy` nor Pillow.
2. `models.py`: functions, and a table from names to them. Only Blender imports it.
3. `render.py`: reads the folder and the names after `--`, and makes a new scene for each. It puts its own folder and `../clay` on `sys.path`, as Blender does neither.
4. `compose.py`: reduces, and writes `gfx/`, `maps/` (with `levels.write`) and tables in Rivet.
5. `make.py`: calls `farm.render` and `compose.write`, with the three ways to call it. Renders go to `target/<game>_art`.
6. A section "Pictures" in the README of the game: how to run it, and what each file does.

Start with a grey box: one thing, one ground, on the screen of the game. Only then build the rest. In Clay Rally the size of the cars, the
number of palettes and the tiles for sprites were all decided by such trials.
