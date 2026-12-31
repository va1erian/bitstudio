# Architecture

BitStudio is a game language, **Rivet**, with compilers for five machines and
an IDE around them.

```text
 *.rv, *.snd ──▶ rivet-syntax ─▶ rivet-compiler ──▶ MIR ─┬▶ rivet-pc      bytecode + VM
 *.png, *.map ─▶ rivet-assets ──────┘ (prelude/)         ├▶ rivet-m68k    Mega Drive ROM
                                                         ├▶ rivet-w65816  Super Nintendo ROM
                                                         ├▶ rivet-ps1     PlayStation program
                                                         └▶ rivet-n64     Nintendo 64 ROM
 rivet-project   manifest and builds      rivet-machine   the `Machine` trait, headless and window hosts
 rivet-emu       ROMs as `Machine`s       rivet (CLI), rivet-player (exported PC games), bitstudio (IDE)
 rivet-screen    scaling and CRT shader   rivet-web (exported web pages)
 rivet-files     safe saving, for whatever writes a person's files
 bitstudio-web   the IDE as a web page
```

| Crate | Role |
|---|---|
| `rivet-files` | The file system, which in a web page is a tree in memory; saving a file whole or not at all: the one way sources, maps, pictures, the manifest, saved games and the IDE's settings are written |
| `rivet-mir` | The typed IR, targets, native asset formats and their packing, the lifetimes of locals and the reference interpreter |
| `rivet-syntax` | Lexer, parser, syntax tree, diagnostics |
| `rivet-compiler` | Checks a program and lowers it to MIR; holds the prelude, written in Rivet |
| `rivet-assets` | PNG and map import; tiles, palettes and sprites in native formats |
| `rivet-fm` | The Mega Drive's FM chip in software, for the machines without one |
| `rivet-sample` | SoundFonts and WAV files; recordings at another rate, with loops that fit a chip |
| `rivet-record` | Instruments as recordings for a chip that plays nothing else: which notes, at which rate, with which envelope |
| `rivet-pc` | Bytecode compiler, VM, software picture and sound |
| `rivet-m68k` | 68000 assembler, code generator and Mega Drive runtime |
| `rivet-w65816` | 65816 and SPC700 assemblers, code generator and Super Nintendo runtime |
| `rivet-mips` | MIPS assembler and code generator; knows no console |
| `rivet-ps1` | PlayStation runtime, textures and meshes in its formats, and the program file or the image of a disc |
| `rivet-n64` | Nintendo 64 runtime, the microcode and its assembler, textures and meshes in its formats, and the cartridge |
| `rivet-space` | Reads `.mesh`, OBJ and `.level` files, and makes of them and of boards what programs hold; the floors and walls of a level |
| `rivet-raster` | Turns, lights, sorts and draws faces as a PlayStation does, for the PC and the editors. Textures bend only in the editors |
| `rivet-machine` | The `Machine` trait; scripted headless runs, and recording scripts; a desktop window with sound |
| `rivet-emu` | Mega Drive and Super Nintendo `Machine`s on the jgenesis cores, a PlayStation on starpsx, a Nintendo 64 on RustyN64 |
| `rivet-project` | `rivet.toml`, templates, which versions of its sources a machine gets, and `build(project, target)` |
| `rivet-cli`, `rivet-player` | The `rivet` command; the program an exported PC game is attached to |
| `rivet-screen` | Where the picture goes in a window, and the shader that draws it there |
| `rivet-web` | The PC machine as WebAssembly, and the page around it that a web game is attached to |
| `bitstudio` | The IDE: projects, code editor, checks and builds on threads, the game view |
| `bitstudio-editors` | The IDE's asset editors: pictures (`xui-paint` bound to a PNG file), tile maps, meshes, levels in space, and the things in maps and levels; it shows figures while they move |
| `bitstudio-sound` | The IDE's songs and effects: reading them, their piano roll, hearing them on every machine; previewing WAV files |
| `bitstudio-page` | What the IDE needs of a web page: workers and their messages, turns, downloads, a canvas for the game |
| `bitstudio-web` | The IDE as WebAssembly, and the page around it: see [web-ide.md](web-ide.md) |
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
- **A short function costs a console nothing.** The compiler puts a function that is a single
  expression, of the prelude or of a game, in place of its calls (`inline.rs`), and a value that only
  the next statement reads into that statement (`forward.rs`). It does neither for a PC, which reports
  mistakes with their lines, nor for a debugger, which stops in every function.
- **Data that an editor draws is not code.** `sound`, `music` and `instrument`
  declarations are a small language of their own, in `.snd` files, with a parser
  of their own (`rivet_syntax::parse_sounds`). The name of a source says which
  reads it. The compiler keeps one tree of each kind for every source
  (`rivet-compiler/src/trees.rs`), so a position names its file the same way in
  both, and the two kinds share one namespace.
- **No recursion, no heap.** Every variable has a fixed address. That is what
  makes the 65816 pleasant to compile for.
- **`rivet_mir::interp` defines the arithmetic.** Backends test against it.

## Kinds of projects

A project is 2D or 3D (`rivet_mir::Kind`), and each `Target` belongs to one of them. The PC is two
targets, `Pc` and `Pc3d`, because their pictures and assets have nothing in common, though people
see and write "PC" for both. `kind.targets()` is what a project may be for, and
`Manifest::targets` what it is for; nothing goes through all targets there are.

- The prelude has two sets of parts, `rivet_compiler::prelude_parts(kind)`. Entities, pads, scripts
  and numbers are in both; the parts of 3D alone are in `prelude/space/`.
- `completions.rs` says of every built-in name which kind has it. So a word of the other kind is
  reported as that, and code completion does not offer it.
- An image for the PC says in its first four bytes which of the two machines it is for.
- `HalOp::is_on` says which hardware operations a target has. No backend is handed another.

**Meshes are drawn twice.** `HalOp::Transform`, `Lens` and `Light` set how the next `HalOp::Mesh` is
seen. On the PC, `rivet-raster` draws it; on the PlayStation, `rivet-ps1/runtime/mesh.s` turns its points and a
loop for each kind of face (`faces.rs`) puts the faces in a list, which the drawing chip reads while the game
works on the next one. Both compute with the same whole numbers, whose limits are in `rivet_mir::space`, and
`tests/conformance/meshes.rs` compares their pictures. Near faces with a texture are cut into pieces on both
(`near.rs` and `near.s`), so that it bends less. The Nintendo 64 goes [a way of its own](n64-hardware.md#how-it-draws),
with a depth for each pixel, and `conformance/nintendo.rs` looks whether its pictures are alike. What a mesh file may say is checked once, in
`rivet-space`, which also puts faces that are alike next to each other, since their order counts.

**Lamps are light for the next mesh.** `HalOp::Lamp` gives one to its corners, as the mesh sees it, and `HalOp::Glow` a second
light to all of it. The prelude decides who gets which (`prelude/space/lamps.rv`): the corners of what a level puts
are close together and stay where they are, and those of a figure are not worth the time. The numbers are in
`rivet-raster/src/lamp.rs` and `rivet-ps1/runtime/lamps.s`, and `tests/conformance/lamps.rs` compares them.

**A figure is a table of turns.** The compiler works out how each part of each pose is turned and where it is, with all
that it is on (`rivet-space/src/figure/posed.rs`, `rivet-compiler/src/figures.rs`). So the library only looks up which
pose it is, and multiplies two turns for each part (`prelude/space/figures.rv`). Machines know meshes and nothing of figures.
Each of the nine numbers of a turn has a table of its own, and each of the three of a place, so that the number of a turn is the
index in all of them ([why](rivet3d-plan.md#what-emberfall-undergrounds-asks-for)).

**What a picture lacks is told by the PC alone.** The prelude leaves out a fifth lamp and plays the first movement for one that a figure lacks, on every
machine. Only the PC has `HalOp::Lack`, with which the prelude says so (`__TELLS_LACKS`), so a console's program has none of it. The machine adds
whether the list of faces of a PlayStation has no room for all, though its own has four times as much, and hands `Lacks` on with each picture, up to the game view. Where the compiler knows both the figure and the movement, it warns
(`Names::check` in `rivet-compiler/src/figures.rs`).

**Smooth light is worked out for points.** A mesh has a normal for each point or none
(`rivet_mir::space::Mesh::normals`), and faces between points that have one have none themselves. A point that belongs to
a sharp edge is there more than once (`rivet-space/src/smooth.rs`). Both machines add that light to what lamps give a point.

**A size is hidden from the light.** A machine takes the way of light back into a mesh with the turn that it draws it with.
For a mesh of another size that would be too much light, so the prelude changes the way beforehand (`__take_size`).

**A struct is its fields.** Each field of a component, of a variable that is a struct and of an array of structs is a
global or an array of its own from the start, with those of a struct inside named by their way (`blocks.home.x`,
`rivet-compiler/src/structs.rs`). What is done with a whole struct is done with each of them (`lower/whole.rs`), so MIR and
the backends know no structs.

**Everything in space is a mesh.** A frame of a `texture` is one too, of a single face, that the prelude turns to the
camera (`__board`). A `vec` is three numbers from the moment it is lowered (`rivet-compiler/src/parts.rs`), so
backends know neither. The prelude also decides which meshes are out of the picture or behind the fog, and a machine
which faces are.

**What is flat lies on top.** `HalOp::Letter` and `Picture` go behind the nearest faces of the list, in their order. The PC keeps them
until the meshes are drawn (`rivet-pc/src/space.rs`).

**A stage in space is a list of meshes.** `Space::stages` has those that are not always there, and a texture is there if a mesh
that is there has it. The PC only looks the lists up. For the PlayStation, `rivet-ps1/src/stages.rs` puts the pictures and meshes of each on a disc,
as the console holds them and with their addresses, so that `runtime/cd.s` only copies: pictures to the drawing chip, and the rest to
one place in memory, which begins with the tables that say where each mesh and texture is. `disc.rs` and `sector.rs` write the image.
On the Nintendo 64 they lie in the cartridge, and `rivet-n64/runtime/stages.s` copies them.

**A level is tables and nothing else.** The compiler turns a `.level` into constant tables
(`rivet-compiler/src/levels.rs`): what stands where and how it is turned, the floors and walls that `rivet_space::Touch`
makes of the faces, and for each square of the ground the numbers of those one can touch from it. The prelude reads
them, in `prelude/space/levels.rv` and `touch.rv`, so no backend knows what a level is. A room is a level at a place, turned and
mirrored (`rooms.rv`): the tables stay as they are, and each question is taken into the room and its answer out again. A backend only
hears that a mesh is mirrored, as the corners of its faces then go the other way around. Things of maps and of levels
are read by the same code (`rivet-compiler/src/things/`) and made by the same part of the prelude, `things.rv`.

`crates/rivet-project/tests/conformance/space.rs` runs plain Rivet programs in 3D projects and compares what
they log with the interpreter. What the PlayStation backend knows about the console, and from
where, is in [ps1-hardware.md](ps1-hardware.md), and for the Nintendo 64 in [n64-hardware.md](n64-hardware.md): how its
microcode draws, what that costs, and what looks different.

## Tables for enums

`[i16; Foe]` with `[Slime: 13, _: 1]` exists in `rivet-compiler` only. A type knows its length
as a `Size` (`tables.rs`): a number, or an enum and how many names it has. That is what lets the
compiler refuse a table without a value for a name, and an index that is not a `Foe`.
`eval_table` puts the values in the order of the enum, and from there on it is an array like any
other: MIR has no trace of the names, so the backends know nothing of them and the program is
the same to the byte. A test compares the two (`tables_cost_what_arrays_do`).

`for foe in Foe`, `Foe.len()` and `Foe.at(n, other)` are lowered in `lower/names.rs`: to a loop
over numbers, a constant, and a comparison with the number of names. An index is never checked on a
console, so `at` is the only way from a number to a name, and has to be told what to give if there is none.

## Showing a game

`crates/rivet-screen/src/screen.wgsl` draws the picture, plain or like an old
television, enlarged by a whole factor or as far as the window allows. There is one
shader: the window of `rivet-machine` runs it with `wgpu`, and the build script
of `rivet-web` translates it to GLSL for WebGL 2.

An exported game is one file. For the PC, that is `rivet-player` with the `.rvx`
bytecode behind it. For the web, it is `rivet-player.html`, a page with the
WebAssembly program inside, with the bytecode in a `<script>`. The page's
scripts own time, screen, speakers and keys; `rivet_web::Player` is the game.

`tools/build_site.py` makes the site with the demo games and the
[IDE](web-ide.md), which `.github/workflows/pages.yml`
deploys to GitHub Pages whenever `main` changes.
`tools/test_site.py` plays its pages in a headless browser, and
`tools/test_studio.py` uses the IDE there.

`tools/blender/rivet_figure` is an add-on that writes figures from Blender.
`tools/blender_tests` tests it in Blender as a Python module, and what it writes in a game.

`studio` makes whole games with language models, and stands outside of all crates: it runs the
`rivet` program as a person would. Its [README](../studio/README.md) says how, and who decides what.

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
- `Fail` stops the program with a message. It is lowered for the PC only, for
  mistakes a console does not look for, such as `e[C]` of an entity without `C`.

## More than a table holds

A table of a program has at most 32 KiB, so that every machine can index it. In 3D projects, whose machines have 32-bit
addresses, it has 65,535 numbers instead, as many as a `u16` counts (`table_entries` in `program.rs`). What
outgrows one goes on in one of four ways:

| | How | Where |
|---|---|---|
| Places of blocks, blocks, cells of paintings | up to four tables each, cut anywhere; the prelude chooses by a chain of `if`, and is told how many there are | `spill.rs` |
| Texts | the first table by the byte, four more in steps of 4 bytes; no text is in two | `texts.rs` |
| Steps of sounds and songs | one table of bytes, beside the 16-bit numbers of the notes | `sound.rs` |
| Turns and places of figures | one table for each of their numbers, so that what is counted are turns and not numbers | `figures.rs` |

**Decided: they stay as they are**, and neither one kind of pool for all of them
nor code shared by `spill.rs` and `texts.rs` replaces them. They differ because the data
does. A pool of numbers can be cut anywhere, and its positions are plain numbers. A text
has to stay whole, and a `text` 16 bits, so its value says two things. Steps only had to
be smaller, and turns are all of one length. What the two files could share is little more than a list of tables. The
alternative, pools that are found through a table of pointers, would be new work for
every backend, and no program needs it: the largest one there is, Emberfall, fits.

This is to be looked at again when another table is too small, or when a pool needs more
than its numbers can count (65,536 places, cells of blocks or of paintings, 160 KiB of
texts, 32,767 steps, 65,535 turns or parts of poses). Then pools in the backends should replace them all.

`rivet-project/tests/together.rs` runs one program that is beyond a single table in all
of these, and beyond 32 stages, on every machine.

## The HAL

The operations of `HalOp`, and the state a runtime keeps for them.

**Frame.** The program calls `EndFrame` once per frame. The runtime then
1. hides the sprites the frame did not use, and on the Mega Drive lists the colour
   changes if lines have new colours,
2. waits for the start of vertical blank. If it already missed one, it waits for
   the next, never writing video memory during display,
3. uploads sprites, frames of streamed images, tiles with new letters, changed playfield rows, scroll,
   new values of lines, palette and brightness; on the
   Mega Drive the colours wait until the beam has left the border, where each would
   show as a dot,
4. reads the pads, empties the sprite list, and
5. returns how many vertical blanks passed since the previous `EndFrame`.

Game code never touches video memory: every operation only changes a copy in
work RAM.

**Playfields.** Two layers of 64x32 cells of 8x8 pixels; `front` covers `back`.
Both start filled with cell 0 (blank). `SetCell` writes the shadow map and, if the
cell changes, marks its row. `EndFrame` uploads marked rows with DMA, front layer first, as
many per blank as fit (at least 16 rows in total, or 15 when colours change too, and
fewer when letters, a canvas or, on the Super Nintendo, a list of changed cells go up in
the same blank); the others wait for the next
frame, which takes up where this one stopped, so that no row waits for ever. `Scroll` is wrapping, in pixels, and gives the map pixel at the screen's
top-left corner: a larger x moves the picture left.

On the Super Nintendo changed cells mark no row at first. They go into a list of up to
256 addresses and values, which one DMA sends before the rows
(`runtime/cells.s`), so a new column of both layers is there after one blank. If more
cells change in a frame, all their rows are marked instead. The list goes up whole or not at
all; in a program with letters or a canvas it is shorter, down to 64 cells, so that it
fits beside the most of these and leaves time for a row (`BLANK_BYTES` in
`canvas.rs`). While rows wait for letters, so does the list. When a
canvas takes its place in the cells, the list turns into marked rows, as it may hold older
values of the same cells.

**Lines of maps.** `MapLine` puts a row or a column of a map into the cells, and reads the
map by itself, from `Assets::maps`; the prelude cuts off what is outside, and does without
it on a PC. On the Super Nintendo a line to the right marks its row and lists no cells.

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
Neither is so on a PC, which has 256 more tiles for letters behind the 1024 of the pictures.

**The letters' layer.** A Super Nintendo shows letters in BG3, which programs know nothing
of (`runtime/layer.s`). Its tiles have two planes, so 256 of them and its map just fill the
8 KB that nothing else uses, and all 1024 tiles of the playfields are left to pictures. It
looks as if the letters were in the front playfield: they are always over sprites, and
BG3 can be over everything; it scrolls with that playfield, line by line too; and a cell
that gets a letter there becomes blank in the front playfield, as a letter goes when its
cell gets anything else. `GetCell` looks at both. So `SetCell` sorts them: a letter's
cell has palette 0, which no picture gets, and all others have 1 to 7. BG3 has the first colours
for itself: the backdrop, and copies of the three that
the font has, wherever they are. Its changed rows go up whole, in the order in which they
changed. Two kinds of program do without the layer, and have letters among
the tiles of the playfields: those whose font has more than three colours, and those
that write on `back` or could copy a letter to it, as such letters are below what is over sprites in `front`.
Tile 0 is blank there, so of 256 tiles for letters it has 255.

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

**Priority**, top to bottom: sprites of `SpriteOver`, cells with the over-sprites bit (front,
then back), sprites, front cells, back cells, backdrop. The letters' layer of a Super Nintendo
is over all of them.

**Sprites.** `Sprite` appends the pieces of a frame to the sprite list, skipping
pieces wholly off screen, and ignores pieces beyond the hardware's limit (80 on
Mega Drive and PC, 128 on Super Nintendo). Earlier sprites cover later ones,
whichever of `Sprite` and `SpriteOver` they come from: the hardware first finds the sprite that
a pixel shows, and then compares it with the cells. The PC does the same.
With a flip flag, both the piece offsets (`dx' = width - dx - 8*w`) and the
pieces themselves are mirrored.

An image in `Assets::streams` has *rooms* in video memory in place of its frames, as many as
its author says are on the screen at once. `Sprite` finds the room that holds the frame, or
gives it one: best one that this frame and the last did not draw from, else one that only
the last did. The frame waits in a queue, and `EndFrame` sends it from the ROM in the same
blank as the sprite list, so no picture has one without the other. What does not fit in
that blank beside letters and changed cells is sent in extra blanks *before* it, those for
rooms that are not on the screen first; the last picture stays meanwhile, and the frame is
late. A canvas takes what the frames leave. If that was less than 8 tiles, they leave it 32
of the next blank, and on the Mega Drive more time for rows if some were left behind. So
frames that fill every blank hold up neither for ever. Which rooms hold what outlasts a change of
stage for images that both stages have. The PC does the same with its own video memory, only
to report what the consoles could not show. `runtime/streams.s` of each backend has the
details; a program without such images has none of it.

- **Mega Drive:** a room is a run of tiles, and a frame one DMA. As a DMA cannot go over a
  multiple of 128 KiB, `streams.rs` puts the frames behind the rest of the ROM, with gaps
  there.
- **Super Nintendo:** a room is a rectangle of the sprite area, and each row of it a DMA.

**Colour.** Palettes of 16 entries, of which the first is transparent. `Target::cell_palettes`
and `Target::sprite_palettes` say which ones cells and sprites may name:

| | cells | sprites | colours of a stage |
|---|---|---|---|
| Mega Drive | 0 to 3 | the same | 64 |
| Super Nintendo, PC | 0 to 6 | 7 to 10 | 176 |

A Super Nintendo has 8 palettes for each. Of those for cells, the letters' layer has one, so palette
`n` is its background palette `n + 1`; that is so in programs without such letters too, or a font would
change what pictures fit. Of those for sprites, light and shadow reach only the last four
(`resolve_pixel_color` in `snes-core/src/ppu.rs`), so palettes 7 to 10 are sprite palettes 4 to 7. The PC
has as many, and shows the same pictures. `SetColor` counts through all entries.

`rivet-assets` packs both sorts by themselves where they do not share palettes. A project may give
these machines [pictures of their own](language.md#files-for-a-machine), with more colours; `rivet-project`
finds them, and the compiler asks `Files::read` for the common name only.

`Fade` scales brightness in 16 steps: the brightness register on Super Nintendo,
a scaled palette upload elsewhere. In 15 more it adds light: a fixed colour that the Super
Nintendo adds to everything but its sprite palettes 0-3, and the same palette upload elsewhere.

**Lines.** `Lines` gives lines of the picture values of their own, copied from
`Assets::lines` and raised by a number: the colour of the backdrop, or the x of
a layer's scroll. A frame that writes to one of these three channels writes all
224 lines of it, and later writes cover earlier ones; the PC reports a line left
out. `EndFrame` presents them. They stay until written again, and from the first
time on entry 0 of the palette, or the x of `Scroll`, no longer shows. `Fade`
applies. A program uses lines exactly when it has this operation and `Assets::lines` is not empty, and
others pay for none of this in ROM, RAM or time. The pool begins with 224 zeros:
raised by a number they fill lines with it, which the consoles do faster.
The prelude (`raster.rv`) keeps the bars and bands of the frame before and writes a channel only
when they, the gradient or the scroll have changed.

- **Super Nintendo:** HDMA channels 1 to 4, and 5 for the letters' layer, send the values from bank `$7F`, two
  tables for each kind, of which one is shown. Channel 0 stays with the uploads,
  which write `$420B` and `$420C` together and so must keep the others on.
- **Mega Drive:** the scroll is the VDP's table with an entry for each line. The
  colours are sent by the horizontal interrupt, from a list of the *changes*; each
  costs 208 cycles, and lines without a change nothing. The interrupt is off while
  `EndFrame` uploads. An instruction cannot be interrupted, and what ends more than 40
  cycles after the end of a line delays a colour into the picture's left edge. So
  `src/line_ends.rs` puts a wait before every division, which looks at the VDP's
  horizontal counter, and `EndFrame` saves its registers in pieces. A multiplication
  can still delay a colour by up to 18 pixels, and a `movem` of many registers, as in
  the routines for sprites and the canvas, by a few.

`runtime/lines.s` of each backend has the details, and
[the plan](raster-effects-plan.md) the reasons and the costs.

**Spotlight.** `Spans` gives lines their part of two windows, and `Spotlight` says whether these hold. Outside of
the first there is only the backdrop, and what is in the first and not in the second is half as
bright. On lines of window 2, which is the first with another rule, the front layer is seen everywhere.
A width for each line comes from `Assets::lines`, so circles are only looked up. As with
`Lines`, a frame writes all lines of a window or none. `Target::Pc` and `Target::Snes` have it.

- **Super Nintendo:** `runtime/spans.s`. HDMA channel 6 sends the edges of both windows, and 7 which layers
  the first one hides. The canvas also uses 7, so the compiler refuses a program with
  both. The rim is where the colour window is, the exclusive or of the two, and is halved with a fixed
  colour of black. While `Fade` adds light, which is that fixed colour, there is no rim.
- **PC:** `rivet-pc/src/video/spotlight.rs`, by the pixel.

**Stages.** `Stage` replaces the palettes and the tiles with those of another
`Stage` of `Assets`. It is the one operation that writes video memory at once: it
turns the display off, copies, drops letters that were still to be sent, and leaves
both playfields as they are.
`rivet-assets` plans the stages together, so that a sheet has the same tile
numbers and the same palette in all stages that hold it: a cell and a sprite
frame never depend on the stage. Lines keep their values. While a stage loads, the
interrupt and the HDMA that send them are off, as they would cut an upload in two.

**Pictures that fill the screen.** `screen.picture` loads a `Stage` that has a `Still`; they are numbered
after the stages of the program. `rivet-assets/src/still.rs` converts the file for each
machine, and the prelude knows which stage is there after it. While one is shown, `EndFrame` leaves out
sprites, scroll, colours and values for lines, and sends only rows of the front playfield
below the picture. When it ends, the maps and letters go up again from their copies in work RAM.

- **PC:** the pixels of the file, drawn by `rivet-pc/src/video/still.rs`.
- **Mega Drive** (`picture.s`): the picture is on the back plane, and in shadow where a cell has no
  priority. Sprites of 32x16 pixels in colours 14 and 15 of palette 3 lighten or darken single pixels, so
  each of the 58 other colours has up to three shades. There are at most 80 of them, 10 on a line. During a fade, sprites are
  hidden where the picture is nearer to the right one without them, and so are the shades near white.
- **Super Nintendo** (`picture.s`): the front layer is in mode 3 with 256 colours. Mode 7 has only 256 tiles, and a
  screen takes 896. HDMA channel 7 changes to mode 1 and the usual map for the rows of text.
- 256 colours need all palettes there are, so no part of the game can be over a picture.

With `pack_pictures`, `Assets.packed` is set and the consoles store the tiles of stages
packed (`rivet-mir/src/pack.rs` has the format). They are packed in pieces of at most 64
tiles, cut wherever a stage begins or ends to load, so that stages still share what they
have in common. `unpack.s` of either runtime unpacks a piece into work RAM, from where it
goes to video memory like any other tiles. Frames that are sent while a game runs are not
packed: the blank has no time for it. The PC takes no notice.

**Pads.** Bits as documented on `HalOp::Pad`. A, B, C and Start are Mega Drive
buttons of the same name; on Super Nintendo A is B, B is A, C is Y, and X
doubles as C. Two players. The consoles look at the pads once a frame or more and
keep what went down until a turn takes it, so that no press is lost in a turn of many
frames: the Mega Drive at the end of `EndFrame`, and before its blank too in a turn that a
blank has passed in, and in the
vertical interrupt while a turn goes on; the Super Nintendo reads what its automatic
reading took. That is done only three lines into the blank, so while a turn goes on, the
vertical interrupt asks for another one at line 229 rather than wait.
In 3D projects `Stick` is where a stick is, as raw as the machine has it. What counts as rest, how the way from
there to its end is shared out, and which directions it holds is the prelude's business (`pads.rv`, `space/stick.rv`),
so that it is the same everywhere. Hosts put both into one `Pad`.

**Saved bytes.** `ReadSave` and `WriteSave` reach 8 KiB (`SAVE_BYTES`) that outlast the
program, one byte at a time; positions wrap. Slots, copies, versions and checksums are
the prelude's business (`save.rv`). A program uses them exactly when it has one of the
two operations (`Program::saves`), and others have no routines, no save memory and
no word of it in their header.

- **Mega Drive:** the odd bytes of `$200001`-`$203FFF`, announced at `$1B0`. A ROM above
  2 MiB would have to switch them in through `$A130F1`; the build refuses it instead.
- **Super Nintendo:** `$30:6000`-`$30:7FFF`, with the header's `$FFD6` = 2 (ROM, RAM and
  battery) and `$FFD8` = 3 (8 KiB).
- **PlayStation:** a file on the memory card (`runtime/card.s`, and `card.rs` for its name, title
  and icon). Both operations work on a copy in memory, whose sectors are read when they are first
  needed. A third one, `Card`, looks which card is there, and writes what has changed. Only the
  PlayStation has it (`Target::saves_on_card`), and only the prelude knows when to call it. The copies
  of the slots have whole sectors (`Kind::save_copy`), so that a sector that is cut off is never one
  of the good copy. For a new file the entry in the directory is written last.
- **Nintendo 64:** 32 KiB of memory with a battery, announced in the header (`runtime/saves.s`).

**Voices.** Six voices, or sixteen in a 3D project, play the `instruments` of `Assets`, voices of the Mega Drive's
FM chip as described in `crates/rivet-mir/src/instruments.rs`.
Only those that the program's notes use are there, in the order of their
numbers. The first `Voice` with a volume strikes a note, later ones change its
pitch and volume, and volume 0 lets it go. How the sound develops in between is
up to the instrument and costs the program nothing; songs, effects, decay, slide
and vibrato are the prelude's business, which calls `Voice` only when something
changes. Pitch is a MIDI note number times 16. The volume scale is about 2 dB
per step. For noise the pitch selects a brightness. In a 3D project `Sides` says how loud a
voice is on the left and on the right, up to 256.

- Mega Drive: a voice is an FM channel; noise is the PSG's, clocked by its third
  tone, which is silent itself.
- PC: `rivet-fm` computes the same chip in software. `rivet-m68k/tests/voices.rs`
  compares it with the emulated one, algorithm by algorithm.
- Super Nintendo: no `Voice`, but the scores below. Its instruments are recordings of
  `rivet-fm`, made by `rivet-record` when the program is built. An
  instrument has one for each two octaves in which its notes are struck, which
  `Assets::ranges` tells. A recording is the beginning of the note and a part that
  repeats, without the note's loudness; the sound processor's envelope that comes
  nearest puts that back. All have the same length and rate, the best of ten steps (`LENGTHS`) at which
  they fit into the 64 KiB of the sound processor beside the songs. It is chosen by
  counting, before anything is recorded, and the footprint's `remarks` say which it is.
- PlayStation: recordings of the same kind, in the format of its chip (`rivet-ps1/src/sound`),
  and noise is one of them. They come with the program and are sent to the chip before
  anything else: until then they lie where the program's variables are afterwards
  (`Section::Start` of `rivet-mips`), so that they only make the file longer. `runtime/sound.s`
  answers `Voice` from tables of what each recording is good for.
- Nintendo 64: recordings as they are, which the processor mixes (`rivet-n64/runtime/sound.s`), as no chip does.

**Samples.** A `Timbre::Sample` is a recording as its WAV file has it. Every backend
converts it with `rivet-sample`: `heard_rate` chooses a rate from the notes it is struck
at, and `fit` resamples it so that a loop has whole blocks. `rivet sample` makes the WAV
files; the compiler knows nothing of SoundFonts.

- PC: `rivet-pc/src/audio/recorded.rs` interpolates between the samples.
- Super Nintendo: they are BRR blocks beside the recordings of the FM instruments, and
  share their room.
- Mega Drive: only the Z80 is regular enough to feed the DAC, so in a program with samples
  it runs `runtime/z80*.s`, and all writes to the YM2612 go through a queue that it
  empties. Its slots all take 336 cycles, which `src/samples/asm.rs` counts while it
  assembles them. It keeps a ring of samples ahead, and in a blank lives on that, as a DMA
  would stop it if it read the ROM. The 68000 holds its bus only for a few writes: each
  hold makes the sample a little late. The samples go behind
  everything else in the ROM (`src/samples/data.rs`). Programs without samples have none
  of this. `src/samples/tests` runs the driver on an emulated Z80.

  It plays two samples: one at any pitch, and a drum (`Sample::is_drum`), which is stored
  at the rate of the DAC and so needs no fractions. The ring is filled in blocks of 16.
  The drum goes in first, in four slots that also switch to its bank and back (`z80_drum.s`);
  then the other sample is added to it, two bytes a slot (`z80_ring.s`). Without a drum
  the second does all alone, as if there were none. Sums are clipped, not halved, so neither
  gets quieter when the other begins. A picture has some 151 slots outside of the blank on
  NTSC; 178 samples take 89 of them for one sample, and about 135 for both.
  The queue of the YM2612 gets the rest and the blank: some 80 writes a picture, or 35 while
  a drum sounds.
  Samples end with a page of 256 bytes, so that the end is only looked for after a carry.

**Scores.** On the Super Nintendo (`Target::plays_scores`) the program does not play
its notes. `Assets::score` holds all sounds and songs, `Effect` and `Song` say which to
play, and that is all the program does. The console sends them to the sound processor
when it starts, with a driver: `runtime/driver.s` and `voice.s`. The driver steps
through the tracks by a timer of its own, 60.11 times a second, fades, slides and
swings notes, chooses the voice of an effect, turns the voices down as the console says, and writes the DSP. Of the steps in
which nothing new happens, holds and the rests behind a rest, its copy of a track has
only the number: one byte for up to 16, which no note has (`spc/score.rs`). So music keeps its
tempo however long a frame takes. A command is four bytes in the ports, one of them a
count that the driver echoes; the console waits only if the driver has not yet taken
the command before. `spc/tests.rs` runs the driver on an emulated sound processor and
compares all voices after every tick with what `prelude/sound.rv` plays. A step is a
byte, and so are up to 11 rests or 12 holds that follow each other (`spc/score.rs`):
that takes a third off the songs of Emberfall, and leaves room for better recordings.

**Priorities and volumes.** `play` picks a voice by what each holds: nothing, or an effect
of a `priority`, which the table of notes keeps above the instrument of its track (in the
driver's copy above the volume). `set_music_volume` and `set_effect_volume` reach
`hal::voice` as the steps quieter in the upper half of its volume byte, so that a note
made silent is still held, and reach the sound processor as `Volume`. A Mega Drive takes
silence as the level 127 on FM, the attenuation 15 on the PSG and page 0 of a sample's
volumes; a recording that is struck silent does not take the Z80's sample or drum
(`runtime/sample.s`).

**Music in late frames.** The Mega Drive's 68000 plays the notes itself, with the
library's sequencer. Its Z80 does not: it has 8 KiB (jgenesis
`genesis-components/src/memory.rs`), and the songs of a program can take more. The
sequencer is `Program::at_blank`. In a frame that is late the vertical interrupt calls
it, after it has sent a part of the canvas; else `EndFrame` does after its uploads, for
which every line of the blank counts. It is told how many blanks there were, so one
that comes while the program begins a sound is made up for at the next.
`rivet-m68k/tests/interrupt.rs` interrupts a program after every instruction.
The PlayStation does the same at every blank (`runtime/blank.s`), late or not.

**Sounds in space.** `space/sounds.rv` keeps the place of each effect, or whom it follows,
and works out its `Sides` from where the camera is, once a frame. The layers of a song are in
the table of notes where an effect has its priority, and are turned down as the music is.

## Memory maps

Mega Drive: 68000 RAM `$FF0000`: the two shadow maps, the tiles letters are
drawn into, the canvas, the values of lines (3.1 KiB, if used), a piece of packed tiles (2 KiB, if used), what is known of rooms for sprite frames (16 bytes each), then arrays that do not fit higher; from `$FF8000` (reached by 16-bit addresses) the runtime's
variables, scalar globals, function frames and other arrays; the stack is the
top 1 KiB. VRAM: tiles from `$0000`, plane A (front) `$C000`, sprite table `$D800`,
horizontal scroll `$DC00` (to `$DF80` with lines), plane B (back) `$E000`. H40, 64x32 cells.

Super Nintendo: HiROM + FastROM. Bank `$7E`: page 0 for hot locals and
temporaries, stack below `$2000`, then shadow maps, the 176 colours (`$4800`), what is known of rooms for sprite frames (10 bytes each) and globals. Bank `$7F`: the
tiles letters are drawn into, the map of their layer (4 KiB, if used), the canvas, the values of lines (2.6 KiB, if used), a spotlight (2.6 KiB, if used), a piece of packed tiles (2 KiB, if used), then work arrays that do not fit in `$7E`. VRAM words: background tiles `$0000`, front (BG1) map
`$4000`, back (BG2) map `$4800`, tiles of the letters' layer (BG3) `$5000` and its map `$5800`, sprite tiles `$6000`. Mode 1;
BG3 is off in programs without that layer, which leave its 8 KB unused.

A picture that fills the screen has its own layout on both, in `rivet-assets/src/still/memory.rs`.

## The SA-1

With `snes_chip = "sa1"` in `rivet.toml`, a Super Nintendo cartridge has a second 65816 at
10.74 MHz (`rivet_w65816::Chip`), and the program runs on that: compiled code, the prelude, and
the routines that only compute or write to memory. It reaches nothing in the console. The
console's processor does what is left, in jobs that the SA-1 asks for and waits for
(`runtime/sa1.s`): `EndFrame` from the wait for the blank to the pads, `Stage`, sounds,
`ShowCanvas` and `CanvasLeft`.

- **Memory.** The two banks of work RAM are 128 KiB of RAM on the cartridge, at `$40` and `$41`,
  which both processors see. The first 256 bytes are the direct page of both, in the SA-1's
  internal RAM. So the layout above holds, and a routine works on either processor. The symbols
  `WORK`, `FAR` and `PAGE` (`cartridge.rs`) say where it is.
- **Interrupts** of the console go on while the program runs, which nothing on the SA-1 can hold
  up. They have scratch words of their own, and what they change is only touched in jobs.
- **ROM.** The cartridge shows the lower half of the first 64 KiB in bank 0, not the upper one, so
  the header and the vectors are there (`runtime/sa1_entries.s`). The console reads it at 2.68 MHz.
  It waits for jobs in its own RAM, because the SA-1 stands still whenever both want the ROM.
  Its slower code still ends every transfer in the blank, but sends 19 whole rows of cells in one,
  not 20. The game begins some 4 frames later.
- **Arithmetic** is that of the SA-1's own unit (`runtime/sa1_math.s`).

Chess 3D is the game it was made for. On the emulator it looks at 1022 positions a second instead
of 210 at the level Master, and shows 8.7 pictures of the turning board a second instead of 5.
The emulator does not make the SA-1 wait where both processors want the same memory, nor where a
jump goes to an odd address, so a console will be somewhat slower. It has not been tried on one.

What is missing: saved games (they need a battery, and room apart from the program's memory), lines
with values of their own and the spotlight (HDMA would read the tables that the SA-1 writes), and
streamed sprites (their queue is shared with the interrupts). `Cartridge::validate` refuses them.

## Hosts

`rivet_machine::Machine` is one step-by-step machine: pads in, a picture and
sound out. The PC virtual machine and both emulated consoles implement it, so
headless tests, the desktop window and the IDE's game view treat them alike.
Both desktop hosts read the keyboard and `rivet_machine::gamepad`, and give the
machine what either holds. The web page reads controllers with the browser's
Gamepad API, and `rivet-web` seats them as the desktop does.
A test that plays without looking calls `step_unseen`: the PC then neither draws
nor makes sound, which is nearly all of its work; the consoles run a whole frame.
A console has no log. A test that has to know more than the picture shows asks for
`look_inside`: the work memory, and where the stack ends. With the places of variables and
functions that the backends hand out with a ROM, it reads the state of a game that is not
changed for it; the tests of Emberfall play the whole of it that way.

What a game saved stays in the machine through a `reset`. For a PlayStation that is its whole card,
128 KiB, which is new and formatted if there is none yet. A host puts it in with
`insert_save` and asks for it with `take_save` after each frame. The Super Nintendo core
hands it over only every 30th frame; a `reset` lets it run on until it has, so
hosts reset the machine before they take it for the last time. `SaveFile` keeps it for
the window and the IDE in `build/<target>/<name>.sav`, and for an exported game beside
the program, or in the user's data folder if that cannot be written. A web page keeps it in `localStorage`
under the game's title. `rivet test` keeps nothing.

The window draws its settings (`window/menu.rs`, <kbd>F1</kbd>) and the line that mentions them
over a copy of the machine's picture, and runs no frame while they are open: no machine and no
recording sees them. `SettingsFile` keeps them as `<name>.settings` in the places of the saved game.
Keys start as `keys::BINDINGS` and can be any in `window/key_names.rs`; controllers are fixed.
The arrows, Enter and Escape always work in the settings, and Enter answers a message, whatever
they are bound to.

A file that is missing is no saved game. One that is there and cannot be read is
reported, on a screen that holds the game back in the window and in the IDE's
console. No save that was not loaded, unreadable or passed over, is written over
before it has been copied to `<name>.sav.bak`.

A save that fails during play is reported in the window on a screen that holds the game
until Start, and another failure within a second of play is not shown, unless a save
has worked in between. If the last save fails as the window closes, the window stays open to
say so, and closing it again tries once more and leaves. Command+Q on macOS ends the
program without returning to the window, so there the failure is only printed.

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

## Tests

`rivet test` runs tests that are written in Rivet, on the PC. A build with tests is one of
its own: `rivet_compiler::compile` never hears of the folder `tests`, so nothing of it can
be in a game.

- **Two threads.** A test runs beside the game, on the same variables, and one waits while
  the other runs. As every local has a fixed address, no function can be in both: the
  test has a copy of each that it calls (`rivet-compiler/src/testing.rs`), and
  pruning removes the rest. The copies differ only in how they wait. `__turn`, a frame of
  the game, begins with the operation `TestTurn`, at which the machine changes to the test; in the
  copies it marks that a script runs, and changes back.
- **The words of tests** are functions of the prelude (`prelude/testing.rv`), which only programs with
  tests have. `expect` is a condition, and in its failing branch `TestValue` for each
  number that the message shows, then `TestFail`. What was written, and the types of both
  sides, are beside the program in `rivet_mir::testing::Tests`. Only the PC's test runner knows these
  three operations.
- **The runner** (`rivet_pc::debug::TestImage`) swaps the program counter and the call stack
  of the two threads. Every test has a `PcMachine` of its own on one shared `Image`, so they run on all
  cores at once. Frames are neither drawn nor heard.
- **Tours** are tests in the folder `tours`, for `rivet map`. `shot` is two `TestValue` and a turn, so that the
  runner knows where the last picture belongs; for a tour it draws the frames, and `rivet_machine::Panorama`
  puts the pictures together. In `rivet test` a `shot` only waits.

`crates/rivet-project/tests/testing` tests all of this, and runs the tests of the examples.

## The IDE

`bitstudio` is one xui app: `ui::Studio` holds the widgets and takes every
`Msg`. What can take long runs elsewhere and answers with a message:

- **Checks and builds** (`jobs`) run on worker threads. A check covers the text
  in the editors, saved or not, and one that is out of date is dropped.
- **Sizes** (`jobs::measure`) are found by building the game for both consoles,
  on a thread of their own after each check without errors, as that takes many
  times as long as the check. A backend fills in a `rivet_mir::footprint` while
  it places things, so nothing is estimated twice. Its `remarks` on the fullest stage
  come from `Assets::census`: `rivet-assets` counts the tiles of each sheet, and
  `rivet-compiler` (`screens.rs`) how many of them a map ever has within one screen.
- **The game** (`game`) is a thread stepping a `Machine`. It shares the newest
  picture, the log and the pads with the window; nothing queues up, so a slow
  window skips pictures and never slows the game.
- **The debugger** (`ui/debugger`) is the window's side of a PC game run under
  `rivet_pc::debug`: a build on a worker thread, then the game thread with a
  debugger in it. Commands go through `Studio::debug_send`; the game signals that
  a `Snapshot` waits, and the window takes the newest (`game/debug.rs` has both
  types). What the panel says is built from a snapshot in `model/debugger`, and a
  widget is only touched when that changed.
- **Pictures, maps, levels, meshes and figures** open in tabs. Each editor is a whole xui
  app of its own, run inside the tab with `Ui::embed`. A widget cannot change windows, so
  moving one to a window and back closes the editor in one place and builds it in the other:
  an `Asset` carries the file and the work on it (the undo history, what is chosen, the
  view) across, and nothing has to be saved for it. The windows are behind the
  `AssetEditors` trait. A saved file is read again by the check and by open maps and levels.
- **Things in a map** are only words to `rivet-assets`: a kind, a place, values.
  The compiler (`things.rs`) checks them against the functions with `@place` and turns
  them into tables sorted by x, which `prelude/things.rv` walks as the camera
  moves. The map editor reads the same functions with the parser alone
  (`catalog/`), so that it shows kinds even while other code has mistakes,
  and works out their pictures from constants. Its camera tool decides who is there
  by the rule of the prelude, for things that have not moved.
- **The level editor** draws with `rivet-raster`, the same code that draws the PC's
  games but for textures, which bend here as on a PlayStation. It gives it what the prelude would: faces of `rivet-space`, boards, light and
  fog. So its count of the list of faces is that of a game (`level/budget.rs`). Where lamps are only the game knows. So it
  counts a second time as if they reached all with a mesh that a level of the program puts, and says how full the list is then and how long that takes a
  PlayStation. `level/` is the editor without
  widgets: the document, the camera, what a ray of the pointer meets, and the tools; `levelview/`
  has the widgets. A level that cannot be read opens as text, at the line that is wrong.
- **The mesh editor** is split in the same way: `mesh/` does things to a `rivet_space::Draft`, which is a mesh together with
  the lines of its file, so that comments, names and what was not touched stay as they are; `meshview/` has the widgets. Each change is a
  copy of the draft (`history.rs`, which levels use too), with what was chosen then, and a drag is one step to undo. What is wrong with a mesh is found by the
  functions that `rivet models` has (`open_edges`, `crossings`, `refused`), not while something is dragged. What one can choose is what one sees
  (`mesh/sight.rs`): a point that a face hides is not taken.
- **Figures are only shown** (`figureview/`, over `figure/`), with the same `Shot` as levels and the poses that the compiler works out
  (`Figure::posed`). The editor keeps the time and the length of every file that the figure was read from, looks at them each second, and
  reads all again if one is not as it was. A program that writes ten files is seen in between, so the last figure that
  could be read stays until the next one can.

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
  they belong to the editors. They keep their height and the editors get the rest
  (`ui/center.rs`), as large windows are for the code.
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
  of the prelude are opened from the compiler (`prelude_parts`), under names that
  begin with `//prelude/`. F12 asks about the
  caret; a Ctrl+click or a right click asks about the name under the pointer
  (`ui::pointing`, over the editor's symbol mappers) and leaves the caret alone.

On Windows the window is drawn by `xui-d2d`, with Direct2D: xui's software
renderer, used elsewhere and for headless pictures, cannot enlarge a game to a
maximized 4K window 60 times a second.

`model` has no widgets and is tested alone; `tests/ui` drives the whole window
without opening one, and writes pictures of it to `target/snapshots`.
