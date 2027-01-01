# Plan: Rivet3D, low-poly games for the PlayStation, the PC and the Nintendo 64

Status: milestones 0 to 6 and 8 are done, and 7 and 9 but for real consoles: one can make games with levels, lamps, figures that walk, sounds and saves,
for the PC, the PlayStation and the Nintendo 64, as [the guide](guide/first-3d-game.md) and
[the language reference](language.md#3d-projects) describe. The movements come from Blender, and the IDE shows them. What was tried is marked *measured*; what
was only read in a source is cited; what is neither is marked *to check*. The facts about the
consoles and the choice of the emulators are in [The PlayStation, for Rivet3D](ps1-hardware.md) and
[The Nintendo 64, for Rivet3D](n64-hardware.md).

## In short

- **The PlayStation comes first, beside the PC.** Its picture hardware is simple enough to
  drive and to emulate in plain Rust. The Nintendo 64's wants a program for a second processor
  to be fast, and both of its accurate emulators that were looked at first need Vulkan, which the
  tests and the IDE cannot count on. A third one, without it, [was tried since](#the-trial).
- A project says in `rivet.toml` that it is 3D and which machines it is for. 2D projects
  stay exactly as they are.
- No SDK, neither a leaked one nor a free one: BitStudio makes PlayStation programs itself, as it
  makes cartridges today. The open projects serve as references and as a second opinion.
- The language gets one new type, `vec`, and three kinds of asset: `texture`, `mesh`, `level`.
- The IDE gets a level editor in space, then an editor for low-poly meshes.
- Eleven milestones, the last being the Nintendo 64. The first thing to see, a turning crate from
  Rivet source on both machines, is the third.

## Which console first

| | PlayStation | Nintendo 64 |
|---|---|---|
| Processor | MIPS I, 33.87 MHz, little endian, no floating point | MIPS III, 93.75 MHz (libdragon `include/n64sys.h`), big endian, floating point |
| Turning and projecting points | Instructions of the processor (the GTE) | A vector processor, for which we would write a program, with 4 KiB for its code (libdragon `include/rsp.h`) |
| Drawing | Lists of small packets in memory | Triangles prepared as edge slopes, and many modes |
| Depth | None: the program sorts | A depth buffer |
| Textures | Bend on large faces; 1 MiB of video memory for all | Correct in perspective; 4 KiB of texture memory, loaded for each (libdragon `include/sprite.h`) |
| Sound | A chip with 24 voices, much like the Super Nintendo's | The program mixes every sample itself |
| Emulators in Rust | Several, some without any dependency on a graphics card | RustyN64, without one, [tried since](#the-trial). gopher64: its picture part is C++ and Vulkan, and it links SDL3 (`Cargo.toml`, `build.rs`) |
| Starting a program | Needs a BIOS in most emulators. An open one exists | Clean: libdragon's start code is in the public domain and signed (`boot/README.md`) |
| On a real console | Needs a modified console, a drive replacement or a loader | A flash cartridge, and it runs |

The Nintendo 64 is better in the last two rows, and will be the more pleasant machine to give
to players. But rule one here is *evidence over assertion*: a compiler is checked by running what
it makes, in CI and on every computer that opens BitStudio. libdragon's README names Ares as the
only accurate emulator, and says that it needs a discrete graphics card with Vulkan. That alone
decided the order. (It also draws on a processor alone, slowly, as [the trial](#the-trial) found.)

The two share more than it seems: the MIPS code generator, meshes, levels, the language and
the IDE. What the Nintendo 64 needs on its own is in [its section](#the-nintendo-64).

## What was tried

A program of some 260 lines of assembly, written for this plan, draws textured and shaded cubes
over a floor. The GTE turns the points, a table sorts the faces and the DMA sends it. It uses no
SDK and calls no BIOS function.

![The same seven crates on a chequered floor, twice](images/rivet3d-spike.png)

*Its picture in `starpsx-core`, with the changes it needs, and in PSoXide.*

- It ran in three emulators, without a window or a graphics card and **without a BIOS**: in
  `starpsx-core`, in `trapezoid-core` 0.3.0 with a renderer of about 100 lines in place of Vulkan, and
  in PSoXide (*measured*).
- The start code of our own is 24 bytes long. OpenBIOS (MIT) also started the program, and is not needed.
- **The pictures agree.** `starpsx-core` and PSoXide differ by more than one step of 31 in at most 279 of 76,800
  pixels, after two mistakes in the first were found and mended in a copy (*measured*).
- 600 frames took 6 to 10 ms each on a cloud machine with 4 cores, so there is room for 60 a second
  (*measured*).
- By PSoXide's count, which follows a console's, the program turns and sorts its faces in 5% of a frame,
  and the console draws them in 25% (*measured*).

Not shown yet: **speed on a real console.** It has to wait for one, in milestone 7 at the latest.

## Licences, and terms about AI

Checked in the licence, the README and the contributing notes of each, on 26 December 2026.
**None of them has a "no AI" licence.** One has such a rule for contributions.

| Project | Licence | Says about AI | Use here |
|---|---|---|---|
| `starpsx` | GPL-3.0 | nothing | the core |
| `trapezoid-core` | MIT | nothing | in reserve |
| PSoXide emulator | GPL-2.0-or-later | largely written with it, and says so | the judge of speed and pixels, not linked |
| PCSX-Redux | GPL-2.0-or-later | contributions welcome if labelled | reference |
| nugget, with OpenBIOS | MIT | nothing | reference |
| CoffeePSX | GPL-3.0 | nothing | none: it wants a graphics device to start |
| psx-spx, the hardware reference | **none**, and says so | nothing | cited and linked, never copied |
| libdragon | Unlicense | nothing | reference; its start code for the Nintendo 64 |
| tiny3d | MIT | nothing | reference |
| RustyN64 | MIT or Apache-2.0 | made with it, and has instructions for agents; no rule against it was found | proposed as the core for the Nintendo 64 |
| ares | ISC; its source holds copies of Nintendo's start chip (PIF) | not looked for | the judge of pixels for the Nintendo 64: run on our own machines, never linked, no file copied |
| gopher64 | GPL-3.0 | **no pull requests written with AI agents** | reference; send nothing upstream that an agent wrote |

- All of the programs fit BitStudio's GPL-3.0-or-later.
- RustyN64 and ares were looked at on 29 December.
- Terms change: whoever takes a new revision looks again, and `THIRD_PARTY.md` records it.
- CoffeePSX, by the author of the jgenesis cores we use now, was read in its GitHub copy of August
  2026. It has since moved to Codeberg, which could not be reached from here.
- OpenBIOS was written from a disassembly of Sony's, as its README explains, and it argues that
  this is lawful. Our own start code avoids the question.
- PSoXide is also the closest thing to this plan: a Rust SDK, engine and scene editor for the
  PlayStation. What sets Rivet3D apart is the language, and one source for several machines.

## Choosing the machines of a project

```toml
title = "Crate Yard"
kind = "3d"                  # "2d" if left out, so old projects stay valid
targets = ["pc", "ps1"]      # which machines it must fit; all of its kind if left out
rate = 30                    # pictures a second on the console: 30, or 60 if left out
```

- `kind` decides which library, types, templates and editors a project has. A target of the
  other kind is an error at its line.
- `targets` decides what is checked and built. The limits of every machine named count for the whole
  project, so the size of a texture is known to be wrong while it is drawn.
- `rate` is for consoles. **The PC always shows 60 pictures a second.** Systems run 60 times a second on every machine, so
  that a game is as fast on each without a word about it; a console at 30 shows every second round.
- 2D projects may name `targets` too. It is then only a shorter list of builds.

In the code, `Target` gets `Ps1` and `Pc3d`, and a `Kind` with the targets that belong to it. The PC
of a 3D project is a machine of its own, with its own screen, colours and assets, although people
see "PC" and write `pc` for both. That way no backend is handed a program it cannot run. The
uses of `Target::ALL` in the CLI, the IDE and the sound preview become `kind.targets()`.
`Program::assets` has a part for space, `rivet_mir::space::Space`, which is empty in a 2D project.

## In a game

What it was meant to feel like, before it was built. [The reference](language.md#3d-projects) has what is there:

```text
let CRATE = mesh("models/crate.mesh");
let YARD = level("levels/yard.level");

struct Spin { speed: u16 = 300 }

on start {
    space.open(YARD);
    space.fog(20.0, 60.0, color(40, 80, 190));
    spawn(Pos { at: vec(0.0, 1.0, 0.0) }, Turn, Model { mesh: CRATE }, Spin);
}

system spin {
    for (turn: mut Turn, spin: Spin) { turn.yaw += spin.speed; }
}

system look {
    camera.at = vec(0.0, 6.0, -12.0);
    camera.look(vec(0.0, 1.0, 0.0));
}
```

| New | Is |
|---|---|
| `vec` | three `fix`: `+ -`, `* fix`, `.x .y .z`, `dot`, `cross`, `length`, `normal`. A value like any other |
| `texture("gfx/wall.png")` | a picture with 16 or 256 colours, up to 256x256 |
| `mesh("models/crate.mesh")` | points, faces of three or four corners, colours and places in textures |
| `level("levels/yard.level")` | meshes in their places, lights, and things as in a map |
| `Pos { at }`, `Turn { yaw, pitch, roll }`, `Model { mesh, tint }`, `Board { texture, frame, size, tint }` | components of 3D projects |
| `camera`, `space` | where from, what is open, in which light and which fog, and what one can touch there |
| `screen.draw`, `screen.text` | flat, over the scene: scores and menus |

- `x` is right, `y` up and `z` away, as on the canvas today. Angles are `u16`, a full turn being
  65536, so that they wrap by themselves; 256 steps are too coarse for a camera.
- Entities, queries, events, scripts, sounds and saves are unchanged. That is most of the
  language, and the reason to extend Rivet instead of starting another.
- Playfields, stages, lines and the canvas do not exist in a 3D project; using one says so.
- **`vec` is the one real change to the compiler.** It is taken apart into three numbers
  before MIR, so backends never see it. A function that gives one back leaves it in three hidden
  variables, which is safe because nothing in Rivet calls itself.

## How it is built

```text
 *.rv, *.snd ───────▶ rivet-syntax ─▶ rivet-compiler ─▶ MIR ─┬▶ rivet-pc    3D machine ─┐
 *.png ──▶ rivet-assets ─────────────┘ (prelude/space/)      │                          ├▶ rivet-raster
 *.mesh, *.level ▶ rivet-space ──────┘                       └▶ rivet-ps1   PS-EXE      │
                                                                 └ rivet-mips           │
 rivet-emu   the PlayStation core as a `Machine`      the IDE's views in space ─────────┘
```

| New crate | Role |
|---|---|
| `rivet-mips` | MIPS assembler and the code generator from MIR; knows no console |
| `rivet-ps1` | The PlayStation's runtime in assembly, textures and meshes in its formats, the PS-EXE and disc files |
| `rivet-space` | Reads and writes `.mesh` and `.level`, imports OBJ, and checks them against limits |
| `rivet-raster` | Draws triangles as the PlayStation does, with or without textures that bend. For the PC machine and the editors |

**The hardware operations.** Turning thousands of points in Rivet would be too slow, so a mesh is
one operation. The prelude works out where everything is.

| Operation | Does |
|---|---|
| `Transform` (nine `I16`, three `I32`) | the turn and place of what comes next, as the camera sees it |
| `Mesh` (mesh, tint, behind, mirrored) | turns, lights, cuts and sorts the faces of a mesh, as if they were so much farther away |
| `Picture` (texture, a corner and a size on it, place, tint) | lays a part of a texture over the scene |
| `Lens`, `Light` | how the scene is seen; kept until changed |
| `Fog`, `Backdrop` | from where to where things fade, and into which colour |

A board needs no operation: each of its frames is a mesh of one face, which the prelude turns to the camera.

`Letter` (code, place), which milestone 1 brought, draws one letter of the font.
`EndFrame`, `Sprite`, `Pad`, `Fade`, `Log`, `Voice` and the save operations are used as they are.

**The PlayStation's code generator** should be the easiest of the three: 32 registers of 32 bits,
where `fix` is one register and `FixMul` one multiplication and a few instructions more.
`rivet-m68k` without its tests and runtime is about 6,000 lines, and this should not take more.
What needs care: the instruction after a jump or a load runs too early, the GTE wants a pause after
its registers are loaded, and `FixDiv` is 64 bits by 32.

**The PC draws like a PlayStation:** 320x240, 15-bit colour, whole-pixel corners. That
keeps the promise that a game looks the same everywhere, and shows its author what players will
see. A sharper picture can be an option of the player later, without a change to a game.

**But for textures.** Their bending was more distracting on a PC than it was true to the console, so there each pixel
takes the texel that belongs to its depth (`rivet-raster/src/sheet.rs`). **And for what is in front.** Each pixel has a
depth (`rivet-raster/src/depth.rs`), as parts of a figure that go through each other flickered when whole faces were sorted. Colours are
still the same, and so is the order of faces that lie on each other. There is also room for four times as many in a frame, so that a game can show
more on a PC, which says when it is too much for the console. The editors keep the look of the PlayStation, and so does
`PcMachine::like_playstation`, which the conformance tests compare with it pixel by pixel. The PC as it is
is compared with the Nintendo 64, whose textures are straight as well.

**A trap to avoid.** If `rivet-raster` also drew for the emulator, a mistake in it would be on both sides
of every comparison. So the emulator keeps its own renderer, and a few scenes are compared
with the PSoXide emulator and, once, with a photograph of a console.

## What the PlayStation demands

| Limit | What Rivet3D does |
|---|---|
| Textures bend on large faces near the camera | The runtime cuts them up close, in space and not on the screen (as nugget's `psyqo/subdivision.hh` explains): [how](#textures-that-bend-less) |
| Nothing is cut off at the camera | The runtime cuts faces that cross its near plane |
| No depth buffer | A table of 1024 depths, as in the test. `behind` sorts a floor behind what stands on it |
| 1 MiB of video memory | Two pictures of 320x240 take 300 KiB. Right of them there is room for 22 pages of 256x256 with 16 colours. The packer fills them and says what did not fit |
| 2 MiB of memory for program, level and all | What is always needed is there from the start, and a [`stage`](#what-a-stage-costs) brings the rest from the disc |
| 571,200 cycles for each picture, of which there are 59.29 a second | 60 pictures on the PC, `rate = 30` for the PlayStation in the template, and a budget for each level that the editor shows |
| 512 KiB for sounds | The recordings `rivet-w65816` makes today, in the PlayStation's format, which is close to the Super Nintendo's |

The sources of these numbers, and what the GTE does with points that are too near, are in
[The PlayStation, for Rivet3D](ps1-hardware.md).

**Real consoles.** A normal disc holds data from Sony that we must not ship. PCSX-Redux's
disc tool leaves that part empty, and we would too (`tools/authoring/README.md`). So our discs will
run in emulators, on modified consoles and on drive replacements, and the PS-EXE with loaders such
as Unirom. An untouched console will not start such a disc by itself: its drive asks for that data first (psx-spx `cdromdrive.md`, "GetID").
[The reference](language.md#stages-in-space) says this plainly.

## The IDE

All views in space are drawn by `rivet-raster` into a picture, which is shown as the game view shows
its own (`Image::from_rgba`). So xui needs nothing new, and what is edited looks like the game.

| Part | Does | Builds on |
|---|---|---|
| **Level editor** | Place, turn and copy meshes on a grid; lights; things with `@place`, which get a `z`; walk through it | `map/catalog.rs`, `placing.rs`, the split between document and view |
| **Mesh editor** | Points, edges and faces: move, extrude, cut, join, mirror; paint colours at corners; lay faces on a texture | the same split; undo as in the map editor |
| **Textures** | The picture editor of today, with the palette kept to 16 or 256 | `bitstudio-editors/src/picture` |
| **Video memory** | A panel with what lies where, and what is still free | `rivet_mir::footprint` |
| **Budget** | Faces, points and cycles of the level from where the camera stands | the runtime's own counts, *measured* in milestone 2 |
| **Animation** | Turning parts of a model over time | after milestone 8 |

`.mesh` and `.level` are text, like `.map`: the editor keeps comments, a change is a small
difference in Git, and people without the IDE can write them. OBJ import comes before the mesh editor, so that
games can be made with Blender or Blockbench from milestone 3 on.

## Milestones

Each ends with something that runs, and is one or more pull requests that pass the usual checks.

| | Contents | Done when |
|---|---|---|
| **0. Ground** | Choose the core; our own start code; the sources of all hardware facts, by name | **Done:** the test above looks the same in two emulators, without a BIOS |
| **1. MIPS** | `rivet-mips`, `kind` and `targets`, a runtime with pads, text and `Log` | **Done:** the conformance programs of plain Rivet give the same results on the PlayStation as in `rivet_mir::interp` (`rivet-project/tests/conformance/space.rs`) |
| **2. Space** | `rivet-raster`, textures, `mesh`, the new operations, on PC and PlayStation | **Done:** [`examples/crate`](../examples/crate) turns on both, `rivet-project/tests/conformance/meshes.rs` compares them, and [what a face costs](ps1-hardware.md#what-a-face-costs) is measured |
| **3. Language** | `vec`, components, camera, `texture`, boards, fog, faces cut at the camera, OBJ import, a template | **Done:** [`examples/yard`](../examples/yard) is played by a test on both machines and holds 30 pictures a second in PSoXide; [a page of the guide](guide/first-3d-game.md) builds the template |
| **3b. Textures** | [Near faces are cut](#textures-that-bend-less) by the runtime, on both machines | **Done:** along a wall of faces 3 units wide, no texel is more than 2 texels from where it belongs, where it was 7 before. `rivet-project/tests/conformance/near.rs` compares it with true perspective. `examples/yard` has large faces again and holds 30 pictures a second in PSoXide |
| **4. Levels** | `.level`, things in space, floors and walls to touch | **Done:** [`examples/yard`](../examples/yard) and the template are levels, with a terrace to climb. `rivet-project/tests/conformance/levels.rs` walks through one on both machines, step by step the same. [What it costs](#what-a-level-costs) |
| **4b. The level editor** | Levels are made in the IDE. A budget says how full the list of faces is, and the game view says when something was left out | **Done:** `bitstudio-editors/tests/level.rs` makes the level of the yard with clicks and typed numbers alone, and [the guide](guide/ide.md#a-level-in-space) says how |
| **4c. Rooms and pictures** | `space.open` at a place, turned by quarters and mirrored, two at once, with their floors and walls; meshes of a level that a game switches on and off; walls up to 6 units away; flat pictures over the scene (`screen.draw`); larger tables for levels | **Done:** `rivet-project/tests/conformance/rooms.rs` walks through two rooms of one level on both machines, one of them mirrored, with a door that falls shut and pictures over them. [What it costs](#what-emberfall-undergrounds-asks-for) |
| **4d. Lamps** | A trial first: light with a place and a reach, on the corners of rooms and on models. Then `space.lamp`, as the trial said so | **Done:** in `rivet-project/tests/conformance/lamps.rs` a lantern lights a room as one walks, on both machines. [The trial's cycles](#what-emberfall-undergrounds-asks-for) |
| **8. Movement** | Models in parts, movements from a file of poses, a normal for each corner, models of another size. Their editor comes later | **Done:** in [`examples/keeper`](../examples/keeper) somebody in eleven parts walks and lights lamps, played by a test on both machines. `rivet-project/tests/conformance/figures.rs` and `smooth.rs` compare them. [What it costs](#what-emberfall-undergrounds-asks-for) |
| **6. Sound and saves** | Voices, songs and samples on the PlayStation's chip, sixteen at once; sounds in space and songs in layers; the memory card | **Done:** the sound editor plays 3D projects on both machines. `rivet-project/tests/space_sounds.rs` hears that they sound alike, and `space_saves.rs` continues after a reset, a power cut and another game's files. [What it costs](#what-emberfall-undergrounds-asks-for) |
| **7. Discs** | Disc images, stages from the disc, a run on a real console | **Done but for the console:** `rivet-project/tests/conformance/staged.rs` changes between two stages on both machines, and the disc starts through OpenBIOS in one emulator and loads in a second ([how](#what-a-stage-costs)). Still open: a photograph, and measured speed beside the emulator's |
| **Small ones** | What Emberfall Undergrounds needs beside the milestones: [items 10 to 16 and 22](undergrounds/engine.md) | **Begun:** faces and pictures that are mixed with what is behind them, textures that move, `space.on_screen`, parts of figures that a game changes, a check for models (`rivet models`), and random numbers from a number of the game's. `mixed.rs`, `moving.rs` and `on_screen.rs` in `rivet-project/tests/conformance` compare both machines |
| **5. Meshes** | The mesh editor, colours at corners, laying on textures; what `rivet models` finds, shown at the faces | **Done:** `bitstudio-editors/tests/mesh.rs` makes a house from an empty file with clicks and keys alone, and [the guide](guide/ide.md#a-mesh-of-your-own) says how |
| **9. Nintendo 64** | [Its five steps](#its-steps) | **Done but for the console:** the examples and all that 3D projects have run on it, and `rivet-project/tests/conformance/nintendo.rs` compares its pictures with the PC's. A microcode of our own draws [5,400 textured triangles a picture](n64-hardware.md#what-it-costs) at 30 a second |

The milestones are listed in the order they are to be done and keep their numbers, so 8 stands before 6, and 7 before 5:
[why](#what-emberfall-undergrounds-asks-for).

**What milestone 3 left for later.** Flat pictures over the scene came with 4c, more than one light with 4d, and models
of another size than their mesh with 8. Faster fog has no place yet: a foggy face costs three to five times as much as another.

- The web export needs no work of its own: it runs the PC machine.
- The debugger works on the PC machine, as today.
- Milestone 7 can move up if a console is at hand. The sooner a real one is seen, the better.

## What a stage costs

`let CAVES = stage(CAVES_LEVEL, RAT, WALLS);` names levels, figures, meshes and textures, and `screen.stage(CAVES)` has them brought
([the reference](language.md#stages-in-space)). What no stage names is always there.

- **Memory:** what is always there, and the largest stage. All stages take the same place in turns, both of the 2 MiB and of the video memory.
  Floors, walls and things of levels, the turns of figures and all recordings stay in the program, whatever the stage.
- **Time:** the drive brings 300 KiB a second and has to find the place first. A region of 600 KiB takes two seconds and more; the song goes on and the last picture stays.
- **A program without stages** stays a PS-EXE, which every emulator and loader takes. With stages it is a disc: `game.bin` and `game.cue`.
- **A scratch** makes the drive answer with an error, or not at all. The runtime then sets it up again and goes on from the sector that is missing.
  *Tried* in `starpsx`, changed so that its drive reports errors, loses sectors or falls silent: both stages came whole each time.
- *Tried* in two emulators with two stages of some 60 KiB each. In `starpsx`, PCSX-Redux's OpenBIOS finds `SYSTEM.CNF` and starts the program from the disc.
  In Mednafen, whose drive takes about as long as a real one, the stages load as well. There the program was started by a few instructions
  in place of the BIOS, because OpenBIOS stops in it before it reads any disc. **No real console has run one yet.**

## What Emberfall Undergrounds asks for

[Its design](https://github.com/va1erian/bitstudio/blob/9930909/docs/undergrounds/engine.md) compares the game with the engine and asks
for twenty things. These are the answers for those that touch the order of work:

| Its number | Fits into | Why there |
|---|---|---|
| 6. Floors and walls to touch | **4, done**, for one level at a time; for several rooms **4c, done** | `space.floor` and `space.slide`, which know the rooms that are open |
| 18. A level that can change | **4c, done** | `space.switch`. It costs next to nothing. See below |
| 17. Walls for large foes | **4c, done** | `reach` can go up to 6 units, for more time but no more memory. See below |
| 5. Rooms put anywhere | **4c, done** | `space.add`. See below |
| 4. Flat pictures on the screen | **4c, done** | `screen.draw`. It needed nothing of levels, but a new operation on both machines. A picture of 320x240 is two, as one has at most 256x256 |
| 7. How full the list is | **4b, done** | The level editor says it for where its camera is, and the game view says when the machine left something out |
| 2. Lamps | **4d, done** | `space.lamp`, up to four; the game view says when a fifth is left out. The trial says that they cost less than the design feared. See below |
| 19. Sounds that have a place | **6, done** | `space.play` and `space.play_from`: side and loudness follow the camera while a sound plays |
| 20. Songs with layers | **6, done** | A track has a `layer`, and `set_layer_volume` turns it down and up. It never loses its place |
| 3. Models in parts, with 1 and 9 | **8, done**, before 5 | `Figure`, `smooth 60` and `size`. See below |
| 8. More buttons | **done** | `pad.y`, `pad.l`, `pad.r` and `pad.select` in 3D projects, in tests and on the web page too |
| 21. A way to make poses | **done** | [Blender writes figures](guide/figures.md), and [the IDE shows them](guide/figures.md#seeing-it-move). See below |
| How many meshes there are | **8, done** | 1024 instead of 256, for a program. The numbers in the tables were large enough already |

**Milestone 8 came before 5,** as models come from Blender as OBJ files since milestone 3, and movements came from nowhere. **7 comes before 5 too:** the game's third region
waits for discs, and nothing in it for the mesh editor. What figures still lack, found in a review of 8, is [with the game](undergrounds/engine.md#what-figures-still-lack).

**Figures, in 8.** A [`.figure` file](language.md#figures) names the parts, which hang on each other, and holds the movements as lists
of poses. What was decided on the way:

- *Turns are worked out by the compiler.* For each pose it follows a hand up to the shoulder and the body and writes down the
  finished turn, so that a game does not. Poses and turns that are alike are kept once. A figure of 11 parts with 15 poses takes some 3 KiB.
- *Poses did not glide* at first: that needs work for each part and frame, and the games of the time did without. From close by it looked like
  a list of pictures, so a `Figure` can have a `glide` since then. It mixes the finished turns of two poses, which is cheap, and makes a limb a little short in a wide swing.
- *A part costs 2,650 cycles* before its points and faces, 1,250 of them as any mesh (*measured*). For a figure of seven parts that is 19,000 of the
  1.14 million that a picture has at 30 a second; its 300 faces take more.
- *Movements can be shared:* `moves models/people.figure` takes those of another figure, for the parts with the same names.
- *What a hand holds* asks `space.part(who, "hand")`. When a blow lands is told by `figure.tick`, and a stop in the middle of one is `figure.still`.
- *Smooth light* costs 26 cycles for a point and 60 for a face more, and as much room in the list as a colour for each corner. It is worth it on heads and bodies,
  less on crates.
- *Of another size* is a model or a whole figure, by each axis from 0.25 to 4: a slime that is squashed, a child, a giant. Light stays as it was.

**More poses.** The turns were in one table, nine numbers for each, so 7,281 different ones filled it: some 1,000 poses in seven parts. Now each of the nine numbers has a table, and
each of the three of a place, and the number of a turn is the index in all of them. A program holds 65,535 different turns and as many parts in all of its poses.
`rivet-project/tests/conformance/poses.rs` runs 22 figures with 1,760 poses in seven parts, none alike, on both machines. *Measured* in PSoXide, with parts of two faces,
in cycles for one picture:

| | One table | A table for each number |
|---|---|---|
| One figure in seven parts | 29,600 | 29,100 |
| Nine of them | 222,400 | 219,200 |
| Nine out of 22 figures with 1,760 poses | refused | 216,900 |
| Memory of a program with a small figure; with the 22 figures | 230 KB; refused | 230 KB; 620 KB |

- *It is a little faster,* 50 cycles for each part, as nothing is multiplied by nine, and takes no more memory.
- *A pose in seven parts takes some 230 bytes* if no part is alike: 18 for a turn, 12 for a place and 4 for which of them it is. All 1,760 take 390 KB, a fifth of the
  PlayStation's memory.
- *Not a wider index:* arrays are indexed with 16 bits everywhere, so each backend would change, and each part of a pose would take 2 bytes more.
- *Not a table for each figure:* that needs tables that are found through a pointer, which no backend knows. Figures could no longer share turns.
- *Not tables that go with a stage:* they would save memory on the PlayStation, but a program for the PC would be as limited as before. That can be added
  when a game runs out of memory there.

**What a picture lacks.** The list of faces that is full, a fifth lamp, and a figure that is to play a movement which it lacks: below the picture, the game view has a
line for each. The PC tells it, and a program for the PlayStation is the same to the byte as without. The compiler warns of a movement if `spawn` or `add` is given a constant figure
that lacks it.

**Figures from Blender (21).** `tools/blender/rivet_figure` is an add-on, and runs without a window too, for many figures at once:

- *A bone is a part and an action is a movement,* which is how people work there anyway. What counts is how the bones stand, so constraints and
  inverse kinematics need nothing of their own.
- *A frame is a pose,* and frames that are alike are written once. So keys that hold become the poses of a clay figure, and there is nothing to set but a rate of 15.
- *Meshes go the way they went,* as OBJ files, one for each part. Two things are put right that an export by hand leaves wrong: a figure looks along `z`, not at
  the camera, and materials are as bright as Blender shows them.
- *Tested in Blender:* `tools/blender_tests` moves an armature with crooked bones, and asks a game whether each part is where Blender has the bone. The CI runs it.
- *The IDE shows a figure while it moves,* with what the PC draws, and again a second after each export. So nobody has to build a game to see a movement. It only
  shows: poses are made in Blender, or typed.

**Rooms, in 4c.** `space.open` shows a level instead of all others, as before, and gives the number of its room; `space.add`
opens one more, up to eight, mirrored, turned by quarters and at a place.

- *Turned and moved:* the tables stay as they are, and the prelude turns the question instead. A place is taken into the room before
  `floor` and `slide` look, and the answer is taken out again (`prelude/space/rooms.rv`).
- *Mirrored* needed a word for the machines. The corners of a mirrored face go the other way round, by which both tell that a face
  looks away. That test is turned about, also where faces are cut. The light stays right, as normals are in the mesh.
- *Several at once:* the things of each room are kept apart, also those of two rooms of one level. A value called `yaw` is turned with the room,
  and no other: whatever else has a way in it, such as a `vec`, the game turns itself.
- *Light, fog and backdrop* are those of the level that was opened, not of one that was added. `space.lamp` shines in all rooms alike.
- *Marks for a generator* are functions with `@place(always)`. One is called for each when the level opens, and can write its place
  into an array instead of making an entity. The start of the yard, `walker`, is such a mark.
- **43 rooms fit where ten did.** That is with 17 by 13 cells of 4 units and some 320 faces each (*measured*). Tables of 3D projects are limited
  only by the 16-bit numbers that count in them, not by 32 KiB as on the 16-bit machines.
- **All 84 rooms at once do not fit in any case.** Each takes 19 KiB without textures (*measured*), which makes 1.6 MB of the PlayStation's 2.
  A region at a time does, which [stages](#what-a-stage-costs) do since milestone 7, or rooms made of a few tiles as the design says.

**Doors and shutters, in 4c.** A mesh that is `put` in a level can get a name there, as in `put shutter 0 0 24 name=north`, and
`space.switch(room, "north", false)` switches it off: it is not drawn, is no floor and stops nobody. Several with one name are switched together.

- It takes one byte for each mesh, floor and wall. Next to nothing in time, as it is asked last: 2,300 cycles of a picture for a room
  with 24 shutters and four foes.
- When a room is opened, everything in it is on. A name that **no level of the program** has is a mistake that the compiler reports. Which
  level is in a room is only known when the game runs, since levels can come out of an array; if that one lacks the name, nothing happens.
- *It switches and does not move.* While a door falls, the game leaves the one in the level off and draws the same mesh
  as an entity, and switches it on once it is down. Whoever stands under it then is the game's matter.

**Walls for large foes, in 4c.** `reach` goes up to 6 units. Each square of a level still lists the walls up to 2 units around it,
and whoever is larger looks into the squares around, too. The other way, to list walls up to 6 units around each square, would have made the smallest foe pay
for the largest (6,300 cycles instead of 1,400 in the trial), and more memory. Large is large, though: with 6, a foe needs
a way 12 units wide, which is three cells. The golem and the sweeper, 6.5 and 6.8 to each side, stay a little in the wall.

**What it costs,** *measured* in PSoXide in the room above, in cycles, where a picture has 1,142,000 at 30 a second:

| | |
|---|---|
| One `space.slide` with a `reach` of 0.7, 2, 4 and 6 | 1,600, 2,200, 11,700 and 40,800. With one level at a time and no more than 2, the first was 1,000 |
| One `space.floor` | 1,700, and 450 more for each further room, turned or not |
| A second room with 25 meshes, 7 of them in sight, without what the runtime does with their faces | 27,500, and 34,000 if it is turned and mirrored |
| One `screen.draw` | 700, and the time that the chip needs to fill it |

At 30 pictures a second a game goes two steps for each, so somebody who slides with a `reach` of 6 takes 7% of a picture. One or two at a time are
fine, and a crowd is not.

**Lamps, in 4d.** `space.lamp(at, reach, color)` is light around a place, for one frame, up to four of them; the game view says when there are more. The design estimated
80,000 cycles for 500 corners and four lamps, 7% of a picture. **The trial says 48,000, or 4%, and 21,000 for up to three.** So nothing
had to be left out, and every corner gets its light in every picture.

- *How it falls off:* at a distance `d` there is `1 - (d / reach)²` of it. That needs no root, and the second processor works on
  three lamps at once with the matrices that it has for light. So **three lamps cost as much as one**, and the fourth as much as three.
- *A mesh that a level puts* gets it at each corner, so that a floor is bright below the lantern and dark farther off. It is lit so
  whoever draws it: a shutter that falls as an entity does not change its light when the level's own takes its place.
- *Any other mesh* gets one amount for all of it, as the design asks, like a second light from where the lamps are. Half of that light falls everywhere.
- Lamps shine through walls, and whichever way a face looks. A room behind a wall is lit too if it is in reach, so keep the reach within the room, or
  leave the lamp out.
- Light between corners is spread by the chip. With 4 units from corner to corner, a reach of 8 or more looks round.

*Measured* in PSoXide in the room above, with 373 corners and 318 faces in sight, in cycles for one picture:

| | No lamp | 1 | 3 | 4 |
|---|---|---|---|---|
| Light on the corners | 0 | 15,700 | 16,300 | 35,500 |
| Faces with a colour for each corner | 66,200 | 76,300 | 76,200 | 75,600 |
| Whole work of the processor for the room | 124,000 | 139,000 | 141,000 | 160,000 |

| | |
|---|---|
| Ten models of a game: nothing, one lamp, four | 0, 18,000, 25,000 |
| Faces in one colour, which get one for each corner under lamps | 30,000 more for this room, with a texture or without |
| A program that has no lamp | 60 for each mesh, and 4 KiB of memory |

In this game lamps take no more room in the list, since its faces have a colour for each corner already. Where a game
has textured faces in one colour, each face with four corners takes 13 words instead of 10.

**What the list says about the game.** Its fullest room takes 99.8% of the list by its own count. The list can be made longer,
at 8 bytes for each word, as there are two of them: half as long again costs 64 KiB of memory. The budget comes first, to see whether that is needed.

**Sounds and saves, milestone 6.** In a 3D project there are sixteen voices, eight for a song and eight for effects. What they
take of the processor on the PlayStation (*measured*, as the most work that still fits into each 60th of a second):

| | |
|---|---|
| A song with eight tracks | 1.0% |
| Eight effects | 0.7% |
| Eight effects that follow somebody | 3.2% |
| The song and those eight | 4.1% |

A game that saves keeps 8 KiB in memory for it, and has one block of the card with three slots of 1272 bytes. To save
200 bytes takes one frame, and a full slot 3 to 7. The recordings of a program share 512 KiB. They get shorter if they do not
fit, and are part of the program too, which has the 2 MiB for everything.

## Textures that bend less

The chip spreads a texture evenly over the screen and knows nothing of depth, so that it bends on faces that go
away from the camera. Walking along a wall shows it at once. Cutting the models finely everywhere costs
that much also where nobody stands. So the runtime cuts the near faces, on the PC (`rivet-raster/src/near.rs`) as on
the PlayStation (`rivet-ps1/runtime/near.s`). The PC needs that no more for its textures, but for the same order of
faces and the same colours. **It came before levels**, because it decides how large a
floor may be in a level.

**How far off a texture is.** On an edge whose ends are `z0` and `z1` away, the middle of the texture is at
`z0 / (z0 + z1)` of the way on the screen, and the chip puts it at a half. The mistake is
`(z1 - z0) / (2 * (z0 + z1))` of the edge. With 32 texels on it, one texel is off when `z1 - z0` is a sixteenth of
`z0 + z1`.

**What is done:**

1. **Each edge decides for itself** whether it is cut in half, by its two depths alone. Two faces that share an
   edge then decide alike, and there is no gap between them. It is cut if one end is nearer than 12 units, and
   `z1 - z0` is more than a sixteenth of `z0 + z1` (`BENDS` and `CLOSE` in `rivet-mir/src/space.rs`).
2. The new corner is the middle of the edge in the mesh, `(a + b) / 2` in whole numbers, which is the same from both
   sides, and goes through the GTE like any other point. Colour and place on the texture are halved too.
3. A face whose opposite edges are both cut becomes two of four corners, any other two triangles. The same is asked of
   the pieces, until no edge has to be cut. This needs no limit, since a piece half as long is half as deep.
4. A piece that is not on the screen is dropped before it is cut any further. This is why a floor under
   the camera costs what is seen of it.
5. Cutting at the near plane comes last, and only for the pieces that cross it.

| Was to be found out | *Measured* |
|---|---|
| What a face in four pieces costs | 3,500 cycles, not the 900 that were the aim: every piece is looked at and halved on its own. It is fast enough, since few faces are that near: in `examples/yard` all meshes together take 162,000 cycles of a picture in the mean and 398,000 at most, of 1,142,000. With walls of small faces it was 169,000 and 249,000 |
| What it costs all others | Nothing for faces that are farther than 12 units. Near ones that need no cut take 50 cycles more with a texture, 10 without, and a near point 10 |
| Whether the cut at the near plane comes before or after | After. A floor of 40 by 40 units under the camera is one face again, for 95,000 cycles. Before, it took 6,500, and nothing on it was where it belongs |
| How much more room the list needs | 13 words for a piece. There is room for 1,260 of them, or 1,638 whole faces |
| Whether a game has to say anything | No |

A larger `BENDS` bends less and costs more. With 8, the yard took 105,000 cycles in the mean, and the lines between
the stones of a wall were visibly jagged.

## What a level costs

*Measured* in PSoXide, in cycles of a picture, of which there are 1,142,000 at 30 a second:

| | The yard | A crowd |
|---|---|---|
| In it | 10 meshes, 18 things | 251 meshes, 491 things, 300 by 300 units |
| To find out which meshes are in sight | 4,000 | 59,000, or 240 for each |
| To look after the things around the camera | 7,000 | 7,000 |
| `space.slide` and `space.floor`, once in each of the two rounds | 9,000 | 22,000 |

- **Things are looked at a few at a time**, so that their number costs nothing but time until one is there.
- **Floors and walls are found by square.** A walk among them costs what is in one square, not what is in the level.
  In the crowd that is more, as its ground is made of large faces that all reach into it.
- **Not all of it is in the machine's hands.** A game keeps people away from trees and from each other by itself, as in 2D.

## The Nintendo 64

How it draws now, and what that costs, is in [The Nintendo 64, for Rivet3D](n64-hardware.md). This is how it came to be.

Its gifts, a depth buffer and textures that do not bend, need no change to a game. The limits
of `targets` cover the rest.

### The trial

The largest unknown of the whole plan was whether its pictures can be tested without a person and a graphics card.
**They can**, in [RustyN64](https://github.com/doublegate/RustyN64), after a correction.

A program of some 380 lines of C and assembly, compiled with clang and started by libdragon's IPL3, turns the points of a floor and three
crates with floating point and writes the drawing chip's commands to memory. It has no microcode and links nothing
but that start; its modes and the arithmetic of its edges follow libdragon (Unlicense, `src/rdpq/rdpq_tri.c`).

![The same three crates on a chequered floor, twice](images/rivet3d-n64.png)

*Left in ares 148, right in RustyN64 with its correction. Two of the crates stand in each other: the depth buffer cuts them.*

- **ares needs no graphics card**, only a Vulkan driver, and there is one that draws on the processor (Mesa's lavapipe). Two
  runs gave the same pixels (*measured*). But it is a large program in C++ with a window, and nothing to build into BitStudio.
- **RustyN64 is a library in plain Rust** without `unsafe` in its parts for the console. It took the program from memory, and
  the main processors of both agree: all 131,912 bytes of commands are the same (*measured*).
- **Its pictures did not agree at first:** 11,054 of 76,800 pixels differed. Its drawing chip leaves out where in a pixel an edge
  starts, for textures and light, and what changes at edges that lean outwards; and it uses a bit of the edges that the chip
  ignores. parallel-rdp, which draws for ares, has all three (`shaders/span_setup.comp`: `xfrac`, `do_offset`;
  `decode_triangle_setup` in `rdp_device.cpp`). With them **no pixel differs** (*measured*). So we pin a fork, as with `starpsx`:
  [va1erian/RustyN64](https://github.com/va1erian/RustyN64).
- On a cloud machine it runs at 43% of the console's speed while the program starts and at 30% once it draws; in its faster mode
  at 62% and 43% (*measured*, with three pictures drawn). That is enough for tests, and **too slow to play in the IDE**. Whether
  it is on a usual computer is *to check*.

| The main processor's work, in cycles | RustyN64 | ares, interpreting |
|---|---|---|
| Turn a point | 282 | 342 |
| Write a triangle with light, texture and depth, 176 bytes | 2,921 | 3,427 |
| Hand 131,912 bytes over to the chip | 41,494 | 59,216 |

- **The main processor alone is too slow.** A picture at 30 a second has 3,125,000 cycles, which is some 900 to 1,070 triangles and
  nothing else. A room of Undergrounds shows [up to 1,950 faces](undergrounds/engine.md), and one with four corners is two triangles. The
  program is not tuned, but a tuned one would have to be several times as fast. So the microcode is part of the milestone, not a
  remedy for later.
- **The drawing chip's time is not known.** RustyN64 does not count it, nor did ares here. gopher64 has a rough model of it
  (`parallel-rdp/interface.cpp`), and a console would tell.
- **A number too large for its register stops the program** with an exception, where the PlayStation goes on. ares showed it: the
  corners near the camera did it. The runtime has to limit them.

### Textures

The texture memory has 4 KiB, and half of it with a palette: 64 by 64 texels with 16 colours, or 32 by 64 with 256
(libdragon `include/rdpq.h`). Ours are up to 256 by 256. But no face in the examples' `.mesh` files uses more than 64 by 64
of them. So the runtime loads the piece that a face needs, faces are sorted by piece when the game is built, and a face
with a larger piece is cut then, or refused with its line.

### Its steps

All five are done.

1. **The core.** A fork of RustyN64 with the correction, and a test for it against numbers from ares. A console in `rivet-emu`.
   It draws the scene above as ares does, to the pixel (*measured*).
2. **The processor.** `rivet-mips` learned big endian and what MIPS III has more; the conformance programs of plain Rivet give
   the same results on it. A cartridge starts with libdragon's IPL3, which is in the public domain and loads an ELF file.
3. **Space, on the main processor, was left out.** The plan was to turn points and write commands there first, and to replace
   that by microcode. The trial had shown already that it is too slow, so it would have been written to be thrown away.
4. **Microcode** does all of it instead: corners, light, lamps, fog, cutting at the near plane, and the triangles, whose
   calculation follows libdragon's `rsp_rdpq_tri.inc` (Unlicense). Its assembler is ours. The main processor only chooses
   which parts of which meshes are in the picture.
5. **The rest**: textures by pieces, levels, figures, sound mixed by the program, saves, stages and the IDE.

What is still open is a run on a console, above all for the time of the drawing chip, which no emulator we have counts.

## Risks

| Risk | Answer |
|---|---|
| The core is not accurate about time: `starpsx-core` counts two cycles for every instruction | Use it for pictures and logic. Take speed from PSoXide, which profiles cycles, and from a console |
| Cores panic on what they do not know (62 places in `starpsx-core`, 135 in `trapezoid-core`) | Only our own programs are run in them. We pin a revision of a fork, which also carries the changes it needs |
| Two languages in one | One syntax, one compiler, one `prelude` with two sets of parts. A test compiles every 2D example to the same bytes as before |
| The mesh editor grows without end | It is for some hundred faces. Everything else is imported |
| 2D work waits | Milestones 0 to 2 touch 2D code only at `Target`, the manifest and `Assets` |

## How it is checked

- **Unchanged:** the ROMs of all examples are the same as before, byte for byte.
- **Arithmetic:** the conformance programs, on a third console.
- **Pictures:** each scene on the PC and the PlayStation, looked at and compared. The corners must be
  the same; for pixels inside a texture a small difference is allowed, and its size is written down.
- **Files:** broken `.mesh`, `.level` and OBJ files give a problem with a line, and never a panic.
- **Editors:** the whole window in `tests/ui`, with pictures in `target/snapshots`, as now.
- **CI:** all of it without a graphics card.

## Decisions

Proposed, and open until someone says otherwise:

1. **PlayStation first**, then the Nintendo 64.
2. **Our own code generator**, not PSn00bSDK, nugget or libdragon. It is more work at first. But
   "no external assembler, SDK or emulator is needed" is a promise of the README, and an SDK in C
   would bring a second toolchain to install on every computer.
3. **The PC looks like a PlayStation**, with a sharper picture as a later option.
4. **`vec` as a type of the language**, rather than three numbers everywhere.
5. **`starpsx-core` as the emulator**, confirmed by milestone 0: the same licence as ours, no
   `unsafe`, a renderer in software, and it takes a program from memory. It needs
   [some changes](ps1-hardware.md#the-emulators), so we pin a fork.
6. **60 pictures a second on the PC**, and 30 as the usual rate on the PlayStation, with systems at 60 on both.
