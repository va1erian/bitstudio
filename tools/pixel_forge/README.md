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
| | `finish.py` | Does both to pieces, poses and scenes, and keeps the colours that were painted for consoles that show more |
| 6 | `ground.py` | Makes tiles that repeat, four variants that fit beside each other, and the pieces for one ground on another |
| 7 | `pieces.py` | Cuts pieces of a level out of a template that was painted over, sets each back to where its template is, and closes strips so that they repeat |
| 8 | `preview.py` | Shows in `.pixel_forge/preview/` what was painted above what the game gets, and walkers as a GIF |

What comes out of step 3 is kept in `sources/`. It is small, so it is in the repository: everything after it can be
changed and run again without a key and without paying.

**Look at the preview.** The checks find a wrong grid, a missing frame and a colour too many. They do not see a
third arm. If one is there, set `take = 2` on the picture in the recipe and ask with `--paint` again.

**Drawing in a picture.** The tool does not replace a picture that was changed since it made it, unless it is told to with
`--replace`; that is also needed after a change of the palette. Whoever finishes a picture by hand takes it out of the recipe
and out of `sources/`, as the tests compare the two.

## A recipe

[`recipes/emberfall.toml`](recipes/emberfall.toml) has one of each of the first three kinds, and
[`recipes/hard_landing.toml`](recipes/hard_landing.toml) has pieces.

| Kind | Gives | |
|---|---|---|
| `walk` | nine frames of 24x32 in a row: front, back and left, each standing and with either foot forward | `what` is a text, `like` rows of sheets as `gfx/heroes.png#1`: the first is the template |
| `props` | things in boxes of `frame` pixels, on the lower end of their box | `what` has a text for each box; each thing gets the one palette that suits it best |
| `ground` | four grounds and up to three borders, in cells of 16x16 | `what` and `palettes` have four; `borders` say which lies on which |
| `pieces` | parts of a level seen from the side, each a picture of its own in `folder` | `canvas` is the size of the template, `templates/<recipe>/<name>.png`; `pieces` say where each is in it, and what; `repeats` is the width after which a strip goes on in itself |

| `design` | a drawing of somebody or something, large, to be shown with what follows it | like `pieces` without a template |
| `scene` | a full screen without gaps, in `folder` | `canvas` is up to 320 pixels wide, as the screen of a Mega Drive (a Super Nintendo shows the middle 256): best `[320, 180]`, which the model paints pixel by pixel. An odd size comes back shrunk, and is refused. `at` and `size` say which part of it is kept; each 8x8 pixels have one of its `palettes` |
| `poses` | somebody in many poses, as one row of frames in `folder` | `frame` is the size of one, `columns` and `rows` say how they are on the `canvas`, and `poses` has a text for each; the template is a chart of the poses |

Without `palettes` a `walk` or `props` gets up to 15 colours of its own, which stay apart on a Mega Drive.

Pieces keep the place, the size and the outline of their template, as levels stand on them. A canvas is best 256 pixels wide:
the model likes to paint on that grid, whatever it is told. For the things and bosses of Hard Landing the templates are renders, laid out by `tools/landing_art/templates.py`:

```bash
python tools/pixel_forge/make.py tools/pixel_forge/recipes/hard_landing.toml crab_body --paint  # asks for a sheet anew
python tools/landing_art/make.py --reduce coast gunship crab                                    # builds the first stage of it
python tools/landing_art/fine.py coast gunship crab                                             # and with more colours, from the sources
```

What stands before a `scene` is painted on the canvas of that scene, with the scene shown in `like`: on a smaller canvas it gets coarser than
what is behind it, although its pixels are as large. A coarser picture in `like` has the same effect.

With `scratch = true` there is no template: the model designs the pieces, and only their place and size are given. That is for
what a rough render would spoil, as its blotches are seen through the paint. Such a piece stands in the middle of its box, on
the last row; a strip has its canvas alone, and `top` is the row on which its level edge comes to lie.

Whoever moves is painted in two steps. First a `design`, for which the model is shown nothing. Then `poses`, for which it is shown the design and
a chart: every part of the body in one flat colour, with no light on it. A colour that shall have a shade needs one in the palette: skin beside a brown that is too dark for it stays flat. So the chart says where the hands, the feet and the gun are, and the
design says what it all looks like. A chart that is stiff gives a stiff sprite, so the poses of a run are larger than life, and are set by hand in
`tools/landing_art/people.py`. A frame that was painted a little beside its place is set back. For Hard Landing `tools/landing_art/actors.py`
makes the sheets of the game of the poses. If the squares come out smaller than the grid, show finished sprites instead of a design.

A sheet of ground is 256x80 pixels. Above are the four grounds, each as 2x2 cells that may stand in any order. Below,
for each border, are 5x3 cells: an island of 3x3 with its sides and corners, then the four cells where only one corner
is of the other ground (lower right, lower left, upper right, upper left) and two more variants. An area
has to be at least two cells wide.
