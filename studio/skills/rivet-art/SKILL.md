---
name: rivet-art
description: How to draw pixel art and levels for a Rivet game as text files in art/ that `px` turns into pictures and maps, and how to make them look good. Load it before touching art/, gfx/ or maps/.
---
# Pictures and levels from text

The tool `px` draws all of `art/`, or with `names: ["hero"]` only that one, and shows it to you enlarged. It writes `gfx/NAME.png`, an enlarged `art/preview/NAME.png`, and `maps/NAME.map`.
Mistakes come with file and line. **Look at the picture after each change**, then at the game (skill `rivet-test`).
You have no other drawing program, and `gfx/` cannot be written by hand. To delete a file, write it empty.
Never work out the letters of anything larger than 16x16 in your head: use shapes, draw, look, and move a number.

## Colours: `art/main.pal`
One file for the whole game. A letter and a colour in each line. `.` is always see-through. `//` begins a comment.
Consoles have 4 palettes of 15 colours, so give every picture its colours from few **ramps**: dark, middle, light of one hue, the dark one
shifted to blue or purple, the light one to yellow. Hero, foes and ground differ in hue *and* in brightness. Avoid pure black and white but for
outline and sparkle.

The Mega Drive has only 8 steps of each of red, green and blue, so dark tones that are close become equal, or turn green or violet. Take
parts near 00 24 48 6d 92 b6 db ff, above all in dark blues and greys, and look at a picture with `target: "md"`.

## Pictures: `art/hero.px`
```px
size 16 16          // of one frame, multiples of 8
palette main        // art/main.pal
colours             // more letters, for this picture only
z #f0a0d0
frame idle
> oval 3 2 10 12 r
> shade r R
> rect 5 5 2 3 y
> rect 9 5 2 3 y
> outline k
frame hop           // a frame can begin as a copy
> copy idle 0 -1
```
A frame can also be written as rows of letters, all of them: 16 rows of 16 letters. Rows and shapes can be mixed; they are drawn in the
order they stand in, and `.` in a row leaves what is there.

| Shape | |
|---|---|
| `> fill C` | the whole frame |
| `> rect X Y W H C`, `> oval X Y W H C` | |
| `> line X0 Y0 X1 Y1 C`, `> poly C X0 Y0 X1 Y1 X2 Y2 ..` | |
| `> fade X Y W H C D` | from C above to D below, by dots |
| `> speckle X Y W H C PERCENT SEED` | grain, stars, leaves |
| `> shade C D` | the lower right edge of each patch of C becomes D |
| `> outline C` | a line around everything drawn so far. Leave a pixel of room at the sides |
| `> copy FRAME [DX DY] [flipx] [flipy]`, `> swap C D` | |
| `> text X Y SCALE C WORDS` | letters about 6 x 9 pixels, times SCALE. For titles, with `shade` and `outline` |

`tiles` on a line of its own makes a sheet of tiles: 60 colours instead of 15, but 15 in each 8x8. `columns N` sets how many frames stand in a row.
In code: `image("gfx/hero.png", 16, 16)`, frames numbered in the order they are written; `tiles("gfx/land.png")`.

## Whole screens: `paintings`
A title, a sky, a beam of light, a big foe on a playfield: draw it as one frame, as large as it is on the screen. With the line `paintings`
each frame also becomes a map by itself, `maps/NAME_FRAME.map`. No layout and no tiles by hand.
```px
size 256 224
paintings
palette main
frame left
> poly y 128 208 0 40 0 96
frame up
> poly y 128 208 104 0 152 0
```
```rust
let BEAM = tiles("gfx/beam.png");
let BEAM_LEFT = map("maps/beam_left.map");
// front.part(0, 0, 32, 28, BEAM_LEFT, BEAM);  shows it and takes away what was there; w and h are in tiles
```
`px` says how many different tiles that is. All playfields together have room for about 1000 at a time, and frames of one set count together:
flat areas and straight edges cost little, grain everywhere costs all of it. What is a mirrored `> copy left flipx` costs nothing. What is see-through stays empty in the map.

## Levels: `art/level1.lay`
```lay
sheet land          // art/land.px; a letter stands for one of its frames
. empty
# grass
o empty thing coin 4 4
F grass thing foe 0 -16 speed=2
rows
....o...
..##....
#####F##
```
makes `maps/level1.map`. `thing NAME DX DY value=..` places what the function `NAME` with `@place` makes, DX, DY pixels from the upper left of the
letter (`reference/language.md`, "Things in a level"). With frames of 16x16 a letter is 2x2 cells of the map. Every row is as long as the first.
Leave a sky of `. empty` and draw it on `back`.

## What looks good on these machines
1. **Outline first.** Somebody must know the figure as a black shape. Big head, big hands, one thing that sticks out.
2. Light from the upper left, on everything. Two or three shades for each patch, no more.
3. The hero has the strongest contrast of the screen. Backgrounds are darker, bluer and flatter than what one can touch.
4. Ground needs an edge: a bright line at its top, then calm. Draw 2 or 3 versions of the commonest tile and mix them, so that no grid is seen.
5. Tiles must fit each other: what leaves on the right enters on the left. Grain with `speckle` sits inside, not at the edges.
6. Movement: 2 to 4 frames in which the *outline* changes. Up by a pixel, wide when landing, tall when jumping.
7. A title of at least a third of the screen's width, in two shades with an outline, over something that belongs to the game.
8. Nothing important is smaller than 8x8, or in the outer 8 pixels.

Keep names, sizes and order of frames of what is there already: the code counts on them. A picture that only fills its frame with one colour is a
placeholder, not a picture.
