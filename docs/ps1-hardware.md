# The PlayStation, for Rivet3D

The hardware facts the PlayStation backend relies on, each with its source, and which emulator
to trust with what. It is the outcome of milestone 0 of the [Rivet3D plan](rivet3d-plan.md).
Numbers marked *measured* come from throwaway code that ran in December 2026.

## Sources

Always the revision named here. "spx" stands for psx-spx, "psoxide" for the PSoXide emulator.

| Short name | Where | Revision | What it is good for |
|---|---|---|---|
| spx | [psx-spx/psx-spx.github.io](https://github.com/psx-spx/psx-spx.github.io), `docs/` | `6d7d1bc1` | The reference. Look here first |
| psoxide | [EBonura/PSoXide-emulator](https://github.com/EBonura/PSoXide-emulator) | `62c23632` | Timing and pixels, compared with a console; captures in `docs/hardware-refs` |
| starpsx | [va1erian/starpsx](https://github.com/va1erian/starpsx), a fork of [kaezrr/starpsx](https://github.com/kaezrr/starpsx) at `cf0b175c` | `e7643312` | The emulator core |
| nugget | [pcsx-redux/nugget](https://github.com/pcsx-redux/nugget) | `9e2cff7d` | Working code for real consoles |

spx has no licence, and its first page says so. We cite it and link to it, and copy no text or
tables from it.

## Starting a program

A **PS-EXE** is a header of 2048 bytes and then the program (spx `cdromfileformats.md`, "FILENAME.EXE").
Numbers are little endian. The size must be a multiple of 2048.

| Offset | Holds | We write |
|---|---|---|
| `$00` | `PS-X EXE` | the same |
| `$10` | where to begin | `$80010000` |
| `$18` | where to put the program | `$80010000` |
| `$1C` | its size without the header | |
| `$30` | the stack | `$801FFF00` |
| `$4C` | a text with Sony's name | nothing: spx says the BIOS does not check it |

The 64 KiB below `$80010000` belong to the BIOS (spx `memorymap.md`). We keep out of them also where
there is no BIOS, as there is one in a console.

**Without a BIOS.** `starpsx` and `trapezoid` run a boot ROM until the processor reaches `$80030000`, where
the shell of a BIOS would begin, and then put the program in. So all a boot ROM has to do is go
there. Ours is 24 bytes, the rest of its 512 KiB being zeros (*measured* in both):

```text
3C081F80  lui  t0, $1F80
24090B88  li   t1, $0B88
AD091060  sw   t1, $1060(t0)     the size of the memory, 2 MiB
3C0A8003  lui  t2, $8003
01400008  jr   t2
00000000  nop
```

`$0B88` is the value of a console with 2 MiB (spx `memorycontrol.md`, "1F801060h"). `psoxide` needs no
boot ROM at all.

**The runtime must not rely on the BIOS**, since in an emulator there is none:

- Interrupts and errors jump to `$80000080`, or into the boot ROM as long as the BEV bit is set (spx
  `cpuspecifications.md`, "Exception Vectors"). With our boot ROM both are empty. The runtime
  clears BEV and puts its own handler there, for the vertical blank alone.
- Controllers and memory cards are read through the serial port, not with the BIOS's functions.
- The one call is `putchar`, for `log`: a jump to `$A0` with `$3C` in `t1` (spx `kernelbios.md`, "BIOS Function
  Summary"). It may change `at` to `t7`, `t8`, `t9`, `ra` and the first 16 bytes from the stack pointer on (the
  same, "BIOS Functions"). The boot ROM of `rivet-emu` puts a `jr ra` there, and `starpsx` prints what comes by.
- The other is `FlushCache`, function `$44` there: the handler is written as data, and the processor may still have
  what was at that address before (the same).

**One interrupt,** the vertical blank, plays the sounds and counts the blanks, so that music keeps its time in a slow
game (`runtime/blank.s`). A command of the GTE that is interrupted would be done twice (spx
`cpuspecifications.md`, "Interrupts vs GTE Commands"), so `hal_mesh`, which has all of them, is not interrupted. The end of
an interrupt, `rfe`, stands behind the jump back. The pads are asked for in `$1F801070`.

## Processor

| Fact | Source |
|---|---|
| A value loaded from memory, or fetched from the GTE, is not there yet for the next instruction | spx `cpuspecifications.md`, "Caution - Load Delay" |
| The instruction after a jump always runs | the same, "Jump opcodes" |
| A multiplication takes 6, 9 or 13 cycles, depending on the size of the *first* factor; reading the result too early only waits | the same, "Multiply/divide" |
| A division takes 36 cycles and never fails: dividing by zero gives a defined result | the same |
| The cache holds 4 KiB of code. Addresses 4 KiB apart push each other out | spx `memorymap.md`, "i-Cache" |
| 1 KiB of fast memory at `$1F800000` | the same |

`FixMul` should put the factor that is likely to be small first. The inner loop of a mesh has to stay
well below 4 KiB.

The runtime puts the points of a mesh in the fast memory if it has at most 126 of them. It was not faster than
work RAM in PSoXide (*measured*, below), which says nothing about a console.

## The GTE

All from spx `geometrytransformationenginegte.md`.

- Between loading one of its registers and the command that uses it, we put two other instructions. spx gives
  this number and doubts that it is always needed; the test scene keeps to it.
- Reading a result too early waits by itself. No pause is needed after a command.
- None of its instructions may stand right after a jump.
- Cycles: three points 23 (`RTPT`), one point 15 (`RTPS`), which way a face looks 8 (`NCLIP`), mean depth of
  four points 6 (`AVSZ4`), a product with a matrix 8 (`MVMVA`), one number added to three products 5 (`GPL`),
  light on a way 14 (`NCS`), a colour times light 8 (`DCPL`).
- **The mean of three depths is not exact.** The factor of `AVSZ3` has 12 bits after the point, and for a table of 1,024 entries a third
  is 21.3 of them (spx: `ZSF3 = N/30h`). With 21, a triangle is 1.6% nearer than it is, more than an entry of the table from 16 units on, and
  hides faces of four corners that are in front of it. The runtime adds the depths itself and takes 341 of 65,536, which is 0.1% off.
  For the example's keeper, 0.3% of the pixels are in the wrong order then and not 1.7% (*measured* with `rivet models`).
- **What is too near.** A point at half the distance to the screen or nearer (`SZ3 <= H/2`), or behind the
  camera, does not fail. Its place on the screen becomes wrong, and bit 17 of `FLAG` says so. A
  face with such a point has to be cut or dropped.
- **What is beside the picture is found out first,** if something is odd about a face (`runtime/beside.s`): fog, or a corner near by or far to the side. With the
  camera inside of a room most faces are like that, and cutting one costs a hundred times as much. `rivet-raster` leaves out the same ones, so that both need the same room in the list.
- Places on the screen are held within -1024 and 1023, with bits 13 and 14 of `FLAG` to tell.

## The picture

| Fact | Source |
|---|---|
| A frame has 263 lines of 3413 video cycles: 59.29 a second, not 60. That is about 571,200 cycles of the processor | spx `graphicsprocessingunitgpu.md`, "Frame Rates"; `psoxide` runs 571,240 (*measured*) |
| A face with corners more than 1023 apart sideways, or 511 up and down, is **not drawn at all** | the same, "Size Restriction" |
| The right and bottom edge of a face are left out | the same, "Render Polygon Commands", Notes |
| A face of four corners is drawn as two triangles, corners 1-2-3 and 2-3-4 | the same |
| Only faces that are shaded or tinted are dithered, by a pattern of 4x4 | the same, "24bit RGB to 15bit RGB Dithering" |
| The texture memory of the drawing chip holds 2 KiB; changing the page fills it anew | the same, "Texture Caching"; cost in `psoxide` `gpu.rs`, before `gp0_packet_timing_cost` |
| Bit 26 of `$1F801814` says that a command may come | the same, "GPU Status Register" |
| A face counts what changes across it from its leftmost corner. Of two that are as far left the later counts, but of the first and the third the first | `psoxide` `gpu/raster.rs`, `tri_raster_setup` |
| Of four corners, the chip draws the second, fourth and third first, in this order, and then the first three | `psoxide` `gpu.rs`, `draw_textured_shaded_quad` |
| A face can be mixed with what is behind it: bit 1 of its command. Bits 5 and 6 of the page say how: 0 is half of both, 1 adds them. With a texture, only texels with their highest bit are mixed; others are not changed by it | spx, the same, "Semi Transparency" |
| Without a texture, a face brings no page. The command `$E1` before it says how it is mixed | the same, "Texpage Attribute" and "GP0(E1h)" |
| Command `$80` copies a rectangle inside the video memory, in halfwords, so 4 pixels of 16 colours or 2 of 256 at a time. `$01` lets the chip forget what it keeps of textures, which it has to after that | the same, "VRAM to VRAM blitting" and "Clear Cache" |
| A texel of colour `$0000` is not drawn; black that is seen is `$8000` | the same, "Texture Color Black Limitations" |
| A list of packets ends at the address `$FFFFFF` | spx `dmachannels.md`, "Linked List DMA" |
| Channel 6 makes an empty table, each entry leading to the one below it | the same, "DMA6 - OTC" |
| Dithering is turned on and off by the command `$E1` alone, not by the texture page of a face | spx `graphicsprocessingunitgpu.md`, "GP0(E1h)" |

**Which texel is taken.** The chip counts places in a texture with 12 bits after the point, begins half a
texel in, and cuts off the rest (`psoxide` `gpu.rs`, "The PS1 attribute DDA", checked there against a test
from a console). `rivet-raster` has to do the same. Leaving out the half shifts the texels of 6% of the
picture (*measured*, below).

## Sound

All from spx `soundprocessingunitspu.md`; `starpsx` is what it was heard on.

| Fact | Section |
|---|---|
| 24 voices and 512 KiB, of which the chip writes into the first `$1000` itself | "SPU Memory layout" |
| A block is 16 bytes for 28 samples: a scale and a filter, marks for the loop, and four bits a sample, the lower half of a byte first | "SPU ADPCM Samples" |
| A pitch of `$1000` is 44,100 samples a second, and `$4000` the most | "SPU ADPCM Pitch" |
| Between samples it takes four of them with weights from a table, which makes high tones quieter | "4-Point Gaussian Interpolation" |
| An envelope falls by a part of what is left, `-8` to `-5` shifted by up to 11; the slower ones wait between the steps | "SPU Volume and ADSR Generator" |
| Volumes are up to `$3FFF`; the highest bit would make them sweep | the same |
| Of what is written to the registers that strike and let go within a sample, only the last may count. The runtime writes them once, at the end of the interrupt | "SPU Voice Flags" |
| Recordings are sent with channel 4 of the DMA, 64 bytes at a time, once `$1F801DAE` repeats what was written to `$1F801DAA` | "SPU Memory Access" |

**How loud it is** was compared with the PC (*measured*): notes of FM within 2% of each other, noise within 2 decibels
from C2 to F8, where the PC has less of the highest tones. Noise is a recording that repeats after two thirds of a
second and takes 16 KiB. The chip has a noise of its own, but with one pitch for all voices.

## Controllers, cards and discs

For the milestones that need them.

| | Source |
|---|---|
| Serial port at `$1F801040`, about 250 kHz for controllers | spx `serialinterfacessio.md`; `controllersandmemorycards.md`, "Controller and Memory Card Signals" |
| Sending `01 42 00 00 00` gives `$5A41` for a digital pad and `$5A73` for an analogue one, then the buttons, 0 being pressed | the same, "Standard Controllers" |
| One with sticks then says where the right one is, across and down, and the left one. 0 is the left and above, `$80` the middle. At rest one is up to 16 off across and 44 down, 47 together, and some come only to `$0E` and `$ED`. It begins without sticks, until ANALOG is pressed on it | the same, "Standard Digital/Analog Controllers" and "Analog Joypad Range" |
| Of the port, `$1F801044` tells what has come (bit 1) and whether the pad pulls its wire (bit 7). `$1F80104A` starts it with `$1003` for the first pad and `$3003` for the second; bit 4 forgets the interrupt of the port, which is bit 7 of `$1F801070` | `serialinterfacessio.md` |
| A pad pulls the wire after each byte but the last. Nothing for 100 microseconds means that there is none | `controllersandmemorycards.md`, "Controller and Memory Card Signals" |
| A memory card has 1024 sectors of 128 bytes, in 16 blocks. The first is the directory, in which each entry ends with a checksum | the same, "Memory Card Data Format" |
| It is asked at the same port as the pad, with `$81` first, then `$52` to read or `$57` to write a sector. It answers in the end with `$47` if all is well | the same, "Memory Card Read/Write Commands" |
| After the 7th byte of reading, Sony's own cards take 31,000 cycles longer. Writing needs no waiting | the same, "Timings" |
| Its second answer has bit 3 from when it was put in until something is written. Games write to sector `$3F` to clear it | the same, "FLAG Byte" |
| A file begins with "SC", a title in Shift-JIS of up to 32 letters, the 16 colours of the icon, and its pictures of 16x16 | the same, "Title Frame" |
| The drive answers a disc without Sony's mark with an error, unless the console is modified or the drive unlocked | spx `cdromdrive.md`, "ReadN" and "GetID" |
| A sector has 2352 bytes: 12 to find it by, its place and kind, 8 of a second header, 2048 of data, and sums to mend it with | `cdromformat.md`, "CDROM Sector Encoding" |
| The console finds `SYSTEM.CNF` through the volume at sector 16 and the first directory, and its line `BOOT` names the program | `cdromformat.md`, "CDROM ISO Volume Descriptors"; `cdromfileformats.md`, "SYSTEM.CNF" |
| The first 16 sectors have Sony's data on a bought disc. **Ours are empty**, so no console that is not modified starts our discs | `cdromformat.md`, "System Area" |
| At twice the speed the drive brings 150 sectors a second. Each has to be taken before the next is there | `cdromdrive.md`, "Setmode" and "ReadN" |

## The emulators

Three of them ran the test scene of the plan: 135 faces and two textures. That says little about
games, but shows whether the emulators agree, and where they do not, why.

| | `starpsx-core` | `trapezoid-core` | PSoXide `emulator-core` | CoffeePSX `ps1-core` |
|---|---|---|---|---|
| Licence | GPL-3.0 | MIT | GPL-2.0-or-later | GPL-3.0 |
| Picture without a graphics card | yes | no: Vulkan. We had to write one | yes | yes, but wants a `wgpu` device to start |
| Ran our program | yes | yes | yes | not tried |
| Time for a frame, cloud machine | 6 to 8 ms | 6 ms | 10 ms | not tried |
| Counts time like a console | no: 2 cycles for each instruction | nearly: 25,400 cycles where PSoXide has 29,000 | yes | not tried |
| `unsafe` | none | a little | some | in its fast renderer |

**`starpsx-core` is the core for `rivet-emu`,** in a fork with some changes. **PSoXide is the judge** of
speed and of doubtful pixels. It asks for a nightly compiler in its own tree, though its core also
builds with ours.

What the fork changes in `starpsx-core`, found by comparing it with PSoXide (*measured*):

1. **Its clock was late.** An event that repeats was set up again from the moment it was noticed, up to 40 cycles
   after it was due (`core/src/sched.rs`). The sound ticked every 800 cycles and not every 768.
2. **Its texels were half a texel off** (`renderer/src/lib.rs`).
3. **`run_frame` counts sound, not pictures.** `run_until_vblank` stops at the vertical blank.
4. **Colours lost 3 of their 8 bits** before faces were shaded, so that dithering had nothing left to do.
   Texels were multiplied with 8 bits, of which the chip has 5.
5. **Dithering was turned off** by the texture page of any face, and was also done where the chip does not.

**What is left:** where a step between two corners is exactly half way, `starpsx-core` takes the texel or the shade
beside the one of PSoXide. That is 30 to 80 pixels of a picture with one large textured box, and up to 4 with
faces that are only coloured. **The PC, with `rivet-raster`, and PSoXide show the same in every pixel** of the
40 pictures of a turning crate and gem that were compared (*measured*).

**Two more, found with rooms and fog.** `starpsx-core` adds a face to what is behind it in 8 bits and dithers the
sum, where the chip dithers first and adds 5 bits: one shade more in a fifth of a foggy picture. It mixes halves in the
same way, so that two layers may be two shades off. With a copy of it that dithers first, the PC and the PlayStation
agree in all tests of mixed faces to one shade, but for the texels that go astray (*measured*). And the larger
a texture is seen, the farther its texels go astray, up to 4 pixels of a texel that is 40 wide. In the six
rooms that were compared, PSoXide and the PC show the same in every pixel, except that PSoXide does not dither a
texture that is tinted with exactly `$808080` in every corner. psx-spx knows no such exception. Of three pictures
of a yard with boards, two are the same, and in one 7 pixels differ on the ground beside the camera, 5 of them by
one shade. `starpsx-core` agrees with PSoXide on 3 of them, with the PC on 2, and with neither on 2. Why they
differ is *to check*.

The core has only the first controller. **Pads were tried in PSoXide:** both are read, also with its
setting for the slow pads of the first consoles, and with one or none plugged in (*measured*).
So are the sticks, and those of a pad that has them turned off are not. In `starpsx-core` the PlayStation sees the
same as the PC in 170 places of a stick.

## What a face costs

In PSoXide, for the runtime of `rivet-ps1` (*measured* there, not on a console). A picture has 571,240 cycles, and at
30 a second there are twice as many.

| Work of the processor | Cycles |
|---|---|
| A mesh, before its points and faces | about 750, and the prelude's work on its turn |
| A point; one nearer than 12 units | 35; 45 |
| A face that looks away | 45 |
| Three or four corners in one colour | 105 |
| Three corners, textured | 120 |
| Four corners, textured | 130 |
| Three corners with a colour each; textured | 165; 175 |
| Four corners with a colour each; textured | 185; 205 |
| Three corners in the fog; textured | 420; 570 |
| Four corners in the fog; textured | 590; 660 to 730 |
| Four corners, textured, nearer than 12 units, but not cut | 180 |
| Four corners, textured, cut because the texture would bend: in 2 pieces; in 4 | 1,850; 3,500 |
| A textured floor of 40 by 40 units under the camera, as one face | 95,000 |
| For each face of a mesh of more than 98 points, which are not in the fast memory then | 40 more |

| A mesh with lamps, before its points: up to three; four | about 700; 2,000 |
| A point with up to three lamps; with four | 42; 92 |
| Three or four corners under lamps: in one colour | 95 more |
| The same with a colour each | 30 to 40 more |
| A point of a mesh with smooth light | 26 more |
| Three or four corners in one colour, with smooth light | 145; 150 |
| A part of a figure, before its points and faces | about 2,650, of which 1,250 are those of a mesh above |
| A mesh with a second light, for all lamps at once | 250, and the prelude's 1,500 for one lamp to 2,300 for four |

So 1,000 textured faces of four corners that are seen, on 1,000 points, take some 160,000 cycles, which is 14% of the
time at 30 pictures a second. The room in the list ends first, at 1,638 such faces.

**The drawing costs more.** For the test scene of the plan, the chip took 143,000 cycles for 121 faces on 45% of the
screen, a quarter of a picture. It grows with the area: a scene that fills the screen, with some of it drawn
twice, will need more than half a picture's time. This supports 30 pictures a second as the usual rate on the
console, with 60 for games that show little. At 30, the systems of a game still run 60 times a second, and what
they take counts twice.
