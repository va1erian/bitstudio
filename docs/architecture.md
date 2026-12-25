# Architecture

BitStudio is a game language, **Rivet**, with compilers for three machines and
an IDE around them.

```text
 *.rv, *.snd ──▶ rivet-syntax ─▶ rivet-compiler ──▶ MIR ─┬▶ rivet-pc      bytecode + VM
 *.png, *.map ─▶ rivet-assets ──────┘ (prelude/)         ├▶ rivet-m68k    Mega Drive ROM
                                                         └▶ rivet-w65816  Super Nintendo ROM
 rivet-project   manifest and builds      rivet-machine   the `Machine` trait, headless and window hosts
 rivet-emu       ROMs as `Machine`s       rivet (CLI), rivet-player (exported PC games), bitstudio (IDE)
 rivet-screen    scaling and CRT shader   rivet-web (exported web pages)
```

| Crate | Role |
|---|---|
| `rivet-mir` | The typed IR, targets, native asset formats, the lifetimes of locals and the reference interpreter |
| `rivet-syntax` | Lexer, parser, syntax tree, diagnostics |
| `rivet-compiler` | Checks a program and lowers it to MIR; holds the prelude, written in Rivet |
| `rivet-assets` | PNG and map import; tiles, palettes and sprites in native formats |
| `rivet-fm` | The Mega Drive's FM chip in software, for the machines without one |
| `rivet-pc` | Bytecode compiler, VM, software picture and sound |
| `rivet-m68k` | 68000 assembler, code generator and Mega Drive runtime |
| `rivet-w65816` | 65816 and SPC700 assemblers, code generator and Super Nintendo runtime |
| `rivet-machine` | The `Machine` trait; scripted headless runs; a desktop window with sound |
| `rivet-emu` | Mega Drive and Super Nintendo `Machine`s on the jgenesis cores |
| `rivet-project` | `rivet.toml`, templates, and `build(project, target)` |
| `rivet-cli`, `rivet-player` | The `rivet` command; the program an exported PC game is attached to |
| `rivet-screen` | Where the picture goes in a window, and the shader that draws it there |
| `rivet-web` | The PC machine as WebAssembly, and the page around it that a web game is attached to |
| `bitstudio` | The IDE: projects, code editor, checks and builds on threads, the game view |
| `bitstudio-editors` | The IDE's asset editors: pictures (`xui-paint` bound to a PNG file) and tile maps |
| `bitstudio-sound` | The IDE's songs and effects: reading them, their piano roll, hearing them on every machine |
| `xui-paint` | The picture editor itself: layers, selections, paint tools, undo |

## Principles

- **The front end does the thinking.** Entities, queries, events, playfields and
  music are lowered to scalars, arrays and loops. A backend sees about ten
  statement kinds, ten expression kinds and some twenty hardware operations.
- **The library is written in Rivet.** Text, the sound sequencer, random numbers
  and entity drawing are in `prelude/*.rv` (its instruments in `instruments.snd`) and compiled like any program, so they
  behave the same everywhere. Assembly is only for what touches hardware. A
  prelude function that is just one hardware operation costs no call. The one
  exception is the sequencer on the Super Nintendo: its sound processor has one of
  its own, and a test compares them.
- **Data that an editor draws is not code.** `sound`, `music` and `instrument`
  declarations are a small language of their own, in `.snd` files, with a parser
  of their own (`rivet_syntax::parse_sounds`). The name of a source says which
  reads it. The compiler keeps one tree of each kind for every source
  (`rivet-compiler/src/trees.rs`), so a position names its file the same way in
  both, and the two kinds share one namespace.
- **No recursion, no heap.** Every variable has a fixed address. That is what
  makes the 65816 pleasant to compile for.
- **`rivet_mir::interp` defines the arithmetic.** Backends test against it.

## Showing a game

`crates/rivet-screen/src/screen.wgsl` draws the picture, plain or like an old
television, enlarged by a whole factor or as far as the window allows. There is one
shader: the window of `rivet-machine` runs it with `wgpu`, and the build script
of `rivet-web` translates it to GLSL for WebGL 2.

An exported game is one file. For the PC, that is `rivet-player` with the `.rvx`
bytecode behind it. For the web, it is `rivet-player.html`, a page with the
WebAssembly program inside, with the bytecode in a `<script>`. The page's
scripts own time, screen, speakers and keys; `rivet_web::Player` is the game.

`tools/build_site.py` makes the demo site, which `.github/workflows/pages.yml`
deploys to GitHub Pages whenever `main` changes.
`tools/test_site.py` plays its pages in a headless browser.

## MIR rules

`crates/rivet-mir/src/program.rs` documents every node. In addition:

- Expressions are pure: calls and hardware operations are statements.
- The call graph has no cycles. `entry` takes nothing and never returns.
- `at_blank`, on a Mega Drive only, is called at vertical blanks, in the middle of
  whatever the program does. The backend gives its functions variables that no other
  function shares; for what both use, the library has a flag, `__sound_busy`.
- Comparison and logic results are `U8` 0 or 1; every `U8` used as a condition
  is 0 or 1 too.
- Array indices are `U16` and in range. The PC target reports a violation with
  its source line; consoles do not check.
- Variable shift counts are below the operand's width.

## The HAL

The operations of `HalOp`, and the state a runtime keeps for them.

**Frame.** The program calls `EndFrame` once per frame. The runtime then
1. hides the sprites the frame did not use, and on the Mega Drive lists the colour
   changes if lines have new colours,
2. waits for the start of vertical blank. If it already missed one, it waits for
   the next, never writing video memory during display,
3. uploads sprites, tiles with new letters, changed playfield rows, scroll,
   new values of lines, palette and brightness; on the
   Mega Drive the colours wait until the beam has left the border, where each would
   show as a dot,
4. reads the pads, empties the sprite list, and
5. returns how many vertical blanks passed since the previous `EndFrame`.

Game code never touches video memory: every operation only changes a copy in
work RAM.

**Playfields.** Two layers of 64x32 cells of 8x8 pixels; `front` covers `back`.
Both start filled with cell 0 (blank). `SetCell` writes the shadow map and marks
the row changed. `EndFrame` uploads changed rows with DMA, front layer first, as
many per blank as fit (at least 16 rows in total, or 15 when colours change too, and
fewer when letters go up in the same blank); the others wait for the next
frame, which takes up where this one stopped, so that no row waits for ever. `Scroll` is wrapping, in pixels, and gives the map pixel at the screen's
top-left corner: a larger x moves the picture left.

**Letters.** Text of `front.write` is drawn into playfield tiles set aside by
`letters` under `[font]` in `rivet.toml`. The prelude decides which tile a cell gets; `DrawLetter` only copies a
letter's picture into a copy of that tile in work RAM, moved by up to 7 pixels. What
hangs below the line of a letter is a picture of its own, numbered on from the 96
letters, and the prelude draws it into the cell below.
`EndFrame` sends the tiles drawn into as one run, at most 96 per blank, before the
rows, so that no cell shows a tile that is not there yet. While tiles remain the
rows wait too, but never more than two blanks in a row. `Lettering` holds the
pictures; it is empty in a program without such letters, which then has no copy of
any tiles in RAM either. Without stages, these tiles follow those of the sheets.
With stages they are the last ones a cell can show, and the sheets of a stage may
take the first of them: `Packed::letters_taken` tells the prelude how many.

**Canvas.** A bitmap in work RAM, stored as the tiles that will show it.
`CanvasEdge` gives a side of a shape: going down it is the right one, going up the
left one, and for each row it notes where the side is at the middle of that row.
`FillCanvas` colours each row from its left side up to before its right one, and
forgets both; a row whose sides are the wrong way round stays as it is. `FlipCanvas`
does the same but exchanges bits of each pixel's ink, which is how two inks change
places. A Super Nintendo works on two bits of the ink at a time, and leaves out those
that are clear on the whole canvas and in the ink. Clipping at
the top and bottom, shapes, the camera and perspective are the prelude's business
(`canvas.rv`), with sides exact to the pixel, so all machines draw the same.
`ShowCanvas` starts sending it. Two sets of tiles take turns: `EndFrame` sends up to
160 tiles per blank on Mega Drive and 112 on Super Nintendo to the set that is not
on the screen, before the rows, and none in a blank that sends letters (or, on the
Mega Drive, colours). After the last one it puts the set in the cells of the
playfield; from then on `CanvasLeft` is 0, and the next `EndFrame` shows it. In a
frame that is late the vertical interrupt goes on sending, so a program that draws
for several frames does not hold up the picture before. It may do so only after
`EndFrame` and before anything that holds up interrupts for longer than a blank, on
the Super Nintendo through DMA channel 7, as the program may be using channel 0.

**Priority**, top to bottom: cells with the over-sprites bit (front, then back),
sprites, front cells, back cells, backdrop.

**Sprites.** `Sprite` appends the pieces of a frame to the sprite list, skipping
pieces wholly off screen, and ignores pieces beyond the hardware's limit (80 on
Mega Drive and PC, 128 on Super Nintendo). Earlier sprites cover later ones.
With a flip flag, both the piece offsets (`dx' = width - dx - 8*w`) and the
pieces themselves are mirrored.

**Colour.** 64 entries, four palettes of 16. On Super Nintendo they are loaded
as both background palettes 0-3 and sprite palettes 0-3; `SetColor` writes both.
`Fade` scales brightness in 16 steps: the brightness register on Super Nintendo,
a scaled palette upload elsewhere.

**Lines.** `Lines` gives lines of the picture values of their own, copied from
`Assets::lines` and raised by a number: the colour of the backdrop, or the x of
a layer's scroll. A frame that writes to one of these three channels writes all
224 lines of it, and later writes cover earlier ones; the PC reports a line left
out. `EndFrame` presents them. They stay until written again, and from the first
time on entry 0 of the palette, or the x of `Scroll`, no longer shows. `Fade`
applies. A program uses lines exactly when `Assets::lines` is not empty, and
others pay for none of this in ROM, RAM or time. The pool begins with 224 zeros:
raised by a number they fill lines with it, which the consoles do faster.

- **Super Nintendo:** HDMA channels 1 to 4 send the values from bank `$7F`, two
  tables for each kind, of which one is shown. Channel 0 stays with the uploads,
  which write `$420B` and `$420C` together and so must keep the others on.
- **Mega Drive:** the scroll is the VDP's table with an entry for each line. The
  colours are sent by the horizontal interrupt, from a list of the *changes*; each
  costs 208 cycles, and lines without a change nothing. The interrupt is off while
  `EndFrame` uploads. A division cannot be interrupted, so it may delay a colour
  into the picture's left edge.

`runtime/lines.s` of each backend has the details, and
[the plan](raster-effects-plan.md) the reasons and the costs.

**Stages.** `Stage` replaces the palettes and the tiles with those of another
`Stage` of `Assets`. It is the one operation that writes video memory at once: it
turns the display off, copies, drops letters that were still to be sent, and leaves
both playfields as they are.
`rivet-assets` plans the stages together, so that a sheet has the same tile
numbers and the same palette in all stages that hold it: a cell and a sprite
frame never depend on the stage. Lines keep their values. While a stage loads, the
interrupt and the HDMA that send them are off, as they would cut an upload in two.

**Pads.** Bits as documented on `HalOp::Pad`. A, B, C and Start are Mega Drive
buttons of the same name; on Super Nintendo A is B, B is A, C is Y, and X
doubles as C. Two players.

**Voices.** Six voices play the `instruments` of `Assets`, voices of the Mega Drive's
FM chip as described in `crates/rivet-mir/src/instruments.rs`.
Only those that the program's notes use are there, in the order of their
numbers. The first `Voice` with a volume strikes a note, later ones change its
pitch and volume, and volume 0 lets it go. How the sound develops in between is
up to the instrument and costs the program nothing; songs, effects, decay, slide
and vibrato are the prelude's business, which calls `Voice` only when something
changes. Pitch is a MIDI note number times 16. The volume scale is about 2 dB
per step. For noise the pitch selects a brightness.

- Mega Drive: a voice is an FM channel; noise is the PSG's, clocked by its third
  tone, which is silent itself.
- PC: `rivet-fm` computes the same chip in software. `rivet-m68k/tests/voices.rs`
  compares it with the emulated one, algorithm by algorithm.
- Super Nintendo: no `Voice`, but the scores below. Its instruments are recordings of
  `rivet-fm`, made by `rivet-w65816/src/samples` when the program is built. An
  instrument has one for each two octaves in which its notes are struck, which
  `Assets::ranges` tells. A recording is the beginning of the note and a part that
  repeats, without the note's loudness; the sound processor's envelope that comes
  nearest puts that back. All have the same length, the longest of seven at which they
  fit into the 64 KiB of the sound processor beside the songs.

**Scores.** On the Super Nintendo (`Target::plays_scores`) the program does not play
its notes. `Assets::score` holds all sounds and songs, `Effect` and `Song` say which to
play, and that is all the program does. The console sends them to the sound processor
when it starts, with a driver: `runtime/driver.s` and `voice.s`. The driver steps
through the tracks by a timer of its own, 60.11 times a second, fades, slides and
swings notes, chooses the voice of an effect, and writes the DSP. So music keeps its
tempo however long a frame takes. A command is four bytes in the ports, one of them a
count that the driver echoes; the console waits only if the driver has not yet taken
the command before. `spc/tests.rs` runs the driver on an emulated sound processor and
compares all voices after every tick with what `prelude/sound.rv` plays.

**Music in late frames.** The Mega Drive's 68000 plays the notes itself, with the
library's sequencer. Its Z80 stays off: it has 8 KiB (jgenesis
`genesis-components/src/memory.rs`), and the songs of a program can take more. The
sequencer is `Program::at_blank`. In a frame that is late the vertical interrupt calls
it, after it has sent a part of the canvas; else `EndFrame` does after its uploads, for
which every line of the blank counts. It is told how many blanks there were, so one
that comes while the program begins a sound is made up for at the next.
`rivet-m68k/tests/interrupt.rs` interrupts a program after every instruction.

## Memory maps

Mega Drive: 68000 RAM `$FF0000`: the two shadow maps, the tiles letters are
drawn into, the canvas, the values of lines (3.1 KiB, if used), then arrays that do not fit higher; from `$FF8000` (reached by 16-bit addresses) the runtime's
variables, scalar globals, function frames and other arrays; the stack is the
top 1 KiB. VRAM: tiles from `$0000`, plane A (front) `$C000`, sprite table `$D800`,
horizontal scroll `$DC00` (to `$DF80` with lines), plane B (back) `$E000`. H40, 64x32 cells.

Super Nintendo: HiROM + FastROM. Bank `$7E`: page 0 for hot locals and
temporaries, stack below `$2000`, then globals and shadow maps. Bank `$7F`: the
tiles letters are drawn into, the canvas, the values of lines (2.6 KiB, if used), then work arrays that do not fit in `$7E`. VRAM words: background tiles `$0000`, front (BG1) map
`$4000`, back (BG2) map `$4800`, sprite tiles `$6000`. Mode 1, BG3 off.

## Hosts

`rivet_machine::Machine` is one step-by-step machine: pads in, a picture and
sound out. The PC virtual machine and both emulated consoles implement it, so
headless tests, the desktop window and the IDE's game view treat them alike.

## Debugging

Only programs for the PC are debugged. A debug build is a build of its own, so what
is run or exported otherwise is the same with and without a debugger.

- **The compiler** (`rivet_compiler::compile_debug`) makes a `rivet_mir::debug::DebugInfo`
  beside the program: names, types and scopes of variables, components, systems. The
  program behaves the same, but has a mark for each statement and a place of its own
  for each variable. Functions of the library are not in the table, which is why the
  debugger passes over them.
- **The machine** (`rivet_pc::debug`) runs the same bytecode as `rivet_pc::PcMachine`.
  The VM is generic over a `Probe` that is asked before every instruction; the one of a
  plain run does nothing and compiles away. A `Debugger` stops only before a statement,
  never inside one, and what it says of the program is copied out for another thread.
- **The game thread** (`bitstudio`, `game/runner.rs`) has one loop for both: a plain and
  a debugged game are two `Engine`s in it. A command to a debugged game interrupts a
  frame that runs long.

## The IDE

`bitstudio` is one xui app: `ui::Studio` holds the widgets and takes every
`Msg`. What can take long runs elsewhere and answers with a message:

- **Checks and builds** (`jobs`) run on worker threads. A check covers the text
  in the editors, saved or not, and one that is out of date is dropped.
- **Sizes** (`jobs::measure`) are found by building the game for both consoles,
  on a thread of their own after each check without problems, as that takes many
  times as long as the check. A backend fills in a `rivet_mir::footprint` while
  it places things, so nothing is estimated twice.
- **The game** (`game`) is a thread stepping a `Machine`. It shares the newest
  picture, the log and the pads with the window; nothing queues up, so a slow
  window skips pictures and never slows the game.
- **The debugger** (`ui/debugger`) is the window's side of a PC game run under
  `rivet_pc::debug`: a build on a worker thread, then the game thread with a
  debugger in it. Commands go through `Studio::debug_send`; the game signals that
  a `Snapshot` waits, and the window takes the newest (`game/debug.rs` has both
  types). What the panel says is built from a snapshot in `model/debugger`, and a
  widget is only touched when that changed.
- **Pictures** open in tabs. The picture editor is a whole xui app of its own,
  run inside the tab with `Ui::embed`. A widget cannot change windows, so moving
  a picture to a window and back closes the editor in one place and builds it in
  the other: a `Picture` carries the file and the session (the layers, the undo
  history, the palette, the view) across, and nothing has to be saved for it.
- **Maps**, and pictures moved out of their tab, have windows of their own
  behind the `AssetEditors` trait. A saved file is read again by the check and
  by open maps.

- **Songs and effects** (`bitstudio-sound`) are a second face of a `.snd` tab,
  over the same document. A check also reads a `Book`: every `sound` and `music`
  with its numbers, which `rivet_compiler::sounds` works out even if other code
  has mistakes. To play one, the `Book` writes a sound file with the project's
  instruments and that piece alone, and the code that plays it, and the `Preview`
  thread builds that program for all
  three machines. Each program turns the backdrop green when it listens; then
  Start is pressed on all of them in the same frame, and they run in step.
  Choosing a machine only chooses whose samples reach the speakers.
  An edit names what it changes, and becomes one `Splice` of the text: the
  smallest range that differs, so comments and layout stay and it is one step to
  undo. While something is dragged, a `Book` of the text as it would be is
  played, and the document is written on release. A new name is written to every
  file that uses the old one, if the program compiled with it equals the one
  before.
- **Panels:** the explorer and the game are panels of xui's `DockArea`, around
  the editors. Where the user puts them is in the settings (`model::panels`).
  Problems and console are not: the bottom of a `DockArea` spans the window, and
  they belong to the editors.
- **The guide** is a tab with a `MarkdownView`. Its pages are `docs/guide`,
  `docs/cookbook`, `docs/language.md` and `docs/keywords.md`, built into the program and listed in
  `model/guide.rs`; links to other files of the repository open in a browser.
  It can also have a window, which is an app of its own: `ui::guide::Reader` is the
  same in both, and the `Place` they share keeps the page and how far it was read.
  `crates/rivet-project/tests/guide.rs` compiles all code marked `rust` (and sound
  files marked `snd`) in the first
  two and the last, a page being one program, and plays the recipes. Code that is not a whole
  program is marked `text`.

- **Go to definition** (`model::symbols`) reads the sources again when it is
  asked, so it knows what was just typed. It looks at the words around the caret
  to tell a field from a name, and at the syntax tree for local names. The parts
  of the prelude are opened from the compiler (`PRELUDE_PARTS`), under names that
  begin with `//prelude/`.

On Windows the window is drawn by `xui-d2d`, with Direct2D: xui's software
renderer, used elsewhere and for headless pictures, cannot enlarge a game to a
maximized 4K window 60 times a second.

`model` has no widgets and is tested alone; `tests/ui` drives the whole window
without opening one, and writes pictures of it to `target/snapshots`.
