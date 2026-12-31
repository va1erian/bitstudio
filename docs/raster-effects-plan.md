# Plan: raster effects on all three machines

Status: phases 1 to 4 are done, and the other samples have gradients, bars and waves
too. Phase 5, which is optional, is not. The numbers marked *measured* come from throwaway code that
ran before phase 1; [what was built](#as-built) has those of the real thing.

## In short

- Two effects are cheap and look the same on the Mega Drive, the Super Nintendo
  and the PC: a **backdrop colour per line** (gradients, raster bars) and a
  **horizontal scroll per line and playfield** (waves, parallax bands, a fixed
  status bar). They are phases 1 to 4.
- **Vertical scroll per line** (reflections, stretching) works on both consoles
  too, but costs a Mega Drive over a third of its time. It is phase 5, optional.
- `gradient` and `wave` are two new types of value, made by the compiler as `color`
  makes a colour, and placed with four methods. There is no new keyword. One new hardware operation, `Lines`, carries it all.
- A demo, **Copper Coast**, shows each effect at 60 frames a second.

## What each machine can do

jgenesis paths are below `backend/` at the revision pinned in `Cargo.toml`.

| Effect | Super Nintendo | Mega Drive | Verdict |
|---|---|---|---|
| Backdrop colour per line | HDMA to `$2121`/`$2122` | horizontal interrupt writes CRAM | **yes**, *seen in pixels on both* |
| Horizontal scroll per line | HDMA to `$210D`/`$210F` | line scroll table in VRAM, register 11 | **yes**, *run on both, judged by eye* |
| Vertical scroll per line | HDMA to `$210E`/`$2110` | interrupt on every line writes VSRAM | later: costly on Mega Drive |
| Another palette colour per line | as the backdrop, twice (sprites have their own copy) | as the backdrop | later: needs a way to name a colour |
| Whole palette changed mid-picture | a few colours a line | a few colours a line, with dots | no: not one clean line |
| Brightness, transparency, windows, mosaic, mode 7 | yes | no equivalent | no: one console only |
| Shadow and highlight | nearly the same with BG3 and colour math | yes, but not with tiles over sprites | no: see [the plan for files of a machine](platform-files-plan.md) |

The PC draws in software, so it follows whatever the consoles do.

### Super Nintendo

HDMA runs at dot 276 of lines 0 to 224 and so sets up the next line
(`snes-core/src/memory/dma.rs`). With indirect tables its source is a plain
array of 224 words, the form the other machines use too. *Measured:* 224 colours
and 224 scroll values from flat arrays in bank `$7F`, with every map row uploaded
each frame. The colours were right on the 17 lines looked at, the first and last
among them; the scroll was judged by eye only.

- Channel 0 stays with the ordinary uploads. Channel 1 writes 0 to `$2121` on
  every line, 2 the colour to `$2122`, 3 and 4 the scroll of the playfields.
- **Trap:** `upload_rows` starts DMA with a 16-bit `sty $420B`, which also writes
  `$420C` and turns HDMA off. Y must carry the HDMA channels in its high byte.
- HDMA goes on by itself when a game misses a frame.

### Mega Drive

**Scroll** needs no interrupt. The table at `$DC00` grows from 4 to 896 bytes and
ends at `$DF80`, below plane B. A playfield's column of it is one DMA of 224
words with an increment of 4, about 2.2 lines of the blank (calculated). It ran
together with the interrupts below, judged by eye.

**Colour** needs the processor. An interrupt on all 224 lines costs about 36% of
the frame, but this machine has 8 levels per channel, so a gradient has only 10
to 30 different colours. The runtime therefore makes a list of *changes*, and
register 10 skips the lines between. An interrupt is about 208 cycles (counted
by hand; phase 2 measures it):

| Picture | Interrupts | Share of a frame |
|---|---|---|
| gradient of 20 steps | 21 | 3% |
| the same with two bars of 16 lines | about 53 | 9% |
| a new colour on every line | 224 | 36% |

*Measured* with a list of 41 changes: every line's colour right, with all rows uploaded
and with missed frames. It takes these rules, each found by breaking it:

1. The handler's first instruction writes the colour, prepared by the one before.
2. Register 10 takes effect one interrupt late, so an entry holds the gap after
   the next one. The first two interrupts are always lines 0 and 1.
3. A register write also overwrites the address set for CRAM
   (`genesis-components/src/vdp.rs`, `write_control`). Whoever writes a register,
   the vertical interrupt included, sets the address again.
4. The interrupt is masked while `EndFrame` uploads: it would cut a command in
   two. Rows stop two lines sooner than today, and line 0 gets its colour in the
   blank.
5. The list starts over in the vertical interrupt, not in `EndFrame`, so a game
   that misses a frame keeps its sky.

What remains, and goes into `language.md`:

- **A slow instruction delays the interrupt.** (Since solved for divisions, which
  wait for the end of the line now: `rivet-m68k/src/line_ends.rs`.) While the
  processor divides, up to 81 pixels at the left edge keep the colour of the line
  above. *Measured:* none of 9,840 changes with little arithmetic, 0.2% with some, 5%
  in a program that hardly does anything but divide. In a gradient that is one step
  of one line; in bars it can be seen.
- **The border** above the picture shows the last line's colour until the colour
  of line 0 is written. Many televisions hide it. On a missed frame that is
  the whole upper border.

## The language

Two types, `gradient` and `wave`, and a function for each that makes a value of
constants, as `color` does. No word begins a new kind of declaration, and the parser
does not change.

```rust
// Lines and their colours; those between are mixed.
let DUSK: gradient = gradient(0, color(16, 16, 64), 90, color(150, 60, 120), 140, color(255, 170, 90));
let NIGHT: gradient = gradient(0, color(0, 0, 16), 140, color(24, 24, 80));
let COPPER: gradient = gradient(0, color(60, 0, 0), 8, color(255, 200, 90), 15, color(60, 0, 0));

// Up to 3 pixels each way, repeating every 32 lines.
let RIPPLE: wave = wave(3, 32);

// Which one is shown can change: a variable holds a gradient like any value.
let mut sky: gradient = DUSK;
```

The lines themselves are in ROM, and a value is only the place where they begin, as
with `music` and `map`. So `sky = NIGHT` stores one number (showing it takes one
assembly pass over the lines, once), `let SWELL: [wave; 3]` works, and a component can hold one. What a variable cannot do is change single
colours while the game runs: that would need the lines in RAM and a pass over them,
a quarter of a Super Nintendo's frame.

| | |
|---|---|
| `screen.gradient(DUSK, from)` | behind everything, its line `from` at the top; stays until `screen.backdrop` or another gradient |
| `screen.bar(COPPER, y)` | a short gradient over it, for this frame only; the earlier covers the later, as with `screen.draw` |
| `back.scroll_lines(y, h, x)` | for this frame, these screen lines show the playfield from pixel `x` |
| `back.wave(y, h, RIPPLE, phase)` | for this frame, these screen lines sway around `back.scroll`; add to `phase` to move the wave |
| `DUSK.height` | the last line named, plus 1 |

`front` has the last two methods as well.

```rust
system coast {
    let t = screen.ticks;
    screen.gradient(sky, 0);
    screen.bar(COPPER, 40 + (sin(t as u8) * 20.0) as i16);
    back.scroll_lines(0, 48, (t / 4) as i16);       // far clouds
    back.scroll_lines(48, 40, (t / 2) as i16);      // hills
    back.wave(150, 74, RIPPLE, t);                  // water
    front.scroll_lines(0, 16, 0);                   // the score stands still
}
```

Rules, and why:

- **`y` is a line of the screen**, as for sprites. What scrolls sideways does not
  move up or down.
- **What has a `y` is for this frame only**; what fills the screen stays. That is
  the difference between `screen.draw` and `front.scroll` today.
- **Bars are behind the playfields** and show through blank cells only. That is
  what a backdrop is on both consoles.
- At most 8 bars, and 8 `scroll_lines` and `wave` per playfield, in a frame. More
  are ignored, like sprites beyond the limit. Lines off the screen are cut off.
- `screen.fade` dims raster colours as it does all others.
- **There is no `on line 96 { .. }`.** HDMA copies tables and runs no code, so it
  could not be the same on both consoles.

### Why waves are made by the compiler

*Measured:* one full-screen pass over 224 lines, written in Rivet.

| Loop | Super Nintendo | Mega Drive |
|---|---|---|
| fill with one value | 14.7% of a frame | 10.6% |
| copy from a table | 25.4% | 17.9% |
| copy from a table and add | 28.5% | 17.2% |
| a table times an amplitude | 74.7% | 29.1% |

Computing a wave on each frame is out of the question on a Super Nintendo. With
the wave finished in ROM, moving it is only reading from another place, and the
one loop left is worth writing in assembly: *estimated* 8% and 4% for a whole
screen, less for part of one. A wave that swells is a constant array of waves.

## The hardware operation

```text
Lines (channel U8, y U16, count U16, from U16, add I16)
```

Lines `y..y + count` of a channel become `lines[from..] + add`. Channel 0 is the
backdrop, 1 the back playfield's scroll and 2 the front one's. `lines` is a new
constant pool in `Assets`, which holds the gradients in the machine's own
colours, the waves (one period and 223 lines more, so that any phase is one
run), and 224 zeros, so that a plain fill is the same operation.

- It writes to a hidden copy, and `EndFrame` shows it in the blank. A half-drawn
  table is never on screen.
- A frame that writes to a channel covers all its 224 lines. The prelude always fills first. The PC reports a
  gap, or a run outside the screen or the pool, with its source line.
- A channel not written in a frame stays as it is and costs no copying. Once
  written, it stands in for palette entry 0 or the x of `Scroll` for good.
- A program without `Lines` pays nothing in memory, ROM or time: backends look at
  whether the pool is empty, as they do for `Lettering` today.

| | Super Nintendo | Mega Drive | PC |
|---|---|---|---|
| Hidden copy | two buffers a channel in `$7F`, swapped by pointer | one a playfield, and DMA is the swap; two lists of changes | two buffers |
| RAM | 2.7 KB | 3.2 KB | |
| `add` | the scroll | the scroll, then negated | the scroll |
| Fade | the brightness register | applied while listing the changes | as today |

The prelude keeps the queues of bars and bands, and empties them in `__frame`,
when `scroll` is final. `screen.backdrop` ends a gradient by filling with one
colour, which leaves two interrupts; a constant from the compiler removes that
code from programs without gradients.

## The demo: `examples/copper`, "Copper Coast"

One coast at dusk, all sideways movement from a single playfield:

| Lines | What | Shows |
|---|---|---|
| 0-15 | title and frames per second | `scroll_lines` holding text still |
| 0-140 | the sky, turning from day to night and back | `gradient`, one after the other |
| 16-60 | three copper bars swinging behind a cut-out logo | `bar` |
| 48-140 | clouds, far hills and near hills at three speeds | parallax by `scroll_lines` |
| 141-223 | water with the sun's glitter | `wave` over a gradient |

A sprite boat rides the swell. A steps through gradient, bars, bands and waves
one at a time and names them; Start shows all. It joins `DEMOS` in
`tools/build_site.py` and the README, with a picture from each machine.

## Phases

Each ends with the four checks of `AGENTS.md` passing, and can be merged alone.

**1. The operation and the PC (done).** `HalOp::Lines`, `Assets::lines`, the reference
in `architecture.md`; `rivet-pc` (`op.rs` appends the operation, the format
version rises, `validate.rs` checks the pool, `video.rs` draws by line).
*Done when* picture tests show lines, gaps are errors and hand-made images
cannot panic the player.

**2. The consoles (done).** New `lines.s` in both runtimes, the Mega Drive's interrupt,
`frame.s`, `boot.s`, memory layouts and code generators.
*Done when* tests read every line's colour at both edges, with all rows uploaded,
letters written, frames missed and fades running; `border.rs` passes with a
gradient; `bench.rs` and `speed.rs` print the costs above; and programs without
`Lines` build to the ROM they build to today.

**3. The language (done).** The two types and their functions, in a `raster.rs` beside
`sound.rs` in the compiler; methods, completions, highlighting, `language.md`. The
parser stays as it is.
`prelude.rv` has 497 of 500 lines, so it is split first, in a commit of its own.
*Done when* `conformance.rs` finds white bars and waved text on the same pixels on
all machines, and mistakes such as stops out of order are reported at their
place.

**4. The demo (done)**, with a test like `shapes.rs` that no frame is late on any
machine, and the web page.

**5. Optional.** Vertical scroll per line; `slant`, a floor in perspective, which
needs a second operation that adds a step to each line; a named palette colour.

Phase 2 is the most work and the most risk; the experiments took its unknowns away
as far as an emulator can. **Not verified: real consoles.** All
measurements are from jgenesis, whose own comments call some Mega Drive
timings estimates. The implementation has to cite fullsnes and the Genesis
Software Manual for each register, which this plan does not yet do.

## As built

Printed by `cycles_of_lines` in `rivet-m68k/tests/bench.rs` and `costs_of_lines` in
`rivet-w65816/tests/speed.rs`, for all 224 lines:

| | Super Nintendo | Mega Drive |
|---|---|---|
| fill with one value | 3.7% of a frame | 1.6% |
| copy a gradient | 5.8% | 4.2% |
| copy a wave and add the scroll | 8.9% | 4.2% |
| list the changes of colour | | 7.4% |
| one change of colour | | 0.16% (208 cycles) |
| HDMA of the backdrop | about 3.6% (calculated) | |

What differs from the plan above:

- Bars and bands still last one frame for a program, but the lines are written only when one of
  them has changed. On the title of Tether that took 37% off the program's time on a Super
  Nintendo and 28% on a Mega Drive (measured without `EndFrame`).
- The zeros at the start of the pool are part of the contract of `Lines`, so that
  the consoles can fill faster than they copy.
- One colour for the whole screen still takes two interrupts, at lines 0 and 1.
- In Copper Coast the front playfield stands still but for its clouds, so the words
  need no band of their own. The sky goes through twelve gradients.
- Sphere World, which uses almost all of each frame, has a still gradient only: with
  a copper bar in it, a Mega Drive missed frames.

## Decisions

1. **`gradient` and `wave` are types with a function each**, not declarations of
   their own (decided). Both names become reserved, as `color` and `music` are.
2. **Bars and bands last one frame**, so a system repeats them. The alternative
   is numbered bands that stay, with calls to remove them.
3. **Vertical scroll waits for phase 5**, because of what it costs a Mega Drive.
