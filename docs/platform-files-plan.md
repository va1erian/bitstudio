# Plan: files of their own for a machine

Status: phases 1 to 4 are done, and the optional phase 5 is not begun. The study below is from before; what
was built instead is said beside it. Phase 1, the files and the check of their interfaces, is
[in the language](language.md#files-for-a-machine), and so is `screen.draw_over` of phase 2.
Emberfall has its ring of sprites on the Mega Drive, which is phase 3, and elsewhere
[a spotlight](language.md#a-light-in-the-dark), which is phase 4.

## In short

- A source can have a **stand-in for a machine**: `veil.snes.rv` takes the place of
  `veil.rv` on a Super Nintendo. All other files stay as they are and call the same
  functions. There is no new syntax and no `#if`.
- What the rest of the game uses of such a file is its **interface**, and the compiler
  checks that every stand-in has it.
- Words that only some machines have, such as windows, are an error elsewhere. As all
  branches of an `if target.snes` are compiled, they can only be in a stand-in, or in a
  project for no other machine.
- **The PC has every such word**, so a file can be for a console and the PC:
  `veil.snes.pc.rv`. The author says which of the two looks better there.
- The first use is the dark of [Emberfall](../examples/emberfall): a light that moves by the
  pixel and not by the tile, on every machine, each in its own way.

## What it looks like

![A round light with a dithered edge on the Mega Drive, and with a half-dark ring on the Super Nintendo](images/platform_light.png)

*Left: a Mega Drive. Right: a Super Nintendo. The bright green tiles are `over()`. The white
bar stands for a text.*

Neither circle is on the grid of tiles. *Measured:* no pixel is lit outside of either, and
none is black inside. Of five sprites, those in the dark are hidden.

| | Emberfall before | Mega Drive | Super Nintendo |
|---|---|---|---|
| How | black and dithered tiles in `front` | black tiles far out, and a ring of sprites over everything | two windows, sent by HDMA |
| Moves by | 8 pixels, over 4 frames | a pixel | a pixel |
| Edge | dithered | dithered | half as bright, by colour math |
| Tiles | 249 | 112 for a ring of this size, and a black one | none |
| Sprites | none | 28 of 80; at most 6 and 192 pixels of 320 on a line (calculated) | none |
| Cells for a step of 8 pixels | 92 to 176 | the black ones, under the ring | none |
| Tops in the twilight | cannot be shown | shown | shown |

The tiles and cells of before are counted from `dusk.rv` as it was. The others are those of the
prototype, whose circle is about as large as the largest in Emberfall. What was built is
[below](#the-ring-of-the-mega-drive).

## The files

```text
src/dark.rv            when it is dark, and how far one sees: for all machines
src/veil.md.rv         draws it with sprites
src/veil.snes.pc.rv    with windows
```

The `veil.rv` of before, with tiles for every machine, is gone: no machine is left for it.

- The names of machines are those of `targets` in `rivet.toml`.
- A machine gets the file that names it, or else the one that names none. It is an error
  if there is neither, or if two files name the same machine. If all machines are named, there
  need be no other file.
- A stand-in has **the place of its file in the order** of the sources, as systems run in it.
- `main.rv` has no stand-ins: it is where a reader begins.
- Sound files can have them by the same rule. A picture needs none, as the source that
  names it has: only the Mega Drive's file mentions the ring, and only its ROM holds it.
- A file that no machine of the project gets is not read, such as `veil.rv` if all are named.
- `light.sness.rv` is an error, not a source of its own. This is the one change for
  existing projects, and only for those with such dots in names.

## The interface

Nothing declares it. It is what files outside of the group use: here six functions, and `VEIL`, a stage that those of dark areas name.

```text
// veil.md.rv, veil.snes.pc.rv
fn veil_opens(size: i16, x: i16, y: i16) // before an area is drawn: how wide the light is, and where
fn veil_follows(x: i16, y: i16)          // in each frame: the pixel in the area that it is at
fn veil_covers(x: i16, y: i16) -> bool   // draws this cell of `front`, or says that it does not
fn veil_fills(x: i16, y: i16, w: i16, h: i16) // draws cells that no light reaches
fn veil_makes_room(x: i16, y: i16, w: i16, h: i16) // before a window opens there
fn veil_closes(x: i16, y: i16, w: i16, h: i16) // takes a window away
```

Every file of a group must have these with the same parameters and result; constants,
types and components that are used outside count too, and a type must have the same
fields. What only the file itself uses is its own business: `veil.md.rv` can have a ring,
and `veil.rv` lists of tiles. Systems and `on` handlers need no counterpart, as nothing
calls them.

A mistake is reported in the stand-in, with the place that needs it:

```text
src/veil.md.rv:1:1: `veil_covers` is missing; src/world.rv:385 uses it
src/veil.md.rv:12:4: `veil_follows` is `fn(i16)` here, but `fn(i16, i16)` in src/veil.rv:30
```

Without this check a project would still not build, since `rivet check` compiles for each
machine. But it would complain about `world.rv`, which is right.

### What else was considered

| | Why not |
|---|---|
| `#if`, or more `if target.snes` | what this is to avoid. For a text or a number, `if target.snes` stays the best way |
| `interface veil { .. }` and `impl` | a new kind of declaration that says again what the functions say. It can be added if groups get large |
| Single functions replaced, by an attribute `@on(snes)` | each machine's state and systems differ as well, and nobody sees in one place what a machine does |
| Folders `src/snes/` | the two versions of one thing are far apart in lists of files |
| Only new library effects, such as `screen.light(..)`, each solved per machine in the prelude | the best for effects that many games want, and still possible. But the library cannot foresee them all, and a game knows what it can spare: sprites, tiles, a layer |

The last row is also where a good stand-in can go: if three games write the same veil, it
belongs in the prelude, whose parts could be chosen by the same rule.

## The words

Each is named for what it does, not for the chip, and costs nothing in programs that do not
use it, like lines and the letters' layer today. Names and shapes are a proposal.

| | Mega Drive | Super Nintendo | PC | Evidence |
|---|---|---|---|---|
| `screen.draw_over(IMAGE, frame, x, y, flip)`: a sprite in front of `over()` tiles | priority bit of the sprite | priority 3 of the sprite | yes | **done**, *seen in pixels* on all three, also over each edge and flipped |
| `screen.spotlight(LIGHT, x, y)`: all but a circle hidden, with a rim that is half as bright | no | windows: `$2123`-`$2131`, HDMA to `$2123`, `$2124` and `$2126`-`$2129` | yes | **done**, *the same pixels* on both |
| A third playfield that is mixed with `back`: fog, water, clouds, darker and brighter tiles | no | BG3 on the sub screen | yes | *seen in pixels*, for black and white tiles that do not move |
| Shadow and highlight | register 12 | no | yes | *seen in pixels* |

The first is one for all machines. The method of the ring is still for the Mega Drive only: a
Super Nintendo has sprites of 16x16, so it would need up to 112 of its 128.

What excludes what, which the compiler has to report:

- **The third playfield and letters of `[font] letters`** both want BG3. Emberfall has such
  letters, so its Super Nintendo version can have windows but not fog.
- **Shadow and `over()`**: a Mega Drive has one bit for both. A cell that is not in shadow
  is in front of ordinary sprites. So this is for games without tiles over sprites.
- **Windows** do not hide letters, which are in BG3, but do hide what is in `front`, such as
  the frame of a text window. So the light has to know of those: see [below](#text-windows-in-the-dark).

### What windows cost

HDMA channel 6 is free in every program: 0 is for uploads, 1 to 5 for lines and 7 for the
canvas. The spotlight has 6 for its spans and 7 for whether `front` is hidden on a line, so a program
with a canvas cannot have it. *Measured:* both take 6% of a frame, whether the light moves or not.

The list of spans is written again only when the light moves *on the screen*. Mostly the
camera goes along, and nothing is to be done. At the edge of an area it was estimated as 23% of a
frame. *Measured:* 32% for a circle with a radius of 72, 33% if the screen cuts it, and 54% with two
windows for texts. The estimate left out the lines above and below, and that a program puts this together.
A circle alone, 262 cycles a line, is 21%. In Emberfall no frame is late for it: walks of twelve
to sixteen cells at the edges of Hearthrow take as long as by day, and one of twelve in the tower at most a
frame more.

## The PC

It draws in software and so can have all four. It implements each word once, in
`rivet-pc/src/video.rs`, and does not imitate limits that a file for another machine
would not notice. Its picture is as wide as that of a Mega Drive, so positions in windows
are `i16`, and files use `screen.width`.

There is no automatic choice. "Better" is a matter of taste: here the windows are smoother
and the dither has more of an old machine. Without a file that names the PC, it gets the
one for all.

Tests in Rivet and the debugger run on the PC, and so see only its files. What a console's
stand-in does has to be tested with a ROM, as `crates/rivet-project/tests` does.

## What would change

| Where | Change |
|---|---|
| `rivet-project/src/versions.rs` | *done:* chooses the files; the only place that knows their names |
| `rivet-compiler/src/interface.rs` | *done:* compares the versions; for that, `unused.rs` also notes which file uses a name |
| `rivet-project/src/warnings.rs` | *done:* something is unused only if it is on every machine that has its file |
| `rivet-mir/src/hal.rs` | *done:* `Spans` and `Spotlight`, with `is_on` as for others |
| `completions.rs` | *done:* knows for each word the operation it needs, and so the machines |
| `rivet-pc`, `rivet-w65816` | *done:* the operations; `; if spans` in the runtime |
| `bitstudio` | *done:* checks a file for a machine that has it, and the others after that; the same name for a sound in all versions. go to definition looks in the file itself first. *Open:* elsewhere it finds one version and does not list all; "new file for a machine" |
| `docs/language.md`, `docs/keywords.md` | *done:* a section on such files, `draw_over` and the spotlight |

## Emberfall

The dark was not behind one door: five other files looked at `dark_here`, `dusk` or
`darkened`, and four more had it drawn again. Now `dark.rv` has *when* and *how far*, and the files
`veil` *how*. Other files still ask `dark_here` whether it is dark, but only those know of circles
and tiles.

A version can have pictures of its own: a stage can name [another stage](language.md#assets), so the
dark areas name `VEIL`, and each file says what that is.

### The ring of the Mega Drive

`veil.md.rv` draws a quarter of the ring four times, mirrored, and lets black tiles follow under it.

- **By the pixel, with the tops of things in the twilight.** *Measured* in walks through
  Hearthrow, the tower and the roads of the lantern, against the same walks by day: no pixel is lit
  beyond the ring, and none is black inside.
- **Sprites:** 16 for the two small rings and 28 for the large ones. As 28 pictures these took so
  much time that walks were half as long again. In bands of 64x32 they are 16 pictures, and
  frames are not late, but for one case below. All four sizes are streamed: they have room for 112 tiles in video memory, and
  72 more for the rows beside a floor with light.
- **The black tiles take a step in the four frames that the leader needs for a tile.** The step
  has to begin 2 pixels on: the ring does not know yet how far the camera goes in this frame.
- **Windows:** none of the ways below was needed. A window only opens while the leader stands, with
  the light where four tiles meet. There the circle of tiles looks the same but for the tops, so
  it takes the place of the ring until the talk is over. That takes about 3 frames when the first window
  opens, as the ring is already in the picture of the first, and 3 after the last.
- **A light of another size** also begins as the circle of tiles, and the ring lies over the same
  pattern in the next frame: one blank has no time for the pictures of another ring and all rows
  of tiles that change. A script asks for it, and the frame's system draws it, so that tiles and
  sprites change in the same picture.
- **Floors with light in the tower** end the ring by rows of tiles, two rows in one picture where it can be.
  Where the ring reaches such a floor, these are sent in the same blank as the steps of the
  party, and now and then that is too much: 4 frames of 3840 were late there.

### The spotlight of the Super Nintendo and the PC

`veil.snes.pc.rv` draws an area as by day, and says each frame where the light is.

- **Three regions from two windows.** Outside of the wide one, layers and sprites are hidden, so there is
  the black backdrop. The colour window is where only one of them is, and there all is halved. So tops in the
  rim are never brighter than the rest, and the second channel to `$2131` below was not needed.
- **Text windows:** on their lines `front` is not hidden, and the light ends where the window begins. If one is
  over the light, that is left on the side with more of it. The game clears the tops of things that would
  show in the dark on these lines, and draws them again after. Nothing is left half-dark beside a window.
- *Measured* on both machines, in the middle of Hearthrow, at three of its edges and beside floors with light: all of
  the circle is as by day, its rim half as bright, and the rest black. The message box with Yes and
  No, the windows of a shop and one over the light itself are as by day, and no picture while they come or go
  shows anything in the dark (`crates/rivet-project/tests/emberfall/spotlight.rs`).

### Text windows in the dark

This was the largest doubt, and it is settled for the message box and its Yes and No. Both
were opened in Hearthrow, in the dark, by the game's own code:

![The message box with Yes and No beside the light, on a Super Nintendo and a Mega Drive](images/platform_text.png)

*Left: the Super Nintendo with windows. Right: the Mega Drive with the ring of sprites.*

*Measured* against the dark of today: every pixel of the boxes is the same, but for one in
the shadow of the small box on the Super Nintendo.

| | Super Nintendo | Mega Drive |
|---|---|---|
| Message box, 32 tiles wide | as wide as the screen: on its lines both windows are open from edge to edge | a sprite at x 0 behind another hides all later ones on its lines; two such pairs for 64 lines, before the ring |
| Yes and No, 8 tiles beside the light | on its lines the outer window goes on to the edge of the screen, and the colour math leaves `front` out | pieces of the ring under it are left out, and strips of 8 lines fill what is above it |

So a window as wide as the screen is simple on both, and a narrow one is work. What to keep
in mind:

- The colour math needs a value for each line, too: a second HDMA channel to `$2131`. The
  test took 7, which is the canvas's. Without it, tops in the half-dark ring get bright on all
  lines while the small box is open.
- Between the light and the small box, a few pixels of ground are half-dark, not black.
- The mask on the Mega Drive also hides people beside the message box. There it is dark anyway.
- The spans were made for one place, with the light in the middle of the screen. At the
  edge of an area the light can be under the small box, or not in line with it. The
  ring then has to be cut by tiles of 8 pixels. Neither was tried, nor were the narrow
  windows at the top.
- If this is too much work, Yes and No could be in the message box.

### Open points

To be tried in this order, as each could end the plan for this game:

1. **The light at the edge of the screen** beside a narrow window, on a Super Nintendo. *Settled*, see
   [above](#the-spotlight-of-the-super-nintendo-and-the-pc).
2. **Sprites on a Mega Drive.** *Settled for the walks above*, with the people of Hearthrow. The ring has up
   to 192 pixels of a line's 320, so a crowd in one row can lose somebody.

## Phases

Each can be merged alone.

1. **Files and the check of interfaces**, with no new word. **Done.** *Done when* a project with
   stand-ins builds for three machines, each mistake above is reported at its place, and
   projects without them build to the ROMs of today.
2. **`draw_over`** on all machines, and the split of `dark.rv`. **Done.** *Done when* pictures of the dark
   are the same as before: 19 scenes, with walks through Hearthrow, the tower and the roads of the
   lantern, show the same pictures as the game before on all three machines. A
   console takes about 1% longer to draw all of the dark again.
3. **`veil.md.rv`.** **Done.** *Done when* no frame is late in the tower and on the lantern's way: ten cells
   there and back take the 80 frames of a walk by day, or 81 now and then where the ring reaches a floor
   with light. The walk through Hearthrow takes 436 frames, and 431 by day.
4. **Windows** on the Super Nintendo and the PC, and `veil.snes.pc.rv`. **Done.** *Done when* the
   cost above is measured, and pixels of both machines agree: see `tests/conformance/spotlight.rs`.
5. **Optional:** the third playfield with fog in a small demo; shadow and highlight.

**Not verified: real consoles.** All pictures are from the jgenesis cores.

## To be decided

1. File names, `veil.snes.pc.rv`, against folders. *Built as proposed: names.*
2. An interface that is found, against one that is written down. *Built as proposed: found.*
3. Whether the PC may choose by itself. *Proposed: no, a file names it.*
