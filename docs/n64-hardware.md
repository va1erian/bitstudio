# The Nintendo 64, for Rivet3D

The hardware facts the Nintendo 64 backend relies on, each with its source, how it draws, and what that costs. It is the
outcome of milestone 9 of the [Rivet3D plan](rivet3d-plan.md). Numbers marked *measured* come from December 2026.

**Nothing here has run on a console yet.** What two emulators agree on is the best there is.

![The yard at dusk with a crate, a gem and a tree, and somebody with a straw hat on a path between lamps](images/n64.png)

*[The Yard at Dusk](../examples/yard) and [The Keeper's Round](../examples/keeper) in ares 148.*

## Sources

Always the revision named here.

| Short name | Where | Revision | What it is good for |
|---|---|---|---|
| libdragon | [DragonMinded/libdragon](https://github.com/DragonMinded/libdragon), the preview branch, Unlicense | `e356bf3` | Working code for real consoles. Look here first |
| ares | [ares-emulator/ares](https://github.com/ares-emulator/ares), ISC | `0aafd85` | The judge of time and pixels |
| parallel-rdp | in ares, `ares/n64/vulkan/parallel-rdp`, MIT | the same | What the drawing chip does, to the bit |
| RustyN64 | [va1erian/RustyN64](https://github.com/va1erian/RustyN64), a fork of [doublegate/RustyN64](https://github.com/doublegate/RustyN64) at `d43e5c9c` | in `Cargo.toml` | The emulator core |

No SDK of Nintendo's was looked at, leaked or not, and none of its microcode is used: ours is in `rivet-n64/microcode`.

## The console

| Fact | Source |
|---|---|
| The main processor, a VR4300, runs at 93.75 MHz, its highest byte first. The RSP and the RDP run at 62.5 MHz | libdragon `include/n64sys.h`, `CPU_FREQUENCY`, `RCP_FREQUENCY` |
| 4 MiB of memory for all of them. We ask for no more | |
| A value loaded from memory waits by itself for the instruction after it, where the PlayStation's does not. So `rivet-mips` puts nothing between them here | `Processor::Vr4300` there; both ways are run in `rivet-mips/tests/differential.rs` |
| The RSP has 4 KiB for its program and 4 KiB for data, and vectors with eight lanes of 16 bits | libdragon `include/rsp.inc` |
| The RDP has 4 KiB for textures, the upper half of which holds the palettes if there are any | libdragon `include/rdpq.h` |
| The chips do not look into the caches of the main processor. What it writes for them has to be written back first | `write_back` in `runtime/orders.s` |

**Starting.** A cartridge begins with a header and the IPL3, which the console checks and runs. Ours is libdragon's, signed and
in the public domain. It wakes the memory, looks for an ELF file at each 256th byte, and starts it (libdragon `boot/README.md`).
Everything behind that is our own.

| Where | What |
|---|---|
| `80000180` | The jump for interrupts |
| `80000400` | The program, its tables, recordings and variables |
| `80380000`, `803A8000` | Two pictures of 320x240 with 16 bits for each pixel |
| `803D0000` | The depth of each pixel, 16 bits |
| `803F6000` | What is played next, three parts of 2,560 bytes |
| `80400000` | The stack, downwards, 32 KiB |

**Interrupts.** Two of them: the vertical blank counts the blanks and mixes the sound, and the RDP says that a picture is drawn
(`runtime/blank.s`). Whoever waits for either rests in a jump to itself, which emulators know and leave out.

**The next picture is shown first of all at a blank**, before the sounds. The registers for that may only be written until the picture
begins (libdragon `include/vi.h`), 17 lines after the interrupt. Mixing 16 voices takes until a quarter of the picture is sent
(*measured*), and it came apart there at first. No emulator shows that, so `rivet-emu/src/nintendo64/blank_tests.rs` looks at the line.

**Printing.** `log` writes to an IS-Viewer, a device of developers that emulators have (`runtime/log.s`).

## How it draws

The main processor only decides which parts of which meshes are in the picture and writes a list of orders, two words each. The
**microcode** (`microcode/*.rsp`, 3.7 KiB) does the rest: it turns the corners, lights them, puts them on the screen, cuts what
is too near, and makes the command for each triangle, while the main processor works on the next frame already.

```text
 the game ─▶ runtime/mesh.s ─▶ orders ─▶ microcode on the RSP ─▶ commands, 128 KiB in turns ─▶ RDP ─▶ picture
             a sphere for each batch     corners.rsp, cut.rsp,                                 and depths
                                         parts.rsp, triangle.rsp
```

- **A mesh is cut into batches when the game is built** (`src/mesh`): at most 48 corners and 112 triangles that share a kind and a
  piece of a texture. A batch has a sphere around it, by which it is left out.
- **Each pixel has a depth**, so nothing has to be sorted but what is mixed with what is behind it. That waits in 1,088 lists by
  its depth, the farthest first (`runtime/mixed.s`).
- **Textures go in pieces.** Faces are sorted by the piece they need, of at most 64 by 64 texels with 16 colours or 32 by 64
  with 256, and a face that needs more is cut when the game is built (`src/mesh/pieces.rs`).
- **Textures do not bend**, since the chip divides by the depth for each pixel. Colours and fog it spreads evenly over the picture. A face whose
  depth more than doubles from one corner to another is cut into parts for that (`microcode/parts.rsp`).
- The way the microcode calculates a triangle follows libdragon's `include/rsp_rdpq_tri.inc` (Unlicense). The assembler for it is
  ours, `src/rsp`.

### What the drawing chip wants

| Fact | Source |
|---|---|
| A palette is loaded with a tile of **4-bit** texels. With 8 or 16 bits its entries come two and four times as far apart as they are looked up | parallel-rdp `shaders/tmem_update.comp`, `update_tmem_lut`; libdragon does so in `rdpq_tex_upload_tlut` |
| **Sums begin anew at black** beyond the brightest, when light is added to what is there | parallel-rdp `shaders/blender.h`: `blended >> 5` in 8 bits. A comment in libdragon's `include/rdpq_mode.h` has it at one and a half |
| Before that, products and sums of texture and light are held at the brightest, up to one and a half | parallel-rdp `shaders/clamping.h` |
| Texels that are clear are left out by comparing with the least that is seen, which works in the first of the two steps for a pixel | parallel-rdp `shaders/combiner.h` |
| With two steps for each pixel, which light on a texture and fog need, it draws half as fast | libdragon `include/rdpq_mode.h` |

**Light that is added comes in two steps** because of the second line. First a face takes as much light away from what is behind it as the
brightest part of its own colour has, and then it adds its colour. The sum can then never be too much. For the first, each palette
has a second one behind it, with how bright its colours are.

### What looks different

`rivet-project/tests/conformance/nintendo.rs` compares the pictures with those of the PC, by the middle colours of small squares. In the
rooms, levels and figures of the tests, at most 26 of 1,200 squares differ by more than four of the 32 steps of a colour.

- Textures near the camera are straight, as on the PC, where the PlayStation's [bend a little](rivet3d-plan.md#textures-that-bend-less).
- Meshes that reach into each other meet where they should. The others draw one of them last.
- **Added light is softer** on what is bright already: a colour with a part at its brightest covers what is behind it.
- A face is seen up to 256 units away, and beyond if one of its corners is nearer.
- Colours are up to a step brighter, because of how the chip makes up for the ones it has not.
- Its frames hold more than a PlayStation's, so what is left out there can be here.

## What it costs

A picture at 30 a second has 3,125,000 cycles of the main processor and 2,083,000 of the RSP. *Measured*, the RSP in ares,
which counts its stalls, and the main processor in RustyN64:

| | Cycles of the RSP | For each triangle |
|---|---|---|
| 512 triangles with light and a texture | 195,600 | 382 |
| 1,922 of them | 733,000 | 381 |
| 1,922 with light and one colour | 594,800 | 309 |

So the RSP has time for **5,400 textured triangles a picture at 30 a second**, or 2,700 at 60. Fog is in that already. The main processor alone
took [2,900 to 3,400 cycles](rivet3d-plan.md#the-trial) for each, eight times as many. RustyN64 counts one cycle for each instruction,
which gives an eighth to a sixth too few.

| A game | RSP | Main processor |
|---|---|---|
| `examples/crate` | 6,600, 0.3% | 1% |
| `examples/yard` | 148,000, 7% | 4% |
| `examples/keeper`, a figure in eleven parts among lamps, with a song | 443,000, 21% | 11%, a third of which is the song |

**The time of the RDP is not known.** Neither emulator counts it. It draws at most one pixel in two of its cycles as we use it, so a picture
filled once takes at least 153,600 of 2,083,000, and more for each depth that it has to read and write. Large faces will be what limits a
game on a console, not their number. That is *to check* there.

**Room for a frame** (`src/rom.rs`): 128 KiB for the orders and what meshes are drawn with, which is some 900 small meshes, or 650 if they add light, and
45 KiB for letters and flat pictures. A letter takes 40 bytes, a picture as large as a piece of a texture 40 if it is like the one
before it and 170 if not, and one that adds its light 340.

## Sound

The console has a chip that plays samples from the memory and none for notes. The main processor mixes 16 voices at 32 kHz at each blank
(`runtime/sound.s`), from recordings of the instruments that get what memory everything else leaves.

| Fact | Source |
|---|---|
| The rate is a clock of 48,681,818 through a whole number | libdragon `src/audio.c`, `AI_NTSC_DACRATE` |
| Two parts can be given to it at once, one that plays and one that waits | the same, `AI_STATUS_FULL` |
| No part may end at a multiple of `$2000` | the same |

`rivet-project/tests/space_sounds.rs` hears that it sounds as on the other machines, and that it keeps its time.

## Pads and saves

| Fact | Source |
|---|---|
| A small chip, the PIF, asks the pads what 64 bytes say, and brings the answers to the memory | libdragon `src/joybus/joybus.c`; `runtime/pads.s` |
| A stick goes some 90 steps to each side, where a program sees 127 | libdragon `include/joypad.h`, `JOYPAD_RANGE_N64_STICK_MAX` |
| 32 KiB with a battery begin at `A8000000`, and are written like a cartridge | libdragon `src/libcart/cart.c` |
| The header says `ED` and which memory for saves there is, for emulators and cartridges of homebrew | libdragon `tools/ed64romconfig.c` |

**Stages** wait on the cartridge, and are brought to one place in memory when the game wants them (`runtime/stages.s`).

## The emulators

`rivet-emu` runs RustyN64 in [a fork](https://github.com/va1erian/RustyN64). Comparing it with ares found what the fork changes, in its
`CHANGELOG.md`: textures and light that were off along slanted edges, fog that was missing, textured rectangles, palettes of brightness and
those loaded with the wrong tile, and registers that a microcode reads. Two scenes with every kind of mixed face, board and picture
now differ from ares in a quarter of their pixels, by one step of 32, and by two in 4% where light is added (*measured*).

It draws `examples/keeper` in 13 ms for each sixtieth of a second on a cloud machine, so it is just fast enough to play there.
