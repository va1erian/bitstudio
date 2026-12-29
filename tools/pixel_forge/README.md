# Pixel Forge

Paints characters, things and ground for a game with Google's Nano Banana 3, and turns
the answers into pictures that the consoles take as they are.

```bash
python tools/pixel_forge/make.py tools/pixel_forge/recipes/emberfall.toml                # rebuild all, free
python tools/pixel_forge/make.py tools/pixel_forge/recipes/emberfall.toml tinker --paint # ask for one, about 8 cents
python tools/test_pixels.py
```

It needs Python 3.11, `numpy` and `pillow`; painting also needs `GOOGLE_AI_APIKEY`, in the environment or in a
`.env` file in this folder's repository or above it.

## What happens

| | Module | |
|---|---|---|
| 1 | `recipe.py`, `prompts.py`, `likeness.py` | The recipe says *what* is to be seen. The rules of the grid, the palette in hex and enlarged pictures of the game are added. A walker gets one of the game's own as a template of 72x96 pixels, which keeps size, poses and even the bob of the steps |
| 2 | `nano.py` | Asks once, and keeps each answer in `.pixel_forge/`: there is no seed, so none can be had again |
| 3 | `grid.py` | Measures the size of the squares (18.96 dots, say), follows their lines, and makes one pixel of each |
| 4 | `sheet.py`, `tidy.py` | Cuts the frames without cutting off hats, sets them in place, and takes away crumbs and pinholes |
| 5 | `colour.py` | Finds the shades and gives them colours of the palette, all together, so that a shadow stays a shadow |
| 6 | `ground.py` | Makes tiles that repeat, four variants that fit beside each other, and the pieces for one ground on another |
| 7 | `preview.py` | Shows in `.pixel_forge/preview/` what was painted above what the game gets, and walkers as a GIF |

What comes out of step 3 is kept in `sources/`. It is small, so it is in the repository: everything after it can be
changed and run again without a key and without paying.

**Look at the preview.** The checks find a wrong grid, a missing frame and a colour too many. They do not see a
third arm. If one is there, set `take = 2` on the picture in the recipe and ask with `--paint` again.

**Drawing in a picture.** The tool does not replace a picture that was changed since it made it, unless it is told to with
`--replace`; that is also needed after a change of the palette. Whoever finishes a picture by hand takes it out of the recipe
and out of `sources/`, as the tests compare the two.

## A recipe

[`recipes/emberfall.toml`](recipes/emberfall.toml) has one of each kind.

| Kind | Gives | |
|---|---|---|
| `walk` | nine frames of 24x32 in a row: front, back and left, each standing and with either foot forward | `what` is a text, `like` rows of sheets as `gfx/heroes.png#1`: the first is the template |
| `props` | things in boxes of `frame` pixels, on the lower end of their box | `what` has a text for each box; each thing gets the one palette that suits it best |
| `ground` | four grounds and up to three borders, in cells of 16x16 | `what` and `palettes` have four; `borders` say which lies on which |

Without `palettes` a `walk` or `props` gets up to 15 colours of its own, which stay apart on a Mega Drive.

A sheet of ground is 256x80 pixels. Above are the four grounds, each as 2x2 cells that may stand in any order. Below,
for each border, are 5x3 cells: an island of 3x3 with its sides and corners, then the four cells where only one corner
is of the other ground (lower right, lower left, upper right, upper left) and two more variants. An area
has to be at least two cells wide.
